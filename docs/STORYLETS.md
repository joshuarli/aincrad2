# Storylets

A **storylet** is a small piece of authored content that becomes available when the world is in a matching state,
and that **casts** its roles from whoever and whatever matches. What it matches against is a simulated society
(beliefs, relationships with memories, commitments, careers, the chronicle), so a storylet is a query over
relational, belief-aware history that returns casts, not a flag.

```
storylet "commission-upgrade"  →  { actor: Reina, counterparty: Haru }   (cast from the world, not authored)
```

Storylets attach authored content (quests between players, recognisable story beats) to emergent history without
rewriting it. Offer storylets are world-pack content (`content/rules/world/storylets.kdl`) matched in
`crates/sim/src/storylet.rs`; this document owns them. Observe storylets are patterns in the separate story pack
(`content/rules/story/`), recognized by `a2-story`; their notation, runtime and corpus are in
[STORY.md](STORY.md). Battle narration has storylets of its own ([BATTLE.md](BATTLE.md#5-narration-battle-storylets)).

## 1. Where they sit

Three kinds, because they have different powers and risks.

| Kind | Evaluated against | May do | Must never |
|---|---|---|---|
| **offer** | one player's view (`Observation`) only: beliefs, perception, own state, own relationship edges and memories | produce acts that player could perform anyway (`propose`, `tell`, `announce-raid`) | read truth or the chronicle; target the human specially |
| **observe** | the chronicle (read-only) | produce a match in the story log; feed worldlab, biographies and the history's cards | influence any agent's decisions |
| **event** (not built) | truth | cause effects through **game-layer actors only** (spawn a monster, open a system quest, start a field boss) | edit any player's beliefs, relationships, goals or inventory directly |

The world compiler accepts only offers (`kind "offer"`) and refuses an observe storylet in a world file; observe
patterns compile into the story pack. Event storylets would be authored interventions by the game layer (a field
boss when the frontline stalls, a rare spawn, a quest giver who appears once a floor is cleared); the compiler
rejects any storylet kind but `offer` in the world pack.

**Offer storylets are quests as real commitments.** A smith short on kobold iron who believes a hunter in the same
tavern goes to the labyrinth, and trusts that hunter enough, may *ask*: `smith-asks-material` casts the smith and
the hunter and produces a `propose Exchange`. If accepted it is an ordinary `Commitment` with the usual
consequences for trust and biographies; a commitment records the storylet it came through (`via`). Offers are
evaluated **from the actor's point of view**, so they cannot leak truth, and they are **the same for every
player**: heuristic agents consider them as candidate acts ([agents.md §10](agents.md#10-social-policy-opportunistic-acts)); external players receive the
matching ones as `opportunities` in the observation ([protocol.md](protocol.md)). Every proposal or tell made
through a storylet carries its `StoryletId`, so a client can realize it with the storylet's `present` template.

**Observe storylets recognize story shapes.** Significance is quantitative; storylets are semantic ("this
completes a betrayal"). Recognition reads the chronicle after the fact and its matches are derived and saved apart
from the world, so it can never feed back into behavior. An observe storylet with a `lead` is an episode told as a
card, as of the moment a page is made: its stages after the core are read from the events that came next, so a card
says whether what it awaited came, is still awaited, or lapsed ([STORY.md](STORY.md#45-episodes-and-cards)).

## 2. Anatomy

```kdl
storylet "smith-asks-material" {
    kind "offer"
    require "occupation-smith"
    require "needs-material"
    role "counterparty" from="nearby-player" { require "trustworthy"; }
    verb "propose"
    offer "ask-materials"
    window-minutes 2880
    quantity 3
    price-multiplier 1000
    weight 500
    cooldown-minutes 1440
    present "smith-asks-material"
}
```

and, in the telling pack (`content/rules/telling/storylets.kdl`):

```kdl
template "smith-asks-material" {
    text "{p0} begs {p1} for smithing materials."
}
```

| Part | Meaning |
|---|---|
| `kind` | `offer`; required |
| `require` | a view predicate over the actor (the deciding player), repeated for all that must hold |
| `role` | a slot to cast, filled `from` a view selector; its own `require` lines are predicates over the candidate. At most three roles, so at most four cast members with the actor |
| `verb`, `offer` | the act's verb (`propose`, `tell`, `announce-raid`) and which offer kind builds it |
| `window-minutes`, `quantity`, `price-multiplier`, `base-price` | the shape of the act, by offer kind (below) |
| `consider` | considerations scoring the offer as a candidate act (same machinery as methods); a `gate=#true` consideration at zero removes the match |
| `weight` | base score of the offer |
| `cooldown-minutes` | how long the same storylet with the same cast is unavailable after it is used |
| `present` | name of a telling-pack `template` (`text` with `{p0}`, `{p1}`... for the cast); the realization key for clients, no prose lives in the storylet itself |

### The offer storylets

All have weight 500 and a cooldown of 1440 minutes (one day), except `warn-a-friend`. A heuristic agent scores an offer as `weight` plus
its considerations and adds the best ones that reach `offer-threshold` (200), at most `storylet_offer_limit` (2) a
turn ([agents.md §10](agents.md#10-social-policy-opportunistic-acts)).

| Storylet | Actor requires | Counterparty (from) | Act |
|---|---|---|---|
| `invite-hunting-party` | `needs-party` | `nearby-player`, trustworthy | propose a party invitation |
| `share-useful-discovery` | `knows-valuable-fact` | `friend` | tell the top `gossip-facts` (2) facts by topic score; none while `gossip-facts` is 0 |
| `broker-offers-fact` | `occupation-broker` (broker or scout), `knows-valuable-fact` | `known-buyer` | propose selling one valuable fact at its price, window one day |
| `route-holder-offers-boss-navigation` | `knows-boss` | `nearby-player`, a trustworthy Frontliner | propose selling the facts of the way to the boss as one exchange, priced at the sum of their prices, window one day |
| `hunter-sells-material` | `has-materials` | `known-smith`, trustworthy | propose selling a held material stack (or spare bulk stock, by the unit) at 80% of its sell price, window one day |
| `smith-asks-material` | `occupation-smith`, `needs-material` | `nearby-player`, trustworthy | propose buying up to three of the first missing recipe material at its sell price, window two days |
| `meet-friend` | `loyal` | `friend` | propose a meeting here, window one day |
| `ask-safe-escort` | `needs-escort` | `nearby-player`, trustworthy | propose an escort to the planned destination for `base-price` 100, window one day |
| `commission-upgrade` | `needs-upgrade` | `known-smith`, trustworthy | propose a commission of the next weapon upgrade with the held materials, paid at their sell price, window two days |
| `join-announced-raid` | `occupation-frontliner`, `knows-boss` | `known-raid-organizer`, trustworthy | propose a raid sign-up, window two days |
| `make-new-friend` | `loyal` | `nearby-player`, trustworthy | propose friendship |
| `warn-a-friend` | none | `friend`; `impression-subject` of whom the actor holds `borne-out` | tell a friend standing by the incidents that impression rests on (the teller's own, as held), by the ordinary `Tell`; weight 600, cooldown a week for the same friend and subject |
| `frontliner-organizes-raid` | `occupation-frontliner`, `can-recruit-raid`, `safe-town` | none | announce a raid at the current place, a safe place on the boss's floor, `window-minutes` (720) ahead, lasting `raid-grace-minutes` (60) |

**What the other is presumed to hold.** `share-useful-discovery` leaves out, for each listener, the facts the actor
takes that listener to hold at the value the actor holds them at, and fills the `gossip-facts` from what is next;
nothing is offered when nothing is left. The sale offers (`broker-offers-fact`, and the navigation sale as a whole)
skip a buyer taken to hold the fact at that value; a route sold whole is skipped only when every part of it is
presumed held. Only the actor's own `presumed` entry for that person is read ([knowledge-and-social.md](knowledge-and-social.md#other-minds-what-is-presumed-and-how-each-has-answered)),
so a listener who forgot or was corrected is still passed over until the actor sees or hears otherwise, and with
`presumed-limit` 0 every offer is as it was.

`quantity` caps the units of an offer (0 means all held or all needed). `price-multiplier` is the permille of the
base price asked or offered. `window-minutes` is the length of the offered meeting window (the lead time, for a
raid). An act that cannot be built (nothing to sell, not enough col for the payment, the same kind of proposal
already open to that person) produces no match.

**Predicates and selectors** are the `VIEW_PREDICATES` and `VIEW_SELECTORS` lists in
`crates/content/src/registry.rs`; Cardinal rejects any other name, so an offer cannot name a truth or history
predicate. Non-obvious ones: `needs-party` (the plan includes hunting, exploration, boss combat or unsafe travel;
the actor is ungrouped or an unsuspended leader of fewer than six; not in a raid), `can-recruit-raid` (a Frontliner
at or above `raid-min-level` who knows a complete route to the boss room, has a free commitment slot, and has
neither a raid sign-up nor a reachable trusted meeting), `trustworthy` (no edge, or trust at least zero; where the
actor holds an impression of the candidate that weighs on an approach, trust plus that weight at least zero), `bold` and
`loyal` (trait at or above `offer-trait-threshold`, 600), `needs-escort` (no party and the planned destination
believed more dangerous than the actor's level). `known-buyer` is a smith or a merchant. The candidate pool is the
players present and the actor's friends, without the actor and anyone believed dead.

A role may also `require "impression:<name>"`: the actor holds that impression of the candidate
([knowledge-and-social.md](knowledge-and-social.md#impressions)). It reads the actor's own impressions and nothing
else, is written only on a role (an impression is of someone), and is how an impression that weighs on nothing is
read at all. The selector `impression-subject` gives the people the actor holds any impression of, wherever they
are. The offer kind `warn-friend` builds a `Tell` of the incidents behind the impressions its roles asked for, to
a friend who is standing there; a `Tell` that claims the offer with other incidents is not that offer. It tells
every friend present who is not the subject, leaving out for each the incidents the actor takes that friend to
hold already (their `presumed` entry); a friend taken to hold all of them is passed over, and the actor's belief is
not checked against truth. When the offer is taken, its
`storylet-offer` names the impression as a reason and cites where up to three of those incidents were learned.

## 3. Matching: anchored and bounded

There is no general Datalog engine. Offer matching is:

- **Anchored.** Every offer starts from the deciding player. No storylet scans the world.
- **Expanded through indexes.** Roles are bound by walking from the actor through view-level relations only:
  perceived co-located players, the actor's own relationship edges and friend list, and the actor's beliefs.
  Cardinal rejects an offer whose role selector is not a view selector, and one that uses a truth- or
  chronicle-level predicate.
- **Bounded and fair.** At most 4 roles including the actor. Each `from` selector yields at most 16 candidates.
  Crowded candidate lists are sampled uniformly using the `Storylet` stream keyed by run seed, deciding actor and
  simulation time, then sorted by ID for deterministic expansion, so low IDs have no selection advantage.
  Expansion returns at most 64 opportunities per storylet to heuristic and external controllers, ordered by
  storylet and cast IDs. These are structural caps, not a promise to score every possible cast. The heuristic
  scores the returned set and chooses acts within the shared 32-act turn limit (`MAX_ACTS_PER_TURN`), after
  reserving room for planned work.
- **Typed.** Roles hold players; predicates are registry functions, checked by Cardinal.

Observe patterns are bound backwards from the event that completes them, through recorded causes and keyed
lookups, under a binding rule the compiler enforces ([STORY.md](STORY.md#3-the-model)).

## 4. Time and history

Offer storylets know the past only through the actor's own memories and beliefs. Observe patterns read the
chronicle and its recorded cause relation, the same one `worldlab why` walks, and say time with `after` and
`within` between their stages. Relationship band-crossing events, and a `held-for` over a state, are not recorded
or built.

## 5. The director and realization

Not built. A director would score matches by relevance to the human (they know a role, were there, hold an item
involved), recency, novelty and pacing, and choose a channel: a character (it never creates a `tell`; it picks
which simulation-produced conversations to present), the world (news board, Monument of Life) or the interface
(journal, music). It may favor the human in what is surfaced, never in what happens. Today `present` resolves to
the storylet's template text in the telling pack. Notability ([STORY.md](STORY.md#62-notability)) is the part of a
director that does not depend on a human player.

## 6. Guardrails

1. Offer storylets read only the actor's view and output only acts the actor could submit by hand. `apply`
   validates `via`: a `propose` or `tell` naming a storylet must equal one of that storylet's matches against the
   sender's current view and not be on cooldown, or it fails with `InvalidParams` (no borrowing authored flavor
   for arbitrary messages). Using an offer starts its cooldown and records a `storylet-offer` chronicle event.
2. Observe matches are derived outside the world; nothing in the simulation reads them.
3. Event storylets, when they exist, act only through game-layer actors, declare their effects, draw randomness
   from the `Storylet` RNG stream, and are listed in the chronicle as authored causes.
4. No storylet names a specific player, and none treats the human differently.
5. Storylets carry no prose; `present` keys point to templates.
6. Cooldowns (`World.storylet_cooldowns`) are keyed by the exact cast (storylet ID plus the role IDs in role
   order), never by a hash of it. Expired entries are dropped at each day start.

## 7. Authoring a storylet

An offer storylet that reuses an existing offer kind and predicates is content only:

1. Write the `storylet` block (§2): `kind "offer"`, the `require` lines, at most three `role`s with a view
   selector, `verb` and `offer`, the numbers, `weight`, `cooldown-minutes` and `present`. Add the `template` to
   `content/rules/telling/storylets.kdl`; the telling compiler refuses an offer whose template is missing.
2. Add `consider` lines (and `gate=#true` where an input must veto) to make the offer depend on traits or career;
   the considerations are the ones in `considerations.kdl`.
3. `cargo run -q -p a2-cardinal -- build content -o /tmp/world.pack` compiles it (one line, `path:line: message`,
   for a bad name); a `worldlab run` then shows `storylet-offer` events (`worldlab chronicle <RUN> --kind
   storylet-offer`, each offer used with the actor's reasons).

A new offer *kind* (a new act shape), or a new view predicate or selector, is engine work: the name goes in
`crates/content/src/registry.rs` with its implementation in `storylet.rs`, and a test.

An observe storylet is written in the story pack, with a fixture ([STORY.md](STORY.md#4-the-notation)); the
commands that read its matches (`worldlab stories`, `--cards`, `--cut`, `why-not`) are in
[STORY.md](STORY.md#5-the-runtime-and-its-tools), and `worldlab why <RUN> <EVENT>` walks the causal chain behind an
event.
