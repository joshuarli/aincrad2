"""Exercise acceptance boundaries and provenance failures with saved-run fixtures."""
import json
import tempfile
import unittest
import subprocess
import sys
from pathlib import Path

import acceptance


class AcceptanceTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.code = "a" * 64

    def save(self, path, value):
        path.write_text(json.dumps(value))

    def batch(self, count=20, day_cap=365):
        root = self.root / f"batch-{count}-{day_cap}"
        root.mkdir()
        rows = []
        for seed in range(1, count + 1):
            run = root / f"s{seed}"
            run.mkdir()
            meta = {"format": 1, "seed": seed, "players": 100, "day_cap": day_cap,
                    "elapsed_micros": 4_999_999, "code": self.code,
                    "content_fingerprint": "b" * 64, "final_hash": f"{seed:064x}",
                    "end_reason": "FloorCleared { boss: BossId(0) }"}
            self.save(run / "meta.json", meta)
            values = {"players": 100, "day": min(day_cap, 100 + seed), "clear_day": min(day_cap, 100 + seed),
                      "chronicle_bytes_per_player_day": 2047}
            rows.append({"seed": seed, "elapsed_micros": meta["elapsed_micros"],
                         "peak_state_bytes": 65535 * 100, "final_hash": meta["final_hash"],
                         "invariant_error": None, "patterns": list(acceptance.PATTERNS) if seed <= 14 else [],
                         "metrics": {"values": values, "unavailable": []}})
        self.save(root / "metrics.json", rows)
        self.save(root / "evaluation.json", {"source": self.code, "hard_gates": {
            "speed": {"status": "pass"}, "native_determinism": {"status": "pass"}, "replay": {"status": "pass"}}})
        return root, rows

    def test_full_batch_thresholds_keep_human_and_peak_decisions_pending(self):
        root, _ = self.batch()
        report = acceptance.report_batch(root, self.code)
        self.assertEqual(report["mode"], "full-acceptance-evidence")
        self.assertEqual(report["gates"]["speed"]["status"], "pass")
        self.assertEqual(report["gates"]["memory"]["status"], "pass-sampled-bound")
        self.assertEqual(report["emergence"]["status"], "pass")
        self.assertEqual(report["emergence"]["required_occurrences"], 14)
        self.assertEqual(report["status"], "pending-hard-and-human-evidence")

    def test_exact_speed_memory_and_chronicle_thresholds_fail(self):
        root, rows = self.batch()
        row = rows[0]
        row["elapsed_micros"] = 5_000_000
        row["peak_state_bytes"] = 65536 * 100
        row["metrics"]["values"]["chronicle_bytes_per_player_day"] = 2048
        meta = acceptance.metadata(root / "s1")
        meta["elapsed_micros"] = row["elapsed_micros"]
        self.save(root / "s1/meta.json", meta)
        self.save(root / "metrics.json", rows)
        evaluation = acceptance.load(root / "evaluation.json")
        evaluation["hard_gates"]["speed"]["status"] = "fail"
        self.save(root / "evaluation.json", evaluation)
        report = acceptance.report_batch(root, self.code)
        self.assertTrue({"speed", "memory", "chronicle"} <= set(report["failed_gates"]))
        self.assertEqual(report["status"], "no-go-automated-gates-failed")

    def test_memory_comparison_does_not_round_into_the_limit(self):
        root, rows = self.batch()
        rows[0]["peak_state_bytes"] = 65536 * 100 - 1
        self.save(root / "metrics.json", rows)
        self.assertEqual(acceptance.report_batch(root, self.code)["gates"]["memory"]["status"], "pass-sampled-bound")

    def test_short_probe_and_missing_evidence_never_pass_acceptance(self):
        root, rows = self.batch(count=3, day_cap=60)
        del rows[0]["metrics"]["values"]["chronicle_bytes_per_player_day"]
        rows[0]["metrics"]["unavailable"] = ["chronicle_bytes_per_player_day"]
        self.save(root / "metrics.json", rows)
        (root / "evaluation.json").unlink()
        report = acceptance.report_batch(root, self.code)
        self.assertEqual(report["status"], "diagnostic-not-acceptance")
        self.assertEqual(report["gates"]["speed"]["status"], "pending-full-release-run")
        self.assertEqual(report["gates"]["chronicle"]["missing_seeds"], [1])
        self.assertEqual(report["gates"]["native_determinism"]["status"], "pending")

    def test_full_custom_profile_needs_release_evidence(self):
        root, _ = self.batch()
        evaluation = acceptance.load(root / "evaluation.json")
        evaluation["hard_gates"]["speed"]["status"] = "pending-release-build"
        self.save(root / "evaluation.json", evaluation)
        self.assertEqual(acceptance.report_batch(root, self.code)["gates"]["speed"]["status"], "pending-release-build")

    def test_thirteen_occurrences_and_nine_days_clear_variation_fail(self):
        root, rows = self.batch()
        rows[13]["patterns"] = []
        for row in rows:
            row["metrics"]["values"]["clear_day"] = 100 if row["seed"] == 1 else 109
            row["metrics"]["values"]["day"] = max(109, row["metrics"]["values"]["day"])
        self.save(root / "metrics.json", rows)
        report = acceptance.report_batch(root, self.code)
        self.assertEqual(report["emergence"]["status"], "fail")
        self.assertEqual(report["emergence"]["clear_variation_status"], "fail")

    def test_duplicate_stale_mixed_and_conflicting_artifacts_are_rejected(self):
        for mutation in ("duplicate", "stale-code", "mixed-content", "hash", "elapsed", "boolean-time", "stale-evaluation"):
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory(dir=self.root) as temp:
                previous = self.root
                self.root = Path(temp)
                root, rows = self.batch()
                self.root = previous
                if mutation == "duplicate": rows.append(rows[0])
                elif mutation in ("stale-code", "mixed-content"):
                    meta = acceptance.metadata(root / "s1")
                    meta["code" if mutation == "stale-code" else "content_fingerprint"] = "c" * 64
                    self.save(root / "s1/meta.json", meta)
                elif mutation == "hash": rows[0]["final_hash"] = "c" * 64
                elif mutation == "elapsed": rows[0]["elapsed_micros"] += 1
                elif mutation == "boolean-time": rows[0]["elapsed_micros"] = True
                elif mutation == "stale-evaluation":
                    evaluation = acceptance.load(root / "evaluation.json")
                    evaluation["source"] = "c" * 64
                    self.save(root / "evaluation.json", evaluation)
                self.save(root / "metrics.json", rows)
                with self.assertRaises(ValueError): acceptance.report_batch(root, self.code)

    def test_required_evidence_keeps_local_external_replay_without_paid_trials(self):
        root, _ = self.batch()
        result = subprocess.run([sys.executable, "-B", str(Path(acceptance.__file__)), "--batch", str(root),
                                 "--reference-run", str(root / "s1")], capture_output=True, text=True, check=True)
        report = json.loads(result.stdout)
        self.assertIn("external-input-replay", report["pending"])
        self.assertIn("100-biography-human-grades", report["pending"])
        self.assertNotIn("live-Claude-play", report["pending"])
        self.assertNotIn("blind-lineup-human-review", report["pending"])
        self.assertEqual(report["optional"]["blind-lineup-human-review"], "not-required-for-mvp")


if __name__ == "__main__":
    unittest.main()
