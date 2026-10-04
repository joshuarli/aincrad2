"""Verify required biography review and the independent optional blind lineup."""
import contextlib
import csv
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import review


class ReviewTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name).resolve()
        self.binary = self.root / "worldlab"
        self.binary.write_bytes(b"fixture executable")
        self.runs = []
        self.external = []
        for seed in range(1, 11):
            run = self.root / f"s{seed}"
            self.source(run, seed)
            (run / "inputs.log").write_bytes(b"")
            self.runs.append(run)
        for player in (17, 18):
            run = self.root / f"external-{player}"
            self.source(run, 42)
            self.external.append((run, player))

    def source(self, run, seed):
        run.mkdir()
        (run / "meta.json").write_text(json.dumps({"seed": seed, "code": "a" * 64,
            "content_fingerprint": "b" * 64, "final_hash": f"{seed:064x}",
            "players": 20, "end_reason": "external-dead"}))

    def command(self, binary, verb, run, *args):
        if verb == "verify":
            return "verified\n"
        if verb == "player":
            controller = {"External": 0} if run in {source for source, _ in self.external} else "Heuristic"
            return json.dumps({"controller": controller, "life": {"Dead": {"at": 1}}})
        if verb == "sample":
            alive = int(args[args.index("--alive") + 1])
            dead = int(args[args.index("--dead") + 1])
            players = list(range(10))[:alive] + list(range(10, 20))[:dead]
            return "\n\n".join(f"Name{player} ({player}) — worker; "
                + ("survived to day" if player < 10 else "died day")
                + f" 3\nName{(player + 1) % 20} changed this life." for player in players) + "\n"
        raise AssertionError(verb)

    def generate(self, output, external=()):
        argv = ["review.py", "--worldlab", str(self.binary), "--output", str(output)]
        for run in self.runs:
            argv.extend(("--run", str(run)))
        for run, player in external:
            argv.extend(("--external-run", f"{run}:{player}"))
        with patch.object(sys, "argv", argv), patch.object(review, "command", side_effect=self.command) as command:
            with contextlib.redirect_stdout(io.StringIO()):
                review.main()
        return command

    def test_required_biography_material_needs_no_external_life(self):
        output = self.root / "required-review"
        command = self.generate(output)
        with (output / "biography-grades.csv").open() as file:
            grades = list(csv.DictReader(file))
        self.assertEqual(len(grades), 100)
        self.assertTrue(all(all(row[criterion] == "" for criterion in review.CRITERIA) for row in grades))
        status = json.loads((output / "status.json").read_text())
        self.assertEqual(status["biography_review"], "pending-human-grades")
        self.assertEqual(status["blind_lineup"], "optional-not-requested")
        self.assertFalse((output / "lineup.txt").exists())
        self.assertTrue(all(call.args[1] == "sample" for call in command.call_args_list))
        self.assertEqual(command.call_count, 10)

    def test_optional_lineup_keeps_matching_anonymity_and_sample_separation(self):
        output = self.root / "optional-review"
        self.generate(output, self.external)
        key = json.loads((output / "private/answer-key.json").read_text())
        sampled = {(life["run"], life["player"]) for life in key["biographies"]}
        npc = [life for life in key["lineup"] if life["controller"] == "heuristic"]
        self.assertEqual(len(key["lineup"]), 10)
        self.assertEqual(len(npc), 8)
        self.assertTrue(all((life["run"], life["player"]) not in sampled for life in npc))
        self.assertTrue(all(not life["alive"] for life in key["lineup"]))
        self.assertNotIn("Name", (output / "lineup.txt").read_text())
        status = json.loads((output / "status.json").read_text())
        self.assertEqual(status["blind_lineup"], "optional-pending-human-review")
        self.assertFalse(status["blind_lineup_required_for_mvp"])

    def test_partial_optional_lineup_is_rejected(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit) as error:
            self.generate(self.root / "invalid-review", self.external[:1])
        self.assertEqual(error.exception.code, 2)


if __name__ == "__main__":
    unittest.main()
