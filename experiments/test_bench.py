"""Exercise the paired-screen CLI with isolated frozen inputs and real child processes.

The fixture executable implements worldlab's native batch screen arguments and
output boundary. It does not simulate balance or qualify a worldlab build.
"""
import contextlib
import hashlib
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

import bench


FAKE_WORLDLAB = r'''
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

if sys.argv[1] in ("policy-identity", "policy-eval"):
    identity = hashlib.sha256(Path(__file__).read_bytes()).hexdigest()
    if sys.argv[1] == "policy-identity":
        print(identity)
    else:
        changed = POLICY == "accept"
        change = [{"action":"wait"}, {"action":"accept"}] if changed else None
        print(json.dumps(dict(evaluator_executable=identity,
                              decisions=[dict(player=8, minute=40, changed=changed, change=change)])))
    raise SystemExit(0)

parser = argparse.ArgumentParser()
parser.add_argument("command", choices=["batch"])
screen = parser.add_mutually_exclusive_group(required=True)
screen.add_argument("--screen", action="store_true")
screen.add_argument("--progression-screen", action="store_true")
for name in ("content", "battle-content", "battle-text", "players", "floors", "day-cap", "seeds", "output"):
    parser.add_argument("--" + name, required=True)
args = parser.parse_args()
with Path(os.environ["A2_TEST_INVOCATIONS"]).open("a") as stream:
    stream.write(json.dumps({"argv": sys.argv[1:], "workers": os.environ.get("A2_WORKERS")}) + "\n")
configuration = json.loads((Path(args.content) / "fixture.json").read_text())
mode = configuration.get("mode", "day-cap")
output = Path(args.output)
output.mkdir(parents=True, exist_ok=False)
(output / "worker.pid").write_text(str(os.getpid()))
if mode == "transient-failure":
    calls = [json.loads(line)["argv"] for line in Path(os.environ["A2_TEST_INVOCATIONS"]).read_text().splitlines()]
    if calls.count(sys.argv[1:]) == 1:
        raise SystemExit(17)
if mode in ("timeout", "leftover-child"):
    child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
    (output / "child.pid").write_text(str(child.pid))
    if mode == "timeout":
        time.sleep(60)
        raise SystemExit(99)
seed, players, floors, cap = map(int, (args.seeds, args.players, args.floors, args.day_cap))
day, deaths, cleared, reason = cap, 0, 0, "day cap"
if mode in ("all-dead", "floor-cleared", "early-nonterminal", "stalled"):
    day = cap - 1
if mode == "all-dead":
    deaths, reason = players, "AllDead"
elif mode == "floor-cleared":
    cleared, reason = floors, "FloorCleared { boss: BossId(0) }"
elif mode == "contradictory-death":
    reason = "AllDead"
elif mode in ("stalled", "cap-stalled"):
    reason = "Stalled"
elif mode == "unknown-reason":
    reason = "Interrupted"
values = {"players": players, "day": day, "deaths": deaths,
          "floors_cleared": cleared, "decision_count": 100 + seed}
values.update({f"clear_day.floor{floor}": day for floor in range(1, cleared + 1)})
row = {"seed": seed, "invariant_error": None,
       "final_hash": hashlib.sha256(str(seed).encode()).hexdigest(),
       "elapsed_micros": configuration.get("elapsed_micros", 200000),
       "peak_state_bytes": configuration.get("peak_state_bytes", 2048),
       "patterns": [], "metrics": {"values": values, "unavailable": []}}
if args.progression_screen:
    values["screen.progression"] = 1
    missing = row["metrics"]["unavailable"]
    missing.extend(["story.recognition_micros", "narration.kept_fights", "narration.summaries_citing"])
    missing.extend(f"clear_day.floor{floor}" for floor in range(cleared + 1, floors + 1))
    if cleared:
        values["clear_day"] = day
    else:
        missing.append("clear_day")
    if mode == "missing-screen-marker":
        values.pop("screen.progression")
    elif mode == "story-in-progression":
        row["patterns"].append("recognized")
    elif mode == "missing-narration-availability":
        missing.remove("narration.kept_fights")
    elif mode == "missing-clear-availability":
        missing.remove("clear_day.floor1")
    elif mode == "false-first-clear":
        missing.remove("clear_day")
        values["clear_day"] = 0
elif mode == "progression-in-full":
    values["screen.progression"] = 1
if mode == "wrong-seed":
    row["seed"] = seed + 1
elif mode == "missing-invariant":
    row.pop("invariant_error")
elif mode == "failed-invariant":
    row["invariant_error"] = "population accounting broke"
elif mode == "missing-required-metric":
    values.pop("decision_count")
    row["metrics"]["unavailable"].append("decision_count")
elif mode == "contradictory-availability":
    row["metrics"]["unavailable"].append("deaths")
text = json.dumps([row])
if mode == "empty-rows":
    text = "[]"
elif mode == "duplicate-rows":
    text = json.dumps([row, row])
elif mode == "corrupt-json":
    text = "["
elif mode == "duplicate-json-key":
    text = text.replace('"seed": 1', '"seed": 1, "seed": 1', 1)
(output / "metrics.json").write_text(text)
(output / "metrics.csv").write_text("seed,day\n" + f"{seed},{day}\n")
if mode == "mutated-input":
    (Path(args.content) / "world.kdl").write_text("changed after the process started\n")
reported_day = day + 1 if mode == "wrong-completion-line" else day
print(f"seed {seed}: day {reported_day} {reason} ({row['elapsed_micros'] // 1000} ms)", flush=True)
'''


