#!/usr/bin/env python3
"""Strictly validate the shipped larder cards and their authored world counterparts."""
import collections
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[2]
DOCUMENT = Path(__file__).with_name("w1.json")
KINDS = {
    "find": {"card", "id", "name", "floor", "group", "zones", "when", "rarity", "rule", "describe", "lookalike"},
    "fare": {"card", "id", "name", "floor", "form", "family", "station", "savour", "features", "with", "rule", "describe"},
    "taste": {"card", "creature", "loves", "hates", "note"},
}
RULES = {
    "fills-more": (2, 3), "no-kitchen": None, "sound-sleep": None,
    "ends-hangover": None, "gives-light": (30, 120), "steadies-nerve": None,
    "lifts-table": None, "grade-gentler": None, "warms": (120, 360),
    "wakes": (120, 240), "eases-homesick": None, "settles-stomach": None,
    "sharpens-notice": (120, 360), "loosens-tongue": None, "keeps-walking": (120, 360),
}
HARMS = {"sours-table", "sickens", "sleepless", "jitters", "hangover", "dulls-notice", "nothing"}
GROUPS = {"greens", "mushroom", "fruit", "spice", "grain", "dairy", "sweet", "red-meat", "fowl", "fish"}


def slug(text):
    return re.sub(r"[^a-z0-9]+", "-", text.lower()).strip("-")


def shape(value, fields):
    assert isinstance(value, dict) and set(value) == fields, f"invalid shape: {value}"


def rule(value):
    shape(value, {"kind", "amount"})
    assert value["kind"] in RULES
    bounds = RULES[value["kind"]]
    assert value["amount"] is None if bounds is None else type(value["amount"]) is int and bounds[0] <= value["amount"] <= bounds[1]


