"""Freeze and score prospective two-day forecasts without reading holdout labels."""

from frontier_model import FEATURES, design, fit, frontier_features, probability, scores


PREFIX = (*FEATURES, "prefix_signups", "prefix_musters", "prefix_failed_musters")
REPLAY = (*PREFIX, "exact_change_share", "review_change_share", "signup_delta_share", "replay_rows")
MODELS = {"checkpoint": FEATURES, "prefix": PREFIX, "prefix_replay": REPLAY}


def signup_requests(turn):
    return sum(isinstance(act, dict) and "raid-signup" in act.get("propose", {}).get("proposal", {})
               for act in turn.get("acts", ()))


def replay_features(reference, trial):
    if any(reference[key] != trial[key] for key in ("seed", "floor", "from", "until", "checkpoint", "endpoint",
                                                      "capture_executable")):
        raise ValueError("replay deltas must compare the same prefix corpus")
    if reference["changes"]:
        raise ValueError("control did not reproduce the recorded prefix")
    rows = len(reference["decisions"])
    exact, review, signup_delta = 0, 0, 0
    for base, candidate in zip(reference["decisions"], trial["decisions"], strict=True):
        if (base["minute"], base["player"]) != (candidate["minute"], candidate["player"]):
            raise ValueError("replay wakes do not align")
        if candidate["changed"]:
            before, after = candidate["change"]
            exact += 1
            signup_delta += signup_requests(after) - signup_requests(before)
        review += base["after_review_change"] != candidate["after_review_change"]
    return dict(exact_change_share=exact / max(1, rows), review_change_share=review / max(1, rows),
                signup_delta_share=signup_delta / max(1, rows), replay_rows=rows)


def features(prefix, reference, trial):
    if any(prefix[key] != reference[key] for key in ("seed", "floor", "from", "until", "checkpoint")):
        raise ValueError("native prefix and evaluator input use different windows")
    before, after = prefix["initial"], prefix["final"]
    native = {f"prefix_{name}s": after["tallies"][name] - before["tallies"][name]
              for name in ("signup", "muster", "failed_muster")}
    return dict(checkpoint_features=frontier_features(before), prefix_observed=prefix["matched_attempt"],
                features=frontier_features(after) | native | replay_features(reference, trial))


def model_row(row, model):
    return row | {"features": row["checkpoint_features"]} if model == "checkpoint" else row


def freeze(training):
    if not training or not {True, False} <= {r["observed"] for r in training}:
        raise ValueError("training needs both positive and negative native labels")
    fitted = {}
    for model, names in MODELS.items():
        rows = [model_row(row, model) for row in training if model == "checkpoint" or not row["prefix_observed"]]
        if not {True, False} <= {r["observed"] for r in rows}:
            raise ValueError("not enough positive/negative labels unresolved at the prefix")
        fitted[model] = dict(features=names, weights=fit(rows, names), n=len(rows),
                             positive=sum(r["observed"] for r in rows))
    return dict(fits=fitted, arms=sorted({r["arm"] for r in training}),
                seeds=sorted({r["seed"] for r in training}),
                training_ids=sorted(r["id"] for r in training))


def predict(frozen, rows):
    predictions = []
    for row in rows:
        if "observed" in row or row["id"] in frozen["training_ids"]:
            raise ValueError("prediction inputs cannot include a native label or a training window")
        held_seed, held_arm = row["seed"] not in frozen["seeds"], row["arm"] not in frozen["arms"]
        if row["arm"] != "control" and not (held_seed or held_arm):
            raise ValueError("candidate prediction must hold out a seed or arm")
        forecasts = {model: 1.0 if model != "checkpoint" and row["prefix_observed"]
                     else probability(weights["weights"], design(model_row(row, model), weights["features"]))
                     for model, weights in frozen["fits"].items()}
        predictions.append(dict(id=row["id"], pair=row["pair"], arm=row["arm"], seed=row["seed"],
                                held_seed=held_seed, held_arm=held_arm,
                                prefix_observed=row["prefix_observed"], forecasts=forecasts))
    return predictions


def validate(predictions, labels, models=MODELS):
    pairs = {}
    for p in predictions:
        label = labels[p["id"]]
        pairs.setdefault(p["pair"], []).append(p | {"observed": label["observed"]})
    if any(sum(p["arm"] == "control" for p in rows) != 1 or len(rows) < 2 for rows in pairs.values()):
        raise ValueError("prospective comparison needs one control and at least one candidate")
    output = {}
    for model in models:
        folds = {}
        for axis in ("all", "held_seed", "held_arm"):
            chosen = [p | {"observed": labels[p["id"]]["observed"]} for p in predictions
                      if axis == "all" or p[axis]]
            unresolved = [p for p in chosen if not p["prefix_observed"]]
            metrics = {key: scores([(p["forecasts"][model], p["observed"]) for p in sample]) if sample else None
                       for key, sample in (("all", chosen), ("prefix_unresolved", unresolved))}
            total = correct = observed_tie = forecast_tie = 0
            for rows in pairs.values():
                control = next(p for p in rows if p["arm"] == "control")
                for candidate in rows:
                    if candidate is control or (axis != "all" and not candidate[axis]):
                        continue
                    observed = int(candidate["observed"]) - int(control["observed"])
                    if not observed:
                        observed_tie += 1
                        continue
                    total += 1
                    delta = candidate["forecasts"][model] - control["forecasts"][model]
                    forecast_tie += delta == 0
                    correct += delta * observed > 0
            folds[axis] = metrics | dict(discordant=total, correct=correct, label_ties=observed_tie,
                                         prediction_ties=forecast_tie, direction_accuracy=correct / total if total else None)
        output[model] = folds
    return output
