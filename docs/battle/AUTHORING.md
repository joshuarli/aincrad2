# Authoring battle content

How to add a weapon type, a creature, a piece of gear, a status, a doctrine, a phrase
and a story shape. Every example below is compiled by a test
(`the_authoring_guide_examples_compile` in `crates/cardinal`): it writes each block to
the path in its heading inside a copy of the content tree and builds all three packs.
If an example stops compiling, the test fails; fix the guide with the grammar.

The grammar itself is in `docs/BATTLE.md` (Appendix E for content, D for scenarios);
the tree's layout is in `docs/content-cardinal.md` §1. This guide is the shortest
path from "I want a thing" to "it is in a fight and the fight is told well".

## Where a thing goes

| You are adding | It goes in | As |
|---|---|---|
| A kind of weapon people hold | `content/arsenal/<type>.kdl` | `battle { }` and `text { }` blocks |
| A named weapon or armor of a floor | `content/floors/<n>/items.kdl`, or a file of its own beside it | `world { }`, `battle { }`, `text { }` |
| A creature | `content/floors/<n>/bestiary/<creature>.kdl` | `world { }`, `battle { }`, `text { }` |
| A floor's boss | `content/floors/<n>/boss.kdl` | all three, plus its bridge entry |
| A status, body plan, doctrine or action that belongs to no one thing | `content/rules/battle/` | a file starting `pack "battle"` |
| Phrases and story shapes that belong to no one thing | `content/rules/text/` | a file starting `pack "text"` |

A thing's world side, its fighting side and its words go in one file. Do not put a
creature's name in one directory and its body in another.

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

`make battle-content` and `make battle-check` run the first group and the last.
Commit the three lock files with the content. Judge a change to anything a world
uses with `worldlab batch` over ten seeds, not with one fight.

## A weapon type

A weapon type is a `family` (which techniques holding one grants), those techniques,
the cues a watcher sees as they wind up, and one plain weapon of the kind so the type
can be held before any named piece exists. Its words sit beside it.

The plain attack is listed first in the family: it is what a doctrine's "a basic
attack" (`tag:basic`) means for this weapon. A technique that asks for skill carries
`proficiency`. Anything heavier than a plain blow should be seen coming: give it
`telegraph` lines with rising `specificity` (1 could be several things, 3 is
unmistakable). Two techniques that share their early cues and differ late can be
mistaken for one another; that is where knowing a technique pays.

The world pack names the type too, under the family's name: every world weapon says
which type it is, and an aptitude is for one.

```kdl path=arsenal/flail.kdl
// The flail: slow to start, hard to stop with a guard, and it wraps round a shield.

world {
    weapon-type "flail" {
        title "Flail"
    }
}

battle {
    cue "chain-gathering"
    cue "head-circling"

    family "flail" {
        ability "flail-swing"
        ability "flail-wrap"
    }

    ability "flail-swing" tags="melee basic blunt" {
        intent "damage" "single"
        phases startup=12 resolve=2 recovery=20
        cost stamina=7
        overdraw
        selector "enemy"
        effect "damage" scale=1000
    }

    // The chain goes over the top of a guard: what it costs in time it gets back in poise.
    ability "flail-wrap" tags="melee skill blunt" {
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

    equipment "flail" slot="main-hand" integrity=120 encumbrance=8 {
        weapon family="flail" power=15 channel="blunt" penetration=150 reach=0 hands=1 block=3
    }
}

text {
    term "family" "flail" "flail"
    term "equipment" "flail" "flail"
    term "ability" "flail-swing" "swing of the flail"
    term "ability" "flail-wrap" "wrapping blow" known="Chain Wrap"
    term "cue" "chain-gathering" "the chain gathered short"
    term "cue" "head-circling" "the flail's head going round"
    verbs "flail" family="flail" channel="blunt" {
        tier 0 "clipped" "glanced off"
        tier 1 "struck" "clouted" "caught"
        tier 2 "smashed into" "hammered" "wrapped round and struck"
        tier 3 "crushed" "caved in"
        finisher "struck down" "felled"
    }
}
```

