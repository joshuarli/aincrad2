# Guilds: bands, halls, and who leads

This document covers bands and guilds: how a travelling company becomes a named
institution, what membership gives in a fight and out of one, and how rank, orders, purses
and rivalries work. Code: `crates/sim/src/{guilds,guild_admin,guild_works,guild_politics}.rs`,
`crates/sim/src/bridge/guilds.rs` and `crates/battle/src/guild.rs` (fights),
`crates/agent/src/agent/{bands,cohesion,guild_*}.rs` (native choices) and
`crates/protocol/src/guilds.rs` (wire types). Content: `content/rules/world/{bands,guilds,guild-standards}.kdl`
and `content/rules/battle/guild-standards.kdl`. Every size, fee, cost and threshold is
authored there (downgrade count and cohesion weights in `crates/base/src/calibration.rs`);
this document gives the shape and the reason.

## 1. Rules

1. **No group mind.** A guild never decides, believes or wants; its leader and officers do,
   from their own beliefs, through acts anyone could use. An aim is a fact members hold,
   standing is a member's own, prestige is other people's beliefs tallied.
2. **Stronger together, and only together.** A benefit found working for a lone member is a
   bug.
3. **Everything is paid for and can be lost.** A guild that cannot pay goes dark a room at
   a time.
4. **Authority is borrowed.** An order is weighed against the recipient's own regard for
   whoever gave it, and refused like any proposal.
5. **A reader for every number.** Every work, standard, policy and power names what reads it.

A person is in at most one band or guild, and a household besides. There is no guild war:
a feud licenses nothing the rules forbid, and champions settle by duel
([RENOWN.md](RENOWN.md) §5.1).

## 2. A band (level nought)

A band is a guild of level nought, separate from `Party` and `Raid`. Anyone may offer membership (`found-band`); acceptance creates the band or joins the
leader's. Leaving, dying and the run ending each end a membership exactly once, with the
reason. When a leader leaves, the lowest-ID member leads (a guild uses its rule, §6.2).

- **Dues** are a share of col earned after joining, in tenths, charged once per calendar
  week; birth purses, estates and returns from the common purse are excluded. A failed
  payment breaks that week's obligation and leaves the membership open. From level 2 dues
  are taken at the source.
- **Purse and store.** The leader sets `dues` and `loot` (`group-policy`), anyone puts money
  in (`give-purse`), the leader or a treasurer spends it (`pay-from-purse`). Members use
  the store at the band's address (`group-stow`, `group-take`) under the household store's
  rules; a stored unique item has `ItemOwner::Group`. The purse is inside col conservation
  and goes to the last member or their estate.
- **Loot** is `by-turn` (default), `by-claim` or `to-the-store`, applied to a unique drop
  when the whole winning party belongs to one band; store loot is carried until physically
  deposited. Band names are unique in a world: bank name, then epithet, then number
  (`BandRules::title`).

## 3. The ladder

### 3.1 Levels

Levels 0 to 5 are the `level` rows of `guilds.kdl` (member and officer caps, standards,
works, the prestige mark to reach it, the fee to raise it, a weekly fee). Capabilities
arrive by level, checked in the resolvers: level 0 is the band (purse, store, `loot`,
`dues`); level 1 adds a Registry name, a public rank badge, one hall, succession by rule,
all policies and the pool; level 2 squads and dues at the source; level 3 combat commands
(§5.3) and a second hall; level 4 pacts and feuds (§7.2). A leader raises the level at a
Registry once prestige (§7.1) has reached the next mark and the fee is paid.

### 3.2 Registration

A band's leader registers it in any town (the Registry is the town's game office,
[RENOWN.md](RENOWN.md) §2.5), unmarked, once the band has the registration member count,
prestige (`registration-fame`) and fee (`registration-fee`). The leader chooses the rule
(§6.2) and gains the `guild-founder` deed; a member's `GuildStatus` carries the shortfall.

### 3.3 Paying, and falling

At the weekly review a guild pays its level's fee, its works' upkeep and its halls' rent.
Falling prestige loses no level; consecutive unpaid weekly fees do
(`guild_missed_fee_downgrade`). The guild drops one level, members over the new size leave
(highest IDs first, not newest) with reason `Cost`, officers and standards are trimmed,
the latest-built works go dark and features above the new level are cleared. A hall whose rent
goes unpaid is lost and its works go dark. A guild can therefore be large and hollow.

