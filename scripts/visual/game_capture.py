#!/usr/bin/env python3
"""Captures the real data the game prototype plays back, from `worldlab play`, and writes game/app/data.js.

    python3 scripts/visual/game_capture.py capture   # drive worldlab play (about two minutes), cache raw runs in .work/tmp/game/raw
    python3 scripts/visual/game_capture.py build     # raw runs + content/ -> game/app/data.js

Everything the prototype shows (names, places, prices, items, stats, people, messages, foes and their exchanges,
hunt takes, rests) comes from these runs of the pack (`--as 58 --seed 1 --players 100 --floors 5 --day-cap 9`),
never from the author. The outcomes are tables of what really happened, replayed by a seeded counter.
Stdlib only; needs target/debug/worldlab (or WORLDLAB=path, so a rebuild mid-capture cannot change the data). Extend a capture here, never edit data.js by hand."""
import json, os, re, subprocess, sys, random, collections
from multiprocessing import Pool
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RAW = ROOT / ".work/tmp/game/raw"
OUT = ROOT / "game/app/data.js"
ARGS = ["--as", "58", "--seed", "1", "--players", "100", "--floors", "5", "--day-cap", "9"]
BY_HAND = 'set-policy {"potion_below":400,"retreat_below":300,"tavern_talk":1,"share":"open","fights":"by-hand","encounters":"always-fight","lodging":"rough"}'


# ---------------------------------------------------------------- driving worldlab play
class Play:
    """One `worldlab play` process. Text mode returns the printed lines per command; json mode returns the decoded documents."""
    def __init__(self, json_mode=True):
        cmd = [os.environ.get("WORLDLAB", str(ROOT / "target/debug/worldlab")), "play"] + ARGS + (["--json"] if json_mode else [])
        self.p = subprocess.Popen(cmd, cwd=ROOT, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1)
        self.json = json_mode
        self.read()

    def read(self):
        lines = []
        while True:
            line = self.p.stdout.readline()
            if not line or line.startswith("Enter a command"):
                break
            lines.append(line.rstrip("\n"))
        if not self.json:
            return lines
        text, docs, at, dec = "\n".join(lines), [], 0, json.JSONDecoder()
        while at < len(text):
            if text[at] in " \n\r\t,":
                at += 1
            elif text[at] in "{":
                doc, at = dec.raw_decode(text, at)
                docs.append(doc)
            else:
                at = text.find("\n", at) if "\n" in text[at:] else len(text)
        return docs

    def cmd(self, command):
        self.p.stdin.write(command + "\n")
        self.p.stdin.flush()
        return self.read()

    def obs(self):
        return self.cmd("look")[-1] if self.json else self.cmd("look")

    def close(self):
        try:
            self.p.stdin.write("quit\n")
            self.p.stdin.flush()
            self.p.wait(timeout=30)
        except Exception:
            self.p.kill()


def person_state(o):
    s, lo = o["self"], o["last_outcome"] or {}
    return dict(t=o["time"]["day"] * 1440 + o["time"]["minute_of_day"], loc=s["location"], hp=s["hp"], hpmax=s["hp_max"], fat=s["fatigue"], stress=s["stress"],
                xp=s["xp"], xpnext=s["xp_next"], level=s["level"], col=s["col"], alive=s["alive"],
                inj=[[i["part_name"], i["severity"], i["mends"], i["wound"]] for i in s["injuries"]],
                lo={k: lo.get(k) for k in ("minutes", "xp", "col", "damage_taken", "encounters_won", "events")} | {"loot": [[x["kind"], x["qty"], x["grade"]] for x in lo.get("loot", [])]},
                cond=s["conditions"], failures=o["failures"], run_end=o["run_end"], wear=s["weapon"]["durability"] if s["weapon"] else None)


# ---------------------------------------------------------------- fights
def gauges(b):
    return {x["name"]: x["current"] for x in b["self"]["gauges"]}


def battle_snap(o):
    b, g = o["battle"], gauges(o["battle"])
    return dict(tick=b["tick"], vit=g["vitality"], vmax=next(x["maximum"] for x in b["self"]["gauges"] if x["name"] == "vitality"), stam=g["stamina"], foc=g["focus"], mor=g["morale"],
                hurt=[[h["name"], h["condition"]] for h in b["self"]["hurt_parts"]],
                foe=dict(kind=b["enemies"][0]["kind"], hp=b["enemies"][0]["health"], of=b["enemies"][0]["health_bands"],
                         hurt=[[h["name"], h["condition"]] for h in b["enemies"][0]["hurt_parts"]], dist=b["enemies"][0]["distance"]),
                cue=(b["intents"][0]["cue"] if b["intents"] else ""), lands=(b["intents"][0]["lands_in"] if b["intents"] else None),
                opts=[x["ability"] for x in b["options"]],
                aims=sorted({a for tg in b["target_groups"] for t in tg for a in t["aims"]}))


