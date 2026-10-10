#!/usr/bin/env python3
"""Run prebuilt release CLIs in separate source and isolated consumer stages."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

FILES = {"release.json", "build-inputs.json", "effective-calibration.json", "content.pack",
         "battle.pack", "battle-text.pack", "story.pack", "codex.pack", "telling.pack"}
PLAY_INPUT = "wait 60\nquit\n"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def release_bytes(path):
    assert {p.name for p in path.iterdir()} == FILES, path
    assert all(p.is_file() and not p.is_symlink() for p in path.iterdir()), path
    return {name: digest(path / name) for name in sorted(FILES)}


def record_command(root, name, argv, result, stdin=None, success=True):
    log = root / "logs" / name
    log.parent.mkdir(exist_ok=True)
    log.with_suffix(".stdout").write_text(result.stdout)
    log.with_suffix(".stderr").write_text(result.stderr)
    log.with_suffix(".json").write_text(json.dumps({"argv": [str(arg) for arg in argv],
        "stdin": stdin, "exit_code": result.returncode}, indent=2) + "\n")
    assert (result.returncode == 0) == success, (argv, result.stderr, result.stdout)
    return result


def command(root, name, argv, stdin=None, success=True):
    result = subprocess.run([str(arg) for arg in argv], cwd=root / "empty-cwd",
                            input=stdin, text=True, capture_output=True)
    return record_command(root, name, argv, result, stdin, success)


def meta(path):
    value = json.loads((path / "meta.json").read_bytes())
    assert value["format"] == 19, value["format"]
    assert value["release"]["scenario"]["seed"] == value["seed"]
    assert value["release"]["scenario"]["day_cap"] == value["day_cap"]
    assert value["players"] == 6
    return value


def run_paths(root):
    return [root / "run", root / "world", root / "play"] + [root / "batch" / f"s{s}" for s in (1, 2, 42)]


def compare_pair(source, retained, expected_files):
    before, after = meta(source), meta(retained)
    for field in ("final_hash", "content_fingerprint", "battle_fingerprint", "seed", "players", "day_cap", "end_reason", "floors"):
        assert before[field] == after[field], (field, source, retained)
    assert before["release"]["release_id"] == after["release"]["release_id"]
    assert before["release"]["scenario"] == after["release"]["scenario"]
    assert release_bytes(retained / "release") == expected_files
    for name in ("chronicle.bin", "fights.bin", "propagation.bin", "story-log.bin", "weekly.bin", "inputs.log"):
        assert (source / name).read_bytes() == (retained / name).read_bytes(), (name, source, retained)
    before_snapshots = {p.relative_to(source / "snapshots"): digest(p) for p in (source / "snapshots").rglob("*") if p.is_file()}
    after_snapshots = {p.relative_to(retained / "snapshots"): digest(p) for p in (retained / "snapshots").rglob("*") if p.is_file()}
    assert before_snapshots == after_snapshots, ("snapshots", source, retained)
    assert not any((retained / name).exists() for name in FILES)


def prepare(args):
    root = args.out.resolve()
    assert not root.exists(), f"output already exists: {root}"
    root.mkdir(parents=True)
    (root / "empty-cwd").mkdir()
    (root / "bin").mkdir()
    pins = {"network_namespace": os.readlink("/proc/self/ns/net"),
            "original_content": str(args.content.resolve()), "binaries": {}}
    for name in ("producer", "authoring", "consumer"):
        source = getattr(args, name).resolve()
        shutil.copy2(source, root / "bin" / name)
        pins["binaries"][name] = {"path": str(source), "sha256": digest(source)}
    shutil.copy2(Path(__file__).resolve(), root / "release_acceptance.py")
    source = root / "temporary-source"
    shutil.copytree(args.content.resolve(), source)
    producer = root / "bin" / "producer"
    authoring = root / "bin" / "authoring"
    artifact = root / "input.a2"
    command(root, "build", [producer, "release", "build", source, "--players", "6", "--floors", "1", "--out", artifact])
    pins["artifact_files"] = release_bytes(artifact)
    source_flags = ["--content", source, "--battle-content", source, "--battle-text", source,
                    "--players", "6", "--floors", "1", "--day-cap", "1"]
    for kind in ("run", "world", "batch", "play"):
        output = root / "source" / kind
        extra = ["--seeds", "1,2,42", "--metrics-only"] if kind == "batch" else ["--seed", "1"]
        if kind == "play":
            extra += ["--as", "0", "--json"]
        result = command(root, f"source-{kind}", [authoring, kind, *source_flags, *extra, "--out", output],
                         PLAY_INPUT if kind == "play" else None)
        if kind == "play":
            assert '"action_failure": null' in result.stdout, "source client did not accept the wait action"
    for index, path in enumerate(run_paths(root / "source")):
        value = meta(path)
        assert "authoring" in value["release"]["execution"]["features"]
        assert release_bytes(path / "release") == pins["artifact_files"]
        command(root, f"source-verify-{index}", [authoring, "verify", path])
    command(root, "source-bio", [authoring, "bio", root / "source/run", "0"])
    for kind in ("run", "play"):
        output = root / "authoring-artifact" / kind
        extra = ["--as", "0", "--json"] if kind == "play" else []
        result = command(root, f"same-executable-artifact-{kind}", [authoring, kind, "--release", artifact,
            "--seed", "1", "--day-cap", "1", *extra, "--out", output], PLAY_INPUT if kind == "play" else None)
        if kind == "play":
            assert '"action_failure": null' in result.stdout
        compare_pair(root / "source" / kind, output, pins["artifact_files"])
        assert meta(root / "source" / kind)["release"]["execution"] == meta(output)["release"]["execution"]
        command(root, f"same-executable-verify-{kind}", [authoring, "verify", output])
    shutil.rmtree(source)
    (root / "setup.json").write_text(json.dumps(pins, indent=2) + "\n")
    print(f"Prepared {root}; run its consumer-only stage in a new network namespace with the original repository hidden.")


def consumer_only(args):
    root = args.out.resolve()
    pins = json.loads((root / "setup.json").read_bytes())
    assert os.readlink("/proc/self/ns/net") != pins["network_namespace"], "consumer stage needs a separate network namespace"
    interfaces = {line.split(":", 1)[0].strip() for line in Path("/proc/net/dev").read_text().splitlines() if ":" in line}
    assert interfaces <= {"lo"}, "consumer network namespace has an external interface"
    assert not Path(pins["original_content"]).exists(), "original content is still visible"
    for path in args.hidden_source:
        assert not (path / "Cargo.toml").exists(), f"repository is still visible: {path}"
    assert not (root / "temporary-source").exists()
    assert not list((root / "empty-cwd").iterdir())
    consumer = root / "bin" / "consumer"
    artifact = root / "input.a2"
    assert release_bytes(artifact) == pins["artifact_files"]
    for kind in ("run", "world", "batch", "play"):
        output = root / "artifact" / kind
        extra = ["--seeds", "1,2,42", "--metrics-only"] if kind == "batch" else ["--seed", "1"]
        if kind == "play":
            extra += ["--as", "0", "--json"]
        result = command(root, f"artifact-{kind}", [consumer, kind, "--release", artifact, "--day-cap", "1", *extra, "--out", output],
                         PLAY_INPUT if kind == "play" else None)
        if kind == "play":
            assert '"action_failure": null' in result.stdout, "artifact client did not accept the wait action"
    for source, retained in zip(run_paths(root / "source"), run_paths(root / "artifact")):
        assert "authoring" not in meta(retained)["release"]["execution"]["features"]
        compare_pair(source, retained, pins["artifact_files"])
    concurrent = []
    for index in range(2):
        output = root / "concurrent" / str(index)
        argv = [str(arg) for arg in [consumer, "run", "--release", artifact, "--seed", "1", "--day-cap", "1", "--out", output]]
        process = subprocess.Popen(argv, cwd=root / "empty-cwd", stdin=subprocess.DEVNULL,
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        concurrent.append((index, output, argv, process))
    completed = []
    for index, output, argv, process in concurrent:
        stdout, stderr = process.communicate()
        completed.append((index, output, argv, subprocess.CompletedProcess(argv, process.returncode, stdout, stderr)))
    for index, output, argv, result in completed:
        record_command(root, f"concurrent-{index}", argv, result)
        compare_pair(root / "source/run", output, pins["artifact_files"])
    assert release_bytes(artifact) == pins["artifact_files"], "parallel readers changed their input artifact"
    play = root / "artifact/play"
    assert meta(play)["release"]["scenario"]["external_players"] == [0]
    inputs = (play / "inputs.log").read_bytes()
    assert len(inputs) > 4 and int.from_bytes(inputs[:4], "little") + 4 == len(inputs), "expected one recorded scripted action"
    assert release_bytes(artifact) == pins["artifact_files"], "execution changed its input artifact"
    (artifact / "content.pack").write_bytes(b"corrupt original after archiving")
    command(root, "corrupt-input-rejected", [consumer, "run", "--release", artifact, "--day-cap", "1", "--out", root / "rejected"], success=False)
    assert not (root / "rejected").exists()
    shutil.rmtree(artifact)
    moved = root / "relocated"
    (root / "artifact").rename(moved)
    for index, retained in enumerate(run_paths(moved)):
        assert release_bytes(retained / "release") == pins["artifact_files"]
        result = command(root, f"moved-verify-{index}", [consumer, "verify", retained])
        assert result.stdout.strip() == "verified " + meta(retained)["final_hash"]
        html = retained / "offline-history.html"
        command(root, f"moved-history-{index}", [consumer, "history", retained, "--out", html])
        assert html.stat().st_size > 100
        command(root, f"moved-bio-{index}", [consumer, "bio", retained, "0"])
    assert (root / "logs/source-bio.stdout").read_bytes() == (root / "logs/moved-bio-0.stdout").read_bytes()
    (root / "result.json").write_text(json.dumps({"status": "passed", "run_format": 19,
        "source_artifact_pairs": 6, "same_executable_pairs": 2, "concurrent_readers": 2, "scripted_input": PLAY_INPUT,
        "network_namespace": os.readlink("/proc/self/ns/net"), "hidden_source": [str(p) for p in args.hidden_source]}, indent=2) + "\n")
    print(f"Passed source/artifact CLI equality, actual input replay, immutable archives, relocation and source-free inspection: {root}")


parser = argparse.ArgumentParser(description=__doc__)
stages = parser.add_subparsers(dest="stage", required=True)
source_stage = stages.add_parser("prepare")
for name in ("producer", "authoring", "consumer", "content", "out"):
    source_stage.add_argument("--" + name, required=True, type=Path)
consumer_stage = stages.add_parser("consumer-only")
consumer_stage.add_argument("--out", required=True, type=Path)
consumer_stage.add_argument("--hidden-source", action="append", required=True, type=Path)
args = parser.parse_args()
prepare(args) if args.stage == "prepare" else consumer_only(args)
