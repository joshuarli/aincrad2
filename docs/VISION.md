# Vision

## The thesis

aincrad2 is an offline single-player JRPG set in a simulated persistent MMO
realm of 10,000 distinct people: the human and 9,999 autonomous adventurers.
The fictional MMO is a death game: the logout button is gone, dying in the
game is dying for real, and the only way out is to clear all one hundred floors
of Aincrad. There is no actual multiplayer product or live service.

Almost every person in it is a **simulated player**, not an NPC. A simulated
player is the same kind of entity as the human: same rules, same verbs, same
one life. Each one:

- acts on **beliefs** that can be incomplete, stale or wrong;
- pursues **goals** that last days or weeks, through **plans** it commits to;
- makes **commitments** to other players and keeps or breaks them;
- has **relationships** with memory of specific things that happened;
- specializes, because skill slots and comparative advantage force it to;
- can die, permanently, leaving consequences behind.

Roles such as "the blacksmith", "the information broker", "the coward who never
left town" or "the frontliner everyone resents" are never declared by content.
They are outcomes of a simulated life.

> **Simulate causes, not desired outcomes.**

The world must make sense without the protagonist. The human is mechanically a
participant, not the center.

## Why reactive simulations feel flat

Many systems (combat, guilds, trade, crafting, crime, bosses) can still produce
lives that read like `worked, fought, traded, fought, rested`: locally sensible
reactive choices look like Brownian motion at scale. aincrad2 therefore starts
with the **agent model**, not the feature list: persistent intentions, a hard
split between what is true and what an agent believes, explicit commitments, and
relationships with memory. Features are added only when they create consequences
for those.

## Design principles

1. **Depth over breadth, aggressively.** A tiny world whose systems interact
   beats a big one whose systems coexist. Floor 1 must produce societies worth
   reading before the floors above it are calibrated; their content may be written
   ahead (D80).
2. **Every system earns its place.** One primitive with five downstream
   consequences beats five isolated mechanics. No meter that kills, no bathroom
   schedules, no decorative skills. Food, a home and a craft are in the world
   because each creates demand for at least two things that were already there;
   nobody starves, and a piece that ends up feeding nothing is deleted.
3. **Truth and belief are separate, mechanically.** Agents plan against beliefs;
   the world resolves against truth. The gap between them is where the
   information game, misinformation, scouting and betrayal live. Decision code
   cannot see the world; it receives a subjective view.
4. **One verb, one resolver.** Each simulation verb is defined once. A high-level
   gameplay action composes ordinary legal turns through the same resolvers.
   Human and automated playtest controllers use one subjective player contract;
   no presentation-owned rules or protagonist exceptions.
5. **Determinism is foundational.** `code version + content fingerprint + seed +
   input log` reproduces the run exactly; native runs agree with each other. This makes design
   experimental (A/B over many seeds) and makes storage cheap (see 6).
6. **Determinism is the compression algorithm.** Don't log every micro-decision;
   regenerate it. Keep a compact chronicle of significant events with reason
   codes always, and reconstruct full decision traces on demand by replaying from
   a snapshot.