def option_command(b, ability, aim=None):
    for index, x in enumerate(b["options"]):
        if x["ability"] == ability:
            target = b["target_groups"][x["target_group"]][0]["actor"]
            return f'battle-move {index} {x["sources"][0]["instance"]} {"self" if target is None else target}' + (f" {aim}" if aim else "")
    return None


def strategy(name, rng):
    fixed = {"slash": "slash", "punch": "punch", "wait": "wait", "watch": "watch", "guard": "guard", "dodge": "dodge", "parry": "parry"}
    if name in fixed:
        return lambda b, i: (fixed[name], None)
    if name == "aimed-head":
        return lambda b, i: ("aimed-cut", "head")
    if name == "aimed-leg":
        return lambda b, i: ("aimed-cut", "left-hindleg")
    alt = {"dodge-slash": "dodge", "parry-slash": "parry", "rally-slash": "rally"}
    if name in alt:
        return lambda b, i: (alt[name] if i % 2 == 0 else "slash", None)
    leave = {"flee3": "flee", "withdraw3": "withdraw", "disengage3": "disengage", "surrender3": "surrender"}
    if name in leave:
        return lambda b, i: (leave[name] if i >= 2 else "slash", None)
    if name == "drink":
        return lambda b, i: ("drink-draught" if i % 2 == 1 else "slash", None)
    pool = ["slash", "slash", "aimed-cut", "parry", "punch", "guard", "dodge", "wait", "watch", "rally", "drink-draught", "warning", "call-out"]

    def rand(b, i):
        a = rng.choice([p for p in pool if any(x["ability"] == p for x in b["options"])])
        return (a, rng.choice(["head", "torso", "left-hindleg", "vital", "body"]) if a == "aimed-cut" else None)
    return rand


STRATEGIES = ["slash", "punch", "aimed-head", "aimed-leg", "wait", "watch", "guard", "dodge", "parry", "dodge-slash", "parry-slash",
              "flee3", "withdraw3", "disengage3", "surrender3", "rally-slash", "drink"] + [f"rand{n}" for n in range(1, 9)]


def fight_session(job):
    """Hunt by hand in one zone with one strategy for a few hours; every request and the move that answered it."""
    zone, name, seed = job
    rng, choose, pl, log = random.Random(seed), strategy(name, random.Random(seed)), Play(), []
    pl.cmd(BY_HAND)
    pl.cmd(f"travel {zone}")
    for hunt in range(4):
        pl.cmd("hunt 1h")
        o, step = pl.obs(), 0
        if not o["self"]["alive"]:
            break
        while o["battle"] and step < 40:
            b, pre = o["battle"], battle_snap(o)
            ability, aim = choose(b, step)
            command = option_command(b, ability, aim)
            if command is None:
                ability, aim = next(a for a in ("advance", "slash", "guard", "wait") if option_command(b, a)), None
                command = option_command(b, ability)
            rec = dict(zone=zone, strat=name, hunt=hunt, step=step, pre=pre, move=ability, aim=aim)
            try:
                pl.cmd(command)
                o2 = pl.obs()
            except BrokenPipeError:
                # A person who falls ends the session: `worldlab play` prints the turn report and exits, with no last observation.
                rec["died"] = True
                log.append(rec)
                return log
            if o2["battle"]:
                rec["post"] = battle_snap(o2)
            else:
                rec["end"] = person_state(o2)
            log.append(rec)
            o, step = o2, step + 1
            if "end" in rec:
                break
        if not o["self"]["alive"]:
            break
    pl.close()
    return log


def capture_corpus():
    jobs = [(zone, name, n) for zone in (1, 5) for n, name in enumerate(STRATEGIES)]
    with Pool(8) as pool:
        logs = pool.map(fight_session, jobs)
    (RAW / "fights.json").write_text(json.dumps([r for log in logs for r in log]))


