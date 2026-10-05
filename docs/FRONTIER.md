# The frontier: three floors, and the people who clear them together

Status: **plan, nothing built.** This document opens the campaign after
[ENRICHMENT.md](ENRICHMENT.md). Enrichment makes the people of the first floor into
individuals with a life outside fighting. This campaign gives them somewhere to go,
longer to live, and each other: three floors that each take weeks, organisations
above the party, builds that differ, a raid that is a campaign and not an afternoon,
relationships with a shape, and towns whose prices move.

> **Scope change.** Guilds and organisations above the party, the second and third
> floors in the built world, slotted weapon and support skills, and moving prices
> become part of the plan. That supersedes D15 in [DECISIONS.md](DECISIONS.md), the
> guild line of the out-of-scope list in [mvp/README.md](mvp/README.md), "Guilds as
> institutions" under *Society* in [ROADMAP.md](ROADMAP.md), and the one-floor end
> condition of [mvp/floor1.md](mvp/floor1.md) §11. Crime, player-killing, theft,
> marriage and a world-wide auction house stay where they are.

Six subcampaigns, on five shared primitives:

| | Subcampaign | What it adds |
|---|---|---|
| **A** | Three floors, each longer | floors 2 and 3 built, calibrated and rewritten; every floor long enough to live on; the gate; growth past level 12 |
| **B** | Organisations | companies from day one; guilds by charter on the third floor; purse, store, hall, policy, pooled knowledge |
| **C** | Builds | weapon and support skills competing for slots; a technique loadout; build nodes that work; five kinds of tempering |
| **D** | The raid as a campaign | what a labyrinth level holds; encounters as authored things; scouting, briefing, assigned tasks, blame; two small quest graphs |
| **E** | Relationship roles | mentor, partner, rival, creditor, rescuer, bereaved: recognised from history, read by fights and decisions |
| **F** | Local markets | finite stock and moving prices per town, an order board, shop prices, the gate as a shock |

## 1. Why, and what is already here

Enrichment deepens one life at a time. What stays thin when it is done is everything
several people do together over weeks: an organisation, a prepared raid, a market, a
front that moves on and leaves a town behind. A reviewer's gap analysis said as much,
and listed a good deal as missing that is not. So that this plan builds on what
exists, the ledger first:

| Exists today (and is built on) | Truly missing (and is this plan) |
|---|---|
| Parties of six and raids of up to 48 as commitments, with no-shows, mustering obligations and a recurring-party emergence gate | Anything above a party: no purse, store, hall, rank, policy or shared knowledge. A raid dissolves after its attempt |
| Four-dimension relationships with remembered events, friend lists, decentralised reputation | Any shape to a tie beyond its four numbers and `friend` |
| Beliefs with confidence and provenance, lies, guides written, copied and sold, a wrong boss story that kills, blame for the teller | A map as a thing; a scout's partial account; a briefing. Today a raid's plan is agreed by rule at formation (the surest belief among those who mustered), which is the one group mind in the simulation |
| Durability, mending, provenance on every unique item | Tempering along more than one axis |
| Anatomy, techniques with tells, phased bosses, doctrines, orders, sixteen weapon types with use-based family proficiency; spec nodes in the engine and compiler | A build. A person is one `combat` skill and their family proficiency. The engine grants a node's abilities and never applies its modifiers (`engine.rs` reads only `abilities`); no content defines a node |
| A labyrinth on floor 1 of four tiers found in order, each hop a hidden route that is a fact | Depth that costs anything (exploring a tier finds the next with certainty). On floors 2 and 3 the labyrinth is one location. No field boss gates one: Bullbous Bow and Nephila Regina are in the bestiary as ordinary encounter groups |
| A `market-price` fact from player trades, `vendor-price` beliefs that go stale | A price that moves. Vendors are bottomless at one price |
| Floors 2 and 3 in the tree: ten locations, twelve creatures, a boss, a stair edge from the floor below | Those floors in the world. `pack.kdl` says `floors 1`, a clear ends the run, and the content is uncalibrated and written from one template (both bosses' patterns are "Opening Measure", "Broken Rhythm", "Last Gate"; Urbus sells six weapons at 240 to 300 col where Tolbana asks 900 for one) |
| The `boss-strength` fact, which everyone can hold | Anything that reads it |

Enrichment will have added, before this starts: person stats and modifiers,
conditions, habits and scales; the character sheet; per-person doctrine; the cast;
stocks and keys, harvest conditions, `make`, books, teaching, chests, five crafts and
orders; food, fishing and drink; dwellings, households with a shared purse and store,
shopfronts and estates; pastimes, weather, the calendar and sparring. None of it is
planned again here. The household in particular is the seed of subcampaign B.

Enrichment's three rules stand: **two existing demands** (every piece feeds at least
two things that already exist, or it is deleted), **no meter that kills**, and
**content, not code** (a skill, a policy, a role, an encounter, a market is a KDL
entry on the primitives of §3). This campaign adds four:

4. **No group mind.** An organisation never decides, believes, wants or acts. Its
   leader and officers do, each with their own beliefs, through verbs anyone could
   use. Cohesion, morale and loyalty to a guild are not numbers anywhere: people stay
   or leave for their own reasons.
5. **Recognised, never assigned.** A relationship role, a position in a fighting
   line, a monopoly, a schism, a backwater: each is a name given by rule to something
   that already happened. Content may say when the name applies. It may not say to
   whom.
6. **Longer because there is more to do.** No floor is lengthened by a timer, a
   level requirement on a door, a larger hit-point pool, or a hunting ground that
   pays less. Length comes from things that must be found, made, learned, checked and
   organised, and the batch tells the two apart (§4.6).
7. **A reader for every number.** Every support skill, policy option, role effect
   and market parameter names the resolver, consideration or battle rule that reads
   it. One that cannot is cut before it is written.

What it is for. Today a biography cannot contain the word "we". It should be able to
read:

```
followed Diavel from the second day and carried his company's purse · mapped the
Lapis stair to the sixth level with Rin and sold nothing of it · was told the Taurus
King swept left, on the word of a scout who had seen one sweep · lost Rin to the
right-hand sweep · took the scout's name to every table in Urbus · left the Blue
Company with four others and the fourth-level chart · their guild's hall in Zumfut
still has Rin's rapier over the fire · never took another partner
```

and a guild should have a history of its own:

```
THE DRAGON KNIGHTS · chartered day 97 in Zumfut by Lind, out of Diavel's old
company · eleven founders, nine of them at the first clear · loot by claim, dues a
tenth · held the only copy of "Sinew and Horn" for five weeks and made every bow on
the third floor · lost its smith to the Liberation Squad on day 121 and its price
with her · split on day 133 over who was told what before the Treant
```

## 2. Order

```
enrichment E0–E9 ──► the owner reads ──► F0  three floors, ──► F1 … F7
  on floor 1         the history report       each longer
```

The enrichment campaign is finished on the first floor as it stands. Then the owner
reads the HTML history. That review is a stopping point: this plan begins after it
and may be changed by it.

One limit is known in advance and is why this plan's first milestone is what it is.
Floor 1 clears on day 18 to 49 across ten seeds (median about 22; [mvp/floor1.md](mvp/floor1.md)
§11 records 16 to 46 from an earlier batch), and the run ends there. Several of
enrichment's gates need longer than that: dependence on drink takes thirty-odd
evenings, rent is weekly, an eviction needs two missed weeks, a lifestyle trait
twenty hours of something, an estate needs a home and then a death. Enrichment
reports honestly where a gate could not be met for want of time. The longer floors of
**F0 lift that limit**, and F0 re-measures every enrichment gate recorded as unmet
for that reason.

## 3. The primitives

Everything in B to F is content on top of these five. Sizes are estimates at the
structural bound; each gets its row in the memory budget of
[mvp/architecture.md](mvp/architecture.md) when it is built.

### 3.1 The group

Enrichment builds a **household**: the tenants of one dwelling, with a kitty and a
common store. A **group** is that, generalised: members, a purse, a store, an
address, and a form.

| Form | Made by | Has |
|---|---|---|
| **household** | sharing a dwelling (enrichment) | purse (the kitty), store, address |
| **company** | one person proposing membership to another, any day | all of that, a name, a leader, policies, a knowledge pool |
| **guild** | a company's leader spending a charter (§5.3) | all of that, officers with ranks, a hall held in the guild's name, succession, an emblem |

