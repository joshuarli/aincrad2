#!/usr/bin/env python3
"""Prepare human review material without assigning grades or revealing controllers."""
import argparse
import csv
import hashlib
import json
import re
import subprocess
from pathlib import Path

HEADER = re.compile(r"^(.*?) \((\d+)\) — .*; (survived to day|died day) (\d+)$", re.MULTILINE)
CRITERIA = ("distinct", "coherent", "relational", "epistemic", "material", "persistent")


def command(binary, *args):
    result = subprocess.run([str(binary), *map(str, args)], capture_output=True, text=True, check=True)
    return result.stdout


def biographies(text, run):
    headers = list(HEADER.finditer(text))
    result = []
    for index, header in enumerate(headers):
        end = headers[index + 1].start() if index + 1 < len(headers) else len(text)
        body = "\n".join(line for line in text[header.start():end].strip().splitlines()
                         if not line.startswith("Only "))
        result.append({"run": run, "player": int(header[2]), "name": header[1],
                       "alive": header[3] == "survived to day", "text": body.strip()})
    return result


def ranked(values, key, label):
    return sorted(values, key=lambda value: hashlib.sha256(
        f"{key}:{label}:{value['seed']}:{value['player']}".encode()).digest())


def metadata(run):
    return json.loads((run / "meta.json").read_text())


def provenance(life, meta):
    return {"run": str(life["run"]), "player": life["player"], "name": life["name"],
            "alive": life["alive"], "seed": meta["seed"], "code": meta["code"],
            "content_fingerprint": meta["content_fingerprint"], "final_hash": meta["final_hash"]}


