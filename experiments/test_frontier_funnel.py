import math
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from frontier_funnel import (
    call_labels, corpus_header, evaluate, forecast, freeze, spearman, window_labels,
)
from frontier_prospective import REPLAY


def captured():
    return dict(id=7, boss=9, caller=1, opened=20, meeting=dict(start=200, end=270),
                requests=[[2, 99], [3, 100], [4, 101], [5, 2980]],
                duties=[[1, "Met"], [2, "Met"], [3, "Withdrawn"], [4, "Met"]],
                muster=[260, [[1, None], [2, None], [4, None]]], formed=8, attempt=9)


class FrontierFunnelTest(unittest.TestCase):
    def test_calls_keep_carry_ins_distinct_from_window_requests_and_bound_peak(self):
        label = call_labels(captured(), 100, 2980)
        self.assertEqual((label["request_count"], label["applicants"]), (2, 4))
        self.assertEqual((label["signatures"], label["attendees"]), (3, 3))
        self.assertEqual(label["peak_roster_bounds"], [3, 4])
        self.assertTrue(label["organizer_attended"])

    def test_header_reads_neither_decision_rows_nor_unavailable_labels(self):
        with TemporaryDirectory() as tmp:
            path = Path(tmp) / "corpus.json"
            path.write_bytes(b'{"calls":[],"rows":[ invalid if read')
            self.assertEqual(corpus_header(path), {"calls": []})
        before = dict(signup=2, muster=0, failed_muster=1, attempt=0)
        after = dict(signup=4, muster=1, failed_muster=1, attempt=1)
        common = dict(seed=6, checkpoint="start", floor=20, endpoint="end",
                      capture_executable="binary", until=2980, **{"from": 100})
        report = common | dict(initial=dict(boss=9, tallies=before),
                               final=dict(tallies=after, cleared_minute=500))
        self.assertIsNone(window_labels(report, None)["signatures"])
        result = window_labels(report, common | dict(calls=[captured()]))
        self.assertEqual(result["request_count"], 2)
        self.assertTrue(result["calls"][0]["clear"])

    def test_composed_muster_increases_with_recruit_conversion(self):
        row = {"checkpoint_features": dict.fromkeys(REPLAY, 0)}
        width = 1 + 6
        def coefficients(value):
            return [value] + [0] * (width - 1)
        stage = dict(calls=coefficients(0), requests=coefficients(math.log(4)),
                     **{key: coefficients(0) for key in ("acceptance", "assessment",
                                                         "recruit_attendance", "organizer_attendance")})
        low = forecast(row, "checkpoint", stage, 3)
        self.assertEqual(low["signatures"], 2)
        self.assertEqual(low["attendees"], .75)
        high = forecast(row, "checkpoint", stage | dict(acceptance=coefficients(3)), 3)
        self.assertGreater(high["muster"], low["muster"])
        self.assertGreater(high["attendees"], low["attendees"])

    def test_folds_keep_entire_seed_out_and_score_native_ties_separately(self):
        inputs, labels = [], {}
        for seed in (1, 2):
            for arm in ("control", "candidate"):
                key = f"{seed}-{arm}"
                features = dict.fromkeys(REPLAY, 0)
                inputs.append(dict(id=key, seed=seed, pair=str(seed), arm=arm,
                                   features=features, checkpoint_features=features))
                n = int(arm != "control")
                labels[key] = dict(signatures=n, attendees=n, musters=0, calls=[
                    dict(applicants=1, signatures=n, assessed=True, attendees=n,
                         organizer_attended=False, muster=False)])
        frozen = freeze(inputs, labels, 3)
        self.assertTrue(all(not i.startswith(f"{f['seed']}-")
                            for f in frozen["folds"] for i in f["training_ids"]))
        result = evaluate(frozen, labels)["checkpoint"]["signatures"]
        self.assertEqual((result["correct"], result["prediction_ties"], result["discordant"]), (0, 2, 2))
        self.assertAlmostEqual(spearman([(1, 3), (1, 3), (2, 2), (3, 1)]), -1)


if __name__ == "__main__":
    unittest.main()
