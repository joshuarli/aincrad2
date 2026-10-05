"""Test review scoring, packet provenance and incomplete-grade handling."""
import csv
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import acceptance
import assess_review


class AssessReviewTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name).resolve()
        self.review = self.root / "review"
        (self.review / "private").mkdir(parents=True)
        self.code = "a" * 64
        self.content = "b" * 64
        self.runs = {}
        biographies = []
        for seed in range(1, 11):
            run = self.root / f"s{seed}"
            run.mkdir()
            meta = {"format": 1, "seed": seed, "players": 20, "day_cap": 365,
                    "elapsed_micros": 1, "code": self.code,
                    "content_fingerprint": self.content, "final_hash": f"{seed:064x}",
                    "end_reason": "FloorCleared { boss: BossId(0) }"}
            self.write(run / "meta.json", meta)
            (run / "inputs.log").write_bytes(b"")
            self.runs[seed] = run
            for player in range(10):
                index = (seed - 1) * 10 + player + 1
                biographies.append({
                    "label": f"Biography {index:03}", "run": str(run),
                    "player": player, "name": f"Name{player}", "alive": player < 5,
                    "seed": seed, "code": self.code,
                    "content_fingerprint": self.content,
                    "final_hash": meta["final_hash"],
                })
        self.write(self.review / "private" / "answer-key.json", {
            "worldlab": {"path": "fixture", "sha256": self.code},
            "selection_key": "fixture", "biographies": biographies, "lineup": [],
        })
        self.write(self.review / "status.json", {"biographies": 100, "biography_review": "pending-human-grades"})
        self.reference = self.runs[1]
        self.grades = [{"life": f"Biography {index:03}", **{criterion: "" for criterion in assess_review.CRITERIA}}
                       for index in range(1, 101)]
        self.write_csv(self.grades)

    def write(self, path, value):
        path.write_text(json.dumps(value))

    def write_csv(self, rows, header=None):
        path = self.review / "biography-grades.csv"
        with path.open("w", newline="", encoding="utf-8") as file:
            writer = csv.writer(file)
            writer.writerow(header or ("life", *assess_review.CRITERIA))
            for row in rows:
                writer.writerow(row.get(field, "") for field in (header or ("life", *assess_review.CRITERIA)))

    def set_totals(self, low_scores=0, median_case=None):
        for index, row in enumerate(self.grades):
            if median_case == "below" and index < 50:
                values = ("2", "1", "1", "1", "1", "1")
            elif index < low_scores:
                values = ("2", "2", "0", "0", "0", "0")
            else:
                values = ("2", "2", "1", "1", "1", "1")
            for criterion, value in zip(assess_review.CRITERIA, values):
                row[criterion] = value
        self.write_csv(self.grades)

    def test_blank_packet_stays_pending_and_cli_writes_separate_assessment(self):
        grades_before = (self.review / "biography-grades.csv").read_bytes()
        reference_before = (self.reference / "meta.json").read_bytes()
        assessment = assess_review.assess(self.review, self.reference)
        self.assertEqual(assessment["status"], "pending-human-grades")
        self.assertEqual(assessment["completed_count"], 0)
        self.assertEqual(assessment["partial_count"], 0)
        self.assertEqual(assessment["pending_count"], 100)
        self.assertIsNone(assessment["median_total"])
        self.assertIsNone(assessment["low_score_count"])

        result = subprocess.run([
            sys.executable, "-B", str(Path(assess_review.__file__)),
            "--review", str(self.review), "--reference-run", str(self.reference),
        ], capture_output=True, text=True, check=True)
        self.assertEqual(json.loads(result.stdout)["status"], "pending-human-grades")
        saved = json.loads((self.review / "assessment.json").read_text())
        self.assertEqual(saved, assessment)
        self.assertEqual((self.review / "biography-grades.csv").read_bytes(), grades_before)
        self.assertEqual((self.reference / "meta.json").read_bytes(), reference_before)
        self.assertEqual(json.loads((self.review / "status.json").read_text())["biography_review"],
                         "pending-human-grades")

    def test_partial_valid_grades_remain_pending(self):
        for row in self.grades[:-1]:
            for criterion in assess_review.CRITERIA:
                row[criterion] = "2"
        self.grades[-1][assess_review.CRITERIA[0]] = "1"
        self.write_csv(self.grades)
        result = assess_review.assess(self.review, self.reference)
        self.assertEqual(result["status"], "pending-human-grades")
        self.assertEqual(result["completed_count"], 99)
        self.assertEqual(result["partial_count"], 1)
        self.assertEqual(result["pending_count"], 1)
        self.assertIsNone(result["median_total"])

    def test_nine_low_scores_pass_but_ten_fail(self):
        self.set_totals(low_scores=9)
        result = assess_review.assess(self.review, self.reference)
        self.assertEqual(result["status"], "pass")
        self.assertEqual(result["completed_count"], 100)
        self.assertEqual(result["median_total"], 8)
        self.assertEqual(result["low_score_count"], 9)
        self.assertEqual(result["low_score_percent"], 9)

        self.set_totals(low_scores=10)
        result = assess_review.assess(self.review, self.reference)
        self.assertEqual(result["status"], "fail")
        self.assertEqual(result["median_total"], 8)
        self.assertEqual(result["low_score_count"], 10)
        self.assertIn("fewer than 10%", result["reasons"][-1])

    def test_median_below_eight_fails_even_when_low_score_share_passes(self):
        self.set_totals(median_case="below")
        result = assess_review.assess(self.review, self.reference)
        self.assertEqual(result["status"], "fail")
        self.assertEqual(result["median_total"], 7.5)
        self.assertEqual(result["low_score_count"], 0)
        self.assertEqual(result["reasons"], ["median total is below 8/12"])

    def test_invalid_duplicate_unknown_missing_and_malformed_grades_reject(self):
        cases = ("invalid-grade", "duplicate", "unknown", "missing", "header", "short-row")
        original = [dict(row) for row in self.grades]
        for case in cases:
            with self.subTest(case=case):
                rows = [dict(row) for row in original]
                if case == "invalid-grade":
                    rows[0][assess_review.CRITERIA[0]] = "3"
                    self.write_csv(rows)
                elif case == "duplicate":
                    rows[1]["life"] = rows[0]["life"]
                    self.write_csv(rows)
                elif case == "unknown":
                    rows[0]["life"] = "Biography 999"
                    self.write_csv(rows)
                elif case == "missing":
                    self.write_csv(rows[:-1])
                elif case == "header":
                    self.write_csv(rows, header=("life", *assess_review.CRITERIA[:-1]))
                else:
                    path = self.review / "biography-grades.csv"
                    path.write_text("life," + ",".join(assess_review.CRITERIA) + "\nBiography 001,1\n")
                with self.assertRaises(ValueError):
                    assess_review.assess(self.review, self.reference)
                self.write_csv(original)

    def test_manifest_source_content_and_saved_hash_mismatches_reject(self):
        manifest_path = self.review / "private" / "answer-key.json"
        original = json.loads(manifest_path.read_text())
        for field, value in (("code", "c" * 64), ("content_fingerprint", "c" * 64),
                             ("final_hash", "c" * 64)):
            with self.subTest(field=field):
                manifest = json.loads(json.dumps(original))
                manifest["biographies"][0][field] = value
                self.write(manifest_path, manifest)
                with self.assertRaises(ValueError):
                    assess_review.assess(self.review, self.reference)
        self.write(manifest_path, original)

        stale_run = self.runs[2]
        meta = acceptance.metadata(stale_run)
        meta["code"] = "c" * 64
        self.write(stale_run / "meta.json", meta)
        with self.assertRaisesRegex(ValueError, "stale source identity"):
            assess_review.assess(self.review, self.reference)


if __name__ == "__main__":
    unittest.main()
