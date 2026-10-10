# Guilds: bands, halls, and who leads

The thesis: **cooperation and community make stronger members.** People who travel
together become a band; a band that earns a name can register as a guild; a guild
makes each of its members more than they were alone, in a fight and out of one, and
has everything an institution has: rank, orders, a purse to quarrel over, rivals
outside and ambitions inside.

Code: `crates/sim/src/{guilds.rs,guild_admin.rs,guild_works.rs,guild_politics.rs}`;
the fight side in `crates/sim/src/bridge/guilds.rs` and `crates/battle/src/guild.rs`;
native choices in `crates/agent/src/agent/{bands,cohesion,guild_admin,guild_food,guild_works,guild_politics}.rs`.
Content: `content/rules/world/{bands,guilds,guild-standards}.kdl` and the mirrored
statuses in `content/rules/battle/guild-standards.kdl`.

## 1. Rules

1. **No group mind.** A guild never decides, believes or wants. Its leader and
   officers do, from their own beliefs, through acts anyone could use. Everything that
   looks like a guild acting is a person acting with a guild's authority. An aim is a
   fact members hold, standing is a member's own, and prestige is other people's
   beliefs tallied; none is read as "what the guild thinks".
2. **Stronger together, and only together.** No benefit of membership works for a
   member alone in a field. A standard needs two members on the same side; a hall's
   works serve members who come home to it, and the trophy hall's heartening goes
   with members who fight together. Any benefit found working for a lone member is a
   bug.
3. **Everything is paid for and can be lost.** Works have upkeep, a hall has rent, a
   level has a weekly fee. A guild that cannot pay goes dark a room at a time.
4. **Authority is borrowed.** An order is weighed against the recipient's own regard
   for whoever gave it, and refused like any proposal.
5. **A reader for every number.** Every work, standard, policy and power names the
   resolver, consideration or battle rule that reads it.

A person is in at most one band or guild, and a household besides. There is no guild
war: a feud licenses nothing the rules forbid, a killing is always a killing and
always marked, and what two guilds' champions settle they settle by duel
([RENOWN.md](RENOWN.md) §5.1).

## 2. A band (level nought)

A band is a guild of level nought, and the travelling company of the first weeks. It
is persistent state separate from `Party` and `Raid`. Anyone may offer band
membership (`found-band`); acceptance creates the band or joins the leader's
existing one, up to six members. The founders share one receipt with distinct
obligations; each later recruit has their own. Membership holds a reserved
commitment reference outside the eight ordinary work slots. Leaving, dying and the
run ending each terminalise a membership exactly once, with the reason; the stopped
run keeps its final roster. When a leader leaves, the lowest-ID member leads (a
registered guild uses its rule instead, §6.2). Native members invite from held ties
and leave over their own costs or their regard for the leader.

**Dues** are a share of col earned after joining, in tenths (`dues`, 0 to 10, default
1), charged once per calendar week. Birth purses, estates and returns from the common
purse are excluded. A failed payment breaks that week's obligation and keeps the
membership open. From level 2 dues are taken at the source as col is earned.

**The purse and store.** The leader sets `dues` and `loot` (`group-policy`), anyone
puts money in (`give-purse`), and the leader, or a guild's treasurer, spends it
(`pay-from-purse`).
Members contribute to and open the band store at its address (`group-stow`,
`group-take`), reusing the household store and taking rules. A stored unique item has
`ItemOwner::Group`; its transfer receipt names the group even after it leaves. A
sixteen-entry ledger records financial counterparties and what store takings took.
The purse is inside col conservation. The last departure returns the purse to the
last member or their estate, leaves unique store goods at the address, and releases
live backing, keeping the name and dates.

**Loot** is `by-turn` (the default), `by-claim` or `to-the-store`. It applies to a
unique drop when the whole winning party belongs to one band. Claimed loot goes to
its claimant if they can carry it. Store loot is carried by a member until physically
deposited at the band's address: membership never teleports goods. A piece sold or
given outside the band stops being an outstanding delivery.

## 3. The ladder

### 3.1 Levels

