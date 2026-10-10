# Renown: fame, karma, and the people who kill

Two judgments are passed on every person in the castle, and they are kept apart on
purpose.

- **Fame is society's.** It is what people have heard, so it can be wrong, late,
  local and unfair. It is earned by being seen to do something, it travels by gossip,
  and it is spent in how others treat you.
- **Karma is the world's.** It is what a person has actually done, seen or not. It
  cannot be argued with, nobody can read their own, and it comes back as luck.

A saint nobody has heard of and a celebrated fraud are both possible. Where the two
judgments pull hardest against each other is crime, where everything turns on who saw
and who can be paid not to have, and at the far end, one person killing another.

Code: `a2_model::renown`, `crates/sim/src/{renown,crime,violence,chance}.rs`; native
choices in `crates/agent/src/agent/renown.rs`; the report in
`crates/worldlab/src/report/{renown,crime}.rs`. Content:
`content/rules/world/{renown,renown-natures,crime,violence,chance}.kdl`, and `deed`,
`karma` and `luck` lines on chronicle kinds.

## 1. Rules

1. **No decision reads karma**, the Fame figure, the crime ledger or another person's
   beliefs. Controllers receive the local Registry board and a coarse `FameRung`; they
   receive no karma, ceiling, objective Fame or fortune lean. Karma is never revealed
   to a person and always to the reader.
2. **The system marks unagreed blood and nothing else.** A blow at a person who did
   not agree to it is marked at once. Theft, fraud and killing at one remove are known
   only through witnesses, which is what gives a witness, a bribe and an accusation
   something to decide ([DECISIONS.md](DECISIONS.md) D73).
3. **A mark is perceived, never inferred.** It is part of what anyone present sees.
4. **Conservation.** Col in a bounty or a bribe is conserved; a stolen thing has
   exactly one holder and keeps its ownership history.
5. **No rule asks whether a thief or a killer is human.**

## 2. Fame

### 2.1 A deed

A **deed** is a fact, `deed(person, kind)`, whose value is how many times the holder
knows the person did it. Deed kinds are content:

```kdl
deed "boss-last-attack" {
    witness "all-present"   // who holds it at once, as seen
    unit "event"            // or "value": count the event's value
    every 1                 // units to one deed
    weight 900              // how loud: how much it adds to a name
    regard 600              // which way it cuts: admired above nought, feared or despised below
    news 950                // how eagerly it is passed on
    decay-per-day 2         // how fast a held deed fades
}
```

**Weight** and **regard** are two numbers because being known and being liked are
different: a killer has a great name. `unit "value"` lets `mended-wounds` count a
hundred wounds mended; remainders carry between events.

A chronicle kind names a deed for one of its roles (`deed "<role>" "<kind>"`), and
recording that event teaches the deed to its direct witnesses at full confidence:

| Policy | Direct witnesses |
|---|---|
| `all-present` | every living person at the event's location |
| `actors` | the living people the event names |
| `local-audience` | the performer's attended local company (the observer's daily stranger sample and its quota, with friends, active groups and current obligation peers), plus the performer and the event's participants living at the location, deduplicated, learning in ascending ID |

