"""Verify the battle baseline summary and comparison on a synthetic batch."""
import json
import tempfile
import unittest
from pathlib import Path

import battle_baseline


def write_batch(root, rows):
    root.mkdir(parents=True)
    metrics = []
    for seed, deaths, clear_day, micros, reason in rows:
        values = {"deaths": deaths, "chronicle_bytes_per_player_day": 900 + seed}
        if clear_day is not None:
            values["clear_day"] = clear_day
        metrics.append({"seed": seed, "metrics": {"values": values}})
        run = root / f"s{seed}"
        run.mkdir()
        (run / "meta.json").write_text(json.dumps({"elapsed_micros": micros, "end_reason": reason}))
    (root / "metrics.json").write_text(json.dumps(metrics))
    (root / "evaluation.json").write_text(json.dumps({"hard_gates": {"invariants": {"status": "pass"}}}))


class BattleBaselineTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)

    def test_summary_keeps_every_seed_and_marks_runs_that_never_cleared(self):
        write_batch(self.root / "before", [(2, 30, 20, 2000, "FloorCleared { boss: BossId(0) }"), (1, 10, None, 1000, "DayCap")])
        summary = battle_baseline.summarize(self.root / "before")
        self.assertEqual([row["seed"] for row in summary["seeds"]], [1, 2])
        self.assertEqual(summary["clears"], 1)
        self.assertIsNone(summary["seeds"][0]["clear_day"])
        self.assertEqual(summary["summary"]["deaths"], {"mean": 20.0, "median": 20.0})
        self.assertEqual(summary["summary"]["clear_day"]["median"], 20)
        self.assertEqual(summary["hard_gates"], {"invariants": {"status": "pass"}})

    def test_comparison_reports_ratios_on_shared_seeds_and_the_worst_slowdown(self):
        clear = "FloorCleared { boss: BossId(0) }"
        write_batch(self.root / "before", [(1, 10, 20, 1000, clear), (2, 30, 30, 2000, clear)])
        write_batch(self.root / "after", [(1, 15, 30, 1200, clear), (2, 45, 45, 5000, clear)])
        result = battle_baseline.compare(battle_baseline.summarize(self.root / "before"), battle_baseline.summarize(self.root / "after"))
        self.assertAlmostEqual(result["mean_deaths_ratio"], 1.5)
        self.assertAlmostEqual(result["median_clear_day_ratio"], 1.5)
        self.assertEqual(result["clears"], [2, 2])
        self.assertEqual(result["worst_time_ratio"], {"seed": 2, "ratio": 2.5})
        # Slowest run against slowest run, and time per simulated day: 6200 over 75 days against 3000 over 50.
        self.assertAlmostEqual(result["slowest_run_ratio"], 2.5)
        self.assertAlmostEqual(result["micros_per_day_ratio"], (6200 / 75) / (3000 / 50))

    def test_command_line_writes_the_summary_file(self):
        write_batch(self.root / "before", [(1, 10, 20, 1000, "FloorCleared { boss: BossId(0) }")])
        output = self.root / "baseline.json"
        self.assertEqual(battle_baseline.main(["--batch", str(self.root / "before"), "-o", str(output)]), 0)
        self.assertEqual(json.loads(output.read_text())["clears"], 1)


if __name__ == "__main__":
    unittest.main()
