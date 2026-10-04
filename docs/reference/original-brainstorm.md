# Execution / Review Prompt: Cleanroom Simulated-MMO JRPG

You are reviewing and helping plan a new game/simulation project.

The project is inspired by an existing experimental codebase, `joshuarli/aincrad`, but the intention is **not to incrementally refactor that project**. We are seriously considering a **cleanroom implementation from scratch**, using the old project as research, evidence, and a source of lessons.

Your task is to critically review the complete plan below, identify weaknesses, propose better abstractions where appropriate, and help turn it into an executable engineering program.

Do not assume any existing architectural decision is sacred merely because it existed in the previous implementation.

The overriding goal is to build an unusually deep JRPG in which most apparent “NPCs” are actually autonomous simulated players participating in the same underlying game world as the human player.

---

# 0. Core Thesis

The game should feel like:

> A single-player JRPG taking place inside a simulated MMORPG populated by hundreds or thousands of autonomous players.

These simulated players are not conventional NPCs.

They should:

- pursue persistent personal goals;
- acquire incomplete and sometimes incorrect information;
- develop strategies;
- specialize economically and militarily;
- form parties;
- make promises;
- trade;
- craft;
- explore;
- discover secrets;
- spread rumors;
- form guilds;
- develop friendships and grudges;
- compete for scarce opportunities;
- cooperate;
- betray;
- accumulate reputation;
- develop careers;
- change strategies when the world changes;
- create organizations;
- alter the economy;
- discover dungeons;
- develop knowledge asymmetries;
- produce historically significant objects;
- die;
- leave persistent consequences behind.

The human player is mechanically another participant in that world.

The simulation should not exist merely to produce ambient flavor around the protagonist.

The world should continue making sense independently of the protagonist.

---

# 1. The Fundamental Design Distinction: Players, Not NPCs

Do not design entities primarily around conventional RPG NPC roles such as:

- blacksmith;
- shopkeeper;
- quest giver;
- guild master;
- healer;
- rival;
- dungeon guide.

Those roles should ideally emerge from player histories, skills, resources, commitments, and circumstances.

For example, avoid modeling:

```text
BlacksmithNPC {
    shop_inventory
    dialogue_tree
    quest
}
```

Prefer something conceptually closer to:

```text
Player {
    traits
    beliefs
    knowledge
    goals
    commitments
    relationships
    skills
    possessions
    current_plan
    history
    reputation
}
```

A player might become a famous blacksmith because:

1. they happened to invest heavily in smithing;
2. they obtained access to valuable ore;
3. they developed relationships with adventurers;
4. they became known for unusually high-quality equipment;
5. demand reinforced further specialization;
6. their guild began depending on them;
7. information about their work spread socially.

The simulation should generate the blacksmith.

The content system should not simply declare:

```text
legendary_blacksmith = true
```

The central philosophy is:

> Simulate causes, not desired outcomes.

---

# 2. Why the Previous Aincrad Prototype Is Being Reconsidered

The existing Aincrad experiment contains several strong ideas that should be studied carefully:

- deterministic simulation;
- a single causal world state;
- autonomous simulated players;
- local rather than globally omniscient information;
- emergent guilds and relationships;
- a compiled content system called Cardinal;
- direct-indexed compact content;
- native high-performance simulation;
- a presentation-free simulation mode;
- event logging;
- significance classification;
- player life-story inspection;
- deterministic seeds;
- population-scale regression tests;
- clean separation between simulation and presentation.

The current project already demonstrated that it is feasible to simulate roughly MMO-scale populations efficiently.

However, the old simulation feels **flat**.

The likely problem is not simply insufficient numbers of mechanics.

The deeper problem appears to be that agents predominantly make **local reactive decisions** without enough persistent long-horizon structure.

A simulation can contain:

- combat;
- guilds;
- hunger;
- trade;
- parties;
- marriage;
- crafting;
- crime;
- bosses;
- procedural dungeons;

and still feel flat if agents mostly behave like:

```text
hungry -> eat
poor -> earn money
weak -> train
lonely -> socialize
strong -> progress
```

This can generate a large amount of activity while producing very little biography.

Ten thousand agents making locally sensible decisions can still produce something resembling Brownian motion.

The cleanroom implementation should therefore begin by reconsidering the **agent cognition model itself**, not by porting subsystem after subsystem.

---

# 3. Explicitly Rejected Direction: 100 Floors First

The original project used the Sword Art Online-style 100-floor structure.

That created an enormous content obligation.

It encouraged breadth rather than depth.

This new project should **not begin by attempting to simulate or author 100 floors**.

The first simulation world should be deliberately small.

A reasonable initial world might contain approximately:

```text
1 primary town
1 frontier settlement
1 surrounding wilderness region
1 mine or resource zone
1 dangerous forest
2–3 dungeons
1 difficult endgame objective
~200–500 simulated players initially
```

These numbers are examples rather than fixed requirements.

The important principle is:

> Build a very small world whose systems interact deeply.

Before increasing geographic scope, answer:

> Can we simulate six months in this tiny world and get a society worth examining?

Only scale content after the simulation consistently generates interesting histories.

---

# 4. Rendering / Platform Direction

Do **not** target actual GBA hardware.

Earlier exploration considered GBA because of:

- tiny resolution;
- fast iteration;
- simple rendering;
- strong constraints;
- excellent reverse-engineering ecosystems such as Pokémon disassemblies.

However, actual GBA hardware would unnecessarily constrain:

- memory;
- compute;
- distribution;
- content size;
- simulation complexity;
- save formats;
- audio;
- tooling.

The preferred platform is now:

> Browser + WebGPU + Rust/WASM simulation.

WebGPU should be treated as a first-class platform from early development.

Do not artificially constrain the renderer to Canvas2D or old hardware merely for nostalgia.

High-performance rendering from the beginning is considered reasonable and not particularly expensive relative to the complexity of the simulation work.

The desired broad architecture is:

```text
       authoring languages / DSLs / content compilers
                         |
                         v
                 compiled content pack
                         |
                         v
              deterministic Rust simulation
                         |
             +-----------+------------+
             |                        |
             v                        v
     native simulation tools      WASM runtime
                                      |
                                      v
                                WebGPU client
```

Simulation code must remain independent from rendering.

The browser should not determine agent behavior.

The renderer should not mutate simulation state directly.

The simulation should not care how a sword swing looks.

---

# 5. Core Architecture Principle

Maintain three strongly separated concerns:

```text
SIMULATION
What objectively happens.

PRESENTATION
What the player can see/hear/interact with.

DRAMATURGY
Which true events should receive narrative emphasis.
```

The simulation is authoritative.

The presentation consumes projections of simulation state.

