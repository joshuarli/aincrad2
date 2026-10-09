# Renown: fame, karma, and the people who kill

Status: **R0 and R1 are implemented. The parallel wave adds R2 and R3, with R4 connected through the Guilds lane.** Campaign R of [CAMPAIGNS.md](CAMPAIGNS.md). It was
a sketch under *Society*; this is the plan.

Two judgments are passed on every person in the castle, and they are kept apart on
purpose.

- **Fame is society's.** It is what people have heard, so it can be wrong, late,
  local and unfair. It is earned by being seen to do something, it travels by gossip,
  and it is spent in how others treat you.
- **Karma is the world's.** It is what a person has actually done, seen or not. It
  cannot be argued with, nobody can read their own, and it comes back as luck.

A saint nobody has heard of and a celebrated fraud are both possible, and both are
stories. The rest of this plan is where the two judgments pull hardest against each
other: crime, where everything turns on who saw and who can be paid not to have; and
at the far end, one person killing another.

The implementation lives in `content/rules/world/renown.kdl`, the content compiler,
`a2_model::renown`, `sim::renown`, the chance gateway and report's renown panel.
`World::fame(PlayerId)` tallies living holders; `posted_registry(LocationId)` returns
the last published local board. Controllers receive the board's claims and a coarse
`FameRung`; they receive no karma, ceiling, objective Fame or fortune lean receipts.
A Registry account has its own belief provenance and competes with direct evidence.
Per-town publication receipts prevent rereading one board from increasing confidence.

Existing discoveries, rescues, last attacks, leadership of clears, first floors, kept and broken words,
abandonment, masterworks, named catches, lessons and a hundred wounds mended carry authored deeds. Deeds
retain the existing belief cap, gossip, confidence and per-kind decay machinery.
Name and regard influence proposals with belief reasons, raid distrust, selecting a
smith or material seller, and invitations. Known refusals of assistance and failures
cost their name and strain; rival names bring envy. The board retains its weekly history and
teaches its delayed claims when read in town.

Karma consequences are private and settle each day. Every chance row has an explicit
ceiling. Ordered ranges retain fractional draw positions so a small lean remains
small even in a range of two or three choices; no extra draw is consumed. Unordered
trap victims, encounter difficulty and fish rarity use domain merit weights, while
choices with no favourable ordering have zero lean. Weekly authored fortunes use a
continued stream, preserve eight receipts, count their money source, and teach luck
beliefs. Ordinary visible catches, trap outcomes, masterworks and infection changes
also teach luck. The report shows Fame by level, the last Registry posting with how long
each name has been posted, private judgment and its authored causes, fortunes, belief
gaps and each chance ceiling.

Chronicle lines for Tempo's turned fights, Nerve's held breaks, Whimsy's moments and
Guilds' founding and joining are applied when those lanes are integrated. Those
lines use the same `deed`, `karma` and `luck` consequences; no new resolver is needed.
Crime and player combat now use shared protocol acts and proposals. `lift` takes from a person, `steal` takes from a named household or group store, and existing `take` remains withdrawal from one's own home. A typed posting ID names a Registry appeal. Theft keeps physical ownership history and conserved col, while noticing and item recognition teach provenanced subjective claims. Innocent subsequent carriers can be suspected; recognition does not reveal a secret prior thief.

Accepted bribes use the ordinary commitment lifecycle, and named silence suppresses ordinary gossip until a holder explicitly breaks it or the authored rare disclosure occurs. Accusations and appeals use held evidence and the local Registry's posted names. A broken custody promise joins the private theft ledger only if the entrusted unique piece is still held. The lender learns the failed word; hidden continuing custody is not revealed until recognised. The private crime ledger remains reader data. NPC sale quotes and settlement share one authored fraction for unique goods this carrier knows were stolen. An unaware subsequent carrier receives the ordinary quote; anonymous common stock stays anonymous. Unique batch sales sum item prices in stable item order. Visible marks deny town admission and services, orange requires elapsed harmless weeks, returned stolen unique goods and paid restitution, and red remains permanent. Bounties hold contributed col until collection.

Public and private duels are agreed proposals on first blood, half vitality or death. The battle engine enforces nonlethal stopping terms after a whole effect; a lethal blow can still kill. Player fights use the ordinary bodies, equipment, doctrine and external battle choices, retaining frozen inputs across a pending choice. Unagreed blood marks the striker as it occurs; agreed duels, truthful defence and marked bounty targets have their stated exceptions. Theft, bought testimony and deliberate lying apply authored remorse; killings additionally set a private recovery ceiling and persistent strain. An innate evil nature feels no guilt. All effects and witness receipts settle before remorse can trigger a break. The four natures are a distinct `innate` trait family: one level, zero budget cost and no stat modifiers. They are dealt separately and cannot be purchased or raised. Native choices receive the same visible marks, local boards, goods and their own beliefs as external controllers.