class CgroupMemoryTests(unittest.TestCase):
    def host(self, paths, entries):
        def read_text(path):
            if path == Path("/proc/meminfo"):
                return "MemTotal: 33554432 kB\nMemAvailable: 31457280 kB\nSwapTotal: 0 kB\nSwapFree: 0 kB\n"
            value = entries.get(path)
            if isinstance(value, OSError):
                raise value
            if value is None:
                raise FileNotFoundError(path)
            return value

        with mock.patch.object(bench, "cgroup_paths", return_value=paths), \
                mock.patch.object(Path, "read_text", autospec=True, side_effect=read_text):
            return bench.host()

    def test_missing_root_memory_controls_do_not_hide_ancestor_limit(self):
        root = bench.CGROUP_ROOT
        parent, leaf = root / "parent", root / "parent" / "leaf"
        entries = {leaf / "memory.max": "max", leaf / "memory.current": "0",
                   parent / "memory.max": str(8 * bench.GIB), parent / "memory.current": str(2 * bench.GIB)}
        report = self.host([leaf, parent, root], entries)
        self.assertTrue(report["effective_memory_verified"])
        self.assertEqual(report["memory_limit_bytes"], 8 * bench.GIB)
        self.assertEqual(report["memory_available_bytes"], 6 * bench.GIB)

    def test_process_at_unlimited_root_uses_host_memory(self):
        report = self.host([bench.CGROUP_ROOT], {})
        self.assertTrue(report["effective_memory_verified"])
        self.assertEqual(report["memory_limit_bytes"], 32 * bench.GIB)
        self.assertEqual(report["memory_available_bytes"], 30 * bench.GIB)

    def test_unverified_memory_controls_still_fail_closed(self):
        root = bench.CGROUP_ROOT
        parent, leaf = root / "parent", root / "parent" / "leaf"
        entries = {leaf / "memory.max": "max", leaf / "memory.current": "0"}
        cases = (
            ([], {}),
            ([leaf, parent, root], entries),
            ([root], {root / "memory.max": PermissionError()}),
            ([root], {root / "memory.max": str(8 * bench.GIB)}),
        )
        for paths, files in cases:
            with self.subTest(paths=paths, files=files):
                report = self.host(paths, files)
                self.assertFalse(report["effective_memory_verified"])
                self.assertIn("effective cgroup memory (v2 unavailable or unreadable)", report["telemetry_missing"])