The dramaturgical layer may decide that some true event is narratively important, but must generally not rewrite causality in order to manufacture drama.

For example:

Alice leaving a guild should be caused by simulated incentives, relationships, conflicts, or goals.

The narrative layer may then decide:

> Alice spent 80 days with this guild, was trusted by the leader, possessed rare knowledge, and defected to their main rival. This is significant.

It can surface that through:

- dialogue;
- rumors;
- town chatter;
- news;
- UI;
- musical cues;
- reactions from affected people.

But it should not normally create the defection merely because “a betrayal scene would be dramatic.”

This distinction is essential.

---

# 6. Sequence 1 — Build the Simulation Kernel

The first implementation milestone should contain as little “game” as possible.

Build the deterministic world kernel.

Required primitives should include:

## Time

Define simulation time cleanly.

Potential conceptual scales:

```text
combat-scale:
seconds / turns

activity-scale:
minutes / hours

planning-scale:
days

strategic-scale:
weeks / months
```

Do not require all systems to update at identical frequencies.

## Stable entity identity

Everything persistent should use stable typed identifiers.

Potential examples:

```text
PlayerId
ItemId
LocationId
PartyId
GuildId
CommitmentId
KnowledgeId
RecipeId
DungeonId
ResourceNodeId
EventId
```

Avoid string names as runtime identity.

## Deterministic random number generation

The simulation must guarantee, as far as reasonably practical:

```text
seed + inputs + content fingerprint
    ->
identical world history
```

This is a foundational engineering constraint.

Random draws should be explicit.

Ordering should be deterministic.

Parallelism should not change results.

## World state

There should ideally be one authoritative simulation world containing all causal mutable state.

Avoid invisible global mutable state.

Avoid wall-clock-dependent simulation behavior.

## Event history

World changes should produce structured events sufficient to reconstruct important causal histories.

Avoid relying on human-readable log messages as canonical data.

Potential examples:

```text
PlayerEnteredLocation
PlayerObservedFact
KnowledgeTransferred
TradeCompleted
CommitmentCreated
CommitmentBroken
RelationshipChanged
ItemCrafted
ItemTransferred
PlayerKilled
GuildFounded
GuildJoined
GuildLeft
DungeonDiscovered
BossDefeated
```

Do not over-event-source trivial arithmetic if it creates untenable overhead.

But persistent socially meaningful transitions should be inspectable.

## Serialization

Simulation state should be serializable early.

The system should support:

- save/load;
- deterministic replays where useful;
- snapshots;
- offline analysis;
- experiment comparison.

---

# 7. Sequence 2 — Replace Reactive Agents With Persistent Agents

This is the most important architectural sequence.

Do not begin by recreating every old Aincrad mechanic.

First build an agent model capable of persistent trajectories.

A useful conceptual starting point is BDI-like:

```text
Traits
Beliefs
Goals
Intentions
```

Do not blindly implement academic BDI.

Use it as a conceptual model.

---

# 8. Agent Layer A — Traits

Traits change slowly or not at all.

Possible dimensions:

```text
risk tolerance
ambition
curiosity
patience
sociability
loyalty
competitiveness
generosity
greed
aggression
caution
status seeking
novelty seeking
independence
```

Traits should affect:

- which goals emerge;
- acceptable risk;
- trust formation;
- planning horizon;
- information sharing;
- willingness to cooperate;
- willingness to defect;
- preferred occupations;
- strategic behavior.

Avoid using personality merely as cosmetic flavor.

Traits should have downstream mechanical consequences.

---

# 9. Agent Layer B — Beliefs

Agents should not have direct access to complete world state.

They should act from subjective beliefs.

Examples:

```text
Dungeon X probably contains rare ore.
Alice is a good fighter.
Bob is unreliable.
The northern route is dangerous.
Iron prices will probably rise.
This monster is weak to fire.
Guild Red is planning a boss attempt.
```

Beliefs can be:

- correct;
- wrong;
- incomplete;
- stale;
- uncertain;
- inferred;
- hearsay;
- directly observed.

A conceptual representation might include:

```text
Belief {
    proposition
    confidence
    source
    provenance
    timestamp
}
```

Do not commit to this literal structure without considering memory/performance implications.

The essential property is that agents reason from imperfect knowledge.

---

# 10. Agent Layer C — Goals

Goals should persist longer than individual actions.

Examples:

```text
obtain better equipment
become a master smith
become wealthy
join a prestigious guild
protect another player
discover an unknown dungeon
clear a dungeon
become known as an explorer
learn a rare recipe
repay a debt
avenge another player
gain political influence
build a successful merchant operation
reach a dangerous frontier area
```

Goals should have:

- origin;
- priority;
- estimated feasibility;
- progress;
- dependencies;
- completion condition;
- abandonment conditions.

Goals may conflict.

An agent might want:

```text
protect friend
and
join boss raid
and
avoid high risk
```

The interesting behavior may emerge from resolving those conflicts.

---

# 11. Agent Layer D — Intentions / Plans

Agents should commit to plans.

Examples:

```text
save 1,200 gold
commission armor
recruit healer
meet party tomorrow
travel to mine
gather ore
return to town
sell ore
```

The critical difference from simple utility selection is:

> intentions persist even when another action becomes momentarily attractive.

This creates continuity.

Plans should be interruptible.

The world can invalidate assumptions.

Examples:

- the smith dies;
- the dungeon closes;
- ore becomes scarce;
- a friend changes guild;
- a route becomes dangerous;
- a promised party member fails to appear.

When this happens, agents should **replan**.

This is where histories begin to form.

---

# 12. Sequence 3 — Introduce Multi-Timescale Decision Making

Do not run one giant planner every simulation frame.

Separate decisions by timescale.

Example:

```text
very short horizon:
combat decisions
reactive movement
immediate danger

hour-scale:
continue current task
travel
work
trade
rest

day-scale:
choose activity
organize expedition
seek training
seek trade
socialize
pursue medium-term plan

week-scale:
career strategy
guild alignment
major goal changes
economic specialization
social strategy
```

Benefits:

- better performance;
- greater behavioral coherence;
- easier debugging;
- less agent thrashing;
- more understandable plans.

An agent should not reconsider its entire identity because it moved one tile.

---

# 13. Sequence 4 — Make Commitments First-Class

This may be one of the most important simulation abstractions.

Represent promises, agreements, and obligations explicitly.

Potential examples:

```text
meet another player
join tomorrow's dungeon run
deliver materials
craft an item
repay money
protect a party member
work for a guild
teach a skill
share information
sell an item later
join a raid
```

Conceptual structure:

```text
Commitment {
    participants
    objective
    creation_time
    expected_time
    location
    obligations
    completion_state
}
```

