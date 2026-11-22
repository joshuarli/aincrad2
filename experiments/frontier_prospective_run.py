"""Run the fixed train/freeze/predict/label campaign using a capped native worker."""

import argparse
import json
import runpy
import subprocess
import time
from pathlib import Path

import bench
from frontier_model import HORIZON
from frontier_prospective import features, freeze, predict, validate


PREFIX_MINUTES = 720


def put_once(path, value):
    if path.exists():
        if json.loads(path.read_bytes()) != json.loads(json.dumps(value)):
            raise ValueError(f"campaign inputs changed: {path}")
    else:
        bench.atomic_json(path, value)


class Campaign:
    prefix_minutes = PREFIX_MINUTES
    checkpoint_probe = None

    def __init__(self, args):
        self.out = args.output.resolve()
        self.out.mkdir(exist_ok=True, parents=True)
        self.root = args.run_root.resolve(strict=True)
        self.measure = runpy.run_path(str(args.measure.resolve(strict=True)))["measure"]
        self.measure.__globals__.update(OUT=self.out, DISK_RESERVE=18 * bench.GIB)
        self.plan = json.loads(args.plan.read_bytes())
        pairs = self.plan["training"] + self.plan["holdout"]
        expected = {arm for pair in pairs for arm in self.arms(pair)}
        bundles = dict(arg.split("=", 1) for arg in args.bundle)
        if bundles.keys() != expected or len(bundles) != len(args.bundle):
            raise ValueError(f"expected one bundle for each of {sorted(expected)}")
        if len({pair["id"] for pair in pairs}) != len(pairs):
            raise ValueError("campaign window IDs must be distinct")
        self.binaries = {name: Path(path).resolve(strict=True) / "worldlab" for name, path in bundles.items()}
        self.identities = {name: bench.bundle(path.parent) | dict(path=str(path), blake3=subprocess.check_output(
            [path, "policy-identity"], text=True).strip()) for name, path in self.binaries.items()}
        if len({v["binary_sha256"] for v in self.identities.values()}) != len(self.identities):
            raise ValueError("expected distinct executable identities")
        put_once(self.out / "manifest.json", dict(plan=self.plan, executables=self.identities,
                 analysis_sha256={name: bench.sha(Path(__file__).with_name(name)) for name in (
                     "frontier_model.py", "frontier_prospective.py", "frontier_prospective_run.py")}))

    def run_window(self, pair, arm, prefix, forecast_path=None):
        probe = prefix and self.prefix_minutes == 0
        binary = Path(self.checkpoint_probe["path"]) if probe else self.binaries[arm]
        name = f"{pair['id']}-{arm}-{'prefix' if prefix else 'label'}"
        print(name, flush=True)
        corpus = self.out / f"{name}.corpus.json"
        receipt = self.out / f"{name}.memory-receipt.json"
        report = self.out / f"{name}.json"
        start = pair["minute"]
        run = self.root / pair["run"]
        command = "policy-checkpoint" if probe else "policy-prefix" if prefix else "policy-transition"
        args = [command, "--historical", str(run),
                pair["checkpoint"], str(start), str(start + (self.prefix_minutes if prefix else HORIZON)),
                str(pair["floor"]), str(corpus)]
        if forecast_path is not None and report.exists() and forecast_path.stat().st_mtime_ns > report.stat().st_mtime_ns:
            raise ValueError("retained label predates frozen forecasts")
        if bench.host()["swap_used_bytes"] != 0:
            raise ValueError("native windows require zero host swap")
        if not receipt.exists():
            if corpus.exists():
                raise ValueError(f"an unreceipted capture exists: {corpus}")
            self.measure(name, binary, 0, False, trace_argv=args)
        resource, row = json.loads(receipt.read_bytes()), json.loads(report.read_bytes())
        identity = self.checkpoint_probe if probe else self.identities[arm]
        if (bench.host()["swap_used_bytes"] != 0 or not resource["complete_reporting"] or
                resource["command"] != [str(binary), *args] or
                resource["binary_sha256"] != identity["binary_sha256"] or
                resource["workers"] != 1 or resource["memory_max_bytes"] != 22 * bench.GIB or
                max(resource["observed_cgroup_peak_bytes"], resource["peak_rss_kib"] * 1024) > 22 * bench.GIB or
                row["capture_executable"] != identity["blake3"] or row["seed"] != pair["seed"] or
                row["floor"] != pair["floor"] or row["from"] != start or row["until"] != int(args[-3]) or
                (probe and (row["endpoint"] != row["checkpoint"] or row["initial"] != row["final"]))):
            raise ValueError(f"native window receipt or report identity differs: {name}")
        return dict(row=row, corpus=corpus, seconds=resource["wall_seconds"],
                    peak_rss_kib=resource["peak_rss_kib"], report_sha256=bench.sha(report))

    def replay(self, pair, arm, baseline):
        out = self.out / f"{pair['id']}-{arm}-replay.json"
        report = self.out / f"{pair['id']}-{arm}-replay-result.json"
        command = [self.binaries[arm], "policy-eval", "--historical", baseline["corpus"],
                   self.root / pair["run"] / "release"]
        if not out.exists():
            started = time.perf_counter()
            raw = subprocess.check_output(command)
            bench.atomic_json(report, json.loads(raw))
            bench.atomic_json(out, dict(seconds=time.perf_counter() - started,
                                        corpus_sha256=bench.sha(baseline["corpus"]),
                                        report_sha256=bench.sha(report)))
        receipt, row = json.loads(out.read_bytes()), json.loads(report.read_bytes())
        if (row["evaluator_executable"] != self.identities[arm]["blake3"] or
                receipt["corpus_sha256"] != bench.sha(baseline["corpus"]) or
                receipt["report_sha256"] != bench.sha(report)):
            raise ValueError("replay executable or corpus receipt differs")
        return row, receipt["seconds"]

    @staticmethod
    def arms(pair):
        return ("control", *pair["candidates"])

    def sample(self, pair):
        baseline = self.run_window(pair, "control", True)
        reference, reference_seconds = self.replay(pair, "control", baseline)
        selected = []
        for arm in self.arms(pair):
            result = baseline if arm == "control" or self.prefix_minutes == 0 else self.run_window(pair, arm, True)
            replay, seconds = (reference, reference_seconds) if arm == "control" else self.replay(pair, arm, baseline)
            row = result["row"]
            if any(row[key] != baseline["row"][key] for key in ("checkpoint", "content", "battle")):
                raise ValueError("paired native prefixes did not start with the same packs and state")
            started = time.perf_counter()
            feature_row = features(row, reference, replay)
            if selected:
                feature_row["checkpoint_features"] = selected[0]["checkpoint_features"]
            selected.append(dict(id=f"{pair['id']}-{arm}", pair=pair["id"], arm=arm, seed=pair["seed"],
                                 checkpoint=row["checkpoint"], prefix_seconds=0 if arm != "control" and self.prefix_minutes == 0 else result["seconds"],
                                 replay_seconds=seconds, feature_seconds=time.perf_counter() - started,
                                 peak_rss_kib=result["peak_rss_kib"],
                                 prefix_report_sha256=result["report_sha256"], **feature_row))
        return selected

    def labels(self, pair, rows, forecast_path=None):
        labels = {}
        for row in rows:
            result = self.run_window(pair, row["arm"], False, forecast_path)
            label = result["row"]
            if label["checkpoint"] != row["checkpoint"] or (row["prefix_observed"] and not label["matched_attempt"]):
                raise ValueError("label contradicts its starting checkpoint or matched prefix attempt")
            before, after = label["initial"]["tallies"], label["final"]["tallies"]
            labels[row["id"]] = dict(observed=label["matched_attempt"], clear_minute=label["final"]["cleared_minute"],
                                     native={k: after[k] - before[k] for k in before}, seconds=result["seconds"],
                                     peak_rss_kib=result["peak_rss_kib"], label_report_sha256=result["report_sha256"])
        return labels

    def run(self):
        training = []
        for pair in self.plan["training"]:
            rows = self.sample(pair)
            labels = self.labels(pair, rows)
            training.extend(row | labels[row["id"]] for row in rows)
        training = self.save_features("training.json", training)
        frozen = freeze(training)
        frozen_path = self.out / "frozen.json"
        put_once(frozen_path, frozen)
        heldout = [row for pair in self.plan["holdout"] for row in self.sample(pair)]
        heldout = self.save_features("holdout-features.json", heldout)
        start = time.perf_counter()
        predictions = predict(frozen, heldout)
        inference_seconds = time.perf_counter() - start
        forecast_path = self.out / "forecasts.json"
        if not forecast_path.exists() and any((self.out / f"{row['id']}-label.json").exists() for row in heldout):
            raise ValueError("refusing to create predictions after holdout labels")
        put_once(forecast_path, dict(frozen_sha256=bench.sha(frozen_path), predictions=predictions))
        print(f"Frozen {len(predictions)} prospective forecasts before holdout labels", flush=True)
        labels = {key: value for pair in self.plan["holdout"] for key, value in
                  self.labels(pair, [row for row in heldout if row["pair"] == pair["id"]], forecast_path).items()}
        def estimate_cost(row):
            return (row["prefix_seconds"] + row["replay_seconds"] + row["feature_seconds"]
                    + inference_seconds / len(heldout))

        estimate_seconds = sum(map(estimate_cost, heldout))
        native_seconds = sum(label["seconds"] for label in labels.values())
        costs = []
        for pair in self.plan["holdout"]:
            rows = {r["arm"]: r for r in heldout if r["pair"] == pair["id"]}
            for arm in pair["candidates"]:
                comparison = [rows["control"], rows[arm]]
                estimate = sum(map(estimate_cost, comparison))
                native = sum(labels[r["id"]]["seconds"] for r in comparison)
                costs.append(dict(pair=pair["id"], arm=arm, estimate_seconds=estimate,
                                  native_seconds=native, ratio=native / estimate))
        bench.atomic_json(self.out / "summary.json", dict(frozen_sha256=bench.sha(frozen_path),
                          forecasts_sha256=bench.sha(forecast_path), labels=labels,
                          metrics=validate(predictions, labels), prefix_replay_features_and_inference_seconds=estimate_seconds,
                          native_two_day_seconds=native_seconds, end_to_end_ratio=native_seconds / estimate_seconds,
                          paired_costs=costs))

    def save_features(self, name, rows):
        path = self.out / name
        if path.exists():
            previous = {r["id"]: r["feature_seconds"] for r in json.loads(path.read_bytes())}
            rows = [r | {"feature_seconds": previous[r["id"]]} for r in rows]
        put_once(path, rows)
        return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    for name in ("output", "run-root", "measure"):
        parser.add_argument(f"--{name}", type=Path, required=True)
    parser.add_argument("--bundle", action="append", metavar="ARM=DIR", required=True)
    Campaign(parser.parse_args()).run()


if __name__ == "__main__":
    main()
