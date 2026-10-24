#!/usr/bin/env python3
"""Report saved batch evidence; short probes never certify acceptance."""
import argparse
import json
import re
from pathlib import Path

MEMORY_GATE_BYTES_PER_PLAYER = 393216

SAMPLED_MEMORY_NOTE = (
    "Owned allocation upper bound, sampled initially, daily and finally; excludes "
    "chronicle backing, allocator metadata, fragmentation and temporary allocations. "
    "It cannot prove the peak between samples."
)
INSTRUMENTED_MEMORY_NOTE = (
    "Instrumented maximum observed conservative owned-state allocation bound, including "
    "validation decoded-page cache peaks and tuning observer finalization; excludes "
    "chronicle backing, allocator overhead, fragmentation and temporary allocations."
)
MEMORY_AUDIT_MEASUREMENT = (
    "instrumented maximum observed conservative owned-state allocation bound, including "
    "validation decoded-page cache peaks and tuning observer finalization; excludes "
    "chronicle backing, allocator overhead, fragmentation and temporary allocations"
)
FLOOR_CLEARED_END_REASON = re.compile(r"FloorCleared \{ boss: BossId\(\d+\) \}")


def load(path):
    try:
        return json.loads(path.read_text())
    except (OSError, ValueError) as error:
        raise ValueError(f"{path}: {error}") from error


def integer(value, label, minimum=0):
    if type(value) is not int or value < minimum:
        raise ValueError(f"{label}: expected integer >= {minimum}")
    return value


def digest(value, label):
    if not isinstance(value, str) or len(value) != 64 or any(c not in "0123456789abcdef" for c in value):
        raise ValueError(f"{label}: expected lowercase 256-bit digest")
    return value


def metadata(run):
    meta = load(run / "meta.json")
    # The format is whatever the executable under test writes; a batch must share its reference run's.
    if not isinstance(meta, dict) or type(meta.get("format")) is not int:
        raise ValueError(f"{run}: unsupported run metadata")
    for key in ("seed", "day_cap", "elapsed_micros"):
        integer(meta.get(key), f"{run}: {key}")
    integer(meta.get("players"), f"{run}: players", 1)
    for key in ("code", "content_fingerprint", "final_hash"):
        digest(meta.get(key), f"{run}: {key}")
    if not isinstance(meta.get("end_reason"), str):
        raise ValueError(f"{run}: missing end reason")
    return meta


def read_external_replay(path, reference):
    report = load(path)
    if not isinstance(report, dict):
        raise ValueError(f"{path}: malformed external replay report")
    if report.get("status") != "pass" or report.get("boundary") != "finite-external-pending-checkpoint":
        raise ValueError(f"{path}: external replay did not pass at the required boundary")
    seed = integer(report.get("seed"), f"{path}: seed")
    player = integer(report.get("player"), f"{path}: player")
    frames = integer(report.get("input_frames"), f"{path}: input_frames", 1)
    turns = report.get("turns")
    if frames != 4 or not isinstance(turns, list) or len(turns) != frames:
        raise ValueError(f"{path}: expected four recorded turns and input frames")
    for index, turn in enumerate(turns):
        if not isinstance(turn, dict) or set(turn) != {"acts", "action"} or not isinstance(turn["acts"], list) or not isinstance(turn["action"], dict):
            raise ValueError(f"{path}: malformed turn {index}")
    for field in ("inspection_unchanged", "replayed_turns_match"):
        if report.get(field) is not True:
            raise ValueError(f"{path}: {field} was not confirmed")
    if integer(report.get("paid_model_calls"), f"{path}: paid_model_calls") != 0:
        raise ValueError(f"{path}: the replay used a paid model call")
    code = digest(report.get("code"), f"{path}: code")
    content = digest(report.get("content_fingerprint"), f"{path}: content_fingerprint")
    final_hash = digest(report.get("final_hash"), f"{path}: final_hash")
    if code != reference["code"]:
        raise ValueError(f"{path}: code differs from the current reference run")
    if content != reference["content_fingerprint"]:
        raise ValueError(f"{path}: content fingerprint differs from the current reference run")
    if report.get("verification") != f"verified {final_hash}":
        raise ValueError(f"{path}: verification does not match the external run hash")
    times = []
    for field in ("first_time", "final_time"):
        value = report.get(field)
        if not isinstance(value, dict) or set(value) != {"day", "minute_of_day"}:
            raise ValueError(f"{path}: malformed {field}")
        day = integer(value["day"], f"{path}: {field} day")
        minute = integer(value["minute_of_day"], f"{path}: {field} minute_of_day")
        if minute >= 1440:
            raise ValueError(f"{path}: invalid {field} minute_of_day")
        times.append(day * 1440 + minute)
    if times[1] <= times[0]:
        raise ValueError(f"{path}: external turns did not advance the clock")
    return {"status": "pass", "boundary": report["boundary"], "seed": seed, "player": player,
            "input_frames": frames, "code": code, "content_fingerprint": content, "final_hash": final_hash}