7. **Fidelity never depends on the camera.** Coarse vs. detailed resolution may
   depend on simulation state (e.g. where the human's avatar stands), never on
   what anyone is looking at. Watching must not change history.
8. **Separated concerns.**
   - *Simulation*: what objectively happens. Authoritative.
   - *Gameplay*: high-level intentions, available actions, bounded advancement,
     interruption and subjective results. Composes existing simulation verbs.
   - *Presentation*: eventual mobile UI consumes the gameplay contract; deferred.
   - *Dramaturgy*: which true events deserve emphasis. Recognizes, never
     manufactures.
9. **Emergence is not quality.** The world needs editorial pressure: scarcity,
   topology, incentives, pacing, and recognition of what is interesting. We do
   not simulate everything and hope.
10. **LLMs are never the canonical decision engine** for simulated players. They
    may participate as *external players* whose actions are recorded inputs, and
    may later realize dialogue from facts. The world never depends on an opaque
    model deciding what happened.
11. **No grind. Every fight is hard-fought and worth it.** Progress comes from a
    small number of dangerous, decisive fights, from discovery, from trade and
    from knowledge, never from repetition. Weak monsters give nothing; hunting
    grounds run dry; every win pays out in something that matters; outcomes are
    decided by preparation and knowledge more than dice. The player may
    compress waiting through bounded plans and standing policies. When the
    session advances, everyone acts independently; when it pauses, no wall-clock
    time elapses in the realm. These rules bind simulated players too.
12. **Authored content attaches to history as storylets.** Quests, recognizable
    story beats and system events are storylets: authored situations matched
    against what actually happened, casting their roles from the simulation.
    They recognize or offer; only the game system itself may intervene, and only
    through its own actors ([STORYLETS.md](STORYLETS.md)).
13. **Balance fidelity with scalability.** Keep the authoritative state and the
    detail needed for decisions exact, and retain causal anchors for consequential
    events. Repeated low-value history may become summaries with the loss made
    explicit; an aggregate is never presented as an exact individual event.
    Retention follows deterministic domain rules and simulation time, never the
    camera, wall clock or machine load. Judge each policy by its measured cost and
    by the quality of the lives it preserves.

## Layers

```
          content (KDL) ──► Cardinal compiler ──► content pack
                                                       │
                                                       ▼
                               deterministic Rust simulation (sim)
                                │              │               │
                     native tools       deterministic session       controller protocol
                 (worldlab, batch,          │                    (heuristic / external)
                   traces, tests)          ▼
                                headless gameplay contract
                                           │
                           CLI / autonomous E2E controllers
                                           │
                                  mobile UI (deferred)
```

## What "working" means

The north star is:

> A tiny deterministic world with a hundred simulated players produces histories
> so coherent, varied and causally rich that reading random player biographies
> is compelling before presentation exists. The second north star is a compelling complete
> playthrough through the same headless gameplay contract a future mobile UI
> will consume.

A biography that reads

```
logged in with two friends · hunted boars · friend died in the forest on day 4 ·
became cautious · switched to smithing · upgraded the raid leader's sword to +4 ·
was paid late, then not at all · refused the second raid · sold his notes on
the kobold tiers to a broker · survived the first clear without ever entering
the labyrinth
```

is success. A biography that reads `hunted, sold, rested, hunted, sold` is
failure, however many systems produced it.

## The experience we are ultimately building

You arrive in Tolbana. Two parties are recruiting because members died
yesterday. A smith is paying unusually well for kobold steel because the raid
leader commissioned a +5 sword. A broker sells a guide to the boss room, and a
man who was on the last attempt swears the boss switches to a Talwar at low health.
Someone else, who was there too, says that is the story that got three people killed. The sword the
raid leader carries was forged by a player you partied with on day two, who has
since stopped answering messages.

Nobody scripted any of that. It happened. The JRPG gives you the freedom to
become part of it.

The product runs a local deterministic session with one authoritative world.
The player makes a small number of high-level daily choices and consequential
expedition decisions. Travel and routine combat are automated under explicit
plans and doctrines; dangerous dungeon choices, social commitments and outcomes
remain meaningful. The player can pause, save and resume without world time
passing in their absence. Companions are independent people, not collectible
property. The whole game is playable offline with no service or LLM.

Headless player actions, subjective projections and E2E policy controllers are
the product development surface. A future mobile UI is only presentation over
that contract. No UI implementation is in scope until the headless game is
qualified and the owner explicitly authorizes it. The prior server-backed
Tolbana MVP is historical evidence, not a second product; obsolete implementation
is to be removed. The existing world-history HTML export remains a supported
opt-in personal viewing tool over saved runs, outside the headless hot path.
