"""Extract and score raid funnels from retained capped transition windows."""

import argparse
from collections import defaultdict
import json
import math
from pathlib import Path
import statistics
from time import perf_counter

import bench
from frontier_horizon import read
from frontier_model import FEATURES, HORIZON, design, fit, probability, scores
from frontier_prospective import REPLAY
from frontier_prospective_run import put_once


MODELS = {"checkpoint": FEATURES, "prefix_replay": REPLAY}
OUTCOMES = ("signatures", "attendees")
PENALTY = 8


def corpus_header(path):
    with path.open("rb") as stream:
        head = stream.read(65536)
        while b',"rows":[' not in head and len(head) < 1048576:
            head += stream.read(65536)
            if stream.tell() == path.stat().st_size:
                break
    if b',"rows":[' not in head:
        raise ValueError(f"missing bounded corpus header: {path}")
    return json.loads(head.split(b',"rows":[', 1)[0] + b"}")


def call_labels(call, start, end):
    caller = call["caller"]
    asked = {p for p, at in call["requests"] if at <= end}
    signed = {p for p, _ in call["duties"]} - {caller}
    if not signed <= asked:
        raise ValueError("accepted signup without a retained request")
    assessed = dict(call["muster"][1]) if call["muster"] is not None else {}
    if set(assessed) - signed - {caller}:
        raise ValueError("muster assessed someone without a signature")
    pending = {p for p, status in call["duties"] if status == "Pending"}
    lower = max(len(pending), len(assessed), 1)
    upper = len(signed) + 1
    return dict(call=call["id"], opened=call["opened"], meeting=call["meeting"],
                request_count=sum(start < at <= end for _, at in call["requests"]),
                applicants=len(asked), signatures=len(signed), peak_roster_bounds=[lower, upper],
                assessed=call["muster"] is not None,
                attendees=sum(reason is None for reason in assessed.values()),
                organizer_attended=caller in assessed and assessed[caller] is None,
                muster=call["formed"] is not None, attempt=call["attempt"] is not None,
                clear=None)


def window_labels(report, header):
    start, end = report["from"], report["until"]
    if end - start != HORIZON:
        raise ValueError("not a two-day label")
    before, after = (report[key]["tallies"] for key in ("initial", "final"))
    clear = report["final"]["cleared_minute"]
    labels = dict(request_count=after["signup"] - before["signup"],
                  musters=after["muster"] - before["muster"],
                  failed_musters=after["failed_muster"] - before["failed_muster"],
                  attempts=after["attempt"] - before["attempt"],
                  failed_attempts=after.get("failed_attempt", 0) - before.get("failed_attempt", 0),
                  clears=int(clear is not None and start < clear <= end), clear_minute=clear,
                  calls=None, signatures=None, attendees=None)
    if header is None:
        return labels
    if any(header[k] != report[k] for k in
           ("seed", "checkpoint", "floor", "from", "until", "endpoint", "capture_executable")):
        raise ValueError("call corpus does not match retained report")
    calls = [call_labels(call, start, end) for call in header["calls"]
             if call["boss"] == report["initial"]["boss"]]
    for name, field in (("request_count", "request_count"), ("musters", "muster")):
        if sum(call[field] for call in calls) != labels[name]:
            raise ValueError(f"call {name} do not reconcile with window tally")
    attempted = [call for call in calls if call["attempt"]]
    for call in calls:
        if not labels["clears"] or not call["attempt"]:
            call["clear"] = False
        elif len(attempted) == labels["attempts"] == 1:
            call["clear"] = True
    return labels | dict(calls=calls, **{key: sum(c[key] for c in calls) for key in OUTCOMES})


def feature_rows(root):
    return read(root / "training.json") + read(root / "holdout-features.json")


