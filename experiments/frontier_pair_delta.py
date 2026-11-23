"""Fit within-checkpoint arm differences using only archived prefix evidence."""

import argparse
from collections import Counter
import math
from pathlib import Path
import statistics

import bench
from frontier_funnel import corpus_header, spearman
from frontier_horizon import read
from frontier_prospective_run import put_once


OUTCOMES = ("request_count", "signatures", "attendees", "musters")
STARTER_HORIZONS = (120, 240, 720)
PENALTY = 8


def kind(action):
    return next(iter(action)) if isinstance(action, dict) else action


def replay_deltas(control, candidate):
    fields = ("checkpoint", "endpoint", "from", "until", "capture_executable")
    if any(control[k] != candidate[k] for k in fields) or control["changes"]:
        raise ValueError("replay feature sources must share the exact control prefix")
    result = Counter()
    for old, new in zip(control["decisions"], candidate["decisions"], strict=True):
        if (old["player"], old["minute"]) != (new["player"], new["minute"]):
            raise ValueError("replay decisions do not align")
        result["review_turns"] += old["after_review_change"] != new["after_review_change"]
        if new["change"] is None:
            continue
        before, after = new["change"]
        result["exact_turns"] += 1
        if before["action"] != after["action"]:
            result["timed_changes"] += 1
            result[f"timed_added:{kind(after['action'])}"] += 1
            result[f"timed_removed:{kind(before['action'])}"] += 1
        if before["acts"] != after["acts"]:
            result["instant_changes"] += 1
            for tag, turn in (("added", after), ("removed", before)):
                other = before if tag == "added" else after
                remaining = list(other["acts"])
                for act in turn["acts"]:
                    if act in remaining:
                        remaining.remove(act)
                        continue
                    result[f"instant_{tag}:{kind(act)}"] += 1
                    if isinstance(act, dict) and "raid-signup" in act.get("propose", {}).get("proposal", {}):
                        result[f"signup_requests_{tag}"] += 1
    # Default historical evaluators don't expose unselected regenerated offers.
    for tag, report in (("added", candidate), ("removed", control)):
        trial = report["notice_trial"]
        if trial is not None:
            result[f"notice_selected_signups_{tag}"] = sum(len(r["new_signup"]) for r in trial["turns"])
    return dict(result)


def call_prefix(calls, boss, start, end, *, exact):
    counts = Counter()
    for c in calls:
        if c["boss"] != boss or c["opened"] > end or c["meeting"]["end"] < start:
            continue
        signatures = {p for p, _ in c["duties"] if p != c["caller"]}
        if exact or c["meeting"]["start"] <= end:
            lo = hi = len(signatures)
        else:
            # Retained duties have no acceptance minute. Enrollment closes at meeting start.
            lo = 0
            hi = len(signatures & {p for p, at in c["requests"] if at <= end})
        assessed = c["muster"] is not None and c["muster"][0] <= end
        present = len({p for p, reason in c["muster"][1] if reason is None}) if assessed else 0
        requested = sum(start < at <= end for _, at in c["requests"])
        counts.update(dict(calls=1, request_count=requested, signatures_low=lo, signatures_high=hi,
                           attendees=present, assessed=assessed,
                           musters=bool(assessed and c["formed"] is not None)))
        for name, value in (("request_count", requested), ("signatures_low", lo),
                            ("signatures_high", hi), ("attendees", present)):
            counts[f"max_per_call:{name}"] = max(counts[f"max_per_call:{name}"], value)
            counts[f"nonzero_calls:{name}"] += value > 0
    return dict(counts)


def delta(a, b):
    return {k: a.get(k, 0) - b.get(k, 0) for k in sorted(a.keys() | b.keys())}


def recorded(root, key, label, horizon):
    report_path = root / f"{key}-prefix.json"
    report = read(report_path)
    header = corpus_header(root / f"{key}-prefix.corpus.json")
    receipt_path = root / f"{key}-prefix.memory-receipt.json"
    receipt = read(receipt_path)
    if (not receipt["complete_reporting"] or receipt["workers"] != 1 or
            receipt["memory_max_bytes"] != 22 * bench.GIB or
            any(report[k] != header[k] for k in ("checkpoint", "endpoint", "from", "until", "seed",
                                                 "capture_executable")) or
            any(report[k] != label[k] for k in ("from", "seed", "checkpoint", "capture_executable")) or
            report["until"] - report["from"] != horizon):
        raise ValueError(f"prefix inputs do not match label: {key}")
    replay_path = root / f"{key}-replay-result.json"
    replay = read(replay_path)
    replay_receipt = read(root / f"{key}-replay.json")
    if (replay["evaluator_executable"] != label["capture_executable"] or
            replay_receipt["report_sha256"] != bench.sha(replay_path) or
            replay["checkpoint"] != label["checkpoint"]):
        raise ValueError(f"replay does not match label: {key}")
    counts = call_prefix(header["calls"], report["initial"]["boss"], report["from"], report["until"], exact=True)
    for name, tally in (("request_count", "signup"), ("musters", "muster")):
        if counts.get(name, 0) != report["final"]["tallies"][tally] - report["initial"]["tallies"][tally]:
            raise ValueError(f"prefix {name} do not reconcile: {key}")
    return counts, replay, receipt["wall_seconds"], replay_receipt["seconds"], bench.sha(receipt_path)


