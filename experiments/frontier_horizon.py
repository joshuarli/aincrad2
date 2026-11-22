"""Compare prefix lengths on locked labels, or freeze an expanded fresh-seed forecast."""

import argparse
import json
from pathlib import Path
import subprocess
from time import perf_counter

import bench
from frontier_model import FEATURES, fit
from frontier_prospective import PREFIX, REPLAY, predict, validate
from frontier_prospective_run import Campaign, put_once


ZERO = (*FEATURES, *REPLAY[len(PREFIX):])
SIMPLE = ("qualified_frontliners", "injured_share", "informed_contactable",
          "largest_signed_roster", "prefix_signups", "prefix_musters")


def read(path):
    return json.loads(path.read_bytes())


def require_locked_rows(rows, labels):
    if ({row["id"]: row["checkpoint"] for row in rows} !=
            {row["id"]: row["checkpoint"] for row in labels}):
        raise ValueError("horizon comparison must retain exactly the published checkpoint rows")


def fit_model(rows, minutes, expanded=False):
    names = SIMPLE if expanded else ZERO if minutes == 0 else REPLAY
    unresolved = [row for row in rows if not row["prefix_observed"]]
    if not {True, False} <= {row["observed"] for row in unresolved}:
        raise ValueError("horizon fit requires positive and negative unresolved training labels")
    if expanded:
        models = {"regularized": names, "conditional_base_rate": ()}
    else:
        models = {"checkpoint_replay" if minutes == 0 else "prefix_replay": names}
    return dict(fits={
                    name: dict(features=features,
                               weights=fit(unresolved, features, penalty=8 if expanded else 1),
                               n=len(unresolved), positive=sum(row["observed"] for row in unresolved))
                    for name, features in models.items()},
                arms=sorted({row["arm"] for row in rows}), seeds=sorted({row["seed"] for row in rows}),
                training_ids=sorted(row["id"] for row in rows))


def costs(rows, labels, inference, pairs):
    result = []
    for pair in pairs:
        arms = {row["arm"]: row for row in rows if row["pair"] == pair["id"]}
        for arm in pair["candidates"]:
            compared = (arms["control"], arms[arm])
            estimate = sum(row["prefix_seconds"] + row["replay_seconds"] + row["feature_seconds"]
                           + inference / len(rows) for row in compared)
            native = sum(labels[row["id"]]["seconds"] for row in compared)
            result.append(dict(pair=pair["id"], arm=arm, estimate_seconds=estimate,
                               native_seconds=native, ratio=native / estimate))
    return result


def sample(campaign, pairs):
    return [row for pair in pairs for row in campaign.sample(pair)]


def run(campaign, locked, expanded):
    minutes = campaign.prefix_minutes
    original_training = read(locked / "training.json")
    if expanded:
        training = list(original_training)
        for pair in campaign.plan["training"]:
            rows = campaign.sample(pair)
            labels = campaign.labels(pair, rows)
            training.extend(row | labels[row["id"]] for row in rows)
        holdout_seeds = {pair["seed"] for pair in campaign.plan["holdout"]}
        if holdout_seeds & {row["seed"] for row in training}:
            raise ValueError("fresh holdout seed appeared in training")
    else:
        training = sample(campaign, campaign.plan["training"])
        require_locked_rows(training, original_training)
        observed = {row["id"]: row["observed"] for row in original_training}
        training = [row | dict(observed=observed[row["id"]]) for row in training]
    training = campaign.save_features("training.json", training)
    frozen = fit_model(training, minutes, expanded)
    frozen_path = campaign.out / "frozen.json"
    put_once(frozen_path, frozen)
    rows = campaign.save_features("holdout-features.json", sample(campaign, campaign.plan["holdout"]))
    if not expanded:
        require_locked_rows(rows, read(locked / "holdout-features.json"))
    started = perf_counter()
    predictions = predict(frozen, rows)
    inference = perf_counter() - started
    forecast = campaign.out / "forecasts.json"
    if expanded and not forecast.exists() and any((campaign.out / f"{row['id']}-label.json").exists() for row in rows):
        raise ValueError("refusing to create fresh forecasts after labels")
    put_once(forecast, dict(frozen_sha256=bench.sha(frozen_path), predictions=predictions))
    print(f"Frozen {len(predictions)} forecasts before {'new labels' if expanded else 'reading old label outcomes'}", flush=True)
    if expanded:
        labels = {key: value for pair in campaign.plan["holdout"] for key, value in
                  campaign.labels(pair, [row for row in rows if row["pair"] == pair["id"]], forecast).items()}
    else:
        source = locked / "summary.json"
        old = read(source)
        if old["forecasts_sha256"] != bench.sha(locked / "forecasts.json"):
            raise ValueError("original holdout forecasts do not match their labels")
        labels = old["labels"]
    comparison = costs(rows, labels, inference, campaign.plan["holdout"])
    bench.atomic_json(campaign.out / "summary.json",
                      dict(prefix_minutes=minutes, forecasts_sha256=bench.sha(forecast),
                           frozen_sha256=bench.sha(frozen_path), labels=labels,
                           metrics=validate(predictions, labels, frozen["fits"]),
                           paired_costs=comparison))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    for name in ("output", "run-root", "measure", "locked"):
        parser.add_argument(f"--{name}", type=Path, required=True)
    parser.add_argument("--bundle", action="append", metavar="ARM=DIR", required=True)
    parser.add_argument("--prefix-minutes", type=int, choices=(0, 120, 240), required=True)
    parser.add_argument("--checkpoint-probe", type=Path)
    parser.add_argument("--expanded", action="store_true")
    args = parser.parse_args()
    if args.expanded and args.prefix_minutes != 240:
        parser.error("the expanded model uses the predeclared 240-minute prefix")
    if args.expanded and read(args.locked / "horizon.json")["minutes"] != args.prefix_minutes:
        parser.error("the expanded model requires original training features from the same horizon")
    campaign = Campaign(args)
    campaign.prefix_minutes = args.prefix_minutes
    if args.prefix_minutes == 0:
        if args.checkpoint_probe is None:
            parser.error("--checkpoint-probe is required for 0 minutes")
        root = args.checkpoint_probe.resolve(strict=True)
        path = root / "worldlab"
        campaign.checkpoint_probe = bench.bundle(root) | dict(path=str(path), blake3=subprocess.check_output(
            [path, "policy-identity"], text=True).strip())
    put_once(campaign.out / "horizon.json", dict(minutes=campaign.prefix_minutes,
             checkpoint_probe=campaign.checkpoint_probe, expanded=args.expanded,
             analysis_sha256=bench.sha(Path(__file__))))
    run(campaign, args.locked, args.expanded)


if __name__ == "__main__":
    main()