| Level | Members | Officers | Standards | Works | Prestige to reach | Fee to raise | Weekly fee | Besides |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| 0 band | 6 | | | | | | | purse, store, `loot` and `dues` |
| 1 guild | 12 | 2 | 1 | 2 | 12,000 | 600 | 30 | a name on the Registry, a rank badge others see, a hall, succession by rule, all policies, the pool |
| 2 | 20 | 3 | 2 | 4 | 24,000 | 900 | 50 | squads; dues taken at the source |
| 3 | 30 | 4 | 3 | 6 | 40,000 | 1,200 | 80 | combat commands (§5.3); a second hall |
| 4 | 40 | 5 | 4 | 8 | 60,000 | 1,800 | 120 | pacts and feuds (§7.2) |
| 5 | 48 | 6 | 5 | 10 | 90,000 | 2,400 | 180 | |

A leader raises the level at a Registry when the guild's prestige (§7.1) has reached
the next mark, paying the fee from the purse.

### 3.2 Registration

A band's leader registers it as a guild in any town (the Registry is the town's game
office, [RENOWN.md](RENOWN.md) §2.5), unmarked, when the band has at least five
members, prestige of at least 12,000 and the 600 col fee in its purse. The leader
chooses the guild's rule (§6.2) at registration. The founder gains the
`guild-founder` deed. A member's own `GuildStatus` carries the registration
shortfall, so a leader learns how far short the name is by asking. There is no
charter item: the guild is registered by fame and fee.

### 3.3 Paying, and falling

At the weekly review a guild pays its level's weekly fee, its works' upkeep and its
halls' rent. A level is not lost when prestige falls. It is lost after two consecutive
unpaid weekly fees (`guild_missed_fee_downgrade` in the calibration): the guild drops
one level, the members over the new size leave (highest IDs first) with ordinary
terminal membership receipts and reason `Cost`, officers and standards are trimmed,
and the latest-built works go dark. Below level 3 combat commands are cleared, below
level 2 squads, and at level 0 the meeting, halls, pool and rule. A hall whose rent
goes unpaid is lost and its works go dark. Supplies and dark construction are kept.
A guild can therefore be large and hollow.

## 4. What makes members stronger

### 4.1 Hall works

A guild's hall is a dwelling it leases (`lease-hall`, by the steward power); a work is
built in it from the purse (`build-work`, 180 col, 12 a week upkeep). Upkeep is paid in
construction order; an unpaid work goes dark and relights when paid. Each work does
something that already exists in the world, for members physically present:

| Work | Does | Reads |
|---|---|---|
| **Mess** | a shared meal each evening for members present who have not eaten today or whose meal has worn off: from a member's pot cooked for the table, else from the store | fed conditions; eases stress in company ([STRESS.md](STRESS.md) §6.2) |
| **Dormitory** | a free home bed and comfort | sleep and overnight easing |
| **Bathhouse** | the bath, without the walk or the fee | the bath pastime |
| **Infirmary** | tended wounds mend faster | mending rate |
| **Forge**, **Workshop**, **Kitchen**, **Still room** | a free station of its craft, one grade better | crafting stations |
| **Library** | books read here are held surer; lessons are shorter | books, teaching |
| **Yard** | weapon-family practice; sparring between guildmates builds familiarity | proficiency, sparring |
| **Vault** | a larger store | store capacity |
| **War room** | claims consulted from the pool are held surer | the pool |
| **Memorial** | a wake kept here eases more | wakes |
| **Trophy hall** | members fighting together start heartened while the guild has prestige | fight-start morale |
| **Cellar** | drink kept without counting against store capacity | the store |
| **Soup kitchen** | at the guild meal, after the mess, places laid for people outside the guild who are in want (holding less than the patronage rules' `alms-below` col, or anyone on a cold day, its weather one of the garden rules' frosts) and want a meal: the poorest first, as many as its places, from a member's pot at the hall and then the store, served by a member who is there; each meal is told `meal-given` and is the server's `fed-the-hungry` deed, which the guild shares | fed conditions; the guild's name |

Sixteen works and ten places at most, so two guilds of one level are not the same
guild. The soup kitchen is the one work that serves people outside the guild: what members
gain by it is the guild's name for feeding the hungry. Darkening the vault or cellar stops further overcapacity deposits and keeps
what is stored.

