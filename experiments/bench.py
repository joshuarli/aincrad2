#!/usr/bin/env python3
"""Bounded, resumable paired worldlab progression screens.

Use --full-screen for diagnostics that need story and narration measurements.
Completion is evidence, never a balance-promotion or absolute-speed verdict. The agent
chooses hypotheses and applies D255; this driver owns inputs, accounting and cleanup.
"""
import argparse
import contextlib
import fcntl
import hashlib
import json
import math
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from typing import Literal

ROOT = Path(__file__).resolve().parents[1]
CGROUP_ROOT = Path("/sys/fs/cgroup")
GIB = 1024 ** 3
TIERS = {"edit": 0, "change": 1, "scenario": 2, "full": 3}
# These are experiment sizes, not changed balance targets. Costs are estimates until
# this host records them. Full always needs an explicit workload and tier.
WORKLOADS = {
    "smoke": dict(tier="change", area="simulation", players=6, floors=1, days=2,
                  seeds=["1", "2"], memory_gib=1, timeout=120,
                  purpose="Real fresh-world execution, invariant and metrics boundary"),
    "frontier": dict(tier="scenario", area="balance", players=10000, floors=35, days=150,
                     seeds=["601", "603"], memory_gib=24, timeout=3600,
                     purpose="D254 selection at the failing frontier; expand to 4/8 seeds only when earned"),
    "earlier-10": dict(tier="scenario", area="balance", players=10000, floors=10, days=60,
                       seeds=["601", "603", "605", "606", "607", "608", "609", "610"],
                       memory_gib=24, timeout=3600, purpose="D246 earlier-stage regression evidence"),
    "earlier-20": dict(tier="scenario", area="balance", players=10000, floors=20, days=100,
                       seeds=["601", "603", "605", "606", "607", "608", "609", "610"],
                       memory_gib=24, timeout=3600, purpose="D246 earlier-stage regression evidence"),
    "confirm-frontier": dict(tier="scenario", area="balance", players=10000, floors=35, days=240,
                             seeds=None, memory_gib=24, timeout=5400,
                             purpose="Frozen candidate on four fresh, disjoint holdouts; floor-35 target remains about day 200"),
    "ascent": dict(tier="full", area="balance", players=10000, floors=100, days=790,
                   seeds=None, memory_gib=24, timeout=7200,
                   purpose="20 fresh seeds for D207/D249 ascent evidence; 24 GiB is only an initial reservation, remeasure this scale"),
}


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read_json(path):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError(f"{path}: duplicate JSON key {key}")
            result[key] = value
        return result
    return json.loads(path.read_text(), object_pairs_hook=pairs,
                      parse_constant=lambda value: (_ for _ in ()).throw(ValueError(f"invalid JSON {value}")))


def atomic_json(path, value):
    temporary = path.with_name(path.name + ".next")
    with temporary.open("wb") as stream:
        stream.write(canonical(value) + b"\n")
        stream.flush()
        os.fsync(stream.fileno())
    temporary.replace(path)


def tree_digest(root):
    if not root.is_dir() or root.is_symlink():
        raise ValueError(f"content must be a real directory: {root}")
    files = []
    for path in sorted(root.rglob("*")):
        if path.is_symlink():
            raise ValueError(f"frozen content may not contain symlinks: {path}")
        if path.is_file():
            files.append([path.relative_to(root).as_posix(), sha(path)])
    if not files or not any(name.endswith(".kdl") for name, _ in files):
        raise ValueError(f"content has no KDL inputs: {root}")
    return hashlib.sha256(canonical(files)).hexdigest()


def git(*args, cwd=ROOT):
    return subprocess.check_output(["git", *args], cwd=cwd, stderr=subprocess.PIPE)


def main_revision():
    return git("rev-parse", "--verify", "refs/remotes/origin/main").decode().strip()


def probe_pair(args: argparse.Namespace, baseline: dict, candidate: dict) -> dict:
    expected = read_json(args.probe)
    if (not isinstance(expected, dict) or set(expected) != {"player", "minute", "baseline", "candidate"}
            or any(type(expected[key]) is not int for key in ("player", "minute"))
            or any(not isinstance(expected[key], dict) for key in ("baseline", "candidate"))
            or canonical(expected["baseline"]) == canonical(expected["candidate"])):
        raise ValueError("probe needs integer player and minute and distinct baseline and candidate turns")
    corpus_hash = sha(args.corpus)
    for name, arm in (("baseline", baseline), ("candidate", candidate)):
        report = json.loads(subprocess.check_output(
            [Path(arm["path"]) / "worldlab", "policy-eval", "--historical", args.corpus, args.release],
            timeout=120))
        if report["evaluator_executable"] != arm["executable_blake3"] or sha(args.corpus) != corpus_hash:
            raise ValueError(f"{name} probe inputs changed")
        rows = [row for row in report["decisions"]
                if row["player"] == expected["player"] and row["minute"] == expected["minute"]]
        if len(rows) != 1:
            raise ValueError(f"{name} probe needs exactly one matching decision")
        row = rows[0]
        if name == "baseline":
            if row["changed"] is not False:
                raise ValueError("baseline probe did not reproduce the recorded turn")
        elif canonical(row["change"]) != canonical([expected["baseline"], expected["candidate"]]):
            raise ValueError("candidate probe did not show the expected turn change")
    return dict(corpus_sha256=corpus_hash, **expected)


