import os
import subprocess
import tempfile
import unittest
from pathlib import Path

from aincrad_harbor.opencode2 import (
    advertised_models,
    is_provider_model,
    run_command,
    verify_zero_cost_model,
    verify_reported_models,
)
from harbor.agents.installed.base import NonZeroAgentExitCodeError


class OpenCodeSelectionTests(unittest.TestCase):
    def test_only_explicit_advertised_provider_model_is_accepted(self):
        listing = "opencode/beam-free\nopencode/big-pickle\n"
        models = advertised_models(listing)

        self.assertIn("opencode/beam-free", models)
        self.assertFalse(is_provider_model("opencode"))
        self.assertFalse(is_provider_model("opencode/"))
        self.assertFalse(is_provider_model("opencode/beam free"))

    def test_reported_provider_substitution_fails(self):
        events = [{"type": "step_start", "parts": [{"model": {"providerID": "paid", "modelID": "model"}}]}]

        with self.assertRaises(NonZeroAgentExitCodeError):
            verify_reported_models(events, "opencode/beam-free")

    def test_reported_selected_model_is_accepted(self):
        events = [{"type": "step_start", "model": {"providerID": "opencode", "modelID": "beam-free"}}]

        verify_reported_models(events, "opencode/beam-free")

    def test_cost_gate_requires_zero_input_output_and_cache_prices(self):
        catalog = {
            "opencode": {
                "models": {
                    "beam-free": {"cost": {"input": 0, "output": 0, "cache_read": 0}},
                    "paid": {"cost": {"input": 0, "output": 0.01}},
                    "unknown": {"cost": {"input": 0}},
                }
            }
        }

        verify_zero_cost_model("opencode/beam-free", catalog)
        with self.assertRaises(ValueError):
            verify_zero_cost_model("opencode/paid", catalog)
        with self.assertRaises(ValueError):
            verify_zero_cost_model("opencode/unknown", catalog)
        with self.assertRaises(ValueError):
            verify_zero_cost_model("opencode/unlisted", catalog)