Private kinds are filtered by the shared visibility contract
([knowledge-and-social.md](knowledge-and-social.md#who-learns-of-an-event)). The
crime, duel, refusal and guild resolvers teach their deeds directly to the witnesses
they compute, not through the authored policy. From there a deed travels as any
belief does: told in taverns, written in a guide, held on someone's word at one more
hop, forgotten if nobody repeats it. The `deed` fact holds at most 24 a head; its
eagerness and decay are each deed kind's own.

Thirty-four kinds are authored:

| Admired | Feared or despised |
|---|---|
| `boss-last-attack`, `led-boss-clear`, `first-floor` | `killed-player`, `attacked-player` |
| `turned-fight`, `saved-life`, `held-nerve` | `abandoned-companions`, `broken-word` |
| `discovered`, `named-catch`, `crafted-finest` | `thief`, `robber`, `briber` |
| `kept-word`, `taught-craft`, `mended-wounds` | `false-witness`, `false-accuser` |
| `duel-won`, `guild-founder`, `guild-open-hand` | `duel-lost`, `duel-refused`, `refused-help` |
| `faithful-care`, `named-dish`, `fed-the-hungry`, `well-reviewed` | `admitted-betrayal`, `served-bad-meal`, `ill-reviewed` |

A broken promise for lack of col or goods (the person could not, rather than would
not) carries no `broken-word` deed and no karma.

### 2.2 What a name is worth, to each person who holds it

Fame is never a number an agent reads off the world. `a2_model::renown::name` weighs
the deeds **the holder** holds about someone, by weight, count and confidence, into a
**name** (how loud) and a signed **standing** (which way). A feared person can have a
loud name. Decisions read those:

| Where | What a good name with the holder does |
|---|---|
| a proposal | one reason per held deed, standing × `proposal-weight`; the reply cites the deed facts |
| a stranger's word | with no relationship to the teller, a held name stands in for trust when weighing what they say ([knowledge-and-social.md](knowledge-and-social.md#acquiring-beliefs)) |
| choosing a smith or a material seller | trust + respect + standing |
| a raid meeting | trust + standing below nought: the call is distrusted |
| party, band and guild invitations | candidates ranked with standing |
| robbery | only someone the victim fears enough can rob them (§4.2) |

Four-dimension personal relationships still represent direct dealings.

### 2.3 Fame is local, and late

A deed is known where its witnesses went and to whom they talked. The hero of the
first floor is nobody on the third until the news walks there. A deed done before no
witness is no fame until its doer tells it, and a person's account of their own deed
is held at most at `brag-confidence` (350).

**Songs.** A deed can become a song of a town's tavern ([knowledge-and-social.md
§4](knowledge-and-social.md#4-gossip)): someone who holds a deed of another's surely, one that
weighs at least the `bar` rules' `song-weight`, makes a song of it there (`make-song`; nobody
sings their own, a town sings a deed of one person once and at most `songs-per-town` songs,
the oldest giving way, and nobody makes a second within `song-days`). At every session of
that tavern everyone but its subject hears the deed at `song-confidence`, as the maker's
account one hop on, so the deed reaches the whole room at once where talk passes a few facts a
pair, and each new holder adds to its subject's name, the Fame figure and the Registry board.
Hearing the same song again adds nothing: it is one account. Native bartenders make songs of
the loudest admired deeds they hold.

### 2.4 What it costs

- **Asked.** Refusing a commission or an escort when the refuser's Fame figure is at
  least `cost-threshold` (1,500) is noticed: the `refused-help` deed and failure
  strain. Ordinary invitations, negotiations and offers of goods or training stay
  unaccepted proposals when declined, with their receipts and relationship effects
  and no refused-help deed.
- **Watched.** A known person's damaging deed strains them (`failure-strain`, 20) where
  a nobody's does not.
- **Envied.** Weekly, a person's affinity falls by `envy` (10) toward anyone they know
  whose held name is above their own and above the threshold.
- **Worth it.** A name is a reason to be robbed, challenged to a duel, or killed by
  someone who wants to be known for it.

### 2.5 The Fame figure, and the Registry

The castle is a game, and games keep score.

- The **Fame figure** (`World::fame`) is the world's own tally: for each person, the
  name living people hold of them. It is truth about what is believed, kept by the
  game layer as a boss's strength is. Resolvers use it (guild prestige, the refusal
  threshold); no decision does.
- **The Registry** is every town's game office. Every `board-days` (7) each town
  **posts** the `board-size` (10) names most spoken of among people on its floor, each
  with their best-known deed and its highest held count (`posted_registry`). A person
  reads the board at their daily review in town; it teaches its claims at
  `board-confidence` (500) with `Source::Registry(town)` provenance, and direct
  evidence stays stronger. One receipt per town and board day stops rereading from
  raising confidence. So the board is itself gossip, a week late and one floor wide,
  and being on it makes a person more known. Weight and standing are withheld; the
  board says who and for what.
- A person's own sense of their fame is the **`FameRung`** in their status: unknown,
  heard of here, known on this floor, known everywhere. It follows the floors whose
  boards they have read their own name on (and a witnessed duel won), and falls when a
  later board drops them.
- The Registry registers guilds ([GUILDS.md](GUILDS.md) §3.2) and keeps bounties,
  accusations and postings (§4.5, §5.4). It is run by the game and takes no bribe.
- A town's notice board also carries **reviews**: anyone who ate at a counter may, within
  the patronage rules' `review-days`, post a rating of its keeper there (`review`), its
  stars the meal's grade; one review a house on each board, the latest, standing
  `review-stands` days. Stars at or above `praise-stars` are the keeper's `well-reviewed`
  deed, at or below `pan-stars` their `ill-reviewed` deed: those present learn it when it is
  posted, and readers at their daily review at `board-confidence`, from the board. A review
  is the critic's own word, not the Registry's tally, so it can say any house, known or not.

