# Authoring battle content

How to add a weapon type, a creature, a piece of gear, a status, a doctrine, a phrase and a
story shape. Every example below is compiled by a test
(`the_authoring_guide_examples_compile` in `crates/cards/src/import.rs`): it writes each
`kdl path=` block to that path in a copy of the content tree and builds all the packs. If
an example stops compiling, fix the guide with the grammar.

The model is in [../BATTLE.md](../BATTLE.md); the grammar (units, quantities, predicates,
selectors, narration conditions, scenarios) is in [GRAMMAR.md](GRAMMAR.md); the tree's
layout is in `docs/content-cardinal.md` §1. This guide is the shortest path from "I want a thing" to
"it is in a fight and the fight is told well".

## Where a thing goes

| You are adding | It goes in | As |
|---|---|---|
| A kind of weapon people hold | `content/arsenal/<type>.kdl` | `world { }`, `battle { }` and `text { }` blocks |
| A named weapon or armor of a floor | `content/floors/<n>/items.kdl`, or a file beside it | `world { }`, `battle { }`, `text { }` |
| A creature | `content/floors/<n>/bestiary/<creature>.kdl` | `world { }`, `battle { }`, `text { }` |
| A floor's boss | `content/floors/<n>/boss.kdl` | all three, plus its bridge entry |
| A status, body plan, doctrine or action that belongs to no one thing | `content/rules/battle/` | a file starting `pack "battle"` |
| Phrases and story shapes that belong to no one thing | `content/rules/text/` | a file starting `pack "text"` |

A thing's world side, fighting side and words go in one file; never put a creature's name
in one directory and its body in another.

## The loop

```
a2-cardinal build-battle content -o target/content/battle.pack     # compiles and lints
a2-cardinal build-battle-text content --battle-pack target/content/battle.pack -o target/content/battle-text.pack
a2-cardinal build content -o target/content/world.pack
a2-cardinal check-bridge content content        # every world thing has its battle counterpart
battlelab sweep <scenario>                      # what happens over a few hundred seeds
battlelab narrate <scenario> --seed 3           # how one of those fights reads
battlelab coverage <scenario>                   # which events nothing spoke for
battlelab check                                 # the health suites
```

`make battle-content` and `make battle-check` run the first group and the last. Commit the
regenerated lock files with the content. Judge a change to anything a world uses with
`worldlab batch`, not with one fight. After any mechanical edit run `battlelab audit
--check`, which validates the checked-in semantic review ("Semantic review" in
[GRAMMAR.md](GRAMMAR.md)).

## A weapon type

A weapon type is a `family` (which techniques holding one grants), those techniques, the
cues a watcher sees as they wind up, and one plain weapon of the kind so the type can be
held before any named piece exists. Its words sit beside it.

The plain attack is listed first in the family: it is what a doctrine's `tag:basic` means
for this weapon. A technique that asks for skill carries `proficiency`. Anything heavier
than a plain blow should be seen coming: give it `telegraph` lines with rising
`specificity` (1 could be several things, 3 is unmistakable). Two techniques that share
early cues and differ late can be mistaken for one another; that is where knowing a
technique pays. The world pack names the type too, under the family's name: every world
weapon says which type it is, and an aptitude is for one.

```kdl path=arsenal/fetter-maul.kdl
// The fetter maul: slow to start, hard to stop with a guard, and it wraps round a shield.

world {
    weapon-type "fetter-maul" {
        title "Fetter Maul"
    }
}

battle {
    cue "chain-gathering"
    cue "head-circling"

    family "fetter-maul" {
        ability "fetter-swing"
        ability "fetter-wrap"
    }

    ability "fetter-swing" tags="melee basic blunt" {
        intent "damage" "single"
        phases startup=12 resolve=2 recovery=20
        cost stamina=7
        overdraw
        selector "enemy"
        effect "damage" scale=1000
    }

    // The chain goes over the top of a guard: what it costs in time it gets back in poise.
    ability "fetter-wrap" tags="melee skill blunt" {
        intent "damage" "single"
        phases startup=18 resolve=2 recovery=28
        cost stamina=15
        selector "enemy"
        effect "damage" scale=1500 accuracy=-5 {
            on-hit {
                effect "drain" gauge="poise" amount=150
            }
        }
        telegraph at=0 cue="chain-gathering" specificity=1
        telegraph at=10 cue="head-circling" specificity=3
        interrupt by="stagger"
        proficiency 300
    }

    equipment "fetter-maul" slot="main-hand" integrity=120 encumbrance=8 {
        weapon family="fetter-maul" power=15 channel="blunt" penetration=150 reach=0 hands=1 block=3
    }
}

text {
    term "family" "fetter-maul" "fetter maul"
    term "equipment" "fetter-maul" "fetter maul"
    term "ability" "fetter-swing" "swing of the maul"
    term "ability" "fetter-wrap" "wrapping blow" known="Chain Wrap"
    term "cue" "chain-gathering" "the chain gathered short"
    term "cue" "head-circling" "the maul's head going round on its chain"
    verbs "fetter-maul" family="fetter-maul" channel="blunt" {
        tier 0 "clipped" "glanced off"
        tier 1 "struck" "clouted" "caught"
        tier 2 "smashed into" "hammered" "wrapped round and struck"
        tier 3 "crushed" "caved in"
        finisher "struck down" "felled"
    }
}
```

