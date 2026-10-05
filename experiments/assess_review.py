#!/usr/bin/env python3
"""Validate and score completed human biography reviews."""
import argparse
import csv
import json
import statistics
from collections import defaultdict
from pathlib import Path

import acceptance
from review import CRITERIA

BIOGRAPHY_COUNT = 100
SAMPLE_SEEDS = 10
MEDIAN_THRESHOLD = 8
LOW_SCORE_THRESHOLD = 4
LOW_SCORE_PERCENT_LIMIT = 10


def load_manifest(review_dir):
    path = review_dir / "private" / "answer-key.json"
    manifest = acceptance.load(path)
    if not isinstance(manifest, dict) or not isinstance(manifest.get("biographies"), list):
        raise ValueError(f"{path}: malformed review manifest")
    biographies = manifest["biographies"]
    if len(biographies) != BIOGRAPHY_COUNT:
        raise ValueError(f"{path}: expected exactly {BIOGRAPHY_COUNT} biography records")
    return biographies


def validate_biographies(records, reference):
    required_fields = {"label", "run", "player", "name", "alive", "seed", "code",
                       "content_fingerprint", "final_hash"}
    expected_labels = {f"Biography {index:03}" for index in range(1, BIOGRAPHY_COUNT + 1)}
    labels = set()
    identities = set()
    run_meta = {}
    paths_by_seed = {}
    lives_by_seed = defaultdict(list)

    for record in records:
        if not isinstance(record, dict) or not required_fields <= record.keys():
            raise ValueError("review manifest contains a malformed biography record")
        label = record["label"]
        if not isinstance(label, str) or label not in expected_labels:
            raise ValueError(f"review manifest contains an unknown biography label: {label!r}")
        if label in labels:
            raise ValueError(f"review manifest duplicates biography label {label}")
        labels.add(label)
        if not isinstance(record["run"], str) or not record["run"]:
            raise ValueError(f"{label}: malformed saved-run path")
        try:
            run = Path(record["run"]).resolve(strict=True)
        except (OSError, ValueError) as error:
            raise ValueError(f"{label}: cannot resolve saved run: {error}") from error
        meta = run_meta.get(run)
        if meta is None:
            meta = acceptance.metadata(run)
            if meta["code"] != reference["code"]:
                raise ValueError(f"{label}: saved run has stale source identity")
            if meta["content_fingerprint"] != reference["content_fingerprint"]:
                raise ValueError(f"{label}: saved run has stale content fingerprint")
            inputs = run / "inputs.log"
            if not inputs.is_file() or inputs.stat().st_size:
                raise ValueError(f"{label}: biography source is not a baseline run without external inputs")
            run_meta[run] = meta
        seed = acceptance.integer(record["seed"], f"{label}: seed")
        player = acceptance.integer(record["player"], f"{label}: player")
        if seed != meta["seed"]:
            raise ValueError(f"{label}: seed differs from saved run metadata")
        if player >= meta["players"]:
            raise ValueError(f"{label}: player ID is outside the saved run population")
        if not isinstance(record["name"], str) or not record["name"]:
            raise ValueError(f"{label}: malformed player name in private manifest")
        if type(record["alive"]) is not bool:
            raise ValueError(f"{label}: alive must be boolean in private manifest")
        for key in ("code", "content_fingerprint", "final_hash"):
            acceptance.digest(record[key], f"{label}: {key}")
            if record[key] != meta[key]:
                raise ValueError(f"{label}: {key} differs from saved run metadata")
        identity = (run, player)
        if identity in identities:
            raise ValueError(f"review manifest duplicates saved life {seed}:{player}")
        identities.add(identity)
        previous_path = paths_by_seed.setdefault(seed, run)
        if previous_path != run:
            raise ValueError(f"review manifest maps seed {seed} to multiple saved runs")
        lives_by_seed[seed].append(record)

    if labels != expected_labels:
        missing = sorted(expected_labels - labels)
        raise ValueError(f"review manifest is missing biography labels: {missing}")
    if len(lives_by_seed) != SAMPLE_SEEDS:
        raise ValueError(f"review manifest must cover exactly {SAMPLE_SEEDS} baseline seeds")
    for seed, lives in lives_by_seed.items():
        if len(lives) != 10 or sum(life["alive"] for life in lives) != 5:
            raise ValueError(f"seed {seed} must contribute five survivors and five dead players")
    return run_meta


