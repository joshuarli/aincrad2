# Battle content and scenario grammar

The reference behind [AUTHORING.md](AUTHORING.md): the scenario format, the closed
vocabulary of content, the narration grammar, and what the compiler and validator refuse.
The model these rules serve is in [../BATTLE.md](../BATTLE.md). The parser is
`crates/cardinal/src/battle.rs` and `battle/text.rs`, the validators are
`crates/battle/src/pack_validation.rs` and `crates/battle-text/src/pack.rs`; when a list
here and the code differ, the code is right.

## Scenario format

Scenarios are KDL compiled by Cardinal into a scenario pack; the runtime never parses KDL.
One scenario may be a family of fights: a `vary` ladder and `matrix` axes span cells, and
every cell runs the same seeds, so differences between cells are not noise. The parser is
`compile_scenarios` in `crates/cardinal/src/battle.rs` (defaults are there);
`duel-armor-ladder` in `tests/battle/scenarios/duels.kdl` is a complete small example.

- *Scenario level.* `seeds A B`, `swap-sides`, `limits ticks= events=`, `arena bands=`,
  `opening`, `zone from= to= features= states=`, `expect timeouts-below=` (permille of
  seeds allowed to hit a limit), `metric "name" per="vary"|"matrix"`, `script at=<tick>
  remove="<combatant>"` (`bind=#true` makes its tick follow the `vary`), `kit "name"
  "piece"...`, `briefing`, and `determinism=#true` to mark it for `cargo xtask determinism`.
- *Axes.* `vary "name" n...` is a ladder of integers. `matrix "<side-or-combatant>.<field>"
  option...` takes each option in turn; fields `weapon`/`equip`, `armor`/`kit`, `doctrine`,
  `briefing`, `fights-with:<companion>`; `none` is an option. A `briefing "name" { knows
  ... }` is what a side goes in believing, right or wrong: `knows "weak-to"
  about="species:shellback" value="pierce"`, with `from=observed|trained|briefed|rumor` and
  `confidence=0..255`.
- *Sides.* `objective=` is `kill incapacitate rout escape capture stall survive(n)
  seize(zone) protect(who) break-part(who, part)`; orders `order "focus-part" "tail"`,
  `order "retreat-at" 500`, `order "hold-rear"`.