# ---------------------------------------------------------------- hunts, rests, realm
def capture_hunts():
    """Consecutive one-hour hunts under the starting policy (fights by habit), resting every third hour."""
    chains = {}
    for zone, hunts in ((1, 12), (5, 14)):
        pl, log = Play(), []
        pl.cmd(f"travel {zone}")
        log.append(("travel", person_state(pl.obs())))
        for i in range(hunts):
            if i and i % 3 == 0:
                for step in ("travel 0", "rest-to-heal 6", f"travel {zone}"):
                    pl.cmd(step)
                    log.append((step.split()[0], person_state(pl.obs())))
            pl.cmd("hunt 1h")
            o = pl.obs()
            log.append(("hunt", person_state(o)))
            if not o["self"]["alive"]:
                break
        pl.close()
        chains[zone] = log
    (RAW / "hunts.json").write_text(json.dumps(chains))


def capture_rests():
    rows = []
    for lodging, hours, heal in [("bunk", 1, 0), ("bunk", 2, 0), ("bunk", 6, 0), ("rough", 6, 0), ("room", 6, 0), ("bunk", 6, 1), ("rough", 6, 1), ("room", 6, 1)]:
        pl = Play()
        for c in ("travel 1", "hunt 1h", "travel 0",
                  'set-policy ' + json.dumps({"potion_below": 400, "retreat_below": 300, "tavern_talk": 1, "share": "open", "fights": "habit", "encounters": "avoid-stronger", "lodging": lodging})):
            pl.cmd(c)
        before = person_state(pl.obs())
        pl.cmd(f"rest-to-heal {hours}" if heal else f"rest {hours}h")
        rows.append(dict(lodging=lodging, hours=hours, heal=heal, before=before, after=person_state(pl.obs())))
        pl.close()
    (RAW / "rests.json").write_text(json.dumps(rows))


def realm_timeline(first):
    """Wait an hour at a time for a day and a half; the messages that arrive and every commitment seen."""
    pl = Play()
    if first:
        pl.cmd(first)
    start = pl.obs()
    seen, timeline = {m["id"] for m in start["inbox"]}, [dict(m, at=0) for m in start["inbox"]]
    commitments = {c["id"]: c for c in start["commitments"]}
    for hour in range(36):
        pl.cmd("wait 60")
        o = pl.obs()
        now = o["time"]["day"] * 1440 + o["time"]["minute_of_day"]
        for m in o["inbox"]:
            if m["id"] not in seen:
                seen.add(m["id"])
                timeline.append(dict(m, at=now))
        for c in o["commitments"]:
            commitments.setdefault(c["id"], c)
    journal = [dict(time=e["time"], kind=e["kind"], text=e["text"]) for e in pl.cmd("journal 5") if isinstance(e, dict) and "text" in e]
    final = [(c["id"], c["state"]) for c in o["commitments"]]
    pl.close()
    return dict(timeline=timeline, commitments=commitments, journal=journal, final=final)


def capture_realm():
    """What the realm does around a person who lets the first proposal lapse, and around one who accepts it."""
    (RAW / "realm.json").write_text(json.dumps(dict(lapsed=realm_timeline(None), joined=realm_timeline("reply 31 accept"))))


def capture_places():
    """The look at each place the prototype lets a person walk to, in words (text mode), and the first observation as JSON."""
    pl = Play(json_mode=False)
    looks = {}
    first = pl.cmd("look")
    looks[0] = first
    beliefs = pl.cmd("beliefs")
    learned = {}
    for to in (1, 2, 3, 2, 6, 5, 0):
        out = pl.cmd(f"travel {to}")
        look = pl.cmd("look")
        looks.setdefault(to, look)
        learned.setdefault(to, [l.strip() for l in look if l.strip().startswith("learned ")])
    maps = pl.cmd("map")
    pl.close()
    pj = Play()
    obs0 = pj.obs()
    pj.close()
    (RAW / "places.json").write_text(json.dumps(dict(looks={str(k): v for k, v in looks.items()}, learned={str(k): v for k, v in learned.items()}, map=maps, beliefs=beliefs, obs0=obs0)))


def capture_text_after_hunts():
    """The words the client prints after a first win in each zone: beliefs learned and the wound line."""
    pl = Play(json_mode=False)
    out = {}
    for name, steps in (("west", ["travel 1", "hunt 1h"]), ("east", ["travel 0", "travel 5", "hunt 1h"])):
        for c in steps:
            pl.cmd(c)
        look = pl.cmd("look")
        out[name] = [l.strip() for l in look if l.strip().startswith(("learned ", "Injuries", "Last action", "Conditions", "Skills"))]
    pl.close()
    (RAW / "words.json").write_text(json.dumps(out))