`term "ability"` gives the technique's look in words; `known=` is its name, used
only once a fighter has learned it. Verb tables are found by technique, then weapon
family, then channel, so a family's table covers every technique of it that has none
of its own.

## A named weapon

The world owns the item (what it costs, how far it upgrades); the battle pack says
what it is in a fight, by `mirrors-item`; the narration pack says what it is called.
`check-bridge` fails if a world weapon or armor has no counterpart.

```kdl path=floors/1/wardens-flail.kdl
// A flail the town watch carries: a named piece of the plain kind.

world {
    item "Warden's Flail" {
        rarity "uncommon"
        kind "weapon"
        weapon-type "flail"
        attack 30
        per-plus 4
        max-plus 6
        durability 120
        buy-price 850
        sell-price 210
    }
}

battle {
    equipment "wardens-flail" slot="main-hand" integrity=120 encumbrance=8 mirrors-item="Warden's Flail" {
        weapon family="flail" power=16 channel="blunt" penetration=150 reach=0 hands=1 block=3
    }
}

text {
    term "equipment" "wardens-flail" "Warden's Flail"
}
```

To sell it, add a `stock` line to a vendor in the floor's `world.kdl`.

## A creature

A bestiary entry is one file. The world's `monster` says what level it is, how much Col it carries and what
it leaves. The `species` says what it is in a fight: a body plan, a doctrine, six
attributes, and what it fights with. What it fights with is `equipment` marked
`natural`, mounted on a slot its body has; a natural weapon names a `family`, which
grants techniques exactly as a sword does. A status only this creature causes, and a
doctrine only it fights by, live in its file too.

```kdl path=floors/1/bestiary/marsh-toad.kdl
// Marsh toad: sits still until something is in reach of its tongue, then does not let go.

world {
    item "Toad Skin" {
        rarity "common"
        kind "material"
        buy-price 24
        sell-price 6
    }

    monster "Marsh Toad" {
        level 4
        col-min 12
        col-max 24
        drop "Toad Skin" chance=600 quantity=1
    }
}

battle {
    cue "throat-swelling"
    cue "mouth-gaping"

    family "toad-tongue" {
        ability "tongue-lash"
        ability "toad-gulp"
    }

    ability "tongue-lash" tags="melee basic natural" {
        intent "damage" "single"
        phases startup=8 resolve=2 recovery=18
        cost stamina=5
        overdraw
        selector "enemy"
        effect "damage" scale=1000 {
            on-hit {
                effect "apply-status" "mired" ticks=40
            }
        }
    }

    // Its one heavy thing: slow, plain to see, and worth getting out of the way of.
    ability "toad-gulp" tags="melee heavy natural" {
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
    status "mired" tags="mire" {
        duration 40
        modifier stat="fleet" kind="permille" amount=-300 category="mire"
        modifier stat="evasion" kind="permille" amount=-100 category="mire"
    }

    equipment "toad-tongue" slot="jaws" natural=#true {
        weapon family="toad-tongue" power=4 channel="blunt" hands=0
        modifier stat="accuracy" kind="flat" amount=-50
    }

    // Holds its ground and lets them come; the gulp for whoever it has already caught.
    doctrine "toad-lurk" {
        rule do="toad-gulp" target="highest(threat)" when="in-range(engaged)"
        rule do="tag:basic" target="nearest"
        utility damage=1000 defense=200 idle=50
        boldness 700
    }

    species "marsh-toad" body="quadruped" doctrine="toad-lurk" bulk=600 tags="beast" mirrors-monster="Marsh Toad" {
        attribute "might" 8
        attribute "agility" 8
        attribute "endurance" 5
        attribute "perception" 8
        attribute "experience" 4
        attribute "will" 7
        gauges "blood" "stamina" "shock" "poise"
        natural "toad-tongue"
        ability "advance"
    }
}

text {
    term "species" "marsh-toad" "marsh toad"
    term "family" "toad-tongue" "tongue"
    term "equipment" "toad-tongue" "tongue"
    term "ability" "tongue-lash" "lash of the tongue"
    term "ability" "toad-gulp" "gulp"
    term "cue" "throat-swelling" "a throat swelling"
    term "cue" "mouth-gaping" "a mouth gaping wide"
    term "status" "mired" "stuck fast"
    verbs "toad" family="toad-tongue" {
        tier 0 "flicked" "brushed"
        tier 1 "lashed" "slapped" "caught"
        tier 2 "wrapped" "yanked" "slammed into"
        tier 3 "engulfed" "crushed"
        finisher "dragged down" "finished"
    }

    // A status is told as what was seen, not as a label.
    phrase "status-applied" when="status=mired" {
        text "{actor} could not pull free of it."
        text "The tongue stuck where it struck, and {actor} with it."
    }

    // A story shape: what a moment means, said once, from what came before it.
    storylet "caught-then-gulped" kind="observe" {
        anchor on="attack-resolved" where="landed" tagged="heavy"
        role "toad" from="event-actor"
        role "caught" from="event-target"
        require "tagged" of="toad" tag="beast"
        require "different-side" a="toad" b="caught"
        before ticks=60 kind="status-applied" tagged="mire" on="caught"
        weight 650
        present "caught-then-gulped"
    }
    phrase "caught-then-gulped" {
        text "{caught} had been held where the blow would land, and {toad} had only to wait for it."
        text "That was what the tongue was for. {caught} was still stuck when the rest of {toad} arrived."
    }
}
```