`term "ability"` gives the technique's look in words; `known=` is its name, used only once
a fighter has learned it. Verb tables are found by technique, then weapon family, then
channel, so a family's table covers every technique of it that has none of its own.

## A named weapon

The world owns the item (cost, upgrades); the battle pack says what it is in a fight, by
`mirrors-item`; the narration pack says what it is called. `check-bridge` fails if a world
weapon or armor has no counterpart.

```kdl path=floors/1/wardens-fetter-maul.kdl
// A fetter maul the town watch carries: a named piece of the plain kind.

world {
    item "Warden's Fetter Maul" {
        rarity "uncommon"
        kind "weapon"
        weapon-type "fetter-maul"
        attack 30
        per-plus 4
        max-plus 6
        durability 120
        buy-price 850
        sell-price 210
    }
}

battle {
    equipment "wardens-fetter-maul" slot="main-hand" integrity=120 encumbrance=8 mirrors-item="Warden's Fetter Maul" {
        weapon family="fetter-maul" power=16 channel="blunt" penetration=150 reach=0 hands=1 block=3
    }
}

text {
    term "equipment" "wardens-fetter-maul" "Warden's Fetter Maul"
}
```

To sell it, add a `stock` line to a vendor in the floor's `world.kdl`.

## A creature

A bestiary entry is one file. The world's `monster` says its level, the Col it carries and
what it leaves. The `species` says what it is in a fight: a body plan, a doctrine, six
attributes, and what it fights with. What it fights with is `equipment` marked `natural`,
mounted on a slot its body has; a natural weapon names a `family`, which grants techniques
exactly as a sword does. A status only this creature causes and a doctrine only it fights
by live in its file too.

```kdl path=floors/1/bestiary/hollow-chameleon.kdl
// Hollow chameleon: sits still until something is in reach of its tongue, then does not let go.

world {
    item "Chameleon Skin" {
        rarity "common"
        kind "material"
        buy-price 24
        sell-price 6
    }

    monster "Hollow Chameleon" {
        level 4
        col-min 12
        col-max 24
        drop "Chameleon Skin" chance=600 quantity=1
    }
}

battle {
    cue "throat-swelling"
    cue "mouth-gaping"

    family "chameleon-tongue" {
        ability "snare-lash"
        ability "chameleon-gulp"
    }

    ability "snare-lash" tags="melee basic natural" {
        intent "damage" "single"
        phases startup=8 resolve=2 recovery=18
        cost stamina=5
        overdraw
        selector "enemy"
        effect "damage" scale=1000 {
            on-hit {
                effect "apply-status" "gummed" ticks=40
            }
        }
    }

    // Its one heavy thing: slow, plain to see, and worth getting out of the way of.
    ability "chameleon-gulp" tags="melee heavy natural" {
        intent "damage" "single"
        phases startup=24 resolve=2 recovery=34
        cost stamina=12
        selector "enemy"
        effect "damage" scale=2800 accuracy=-10
        telegraph at=0 cue="throat-swelling" specificity=1
        telegraph at=12 cue="mouth-gaping" specificity=3
        interrupt by="stagger"
        cooldown 400
    }

    // Stuck with it: slower to get clear, easier to hit.
    status "gummed" tags="gum" {
        duration 40
        modifier stat="fleet" kind="permille" amount=-300 category="gum"
        modifier stat="evasion" kind="permille" amount=-100 category="gum"
    }

    equipment "chameleon-tongue" slot="jaws" natural=#true {
        weapon family="chameleon-tongue" power=4 channel="blunt" hands=0
        modifier stat="accuracy" kind="flat" amount=-50
    }

    // Holds its ground and lets them come; the gulp for whoever it has already caught.
    doctrine "perch-wait" {
        rule do="chameleon-gulp" target="highest(threat)" when="in-range(engaged)"
        rule do="tag:basic" target="nearest"
        utility damage=1000 defense=200 idle=50
        boldness 700
    }

    species "hollow-chameleon" body="quadruped" doctrine="perch-wait" bulk=600 tags="beast" mirrors-monster="Hollow Chameleon" {
        attribute "might" 8
        attribute "agility" 8
        attribute "endurance" 5
        attribute "perception" 8
        attribute "experience" 4
        attribute "will" 7
        gauges "blood" "stamina" "shock" "poise"
        natural "chameleon-tongue"
        ability "advance"
    }
}

text {
    term "species" "hollow-chameleon" "hollow chameleon"
    term "family" "chameleon-tongue" "tongue"
    term "equipment" "chameleon-tongue" "tongue"
    term "ability" "snare-lash" "lash of the tongue"
    term "ability" "chameleon-gulp" "gulp"
    term "cue" "throat-swelling" "a throat swelling"
    term "cue" "mouth-gaping" "a mouth gaping wide"
    term "status" "gummed" "stuck fast"
    verbs "chameleon" family="chameleon-tongue" {
        tier 0 "flicked" "brushed"
        tier 1 "lashed" "slapped" "caught"
        tier 2 "wrapped" "yanked" "slammed into"
        tier 3 "engulfed" "crushed"
        finisher "dragged down" "finished"
    }

    // A status is told as what was seen, not as a label.
    phrase "status-applied" when="status=gummed" {
        text "{actor} could not pull free of it."
        text "The tongue stuck where it struck, and {actor} with it."
    }

    // A story shape: what a moment means, said once, from what came before it.
    storylet "caught-then-gulped" kind="observe" {
        anchor on="attack-resolved" where="landed" tagged="heavy"
        role "chameleon" from="event-actor"
        role "caught" from="event-target"
        require "tagged" of="chameleon" tag="beast"
        require "different-side" a="chameleon" b="caught"
        before ticks=60 kind="status-applied" tagged="gum" on="caught"
        weight 650
        present "caught-then-gulped"
    }
    phrase "caught-then-gulped" {
        text "{caught} had been held where the blow would land, and {chameleon} had only to wait for it."
        text "That was what the tongue was for. {caught} was still stuck when the rest of {chameleon} arrived."
    }
}
```