class BenchBoundaryTests(unittest.TestCase):
    def setUp(self):
        scratch = Path(bench.__file__).resolve().parents[1] / ".work" / "tmp"
        scratch.mkdir(parents=True, exist_ok=True)
        self.temporary = tempfile.TemporaryDirectory(prefix="bench-boundary-", dir=scratch)
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name).resolve()
        self.source = self.root / "source"
        (self.source / "experiments").mkdir(parents=True)
        driver_path = self.source / "experiments" / "bench.py"
        shutil.copyfile(bench.__file__, driver_path)
        self.binary = self.source / "fixture-worldlab"
        self.binary.write_text(f"#!{sys.executable}\n" + FAKE_WORLDLAB)
        self.binary.chmod(0o755)
        subprocess.run(["git", "init", "--quiet", str(self.source)], check=True, capture_output=True)
        subprocess.run(["git", "add", "."], cwd=self.source, check=True, capture_output=True)
        subprocess.run(["git", "-c", "user.name=Bench test", "-c", "user.email=bench-test@example.invalid",
                        "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null",
                        "commit", "--quiet", "-m", "isolated test source"],
                       cwd=self.source, check=True, capture_output=True)
        spec = importlib.util.spec_from_file_location("isolated_bench_driver", driver_path)
        self.driver = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.driver)
        self.invocations = self.root / "invocations.jsonl"
        self.host = dict(platform=sys.platform, logical_cpus=2, cpu_limit=2,
                         load_average=[0, 0, 0], memory_limit_bytes=4 * 1024 ** 3,
                         memory_available_bytes=3 * 1024 ** 3, swap_used_bytes=0,
                         cgroup_oom_kill=0, effective_memory_verified=True, telemetry_missing=[])
        self.baseline = self.freeze("baseline", elapsed_micros=200000, peak_state_bytes=2048)
        self.candidate = self.freeze("candidate", elapsed_micros=100000, peak_state_bytes=1024)

    def invoke(self, argv):
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr), \
                mock.patch.object(self.driver, "host", side_effect=lambda: dict(self.host)), \
                mock.patch.dict(os.environ, {"A2_TEST_INVOCATIONS": str(self.invocations)}):
            status = self.driver.main(argv)
        output = stdout.getvalue()
        return status, json.loads(output) if output else None, stderr.getvalue()

    def freeze(self, name, **configuration):
        content = self.source / name
        content.mkdir()
        (content / "world.kdl").write_text("// native-output fixture; not real simulation content\n")
        (content / "fixture.json").write_text(json.dumps(configuration))
        output = self.root / "bundles" / name
        status, report, error = self.invoke([
            "freeze", "--source-root", str(self.source), "--binary", str(self.binary),
            "--content", str(content), "--profile", "iteration", "--output", str(output),
        ])
        self.assertEqual(status, 0, error)
        self.assertEqual(report["bundle"], str(output))
        return output

    def arguments(self, command, output, baseline=None, candidate=None):
        return [command, "--workload", "smoke", "--baseline", str(baseline or self.baseline),
                "--candidate", str(candidate or self.candidate), "--seeds", "1,2",
                "--memory-gib", ".125", "--disk-gib", ".001",
                "--timeout-seconds", "5", "--output", str(output)]

    def calls(self):
        return [json.loads(line) for line in self.invocations.read_text().splitlines()] if self.invocations.exists() else []

    def test_balance_plan_rejects_a_plain_frozen_bundle_as_control(self):
        command = self.arguments("plan", self.root / "unbound")
        command[2] = "frontier"
        status, _, error = self.invoke(command + ["--tier", "scenario"])
        self.assertEqual(status, 2)
        self.assertIn("control requires a clean origin/main build", error)

    def test_balance_rejects_stale_executable_frozen_beside_candidate_source(self):
        (self.source / "policy.rs").write_text("changed policy")
        stale = self.freeze("stale")
        self.assertEqual(bench.bundle(stale)["binary_sha256"], bench.bundle(self.baseline)["binary_sha256"])
        self.assertNotEqual(bench.bundle(stale)["patch_sha256"], bench.bundle(self.baseline)["patch_sha256"])
        command = self.arguments("plan", self.root / "stale-plan", candidate=stale)
        command[2] = "frontier"
        with mock.patch.object(self.driver, "check_control"):
            status, _, error = self.invoke(command + ["--tier", "scenario"])
        self.assertEqual(status, 2)
        self.assertIn("freeze-candidate", error)

    def test_control_rejects_a_different_main_revision(self):
        frozen = dict(source_commit="previous", source_binding="isolated-main-build",
                      executable_blake3="0" * 64, dirty=False)
        with mock.patch.object(bench, "main_revision", return_value="current"):
            with self.assertRaisesRegex(ValueError, "control requires a clean origin/main build"):
                bench.check_control(frozen)
            self.assertEqual(bench.check_control(dict(frozen, source_commit="current"))["source_commit"], "current")

    def test_isolated_pair_requires_exact_turns_and_resumes_after_fetch(self):
        tools = self.root / "tools"
        tools.mkdir()
        compiler = tools / "cargo"
        compiler.write_text(f"#!{sys.executable}\n" + r'''
from pathlib import Path
import sys
if sys.argv[1] == "build":
    target = Path(sys.argv[sys.argv.index("--target-dir") + 1])
    assert not list(target.iterdir())
    binary = target / "x86_64-unknown-linux-musl/iteration/worldlab"
    binary.parent.mkdir(parents=True)
    source = Path("fixture-worldlab").read_text()
    binary.write_text(source.replace("import argparse", f"POLICY = {Path('policy').read_text()!r}\nimport argparse"))
    binary.chmod(0o755)
else:
    print("fixture compiler")
''')
        compiler.chmod(0o755)
        (tools / "rustc").symlink_to(compiler)
        environment = mock.patch.dict(os.environ, {"PATH": str(tools) + os.pathsep + os.environ["PATH"],
                                                  "CARGO_BUILD_TARGET": "x86_64-unknown-linux-musl"})
        environment.start()
        self.addCleanup(environment.stop)

        def commit(policy: str) -> str:
            (self.source / "policy").write_text(policy)
            self.driver.git("add", ".")
            self.driver.git("-c", "user.name=Bench test", "-c", "user.email=bench-test@example.invalid",
                            "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", "commit", "-qm", policy)
            return self.driver.git("rev-parse", "HEAD").decode().strip()

        (self.source / ".gitignore").write_text("/.work/\n")
        shutil.copytree(self.source / "baseline", self.source / "content")
        revision = commit("wait")
        self.driver.git("update-ref", "refs/remotes/origin/main", revision)
        baseline = self.root / "main"
        status, _, error = self.invoke(["freeze-main", "--profile", "iteration", "--output", str(baseline)])
        self.assertEqual(status, 0, error)
        probe = self.root / "probe.json"
        probe.write_text(json.dumps(dict(player=8, minute=40, baseline=dict(action="wait"), candidate=dict(action="accept"))))
        candidate = self.root / "patched"
        command = ["freeze-candidate", "--baseline", str(baseline), "--corpus", str(probe),
                   "--release", str(self.source), "--probe", str(probe), "--patch-sha256"]
        commit("different binary, same turn")
        self.assertIn("declared nonempty patch", self.invoke(command + ["0"*64, "--output", str(candidate)])[2])

        def build(output: Path) -> subprocess.CompletedProcess[str]:
            patch = self.driver.git("diff", "--binary", revision, "HEAD")
            return subprocess.run([sys.executable, "-B", self.driver.__file__, *command,
                                   hashlib.sha256(patch).hexdigest(), "--output", output],
                                  capture_output=True, text=True, timeout=15)

        stale = self.root / "stale"
        failed = build(stale)
        self.assertEqual(failed.returncode, 2)
        self.assertIn("expected turn change", failed.stderr)
        self.assertFalse((stale / "identity.json").exists())
        new = commit("accept")
        built = build(candidate)
        self.assertEqual(built.returncode, 0, built.stderr)
        self.assertEqual(json.loads(built.stdout)["probe"]["candidate"], {"action": "accept"})
        run = self.arguments("run", self.root / "balance", baseline, candidate) + ["--tier", "scenario"]
        run[2] = "frontier"
        self.assertIn("plan.json", self.invoke(run + ["--resume"])[2])
        status, _, error = self.invoke(run + ["--max-slots", "1"])
        self.assertEqual(status, 2, error)
        self.driver.git("update-ref", "refs/remotes/origin/main", new)
        self.assertIn("clean origin/main", self.invoke(["plan", *run[1:]])[2])
        status, report, error = self.invoke(run + ["--resume"])
        self.assertEqual(status, 0, error)
        self.assertEqual(report["status"], "complete")

    def test_native_pairs_checkpoint_and_resume_without_repeating_completed_work(self):
        output = self.root / "paired"
        command = self.arguments("run", output)
        status, partial, error = self.invoke(command + ["--max-slots", "1"])
        self.assertEqual(status, 2, error)
        self.assertEqual((partial["status"], partial["requested_slots"], partial["completed_slots"], partial["valid_pairs"]),
                         ("incomplete", 4, 1, 0))
        self.assertEqual(len(partial["pending"]), 3)
        first = self.calls()
        self.assertEqual(len(first), 1)
        self.assertEqual(first[0], {"workers": "1", "argv": [
            "batch", "--progression-screen", "--content", str(self.baseline / "content"),
            "--battle-content", str(self.baseline / "content"), "--battle-text", str(self.baseline / "content"),
            "--players", "6", "--floors", "1", "--day-cap", "2", "--seeds", "1",
            "--output", str(output / "smoke-r1-s1-baseline" / "batch"),
        ]})
        first_result = (output / "smoke-r1-s1-baseline" / "result.json").read_bytes()
        status, second, error = self.invoke(command + ["--resume", "--max-slots", "1"])
        self.assertEqual(status, 2, error)
        self.assertEqual((second["completed_slots"], second["valid_pairs"]), (2, 1))
        status, complete, error = self.invoke(command + ["--resume"])
        self.assertEqual(status, 0, error)
        self.assertEqual((complete["status"], complete["completed_slots"], complete["valid_pairs"]), ("complete", 4, 2))
        self.assertEqual(complete["pending"], [])
        self.assertEqual(complete["screen_metrics"], "progression")
        self.assertIsNone(complete["pairs"][0]["candidate_minus_baseline"]["clear_day.floor1"])
        self.assertEqual(complete["issues"], [])
        self.assertTrue(complete["balance"].startswith("not-evaluated"))
        self.assertTrue(complete["performance"].startswith("not-qualified"))
        self.assertEqual([pair["simulation_time_ratio"] for pair in complete["pairs"]], [0.5, 0.5])
        self.assertEqual([pair["owned_state_bound_ratio"] for pair in complete["pairs"]], [0.5, 0.5])
        self.assertEqual([pair["candidate_minus_baseline"]["deaths"] for pair in complete["pairs"]], [0, 0])
        calls = self.calls()
        self.assertEqual(len(calls), 4)
        self.assertEqual([Path(call["argv"][call["argv"].index("--content") + 1]).parent.name for call in calls],
                         ["baseline", "candidate", "candidate", "baseline"])
        status, repeated, error = self.invoke(command + ["--resume"])
        self.assertEqual(status, 0, error)
        self.assertEqual(repeated["completed_slots"], 4)
        self.assertEqual(self.calls(), calls)
        self.assertEqual((output / "smoke-r1-s1-baseline" / "result.json").read_bytes(), first_result)
        status, saved, error = self.invoke(["status", "--output", str(output)])
        self.assertEqual(status, 0, error)
        self.assertEqual(saved, repeated)

    def test_full_screen_status_and_resume_stay_distinct_from_progression(self) -> None:
        output = self.root / "full"
        command = self.arguments("run", output) + ["--seeds", "1"]
        status, report, error = self.invoke(command + ["--full-screen"])
        self.assertEqual(status, 0, error)
        self.assertEqual(report["screen_metrics"], "full")
        self.assertNotIn("clear_day.floor1", report["pairs"][0]["candidate_minus_baseline"])
        self.assertEqual([call["argv"][1] for call in self.calls()], ["--screen", "--screen"])
        status, saved, error = self.invoke(["status", "--output", str(output)])
        self.assertEqual(status, 0, error)
        self.assertEqual(saved, report)
        status, _, error = self.invoke(command + ["--resume"])
        self.assertEqual(status, 2, error)
        self.assertEqual(len(self.calls()), 2)
        frozen = self.freeze("fast-only", mode="progression-in-full")
        status, report, error = self.invoke(self.arguments("run", self.root / "wrong-mode", frozen, frozen)
                                            + ["--seeds", "1", "--full-screen"])
        self.assertEqual(status, 2, error)
        self.assertEqual(report["completed_slots"], 0)

    def test_selection_dry_run_and_failed_preflight_launch_nothing(self):
        output = self.root / "must-not-exist"
        command = self.arguments("run", output)
        before = {path.relative_to(self.root): path.read_bytes() for path in self.root.rglob("*") if path.is_file()}
        status, planned, error = self.invoke(command + ["--dry-run"])
        self.assertEqual(status, 0, error)
        self.assertEqual(len(planned["plan"]["jobs"]), 4)
        after = {path.relative_to(self.root): path.read_bytes() for path in self.root.rglob("*") if path.is_file()}
        self.assertEqual(before, after)
        self.assertFalse(output.exists())
        cases = {
            "unknown workload": ["--workload", "not-a-workload"],
            "duplicate workload": ["--workload", "smoke"],
            "empty area intersection": ["--area", "balance"],
            "tier ceiling": ["--tier", "edit"],
            "scenario is explicit": ["--workload", "frontier"],
            "invalid seed": ["--seeds", ""],
            "duplicate seed": ["--seeds", "1,1"],
            "memory preflight": ["--memory-gib", "1000"],
            "disk preflight": ["--disk-gib", "1000000000000"],
        }
        for name, extra in cases.items():
            with self.subTest(case=name):
                status, _, error = self.invoke(command + extra)
                self.assertEqual(status, 2, error)
                self.assertFalse(output.exists(), error)
                self.assertEqual(self.calls(), [])
        available = self.host["memory_available_bytes"]
        self.host["memory_available_bytes"] = int(.85 * 1024 ** 3)
        try:
            # A 128 MiB job fits free RAM but would consume the final 20% reserve
            # of this 4 GiB host; it must be rejected before the child starts.
            status, _, error = self.invoke(command)
            self.assertEqual(status, 2, error)
            self.assertFalse(output.exists(), error)
            self.assertEqual(self.calls(), [])
        finally:
            self.host["memory_available_bytes"] = available
        self.host["effective_memory_verified"] = False
        try:
            status, _, error = self.invoke(command)
            self.assertEqual(status, 2, error)
            self.assertFalse(output.exists(), error)
            self.assertEqual(self.calls(), [])
            status, declared, error = self.invoke(self.arguments("check", output) + ["--available-memory-gib", "2"])
            self.assertEqual(status, 0, error)
            self.assertIn("agent-declared", declared["host"]["memory_source"])
            self.assertFalse(declared["host"]["effective_memory_verified"])
            self.assertFalse(output.exists(), error)
        finally:
            self.host["effective_memory_verified"] = True
        for frozen in (self.baseline, self.candidate):
            with self.subTest(overlapping_bundle=frozen.name):
                nested = frozen / "content" / "new-batch"
                digest = self.driver.tree_digest(frozen / "content")
                status, _, error = self.invoke(self.arguments("run", nested))
                self.assertEqual(status, 2, error)
                self.assertFalse(nested.exists(), "invalid output must not corrupt frozen content")
                self.assertEqual(self.driver.tree_digest(frozen / "content"), digest)
                self.assertEqual(self.calls(), [])
        status, checked, error = self.invoke(self.arguments("check", output))
        self.assertEqual(status, 0, error)
        self.assertEqual((checked["status"], checked["selected_slots"]), ("ready", 4))
        self.assertFalse(output.exists())
        self.assertEqual(self.calls(), [])

    def test_terminal_outcomes_and_invalid_rows_have_distinct_completion_verdicts(self):
        modes = {
            "all-dead": True, "floor-cleared": True, "day-cap": True,
            "stalled": True, "cap-stalled": True,
            "leftover-child": True,
            "early-nonterminal": False, "wrong-seed": False, "empty-rows": False,
            "duplicate-rows": False, "missing-invariant": False, "failed-invariant": False,
            "missing-required-metric": False, "contradictory-availability": False,
            "missing-screen-marker": False, "story-in-progression": False,
            "missing-narration-availability": False, "missing-clear-availability": False, "false-first-clear": False,
            "corrupt-json": False, "duplicate-json-key": False, "wrong-completion-line": False,
            "contradictory-death": False, "unknown-reason": False,
            "mutated-input": False,
        }
        for mode, valid in modes.items():
            with self.subTest(mode=mode):
                frozen = self.freeze(mode, mode=mode)
                output = self.root / f"run-{mode}"
                status, report, error = self.invoke(self.arguments("run", output, frozen, frozen) + ["--seeds", "1"])
                self.assertEqual(status, 0 if valid else 2, error)
                self.assertEqual(report["completed_slots"], 2 if valid else 0)
                self.assertEqual(report["valid_pairs"], 1 if valid else 0)
                result = json.loads((output / "smoke-r1-s1-baseline" / "result.json").read_text())
                self.assertEqual(result["status"], "complete" if valid else "incomplete")
                if mode == "all-dead":
                    values = json.loads((output / "smoke-r1-s1-baseline" / "batch" / "metrics.json").read_text())[0]["metrics"]["values"]
                    self.assertEqual((values["day"], values["deaths"], values["floors_cleared"]), (1, 6, 0))
                elif mode == "floor-cleared":
                    self.assertEqual(report["pairs"][0]["baseline_clear_days"], {"clear_day.floor1": 1})
                elif mode == "stalled":
                    self.assertEqual(report["pairs"][0]["baseline_clear_days"], {})
                    values = json.loads((output / "smoke-r1-s1-baseline" / "batch" / "metrics.json").read_text())[0]["metrics"]["values"]
                    self.assertEqual((values["day"], values["floors_cleared"]), (1, 0))
                elif mode == "leftover-child":
                    for pid_file in output.glob("*/batch/child.pid"):
                        child = int(pid_file.read_text())
                        deadline = time.monotonic() + 2
                        while self.process_running(child) and time.monotonic() < deadline:
                            time.sleep(.01)
                        self.assertFalse(self.process_running(child), "normal parent exit left an owned child running")

    def test_resume_refuses_changed_inputs_plan_and_completed_artifacts(self):
        output = self.root / "resume-check"
        command = self.arguments("run", output)
        status, _, error = self.invoke(command + ["--max-slots", "1"])
        self.assertEqual(status, 2, error)
        calls = self.calls()
        content = self.candidate / "content" / "world.kdl"
        original_content = content.read_bytes()
        content.write_text("changed frozen input\n")
        status, _, error = self.invoke(command + ["--resume"])
        self.assertEqual(status, 2, error)
        self.assertIn("changed", error)
        self.assertEqual(self.calls(), calls)
        content.write_bytes(original_content)
        identity_path = self.candidate / "identity.json"
        original_identity = identity_path.read_bytes()
        identity = json.loads(original_identity)
        identity["patch_sha256"] = "f" * 64
        identity_path.write_text(json.dumps(identity))
        status, _, error = self.invoke(command + ["--resume"])
        self.assertEqual(status, 2, error)
        self.assertEqual(self.calls(), calls)
        identity_path.write_bytes(original_identity)
        plan_path = output / "plan.json"
        original_plan = plan_path.read_bytes()
        plan = json.loads(original_plan)
        plan["jobs"] = []
        plan_path.write_text(json.dumps(plan))
        status, _, error = self.invoke(["status", "--output", str(output)])
        self.assertEqual(status, 2, error)
        self.assertEqual(self.calls(), calls)
        plan_path.write_bytes(original_plan)
        metrics = output / "smoke-r1-s1-baseline" / "batch" / "metrics.json"
        metrics.write_text("[]")
        status, _, error = self.invoke(command + ["--resume"])
        self.assertEqual(status, 2, error)
        completed_calls = self.calls()
        self.assertEqual(completed_calls[:1], calls)
        self.assertEqual(len(completed_calls), 4)
        self.assertEqual(completed_calls.count(calls[0]), 1, "corrupt evidence must not be silently rerun")
        status, report, error = self.invoke(["status", "--output", str(output)])
        self.assertEqual(status, 2, error)
        self.assertEqual((report["completed_slots"], report["valid_pairs"]), (3, 1))
        self.assertEqual(len(report["issues"]), 1)

    def test_explicit_retry_retains_the_failed_attempt_and_never_repeats_success(self):
        frozen = self.freeze("transient", mode="transient-failure")
        output = self.root / "retry-run"
        command = self.arguments("run", output, frozen) + ["--seeds", "1"]
        slot = "smoke-r1-s1-baseline"
        status, report, error = self.invoke(command)
        self.assertEqual(status, 2, error)
        self.assertEqual(report["completed_slots"], 0)
        failed = json.loads((output / slot / "result.json").read_text())
        self.assertEqual(failed["exit_code"], 17)
        status, report, error = self.invoke(command + ["--resume"])
        self.assertEqual(status, 2, error)
        self.assertEqual((report["completed_slots"], report["valid_pairs"]), (1, 0))
        self.assertEqual(len(self.calls()), 2)
        before = self.calls()
        status, _, error = self.invoke(command + ["--resume", "--retry-incomplete", slot])
        self.assertEqual(status, 2, error)
        self.assertEqual(self.calls(), before)
        reason = "fixture failed before simulation on its first launch; transient environment failure repaired"
        retry = command + ["--resume", "--retry-incomplete", slot, "--retry-reason", reason]
        status, report, error = self.invoke(retry)
        self.assertEqual(status, 0, error)
        self.assertEqual((report["completed_slots"], report["valid_pairs"]), (2, 1))
        self.assertEqual(len(self.calls()), 3)
        self.assertEqual(len(report["attempts"]), 1)
        self.assertEqual(report["attempts"][0]["diagnosis"]["reason"], reason)
        archived = json.loads(Path(report["attempts"][0]["result"]).read_text())
        self.assertEqual(archived, failed)
        before = self.calls()
        status, _, error = self.invoke(retry)
        self.assertEqual(status, 2, error)
        self.assertEqual(self.calls(), before)

    def test_timeout_stops_owned_descendants_and_never_reuses_partial_results(self):
        frozen = self.freeze("timeout", mode="timeout")
        output = self.root / "timeout-run"
        command = self.arguments("run", output, frozen, frozen) + ["--seeds", "1", "--timeout-seconds", ".3"]
        unrelated = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
        try:
            started = time.monotonic()
            status, report, error = self.invoke(command)
            self.assertEqual(status, 2, error)
            self.assertLess(time.monotonic() - started, 5)
            self.assertEqual((report["completed_slots"], report["valid_pairs"]), (0, 0))
            result = json.loads((output / "smoke-r1-s1-baseline" / "result.json").read_text())
            self.assertEqual(result["reason"], "timeout")
            child = int((output / "smoke-r1-s1-baseline" / "batch" / "child.pid").read_text())
            deadline = time.monotonic() + 2
            while self.process_running(child) and time.monotonic() < deadline:
                time.sleep(.01)
            self.assertFalse(self.process_running(child), "owned grandchild survived timeout")
            self.assertIsNone(unrelated.poll(), "cleanup killed an unrelated process")
            calls = self.calls()
            status, repeated, error = self.invoke(command + ["--resume"])
            self.assertEqual(status, 2, error)
            self.assertEqual((repeated["completed_slots"], repeated["valid_pairs"]), (0, 0))
            self.assertEqual(self.calls()[:1], calls)
            self.assertEqual(len(self.calls()), 2)
            self.assertEqual(self.calls().count(calls[0]), 1, "resume must not silently retry the timed-out slot")
            for pid_file in output.glob("*/batch/child.pid"):
                child = int(pid_file.read_text())
                deadline = time.monotonic() + 2
                while self.process_running(child) and time.monotonic() < deadline:
                    time.sleep(.01)
                self.assertFalse(self.process_running(child), f"owned child from {pid_file} survived")
            self.check_signal_cleanup(frozen, unrelated)
            self.check_signal_cleanup(frozen, unrelated, signal.SIGKILL)
        finally:
            unrelated.terminate()
            unrelated.wait(timeout=5)

    def check_signal_cleanup(self, frozen, unrelated, interruption=signal.SIGTERM):
        output = self.root / f"signal-run-{interruption.name}"
        launcher = self.root / f"signal-launcher-{interruption.name}.py"
        launcher.write_text(
            "import sys\n"
            f"sys.path.insert(0, {str(self.source / 'experiments')!r})\n"
            "import bench\n"
            f"bench.host = lambda: {self.host!r}\n"
            "raise SystemExit(bench.main(sys.argv[1:]))\n"
        )
        command = self.arguments("run", output, frozen, frozen) + ["--seeds", "1", "--timeout-seconds", "20"]
        process = subprocess.Popen([sys.executable, "-B", str(launcher), *command],
                                   env={**os.environ, "A2_TEST_INVOCATIONS": str(self.invocations)},
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                                   start_new_session=True)
        worker = None
        try:
            batch = output / "smoke-r1-s1-baseline" / "batch"
            deadline = time.monotonic() + 5
            while not (batch / "child.pid").exists() and process.poll() is None and time.monotonic() < deadline:
                time.sleep(.01)
            self.assertTrue((batch / "child.pid").exists(), "fixture did not reach a live owned descendant")
            worker = int((batch / "worker.pid").read_text())
            child = int((batch / "child.pid").read_text())
            result_path = output / "smoke-r1-s1-baseline" / "result.json"
            if interruption == signal.SIGKILL:
                deadline = time.monotonic() + 2
                while json.loads(result_path.read_text()).get("pid") != worker and time.monotonic() < deadline:
                    time.sleep(.01)
                recorded = json.loads(result_path.read_text())
                self.assertEqual((recorded.get("pid"), recorded.get("process_group")), (worker, worker))
            process.send_signal(interruption)
            _, error = process.communicate(timeout=5)
            self.assertNotEqual(process.returncode, 0, error)
            result = json.loads(result_path.read_text())
            self.assertEqual(result["status"], "incomplete")
            if interruption == signal.SIGKILL:
                self.assertEqual(process.returncode, -signal.SIGKILL)
                self.assertEqual((result.get("pid"), result.get("process_group")), (worker, worker))
                self.assertIsNone(result.get("exit_code"), "an unhandled kill cannot certify child completion")
                self.assertTrue(self.process_running(worker), "fixture must exercise a surviving owned worker")
                self.assertTrue(self.process_running(child), "fixture must exercise a surviving owned descendant")
                with self.assertRaisesRegex(ValueError, "busy"):
                    with self.driver.lease():
                        self.fail("SIGKILL released the lease while its worker remained alive")
                os.killpg(worker, signal.SIGKILL)
            else:
                self.assertTrue(result.get("reason"), "cancellation must finalize its reason, not leave an initial record")
            deadline = time.monotonic() + 2
            while (self.process_running(worker) or self.process_running(child)) and time.monotonic() < deadline:
                time.sleep(.01)
            self.assertFalse(self.process_running(worker), f"{interruption.name} cleanup left worldlab running")
            self.assertFalse(self.process_running(child), f"{interruption.name} cleanup left its owned descendant running")
            self.assertIsNone(unrelated.poll(), "signal cleanup affected an unrelated process")
            if interruption == signal.SIGKILL:
                with self.driver.lease():
                    pass  # The worker's death, not its parent's, releases the inherited lease.
        finally:
            if worker is not None:
                try:
                    os.killpg(worker, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            if process.poll() is None:
                process.kill()
            process.communicate(timeout=5)

    @staticmethod
    def process_running(pid):
        if sys.platform == "linux":
            try:
                return Path(f"/proc/{pid}/stat").read_text().rsplit(")", 1)[1].split()[0] != "Z"
            except FileNotFoundError:
                return False
        result = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)], capture_output=True, text=True, check=False)
        return bool(result.stdout.strip()) and not result.stdout.strip().startswith("Z")


if __name__ == "__main__":
    unittest.main()
