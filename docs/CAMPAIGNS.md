# Before the upper floors: seven campaigns

Status: **Seams complete; wave one implemented and integrated, final verification in progress.** Between the story campaign and the frontier's upper
floors sit seven campaigns. One is a short refactor. Six add systems the world should
have before it grows from three floors to ten: fights that swing, a mind that wears,
a name that travels and a world that judges, guilds, the small good things, and
courtship, marriage and fidelity. Relationships joins in wave three.

This document holds what the seven share: the run they are judged on, what a gate is,
how they meet each other without waiting on each other, and what they supersede. Each
campaign has its own plan.

| | Campaign | Plan | What it adds |
|---|---|---|---|
| **A** | Seams | [SEAMS.md](SEAMS.md) | decision code in its own crate, so the compiler keeps agents from the world; one gateway for chance; the places six campaigns would otherwise collide; a performance budget, met before anyone adds a feature ([PERF.md](PERF.md)) |
| **T** | Tempo | [TEMPO.md](TEMPO.md) | how a fight begins (notice, surprise, distance, first moves); morale that swings for everyone watching; a tide; acting together; a blow-by-blow that shows all of it and prose that keeps pace |
| **N** | Nerve | [STRESS.md](STRESS.md) | stress in five levels, each with a break and a lasting mark; stress dealt and healed in fights; the dungeon as a strain; home, bath, drink and company as relief; a greyscale bar |
| **R** | Renown | [RENOWN.md](RENOWN.md) | fame as who has heard what, and a posted figure; karma as the world's hidden judgment, leaning luck; crime: theft, witnesses, bribery, accusation; duels, killing, the marks, bounties; the few born evil |
| **G** | Guilds | [GUILDS.md](GUILDS.md) | the band as a guild of level nought; registration by fame and fee; levels, hall works and standards; ranks, orders, squads; plots and coups; pacts, feuds, red guilds |
| **W** | Whimsy | [WHIMSY.md](WHIMSY.md) | moments and being inspired, the journal, the named larder, the bout outside a fight |
| **L** | Relationships | [RELATIONSHIPS.md](RELATIONSHIPS.md) | gender, adult courtship, exclusive marriage, private consensual intimacy, fidelity and affairs, evidence and accusations, separation and widowhood |

## 1. Why these, and why now

The frontier plan calibrates each stage of floors against the front that will really
arrive. A front without guilds, without nerve, without names and without fights that
turn is not that front. Floors 4 to 10 tuned before these exist would be tuned twice.
So the order is: finish these on three floors, where a run is cheap, then build
upward.

The thesis the seven serve together is the owner's: **cooperation and community make
stronger members.** A person alone wears down faster (Nerve), is known by fewer
(Renown), fights without anyone to turn the tide for them (Tempo), and has no hall to
come home to (Guilds). Upper floors will be written to need strong guilds. Nothing here
makes a lone life impossible; it makes it cost what it should.

## 2. The run these are judged on

Four settings, all **temporary**, all lifted when the frontier's second stage (floors
4 to 6) begins:

| Limit | Value | Was | Why |
|---|---|---|---|
| Day cap | **180** | 365 | long enough to see bands become guilds and guilds quarrel; short enough that three seeds run while someone fetches coffee |
| Highest floor | **3** | 3 built, 10 planned | no new floor is listed in `pack.kdl` during these campaigns |
| Population | **1,000** | 200 | current canonical calibration population; historical campaign evidence retains its measured head count |
| Stall rule | **off** (set to the day cap) | 120 days on the first floor, 75 on a later one | measured on 2026-10-06: three of three worlds clear the first floor by day 40, lose more people to the second than it keeps, and are ended as stalled on day 102 to 115. With the rule on, no world reaches day 180 |

A run ends when the third floor falls or on day 180, whichever is first. **Clearing
is not a goal of these campaigns.** A world that never leaves the first floor is a
fine place to exercise a guild. That is not hypothetical: today the front dies on
the second floor, and for these campaigns that is left alone. It is the frontier's
problem, and guilds are part of its answer.