The report shows the figure as a level: **Citizen** below 1,500; **Established** from
1,500 (the cost threshold); **Distinguished** from 5,000; **Illustrious** from
15,000; **Exalted** from 50,000; **Legendary** from 150,000; **Godlike** from 500,000.
Later boundaries rise roughly threefold as held deeds reach a wider audience.

## 3. Karma

### 3.1 The judgment

Each person has a **karma**, a signed number the world keeps and never shows them. It
moves when a chronicle event is recorded whose kind carries a `karma` line for one of
the person's roles. Witnesses do not matter.

- **Raised** by what helps another: a life saved (+80), mercy (+30), wounds treated
  (+20), a promise kept (+10), a lesson given (+10), a discovery or a new floor (+5).
  **Raised by wonder**: a first moment ([WHIMSY.md](WHIMSY.md)) +50, and a shared one
  +5 to each.
- **Lowered** by harm: a companion abandoned (−80), a promise broken (−40), a robbery
  (−40), false witness (−40, to both buyer and seller), a fidelity breached (−30), a
  bribe offered (−25) or taken (−15), a theft (−20), a bought silence broken (−10), a
  person attacked (−100), a person killed (−600), and −200 more for a killing nobody
  else saw or a death in a duel without just cause.
- A duel won against someone who had it coming (§5.1) raises it (+60).
- It is bounded to ±`karma-limit` (1,000) and **settles** `karma-settle` (2) a day
  toward the middle. A killing sets a ceiling (`kill-ceiling`, −300) it can never again
  rise above.

Fame and karma are two lines on the same chronicle kind and may disagree: a ruthless
last attack that left a companion to die is a famous deed and a black mark.

### 3.2 Luck

Karma comes back as luck, in two ways.

**The lean.** Every draw made for or against a person goes through one gateway
(`chance.rs`, rows in `chance.kdl`). The person's karma shifts the odds by
`karma × lean / 1000`, where each row authors its `lean`: 50 for most, so at most one
in twenty at the far ends; 0 where no outcome favours anyone. An ordered range keeps a
fractional draw position, so a small lean stays small in a range of two or three
choices, and no extra draw is consumed. Unordered choices with a natural merit
(which encounter, which trap victim, which fish) lean through domain weights. What
falls, what is found, whether a line bites, whether a grade comes up fine, whether a
wound goes bad, whether a trap is seen, whether a theft or a bribe-taker's silence
holds: each leans by the karma of the person it is drawn for.

**Fortunes.** Once a week each person has a 12% chance (`fortune-odds`) of a
**fortune** from an authored table: a purse found, a spare bed on a wet night, bad
dreams, a strap that parts. Karma leans which side (two to one at the far ends), then
the kind is drawn by weight. Fortunes use their own continued stream, keep the last
eight receipts, count their col as a money source, and are chronicled with the lean
written beside them.

### 3.3 Nobody knows their own

A person cannot see their karma. They can only notice luck, theirs and other
people's. A fortune, a rare catch, a named fish landed or lost, a masterwork, a trap
spotted or sprung, an infection worsening or cured, seen by someone, becomes a
**belief** `luck(person)`, an opinion with no truth. It fades, is told, can be wrong,
and is acted on: a luck belief about a proposer counts toward accepting their party
invitation or raid signup.

### 3.4 Where it shows

At the far ends the system shows judgment over a person's head. One who strikes
another player is marked **orange**, one who kills, **red** (§5.3). A mark is seen, not
believed.

## 4. Crime

What makes a crime interesting is the same thing that makes fame interesting: **who
knows.**

### 4.1 What the game sees and what only people see

- **A blow struck at a person is seen by the system.** It marks the striker at once,
  witnesses or none.
- **Everything else is seen only by whoever was there**: a purse lifted, a store
  emptied, a commissioned piece kept, a false account told on purpose. The system marks
  none of it. Whether anyone pays for it depends on who saw, whom they tell, and
  whether they are believed.

So a thief can be known to everyone and unmarked, and a careful one known to nobody.
The crime ledger records everything for the reader and is never readable by a
controller.

### 4.2 Theft

