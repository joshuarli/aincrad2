import unittest

from frontier_pair_delta import call_prefix, count_bounds, fit_folds, metric, replay_deltas


class PairDeltaTest(unittest.TestCase):
    def test_replay_keeps_actual_request_replacement_and_action_change(self):
        act = lambda to: {"propose": {"to": to, "proposal": {"raid-signup": {"boss": 1}}}}
        args = dict(checkpoint="start", endpoint="end", until=120, capture_executable="build",
                    notice_trial=None, **{"from": 0})
        decision = dict(player=1, minute=10, change=None, after_review_change=None)
        baseline = args | dict(changes=0, decisions=[decision])
        old = dict(action="wait", acts=[act(7)])
        new = dict(action={"travel": {"to": 9}}, acts=[act(8)])
        variant = args | dict(changes=1, decisions=[decision | dict(change=[old, new])])
        diff = replay_deltas(baseline, variant)
        self.assertEqual((diff["signup_requests_added"], diff["signup_requests_removed"]), (1, 1))
        self.assertEqual((diff["timed_added:travel"], diff["instant_changes"]), (1, 1))

    def test_archived_prefix_does_not_count_late_acceptance_as_known(self):
        call = dict(boss=1, caller=5, opened=55, meeting=dict(start=200, end=250),
                    duties=[[5, "Met"], [7, "Met"], [8, "Met"]], requests=[[7, 80], [8, 150]],
                    muster=[220, [[5, None], [7, None], [8, None]]], formed=17)
        archived = call_prefix([call], 1, 60, 100, exact=False)
        self.assertEqual(count_bounds(archived, {})["signatures"], [0, 1])
        self.assertEqual(archived["attendees"], 0)
        settled = call_prefix([call], 1, 60, 220, exact=False)
        self.assertEqual(count_bounds(settled, {})["signatures"], [2, 2])
        self.assertEqual((settled["attendees"], settled["musters"]), (3, 1))
        attempted = metric([([0, 1], 2), ([2, 3], 1), ([0, 0], 0)])
        self.assertEqual((attempted["correct"], attempted["discordant"], attempted["tied_or_ambiguous"]), (1, 2, 1))

    def test_fold_excludes_seed_and_zero_feature_has_zero_effect(self):
        rows = [dict(id=str(i), seed=i, horizons={"240": {"features": {"delta": int(i != 2)}}})
                for i in (1, 2, 3)]
        labels = {r["id"]: dict.fromkeys(("request_count", "signatures", "attendees", "musters"), 1)
                  for r in rows}
        fit = fit_folds(rows, labels, ("240",))
        self.assertEqual(fit["folds"][2]["training_ids"], ["1", "3"])
        self.assertEqual(fit["predictions"]["2"]["signatures"], 0)
        self.assertGreater(fit["predictions"]["1"]["signatures"], 0)


if __name__ == "__main__":
    unittest.main()
