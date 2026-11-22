import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from frontier_model import FEATURES
from frontier_horizon import ZERO, costs, fit_model, require_locked_rows
from frontier_prospective import MODELS, features, freeze, predict, validate
from frontier_prospective_run import Campaign


class FrontierProspectiveTests(unittest.TestCase):
    def test_locked_horizon_preserves_checkpoints_and_excludes_native_prefix_inputs_at_zero(self):
        rows = [dict(id=f"train-{i}", checkpoint=str(i), seed=601, arm="control",
                     observed=bool(i), prefix_observed=False, features=dict.fromkeys(ZERO, i))
                for i in range(2)]
        require_locked_rows(rows, list(reversed(rows)))
        with self.assertRaisesRegex(ValueError, "published checkpoint"):
            require_locked_rows(rows, [rows[0], rows[1] | dict(checkpoint="different")])
        frozen = fit_model(rows, 0)
        self.assertEqual(frozen["fits"]["checkpoint_replay"]["features"], ZERO)
        self.assertNotIn("prefix_signups", ZERO)
        self.assertEqual(frozen["seeds"], [601])

    def test_pair_cost_accounts_for_single_checkpoint_probe_and_both_replays(self):
        control = dict(id="control", pair="same", arm="control", prefix_seconds=8,
                       replay_seconds=1, feature_seconds=0)
        trial = control | dict(id="board", arm="board", prefix_seconds=0)
        labels = {row["id"]: {"seconds": 20} for row in (control, trial)}
        (result,) = costs([control, trial], labels, 0, [dict(id="same", candidates=["board"])])
        self.assertEqual(result["estimate_seconds"], 10)
        self.assertEqual(result["ratio"], 4)

    def test_checkpoint_probe_uses_path_and_same_minute(self):
        with TemporaryDirectory() as directory, patch("frontier_prospective_run.bench.host", return_value={"swap_used_bytes": 0}):
            campaign = Campaign.__new__(Campaign)
            campaign.out = campaign.root = Path(directory)
            campaign.prefix_minutes = 0
            campaign.checkpoint_probe = dict(path=str(campaign.root / "probe"), binary_sha256="sha", blake3="code")

            def measure(name, binary, _day, _trace, trace_argv):
                self.assertEqual(binary, campaign.root / "probe")
                self.assertEqual(trace_argv[0], "policy-checkpoint")
                self.assertEqual(trace_argv[4:6], ["120", "120"])
                receipt = dict(complete_reporting=True, command=[str(binary), *trace_argv], binary_sha256="sha",
                               workers=1, memory_max_bytes=22 * 1024**3, observed_cgroup_peak_bytes=1,
                               peak_rss_kib=1, wall_seconds=1)
                row = dict(capture_executable="code", seed=601, floor=20, until=120, **{"from": 120},
                           endpoint="same", checkpoint="same", initial={}, final={})
                (campaign.out / f"{name}.memory-receipt.json").write_text(json.dumps(receipt))
                (campaign.out / f"{name}.json").write_text(json.dumps(row))

            campaign.measure = measure
            result = campaign.run_window(dict(id="pair", seed=601, floor=20, minute=120,
                                              run="run", checkpoint="day:0"), "control", True)
            self.assertEqual(result["row"]["endpoint"], "same")

    def test_native_prefix_and_paired_replay_only_use_the_prefix_window(self):
        window = dict(seed=601, floor=22, **{"from": 1}, until=721,
                      checkpoint="exact", endpoint="control-end", capture_executable="control")
        original = dict(minute=20, player=1, changed=False, after_review_change=None)
        control = window | dict(changes=0, decisions=[original])
        trial = window | dict(changes=1, decisions=[original | dict(
            changed=True, change=[{"acts": []}, {"acts": [
                "noop", {"propose": {"proposal": {"raid-signup": {"boss": 22}}}}]}],
            after_review_change={"action": "wait"})])
        base = dict(boss=22, floor_count=2, qualified_injured=0,
                    qualified_by_career={"frontliner": 1, "scout": 1}, occupation_census=[],
                    tallies=dict(signup=1, muster=6, failed_muster=9))
        end = base | dict(floor_count=3, qualified_by_career={"frontliner": 2, "scout": 1},
                          tallies=dict(signup=2, muster=6, failed_muster=11))
        prefix = window | dict(initial=base, final=end, matched_attempt=False, endpoint="candidate-end")
        row = features(prefix, control, trial)
        self.assertEqual(row["checkpoint_features"]["qualified_frontliners"], 1)
        self.assertEqual(row["features"]["qualified_frontliners"], 2)
        self.assertEqual(row["features"]["prefix_failed_musters"], 2)
        self.assertEqual(row["features"]["signup_delta_share"], 1)
        self.assertEqual(row["features"]["exact_change_share"], 1)
        self.assertEqual(row["features"]["review_change_share"], 1)
        with self.assertRaisesRegex(ValueError, "different windows"):
            features(prefix | {"until": 2881}, control, trial)

    def test_frozen_predictions_reject_labels_and_score_direction(self):
        empty = dict.fromkeys(MODELS["prefix_replay"], 0)
        common = dict(checkpoint_features=dict.fromkeys(FEATURES, 0), prefix_observed=False)
        train = [common | dict(id=f"train-{i}", arm="control", seed=601, observed=bool(i),
                               features=empty | {"prefix_musters": i}) for i in range(2)]
        model = freeze(train)
        control = common | dict(id="test-control", pair="test", arm="control", seed=603, features=empty)
        candidate = control | dict(id="test-combined", arm="combined", features=empty | {"prefix_musters": 1})
        with self.assertRaisesRegex(ValueError, "native label"):
            predict(model, [candidate | {"observed": True}])
        forecasts = predict(model, [control, candidate])
        labels = {"test-control": {"observed": False}, "test-combined": {"observed": True}}
        result = validate(forecasts, labels)
        self.assertEqual(result["checkpoint"]["all"]["prediction_ties"], 1)
        self.assertEqual(result["prefix"]["all"]["direction_accuracy"], 1)
        self.assertEqual(result["prefix_replay"]["held_seed"]["all"]["auc"], 1)
        labels["test-combined"]["observed"] = False
        result = validate(forecasts, labels)["prefix"]["all"]
        self.assertEqual(result["label_ties"], 1)
        self.assertIsNone(result["direction_accuracy"])
        self.assertIsNone(result["all"]["auc"])

    def test_sample_shares_checkpoint_features_despite_arm_specific_contact(self):
        window = dict(seed=603, floor=22, **{"from": 1}, until=721,
                      checkpoint="same", content="pack", battle="battle")
        start = dict(boss=22, floor_count=1, qualified_injured=0, qualified_by_career={"scout": 1},
                     tallies=dict(signup=0, muster=0, failed_muster=0))

        class CampaignStub(Campaign):
            def run_window(self, pair, arm, prefix):
                prospect = dict(player=17, signed=False, grouped=False, held_meeting=True, contact=arm != "control")
                state = start | dict(occupation_census=[dict(boss=22, qualified_prospects=[prospect])])
                return dict(row=window | dict(initial=state, final=state, matched_attempt=False),
                            seconds=1, peak_rss_kib=1, report_sha256="sha")

            def replay(self, pair, arm, baseline):
                return window | dict(endpoint="control-end", capture_executable="control", changes=0, decisions=[]), 1

        campaign = CampaignStub.__new__(CampaignStub)
        control, candidate = campaign.sample(dict(id="held", seed=603, candidates=["local-board"]))
        self.assertEqual(control["checkpoint_features"], candidate["checkpoint_features"])
        self.assertNotEqual(control["features"], candidate["features"])

    def test_campaign_writes_frozen_forecasts_before_asking_for_holdout_labels(self):
        class CampaignStub(Campaign):
            def sample(self, pair):
                return [dict(id=f"{pair['id']}-{arm}", pair=pair["id"], arm=arm, seed=pair["seed"],
                             features=dict.fromkeys(MODELS["prefix_replay"], 0),
                             checkpoint_features=dict.fromkeys(FEATURES, 0), prefix_observed=False,
                             prefix_seconds=1, replay_seconds=1, feature_seconds=.01)
                        for arm in self.arms(pair)]

            def labels(self, pair, rows, forecast_path=None):
                if pair["id"] == "held":
                    forecasts = json.loads(forecast_path.read_bytes())
                    test.assertTrue((self.out / "frozen.json").is_file())
                    test.assertEqual({p["id"] for p in forecasts["predictions"]}, {r["id"] for r in rows})
                return {r["id"]: dict(observed=r["arm"] != "control", seconds=10) for r in rows}

        test = self
        with TemporaryDirectory() as out:
            campaign = CampaignStub.__new__(CampaignStub)
            campaign.out = Path(out)
            campaign.plan = dict(training=[dict(id="training", seed=601, candidates=["board"])],
                                 holdout=[dict(id="held", seed=603, candidates=["combined"])])
            campaign.run()
            summary = json.loads((campaign.out / "summary.json").read_bytes())
            self.assertEqual(summary["native_two_day_seconds"], 20)
            self.assertEqual(summary["metrics"]["checkpoint"]["all"]["discordant"], 1)
            self.assertGreater(summary["end_to_end_ratio"], 1)