def validate(document):
    shape(document, {"parts"})
    assert len(document["parts"]) == 3
    defined = set()
    texts = set()
    seen_rules = set()
    seen_harms = set()
    for floor, part in enumerate(document["parts"], 1):
        shape(part, {"part", "cards"})
        assert part["part"] == f"whimsy-floor-{floor:02}"
        counts = collections.Counter(card["card"] for card in part["cards"])
        assert counts == {"find": 12, "fare": 10, "taste": 7 if floor == 1 else 9}
        authored = (ROOT / f"floors/{floor}/whimsy-larder.kdl").read_text()
        existing = "\n".join(path.read_text() for path in ROOT.glob("**/*.kdl") if "cards" not in path.parts)
        declared = {slug(name) for name in re.findall(r'(?:item|location|monster) "([^"]+)"', existing)}
        floor_finds = {}
        floor_creatures = set()
        rarities = collections.Counter()
        forms = collections.Counter()
        doubles = 0
        for card in part["cards"]:
            assert card["card"] in KINDS
            shape(card, KINDS[card["card"]])
            if "id" in card:
                assert card["id"] == slug(card["name"]) and card["id"] not in defined
                defined.add(card["id"])
                assert card["floor"] == floor
                assert f'item "{card["name"]}"' in authored
            for field in ("describe", "note"):
                if field in card:
                    assert isinstance(card[field], str) and len(card[field].split()) <= 45
                    assert card[field] not in texts
                    texts.add(card[field])
            if card["card"] in ("find", "fare"):
                rule(card["rule"])
                seen_rules.add(card["rule"]["kind"])
                block = re.search(r'(?:find|fare-rule) "' + re.escape(card["name"]) + r'" \{([^}]+)\}', authored).group(1)
                assert f'rule "{card["rule"]["kind"]}"' in block
                if card["rule"]["amount"] is not None:
                    assert f'amount={card["rule"]["amount"]}' in block
            if card["card"] == "find":
                assert card["group"] in GROUPS
                assert 1 <= len(card["zones"]) <= 2 and all(zone in declared for zone in card["zones"])
                shape(card["when"], {"weather", "after", "hours", "run"})
                hours = card["when"]["hours"]
                assert hours is None or len(hours) == 2 and all(type(hour) is int and 0 <= hour < 24 for hour in hours)
                assert card["when"]["weather"] in (None, "clear", "overcast", "rain", "fog", "snow", "wind", "heat")
                assert card["when"]["after"] in (None, "rain", "fog", "snow", "heat", "storm")
                assert card["when"]["run"] is None
                location = re.search(r'location "([^"]+)"', block).group(1)
                assert card["zones"] == [slug(location)]
                hours_match = re.search(r'hours ([0-9]+) ([0-9]+)', block)
                assert list(map(int, hours_match.groups())) == (hours or [0, 23])
                for field in ("weather", "after"):
                    match = re.search(field + r' "([^"]+)"', block)
                    assert (match.group(1) if match else None) == card["when"][field]
                assert card["rarity"] in ("common", "uncommon", "rare")
                rarities[card["rarity"]] += 1
                floor_finds[card["id"]] = card
                double = card["lookalike"]
                if double is not None:
                    shape(double, {"id", "name", "harm", "difficulty", "untrained", "trained", "describe"})
                    assert double["id"] == slug(double["name"]) and double["id"] not in defined
                    defined.add(double["id"])
                    assert double["harm"] in HARMS and type(double["difficulty"]) is int and 0 <= double["difficulty"] <= 1000
                    assert double["trained"] and double["untrained"] != double["trained"]
                    assert f'look-alike "{double["name"]}"' in block
                    assert f'difficulty={double["difficulty"]}' in block
                    expected_harm = {"sours-table": "worn-down", "sickens": "food-poisoned", "sleepless": "sleepless", "jitters": "jittery", "hangover": "hungover", "dulls-notice": "dulled-notice", "nothing": "nothing"}[double["harm"]]
                    assert f'harm="{expected_harm}"' in block
                    cooked = re.search(r'cooked-as="([^"]+)"', block).group(1)
                    assert f'item "{cooked}"' in authored and f'makes "{cooked}"' in authored
                    seen_harms.add(double["harm"])
                    doubles += 1
            elif card["card"] == "fare":
                assert card["features"] in floor_finds
                assert card["rule"]["kind"] == floor_finds[card["features"]]["rule"]["kind"]
                assert card["form"] in ("dish", "drink", "remedy")
                assert card["family"] in ("stew", "roast", "bake", "fry", "preserve", "brew")
                assert card["station"] == "kitchen"
                assert card["savour"] in ("fish", "red-meat", "greens", "sweet", "grain", "dairy") if card["form"] == "dish" else card["savour"] is None
                assert 1 <= len(card["with"]) <= 3
                for mix in card["with"]:
                    shape(mix, {"id", "group", "qty"})
                    assert (mix["id"] is None) != (mix["group"] is None)
                    assert mix["id"] in declared if mix["id"] is not None else mix["group"] in GROUPS
                    assert type(mix["qty"]) is int and mix["qty"] > 0
                forms[card["form"]] += 1
            else:
                assert card["creature"] in declared and card["creature"] not in floor_creatures
                floor_creatures.add(card["creature"])
                for field, responses in (("loves", {"leaves-fight", "stops-to-eat"}), ("hates", {"driven-off", "enraged"})):
                    offer = card[field]
                    shape(offer, {"thing", "does", "line"})
                    assert offer["thing"] in floor_finds and offer["does"] in responses
        assert rarities == {"common": 5, "uncommon": 5, "rare": 2}
        assert forms == {"dish": 5, "drink": 3, "remedy": 2}
        assert doubles == 4
    assert seen_rules == set(RULES) and seen_harms == HARMS


if __name__ == "__main__":
    validate(json.loads(DOCUMENT.read_text()))
    print("W1 cards validated: 36 finds, 30 fares, 25 tastes, 12 doubles; all rules and harms.")