def freeze_build(args: argparse.Namespace) -> None:
    source = args.source_root.resolve(strict=True)
    revision = git("rev-parse", "HEAD", cwd=source).decode().strip()
    if git("status", "--porcelain", "--untracked-files=all", cwd=source):
        raise ValueError("isolated builds require clean committed sources")
    baseline = None
    if args.command == "freeze-candidate":
        baseline = check_control(bundle(args.baseline))
        args.profile = baseline["profile"]
        patch = git("diff", "--binary", "--no-ext-diff", "--no-textconv", baseline["source_commit"], revision, cwd=source)
        if not patch or hashlib.sha256(patch).hexdigest() != args.patch_sha256:
            raise ValueError("candidate must match the declared nonempty patch against the baseline")
    elif revision != main_revision():
        raise ValueError("control source must be a clean checkout of origin/main")
    target_triple = os.environ.get("CARGO_BUILD_TARGET")
    if target_triple is not None and not re.fullmatch(r"[a-zA-Z0-9_][a-zA-Z0-9_.-]*", target_triple):
        raise ValueError("CARGO_BUILD_TARGET must name a target triple")
    config = dict(target=target_triple, cargo=subprocess.check_output(["cargo", "-V"], cwd=source, text=True).strip(),
                  rustc=subprocess.check_output(["rustc", "-vV"], cwd=source, text=True).strip(),
                  flags={k: v for k, v in os.environ.items() if k.startswith(("CARGO_PROFILE_", "CARGO_TARGET_"))
                         or k in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER")},
                  arguments=["build", "--locked", "--profile", args.profile, "-p", "a2-worldlab"])
    if baseline and config != baseline.get("build"):
        raise ValueError("candidate build configuration must match the baseline")
    scratch = ROOT / ".work" / "tmp"
    scratch.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="worldlab-", dir=scratch) as target:
        subprocess.run(["cargo", *config["arguments"], "--target-dir", target], cwd=source, check=True)
        binary = Path(target) / (target_triple or "") / args.profile / "worldlab"
        args.binary, args.content = binary, source / "content"
        freeze(args, revision, config, baseline)


def freeze(args: argparse.Namespace, built_revision: str | None = None, config: dict | None = None,
           baseline: dict | None = None) -> None:
    source = args.source_root.resolve(strict=True)
    binary = args.binary.resolve(strict=True)
    content = args.content.resolve(strict=True)
    output = args.output.resolve()
    if output.exists() or not os.access(binary, os.X_OK):
        raise ValueError("freeze requires an executable and a new output directory")
    if output == content or content in output.parents:
        raise ValueError("bundle output cannot be inside content")
    revision = git("rev-parse", "HEAD", cwd=source).decode().strip()
    patch = git("diff", "--binary", "HEAD", cwd=source)
    untracked = git("ls-files", "--others", "--exclude-standard", "-z", cwd=source)
    untracked_files = [[os.fsdecode(name), sha(source / os.fsdecode(name))]
                       for name in untracked.split(b"\0") if name and (source / os.fsdecode(name)).is_file()]
    identity = dict(format=1, source_commit=revision,
                    patch_sha256=hashlib.sha256(patch + canonical(untracked_files)).hexdigest(),
                    dirty=bool(patch or untracked_files), profile=args.profile,
                    binary_sha256=sha(binary), content_sha256=tree_digest(content),
                    source_binding="recorded source; caller must build this executable from this checkout before freezing")
    output.parent.mkdir(parents=True, exist_ok=True)
    output.mkdir()
    # An interrupted copy lacks identity.json and cannot be admitted by check/run.
    shutil.copy2(binary, output / "worldlab")
    shutil.copytree(content, output / "content", symlinks=True)
    if built_revision is not None:
        executable = subprocess.check_output([output / "worldlab", "policy-identity"], text=True, timeout=30).strip()
        if not re.fullmatch(r"[0-9a-f]{64}", executable):
            raise ValueError("invalid frozen executable digest")
        identity.update(source_binding="isolated-main-build", executable_blake3=executable, build=config)
        if baseline:
            probe = probe_pair(args, baseline, dict(identity, path=str(output)))
            if bundle(args.baseline) != baseline:
                raise ValueError("baseline changed during probe")
            identity.update(source_binding="isolated-candidate-build", baseline_sha256=hashlib.sha256(
                canonical(baseline)).hexdigest(), patch_sha256=args.patch_sha256, probe=probe)
        if (revision != built_revision or identity["dirty"] or main_revision() != (baseline or identity)["source_commit"]
                or git("rev-parse", "HEAD", cwd=source).decode().strip() != revision
                or git("status", "--porcelain", "--untracked-files=all", cwd=source)):
            raise ValueError("main or source changed during build")
    if sha(output / "worldlab") != identity["binary_sha256"] or tree_digest(output / "content") != identity["content_sha256"]:
        raise ValueError("inputs changed while freezing; discard this incomplete bundle and rebuild")
    atomic_json(output / "identity.json", identity)
    print(json.dumps(dict(bundle=str(output), **identity), indent=2))


def bundle(path):
    path = path.resolve(strict=True)
    identity = read_json(path / "identity.json")
    binary = path / "worldlab"
    if not isinstance(identity, dict) or identity.get("format") != 1 or identity.get("profile") not in ("iteration", "release", "instrumented"):
        raise ValueError(f"{path}: use bench.py freeze to record the bundle identity/profile")
    for key in ("source_commit", "patch_sha256", "binary_sha256", "content_sha256"):
        pattern = r"(?:[0-9a-f]{40}|[0-9a-f]{64})" if key == "source_commit" else r"[0-9a-f]{64}"
        if not isinstance(identity.get(key), str) or not re.fullmatch(pattern, identity[key]):
            raise ValueError(f"{path}: invalid {key}")
    if not binary.is_file() or binary.is_symlink() or not os.access(binary, os.X_OK):
        raise ValueError(f"{path}: worldlab must be an executable regular file")
    if sha(binary) != identity["binary_sha256"] or tree_digest(path / "content") != identity["content_sha256"]:
        raise ValueError(f"{path}: frozen executable/content changed")
    return dict(identity, path=str(path))


