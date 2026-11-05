# Renown: fame, karma, and the people who kill

Covers the two judgments passed on every person (fame, which society holds, and karma, which
the world keeps), deeds and the Registry, luck and fortunes, crime (theft, witnesses, bribery,
accusation), and violence between people (duels, attacks, marks, bounties, innate natures).
Code: `a2_model::renown`, `crates/sim/src/{renown,crime,violence,chance}.rs`,
`crates/agent/src/agent/renown.rs`, `crates/worldlab/src/report/{renown,crime}.rs`.
Content: `content/rules/world/{renown,renown-natures,crime,violence,chance}.kdl`, plus `deed`,
`karma` and `luck` lines on chronicle kinds. Guild stances on crime are [GUILDS.md](GUILDS.md)'s.

- **Fame is society's.** What people have heard: wrong, late, local and unfair. Earned by being seen,
  carried by gossip, spent in how others treat you.
- **Karma is the world's.** What a person actually did, seen or not. Nobody reads their own; it comes back
  as luck.

They pull hardest against each other in crime, where everything turns on who saw.

## 1. Rules

1. **No decision reads karma**, the Fame figure, the crime ledger or another person's beliefs.
   Controllers receive the local Registry board and a coarse `FameRung`, never karma, ceiling,
   objective Fame or fortune lean. Karma is never revealed to a person and always to the reader.
2. **The system marks unagreed blood and nothing else** (D73 in [DECISIONS.md](DECISIONS.md)). A
   blow at a person who did not agree to it is marked at once; theft, fraud and killing at one
   remove are known only through witnesses, which is what gives a witness, a bribe and an
   accusation something to decide.
3. **A mark is perceived, never inferred.**
4. **Conservation.** Col in a bounty or a bribe is conserved; a stolen thing has exactly one
   holder and keeps its ownership history.
5. **No rule asks whether a thief or a killer is human.**

## 2. Fame

### 2.1 A deed

A **deed** is a fact, `deed(person, kind)` (`facts.kdl`), whose value is how many times the holder
knows the person did it. Deed kinds are `deed` blocks across `content/rules/world/*.kdl`: a `witness`
policy (below), `unit`/`every`, `weight` (how loud), `regard` (admired above nought, feared or despised
below), `news` and `decay-per-day`. Weight and regard are separate because being known and being liked
differ: a killer has a great name. A chronicle kind names a deed for one of its roles
(`deed "<role>" "<kind>"`); recording the event teaches it to its direct witnesses at full confidence:

| Policy | Direct witnesses |
|---|---|
| `all-present` | every living person at the event's location |
| `actors` | the living people the event names |
| `local-audience` | the performer's attended local company (`attended_players`), plus the performer and the event's participants at the location, learning in ascending ID |

