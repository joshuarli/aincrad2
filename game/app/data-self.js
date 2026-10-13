/* data-self.js: the real data the self lane (You, Pack, Shop, Policy, Make, Home) needs beyond data.js. Written by hand-run tooling from the pack's
 * own files and from worldlab plays; nothing here is invented. Provenance:
 *   traits           status of `worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (Gifts, Flaws, Aptitudes, Knacks, Keeping) and the trait sentences of the pack
 *                    (content/rules/world/traits.kdl, content/cards/pack-02/shared-rules-2.json), as 20-you.html prints them
 *   scales           content/rules/world/scales.kdl (health-between-fights, fatigue, stress, skill-proficiency, armor-protection, home-comfort, success-chance)
 *   skills           content/rules/world/skills.kdl;  slots: `set-skill-slot 1 mixing` took, `set-skill-slot 2 searching` answered invalid-params at level 1 (third-slot-level 2 in rules-materials.kdl),
 *                    a skill already slotted answered invalid-params; combat proficiency rose 6 a won hunt (6, 12, 18 over three hunts)
 *   kinds, gear      content/**.kdl item kinds; content/floors/1/items.kdl `equipment` (integrity = durability, power, protection); the cloak bought at 150 col arrived as durability 60, Defense 6
 *   remedies         content/apothecary/remedies.kdl; conditions content/rules/world/apothecary.kdl; `use 2 2` (Herbal Draught) healed 776 to 800 of 800 and took one from the belt and the pantry together
 *   pack places      content/rules/world/household.kdl `places stack=10 stock=20 parts=5 remedy=3`, content/sim apothecary pack_used; observed used 1/2/3/4 over three hunts
 *   shop             the vendors of data.js; `buy 6 57 1` took 150 col; `buy 6 4 3` with 20 col each; sell and repair as printed in status ("buys: Recruit's Practice Blade 25 col", "repairs item 58 for 20 col");
 *                    `npc-service 6 repair 58` cost 20 col; `sell 6 34 1` of the only blade (the one in hand) answered missing-items; a wielded weapon is not for sale
 *   smith (Tolbana)  `travel 1; hunt 1h x3; travel 2; travel 6; look`: "tolbana-smith (9) upgrades item 58 to +1 for 50 col and hide 4: even"; `npc-service 9 upgrade 58 1` succeeded, and the next quote read
 *                    "to +2 for 50 col and bone 4: unlikely". The +2 temper was not tried.
 *   nerve            `look --json` of player 58: self.stress_shaken = 61 (stress is 0..100; a person is shaken from there)
 *   stocks           hide and bone are the pack's bulk stocks (hide, metal, wood, fibre, bone); a hunt's loot of hides, pelts, fangs and chitin goes there (worked as hide or as bone per the codex)
 *   repairTo         content/rules/battle/bridge.kdl `repair ... npc=850`: a shop mends to 850 thousandths of full durability, never below what the piece has; `npc-service 0 repair 58` at 93 of 100 cost 20 col and left it at 93
 *   fare             plain fare = content/larder recipes with difficulty 0, no book, kitchen or campfire (dishes.kdl, provisions.kdl, game.kdl); `make sugar-toast` took 20 minutes and 2 col and put
 *                    4 servings of Butter and Sugar Toast, grade 1, in the pantry; the stations' fees are the town's (status: kitchen 2, campfire 2)
 *   dwellings        the nine `Rooms to let` lines of status (price now = price a week) and content/floors/1/{dwellings,lodgings,cookshops}.kdl; `rent The Church Dormitory` took 30 col and gave a
 *                    home (comfort 1, places 4, paid through day 6); a second `rent` answered invalid-params; `move-out` gave the home up with no refund
 *   taverns          content/floors/1/town.kdl
 */