def check_control(identity):
    if (identity.get("source_binding") != "isolated-main-build" or identity.get("dirty") is not False
            or not re.fullmatch(r"[0-9a-f]{64}", identity.get("executable_blake3", ""))
            or identity["source_commit"] != main_revision()):
        raise ValueError("control requires a clean origin/main build made by bench.py freeze-main")
    return identity


def seeds(text):
    result = text.split(",")
    if any(not re.fullmatch(r"0|[1-9][0-9]*", item) or int(item) > 2 ** 64 - 1 for item in result):
        raise ValueError("seeds must be canonical comma-separated u64 decimal strings")
    if len(set(result)) != len(result) or len(result) > 20:
        raise ValueError("select 1..20 distinct seeds")
    return result


def positive(value):
    value = float(value)
    if not math.isfinite(value) or value <= 0:
        raise argparse.ArgumentTypeError("expected a finite positive number")
    return value


def selection(args):
    named = args.workload
    if not named:
        named = [name for name, item in WORKLOADS.items()
                 if (not args.area or item["area"] in args.area) and item["tier"] == "change"]
    if len(named) != len(set(named)) or any(name not in WORKLOADS for name in named):
        raise ValueError("workloads must be distinct names from bench.py list")
    chosen = []
    for name in named:
        item = WORKLOADS[name]
        if args.area and item["area"] not in args.area:
            continue
        if TIERS[item["tier"]] > TIERS[args.tier]:
            raise ValueError(f"{name} needs explicit --tier {item['tier']}; no automatic escalation")
        if item["tier"] == "full" and not args.workload:
            raise ValueError("Full requires an explicit --workload")
        chosen.append(dict(name=name, **item))
    if not chosen:
        raise ValueError("selection matches no workload; name one with --workload")
    return chosen


def make_plan(args):
    workloads = selection(args)
    if args.baseline is None or args.candidate is None:
        raise ValueError("paired screens require --baseline and --candidate frozen bundles")
    arms = {"baseline": bundle(args.baseline), "candidate": bundle(args.candidate)}
    if any(item["area"] == "balance" for item in workloads):
        if getattr(args, "resume", False):
            if stored_plan(args.output)["arms"] != arms:
                raise ValueError("resume bundles differ from admitted pair")
        else:
            check_control(arms["baseline"])
        candidate = arms["candidate"]
        if (candidate.get("source_binding") != "isolated-candidate-build" or not candidate.get("probe")
                or candidate.get("baseline_sha256") != hashlib.sha256(canonical(arms["baseline"])).hexdigest()):
            raise ValueError("balance requires freeze-candidate with this baseline and a positive policy probe")
    if arms["baseline"]["profile"] != arms["candidate"]["profile"]:
        raise ValueError("baseline and candidate profiles must match")
    if args.rounds < 1 or args.rounds > 20:
        raise ValueError("rounds must be 1..20")
    output = args.output.resolve()
    if any(output == Path(arm["path"]) or Path(arm["path"]) in output.parents for arm in arms.values()):
        raise ValueError("results cannot be written inside a frozen input bundle")
    jobs = []
    for item in workloads:
        selected = seeds(args.seeds) if args.seeds is not None else item["seeds"]
        if not selected:
            raise ValueError(f"{item['name']} needs explicit --seeds verified fresh and disjoint before launch")
        expected = {"confirm-frontier": 4, "ascent": 20}.get(item["name"])
        if expected and len(selected) != expected:
            raise ValueError(f"{item['name']} requires exactly {expected} declared seeds")
        for round_number in range(args.rounds):
            for seed_index, seed in enumerate(selected):
                # AB / BA order balances warmup and drift without concurrent worlds.
                order = ("baseline", "candidate") if (round_number + seed_index) % 2 == 0 else ("candidate", "baseline")
                for arm in order:
                    job_id = f"{item['name']}-r{round_number + 1}-s{seed}-{arm}"
                    content = str(Path(arms[arm]["path"]) / "content")
                    argv = [str(Path(arms[arm]["path"]) / "worldlab"), "batch",
                            "--screen" if args.full_screen else "--progression-screen",
                            "--content", content, "--battle-content", content, "--battle-text", content,
                            "--players", str(item["players"]), "--floors", str(item["floors"]),
                            "--day-cap", str(item["days"]), "--seeds", seed,
                            "--output", str(output / job_id / "batch")]
                    jobs.append(dict(id=job_id, workload=item["name"], arm=arm, seed=seed,
                                     round=round_number + 1, players=item["players"], floors=item["floors"],
                                     days=item["days"], timeout_seconds=args.timeout_seconds or item["timeout"],
                                     memory_bytes=int((args.memory_gib or item["memory_gib"]) * GIB), argv=argv))
    return dict(format=1, driver_sha256=sha(Path(__file__)), arms=arms, output=str(output), jobs=jobs,
                disk_reserve_bytes=int(args.disk_gib * GIB),
                excluded=[dict(name=name, reason="not selected") for name in WORKLOADS if name not in {item["name"] for item in workloads}],
                authority="D255 named local workloads; no balance promotion or final qualification from completion",
                provenance_limit="Balance requires isolated builds and a paired policy probe. Plain freeze relies on caller provenance.",
                freshness_limit="Holdout freshness is checked by the integrator against experiment history before launch")