Guild vote and blind eye bribes call the Guilds lane's validated effects. Blood orders require an explicit accepted order from a living Marshal in a Blood oath guild; belonging to one alone authorizes no attack. Guild shelter, casting out, prestige and purse-funded bounties are integrated with those same marks and conserved escrow.

Focused checks cover unseen gossip, local delayed publication, objective tally,
hidden judgment observation equality, opposite chance leans, fortunes of both signs,
money conservation, snapshot persistence, proposal belief reasons and compiler
rejection of invalid authored rules. Performance gates and long batches were waived
for this feature wave; the counters remain authored for later exercise runs.

## 1. The baseline before R0

| Before R0 | What R0–R4 add |
|---|---|
| Beliefs with confidence and provenance, passed on by gossip with a per-kind eagerness, fading unless retold; a `reputation` fact, an opinion with no truth | A **deed**: a fact about a particular thing a particular person did. Reputation is a number about a person with nothing behind it |
| Chronicle kinds with named roles, typed fields and weights; last-attack, boss clears, rescues, abandonment and broken promises all recorded | Any of them reaching a stranger's head as something that person did |
| Four-dimension relationships with remembered events | Any effect of being known by people one has never met |
| About thirty draws for or against a person, each keyed and reproducible | Anything that leans them. A world that notices |
| Traits a person arrives with; drift; five fears | A person born evil. A person who cannot walk past |
| Fights between any two sides in the engine; safe towns | A verb for attacking a person. A mark. A bounty. A duel |
| Broken obligations remembered as wrongs; a household's store with a ledger of takings; provenance on every one-of-a-kind thing | Taking what is not yours. A witness as something more than a gossip. Paying someone to keep quiet |
| Epithets planned in [STORY.md](STORY.md) as "what enough people have come to believe about someone" | The tally they name |

## 2. Fame

### 2.1 A deed

A **deed** is a fact: *this person did this thing*. It is a new fact kind,
`deed(person, kind)`, with a count where the kind repeats. Deed kinds are content:

```kdl
deed "last-attack-floor-boss" {
    describe "Struck the blow that felled a floor's boss."
    weight 900          // how much it adds to a name
    regard 600          // which way: admired above nought, feared or despised below
    news 950            // how eagerly it is passed on
    decay-per-day 2     // slow: this is remembered
    witness "all-present"
}
```

A deed is made when a chronicle event is recorded whose kind carries a `deed` line
naming a role ([CAMPAIGNS.md](CAMPAIGNS.md) §4). Whoever the kind says witnessed it
holds the deed at once as seen. From there it travels as any belief does: told in
taverns, written in a guide, held on someone's word at one more hop, forgotten if
nobody repeats it. Nothing about gossip is rebuilt.

The authored witness policy chooses direct evidence:

| Policy | Direct witnesses |
|---|---|
| `all-present` | Every living person at the event location. |
| `actors` | Living people named by the event. |
| `local-audience` | The performer's attended local company, plus the performer and event participants who are living at the event location. |

The local audience uses the existing observer/day stranger sample and its
authored quota, retaining friends, active groups and current obligation peers.
It is deduplicated and learns in ascending player order. People beyond this
audience can learn through gossip and published accounts. World pack format 41
adds this policy; saved content packs must be rebuilt.

Starting kinds, each a line on a chronicle kind that exists or that another campaign
adds:

| Admired | Feared or despised |
|---|---|
| last attack on a floor boss; on a field boss | killed a player (the darkest; travels fastest) |
| led the raid that cleared a floor | attacked a player; robbed one; stole, and was seen |
| first to stand on a floor | left companions in a fight |
| turned a fight ([TEMPO.md](TEMPO.md) §4.5) | broke a promise that cost someone |
| saved a life in a fight; stood over the fallen | a briefing that got people killed |
| mapped a level; found and named something | emptied a store and left |
| made the finest piece of a craft yet | ran from a boss's door |
| landed a named fish; cooked a feast | deposed a leader ([GUILDS.md](GUILDS.md) §6), admired or despised by which side one was on |
| mended a hundred wounds; taught someone a craft | owes and does not pay |
| won a duel, more for a public one and for a great opponent; faced down someone feared; founded a guild | lost a duel they called; refused a public challenge from an equal |
| held at level V ([STRESS.md](STRESS.md) §3.3) | took a bribe; offered one; bore false witness |
| brought in a bounty; caught a thief | accused someone falsely |

Two numbers, not one, because being known and being liked are different. **Weight**
is how loud a deed is. **Regard** is which way it cuts. A killer has a great name.

### 2.2 What a name is worth, to each person who holds it

Fame is never a number an agent reads off the world. Each person weighs the deeds
**they** hold about someone, at the confidence they hold them, and gets two things:
how much they have heard of this person (their **name**, to this holder) and what
they think of it (their **standing**, to this holder). Decisions read those:

| Where | A good name with the holder does |
|---|---|
| a proposal from a stranger | trusted sooner; accepted on less |
| a raid call | answered by people who do not know the caller. This bears directly on the stalled recruitment STATUS records |
| a stall, a commission, a lesson, a healer | chosen over an unknown at the same price; a higher price borne |
| joining | a band wants them; a guild's recruiter approaches them |
| a fight | a companion who knows them for it starts heartened beside them ([TEMPO.md](TEMPO.md) §4.5) |
| a dispute | their word is taken over a nobody's |

A fearsome name does different things with the same machinery: people give way,
pay, do not pursue, and do not come to the rescue.

### 2.3 Fame is local, and late

A deed is known where its witnesses went and to whom they talked. The hero of the
first floor is nobody on the third until the news walks there. A deed done before no
witness is no fame at all until its doer tells it, and a doer's own account is held at
a brag's confidence.

### 2.4 What it costs

- **Asked.** The known are asked to provide assistance. Refusing a commission or
  escort is noticed and carries the authored `refused-help` deed and failure strain.
  Ordinary invitations, negotiations and offers of goods or training remain
  unaccepted proposals when declined: their receipts and relationship effects
  remain, but they carry no refused-help deed or its strain. A broken accepted
  promise or another damaging deed still carries the authored failure cost.
- **Watched.** A known person's failure is a deed where a nobody's is nothing, and it
  strains them more ([STRESS.md](STRESS.md) §6.1).
- **Envied.** A great name sours the ties of those who think it was theirs to have.
- **Worth it.** A name is a reason to be robbed, challenged to a duel, or killed by
  someone who wants to be known for it.

### 2.5 The Fame figure, and the Registry

The castle is a game, and games keep score. In each town a **Registry** posts, once
a week, the names most spoken of on that floor.

- The **Fame figure** is the world's own tally: for each person, the weighted deeds
  of theirs that living people hold, by confidence. It is truth about what is
  believed, kept by the game layer, as a boss's strength is.
- The HTML report shows that tally as a level, not a number: **Citizen** below
  1,500; **Established** from 1,500; **Distinguished** from 5,000;
  **Illustrious** from 15,000; **Exalted** from 50,000; **Legendary** from
  150,000; and **Godlike** from 500,000. The first boundary is the fame cost
  threshold at which harmful deeds and refusals draw added strain; later
  boundaries rise by roughly threefold as held deeds reach a wider audience.
- The Registry's board is a thing people read by standing in front of it. Reading it
  teaches the top names and what each is most known for, as told by the Registry.
  So the board is itself gossip, a week late and one floor wide, and being on it
  makes a person more known. Fame feeds fame, as it does.
- The Registry is who registers a guild ([GUILDS.md](GUILDS.md) §3). It reads the
  figure. A band learns whether it is known enough by asking.
- A person's sense of their own fame is what people do: the board, being greeted,
  being asked. Their sheet in the protocol carries a coarse rung (unknown, heard of
  here, known on this floor, known everywhere), which is what a game's own interface
  would show.

**Epithets** are the story plan's, and are this tally named: when enough people hold
the same deeds of someone, the pattern that recognises it gives the name.

## 3. Karma

### 3.1 The judgment

Each person has a **karma**, a signed number the world keeps and never shows them.
It moves when a chronicle event is recorded whose kind carries a `karma` line for one
of its roles. Witnesses do not matter. Nobody saw it; it counts.