def read_grades(path, expected_labels):
    expected_header = ["life", *CRITERIA]
    grades_by_label = {}
    try:
        with path.open(newline="", encoding="utf-8") as file:
            reader = csv.DictReader(file)
            if reader.fieldnames != expected_header:
                raise ValueError(f"{path}: expected CSV header {expected_header}")
            for line, row in enumerate(reader, start=2):
                if None in row or any(row.get(field) is None for field in expected_header):
                    raise ValueError(f"{path}:{line}: malformed or incomplete CSV row")
                label = row["life"]
                if label not in expected_labels:
                    raise ValueError(f"{path}:{line}: unknown biography label {label!r}")
                if label in grades_by_label:
                    raise ValueError(f"{path}:{line}: duplicate biography label {label}")
                scores = {}
                for criterion in CRITERIA:
                    value = row[criterion].strip()
                    if not value:
                        scores[criterion] = None
                    elif value in ("0", "1", "2"):
                        scores[criterion] = int(value)
                    else:
                        raise ValueError(f"{path}:{line}: {criterion} must be blank, 0, 1 or 2")
                grades_by_label[label] = scores
    except (OSError, UnicodeError, csv.Error) as error:
        raise ValueError(f"{path}: cannot read biography grades: {error}") from error

    missing = expected_labels - grades_by_label.keys()
    if missing:
        raise ValueError(f"{path}: missing biography rows: {sorted(missing)}")
    if len(grades_by_label) != BIOGRAPHY_COUNT:
        raise ValueError(f"{path}: expected exactly {BIOGRAPHY_COUNT} biography rows")
    return grades_by_label


def assess(review_dir, reference_run):
    review_dir = review_dir.resolve(strict=True)
    reference_run = reference_run.resolve(strict=True)
    reference = acceptance.metadata(reference_run)
    records = load_manifest(review_dir)
    run_meta = validate_biographies(records, reference)
    expected_labels = {record["label"] for record in records}
    grades = read_grades(review_dir / "biography-grades.csv", expected_labels)

    completed = [label for label, scores in grades.items()
                 if all(scores[criterion] is not None for criterion in CRITERIA)]
    partial = [label for label, scores in grades.items()
               if any(scores[criterion] is not None for criterion in CRITERIA)
               and label not in completed]
    completed_criteria = sum(
        scores[criterion] is not None
        for scores in grades.values()
        for criterion in CRITERIA
    )
    totals = [sum(grades[label][criterion] for criterion in CRITERIA) for label in completed]
    median_total = statistics.median(totals) if len(completed) == BIOGRAPHY_COUNT else None
    low_score_count = sum(total <= LOW_SCORE_THRESHOLD for total in totals) if median_total is not None else None
    low_score_percent = (100.0 * low_score_count / BIOGRAPHY_COUNT
                         if low_score_count is not None else None)
    reasons = []
    if len(completed) < BIOGRAPHY_COUNT:
        status = "pending-human-grades"
        reasons.append(f"{BIOGRAPHY_COUNT - len(completed)} biographies are not fully graded")
    else:
        if median_total < MEDIAN_THRESHOLD:
            reasons.append(f"median total is below {MEDIAN_THRESHOLD}/12")
        if low_score_percent >= LOW_SCORE_PERCENT_LIMIT:
            reasons.append(f"{low_score_count} biographies score {LOW_SCORE_THRESHOLD} or lower; fewer than {LOW_SCORE_PERCENT_LIMIT}% may do so")
        status = "fail" if reasons else "pass"

    return {
        "format": 1,
        "review": str(review_dir),
        "reference_run": str(reference_run),
        "source": reference["code"],
        "content_fingerprint": reference["content_fingerprint"],
        "reference_hash": reference["final_hash"],
        "source_runs": [
            {"seed": meta["seed"], "run": str(run), "final_hash": meta["final_hash"]}
            for run, meta in sorted(run_meta.items(), key=lambda item: item[1]["seed"])
        ],
        "biography_count": BIOGRAPHY_COUNT,
        "completed_count": len(completed),
        "partial_count": len(partial),
        "pending_count": BIOGRAPHY_COUNT - len(completed),
        "completed_criteria": completed_criteria,
        "criteria_count": BIOGRAPHY_COUNT * len(CRITERIA),
        "median_total": median_total,
        "low_score_count": low_score_count,
        "low_score_percent": low_score_percent,
        "thresholds": {
            "median_total_at_least": MEDIAN_THRESHOLD,
            "low_score_total_at_or_below": LOW_SCORE_THRESHOLD,
            "low_score_percent_strictly_below": LOW_SCORE_PERCENT_LIMIT,
        },
        "status": status,
        "reasons": reasons,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--review", type=Path, required=True)
    parser.add_argument("--reference-run", type=Path, required=True)
    args = parser.parse_args()
    try:
        result = assess(args.review, args.reference_run)
        output = args.review.resolve(strict=True) / "assessment.json"
        output.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    except (OSError, ValueError) as error:
        parser.error(str(error))
    print(json.dumps({key: result[key] for key in (
        "status", "completed_count", "partial_count", "pending_count",
        "median_total", "low_score_count", "reasons",
    )}, separators=(",", ":")))


if __name__ == "__main__":
    main()