def capture_levels():
    """Level by level: health, vitality in a fight and the experience asked, from slashing through East Hills by hand."""
    pl, levels = Play(), {}
    pl.cmd(BY_HAND)
    pl.cmd("travel 5")
    for hunt in range(24):
        pl.cmd("hunt 1h")
        o = pl.obs()
        while o["battle"]:
            vmax = battle_snap(o)["vmax"]
            s = o["self"]
            row = levels.setdefault(s["level"], dict(level=s["level"], hpmax=s["hp_max"], xpnext=s["xp_next"], vmax=None))
            row["vmax"] = row["vmax"] or vmax
            pl.cmd(option_command(o["battle"], "slash") or option_command(o["battle"], "advance"))
            try:
                o = pl.obs()
            except BrokenPipeError:
                (RAW / "levels.json").write_text(json.dumps(sorted(levels.values(), key=lambda x: x["level"])))
                return
        s = o["self"]
        levels.setdefault(s["level"], dict(level=s["level"], hpmax=s["hp_max"], xpnext=s["xp_next"], vmax=None))
        if hunt % 2 == 1 or s["hp"] < s["hp_max"] // 2:
            for step in ("travel 0", "rest-to-heal 6", "travel 5"):
                pl.cmd(step)
        if len(levels) >= 4 and all(v["vmax"] for v in levels.values()):
            break
        if hunt >= 14 and len(levels) >= 3 and all(v["vmax"] for v in levels.values()):
            break
    pl.close()
    (RAW / "levels.json").write_text(json.dumps(sorted(levels.values(), key=lambda x: x["level"])))


def capture():
    RAW.mkdir(parents=True, exist_ok=True)
    for step in (capture_places, capture_text_after_hunts, capture_realm, capture_levels, capture_rests, capture_hunts, capture_corpus):
        print("capturing", step.__name__, flush=True)
        step()


# ---------------------------------------------------------------- building data.js
CONTENT = ROOT / "content"
SLUG = lambda name: re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")
ICONS = {p.stem for p in (CONTENT / "icons").glob("*.webp")}


def kdl_texts():
    """Every `item|place|creature "Name"` in content/ with the first words it says of itself."""
    found = {}
    for path in sorted(CONTENT.rglob("*.kdl")):
        lines = path.read_text(encoding="utf8").split("\n")
        for at, line in enumerate(lines):
            m = re.match(r'\s*(item|place|creature|monster)\s+"([^"]+)"(?:\s+"((?:[^"\\]|\\.)*)")?', line)
            if not m or m.group(2) in found:
                continue
            text = m.group(3)
            if text is None:
                for later in lines[at + 1:at + 8]:
                    t = re.match(r'\s*(?:says|describe|lede)\s+"((?:[^"\\]|\\.)*)"', later)
                    if t:
                        text = t.group(1)
                        break
            if text:
                found[m.group(2)] = text.replace('\\"', '"').replace("**", "")
    return found


def lock_ids(kind):
    names = {}
    for line in (CONTENT / "ids.lock").read_text(encoding="utf8").split("\n"):
        m = re.match(rf'{kind} "([^"]+)" (\d+)$', line)
        if m:
            names[int(m.group(2))] = m.group(1)
    return names


def condition_texts():
    text = (CONTENT / "rules/world/conditions.kdl").read_text(encoding="utf8")
    out = {}
    for m in re.finditer(r'condition "([^"]+)" \{(.*?)\n\}', text, re.S):
        body = m.group(2)
        title = re.search(r'title "([^"]+)"', body)
        describe = re.search(r'describe "((?:[^"\\]|\\.)*)"', body)
        lasts = re.search(r"lasts-minutes (\d+)", body)
        then = re.search(r'then "([^"]+)"', body)
        if title:
            out[m.group(1)] = dict(title=title.group(1), text=describe.group(1) if describe else "", lasts=int(lasts.group(1)) if lasts else None, then=then.group(1) if then else None)
    return out


def terms():
    out = {"ability": {}, "cue": {}, "wound": {}, "part": {}}
    for line in (CONTENT / "rules/text/terms.kdl").read_text(encoding="utf8").split("\n"):
        m = re.match(r'term "(ability|cue|wound|part)" "([^"]+)" "([^"]+)"', line)
        if m:
            out[m.group(1)][m.group(2)] = m.group(3)
    return out


def parse_money(text):
    m = re.match(r"(.+?) (\d+) col$", text.strip())
    return [m.group(1), int(m.group(2))] if m else None


def split_levels(line, label):
    """`Steady hands I · Hardy II` into [{name, level}]."""
    out = []
    for part in line[len(label):].split(" · "):
        m = re.match(r"(.+?)(?: ([IV]+))?$", part)
        out.append(dict(name=m.group(1), level=m.group(2) or ""))
    return out