To meet it in the world, add a `group "Hollow Chameleon" count=1 weight=20` line to an
`encounter-table` in the floor's `world.kdl`. To see how it fights first, write a scenario
under `tests/battle/scenarios/` (`combatant "t" species="hollow-chameleon"`) and sweep it. Start
from the numbers of the nearest existing creature of the floor, then tune against a party
of its level until it is a fight people usually win and sometimes do not.

Mounts and hands (a fist needs a free functional hand at its `fist` mount; a handless gel
uses a `pseudopod` slot) are in [GRAMMAR.md](GRAMMAR.md).

## A status, a doctrine, a phrase, a story shape

Each is shown in the creature above; the rules for each:

- **Status.** Something must apply it (an effect, a gauge threshold, a boss phase) and it
  must end (a `duration`, or whatever holds it letting go). A status that stops its bearer
  acting is `control immunity=<ticks>`: without the window it can be chained without end.
  Modifiers of one `category` do not stack; the strongest of each stat and kind wins.
- **Doctrine.** Rules are tried in order; the first whose `when` holds and whose technique
  is legal is taken. Below the rules, `utility` weights choose among what is left. A
  doctrine reads only what its fighter can perceive. `tag:<tag>` picks the first technique
  carrying the tag, weapon in hand before anything else.
- **Phrase.** A `phrase` is keyed by the kind of moment (`status-applied`,
  `attack-resolved`, ...) and narrowed by `when=`; the most specific phrase whose
  conditions hold is used, and several `text` lines give it variety. Holes are the moment's
  people and things (`{actor}`, `{target}`, `{weapon}`, `{part}`, and the roles a story
  shape casts). Wording that claims a consequence (severed, destroyed, blinded, disarmed,
  two-handed) must declare it with `claims=` and be backed by the event that proves it.
  Conditions, holes, fallbacks and claim rules are "Narration grammar" in
  [GRAMMAR.md](GRAMMAR.md). `battlelab measure --detail` names what a telling gets wrong,
  with the phrase behind it.
- **Story shape.** A `storylet` casts roles from its `anchor` event and checks `require`,
  `before`, `after`, `within` and `never` against the fight's log (BATTLE.md §5.2). It
  holds no prose: `present` names a phrase. Give it a `weight` by how much the reader would
  miss it; at `promote-threshold` (`content/rules/text/settings.kdl`) and above it reaches
  a life story. Fixtures that craft a log and check a storylet's cast are in
  `crates/battlelab/src/storylet_tests.rs`.

## Writing moves a doctrine can use

A doctrine fires a move only if one of its rules names it, so a move the doctrine cannot
reach is dead weight. Each point below is what the engine does with the shipped doctrines
(`content/rules/battle/doctrines.kdl`, `crates/battle/src/decide.rs`).
Dual roles compose: primary survival first, secondary duty with triggers, then primary work
(`secondary-doctrine` on species or setup; e.g. skirmisher primary with medic secondary).
Missiles are `ranged` projectiles reaching far with `ammo item=count`; a miss can cost
recoil via `on-miss`. Variants (`variant` blocks: prefix, chance, scales, status, ability,
commander) apply at spawn on floor 2+.