## 4. What makes members stronger

### 4.1 Hall works

A hall is a dwelling the guild leases (`lease-hall`, steward power); a work is built in it
from the purse (`build-work`). Upkeep is paid in construction order; an unpaid work goes
dark and relights when paid. Each of the sixteen works (`GuildWork`) does something that
already exists in the world, for members physically present; the level caps how many.

- **Mess**: a shared evening meal for members present who have not eaten today or whose
  meal has worn off; eases stress in company ([STRESS.md](STRESS.md) §6.2). A cooked pot a
  present member holds is served first (eaten at once, not told), then store food. Native
  members cook for the table before it ([agents.md](agents.md), Food) and, with
  surplus and positive attachment, may deposit or buy a serving to stock an empty mess,
  yielding to living costs, promises and capacity.
- **Dormitory**, **bathhouse**, **infirmary**: a free home bed; the bath without the walk or
  fee; tended wounds mend faster. **Forge**, **workshop**, **kitchen**, **still room**: a
  free station of its craft, one grade better.
- **Library** (books held surer, lessons shorter), **yard** (weapon practice; sparring
  builds familiarity), **war room** (pool claims held surer), **memorial** (a wake eases
  more), **vault** (a larger store), **cellar** (drink kept outside store capacity;
  darkening either keeps what is stored but stops overcapacity deposits).
- **Trophy hall**: members fighting together start heartened while the guild has prestige.
- **Soup kitchen**: the one work that serves outsiders: after the mess, places for people
  in want, from a member's pot then the store; each meal is the server's `fed-the-hungry`
  deed, which the guild shares ([agents.md](agents.md), Charity).

### 4.2 Standards

A **standard** is how a guild drills. A guild holds as many as its level allows, chosen by
the leader (`choose-standard`; a change waits a cooldown). Eight enter a fight as a world
condition mirrored by a battle status, and the engine applies each only when a fellow
member of the same company fights on the same side. Four are read by world resolvers.

- **Battle** (mirrored statuses): *shield wall* (adjacent members guard a stage better);
  *switch drill* (switches between members are timed as if practised); *no one left behind*
  (a member covering a fallen member holds longer; leaving one strains everyone who did);
  *scouts' eyes* (the side's watch is its best member's plus a little per other);
  *one voice* (rallies and call-outs reach members at full strength whatever their tie);
  *iron discipline* (members break later, and are strained more by what they hold through);
  *fellowship* (stress taken beside members fades faster; also read by the world);
  *hunters* (members who have the drop start a technique already begun).
- **World**: *quartermaster* (before a joint departure from the guild address, store
  draughts go onto each member's belt in ascending member order, named in the ledger; solo
  and remote members get nothing); *the long road* (lighter travel fatigue with another
  member travelling); *open hand* (a purse payment to an outsider with two members present
  is a `guild-open-hand` deed); *blood oath* (makes an accepted attack order an admitted
  situation for an attack, [RENOWN.md](RENOWN.md) §5.2; only while the guild shelters, §7.3).

For experiments only, `withhold-combat-support 1` sends a company into a fight without its standards or its
combat orders (hearts still lift); zero as shipped.

### 4.3 What is shared