def memory_certificate(run, meta):
    path = run / "memory-audit.json"
    if not path.exists():
        return None
    certificate = load(path)
    fields = {"seed", "code", "auditor_code", "content_fingerprint", "final_hash", "players",
              "peak_bytes", "checkpoints", "observed_below_gate_per_player", "peak_acceptance",
              "measurement", "speed_acceptance"}
    if not isinstance(certificate, dict) or set(certificate) != fields:
        raise ValueError(f"{path}: malformed memory audit certificate fields")
    integer(certificate["seed"], f"{path}: seed")
    integer(certificate["players"], f"{path}: players", 1)
    for key in ("code", "auditor_code", "content_fingerprint", "final_hash"):
        digest(certificate[key], f"{path}: {key}")
    for key in ("seed", "code", "content_fingerprint", "final_hash", "players"):
        if certificate[key] != meta[key]:
            raise ValueError(f"{path}: {key} differs from saved run metadata")
    peak_bytes = integer(certificate["peak_bytes"], f"{path}: peak_bytes")
    integer(certificate["checkpoints"], f"{path}: checkpoints", 1)
    below_limit = peak_bytes < MEMORY_GATE_BYTES_PER_PLAYER * meta["players"]
    if type(certificate["observed_below_gate_per_player"]) is not bool:
        raise ValueError(f"{path}: observed_below_gate_per_player must be boolean")
    if certificate["observed_below_gate_per_player"] is not below_limit:
        raise ValueError(f"{path}: threshold result conflicts with peak_bytes")
    if certificate["peak_acceptance"] != "measured":
        raise ValueError(f"{path}: memory audit did not measure its peak")
    if certificate["measurement"] != MEMORY_AUDIT_MEASUREMENT:
        raise ValueError(f"{path}: unrecognized memory measurement")
    if certificate["speed_acceptance"] != "not-measured":
        raise ValueError(f"{path}: memory audit cannot certify speed")
    return certificate


def gate(observations, threshold, name):
    missing = [seed for seed, value in observations if value is None]
    present = [value for _, value in observations if value is not None]
    failed = [seed for seed, value in observations if value is not None and value >= threshold]
    return {"status": "fail" if failed else "pending" if missing else "pass",
            name: max(present) if present else None, "strict_threshold": threshold,
            "failed_seeds": failed, "missing_seeds": missing}


def names(value, label):
    if not isinstance(value, list) or any(not isinstance(name, str) for name in value) or len(set(value)) != len(value):
        raise ValueError(label)
    return value