Again, do not treat this exact schema as mandatory.

The important point is that social expectations should exist mechanically.

Example emergent chain:

```text
Alice promises Bob and Carol she will join a mine expedition.

Alice does not arrive.

Bob loses trust in Alice.

Carol attempts the expedition anyway.

Bob tells David that Alice is unreliable.

Alice later tries to recruit Bob for a dangerous raid.

Bob refuses partly because of the remembered broken commitment.
```

Nothing in this chain requires handcrafted narrative scripting.

The commitment system provides the causal substrate.

---

# 14. Sequence 5 — Rich Relationships

Avoid collapsing relationships into one number such as:

```text
friendship = 0.73
```

Consider several dimensions.

Potential dimensions:

```text
familiarity
trust
affection
respect
fear
resentment
grievance
obligation
dependency
admiration
rivalry
```

Not every dimension must exist.

The objective is to capture materially distinct social states.

Also retain a small set of significant memories.

Example:

```text
Bob remembers:
- Alice abandoned expedition
- Alice saved Bob from ambush
- Alice owes Bob 400 gold
```

Memories can:

- decay;
- consolidate;
- become socially transmitted;
- affect beliefs;
- affect planning;
- affect trust.

Avoid infinite unbounded episodic memory.

Prefer a compact mechanically meaningful representation.

---

# 15. Sequence 6 — Knowledge as a First-Class Economy

Information may become one of the project's defining systems.

Agents should possess different knowledge.

Example objective truth:

```text
Dungeon 12 contains Moonsteel.
```

Different subjective states:

```text
Alice:
directly observed Moonsteel.

Bob:
heard from Alice.
confidence 0.75.

Carol:
heard secondhand that "something rare" exists there.

David:
believes the Moonsteel is in a different dungeon.

Erin:
has never heard of the place.
```

Information should propagate socially.

Potential mechanics:

- confidence;
- provenance;
- trust in source;
- deliberate secrecy;
- guild-only knowledge;
- rumor distortion;
- outdated knowledge;
- direct verification;
- maps;
- route familiarity;
- strategy knowledge;
- monster weaknesses;
- crafting recipes;
- resource locations;
- boss mechanics;
- market intelligence.

This opens space for:

- scouting;
- intelligence networks;
- explorers;
- guide sellers;
- espionage;
- deception;
- speculation;
- exclusive guild knowledge;
- reputation for reliable information.

Talking to other players becomes mechanically useful.

---

# 16. Sequence 7 — Strong Specialization

Social simulation becomes much more interesting when agents actually need each other.

Do not allow everyone to remain equally competent at everything.

Potential specialization vectors:

- combat roles;
- crafting;
- mining;
- gathering;
- exploration;
- trading;
- logistics;
- navigation;
- leadership;
- medicine;
- alchemy;
- information gathering;
- rare recipes;
- geographic expertise.

Comparative advantage should produce dependency.

Example:

```text
explorer
  discovers mine

miner
  extracts ore

merchant
  transports / sells ore

smith
  turns ore into weapon

fighter
  uses weapon to defeat boss

guild
  coordinates and finances the chain
```

If the best smith dies, that should potentially matter.

If only one guild knows where a resource is, that should matter.

If an explorer defects, knowledge distribution should change.

---

# 17. Sequence 8 — Build a Material Economy With Actual Production

Do not stop at generic barter.

The world should contain resource transformation.

Potential structure:

```text
natural resource
  ->
extraction
  ->
processing
  ->
craft
  ->
equipment / consumable
  ->
combat / exploration capability
  ->
access to more dangerous resources
```

Important properties:

- scarcity;
- transport cost;
- information asymmetry;
- specialization;
- changing demand;
- limited production capacity;
- bottlenecks;
- persistent inventory;
- durability or consumption where useful.

A legendary weapon should ideally have a causal supply-chain history.

Example:

```text
hidden mine discovered
-> route shared with guild
-> Moonsteel extracted
-> rare smith recipe acquired
-> guild financed commission
-> weapon crafted
-> weapon used in major boss battle
-> original owner died
-> weapon changed hands
```

That history is more interesting than simply tagging the item:

```text
rarity = legendary
```

---

# 18. Sequence 9 — Item Provenance

Important objects should accumulate persistent identity.

Potential provenance-bearing entities:

- weapons;
- armor;
- accessories;
- maps;
- recipes;
- books;
- guild artifacts.

A weapon may eventually expose a history like:

```text
Hollowfang

Forged by Reina
Owned by 4 players
Killed 271 monsters
Used during the Ash King expedition
Recovered after Toma's death
Currently carried by Akari
```

This is procedural lore created through actual history.

The simulation should produce history first.

Narrative realization can later summarize it.

---

# 19. Sequence 10 — Danger, Combat, Injury, and Death

Combat should not initially be the entire game.

It is one pressure system among several.

However, it must create consequential risk.

Possible outcomes:

- injury;
- equipment loss;
- resource consumption;
- missed commitments;
- permanent death, depending on final game design;
- reputation changes;
- knowledge acquisition;
- dungeon progression;
- guild consequences.

Combat tactics and long-horizon strategic planning should remain separate layers.

Agent-level strategic questions:

```text
Should I attempt this dungeon?
Should I recruit more people?
Should I buy better armor first?
Do I trust this guide?
Should we retreat?
```

Combat-level questions:

```text
Which target?
Which ability?
Defend?
Heal?
Retreat?
```

Do not use the tactical engine as the strategic planner.

---

# 20. Sequence 11 — Organizations

Organizations should emerge where possible rather than being created simply because genre convention demands them.

However, once they exist, they should become persistent institutions.

Potential organizational state:

```text
members
leadership
roles
treasury
shared property
shared information
policies
goals
reputation
alliances
rivalries
recruitment standards
resource access
knowledge access
```

A guild can then become something like a higher-level strategic agent.

This creates two levels of incentives:

```text
individual incentives
vs.
organization incentives
```

Examples:

- player wants money;
- guild wants scarce material preserved.

- player wants safe exploration;
- guild wants first-clear prestige.

- player likes another guild member;
- guild leadership distrusts them.

Organizations should create actual constraints and opportunities.

Avoid guilds being merely chat tags with shared combat bonuses.

---

# 21. Sequence 12 — Small World, Maximum Connectivity

Do not add geography merely to increase content count.

Every new system or location should create downstream interactions.

A mechanic should ideally affect several other systems.

Example:

```text
new ore deposit
    ->
exploration incentive
    ->
information asymmetry
    ->
mining specialization
    ->
trade
    ->
smithing
    ->
better combat equipment
    ->
guild competition
    ->
territorial conflict
    ->
reputation
    ->
new relationships
```

