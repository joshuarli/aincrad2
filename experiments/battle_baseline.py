"""Summarize a worldlab batch into the baseline the battle bridge is compared against.

Usage: python3 experiments/battle_baseline.py --batch runs/baseline-pre-b1 -o docs/battle/baseline-pre-b1.json
       python3 experiments/battle_baseline.py --compare docs/battle/baseline-pre-b1.json docs/battle/baseline-post-b1.json
"""
import argparse
import json
import statistics
import sys
from pathlib import Path

KEYS = ("deaths", "clear_day", "chronicle_bytes_per_player_day")


def summarize(batch):
    """Per-seed values of the tracked metrics and run time, their mean and median, and the hard gates."""
    batch = Path(batch)
    seeds = []
    for entry in sorted(json.loads((batch / "metrics.json").read_text()), key=lambda entry: entry["seed"]):
        values = entry["metrics"]["values"]
        meta = json.loads((batch / f"s{entry['seed']}" / "meta.json").read_text())
        row = {"seed": entry["seed"], "elapsed_micros": meta["elapsed_micros"], "cleared": meta["end_reason"].startswith("FloorCleared")}
        for key in KEYS:
            # A run that never cleared has no clear day; keep the gap explicit.
            row[key] = values.get(key)
        seeds.append(row)
    summary = {}
    for key in KEYS + ("elapsed_micros",):
        present = [row[key] for row in seeds if row[key] is not None]
        summary[key] = {"mean": statistics.fmean(present) if present else None, "median": statistics.median(present) if present else None}
    return {
        "batch": batch.name,
        "seeds": seeds,
        "summary": summary,
        "clears": sum(row["cleared"] for row in seeds),
        "hard_gates": json.loads((batch / "evaluation.json").read_text())["hard_gates"],
    }


def compare(before, after):
    """Ratios of the post-bridge summary to the pre-bridge one, on the same seeds."""
    seeds_before = {row["seed"]: row for row in before["seeds"]}
    shared = [row for row in after["seeds"] if row["seed"] in seeds_before]
    if not shared:
        raise SystemExit("the two baselines share no seeds")
    slowest = max(shared, key=lambda row: row["elapsed_micros"] / seeds_before[row["seed"]]["elapsed_micros"])
    return {
        "mean_deaths_ratio": after["summary"]["deaths"]["mean"] / before["summary"]["deaths"]["mean"],
        "median_clear_day_ratio": after["summary"]["clear_day"]["median"] / before["summary"]["clear_day"]["median"],
        "clears": [before["clears"], after["clears"]],
        "worst_time_ratio": {"seed": slowest["seed"], "ratio": slowest["elapsed_micros"] / seeds_before[slowest["seed"]]["elapsed_micros"]},
        # A seed that clears on a different day runs for a different time whatever a day costs,
        # so the cost of the simulation itself is also compared batch to batch and per day.
        "slowest_run_ratio": max(row["elapsed_micros"] for row in shared) / max(seeds_before[row["seed"]]["elapsed_micros"] for row in shared),
        "micros_per_day_ratio": per_day(shared) / per_day([seeds_before[row["seed"]] for row in shared]),
    }


def per_day(rows):
    """Run time per simulated day over the runs that cleared (the others have no clear day to divide by)."""
    cleared = [row for row in rows if row["clear_day"]]
    if not cleared:
        raise SystemExit("no run in the baseline cleared")
    return sum(row["elapsed_micros"] for row in cleared) / sum(row["clear_day"] for row in cleared)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--batch")
    parser.add_argument("-o", "--output")
    parser.add_argument("--compare", nargs=2, metavar=("BEFORE", "AFTER"))
    args = parser.parse_args(argv)
    if args.compare:
        before, after = (json.loads(Path(path).read_text()) for path in args.compare)
        result = compare(before, after)
    elif args.batch:
        result = summarize(args.batch)
    else:
        parser.error("give --batch or --compare")
    text = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if args.output:
        Path(args.output).write_text(text)
    else:
        sys.stdout.write(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