def archived_day(root, restored, key, label):
    report_path = root / f"{key}-label.json"
    report = read(report_path)
    corpus = root / f"{key}-label.corpus.json"
    if bench.sha(report_path) != label["report_sha256"]:
        raise ValueError(f"archive report differs: {key}")
    if corpus.is_file():
        header = corpus_header(corpus)
    else:
        compact = read(restored / f"{key}.json")
        if compact["original_report_sha256"] != label["report_sha256"]:
            raise ValueError(f"archive call stream differs: {key}")
        header = compact["header"]
    if any(header[k] != report[k] for k in ("checkpoint", "endpoint", "from", "until", "seed",
                                             "capture_executable")):
        raise ValueError(f"archive inputs differ: {key}")
    return call_prefix(header["calls"], report["initial"]["boss"], report["from"],
                       report["from"] + 1440, exact=False)


def count_bounds(a, b):
    result = {k: [a.get(k, 0) - b.get(k, 0)] * 2 for k in OUTCOMES if k != "signatures"}
    result["signatures"] = [a.get("signatures_low", 0) - b.get("signatures_high", 0),
                            a.get("signatures_high", 0) - b.get("signatures_low", 0)]
    return result


def pair_rows(labels, roots, expanded, restored):
    controls = {r["pair"]: k for k, r in labels.items() if r["arm"] == "control"}
    cache, days, rows = {}, {}, []

    def sample(key, horizon, root):
        if (key, horizon) not in cache:
            cache[key, horizon] = recorded(root, key, labels[key], horizon)
        return cache[key, horizon]

    def day(key, root):
        if key not in days:
            days[key] = archived_day(root, restored, key, labels[key])
        return days[key]

    for key, label in labels.items():
        if label["arm"] == "control":
            continue
        control = controls[label["pair"]]
        base = labels[control]
        if any(label[k] != base[k] for k in ("seed", "checkpoint", "floor", "from")):
            raise ValueError(f"arms do not share the same checkpoint: {key}")
        fresh = (expanded / f"{key}-label.json").is_file()
        row = dict(id=key, control=control, seed=label["seed"], arm=label["arm"],
                   native_seconds=label["native_seconds"] + base["native_seconds"], horizons={})
        for h, root in ([(240, expanded)] if fresh else roots.items()):
            a, ra, ta, ea, sa = sample(key, h, root)
            b, rb, tb, eb, sb = sample(control, h, root)
            row["horizons"][str(h)] = dict(features={
                **{f"prefix:{k}": v for k, v in delta(a, b).items()},
                **{f"replay:{k}": v for k, v in replay_deltas(rb, ra).items()}},
                own_counts=count_bounds(a, b), prefix_seconds=ta+tb, replay_seconds=ea+eb,
                receipt_sha256=[sb, sa])
        root = expanded if fresh else roots[720]
        row["day_counts"] = count_bounds(day(key, root), day(control, root))
        rows.append(row)
    return rows


def ridge(train, target):
    # RMS scaling and no intercept: unchanged candidate inputs imply no forecast effect.
    names = sorted({k for row in train for k, v in row.items() if v})
    columns = []
    for k in names:
        col = [r.get(k, 0) for r in train]
        scale = math.sqrt(statistics.mean(v*v for v in col))
        columns.append((k, scale, [v / scale for v in col]))
    weights = [0.0] * len(columns)
    residual = list(target)
    for _ in range(400):
        for i, (_, _, col) in enumerate(columns):
            step = (sum(x * e for x, e in zip(col, residual, strict=True)) - PENALTY * weights[i]) / (
                PENALTY + sum(x*x for x in col))
            weights[i] += step
            residual = [e - step*x for e, x in zip(residual, col, strict=True)]
    return {k: v / scale for (k, scale, _), v in zip(columns, weights, strict=True)}


def features(row, horizons):
    return {f"{h}:{k}": v for h in horizons for k, v in row["horizons"][h]["features"].items()}