def report_batch(root, reference):
    reference_code = reference["code"]
    rows = load(root / "metrics.json")
    if not isinstance(rows, list) or not rows:
        raise ValueError(f"{root}: expected nonempty batch rows")
    metas = {}
    for row in rows:
        if not isinstance(row, dict):
            raise ValueError(f"{root}: malformed batch row")
        seed = integer(row.get("seed"), f"{root}: seed")
        if seed in metas:
            raise ValueError(f"{root}: duplicate seed {seed}")
        meta = metadata(root / f"s{seed}")
        if meta["seed"] != seed or meta["code"] != reference_code or meta["format"] != reference["format"]:
            raise ValueError(f"{root}: seed {seed} has mismatched seed or stale compiled identity")
        if row.get("final_hash") != meta["final_hash"]:
            raise ValueError(f"{root}: seed {seed} batch hash differs from saved run")
        elapsed = integer(row.get("elapsed_micros"), f"{root}: seed {seed} elapsed")
        if elapsed != meta["elapsed_micros"]:
            raise ValueError(f"{root}: seed {seed} elapsed differs from saved run")
        integer(row.get("peak_state_bytes"), f"{root}: seed {seed} state bound")
        metrics = row.get("metrics")
        if not isinstance(metrics, dict) or not isinstance(metrics.get("values"), dict):
            raise ValueError(f"{root}: seed {seed} missing metric values")
        values = metrics["values"]
        for key, value in values.items():
            if not isinstance(key, str) or type(value) is not int:
                raise ValueError(f"{root}: seed {seed} malformed metric {key}")
        unavailable = metrics.get("unavailable")
        if not isinstance(unavailable, list) or any(not isinstance(key, str) for key in unavailable):
            raise ValueError(f"{root}: seed {seed} malformed unavailable evidence")
        if set(unavailable) & values.keys():
            raise ValueError(f"{root}: seed {seed} both available and unavailable metric")
        if values.get("players") != meta["players"]:
            raise ValueError(f"{root}: seed {seed} population differs from saved run")
        day = integer(values.get("day"), f"{root}: seed {seed} day")
        if day > meta["day_cap"]:
            raise ValueError(f"{root}: seed {seed} day exceeds saved cap")
        for key, expected in (("elapsed_micros", elapsed), ("peak_allocation_bound_bytes", row["peak_state_bytes"])):
            if key in values and values[key] != expected:
                raise ValueError(f"{root}: seed {seed} conflicting {key}")
        for key in ("chronicle_bytes_per_player_day", "chronicle_storage_bytes_per_player_day", "clear_day"):
            if key in values:
                integer(values[key], f"{root}: seed {seed} {key}")
        if "clear_day" in values and values["clear_day"] > day:
            raise ValueError(f"{root}: seed {seed} clear follows recorded end")
        has_clear_metric = "clear_day" in values
        has_cleared_end_reason = FLOOR_CLEARED_END_REASON.fullmatch(meta["end_reason"]) is not None
        # `clear_day` is the first built floor's fall. A world of several floors goes on past it,
        # so only a run that ended on a clear must have one.
        if has_cleared_end_reason and not has_clear_metric:
            raise ValueError(f"{root}: seed {seed} ended on a clear with no clear_day metric")
        if "invariant_error" not in row or (row["invariant_error"] is not None and not isinstance(row["invariant_error"], str)):
            raise ValueError(f"{root}: seed {seed} missing invariant result")
        names(row.get("patterns"), f"{root}: seed {seed} malformed emergence evidence")
        metas[seed] = meta
    if len({meta["content_fingerprint"] for meta in metas.values()}) != 1:
        raise ValueError(f"{root}: mixed content fingerprints")
    if len({meta["day_cap"] for meta in metas.values()}) != 1 or len({meta["players"] for meta in metas.values()}) != 1:
        raise ValueError(f"{root}: mixed run configurations")
    rows.sort(key=lambda row: row["seed"])
    final = len(rows) >= 10 and all(meta["day_cap"] == 365 and meta["players"] >= 100 for meta in metas.values())
    evaluation = load(root / "evaluation.json") if (root / "evaluation.json").exists() else None
    hard = {}
    if evaluation is not None:
        if not isinstance(evaluation, dict) or evaluation.get("source") != reference_code or not isinstance(evaluation.get("hard_gates"), dict):
            raise ValueError(f"{root}: stale or malformed evaluation evidence")
        hard = evaluation["hard_gates"]
        if not isinstance(evaluation.get("emergence"), dict):
            raise ValueError(f"{root}: malformed emergence evidence")
        for name in ("speed", "native_determinism", "replay"):
            if name in hard and not isinstance(hard[name], dict):
                raise ValueError(f"{root}: malformed {name} evidence")
    measured_speed = gate([(row["seed"], row["elapsed_micros"]) for row in rows], 5_000_000, "maximum_micros")
    speed = dict(measured_speed)
    release_status = hard.get("speed", {}).get("status")
    if release_status not in (None, "pass", "fail", "pending-release-build", "pending-uninstrumented-build"):
        raise ValueError(f"{root}: unrecognized speed evidence")
    if release_status in ("pass", "fail") and release_status != measured_speed["status"]:
        raise ValueError(f"{root}: speed result contradicts batch timings")
    speed["measured_status"] = measured_speed["status"]
    if release_status == "pending-uninstrumented-build":
        speed["status"] = release_status
    elif not final or release_status not in ("pass", "fail"):
        speed["status"] = "pending-full-release-run" if not final else "pending-release-build"
    sampled_failed = [row["seed"] for row in rows if row["peak_state_bytes"] >= MEMORY_GATE_BYTES_PER_PLAYER * metas[row["seed"]]["players"]]
    sampled_maximum = max((row["peak_state_bytes"] + metas[row["seed"]]["players"] - 1) // metas[row["seed"]]["players"] for row in rows)
    certificates = {}
    missing_certificates = []
    for row in rows:
        seed = row["seed"]
        certificate = memory_certificate(root / f"s{seed}", metas[seed])
        if certificate is None:
            missing_certificates.append(seed)
        else:
            certificates[seed] = certificate
    certified_failed = [seed for seed, certificate in certificates.items()
                        if not certificate["observed_below_gate_per_player"]]
    if sampled_failed:
        memory_status = "fail-sampled-bound"
    elif certified_failed:
        memory_status = "fail-instrumented-bound"
    elif missing_certificates:
        memory_status = "pending-instrumented-audit-coverage"
    else:
        memory_status = "pass-instrumented-bound"
    instrumented_status = (
        "fail-instrumented-bound" if certified_failed else
        "pending-instrumented-audit-coverage" if missing_certificates else
        "pass-instrumented-bound"
    )
    certified_maximum = max(
        ((certificate["peak_bytes"] + metas[seed]["players"] - 1) // metas[seed]["players"]
         for seed, certificate in certificates.items()),
        default=None,
    )
    memory = {
        "status": memory_status,
        "sampled_status": "fail-sampled-bound" if sampled_failed else "pass-sampled-bound",
        "instrumented_status": instrumented_status,
        "maximum_bound_bytes_per_player_ceiling": sampled_maximum,
        "maximum_instrumented_peak_bytes_per_player_ceiling": certified_maximum,
        "strict_threshold": MEMORY_GATE_BYTES_PER_PLAYER,
        "failed_seeds": sorted(set(sampled_failed) | set(certified_failed)),
        "sampled_failed_seeds": sampled_failed,
        "instrumented_failed_seeds": certified_failed,
        "missing_seeds": missing_certificates,
        "certificate_coverage": {
            "certified_seeds": sorted(certificates),
            "missing_seeds": missing_certificates,
            "fully_certified": not missing_certificates,
        },
        "certificates": {
            str(seed): {
                "status": "pass-instrumented-bound" if certificate["observed_below_gate_per_player"] else "fail-instrumented-bound",
                "peak_bytes": certificate["peak_bytes"],
                "checkpoints": certificate["checkpoints"],
            }
            for seed, certificate in sorted(certificates.items())
        },
        "note": INSTRUMENTED_MEMORY_NOTE if not missing_certificates else SAMPLED_MEMORY_NOTE,
    }
    chronicle = gate([(row["seed"], row["metrics"]["values"].get("chronicle_storage_bytes_per_player_day")) for row in rows], 2048, "maximum_bytes_per_player_day")
    errors = {str(row["seed"]): row["invariant_error"] for row in rows if row["invariant_error"] is not None}
    gates = {"speed": speed, "memory": memory, "chronicle": chronicle,
             "invariants": {"status": "fail" if errors else "pass", "errors": errors}}
    for name in ("native_determinism", "replay"):
        status = hard.get(name, {}).get("status", "pending")
        if status not in ("pass", "fail", "pending"):
            raise ValueError(f"{root}: unrecognized {name} evidence")
        gates[name] = {"status": status}
    required = (14 * len(rows) + 19) // 20
    # Which storylets and population metrics a batch must show is the story pack's and the
    # evaluator's to say; the batch's evaluation carries both. Without one nothing is required,
    # and such a batch is never final evidence.
    stated = evaluation["emergence"] if evaluation is not None else {}
    required_patterns = names(stated.get("required_patterns", []), f"{root}: malformed required patterns")
    diagnostic_patterns = names(stated.get("diagnostic_patterns", []), f"{root}: malformed diagnostic patterns")
    required_metrics = names(stated.get("required_metrics", []), f"{root}: malformed required metrics")
    final = final and evaluation is not None
    seen = sorted(set(required_patterns) | set(diagnostic_patterns) | {pattern for row in rows for pattern in row["patterns"]})
    counts = {pattern: sum(pattern in row["patterns"] for row in rows) for pattern in seen}
    metric_counts = {name: sum(row["metrics"]["values"].get(name, 0) > 0 for row in rows) for name in required_metrics}
    clears = [row["metrics"]["values"]["clear_day"] for row in rows if "clear_day" in row["metrics"]["values"]]
    clear_range = max(clears) - min(clears) if len(clears) >= 2 else None
    required_pattern_pass = all(counts[pattern] >= required for pattern in required_patterns)
    required_metric_pass = all(count >= required for count in metric_counts.values())
    clear_count_pass = len(clears) >= required
    required_pattern_status = "pass" if final and required_pattern_pass else "fail" if final else "diagnostic"
    clear_count_status = "pass" if final and clear_count_pass else "fail" if final else "diagnostic"
    emergence = {
        "status": "pass" if final and required_pattern_pass and required_metric_pass and clear_count_pass else "fail" if final else "diagnostic",
        "seeds": len(rows),
        "counts": counts,
        "diagnostic_patterns": diagnostic_patterns,
        "required_patterns": required_patterns,
        "required_metrics": required_metrics,
        "metric_counts": metric_counts,
        "required_occurrences": required,
        "required_pattern_status": required_pattern_status,
        "required_metric_status": "pass" if final and required_metric_pass else "fail" if final else "diagnostic",
        "clear_count": len(clears),
        "required_clear_count": required,
        "clear_count_status": clear_count_status,
        "seeds_without_clear_metric": [row["seed"] for row in rows if "clear_day" not in row["metrics"]["values"]],
        "first_clear_day_range": clear_range,
        "first_clear_variation_status": "diagnostic",
        "first_clear_variation_target_days": 10,
        "first_clear_variation_target_met": clear_range is not None and clear_range >= 10,
    }
    failures = [name for name, result in gates.items() if result["status"].startswith("fail")]
    if emergence["status"] == "fail": failures.append("emergence")
    return {"batch": str(root), "mode": "full-acceptance-evidence" if final else "diagnostic-not-acceptance",
            "seeds": sorted(metas), "code": reference_code,
            "content_fingerprint": next(iter(metas.values()))["content_fingerprint"],
            "day_cap": next(iter(metas.values()))["day_cap"], "players": next(iter(metas.values()))["players"],
            "gates": gates, "emergence": emergence, "failed_gates": failures,
            "unavailable_metrics": {str(row["seed"]): row["metrics"]["unavailable"] for row in rows},
            "status": "diagnostic-not-acceptance" if not final else "no-go-automated-gates-failed" if failures else "pending-hard-and-human-evidence"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--batch", action="append", type=Path, required=True)
    parser.add_argument("--reference-run", type=Path, required=True,
                        help="Fresh run produced by the executable used for this probe")
    parser.add_argument("--external-replay-report", type=Path,
                        help="Successful output of experiments/external_replay.py using the reference executable and content")
    args = parser.parse_args()
    try:
        reference = metadata(args.reference_run.resolve(strict=True))
        reports = [report_batch(path.resolve(strict=True), reference) for path in args.batch]
        if len({tuple(report["seeds"]) for report in reports}) != 1:
            raise ValueError("paired batches must contain identical seed sets")
        external_replay = read_external_replay(args.external_replay_report.resolve(strict=True), reference) if args.external_replay_report else None
    except (ValueError, OSError) as error:
        parser.error(str(error))
    pending = ["100-biography-human-grades"]
    if external_replay is None:
        pending.append("external-input-replay")
    if any(not report["gates"]["memory"]["certificate_coverage"]["fully_certified"] for report in reports):
        pending.append("unsampled-memory-peak")
    print(json.dumps({"format": 1, "freshness_reference": str(args.reference_run.resolve()),
                      "batches": reports,
                      "external_replay": external_replay or {"status": "pending"},
                      "pending": pending,
                      "optional": {"blind-lineup-human-review": "not-required-for-mvp"},
                      "external_replay_requirement": "Local scripted external inputs must replay to the same hash.",
                      "note": "Metadata consistency does not replace worldlab verify or cargo xtask determinism."}, separators=(",", ":")))


if __name__ == "__main__":
    main()