A purse, a pooled store, and a **pool** of what members know (`pool`, `consult-pool`). The
pool holds members' claims and preserves their sources. Membership copies no claim into
anyone's beliefs; consultation at the guild's address or any hall does, as the
contributor's testimony (surer with a lit war room). Charted places and open routes can be
pooled; consulting them neither charts the reader's map nor reveals a route the contributor
lacked. The pool is bounded (`pool-capacity`): admission removes the least recently confirmed claim not in it, then the weakest, then by
fact key, recording each removal. A capacity of zero is a guild without a pool: nothing is offered and nothing consulted (an experiment overlay sets it).
No `withhold-*` switch touches the pool. Those `tuning` switches (zero as shipped) exist for experiments only and take
other links out of the society, among them `withhold-combat-support` (§4.2).
The pool is not a raid's briefing either: at a raid's muster the leader and raiders tell one another
the boss patterns they hold by ordinary `Tell`, whatever their guild ([knowledge-and-social.md](knowledge-and-social.md#raids)),
and `withhold-muster-briefing 1` withholds that one.

### 4.4 Who they are to each other

A fellow member's proposal is worth `member-weight` more, read from each person's own tie.
Members also weigh **cohesion**, a personal attachment derived in decisions and never
stored (`cohesion.rs`; weights in `agent_scoring.guild_cohesion`): standing, held ties to the
leader, the leader's fame, loyalty, sociability and ambition times prestige, all bounded. It
weighs against leaving and moves attached members with surplus to fund an observed fee or
purse aim.

## 5. Rank, and orders

### 5.1 Ranks

`leader · officer · captain · member · recruit`, shown on a member as a public badge.

- A **recruit** is within the probation days (`probation-days`) and may not take from the
  store.
- A **captain** leads a **squad**: a standing party the marshal forms from a party the
  captain leads, re-formed each day from available co-located members; it leaves
  other parties, raids and work alone.
- An **officer** holds one named **power** delegated by the leader (`appoint`):
  **treasurer** (purse, guild bounties), **recruiter** (admits, lets go, casts out, invites
  from other companies), **marshal** (squads, muster orders, combat commands, attack
  orders), **steward** (halls and works), **quartermaster** (the power a blind-eye bribe
  asks to go unused) and **loremaster**.
- The **leader** holds every power not delegated, sets policy, chooses standards, raises
  the level and speaks to other leaders.

### 5.2 Orders and aims

A muster order (`guild-order`, by the marshal or a captain to a squad member) is a
commitment proposed by rank, accepted or refused like any proposal and kept or broken like
any obligation; work requests use ordinary commissions. A leader may set an **aim**
(`set-aim`): a boss, a place charted, the purse to a sum, or a number of recruits. It is a
fact members hold and weights their own career goals; it decides nothing for them, and
holders of a fall of the aimed boss stop pursuing it.

### 5.3 Commands in a fight

From level 3 the marshal (side-wide) or a captain (for their squad) publishes a combat
command (`set-guild-combat-order`): focus a target, hold the rear, or retreat at a share of
strength. It carries issuer, scope and expiry and is cleared at every weekly review. The
bridge hands it to each member's fight as an order whose authority is that member's held
respect for the issuer, zero when unknown; rank supplies eligibility and scope, not regard,
and each fighter's doctrine weighs it against their own judgment.

## 6. Politics

### 6.1 Standing

A guild has no loyalty number. Each member has their own **standing**, a stored total and
its terms reviewed weekly and projected only to that member: **benefits** (hall services,
squad ties), **costs** (dues, payments, contributions), **leader** and **name** (their own
relationship with the leader and beliefs about the guild's name), **grievances** (remembered
wrongs with a causal receipt) and three kept apart from liking: **legitimacy** (a vote
under the current rule and no grievance), **dependency** (no known outside option and their
home is a guild hall) and **coercion** (they confidently hold that the leader attacked them). The **outside option** is the
lowest-ID safe, affordable inn on their own map, reachable by open ways, away from the
guild's address. So a member can dislike a leader and accept the process, comply from fear
without granting legitimacy, or stay because the only bed they know of is the guild's. A
native member leaves when standing is below `leave-standing` and they have no backing
pledge, no dependency and no coercion. No member receives another's standing or private
pledge, so a leader learns who is loyal by what people do when asked.

### 6.2 The constitution

The rule, set at registration and changed only by the means it allows
(`guild-constitution`; under Council and Assembly a change opens a vote):

| Rule | Voters | Succession on a death or departure |
|---|---|---|
| **Founder** | none; the leader changes the rule directly | the named heir (`name-guild-heir`), else the lowest ID |
| **Council** | officers | the lowest-ID officer, else the lowest ID |
| **Assembly** | members past probation, the officers and the leader | the lowest ID |
| **Blade** | none; a duel decides | the lowest ID |

### 6.3 Plots, backing and meetings

- **Sounding out.** A member proposes to another, privately: back me (`GuildBacking`,
  optionally with col, which is a bribe: [RENOWN.md](RENOWN.md) §4.4). Both learn the typed
  fact `plot(guild, challenger)` when it is proposed, accepted or not; the hearer may keep
  it or tell it. Accepted backing is a commitment in a separate bounded ring of references
  shown only to its participants, so pledges do not displace ordinary work.
- **The meeting.** Under Council or Assembly a meeting (`call-meeting`) runs for
  `meeting-minutes`; unless the leader calls it, the challenger and backers must already be
  a strict majority of the voters. Votes (`guild-vote`) need a strict majority; a tie or
  silence keeps the incumbent.
- **How it ends.** A successful challenger leads and the former leader stays a member. A
  failed challenge releases its pledges and leaves the challenger a member: the election
  owns no expulsion. Removing one takes an explicit act by someone with the recruiter
  power: `let-go`, or `cast-out`, which costs `dismissal-cost` and leaves the cast-out
  member's friends in the guild with a grievance. A leader who learns of a plot may also
  buy a backer with rank or call the vote first, through ordinary acts.

Other ways it changes hands: **schism** (`guild-schism`: a founder and a bounded number of
personal backers leave together and found a band), **merger** (two leaders agree a stance,
then each member accepts the move for themselves), **poaching** (a recruiter offers
membership to someone in another company, who weighs their standing, loyalty and ties to
both leaders) and **collapse** (purse empty, hall lost, works dark, members gone).

## 7. Between guilds

### 7.1 Prestige

A guild's **prestige** is to a guild what fame is to a person: its members' own Fame plus
every `guild-deed(guild, deed)` claim living people hold, weighted by the deed's weight, held
count and confidence, recomputed weekly. A member's deed teaches its witnesses the guild
deed too, and that claim outlasts the member's departure; crime and duel resolvers supply
their own frozen lawful audience, so a private crime record never becomes guild fame.
Prestige gates levels and sets how members start a fight under a lit trophy hall.

### 7.2 Stances

A **pact** (`GuildPact` proposal) needs both leaders to agree, both guilds at level 4, and
settles at its agreed minute; native members sign up to an allied guild's raids. A **feud**
is declared by one level 4 side (`set-stance`). A native proposal to or
from an allied or merging guild's member is worth `member-weight` more, from a feuding
one's `member-weight` less. A guild's tavern turns a feuding guild's members away from its
sessions; they meet at taverns of no guild, neutral ground ([agents.md](agents.md#taverns)).

### 7.3 Guilds and crime

Crime marks, duels and bounties are [RENOWN.md](RENOWN.md)'s.

- **Casting out** a marked member (`cast-out`) or **sheltering** them (`shelter` in
  `guild-policy`). A native leader who is a warm friend of a marked member, and more loyal
  than greedy, turns shelter on; otherwise the recruiter casts them out. **Guild bounties**
  (`guild-bounty`) are paid by the treasurer through the personal bounty escrow and name the
  paying guild.
- **Blood orders** (`guild-attack-order`): an explicit, accepted order from a living marshal
  of a Blood oath guild names its target and stops being an available motive at its
  deadline. Belonging to such a guild alone authorises no attack.
- **Attacks on members** freeze both memberships before casualties. Only lawful witnesses
  learn the `guild-attacked` claim and hold a causal grievance; leaders may declare a feud
  from it.
- **Bribes** (a bought vote, a blind eye from the quartermaster power) use the crime
  resolver's bribe; a theft from a guild store is a `steal`.

Guild halls are absent from personal vacancies and entry rights; a red guild cannot lease
a town hall.

## 8. On the page

The report's *Bands and guilds* section and `worldlab guilds <RUN>`.

## 9. Contracts

| Where | What |
|---|---|
| Acts and proposals | the guild and group verbs of `Act` in `crates/protocol/src/turn.rs` named above; proposals `Membership`, `GuildBacking`, `GuildPact`, `GuildMerger`, `GuildOrder`, `GuildAttackOrder` |
| Protocol | `SelfStatus.group` carries the member's own terms, standing and backing; `PerceivedPlayer` a visible person's group and rank badge only; the local Registry lists guilds with level and prestige |
| Invariants | col conserved over wallets, purses and bounties; every item has one owner, which may be a group; a person is in at most one group, never over its level's size; every membership ends in one terminal state; no decision reads another member's standing |

State sizes are in the memory budget of [architecture.md](architecture.md).

## 10. Open

- **Blade succession is not wired.** `guild_duel_leadership` is called only by tests, so no
  duel changes a Blade guild's leader or rule; native members never challenge for leadership.
- **Shelter has no weekly review caller.** `guild_review_shelter` (the prestige penalty for
  sheltering a marked member; a Blood oath guild turning red) is called only by tests.
- **A plot cannot be sold** to the leader for col (no bribe purpose or caller), and
  **dependency is effectively always zero** (nobody can move into a guild hall).
- **The loremaster power is read by nothing,** and native leaders never name heirs, change
  the constitution or issue attack orders.
- **The guild page** (`a2_analysis::guilds::page`) is rendered nowhere; the report shows
  bands only.
