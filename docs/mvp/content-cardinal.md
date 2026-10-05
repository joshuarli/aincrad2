# Content and Cardinal

**Cardinal** is the content compiler (named for the system that runs Aincrad in
canon). It turns human-authored KDL into a validated, direct-indexed content pack
with a fingerprint. The simulation never parses text at runtime.

Design stance for the MVP ([D8](../DECISIONS.md)):

- Content is **data**, in KDL v2. No custom language yet. Cardinal reads it with its
  own reader (`crates/cardinal/src/kdl.rs`), which accepts the subset of KDL the
  content uses (nodes, positional arguments and `key=value` properties that are
  quoted strings, plain integers, `#true`/`#false` or bare words, `{ }` children,
  `//` comments) and refuses the rest, with line and column, rather than misread it.
- Anything that needs logic (resolvers, consideration inputs, selectors,
  conditions, truth functions) is a **named Rust function**, referenced from
  content by name and validated by the compiler.
- The value is in the compiler: references, dense IDs, validation, fingerprint,
  overlays. Syntax can come later, once we know what verbs need to say.

## 1. Layout

One tree feeds three packs: the world pack (what exists and how people live), the
battle pack (how anything fights) and the narration pack (the words fights are told
in). The tree is organised by what a thing is and where it belongs, not by which
compiler reads it.

```
content/
  pack.kdl                 the packs' name and the floors they are built from
  ids.lock                 generated, committed: the world pack's dense source-order IDs
  battle.ids.lock          the same for the battle pack
  text.ids.lock            the same for the narration pack
  rules/
    world/                 tuning, verbs, goals, methods, careers, considerations, traits,
                           facts, social, skills, chronicle, biographies, storylets, population
    battle/                rules, statuses, bodies, doctrines, actions, cues, armor,
                           consumables, people, stock creatures, the bridge
    text/                  settings, strikes, consequences, endings, states, storylets,
                           and the terms and verbs that belong to no one thing
  arsenal/
    sword.kdl ...          one file per weapon type: its techniques and tells, the plain
                           weapon of the kind, and the words for it
  floors/
    1/
      world.kdl            locations, edges, vendors, encounter tables
      items.kdl            the floor's items, and what each carried piece is in a fight
      quests.kdl
      beta-pack.kdl        beta testers' innate beliefs (some stale)
      boss.kdl             the floor's boss: world, fight, bridge entry and telling
      bestiary/
        wolves.kdl ...     one file per creature family
  cards/                   content-card packs as received (JSON); not compiled
experiments/
  hard-forest.kdl          overlays for A/B runs
```

### Which pack a declaration is for

A file says so in one of two ways.

A file that is all one pack's starts with `pack "world"`, `pack "battle"` or
`pack "text"`. Everything under `rules/` is written this way.

A file about one thing holds each pack's part in a block, so that what the world
knows of a creature, how it fights and what it is called are read together:

```kdl
// content/floors/1/bestiary/wolves.kdl
world {
    monster "Dire Wolf" {
        level 3
        drop "Wolf Fang" chance=700 quantity=1
        // ...
    }
}

battle {
    cue "haunches-set"
    family "wolf-jaws" { ability "bite"; ability "savage" }
    ability "savage" tags="melee heavy natural" { /* ... */ }
    equipment "dire-wolf-fangs" slot="jaws" natural=#true { /* ... */ }
    species "dire-wolf" body="quadruped" doctrine="mob" mirrors-monster="Dire Wolf" { /* ... */ }
}

text {
    term "species" "dire-wolf" "dire wolf" plural="dire wolves"
    verbs "fangs" family="wolf-jaws" { /* ... */ }
}
```

Each compiler reads only its own blocks. In a tree with a manifest every file must
say which pack it is for; a declaration outside a block in a file with no `pack` line
is an error. A directory with no manifest (a test layer, a scenario directory, a
fixture) is all one pack's and needs neither.

Files are read in path order and declarations in file order, and that order is ID
order. `pack.kdl` names the packs and lists the floors that are built:

```kdl
name "aincrad"
floors 1
```

Floors not listed may sit in the tree: nothing under `floors/<n>/` is read unless
`<n>` is listed. Every compile command takes the tree's root: `a2-cardinal build
content`, `build-battle content`, `build-battle-text content`.

`a2_cardinal::export_facet(tree, "battle", dir)` writes one pack's part of the tree
as a plain directory, for tests and tools that want to change one pack alone.

### Content cards

A large pack written outside the repository arrives as content cards: strict JSON
describing floors, zones, weapon types, techniques, statuses, body plans, creatures,
bosses, items, quests and vendors on documented scales (`crates/cardinal/src/cards.rs`
is the definition; `a2-cardinal cards-schema` prints it).

```
a2-cardinal pack-prompt --world content --battle content \
    --template docs/content/pack-prompt.template.md --examples tests/cards/sample
                                      # the request for a pack, with what exists now