| Act | Is | Decided by |
|---|---|---|
| **`lift`** | taking from a person at the same place | each bystander, the victim included, may notice: a draw against `lift-notice` scaled by the noticer's perception and the thief's agility, the crowd hiding the hand |
| **`steal`** | taking from a household or group store the thief may enter | the same notice draw at `take-notice`; a vault's ledger names who took what |
| **`rob`** | demanding goods with a threat | succeeds only if the victim's held standing of the robber is at or below −`robbery-fear` (500); everyone present witnesses it |

`take` stays withdrawal from one's own home. Keeping an entrusted unique piece past
its return (a commission, a loan) joins the private theft ledger while the piece is
still held; the lender learns the broken word, not the hidden custody.

What is stolen stays what it was. A stolen one-of-a-kind weapon or armour worn openly
is **recognised** by a co-located former owner, maker or witness of the theft: they
record `caught-stealing` and come to hold the *current carrier* a thief, so an
innocent later buyer can be suspected and recognition never reveals an unknown
earlier thief. Col and common stock are anonymous once gone. A marked seller is quoted
`stolen-sale-share` (a quarter) for unique goods and cannot trade in towns; what the
seller privately knows changes no quote. Theft strains the thief (`theft-strain`).

### 4.3 Witnesses

Anyone who saw a crime holds it as a deed seen, at full confidence. A witness learns
their own observed lower bound of the criminal's deeds, never the hidden lifetime
total. From there a witness may **tell** it, **accuse** at a Registry (§4.5), or
**keep** it and be paid for silence (§4.4).

### 4.4 Bribery

One proposal, general on purpose (`Bribe`): pay someone to do, or not do, a named
thing. It is accepted or refused like any proposal and kept or broken like any
obligation.

| A bribe for | Buys | And if it goes wrong |
|---|---|---|
| **silence** about a deed | the taker withholds that claim from ordinary gossip | an accusation breaks it, and a rare daily slip (`bribe-break-odds`) has the taker tell their company; either is `silence-broken` |
| **testimony** the taker does not believe | false witness: the taker tells everyone present | both buyer and seller hold the `false-witness` deed; a taker who already holds the asserted value cannot accept, since that would not be false |
| **a blind eye** | a guild's quartermaster not using their power | a broken word |
| **a vote** | a hand at a guild's meeting ([GUILDS.md](GUILDS.md) §6.3) | |

Offering a bribe strains the briber a little and is chronicled at the proposal;
refusing one teaches the refuser that the offer was made (the `briber` deed). Bought
testimony never replaces the taker's own knowledge with an observed lie.

Native bribery is silence only, at `bribe-price`, offered to a visible accuser named
on one's own posting; selfless and vain people refuse every bribe. The town's guards
and the Registry are the game's and take nothing.

### 4.5 Accusation

An unmarked witness in a town lays a held crime deed before the Registry (`accuse`).
Each accuser counts by `accusation-base` plus their weight on the town's posted board,
times their confidence; a negative standing on the board counts for nothing. When
distinct accusers reach `accusation-threshold` (1,200) the accused is **posted**: marked
orange, with restitution owed. The board names who accused.

A posting can be **answered** (`answer-posting`) with held claims denying the deed or
damning an accuser. If the answer's weight reaches the posting's, it falls: each
accuser gains the `false-accuser` deed, taught to everyone present, and the mark clears
unless the accused has since done unexempt harm. So a person can be framed, a guilty
one talked clear, and what decides it is who is believed.

## 5. People who harm people

### 5.1 Duels first

Most violence between people should not be murder. A **duel** (`Duel` proposal) is
agreed to, at a place and window, and settles when both are present and not
travelling. It is a fight in the engine, and because both agreed to it the system
marks nobody, whatever its terms and however it ends.

| To | Ends when |
|---|---|
| **first blood** | the first blow that draws it |
| **half strength** | one of them is at half |
| **the death** | one of them is dead ([DECISIONS.md](DECISIONS.md) D73) |

The engine enforces the nonlethal terms after a whole effect, so a heavy blow near
the line can still kill; it was agreed to, so nobody is marked.

- **Public or private.** A public duel's witnesses are everyone present, so its
  outcome is a deed for a crowd at once. A private duel's are the pair and their own
  company; nothing else is known unless one of them tells it.