This is preferable to ten isolated features.

Use the old Aincrad principle:

> Depth over breadth.

But enforce it even more aggressively.

---

# 22. Sequence 13 — Build `worldlab` Before the Real Game

The first major executable should not be the JRPG client.

Build a simulation laboratory.

Working name:

```text
worldlab
```

It should be able to:

```text
run simulations
pause
resume
step
inspect state
inspect histories
query causal chains
compare seeds
compare rule versions
dump statistics
inspect individuals
inspect organizations
inspect markets
inspect knowledge propagation
inspect items
```

Possible commands:

```text
worldlab run --seed 392 --players 500 --days 180

worldlab society-summary run.world

worldlab player 281 run.world

worldlab player-history 281 run.world

worldlab guild 12 run.world

worldlab guild-history 12 run.world

worldlab item 772 run.world

worldlab item-history 772 run.world

worldlab market iron run.world

worldlab knowledge "moonsteel-location" run.world

worldlab relationship 81 144 run.world
```

Exact command syntax is not important.

The capability is.

---

# 23. Sequence 14 — Causal Explainability

A central requirement:

> Important outcomes must be inspectably causal.

If an agent leaves a guild, the tooling should help answer why.

If a market collapses, the tooling should help answer why.

If a player becomes famous, the tooling should help answer why.

Avoid systems that produce opaque emergent behavior that cannot be reconstructed.

The user should ultimately be able to inspect something like:

```text
Why did Alice leave Guild Red?

- Alice's trust in leader fell after broken promise.
- Alice's friend Bob joined Guild Blue.
- Guild Blue offered access to Moonsteel.
- Alice's current goal requires advanced smithing material.
- Alice's loyalty trait delayed defection for 8 days.
- After second conflict, Guild Blue utility exceeded Guild Red threshold.
```

The exact implementation need not literally store natural-language explanations.

But internal causal evidence should exist.

This requirement is valuable for:

- debugging;
- balancing;
- storytelling;
- narrative surfacing;
- player comprehensibility.

---

# 24. Sequence 15 — Qualitative Simulation Benchmarks

Do not judge the simulation solely through throughput or aggregate statistics.

Population statistics remain important.

Examples:

- deaths;
- trade volume;
- guild counts;
- wealth distribution;
- item throughput;
- specialization distribution.

But the core acceptance tests are qualitative.

After a six-month run, ask:

- Do recognizable specialists emerge?
- Are players pursuing coherent multi-week trajectories?
- Do plans survive across time rather than constantly thrash?
- Do players replan after disruptions?
- Do relationships reflect actual historical causes?
- Do promises matter?
- Does reputation matter?
- Does private information create advantage?
- Does information propagate?
- Can misinformation exist?
- Do organizations accumulate meaningful history?
- Can one important player materially affect a local economy?
- Does losing a specialist matter?
- Do objects accumulate meaningful provenance?
- Can different seeds produce clearly different societies?
- Can important outcomes be causally explained?
- Does the simulation generate biographies we want to keep reading?

A very important milestone:

> Randomly sample five simulated players after six months.

Read their histories.

If they all feel interchangeable, the simulation is not ready.

---

# 25. Sequence 16 — Differential Experimentation

Determinism should make simulation development scientific.

Support experiments like:

```text
100 identical seeds
rule set A vs. rule set B
```

Compare:

- economic concentration;
- guild stability;
- deaths;
- specialization;
- social network structure;
- progression;
- information diffusion;
- player goal completion;
- market volatility.

This should become a standard engineering workflow.

A rule should not be trusted merely because one run looks compelling.

---

# 26. Sequence 17 — Preserve Determinism Aggressively

The old Aincrad architecture treated determinism as foundational.

Retain that philosophy.

Desired property:

```text
same:
    code version
    content version
    seed
    player inputs

=> same result
```

Consequences:

- deterministic RNG;
- explicit ordering;
- stable IDs;
- no hidden wall-clock reads;
- no nondeterministic hash iteration affecting simulation;
- deterministic tie-breaking;
- deterministic worker result merging;
- carefully isolated concurrency.

Parallelism is allowed.

Nondeterministic simulation behavior is not.

---

# 27. Sequence 18 — Performance Philosophy

Performance is a design feature.

The ability to run:

- many players;
- many seeds;
- long simulations;
- batch experiments;
- rapid headless iteration;

directly improves game design.

Optimize architecture so that expensive logic operates at appropriate temporal frequencies.

Do not prematurely micro-optimize everything.

But preserve:

- compact data;
- contiguous memory where useful;
- stable typed IDs;
- direct indexing;
- low allocation rates on hot loops;
- native headless execution;
- profiling from early development.

Rust remains an excellent fit.

---

# 28. Sequence 19 — Rust / WASM Boundary

The simulation should compile both:

```text
native
and
wasm
```

Native build:

- world simulation;
- benchmarks;
- batch experiments;
- tests;
- content validation;
- analysis.

WASM build:

- live browser game;
- player commands;
- state projection;
- WebGPU client integration.

Avoid making the browser build the canonical implementation.

The canonical simulation should remain usable without a browser.

---

# 29. Sequence 20 — WebGPU Viewer

Do not wait until the entire simulation is complete before building visualization.

Once a small stable kernel exists, build a WebGPU simulation viewer.

Initially it is a debugging and observation tool.

Potential capabilities:

- pan/zoom/free camera;
- see players moving through world;
- click any player;
- inspect traits;
- inspect current goal;
- inspect current intention;
- inspect known facts;
- inspect relationships;
- inspect commitments;
- inspect inventory;
- inspect reputation;
- inspect recent events;
- visualize routes;
- visualize trade;
- visualize knowledge propagation;
- visualize guild membership;
- accelerate time;
- pause;
- step;
- inspect history.

Useful overlays:

```text
economic flow
knowledge flow
social graph
danger
resource extraction
guild influence
agent intentions
population density
market prices
```

This viewer should eventually evolve into the actual game client rather than being discarded.

---

# 30. Sequence 21 — Human Player Insertion

Only after simulated agents are convincing should one simulated actor become human-controlled.

The human player should interact with the same underlying rules whenever practical.

The player should not inhabit a fundamentally different universe from AI participants.

For example:

- if AI players need information, the human should too;
- if AI players need to find parties, the human should too;
- if AI players need resources, the human should too;
- if AI players earn reputation, the human should too;
- if AI players make commitments, the human should too.

The UI may obviously give the human affordances AI agents do not require.

But avoid protagonist-exclusive causality unless deliberately designed.

---

# 31. Sequence 22 — JRPG Layer