a2-cardinal check-cards <dir> --world content --battle content
                                      # everything wrong with a pack, one line each
a2-cardinal import-cards <dir> --into content
                                      # write it into the tree as source
```

`import-cards` writes weapon types into `arsenal/`, shared statuses and body plans
into `rules/`, and each floor that comes with its `floor` card into `floors/<n>/`.
Every file it writes starts with `// Imported from content cards.`; importing again
replaces a file only while that line stands. It prints a note for everything it left
out or changed, and it never touches a floor the tree already has by hand. Imported
floors are not built until `pack.kdl` lists them, which should follow tuning with
`battlelab sweep`, not precede it. Packs as received are kept under `content/cards/`.

## 2. Examples by category

### World

```kdl
location "Town of Beginnings" {
    kind "town"
    safe #true
    inn price=10
    tavern sessions="12:00-13:00" "19:00-21:00" "21:00-23:00"
    vendor "tob-general"
    landmark "monument-of-life"
}

location "Hidden Hollow" {
    kind "field"
    hidden difficulty=450        // Searching proficiency check
    band 4 7
    encounters per-hour=2 table="hollow"
    spawn-pool size=12 respawn-per-hour=1
}

edge "Horunka Forest" "Hidden Hollow" minutes=40 hidden=#true encounter-rate=1
edge "Town of Beginnings" "West Field" minutes=20 encounter-rate=0
```

### Monsters and items

```kdl
monster "Frenzy Boar" {
    level 1
    hp 60
    attack 18
    defense 2          // no XP field: XP comes from danger (floor1.md §5)
    col 2 6
    drops {
        item "Boar Hide" chance=600
    }
}

encounter-table "West Field" {
    group "Frenzy Boar" count=1 weight=60
    group "Frenzy Boar" count=2 weight=20
    group "Dire Wolf" count=1 weight=20
}

item "Anneal Blade" {
    kind "weapon"
    rarity "rare"
    attack 32
    per-plus 5
    max-plus 8
    durability 120
}

upgrade "+4" {
    needs "Hollow Amber" 2
    needs "Kobold Iron" 2
    base-success 500
}
```

### Facts

```kdl
fact "boss-pattern" {
    args "boss" "phase"
    value "pattern"
    secrecy 300
    news 900
    decay-per-day 5
    price 120
    lie-allowed #false
    track-if "always"
}
```

### Cognition

```kdl
curve "risk-acceptance" {
    point -300 1000
    point 0 800
    point 200 100
    point 400 0
}

consideration "zone-risk-fits-boldness" {
    input "believed-zone-danger-minus-risk-tolerance"
    curve "risk-acceptance"
    weight 900
}

consideration "can-slot-smithing" {
    input "can-slot" arg="smithing"      // inputs may take one typed argument
    curve "boolean-gate"
    weight 0
}

career "smith" {
    slot "smithing"                      // filled on adoption (agents.md §3)
    goal "practice-craft" weight=900
    goal "earn-col" weight=500 purpose="materials"
    consider "can-slot-smithing" gate=#true
    consider "slot-switch-cost-smithing"
    consider "known-smith-scarcity"
    consider "friends-who-are-frontliners"
}

goal "upgrade-weapon" {
    params "plus"
    complete "weapon-plus-at-least"
    abandon-after-failures 3
    abandon-if "no-smith-known-days" 3
    methods "commission-known-smith" "self-upgrade" "buy-upgraded-weapon"
}

method "commission-known-smith" for="upgrade-weapon" {
    consider "knows-a-smith" gate=#true
    consider "can-afford-upgrade"
    consider "trust-in-best-smith"
    consider "distance-to-best-smith"
    min-minutes 240

    step "earn-col" kind="subgoal" amount=(sel)"upgrade-price-estimate"
    step "travel" to=(sel)"best-known-smith-location"
    step "propose" to=(sel)"best-known-smith" what="commission"
    step "attend" commitment=(sel)"pending-commission"
}
```

`(sel)` and `(cond)` are KDL type annotations marking a value as a selector or
condition name to be resolved against the Rust registry.

### Social and chronicle

