# Renown: fame, karma, and the people who kill

Status: **plan, nothing built.** Three things that belong together: how widely a person
is known and for what, whether the world itself leans toward the kind and against the
cruel, and what happens when one player kills another.

## 1. Fame is how many people have heard

The simulation's rule is that nobody sees the world, only what they have seen or been
told. So fame is not a number the world keeps about a person. It is **the people who hold
a deed of theirs**.

- A **deed** is a fact about a person that is worth telling: struck the last blow on a
  floor's boss, was first to stand on a floor, found and named something, made the finest
  piece of a craft yet, landed a named fish, saved a life in a fight, kept a practice that
  mended a hundred wounds, led the raid, and the dark ones below. Each kind has a weight
  and how eagerly it is passed on. Deeds travel by the gossip that exists, and fade as
  everything heard fades unless it is told again.
- **What it does** is decided by each person from what *they* have heard. Someone who has
  heard good of a stranger trusts their proposal sooner, signs their raid call, buys from
  their stall, takes their practice over the town's healer, pays their price. A company
  wants them and a rival resents them.
- **What it costs.** The known are asked for things, and refusing is noticed. They are
  envied. They are worth robbing, and worth killing to be known for it.
- **Fame is local, and late.** The hero of the first floor is nobody on the third until
  the news walks there.
- **A company's prestige** is its members' deeds as others hold them and the deeds done
  under its name. It is what lets a company choose who joins and what it is owed.
- **The Fame figure** on the history page is the omniscient count: for each person, the
  weighted deeds of theirs that other living people hold. A board ranks it; a person's
  sheet shows what they are known for and by how many, and how that grew. Epithets (the
  story plan's "what enough people have come to believe about someone") are fame's words:
  the same tally, named.

## 2. Karma: the world leans

The castle is a game, and something runs it. This plan lets it take notice.

- Each person has a **karma**, kept by the world and never shown to them: raised by what
  costs the doer and helps another (a life saved, a stranger treated, a gift, a promise
  kept at a price, a find shared), lowered by what harms (a promise broken, someone
  abandoned in a fight, a theft, a lie that got someone hurt, a killing). Each deed's size
  is a content number; it drifts slowly back toward the middle.
- **The lean is small and everywhere.** Karma shifts chance by a little wherever chance
  is drawn in a person's favour or against it: what falls, what is found, whether a moment
  comes, whether a wound goes bad, which way a close margin tips. Enough that over a life
  the kind are a little luckier and the cruel a little cursed; never enough to decide a
  fight. Every tooltip that states a chance says karma leans it and by how much at most.
- **Nobody knows their own.** People can only guess, and guess about each other. "She has
  been lucky ever since she gave that medkit away" is a belief, can be wrong, and is told.
  Superstition is a story the simulation gets for nothing.
- **At the extremes it shows.** The source material's cursor: a player who attacks
  another is marked **orange**, one who kills **red**, for everyone to see (a mark is seen,
  not believed). Town guards turn the marked away, so they must live outside: no inn, no
  shops but those who will deal with them, no healer. An orange mark is worked off by a
  long penance; a red one is not.

## 3. Killing another player

- **The act.** One verb: attack a person outside a safe place. It is a fight in the
  engine like any other. Dying is dying.
- **Why anyone would**, from their own view: what the victim carries, a grudge that has
  grown past bearing, an order from a company that lives by it, fear of being known for
  something, or because they are one of the few who feel nothing.
- **What it does to the killer.** To nearly everyone it is the heaviest strain there is,
  and it does not fade as other strain does. The mark. Karma. And the deed is the darkest
  fame: witnesses tell it, and it travels fastest of all.
- **What others do.** Avoid, refuse, warn each other; put up a bounty; hunt. Friends of
  the dead do not forget. A company may shelter its own or cast them out.
- **Being cruel by nature.** A rare trait a person arrives with, one or two in two
  hundred: they take no strain from harming others, and killing eases them. It gives no
  points back on the sheet, so it is nobody's bargain. Its opposite number, as rare, is
  someone who cannot leave a stranger in trouble. Most people are neither.
- **Red companies.** With companies, the marked find each other.

## 4. Order, and where it sits

| | Milestone | Leans on |
|---|---|---|
| **R0** | Deeds as facts, fame as others hold it, what the known gain and are asked, the Fame board and a person's renown on their sheet | the story plan's epithets share the tally; build beside them |
| **R1** | Karma and its lean, stated in every tooltip that draws a chance | whimsy's moments are one of the things it leans |
| **R2** | The attack on a player, the marks, guards, strain, penance, bounties, the cruel and the selfless | companies, for prestige and for shelter; safe-zone rules |
| **R3** | Company prestige, red companies | the frontier's companies and guilds |

R0 can be built as soon as the belief rewrite lands. R2 and R3 follow the frontier's
companies. This replaces "Crime" under *Society* in [ROADMAP.md](ROADMAP.md); theft and
fraud stay there.

## 5. Open questions

1. Is karma ever revealed (a seer, a rare remedy, at death), or never?
2. How large is the lean at its most: one chance in twenty moved, or one in ten?
3. Should the cruel be dealt at arrival only, or can a life make someone cruel?
4. How many killings should a world of two hundred see: a handful that everyone
   remembers, or enough that the roads are dangerous?