- **Raised** by what costs the doer and helps another: a life saved at risk, a
  stranger treated, a gift (by its share of the giver's purse, so a poor person's
  coin outweighs a rich one's), a debt forgiven, a promise kept at a price, a find
  shared and not sold, a wake kept, teaching for nothing.
- **Raised, a little,** by wonder. A first moment ([WHIMSY.md](WHIMSY.md) §1) adds
  to karma, and a shared one adds to both. The world smiles on those who stop to
  look at it.
- **Lowered** by harm: a promise broken, a companion left, a lie that got someone
  hurt, a theft, a bribe given or taken, false witness, a blow struck at a person, a
  killing. Most of all by a killing nobody saw (§5.3).
- It **settles** slowly toward the middle, as everything does, with one exception: a
  killing sets a ceiling on how far a person's karma can ever recover.

Amounts are content. A deed for fame and a judgment for karma are two lines on the
same chronicle kind and may disagree: a ruthless last attack that left a companion to
die is a famous deed and a black mark.

### 3.2 Luck

Karma comes back as luck, in two ways.

**The lean.** Every draw made for or against a person goes through one gateway
([architecture.md §8](architecture.md#8-randomness)), each kind a content row. Karma shifts the odds there by
a small amount in the person's favour or against it, up to a ceiling the row states.
What falls, what is found, whether a line bites, whether a grade comes up fine,
whether a wound goes bad, whether a trap is seen in time, which of a party it takes,
whether a moment comes, whether a level is held or broken
([STRESS.md](STRESS.md) §3.2).

In a fight, karma touches the edges and never the blows: who notices whom first
([TEMPO.md](TEMPO.md) §3.2), whether a downed person lasts until someone reaches
them, which of two equal wounds is the one taken. Preparation and knowledge still
decide fights. Luck decides how they started and how they ended.

**Fortunes.** Once a week each person may be drawn a **fortune** from an authored
table: small things that happen to people. A purse found in a ditch. A stranger with
a spare bed on a wet night. The one mushroom that matters, where nobody looked. Or a
strap that parts at the wrong moment, a meal that turns, a night of bad dreams, a
creature of unusual size that has taken an interest. Everyone gets them, rarely.
Karma leans which kind. So the kind are, visibly and countably, a little luckier and
the wicked a little cursed, and each fortune is an event in a life with the lean
written beside it.

Every tooltip on the page that states a chance says that karma leans it and by how
much at most.

### 3.3 Nobody knows their own

A person cannot see their karma. They can only notice their luck, and each other's.
A run of good or bad draws seen by someone becomes a **belief** about that person
(`luck(person)`, an opinion): "she has been lucky ever since she gave that medkit
away." It can be wrong. It is told. People act on it: the lucky are wanted in a
party and the unlucky are edged out of one. Superstition is a story the simulation
gets for nothing, and now and then it is true.

### 3.4 Where it shows

At the far ends karma stops being hidden, as in the source material: the cursor over
a person's head. One who strikes another player is marked **orange**; one who kills,
**red**. A mark is seen, not believed. §5 says what it costs.

## 4. Crime

Harm short of blood. It was under *Society* in the roadmap; it belongs here, because
what makes a crime interesting is the same thing that makes fame interesting: **who
knows.**

### 4.1 What the game sees and what only people see

The castle's system watches some things and not others, and the line between them is
where crime lives.

- **A blow struck at a person is seen by the system.** It marks the striker at once
  (§5.3), witnesses or none. There is no arguing with a cursor.
- **Everything else is seen only by whoever was there.** A purse lifted, a store
  emptied, a chest forced, a commissioned blade never handed over, a false account
  of a boss told on purpose, a companion led somewhere and left. The system marks
  none of it. Whether anyone ever pays for it depends on who saw, whom they tell,
  and whether they are believed.

So a thief can be known to everyone and unmarked, and a careful one can be known to
nobody. That gap is the game.

### 4.2 Theft

Three acts, each a verb any controller has:

| Act | Is | Decided by |
|---|---|---|
| **lift** | taking from a person without their knowing: a purse in a crowd, a pack beside a sleeper outside a safe room | the thief's hand and stealth against the victim's watch and everyone else's nearby, as noticing is in [TEMPO.md](TEMPO.md) §3.2. A crowd hides a hand and supplies eyes |
| **take** | taking from a place one may enter and may not take from: a household's store, a band's, a hall's, a stall, a chest | whether anyone is there; the store's ledger, which names who took what where a vault keeps one ([GUILDS.md](GUILDS.md) §4.1) |
| **rob** | demanding it, with a threat behind the demand | the victim's own choice from what they believe of the robber: pay, refuse, or fight. A fearsome name robs without drawing. A refusal answered with a blow is an attack (§5.2) |

Keeping what was entrusted (a commission, a loan, a guild's purse) is already a
broken obligation that everyone treats as theft; it joins these as a crime with a
deed.

What is stolen stays what it was. A one-of-a-kind thing remembers its maker and its
owners, so a stolen sword is **recognised** by anyone who knew it, on the thief's
hip or on a stall. Selling it means finding someone who will not ask, at a fraction
of its worth. Col and common stock are nobody's once they are gone.

A theft noticed in the act can be answered at once: the victim may let it go, demand
it back, or strike, and striking a thief caught with the thing in hand does not mark
the striker.

### 4.3 Witnesses

Anyone who saw a crime holds it as a deed seen, at full confidence (§2.1). That is
all a witness is. What follows is what any holder of a damaging fact may do:

- **tell** it, as gossip, and it travels;
- **accuse**, formally, at a Registry (§4.5);
- **keep** it, and be owed something;
- **sell** their silence, or their voice.

### 4.4 Bribery

One act, general on purpose: **pay someone to do, or not do, a named thing they
would otherwise be free about.** It is a proposal with col on one side and an
obligation on the other, accepted or refused like any proposal, kept or broken like
any obligation.

| A bribe for | Buys | And if it goes wrong |
|---|---|---|
| **silence** about a deed | an obligation not to tell or accuse | the taker tells anyway, and has the col. Or keeps quiet and comes back for more: they hold the deed and now a second one, that the briber paid |
| **a word** | an accusation, or a denial, the taker does not believe: false witness | a witness who is caught lying has a deed of their own, and so does whoever paid |
| **a blind eye** | someone with a power not using it: a quartermaster and a ledger, a recruiter and a name | a broken duty to their guild if it comes out |
| **a vote, or backing** | a hand at a guild's meeting ([GUILDS.md](GUILDS.md) §6.3) | the other side finds out who was bought |

Refusing a bribe leaves the refuser **knowing it was offered**, which is itself
worth telling. Offering one lowers karma a little, taking one a little, and paying
for false witness a good deal: the world sees all of it whoever does not.

A witness who cannot be bought can be **frightened** (the same proposal, with a
fearsome name where the col would be) or **removed**, which is how a theft becomes a
killing. That escalation is the main road by which anyone not born to it comes to
kill, and it is a road with several places to stop.

The town's guards and the Registry are the game's and take nothing.

### 4.5 Accusation

A witness may lay a crime before a Registry. The Registry **posts** the accused when
the accusations against them carry enough weight: each accuser counts by their own
name and standing (§2.2), so one respected voice may be enough and three nobodies
may not, and a known liar counts for nothing.

- A posted thief is marked **orange**, as someone who struck a person is, with the
  same costs (§5.3) and the same penance, which here includes giving it back.
- The board says who accused. Accusing is public.
- A posting can be **answered**: the accused brings their own voices, and a
  posting that falls leaves the accusers with a deed (a false accuser).

So a person can be framed, a guilty one can be talked clear, and what decides it is
who is believed. Every step is something a person did for a reason they hold.

## 5. People who harm people

### 5.1 Duels first

Most violence between people should not be murder. A **duel** is proposed and
accepted, anywhere outside a fight. It is a fight in the engine with an `arrayed`
opening, and because both agreed to it the system marks nobody, whatever its terms
and however it ends. It settles quarrels, makes names, decides who leads where a
guild's rule says so ([GUILDS.md](GUILDS.md) §6), and gives rivalry something to do.

The two who fight it choose two things between them.

**The terms.**

| To | Ends when | Risk |
|---|---|---|
| **first blood** | the first blow that draws it | little; a blow can still go wrong |
| **half strength** | one of them is at half | real; a heavy blow near the line can kill |
| **the death** | one of them is dead | all of it. The source has no such duel; this world does ([DECISIONS.md](DECISIONS.md) D73) |

**Public or private.**

- A **public** duel is called: a place and an hour, told to whoever is near and
  posted at the Registry if the two wish. People come. Everyone there is a witness,
  so the outcome is a deed at once and at full confidence for a crowd, which is how
  a single afternoon makes or ends a name. A public challenge **refused** is a deed
  too, and that is the pressure a challenger is using.
- A **private** duel has only the two of them, and whoever they bring. Nothing of
  it is known unless one of them tells it, and a survivor's own account is a brag.
  A private duel to the death, with no witness, is a death that the world can only
  take the winner's word for.

**What it is worth.**

- **Fame.** Winning is a deed, larger by the loser's own name, by the terms and by
  the crowd. Losing a duel one called is a deed the other way. Refusing a public
  challenge is a small one; refusing a challenge from someone far stronger is none,
  and people know the difference from what they hold of both.
- **Karma judges the cause, not the form.** A duel fought for nothing moves karma
  little; to the death, it lowers the winner's, because someone is dead who need
  not be. A duel that is **righteous** raises it: standing up to someone who robs,
  who has been frightening others into silence, who is marked, who killed someone
  the challenger loved. Righteousness is not a tag anyone awards. It is read from
  what the loser had done (their own karma and the wrongs recorded against them)
  and who called it. The one who faces down a bully at noon, having never been
  wronged by them personally, is doing the most admired thing in this plan.
- **Strain.** Killing in a duel is not murder and is still a killing. It strains
  the winner heavily, less than an unprovoked one and far more than any fight with
  a creature, and less again if the cause was righteous.

A duel to first blood or to half can go wrong: a blow that should have ended it
kills. It was agreed to, so nobody is marked, and everything else about it is as a
death in a duel is.

**Who calls one.** The proud, the wronged, the vain, a challenger for a guild that
is ruled by the blade, someone with a grudge and no stomach for murder, and now and
then someone evil who has found a lawful way to do what they like doing. Who
accepts is each person's own sum: what they believe of the other's strength, what
refusing in front of people would cost them, and what they have to lose.

### 5.2 The attack

One verb: attack a person, outside a safe place. It is a fight like any other.
Lying in wait is an opening ([TEMPO.md](TEMPO.md) §3). Dying is dying.

**It is for extreme situations, and the decision is built that way.** For anyone
not born to it (§5.5), attacking a person is not among the things they weigh on an
ordinary day. It enters consideration only when one of a short list of situations
holds, each a recorded reason:

- **defence**: they, or someone close, are being attacked or robbed now;
- **vengeance**: someone close was killed, and they hold who did it;
- **a witness**: someone holds a deed that will ruin them, and would not be bought
  or frightened (§4.4);
- **desperation**: destitute, at level IV or V, with someone weaker carrying what
  would save them;
- **an order**, in a guild sworn to the Blood oath;
- **a break**: struck someone, drawn at level IV ([STRESS.md](STRESS.md) §3.3);
- **a bounty**, on someone already marked.

A duel is not on this list because it is not an attack: it is agreed to. It is the
lawful road for most of these same quarrels, and the plan leans on it to keep the
unlawful one rare.

Even then it is weighed against the mark, the strain and what they believe will
follow, and most people in most of these situations do something else.

### 5.3 What it does to the one who did it

Heavy, on purpose, and all of it at once:

- **The mark.** Orange for a blow, red for a death, put on by the system the moment
  it happens. Town guards turn the marked away: no inn, no bath, no Registry, no
  shop but those who will deal with them, no healer but their own. Orange is worked
  off by a long penance (weeks without harm, and a restitution paid). Red is not
  worked off.
- **Karma**, heavily, and a ceiling it can never again rise above.
- **The darkest deed**, held by every witness, told faster than anything else.
- **Strain.** For nearly everyone it is the heaviest there is and does not fade as
  other strain does ([STRESS.md](STRESS.md) §6.1). Most who kill once break, and
  break again.
- **Everyone they knew.** Ties to the dead person's friends become the strongest
  grudge there is. Their own friends each decide what to do about it.
- **A price.** Anyone may put col on them (§5.4).

Defence is the exception the system itself makes: striking back at someone who
struck first, or at a thief caught in the act, marks nobody.

Killing without being marked is possible, and is the worst thing a person here can
do: leading someone into what will kill them, a draught that is not what it was
sold as, a briefing false on purpose. The system sees none of it (§4.1). Karma sees
all of it. Whether anyone else ever does is a matter of witnesses.

### 5.4 What everyone else does

- **Avoid, refuse, warn.** The deed does this by itself, through §2.2.
- **A bounty.** Anyone may post col against a marked person at the Registry. The
  board lists it. Whoever brings them down outside a town is paid, is not marked for
  it, and has a deed. Bounty hunting is a living for someone.
- **Friends of the dead** hold the grudge that already exists, at its strongest.
- **A guild** shelters its own or casts them out, and is known for which
  ([GUILDS.md](GUILDS.md) §7).

### 5.5 Who they are

Traits a person **arrives with**. They are innate: no life gives or takes one.

- **Evil.** Born so. Takes no strain from harming others, and a killing eases them;
  theft, a lie and a bribe cost them nothing inside. For them, and only for them,
  harming a person is an ordinary option on an ordinary day, weighed like any other
  against what it would gain and what they think they would get away with. Rare:
  one or two in two hundred. It is nobody's bargain: it gives nothing on the sheet,
  karma falls for them as for anyone, the mark is the same, and the world leans
  against them all their life. Most are careful, which is worse.
- **Selfless.** Cannot leave a stranger in trouble: passing one by strains them.
  As rare.
- **Vain.** Wants a name, and weighs every choice by who will hear of it.
- **Light-fingered.** Lifts things when it is safe to, for the having of them. More
  common than evil and nothing like it.

What a life can make is different and has its own name: **callous**, the mark left
by going cold at level V ([STRESS.md](STRESS.md) §3.3). A callous person has stopped
feeling it, and may do what the list of §5.2 offers them with less to hold them
back. They were not born to it and the page says so: evil is who someone is,
callous is what happened to them.

## 6. On the page

- **The Fame board.** The omniscient figure, ranked, with each name's best-known
  deed, how many hold it, and which way their regard runs. Beside it, each town's
  posted board as the Registry showed it week by week, so the reader can see how
  late and how local the world's own view was.
- **A person's renown**, on their sheet: what they are known for, by how many, on
  which floors; how that grew over the run; who first told it; and the gap between
  what they did and what is said of them (deeds nobody knows, deeds wrongly held).
- **A person's karma**, as a bar that runs from black through to gold about a middle
  mark, labelled as something nobody in the world can see. Under it, the judgments
  that moved it most, and their fortunes with the lean stated: "karma leaned this by
  3 in 100."
- **What people think of their luck**, beside what it is.
- **The wanted board**: the marked and the posted, the bounties, who paid and who
  collected.
- **Crimes**: every one, seen or not, as the reader's ledger of the world's secrets.
  For each: who did it, who saw, who told whom, who was paid and by whom, whether it
  was ever laid before a Registry, and how that went. A crime nobody in the world
  knows of is listed too, and marked so.
- **Killings**: each as a page of its own, the fight openable like any kept fight,
  with which situation of §5.2 it came from, everything that led to it and
  everything it cost. A table over the run counts them by situation, and sets beside
  each killer what they have paid since: days marked, karma, breaks, ties lost,
  whether they are alive. This is the measure the owner asked for: that killing is
  rare, comes from extremity, and is ruinous.
- **Duels**: each with its terms, whether it was public, who came to watch, the
  fight itself openable, what it did to both names, and what karma made of it.
- **Tooltips** on every stated chance name karma's lean.

## 7. Contracts this changes

| Where | Change |
|---|---|
| World pack | `deed` kinds; `deed` and `karma` lines on chronicle kinds; the `deed` and `luck` fact kinds with caps; the `chance` rows gain a `lean`; the fortune table; Registries per town; theft verbs and their notice numbers; the bribe and what it may buy; accusation weights; the situations in which an attack may be weighed; duel and attack verbs; marks, guards, penance; bounties; four innate traits. `PACK_FORMAT` bump |
| Per-person state | karma and its ceiling (4 B); mark and penance (4 B); fortunes ring for the page (8 × 6 B); the week's fame rung (1 B). Deeds held are beliefs, inside the belief limit, capped at 24 a head. About 60 B; a row in the memory budget. `SAVE_FORMAT` bump |
| World state | the Fame figure derived on request from living beliefs in id order; each Registry's posted board, accusations and postings; open bounties, whose col is held and counted in the conservation invariant; a crime ledger for the page (who did what to whom, never readable by agents, as propagation records are) |
| RNG | `Fortune`, appended. Karma's lean draws nothing: it moves the odds of draws that exist |
| Chronicle | a deed passing from mouth to mouth is a propagation record, as any belief's is, and not a chronicle kind. New kinds: `fortune`, `stole`, `robbed`, `caught-stealing`, `bribe-offered`, `bribe-taken`, `bribe-refused`, `silence-broken`, `accused`, `posted`, `posting-fell`, `duel`, `attacked-player`, `killed-player`, `marked`, `penance-done`, `bounty-posted`, `bounty-paid`, with schemas, templates and weights |
| Protocol | `SelfStatus` gains fame rung and mark; what is seen of another person gains their mark; the observation gains the local board; proposal kinds `duel` and `bribe`; acts `lift`, `steal`, `rob`, `accuse`, `answer-posting`, `attack-player`, `post-bounty`. `PROTOCOL_VERSION` bump |
| Invariants | no decision reads karma, a Fame figure, the crime ledger or another person's beliefs; a mark is perceived, never inferred; col in a bounty or a bribe is conserved; a stolen thing has exactly one holder and keeps its history; no rule asks whether a thief or a killer is human |
| Docs | knowledge-and-social.md (deeds, luck); agents.md; STORY.md's epithets pointed at the tally; ROADMAP's *Society* (crime moves here) |

## 8. Plan

Gates are those of [CAMPAIGNS.md](CAMPAIGNS.md) §3.

| | Milestone | Builds | Exercised when |
|---|---|---|---|
| **R0** | **Deeds and fame** | the deed fact and its kinds; lines on existing chronicle kinds; name and standing read in proposals, raid calls, trade and joining; what fame costs; the figure; the Registry and its board; the Fame board and a person's renown on the page | deeds reach people who were not there; a stranger's proposal is accepted with a deed among its reasons; the posted board differs from the true figure; a name is known on one floor and not another |
| **R1** | **Karma and luck** | karma and its lines; the lean in the chance gateway with every row's ceiling; fortunes; `luck` beliefs; karma and fortunes on the page; tooltips. Needs the chance gateway ([architecture.md §8](architecture.md#8-randomness)) | fortunes of both kinds occur; the mean lean of the kindest tenth and the cruellest tenth have opposite signs; someone holds a belief about another's luck |
| **R2** | **Crime** | `lift`, `steal`, `rob`; noticing a theft; stolen things recognised; witnesses; the bribe and its four uses; accusation, posting and answering at the Registry; orange for the posted and its penance; *light-fingered*; the crimes ledger on the page | something is stolen unseen and something seen; a witness is paid and keeps quiet; another is paid and tells (*rare*); someone is posted; a stolen thing is recognised on someone |
| **R3** | **Duels, killing, the marks** | duels on three terms, public and private, with their fame, karma by cause and strain; the attack and the situations that admit it; marks by the system, guards, penance; what a killing costs; bounties; *evil*, *selfless*, *vain*; the wanted board, and killings with their table. Wants [TEMPO.md](TEMPO.md) T1 for ambush and [STRESS.md](STRESS.md) N1 for the strain | a public duel is fought before a crowd and a private one without; a duel to the death is fought (*rare*); a challenge is refused; a player is attacked; a killing occurs (*rare*) and its page names its situation; a bounty is posted; someone marked is turned away from a town |
| **R4** | **With guilds** | prestige from deeds done under a guild's name; shelter and casting out; red guilds; bounties posted by a guild; a bought vote. Needs [GUILDS.md](GUILDS.md) G1 | a guild's prestige moves on a member's deed; a guild casts out or shelters a marked member |

**Eased in the exercise profile:** how eagerly deeds are told; how readily the
light-fingered steal and how often they are seen; how near the edge a situation of
§5.2 must be before an attack is weighed; how readily the proud call a duel; the evil dealt at four in two hundred.
Intended numbers stay in the tree, and at them a world of two hundred should see a
handful of killings in 180 days and remember each.

**Seen, not gated:** how many people the most famous person is known to, as a share
of the living; how wrong the average held deed is; the spread of karma; whether the
lean is visible in outcomes at all over 180 days; thefts a week and the share ever
known to anyone but the thief; bribes offered, taken, and broken; postings and how
many fell; duels by terms and by public or private, deaths in them, and how many
were righteous; **killings a world, by situation, and what each killer paid** (§6); how
long a red player lives; how many of the evil are ever marked.

## 9. What can go wrong

- **Fame as a level.** If a good name only ever helps, it is a second experience
  bar. The costs of §2.4 are built in R0 with the benefits, not after.
- **The rich get famous.** The board feeds itself. Decay, locality and the costs are
  the brakes, and the first number on the watch list says whether they hold.
- **Karma nobody can see doing anything.** A lean of a few in a hundred vanishes in
  noise over 180 days. That is why fortunes exist: the same lean, made into events
  a reader can count.
- **Karma as a morality tax.** If the cheapest way to more loot is rote charity, the
  kind are optimisers. Karma is raised by what costs the doer, by share of what they
  have, and no decision can read it, so nobody can farm what they cannot see.
- **A slaughter, or nothing.** Killing either never happens or empties a world. The
  mark's cost and the strain are the brakes, the situations of §5.2 are the gate, the evil are the
  floor, and the table of killings by situation says at a glance which way it has
  gone.
- **The duel as licensed murder.** A duel to the death that the strong can force on
  the weak is killing with paperwork. It must be accepted, refusing someone far
  stronger costs nothing, karma falls for a death without cause, and the watch list
  counts deaths in duels beside killings so that the two are read together.
- **Theft as income.** If lifting purses pays better than hunting, everyone
  light-fingered is a thief by trade and the economy leaks. Stolen col is counted as
  a transfer in the ledger that exists, and its share of all transfers is watched.
- **Bribery as a tax nobody refuses.** If silence is always for sale, witnesses mean
  nothing. A taker's price rises with what they think of the victim and what the
  deed is, the selfless and the proud do not sell, and a bought silence can always
  be broken.
- **The posted innocent.** Framing is meant to be possible and rare. A posting that
  falls costs its accusers, and postings that fell are on the watch list.
- **Beliefs crowded out.** Deeds are one more kind competing for 160 beliefs a
  head. They are capped, and the cap is on the watch list beside what gets evicted.

## 10. Decisions

Taken by the owner, or left to judgment and taken here:

1. **Killing is rare, ruinous and for extremity**, and that is measured: the table
   of killings by situation with what each killer paid (§6).
2. **Evil is innate, explicit and rare.** One or two in two hundred, dealt on
   arrival and never acquired. *Callous* is what a life can make, and is a
   different thing with a different name (§5.5).
3. **Crime is in this campaign**, theft included, with bribery as one general act
   (§4).
4. **The system marks unagreed blood and nothing else.** A blow at a person who did
   not agree to it is marked at once. Theft, fraud and killing at one remove are
   known only through witnesses, which is what gives a witness, a bribe and an
   accusation something to decide. The source marks a thief the moment they steal;
   this departs from it on purpose ([DECISIONS.md](DECISIONS.md) D73).
5. **Karma is never revealed** to a person and always to the reader.
6. **The lean** is at most one in twenty on any draw at the far ends of karma, and
   fortunes lean two to one.
7. **The Registry exists**: the board, the bounties, accusations, and guild
   registration are one office in each town, run by the game and unbribable.
8. **Two numbers**, weight and regard. One number cannot tell a hero from a
   murderer.

9. **Guards turn the marked away and do nothing else.** Hunting is for bounties.
10. **A duel may be to the death**, by agreement, in public or in private as the
    two choose, and marks nobody. It is a departure from the source
    ([DECISIONS.md](DECISIONS.md) D73), taken for what it gives: a lawful, visible
    way for a quarrel to end, fame won or lost in an afternoon, and karma for
    standing up to someone who had it coming.

Nothing in this plan is open.