class OpenCodeProcessTests(unittest.TestCase):
    def test_jsonl_is_captured_and_nonzero_exit_is_preserved(self):
        with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temporary:
            root = Path(temporary)
            binary = root / "opencode2"
            output = root / "logs" / "opencode.txt"
            binary.write_text("#!/bin/sh\nprintf '%s\\n' '{\"type\":\"text\",\"text\":\"captured\"}'\nexit 23\n")
            binary.chmod(0o755)
            environment = {**os.environ, "PATH": f"{root}:{os.environ['PATH']}"}
            command = run_command(
                "opencode/beam-free",
                "observe and act",
                str(output),
                timeout_seconds=3,
                state_root=str(root / "state"),
            )

            result = subprocess.run(
                ["bash", "-o", "pipefail", "-c", command],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
            )

            self.assertEqual(result.returncode, 23)
            self.assertIn('"captured"', output.read_text())

    def test_cli_exit_drains_buffered_events_and_the_final_partial_frame(self):
        with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temporary:
            root = Path(temporary)
            binary = root / "opencode2"
            output = root / "logs" / "opencode.txt"
            events = (
                b'{"type":"step_start","n":1}\n'
                b'{"type":"text","n":2}\n'
                b'{"type":"text","n":3}'
            )
            binary.write_text(
                "#!/bin/sh\n"
                "printf '%s\\n' '{\"type\":\"step_start\",\"n\":1}'\n"
                "printf '%s\\n' '{\"type\":\"text\",\"n\":2}'\n"
                "printf '%s' '{\"type\":\"text\",\"n\":3}'\n"
                "exit 23\n"
            )
            binary.chmod(0o755)
            environment = {**os.environ, "PATH": f"{root}:{os.environ['PATH']}"}
            command = run_command(
                "opencode/beam-free",
                "finish",
                str(output),
                timeout_seconds=3,
                state_root=str(root / "state"),
            )

            result = subprocess.run(
                ["bash", "-o", "pipefail", "-c", command],
                env=environment,
                capture_output=True,
                text=False,
                check=False,
                timeout=5,
            )

            self.assertEqual(result.returncode, 23)
            self.assertEqual(output.read_bytes(), events)

    def test_unterminated_jsonl_frame_is_bounded(self):
        with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temporary:
            root = Path(temporary)
            binary = root / "opencode2"
            output = root / "logs" / "opencode.txt"
            binary.write_text("#!/bin/sh\nhead -c 1048577 /dev/zero\n")
            binary.chmod(0o755)
            environment = {**os.environ, "PATH": f"{root}:{os.environ['PATH']}"}
            command = run_command(
                "opencode/beam-free",
                "emit an unbounded frame",
                str(output),
                timeout_seconds=3,
                state_root=str(root / "state"),
            )

            result = subprocess.run(
                ["bash", "-o", "pipefail", "-c", command],
                env=environment,
                capture_output=True,
                text=False,
                check=False,
                timeout=5,
            )

            self.assertEqual(result.returncode, 74)
            self.assertLessEqual(output.stat().st_size, 1048577)

    def test_closed_output_does_not_hide_a_live_cli_from_the_timeout(self):
        with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temporary:
            root = Path(temporary)
            binary = root / "opencode2"
            binary.write_text("#!/bin/sh\nexec 1>&-\nexec 2>&-\nsleep 30\n")
            binary.chmod(0o755)
            environment = {**os.environ, "PATH": f"{root}:{os.environ['PATH']}"}
            command = run_command(
                "opencode/beam-free",
                "close output and hang",
                str(root / "logs" / "opencode.txt"),
                timeout_seconds=0.2,
                kill_after_seconds=1,
                state_root=str(root / "state"),
            )

            result = subprocess.run(
                ["bash", "-o", "pipefail", "-c", command],
                env=environment,
                capture_output=True,
                text=False,
                check=False,
                timeout=5,
            )

            self.assertEqual(result.returncode, 124)

    def test_timeout_terminates_the_cli_process_group(self):
        with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temporary:
            root = Path(temporary)
            binary = root / "opencode2"
            child_pid_path = root / "child.pid"
            binary.write_text("#!/bin/sh\nsleep 30 &\necho $! > \"$CHILD_PID_PATH\"\nwait\n")
            binary.chmod(0o755)
            environment = {
                **os.environ,
                "PATH": f"{root}:{os.environ['PATH']}",
                "CHILD_PID_PATH": str(child_pid_path),
            }
            command = run_command(
                "opencode/beam-free",
                "wait",
                str(root / "logs" / "opencode.txt"),
                timeout_seconds=0.2,
                kill_after_seconds=1,
                state_root=str(root / "state"),
            )

            result = subprocess.run(
                ["bash", "-o", "pipefail", "-c", command],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
                timeout=5,
            )

            self.assertEqual(result.returncode, 124)
            child_pid = int(child_pid_path.read_text())
            process_stat = Path(f"/proc/{child_pid}/stat")
            if process_stat.exists():
                self.assertEqual(process_stat.read_text().split()[2], "Z")

    def test_cli_exit_terminates_surviving_child_without_reusing_group_id(self):
        with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temporary:
            root = Path(temporary)
            binary = root / "opencode2"
            child_pid_path = root / "child.pid"
            binary.write_text("#!/bin/sh\nsleep 30 &\necho $! > \"$CHILD_PID_PATH\"\nexit 23\n")
            binary.chmod(0o755)
            environment = {
                **os.environ,
                "PATH": f"{root}:{os.environ['PATH']}",
                "CHILD_PID_PATH": str(child_pid_path),
            }
            command = run_command(
                "opencode/beam-free",
                "finish",
                str(root / "logs" / "opencode.txt"),
                timeout_seconds=3,
                state_root=str(root / "state"),
            )

            result = subprocess.run(
                ["bash", "-o", "pipefail", "-c", command],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
                timeout=5,
            )

            self.assertEqual(result.returncode, 23)
            child_pid = int(child_pid_path.read_text())
            process_stat = Path(f"/proc/{child_pid}/stat")
            if process_stat.exists():
                self.assertEqual(process_stat.read_text().split()[2], "Z")

    def test_rate_limit_error_stops_before_a_later_attempt(self):
        with tempfile.TemporaryDirectory(dir=os.environ["TMPDIR"]) as temporary:
            root = Path(temporary)
            binary = root / "opencode2"
            attempt_path = root / "attempted-after-429"
            binary.write_text(
                "#!/bin/sh\n"
                "printf '%s\\n' '{\"type\":\"error\",\"error\":{\"data\":{\"message\":\"HTTP 429 rate limit\"}}}'\n"
                "sleep 0.3\n"
                "touch \"$ATTEMPT_PATH\"\n"
            )
            binary.chmod(0o755)
            environment = {
                **os.environ,
                "PATH": f"{root}:{os.environ['PATH']}",
                "ATTEMPT_PATH": str(attempt_path),
            }
            command = run_command(
                "opencode/beam-free",
                "stop after rate limit",
                str(root / "logs" / "opencode.txt"),
                timeout_seconds=3,
                state_root=str(root / "state"),
            )

            result = subprocess.run(
                ["bash", "-o", "pipefail", "-c", command],
                env=environment,
                capture_output=True,
                text=True,
                check=False,
                timeout=5,
            )

            self.assertEqual(result.returncode, 75)
            self.assertFalse(attempt_path.exists())


if __name__ == "__main__":
    unittest.main()
