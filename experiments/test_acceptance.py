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

    def certificate(self, meta, peak_bytes=None, **overrides):
        if peak_bytes is None:
            peak_bytes = 65535 * meta["players"]
        certificate = {
            "seed": meta["seed"], "code": meta["code"],
            "content_fingerprint": meta["content_fingerprint"],
            "final_hash": meta["final_hash"], "players": meta["players"],
            "peak_bytes": peak_bytes, "checkpoints": 1,
            "below_64kib_per_player": peak_bytes < 65536 * meta["players"],
            "measurement": acceptance.MEMORY_AUDIT_MEASUREMENT,
            "speed_acceptance": "not-measured",
        }
        certificate.update(overrides)
        return certificate

    def certify_batch(self, root, rows):
        for row in rows:
            run = root / f"s{row['seed']}"
            meta = acceptance.metadata(run)
            self.save(run / "memory-audit.json", self.certificate(meta))

    def batch(self, count=20, day_cap=365, label=None):
        root = self.root / (label or f"batch-{count}-{day_cap}")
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

    def test_full_batch_without_audit_stays_pending_for_instrumented_coverage(self):
        root, _ = self.batch()
        report = acceptance.report_batch(root, self.code)
        self.assertEqual(report["mode"], "full-acceptance-evidence")
        self.assertEqual(report["gates"]["speed"]["status"], "pass")
        self.assertEqual(report["gates"]["memory"]["status"], "pending-instrumented-audit-coverage")
        self.assertEqual(report["gates"]["memory"]["certificate_coverage"]["missing_seeds"], list(range(1, 21)))
        self.assertEqual(report["emergence"]["status"], "pass")
        self.assertEqual(report["emergence"]["required_occurrences"], 14)
        self.assertEqual(report["status"], "pending-hard-and-human-evidence")

    def test_complete_certificates_report_each_instrumented_result(self):
        root, rows = self.batch()
        self.certify_batch(root, rows)
        report = acceptance.report_batch(root, self.code)
        memory = report["gates"]["memory"]
        self.assertEqual(memory["status"], "pass-instrumented-bound")
        self.assertTrue(memory["certificate_coverage"]["fully_certified"])
        self.assertEqual(memory["certificates"]["1"]["status"], "pass-instrumented-bound")
        self.assertEqual(memory["certificates"]["1"]["checkpoints"], 1)
        self.assertEqual(memory["missing_seeds"], [])

    def test_instrumented_limit_is_strict_and_sampled_failure_cannot_be_overridden(self):
        root, rows = self.batch()
        for row in rows:
            meta = acceptance.metadata(root / f"s{row['seed']}")
            peak_bytes = 65536 * meta["players"] if row["seed"] == 2 else 65536 * meta["players"] - 1
            self.save(root / f"s{row['seed']}" / "memory-audit.json",
                      self.certificate(meta, peak_bytes))
        # This sample already exceeds the limit. A separately supplied passing
        # audit certificate must not turn that observed failure into a pass.
        rows[0]["peak_state_bytes"] = 65536 * 100
        self.save(root / "metrics.json", rows)
        report = acceptance.report_batch(root, self.code)
        memory = report["gates"]["memory"]
        self.assertEqual(memory["status"], "fail-sampled-bound")
        self.assertEqual(memory["sampled_failed_seeds"], [1])
        self.assertEqual(memory["instrumented_failed_seeds"], [2])
        self.assertEqual(memory["certificates"]["1"]["status"], "pass-instrumented-bound")
        self.assertEqual(memory["certificates"]["2"]["status"], "fail-instrumented-bound")

    def test_hidden_location_detector_is_accepted_but_does_not_count_toward_gates(self):
        root, rows = self.batch()
        rows[0]["patterns"].append("hidden-location-three-hops")
        self.save(root / "metrics.json", rows)
        report = acceptance.report_batch(root, self.code)
        self.assertEqual(report["emergence"]["status"], "pass")
        self.assertNotIn("hidden-location-three-hops", report["emergence"]["counts"])

    def test_memory_audit_rejects_malformed_stale_and_conflicting_certificates(self):
        mutations = {
            "stale-final-hash": lambda cert: cert.update(final_hash="c" * 64),
            "zero-checkpoints": lambda cert: cert.update(checkpoints=0),
            "boolean-peak": lambda cert: cert.update(peak_bytes=True),
            "threshold-conflict": lambda cert: cert.update(below_64kib_per_player=False),
            "missing-field": lambda cert: cert.pop("measurement"),
            "unknown-field": lambda cert: cert.update(unreviewed_claim="pass"),
            "speed-claimed": lambda cert: cert.update(speed_acceptance="pass"),
            "unknown-measurement": lambda cert: cert.update(measurement="RSS"),
        }
        for mutation, change in mutations.items():
            with self.subTest(mutation=mutation), tempfile.TemporaryDirectory(dir=self.root) as temp:
                previous = self.root
                self.root = Path(temp)
                root, rows = self.batch()
                self.root = previous
                meta = acceptance.metadata(root / "s1")
                certificate = self.certificate(meta)
                change(certificate)
                self.save(root / "s1" / "memory-audit.json", certificate)
                self.save(root / "metrics.json", rows)
                with self.assertRaises(ValueError):
                    acceptance.report_batch(root, self.code)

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
        memory = acceptance.report_batch(root, self.code)["gates"]["memory"]
        self.assertEqual(memory["sampled_status"], "pass-sampled-bound")
        self.assertEqual(memory["status"], "pending-instrumented-audit-coverage")

    def test_cli_clears_memory_pending_only_when_every_batch_is_certified(self):
        complete, complete_rows = self.batch(label="batch-complete")
        partial, partial_rows = self.batch(label="batch-partial")
        self.certify_batch(complete, complete_rows)
        self.certify_batch(partial, partial_rows)
        (partial / "s20" / "memory-audit.json").unlink()
        command = [sys.executable, "-B", str(Path(acceptance.__file__)),
                   "--batch", str(complete), "--batch", str(partial),
                   "--reference-run", str(complete / "s1")]
        result = subprocess.run(command, capture_output=True, text=True, check=True)
        report = json.loads(result.stdout)
        self.assertIn("unsampled-memory-peak", report["pending"])
        self.assertTrue(report["batches"][0]["gates"]["memory"]["certificate_coverage"]["fully_certified"])
        partial_memory = report["batches"][1]["gates"]["memory"]
        self.assertEqual(partial_memory["status"], "pending-instrumented-audit-coverage")
        self.assertEqual(partial_memory["certificates"]["1"]["status"], "pass-instrumented-bound")
        self.assertEqual(partial_memory["certificate_coverage"]["missing_seeds"], [20])
        self.assertIn("cross-target-determinism", report["pending"])
        self.assertIn("external-input-replay", report["pending"])
        self.assertIn("100-biography-human-grades", report["pending"])
        self.save(partial / "s20" / "memory-audit.json",
                  self.certificate(acceptance.metadata(partial / "s20")))
        result = subprocess.run(command, capture_output=True, text=True, check=True)
        report = json.loads(result.stdout)
        self.assertNotIn("unsampled-memory-peak", report["pending"])
        self.assertIn("cross-target-determinism", report["pending"])
        self.assertIn("external-input-replay", report["pending"])
        self.assertIn("100-biography-human-grades", report["pending"])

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