def cgroup_paths():
    root = CGROUP_ROOT
    try:
        line = next(line for line in Path("/proc/self/cgroup").read_text().splitlines() if line.startswith("0::"))
        local = root / line[3:].lstrip("/")
        if local.is_dir() and (root == local or root in local.parents):
            return [local, *[path for path in local.parents if root == path or root in path.parents]]
    except (OSError, StopIteration):
        pass
    return []


def cgroup_memory_limit(path, name):
    try:
        limit = (path / name).read_text().strip()
    except FileNotFoundError:
        if path == CGROUP_ROOT:
            return None
        raise
    if limit == "max":
        return None
    return int(limit), int((path / "memory.current").read_text())


def host():
    evidence = dict(platform=sys.platform, logical_cpus=os.cpu_count(), load_average=list(os.getloadavg()),
                    cpu_limit=len(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else os.cpu_count(),
                    memory_limit_bytes=None, memory_available_bytes=None, swap_used_bytes=None,
                    cgroup_oom_kill=None, effective_memory_verified=False, telemetry_missing=[])
    try:
        mem = {line.split(":")[0]: int(line.split()[1]) * 1024 for line in Path("/proc/meminfo").read_text().splitlines()}
        evidence.update(memory_limit_bytes=mem["MemTotal"], memory_available_bytes=mem["MemAvailable"],
                        swap_used_bytes=mem["SwapTotal"] - mem["SwapFree"])
        # A host MemAvailable reading is not a container memory budget. Only mark
        # effective memory verified when the current v2 hierarchy can be read.
        # Other layouts need a separately verified available-capacity declaration.
        paths = cgroup_paths()
        evidence["effective_memory_verified"] = bool(paths)
        if paths and paths[0] != CGROUP_ROOT:
            try:
                int((paths[0] / "memory.current").read_text())
            except (OSError, ValueError):
                evidence["effective_memory_verified"] = False
        for path in paths:
            for limit_name in ("memory.max", "memory.high"):
                try:
                    limit = cgroup_memory_limit(path, limit_name)
                    if limit is not None:
                        maximum, current = limit
                        evidence["memory_limit_bytes"] = min(evidence["memory_limit_bytes"], maximum)
                        evidence["memory_available_bytes"] = min(evidence["memory_available_bytes"], max(0, maximum - current))
                except (OSError, ValueError):
                    if limit_name == "memory.max":
                        evidence["effective_memory_verified"] = False
            try:
                quota, period = (path / "cpu.max").read_text().split()
                if quota != "max":
                    evidence["cpu_limit"] = min(evidence["cpu_limit"], int(quota) / int(period))
                events = dict(line.split() for line in (path / "memory.events").read_text().splitlines())
                evidence["cgroup_oom_kill"] = max(evidence["cgroup_oom_kill"] or 0, int(events.get("oom_kill", 0)))
            except (OSError, ValueError, ZeroDivisionError):
                evidence["telemetry_missing"].append(f"cgroup CPU/OOM counters: {path}")
        if not evidence["effective_memory_verified"]:
            evidence["telemetry_missing"].append("effective cgroup memory (v2 unavailable or unreadable)")
        for name in ("cpu", "memory", "io"):
            try:
                evidence[f"{name}_pressure"] = Path(f"/proc/pressure/{name}").read_text().strip()
            except OSError:
                evidence["telemetry_missing"].append(f"{name} pressure")
    except (OSError, KeyError):
        evidence["telemetry_missing"].append("Linux/cgroup memory; supply --available-memory-gib on other hosts")
    return evidence


def preflight(plan, available_memory_gib=None):
    evidence = host()
    if not evidence.get("effective_memory_verified"):
        if not available_memory_gib:
            raise ValueError("effective memory accounting unavailable; verify this worker's available capacity, then declare --available-memory-gib (host RAM alone is insufficient)")
        declared = int(available_memory_gib * GIB)
        evidence["memory_available_bytes"] = min(evidence["memory_available_bytes"] or declared, declared)
        evidence["memory_limit_bytes"] = declared
        evidence["memory_source"] = "agent-declared verified available capacity; runtime samples owned RSS and any visible host memory, not an unreadable cgroup limit"
    limit = evidence["memory_limit_bytes"]
    available = evidence["memory_available_bytes"]
    reserve = max(job["memory_bytes"] for job in plan["jobs"])
    if limit is None or available is None:
        raise ValueError("cannot establish available memory; use a supported host or declare verified --available-memory-gib")
    capacity = max(0, available - math.ceil(limit * .2))
    if reserve > capacity:
        raise ValueError(f"selected worker reserves {reserve/GIB:g} GiB but capacity with 20 percent headroom is {capacity/GIB:.2f} GiB; choose smaller useful work or a suitably sized host")
    parent = Path(plan["output"])
    while not parent.exists():
        parent = parent.parent
    evidence["disk_free_bytes"] = shutil.disk_usage(parent).free
    if evidence["disk_free_bytes"] < plan["disk_reserve_bytes"]:
        raise ValueError("selected output lacks its declared disk reserve")
    return evidence


def integer(value, name, minimum=0):
    if type(value) is not int or value < minimum:
        raise ValueError(f"{name}: expected integer >= {minimum}")
    return value


def screen_metrics(argv: list[str]) -> Literal["full", "progression"]:
    if argv[1:3] == ["batch", "--screen"]:
        return "full"
    if argv[1:3] == ["batch", "--progression-screen"]:
        return "progression"
    raise ValueError("unknown native screen command in frozen plan")


def validate_row(path, job, stdout):
    rows = read_json(path)
    if not isinstance(rows, list) or len(rows) != 1 or not isinstance(rows[0], dict):
        raise ValueError("one-seed screen must return exactly one row")
    row = rows[0]
    if integer(row.get("seed"), "seed") != int(job["seed"]):
        raise ValueError("screen seed differs from selected seed")
    if "invariant_error" not in row or row["invariant_error"] is not None:
        raise ValueError(f"invariants missing or failed: {row.get('invariant_error')}")
    if not isinstance(row.get("final_hash"), str) or not re.fullmatch(r"[0-9a-f]{64}", row["final_hash"]):
        raise ValueError("missing final state hash")
    for key in ("elapsed_micros", "peak_state_bytes"):
        integer(row.get(key), key, 1)
    metrics = row.get("metrics")
    if not isinstance(metrics, dict) or not isinstance(metrics.get("values"), dict):
        raise ValueError("missing metrics")
    values = metrics["values"]
    if any(not isinstance(key, str) or type(value) is not int for key, value in values.items()):
        raise ValueError("metrics must contain integer observations")
    unavailable = metrics.get("unavailable")
    if not isinstance(unavailable, list) or any(not isinstance(key, str) for key in unavailable) or set(unavailable) & values.keys():
        raise ValueError("missing or conflicting metric availability")
    if screen_metrics(job["argv"]) == "progression":
        if values.get("screen.progression") != 1 or row.get("patterns") != []:
            raise ValueError("expected a progression screen without story recognition")
        skipped = {"story.recognition_micros", "narration.kept_fights", "narration.summaries_citing"}
        if not skipped.issubset(unavailable):
            raise ValueError("progression screen must mark story and narration metrics unavailable")
        expected = {f"clear_day.floor{floor}" for floor in range(1, job["floors"] + 1)}
        reported = {key for key in values.keys() | set(unavailable) if key.startswith("clear_day.floor")}
        if reported != expected or ("clear_day" not in values and "clear_day" not in unavailable):
            raise ValueError("progression screen clear-day availability disagrees with requested floors")
        if values.get("clear_day") != values.get("clear_day.floor1"):
            raise ValueError("clear_day must match the first floor")
    elif "screen.progression" in values:
        raise ValueError("unexpected progression row for a full screen")
    if integer(values.get("players"), "players", 1) != job["players"]:
        raise ValueError("wrong completed population")
    day = integer(values.get("day"), "day")
    deaths = integer(values.get("deaths"), "deaths")
    cleared = integer(values.get("floors_cleared"), "floors_cleared")
    integer(values.get("decision_count"), "decision_count", 1)
    if day > job["days"] or deaths > job["players"] or cleared > job["floors"]:
        raise ValueError("completed work exceeds requested bounds")
    clears = {int(key.removeprefix("clear_day.floor")): value for key, value in values.items()
              if re.fullmatch(r"clear_day\.floor[1-9][0-9]*", key)}
    if len(clears) != cleared or any(floor > job["floors"] or value < 0 or value > day for floor, value in clears.items()):
        raise ValueError("clear count/days disagree with completed work")
    # Screen JSON has no end_reason. Bind its native completion line to the row;
    # an early terminal death/clear is a valid observed outcome, not a timeout.
    lines = [line for line in stdout.read_text().splitlines() if line.startswith(f"seed {job['seed']}: day ")]
    prefix = f"seed {job['seed']}: day {day} "
    suffix = f" ({row['elapsed_micros']//1000} ms)"
    if len(lines) != 1 or not lines[0].startswith(prefix) or not lines[0].endswith(suffix):
        raise ValueError("native completion line does not match metrics")
    reason = lines[0][len(prefix):-len(suffix)]
    if reason == "AllDead":
        if deaths != job["players"]:
            raise ValueError("AllDead disagrees with observed deaths")
    elif re.fullmatch(r"FloorCleared \{ boss: BossId\([0-9]+\) \}", reason):
        if cleared != job["floors"]:
            raise ValueError("FloorCleared disagrees with requested floor clears")
    elif reason == "day cap":
        if day != job["days"]:
            raise ValueError(f"incomplete horizon: day {day}/{job['days']}")
    elif reason != "Stalled":
        raise ValueError(f"unrecognized native terminal reason: {reason}")
    # Native Stalled can precede the cap: this is a completed nonclear, not an
    # infrastructure failure. Keep the outcome visible alongside timing ratios.
    row["observed_end_reason"] = reason
    return row


def process_group_rss(pgid):
    if sys.platform != "linux":
        return None
    total = 0
    for entry in Path("/proc").iterdir():
        if not entry.name.isdigit():
            continue
        try:
            fields = (entry / "stat").read_text().rsplit(")", 1)[1].split()
            if int(fields[2]) == pgid:
                total += int((entry / "statm").read_text().split()[1]) * os.sysconf("SC_PAGE_SIZE")
        except (OSError, ValueError, IndexError):
            pass
    return total


def stop_group(process):
    for sig in (signal.SIGTERM, signal.SIGKILL):
        try:
            os.killpg(process.pid, sig)
        except ProcessLookupError:
            break
        try:
            process.wait(timeout=1)
        except subprocess.TimeoutExpired:
            pass
    process.wait()


@contextlib.contextmanager
def interruptions():
    received = False

    def stop(signum, _frame):
        nonlocal received
        if not received:
            received = True
            raise InterruptedError(f"received {signal.Signals(signum).name}")

    # Ignore repeat termination while the first exception records evidence and
    # reaps this invocation's child group. SIGKILL cannot be handled by a process.
    previous = {sig: signal.signal(sig, stop) for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)}
    try:
        yield
    finally:
        for sig, handler in previous.items():
            signal.signal(sig, handler)


