# Storylets

A **storylet** is a small piece of authored content that becomes available when
the world is in a matching state, and that **casts** its roles from whoever and
whatever matches. Classic quality-based narrative (StoryNexus / Fallen London)
matches against a bag of player "qualities"; Wildermyth casts authored events
onto procedurally generated characters by their traits and relationships.

aincrad2 can go further than either, because what storylets match against is not
a set of designer-maintained flags but an actually simulated society: beliefs,
relationships with memories, commitments, careers, and a chronicle of what
happened and why. So a storylet here is a **query over relational, temporal,
belief-aware history that returns casts**, not a predicate that returns true.

```
storylet "old-friends-opposed"  →  { a: Rika, b: Sora }   (cast from the world, not authored)
```

Storylets are how authored content (quests, recognizable story beats, system
events, and eventually dialogue) attaches to emergent history without rewriting
it.

## 1. Where they sit

```
            SIMULATION (truth, beliefs, relationships, commitments, chronicle)
             │                         │                              │
             │ agent's own view        │ truth + chronicle (read)     │ truth (read)
             ▼                         ▼                              ▼
   OFFER storylets             OBSERVE storylets              EVENT storylets
   (social acts by a player)   (recognition of story shapes)  (the game system acts)
             │                         │                              │
   Acts: propose / tell        story log (never seen          game-layer effects only:
   → real commitments          by agents)                     spawns, system quests
             │                         │                              │
             └───────────────► DIRECTOR (relevance & pacing for the human)
                                        │
                                REALIZATION (dialogue, rumor, news, quest UI)
```

Three kinds, and the DSL makes authors pick one, because they have different
powers and different risks.

| Kind | Evaluated against | May do | Must never |
|---|---|---|---|
| **offer** | one player's `AgentView` only: beliefs, perception, own state, own relationship edges and memories | produce acts that player could perform anyway (`propose`, `tell`, `announce-raid`) | read truth or the chronicle; target the human specially |
| **observe** | truth and the chronicle (read-only) | write a match to the story log; feed worldlab, biographies, the director | influence any agent's decisions |
| **event** | truth | cause effects through **game-layer actors only** (spawn a monster, open a system quest, start a field boss) | edit any player's beliefs, relationships, goals or inventory directly |

### Offer storylets — quests as real commitments

"Quests" between players are offer storylets. A smith short on kobold iron, who
believes a hunter in the same tavern goes to the labyrinth, and who trusts that
hunter enough, may *ask*:

```
smith-needs-material { smith: Reina, helper: Haru, material: Kobold Iron }
  → act: propose Exchange { give: 180 col, want: 3 kobold iron, at: Tolbana, window: 2 days }
```

If Haru accepts, it is an ordinary `Commitment`: keeping it, breaking it, or
being unable to fulfil it has the usual consequences for trust, reputation and
biographies. The quest UI in Phase 3 is a view of commitments that came from
storylets.

Offer storylets are evaluated **from the actor's point of view**, so they
cannot leak truth: Reina asks because she *believes* Haru goes to the labyrinth,
which may be wrong. And they are **the same for every player**:

- heuristic agents consider them as candidate acts during step 5 of the decision
  procedure (they replace the hand-written social-policy rules in
  [agents.md §10](mvp/agents.md#10-social-policy-opportunistic-acts));
- external players (the human, MCP agents) receive the offers that match *their*
  view as suggestions in the observation ("you could ask Taro to escort you to
  Tolbana for 100 col") — a UI affordance over the same rules;
- every proposal or tell made through a storylet carries its `StoryletId`, so
  the recipient's client can realize it with authored flavor ("Reina glances at
  the empty rack behind her…").

### Observe storylets — recognizing story shapes

Significance is quantitative ("this affected 57 people"); storylets are
semantic ("this completes a betrayal"). An observe storylet recognizes a pattern
in what actually happened:

```
saved-then-betrayed { a: Haru, b: Ren }
  a saved b · later b broke a commitment to a · later a refused b citing it
```

Matches go to a **story log** (Tier 2, beside the chronicle) that no `AgentView`
can read, so recognition can never feed back into behavior. They power:

- **worldlab detectors** — the MVP emergence checklist is a set of observe
  storylets, so it is computed, not eyeballed;
- **biography beats** — "the betrayal", "the rise", "the reconciliation";
- later, the **director**, which chooses which recognized stories the human
  should hear about, and through whom.

### Event storylets — Cardinal acts

In the fiction, Aincrad is run by the Cardinal system, which spawns monsters,
opens quests and stages events. Event storylets are exactly that: authored
causal interventions by the **game** layer, triggered by world state — a field
boss when the frontline stalls, a rare Flowering Nepent bloom, a seasonal event
boss, a quest giver who appears once a floor is cleared. They are legitimate
authored causes, explicitly marked as such, and they act only through the
game's own actors, so a player's life is still only ever changed by things
that happen to them in the world.

## 2. Anatomy

```kdl
storylet "smith-needs-material" kind="offer" {
    actor "smith" {
        require "self-occupation-is" "smith"
    }
    role "material" from=(sel)"commission-material-shortfall"
    role "helper" from=(sel)"present-players" {
        require "believes-sources" item="material"
        require "trust-at-least" min=200
    }
    act "propose" to="helper" {
        proposal "exchange" give=(sel)"fair-price-for" want="material" qty=(sel)"shortfall-qty"
        window-days 2
    }
    consider "urgency-of-commission"
    consider "greed-discount"
    cooldown days=2 per="smith"
    present "smith-asks-for-material"
}
```

| Part | Meaning |
|---|---|
| `kind` | `offer`, `observe` or `event` — required |
| **anchor** | where matching starts: `actor` (offer: the deciding player), `on "<chronicle-kind>"` (observe/event: a new chronicle event), or `tick "daily"` (event) |
| `role` | a slot to cast, filled `from` a selector over the anchor's neighborhood (present players, relationship edges, party members, the event's actors, a commitment's participants) |
| `require` | predicates over bound roles: registry functions, never free expressions |
| temporal predicates | `within`, `before`, `after`, `held-for` over chronicle events between bound roles (§4) — **observe and event storylets only**; an offer storylet's sense of the past is the actor's own memories and beliefs |
| `act` / `effect` / `record` | what a match does (by kind: acts / game-layer effects / story-log entry) |
| `consider` | considerations that score an offer as a candidate act (same machinery as methods) |
| `weight` | base salience for observe matches (feeds significance and the director) |
| `cooldown` | per storylet, per cast or per role; offer/event cooldowns live in `World` (hashed), observe cooldowns in the story log |
| `present` | realization key for clients; no prose lives in the storylet itself |

## 3. Matching: event-anchored and bounded

The research framing ("an incremental relational/temporal query engine for
drama") is right about the shape and dangerous about the scope. We do not build
a general Datalog engine. Matching is:

- **Anchored.** Every storylet starts from one anchor: the deciding player, a
  just-written chronicle event, or a daily tick. No storylet scans the world.
- **Expanded through indexes.** Roles are bound by walking from the anchor
  through indexed relations only. For offer storylets these are view-level:
  perceived co-located players, the actor's own relationship edges and friend
  list, party members, the actor's commitments, and the actor's beliefs. Observe
  and event storylets may also use the actors of a chronicle event and
  per-player chronicle indexes. Cardinal rejects a storylet whose role can't be
  reached from the anchor (no cross products), and an offer storylet that uses a
  truth- or chronicle-level predicate.
- **Bounded and fair.** At most 4 roles. Each `from` selector yields at most
  16 candidates. Crowded candidate lists are sampled uniformly using the
  `Storylet` stream keyed by run seed, deciding actor and simulation time, then
  sorted by ID for deterministic expansion. Low IDs receive no selection
  advantage. In the MVP, expansion returns at most 64 opportunities per
  storylet to heuristic and external controllers. This structural cap is not
  a promise to score every possible cast or a configurable `max-matches=1`
  rule. The heuristic scores the returned opportunity set and chooses acts
  within the shared 32-act turn limit, after reserving room for planned work.
- **Typed.** Roles have types (player, location, item kind, commitment…);
  predicates are registry functions with typed parameters, checked by Cardinal.

Cost model: offer storylets run only at decision points and only those whose
`actor` requirements pass (a few per player); observe storylets run only when a
chronicle event of their `on` kind is written. Both are budgeted in
`worldlab bench` like any other cognition.

## 4. Time and history

Temporal predicates read the chronicle, which is indexed per actor:

| Predicate | Meaning |
|---|---|
| `within days=N "kind" by=X toward=Y` | a chronicle event of `kind` with those actors in the last N days |
| `before "k1" "k2"` / `after` | ordering of two events between bound roles |
| `held-for days=N "band" from=X to=Y` | a relationship has stayed in a band (e.g. trust ≥ 600) for N days |

`held-for` cannot be answered from current state, and we will not store
relationship history. Instead, relationships emit compact **band-crossing**
chronicle events (trust/affinity crossing configured thresholds, e.g. "became
close", "trust collapsed"), which the chronicle needs anyway for biographies.
"Held for 30 days" then means "the last crossing into the band was ≥ 30 days ago
and nothing crossed out since". Bands are coarse (4–5 per dimension), so this
adds only a few events per relationship per run.

## 5. The director and realization (Phase 3)

Recognition and casting answer "what is true and interesting". The **director**
answers "what should this human experience now", scoring matches by relevance to
the human (they know a role; they were there; they hold an item involved),
recency, novelty and pacing, and choosing a channel:

- **through a character** — the director never creates a `tell`. It chooses
  which *simulation-produced* conversations around the human to present: gossip
  the tavern resolver actually exchanged, messages actually sent, tells the human
  actually received. Rumors are real rumors, possibly wrong, and the director
  only decides which of them the camera lingers on;
- **through the world** — news board, the Monument of Life, item descriptions;
- **through the interface** — journal entries, music cues.

Realization turns `(storylet, cast, speaker)` into text with templates keyed by
`present`, the speaker's traits and their relationship to the listener. Prose
is never stored as truth. The director may favor the human in **what is
surfaced**; it never changes **what happens**.

## 6. What we take from prior work, and what we don't

| Source | Take | Leave |
|---|---|---|
| StoryNexus / QBN | small modules gated by state; authoring scales by addition, not by branching | flat string-keyed qualities; designer-maintained flags as the world model |
| Wildermyth | relational casting of authored events onto generated characters | — |
| Caves of Qud | cheap synthetic **pre-history**, generated and rationalized rather than simulated | — (see §7) |
| `storylets-rs` | the clean qualities → requirements → results skeleton | the dependency itself (string-keyed, thread-local RNG) |
| Storylet Studio (per the research notes; not yet evaluated first-hand) | source → compiler → bundle, static validation, coverage tooling, conformance corpus | adopting a foreign runtime; Cardinal already does compile/validate/fingerprint, and storylets become another Cardinal category |

## 7. Pre-history: the beta

The death game starts on day 0, so there are no centuries to generate — but
there is one stretch of history the players bring with them: **the closed
beta**. A Qud-style generator (Phase 2) can synthesize a cheap, impressionistic
beta: who partied together, beta rivalries, beta legends, routes and boss
knowledge — some of it stale by launch. It seeds the beta testers' relationships
and innate beliefs (today's hand-written "beta pack"), and gives observe
storylets history to recognize from the first hour ("former beta rivals in the
same raid").

## 8. Guardrails

1. Offer storylets read only the actor's view and output only acts the actor
   could submit by hand. `apply` validates `via`: a `propose` or `tell` naming a
   storylet must match that storylet against the sender's current view, or it
   fails with `InvalidParams` (no borrowing authored flavor for arbitrary
   messages).
2. Observe storylets are write-only into the story log; nothing in the
   simulation reads it.
3. Event storylets act only through game-layer actors, declare their effects,
   draw randomness from the `Storylet` RNG stream, and are listed in the
   chronicle as authored causes.
4. No storylet names a specific player, and none treats the human differently.
   Relevance to the human exists only in the director.
5. Storylets carry no prose; `present` keys point to realization templates.
6. Cooldowns are keyed by the exact cast (storylet ID plus the role IDs in role
   order), never by a hash of it.

## 9. Roadmap

| When | What |
|---|---|
| **MVP M5** | offer storylets replace the social-policy rules (asks for materials, escort requests, info sales, party invites, raid recruitment); proposals carry `StoryletId` |
| **MVP M9** | observe storylets implement the emergence checklist and biography beats; `worldlab stories` lists matches |
| **Phase 1** | the observer shows story threads (observe matches) over the living floor |
| **Phase 2** | event storylets (Cardinal events: field bosses, rare spawns, floor-clear quests); band-crossing chronicle events; synthetic beta pre-history |
| **Phase 3** | the director, realization templates, the quest journal (commitments from storylets), dialogue |
| **Phase 4** | if KDL definitions strain, a dedicated storylet syntax (`a2-storylet-compiler`) designed from the corpus — the strongest candidate for the project's first real DSL |