def parse_look(lines):
    """One `look` in words into the facts the screens need."""
    d = dict(vendors=[], people=[], stations=[], pastimes=[], beds=[], routes=[], quests=[], atLeisure=[], waters=[], landmarks=[], care=None, inn=None, weather=None)
    vendor = None
    for line in lines:
        m = re.match(r"Day (\d+), (\d+):(\d+) · (.+) \((\d+)\)$", line)
        if m:
            d.update(day=int(m.group(1)), minute=int(m.group(2)) * 60 + int(m.group(3)), name=m.group(4), id=int(m.group(5)))
        elif line.startswith("People: "):
            for part in line[8:].split(" · "):
                p = re.match(r"(.+) \((\d+)\) level (\d+), (man|woman) age (\d+) with (.+)$", part)
                if p:
                    d["people"].append(dict(id=int(p.group(2)), name=p.group(1), level=int(p.group(3)), gender=p.group(4), age=int(p.group(5)), weapon=p.group(6)))
        elif line.startswith("Stations: "):
            d["stations"] = [dict(name=x.split(",")[0], fee=int(re.search(r"(\d+) col", x).group(1))) for x in line[10:].split(" · ")]
        elif line.startswith("Pastimes: "):
            for x in line[10:].split(" · "):
                q = re.match(r"(.+?) \((\d+)\) (\d+) col", x)
                d["pastimes"].append(dict(name=q.group(1), id=int(q.group(2)), col=int(q.group(3))))
        elif line.startswith("Inn: "):
            m2 = re.match(r"Inn: (\d+) col for (?:(\d+) h)?\s*(?:(\d+) min)?", line)
            d["inn"] = dict(fee=int(m2.group(1)), minutes=int(m2.group(2) or 0) * 60 + int(m2.group(3) or 0))
        elif line.startswith("Beds: "):
            for x in line[6:].split(" · "):
                q = re.match(r"(\w+) (\d+) col \((\w+)\)", x)
                d["beds"].append(dict(bed=q.group(1), col=int(q.group(2)), comfort=q.group(3)))
        elif line.startswith("Care: "):
            d["care"] = line[6:]
        elif line.startswith("Landmarks: "):
            d["landmarks"] = line[11:].split(" · ")
        elif line.startswith("Waters: "):
            d["waters"] = line[8:].split(" · ")
        elif line.startswith("Quests offered: "):
            d["quests"] = [re.sub(r" \(\d+\)", "", x) for x in line[16:].split(" · ")]
        elif line.startswith("At leisure: "):
            d["atLeisure"] = line[12:].split(" · ")
        elif line.startswith("Routes: "):
            for part in line[8:].split(" · "):
                r = re.match(r"(.+) \((\d+)\), (\d+) minutes", part)
                d["routes"].append(dict(to=int(r.group(2)), name=r.group(1), minutes=int(r.group(3))))
        elif line.startswith("Vendor "):
            v = re.match(r"Vendor (\S+) \((\d+)\)", line)
            vendor = dict(slug=v.group(1), id=int(v.group(2)), sells=[], buys=[], repair=None)
            d["vendors"].append(vendor)
        elif vendor and line.startswith("  sells: "):
            vendor["sells"] = [x for x in (parse_money(t) for t in line[9:].split(" · ")) if x]
        elif vendor and line.startswith("  buys: "):
            vendor["buys"] = [x for x in (parse_money(t) for t in line[8:].split(" · ")) if x]
        elif vendor and line.startswith("  repairs item"):
            vendor["repair"] = int(re.search(r"for (\d+) col", line).group(1))
        elif line.startswith("Weather: "):
            d["weather"] = line[9:]
    return d


def parse_self(lines):
    d = dict(friends=[])
    for line in lines:
        for key, label in (("gifts", "Gifts: "), ("flaws", "Flaws: "), ("aptitudes", "Aptitudes: "), ("knacks", "Knacks: "), ("keeping", "Keeping: ")):
            if line.startswith(label):
                d[key] = split_levels(line, label)
        if line.startswith("Temperament: "):
            d["temperament"] = line[13:].split(" · ")
        if line.startswith("Outside: "):
            d["outside"] = line[9:]
        if line.startswith("Background: "):
            d["background"] = line[12:]
        m = re.match(r"  (\w[\w ]+) \((\d+)\): warmth (\w+) · trust (\w+) · respect (\w+) · familiarity ([\d.]+)% · (\w+)", line)
        if m and not any(f["id"] == int(m.group(2)) for f in d["friends"]):
            d["friends"].append(dict(name=m.group(1), id=int(m.group(2)), warmth=m.group(3), trust=m.group(4), respect=m.group(5), familiarity=float(m.group(6)), tie=m.group(7)))
    return d


