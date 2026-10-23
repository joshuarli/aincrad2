#!/usr/bin/env python3
"""Drive the local text controller in its wire form and verify its saved external input replay."""
import argparse
import json
import os
import selectors
import shutil
import struct
import subprocess
import time
from pathlib import Path

PROMPT = b"Enter a command (help lists verbs), a Turn JSON object, or quit.\n"


def documents(text):
    """With --json the text client prints pretty JSON documents between its prompts."""
    decoder = json.JSONDecoder()
    values = []
    pending = ""
    for line in text.splitlines(keepends=True):
        if not pending and not line.startswith(("{", "[")):
            continue
        pending += line
        try:
            value, end = decoder.raw_decode(pending)
        except json.JSONDecodeError:
            continue
        if pending[end:].strip():
            raise ValueError("unexpected text after client JSON document")
        values.append(value)
        pending = ""
    if pending:
        raise ValueError("incomplete client JSON document")
    return values


def frame_count(path):
    data = path.read_bytes()
    cursor = count = 0
    while cursor < len(data):
        if len(data) - cursor < 4:
            raise ValueError("truncated input frame header")
        length, = struct.unpack_from("<I", data, cursor)
        cursor += 4
        if length == 0 or length > len(data) - cursor:
            raise ValueError("empty or truncated input frame body")
        cursor += length
        count += 1
    return count


def choose_turn(observation, index):
    if not observation["self"]["alive"] or observation["run_end"] is not None:
        raise ValueError("external session ended before its finite checkpoint")
    routes = observation["here"]["routes"]
    action = {"wait": {"minutes": 30}}
    if index % 2 and routes:
        route = min(routes, key=lambda entry: (entry["minutes"], entry["to"]))
        action = {"travel": {"to": route["to"]}}
    acts = []
    if index == 0:
        acts.append({"set-policy": {"policy": observation["self"]["policy"]}})
    return {"acts": acts, "action": action}


def play_command(binary, content, output, seed, player, overlays=(), players=None, floors=None):
    command = [str(binary), "play", "--as", str(player), "--json", "--seed", str(seed),
        "--content", str(content)]
    if players is not None:
        command.extend(("--players", str(players)))
    if floors is not None:
        command.extend(("--floors", str(floors)))
    for overlay in overlays:
        command.extend(("--overlay", str(overlay)))
    command.extend(("--day-cap", "1", "--output", str(output)))
    return command