The mess lays its table at the authored evening meal time for members at the hall who have not
eaten today or whose last meal has worn off. A cooked pot a member present holds there (the
lowest-numbered such cook's best serving of a dish neither knows to harm) is served first: each
serving passes across the table and is eaten at once, counted for the diner and not told. Only then
does the mess spend actual store food (which keeps; no store holds a cooked serving), recording its named takings.
A native member in the hall with another member there cooks for the table within the hour before the
meal, keeps the pot for it and waits for the meal ([agents.md](agents.md) §5, Food).
The serving is eaten at the table and leaves the member's carried supplies
unchanged, so a full backpack does not prevent supper. The temporary pantry
entry must still fit its entry and quantity bounds.

Native members with positive held attachment can stock a maintained Mess at their
common address when another own member is visible there and the store has no food.
They deposit one observed unpledged serving beyond their authored personal reserve,
or buy one additional affordable serving for a later decision to deposit. Purchase
and deposit are separate decisions: a failed purchase cannot give away personal
provisions. Living and medical fees, accepted promises and shared attendance fees,
queued spending, pack and store capacity retain priority. Conflicting food work,
gifts, pledges, accepted replies and changes to membership or storage defer this
optional choice. Stocking changes no selected journey or episode and supplies no
knowledge of another member's hunger; the Mess serves only actual eligible attendance.

### 4.2 Standards

A **standard** is how a guild drills. A guild holds as many as its level allows,
chosen by the leader (`choose-standard`, 120 col; any change waits seven days).
Eight enter a fight as a world condition mirrored by a battle status, and the engine
applies each only when a fellow member of the same company fights on the same side.
Four are read by world resolvers.

| Standard | Effect | Where |
|---|---|---|
| **Shield wall** | members adjacent in the line guard a stage better | battle |
| **Switch drill** | a switch between members is timed as if they had fought together many times | battle |
| **No one left behind** | a member covering a fallen member holds longer; leaving one strains everyone who did | battle |
| **Scouts' eyes** | the side's watch is its best member's, plus a little for each other member | battle |
| **One voice** | a member's rally or call-out reaches members at full strength whatever their tie | battle |
| **Iron discipline** | members break later, and are strained more by what they hold through | battle |
| **Fellowship** | stress taken in a fight fought beside members fades faster afterwards | battle, then world |
| **Hunters** | members who have the drop start a technique already begun | battle |
| **Quartermaster** | before a joint departure from the guild address, draughts from the actual store go onto each member's belt, named in the ledger; scarcity goes in ascending member order; solo and remote members get nothing, and useful draughts and full belts are kept | world |
| **The long road** | travel fatigue is lighter with another member travelling | world |
| **Open hand** | a purse payment to an outsider with two members present is a `guild-open-hand` deed | world |
| **Blood oath** | makes an accepted attack order an admitted situation for an attack ([RENOWN.md](RENOWN.md) §5.2); may only be taken while the guild shelters (§7.3) | world |

### 4.3 What is shared

A purse that pays for a commission, a book, a lease or a bounty. A pooled store. A
**pool** of what members know (`pool`, `consult-pool`): it contains members' claims
and preserves their sources. Membership copies no claim into anyone's beliefs;
consultation at the guild's address or any of its halls does, as the contributor's
testimony (surer with a lit war room). Charted places and open routes can be pooled
from the member's map with the certainty of a statement of them; consulting them does
not chart the reader's map or reveal a route the contributor lacked. The pool holds
64 claims. A contribution is validated as one transaction; to admit it the pool
removes the least recently confirmed claim not in it, then the weakest, then by fact
key, and records each removal with its guild, member, contributor, key and value.
Native members contribute and consult at most once a day.

A leader's raid call binds its caller to a muster, and accepted signups bind those who
volunteer ([knowledge-and-social.md](knowledge-and-social.md#raids)). Native callers
tell their meeting to eligible local recruits first, then to friends in their own
company who are elsewhere, through the friend channel.

### 4.4 Who they are to each other

Membership is read by members' own decisions from each person's own tie: a fellow
member's proposal is worth `member-weight` more, so a guild of people who dislike
each other gets little of it.

Members also weigh **cohesion**, a personal attachment derived during decisions and
never stored (`cohesion.rs`). It combines the member's own standing without its
leader and name terms, current held ties to the leader, the leader's held fame,
loyalty, sociability, and ambition times the guild's prestige; fame and prestige
terms are bounded so a famous name cannot drown every other choice. Its weights are
in the central calibration. Cohesion:

- **holds members.** Attachment weighs against leaving and against a recruiter's
  offer; an ambitious member can still prefer a more prestigious guild seen by its
  badge and their own Registry copy. Membership offers always need consent.
- **funds the guild.** An attached member with uncommitted surplus contributes
  toward an observed registration fee, weekly fee or purse aim, bounded by the
  deficit and a configured share, keeping their reserve, pledged money and any
  shared date or wedding fee accepted in the same turn. Queued contributions reduce
  what later purchases in that turn can spend.
- **keeps a raid together.** A native raid leader gains resolve to continue the
  agreed boss expedition when at least two members are of their registered guild
  and they hold the complete route. The same attachment lets a follower value raid
  progress, bounded preparation (such as a safe advertised rest while the leader
  tends a dressed wound) or the guild's charting aim. Unrelated exploration and
  leisure do not become communal work because a leader chose them. Treatment, fear,
  distrust, level asks and conflicting promises keep their departure checks.

## 5. Rank, and orders

### 5.1 Ranks

`leader · officer · captain · member · recruit`, shown on a member as a public badge.

- A **recruit** is within the probation days set by policy (seven by default) and
  may not take from the store. Admission may be closed.
- A **captain** leads a **squad** (from level 2, at most eight): a standing party of
  two to six formed by the marshal from an existing party the captain leads. It
  re-forms each day from available co-located members and leaves other parties,
  raids and work alone.
- An **officer** holds one named **power** delegated by the leader (`appoint`):
  **treasurer** (pays from the purse, posts guild bounties), **recruiter** (admits,
  lets go, casts out, invites people from other companies), **marshal** (squads,
  muster orders, combat commands, attack orders), **steward** (halls and works),
  **quartermaster** (the power a blind-eye bribe asks to go unused) and
  **loremaster**.
- The **leader** holds every power not delegated, sets policy, chooses standards,
  raises the level and speaks to other leaders.

### 5.2 Orders and aims

A muster order (`guild-order`, by the marshal or a captain to a squad member) is a
commitment proposed by rank: be at this place in this window. It is accepted or
refused like any proposal, kept or broken like any obligation. Work requests use
ordinary commissions.

A leader may set the guild an **aim** (`set-aim`): a boss, a place charted, the purse
to a sum, or a number of recruits. It is a fact members hold and it weights their own
career goals; it decides nothing for them. A leader who holds the aimed boss fallen at
the required confidence chooses again; a marshal or captain who holds that fall stops
proposing movement toward it. Unknown or uncertain falls keep the aim.

### 5.3 Commands in a fight

From level 3 the marshal, side-wide, or a captain, for their squad, publishes a
combat command (`set-guild-combat-order`): focus a target, hold the rear, or retreat
at a share of strength. A command carries its issuer, scope and expiry (seven days,
and cleared at every weekly review). The bridge hands it to each member's fight as an
order whose authority is that member's held respect for the issuer, zero when
unknown; rank supplies eligibility and scope, not regard. Each fighter's doctrine
weighs it against their own judgment, so a marshal nobody respects shouts to no
effect.

## 6. Politics

### 6.1 Standing

A guild has no loyalty number. Each member has their own **standing**: a stored total
and its terms, reviewed weekly, projected only to that member.

- **benefits**: actual hall services and held squad ties;
- **costs**: their dues, payments and contributions;
- **leader** and **name**: their own relationship with the leader and their own beliefs
  about the guild's name;
- **grievances**: concrete remembered wrongs with a causal receipt and the latest
  reason;
- **legitimacy**: the member has a vote under the current rule and holds no
  grievance;
- **dependency**: no known outside option and their home is a guild hall;
- **coercion**: they confidently hold that the leader attacked them;
- **outside option**: the lowest-ID safe, affordable inn on their own map, reachable
  by open ways, away from the guild's address.

Legitimacy, dependency and coercion are kept apart from liking, so a member can
dislike a leader and accept the process, comply from fear without granting
legitimacy, or stay because the only bed they know of is the guild's. A known outside
option removes dependency without editing temperament; an unknown one has no effect.
A native member leaves when standing is below `leave-standing` and they have no
backing pledge, no dependency and no coercion.

No member receives another member's standing or private pledge, so a leader learns
who is loyal by what people do when asked.

### 6.2 The constitution

The rule, set at registration and changed only by the means it allows
(`guild-constitution`):

| Rule | Voters | Succession on a death or departure |
|---|---|---|
| **Founder** | none; the leader changes the rule directly | the named heir (`name-guild-heir`), else the lowest ID |
| **Council** | officers | the lowest-ID officer, else the lowest ID |
| **Assembly** | members past probation, the officers and the leader | the lowest ID |
| **Blade** | none; a duel decides | the lowest ID |

Under Council and Assembly a rule change opens a vote.

### 6.3 Plots, backing and meetings

- **Sounding out.** A member proposes to another, privately: back me
  (`GuildBacking`, optionally with col, which is a bribe:
  [RENOWN.md](RENOWN.md) §4.4). Both learn the typed fact `plot(guild, challenger)`
  the moment it is proposed, accepted or not; the hearer may keep it or tell it.
  Accepted backing is a commitment held in a separate bounded ring of 48 references
  shown only to its participants, so an assembly can gather a majority larger than
  eight and political pledges do not displace ordinary work.
- **The meeting.** Under Council or Assembly a meeting (`call-meeting`) runs for
  `meeting-minutes`. Unless the leader calls it, the challenger and their backers must
  already be a strict majority of the voters. Votes (`guild-vote`) need a strict
  majority; a tie or silence keeps the incumbent.
- **How it ends.** A successful challenger leads and the former leader stays a
  member. A failed challenge releases its pledges and leaves the challenger a member:
  the election owns no expulsion. Removing a challenger takes an explicit act by
  someone with the recruiter power: `let-go`, or `cast-out`, which costs the actor
  `dismissal-cost` and leaves the cast-out member's friends in the guild with a
  grievance.
- **The leader's side.** A leader who learns of a plot may let the plotter go, buy a
  backer with rank, call the vote first, or trust their standing, all through acts
  that exist for other reasons. Native leaders let go a distrusted plotter.

### 6.4 The other ways it changes hands

**Schism** (`guild-schism`): a founder and up to five people who personally backed
them leave together and found a band. **Merger**: two leaders agree a merger stance,
then each member accepts the move for themselves. **Poaching**: a registered guild's
recruiter offers membership to someone in another company, who weighs their own
standing, loyalty and held ties to both leaders. **Collapse**: the purse empty, the
hall lost, the works dark, the members gone.

## 7. Between guilds

### 7.1 Prestige

A guild's **prestige** is to a guild what fame is to a person: its current members'
own Fame figures plus every `guild-deed(guild, deed)` claim living people hold,
weighted by the deed's weight, held count and confidence, recomputed weekly. A
member's deed teaches its witnesses the guild deed as well, and that claim outlasts
the member's departure. Crime and duel resolvers supply their own frozen lawful
audience, so a private crime record never becomes guild fame merely because it
exists. Prestige decides the levels a guild may reach and how members start a fight
under a lit trophy hall, and draws ambitious members.

### 7.2 Stances

At most eight per guild, set by the leader (`set-stance`):

- **A pact**: both guilds at level 4 or more, both leaders agreeing; it settles at its
  agreed minute. Native members sign up to an allied guild's raids.
- **A feud**: declared by one side, level 4 or more. It makes refusing, outbidding
  and poaching from the other's members the expected thing: a native proposal to or
  from a feuding guild's member is worth `member-weight` less.
  A guild's tavern turns a feuding guild's members away from its sessions; they meet
  at taverns of no guild, neutral ground ([agents.md](agents.md#taverns)).
- **A merger**, above.

### 7.3 Guilds and crime

Crime marks, duels and bounties are [RENOWN.md](RENOWN.md)'s; a guild uses them.

- **Casting out** a marked member (`cast-out`) or **sheltering** them (`shelter` in
  `guild-policy`). A native leader who is a warm friend of a marked member, and more
  loyal than greedy, turns shelter on; otherwise whoever holds the recruiter power
  casts the marked member out.
- **Guild bounties** (`guild-bounty`): the treasurer spends the purse through the same
  bounty escrow as personal postings; the posting names the paying guild. Native
  treasurers read the posted wanted board and keep the weekly fee in reserve.
- **Blood orders** (`guild-attack-order`): an explicit, accepted order from a living
  marshal of a Blood oath guild names its target, needs the recipient's consent and
  stops being an available motive at its deadline. Belonging to such a guild alone
  authorises no attack.
- **Attacks on members.** An actual attack freezes both memberships before
  casualties. Only its lawful witnesses learn the `guild-attacked` claim, and
  witnessing members hold a causal grievance. Leaders may declare a feud from that
  held claim.
- **Bribes**: a bought vote or a blind eye from the quartermaster power use the crime
  resolver's bribe; a theft from a guild store is a `steal` and its ledger names it.

Held guild halls are absent from personal vacancies and entry rights; estates and
reserved inherited beds cannot be taken as halls. A red guild cannot lease a town
hall.

## 8. On the page

The report's *Bands and guilds* section lists each band with its founding, roster and
leader, purse, dues, loot policy, store address, stored goods, end and history.
`worldlab guilds <RUN>` prints each group's name, size, purse and history. A band's
name is unique in its world: the founding draws a name from the bank (`names`, keyed
by the band and its founder) and counts the bands that took it before; the first bears
it alone and each later one adds an epithet from `epithets` in `bands.kdl`, with a
number once those are used up (`BandRules::title`). Every
guild event has a typed schema in the common recorder; a departure caused by a nerve
break carries that break's receipt as its cause.

## 9. Contracts

| Where | What |
|---|---|
| World pack | the level table, registration and policy numbers, works, standards and their conditions (`guilds.kdl`, `guild-standards.kdl`); band defaults (`bands.kdl`); facts `plot`, `guild-deed`, `guild-attacked`; deeds `guild-founder`, `guild-open-hand` |
| Battle pack | the eight statuses the battle-side standards mirror |
| Acts | `found-band`, `leave-group`, `group-policy`, `give-purse`, `pay-from-purse`, `group-stow`, `group-take`, `register-guild`, `raise-guild-level`, `guild-policy`, `appoint`, `let-go`, `cast-out`, `name-guild-heir`, `lease-hall`, `build-work`, `choose-standard`, `form-squad`, `set-aim`, `guild-order`, `set-guild-combat-order`, `guild-attack-order`, `guild-bounty`, `pool`, `consult-pool`, `call-meeting`, `guild-vote`, `guild-constitution`, `guild-schism`, `set-stance` |
| Proposals | `Membership`, `GuildBacking`, `GuildPact`, `GuildMerger`, `GuildOrder`, `GuildAttackOrder` |
| Protocol | `SelfStatus.group` carries the member's own terms, including the guild's level, offices, works, standards, squads, aim, commands, stances, their own standing, grievances and backing; `PerceivedPlayer` carries a visible person's group and rank badge, never their standing or backing; the local Registry lists guilds with level and prestige |
| RNG | `GroupNames` (tag 27) |
| Invariants | col conserved over wallets, purses and bounties; every item has one owner, which may be a group; a person is in at most one band or guild; a group never exceeds its level's size; every membership ends in one terminal state; no decision reads another member's standing |

Per-group and per-member state sizes are in the memory budget of
[architecture.md](architecture.md).

## 10. Open

- **Blade succession is not wired.** No duel outcome calls the leadership change, so a
  Blade guild cannot change leader or rule by duel. Native members never challenge
  for leadership.
- **Shelter has no weekly review.** The prestige penalty for sheltering a marked
  member, a Blood oath guild turning red, and dormitory care for a sheltered marked
  member are implemented but never called, so no guild becomes red in a run.
- **A plot cannot be sold.** Betraying a plot to the leader for col has no bribe
  purpose or caller.
- **Dependency is effectively always zero**: nobody can move into a guild hall, so the
  home condition never holds outside tests.
- **The loremaster power is read by nothing.**
- **Native leaders** never name heirs, change the constitution or issue attack orders.
- **The guild page** (`a2_analysis::guilds::page`: roster with ranks, standing terms
  and stress, works, commands, stances and the plot graph) exists but is not rendered;
  the report shows bands only, without levels, works, standards, standing or plots.
- Downgrade sheds the highest-ID members, not the newest.