def build_fights():
    """Every exchange seen, as a table a seeded counter replays: foe -> ability -> cue -> foe health bands -> outcomes.
    An outcome is [bands the foe lost, vitality lost, stamina, focus, morale (changes), the cue now shown, ticks until it lands,
    the options now offered (index), the aims now offered (index), parts of the foe newly hurt, parts of the person newly hurt, how it ended, ticks]."""
    records = json.loads((RAW / "fights.json").read_text())
    optsets, aimsets = [], []

    def index(pool, value):
        if value not in pool:
            pool.append(value)
        return pool.index(value)

    table = collections.defaultdict(lambda: collections.defaultdict(lambda: collections.defaultdict(lambda: collections.defaultdict(list))))
    starts, fresh = {}, {}
    for r in records:
        pre, post = r["pre"], r.get("post")
        kind = pre["foe"]["kind"]
        # A foe's start is its first fresh engagement (tick 7) in any hunt, not only the first: the dire wolf and thornback wasp are
        # never the first foe of a zone's first hunt. The earliest hunt, then the most stamina, so a start carries the least earlier wear.
        if r["step"] == 0 and pre["tick"] == 7 and (kind not in starts or (r["hunt"], -pre["stam"]) < fresh[kind]):
            fresh[kind] = (r["hunt"], -pre["stam"])
            starts[kind] = dict(cue=pre["cue"], lands=pre["lands"], tick=pre["tick"], dist=pre["foe"]["dist"], opts=index(optsets, pre["opts"]), aims=index(aimsets, pre["aims"]),
                                vit=pre["vit"], vmax=pre["vmax"], stam=pre["stam"], foc=pre["foc"], mor=pre["mor"], bands=pre["foe"]["of"])
        if r.get("died"):
            continue
        if post:
            foe_changes = [h for h in post["foe"]["hurt"] if h not in pre["foe"]["hurt"]]
            mine = [h for h in post["hurt"] if h not in pre["hurt"]]
            outcome = [pre["foe"]["hp"] - post["foe"]["hp"], pre["vit"] - post["vit"], post["stam"] - pre["stam"], post["foc"] - pre["foc"], post["mor"] - pre["mor"],
                       post["cue"], post["lands"], index(optsets, post["opts"]), index(aimsets, post["aims"]), foe_changes, mine, "", post["tick"] - pre["tick"]]
        else:
            lo = r["end"]["lo"]
            ended = "won" if lo["encounters_won"] else "left"
            outcome = [pre["foe"]["hp"], 0, 0, 0, 0, "", None, index(optsets, []), index(aimsets, []), [], [], ended, 0]
        bucket = table[kind][r["move"]][pre["cue"]][str(pre["foe"]["hp"])]
        if outcome not in bucket and len(bucket) < 4:
            bucket.append(outcome)
    plain = {k: {a: {c: dict(h) for c, h in cs.items()} for a, cs in abilities.items()} for k, abilities in table.items()}
    # The most of each fight gauge a person was seen with (stamina 106, focus 50, morale 100 in these runs): the ceilings the prototype clamps to.
    ceilings = dict(stam=max(r["pre"]["stam"] for r in records), foc=max(r["pre"]["foc"] for r in records), mor=100)
    return dict(starts=starts, optsets=optsets, aimsets=aimsets, ceilings=ceilings, table=plain), records


def build_hunts():
    chains = json.loads((RAW / "hunts.json").read_text())
    kinds = lock_ids("item")
    out = {}
    for zone, log in chains.items():
        rows, prev = [], None
        for what, st in log:
            if what == "hunt":
                before = {(i[0], i[3]) for i in prev["inj"]}
                lo = st["lo"]
                rows.append(dict(xp=lo["xp"], col=lo["col"], dmg=lo["damage_taken"], won=lo["encounters_won"], events=[e for e in lo["events"] if e in ("retreated", "flight")],
                                 loot=[[kinds[k], q] for k, q, g in lo["loot"]], fat=st["fat"] - prev["fat"], minutes=lo["minutes"], wear=(prev["wear"] or 0) - (st["wear"] or 0),
                                 inj=[[i[0], i[1], i[3], i[2] - st["t"]] for i in st["inj"] if (i[0], i[3]) not in before]))
            prev = st
        out[zone] = rows
    return out