- **A rule picks one move.** `tag:<tag>` takes, among the moves legal now that carry the tag,
  the one the weapon in hand grants, then the lowest ability id. A second move with the same
  tag is never reached by that rule, and a rule whose move has no legal target is skipped, not
  passed to the next move of the tag.
- **A move's kind is its tag.** The import tags a creature's move with its kind: `basic`,
  `skill`, `heavy`, `area`, `counter` (a defensive move), `movement` (mobility) or `utility`,
  and `aimed` for a basic move that can be placed and is not the weapon's plain attack. The
  shipped doctrines name `basic`, `skill`, `heavy`, `area` and (`opportunist`) `aimed`, beside
  the tags of a weapon type's own moves. None names `counter`, `movement` or `utility`.
- **So some kinds do not fire.** A defensive, mobility or utility move of an ordinary creature
  can be thrown only by the `utility` weights, which are read only when no rule fires. Every
  shipped doctrine ends in a rule that fires whenever it is reached (`tag:basic`, or `watch` or
  `wait` after a conditional one), so in practice such a move is never thrown. Give a creature
  one only under a doctrine written for it.
- **Heavy and area need the right doctrine.** `tag:heavy` appears in `mob`, `lurk`, `herd` and
  `carrion`, and `tag:area` in `lurk` alone. Under `bold`, `skilled`, `cautious`, `wolf-pack`,
  `vanguard`, `captain` and the rest no rule names a heavy move, so by the same reasoning it is
  not thrown. `tag:skill` is in `bold` (only below 40% vitality), `opportunist`, `skilled`,
  `honorable`, `duelist`, `lurk`, `herd` and `carrion`; `cautious`, `wolf-pack`, `vanguard`,
  `captain`, `support`, `medic` and `mob` never throw a skill. Choose the doctrine for the moves
  the creature has, or the moves for the doctrine.
- **A weapon family's moves come before a creature's own.** Whatever weapon a creature fights
  with grants every move of its family (`family` in `arsenal/`), natural weapon or not, and a
  `tag:` rule takes the lowest ability id among the legal moves with the tag. The ids of the
  families in `arsenal/` are written before any floor's, so a creature with a natural horn that
  also has its own heavy move throws the horn's `horn-charge` whenever it is ready and its own
  only while that one cools down; the same holds for `skill`, `area` and `basic`. A weapon held
  in the hand goes before every natural one, whatever the ids. The import of a floor above the
  tenth names each such move in its notes (`comes out second under the doctrine`); a boss is not
  affected, because its phase doctrines name its moves by id. To make a signature move the one
  that fires, give the creature a weapon type of its own whose moves it is, or give the move a
  kind that the family has none of and the doctrine names.
- **A boss phase lists its moves by damage, highest first.** The import writes one rule for
  each move of the phase that is not basic or defensive, with no `when`, then `tag:basic`. The
  first rule whose move is legal fires every time, so a move with a `cooldown` of 0 and the
  highest damage of its phase is thrown whenever its stamina and range allow, and every move
  below it, and the plain blow, are hidden. Give each move of a phase except the last a cooldown;
  the import gives a natural heavy move with none 400 ticks and a natural area move 300, and
  says so. A defensive move of a boss is never listed, so it can fire only by the `utility`
  weights.
- **A phase may change its ground.** Set `ground="soft"` to add soft footing or `ground="dim"`
  to dim the arena. A later phase without a ground clears the preceding phase's ground.

## When a fight changed and you did not mean it

A fight is its seed and its content, so "what changed" has an exact answer.

```
battlelab run duel-mirror --seed 7 --recorder full -o before.json     # before the change
# ...edit content or code...
battlelab run duel-mirror --seed 7 --recorder full -o after.json
battlelab trace-diff before.json after.json
```

`trace-diff` prints `identical`, or the first event at which the two runs part, with both
versions of it. Take that event's number to `battlelab explain <scenario> --seed 7 --event
<n>` on each side: it shows the event, everything it caused and the recorded arithmetic
behind each step, so the number that moved is visible. If the first difference is a
decision rather than an outcome, the fighter saw something different: look at what changed
in what that fighter could perceive.

`battlelab check` also guards three properties worth knowing when a diff surprises you:
recording never changes a fight, the order combatants are listed in does not matter, and a
fight snapshotted and restored before any decision ends as it would have.

## Bringing in a large pack

Large packs arrive as content cards: `a2-cards pack-prompt`, `check-cards` and
`import-cards` (`docs/content-cardinal.md` §1, "Content cards"). What an import writes is
ordinary source in the shapes above, and is yours to tune from then on.