- *Combatants.* `combatant "name" species= doctrine=` with `leader band slot count
  retreat-below potion-below level company`, or `boss="<world boss name>"` (it brings the
  bridge's phases, statuses and sentinels); `level` and `boss` need the bridge block.
  Children: `equip`, `equip-ladder`, `attribute`, `carry "item" count= quality=`, `knows`,
  `bond`, `injury part= wound= treated= prosthetic=`, `gauge`, `proficiency`, `ability`,
  `bind`. `bind` ties a property to the `vary`: `attribute=`, `gauge=`, `count=#true`,
  `present=#true`, `level=#true`, or `confidence="<fact>" about="ability:firebolt"`.

`battlelab sweep <scenario> --json` prints `{ scenario, seeds, runs: [{ cell, vary, matrix,
fights, timeouts, ticks, side_wins, metrics }] }`, one run per cell, so suites assert on
cells by name.

## Content grammar

The closed vocabulary, and what the compiler (`crates/cardinal/src/battle.rs`,
`battle/lint.rs`) and the pack validator refuse. Adding a quantity, predicate, selector or
effect is an engine change. Units: **ticks** (time), **permille**
(shares, coverage, scaling, thresholds), **integrity points** (parts, armor), plain
integers elsewhere.

### Vocabulary

| Kind | Names |
|---|---|
| Quantities | `const(n)`, `stat(id)`, `gauge(id)`, `gauge-share(id)` (permille of max), `status-stacks(id)`, `part-condition(tag)` (0 sound, 1 wounded, 2 crippled, 3 gone; worst among parts with the tag), `part-integrity-share(tag)`, `capacity(id)`, `count(selector)`, `ticks-since(moment)` (`hit-taken hit-dealt missed guarded acted wounded ally-fell battle-start`), `known-confidence(fact)`, `proficiency`, `tide`, `threat`, `distance`, `threat-eta`, `threat-read` (how specifically the sharpest blow coming at the subject is read: 0 unseen, 1 something, 2 its timing, 3 its name), `watched-read` (the same for a blow coming at someone else), `retreat-threshold`, `potion-threshold`, `of-actor(q)` (the acting combatant; inside an effect the subject is the target) |
| Predicates | `cmp(q, op, q)` with `op` in `lt le eq ge gt`, `has-tag(tag)`, `not`, `and`, `or`, `known(fact)`, `exposed(tag\|any)`, `in-range(band)`, `opening(band)`, `ability-ready(id)`, `leads`, `believes(fact, value)` (a number, channel or tag), `expects(tag)` (the habit watched most in a standing enemy has been seen `pattern-habit` times and carries the tag), `ally-shaken`, `awaiting-switch`, `switch-opening`, `true` |
| Selectors, bands, effects | the `Selector`, band and `Effect` forms of `crates/cardinal/src/battle.rs` and `crates/battle/src/pack.rs` (`row(front\|support\|rear\|n)`, `lane`, `cone`, `line`, `chain`, `zone`, `part(tag\|any)`, `lowest(q)`, `highest(q)`, `nearest`, ...; bands `engaged`, `close`, `far` or a number) |

`damage` takes `channel scale power accuracy penetration unavoidable local-tags
local-tissues guard-damage` and the blocks `on-hit on-contact on-guard on-miss`. An ability may carry
`ammo item=count`: the items are spent at launch, the shot is illegal when the quiver is short,
and the spent count leaves the fight in `Carryover.consumed` for recovery. A role is a named doctrine;
a combatant's primary doctrine runs first, then its `secondary-doctrine` duty rules each with its own
trigger, then the primary's work rules. A `fact` may carry
`contradicts="<fact>"`. The numbers the rules read (read and misread evasion, pattern
reading, tempo, nerve, the margin ladder) are the `rules { }` block of
`content/rules/battle/rules.kdl`, the authority on their names and values.

**Speech effects.** A speech act is an ability with the `speech` intent; resolving one emits
`SpeechAct` and engages nobody. Three effects exist only for them: `warn` (each target is
handed the actor's sharper reading of every blow in flight), `tell share=<1..=1000>` (each
target holds what the actor is sure of about the enemies as a briefing at that share of its
confidence) and `order [part="<tag>"]` (a leader replaces the side's focus target or part;
from anyone else it does nothing). A taunt is an `apply-status` of a status with `bias
"fixate"`; a rally is a `restore` of morale. `surrender` has the `speech` tag but the
`escape` intent, so it emits `Surrendered` or `SurrenderRefused`, not `SpeechAct`.
`report-defeat share=<0..=1000>` needs the core `defeat` binding.

### Bodies, parts and wounds

- A `body-plan` is parts with `parent`, `weight`, `integrity`, `tags`, `severable`,
  `vital-share`, `side`, `source`, `tissues`, `survival`, `height`, `inherit-protection`,
  each with `capacity` contributions and `slot` mounts. Parent order is free; cycles,
  duplicate names, too many parts and invalid mounts are refused. A part answers to its own
  name as a tag.
- A `vital` part lost is death. Parts sharing a `survival` group are death only when every
  member is gone, so one remaining head keeps a two-headed body alive.
- Tissues gate wounds: a wound's `tissues` must all exist on the part it lands on, and
  `impairs` lowers only the named capacities. Role tags do not stand for tissues.
- A wound that `destroys`, or a part crossing its sever threshold, takes the part and its
  subtree to `gone`. Only a `slash` blow on a `severable` part that it wounded deeply
  enough detaches it (`PartSevered`); any other loss is `PartDestroyed`. A carried wound
  keeps part damage, condition, detachment and its treatment dimensions (`treat:<class>`
  tags), so treating bleeding does not set a fracture or regrow an eye.
- Refused: a `bleed` wound without blood tissue; `cripples` without a rigid tissue (`bone
  rigid stone metal wood chitin`); a vision-destroying wound whose parts are not tagged
  `eye`; an `eye` part with no positive vision capacity; `stump-bleed` without blood on
  every severable part, or without `stump-treat` (or the reverse).
- A body with exactly one brain-bearing part must put it on `source=0`, so losing the head
  stops the main clock's hand and limb actions. A species lists its clocks with `source
  "name"` lines (the first is the body's own); gear on a part acts on that part's clock, so
  two heads have separate clocks and bite instances. An eye may `inherit-protection` from
  its parent's armor coverage.
- A `prosthetic` (`part-tags`, `capacity <name> <permille>`, `integrity` permille;
  `mirrors-item=`) stands for the lost part and everything below it, restores only the
  capacities listed, has no flesh to wound and can be knocked off. Some part of some body
  must carry all its tags.

### Abilities: delivery, contact, restrictions

- An ability needs an `intent`, something that grants it (species, family, equipment, item,
  spec node or a `trigger`) and costs some holder can afford. A `telegraph` cue is earlier
  than the end of startup and uses a specificity the rules' `read-thresholds` can read.
- `restricted "<tag>"` is an enforceable contact requirement: only parts with the tag can
  be aimed at, and a doctrine `aim` that contradicts it is refused. `height 0|1|2` limits
  the ability to parts of that height. A melee blow reaches a part no taller than the
  attacker's tallest part; against a helpless or downed target the reach test is skipped
  and an ability with a height other than 0 cannot aim at all. Armor with `occludes="<tag>"`
  hides covered parts from aimed blows; `effect "visor" open=#true` removes both occlusion
  and coverage.
- Follow-ups: `on-hit` fires when the blow hit and damage got through (and, with
  `local-tags` / `local-tissues`, the struck part carries them); `on-contact` on any blow
  that reached a body; `on-guard` when a guard met the blow; `on-miss` when the blow missed,
  applied with the attacker as subject and the striking part (`source_part`) as contact, so
  recoil damage, wounds and part-bound statuses land on the limb that missed; `guard-damage` wears the
  blocking equipment. `apply-status "<status>" scope="contact"` binds the status to the
  struck part's subtree (the default scope is the body) and must impair only capacities
  that subtree can supply; head control should also declare `local-tags="head"
  local-tissues="brain"`. Local constraints no part satisfies are refused.
- `delivery` defaults to contact at the end of startup. `delivery "projectile"
  travel-ticks=N` freezes the payload at launch and impacts `N + distance * missile-travel-per-band`
  ticks later (damage, wound, sever, repeat, `apply-status`, constant-amount gauge effects on the target, and `if` over target
  facts only). A `ranged`-tagged projectile is a missile: it shoots at a penalty when engaged
  (`ranged-engaged-penalty`) and on dim ground (`missile-dim-penalty`), and guards work against it.
  Reach 2 is a missile weapon (bow, crossbow, sling); thrown weapons reach close. A `variant` block
  names a rare prefix (`prefix`, per-mille `chance`, `attribute-scale`, `gauge-scale`, `status`,
  `ability`, `commander`): applied to a `Setup` it scales strength, adds a move and a status,
  and makes a commander the leader. `delivery "sustained" interval-ticks=N` needs a positive `active` phase and
  may own damage, gauge, `if`, `repeat` and `apply-status` effects whose status has no
  periodic or trigger effects. Neither supports a `reaction`; zones, source mutations,
  `regrow` and `replace-source` are refused.
- Body grants and status callbacks have no weapon behind them: damage there needs explicit
  `power`. An ability needing `hands`, and every carried or natural weapon, needs that many
  working grips and a holding mount on the body.
- Startup source loss cancels actions still in startup, refunding costs only for abilities whose
  `interrupt` says `refund`. This includes a blow already released and due that tick: a
  combatant that has fallen lands nothing, so a launched projectile is the only blow that outlives
  its source.

### Statuses, gear and drawing

- Status nodes: `stacking refresh|add|replace max=`, `duration`, `modifier`, `helpless`,
  `no-act`, `no-move`, `seals`, `defend block|parry`, `every <ticks> { effect }`, `on
  <trigger> { effect }`, `control immunity=`, `bias compel|forbid|fixate|confuse`, `treat`,
  `open`, `lasting`, `impairs`. Triggers: `attacked ally-attacked leaves-reach action-begun
  hit-taken hit-dealt part-lost kill ally-down applied expired parried`. A status with
  `mirrors-condition="<world condition>"` is put on a person who holds that condition
  before their first decision, for its `duration` (the whole fight when 0).
- A `control` status needs an `immunity` window; a periodic status needs a positive
  interval. `impairs "<capacity>" share=1..=1000` removes that share of the affected
  subtree's contribution and never disables an unrelated part; one entry per capacity.
- `stabilize` needs the core `stabilized` status with a positive duration. It buys a safety
  window, closes no wound and restores no organ; the world carries the remaining window.
  `rouse vitality=N` ends a downed state only for a stabilized body.
- Gear remembers its exact mount, integrity, quality and visor state across fights. A
  two-handed weapon needs two free functional hands (a fractured hand gives no grip). A
  dropped weapon lies at its band and `rearm` needs a free hand there. `effect "draw"
  equipment="<name>"` (and a boss phase's `draw=`) moves a carried weapon from the belt
  into hand, stowing what the hands held; it needs exactly one live instance and enough
  free hands, and a phase may only draw from its species' `carries`. A fist is mounted on
  an actual gripping hand through the `fist` slot and needs that hand free; handless gel
  appendages use a `pseudopod` slot with zero hand demand. `natural` equipment sits on a
  mount the body has and is refused in `carries`.

### Openings, nerve, bonds, orders and shared actions

A scenario (or the bridge) sets `opening left="hunting" right="lying-in-wait"` with
`left-watch right-watch left-stealth right-stealth obscurity distance left-shift
right-shift escape ground`; omit it for the ready, close start. `left` and `right` are the
first and second principal sides. Approaches: `hunting travelling occupied lying-in-wait
arrayed roused`. `ground` is space separated from `narrow soft broken dim high-left
high-right` (a high ground belongs to that side); `escape=#false` leaves the side behind
in tide cornered. Rules bind the five ground states with `ground "narrow" "soft" "broken"
"dim" "high"` in `core` and tune openings, witness weights and nerve with the `tempo-*` and
`nerve-*` rows of `rules`. A species takes `watch`, `stealth` and `nerve=ordinary |
undaunted | enraged-by-parts | sentinel`; `tide` is a doctrine quantity.

- `switch` is speech plus a formation swap plus a tempo credit for the partner. Its delay
  shrinks with the partner's same-side fight count with the caller; the first landed blow
  consumes the opening and records success if it still holds. `cover` (positive `ticks`)
  keeps the defender intercepting blows aimed at a downed companion for its window,
  cornered while they stand there.
- Bonds (`bond "<companion>" strength= fights=`; `matrix "<combatant>.fights-with:<companion>"`
  varies the count) amplify companions' deeds and falls and never touch attack arithmetic;
  bonded combatants must be single and present in every cell.
- Orders have two scopes. `OrderScope::Side` (an ordinary party leader, a scenario
  `order`) acts at full weight for the whole side. A declared commander uses
  `OrderScope::Recipients`: each recipient holds the command with the authority share
  frozen at delivery, focus, retreat and hold-rear scale their utility by it, matching
  commands reinforce by the strongest authority, zero regard has no effect but stays
  visible, and a commander's later `order` updates only their own recipients.

### Bosses and the bridge block

A boss is a large body with several clocks, doctrines the script swaps as phases begin and
parts whose loss removes the attacks gated on them. A species' `scale "<gauge>"
<permille>` sets a gauge's maximum and per-upkeep recovery; `decisive=#true` marks
encounter importance and `commander=#true` command role (neither is inferred). A decisive
death emits `BossDefeated` once, even without a credited killer or a witness, and surges
the opposing side's tide. Phase knowledge comes from the `PhaseEntered` observers.

A `boss mirrors-boss="<world boss>" species= sentinel=` entry holds `phase below=<permille
of vitality> doctrine= [adds= per=] [status=] [draw=]` lines (the world's own thresholds),
`pattern "<world pattern>" tag=<tag>` (the techniques carrying the tag) and `drop part=
item=` (a part broken off yields a world item); `content/floors/1/boss.kdl` is the
example. Refused: phases that do not start at 1000 and fall strictly; `adds` without a named
`sentinel`; `per` without `adds`; a boss with no phase; `draw` of anything but a carried
weapon. The `boss` entry may sit in the `bridge { }` block or beside its species. The
bridge block also carries the person's attributes, retention weights, repair qualities,
convalescence and loot claim (keys: the compiler's `bridge` parse). A world species,
weapon, armor or draught needs a `mirrors-monster` / `mirrors-item` line, checked by
`a2-cardinal check-bridge`.

### Limits and formats

Structural limits are enforced and never truncate: body parts per plan, source clocks per
species, gear instances per combatant, actors and sides per fight, treatment dimensions per
wound, gauge costs per ability (`MAX_COSTS`); they live in `pack_validation.rs`,
`boundary.rs`, `engine.rs` and the compiler. Legal choices, armor layers and wound
candidates have no caps. A fight's `Limits` end a stuck fight as a recorded stalemate.
Breaking layouts are versioned by `BATTLE_PACK_FORMAT`, `SCENARIO_FORMAT`,
`NARRATION_FORMAT`, `PROTOCOL_VERSION`, the world `SAVE_FORMAT` and worldlab's `RUN_FORMAT`.
A battle snapshot is the magic `A2BS`, a frame version, the battle-content fingerprint and
the state; any other header or fingerprint fails to restore. Commit regenerated `ids.lock`,
`battle.ids.lock` and `text.ids.lock` with content changes.

### Narration grammar

Narration declarations are `pack "text"` files under `content/rules/text/` or a `text { }`
block beside the thing they word. Declarations: `settings`, `weight "<event>" n` (one per
event kind), `term`, `verbs`, `phrase` and `storylet` (BATTLE.md §5.2). Cardinal rejects any word it
does not know.

**Terms and verbs.** `term "<kind>" "<name>" "<text>"` gives a rules thing its words; kinds
are `part equipment ability species status wound channel cue family gauge fact item degree
guard`. A thing without a term is called by its key with hyphens read as spaces. Options:
`known=` (the proper name, used only by a viewpoint that knows the technique), `plural=`
(default: the text plus `s`), `note=` (one sentence glossing it in the history report),
`claims=`. `verbs "<name>" family= channel= ability=` holds `tier 0..3` lines (graze, light,
solid, grave; an empty tier borrows the nearest below) and a `finisher` line. A blow's table
is the one naming its technique, else its weapon family, else a channel-only table, else the
table with none of the three. A `degree` term may hold several words separated by `|` ("precise|clean|telling");
one is drawn for the moment, and none may begin with a vowel, since a template puts "a" before it.

**Phrases.** `phrase "<key>" when="a=b c=d" claims="..." { text "..." ... }`. The key is an
event kind (`EVENT_KEYS`), a composed key (`fight-shape`, `exchange-run`, `toll`,
`meanwhile`, `held`, `recall-*`), a clause key (`dealt`, `left`, `spent`, `sweep`,
`sweep-struck`, `outcome`) or a storylet's `present` key. Several `text` lines give variety;
the phrase with the most `when` conditions that all hold is tried first. The conditions
(the parser, `crates/cardinal/src/battle/text.rs`, is the full list) are about the blow
(channel, family, ability, part, degree, severity, wound, guard, finisher, bleeding, ...),
the people and viewpoint (`species`, `participant`, `knows`, `count-at-least=<n>`), the run
of play (`tide`, `turn`, `shape`, `deed`, `heartening`, `unnerving`, `mutual`, `ahead`,
`nerve-held`, `nerve-break`, `opening`, `ending` = `killed routed yielded spared escaped
stalemate`) and anatomy and source (`anatomy-change`, `sight`, `source-known`,
`source-hands-at-least=<n>`, `interruption`, `item-weapon`).

**Holes.** `{name}` is filled from the moment; a key offers only the holes that mean
something for it, and Cardinal refuses others. *People* are the key's role aliases
(`attacker`/`victim` for a blow, `defender`/`attacker` for a guard, `actor`/`target`
elsewhere, a storylet's own role names) with a form (`{actor.they}`, `.them`, `.their`,
`.theirs`, `.themself`, `.possessive`); a role's name must not be a hole's name. Things
(`{part} {weapon} {ability} {status} {wound} {verb} {cue} ...`) and strike clauses
(`{damage} {degree} {ward} {amount} {channel} {reached} {missed} ...`) come from the event.
Some are worded by the narrator from the log and agree in number (`{winners} {losers}
{first-side} {second-side} {the-fallen} {outcome} {took-heart} {lost-heart} {rivals}
{wounds} ...`): a template says `{winners} was left standing` and a group makes it *were*.
`{losers}` is defined in BATTLE.md §5.4; `{wounds}` reads "all" when every blow of a run
drew blood.
Anatomy holes (`{live-heads} {working-heads} {live-eyes} {working-eyes}`) fill only from
recorded, known counts.

**What every pack owes.**

- Every event kind and composed key has a phrase with no `when` that uses only holes the
  moment always fills, so no event is silent. Keys in `BARE_KEYS` (`crates/battle-text/src/pack.rs`)
  still need one, but the telling never uses it (BATTLE.md §5.3).
- A strike is worded exactly: `{damage}` is in a wording exactly when the blow took
  vitality, `{ability}` exactly when its technique stands above basic (BATTLE.md §4.13). Each clause
  key (`dealt left spent sweep outcome`) needs an unconditional wording for every
  combination of the holes it owes. Cardinal checks all of it.
- A blow's sentence quotes the damage it took (`dealt`); other gauge figures belong to the
  sheet's ledger.

**Functional wording.** A wording that asserts a loss must declare it and the moment must
prove it. The compiler scans every literal variant (phrase text, term `text`/`known`/
`plural`/`note`, verb tiers and finishers) for words that assert a claim and refuses it
unless `claims=` names it and the phrase's key and conditions supply the evidence.

| Claim | Evidence required |
|---|---|
| `severed` | a `part-severed` event, or a blow with `severed=true` |
| `destroyed` | `part-destroyed`, or a blow with `destroyed=true` |
| `blinded` | `anatomy-changed` or `anatomy-observed` with `sight=false`; a lost eye alone does not prove it |
| `disarmed` | a weapon drop with `item-weapon=true`, a storylet anchored or preceded by a weapon drop (`where="weapon"`), or `status=<disarmed>`; lost armor is not disarming, and one lost weapon does not mean the fighter cannot act |
| `two-handed` | `source-hands-at-least=2`, the grip recorded at commitment; a term needs its own technique or weapon to demand two hands, and a family or cue term needs every weapon or technique under it to |

Verb tiers cannot assert these losses: damage severity, a head tag and a technique's name
prove none of them. Use a conditioned event phrase.

**Viewpoint and evidence.**

- A participant's readings use their own observations. Public anatomy observations carry a
  sorted audience stored in the log (`Log::audiences`); keep it with archived events. A
  concealed inventory has unknown counts, not zero. Changes compare typed records for the
  same subject and observer; a baseline is not repeated.
- A source's `{source-part}`/`{source-clock}` come from its exact instance and clock.
  `source-known=true` selects a wording with a recorded source; a participant never gets an
  unobserved source from a causal parent. Foreign cue detail (`ObservedActionSource`) is the
  distinguished clock, visible part and observed grip count only, so a vague cue from a
  concealed source cannot name a private head.
- An interruption names the action it cancelled and why (`interruption=`). A storylet that
  links a read cue to an interruption or strike must match that exact startup. Participant
  prose never cites another combatant's private cue reading or learned belief.
- `defeat-reported` names the speaker, the defeated actor, the earlier death receipt and the
  hearing audience. Its words say the speaker reported the fall, not that every listener saw
  it or that the speaker killed. Participant narration needs audience membership; the
  sentence's evidence is the report and the receipt. The rules block binds
  `defeat "decisive-defeat"`; the `report-defeat` effect (`share` 0 to 1000) conveys the
  speaker's confident, unreported defeat fact to allies who hear it.
- `stabilized`: the first receipt for one patient and rescuer uses ordinary wording; later
  ones may use `{count}` with `count-at-least=2`, the distinct receipts this viewpoint has
  admitted for that pair. Another patient or rescuer starts its own count. The counted
  wording needs `NARRATION_FORMAT` of a renderer that supports it; an old pack is refused.
- Fight rosters and narration membership are the actual entrants: initial combatants and
  scripted arrivals with a `summoned` receipt. An unfired spawn is retained for replay but
  is not a fighter. Missing statistics for an entrant are an integrity failure.
- Recurring temporary loss and recovery of a function follow the fresh-wording rule and may
  go unsaid once the wordings are used; distinct changes in live heads or eyes, wounds,
  severings, falls and flights are always told. None of this removes an engine event.

### Semantic review (battlelab audit)

`battlelab audit` prints the compiled inventory and named production contracts as schema-2
JSON (`--layer content` leaves the test layer out). Rows are keyed by category, authored
name and a normalized contract digest, independent of source-order ids.
`battlelab audit --check [--review <json>]` validates the checked-in
[review](semantic-review.json) against the current contracts: every reviewed subject needs
a claim, a field-specific reason, a disposition, evidence pointers into the contract and
a fixture that names a real `#[test]`. It fails on a missing or stale row or digest, a
`missing` disposition and an impossible reference; it does not run the fixtures. Run it
after any mechanical content edit, update the mechanism or its wording, review the changed
fields, then update the digest. It also runs as a battlelab test.