@contextlib.contextmanager
def lease():
    common = Path(os.fsdecode(git("rev-parse", "--path-format=absolute", "--git-common-dir").rstrip(b"\n")))
    directory = common.parent / ".work/gates"
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / "performance.lock"
    if path.is_symlink() or directory.is_symlink():
        raise ValueError("performance lease must be a real file/directory")
    with path.open("a+") as stream:
        try:
            fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error:
            raise ValueError("performance lease is busy; continue independent correctness/analysis work") from error
        try:
            stream.seek(0)
            stream.truncate()
            stream.write(json.dumps(dict(owner="aincrad2-bench", pid=os.getpid(), acquired_unix_millis=int(time.time()*1000))) + "\n")
            stream.flush()
            os.fsync(stream.fileno())
            yield stream.fileno()
        finally:
            fcntl.flock(stream, fcntl.LOCK_UN)


def execute(job, directory, before, disk_reserve, lease_fd):
    directory.mkdir()
    started = time.monotonic()
    result = dict(id=job["id"], status="incomplete", argv=job["argv"], host_before=before,
                  process_tree_sampled_rss_max_bytes=None,
                  memory_scope="sampled sum of process-group RSS; may miss peaks/double-count shared pages",
                  timing_validity="diagnostic wall time; paired comparisons need matching work/profile and host review")
    atomic_json(directory / "result.json", result)
    process = None
    reason = None
    try:
        with (directory / "stdout.log").open("wb") as out, (directory / "stderr.log").open("wb") as err:
            process = subprocess.Popen(job["argv"], cwd=Path(job["argv"][0]).parent,
                                       env={**os.environ, "A2_WORKERS": "1"}, stdin=subprocess.DEVNULL,
                                       stdout=out, stderr=err, start_new_session=True, pass_fds=(lease_fd,))
            # If the wrapper is killed without cleanup, the world retains the lock
            # until it exits. Persist ownership for a later agent's recovery check.
            result.update(pid=process.pid, process_group=process.pid, started_unix_millis=int(time.time()*1000))
            atomic_json(directory / "result.json", result)
            while process.poll() is None:
                current = host()
                rss = process_group_rss(process.pid)
                if rss is not None:
                    result["process_tree_sampled_rss_max_bytes"] = max(result["process_tree_sampled_rss_max_bytes"] or 0, rss)
                if time.monotonic() - started > job["timeout_seconds"]:
                    reason = "timeout"
                elif rss is not None and rss > job["memory_bytes"]:
                    reason = "worker memory reservation exceeded"
                elif current["memory_limit_bytes"] and current["memory_available_bytes"] < .2 * current["memory_limit_bytes"]:
                    reason = "effective host/cgroup memory crossed 80 percent"
                elif current["swap_used_bytes"] is not None and current["swap_used_bytes"] > (before["swap_used_bytes"] or 0):
                    reason = "swap grew"
                elif current["cgroup_oom_kill"] is not None and current["cgroup_oom_kill"] > (before["cgroup_oom_kill"] or 0):
                    reason = "cgroup OOM kill observed"
                elif shutil.disk_usage(directory).free < disk_reserve:
                    reason = "disk reserve exhausted"
                elif out.tell() + err.tell() > 64 * 1024 ** 2:
                    reason = "per-slot log budget exceeded"
                if reason:
                    break
                time.sleep(.1)
            if reason:
                stop_group(process)
            exit_code = process.wait()
            result["exit_code"] = exit_code
            if not reason and exit_code != 0:
                reason = f"worldlab exited {exit_code}"
            if not reason:
                validate_row(directory / "batch/metrics.json", job, directory / "stdout.log")
                result.update(status="complete", metrics_sha256=sha(directory / "batch/metrics.json"),
                              stdout_sha256=sha(directory / "stdout.log"))
    except BaseException as error:
        if process is not None:
            stop_group(process)
        reason = f"{type(error).__name__}: {error}"
        if isinstance(error, (KeyboardInterrupt, SystemExit, InterruptedError)):
            result["interrupted"] = True
    finally:
        # Reap descendants even if the direct child exited first.
        if process is not None:
            stop_group(process)
        result.update(wall_seconds=time.monotonic() - started, host_after=host(), reason=reason)
        if reason:
            result["status"] = "incomplete"
        atomic_json(directory / "result.json", result)
    return result