def load_windows(roots, prefix_root=None, restored_calls=None):
    override = {r["id"]: r for r in feature_rows(prefix_root)} if prefix_root else {}
    inputs, labels = [], {}
    for root in roots:
        summary = read(root / "summary.json")
        for row in feature_rows(root):
            key = row["id"]
            if key in labels:
                continue
            report_path = root / f"{key}-label.json"
            if not report_path.is_file():
                continue
            report_hash = bench.sha(report_path)
            label = summary["labels"].get(key, row)
            if label["label_report_sha256"] != report_hash:
                raise ValueError(f"label digest mismatch: {key}")
            corpus_path = root / f"{key}-label.corpus.json"
            report = read(report_path)
            receipt_path = root / f"{key}-label.memory-receipt.json"
            receipt = read(receipt_path)
            if (receipt["workers"] != 1 or not receipt["complete_reporting"] or
                    receipt["memory_max_bytes"] != 22 * bench.GIB or
                    max(receipt["peak_rss_kib"] * 1024, receipt["observed_cgroup_peak_bytes"]) > 22 * bench.GIB or
                    report["checkpoint"] != row["checkpoint"] or report["seed"] != row["seed"]):
                raise ValueError(f"unverified native window: {key}")
            header = corpus_header(corpus_path) if corpus_path.is_file() else None
            restored_receipt = None
            if header is None and restored_calls:
                restored = read(restored_calls / f"{key}.json")
                if restored["original_report_sha256"] != report_hash:
                    raise ValueError(f"restored calls do not match label: {key}")
                header = restored["header"]
                restored_receipt = restored["restored_receipt_sha256"]
            dense = window_labels(report, header)
            source = override.get(key, row)
            if any(source[k] != row[k] for k in ("pair", "seed", "arm", "checkpoint")):
                raise ValueError(f"prefix features do not match label: {key}")
            labels[key] = dense | {k: report[k] for k in ("seed", "floor", "from", "until", "checkpoint",
                                                        "capture_executable")} | dict(arm=row["arm"], pair=row["pair"],
                       report_sha256=report_hash, receipt_sha256=bench.sha(receipt_path),
                       native_seconds=receipt["wall_seconds"],
                       restored_receipt_sha256=restored_receipt)
            inputs.append({k: source[k] for k in ("id", "pair", "arm", "seed", "checkpoint",
                           "checkpoint_features", "features", "prefix_seconds", "replay_seconds",
                           "feature_seconds")} | dict(floor=report["floor"]))
    return inputs, labels


def feature_row(row, model):
    return row | {"features": row["checkpoint_features"]} if model == "checkpoint" else row


def rate(weights, x):
    return math.exp(max(-20, min(20, sum(w * z for w, z in zip(weights, x, strict=True)))))


def poisson(rows, names):
    data = [(design(row, names), count) for row, count in rows]
    prior = math.log((sum(y for _, y in data) + .5) / (len(data) + .5))
    base = [prior] + [0.0] * len(names)
    weights = base[:]
    scale = [sum(z*z for z in x) for x, _ in data]
    for _ in range(600):
        means = [rate(weights, x) for x, _ in data]
        step = .5 / (PENALTY + sum(s * m for s, m in zip(scale, means, strict=True)))
        grad = [PENALTY * (w - b) for w, b in zip(weights, base, strict=True)]
        for (x, y), m in zip(data, means, strict=True):
            for i, z in enumerate(x):
                grad[i] += z * (m - y)
        weights = [w - step * g for w, g in zip(weights, grad, strict=True)]
    return weights


def fit_stages(rows, labels, model):
    names = MODELS[model]
    windows = [(feature_row(r, model), labels[r["id"]]["calls"]) for r in rows]
    calls = [(r, c) for r, cs in windows for c in cs]
    assessed = [(r, c) for r, c in calls if c["assessed"]]

    def binary(sample, successes, trials):
        return fit([r | dict(observed=i < successes(c)) for r, c in sample
                    for i in range(trials(c))], names, penalty=PENALTY)

    return dict(calls=poisson([(r, len(cs)) for r, cs in windows], names),
                requests=poisson([(r, c["applicants"]) for r, c in calls], names),
                acceptance=binary(calls, lambda c: c["signatures"], lambda c: c["applicants"]),
                assessment=binary(calls, lambda c: c["assessed"], lambda _: 1),
                recruit_attendance=binary(assessed, lambda c: c["attendees"] - c["organizer_attended"],
                                          lambda c: c["signatures"]),
                organizer_attendance=binary(assessed, lambda c: c["organizer_attended"], lambda _: 1))


def poisson_tail(mean, at_least):
    if at_least <= 0:
        return 1.0
    term = math.exp(-mean)
    below = term
    for k in range(1, at_least):
        term *= mean / k
        below += term
    return max(0.0, 1.0 - below)


def forecast(row, model, stage, raid_min_size):
    x = design(feature_row(row, model), MODELS[model])
    calls, requests = (rate(stage[key], x) for key in ("calls", "requests"))
    acceptance, assessed, recruits, organizer = (probability(stage[key], x) for key in
        ("acceptance", "assessment", "recruit_attendance", "organizer_attendance"))
    signed = requests * acceptance
    attending = signed * recruits
    per_call = assessed * (organizer * poisson_tail(attending, raid_min_size - 1) +
                           (1 - organizer) * poisson_tail(attending, raid_min_size))
    return dict(signatures=calls * signed, attendees=calls * assessed * (organizer + attending),
                muster=-math.expm1(-calls * per_call), muster_per_call=per_call)