To meet it in the world, add a `group "Marsh Toad" count=1 weight=20` line to an
`encounter-table` in the floor's `world.kdl`. To see how it fights before that, write
a scenario under `tests/battle/scenarios/` (`combatant "t" species="marsh-toad"`)
and sweep it.

A fist is mounted on an actual gripping hand through the `fist` slot. Its weapon
and Punch technique require one free functional grip at that same mount. Losing
both hands removes every Punch offer; a occupied or disabled hand cannot borrow
another hand's grip. Handless gel appendages use their own `pseudopod` slot and
family with zero hand demand. A humanoid's body clock depends on its actual head;
its jaws are mounted on that head rather than its torso.

Numbers to start from, taken from the first floor as shipped: a natural weapon has
`power` 3 to 5 and an `accuracy` modifier around -50; a creature's attributes sit
near 6 to 12 with `experience` near its level; `bulk` is permille of a person. Then
tune against a party of its level until it is a fight people usually win and
sometimes do not.

## A status, a doctrine, a phrase, a story shape

Each is shown in the creature above; the rules for each:

- **Status.** Something must apply it (an effect, a gauge threshold, a boss phase) and
  it must end (a `duration`, or whatever holds it letting go). A status that stops
  its bearer acting is `control immunity=<ticks>`: without the window it can be
  chained without end. Modifiers of one `category` do not stack; the strongest wins.
- **Doctrine.** Rules are tried in order; the first whose `when` holds and whose
  technique is legal is taken. Below the rules, `utility` weights choose among what
  is left. A doctrine reads only what its fighter can perceive. `tag:<tag>` picks the
  first technique carrying the tag, weapon in hand before anything else.