def completed(root, job):
    directory = root / job["id"]
    record = read_json(directory / "result.json")
    if not isinstance(record, dict) or record.get("id") != job["id"] or record.get("argv") != job["argv"] or record.get("status") != "complete" or record.get("exit_code") != 0:
        raise ValueError(f"{job['id']}: incomplete slot; inspect logs, repair the cause, then explicitly retry it or start a new experiment")
    if type(record.get("wall_seconds")) not in (int, float) or not math.isfinite(record["wall_seconds"]) or record["wall_seconds"] <= 0:
        raise ValueError(f"{job['id']}: missing/invalid observed wall duration")
    if record.get("metrics_sha256") != sha(directory / "batch/metrics.json") or record.get("stdout_sha256") != sha(directory / "stdout.log"):
        raise ValueError(f"{job['id']}: completed output changed")
    return validate_row(directory / "batch/metrics.json", job, directory / "stdout.log"), record


def summary(plan):
    root = Path(plan["output"])
    modes = {screen_metrics(job["argv"]) for job in plan["jobs"]}
    if len(modes) != 1:
        raise ValueError("paired jobs must use the same screen metrics")
    mode = modes.pop()
    observations, issues, pending = {}, [], []
    for job in plan["jobs"]:
        if not (root / job["id"]).exists():
            pending.append(job["id"])
            continue
        try:
            row, record = completed(root, job)
            observations[(job["workload"], job["round"], job["seed"], job["arm"])] = (row, record)
        except (ValueError, OSError) as error:
            issues.append(dict(id=job["id"], reason=str(error)))
    pairs = []
    for workload, round_number, seed in sorted({key[:3] for key in observations}):
        baseline = observations.get((workload, round_number, seed, "baseline"))
        candidate = observations.get((workload, round_number, seed, "candidate"))
        if not baseline or not candidate:
            continue
        a, ar = baseline
        b, br = candidate
        names = {"deaths", "floors_cleared", "decision_count", "day"} | {
            key for key in a["metrics"]["values"].keys() | b["metrics"]["values"].keys() if key.startswith("clear_day.floor")}
        if mode == "progression":
            names.update(key for key in a["metrics"]["unavailable"] if key.startswith("clear_day.floor"))
        effects = {key: b["metrics"]["values"][key] - a["metrics"]["values"][key]
                   if key in a["metrics"]["values"] and key in b["metrics"]["values"] else None for key in sorted(names)}
        pairs.append(dict(workload=workload, round=round_number, seed=seed, candidate_minus_baseline=effects,
                          baseline_end_reason=a["observed_end_reason"], candidate_end_reason=b["observed_end_reason"],
                          timing_comparable=a["observed_end_reason"] == b["observed_end_reason"] and all(
                              a["metrics"]["values"][key] == b["metrics"]["values"][key]
                              for key in ("players", "day", "deaths", "floors_cleared", "decision_count")),
                          baseline_clear_days={k: v for k, v in a["metrics"]["values"].items() if k.startswith("clear_day.floor")},
                          candidate_clear_days={k: v for k, v in b["metrics"]["values"].items() if k.startswith("clear_day.floor")},
                          simulation_time_ratio=b["elapsed_micros"] / a["elapsed_micros"],
                          owned_state_bound_ratio=b["peak_state_bytes"] / a["peak_state_bytes"],
                          wall_ratio=br["wall_seconds"] / ar["wall_seconds"]))
    attempts = []
    for path in sorted((root / "attempts").glob("*/*/retry.json")):
        attempts.append(dict(slot=path.parent.parent.name, attempt=path.parent.name,
                             diagnosis=read_json(path), result=str(path.parent / "result.json")))
    return dict(format=1, screen_metrics=mode, status="complete" if len(observations) == len(plan["jobs"]) and not issues else "incomplete",
                requested_slots=len(plan["jobs"]), completed_slots=len(observations), requested_pairs=len(plan["jobs"]) // 2,
                valid_pairs=len(pairs), pending=pending, issues=issues, attempts=attempts, pairs=pairs, excluded=plan["excluded"],
                balance="not-evaluated: apply predeclared local effect, D249, earlier-stage guardrails and fresh confirmation",
                performance="not-qualified: ratios are observations; different terminal outcomes/work are not speedups, even matching counters need spread, instrumentation and host review",
                memory="owned-state bound excludes chronicle/allocator; process-group RSS is sampled, not a strict peak")