- **Fame.** The winner gains `duel-won`, worth more for a public duel, for one to the
  death, and by the loser's name as the witness holds it. A challenger who loses a
  public duel gains `duel-lost`. Refusing a public challenge from someone not far
  stronger (`equal-strength`, 1.5 times one's level) is `duel-refused` (which records the terms it was
  made on); refusing someone far stronger costs nothing.
- **Karma judges the cause, not the form.** A duel is righteous when the loser is
  marked or their karma is below −300: the winner gains karma. A death in a duel that
  was not righteous costs the winner karma.
- **Strain.** Killing in a duel is not murder and is still a killing: it strains the
  winner (`duel-kill-strain`) less than an unprovoked killing and more than any fight
  with a creature, and less again (`righteous-kill-strain`) if righteous.

Native vain people challenge someone of their level they dislike to a public duel to
first blood.

### 5.2 The attack

One act, `attack-player`, against a co-located person outside a safe place, with
neither busy. It is a fight like any other. **It is for extreme situations, and the
resolver checks that the claimed situation holds:**

| Situation | Admitted when |
|---|---|
| **defence** | the target actually harmed the attacker or a friend this minute, or is a thief caught in the act |
| **vengeance** | the attacker holds, learned within `vengeance-days` (30), that the target killed a friend who is dead |
| **a witness** | the target refused the attacker's silence bribe and still holds the deed |
| **desperation** | the attacker is penniless at nerve level IV or worse, the target lower in level and carrying col |
| **an order** | an accepted attack order from a living marshal of a Blood oath guild ([GUILDS.md](GUILDS.md) §7.3) |
| **a break** | a nerve break struck the target (§9) |
| **a bounty** | the target is marked with a bounty on them, and the attacker holds the bounty claim |
| **evil** | the attacker was born evil (§5.5) |

A duel is not on this list because it is agreed to; it is the lawful road for most of
the same quarrels. Native agents attack only in defence, for a bounty, for vengeance
at nerve level IV or worse, or from an evil nature, only someone of their level or
lower, and only when they are in no company.

### 5.3 What it does to the one who did it

- **The mark.** Orange for unexempt harm, red for an unexempt killing, put on the
  moment it happens. Exempt: harm this minute to oneself or a friend answered, a thief
  caught in the act, a marked target carrying a bounty. A marked person cannot enter a
  town, and is refused the inn, rest, the tavern, town treatment, shops, services, the
  Registry and guild registration; only their own party or group will treat them.
  Native marked people walk out by a shown exit.
- **Penance.** Orange lifts after `penance-days` (21) without new harm, with stolen
  uniques still held returned and `restitution` (60 col) paid to the victim
  automatically. Red is never lifted.
- **Karma**, heavily, and the ceiling (§3.1).
- **The darkest deed**, held by every witness, told faster than anything else.
- **Strain.** For nearly everyone a killing is the heaviest strain there is
  (`kill-strain`, 90; harm 35), and the killer carries persistent guilt that does not
  fade as other strain does ([STRESS.md](STRESS.md) §6.1). Theft, bought testimony and
  deliberate lying apply smaller authored remorse. All effects and witness receipts
  settle before remorse can trigger a break.
- **Everyone who saw.** Witnesses take the strain of seeing a death; witnesses who
  were the dead person's friends turn on the killer with the strongest grudge there is
  (`killed-friend`).

Killing without being marked is possible, and is the worst thing a person here can
do: leading someone into what will kill them, a briefing false on purpose. The system
sees none of it; karma sees all of it.

### 5.4 What everyone else does

- **Avoid, refuse, warn.** The deed does this by itself, through §2.2.
- **A bounty** (`post-bounty`): an unmarked person in a town posts col against a marked
  one. The col is held in escrow and counted in conservation; whoever kills the target
  outside a town is paid and is not marked for it. Bounty amounts are learned from the
  Registry as `bounty` claims and can travel.
- **A guild** shelters its own or casts them out, and posts bounties from its purse
  ([GUILDS.md](GUILDS.md) §7.3).

### 5.5 Who they are

Four innate traits, a distinct `innate` family: one level, no budget cost, no stat
modifiers, dealt at arrival by independent draws on the `Crime` stream and never
bought, raised or lost.

- **Evil** (8 in 1,000). Feels no strain from harm, and a killing eases them; for them
  alone harming a person is an ordinary option, and natively they steal or attack when
  short of col. It gives nothing on the sheet; karma falls for them as for anyone.
