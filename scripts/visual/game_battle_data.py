#!/usr/bin/env python3
"""Writes game/app/data-battle.js: the battle pack's own definition of every move the fight screen offers, so a choice can say what it costs, how long it
takes and what it does without a number being typed in by hand.

    python3 scripts/visual/game_battle_data.py

Read from content/: arsenal/sword.kdl (slash aimed-cut riposte parry), arsenal/unarmed.kdl (punch and the fists), rules/battle/actions.kdl (every move anyone
can make), rules/battle/statuses.kdl (what guarding, parrying and dodging do), floors/1/items.kdl (the Recruit's Practice Blade as the battle sees it). The `says`
line of a move is the comment the pack's author wrote above it, verbatim; the few moves with no comment (the ones below in PLAIN) get one plain sentence worded
from their effect lines. Stdlib only; idempotent."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "content"
OUT = ROOT / "game/app/data-battle.js"

WANTED = ["slash", "aimed-cut", "riposte", "punch", "advance", "wait", "watch", "parry", "guard", "dodge", "drink-draught", "rally", "warning", "call-out", "protect",
          "flee", "withdraw", "disengage", "surrender"]
# No comment in the pack: one sentence from what the move's lines say (effect, phases, selector).
PLAIN = {
    "slash": "A plain cut with the weapon in hand, at the full force of the weapon.",
    "punch": "A plain blow with a bare fist, at the full force of the fists.",
    "advance": "Steps one band toward the foe, closing the distance.",
    "wait": "Does nothing for a few ticks.",
    "flee": "Turns to run: a stagger while turning stops it.",
    "surrender": "Raises empty hands and gives in.",
    "withdraw": "Steps one band back, quickly; a foe in reach gets its reaction.",
    "disengage": "Steps one band back, slowly and carefully, so a foe in reach gets no reaction.",
}
FILES = [CONTENT / "arsenal/sword.kdl", CONTENT / "arsenal/unarmed.kdl", CONTENT / "rules/battle/actions.kdl"]


def blocks(text):
    """Yield (comment, name, header, body) for each top-level `ability "name" ... { body }` in a kdl file."""
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        m = re.match(r'^\s{0,4}ability "([^"]+)"(.*)\{\s*$', lines[i])
        if m:
            comment = []
            j = i - 1
            while j >= 0 and lines[j].strip().startswith("//"):
                comment.insert(0, lines[j].strip()[2:].strip())
                j -= 1
            depth, body = 1, []
            i += 1
            while i < len(lines) and depth:
                depth += lines[i].count("{") - lines[i].count("}")
                if depth:
                    body.append(lines[i])
                i += 1
            yield " ".join(comment), m.group(1), m.group(2), body
            continue
        i += 1


def kv(text):
    return {k: int(v) if re.fullmatch(r"-?\d+", v) else v for k, v in re.findall(r'(\w[\w-]*)=("?[^\s"]+"?)', text.replace('"', ""))}


def parse(comment, name, header, body):
    a = {"tags": re.findall(r'tags="([^"]*)"', header)[0].split() if 'tags="' in header else []}
    a["says"] = PLAIN.get(name) or comment.replace("Items are abilities. ", "")
    a["says_from"] = "plain" if name in PLAIN else "pack"
    effects = []
    for raw in body:
        line = raw.strip()
        if line.startswith("phases "):
            a["phases"] = kv(line)
        elif line.startswith("cost "):
            a["cost"] = kv(line)
        elif line.startswith("selector "):
            a["selector"] = re.findall(r'"([^"]+)"', line)[0]
            a["range"] = kv(line).get("range")
        elif line.startswith("requires "):
            a["requires"] = re.findall(r'"(.*)"', line)[0]
        elif line.startswith("effect "):
            effects.append(" ".join(re.findall(r'^effect "([^"]+)"(?: "([^"]+)")?', line)[0]).strip() + " " + " ".join(f"{k}={v}" for k, v in kv(line).items()))
        elif line.startswith("intent "):
            a["intent"] = re.findall(r'"([^"]+)"', line)
        elif line.startswith("cooldown "):
            a["cooldown"] = int(line.split()[1])
        elif line.startswith("charges "):
            a["charges"] = int(line.split()[1])
        elif line.startswith("telegraph "):
            a.setdefault("telegraph", []).append(kv(line))
        elif line == "aimable":
            a["aimable"] = True
        elif line == "overdraw":
            a["overdraw"] = True
    a["effects"] = effects
    return a


def main():
    found = {}
    for path in FILES:
        for comment, name, header, body in blocks(path.read_text(encoding="utf8")):
            if name in WANTED and name not in found:
                found[name] = parse(comment, name, header, body)
    missing = [w for w in WANTED if w not in found]
    assert not missing, f"not found in the pack: {missing}"
    st = (CONTENT / "rules/battle/statuses.kdl").read_text(encoding="utf8")
    defend = {k: kv(re.search(rf'status "{k}"[^{{]*\{{[^}}]*?defend "(?:block|parry)" ([^\n]*)', st, re.S).group(1)) for k in ("guarding", "parrying")}
    dodge = kv(re.search(r'status "dodging".*?modifier ([^\n]*)', st, re.S).group(1))
    items = (CONTENT / "floors/1/items.kdl").read_text(encoding="utf8")
    blade = kv(re.search(r'equipment "practice-blade"[^\n]*\n\s*weapon ([^\n]*)', items).group(1))
    fists = kv(re.search(r'equipment "fists"[^\n]*\n\s*weapon ([^\n]*)', (CONTENT / "arsenal/unarmed.kdl").read_text(encoding="utf8")).group(1))
    data = {"weapon": {"name": "Recruit's Practice Blade", **blade}, "fists": fists, "statuses": {"guarding": defend["guarding"], "parrying": defend["parrying"], "dodging": dodge}, "abilities": found}
    head = ("/* GENERATED by scripts/visual/game_battle_data.py from the battle pack (content/arsenal/sword.kdl, arsenal/unarmed.kdl, rules/battle/actions.kdl,\n"
            " * rules/battle/statuses.kdl, floors/1/items.kdl); never edit by hand. G.data.battle.abilities[name] is the pack's definition of the move: tags, phases\n"
            " * (startup, resolve or active, recovery, in ticks), cost, selector, effects (a damage scale of 1000 is the weapon's full force), requires, cooldown,\n"
            " * charges, and `says`: the comment the pack's author wrote above it (says_from 'pack'), or one plain sentence (says_from 'plain') where there is none. */\n")
    one = lambda v: json.dumps(v, separators=(", ", ": "))
    body = ",\n".join(f"  {json.dumps(k)}: {one(v)}" for k, v in found.items())
    rest = f'"weapon": {one(data["weapon"])}, "fists": {one(data["fists"])}, "statuses": {one(data["statuses"])}'
    OUT.write_text(head + "(function () { 'use strict'; const G = window.G; G.data = G.data || {}; G.data.battle = { " + rest + ",\n abilities: {\n" + body + "\n } }; })();\n", encoding="utf8")
    print(f"{len(found)} moves written to {OUT.relative_to(ROOT)}")


main()