def fit_folds(rows, outcomes, horizons):
    predictions, folds = {}, {}
    for seed in sorted({r["seed"] for r in rows}):
        training = [r for r in rows if r["seed"] != seed]
        train = [features(r, horizons) for r in training]
        estimators = {k: ridge(train, [outcomes[r["id"]][k] for r in training]) for k in OUTCOMES}
        folds[seed] = dict(training_ids=[r["id"] for r in training], coefficients=estimators)
        for row in rows:
            if row["seed"] == seed:
                x = features(row, horizons)
                predictions[row["id"]] = {k: sum(x.get(f, 0) * w for f, w in model.items())
                                          for k, model in estimators.items()}
    return dict(folds=folds, predictions=predictions)


def metric(points):
    discordant = [(lo, hi, y) for (lo, hi), y in points if y]
    sign = lambda lo, hi: 1 if lo > 1e-9 else -1 if hi < -1e-9 else 0
    correct = sum(sign(lo, hi) * y > 0 for lo, hi, y in discordant)
    exact = [(lo, y) for (lo, hi), y in points if lo == hi]
    return dict(correct=correct, discordant=len(discordant), label_ties=len(points)-len(discordant),
                tied_or_ambiguous=sum(sign(lo, hi) == 0 for lo, hi, _ in discordant),
                sign_accuracy=correct / len(discordant) if discordant else None,
                rank_pairs=len(exact), spearman=spearman(exact) if len(exact) >= 2 else None)


def score_values(rows, outcomes, predictions):
    return {k: metric([(predictions[r["id"]][k], outcomes[r["id"]][k]) for r in rows]) for k in OUTCOMES}


def evaluate(rows, labels, output):
    outcomes = {r["id"]: {k: labels[r["id"]][k]-labels[r["control"]][k] for k in OUTCOMES} for r in rows}
    common = [r for r in rows if all(str(h) in r["horizons"] for h in STARTER_HORIZONS)]
    schemes = {"2h_common": (common, ("120",)), "4h_common": (common, ("240",)),
               "12h_common": (common, ("720",)), "2_4_12h_common": (common, ("120", "240", "720")),
               "4h_all": (rows, ("240",))}
    frozen = {name: fit_folds(sample, outcomes, horizons) for name, (sample, horizons) in schemes.items()}
    put_once(output / "frozen.json", frozen)
    fits, direct = {}, {}
    for name, (sample, horizons) in schemes.items():
        fit = frozen[name]["predictions"]
        predictions = {key: {k: [v, v] for k, v in value.items()} for key, value in fit.items()}
        fits[name] = dict(pairs=len(sample), metrics=score_values(sample, outcomes, predictions),
                          seconds=statistics.mean(sum(r["horizons"][h]["prefix_seconds"] +
                            r["horizons"][h]["replay_seconds"] for h in horizons) for r in sample),
                          native_seconds=statistics.mean(r["native_seconds"] for r in sample))
        if len(horizons) == 1:
            h, = horizons
            direct[name] = dict(pairs=len(sample), seconds=statistics.mean(r["horizons"][h]["prefix_seconds"] for r in sample),
                                native_seconds=fits[name]["native_seconds"], metrics=score_values(sample, outcomes,
                                {r["id"]: r["horizons"][h]["own_counts"] for r in sample}))
    for variant, sample in (("24h_common", common), ("24h_all", rows)):
        direct[variant] = dict(pairs=len(sample), seconds=None,
                               native_seconds=statistics.mean(r["native_seconds"] for r in sample),
                               metrics=score_values(sample, outcomes, {r["id"]: r["day_counts"] for r in sample}))
    return dict(fits=fits, prefix_only=direct, forecast_sha256=bench.sha(output / "frozen.json"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("labels", "prefix-2", "prefix-4", "prefix-12", "expanded", "restored", "output"):
        parser.add_argument(f"--{arg}", type=Path, required=True)
    args = parser.parse_args()
    labels = read(args.labels)
    args.output.mkdir(parents=True, exist_ok=True)
    rows = pair_rows(labels, {120: args.prefix_2, 240: args.prefix_4, 720: args.prefix_12},
                     args.expanded, args.restored)
    put_once(args.output / "pairs.json", rows)
    results = evaluate(rows, labels, args.output)
    bench.atomic_json(args.output / "summary.json", results | dict(labels_sha256=bench.sha(args.labels),
                      pairs_sha256=bench.sha(args.output / "pairs.json")))
    print(f"{len(rows)} pairs across {len({r['seed'] for r in rows})} retained seeds; no native commands run")


if __name__ == "__main__":
    main()
