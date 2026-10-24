"""Exercise acceptance boundaries and provenance failures with saved-run fixtures."""
import json
import tempfile
import unittest
import subprocess
import sys
from pathlib import Path

import acceptance
import external_replay

REQUIRED_PATTERNS = ("recurring-party",)
DIAGNOSTIC_PATTERNS = ("hidden-location-three-hops",)


class AcceptanceTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.code = "a" * 64

    def save(self, path, value):
        path.write_text(json.dumps(value))

    def report_batch(self, root):
        return acceptance.report_batch(root, acceptance.metadata(root / "s1"))

    def test_external_replay_forwards_each_content_overlay_in_order(self):
        command = external_replay.play_command(
            Path("worldlab"), Path("content"), Path("saved-run"), 42, 17,
            [Path("first.kdl"), Path("second.kdl")], players=100, floors=5)
        self.assertEqual(command, [
            "worldlab", "play", "--as", "17", "--json", "--seed", "42",
            "--content", "content", "--players", "100", "--floors", "5",
            "--overlay", "first.kdl", "--overlay", "second.kdl",
            "--day-cap", "1", "--output", "saved-run",
        ])

    def test_tripled_memory_certificate_budget_keeps_a_strict_boundary(self):
        self.assertEqual(acceptance.MEMORY_GATE_BYTES_PER_PLAYER, 393216)
        meta = {"seed": 1, "code": self.code, "content_fingerprint": "b" * 64,
                "final_hash": "c" * 64, "players": 2}
        limit = 393216 * meta["players"]
        for peak, passes in ((limit - 1, True), (limit, False), (limit + 1, False)):
            with self.subTest(peak=peak):
                self.save(self.root / "memory-audit.json", self.certificate(meta, peak))
                certificate = acceptance.memory_certificate(self.root, meta)
                self.assertEqual(certificate["observed_below_gate_per_player"], passes)

    def certificate(self, meta, peak_bytes=None, **overrides):
        if peak_bytes is None:
            peak_bytes = 65535 * meta["players"]
        certificate = {
            "seed": meta["seed"], "code": meta["code"], "auditor_code": "d" * 64,
            "content_fingerprint": meta["content_fingerprint"],
            "final_hash": meta["final_hash"], "players": meta["players"],
            "peak_bytes": peak_bytes, "checkpoints": 1,
            "observed_below_gate_per_player": peak_bytes < acceptance.MEMORY_GATE_BYTES_PER_PLAYER * meta["players"],
            "peak_acceptance": "measured",
            "measurement": (
                "instrumented maximum observed conservative owned-state allocation bound, including "
                "validation decoded-page cache peaks and tuning observer finalization; excludes "
                "chronicle backing, allocator overhead, fragmentation and temporary allocations"
            ),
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
            meta = {"format": 6, "seed": seed, "players": 100, "day_cap": day_cap,
                    "elapsed_micros": 4_999_999, "code": self.code,
                    "content_fingerprint": "b" * 64, "final_hash": f"{seed:064x}",
                    "end_reason": "FloorCleared { boss: BossId(0) }"}
            self.save(run / "meta.json", meta)
            values = {"players": 100, "day": min(day_cap, 100 + seed), "clear_day": min(day_cap, 100 + seed),
                      "chronicle_bytes_per_player_day": 13510,
                      "chronicle_storage_bytes_per_player_day": 2047}
            rows.append({"seed": seed, "elapsed_micros": meta["elapsed_micros"],
                         "peak_state_bytes": 65535 * 100, "final_hash": meta["final_hash"],
                         "invariant_error": None, "patterns": list(REQUIRED_PATTERNS) if seed <= 14 else [],
                         "metrics": {"values": values, "unavailable": []}})
        self.save(root / "metrics.json", rows)
        self.save(root / "evaluation.json", {"source": self.code, "hard_gates": {
            "speed": {"status": "pass"}, "native_determinism": {"status": "pass"}, "replay": {"status": "pass"}},
            "emergence": {"required_patterns": list(REQUIRED_PATTERNS), "diagnostic_patterns": list(DIAGNOSTIC_PATTERNS), "required_metrics": []}})
        return root, rows

    def test_chronicle_gate_uses_encoded_storage_not_raw_postcard_diagnostic(self):
        root, rows = self.batch(count=1, day_cap=60)
        values = rows[0]["metrics"]["values"]
        values["chronicle_bytes_per_player_day"] = 13510
        values["chronicle_storage_bytes_per_player_day"] = 2011
        self.save(root / "metrics.json", rows)
        self.assertEqual(self.report_batch(root)["gates"]["chronicle"]["status"], "pass")

    def test_saved_run_metadata_requires_an_integer_format(self):
        root, _ = self.batch(count=1)
        path = root / "s1" / "meta.json"
        meta = json.loads(path.read_text())
        for accepted in (1, 5, 6, 7):
            self.save(path, {**meta, "format": accepted})
            self.assertEqual(acceptance.metadata(root / "s1")["format"], accepted)
        for unsupported in (6.0, True):
            with self.subTest(format=unsupported):
                self.save(path, {**meta, "format": unsupported})
                with self.assertRaisesRegex(ValueError, "unsupported run metadata"):
                    acceptance.metadata(root / "s1")

    def test_full_batch_without_audit_stays_pending_for_instrumented_coverage(self):
        root, _ = self.batch()
        report = self.report_batch(root)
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
        report = self.report_batch(root)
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
            peak_bytes = acceptance.MEMORY_GATE_BYTES_PER_PLAYER * meta["players"] if row["seed"] == 2 else acceptance.MEMORY_GATE_BYTES_PER_PLAYER * meta["players"] - 1
            self.save(root / f"s{row['seed']}" / "memory-audit.json",
                      self.certificate(meta, peak_bytes))
        # This sample already exceeds the limit. A separately supplied passing
        # audit certificate must not turn that observed failure into a pass.
        rows[0]["peak_state_bytes"] = acceptance.MEMORY_GATE_BYTES_PER_PLAYER * 100
        self.save(root / "metrics.json", rows)
        report = self.report_batch(root)
        memory = report["gates"]["memory"]
        self.assertEqual(memory["status"], "fail-sampled-bound")
        self.assertEqual(memory["sampled_failed_seeds"], [1])
        self.assertEqual(memory["instrumented_failed_seeds"], [2])
        self.assertEqual(memory["certificates"]["1"]["status"], "pass-instrumented-bound")
        self.assertEqual(memory["certificates"]["2"]["status"], "fail-instrumented-bound")

    def test_hidden_location_detector_remains_a_diagnostic_count(self):
        root, rows = self.batch()
        rows[0]["patterns"].append("hidden-location-three-hops")
        self.save(root / "metrics.json", rows)
        report = self.report_batch(root)
        self.assertEqual(report["emergence"]["status"], "pass")
        self.assertEqual(report["emergence"]["counts"]["hidden-location-three-hops"], 1)
        self.assertIn("hidden-location-three-hops", report["emergence"]["diagnostic_patterns"])

    def test_memory_audit_rejects_malformed_stale_and_conflicting_certificates(self):
        mutations = {
            "stale-final-hash": lambda cert: cert.update(final_hash="c" * 64),
            "zero-checkpoints": lambda cert: cert.update(checkpoints=0),
            "boolean-peak": lambda cert: cert.update(peak_bytes=True),
            "threshold-conflict": lambda cert: cert.update(observed_below_gate_per_player=False),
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
                    self.report_batch(root)

    def test_exact_speed_memory_and_chronicle_thresholds_fail(self):
        root, rows = self.batch()
        row = rows[0]
        row["elapsed_micros"] = 5_000_000
        row["peak_state_bytes"] = acceptance.MEMORY_GATE_BYTES_PER_PLAYER * 100
        row["metrics"]["values"]["chronicle_storage_bytes_per_player_day"] = 2048
        meta = acceptance.metadata(root / "s1")
        meta["elapsed_micros"] = row["elapsed_micros"]
        self.save(root / "s1/meta.json", meta)
        self.save(root / "metrics.json", rows)
        evaluation = acceptance.load(root / "evaluation.json")
        evaluation["hard_gates"]["speed"]["status"] = "fail"
        self.save(root / "evaluation.json", evaluation)
        report = self.report_batch(root)
        self.assertTrue({"speed", "memory", "chronicle"} <= set(report["failed_gates"]))
        self.assertEqual(report["status"], "no-go-automated-gates-failed")

    def test_memory_comparison_does_not_round_into_the_limit(self):
        root, rows = self.batch()
        rows[0]["peak_state_bytes"] = acceptance.MEMORY_GATE_BYTES_PER_PLAYER * 100 - 1
        self.save(root / "metrics.json", rows)
        memory = self.report_batch(root)["gates"]["memory"]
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
        self.assertIn("external-input-replay", report["pending"])
        self.assertIn("100-biography-human-grades", report["pending"])
        self.save(partial / "s20" / "memory-audit.json",
                  self.certificate(acceptance.metadata(partial / "s20")))
        result = subprocess.run(command, capture_output=True, text=True, check=True)
        report = json.loads(result.stdout)
        self.assertNotIn("unsampled-memory-peak", report["pending"])
        self.assertIn("external-input-replay", report["pending"])
        self.assertIn("100-biography-human-grades", report["pending"])

    def test_short_probe_and_missing_evidence_never_pass_acceptance(self):
        root, rows = self.batch(count=3, day_cap=60)
        del rows[0]["metrics"]["values"]["chronicle_storage_bytes_per_player_day"]
        rows[0]["metrics"]["unavailable"] = ["chronicle_storage_bytes_per_player_day"]
        self.save(root / "metrics.json", rows)
        (root / "evaluation.json").unlink()
        report = self.report_batch(root)
        self.assertEqual(report["status"], "diagnostic-not-acceptance")
        self.assertEqual(report["gates"]["speed"]["status"], "pending-full-release-run")
        self.assertEqual(report["gates"]["chronicle"]["missing_seeds"], [1])
        self.assertEqual(report["gates"]["native_determinism"]["status"], "pending")

    def test_full_custom_profile_needs_release_evidence(self):
        root, _ = self.batch()
        evaluation = acceptance.load(root / "evaluation.json")
        evaluation["hard_gates"]["speed"]["status"] = "pending-release-build"
        self.save(root / "evaluation.json", evaluation)
        self.assertEqual(self.report_batch(root)["gates"]["speed"]["status"], "pending-release-build")

    def test_instrumented_timings_never_establish_speed_acceptance(self):
        for count, day_cap in [(3, 60), (20, 365)]:
            with self.subTest(count=count, day_cap=day_cap):
                root, _ = self.batch(count=count, day_cap=day_cap)
                evaluation = acceptance.load(root / "evaluation.json")
                evaluation["hard_gates"]["speed"]["status"] = "pending-uninstrumented-build"
                self.save(root / "evaluation.json", evaluation)
                speed = self.report_batch(root)["gates"]["speed"]
                self.assertEqual(speed["status"], "pending-uninstrumented-build")
                self.assertEqual(speed["measured_status"], "pass")

    def test_diagnostic_patterns_and_narrow_clear_spread_do_not_block(self):
        root, rows = self.batch()
        for row in rows:
            row["patterns"] = list(REQUIRED_PATTERNS) if row["seed"] <= 14 else []
            row["metrics"]["values"]["clear_day"] = 100
        self.save(root / "metrics.json", rows)
        report = self.report_batch(root)
        emergence = report["emergence"]
        self.assertEqual(emergence["status"], "pass")
        self.assertEqual(emergence["required_pattern_status"], "pass")
        self.assertEqual(emergence["clear_count_status"], "pass")
        self.assertEqual(emergence["first_clear_day_range"], 0)
        self.assertEqual(emergence["first_clear_variation_status"], "diagnostic")
        self.assertFalse(emergence["first_clear_variation_target_met"])
        self.assertEqual(set(emergence["counts"]), set(REQUIRED_PATTERNS) | set(DIAGNOSTIC_PATTERNS))
        self.assertTrue(all(emergence["counts"][pattern] == 0 for pattern in DIAGNOSTIC_PATTERNS))
        self.assertEqual(report["failed_gates"], [])
        self.assertEqual(report["status"], "pending-hard-and-human-evidence")

    def test_emergence_fails_for_insufficient_clears_or_required_patterns(self):
        for case in ("insufficient-clears", "required-patterns"):
            with self.subTest(case=case), tempfile.TemporaryDirectory(dir=self.root) as temp:
                previous = self.root
                self.root = Path(temp)
                root, rows = self.batch()
                self.root = previous
                for row in rows:
                    row["patterns"] = list(REQUIRED_PATTERNS) if row["seed"] <= 14 else []
                if case == "insufficient-clears":
                    for row in rows[13:]:
                        del row["metrics"]["values"]["clear_day"]
                        run = root / f"s{row['seed']}"
                        meta = acceptance.metadata(run)
                        meta["end_reason"] = "Stalled"
                        self.save(run / "meta.json", meta)
                else:
                    for row in rows:
                        row["patterns"] = list(REQUIRED_PATTERNS) if row["seed"] <= 13 else []
                self.save(root / "metrics.json", rows)
                emergence = self.report_batch(root)["emergence"]
                self.assertEqual(emergence["status"], "fail")
                self.assertEqual(emergence["clear_count_status"], "fail" if case == "insufficient-clears" else "pass")
                self.assertEqual(emergence["required_pattern_status"], "fail" if case == "required-patterns" else "pass")

    def test_clear_day_is_required_when_a_run_ends_on_a_clear(self):
        cleared_root, _ = self.batch(label="matching-cleared-run")
        cleared = self.report_batch(cleared_root)["emergence"]
        self.assertEqual(cleared["status"], "pass")
        self.assertEqual(cleared["clear_count"], 20)

        stalled_root, _ = self.batch(label="stalled-run-with-clear-metric")
        stalled_meta = acceptance.metadata(stalled_root / "s1")
        stalled_meta["end_reason"] = "Stalled"
        self.save(stalled_root / "s1" / "meta.json", stalled_meta)
        self.assertEqual(self.report_batch(stalled_root)["emergence"]["clear_count"], 20)

        missing_root, rows = self.batch(label="cleared-run-without-clear-metric")
        del rows[0]["metrics"]["values"]["clear_day"]
        self.save(missing_root / "metrics.json", rows)
        with self.assertRaisesRegex(ValueError, "ended on a clear with no clear_day metric"):
            self.report_batch(missing_root)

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
                with self.assertRaises(ValueError): self.report_batch(root)

    def test_required_evidence_keeps_local_external_replay_without_the_optional_lineup(self):
        root, _ = self.batch()
        result = subprocess.run([sys.executable, "-B", str(Path(acceptance.__file__)), "--batch", str(root),
                                 "--reference-run", str(root / "s1")], capture_output=True, text=True, check=True)
        report = json.loads(result.stdout)
        self.assertIn("external-input-replay", report["pending"])
        self.assertIn("100-biography-human-grades", report["pending"])
        self.assertNotIn("blind-lineup-human-review", report["pending"])
        self.assertEqual(report["optional"]["blind-lineup-human-review"], "not-required-for-mvp")

    def test_external_replay_report_clears_pending_only_for_the_reference_build(self):
        root, _ = self.batch(count=1)
        reference = acceptance.metadata(root / "s1")
        path = root / "external-replay-report.json"
        report = {"status": "pass", "boundary": "finite-external-pending-checkpoint", "seed": 42, "player": 17,
                  "input_frames": 4, "turns": [{"acts": [], "action": {"wait": {"minutes": 30}}} for _ in range(4)],
                  "first_time": {"day": 0, "minute_of_day": 0},
                  "final_time": {"day": 0, "minute_of_day": 120}, "inspection_unchanged": True,
                  "replayed_turns_match": True, "code": reference["code"],
                  "content_fingerprint": reference["content_fingerprint"], "final_hash": "e" * 64,
                  "verification": f"verified {'e' * 64}", "paid_model_calls": 0}
        self.save(path, report)
        command = [sys.executable, "-B", str(Path(acceptance.__file__)), "--batch", str(root),
                   "--reference-run", str(root / "s1"), "--external-replay-report", str(path)]
        result = subprocess.run(command, capture_output=True, text=True, check=True)
        accepted = json.loads(result.stdout)
        self.assertNotIn("external-input-replay", accepted["pending"])
        self.assertEqual(accepted["external_replay"]["status"], "pass")
        report["code"] = "d" * 64
        self.save(path, report)
        stale = subprocess.run(command, capture_output=True, text=True)
        self.assertEqual(stale.returncode, 2)
        self.assertIn("code differs", stale.stderr)
        report["code"] = reference["code"]
        report["content_fingerprint"] = "f" * 64
        self.save(path, report)
        stale_content = subprocess.run(command, capture_output=True, text=True)
        self.assertEqual(stale_content.returncode, 2)
        self.assertIn("content fingerprint differs", stale_content.stderr)


if __name__ == "__main__":
    unittest.main()