A group is passive state. It has no goals, beliefs, traits, career or wake. Three
things make it more than a list:

- **Membership is a commitment**, open-ended, with obligations content defines per
  group: dues at the week's turn (`Pay`), turning out for a raid the leader called
  (`BePresent`). Each is kept or broken, remembered by the people it was owed to, and
  chronicled, exactly as any obligation is now. Leaving is withdrawing.
- **Purse and store are owned by the group.** Col in a purse is counted in the
  conservation invariant beside wallets; an item in a store has the group as its one
  owner. Every movement in or out is recorded in a short ledger, which is what makes
  "emptied the store and left" recognisable without a theft system, as in a household.
- **Policies** are a handful of options chosen by the leader from content-defined
  lists (§5.2). They are data: resolvers read them (who a fallen item goes to, who
  may open the store), and other people can hold them as facts.

*Cost.* World-owned, about 3 KB a group at its bounds: 48 members at most (a raid's
size), 4 officers, a pool of 64 facts at 32 B, a ledger ring of 16 entries, four
policy options. A world of a hundred holds perhaps twenty live groups; a dissolved
one keeps its name and dates (about 40 B) so history can cite it. Per person: one
group reference beside the household's (4 B) and a rank (1 B). A standing membership
must not take one of a person's eight commitment references for good; tenancy and
membership share one reserved reference, and that is a size note. Scheduler: nothing
new. Dues ride on the week-turn event rent already uses.

### 3.2 The slot and the loadout

Two bounded lists per person, both chosen by the person:

- **Skill slots**, 2 at level 1, a third at 6, a fourth at 12 (canon's counts; its
  fifth, at 20, is past what three floors reach). Every skill, of any kind, competes
  for them. Unslotting still resets proficiency.
- **A technique loadout**: the techniques (Sword Skills) a person carries into a
  fight, 3 at first and one more at each slot level, drawn from the techniques they
  **know** for the weapon in their hand.

*Cost.* Slots grow from two to four inline (8 B). The loadout is five ability
references (10 B); known techniques are a bitset like known recipes (≤ 32 B); build
nodes ride in the `Build` a person already has (≤ 8 × 2 B). About 70 B. Scheduler:
none; what opens is checked when a level or a proficiency rung is gained.

### 3.3 The chart and the briefing

A labyrinth level is a location and the stair between two levels is a hidden route,
so knowing the way down is already a `route` belief with confidence and a source,
and a **chart** is already a guide: a unique item carrying up to sixteen facts, with
an author, copied on blank pages, sold, lent, lost with its carrier. Nothing new is
needed for a map to be kept, sold, pooled or wrong. What is new is small:

- two fact kinds, `level-trap(location)` and `room(location, encounter)` (§7.2), so
  that a chart can say what is on a level and not only how to leave it;
- the **briefing**: one act by a raid's leader that tells a chosen set of facts to
  every member present and records, on the raid, which party has which **task**
  (§7.4). It replaces the plan a raid now agrees by rule.

Because a briefing is a Tell, every member holds what they were told as
`Told(leader)` at one hop, and the merge rule that exists already lays a
contradicted belief at its teller's door. Blame for a wrong briefing needs no rule
of its own.

*Cost.* A chart is an item (144 B and its facts). A raid gains at most eight task
assignments and a reserve list (≤ 64 B, world-owned). Three floors hold more places
than one, and the belief caps were set for twelve locations: §4.7 restates them.
Scheduler: none.

### 3.4 The role

A **role** is a small state on a relationship edge: which role, since when, and how
far along (a level I to III). It is directed and private to its holder: A may count B
a rival while B has never thought about A. It is recognised at the holder's daily
review from **the holder's own edge**: its memories, and a few counters the edge
gains (fights fought beside them, lessons taken from them, col owed). It never reads
the other person's mind or the chronicle, so a role is part of a person's own state,
visible in their view, and may be read by their decisions (§8).

*Cost.* Two role slots per edge at 4 B and three counters at 2 B: 14 B an edge,
about 900 B a person at the 64-edge limit. Scheduler: none; recognition runs in the
daily review that already walks every edge to decay it.

### 3.5 The town market

Each town with a vendor gains a **market**: for the five bulk stocks and a short
list of goods, a finite quantity on hand and a price that is a function of it.

```
price = base × curve(on hand / holds)      // content curve; full shelves under base, bare shelves well over
```

Selling to the town raises what is on hand and lowers the price; buying does the
reverse; each day start moves the quantity a step toward its resting level. A market
also holds a **board**: open orders anyone standing there can read and fill.

*Cost.* World-owned, about 200 B a town: seventeen quantities at 2 B (the price is
computed, never stored) and a board of at most 32 order references. Seven towns and
villages on three floors: 1.4 KB. Scheduler: none; restocking rides on the existing
day start, in ascending location id.

### 3.6 Two small ones

- **A gated edge.** An edge may be `barred-by` a boss until that boss has fallen
  once, or `opens-with` a floor's clear. It is the first truth about a route that
  changes during a run, so `route` beliefs about it can go stale in a new way.
- **A quest link.** A quest may name one it comes `after`, one it `excludes`, and a
  `side` it puts its taker on (§7.5). Three fields on the quest that exists.

## 4. Subcampaign A: three floors, each longer

### 4.1 The problem, in numbers

A world clears floor 1 on day 18 to 49 (median about 22) and stops. Most attempts on
the boss are made by two people; the least the floor lets through the door is two of
the eighth level in shop gear. A frontliner is level 10 by day 15 to 30, and the
labyrinth is four explores deep. So the floor is over when **two people** are ready,
and that takes three weeks. Nothing that needs a month can happen, and nothing
collective has a reason to: a raid of two needs no organisation.

Floor length is therefore a goal of this plan in its own right, for floor 1 as much
as for floors 2 and 3. The floor should fall when **fifteen people** are ready: found
the way, are of the level, carry made gear, know what they face, and can be brought
to the same door on the same morning. The time between the second person being ready
and the fifteenth is where everything else in this document lives.

### 4.2 Where the length comes from

Four sources. Each lands in two parts: the bare structure that sets the pace in F0,
and the part that makes it a story in a later milestone.