class Client:
    def __init__(self, command, stderr, transcript):
        self.process = subprocess.Popen(command, stdin=subprocess.PIPE,
            stdout=subprocess.PIPE, stderr=stderr)
        self.selector = selectors.DefaultSelector()
        self.selector.register(self.process.stdout, selectors.EVENT_READ)
        self.pending = b""
        self.transcript = transcript

    def prompt(self):
        deadline = time.monotonic() + 60
        while PROMPT not in self.pending:
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not self.selector.select(remaining):
                raise ValueError("text controller did not reach its next prompt within 60 seconds")
            chunk = os.read(self.process.stdout.fileno(), 65536)
            if not chunk:
                raise ValueError("text controller exited before its next prompt; inspect client.stderr")
            self.pending += chunk
        output, self.pending = self.pending.split(PROMPT, 1)
        text = output.decode("utf-8")
        self.transcript.write(json.dumps({"direction": "client", "text": text}) + "\n")
        self.transcript.flush()
        return documents(text)

    def send(self, value):
        line = value if isinstance(value, str) else json.dumps(value, separators=(",", ":"))
        self.transcript.write(json.dumps({"direction": "controller", "text": line}) + "\n")
        self.transcript.flush()
        self.process.stdin.write((line + "\n").encode("utf-8"))
        self.process.stdin.flush()

    def finish(self):
        self.send("quit")
        output, _ = self.process.communicate(timeout=60)
        if self.process.returncode:
            raise ValueError("text controller failed; inspect client.stderr")
        text = (self.pending + output).decode("utf-8")
        self.transcript.write(json.dumps({"direction": "client", "text": text}) + "\n")
        return text.strip()

    def close(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait()
        self.selector.close()
        self.process.stdin.close()
        self.process.stdout.close()


def observation(values, player):
    matches = [value for value in values if isinstance(value, dict) and "protocol" in value]
    if len(matches) != 1 or matches[0]["self"]["id"] != player:
        raise ValueError("expected one observation for the requested external player")
    return matches[0]


def run(binary, content, output, seed, player, overlays=(), players=None, floors=None):
    output.mkdir(parents=True, exist_ok=False)
    copied = output / "worldlab"
    shutil.copy2(binary, copied)
    saved = output / "run"
    command = play_command(copied, content, saved, seed, player, overlays, players, floors)
    with (output / "client.stderr").open("wb") as stderr, (output / "transcript.jsonl").open("w") as transcript:
        client = Client(command, stderr, transcript)
        try:
            current = observation(client.prompt(), player)
            client.send("look")
            inspected = observation(client.prompt(), player)
            if inspected != current:
                raise ValueError("inspection changed the subjective observation")
            first_time = current["time"]
            turns = []
            for index in range(4):
                turn = choose_turn(current, index)
                client.send(turn)
                values = client.prompt()
                reports = [value for value in values if isinstance(value, dict) and "act_failures" in value]
                if len(reports) != 1 or reports[0]["act_failures"] or reports[0]["action_failure"] is not None:
                    raise ValueError(f"submitted turn failed: {reports}")
                current = observation(values, player)
                turns.append(turn)
            if current["time"] == first_time:
                raise ValueError("accepted turns did not advance the observation clock")
            printed_hash = client.finish()
        finally:
            client.close()
    count = frame_count(saved / "inputs.log")
    if count != len(turns):
        raise ValueError(f"input log has {count} frames for {len(turns)} submitted turns")
    meta = json.loads((saved / "meta.json").read_text())
    if meta["end_reason"] != "external-pending" or printed_hash != meta["final_hash"]:
        raise ValueError("saved pending checkpoint differs from text controller final hash")
    verified = subprocess.run([str(copied), "verify", str(saved)],
        capture_output=True, text=True, timeout=60)
    (output / "verify.stdout").write_text(verified.stdout)
    (output / "verify.stderr").write_text(verified.stderr)
    verified.check_returncode()
    if verified.stdout.strip() != f"verified {meta['final_hash']}":
        raise ValueError("verifier did not confirm the saved final hash")
    # New runs begin at elapsed minute zero; the displayed clock has a login offset.
    elapsed_minutes = ((current["time"]["day"] - first_time["day"]) * 1440
        + current["time"]["minute_of_day"] - first_time["minute_of_day"])
    traced = subprocess.run([str(copied), "trace", str(saved), "--player", str(player),
        "--from", "0", "--to", str(elapsed_minutes)], capture_output=True, text=True, timeout=60)
    (output / "trace.json").write_text(traced.stdout)
    (output / "trace.stderr").write_text(traced.stderr)
    traced.check_returncode()
    records = documents(traced.stdout)
    if len(records) != len(turns) or [record["turn"] for record in records] != turns:
        raise ValueError("replayed input records differ from submitted shared turns")
    if any(record["player"] != player or record["controller"] != "external"
            or record["report"]["act_failures"] or record["report"]["action_failure"] is not None
            for record in records):
        raise ValueError("replayed inputs have a different controller, player or result")
    report = {"status": "pass", "boundary": "finite-external-pending-checkpoint",
        "seed": seed, "player": player, "input_frames": count, "turns": turns,
        "first_time": first_time, "final_time": current["time"], "inspection_unchanged": True,
        "replayed_turns_match": True,
        "code": meta["code"], "content_fingerprint": meta["content_fingerprint"],
        "final_hash": meta["final_hash"], "verification": verified.stdout.strip(),
        "paid_model_calls": 0}
    (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--worldlab", type=Path, required=True)
    parser.add_argument("--content", type=Path, default=Path("content"))
    parser.add_argument("--overlay", type=Path, action="append", default=[])
    parser.add_argument("--players", type=int)
    parser.add_argument("--floors", type=int)
    parser.add_argument("--output", type=Path, required=True, help="new evidence directory")
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--player", type=int, default=17)
    args = parser.parse_args()
    print(json.dumps(run(args.worldlab.resolve(), args.content.resolve(), args.output.resolve(), args.seed, args.player,
        [overlay.resolve() for overlay in args.overlay], args.players, args.floors), indent=2))


if __name__ == "__main__":
    main()