The frontier's F0 exit gates (clear windows for floors 1 to 3, seven of ten worlds
clearing the third, the stall count) are **suspended** for the length of these
campaigns, not met and not failed. They are owed again before floors 4 to 6.

### The exercise profile

Some of what is built here needs time or luck to happen at all: a guild needs fame,
a coup needs a grievance, a killing needs a killer. Where a mechanism would not be
seen inside 180 days at its intended numbers, the numbers are eased so that it is.

- The intended numbers are what the content tree holds.
- The eased numbers live in **one overlay**, `experiments/exercise.kdl`, applied by
  `make run`, `make probe` and `make exercise`. Each line in it carries a comment
  naming the intended value and the campaign that eased it.
- The overlay is the list of what is owed. Deleting a line restores an intended
  number; deleting the file ends the easing. The frontier's second stage calibrates
  every number it still holds.

Each plan lists what it eases. The rule for adding a line: the mechanism did not
happen in two of three seeds at the intended number. Easing is never used to make a
number look good, only to make a thing occur.

## 3. What a gate is

The owner's instruction is that feedback stays tight and gates stay light. For every
milestone in every one of the seven plans, the gate is exactly these three things:

1. **Focused checks pass while implementing.** By the owner's current execution
   order, `make ci` waits until canonical balance and waves two and three are
   complete; then `check`, `test`, `determinism` and the battle suites must pass.
2. **`make exercise` shows it happening.** Three seeds, 180 days, three floors, the
   exercise profile. The milestone names a handful of counters (a chronicle kind, a
   state that was reached, a panel that has rows). Each must be above zero in at
   least two of the three seeds; one marked *rare* needs one seed.
3. **The owner reads one history.** `make run SEED=1`, and the milestone's new part
   of the page says what happened in words a reader follows.

Explicitly **not** gates here: clear rates and clear days; any window or rate
("between 2 and 6 of 10"); ten-seed batches; comparisons "beyond noise"; biography
reviews; balance beyond keeping the existing battle suites green; the emergence
checklist.

One more thing is gated, because it is what keeps the loop tight: **the performance
budget** of [PERF.md](PERF.md). `make exercise` prints it. A milestone inside the
budget says nothing; one over it reports its cost; one past the stop line (a
simulation over 45 s a seed, a gate run over three minutes) does not merge until it
is back under.

What is observed and not gated is written down. Each plan ends with a **seen, not
gated** list: numbers worth watching (does the side that swings first always win; is
one guild eating the world; does anyone ever reach level V). They are printed by
`make exercise` beside the counters and decide nothing.

**Current implementation run (owner instructions, 2026-10-07).** Wave one used
compiler checks and focused behavior tests in its separate worktree lanes. The
current order is canonical 1,000-player balance, wave two, then wave three,
including Relationships. Full CI waits until all three are complete. The accepted
performance work remains the reference; Seams retains its completed checks.

Working loops, fastest first:

| Loop | Command | Takes | For |
|---|---|---|---|
| a fight | `battlelab narrate`, `sweep`, `html` on a scenario | seconds | everything in Tempo, the battle half of Nerve and Guilds |
| a smoke | `make probe` (three seeds, 60 days) | under a minute | does it run, does it record |
| the gate | `make exercise` (three seeds, 180 days) | budget 90 s ([PERF.md](PERF.md)) | the counters above |
| a read | `make run SEED=n` | one seed | the page |

`make exercise` is new and belongs to Seams (A0). It is `make probe` with the day cap
at 180 and a table of named counters in place of the acceptance script.

## 4. How the campaigns meet

Six feature campaigns will each want to reach into the others: a great
blow should ease stress, raise fame and count for a guild. If each reached in through
Rust, every campaign would wait on every other. They meet through **content on
things that already exist**, so that one campaign names what another reads and
neither imports the other.