```kdl
rel-rule "commitment-broken-toward-me" {
    trust -150
    affinity -60
    memory #true
    scale-by "trust" curve="loyalty-loss-scale"   // loyal people lose trust more slowly
}

drift "witnessed-party-death" {
    trait "boldness" -80
}

chronicle "death" {
    significance 900
    template "{p0} died in {loc} fighting {monster}."
}

chronicle "career-change" {
    significance 500
    template "{p0} became a {career} ({reasons})."
}
```

Optional armor preparation is authored as ordinary Level Up and Clear Boss
methods: travel through `known-armor-vendor-location`, then the shared buy act
with an armor argument. `armor-upgrade-available` gates known, affordable,
strictly better owned-defense choices; `armor-defense-gain` scores the gain.
Their curves, considerations and methods use pack-local content IDs and add
no verbs or controller-specific equipment path.

### The battle pack beside the world pack

How a fight goes is not world content. Bodies, wounds, weapons, abilities,
statuses, doctrines and species are the battle pack's (compiled by
`a2-cardinal build-battle`; grammar in `docs/BATTLE.md`), and the words fights are
told in are the narration pack's. The world pack names monsters, weapons, armor and
draughts; the battle pack says what each of them is in a fight, by declaring which
world entry it mirrors, in the same file:

```kdl
species "dire-wolf" body="quadruped" doctrine="mob" mirrors-monster="Dire Wolf" { ... }
equipment "anneal-blade" slot="main-hand" integrity=120 mirrors-item="Anneal Blade" { ... }
item "herbal-draught" ability="drink-draught" mirrors-item="Herbal Draught"
```

`a2-cardinal check-bridge content content` fails unless every world
monster, weapon, armor and healing consumable has exactly one counterpart, every
`mirrors` names something the world pack defines, and the battle pack has a
`bridge` block (who a player is in battle terms, how level, skills, fatigue and
durability carry over, and which fights are worth keeping). `worldlab` and the
MCP server run the same check before starting a world.

The earlier `strike` table (verbs per weapon, monster and boss pattern for the
battle log) is gone: those words are the narration pack's. Removing it changed
the compiled world pack, so `PACK_FORMAT` is 6.

## 3. The verb set (MVP)

Each verb is declared once and drives: the heuristic planner (as an operator),
the human text client (as a command), the MCP server (as a tool, including its
description), validation in `apply`, the resolver, and chronicle templates.

```kdl
verb "hunt" {
    kind "action"
    actor "player-or-party"
    at kinds="field" "labyrinth"
    duration-minutes 60 240             // chosen by the actor within range
    fatigue-per-hour 100
    plan-requires "believes-location-exists" "zone-within-risk"
    requires "at-location" "not-broken-weapon-or-accept"
    resolver "hunt"
    learns "zone-danger" "zone-material" "location-exists"
    chronicle "death" "level-milestone" "discovery" "saved"
    describe "Fight monsters in your current field or labyrinth zone for a while. Earns XP, col and materials. You can die."
}
```

### Actions (time-consuming; exactly one per turn)