- **Phrase.** A `phrase` is keyed by the kind of moment (`status-applied`,
  `attack-resolved`, ...) and narrowed by `when=`; the most specific phrase whose
  conditions hold is used, and several `text` lines give it variety. Holes are the
  moment's people and things: `{actor}`, `{target}`, `{weapon}`, `{part}`, and the
  roles a story shape casts. Beyond the event's own fields a phrase may condition on how
  the moment fits the fight: `tide=`, `turn=`, `stance=<status>` (the status a fighter has
  taken up), `heartening=` and `unnerving=` (a deed moved someone's heart), `mutual=`
  and `ahead=` (a stretch of exchanges that went both ways, or one side's), `bleeding=`,
  `blow=` (a death or fall that a blow caused), `casualties=` and `ending=`
  (`killed routed yielded spared escaped stalemate`). The holes `{took-heart}`,
  `{lost-heart}`, `{rivals}`, `{wounds}`, `{first-side}`, `{second-side}`,
  `{the-fallen}`, `{outcome}`, `{leading-side}` and `{other-side}` are worded by the
  narrator from the log and agree in number (a template says `{winners} was left
  standing`; a group makes it `were`). A hole's name must not be the name of a story
  role. A key with no unconditional wording (the morale-state notes) tells only what a
  conditioned phrase fits; every other event kind needs an unconditional fallback.
  Write wording that stands where a gauge's chip stands beside it: prose never gives a
  gauge's figures. `battlelab measure --detail` names what a telling gets wrong, with the
  phrase behind it.
Functional wording requires `claims="severed destroyed blinded disarmed two-handed"`
with only the assertions the phrase makes. The compiler checks every literal variant,
including term `known`, `plural` and `note` fields and verb tiers/finishers. A declaration
alone is insufficient: severing needs a `part-severed` event or `severed=true` on a
strike; destruction needs `part-destroyed` or `destroyed=true`; disarming needs a
weapon drop with `item-weapon=true` or its recorded status. A story shape uses
`where="weapon"` on its anchor or required earlier drop. Armor lost with a limb is
not evidence of disarming.
Weapon-loss evidence identifies the lost weapon; it does not establish that every
other carried weapon was lost or that the fighter became unable to act.
Damage severity, a head tag and a technique's name prove none of these consequences.

Blindness wording uses `anatomy-changed` or `anatomy-observed` with `sight=false`.
Losing an eye does not prove that every sight function has failed. Participant readings
use their own anatomy observations; visible head/eye inventories do not establish
another combatant's working organs or sight. Concealed inventories have unknown
counts rather than a zero count. `{live-heads}`, `{working-heads}`,
`{live-eyes}` and `{working-eyes}` fill counted noun phrases only from recorded,
known counts. Baseline inventory is not repeated; subsequent changes compare typed
records for the same subject and observer. Recurring temporary loss and recovery
of anatomical function use the narrator's ordinary fresh-wording policy: once their
wordings are exhausted, the prose can omit them. Distinct changes in live head or
eye counts, wounds, severings, falls and flights retain mandatory narration,
even when no fresh wording remains. This presentation policy does not remove any authoritative
battle event or anatomy observation.

For `stabilized`, the first eligible receipt for one patient and rescuer uses ordinary
wording. Later receipts can use `{count}` with `count-at-least=2`: the number of distinct
stabilization receipts admitted to this viewpoint's narration for that same pair,
including the current receipt. Another patient or rescuer starts its own count.
Skipped receipts and duplicate admissions do not increase it. Every rescue still
retains its receipt in its sentence; this count does not replace any battle record.
An ordinary fallback remains valid even when it does not mention the count.

Rendered `Features.count` is a transient `u32`, bounded by distinct event identities;
conversions and increments are checked. Authored `count-at-least` thresholds remain
serialized `u16` values. Narration format 16 requires these stabilization count
semantics: format 15 consumers would accept the new wording but leave its count at
zero. Old narration artifacts are therefore rejected and must be rebuilt for the
matching renderer. The pack's serialized field layout is unchanged.

Fight rosters and narration membership include actual entrants: the initial
combatants and scripted arrivals with a `summoned` receipt. An unfired spawn remains
in the retained setup for replay but is not a fighter or an outcome row. Missing
statistics for an initial entrant or a recorded arrival remain an integrity failure.

Public anatomy observations share an immutable, sorted audience stored in the log.
Keep that audience registry with archived events: a participant's membership is part
of the evidence. Audience identifiers do not identify a viewer's knowledge history;
compare the subject's prior facts that actually reached that viewer. A subject who
belongs to the visual cohort has ordinary membership; its separate private
observation retains exact working functions. An initial observation is a baseline, including when a viewer
first gains sight of someone later in the fight.

An action's `{source-part}` and `{source-clock}` come from its exact instance,
incarnation and emitting clock. The `source-known=true` condition selects a wording
with a recorded source; a participant cannot obtain an unobserved source from an
authoritative causal parent. Own and omniscient records retain `ActionSource` with
the stable instance and incarnation. Foreign cue detail is `ObservedActionSource`:
only the distinguished clock, visible part and actual observed grip count. Private
inventory can shift an actor's sorted ability slots without changing a visible
gesture, so no foreign slot or incarnation is exposed. Public intent clocks are
optional: a vague cue from a concealed source cannot identify its private head
clock. The engine retains exact tracking separately for timing and expiration.
Participant text preserves
that distinction and does not identify private granting gear from the causal source.
An interruption identifies the action it canceled and
records source loss, target loss, scoped control or ordinary interruption. Wording
can select `interruption=source-lost`, `target-lost`, `control-body` or `interrupted`.
Story shapes linking a read cue to an interruption or strike must match that exact
startup, even when another source uses the same technique. Participant story prose
cannot cite another combatant's private cue reading or learned belief.

A `defeat-reported` event names the speaker, defeated actor, exact earlier death
receipt and immutable hearing audience. Its words say that the speaker reported
the fall; they do not say every listener saw it or that the speaker killed it.
Participant narration requires audience membership. Sentence evidence retains both
the report and death receipt without retelling that death as a new event.
The core block binds `defeat "decisive-defeat"` to the authored fact. A generic
`effect "report-defeat" share=1000` conveys the speaker's own confident, unreported
defeat facts to allies who actually hear it; `share` is a bounded 0–1000 confidence
share. Ordinary sight supplies an observed attestation, and credible hearing can
supply a later one. Both require the actual decisive body's death receipt. Reporting
availability reads the speaker's own beliefs and previous calls. Repeated reports
or reports to already informed witnesses do not repeat morale or tide rewards;
objective resolution alone is not evidence that a fighter learned the news.
Two-hand action prose additionally needs `source-hands-at-least=2`, which checks the
actual grip allocation recorded at commitment. A technique or cue term needs the
technique's own hand requirement; an equipment term needs that weapon's requirement,
and a family term needs every weapon in the family to require two hands. Verb tiers cannot
assert these functional losses: use a conditioned event phrase.

- **Story shape.** A `storylet` starts from every event of its `anchor` kind, casts
  roles from that event, and checks `require`, `before`, `after`, `within` and
  `never` against the fight's log. It holds no prose: `present` names a phrase. Give
  it a `weight` by how much the reader would miss it; 600 and up reaches a life story.

## When a fight changed and you did not mean it

A fight is its seed and its content, so "what changed" has an exact answer.

```
battlelab run duel-mirror --seed 7 --recorder full -o /tmp/before.json     # before the change
# ...edit content or code...
battlelab run duel-mirror --seed 7 --recorder full -o /tmp/after.json
battlelab trace-diff /tmp/before.json /tmp/after.json
```

`trace-diff` prints `identical`, or the first event at which the two runs part, with
both versions of it. Take that event's number to `battlelab explain <scenario>
--seed 7 --event <n>` on each side: it shows the event, everything it caused, and the
recorded arithmetic behind each step (which stat, which roll, which threshold), so the
number that moved is visible. If the first difference is a decision rather than an
outcome, the fighter saw something different: look at what changed before it in what
that fighter could perceive.

Three properties are checked by `battlelab check` and worth knowing when a diff
surprises you: recording never changes a fight (the same seed ends in the same state
with the recorder off, logging, or tracing; also checked on fights a real world
generated), the order combatants are listed in does not matter, and a fight
snapshotted and restored before any decision ends as it would have.

## Bringing in a large pack

Ten floors are not written by hand in this grammar. Print the request for content cards
with `a2-cards pack-prompt --world content --battle content --template
docs/content/pack-prompt.template.md --examples tests/cards/sample`, check what comes back
with `a2-cards check-cards`, and write it into the tree with `a2-cards
import-cards`; see `docs/content-cardinal.md` §1, "Content cards". What an import writes is ordinary
source in the shapes above, and is yours to tune from then on.

### Openings and nerve

A scenario can provide `opening left="hunting" right="lying-in-wait"` with
`left-watch`, `right-watch`, `left-stealth`, `right-stealth`, `obscurity`,
`distance`, `left-shift`, `right-shift`, `escape`, and space-separated `ground`.
Omitting the node preserves the ready start. Approaches are hunting, travelling,
occupied, lying-in-wait, arrayed and roused. Ground is narrow, soft, broken, dim,
or high-left / high-right (owned by that principal side). Rules bind their five state IDs with
`ground`; tune openings, witness weights and nerve counterweights with the
`tempo-*` rows in the battle rules. Species accept `watch`, `stealth` and `nerve`
(ordinary, undaunted, enraged-by-parts or sentinel). `tide` is a doctrine quantity.
Narration terms and phrases can author a single `note`; deed phrases select a
`deed=` condition. Notes explain the rule once per fight.

## Anatomical and physical contracts

Use `battlelab audit` to export schema-2 JSON with named production mechanical
contracts beside the compiled inventory. The compiled inventory includes the test
layer by default; `--layer content` selects production alone. Review identities
use category plus authored name and a normalized contract digest, independent of
dense source-order IDs.

An ability may declare child nodes `restricted "head"` and `height 2`. Restriction is an
enforceable contact requirement: a caller cannot override it with a leg aim.
Named part choices select one surviving accessible instance. Reach includes
the usable emitting weapon; a helpless lowered body changes its vertical
accessibility. Blind observers cannot make precise visual calls.

Each `part` can declare `tissues="flesh blood bone tendon"`, `height=1`,
`survival="heads"`, `severable=#true`, and `source=1`. Role tags, tissue tags
and capacity contributions serve different purposes. All members of a
survival group gone means death; one remaining head preserves that group.
A non-vital neck must parent its head. Parent order is arbitrary, but cycles,
duplicate names, more than 64 parts and invalid mount references are rejected.
A body with one brain-bearing part must mark that physical controller `source=0`,
so head control also reaches the main clock's hand and limb actions. Multiple-brain
plans retain their explicit independent anchors. Non-brain bodies use authored
controller anchors; no physical controller is inferred.

Independent source numbers give two heads separate clocks and Bite instances.

Finite eye parts contribute vision independently. Organic eyes use eye and blood
tissue; an explicitly authored stone/bone sensory organ may supply vision without
acquiring organic physiology. A wound can
declare `tissues`, `impairs` and `destroys=#true`: every requested tissue must
exist on the contacted part, and penalties affect only named capacities.
An eye may use `inherit-protection=#true` to share its parent's protective
coverage. Armor can declare `occludes="eye"`; an open visor removes that
occlusion and coverage. `effect "visor" open=#true` changes actual gear state.
Construct and skeleton plans use stone/bone tissue; they do not receive
organic eye loss or bleeding because a part happens to be called a head.

Damage declarations accept `local-tags` and `local-tissues`; these gate local
followups against actual contact. `on-contact` follows body contact, `on-guard`
follows a met guard, and `guard-damage` damages blocking equipment. A fully
absorbing barrier prevents body-contact effects. Armor layers and eligible
wound definitions are evaluated completely. Cuts may detach suitable
attachments; blunt/crushing destruction is recorded separately.

`effect "draw" equipment="equipment-name"` and boss phase `draw="equipment-name"`
operate on authored carried loadouts. Gear remembers exact mounts, integrity,
quality and visor state. A two-hand weapon needs two free functional hands;
an attached hand disabled by a fracture cannot contribute grip. A dropped
weapon stays at its ground band and recovery requires reaching that band.

`decisive=#true` marks encounter importance; `commander=#true` marks command
role. Neither is inferred from a psychological profile. Boss defeat emits
once even without a credited killer or visual witness, surges the opposing
side's tide and leaves living guards in play. Phase knowledge comes from
actual PhaseEntered observers, never final HP or counting unseen forms.

Startup source loss cancels unreleased actions and refunds their reservation.
Usable due actions commit as a batch before the first resolution on that tick;
released blows survive source death. Victory follows the resolution batch.
Carried wounds preserve damage, condition, detachment and individual treatment
dimensions. Treating bleeding does not set a fracture or regenerate an eye.

Structural limits are 64 body parts, 256 source keys, 256 gear instances,
65,536 actor IDs, 64 sides and 64 treatment dimensions. More than three gauge
costs per ability is rejected. Zone-target abilities are currently unsupported
and rejected rather than silently ignored. Legal choices, armor layers and
wound candidates have no historical truncation caps.

Breaking layouts: battle pack 17, scenario 7, text pack 15, world save 59,
protocol 38 and worldlab run 17. Snapshots use `A2BS`, frame version 2, a
32-byte battle-content fingerprint, then state. Use `try_new`/`Setup::validate`
and `try_restore` at untrusted boundaries; incompatible frames fail explicitly.
Regenerate and commit battle/text locks with content changes.


## Source delivery, local impairment and semantic review

Body grants cannot use weapon power, including through a triggered technique; a
weapon grants those actions or they declare explicit power. Status callbacks have
no equipment source and must use explicit power. Environment reactions retain the
actual incoming effect context. Trigger inspection follows the runtime depth bound.

An omitted delivery node is contact at startup completion. `delivery "projectile"
travel-ticks=3` freezes its offensive payload at launch and schedules a later impact.
Projectile gauge effects must use constant amounts on the target, and conditional
effects may read only supported target facts. Source mutations and reactions are
rejected. `delivery "sustained" interval-ticks=3` requires a positive authored active
duration and a viable source for every pulse. It can own damage, gauge and status
effects. An owned status must have no periodic or trigger effects: callbacks may
create independent mutations after their source retires. Owned zones and other
persistent mutations are rejected. Regrowth and
source replacement are unsupported declarations and fail explicitly.

An actual-contact status uses `effect "apply-status" "stunned" scope="contact"`
inside damage `on-hit` or `on-contact`. Head control should also declare
`local-tags="head" local-tissues="brain"`. Actor-wide stagger uses body scope.
A status can declare `impairs "mobility" share=350`: this removes that share of
the affected subtree's capacity contribution, and never disables an unrelated head.
Status impairment shares are unique per capacity and within 1..=1000. Bleeding
wounds require blood tissue; crippling fractures require a rigid tissue. A
calcified plant may explicitly declare bone without acquiring circulating blood.

Stabilization buys a positive safety window, packed from the central 120 tick
default and calibrated like other condition durations. It closes no wound and
restores no organ. The world carries the remaining window and elapsed time.

The checked-in [semantic review](semantic-review.json) stores a claim, implementing
field/effect reference, disposition, field-specific reason and required fixture
for each reviewed subject of every production entry. Common conversion rules are
justified once; each row still contains its own actual values and deviation digest.
Every ability must include its complete ordered effect tree, nested conditions
and followups, with the actual parameters and mechanical meaning. A digest alone
cannot replace this effect review.
Shared attribute, stat, gauge and capacity definitions participate in each named
contract, including effects that inherit weapon power without naming its stat.
Run `battlelab audit --check` after any mechanical content edit. Missing or stale
rows and impossible field/fixture references fail. Adding a row with a missing
mechanism fails too. Update the actual mechanism or correct its wording, review
the changed fields, then update its digest; a row count cannot substitute for this
review. This check also runs as a battlelab test in the repository gate. The
[compiler acceptance ledger](compiler-acceptance.json) records execution evidence
separately from the review artifact and the causal pack fingerprint.