| Seam | Owned by | How another campaign uses it |
|---|---|---|
| **A chronicle kind's consequences** | each owner below | A chronicle kind already has named roles and typed fields. It gains three optional lines: `strain`/`ease` (Nerve), `deed` (Renown), `karma` (Renown), each naming a role. `World::record` applies them. Tempo makes "turned a fight" a deed by writing one line on its kind |
| **What follows a person into a fight** | the bridge, as today | A world condition may mirror a battle status. A guild's standard, an inspired mood, a stress level and a mark all enter a fight as conditions. Nothing new crosses the bridge by another road |
| **What comes out of a fight** | the bridge, as today | Rule-level facts the engine emits become chronicle kinds; persistent gauges carry out. Tempo adds facts; Nerve and Renown read them through the first seam |
| **A draw made for or against someone** | Seams, then Renown | One function draws every chance that has a person it favours or harms, named by a content `chance` row. Karma leans it there and nowhere else. Whimsy's moments and Nerve's breaks are rows |
| **A stat and its modifiers** | content, as today | Hall works, standards, marks, moods and ways of life are modifier lists on stats that exist. A new stat names its reader |
| **A panel of the history** | Seams | One file a panel under `crates/worldlab/src/report/`, listed once. A campaign adds a file and a line |
| **A stress cause, a deed kind, a chance, a standard** | content | Rows, not Rust enums. Nerve's first milestone moves stress causes from an enum to rows for this reason |

Four files are still shared and will collide; the rule for each is fixed here so that
nobody negotiates it mid-merge:

- **Version constants** (`SAVE_FORMAT`, `PACK_FORMAT`, `BATTLE_PACK_FORMAT`,
  `NARRATION_FORMAT`, `PROTOCOL_VERSION`). Whoever merges second takes the next
  number. Runs and snapshots are never migrated, so no order matters.
- **The ID locks.** They are generated. On conflict, take either side and run
  `make content`.
- **Append-only enums** (`RngTag`, battle `EventKind`). Whoever merges second
  appends after. Nothing is ever renumbered, and no campaign reserves a number.
- **`Player` and `World`.** Each campaign's state is one struct in its own module
  and one field on `Player` or `World`. Seams arranges the existing fields that way
  first, so that an addition is one line.

### What waits on what

Most of each plan stands alone. The couplings are few and are all in the later
milestones:

| Needs | From | For |
|---|---|---|
| N3 (stress in fights) | T0 (the ledger of gauge changes on the sheet), T2 (the swing) | a great blow easing the stress of those who saw it; stress shown beside each blow |
| R0 deed "turned a fight" | T2 | one content line |
| R2 (noticing a theft), R3 (ambush) | T1 (the opening) | a hand in a purse and lying in wait are both the opening's notice, not new rules |
| R1 (karma leaning a break) | N1 | one `chance` row |
| G1 (registration) | R0 (the Fame figure) | the Registry reads it |
| G2 (drills) | T3 (the switch, bonds) | a standard that quickens a switch |
| G5, R4 (prestige, red guilds, a bought vote) | G0, R3 | each other |
| W0 (inspiration relief, karma) | N0, R1 | two content lines |
| W2 (bouts) | T2 | a cook's nerve is a tide of one |
| L2 and L3 (discovered betrayal, care and bereavement) | Nerve, Renown, households and knowledge | authored event consequences and subjective memories; private events do not inform absent spouses |

So the work runs in three waves:

```
wave 0   A0 A1 A2 A3 A4                    T0 (changes no rule; needs only the battle crates)
wave 1   T1 T2      N0 N1 N2      R0 R1      G0          W0
wave 2   T3 T4      N3 N4         R2 R3      G1 G2 G3    W1
wave 3                            R4         G4 G5       W2 W3     L0 L1 L2 L3
```

Wave 1 does not begin until A4 passes: the budget is met on the tree as it is before
anything is added to it. Within a wave the campaigns do not wait on each other. A coupling whose provider is
late is left out and added when it lands: the consumer's milestone does not block.

## 5. What this supersedes

Each is a change of direction and has its entry in [DECISIONS.md](DECISIONS.md) D72.