Only after the simulation produces compelling histories should the project fully become a JRPG.

The JRPG layer includes:

- movement;
- exploration;
- battle presentation;
- dialogue;
- inventories;
- menus;
- music;
- animation;
- character presentation;
- camera;
- scene composition;
- dramatic pacing.

The world simulation must survive independently beneath it.

---

# 32. Sequence 23 — Quests as Simulated Requests

Avoid making most quests disconnected handcrafted task objects.

Prefer quests to emerge from agent goals, needs, commitments, and incomplete information.

Example:

```text
Mira needs Moonsteel.

Mira knows that Kaito once found Moonsteel.

Kaito died.

Kaito's old party knows approximately where the mine is.

A rival guild currently controls the area.

Mira can craft a sword if someone brings three ingots.
```

The simulation contains:

```text
need
belief
social knowledge
request
agreement
reward
```

The presentation layer can represent that as:

```text
Quest:
Obtain 3 Moonsteel Ingots for Mira
```

The quest UI is a view of underlying causality.

This is substantially more interesting than:

```text
quest_184:
collect 3 ore
```

---

# 33. Sequence 24 — Procedural History Over Procedural Geography

Do not assume the solution to replayability is infinite procedural terrain.

A modest authored or semi-procedural geography may be better.

The more promising procedural dimensions are:

```text
history
relationships
knowledge
reputation
economic structure
social structure
organizations
object provenance
culture
politics
competition
```

One dungeon can remain interesting across many seeds if:

- different people discover it;
- different information networks reveal it;
- different guilds contest it;
- different resources make it valuable;
- different people die there;
- different famous weapons emerge from it.

Meaning comes from history, not merely geometry.

---

# 34. Sequence 25 — Narrative Recognition / Dramaturgy

Once the simulation produces deep history, add a system that recognizes narratively interesting patterns.

It should generally **recognize**, not manufacture.

Examples:

```text
longtime member defects to rival guild

weak player unexpectedly becomes elite

famous weapon changes hands after owner's death

economy becomes dependent on one artisan

two long-term rivals cooperate against major threat

secret spreads beyond original social cluster

guild collapses after leader dies

former friends become enemies

an obscure explorer's discovery transforms the economy
```

The system may assign significance based on:

- rarity;
- consequence;
- duration;
- social importance;
- number of affected people;
- reversals;
- relationship strength;
- prior history.

This is conceptually an evolution of the old Aincrad `world-summary` / significance model.

The old system already demonstrated a useful seed of this idea.

The new version should make it much more powerful.

---

# 35. Sequence 26 — Narrative Realization

Separate:

```text
event recognition
from
text realization
```

Example canonical simulation fact:

```text
Alice left Guild Red
after 93 days
and joined Guild Blue
while carrying rare crafting knowledge.
```

Possible realizations:

- town gossip;
- news board;
- dialogue;
- guild member reaction;
- journal entry;
- notification;
- ambient conversation.

Do not store narrative prose as the authoritative world state.

---

# 36. Sequence 27 — LLM Policy

Do not use LLMs as the canonical agent decision engine.

Reasons:

- nondeterminism;
- latency;
- cost;
- lack of inspectability;
- scalability problems;
- difficulty reproducing behavior;
- inability to run huge batch experiments;
- weak causal guarantees.

The simulation should determine:

- beliefs;
- goals;
- plans;
- relationships;
- trades;
- combat decisions;
- commitments;
- organization membership.

LLMs could potentially be used later for non-authoritative presentation tasks such as:

```text
simulation fact graph
    ->
dialogue realization
```

Even there, carefully consider consistency and offline operation.

The underlying world must not depend on an opaque external model deciding what happened.

---

# 37. Sequence 28 — Content Compiler / DSL Direction

The project should remain strongly systems/compiler oriented.

One appealing aspect of the old Aincrad project was Cardinal: authored content compiled into validated direct-indexed runtime tables.

The new project should likely preserve this philosophy but should not blindly preserve Cardinal's exact INI syntax.

Explore purpose-built declarative languages / DSLs for:

- world content;
- items;
- monsters;
- encounters;
- locations;
- resources;
- crafting;
- recipes;
- agent archetypes;
- cultural tendencies;
- narrative recognition;
- dialogue realization;
- animation;
- audio;
- music.

A useful principle:

> Build DSLs where they improve authoring leverage, validation, determinism, iteration, or static analysis.

Do not build DSLs merely because custom languages are aesthetically attractive.

Potential archetype syntax:

```text
archetype treasure_hunter {
    drives {
        discovery = 1.5
        wealth = 0.8
    }

    values {
        rare_items = 2.0
        unknown_locations = 1.7
    }

    share_information when trust > 0.65
}
```

Potential narrative recognition syntax:

```text
legend named_weapon {
    when {
        weapon.kill_count >= 50
        weapon.owners >= 3
        significance >= rare
    }

    epithet = choose(
        "the {material} {weapon}",
        "{owner}'s {weapon}",
        "{weapon} of {location}"
    )
}
```

Crucially, that second rule should not create a famous weapon.

It should recognize that one has become famous.

---

# 38. Sequence 29 — Audio DSL / Generative Audio

An eventual stretch direction is an audio/music DSL.

Potential goals:

- procedural leitmotifs;
- location themes;
- guild motifs;
- battle layers;
- tension transitions;
- synthesized retro/JRPG timbres;
- deterministic music variation.

Do not make this an early simulation milestone.

But architect content/tooling with the expectation that audio generation may eventually be compiler-driven too.

---

# 39. Sequence 30 — Cleanroom Repository Structure

A possible starting repository:

```text
crates/
    sim/
    content/
    analysis/
    worldlab/
    wasm/

web/
    src/
        render/
        ui/
        debug/
        game/

content/

docs/

experiments/
```

Do not prematurely create dozens of microcrates.

Conceptual boundaries matter.

Physical package boundaries should only exist where they improve:

- compile times;
- dependency hygiene;
- ownership;
- testability;
- feature isolation.

Potential eventual modules inside the simulation:

```text
world
agent
belief
goal
planning
commitment
relationship
knowledge
economy
item
craft
location
travel
combat
party
organization
event
history
rng
```

---

# 40. Sequence 31 — Data-Oriented Considerations

Because large populations are expected, evaluate data representation carefully.

Questions:

- Should all player state live in one struct?
- Should hot-state and cold-state be split?
- Which information deserves sparse storage?
- Which relationships are dense enough for arrays?
- Which histories should be compressed?
- How large can per-agent beliefs become?
- Can relationship edges remain sparse?
- How should significant memories be bounded?
- How frequently should long-term plans be evaluated?
- Which state belongs in SoA versus AoS representations?
- Which indexes should be derived each tick/day?
- Which caches can remain non-authoritative?