def run(plan, args):
    root = Path(plan["output"])
    retry = set(args.retry_incomplete or [])
    if retry and (not args.resume or not args.retry_reason or not args.retry_reason.strip()):
        raise ValueError("retry requires --resume and --retry-reason describing the diagnosed cause/correction")
    if retry - {job["id"] for job in plan["jobs"]}:
        raise ValueError("retry names an unselected slot")
    with lease() as lease_fd:
        if args.resume:
            if stored_plan(root) != plan:
                raise ValueError("resume inputs/driver differ from frozen plan; start a new output")
        else:
            root.mkdir(parents=True, exist_ok=False)
            atomic_json(root / "plan.json", plan)
            (root / "request.sha256").write_text(hashlib.sha256(canonical(plan)).hexdigest() + "\n")
        ran = 0
        for job in plan["jobs"]:
            if args.max_slots is not None and ran >= args.max_slots:
                break
            if (root / job["id"]).exists():
                try:
                    completed(root, job)
                except (ValueError, OSError):
                    if job["id"] not in retry:
                        # Preserve the failed slot; independent pending work may still finish.
                        continue
                    archive = root / "attempts" / job["id"]
                    archive.mkdir(parents=True, exist_ok=True)
                    destination = archive / str(len(list(archive.iterdir())) + 1)
                    (root / job["id"]).rename(destination)
                    atomic_json(destination / "retry.json", dict(reason=args.retry_reason, retried_at=time.time()))
                else:
                    if job["id"] in retry:
                        raise ValueError("completed slots are never retried or counted as fresh samples")
                    continue
            before = preflight(plan, args.available_memory_gib)
            # Inputs cannot drift between accepted measurements on a busy shared checkout.
            if any(bundle(Path(arm["path"])) != arm for arm in plan["arms"].values()):
                raise ValueError("frozen bundle identity changed")
            record = execute(job, root / job["id"], before, plan["disk_reserve_bytes"], lease_fd)
            if record["status"] == "complete":
                try:
                    if any(bundle(Path(arm["path"])) != arm for arm in plan["arms"].values()):
                        raise ValueError("bundle identity changed during execution")
                except (ValueError, OSError) as error:
                    record.update(status="incomplete", reason=str(error))
                    atomic_json(root / job["id"] / "result.json", record)
            ran += 1
            atomic_json(root / "summary.json", summary(plan))
            print(f"{job['id']}: {record['status']} ({record['wall_seconds']:.3f}s)", file=sys.stderr)
            if record["status"] != "complete":
                break
        report = summary(plan)
        atomic_json(root / "summary.json", report)
    print(json.dumps(report, indent=2))
    return 0 if report["status"] == "complete" else 2