def write_grades(path, labels):
    with path.open("w", newline="") as file:
        writer = csv.writer(file)
        writer.writerow(("life", *CRITERIA))
        for label in labels:
            writer.writerow((label, *("" for _ in CRITERIA)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--worldlab", type=Path, required=True)
    parser.add_argument("--run", type=Path, action="append", required=True,
                        help="Baseline saved run; specify ten distinct seeds")
    parser.add_argument("--external-run", action="append", default=[], metavar="PATH:PLAYER",
                        help="Optional blind lineup: completed actual Claude life; specify exactly twice")
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--key", default="aincrad-review-1", help="Deterministic selection/order key")
    args = parser.parse_args()
    binary = args.worldlab.resolve(strict=True)
    runs = sorted((path.resolve(strict=True) for path in args.run), key=lambda path: metadata(path)["seed"])
    if len(runs) != 10 or len({metadata(run)["seed"] for run in runs}) != 10:
        parser.error("exactly ten baseline runs with distinct seeds are required")
    if len(args.external_run) not in (0, 2):
        parser.error("optional blind lineup requires exactly two completed actual Claude lives")
    if args.output.exists():
        parser.error("output already exists; choose a new review directory")

    sampled = []
    metas = {run: metadata(run) for run in runs}
    for run in runs:
        if (run / "inputs.log").stat().st_size:
            raise ValueError(f"baseline run has external inputs: {run}")
        lives = biographies(command(binary, "sample", run, "--alive", 5, "--dead", 5, "--why"), run)
        if sum(life["alive"] for life in lives) != 5 or sum(not life["alive"] for life in lives) != 5:
            raise ValueError(f"run cannot supply five survivors and five dead: {run}")
        sampled.extend(lives)

    # Obtain complete source rosters so peer names can be replaced as well as subjects.
    rosters = {}
    def roster(run):
        if run not in rosters:
            count = metas[run]["players"]
            rosters[run] = biographies(command(binary, "sample", run, "--alive", count,
                                               "--dead", count, "--why"), run)
            if len(rosters[run]) != count:
                raise ValueError(f"incomplete player roster: {run}")
        return rosters[run]

    external = []
    for reference in args.external_run:
        raw_path, player = reference.rsplit(":", 1)
        run = Path(raw_path).resolve(strict=True)
        player = int(player)
        metas[run] = metadata(run)
        state = json.loads(command(binary, "player", run, player))
        if not isinstance(state["controller"], dict) or "External" not in state["controller"]:
            raise ValueError(f"requested Claude life is not externally controlled: {reference}")
        if state["life"] == "Alive" and not (metas[run]["end_reason"] == "floor-cleared"
                                              or metas[run]["end_reason"].startswith("FloorCleared")):
            raise ValueError(f"external life has not died or survived a clear: {reference}")
        command(binary, "verify", run)
        matches = [life for life in roster(run) if life["player"] == player]
        if len(matches) != 1:
            raise ValueError(f"external life absent from roster: {reference}")
        external.append(matches[0])
    if external and (external[0]["run"], external[0]["player"]) == (external[1]["run"], external[1]["player"]):
        raise ValueError("external lives must be distinct")
    if len({meta["code"] for meta in metas.values()}) != 1:
        raise ValueError("review runs must use the same compiled source identity")
    if len({meta["content_fingerprint"] for meta in metas.values()}) != 1:
        raise ValueError("review runs must use the same content fingerprint")

    sampled_ids = {(life["run"], life["player"]) for life in sampled}
    candidates = []
    for run in (runs if external else ()):
        for life in roster(run):
            if (run, life["player"]) not in sampled_ids:
                candidates.append(dict(life, seed=metas[run]["seed"]))
    selected = []
    for alive in (False, True):
        needed = sum(life["alive"] == alive for life in external) * 4
        matching = ranked([life for life in candidates if life["alive"] == alive], args.key, f"match-{alive}")
        if len(matching) < needed:
            raise ValueError("insufficient unsampled NPC lives matched for survival")
        selected.extend(matching[:needed])
    for life in selected:
        state = json.loads(command(binary, "player", life["run"], life["player"]))
        if state["controller"] != "Heuristic":
            raise ValueError("baseline candidate is not heuristic")
    lineup = ranked([*selected, *(dict(life, seed=metas[life["run"]]["seed"]) for life in external)], args.key, "lineup")
    labels = { (life["run"], life["player"]): f"Life {chr(65 + index)}" for index, life in enumerate(lineup) }
    for run in {life["run"] for life in lineup}:
        roster(run)

    review_text = []
    answer_key = []
    peer_index = 0
    aliases = {}
    for run in sorted(rosters, key=str):
        for peer in sorted(rosters[run], key=lambda life: life["player"]):
            identity = (run, peer["player"])
            if identity in labels:
                aliases[(run, peer["name"])] = labels[identity]
            else:
                peer_index += 1
                aliases[(run, peer["name"])] = f"Person {peer_index:04}"
    for life in lineup:
        run = life["run"]
        names = {name: alias for (source, name), alias in aliases.items() if source == run}
        pattern = re.compile(r"(?<!\w)(?:" + "|".join(re.escape(name) for name in sorted(names, key=lambda name: (-len(name), name))) + r")(?!\w)")
        text = pattern.sub(lambda match: names[match[0]], life["text"])
        text = re.sub(r"^(Life [A-J]) \(\d+\)", r"\1", text)
        review_text.append(text)
        answer_key.append(dict(provenance(life, metas[run]), label=labels[(run, life["player"])],
                               controller="claude" if (run, life["player"]) in {(value["run"], value["player"]) for value in external} else "heuristic"))

    output = args.output
    output.mkdir(parents=True)
    (output / "private").mkdir(mode=0o700)
    (output / "biographies.txt").write_text("\n\n".join(f"Biography {index:03}\n{life['text']}" for index, life in enumerate(sampled, 1)) + "\n")
    write_grades(output / "biography-grades.csv", [f"Biography {index:03}" for index in range(1, 101)])
    if lineup:
        (output / "lineup.txt").write_text("\n\n".join(review_text) + "\n")
        with (output / "lineup-responses.csv").open("w", newline="") as file:
            writer = csv.writer(file)
            writer.writerow(("life", "likely_llm", "confidence_0_to_2", "richer_why"))
            writer.writerows((f"Life {chr(65 + index)}", "", "", "") for index in range(len(lineup)))
    (output / "instructions.txt").write_text(
        "Biography review: grade each criterion 0 (absent), 1 (limited or ambiguous), or 2 (clear evidence).\n"
        "Distinct: would swapping this life with another sampled life be noticeable?\n"
        "Coherent: do its chapters follow from each other?\n"
        "Relational: did specific other people change this life?\n"
        "Epistemic: did knowledge or wrong beliefs change it?\n"
        "Material: did money, items or skills shape it?\n"
        "Persistent: are there multi-day pursuits beyond immediate reactions?\n"
        "Pass requires median total ≥8/12 and fewer than 10% scoring ≤4. Leave grades blank until a reader reviews them.\n\n"
        "Optional blind lineup (not required for MVP): when lineup files are present, identify exactly two lives you believe came from LLM controllers and explain whether they are richer. "
        "Use confidence 0 (guess), 1 (some evidence), or 2 (strong evidence). "
        "Lineup NPC lives are excluded from the biography sample. Give lineup reviewers only lineup.txt and lineup-responses.csv; "
        "keep the biography material and private/ separate until all responses are submitted. "
        "Do not open private/ before completing review.\n")
    private = {"worldlab": {"path": str(binary), "sha256": hashlib.sha256(binary.read_bytes()).hexdigest()}, "selection_key": args.key, "biographies": [dict(provenance(life, metas[life["run"]]), label=f"Biography {index:03}") for index, life in enumerate(sampled, 1)], "lineup": answer_key}
    (output / "private/answer-key.json").write_text(json.dumps(private, indent=2) + "\n")
    (output / "private").chmod(0o700)
    (output / "private/answer-key.json").chmod(0o600)
    (output / "status.json").write_text(json.dumps({"biographies": 100, "lineup_lives": len(lineup), "biography_review": "pending-human-grades", "blind_lineup": "optional-pending-human-review" if lineup else "optional-not-requested", "blind_lineup_required_for_mvp": False}, indent=2) + "\n")
    print(output)


if __name__ == "__main__":
    main()