window.G = window.G || {};
G.self = {
 "nerve": {
  "shakenAt": 61
 },
 "smith": {
  "vendor": "tolbana-smith",
  "quotes": {
   "1": {
    "col": 50,
    "stock": "hide",
    "units": 4,
    "odds": "even",
    "tried": true,
    "worked": true
   },
   "2": {
    "col": 50,
    "stock": "bone",
    "units": 4,
    "odds": "unlikely",
    "tried": false
   }
  },
  "repairTo": 850,
  "repairFee": 20
 },
 "stocks": {
  "Boar Hide": "hide",
  "Wolf Pelt": "hide",
  "Wolf Fang": "bone",
  "Wasp Chitin": "bone"
 },
 "traits": [
  {
   "kind": "Gifts",
   "name": "Steady hands",
   "full": "Steady hands",
   "level": "I",
   "text": "A seam remains straight even after the conversation around the workbench becomes heated."
  },
  {
   "kind": "Gifts",
   "name": "Hardy",
   "full": "Hardy",
   "level": "I",
   "text": "Can work through cold mornings, long roads and missed comforts without paying for each inconvenience immediately."
  },
  {
   "kind": "Gifts",
   "name": "Cool under pressure",
   "full": "Cool under pressure",
   "level": "I",
   "text": "When a plan breaks in blood and shouting, attention narrows onto the next useful act instead of the worst possibility."
  },
  {
   "kind": "Gifts",
   "name": "Persuasive",
   "full": "Persuasive",
   "level": "I",
   "text": "Finds the sentence that makes another person see why cooperation serves them too, without needing to raise the voice."
  },
  {
   "kind": "Gifts",
   "name": "Capacious memory",
   "full": "Capacious memory",
   "level": "I",
   "text": "Can keep more names, promises, routes and provisional explanations active without one quietly pushing another out."
  },
  {
   "kind": "Gifts",
   "name": "Restful sleeper",
   "full": "Restful sleeper",
   "level": "I",
   "text": "Once safe enough to sleep, stays asleep through ordinary inn noise and gets more from an unremarkable bed than most."
  },
  {
   "kind": "Gifts",
   "name": "Field sense",
   "full": "Field sense",
   "level": "I",
   "text": "Reads a place as a set of recent events: where traffic bends, where animals avoid, where a search should begin rather than end."
  },
  {
   "kind": "Flaw",
   "name": "Heavy-footed",
   "full": "Heavy-footed",
   "level": "I",
   "text": "Climbs, turns and rough footing all consume a little more motion than they should, and a long day records every bit of it."
  },
  {
   "kind": "Aptitudes",
   "name": "Sword",
   "full": "Sword Aptitude",
   "level": "II",
   "text": "The ordinary one-handed sword fits the body quickly: edge, point, guard and footwork begin cooperating after comparatively little practice."
  },
  {
   "kind": "Aptitudes",
   "name": "Mixing",
   "full": "Mixing Aptitude",
   "level": "I",
   "text": "Keeps ratios, cleanliness and aging conditions straight across batches, which makes brewing and draught work unusually teachable."
  },
  {
   "kind": "Aptitudes",
   "name": "Searching",
   "full": "Searching Aptitude",
   "level": "I",
   "text": "Builds a systematic picture of what has and has not been checked, learning search habits that waste less time with experience."
  },
  {
   "kind": "Knack",
   "name": "Charge",
   "full": "Charge",
   "level": "II",
   "text": "Commits the whole body cleanly when closing distance, arriving with balance instead of merely arriving fast."
  },
  {
   "kind": "Keeping",
   "name": "Travels light",
   "full": "Travels light",
   "level": "I",
   "text": "Owns little that is not used often, can leave a room quickly and does not need much furniture before a place feels sufficient."
  }
 ],
 "scales": {
  "health": {
   "below": "critical",
   "rungs": [
    [
     100,
     "failing"
    ],
    [
     300,
     "battered"
    ],
    [
     500,
     "recovering"
    ],
    [
     700,
     "sound"
    ],
    [
     900,
     "hale"
    ]
   ]
  },
  "fatigue": {
   "below": "fresh",
   "rungs": [
    [
     150,
     "used"
    ],
    [
     350,
     "tired"
    ],
    [
     550,
     "weary"
    ],
    [
     750,
     "spent"
    ],
    [
     900,
     "exhausted"
    ]
   ]
  },
  "stress": {
   "below": "calm",
   "rungs": [
    [
     20,
     "uneasy"
    ],
    [
     40,
     "strained"
    ],
    [
     60,
     "shaken"
    ],
    [
     80,
     "worn down"
    ],
    [
     95,
     "at the edge"
    ]
   ]
  },
  "proficiency": {
   "below": "Untrained",
   "rungs": [
    [
     1,
     "Novice"
    ],
    [
     200,
     "Journeyman"
    ],
    [
     400,
     "Adept"
    ],
    [
     650,
     "Expert"
    ],
    [
     850,
     "Master"
    ]
   ]
  },
  "armor": {
   "below": "none",
   "rungs": [
    [
     100,
     "light"
    ],
    [
     300,
     "modest"
    ],
    [
     500,
     "sound"
    ],
    [
     700,
     "heavy"
    ],
    [
     900,
     "formidable"
    ]
   ]
  },
  "comfort": {
   "below": "wretched",
   "rungs": [
    [
     100,
     "bare"
    ],
    [
     300,
     "plain"
    ],
    [
     500,
     "comfortable"
    ],
    [
     700,
     "good"
    ],
    [
     900,
     "fine"
    ]
   ]
  },
  "success": {
   "below": "hopeless",
   "rungs": [
    [
     50,
     "long shot"
    ],
    [
     250,
     "unlikely"
    ],
    [
     500,
     "even"
    ],
    [
     750,
     "likely"
    ],
    [
     950,
     "near certain"
    ]
   ]
  }
 },
 "skills": [
  "combat",
  "smithing",
  "searching",
  "tailoring",
  "carpentry",
  "cooking",
  "mixing",
  "fishing",
  "first-aid",
  "foraging",
  "stalking",
  "gardening"
 ],
 "kinds": {
  "Warm Milk": "drink",
  "Pressed Fruit Juice": "drink",
  "Green Tea": "drink",
  "Strong Black Tea": "drink",
  "Coffee": "drink",
  "Milk Coffee": "drink",
  "Small Beer": "drink",
  "Barley Ale": "drink",
  "Rough Cider": "drink",
  "Table Wine": "drink",
  "Barley Porridge": "food",
  "Boiled Eggs": "food",
  "Butter and Sugar Toast": "food",
  "Barley Gruel": "food",
  "Griddle Bread": "food",
  "Hardtack": "food",
  "Barley Rusks": "food",
  "Pressed Rice Cake": "food",
  "Bean Cake": "food",
  "Flour": "ingredient",
  "Salt": "ingredient",
  "Butter": "ingredient",
  "Eggs": "ingredient",
  "Milk": "ingredient",
  "Rice": "ingredient",
  "Sugar": "ingredient",
  "Cooking Oil": "ingredient",
  "Vinegar": "ingredient",
  "Dried Red Beans": "ingredient",
  "Coffee Beans": "ingredient",
  "Tea Leaf": "ingredient",
  "Hops": "ingredient",
  "Barley": "ingredient",
  "Leaven": "ingredient",
  "Black Pepper": "ingredient",
  "Smoked Game": "food",
  "Spit-Roasted Game": "food",
  "Game Stew": "food",
  "Cabbage Seed": "seed",
  "Turnip Seed": "seed",
  "Seed Beans": "seed",
  "Seed Barley": "seed",
  "Hop Cuttings": "seed",
  "Strawberry Runners": "seed",
  "Currant Cuttings": "seed",
  "Sage Seed": "seed",
  "Comfrey Root": "seed",
  "Hoops and Hinges": "book",
  "Straight Seams": "book",
  "The Joiner's Rule": "book",
  "The Common Pot": "book",
  "Small Beer and Better": "book",
  "On Keeping House": "book",
  "Smoke Pot": "consumable",
  "Weighted Net": "consumable",
  "Fire Flask": "consumable",
  "Venom Phial": "consumable",
  "The Stillroom Book": "book",
  "The Field Kit": "book",
  "Herbal Draught": "consumable",
  "Steeped Draught": "consumable",
  "Linen Bandage": "consumable",
  "Field Medkit": "consumable",
  "Antidote": "consumable",
  "Quickening Tonic": "consumable",
  "Nerve Draught": "consumable",
  "Healing Salve": "consumable",
  "Bone-Knit Poultice": "consumable",
  "Sleeping Draught": "consumable",
  "Radish Seed": "seed",
  "The Apprentice's Hammer": "book",
  "Needle and Awl": "book",
  "A Forester's Table": "book",
  "The Angler's Almanac": "book",
  "Boar Loin": "ingredient",
  "Mutton": "ingredient",
  "Red Worms": "ingredient",
  "Horunka Cider": "drink",
  "Tolbana Black Ale": "drink",
  "Honey Milk": "drink",
  "Wire Snare": "tool",
  "Hunting Bow": "tool",
  "Boar Hide": "material",
  "Wolf Fang": "material",
  "Sawn Timber": "material",
  "Bolt of Cloth": "material",
  "Recruit's Practice Blade": "weapon",
  "Tolbana Iron Sword": "weapon",
  "Recruit's Practice Sabre": "weapon",
  "Tolbana Iron Sabre": "weapon",
  "Recruit's Practice Rapier": "weapon",
  "Tolbana Iron Rapier": "weapon",
  "Recruit's Practice Spear": "weapon",
  "Tolbana Iron Spear": "weapon",
  "Recruit's Practice Mace": "weapon",
  "Tolbana Iron Mace": "weapon",
  "Recruit's Practice Knife": "weapon",
  "Tolbana Iron Knife": "weapon",
  "Recruit's Practice Hatchet": "weapon",
  "Tolbana Iron Hatchet": "weapon",
  "Recruit's Practice Greatsword": "weapon",
  "Tolbana Iron Greatsword": "weapon",
  "Recruit's Practice Greataxe": "weapon",
  "Tolbana Iron Greataxe": "weapon",
  "Recruit's Practice Staff": "weapon",
  "Tolbana Ironshod Staff": "weapon",
  "Recruit's Practice Halberd": "weapon",
  "Tolbana Iron Halberd": "weapon",
  "Novice's Traveling Cloak": "armor",
  "Kobold Hide Vest": "armor",
  "Blank Page": "page",
  "Field Torch": "tool",
  "Wolf Pelt": "material",
  "Wasp Chitin": "material",
  "Lamp Oil": "unclassified",
  "Field Lantern": "unclassified"
 },
 "gear": {
  "Recruit's Practice Blade": {
   "slot": "main-hand",
   "integrity": 100,
   "family": "sword",
   "power": 11,
   "channel": "slash",
   "hands": 1
  },
  "Tolbana Iron Sword": {
   "slot": "main-hand",
   "integrity": 120,
   "family": "sword",
   "power": 15,
   "channel": "slash",
   "hands": 1
  },
  "Recruit's Practice Sabre": {
   "slot": "main-hand",
   "integrity": 100,
   "family": "curved-sword",
   "power": 10,
   "channel": "slash",
   "hands": 1
  },
  "Tolbana Iron Sabre": {
   "slot": "main-hand",
   "integrity": 120,
   "family": "curved-sword",
   "power": 14,
   "channel": "slash",
   "hands": 1
  },
  "Recruit's Practice Rapier": {
   "slot": "main-hand",
   "integrity": 100,
   "family": "rapier",
   "power": 9,
   "channel": "pierce",
   "hands": 1
  },
  "Tolbana Iron Rapier": {
   "slot": "main-hand",
   "integrity": 120,
   "family": "rapier",
   "power": 13,
   "channel": "pierce",
   "hands": 1
  },
  "Recruit's Practice Spear": {
   "slot": "main-hand",
   "integrity": 75,
   "family": "spear",
   "power": 12,
   "channel": "pierce",
   "hands": 2
  },
  "Tolbana Iron Spear": {
   "slot": "main-hand",
   "integrity": 90,
   "family": "spear",
   "power": 16,
   "channel": "pierce",
   "hands": 2
  },
  "Recruit's Practice Mace": {
   "slot": "main-hand",
   "integrity": 100,
   "family": "mace",
   "power": 11,
   "channel": "blunt",
   "hands": 1
  },
  "Tolbana Iron Mace": {
   "slot": "main-hand",
   "integrity": 120,
   "family": "mace",
   "power": 15,
   "channel": "blunt",
   "hands": 1
  },
  "Recruit's Practice Knife": {
   "slot": "main-hand",
   "integrity": 50,
   "family": "knife",
   "power": 6,
   "channel": "pierce",
   "hands": 1
  },
  "Tolbana Iron Knife": {
   "slot": "main-hand",
   "integrity": 60,
   "family": "knife",
   "power": 9,
   "channel": "pierce",
   "hands": 1
  },
  "Recruit's Practice Hatchet": {
   "slot": "main-hand",
   "integrity": 100,
   "family": "hand-axe",
   "power": 11,
   "channel": "slash",
   "hands": 1
  },
  "Tolbana Iron Hatchet": {
   "slot": "main-hand",
   "integrity": 120,
   "family": "hand-axe",
   "power": 15,
   "channel": "slash",
   "hands": 1
  },
  "Recruit's Practice Greatsword": {
   "slot": "main-hand",
   "integrity": 117,
   "family": "greatsword",
   "power": 13,
   "channel": "slash",
   "hands": 2
  },
  "Tolbana Iron Greatsword": {
   "slot": "main-hand",
   "integrity": 140,
   "family": "greatsword",
   "power": 17,
   "channel": "slash",
   "hands": 2
  },
  "Recruit's Practice Greataxe": {
   "slot": "main-hand",
   "integrity": 117,
   "family": "greataxe",
   "power": 13,
   "channel": "slash",
   "hands": 2
  },
  "Tolbana Iron Greataxe": {
   "slot": "main-hand",
   "integrity": 140,
   "family": "greataxe",
   "power": 17,
   "channel": "slash",
   "hands": 2
  },
  "Recruit's Practice Staff": {
   "slot": "main-hand",
   "integrity": 117,
   "family": "staff",
   "power": 11,
   "channel": "blunt",
   "hands": 2
  },
  "Tolbana Ironshod Staff": {
   "slot": "main-hand",
   "integrity": 140,
   "family": "staff",
   "power": 15,
   "channel": "blunt",
   "hands": 2
  },
  "Recruit's Practice Halberd": {
   "slot": "main-hand",
   "integrity": 117,
   "family": "halberd",
   "power": 12,
   "channel": "slash",
   "hands": 2
  },
  "Tolbana Iron Halberd": {
   "slot": "main-hand",
   "integrity": 140,
   "family": "halberd",
   "power": 16,
   "channel": "slash",
   "hands": 2
  },
  "Novice's Traveling Cloak": {
   "slot": "torso",
   "integrity": 60,
   "covers": {
    "torso": 800,
    "arm": 500,
    "leg": 300
   },
   "protection": {
    "slash": 2,
    "pierce": 1,
    "blunt": 2
   }
  },
  "Kobold Hide Vest": {
   "slot": "torso",
   "integrity": 90,
   "covers": {
    "torso": 900,
    "arm": 500
   },
   "protection": {
    "slash": 4,
    "pierce": 3,
    "blunt": 4
   }
  }
 },
 "remedies": {
  "Steeped Draught": {
   "kind": "slow-draught",
   "heals": 220
  },
  "Linen Bandage": {
   "kind": "bandage",
   "condition": "dressed"
  },
  "Field Medkit": {
   "kind": "medkit",
   "potency": 1300
  },
  "Antidote": {
   "kind": "antidote"
  },
  "Quickening Tonic": {
   "kind": "tonic"
  },
  "Nerve Draught": {
   "kind": "nerve-draught",
   "eases": 15,
   "condition": "steadied"
  },
  "Healing Salve": {
   "kind": "salve",
   "condition": "salved"
  },
  "Bone-Knit Poultice": {
   "kind": "poultice"
  },
  "Sleeping Draught": {
   "kind": "sleeping-draught",
   "condition": "dosed"
  },
  "Amber Cordial": {
   "kind": "quick-draught",
   "heals": 150,
   "potency": 1500
  },
  "Ovule Cordial": {
   "kind": "slow-draught",
   "heals": 220,
   "potency": 1500
  },
  "Herbal Draught": {
   "kind": "quick-draught",
   "heals": 150
  },
  "Strong Draught": {
   "kind": "quick-draught",
   "heals": 300
  }
 },
 "conditions": {
  "draught-sick": {
   "title": "Draught-sick",
   "text": "A quick draught is still at work in the belly. Another on top of it gives back three tenths of what it should, in a fight or out of one, until this has passed.",
   "lasts": 90,
   "then": null
  },
  "dressed": {
   "title": "Dressed",
   "text": "A clean bandage over what was hurt. Wounds mend a little sooner under it, the more so the better the linen.",
   "lasts": 720,
   "then": null,
   "mending": 50
  },
  "salved": {
   "title": "Salved",
   "text": "Salve worked into every wound that will take it. Wounds mend well ahead of their time and strength comes back a little faster with rest, by more for a better-made salve.",
   "lasts": 1440,
   "then": null,
   "mending": 150
  },
  "steadied": {
   "title": "Steadied",
   "text": "A nerve draught is holding. It takes more than usual to shake them and what is already on the nerves eases faster, by more for a better-made draught.",
   "lasts": 480,
   "then": null
  },
  "dosed": {
   "title": "Dosed",
   "text": "A sleeping draught taken before bed. Rest gives more back and the day's strain goes sooner; until it has been slept off the eyes are heavy.",
   "lasts": 480,
   "then": null
  }
 },
 "rarity": {
  "Warm Milk": "common",
  "Pressed Fruit Juice": "common",
  "Green Tea": "common",
  "Strong Black Tea": "common",
  "Coffee": "common",
  "Milk Coffee": "common",
  "Small Beer": "common",
  "Barley Ale": "common",
  "Rough Cider": "common",
  "Table Wine": "common",
  "Barley Porridge": "common",
  "Boiled Eggs": "common",
  "Butter and Sugar Toast": "common",
  "Barley Gruel": "common",
  "Griddle Bread": "common",
  "Hardtack": "common",
  "Barley Rusks": "common",
  "Pressed Rice Cake": "common",
  "Bean Cake": "common",
  "Flour": "common",
  "Salt": "common",
  "Butter": "common",
  "Eggs": "common",
  "Milk": "common",
  "Rice": "common",
  "Sugar": "common",
  "Cooking Oil": "common",
  "Vinegar": "common",
  "Dried Red Beans": "common",
  "Coffee Beans": "uncommon",
  "Tea Leaf": "common",
  "Hops": "common",
  "Barley": "common",
  "Leaven": "common",
  "Black Pepper": "uncommon",
  "Smoked Game": "common",
  "Spit-Roasted Game": "common",
  "Game Stew": "common",
  "Cabbage Seed": "common",
  "Turnip Seed": "common",
  "Seed Beans": "common",
  "Seed Barley": "common",
  "Hop Cuttings": "common",
  "Strawberry Runners": "common",
  "Currant Cuttings": "common",
  "Sage Seed": "common",
  "Comfrey Root": "common",
  "Hoops and Hinges": "uncommon",
  "Straight Seams": "uncommon",
  "The Joiner's Rule": "uncommon",
  "The Common Pot": "uncommon",
  "Small Beer and Better": "uncommon",
  "On Keeping House": "common",
  "Smoke Pot": "uncommon",
  "Weighted Net": "uncommon",
  "Fire Flask": "uncommon",
  "Venom Phial": "uncommon",
  "The Stillroom Book": "uncommon",
  "The Field Kit": "uncommon",
  "Herbal Draught": "common",
  "Steeped Draught": "common",
  "Linen Bandage": "common",
  "Field Medkit": "common",
  "Antidote": "common",
  "Quickening Tonic": "uncommon",
  "Nerve Draught": "uncommon",
  "Healing Salve": "common",
  "Bone-Knit Poultice": "uncommon",
  "Sleeping Draught": "common",
  "Radish Seed": "common",
  "The Apprentice's Hammer": "common",
  "Needle and Awl": "uncommon",
  "A Forester's Table": "uncommon",
  "The Angler's Almanac": "common",
  "Boar Loin": "common",
  "Mutton": "common",
  "Red Worms": "common",
  "Horunka Cider": "common",
  "Tolbana Black Ale": "uncommon",
  "Honey Milk": "common",
  "Wire Snare": "common",
  "Hunting Bow": "uncommon",
  "Boar Hide": "common",
  "Wolf Fang": "common",
  "Sawn Timber": "common",
  "Bolt of Cloth": "common",
  "Recruit's Practice Blade": "poor",
  "Tolbana Iron Sword": "common",
  "Recruit's Practice Sabre": "poor",
  "Tolbana Iron Sabre": "common",
  "Recruit's Practice Rapier": "poor",
  "Tolbana Iron Rapier": "common",
  "Recruit's Practice Spear": "poor",
  "Tolbana Iron Spear": "common",
  "Recruit's Practice Mace": "poor",
  "Tolbana Iron Mace": "common",
  "Recruit's Practice Knife": "poor",
  "Tolbana Iron Knife": "common",
  "Recruit's Practice Hatchet": "poor",
  "Tolbana Iron Hatchet": "common",
  "Recruit's Practice Greatsword": "poor",
  "Tolbana Iron Greatsword": "common",
  "Recruit's Practice Greataxe": "poor",
  "Tolbana Iron Greataxe": "common",
  "Recruit's Practice Staff": "poor",
  "Tolbana Ironshod Staff": "common",
  "Recruit's Practice Halberd": "poor",
  "Tolbana Iron Halberd": "common",
  "Novice's Traveling Cloak": "common",
  "Kobold Hide Vest": "uncommon",
  "Blank Page": "common",
  "Field Torch": "common",
  "Wolf Pelt": "common",
  "Wasp Chitin": "common"
 },
 "dishes": {
  "Butter and Sugar Toast": {
   "name": "Butter and Sugar Toast",
   "icon": "butter-and-sugar-toast",
   "lede": "Yesterday's bread toasted on a fork, buttered to the edge and sugared while it is hot. Children ask for it by name.",
   "kind": "food"
  },
  "Pressed Rice Cake": {
   "name": "Pressed Rice Cake",
   "icon": "pressed-rice-cake",
   "lede": "Cooked rice pressed hard into a block with salt, then dried in the smoke over the stove. It is dense, a little sour, and it goes into a coat pocket.",
   "kind": "food"
  },
  "Barley Porridge": {
   "name": "Barley Porridge",
   "icon": "barley-porridge",
   "lede": "Barley boiled soft in milk and water with a pinch of salt. It is grey, hot, and costs less than anything else on the board.",
   "kind": "food"
  },
  "Boiled Eggs": {
   "name": "Boiled Eggs",
   "icon": "boiled-eggs",
   "lede": "Four eggs boiled hard in the shell and carried in a pocket. They are eaten standing up on the road, dipped in a twist of salt.",
   "kind": "food"
  },
  "Barley Gruel": {
   "name": "Barley Gruel",
   "icon": "barley-gruel",
   "lede": "Barley simmered to a grey paste in plain water. It is hot and it is filling, and it is what the very poor are given and what the rest eat when everything else is gone.",
   "kind": "food"
  },
  "Griddle Bread": {
   "name": "Griddle Bread",
   "icon": "griddle-bread",
   "lede": "Flour and salt and water, patted flat and cooked on a hot stone until it blisters. It is eaten the moment it is cool enough to hold, and it is no good the next morning.",
   "kind": "food"
  },
  "Hardtack": {
   "name": "Hardtack",
   "icon": "hardtack",
   "lede": "Flour, salt and water baked until it will break a tooth, and then baked again. It keeps for a year in a pack, which is the only good thing anyone says of it.",
   "kind": "food"
  },
  "Barley Rusks": {
   "name": "Barley Rusks",
   "icon": "barley-rusks",
   "lede": "Barley bread sliced thin and dried slowly in the oven until it rattles. Dunked in anything wet, it turns back into something close to bread.",
   "kind": "food"
  },
  "Bean Cake": {
   "name": "Bean Cake",
   "icon": "bean-cake",
   "lede": "Red beans boiled to paste with sugar, pressed flat and dried. It is sweet to the point of ache, and a piece the size of a thumb is enough for a morning.",
   "kind": "food"
  },
  "Game Stew": {
   "name": "Game Stew",
   "icon": "game-stew",
   "lede": "Game stewed with barley until the meat falls apart, in the public kitchen pot. It is what a stalker eats the night they come back to town.",
   "kind": "food"
  },
  "Spit-Roasted Game": {
   "name": "Spit-Roasted Game",
   "icon": "spit-roasted-game",
   "lede": "Whatever the day brought in, turned on a green stick over the fire it was taken beside. It is charred outside and pink at the bone, and it is eaten off the stick.",
   "kind": "food"
  },
  "Smoked Game": {
   "name": "Smoked Game",
   "icon": "smoked-game",
   "lede": "Strips of game hung over a field fire until they are dark and dry, tied in a bundle with grass. It is tough and smoky and keeps for weeks in a pack; stalkers live on it.",
   "kind": "food"
  }
 },
 "fare": [
  {
   "slug": "sugar-toast",
   "station": "kitchen",
   "makes": "Butter and Sugar Toast",
   "minutes": 20,
   "servings": 4,
   "ingredients": [
    [
     "Flour",
     1
    ],
    [
     "Butter",
     1
    ],
    [
     "Sugar",
     1
    ]
   ]
  },
  {
   "slug": "pressed-rice-cake",
   "station": "kitchen",
   "makes": "Pressed Rice Cake",
   "minutes": 45,
   "servings": 3,
   "ingredients": [
    [
     "Rice",
     2
    ],
    [
     "Salt",
     1
    ]
   ]
  },
  {
   "slug": "porridge",
   "station": "campfire",
   "makes": "Barley Porridge",
   "minutes": 30,
   "servings": 4,
   "ingredients": [
    [
     "Barley",
     2
    ],
    [
     "Milk",
     1
    ]
   ]
  },
  {
   "slug": "boiled-eggs",
   "station": "campfire",
   "makes": "Boiled Eggs",
   "minutes": 20,
   "servings": 4,
   "ingredients": [
    [
     "Eggs",
     2
    ]
   ]
  },
  {
   "slug": "barley-gruel",
   "station": "campfire",
   "makes": "Barley Gruel",
   "minutes": 15,
   "servings": 4,
   "ingredients": [
    [
     "Barley",
     1
    ]
   ]
  },
  {
   "slug": "griddle-bread",
   "station": "campfire",
   "makes": "Griddle Bread",
   "minutes": 30,
   "servings": 4,
   "ingredients": [
    [
     "Flour",
     2
    ],
    [
     "Salt",
     1
    ]
   ]
  },
  {
   "slug": "hardtack",
   "station": "campfire",
   "makes": "Hardtack",
   "minutes": 60,
   "servings": 4,
   "ingredients": [
    [
     "Flour",
     2
    ],
    [
     "Salt",
     1
    ]
   ]
  },
  {
   "slug": "barley-rusks",
   "station": "campfire",
   "makes": "Barley Rusks",
   "minutes": 45,
   "servings": 4,
   "ingredients": [
    [
     "Barley",
     2
    ],
    [
     "Salt",
     1
    ]
   ]
  },
  {
   "slug": "bean-cake",
   "station": "kitchen",
   "makes": "Bean Cake",
   "minutes": 45,
   "servings": 3,
   "ingredients": [
    [
     "Dried Red Beans",
     2
    ],
    [
     "Sugar",
     1
    ]
   ]
  },
  {
   "slug": "game-stew",
   "station": "kitchen",
   "makes": "Game Stew",
   "minutes": 60,
   "servings": 5,
   "ingredients": [
    [
     "game",
     2
    ],
    [
     "Barley",
     1
    ],
    [
     "Salt",
     1
    ]
   ]
  },
  {
   "slug": "spit-roasted-game",
   "station": "campfire",
   "makes": "Spit-Roasted Game",
   "minutes": 30,
   "servings": 2,
   "ingredients": [
    [
     "game",
     1
    ]
   ]
  },
  {
   "slug": "smoked-game",
   "station": "campfire",
   "makes": "Smoked Game",
   "minutes": 90,
   "servings": 3,
   "ingredients": [
    [
     "game",
     2
    ]
   ]
  }
 ],
 "dwellings": [
  {
   "id": 0,
   "name": "The Steps Cookshop",
   "tenure": "lease",
   "comfort": "bare",
   "free": 1,
   "col": 280,
   "beds": 1,
   "features": [
    "kitchen",
    "shopfront"
   ],
   "slots": 3,
   "text": "A kitchen behind a front room with two tables and a hatch onto the stair below the gate plaza, and a bed in the loft over the stove.",
   "drawback": "Small and hot, and the stair outside is never quiet; it pays only if somebody cooks in it."
  },
  {
   "id": 6,
   "name": "The Gatehouse Garret",
   "tenure": "let-room",
   "comfort": "bare",
   "free": 1,
   "col": 50,
   "beds": 1,
   "features": [],
   "slots": 2,
   "text": "A room under the roof of the Town of Beginnings' north gatehouse, reached by the watch stair. A bed, a bolt on the inside of the door, and a slit window that looks along the wall.",
   "drawback": "No hearth and no place to put one. In winter the water in the jug has ice on it by morning."
  },
  {
   "id": 7,
   "name": "The Church Dormitory",
   "tenure": "let-room",
   "comfort": "bare",
   "free": 24,
   "col": 30,
   "beds": 24,
   "features": [],
   "slots": 2,
   "text": "The long upper room of the church in the Town of Beginnings: two dozen cots in rows, one shared table, and a stove that someone always keeps lit. It is let for almost nothing to those who have nothing, and nobody in it eats alone.",
   "drawback": "Rows of cots and no door between them. Nothing left on a cot is private, and the youngest are awake at dawn."
  },
  {
   "id": 12,
   "name": "The Lamplighters' Hall",
   "tenure": "let-room",
   "comfort": "bare",
   "free": 28,
   "col": 56,
   "beds": 28,
   "features": [],
   "slots": 2,
   "text": "A long upper hall off the fountain square where the town's lamplighters once slept between rounds: twenty-eight curtained cots, a stove at each end and a peg for every tenant's coat. As good a night as the inn's bunks, for less by the week.",
   "drawback": "A curtain is not a wall. Whoever comes in late is heard by everyone, and the stove at the far end is never lit before the near one."
  },
  {
   "id": 15,
   "name": "The Lamp Room",
   "tenure": "let-room",
   "comfort": "plain",
   "free": 2,
   "col": 280,
   "beds": 2,
   "features": [
    "larder",
    "view"
   ],
   "slots": 4,
   "text": "A spare room over a lamplighter's store on the square, with a window over the muster yard and oil kept trimmed day and night.",
   "drawback": "The lamplighter comes up through the room to reach the roof ladder at dusk and again at dawn."
  },
  {
   "id": 16,
   "name": "The Scribe's Spare Room",
   "tenure": "let-room",
   "comfort": "plain",
   "free": 3,
   "col": 350,
   "beds": 3,
   "features": [
    "kitchen",
    "bench"
   ],
   "slots": 4,
   "text": "A scribe's spare room behind the record office, with leave to use his kitchen and his copying bench after hours.",
   "drawback": "He takes pupils at the table from midday to supper, and the room is never quiet before the evening bell."
  },
  {
   "id": 17,
   "name": "The Carter's Loft",
   "tenure": "let-room",
   "comfort": "bare",
   "free": 3,
   "col": 210,
   "beds": 3,
   "features": [
    "stable",
    "garden"
   ],
   "slots": 3,
   "text": "A hayloft over a carter's stalls at the gate, with a patch of garden behind the yard and leave to keep one beast.",
   "drawback": "The gate teams harness below from first light, and the loft floor shakes with every cart that rolls."
  },
  {
   "id": 18,
   "name": "The Well Court House",
   "tenure": "lease",
   "comfort": "plain",
   "free": 5,
   "col": 1600,
   "beds": 5,
   "features": [
    "kitchen",
    "cellar",
    "garden"
   ],
   "slots": 6,
   "text": "A whole stone house round a shared well court, with a dry cellar and room for five to drill in the yard.",
   "drawback": "Four other houses draw from the same well, and the queue at the rope is longest at washing hour."
  },
  {
   "id": 19,
   "name": "The Commons Gallery House",
   "tenure": "lease",
   "comfort": "plain",
   "free": 5,
   "col": 1900,
   "beds": 5,
   "features": [
    "loom",
    "shopfront",
    "view"
   ],
   "slots": 6,
   "text": "A long gallery house on the commons with a shopfront counter and a loom left by the weaver who died in the square.",
   "drawback": "The gallery faces the drill field, and every beginner's shouting carries straight through the shutters."
  }
 ],
 "taverns": {
  "Town of Beginnings": "The Silver Shoal",
  "Horunka": "The Woodcutter's Table",
  "Tolbana": "The Bell"
 }
};
// The conditions the use of a remedy brings are the pack's, so the rail and the You screen read them with the five of data.js.
Object.assign(G.data.conditions, G.self.conditions);
// The dishes a person can make are things in the pantry like any other: they take the same names, pictures and tooltips.
Object.values(G.self.dishes).forEach((d) => { if (!G.data.items[d.name]) G.data.items[d.name] = d; });