- **Selfless** (8 in 1,000). Cannot walk past visible grave trouble without strain;
  treats injured strangers; refuses bribes.
- **Vain** (80 in 1,000). Refuses bribes; calls public duels.
- **Light-fingered** (60 in 1,000). Lifts or steals, once a day, the first visible
  chance that is not a friend's.

What a life can make is different and has its own name: **callous**, the nerve mark of
going cold ([STRESS.md](STRESS.md)), cuts harm strain to a quarter. Evil is who someone
is; callous is what happened to them.

## 6. On the page

- **Renown.** The top names by Fame level with their movement, a karma histogram,
  the lowest-karma bars, and each town's last Registry posting with how long each name
  has been posted.
- **A person's sheet** shows their Fame level and a karma bar labelled as something
  nobody in the world can see; their lifeline traces karma and fame with the judgments
  that moved them.
- **The crime ledger**: the wanted, every theft (seen or not), bribes and accusations,
  and duels and killings with a count of deaths by situation and links to the kept
  fights.

## 7. Contracts

| Where | What |
|---|---|
| World pack | deed kinds; `deed`, `karma` and `luck` lines on chronicle kinds; facts `deed`, `luck`, `bounty`, `player-attacked`, `player-killed`; chance rows with `lean`; the fortune table; crime, violence and renown rules; the four innate traits |
| Chronicle | `fortune`, `stole`, `robbed`, `caught-stealing`, `bribe-offered`, `bribe-taken`, `bribe-refused`, `silence-broken`, `false-witness`, `accused`, `posted`, `posting-fell`, `marked`, `penance-done`, `bounty-posted`, `bounty-paid`, `duel`, `duel-lost`, `duel-refused`, `attacked-player`, `killed-player`, and a deed made a tavern song and sung to people who had not heard of it (`song-made`, `song-sung`). A deed passing from mouth to mouth is a propagation record, not a chronicle kind |
| Protocol | acts `lift`, `steal`, `rob`, `accuse`, `answer-posting`, `attack-player`, `post-bounty`, `make-song`; proposals `Duel`, `Bribe`; `SelfStatus` carries the fame rung, mark and local Registry; a perceived person carries their mark |
| RNG | `Fortune` (25), `Crime` (30). Karma's lean draws nothing |
| State | per-person karma, ceiling, mark, penance and fortune ring; per-town boards and tavern songs; open bounties and postings; the crime ledger. Sizes are in [architecture.md](architecture.md)'s memory budget |

## 8. Decisions

1. **Killing is rare, ruinous and for extremity**, and that is measured: deaths by
   situation in the crime ledger.
2. **Evil is innate, explicit and rare.** Dealt on arrival and never acquired.
   *Callous* is what a life can make, a different thing with a different name.
3. **Crime is theft, witnesses, bribery and accusation**, with bribery as one general
   proposal.
4. **The system marks unagreed blood and nothing else.** The source marks a thief the
   moment they steal; this departs from it on purpose (D73).
5. **Karma is never revealed** to a person and always to the reader.
6. **The lean** is at most one in twenty on a draw at the far ends of karma, and
   fortunes lean two to one.
7. **The Registry** (board, bounties, accusations, guild registration) is one office in
   each town, run by the game and unbribable.
8. **Two numbers**, weight and regard. One number cannot tell a hero from a murderer.
9. **Guards turn the marked away and do nothing else.** Hunting is for bounties.
10. **A duel may be to the death**, by agreement, public or private, and marks nobody
    (D73): a lawful, visible way for a quarrel to end, fame won or lost in an afternoon,
    and karma for standing up to someone who had it coming.

## 9. Open

- **The break situation is unreachable.** A nerve break's strike is a no-op, so no
  attack can be admitted as a break.
- **Robbery has no victim choice.** It succeeds on fear or fails; the victim cannot
  pay, refuse or fight, and native agents never rob.
- **A witness cannot be frightened**, only bribed; a theft noticed in the act cannot be
  answered by demanding the thing back.
- **Karma does not reach a fight.** The battle engine reads no karma.
- **The spare-bed fortune never relieves**: only positive fortune strain is applied.
- **The page** lacks a person's "known for", karma changes, fortunes and reputed luck,
  the gap between what was done and what is believed, a page per killing with what the
  killer paid since, and a duel's crowd and effect on both names. Only the fishing
  contest's tooltip names karma's lean.
- Duels are not posted at the Registry.