def injury_ladder(records):
    """New wounds by the damage taken in a first fight from a whole body: what hurts when so much was taken."""
    seen = {}
    for r in records:
        if "end" in r and r["hunt"] == 0:
            end = r["end"]
            dmg = end["lo"]["damage_taken"]
            if dmg and dmg not in seen:
                seen[dmg] = [[i[0], i[1], i[3], i[2] - end["t"]] for i in end["inj"]]
    return [[d, seen[d]] for d in sorted(seen)]


def build():
    if not (RAW / "fights.json").exists():
        sys.exit("run capture first")
    places_raw = json.loads((RAW / "places.json").read_text())
    words = json.loads((RAW / "words.json").read_text())
    realm = json.loads((RAW / "realm.json").read_text())
    rests = json.loads((RAW / "rests.json").read_text())
    levels = json.loads((RAW / "levels.json").read_text())
    texts, item_ids, conditions, term = kdl_texts(), lock_ids("item"), condition_texts(), terms()
    fights, records = build_fights()
    hunts = build_hunts()
    me = parse_self(places_raw["looks"]["0"])
    s0 = places_raw["obs0"]["self"]

    places = {}
    for look in places_raw["looks"].values():
        p = parse_look(look)
        places[p["id"]] = dict(id=p["id"], name=p["name"], lede=texts.get(p["name"], ""), weather=p["weather"], people=p["people"], atLeisure=p["atLeisure"], stations=p["stations"],
                               waters=p["waters"], landmarks=p["landmarks"], vendors=p["vendors"], pastimes=p["pastimes"], inn=p["inn"], beds=p["beds"], care=p["care"], quests=p["quests"],
                               routes=p["routes"], learned=[re.sub(r"^learned ", "", x) for x in places_raw["learned"].get(str(p["id"]), [])])
    gates = []
    for line in places_raw["map"]:
        m = re.match(r"Way: Town of Beginnings \(0\) to (.+) \((\d+)\), 0 minutes · barred", line)
        if m:
            gates.append(dict(id=int(m.group(2)), name=m.group(1)))
    names = {pid: p["name"] for pid, p in places.items()}
    names.update({g["id"]: g["name"] for g in gates})
    for p in places.values():
        for r in p["routes"]:
            names.setdefault(r["to"], r["name"])

    used = set()
    for p in places.values():
        for v in p["vendors"]:
            used.update(n for n, _ in v["sells"])
            used.update(n for n, _ in v["buys"])
    used.update(["Recruit's Practice Blade", "Herbal Draught", "Boar Loin", "Boar Hide", "Wolf Pelt", "Wolf Fang", "Wasp Chitin", "Barley Gruel"])
    items = {n: dict(name=n, icon=SLUG(n) if SLUG(n) in ICONS else None, lede=texts.get(n, ""), kind=next((k for k, v in item_ids.items() if v == n), None)) for n in sorted(used)}
    foe_names = {"frenzy-boar": "Frenzy Boar", "hill-wolf": "Hill Wolf", "dire-wolf": "Dire Wolf", "thornback-wasp": "Thornback Wasp"}
    foes = {k: dict(name=v, icon=SLUG(v) if SLUG(v) in ICONS else None, lede=texts.get(v, ""), start=fights["starts"].get(k)) for k, v in foe_names.items()}

    seq = {}
    for r in records:
        if r["strat"] == "slash" and r["step"] == 0:
            seq.setdefault(str(r["zone"]), []).append((r["hunt"], r["pre"]["foe"]["kind"]))
    huntFoes = {z: [k for _, k in sorted(v)] for z, v in seq.items()}

    rest_rows = {}
    for r in rests:
        rest_rows[f'{r["lodging"]}-{r["hours"]}-{r["heal"]}'] = dict(col=r["before"]["col"] - r["after"]["col"], minutes=r["after"]["t"] - r["before"]["t"], fatAfter=r["after"]["fat"], hpAfter=r["after"]["hp"],
                                                                 mendsBefore=[i[2] - r["before"]["t"] for i in r["before"]["inj"]], mendsAfter=[i[2] - r["after"]["t"] for i in r["after"]["inj"]])

    all_people = {}
    for look in places_raw["looks"].values():
        for p in parse_look(look)["people"]:
            all_people[p["id"]] = p["name"]
    for f in me["friends"]:
        all_people[f["id"]] = f["name"]

    def branch(b):
        journal = [e for e in b["journal"] if "learned of the report" not in e["text"]]
        out = []
        for m in b["timeline"]:
            c = b["commitments"][str(m["id"])]
            who = (all_people.get(m["from"]) or "").split(" ")[0]
            said = next((e["text"] for e in journal if e["time"] == m["time"] and "promised" in e["text"] and who and who in e["text"]), None)
            end = c["window"]["end"]
            out.append(dict(id=m["id"], at=1080 + m["time"], frm=m["from"], content=m["content"], state=c["state"], start=1080 + c["window"]["start"], end=(1080 + end) if end < 10 ** 6 else None, said=said))
        return out


    data = dict(
        protocol=places_raw["obs0"]["protocol"],
        me=dict(id=58, name="Mio Nakamura", age=s0["sheet"]["age"], gender=s0["gender"], outside=me["outside"], background=me["background"], gifts=me["gifts"], flaws=me["flaws"],
                aptitudes=me["aptitudes"], knacks=me["knacks"], keeping=me["keeping"], temperament=me["temperament"]),
        friends=me["friends"], peopleNames={str(k): v for k, v in all_people.items()},
        start=dict(t=1080, loc=0, col=s0["col"], hp=s0["hp"], hpMax=s0["hp_max"], fatigue=s0["fatigue"], stress=s0["stress"], xp=s0["xp"], level=s0["level"], xpNext=s0["xp_next"],
                   durability=s0["weapon"]["durability"], beltPlaces=s0["pack"]["belt_places"], packPlaces=s0["pack"]["places"], policy=s0["policy"],
                   conditions=[dict(key="well-fed", grade=2, until=1080 + 600)], belt=[dict(item="Herbal Draught", grade=2, qty=2)]),
        levels={str(l["level"]): l for l in levels},
        conditions={k: conditions[k] for k in ("well-fed", "peckish", "hungry", "slept-well", "slept-rough")},
        items=items, foes=foes, places={str(k): v for k, v in places.items()}, gates=gates, names={str(k): v for k, v in names.items()},
        terms=term, words=words, huntFoes=huntFoes, hunts=hunts, injuries=injury_ladder(records), rests=rest_rows,
        fights=fights, realm=dict(lapsed=branch(realm["lapsed"]), joined=branch(realm["joined"])),
        beliefs0=[l for l in places_raw["beliefs"] if " is " in l],
        band=next((m.group(1) for e in realm["joined"]["journal"] for m in [re.search(r"joined (.+)\.$", e["text"])] if m), None),
    )
    head = ("/* GENERATED by scripts/visual/game_capture.py from real runs of the pack; never edit by hand.\n"
            " *\n"
            " * Provenance. Every name, place, price, item, person, message, foe exchange and take below was printed by\n"
            " *   target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9 [--json]\n"
            " * driven over stdin by that script, plus the pack's own words from content/ (floors/1/codex.kdl, rules/text/terms.kdl,\n"
            " * rules/world/conditions.kdl, ids.lock, icons/). The commands it sends, by use:\n"
            " *   look; map; beliefs; travel 1|2|3|6|5|0 with look after each         the places, their offers, routes, who is there\n"
            " *   set-policy {fights:by-hand,encounters:always-fight,...}; travel 1|5; hunt 1h;\n"
            " *   battle-move <option> <source> <target|self> [aim]                   25 strategies x 2 grounds x 4 hunts: every request and its answer\n"
            " *   hunt 1h x12 (West Field), x14 (East Hills) with travel 0 + rest-to-heal 6 between   the habit takes, levels, wounds\n"
            " *   rest 1h|2h|6h, rest-to-heal 6 under lodging rough|bunk|room          what a night costs and mends\n"
            " *   reply 31 accept (or not); wait 60 x36                                the messages the realm sends, two branches\n"
            " * `hunt 2h` to `hunt 6h` answer invalid-params in worldlab play (only 1h is accepted), so the prototype hunts one hour\n"
            " * at a time. A person who falls ends the worldlab session, so no death record exists beyond the vitality that led to it.\n"
            " * The tables are what really happened; a seeded counter picks among them, so a click path repeats.\n */\n")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(head + "window.G = window.G || {};\nG.data = " + json.dumps(data, separators=(",", ":"), ensure_ascii=False) + ";\n", encoding="utf8")
    print(f"wrote {OUT} ({OUT.stat().st_size // 1024} KB)")



if __name__ == "__main__":
    command = sys.argv[1] if len(sys.argv) > 1 else "help"
    if command == "capture":
        capture()
    elif command == "step":
        RAW.mkdir(parents=True, exist_ok=True)
        for name in sys.argv[2:]:
            globals()["capture_" + name]()
    elif command == "fights":
        RAW.mkdir(parents=True, exist_ok=True)
        capture_corpus()
    elif command == "build":
        build()
    else:
        print(__doc__)