Do not optimize prematurely, but design the cognitive model with rough memory budgets in mind.

1,000 agents with 1 KB each is trivial.

10,000 agents with 100 KB each is not.

Beliefs and histories are likely to become the dangerous state-growth areas.

---

# 41. Sequence 32 — Agent Planning Research Questions

Before implementation, compare several planning strategies.

Candidates worth evaluating:

## Utility AI

Advantages:

- fast;
- continuous;
- easy to tune.

Weakness:

- can produce reactive thrashing without persistence.

## Goal-Oriented Action Planning / GOAP

Advantages:

- explicit goals and plans;
- inspectable.

Weaknesses:

- potentially expensive;
- world-state combinatorics;
- often too discrete.

## Hierarchical Task Networks

Advantages:

- highly controllable;
- performant;
- plans can be interpretable.

Weakness:

- authoring burden;
- risks overly scripted behavior.

## BDI-inspired planning

Advantages:

- naturally represents belief, desire, intention;
- persistent plans;
- subjective world model.

Weakness:

- requires custom policy design.

## Hybrid system

Likely direction:

```text
traits
  ->
goal generation
  ->
goal prioritization
  ->
hierarchical plan / strategy
  ->
utility-based local execution
```

Review whether this is the right decomposition.

One strong candidate:

```text
long horizon:
goal + intention architecture

medium horizon:
small hierarchical plans

short horizon:
utility / tactical policy
```

The cleanroom implementation should experiment before committing.

---

# 42. Sequence 33 — Do Not Over-Simulate

The goal is not maximum realism.

A mechanic earns its place if it creates interesting consequences.

Do not model:

- bathroom schedules;
- detailed metabolism;
- thousands of decorative skills;
- arbitrary realism;

unless they strongly connect to other systems.

Retain the old principle:

> Every system must earn its place.

One primitive with five downstream consequences is better than five isolated mechanics.

---

# 43. Sequence 34 — Start With a Vertical Simulation Slice

The first meaningful simulation slice should test the fundamental thesis.

Potential world:

```text
250 simulated players

locations:
    town
    forest
    mine
    dungeon

resources:
    food
    common ore
    rare ore

specializations:
    fighting
    gathering
    mining
    smithing
    trading
    exploration

systems:
    beliefs
    goals
    planning
    relationships
    commitments
    knowledge sharing
    trade
    crafting
    danger
    death
```

Do not initially implement:

- 100 floors;
- elaborate procedural generation;
- dozens of classes;
- full JRPG combat presentation;
- hundreds of monsters;
- sprawling quest content.

Run this slice for simulated months.

Ask whether social and economic structure appears.

---

# 44. Sequence 35 — Suggested Engineering Milestones

## Milestone A — Deterministic World Kernel

Deliver:

- stable IDs;
- RNG;
- world time;
- locations;
- players;
- event log;
- serialization;
- native simulation executable.

Acceptance:

```text
same seed = exact same output
```

---

## Milestone B — Persistent Agent Prototype

Deliver:

- traits;
- beliefs;
- goals;
- intentions;
- simple planning;
- plan execution;
- replanning.

World may contain only a few activities.

Acceptance:

Random agents maintain coherent multi-day trajectories.

---

## Milestone C — Social Commitments

Deliver:

- promises;
- appointments;
- trades;
- debts;
- trust effects;
- meaningful memory.

Acceptance:

Broken commitments alter future decisions.

---

## Milestone D — Knowledge System

Deliver:

- direct observations;
- communicated beliefs;
- provenance;
- confidence;
- source trust.

Acceptance:

Two agents in the same objective world may rationally make different decisions because they know different things.

---

## Milestone E — Production Economy

Deliver:

- resources;
- extraction;
- crafting;
- trade;
- prices or negotiated valuation;
- specializations.

Acceptance:

Persistent comparative advantage appears.

---

## Milestone F — Risk / Exploration

Deliver:

- dangerous zones;
- expeditions;
- combat abstraction;
- injuries/death;
- discoveries.

Acceptance:

Knowledge and preparation materially affect outcomes.

---

## Milestone G — Parties / Organizations

Deliver:

- temporary groups;
- repeated cooperation;
- guild formation;
- shared goals/resources/knowledge.

Acceptance:

Organizations meaningfully alter member behavior and world outcomes.

---

## Milestone H — Worldlab

Deliver:

- querying;
- inspection;
- timelines;
- causal explanation;
- batch experiments.

Acceptance:

Interesting events can be traced to understandable causes.

---

## Milestone I — WebGPU Observer

Deliver:

- WASM simulation;
- WebGPU map;
- visible agents;
- inspector;
- overlays;
- accelerated time.

Acceptance:

Simulation can be visually observed without changing deterministic results.

---

## Milestone J — Human-Controlled Player

Deliver:

- player control;
- movement;
- interaction;
- party participation;
- trade;
- combat;
- knowledge acquisition.

Acceptance:

Human player exists within the same causal economy as simulated players.

---

## Milestone K — Dramaturgy

Deliver:

- significance evaluation;
- narrative event detection;
- story threads;
- dialogue/chatter hooks.

Acceptance:

The game consistently surfaces meaningful simulated developments.

---

## Milestone L — JRPG Vertical Slice

Deliver:

- polished WebGPU rendering;
- battle presentation;
- UI;
- dialogue;
- music;
- progression;
- one substantial scenario.

Acceptance:

The experience works as a compelling game rather than merely an interesting simulation.

---

# 45. Sequence 36 — Hard Acceptance Criterion Before Scaling

Before adding substantially more content, run many seeds.

Sample players.

Inspect histories.

The project should not proceed to massive world expansion until the answer to this is yes:

> Are simulated lives individually interesting?

A useful practical gate:

For ten random seeds:

1. simulate six months;
2. sample five random surviving players each;
3. inspect fifty biographies;
4. evaluate whether their trajectories are:
   - distinct;
   - causally coherent;
   - affected by relationships;
   - affected by knowledge;
   - affected by material conditions;
   - persistent across time.

If they read like:

```text
worked
fought
traded
fought
rested
traded
```

the architecture has failed.

If they read more like:

```text
became an explorer
discovered mine
befriended miner
joined guild
hid location from rivals
lost friend on expedition
became cautious
sold route information
financed smith
left guild after leadership dispute
```

the architecture is working.

---

# 46. Sequence 37 — Important Historical Reference: Old Aincrad

The previous implementation should be mined for lessons.

Relevant old concepts include:

- deterministic single-writer simulation;
- compact mechanical state;
- pure-ish decision passes;
- deterministic parallelism;
- typed IDs;
- stable content identity;
- append-only discriminants;
- direct indexing;
- build-time content compilation;
- presentation/mechanics split;
- event significance;
- player life stories;
- battle archives;
- local information;
- guild emergence;
- procedural dungeon structure;
- population-scale stability testing;
- high-throughput simulation.

Do not automatically port implementation code.

Ask instead:

```text
What problem did this old mechanism solve?

Does the new architecture still have that problem?

Is the old solution still best?
```

Use the old project as experimental evidence.

---

# 47. Sequence 38 — Relevant Reference: Frontier Lab Tycoon

The project was also influenced by `Manzanita-Research/frontier-lab-tycoon`.

Relevant architectural ideas worth evaluating:

- pure deterministic simulation;
- clear separation of simulation/content/render/UI;
- browser-native presentation;
- explicit command boundary;
- deterministic cross-engine behavior;
- fixed simulation steps;
- renderer reading simulation state;
- aggressive performance testing;
- high-quality browser distribution;
- simulation tools integrated into development.

Do not copy its stack wholesale.

Its simulation scale and game structure are different.

The lesson is that a browser game can maintain disciplined simulation boundaries while still delivering rich presentation.

---

# 48. Sequence 39 — Rendering Philosophy

WebGPU should be treated seriously from the start.

The project does not need to intentionally imitate GBA technical limitations.

Visual direction can still draw aesthetic inspiration from classic JRPGs if desired.

Potential advantages of WebGPU:

- large sprite counts;
- particles;
- GPU-instanced entities;
- large tile maps;
- compute-driven effects;
- lighting;
- high-resolution UI compositing;
- custom shaders;
- efficient debugging overlays;
- procedural visual effects.

The rendering system should be architected for potentially showing:

```text
many simulated entities
+
rich diagnostic visualization
```

Do not make React components per simulated player.

Prefer a data-oriented GPU representation where appropriate.

---

# 49. Sequence 40 — Simulation Resolution

Do not prematurely implement hierarchical simulation resolution unless measurements justify it.

The existing Aincrad experiment suggests that surprisingly large populations may be cheap enough to simulate at reasonably high fidelity.

However, retain the option for:

```text
nearby players:
high-fidelity updates

regional players:
lower-frequency strategic updates

remote players:
daily planning updates
```

Only add this complexity when required.

Do not compromise causality unnecessarily for optimization that may not be needed.

---

# 50. Sequence 41 — Event Significance

Develop a formal notion of event significance.

Possible components:

```text
rarity
consequence magnitude
relationship weight
economic impact
organizational impact
historical duration
reversal / surprise
number of affected players
prestige of participants
persistent world change
```

This can power:

- world summaries;
- player biographies;
- news;
- journals;
- UI notifications;
- dialogue topics;
- music;
- camera emphasis.

The system should help bridge raw simulation and human storytelling.

---

# 51. Sequence 42 — Histories as Game Content

The actual content should increasingly be:

```text
what happened in this seed
```

rather than only:

```text
what designers authored
```

Designers author:

- rules;
- resources;
- monsters;
- locations;
- constraints;
- archetypes;
- strategic possibilities.

Simulation produces:

- heroes;
- disasters;
- famous artisans;
- guild rivalries;
- economic collapses;
- legendary objects;
- betrayals;
- alliances;
- discoveries.

The authored world is the grammar.

The simulation writes the history.

---

# 52. Sequence 43 — Potential Long-Term Cultural Simulation

Do not implement this early.

But leave conceptual room for groups to develop conventions such as:

- accepted dungeon strategies;
- economic norms;
- guild recruitment standards;
- taboo behavior;
- famous routes;
- naming conventions;
- combat doctrines;
- informal player roles.

These should ideally emerge from repeated practices and information diffusion rather than being arbitrary civilization-simulation mechanics.

---

# 53. Sequence 44 — Player Reputation

Reputation should likely be decentralized.

Avoid a single omniscient:

```text
reputation = 82
```

Different groups may know different things.

Possible reputational propositions:

```text
good fighter
reliable party member
dangerous PKer
skilled smith
dishonest merchant
excellent guide
guild loyalist
coward
wealthy
knows hidden areas
```

Reputation spreads through observations and communication.

This connects directly to the knowledge system.

---

# 54. Sequence 45 — Important Design Question: Objective Facts vs. Beliefs

Create a clear conceptual distinction between:

```text
objective world fact
```

and:

```text
agent belief about that fact
```

Example:

Objective:

```text
Dungeon A contains monster M.
```

Agent belief:

```text
Dungeon A probably contains monster N.
```

Do not accidentally leak objective state into agent decisions.

This mistake would destroy information gameplay.

Build APIs that make omniscient access difficult.

---

# 55. Sequence 46 — Planning API Hygiene

Consider architecting the simulation so agent decision code receives a subjective view rather than a full `&World`.

Conceptually:

```text
AgentContext {
    self_state
    beliefs
    visible_state
    remembered_state
    social_state
}
```

Instead of:

```text
fn decide(world: &World)
```

This could mechanically prevent accidental omniscience.

Evaluate performance implications.

---

# 56. Sequence 47 — World Mutation Discipline

Preserve a clear boundary between:

```text
decision
and
mutation
```

A useful pattern:

```text
observe world
    ->
agents produce intents
    ->
intents resolved deterministically
    ->
world mutation applied
```

This makes:

- deterministic parallelism easier;
- conflicts explicit;
- debugging clearer;
- testing easier.

Do not treat this as mandatory if another architecture provides better guarantees, but retain its benefits.

---

# 57. Sequence 48 — Conflict Resolution

Many agents may attempt incompatible actions.

Examples:

- buying same item;
- claiming same resource;
- joining limited party;
- occupying same location;
- accepting same contract.

Resolution must be deterministic.

Prefer mechanics that feel causal rather than arbitrary hidden random selection where possible.

Examples:

- first accepted offer;
- higher bid;
- established priority;
- relationship preference;
- explicit negotiation.

When ties remain, use deterministic ID-based resolution.

---

# 58. Sequence 49 — Testing Strategy

Use several layers.

## Unit tests

Validate individual mechanics.

## Property tests

Validate invariants.

Examples:

```text
money conservation where applicable
item ownership uniqueness
no impossible location state
no duplicate membership
valid commitment lifecycle
```

## Determinism tests

Run same seed repeatedly.

Compare world fingerprints / logs.

## Golden simulations

Keep important seed histories.

Detect unexpected behavioral drift.

## Statistical tests

Run many seeds.

Validate population distributions.

## Qualitative regression tools

Surface representative biographies and histories for human review.

Do not rely entirely on numeric tests.

---