def freeze(inputs, labels, raid_min_size):
    eligible = [r for r in inputs if labels[r["id"]]["calls"] is not None]
    folds, predictions = [], []
    for seed in sorted({r["seed"] for r in eligible}):
        train = [r for r in eligible if r["seed"] != seed]
        if not train:
            raise ValueError("need independent training and test seeds")
        fitted = {model: fit_stages(train, labels, model) for model in MODELS}
        folds.append(dict(seed=seed, training_ids=[r["id"] for r in train], weights=fitted))
        for row in eligible:
            if row["seed"] == seed:
                predictions.append({k: row[k] for k in ("id", "seed", "pair", "arm")} |
                                   dict(models={m: forecast(row, m, stage, raid_min_size)
                                                for m, stage in fitted.items()}))
    return dict(raid_min_size=raid_min_size, folds=folds, predictions=predictions)


def spearman(points):
    def ranks(values):
        ordered = sorted(values)
        return [(ordered.index(value) + len(ordered) - ordered[::-1].index(value) - 1) / 2
                for value in values]

    a, b = (ranks(column) for column in zip(*points, strict=True))
    return statistics.correlation(a, b) if len(set(a)) > 1 and len(set(b)) > 1 else None


def evaluate(frozen, labels):
    rows = frozen["predictions"]
    groups = defaultdict(list)
    for row in rows:
        groups[row["pair"]].append(row)
    result = {}
    for model in MODELS:
        metrics = {}
        for key in OUTCOMES:
            points = [(r["models"][model][key], labels[r["id"]][key]) for r in rows]
            deltas = []
            for group in groups.values():
                control, = [r for r in group if r["arm"] == "control"]
                deltas.extend((r["models"][model][key] - control["models"][model][key],
                               labels[r["id"]][key] - labels[control["id"]][key])
                              for r in group if r["arm"] != "control")
            informative = [(a, b) for a, b in deltas if b]
            correct = sum(a * b > 0 for a, b in informative)
            metrics[key] = dict(spearman=spearman(points), paired_delta_spearman=spearman(deltas),
                                mae=statistics.mean(abs(a - b) for a, b in points),
                                correct=correct, discordant=len(informative),
                                direction_accuracy=correct / len(informative) if informative else None,
                                label_ties=len(deltas)-len(informative),
                                prediction_ties=sum(a == 0 for a, _ in informative))
        metrics["muster"] = scores([(r["models"][model]["muster"], labels[r["id"]]["musters"] > 0)
                                    for r in rows])
        metrics["muster_per_call"] = scores([(r["models"][model]["muster_per_call"], call["muster"])
                                              for r in rows for call in labels[r["id"]]["calls"]])
        result[model] = metrics
    return result


def costs(inputs, frozen, labels, inference_seconds):
    eligible = {r["id"] for r in frozen["predictions"]}
    controls = {r["pair"]: r for r in inputs if r["id"] in eligible and r["arm"] == "control"}
    pairs = [(controls[r["pair"]], r) for r in inputs if r["id"] in eligible and r["arm"] != "control"]
    return dict(pairs=len(pairs), native_seconds=statistics.mean(
                    sum(labels[r["id"]]["native_seconds"] for r in pair) for pair in pairs),
                prefix_replay_seconds=statistics.mean(sum(r["prefix_seconds"] + r["replay_seconds"] +
                    r["feature_seconds"] for r in pair) for pair in pairs) + 2 * inference_seconds / len(eligible))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("roots", type=Path, nargs="+")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--raid-min-size", type=int, required=True)
    parser.add_argument("--prefix-root", type=Path)
    parser.add_argument("--restored-calls", type=Path)
    args = parser.parse_args()
    if args.raid_min_size < 1:
        parser.error("raid-min-size must be positive")
    args.output.mkdir(parents=True, exist_ok=True)
    inputs, labels = load_windows(args.roots, args.prefix_root, args.restored_calls)
    put_once(args.output / "labels.json", labels)
    frozen = freeze(inputs, labels, args.raid_min_size)
    put_once(args.output / "forecasts.json", frozen)
    started = perf_counter()
    by_id = {r["id"]: r for r in inputs}
    for fold in frozen["folds"]:
        for r in frozen["predictions"]:
            if r["seed"] == fold["seed"]:
                for model, stage in fold["weights"].items():
                    forecast(by_id[r["id"]], model, stage, args.raid_min_size)
    inference = perf_counter() - started
    result = dict(windows=len(labels), dense_windows=len(frozen["predictions"]),
                  label_sha256=bench.sha(args.output / "labels.json"),
                  forecast_sha256=bench.sha(args.output / "forecasts.json"),
                  metrics=evaluate(frozen, labels), cost=costs(inputs, frozen, labels, inference))
    bench.atomic_json(args.output / "summary.json", result)
    print(f"{result['dense_windows']}/{result['windows']} windows retain call outcomes; "
          f"{len(frozen['folds'])} held-seed folds")


if __name__ == "__main__":
    main()