| Source | In F0 (sets the pace) | Later (makes it a story) |
|---|---|---|
| **A labyrinth with depth** | every labyrinth is a chain of about eight levels (floor 1's four tiers grow; floors 2 and 3 get theirs); every stair has a difficulty, so the way down is found over several explores by people who have Searching, and is a fact from the first day; each level has its own band and pool; the boss room is known only from the last | F3: what a level holds (rooms, elites, traps, chests); charts as traded things; a level's dangers as facts |
| **A field boss at the door** | one per floor, a boss on the approach whose first defeat unbars the labyrinth for everyone; fought through the boss machinery by a strong party or two, not a raid | F3: scouting it and the floor boss, accounts that conflict, the briefing |
| **Preparation** | the boss is calibrated against a company in made gear (enrichment's making) at the level the deep labyrinth gives; `boss-strength` gets its reader, so an organiser does not lead in below what they believe it takes | F2: builds; F3: intelligence gathered and checked, tasks assigned |
| **A raid of real size** | the boss's gauges and adds follow the company as they do now, set so that floor 1 wants twelve to eighteen; recruitment (who hears a call and why they do not come), the known cause of stalled worlds, is fixed first | F1, F4: companies and guilds as the parties a raid is made of |

None of these is repetition. Principle 11 binds this campaign as it binds a player:
weak monsters still give nothing, grounds still run dry, and the widened band between
the last field and the boss is crossed by going deeper, never by staying.

```kdl
location "Lapis Stair, Fifth Level" {
    kind "labyrinth"
    safe #false
    level-min 14
    level-max 15
    inn-price 0
    encounters-per-hour 2
    spawn-pool 20
    respawn-per-hour 4
    encounter-table "Lapis Stair, Fifth Level"
    hidden #true
    difficulty 520
}

boss "Bullbous Bow" {
    location "Bullbous Den"
    reward "Bullbous Horn Bow"
    recommended-power 900
    bars "lapis-door"                 // the edge from the Hornet Cave into the labyrinth
    phase 1 below-hp=1000 pattern="Lowered Horns" hp=1400
    phase 2 below-hp=400 pattern="Stampede" hp=600
}
```

### 4.3 The world goes on

- **The clear.** A floor's clear no longer ends the run. Everything a clear causes
  now (the prize, participation drift, ties among those who lived, who was absent)
  is applied as before, and the stair edge that is already in the content
  (`floor-2-stair`, from Illfang's Chamber to Urbus) opens.
- **The gate.** When the first living person reaches the next floor's hub town, the
  gate between hubs opens for everyone: an edge of a few minutes between Town of
  Beginnings, Urbus and Zumfut. Who opened it is a chronicle event. Until then the
  only way up is through the dead lord's room.
- **The end.** The highest floor is a run parameter (3). A run ends when that floor
  is cleared, when everyone is dead, or at the day cap (decisions 2 and 5).
- **Knowledge.** Facts are keyed by location, so they already span floors. The news
  of a clear and the route through the gate are ordinary beliefs: someone in Horunka
  who was told nothing still believes the second floor is closed.
- **Leaving.** Nothing sends anyone up. Hunting on a cleared floor pays what it
  always paid, which for anyone who has outgrown it is nothing.

### 4.4 Calibrating and rewriting a floor

No floor is listed in `pack.kdl` before it passes, in this order:

1. **Rewritten.** Its twelve creatures, field boss and boss are rewritten so that no
   two read or fight alike, to the standard floor 1 now meets
   ([battle/AUTHORING.md](battle/AUTHORING.md)). The boss gets its own patterns, a
   part worth breaking, and one false story with techniques that begin like a true
   one's.
2. **Swept.** `floor<n>-<creature>` scenarios over a ladder of levels, then the
   field boss and the boss against the reference company for that floor, told the
   truth, the false story and nothing. Prices and stat lines are set against floor 1's.
3. **Judged.** A ten-seed world batch with the floor listed, compared with the batch
   before it.

Each floor's enrichment content arrives as card pack 02's `floor-02` and `floor-03`
parts and is imported in F0 for every kind enrichment built: materials and keys with
their harvest conditions, ingredients, fish and waters, dishes and drinks, house
specialties, made gear and tools, recipes, books and where they lie, chests,
dwellings, furnishings, vistas and errands.

### 4.5 Growth past level twelve

Floor 2's content runs from level 9 to 15 and floor 3's from 13 to 19. What the
levels past twelve mean is horizontal ([BATTLE.md](BATTLE.md) §4.12): the fourth
slot at 12, techniques that open with proficiency, a larger
loadout, and a floor's keys, books and recipes that the floor below cannot supply.
Hit points keep their line (200 + 40 a level). Nothing grows geometrically.

### 4.6 The life of a floor, measured

Frontier, cleared, the gate opens, people move, backwater: nothing scripts any of
it, and the batch reports all of it per floor. Days from opening to the field boss's
fall, to the last level found, to the clear. Where the living sleep, by week (a
dwelling's address, from enrichment). Hunts per floor per week. Vacant named
dwellings on a cleared floor. The price of each stock in each town (§9).

And, to tell *longer* from *slower*:

- **Front-advance days.** A day counts if, on the highest open floor, a place or
  level was first found by anyone, the tenth-highest level among the living rose, a
  made piece of a tier or grade not seen before appeared, a fact about the field
  boss or the boss was first learned or corrected, or a raid was called, mustered or
  fought. Reported: the share of days before each clear that count, and the longest
  run of days that do not.
- **Stalled worlds**, and the floor each stalled on.
- **Deaths per hundred player-days**, by floor. A longer floor may kill more people
  in all; it must not kill them faster.
- **Idle share**: waking hours spent waiting with no obligation pending.

### 4.7 Budgets for a longer run

The gates in [mvp/README.md](mvp/README.md) were written for one floor of three
weeks. A three-floor run is five to eight times as long. Proposals, to be settled
from measurement (decision 3):

| Gate | Today | Proposed |
|---|---|---|
| Speed | a 100-player run to first clear or 365 days under 5 s | per hundred players: a run that clears the third floor under 25 s; any run to the day cap under 60 s; time per player-day reported at every milestone and explained when it rises by more than a tenth |
| Memory | under 64 KB of state a player, chronicle apart | unchanged at the peak, with three floors of packs charged; and state must not grow by more than 64 B a player a day after day 60, which means everything in state that now grows with run length (the daily persistence vector, propagation records, story matches, closed commitments) is bounded or moved to the chronicle |
| Chronicle | under 2 KB a player a sim-day | unchanged as a rate; and the one-file HTML history is split by floor so that no part passes 15 MB |
| Day cap | 365 | 450, with a floor that has stood uncleared for 150 days ending the run as stalled |
| Beliefs | 128 a person, 40 of a kind | three floors with deep labyrinths hold about fifty locations and sixty routes; `route` and `location-exists` go to 64 each and the limit to 192 (6 KB), or routes of a cleared floor's labyrinth are let decay. Judged by batch: no world may lose word of a raid meeting to map knowledge, as happened once with `monster-technique` |

### 4.8 What the three floors are

| | Floor 1 | Floor 2: the Table Mountains | Floor 3: the Wavering Mists |
|---|---|---|---|
| Hub, second town | Town of Beginnings; Horunka, Tolbana | Urbus; Taran | Zumfut; Dessel |
| Levels, as authored today | 1 to 12 | 9 to 15 | 13 to 19 |
| Field boss | to be written from the kobolds (a warband holding the Town Watch Beat) | **Bullbous Bow**, in its den (canon) | **Nephila Regina**, in the Queen Spider Cave (canon) |
| Labyrinth | the four tiers, grown to eight | Lapis Labyrinth | Mist Labyrinth |
| Boss | Illfang the Kobold Lord | Asterius the Taurus King | Nerius the Evil Treant |
| Canon gives it | the Anneal Blade; the first raid; the Coat of Midnight | the Martial Arts master (§6.2); the smith who could not fight | the two elf peoples (§7.5); the guild quest (§5.3) |

## 5. Subcampaign B: organisations

### 5.1 A company

Any person may propose membership of a company to any other, from the first day. If
it is accepted and the proposer leads none, the company exists: the two of them, a
name, an empty purse. Canon's first month is full of these and has no guild in it:
the people who followed Diavel, the people who gathered round Kibaou, Klein's six.
Each is a leader and whoever chose to stand behind them.

What a company gives its members, and what reads it:

| It has | Which means | Existing things it feeds |
|---|---|---|
| a **purse** | dues in; the leader (or whoever policy allows) pays out: a commission, a book, a lease | commissions, orders, rent, the economy's transfers |
| a **store** | pooled stocks, keys, draughts, spare gear, books; kept at the company's address, which is a dwelling one of them holds | making (a smith works from the store), the larder, estates |
| a **pool** | facts members have put in, read by members policy allows (§5.4) | beliefs, guides, raid plans |
| **policies** | loot, admission, secrecy, dues, who opens the store | loot resolution, proposals, share policy |
| a **call** | a raid its leader announces obliges its members to muster | raids, commitments |

A person belongs to at most one company or guild, and to a household besides.
Parties are unchanged: a company's members party with whom they like, and mostly
with each other, because familiarity and a shared address already decide that.

Why anyone joins is the usual sum, with new terms each recorded as a reason: the
value to this person of what the company holds (a book they cannot buy, a store with
what their craft burns, a leader they respect), their sociability, trust and
affinity toward its leader, the dues, and every remembered wrong. Why anyone leaves
is the same sum falling under what keeps them, checked at the weekly review that
pays the dues.

### 5.2 Policies

```kdl
policy "loot" {
    describe "Who takes a thing that falls in a fight the company fought."
    option "by-turn" {
        describe "Things go round in turn, as in any party."
    }
    option "by-claim" {
        describe "A thing goes to whoever did most to win it."
    }
    option "to-the-store" {
        describe "Everything of its own goes to the store; the leader hands it out."
    }
    default "by-turn"
}

policy "secrecy" {
    describe "What members may tell outsiders of what the pool holds."
    option "open" {
        describe "Anything."
    }
    option "members-only" {
        describe "Nothing from the pool leaves it."
    }
    default "open"
}
```

Five policies: `loot`, `admission` (anyone the leader accepts; by an officer's word;
closed), `secrecy`, `dues` (a share of the week's earnings, in tenths), `store`
(leader; officers; any member). Each option names its reader: `loot` is read by the
loot resolver, which closes a gap the battle status lists; `secrecy` is one more
filter in the share policy every Tell passes through; `store` and `admission` are
validation in two resolvers; `dues` sets an obligation.

A policy is a rule the *resolver* enforces only where the game itself would: the
store will not open for someone the policy excludes. `secrecy` is different. It
cannot stop a person talking. It makes telling an outsider a pooled fact a **broken
obligation** of membership, which the others learn of only if the fact comes back
to them.

Policies are facts (`group-policy(group, policy)`): told, asked about, written in a
guide, and stale when the leader changes one. "They take everything to the store"
is a reason to refuse an invitation.

### 5.3 A guild

On the third floor a quest (§7.5) pays its taker a **charter**, as in canon. The
leader of a company of at least five who holds one may found a guild with it. The
company becomes the guild: same members, purse, store, pool, history. What the
charter adds is only what an informal following cannot have:

| The charter grants | Because |
|---|---|
| **a hall held in the guild's name** | a company's address is one member's lease, and goes with them. A guild holds its own dwelling, and its purse pays the rent |
| **succession** | a company whose leader dies or leaves is over unless its members form another. A guild passes to its senior officer, then its longest-standing member |
| **officers with ranks** (up to four) | a leader may hand an officer the store, the purse, admission or the call. Each is a named power, not a general one |
| **an emblem** | membership of a guild is seen by anyone who sees the member, as a person's level is. Membership of a company is known only by being told |

Everything else is a company's from the first day, the pool included. That is
deliberate (decision 1): a charter earned on the last floor of a three-floor world
arrives with perhaps fifty days left, and if organisation began there this plan
would have nothing to measure.

The charter is an item. It can be sold, given, inherited or lost with whoever
carried it, and the quest is long and can be done by more than one company. Who
gets a guild first, and who buys theirs, is not written anywhere.

### 5.4 What a company knows

The pool is the guide system held in common: a bounded set of facts, each with the
confidence and provenance it had when its contributor put it in.

- **Putting in** (`pool`): a member copies beliefs they name into the pool. Their
  wrong and stale beliefs go in too.
- **Reading** (`consult`, at the company's address or in a member's company): each
  pooled fact enters the reader's beliefs as told by its contributor at one more
  hop. Nobody learns anything by belonging. Someone who never consults knows nothing
  the company knows.
- **Recipes and techniques** are not facts and are not pooled. A book in the store
  is: one copy, read by one member at a time, which is how "a one-copy recipe book
  becomes a guild's industrial advantage" without a rule saying so.
- **Leaving** takes nothing out of anyone's head. A defector knows what they
  consulted and may carry out what the store let them hold. Where `secrecy` is
  `members-only`, telling it afterwards is their last broken obligation to the
  people they left, who remember.

### 5.5 What falls out

Nothing below is a mechanism. Each is something the batch looks for.

| Outcome | Made of |
|---|---|
| **Rivalry** | two leaders who each hold the rival role toward the other (§8), and whose members hold the reputation facts their leaders spread |
| **Alliance** | a proposal between two leaders: for a named raid, each obliges their own members to muster |
| **Poaching** | an ordinary membership proposal to another company's smith, with a better offer |
| **Schism** | three or more members withdrawing within a week whose reasons cite the same event |
| **Merger** | a proposal between two leaders that one company's members become the other's; each member's membership is their own to accept |
| **Collapse** | dues unpaid, the lease lost, the leader dead with no successor |
| **A monopoly** | one store holding the only copy of a book whose recipes the floor wants |
| **A recruited or protected master** | a smith whose `player-skill` beliefs are high in many heads, a member of one company and proposed to by others |

A group's **reputation** is a fact people hold about it, as a person's is
(`group-reputation(group, aspect)`, an opinion with no truth). It is written when a
member's act writes a memory about that member, and spread like any belief. A
company can be distrusted for what one of its members did.

There are no NPC factions, except the two elf peoples the third floor's quest
gives. There is no crime: nobody is robbed and nobody is killed by a player.

### 5.6 Guild histories

`worldlab guilds <RUN>` writes, for every company and guild that ever had five
members, a history in the form of §1's second example: founding and its causes,
each joining and leaving with its top reason, policy changes, what it held alone,
raids called and what they cost, how it ended. It is reviewed as biographies are
(§13), and `worldlab cast` gains a column for whose company each cast member ended
in.

## 6. Subcampaign C: builds

### 6.1 Skills

The single `combat` skill goes (decision 6). In its place a **weapon skill** per
weapon type, whose proficiency is the family proficiency the battle engine already
reads and grows by use: one number where there are now two. A person may swing a
weapon whose skill they have not slotted. They do it untrained: its plain
techniques only, at no proficiency.

Beside weapon skills stand the crafts and gathering skills enrichment built, and
**support skills**. Every support skill is one of three things and names its reader:

| Support skill | Is | Read by |
|---|---|---|
| Searching (exists) | a person stat and a perception stat | hidden routes, chests, traps, reading a blow |
| Hiding | a person stat, `notice` | encounters met on a road or while exploring (the least hidden of a party counts); leaving a boss room one has only looked into (§7.3) |
| Acrobatics | a build node | recovery after a dodge; the contest of fleetness when breaking off |
| Shield | build nodes | interception for an ally; guard against a read blow |
| Light armor, Heavy armor | a build node each | the stamina a mail or plate coat costs someone untrained in it. Armor is the strongest thing in a fight today and costs nothing but col; this prices it |
| First aid | a verb's quality | `treat`: wounds set by a trained hand mend faster; binding a bleeding ally inside a fight |
| Battle healing | a person stat, `hp-recovery`, and a build node | hit points between fights; vitality regained late in a long one |
| Extended weight | a person stat, `carry` | what one person brings back from a labyrinth |
| Bargaining | a person stat, `haggle` | the spread a market takes (§9) |
| Martial arts | the weapon skill of the empty hand | open only to those the second floor's master has taught (§6.2) |

Sixteen weapon skills counting the empty hand, ten support, five crafts and
Fishing: thirty-two skills for two to four slots. Which a person takes comes from
their sheet (an aptitude is a standing reason), their career, and what their company
lacks, scored as career choice is now.

### 6.2 Techniques

Each weapon type already defines its techniques and the proficiency each asks for
(the sword's Slant at 300, Sonic Leap at 350, Horizontal at 400, Vertical at 450).
Three changes:

- **Known.** A type's ordinary techniques become known as proficiency passes their
  threshold, as now. Its **rare** techniques are knowledge, on the machinery recipes
  use: learned from a manual (a book), from someone who knows it (a lesson), or from
  a quest. A rare technique known by three people in a world is three people's secret.
- **Carried.** A person carries a loadout of three to five of the techniques they
  know. Two sword users of one level who chose differently fight differently, and a
  doctrine picks among what is carried.
- **Changed in town.** A loadout is set in a safe place. It costs nothing but the
  thought, and it is what a briefing can ask of someone: "bring the leap, the lord
  backs off".

```kdl
skill "martial-arts" {
    title "Martial Arts"
    kind "weapon"
    weapon-type "unarmed"
    describe "Fighting with the hands and feet as a trained art. Nobody takes it up; a hermit on the second floor teaches it to those who finish what he sets them."
    taught-by quest="The Rock That Would Not Break"
}

book "Low Guard, High Line" {
    tier "rare"
    describe "A fencing master's notes on answering a heavy blow from underneath. One exercise in it cannot be learned from the page by anyone below an Adept."
    teaches technique="rising-counter" needs-skill="rapier" needs-rank=3
    found chest="The Armory Under Taran"
}
```

### 6.3 Build nodes, finished

The engine's spec nodes become real: a node's modifiers and triggers are applied,
not only its abilities granted, and the dominance lint that exists runs on real
content. Nodes come from three places and no others: a slotted support skill at a
proficiency rung, a knack on the sheet (enrichment), and a made piece of gear of
rare tier or above. No node is a flat bonus ([BATTLE.md](BATTLE.md) §4.12).

### 6.4 Positions

A **position** is what a build does in a line: vanguard, guard, breaker, duelist,
skirmisher, scout, finisher, support. (The word *role* is kept for §8.) A position
is recognised from a build by a content rule, and nobody has one assigned:

```kdl
position "guard" {
    describe "Stands between a blow and the person it was meant for."
    wants skill="shield" rank=2
    wants node="interpose"
    wants armor="heavy"
    doctrine "guard"
}
```

Three readers. A leader assigning tasks (§7.4) matches tasks to the positions they
*believe* their members hold, from `player-skill` beliefs, and can be wrong. A
person's doctrine follows their position, on enrichment's per-person doctrine.
`worldlab` reports composition, and F2's gate is that composition measurably matters.

### 6.5 Tempering

Tempering becomes canon's five kinds. A piece has a fixed number of **attempts**
(its base plus its grade, replacing maximum plus). Each attempt names a kind and
spends one, succeed or fail.

| Kind | In a fight it changes |
|---|---|
| Sharpness | the quality a blade's edge enters at |
| Quickness | startup and recovery of its techniques |
| Accuracy | where an aimed blow lands; a thrust's chance through a gap |
| Heaviness | what it does to poise and to armor, at a cost in stamina |
| Durability | how much a fight takes from it |

Each is a recipe under `make`, so each has a difficulty, a fuel bill and, past the
third success, a key of the piece's floor. A sword is "+5: 3S 2Q", and the
commission that made it was a decision by its owner about how they fight, on a
piece that can take only so many.

```kdl
recipe "temper-quickness" {
    craft "smithing"
    station "forge"
    works-on "weapon"
    temper "quickness"
    difficulty 380
    minutes 60
    fuel "metal" 8
    key-after 3
    in-book "The Apprentice's Hammer"
}
```

### 6.6 The build tournament

`battlelab tournament --builds` runs every authored reference build (a weapon type,
a slot set, a loadout, a temper line) against every other and in mixed parties of
three against the floor's packs, and fails as the doctrine tournament does: no build
may win seven in ten against four fifths of the field, and no support skill may be
absent from every build in the upper half.

## 7. Subcampaign D: the raid as a campaign

F0 makes a labyrinth deep and puts a field boss at its door. This subcampaign makes
getting through it, and through the boss, something people prepare for together and
can get wrong.

### 7.1 What a level holds

A level is a zone like any other (a band, a pool, a table of wandering groups) and
may also hold, authored per level: **rooms** (§7.2), **chests** (enrichment's), a
**trap** on its stair, and its stair down. Each is found by exploring, each is a
fact once found, and a chart of a level is a guide holding those facts. A company
that has mapped six levels holds something worth selling or keeping. A chart copied
from a copy, three hands from whoever walked it, is believed as weakly as any
third-hand fact, and a chart that says nothing of the deadfall on the fourth stair is
not wrong, only short.

### 7.2 Encounters

Today an encounter is a row in a zone's table: a creature and a count. A **room**
is an encounter as an authored thing.

```kdl
encounter "The Ringhurlers' Gallery" {
    at "Lapis Stair, Sixth Level"
    describe "A long hall with a balcony down one side. The ones on the balcony do not come down."
    ground "narrow"
    ground "overlooked"
    group "Taurus Ironguard" count=2
    elite "Taurus Ringhurler" count=2 kit="balcony-thrower"
    reinforce "Lesser Taurus Striker" count=2 when="first-elite-down"
    trap "portcullis" difficulty=560 springs="sealed-in"
    holds chest="The Gallery Strongbox"
    returns-after-days 4
}
```

Each field has a reader that exists. `ground` is zone tags, which the engine has and
no floor 1 fight uses. `reinforce` is the script that brings Illfang's sentinels,
let out of the boss room. An `elite` is a creature with a `kit`: a doctrine and
loadout of its own, which is where the engine's feints and call-outs finally meet a
world fight. A `trap` is found by Searching against its difficulty; unfound, it
springs, and what springs is a status the party enters the fight with (enrichment's
route for a condition into a fight) or the room's reinforcements at once. A room
blocks the stair behind it until it is cleared, and returns after some days.

### 7.3 Scouting

`fight-boss` gains an aim: to kill, or **to look**. A party that goes to look fights
toward leaving (the engine has escape as an objective), and getting out again is a
contest Hiding and fleetness decide.

What a look teaches changes one rule. Today everyone who lived through a phase holds
its pattern at full confidence. Instead each person brings out the **surest reading
they reached**: the engine already records how specifically each blow was read.
Someone who watched a technique land knows the pattern. Someone who saw its first
signs and ran holds the pattern those signs belong to, weakly. Every boss is written
with a false story whose techniques begin like a true one's, so a short look can
honestly bring back the wrong account, and two scouts can honestly disagree. The
belief store already marks such a fact `contested`.

An organiser facing a contested fact can send someone to look again, buy another
account, or go on the surer one. All three happen now for other facts.

### 7.4 Briefing, tasks, and afterwards

The loop, each step on a mechanism that is named:

1. **The call.** As now: announced two days ahead, sign-ups are commitments. A
   company leader's call also obliges their members (§5.1).
2. **The briefing.** At the muster the organiser briefs: one act that tells every
   member present the facts the organiser chooses (patterns by phase, the part to
   break, the loot rule) and gives each party a **task**. Late arrivals and those
   who were not listening go in on what they believed already.
3. **Tasks** are content, and each is the engine's existing orders under a name:

   ```kdl
   task "hold-the-boss" {
       describe "Stand in front of it and stay there."
       suits "guard"
       suits "vanguard"
       order "engage" target="boss"
       order "retreat-at" share=250
   }

   task "reserve" {
       describe "Wait at the door. Come in when a third of the line is down."
       enters-when "line-down" share=333
   }
   ```

   The others: `take-the-adds`, `break-the-part`, `cover-the-rear`. An organiser
   matches tasks to parties by the positions they believe those parties hold (§6.4).
4. **Inside.** Nothing new decides the fight. Knowing a technique is being able to
   time it; a party briefed with the wrong pattern times the blow for the wrong
   moment. A leader whose doctrine sees a phase that was not in the briefing may
   order the retreat, and whether the line holds long enough to leave is the fight.
5. **Afterwards.** Everyone who lived has seen what was true. Each belief that the
   briefing gave and the fight contradicted is a `misinformed` event against the
   organiser, at one hop, by the rule that exists. The organiser's own belief was
   told them by a scout, and the same rule lays theirs at the scout's door. The
   corrected pattern is a tracked fact and its spread is drawn by `worldlab fact`.
   Loot follows the rule the briefing gave; the last-attack prize and its envy are
   unchanged.

A raid's `prepared` plan, agreed by rule, is deleted. What a raid believes is what
its members were told and remember.

### 7.5 Two quest graphs, and no more

A quest today is: bring this many of that here, receive this. With `after`,
`excludes` and `side` (§3.6) it can be a short chain with one fork. Two are written.

**The founders' commission** (the guild quest, canon). Three steps given in Zumfut:
carry a sealed letter through the Mistwood to Dessel; bring back the signet of a
captain lost in the labyrinth's third level; stand surety with a thousand col. Its
reward is a charter (§5.3). Any number of people may be on it at once.

**The war in the mist** (the campaign quest, canon's Elf War). At the Elf Frontier a
forest elf and a dark elf are found fighting, and whoever comes on them takes one
side's first quest, which excludes the other's for good. A side is one byte on a
person. Three things read it: which of two hidden camps admits them (a safe place
with a vendor, a book and a key no shop sells); which of the frontier's elves stand
aside for them; and what the last step pays. A camp admits a person, not a party: a
company whose members chose differently cannot rest under one roof on the frontier,
and nobody wrote what that does to it.

```kdl
quest "The Jade Key" {
    location "Moonroot Camp"
    describe "The dark elves' quartermaster wants three forest signets and will not say why."
    after "A Knight in the Mist"
    side "dark-elves"
    excludes "The Kingfisher's Feather"
    needs "Forest Elf Signet"
    quantity 3
    reward "Queen's Leave"
}
```

Nothing here declares an outcome. A quest pays a thing or opens a door; observe
storylets recognise what people did with it. Event storylets stay unbuilt: the game
layer acts through a quest giver, which it already has.

## 8. Subcampaign E: relationship roles

A tie today is four numbers and four memories. It has no word for what two people
*are* to each other. A role is that word, recognised by rule from the holder's own
side of the tie (§3.4), the way a lifestyle trait is recognised from a life.

| Role (holder toward other) | Recognised from the holder's edge | What reads it | Lapses |
|---|---|---|---|
| **apprentice** / **mentor** | three lessons taken from them / given to them | a lesson between the two takes less time and teaches surer; the apprentice values the mentor's proposals; a mentor asked to teach a rival company's member weighs it | no lesson in six weeks |
| **partner** | twenty won fights beside them in a fortnight, in a group of three or fewer, and fond of them | in a fight: the status *beside a partner* (covers them; takes over their foe with a shorter recovery, canon's Switch); out of one: values their invitations, keeps promises to them, will not join a company that will not take both | three weeks apart |
| **rival** | twice beaten by them to something a goal of the holder's named: a quest reward, a last attack, a named fish, a dwelling, a commission | accepts one more level of risk while they are believed ahead; refuses their proposals; a win over them eases stress | the holder passes them, or two months |
| **debtor** / **creditor** | a `Pay` between them past its first window | the creditor gives no further credit and says so; the debtor's unpaid debt is enrichment's stress cause, weighted by the tie | paid, or written off |
| **saved by** | the `saved` memory that exists | keeps promises to them; covers them in a fight; a refusal costs the refuser more | never; it fades in level |
| **bereaved of** | the other is dead, and was a partner, mentor, apprentice, or simply dear | how long enrichment's grief lasts and how deep, by which; the edge to the dead is kept; the bar for the same role with someone new is raised | by level, over weeks |

```kdl
role "partner" {
    describe "Two people who keep choosing to fight side by side, and are better for it."
    counts "fought-beside" window-days=14
    level "I" at-least=20
    level "II" at-least=60
    level "III" at-least=150
    needs "affinity" at-least=300
    lapses-after-days 21
    in-a-fight "beside-a-partner"
    modifier stat="keep-score" kind="flat" amount=300 per-level=#true
    bereaved-as "lost-a-partner"
}
```

Every effect is a modifier on a person stat, a battle status the bridge applies at
the start of a fight (as it applies a condition), or a term in a proposal's score
with its reason recorded. No role has a rule of its own.

**Known to others.** `tie(a, b)` is a fact whose value is a role: seen (two people
who fight as partners are seen to), told, sold, wrong. A recruiter who believes two
people are partners proposes to both. An organiser keeps believed partners in one
party. Someone with bad news about a person knows who to tell.

**Not here.** Romance and marriage (decision 7). Enmity as a role: it is what low
trust and affinity already are.

## 9. Subcampaign F: local markets

Today a vendor sells any quantity at one price for ever, and buys the same way.
After enrichment, bulk is five stocks and "metal is nine col a unit in Tolbana this
week" is a sentence the world can almost say. This subcampaign makes it true.

```kdl
market "Tolbana" {
    describe "The labyrinth town. Smiths burn metal faster than anyone brings it down."
    stock "metal" holds=400 rests-at=120 base=9 restock=20
    stock "hide" holds=300 rests-at=200 base=4 restock=30
    good "Herbal Draught" holds=80 rests-at=60 base=50 restock=15
    good "Blank Page" holds=120 rests-at=100 base=20 restock=20
    board 32
}
```

- **Finite, and it moves.** A town holds so much of each stock and each listed good.
  The price is `base` through one content curve of how full the shelf is (§3.5).
  Twenty raiders buying draughts the night before a raid pay more for the last than
  the first. Forty hunters selling hide in Horunka sell the last for little.
- **It rests.** Each day start moves every quantity toward its resting level by its
  restock. A town recovers from a raid in days, not hours.
- **Col stays conserved.** A sale to a town is a source and a purchase from it a
  sink, as now, at the price paid. Carrying between towns brings col in only while
  the far shelf has room, and filling it lowers what the next load earns, so a
  trade route is worth something and cannot be farmed.
- **Price is belief.** What a stock fetches in a town is seen by standing there and
  is otherwise a belief that ages (`stock-price(location, stock)`, decaying as
  `vendor-price` does). A merchant plans against what they last saw or were told,
  walks the road, and finds out.
- **The board.** Enrichment's `order` proposal ("an Alpha Fang, 400 col, by market
  day"), posted to a town in place of a person. Anyone standing there reads it;
  whoever fills it meets the poster under the ordinary exchange commitment. A board
  is how a key hunter finds work and how a smith shows what the front is short of.
- **Shops set their own prices.** A shopfront's tenant prices each thing they stock
  (`set-price`). The town's price is their competition, not their rule.
- **The gate.** Before it opens, a floor's two hubs are a labyrinth apart and their
  prices have nothing to do with each other. When it opens they are five minutes
  apart. The spread closes at the speed people learn of it and carry.

What it feeds: the Merchant career (its goal already abandons on
`no-profitable-trade`), the `material_price_spread` metric that exists, Bargaining
and `haggle`, orders, shopfronts, market day, and the floor lifecycle of §4.6.

There is no auction house, no listing seen from another town, and no price that
clears across the world. A monopoly is a store holding the only copy of a book. A
shock is a clear, a gate, or a raid's shopping. Neither is a rule.

## 10. A day, when it is all there

Urbus, day 104. The second floor fell nine days ago; the gate to Zumfut has been
open for eight.

> Half the lets in Urbus are empty and the Windward Arms has dropped its bunks to
> six col. Hide sold here for eleven a unit a fortnight ago. It is four this
> morning, and the man unloading three days' hunting at the stall believed it was
> still nine, because that is what he was told in Taran on Tuesday.
>
> In Zumfut the Blue Company has the fourth-level chart of the Mist Labyrinth and
> the Liberation Squad has the fifth. Each knows the other has it. Lind has put a
> standing order on the Zumfut board for "any account of the sixth stair, 600 col",
> and it has been filled once, by someone who had it from someone who walked it.
>
> Haru and Mio have fought beside each other every day since the Hornet Cave. The
> Squad wants Mio, who is the only living person to have read "Sinew and Horn", and
> has offered her a forge and no dues. She has said she comes with Haru or not at
> all. The Squad rests at the dark elves' camp, which will not have anyone under its
> roof who chose the forest elves. Haru did, on day 96, before he knew it would
> matter.
>
> Two parties went to look at Nephila Regina yesterday. One came back saying she
> spits to the left before she lunges. The other saw one lunge, from the right, and
> lost a man leaving. Kibaou is to brief in the morning. He trusts the first scout
> and has never met the second. The guard he means to put in front of her carries a
> blade with five attempts spent: three on durability, one on heaviness and one on
> nothing, by a smith who was learning.
>
> Over the fire in the Blue Company's leased hall, which will stop being theirs if
> Lind does not come back, is a rapier nobody there has the skill slotted to use.

Every sentence is a mechanism in this document or in enrichment, and a line some
biography or some guild's history could carry. None of it is an event.

## 11. Content, cards, and where it lives

```
content/
  rules/world/   skills.kdl (grown)  positions.kdl  policies.kdl  roles.kdl  tasks.kdl
  rules/battle/  nodes.kdl  kits.kdl
  arsenal/<type> gains its weapon skill; marks which of its techniques are rare
  floors/<n>/    labyrinth.kdl    levels, stairs, rooms, traps
                 field-boss.kdl   world side, battle side and words together, as boss.kdl is
                 markets.kdl      one market per town
                 quests.kdl       gains links and sides
                 library.kdl      gains manuals
                 bestiary/        rewritten, creature by creature
  pack.kdl       floors 1 2 3, each added when it passes
```

**Cards.** Two requests go out.

- **Pack 02, parts `floor-02` and `floor-03`**, already asked for by
  `docs/content/ENRICHMENT-PROMPT.md` and not yet received: the enrichment content of
  the two floors. Checked and imported in F0.
- **Pack 03**, asked for when F0 is planned in detail: for each of the three floors
  its rewritten bestiary, field boss and boss with a false story; its labyrinth
  levels, rooms, elites and traps; its markets; its manuals and rare techniques. And
  shared: the support skills, positions, tasks, policies and roles. New card kinds:
  `skill`, `technique`, `manual`, `node`, `position`, `task`, `policy`, `role`,
  `level`, `encounter`, `trap`, `kit`, `market`, `field-boss`, `quest-step`.

The checker refuses a support skill, policy option, role effect or encounter field
that names no reader on the closed lists (rule 7), as it refuses a rare material no
recipe asks for.

## 12. Contracts this changes

| Where | Change |
|---|---|
| World pack | `floors 1 2 3`; labyrinth levels; `bars` and `opens-with` on edges and bosses; field bosses; skills with a kind, a weapon type and modifiers; rare techniques and manuals; positions; policies; tasks; roles; encounters, traps and kits; markets; `after`, `excludes` and `side` on quests; five temper kinds. `PACK_FORMAT` bump. |
| Battle pack | spec nodes defined and their modifiers applied; kits; reinforcements and entry statuses on ordinary encounters; reserve entry for a side; a reading-based confidence on what a fight teaches. `battlelab tournament --builds`. |
| Per-person state | skill slots 2 → 4 (+4 B); technique loadout (10 B) and known techniques (≤ 32 B); group reference and rank (5 B); quest side (1 B); two roles and three counters on each edge (14 B an edge, ≤ 900 B). `combat` proficiency and the `Raid.prepared` plan are removed. About 1 KB a person at the bounds. `SAVE_FORMAT` bump. |
| World state | groups (≤ 3 KB each: members, officers, purse, store, pool, ledger, policies); markets (about 200 B a town); which gated edges are open; cleared rooms and sprung traps; raid tasks and reserves (≤ 64 B a raid); a floor counter in place of one end flag. Item instances: `plus` becomes five temper counts and attempts left (+5 B). Item owner gains `Group`. |
| Invariants | col conserved over wallets **and purses**; every item has one owner, which may be a group; a person belongs to at most one company or guild; every membership ends in one terminal state. |
| Protocol | `SelfStatus` gains slots, loadout, group, rank, roles, side; the observation gains the local market and board, and a group's policies and pool for a member; the fight request is unchanged. `PROTOCOL_VERSION` bump. |
| Verbs and acts | new: `found-company`, `charter-guild`, `leave-group`, `set-group-policy`, `appoint`, `pay-from-purse`, `pool`, `consult`, `brief`, `set-loadout`, `post-order`, `set-price`; `fight-boss` gains an aim; `store` (enrichment's) takes a group. Proposal kinds new: `membership`, `alliance`, `merger`. Gone: nothing but what enrichment already removes. Each new one with content definition, resolver, tests, chronicle template. |
| Facts | new kinds `group-policy`, `group-member`, `group-reputation` (an opinion), `tie`, `stock-price`, `room`, `level-trap`. `boss-pattern` learned at the confidence of the reading. `route` gains a truth that can change. Caps restated (§4.7). |
| RNG | new tags `GroupNames`, `Trap`, `Market` (reserved; restocking draws nothing as planned), appended. Fights in rooms use `BattleSeed` as every fight does. |
| Run and evaluation | the highest floor as a run parameter; `EndReason::FloorCleared` ends a run only for that floor; the day cap and the speed and memory gates of §4.7; the emergence gates of [mvp/README.md](mvp/README.md) re-stated for three floors and, if decision 4 is taken, for two hundred players. |
| Docs | VISION principle 1 (floor 2 is built); mvp/README scope and gates; floor1.md §§2, 6, 11, 12 and new floor2.md, floor3.md; agents.md §3; knowledge-and-social.md §§2, 7, 10; BATTLE.md §4.12, §9 and STATUS; architecture.md budget table; worldlab.md metrics; DECISIONS. |

Invariants that do not move: integers only; ordered iteration; decisions see only
the view; one verb, one definition; no rule asks whether a player is human, is
cast, or leads anything.

Two places where this plan presses on those and what it does about it:

- **Roles feed decisions, and recognition usually may not.** An observe storylet
  reads truth and the chronicle and so may never reach an agent. A role is therefore
  not recognised that way. It is computed from the holder's own edge by world code
  at their review, as trait drift is, and is their own state. It cannot leak what
  the other person thinks, and two people may disagree about what they are.
- **A group has state that many people change in one instant.** Purse, store, pool
  and market are mutated only by acts, in the scheduler's existing total order.
  Nothing about a group is evaluated in parallel, and a pool is read as told facts
  with provenance, never as truth.

## 13. Plan

Each milestone ends with tests green and a ten-seed `worldlab batch` compared with
the one before it, as in enrichment. From F0 on a batch is ten seeds of the
three-floor world. Standing rule from F0: the third floor clears in at least 7 of
10 worlds, no more than one stalls, and the front-advance share (§4.6) does not
fall.

The floors come first because everything else needs their time. Then companies,
which are cheap on the household and which every later milestone uses. Then builds,
so that the people a raid is made of differ. Then the raid, which needs both. Then
guilds, whose quest the raid milestone built. Roles and markets depend on nothing
after F1 and can move earlier; they come late because they are the easiest to judge
once the rest is there.

| # | Milestone | Builds | Done when |
|---|---|---|---|
| **F0** | **Three floors, each longer** | raid recruitment fixed first; labyrinths as chains of levels with stair difficulty; a field boss barring each; `boss-strength` read by organisers; bosses calibrated to a company of real size in made gear; floors 2 and 3 rewritten, swept and listed; pack 02's `floor-02` and `floor-03` imported for every kind enrichment built; the stair, the gate, the highest floor and the new end; belief caps; the lifecycle and front-advance reports; the restated budgets; every enrichment gate recorded as unmet for want of time, measured again | median first clears in the windows of decision 2 (floor 1 day 45 to 75; each later floor 30 to 60 days after it opens; the run 120 to 200) and 7 of 10 worlds clear the third; at most 1 of 10 stalls; the clearing raid on floor 1 is twelve or more at the median; the front advanced on at least seven days in ten before each clear and never stood still for more than a week at the median; deaths per hundred player-days no higher than before on floor 1; the gates of §4.7 pass; each re-measured enrichment gate passes or is recorded as failing for a reason other than time |
| **F1** | **Companies** | the group on the household; membership as a commitment with dues and the call; purse, store and ledger; the five policies and their readers (the loot rule among them); the pool, `pool` and `consult`; group facts and reputation; joining and leaving scored with reasons | by day 40 at least two companies of five or more exist in 8 of 10 worlds, with the cast on and off; no company holds more than three fifths of the living front in most worlds; a member leaves citing a named grievance in most; dues are broken and remembered in most; a pooled fact reaches someone who then acts on it in most; a store emptied by someone leaving is recognised in some and not in all |
| **F2** | **Builds** | weapon skills in place of `combat`; ten support skills, each with its reader; slots at 1, 6 and 12; known and carried techniques, manuals and lessons; spec nodes applied; positions; per-person doctrine following position; five temper kinds and attempts; the build tournament | six builds are each held by a twentieth of the living at day 60 in most worlds; no build fails the tournament; every support skill is slotted by someone in most worlds and its measured effect has the sign its description claims; of two same-level users of one weapon type, fewer than half carry the same loadout; mixed-position parties lose fewer members per fight than same-position parties of the same levels, beyond noise; each temper kind is at least a tenth of all tempering |
| **F3** | **The raid as a campaign** | rooms, elites, kits and traps; charts carrying them; `fight-boss` to look; reading-based confidence; the briefing and tasks in place of the agreed plan; reserves; orders issued in world raids; blame through the briefing; the two quest graphs as content, without the charter's use | conflicting accounts of a boss exist before its first raid in at least 5 of 10 worlds; a raid is lost to a wrong briefing in at least 2 and at most 6 of 10, and where it is, the correction reaches half the next raid before it musters and the blame names a person; briefed-true raids clear more often than briefed-wrong ones in the world batch, beyond noise; a clearing raid has three or more parties with tasks in most worlds; a chart is sold or pooled in most; both sides of the war in the mist are chosen across ten worlds and neither in more than seven |
| **F4** | **Guilds** | the charter and `charter-guild`; the hall; succession; officers and named powers; the emblem; `alliance` and `merger`; `worldlab guilds` | the founders' commission is finished in at least 8 of the worlds that reach the third floor, and two guilds exist in at least 6; at least two organisations each put four or more members into a clearing raid in most worlds; a schism or a merger in at least 5 of 10; a guild outlives its founder in at least 3; someone leaves one organisation for another carrying what they consulted in at least 5 |
| **F5** | **Relationship roles** | the role on the edge and its counters; the six roles; the partner status in fights; `tie` as a fact; role terms in proposals, grief and risk | each role appears in at least 7 of 10 worlds; partnered pairs lose fewer members per fight than unpartnered pairs of the same levels and tenure, beyond noise; a tenth of partnerships end otherwise than by death; a rivalry over a named scarce thing in at least 5; a role is named in a third of biographies |
| **F6** | **Local markets** | markets, the curve, resting and restock; `stock-price` beliefs; the board; shop prices; Bargaining; the merchant's methods re-pointed at believed spreads | before a gate opens, some stock differs by three tenths between two towns it will join, in most worlds; within fourteen days of opening the spread is under an eighth in at least 8 of 10; col is conserved in every run; someone earns a third of their income carrying in at least 7; a fifth of the living move their address to the new hub within three weeks of its gate in most worlds; someone sells on a stale price in most; one store holds the only copy of a wanted book for two weeks in some |
| **F7** | **Telling and tuning** | chronicle kinds with templates and weights; biography chapters (a company, a partner, a rival, a briefing, a trade); guild histories in the HTML history; observe storylets (the schism, the poached smith, the scout nobody believed, the briefing that killed, the partner who would not come alone, the town the front left, the stale price, the charter that was bought); epithets for organisations; codex; the economy pass over three floors; docs | the hundred-biography review grades "shaped by relationships" and "persistent across time" higher than at the end of enrichment; guild histories pass their own review (a cause for each founding, reasons for turnover, an end that follows); all hard gates pass |

What can go wrong, and what watches for it:

- **A longer floor that is only a slower floor.** People idle, the front waits for a
  fifteenth person who never comes, worlds hit the cap. The front-advance share, the
  longest still run, the idle share and the stalled count (§4.6) are reported at
  every milestone, and F0's gate is on them and not only on the clear day.
- **F0 leans on the weakest system.** Raid recruitment is the known cause of stalled
  worlds (one organiser calling hundreds of raids nobody joins), and asking for
  twelve where two sufficed makes it worse before anything makes it better. It is
  F0's first task and has its own measure: calls answered by enough to form.
- **A hundred is too few.** With a fifth dead and two fifths never leaving town, a
  third floor may have thirty people fighting. Two organisations and a raid of
  twelve cannot both come out of thirty. Decision 4.
- **One company eats the world.** If joining the largest is always right, there is
  one company and no politics. Dues, closed admission, store policy and rivalry are
  there to prevent it; F1's gate measures it.
- **A dominant build.** The tournament guards duels and small parties. The batch
  reports the build of everyone alive at each clear, and a world where nine in ten
  frontliners carry one is a failed F2.
- **Scouting that is never wrong, or always.** F3's gate has both a floor and a
  ceiling for that reason. If no raid is ever misled the false stories are not
  doing anything; if most are, nobody would follow a briefing.
- **Roles as buffs.** If everyone has a partner by day ten, partner is a bonus and
  not a relationship. The batch reports the share of the living holding each role
  and how long each lasted.
- **A market that can be farmed, or that nobody uses.** Col entering per player-day
  is compared at F6 with the batch before; so is the share of bulk sold to towns
  against sold to people.
- **Content that says who people are.** A position, a task, a role and a policy are
  all one step from "the tank" and "the traitor". The checker refuses any card of
  these kinds that names a person, and rule 5 is read against every one.
- **Decision cost and state.** Group and market state is small. The cost is in
  decisions: a weekly membership review, slot and loadout choice, a leader's
  briefing. Time per player-day is a gate from F0.
- **Size.** This is larger than enrichment on the code side and smaller on content.
  F0 stands alone as a release. F0 to F2 stand as one. After F2 the order may
  change.

## 14. Decisions

The owner took every recommendation below. Each entry keeps its reasoning and the
alternative it was chosen over. Where a number is called a proposal (pacing, the
restated gates, labyrinth depth) the decision is to start from it; F0 replaces it
with what the sweeps and batches measure.

1. **When a company may form, and what the charter adds.** From the first day, by
   proposal, with purse, store, policies and pool; the charter adds the hall in the
   guild's name, succession, ranked officers and the emblem. Recommended as written.
   The alternative keeps the pool and the treasury for guilds, as first sketched: it
   is closer to canon's ceremony and leaves organisations fifty days of a
   hundred-and-sixty to exist in.
2. **Pacing.** Proposed medians: floor 1 cleared on day 45 to 75; each later floor
   30 to 60 days after it opens; the whole run 120 to 200 days; day cap 450, and 150
   days on one floor is a stall. Recommended, with floor 3 expected toward the top of
   its window because the charter and the war in the mist live there. Canon took
   about four weeks over the first floor, ten days over the second and a week over
   the third. It could: its front was forty-odd of eight thousand, already drilled
   and above the content, and its story wanted to get on. Here the raid is refielded
   from the same hundred or two each time, and what this plan adds on the later
   floors needs weeks to be seen at all. So the plan follows canon in direction only
   (later floors shorter than the first, because the front arrives organised) and
   reports whether that happens without being tuned to.
3. **The restated gates** of §4.7 (speed, state growth, the split history, the day
   cap, belief caps). All are proposals to be replaced by measured numbers in F0.
   Recommended as starting points.
4. **Population.** Recommended: **two hundred** from F0. F0 recalibrates pools,
   dwellings, markets and raid size whatever is chosen, and doing it twice costs
   more than doing it once; the cast falls from a fifth of the world to a ninth,
   which is healthier; a run costs twice as much and stays inside §4.7. The cautious
   choice keeps a hundred through F0 and commits now to the test: if the median
   world reaches the third floor with fewer than forty people who fought in the last
   week, the population doubles before F1.
5. **Whether the run goes on after the third floor falls.** Recommended: it ends,
   as now, after the final event has applied everything a clear causes. A world with
   no floor above it has a front with nothing to do, and the first two floors
   already show a floor's whole life. An epilogue of a fixed number of days is the
   alternative and is cheap to add later.
6. **`combat`.** Recommended: it goes outright. Its one reader moves to the weapon
   skill, which becomes the family proficiency. Kept as a general skill it would be
   the slot everybody fills first and nobody chose. Card pack 02's Combat aptitude
   and the Sparring hand's effect are re-pointed at "every weapon skill, a little".
7. **Romance and marriage.** Recommended: not now. Partner, with a household of
   two, already is everything canon's marriage does mechanically (a shared store),
   and a rule for who loves whom is the nearest thing in this plan to content
   declaring an outcome.
8. **Cast additions.** Recommended: the Legend Braves and Nezha come in as six
   friends who logged in together, which is a company on day one, with Nezha a smith
   who cannot fight. **No scam.** Crime stays out. A smith who keeps a commissioned
   weapon past its deadline is already a broken obligation that everyone treats as
   theft, and whether that happens is the sheet's business. Thinker and Yulier come
   in if the population is two hundred. Heathcliff stays out for enrichment's reason.
9. **A fifth slot.** Canon's is at level 20, which three floors barely reach.
   Recommended: not built; four slots is the structural bound until there is a
   fourth floor.
10. **How many levels a labyrinth has.** About eight is a guess that the sweeps and
    F0's batch replace. Recommended: start at eight on every floor and let floor 1
    be the one that is tuned.
11. **Floor 1's field boss.** Canon gives the first floor none. Recommended: write
    one from the kobolds so that the three floors share one structure; the
    alternative leaves floor 1's door open and makes its length rest on depth and
    raid size alone.
12. **Quests as storylets.** The two quest graphs are written as `quest` entries
    with three new fields, and the offers and recognitions around them as storylets.
    Recommended, because event storylets are not built and a quest giver is already
    the game layer's actor. Building event storylets for this is the alternative and
    belongs with field bosses that appear on their own, which this plan does not do.
13. **A raid's loot rule.** Recommended: the organiser states one in the briefing,
    from the same options a company has; a company's own rule governs only its own
    parties' fights.
14. **Order of F5 and F6.** They depend on nothing after F1. Recommended as
    written; if F0's worlds turn out to need a reason for the fifteenth person to
    come, partners move up beside companies.
