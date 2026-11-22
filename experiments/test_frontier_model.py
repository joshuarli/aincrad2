import unittest

from frontier_model import FEATURES, HORIZON, evaluate, windows


class FrontierModelTests(unittest.TestCase):
    def test_features_and_ordered_label_use_only_the_bounded_window(self):
        point = dict(minute=10, checkpoint="floor:21", floors=[
            dict(floor=22, boss=43, floor_count=2, qualified_by_career={"frontliner": 1, "scout": 1},
                 qualified_injured=1, occupation_census=[
                     dict(boss=43, qualified_prospects=[
                         dict(player=1, signed=True, grouped=False, held_meeting=True, contact=True),
                         dict(player=2, signed=False, grouped=False, held_meeting=True, contact=True)]),
                     dict(boss=42, qualified_prospects=[])])])
        census = dict(seed=601, saved_executable="control", final_minute=10 + HORIZON,
                      snapshots=[point, {**point, "minute": 11}], floor_clears={"22": 25}, events=[
                          dict(floor=22, stage="muster", minute=10),
                          dict(floor=22, stage="attempt", minute=15),
                          dict(floor=22, stage="muster", minute=20),
                          dict(floor=22, stage="attempt", minute=10 + HORIZON)])
        row, = windows("control", census)
        self.assertEqual(list(row["features"].values()), [1, 1, .5, 1, 1, 1])
        self.assertEqual(row["musters"], [20])
        self.assertEqual(row["clear_after_minutes"], 15)
        self.assertTrue(row["observed"])
        census["events"].pop()
        row, = windows("control", census)
        self.assertFalse(row["observed"])

    def test_holdout_never_trains_on_any_row_from_held_group(self):
        rows = [dict(arm=arm, seed=seed, observed=arm == "a",
                     features={key: 0 for key in FEATURES})
                for arm in ("a", "b") for seed in (601, 603)]
        by_arm = evaluate(rows, (), "arm")
        self.assertEqual([row["train_events"] for row in by_arm["folds"]], [0, 2])
        self.assertIsNone(by_arm["auc"])
        by_seed = evaluate(rows, (), "seed")
        self.assertEqual([row["train_events"] for row in by_seed["folds"]], [1, 1])
        self.assertEqual(by_seed["auc"], .5)
        self.assertEqual(by_seed["brier"], .25)