# 59. Sequence 50 — Performance Benchmarks

Establish benchmarks early.

Potential cases:

```text
100 players
500 players
1,000 players
10,000 players

1 day
30 days
1 year

native
wasm
```

Track:

- simulation ticks/sec;
- per-system cost;
- memory/player;
- belief memory;
- relationship edges;
- event log growth;
- serialization size.

Do not allow one new cognitive mechanic to quietly increase simulation cost by 20×.

---

# 60. Sequence 51 — Content Authoring Goals

Content should increasingly describe:

```text
possibilities
constraints
materials
places
rules
```

rather than authored outcomes.

Good content:

```text
Moonsteel exists in volcanic caves.
Moonsteel requires specialized tools.
Weapons made from Moonsteel have unusual properties.
```

Less desirable:

```text
Legendary Smith Reina creates Moonfang on day 30.
```

Allow authored characters where desired, but subject them to ordinary causal rules whenever possible.

---

# 61. Sequence 52 — Narrative / Simulation Boundary

The project should support authored story without abandoning simulation.

Possible model:

```text
authored world facts
+
authored characters
+
authored dramatic constraints
+
simulated outcomes
```

An authored antagonist may exist.

An authored dungeon may exist.

But the world around those fixtures should remain causally simulated.

Avoid turning every important event into emergent randomness merely for ideological purity.

The goal is a good JRPG.

The simulation is the means.

---

# 62. Sequence 53 — Do Not Confuse Emergence With Quality

Emergent systems can create boring outcomes.

The simulation needs editorial pressure.

Use:

- careful rules;
- constrained possibility spaces;
- strong incentives;
- meaningful scarcity;
- good world topology;
- significance recognition;
- deliberate pacing.

The game should not simply simulate everything and hope a story appears.

---

# 63. Sequence 54 — End State

The long-term target is a game where a human might experience something like:

```text
You arrive in town.

A guild is recruiting healers because two members died yesterday.

A merchant is paying unusually high prices for iron because the best local
smith received a large commission.

A group of explorers discovered ruins in the northern forest but refuse
to reveal the exact location.

Someone claims the dungeon boss is weak to fire.

Another player insists that rumor got three people killed.

A famous sword displayed by a guild leader was crafted months ago by a
player you knew.

That smith has since left the guild.

Nobody created these facts as quest script.

They happened.
```

The JRPG should then give the human player the freedom to become part of that causal history.

---

# 64. Review Tasks

After reading this proposal, perform the following review.

## A. Critique the core thesis

Evaluate whether a “simulated MMO inhabited by autonomous players” is sufficiently distinct and mechanically fertile.

Identify failure modes.

## B. Critique the proposed agent architecture

Specifically evaluate:

```text
traits
beliefs
goals
intentions
plans
commitments
relationships
memories
```

Identify:

- redundancy;
- unnecessary complexity;
- missing concepts;
- better abstractions.

## C. Propose the minimal viable cognitive architecture

Design the smallest agent model that can plausibly generate:

- specialization;
- persistent plans;
- relationships;
- collaboration;
- betrayal;
- information asymmetry;
- long-term life trajectories.

Do not optimize for feature count.

## D. Evaluate planning approaches

Compare:

- Utility AI;
- GOAP;
- HTN;
- BDI;
- hybrid approaches.

Recommend an architecture suitable for:

```text
500–10,000 agents
deterministic simulation
Rust
long simulations
high inspectability
```

## E. Review the commitment model

Determine whether explicit commitments are worth first-class representation.

Suggest schemas and lifecycle.

## F. Review belief / knowledge representation

Propose a scalable approach to:

- facts;
- uncertainty;
- provenance;
- gossip;
- source trust;
- forgetting;
- misinformation.

Avoid per-agent unbounded knowledge graphs if possible.

## G. Review relationship representation

Recommend:

- dimensionality;
- memory;
- update rules;
- sparse storage.

## H. Review economy design

Propose the smallest economy capable of generating:

- comparative advantage;
- supply chains;
- specialization;
- scarcity;
- market shifts;
- meaningful economic identities.

## I. Review organization emergence

Determine:

- how parties form;
- how repeated parties become organizations;
- how guilds obtain persistent goals;
- how guild-level and player-level incentives interact.

## J. Review determinism architecture

Identify risks involving:

- parallelism;
- floating point;
- Wasm/native differences;
- collection iteration;
- planning ties;
- serialization.

## K. Review cleanroom sequencing

Identify any milestone that occurs too early or too late.

Reorder if needed.

## L. Review WebGPU timing

The project owner believes implementing high-performance WebGPU rendering from near the start is reasonable.

Evaluate how early the observer/client should appear without distracting from core simulation work.

## M. Propose a six-month technical roadmap

Assume one highly capable systems programmer working intensively with AI coding assistance.

Produce a sequence of concrete engineering milestones.

## N. Design the first simulation experiment

Specify an extremely small world and system set suitable for proving or disproving the architecture.

## O. Define success metrics

Propose both quantitative and qualitative metrics.

## P. Identify architecture traps

Especially look for:

- agent-state explosion;
- belief-state explosion;
- planning CPU cost;
- unbounded history growth;
- simulation systems that don't interact;
- false emergence;
- deterministic concurrency issues;
- excessive abstraction;
- DSL overengineering;
- premature game-engine work.

## Q. Identify what should explicitly NOT be built yet

Be aggressive.

The intent is to avoid another broad-but-flat simulation.

---

# 65. Requested Output From Reviewer

Return the review in this order:

```text
1. Executive judgment
2. Biggest strengths
3. Biggest risks
4. Fundamental architecture changes you recommend
5. Minimal agent model
6. Suggested planning architecture
7. Knowledge/belief architecture
8. Relationship/commitment architecture
9. Economy architecture
10. Organization architecture
11. Determinism/performance architecture
12. Revised implementation sequence
13. First simulation vertical slice
14. Worldlab requirements
15. WebGPU integration plan
16. Quantitative benchmarks
17. Qualitative benchmarks
18. Six-month roadmap
19. Explicit non-goals
20. Questions that must be resolved before implementation
```

Be critical.

Do not simply affirm the proposal.

If an apparently central idea is misguided, say so and propose a concrete replacement.

The highest-value outcome is discovering architectural mistakes **before** implementation.

---

# 66. Final North Star

The project succeeds when:

> A tiny deterministic world populated by a few hundred simulated players produces histories so coherent, varied, and causally rich that reading random player biographies is compelling before a conventional JRPG game layer even exists.

Only after that foundation works should the project scale into a larger world, richer WebGPU presentation, deeper handcrafted content, and a full JRPG.

The simulation is not background decoration.

It is the source of the world's history.