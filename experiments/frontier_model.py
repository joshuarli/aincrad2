"""Evaluate a two-day frontier transition approximation from retained censuses."""

import argparse
import hashlib
import itertools
import json
import math
from pathlib import Path
from time import perf_counter


HORIZON = 2 * 1440
FEATURES = ("qualified_frontliners", "qualified_other", "injured_share",
            "informed_contactable", "live_calls", "largest_signed_roster")


def windows(arm, census):
    """One feature row per checkpoint; only label complete follow-up windows."""
    events = census["events"]
    for point in census["snapshots"]:
        start = point["minute"]
        end = start + HORIZON
        if end > census["final_minute"]:
            continue
        for floor in point["floors"]:
            number = floor["floor"]
            musters, attempts = (sorted(e["minute"] for e in events if e["floor"] == number
                                        and e["stage"] == stage and start < e["minute"] <= end)
                                 for stage in ("muster", "attempt"))
            clear = census["floor_clears"].get(str(number))
            yield dict(arm=arm, seed=census["seed"], floor=number, minute=start, until=end,
                       checkpoint=point["checkpoint"], saved_executable=census["saved_executable"],
                       qualified_by_career=floor["qualified_by_career"],
                       features=frontier_features(floor),
                       musters=musters, attempts=attempts,
                       observed=bool(musters and attempts and musters[0] <= attempts[-1]),
                       clear_after_minutes=clear - start if clear is not None and start < clear <= end else None)


def frontier_features(floor):
    if floor["floor_count"] != sum(floor["qualified_by_career"].values()):
        raise ValueError("frontier occupation counts do not reconcile")
    frontliners = floor["qualified_by_career"].get("frontliner", 0)
    calls = [c for c in floor["occupation_census"] if c["boss"] == floor["boss"]]
    prospects = {p["player"] for c in calls for p in c["qualified_prospects"]
                 if not p["signed"] and not p["grouped"] and p["held_meeting"] and p["contact"]}
    signed = max((sum(p["signed"] for p in c["qualified_prospects"])
                  for c in calls), default=0)
    return dict(zip(FEATURES, (frontliners, floor["floor_count"] - frontliners,
                              floor["qualified_injured"] / max(1, floor["floor_count"]),
                              len(prospects), len(calls), signed), strict=True))


def design(row, names):
    values = row["features"]
    return [1.0] + [values[name] if name == "injured_share"
                    else math.copysign(math.log1p(abs(values[name])), values[name]) for name in names]


def probability(weights, x):
    score = max(-35, min(35, sum(w * v for w, v in zip(weights, x, strict=True))))
    return 1 / (1 + math.exp(-score))


def fit(rows, names, *, penalty=1):
    """Fixed L2 penalty and a Jeffreys-smoothed prior; no tuning on holdouts."""
    prior = (sum(r["observed"] for r in rows) + .5) / (len(rows) + 1)
    weights = [math.log(prior / (1 - prior))] + [0.0] * len(names)
    if not names:
        return weights
    data = [(design(r, names), r["observed"]) for r in rows]
    # Upper bound on the Hessian norm of the penalized logistic loss.
    step = 1 / (penalty + .25 * sum(sum(v*v for v in x) for x, _ in data))
    for _ in range(1200):
        grad = [penalty * (weights[0] - math.log(prior / (1 - prior)))] + [penalty * w for w in weights[1:]]
        for x, actual in data:
            error = probability(weights, x) - actual
            for i, value in enumerate(x):
                grad[i] += error * value
        weights = [weight - step*g for weight, g in zip(weights, grad, strict=True)]
    return weights


def scores(pairs):
    n = len(pairs)
    ranks = [(p, q) for (p, a), (q, b) in itertools.product(pairs, repeat=2) if a and not b]
    concordant = sum((p > q) + .5 * (p == q) for p, q in ranks)
    bins = []
    for i in range(5):
        subset = [(p, a) for p, a in pairs if min(4, int(5*p)) == i]
        if subset:
            bins.append(dict(bin=i, n=len(subset), mean=sum(p for p, _ in subset) / len(subset),
                             observed=sum(a for _, a in subset) / len(subset)))
    return dict(n=n, events=sum(a for _, a in pairs), brier_total=sum((p-a)**2 for p, a in pairs),
                brier=sum((p-a)**2 for p, a in pairs) / n, calibration=bins,
                rank_pairs=len(ranks), rank_wins=concordant, auc=concordant / len(ranks) if ranks else None)


def evaluate(rows, names, group):
    folds = []
    for held in sorted({r[group] for r in rows}):
        train = [r for r in rows if r[group] != held]
        test = [r for r in rows if r[group] == held]
        if not train:
            raise ValueError(f"need more than one {group} to hold out")
        weights = fit(train, names)
        pairs = [(probability(weights, design(r, names)), r["observed"]) for r in test]
        folds.append(dict(held_out=held, train_n=len(train), train_events=sum(r["observed"] for r in train),
                          metrics=scores(pairs)))
    pairs = sum(f["metrics"]["rank_pairs"] for f in folds)
    return dict(folds=folds, brier=sum(f["metrics"]["brier_total"] for f in folds) / len(rows),
                rank_pairs=pairs, auc=sum(f["metrics"]["rank_wins"] for f in folds) / pairs if pairs else None)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path, help="JSON list of {arm, census} entries")
    args = parser.parse_args()
    rows, inputs, identities = [], [], {}
    for source in json.loads(args.manifest.read_text()):
        data = Path(source["census"]).read_bytes()
        census = json.loads(data)
        arm = source["arm"]
        code = census["saved_executable"]
        if identities.setdefault(code, arm) != arm:
            raise ValueError("one executable identity cannot span two arm labels")
        inputs.append(dict(arm=arm, seed=census["seed"], executable=code, sha256=hashlib.sha256(data).hexdigest()))
        rows.extend(windows(arm, census))
    seen = {(r["arm"], r["seed"], r["floor"], r["minute"]) for r in rows}
    if len(seen) != len(rows):
        raise ValueError("duplicate forecast windows")
    fits = {}
    for name, features in (("base_rate", ()), ("supply", FEATURES[:3]), ("frontier", FEATURES)):
        fits[name] = {group: evaluate(rows, features, group) for group in ("arm", "seed")}
    weights = fit(rows, FEATURES)
    start = perf_counter()
    for _ in range(10000):
        probability(weights, design(rows[0], FEATURES))
    inference_us = (perf_counter() - start) * 100
    print(json.dumps(dict(horizon_minutes=HORIZON, inputs=inputs, windows=rows, fits=fits,
                          fitted_coefficients=dict(zip(("intercept", *FEATURES), weights, strict=True)),
                          inference_us=inference_us, label="a formation followed by an attempt against the same floor lord; not linked to the same raid",
                          limitation="windows overlap; holds out whole groups; native candidate effects cannot be ranked from identical start states")))


if __name__ == "__main__":
    main()