def stored_plan(root):
    plan = read_json(root / "plan.json")
    if (root / "request.sha256").read_text().strip() != hashlib.sha256(canonical(plan)).hexdigest():
        raise ValueError("saved selection changed or is corrupt")
    if not isinstance(plan, dict) or plan.get("format") != 1 or not plan.get("jobs") or Path(plan["output"]).resolve() != root.resolve():
        raise ValueError("saved selection is empty or belongs to another output")
    return plan


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("list", help="list workloads, tiers, estimated costs and requirements")
    freeze_parser = commands.add_parser("freeze", help="copy a built executable and complete content into a new bundle")
    freeze_parser.add_argument("--binary", type=Path, required=True)
    freeze_parser.add_argument("--content", type=Path, default=ROOT / "content")
    freeze_parser.add_argument("--source-root", type=Path, default=ROOT)
    freeze_parser.add_argument("--profile", choices=("iteration", "release", "instrumented"), required=True)
    freeze_parser.add_argument("--output", type=Path, required=True)
    control_parser = commands.add_parser("freeze-main", help="build and freeze a clean origin/main control")
    control_parser.add_argument("--source-root", type=Path, default=ROOT)
    control_parser.add_argument("--profile", choices=("iteration", "release"), required=True)
    control_parser.add_argument("--output", type=Path, required=True)
    candidate = commands.add_parser("freeze-candidate", help="build a committed policy patch and verify both frozen turns",
        epilog="Example: bench.py freeze-candidate --baseline base --patch-sha256 SHA --corpus rows.json "
               "--release run/release --probe turns.json --output candidate")
    candidate.add_argument("--source-root", type=Path, default=ROOT, help="clean candidate checkout")
    candidate.add_argument("--baseline", type=Path, required=True, help="freeze-main bundle")
    candidate.add_argument("--patch-sha256", required=True, help="reviewed git diff --binary from baseline to HEAD")
    candidate.add_argument("--corpus", type=Path, required=True, help="policy-eval decision corpus")
    candidate.add_argument("--release", type=Path, required=True, help="corpus source release")
    candidate.add_argument("--probe", type=Path, required=True, help="JSON with player, minute, baseline and candidate Turns")
    candidate.add_argument("--output", type=Path, required=True, help="new candidate bundle directory")
    commands.add_parser("check-control", help="verify current main and the frozen control hashes").add_argument("bundle", type=Path)
    status_parser = commands.add_parser("status", help="revalidate saved outputs without running anything")
    status_parser.add_argument("--output", type=Path, required=True)
    for name in ("plan", "check", "run"):
        sub = commands.add_parser(name)
        sub.add_argument("--workload", action="append", help="exact name; repeat for multiple workloads")
        sub.add_argument("--area", action="append", choices=("simulation", "balance"))
        sub.add_argument("--tier", choices=tuple(TIERS), default="change")
        sub.add_argument("--baseline", type=Path)
        sub.add_argument("--candidate", type=Path)
        sub.add_argument("--full-screen", action="store_true", help="collect full metrics including stories and narration instead of the progression subset")
        sub.add_argument("--seeds")
        sub.add_argument("--rounds", type=int, default=1)
        sub.add_argument("--timeout-seconds", type=positive)
        sub.add_argument("--memory-gib", type=positive, help="override the reservation only with a measured smaller peak")
        sub.add_argument("--disk-gib", type=positive, default=1)
        sub.add_argument("--available-memory-gib", type=positive, help="independently verified available capacity when effective host/cgroup memory is unreadable")
        sub.add_argument("--output", type=Path, default=ROOT / ".work/bench" / time.strftime("%Y%m%d-%H%M%S"))
        if name == "run":
            sub.add_argument("--dry-run", action="store_true", help="same side-effect-free output as plan")
            sub.add_argument("--resume", action="store_true")
            sub.add_argument("--max-slots", type=int, help="checkpoint after at most this many new arm/seed executions")
            sub.add_argument("--retry-incomplete", action="append", metavar="SLOT", help="retry one named incomplete slot after diagnosing its cause; retains the original attempt")
            sub.add_argument("--retry-reason", help="cause and correction for explicitly requested retries")
    args = parser.parse_args(argv)
    try:
        if args.command == "list":
            print(json.dumps(dict(workloads=WORKLOADS, edit="python3 -B -m unittest discover -s experiments -p test_bench.py",
                                  estimates="RAM/time reservations are estimated ceilings, not observed costs", requirements="Python 3.11+, Git, Unix; matching frozen worldlab/content bundles for selected simulation workloads"), indent=2))
            return 0
        if args.command == "freeze":
            freeze(args)
            return 0
        if args.command in ("freeze-main", "freeze-candidate"):
            freeze_build(args)
            return 0
        if args.command == "check-control":
            print(json.dumps(check_control(bundle(args.bundle)), indent=2))
            return 0
        if args.command == "status":
            plan = stored_plan(args.output)
            report = summary(plan)
            print(json.dumps(report, indent=2))
            return 0 if report["status"] == "complete" else 2
        plan = make_plan(args)
        if args.command == "plan" or getattr(args, "dry_run", False):
            print(json.dumps(dict(plan=plan, estimated_max_seconds=sum(job["timeout_seconds"] for job in plan["jobs"])), indent=2))
            return 0
        evidence = preflight(plan, args.available_memory_gib)
        if args.command == "check":
            print(json.dumps(dict(status="ready", host=evidence, selected_slots=len(plan["jobs"]), excluded=plan["excluded"]), indent=2))
            return 0
        if args.max_slots is not None and args.max_slots < 1:
            raise ValueError("max-slots must be positive")
        with interruptions():
            return run(plan, args)
    except (ValueError, OSError, subprocess.SubprocessError, KeyError, TypeError) as error:
        print(f"bench: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