| Verb | Duration | Where | Resolver does |
|---|---|---|---|
| `travel(to)` | edge minutes | along a known route | moves; field edges roll encounters |
| `rest(hours)` | 1–6 h | safe town | fatigue/HP recovery; inn fee once per stay (a rest started within 12 h of a paid one is free) |
| `hunt(hours)` | 1–4 h | field, labyrinth | encounters, loot, XP, deaths, observations |
| `explore` | 2 h | field, labyrinth | fewer encounters + discovery rolls |
| `hang-out(session)` | to session end | tavern | gossip session (bulk) |
| `upgrade(item, plus)` | 60 min | safe town, Smithing | success roll, proficiency, provenance; may be bound to a commission |
| `repair(item)` | 20 min | safe town, Smithing | durability restore (own or a customer's item in custody) |
| `write-guide(facts)` | 60 min | safe town | creates a guide item from own beliefs |
| `copy-guide(item)` | 30 min | safe town | duplicates a guide |
| `fight-boss` | until resolved (≤ 3 h) | boss room, raid or party | boss resolver |
| `wait(until)` | ≤ 6 h; woken early by a counterparty's arrival, a message, or a window opening | anywhere | nothing |

### Acts (instant; any number per turn)

| Act | Effect |
|---|---|
| `buy(vendor, item, qty)` / `sell(vendor, item, qty)` | system vendor trade (co-located) |
| `take-quest(quest)` / `turn-in(quest)` | system quest giver (co-located) |
| `equip(item)` / `use(kind)` / `read(guide)` | equip/read use unique item IDs; use consumes one owned stackable consumable by item-kind ID |
| `set-skill-slot(slot, skill)` | resets the replaced skill's proficiency |
| `set-policy(policy)` | reflex thresholds and tavern behavior ([protocol.md §8](protocol.md#8-reflexes-and-policy)) |
| `npc-service(vendor, upgrade \| repair, item)` | the system NPC smith in Tolbana: fixed fee, 60% of base upgrade success; expensive repair |
| `tell(to, facts)` | send beliefs (friends anywhere, others co-located); may be false |
| `propose(to, proposal)` | exchange · commission · pay · meet · escort · party-invite · friend · raid-sign-up |
| `announce-raid(boss, at, window)` | establishes an organizer's meeting and sign-up commitment; the announcement spreads as ordinary beliefs |
| `reply(proposal, accept / refuse)` | creates or declines a commitment |
| `withdraw(commitment)` | early exit from an obligation |
| `leave-party` | |

Eleven actions and sixteen acts. `attend` (used in methods) is a step macro over `travel` + `wait`, not a verb ([agents.md §6](agents.md#6-methods-htn-lite)). The MCP tool list is generated from this table
([protocol.md](protocol.md)).

## 4. The Rust function registry

```rust
pub struct Registry {
    pub inputs:     &'static [(&'static str, InputFn)],      // view -> i32
    pub selectors:  &'static [(&'static str, SelectorFn)],   // view -> Option<Binding>
    pub conditions: &'static [(&'static str, CondFn)],       // view -> bool
    pub requires:   &'static [(&'static str, RequireFn)],    // world, player, args -> Result<(), Failure>
    pub resolvers:  &'static [(&'static str, ResolverFn)],   // world, episode -> Outcome
    pub truths:     &'static [(&'static str, TruthFn)],      // world, key -> Option<i32>
}
```

The pack stores **names**; at load time the simulation resolves each name to a
function pointer by binary search over the sorted registry and fails fast if any
is missing. That keeps registry order out of the fingerprint and lets code and
content evolve independently.

The names themselves, with the method operators, their arguments and the
intention step limit, are listed once in `a2_content::registry`. The simulation
implements that list and Cardinal validates against it, so Cardinal's library
needs no simulation code outside its tests.

## 5. Identity: `ids.lock`

```kdl
// generated by cardinal; dense IDs follow source order
location "Town of Beginnings" 0
location "West Field" 1
location "horunka" 2
monster "Frenzy Boar" 0
verb "travel" 0
verb "rest" 1
```

- Every build assigns contiguous IDs from zero per category in deterministic
  source order: sorted base file names, then declarations in each file, then
  overlay additions. Value patches preserve the target declaration's position.
- `ids.lock` is a generated record of the current pack. It is committed for
  review, but does not constrain assignment; stale rows disappear on rebuild.
- Delete unused definitions directly. Required references still fail validation.
  Retirement properties are rejected by normal compilation. The previous
  append-only assignment and retirement enforcement remain in an explicitly
  legacy test path while this requirement is disabled.
- IDs may be renumbered after additions, deletions or source reordering.
  Snapshots and chronicles require the exact matching content fingerprint;
  loading an old run against a changed pack is an error. Runtime player and
  item slots remain stable within a run so recorded history retains its links.

### Generated player names

`population` requires one `given-names` list and one `family-names` list:

```kdl
population {
    // Other required population fields precede these lists.
    given-names "Haruto" "Yui" "Rin"
    family-names "Sato" "Takahashi"
}
```

Cardinal generates the Cartesian set in family-major, given-minor authored
order, stores it in the ordinary name table, and rejects empty or duplicate
components, duplicate complete names and name ID capacity overflow. The set
must contain at least as many names as spawned players. Full-name declarations
are rejected by normal compilation. Floor 1 authors 40 given names and 25
family names, producing 1,000 candidates without special canonical identities.
At spawn, the existing keyed `Names` random stream shuffles the candidates and
selects without replacement; equal seeds reproduce names, and different seeds
can select different combinations. Naming uses no simulation RNG stream used
for other behavior and adds no per-agent state.

Item definitions also require one authored `rarity`: `poor`, `common`,
`uncommon`, `rare`, `epic` or `legendary`. Rarity is descriptive content used by
presentation; combat and economy continue to use the item's authored stats
and prices.

## 6. Validation (every error is one line, `file:line: message`)

- Every reference resolves (locations, items, monsters, facts, curves, goals,
  methods, considerations, verbs, chronicle kinds, registry names).
- Curves have ascending x and at least two points.
- When automatic gossip is enabled, shared scoring requires active
  `gossip-worth-by-price` and
  `gossip-stake-by-relevance` curves. Each starts at zero and has nonnegative,
  nondecreasing bonuses; their inputs are col and permille relevance respectively.
- Every goal has ≥ 1 method; every method's steps reference valid verbs, goals,
  selectors and conditions; subgoal depth ≤ 1.
- Every verb has a resolver (actions) or an apply handler (acts), a `describe`
  string, and every chronicle kind it can emit has a template.
- Fact kinds whose truth is not `none` have a registered truth function.
- An active relationship rule with `memory=true` has an active same-name
  memory kind; a missing or retired kind is a file:line validation error.
- The location graph is connected from the start town; the boss room is
  reachable; every labyrinth tier is reachable only through the previous one.
- Encounter tables are non-empty; level bands overlap sensibly with monster
  levels (warning, not error).
- Beta-pack facts are well-typed; at least one is deliberately false (warning
  if none — the design depends on it).
- Population distributions have valid ranges; generated distinct names ≥ population size.
- A positive hourly hunt-fatigue cost is no greater than the smaller of the
  emergency threshold and attack-penalty onset. This guarantees a fully
  recovered player can prepare at least one hunting hour. Zero cost is valid.
- Storylets declare a `kind`; every role is reachable from the anchor through an
  indexed relation; offer storylets reference only view-level predicates (never
  truth); at most 4 roles.

## 7. The compiled pack

```rust
pub struct Content {
    pub meta: PackMeta,                  // name, version, source file hashes
    pub locations: Vec<LocationDef>,     // index = LocationId
    pub edges: Vec<EdgeDef>,
    pub monsters: Vec<MonsterDef>,
    pub encounter_tables: Vec<EncounterTable>,
    pub bosses: Vec<BossDef>,
    pub items: Vec<ItemKindDef>,
    pub upgrades: Vec<UpgradeDef>,
    pub quests: Vec<QuestDef>,
    pub skills: Vec<SkillDef>,
    pub facts: Vec<FactKindDef>,
    pub traits: Vec<TraitDef>,
    pub drift: Vec<DriftRule>,
    pub careers: Vec<CareerDef>,
    pub goals: Vec<GoalDef>,
    pub methods: Vec<MethodDef>,
    pub considerations: Vec<ConsiderationDef>,
    pub curves: Vec<Curve>,
    pub verbs: Vec<VerbDef>,
    pub rel_rules: Vec<RelRule>,
    pub commitment_kinds: Vec<CommitmentKindDef>,
    pub chronicle_kinds: Vec<ChronicleKindDef>,
    pub population: PopulationDef,
    pub beta_pack: Vec<(FactKey, i32, Permille)>,
    pub names: Vec<String>,
    pub registry_refs: RegistryRefs,     // names used, by category
}
```

- Serialized with `postcard`; **fingerprint = blake3(pack bytes)**.
- Native tools compile in-process from KDL; the WASM build embeds the pack
  bytes (`include_bytes!`).
- The fingerprint is recorded in every run's `meta.json` and checked on load.

The `PACK_FORMAT` at that change was **4** (it is 6 now). Every `ItemKindDef` now includes a required
`ItemRarity` enum. Format-3 and older packs are rejected before decoding and
must be rebuilt; KDL items must author their rarity. Name generation and the
disabled content tombstone requirement also change source fingerprints and
can renumber pack-local IDs. Old run artifacts require their original pack.
The required typed balance coefficients introduced previously remain required,
including positive upgrade-skill, conflicting-evidence and misinformation
trust divisors; there are no silent defaults.

## 8. Overlays (A/B experiments)

An overlay is a KDL file applied after the base content:

```kdl
// experiments/hard-forest.kdl
patch monster "Dire Wolf" { attack 26 }
patch fact "location-exists" { secrecy 400 }
patch curve "risk-acceptance" { point 200 50 }
```

- Overlays may change values and add entities; they may not delete.
- The fingerprint covers base + overlays, so runs are never confused.
- `worldlab batch --overlay experiments/hard-forest.kdl --seeds 1..20` vs. the
  baseline is the standard way to test a rule change.

## 9. When to design a real DSL

Not in the MVP. Revisit (Phase 4) if any of these become true:

- Methods routinely need logic that a list of steps plus selectors cannot
  express, and the registry grows a function per method.
- Authors need expressions in content (`price * 1.2 if broker`) often enough
  that registry functions become trivial wrappers.
- Narrative recognition (Phase 3) needs pattern queries over the chronicle.

At that point the KDL definitions are the corpus that tells us what the language
must express.