| Was | Now | Where |
|---|---|---|
| Companies and guilds are the frontier's milestones F1 and F4; a guild is founded with a charter won on the third floor | The band is a guild of level nought; a guild is registered for fame and a fee. The third floor's quest pays the fee. [FRONTIER.md](FRONTIER.md) §5 and milestones F1 and F4 are replaced by [GUILDS.md](GUILDS.md) | GUILDS §1 |
| "Cohesion, morale and loyalty to a guild are not numbers anywhere" (frontier rule 4) | Still true of a guild's mind: nobody decides for a guild. But a member's own **standing** in their guild is a number of theirs, and a guild's **prestige** is the tally of what others hold | GUILDS §6 |
| Fame, karma, killing, and crime short of killing wait under *Society*, after the observer | They are a campaign here, theft and bribery included | RENOWN |
| "Stress shifts later behaviour through a deterministic threshold outcome (no random affliction table)" ([BATTLE.md](BATTLE.md) §4.8) | Each level crossed is tested by a keyed draw; what breaks is drawn from an authored table | STRESS §3 |
| Stress has one threshold that matters and does nothing inside a fight | Five levels; stress is dealt, healed and tested inside a fight | STRESS §4 |
| "No meter that kills" (VISION principle 2) | **Unchanged.** Stress never kills. A broken person may put themselves where something else can | STRESS §2 |
| Every world fight starts ready, on one band, with nobody noticed first | A fight has an opening | TEMPO §3 |
| Whimsy is a plan with no slot | It is the sixth campaign | WHIMSY |
| "Crates are boundaries, not folders" ([STRUCTURE.md](STRUCTURE.md)) | **Unchanged**, and it is why Seams adds two crates and not eight | SEAMS §1 |

The frontier's other subcampaigns are untouched and follow these: builds (F2), the
raid as a campaign (F3), then floors 4 to 6. Guilds' orders and Tempo's switch are
written so that F2's positions and F3's briefing add to them and replace nothing.

## 6. Decisions

Each plan ends with its own. The ones that shape all seven, as taken:

| Decision | Taken |
|---|---|
| A refactor first | Seams as cut in [SEAMS.md](SEAMS.md): two crates and four seams, behaviour-identical, with the performance budget met inside it. No crate a system |
| Eased numbers | One overlay, `experiments/exercise.kdl`. Intended numbers stay in the tree; the history's footer names the profile |
| Stress breaks | Every crossing of an armed level is tested; marks are permanent and deepen ([STRESS.md](STRESS.md) §3.2) |
| Founding a guild | Fame and a fee at the Registry. No charter; the third floor's commission pays the fee |
| A number for loyalty | Each member's own standing, which only they and the reader see. A guild has no mind |
| Breaks drawn at random | Yes: a keyed draw over an authored table, weighted by who the person is |
| The tide and the dice | The tide never touches a blow. It moves nerve and what fighters dare |
| How dark | Killing is in, rare, for extreme situations only, ruinous, and measured. Evil is an innate trait, explicit and rare. Crime is in: theft, witnesses, bribery, accusation ([RENOWN.md](RENOWN.md) §4, §5) |
| What the system marks | Blood only. Everything else is known through witnesses, which is what a bribe is for |

| Departing from the source | Permitted wherever it makes the world more immersive ([DECISIONS.md](DECISIONS.md) D73). Here: theft is not marked by the system, and a duel may be to the death |
| Surprise | Strong: no guard, no reactions, a late first move. First blood heartens whoever drew it |
| Declining a fight | A standing policy, defaulting to avoiding what looks stronger, so the weak who see first may walk away |
| Guild war | None. A feud is social; champions duel |
| Duels | To first blood, half strength or the death; public or private as the two choose; fame by the crowd, karma by the cause |
| Guards | Turn the marked away and nothing else |
| A coup under the founder's word | No lawful way: refuse, leave or wait |
| Marriage and fidelity | Relationships in wave three: one man and one woman, at most one active spouse each, adult mutual consent, private intimacy and evidence-driven consequences for affairs |
| Light below ground | A supply a party brings |
| Order | Seams and its budget first, with T0 beside it; then Nerve and Guilds, then Renown, then Whimsy, where the campaigns are not all worked at once |

Nothing that shapes the seven is open. What each plan still lists under its own
decisions is detail with a recommendation, taken as recommended unless the owner
says otherwise.