Private kinds follow the shared visibility contract
([knowledge-and-social.md](knowledge-and-social.md#who-learns-of-an-event)); the crime, duel, refusal and
guild resolvers teach their deeds to the witnesses they compute. From there a deed travels as any belief
does. A promise broken for lack of col or goods carries no `broken-word` deed and no karma.

**An incident beside a deed.** A deed is how much a person is known for a kind of act, and is what a
name and standing are reckoned from. The same recorded event also leaves an *incident* with the same
witnesses: the one act, with its doer, the person it was done to, its day and place
([knowledge-and-social.md](knowledge-and-social.md#incidents)). An incident kind names the deed kind it
is an instance of where there is one. The two are stored and travel apart: holding an incident teaches
no deed and moves no fame, and a person may come to hold either without the other. Both are told:
an incident goes in the same `Tell`, at the same confidence a deed would be heard at, and a boasted
act of the teller's own is capped as a boasted deed is. The incident kinds a teller may lay at another
person's door are `stole`, `attacked` and `killed`, whose deeds are all in `accusation-deeds`. When a
posting falls, everyone taught the `false-accuser` deed also holds a `falsely-accused` incident of each
accuser, and those present stop taking the accusers' word for the acts they charged
([knowledge-and-social.md](knowledge-and-social.md#incidents)).

How often a person holds an incident with no deed of its kind about its doer is measured, not required
(`incidents.without_deed` in `worldlab batch`, [worldlab.md](worldlab.md)): the deed store has its own cap and
decay, and nothing keeps the two in step.

### 2.2 What a name is worth, to each person who holds it

`a2_model::renown::name` weighs the deeds **the holder** holds about someone, by weight, count
and confidence, into a **name** (how loud) and a signed **standing** (which way). A feared person
can have a loud name. Decisions read those:

| Where | What a good name with the holder does |
|---|---|
| a proposal | one reason per held deed, standing x `proposal-weight` |
| a stranger's word | stands in for trust when there is no relationship ([knowledge-and-social.md](knowledge-and-social.md#acquiring-beliefs)) |
| choosing a smith or seller | trust + respect + standing |
| a raid meeting | standing below nought: the call is distrusted |
| party, band, guild invitations | candidates ranked with standing |
| robbery | only someone the victim fears enough (§4.2) |

### 2.3 Fame is local, and late

A deed is known where its witnesses went: the hero of the first floor is nobody on the third until the
news walks there. A deed done before no witness is no fame until its doer tells it, and a person's account
of their own deed is held at most at `brag-confidence`.

**Songs.** Someone who holds a deed of another's surely, weighing at least the bar rules' `song-weight`,
makes a song of it at a town's tavern (`make-song`; nobody sings their own; limits `songs-per-town`,
`song-days`). Every session then teaches everyone but the subject the deed at `song-confidence`
([knowledge-and-social.md §4](knowledge-and-social.md#4-gossip)).

### 2.4 What it costs

- **Asked.** Refusing a commission or escort at Fame figure `cost-threshold` or more is noticed
  (`refused-help` deed, failure strain).
- **Watched.** A known person's damaging deed strains them (`failure-strain`).
- **Envied.** Every `board-days`, affinity falls by `envy` toward anyone whose held name is above one's own
  and above the threshold.

### 2.5 The Fame figure, and the Registry

- The **Fame figure** (`World::fame`) is the world's tally of the name living people hold of each
  person: truth about what is believed, kept by the game layer as a boss's strength is. Resolvers
  use it (guild prestige, the refusal threshold); no decision does. The report shows it as a
  figure with the person's place among everyone (`fame_figure` in `report/renown.rs`).
- **The Registry** is every town's game office, run by the game and unbribable. Every
  `board-days` each town **posts** the `board-size` names most spoken of among people on its
  floor, each with their best-known deed and highest held count (`post_registries`). A person
  reads the board at their daily review in town; it teaches its claims at `board-confidence` with
  `Source::Registry(town)` provenance (direct evidence stays stronger). The board is gossip a week
  late and one floor wide, and being on it makes a person more known. It also registers guilds
  ([GUILDS.md](GUILDS.md) §3.2) and keeps bounties, accusations and postings (§4.5, §5.4).
- Their own sense of fame is the **`FameRung`** in a person's status: unknown, heard of here, known on
  this floor, known everywhere. It follows the floors whose boards carry their name (and a witnessed duel
  won), and falls when a later board drops them.
- A town board also carries diners' `review`s of counter keepers (the `well-reviewed` and `ill-reviewed`
  deeds): the critic's own word, not the Registry's tally.

## 3. Karma

### 3.1 The judgment

Each person has a **karma**, a signed number the world keeps and never shows them. It moves when
a chronicle event is recorded whose kind carries a `karma` line for one of the person's roles
(grep `karma` in `content/rules/world`). Witnesses do not matter.

- **Raised** by what helps another (saving a life most), by wonder ([WHIMSY.md](WHIMSY.md)), and
  by a duel won against someone who had it coming (`righteousness-karma`).
- **Lowered** by harm, lightly for bribes and theft, most for a person killed; more again for a
  killing nobody else saw (`unseen-kill-karma`) and a death in a duel without just cause
  (`duel-kill-karma`).
- Bounded to +-`karma-limit`; **settles** `karma-settle` a day toward the middle. A killing sets a
  ceiling (`kill-ceiling`) it can never again rise above.

Fame and karma are separate lines on one chronicle kind and may disagree: a ruthless last attack is a famous deed and a black mark.

### 3.2 Luck

**The lean.** Every draw made for or against a person goes through one gateway (`chance.rs`, rows in
`chance.kdl`): karma shifts the odds by `karma x lean / karma-limit`, each row authoring its own `lean`
(0 where no outcome favours anyone). An ordered range keeps a fractional draw position and consumes no
extra draw; unordered choices with a natural merit lean through domain weights.

**Fortunes.** Every `board-days`, each person has a `fortune-odds` chance of a **fortune** from
the `fortune-kind` table (a purse found, bad dreams). Karma leans which side (two to one at the far
ends), then the kind is drawn by weight. Fortunes use their own stream (`RngTag::Fortune`), keep
the last eight receipts, count their col as a money source, and are chronicled with the lean.

### 3.3 Nobody knows their own

A fortune, rare catch, masterwork, trap or infection, seen by someone, becomes a **belief**
`luck(person)`: an opinion with no truth that fades, is told, can be wrong, and is acted on (it counts
toward accepting a party invitation or raid signup).

## 4. Crime

Crime turns, as fame does, on **who knows.**

### 4.1 What the game sees and what only people see

Only a blow struck at a person is seen by the system. A purse lifted, a store emptied, a commissioned
piece kept or a false account told on purpose is seen only by whoever was there, and nothing marks it: a
thief can be known to everyone and unmarked. The crime ledger records everything for the reader and is
never readable by a controller.

### 4.2 Theft

| Act | Is | Decided by |
|---|---|---|
| **`lift`** | taking from a person at the same place | each bystander, the victim included, may notice: a draw against `lift-notice` scaled by the noticer's notice and perception and the thief's agility, the crowd hiding the hand |
| **`steal`** | taking from a household or group store the thief may enter | the same draw at `take-notice`; a vault's ledger names who took what |
| **`rob`** | demanding goods with a threat | succeeds only if the victim's held standing of the robber is at or below -`robbery-fear`; everyone present witnesses it |

An entrusted unique piece kept past its return joins the private theft ledger.

**Choosing whom to lift from.** A thief with the nature for it (or an evil one who is hard up) weighs every
non-friend in sight and lifts from the best-scoring one; ties go to the lower ID. The shared reckoning is
`a2_model::theft`, so a deciding thief and the `lift` resolver weigh the same sight. Four terms, each 0 to 1000,
are weighted by the `theft-weight-*` rules of the `crime` block:

| Term | Read from |
|---|---|
| resentment | the thief's own affinity and trust toward the person: the worse of the two, below zero |
| purse | what the thief takes the person to carry: `theft-purse-per-level` col for each visible level plus `theft-purse-kit-share` of what their visible weapon would fetch, against `theft-purse-scale`. The person's real purse is not visible and is never read |
| unnoticed | an even chance, moved `theft-level-edge` for each level the thief stands above the person |
| alone | one over the number of others in sight, the thief and the person aside |

How much to reach for is `theft-take-share` of the believed purse, plus up to `theft-need-share` more as the thief's own
col falls from `theft-need-col` to nothing, between `theft-col` and `theft-take-cap`. The resolver holds the reach to truth:
a hand in a purse brings out at most what the purse holds, and an empty purse is refused. The crime board no longer lists a
person's purse, only their visible weapon and the stores the thief may enter; a thief with nobody to lift from takes from
the first store listed. What was weighed is kept in the crime ledger (`CrimeRecord.weighed`: resentment, believed purse,
unnoticed, alone) and the heaviest ground is the `grounds` field of `stole` (1 a grudge, 2 a purse that looked full, 3 a
person unlikely to notice, 4 being alone with them; none for a store theft or an entrusted piece kept). The event also
cites the thief's sourest memory of the person as a reason. A thief may lift again the next day: there is no rate limit
on the compulsion.

A stolen one-of-a-kind weapon or armour worn openly is **recognised** by a co-located former owner, maker
or witness of the theft (`caught-stealing`), who then hold the *current carrier* a thief: an innocent later
buyer can be suspected, and recognition never reveals an unknown earlier thief. Col and common stock are
anonymous once gone. A marked seller is quoted `stolen-sale-share` for unique goods and cannot trade in
towns. Theft strains the thief (`theft-strain`).

### 4.3 Witnesses

Anyone who saw a crime holds it as a deed seen, at full confidence (their own observed lower
bound, never the hidden total). A witness may **tell** it, **accuse** at a Registry (§4.5), or
**keep** it and be paid for silence (§4.4).

Each of them, and the thief, also holds the theft as a `stole` incident naming the thief and the
victim; nobody else does. Whoever recognises a stolen piece on its carrier holds a `stole` incident
naming the carrier and no victim, as they hold the carrier's deed: the first thief stays hidden.

### 4.4 Bribery

One proposal, general on purpose (`Bribe`): pay someone to do, or not do, a named thing; kept or
broken like any obligation.

| A bribe for | Buys | And if it goes wrong |
|---|---|---|
| **silence** about a deed | the taker withholds that claim from ordinary gossip | an accusation breaks it, and a rare daily slip (`bribe-break-odds`) has the taker tell their company; either is `silence-broken` |
| **testimony** the taker does not believe | false witness: the taker tells everyone present | both hold the `false-witness` deed; a taker who already holds the asserted value cannot accept |
| **a blind eye**, **a vote** | a guild quartermaster not using their power; a hand at a guild meeting ([GUILDS.md](GUILDS.md) §6.3) | a broken word |

Offering a bribe strains the briber; refusing one teaches the refuser the offer was made (the `briber`
deed). Bought testimony never replaces the taker's own knowledge. Native bribery is silence only, at
`bribe-price`, offered to a visible accuser named on one's own posting; selfless and vain people refuse
every bribe.

### 4.5 Accusation

An unmarked witness in a town lays a held crime deed (`accusation-deeds`) before the Registry
(`accuse`; natives do so on a held crime deed of someone else). Each accuser counts by
`accusation-base` plus their weight on the town's posted board, times their confidence; a negative
standing on the board counts for nothing. When distinct accusers reach `accusation-threshold` the
accused is **posted**: marked orange, with restitution owed, the accusers named on the board.

A posting can be **answered** (`answer-posting`) with held claims denying the deed or damning an accuser.
If the answer's weight reaches the posting's, it falls: each accuser gains the `false-accuser` deed, taught
to everyone present, and the mark clears unless the accused has since done unexempt harm. What decides it
is who is believed.

## 5. People who harm people

### 5.1 Duels first

Most violence between people should not be murder. A **duel** (`Duel` proposal) is agreed to, at a place
and window, and settles when both are present and not travelling. It is a fight in the engine, and because
both agreed the system marks nobody, whatever its terms and however it ends. Terms are **first blood**,
**half strength** or **the death**. The engine enforces the nonlethal terms after a whole effect, so a
heavy blow near the line can still kill.

- **Witnesses.** Everyone present for a public duel; the pair and their company for a private one.
- **Fame.** The winner gains `duel-won`, worth more for a public duel, for one to the death, and
  by the loser's name as the winner holds it, less the duels the loser has won (`duel-fame-divisor`), so
  two rivals dueling again and again do not raise each other's names without end. Fighting out an agreed duel applies
  `duel-fought` to both, which settles the dislike a vain person's challenge needs. A challenger who loses a
  public duel gains `duel-lost`. Refusing a public challenge from someone not far stronger (within
  `equal-strength` of one's own level, as the refuser sees it) is `duel-refused`; refusing someone
  far stronger costs nothing.
- **Karma judges the cause, not the form.** A duel is righteous when the loser is marked or their karma is
  below `kill-ceiling`: the winner gains karma. A death in a duel that was not righteous costs the winner
  karma.
- **Strain.** Killing in a duel is still a killing: `duel-kill-strain`, less than an unprovoked
  killing (`kill-strain`), and `righteous-kill-strain` if righteous.

### 5.2 The attack

One act, `attack-player`, against a co-located person outside a safe place, neither busy. It is a
fight like any other, **for extreme situations; the resolver checks the claimed situation holds**
(`attack_situation_held`):

| Situation | Admitted when |
|---|---|
| **defence** | the target actually harmed the attacker or a friend this minute, or is a thief caught in the act |
| **vengeance** | the attacker holds, learned within `vengeance-days`, that the target killed a friend who is dead |
| **a witness** | the target refused the attacker's silence bribe and still holds the deed |
| **desperation** | the attacker is penniless at nerve level IV or worse, the target lower in level and carrying col |
| **an order** | an accepted attack order from a living marshal of a Blood oath guild ([GUILDS.md](GUILDS.md) §7.3) |
| **a break** | a nerve break struck the target (§9) |
| **a bounty** | the target is marked with a bounty on them, and the attacker holds the bounty claim |
| **evil** | the attacker was born evil (§5.5) |

Native agents attack only in defence, for a bounty, for vengeance at `vengeance_nerve_level` or worse, or
from an evil nature; only someone of their level or lower, and only when in no group, party or raid. Native
vain people instead challenge a disliked equal to a public duel to first blood, but not one they have dueled
while that duel is still among their agreements and less than a day past.

### 5.3 What it does to the one who did it

- **The mark.** Orange for unexempt harm, red for an unexempt killing, put on the moment it
  happens. Exempt: harm this minute to oneself or a friend answered, a thief caught in the act, a
  marked target carrying a bounty. A marked person cannot enter a town, and is refused its
  services, the Registry and guild registration; only their own party or group will treat them.
  Native marked people walk out by a shown exit.
- **Penance.** Orange lifts after `penance-days` without new harm, once the offender can pay
  `restitution` to the victim (stolen uniques still held are returned with it); without the col
  the mark stays. Red is never lifted.
- **Karma**, heavily, and the ceiling (§3.1); **the darkest deed**, held by every witness.
- **Strain.** A killing is the heaviest strain there is (`kill-strain`; `harm-strain` for harm), and the
  killer carries persistent guilt that does not fade as other strain does ([STRESS.md](STRESS.md) §6.1).
  Theft, bought testimony and lying apply smaller remorse (`theft-strain`, `bribe-strain`, `lie-strain`).
  Effects and witness receipts settle before remorse can trigger a break.
- **Witnesses** take the strain of seeing a death; the dead person's friends hold the strongest grudge
  there is (`killed-friend`).

### 5.4 What everyone else does

- **A bounty** (`post-bounty`): an unmarked person in a town posts col against a marked one, held
  in escrow and counted in conservation; whoever kills the target outside a town is paid and not
  marked for it. Amounts are learned from the Registry as `bounty` claims and can travel.
- **A guild** shelters its own, casts them out, or posts bounties ([GUILDS.md](GUILDS.md) §7.3).

### 5.5 Who they are

Four innate traits (`renown-natures.kdl`), a distinct `innate` family: one level, no budget cost, no stat
modifiers, dealt at arrival by independent `Crime`-stream draws at the `*-chance` rates in `crime.kdl`,
never bought, raised or lost.

- **Evil.** Feels no strain from harm, and a killing eases them; for them alone harming a person is an
  ordinary option (natively they steal or attack when short of col, and an unprovoked attack is the day's
  one crime, as a theft is). Karma falls as for anyone.
- **Selfless.** Cannot pass visible grave trouble without strain; treats injured strangers;
  refuses bribes.
- **Vain.** Refuses bribes; calls public duels.
- **Light-fingered.** Lifts or steals, once a day, the first visible chance not a friend's.

**Callous** is different: the nerve mark of going cold ([STRESS.md](STRESS.md)), what happened to
someone, cutting harm strain (`callous-strain`).

## 6. On the page

The report shows Fame levels, karma, Registry postings, the crime ledger and deaths counted by situation
(`crates/worldlab/src/report/{renown,crime}.rs`).

## 7. Contracts

World pack: `deed`, `karma` and `luck` lines on chronicle kinds, the chance rows, the fortune table and the four
innate traits. Protocol: the acts and proposals named above; `SelfStatus` carries fame rung, mark and Registry.
RNG: `RngTag::Fortune` and `Crime`; karma's lean draws nothing.

## 8. Decisions

Killing is rare and ruinous. Evil is innate and rare; callous is what a life can make. Guards turn the marked
away and do nothing else (hunting is for bounties). A duel may be to the death, by agreement, and marks nobody:
a lawful, visible way for a quarrel to end.

## 9. Open

- **The break situation is unreachable**: nothing records a nerve-break strike.
- **Robbery has no victim choice.** It succeeds on fear or fails; the victim cannot pay, refuse or fight,
  and native agents never rob.
- **Karma does not reach a fight.** The battle engine reads no karma.
- **The spare-bed fortune never relieves**: only positive fortune strain is applied.
- **The page** lacks a person's "known for", karma changes, fortunes and reputed luck, and a page per
  killing. Duels are not posted at the Registry.
