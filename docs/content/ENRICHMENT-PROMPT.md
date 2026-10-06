# Content request: the rest of Aincrad's first ten floors

> This is the full ten-floor request, kept for the later stages. It is not what goes out
> now: what floors 1 to 3 still need is asked for by one shorter request,
> [FLOORS-1-3-PROMPT.md](FLOORS-1-3-PROMPT.md). Leave this note out when sending the rest.

You are writing game content for a fantasy simulation. Read all of this before writing
anything. Your output is data, not prose: JSON "content cards" in the exact shapes given
in §7, which a program will read and check. Anything that does not match a shape is
rejected, so the shapes matter as much as the ideas.

Two packs of cards have been written before this one, and §5 lists everything they
left in the game. The first gave ten floors their **fighting base**: zones, creatures,
bosses, weapons, armor and shops. It was correct and dull. The second gave the game
its **people** (traits, conditions, pastimes, a cast) and the **whole life of the
first floor**: what is caught, cooked, drunk, made, read, found in chests and lived in
there. Floors 2 to 10 never got theirs.

**This request is for what ten floors still lack**:

- the life of floors 2 to 10, as floor 1 has it;
- what every floor needs for a long climb: the levels of its labyrinth, the rooms and
  traps in them, its markets, its manuals;
- an apothecary's shelf, skills, and more fighting techniques, which belong to no floor;
- a **rewrite** of the creatures and bosses of floors 2 to 10, keeping their ids, so
  that no two of them read or fight alike.

It is a large request: about 2,700 cards in 23 parts. Take it one part at a time (§6).

## 1. The game

A few thousand people are trapped in a sword-fighting world: a floating castle of a
hundred floors, each floor a land of its own about ten kilometres across, stacked one
above another. Dying in the game is dying. To go up a floor, players must cross the
floor, climb its labyrinth tower, and kill the boss in the room at the top. They will
be here for years, and they know it.

The simulation follows three hundred of them as individuals, over about two hundred
days and ten floors. Each has beliefs that can be wrong, goals that last weeks,
promises kept and broken, friends, a trade, a body that is fed or hungry, a
temperament, a room somewhere, a craft. A few dozen of them are the **front**, who
clear each floor. More hunt a few floors below it. Most settle: in the first town,
or in whichever town they liked on the way up. **A floor matters most after the front
has left it**, because that is when people live there. Write every floor as a place
someone would choose to stay.

None of what you write is decoration. Every piece is read by rules, and every piece
ends up in someone's biography.

The setting is **plain fantasy in the manner of Sword Art Online**:

- Swords, spears, axes, armor; inns, taverns, farms, mills, markets. **No magic, no
  guns, no machines, no science fiction, no modern objects.** Food and drink are what a
  pre-industrial town with good trade would have, plus what the floor's own creatures
  and waters give. Coffee, tea, sugar, rice and spices exist. A handful of creatures
  may breathe fire or spit venom; people never cast anything.
- Weapon techniques are **sword skills**: named, practised motions that the game
  itself assists once a fighter takes the opening stance ("Slant", "Linear", "Sonic
  Leap").
- The people are players from present-day Japan trapped in a game. They miss home, and
  the food of home. That is allowed to show in what they try to cook.
- Each floor has **one environment** (§5 gives it). Everything on a floor follows from
  it: what swims in its water, what grows, what its houses are built of, what its
  taverns are known for, what its creatures are and how they fight.
- Tone: grounded, a little austere, warm in small things. Names are short and concrete:
  "Rainbow Trout", "Hunter's Stew", "The Dairy Loft", "On the Curing of Hides". No
  jokes, no puns, no pop-culture references, nothing exotic for its own sake.

**Canon.** Where Sword Art Online and Sword Art Online: Progressive establish something
about a floor, use it; §6 gives pointers floor by floor. Where the source is silent,
choose plainly in the same register, and do not claim canon for what you invent. Two
things outrank the source: **the first pack's zones, creatures and bosses are the
fixed base** (if the base calls the seventh floor's hub Rixio, it is Rixio), and
nothing of the source's later story is known to anyone in the game.

## 2. How it works, as far as content needs to know

### Materials: fuel and keys

Creatures leave materials. They are of two kinds, by rarity.

- **Bulk** (poor, common, uncommon) is **fuel**: a number. There are five **stocks**:
  `hide`, `metal`, `wood`, `fibre`, `bone`. A bulk material feeds one stock and has a
  `worth`: a boar hide is hide 1, a kobold's iron is metal 4. A recipe asks for "metal
  18" and any metal pays it.
- **Every floor supplies all five stocks.** Its creatures leave what they are made of:
  a walking tree its wood and its bark fibre, an armored bull-man his iron. If the
  creatures of a floor cannot between them feed a stock, the floor says which stock is
  **scarce** and a shop there sells a plain bulk material of it, dear enough that
  hunting elsewhere is the better source. On the first floor as it first came, nothing
  fed wood or fibre, and no carpenter or tailor could have worked.
- **Keys** (rare, epic) are **things**: named, counted, asked for by name, with no
  substitute. Each has one way into the world: a particular creature, a boss's broken
  part, a named fish, a hidden place, a chest, an errand.
- Most keys from creatures have a **harvest condition**: the drop depends on what the
  fight did to the body. Every creature has a body plan made of parts (§5 lists each
  plan's parts; `*` marks one that can be cut off). A condition names one part and a
  state: `intact` (never damaged enough to stop working), `broken` (crippled) or
  `severed` (cut off; only for `*` parts). "The flowering nepent's ovule, only if its
  bloom is intact." "The burrower's claw, only from a digger that was severed." This
  makes hunting for a key a decision about *how* to fight. A good condition costs the
  hunter something: sparing the easiest target, or going for a hard one.

### Making: recipes, grades, crafts

One mechanism makes everything: a sword, a stew, a cask of ale, a bed, a bandage.

- A **recipe** has a craft, a station, a time, a difficulty, and inputs: **fuel**
  (stock and amount), **keys**, **parts**, and for what is cooked or mixed
  **ingredients**.
- Five **crafts**: `smithing` (metal, bone: blades, heads, metal armor, fittings, hooks),
  `tailoring` (hide, fibre: leather and cloth armor, cloaks, packs, nets, bandages,
  grips, bedding), `carpentry` (wood: hafts, staves, rods, casks, furniture, chests,
  boats), `cooking` (meals), `mixing` (ale, cider, wine, mead, spirits, and everything
  an apothecary compounds).
- Five **parts** exist that one craft makes for another: `haft`, `grip`, `fittings`,
  `cask`, `pot`. A spear is a smith's head on a carpenter's haft. Do not invent more.
- **Stations**: `forge`, `bench` (carpentry), `loom` (tailoring), `curing-rack`,
  `kitchen`, `campfire` (simple dishes only), `still`, `cellar`.
- **Tier rule, checked**: a `common` or `uncommon` thing asks for fuel, parts and
  ingredients only. A `rare` thing asks for **exactly one key of its own floor**. An
  `epic` thing asks for **two keys**, one of them from the floor's boss, field boss or
  named fish.
- **Everything a shop sells can be made.** Every weapon and armor piece a floor's shops
  sell has one plain recipe, in a book a shop of that floor sells. A shop is the price
  ceiling, never the only source.
- **Every kind of weapon exists on every floor.** A person fights with one of fifteen
  weapon types all their life (§5), and each floor's shops sell at most six of them.
  For every type a floor's shops lack, the floor has one **uncommon made weapon**,
  asking fuel and a part and no key. (Not `unarmed`, which needs none; and the
  `katana` exists on floor 10 only.)
- Everything made or caught has a **grade** from 1 to 5 (crude, plain, fine, superior,
  masterwork; for food: poor, plain, good, excellent, superb). You do not write
  grades; you write `difficulty`, and the maker's skill against it decides the grade.
- **Tempering** improves a weapon one attempt at a time, and each attempt is spent on
  one of five things: its edge (`sharpness`), its speed (`quickness`), its aim
  (`accuracy`), its weight (`heaviness`) or how long it lasts (`durability`). The
  first three attempts take metal. Each attempt after takes one key of the weapon's
  own floor: you say which keys.

### Books, manuals and chests

Nobody knows a recipe until they learn it. The main way is a **book**: a handful of
related recipes of **one craft** under one title. Where a book comes from is what
makes it matter.

- **Shop books** hold the plain recipes of a craft for that floor. Any number exist.
  **Every plain recipe of a floor is in a book some shop of that floor sells**, the
  floor's first fishing rod among them. (On the first floor the first rod's recipe was
  once in a chest book, and no world could fish with a made rod until someone found it.)
- **Quest books**: one per person who does the errand.
- **Chest books** exist in **one to three copies in a whole world**. Whoever finds one
  decides whether anyone else ever makes what is in it. These hold the rare recipes.
- **A boss book**: one copy, in the boss's room after it falls. It holds the epic ones.
- A book of a floor teaches recipes that ask for **that floor's keys**.
- Some books hold no recipes, only facts: an almanac of where and when each fish of a
  floor rises; a field guide to its mushrooms.
- A **manual** is a book of fighting: it teaches one to three **rare techniques** of
  one weapon type to someone good enough with that weapon to follow it. Manuals lie in
  chests and at the end of errands, in one to three copies.

**Chests** stand on labyrinth levels, in rooms, in caves and hidden places, are found
by searching, and are opened once in a world. A chest may hold a book or a manual, a
key, a made thing no shop sells, and col.

### Food

- A meal lasts about ten hours and helps in proportion to its grade. Each dish also has
  one **savour**, from its main ingredient: `fish` sharpens the senses, `red-meat`
  gives stamina in a fight, `greens` (and broths) mend wounds faster, `sweet` lifts the
  mood at once, `grain` keeps fatigue off, `dairy` steadies the nerves.
- Eating the same dish twice running gives half its savour, so a floor needs **variety**.
- **Ingredients** come from fishing, from creatures (meat beside their other leavings),
  from foraging in wild zones, and from the grocer (the staples of §5, on every floor).
  You write rarity and price.
- **Cooked is always better than raw.** Some raw things carry a risk.
- Every tavern has a **house dish and a house drink** found nowhere else, taught by no
  book.
- Every person has a **comfort food** from home. Trying to make the food of home out of
  what a floor has is a thing players do, and some recipes should be exactly that.

### Fishing

- A **water** belongs to a zone and has a catch table: which fish, how likely, the
  least proficiency at which it ever bites, and optionally the hours, the weather and
  the bait. A water holds a day's stock; a crowded bank yields less.
- A **hidden water** is found by exploring and has a better table.
- Each large water has **one named fish** at the top of its table: a creature of
  legend among anglers, landed in few worlds. One of a floor's named fish gives a key.
- Rods are carpenter's work and come in tiers; bait is bought or comes from creatures.

### Drink

- **Stimulants** (coffee, strong tea): alert for some hours; a second cup makes the
  hands unsteady.
- **Drink** has a `strength`. A little eases the nerves; too much in an evening is
  *drunk*: secrets told, promises made, a bad morning. Regular drinking builds a
  habit, then tolerance, then dependence.
- People under twenty do not drink alcohol in this world, and many are children: every
  floor has soft drinks worth ordering.

### The apothecary

One healing draught drunk when hurt is not a decision, so there is a shelf of
**remedies that differ in kind, not in size**, each with a cost:

| Kind | What it does | Its cost |
|---|---|---|
| `quick-draught` | health at once, in a fight or out | leaves *draught-sick*: the next one does little for a while |
| `slow-draught` | more health, over the next minutes | nothing at once; wasted if the fight ends first |
| `bandage` | stops bleeding | takes a moment in which nothing else is done |
| `antidote` | ends one kind of poisoning | does nothing for anything else |
| `tonic` | wind back, quicker for a while | a harder fall when it wears off |
| `nerve-draught` | steadies: stress eases, shaken later | heals nothing |
| `salve` | outside a fight: a condition under which wounds mend faster | hours, and it must be kept on |
| `poultice` | outside a fight: does for an unset wound what a healer would | slower than a healer |
| `sleeping-draught` | deepens a night's rest | can become a habit like any other |

**Field tools** are the other half of the shelf, and nobody heals with them: a
`smoke-pot` to get away under, a `net` to hold something, a `fire-flask`, a
`venom-phial` for an edge.

All of it is **made and graded**. Mixing compounds; tailoring makes what is woven (a
bandage, a net); a flask needs a smith's `fittings`. Plain ones ask for herbs and
staples. **The best of each floor asks for one of that floor's keys**, so a wasp
queen's sting has a use beyond a war pick. A floor's apothecary shop sells its plain
quick draught and one or two others, as the price ceiling.

### The pack, the belt, and a home's store

Nobody carries everything they own. A person has a **pack** of a few **places**: it
holds whatever is not worn, bulk included. The **belt** is the few places in it that
can be reached in a fight. A better pack is a tailor's work. What does not fit stays
at home, and a home's **store** holds only so many places too: more for a better
home, and more for every **chest and shelf** put in it, which take a furnishing slot
a bed or a lamp could have had. So people pack for where they are going, and a wrong
belief about a place packs the wrong things.

### A place to live

Lodging is a ladder: a **bunk** in an inn's common room, an **inn room**, then named
places. You write the named places.

- A **let room** is a room in someone's house, paid weekly: a bed, a store, an address.
- A **lease** is a house or shop with several beds, shared. Stations can be fitted.
- A **deed** is a property bought outright. One per floor at most; very dear.
- Named places are **scarce and different**: a town has perhaps five or six let rooms
  and one or two leases, and each has a reason someone would want it and a reason
  someone would not. Features: `bath`, `kitchen`, `larder`, `cellar`, `forge`, `bench`,
  `loom`, `still`, `curing-rack`, `garden`, `shopfront`, `dock`, `view`, `stable`.
- A home has **comfort** (1 to 5) and slots for **furnishings**, which are made things.
- A **company** of up to twelve people, or a **guild** of up to forty-eight, keeps its
  purse, its store and its books at one address. From the third floor up, one lease on
  each floor should be a place a guild would want as its **hall**: six beds, a
  kitchen, room for a forge or a cellar, and a reason it costs what it does.

### People, and what is still missing from them

A person is a **character sheet** bought from points: seven **temperament** axes with
a named end either way (§5 lists them), **gifts** that cost points, **flaws** and
**fears** that give points back, **aptitudes**, **knacks**, and **lifestyle** traits
that are earned by living. A trait changes a person through **modifiers** on a closed
list of **person stats** (§3). The second pack wrote 91 traits. Four things it left
out are asked for here:

- **What people enjoy by temperament.** A **pastime** is a way to spend an hour that
  eases stress (§5 lists fourteen). Today only lifestyle traits and a few gifts make
  anyone like one more than another. The timid should like a bath; the bold, dice.
- **Holding drink.** Nothing makes one person hold drink better than another or take
  to it faster.
- **What happened to someone.** Every lifestyle trait so far is the regular of a
  pastime. None comes from what a person lived through.
- **Fears that the world can find.** A fear now says what sets it off: **creature
  tags** (every creature carries tags; §5) and **kinds of ground** (§3). Someone
  afraid of spiders is a different person on the third floor. Someone afraid of deep
  water has to decide about the fourth. So every zone says what ground it is.

A **knack** is a feel for one kind of technique, and it is a **build node**: a thing
that changes how its holder's techniques of one kind work (the riposte lands truer;
the held guard costs less breath). The eight knacks exist. Skills grant nodes too.

A **condition** is a timed state a person is in (well fed, tipsy, grieving,
draught-sick). It has a slot (a new one in the same slot replaces the old), a
duration, modifiers, and optionally what it turns into when it ends.

### Skills, techniques and builds

- A person has two **skill slots** at level 1, a third at 6, a fourth at 12, a fifth
  at 20 and a sixth at 32. Every skill competes for them: a **weapon skill** for each
  weapon type, the five crafts, `fishing`, `searching`, and **support skills**.
- Every support skill is one of three things, and **names what reads it**: a change to
  person stats (a carrier's `carry`), a build node or two (a shield-bearer's cover of
  the person beside them), or a better hand at a verb (`treat`, `explore`). A support
  skill that would only add a number to every fight is refused.
- **Proficiency** in a skill runs 0 to 1000 and reads as a rank: I Novice from 1, II
  Journeyman from 200, III Adept from 400, IV Expert from 650, V Master from 850. A
  frontliner's own weapon is about Adept on the third floor, Expert on the sixth,
  Master on the ninth.
- Each weapon type has **named techniques** that open as proficiency rises. Every type
  is to have **twelve**: three at each rank from Journeyman to Master. Two of each
  three are **ordinary** and open by themselves. The third is **rare**: it is learned
  from a manual, a teacher or an errand, and a rare technique three people know is
  three people's secret.
- A person carries a **loadout** of three to six of the techniques they know. Two
  swordsmen of one level who chose differently fight differently. So techniques of
  one rank must be **choices**: one reaches, one breaks a guard, one answers a blow.
- Two weapon skills cannot simply be slotted. `unarmed` (Martial Arts) is taught by a
  hermit on the second floor. `katana` opens to whoever has made the curved sword an
  Expert's weapon.

### A fight, as far as a rewrite needs to know

Fights are simulated moment by moment on a clock of **ticks** (about twenty to a
second).

- **Techniques ("moves")** take a number of ticks to land (`startup`), a moment in which
  they land (`active`), and a number of ticks before the user can act again
  (`recovery`). A plain sword cut is 10 / 2 / 18 and costs 6 stamina. A sword skill
  hits harder, costs more and leaves its user open longer: Slant is 14 / 2 / 24, 14
  stamina, 1.5 times the damage. A creature's heavy attack may take 24 ticks to arrive
  and deal three times its ordinary blow.
- **Tells.** Anything heavy can be seen coming. A move lists what an onlooker sees
  while it winds up, each a **cue** with a moment and a `specificity`: 1 means "could be
  several things", 2 narrows it, 3 is unmistakable. Fighters who have seen or been told
  about a move read it earlier and get out of the way; fighters who were told wrongly
  step into it. **Two different moves that share their early cues and differ only late
  are the most interesting thing you can write**: mark the pair with `lookalike_of`.
- **Bodies.** A creature has a body plan: parts, each able to be wounded, crippled or
  (if severable) cut off. Breaking a part can take moves away from a creature (no
  tail, no tail sweep).
- **Damage kinds ("channels")**: `slash`, `pierce`, `blunt`, `fire`. Hides and armor
  stop each differently.
- **Gauges**: `vitality` (life), `blood`, `stamina`, `poise` (how hard to stagger),
  `shock` (pain), `morale`. **Statuses**: things a fighter is for a while (§5).
- **Behavior.** A creature fights by a **doctrine**, a ready-made way of fighting (§5),
  and you say in words what else is particular about it.

### The climb: labyrinth, field boss, boss

Every floor is cleared the same way, and it should take weeks, not an afternoon.

- **A labyrinth is a chain of levels**, each a place of its own with its own creatures
  and a stair to the next that has to be found (a `stair_difficulty`, against the
  finder's Searching). Eight levels on the first floor, six on each floor above. The
  boss room is known only from the last. **Each level holds something no other does**:
  a kind of room, a hazard, a chest worth the trip, a creature met nowhere else.
- **A field boss bars the door.** One per floor, on the approach. Until it has fallen
  once, nobody enters the labyrinth. A party or two can kill it; it does not take a
  raid.
- **Rooms.** A level may hold **rooms**: authored encounters that bar the stair until
  cleared and return after some days. A room has ground (a narrow hall, a balcony
  that overlooks it), ordinary creatures, **elites** with a **kit** (a doctrine and a
  short list of techniques of their own, so that an elite is a person-sized problem
  and not a bigger number), sometimes reinforcements, sometimes a **trap**, sometimes
  a chest.
- **Traps** are found by Searching against a difficulty. Unfound, a trap springs: the
  party starts the next fight in a status (winded from the deadfall, poisoned by the
  needle), or the room's reinforcements arrive at once.
- **A chart** of a level is something people draw, copy, sell and get wrong. You do
  not write charts. You write levels that are worth charting.
- **The boss** fights in **phases** that begin as its life falls. Each phase has a
  name people use for it ("Axe and Buckler") and its own moves, and may bring
  reinforcements or an enrage. Every boss has **a part worth breaking**, which takes a
  move away from it and yields a key. And every boss has **a false story**: one phase
  that earlier visitors describe wrongly, naming a pattern the boss never uses, with
  moves of its own that *begin* like the true ones. People scout a boss by going in to
  look and leaving, and bring out what they saw. A scout who watched one wind-up and
  ran can honestly bring back the false story, a raid can be briefed on it, and people
  die of it. Write a false story someone could honestly come to believe.

### Towns and their markets

Every town and village has a **market**: for each of the five stocks and a short list
of goods, so much on hand, a level it rests at, a price that rises as the shelf
empties and falls as it fills, and how fast it recovers. What a market starts with is
what makes a town a place to sell or a place to buy. A quarry town rests full of
metal and is always short of fibre. A market town at the foot of a labyrinth is
always short of draughts. Prices in two towns on one floor should differ enough that
carrying between them is worth a day.

### Two long quests

Ordinary errands are: bring this, receive that. Two quests are chains.

- **The founders' commission**, on the third floor: three steps, whose reward is the
  charter that lets a company become a guild.
- **The war in the mist**: the forest elves and the dark elves are at war. Whoever
  finds them fighting on the third floor takes one side's first step, which shuts the
  other side to that person for good. The chain has a chapter on the third floor, one
  on the sixth, and its end on the ninth, at the dark elves' castle. A side decides
  which hidden **camp** admits a person: a safe place with a shop, a book and a key no
  town has. Friends who chose differently cannot rest under one roof there.

## 3. The closed lists

Use exactly these ids where a shape asks for one.

| List | Values |
|---|---|
| stock | `hide` `metal` `wood` `fibre` `bone` |
| craft | `smithing` `tailoring` `carpentry` `cooking` `mixing` |
| part | `haft` `grip` `fittings` `cask` `pot` |
| station | `forge` `bench` `loom` `curing-rack` `kitchen` `campfire` `still` `cellar` |
| rarity | `poor` `common` `uncommon` `rare` `epic` |
| food group | `fish` `red-meat` `fowl` `greens` `mushroom` `grain` `dairy` `sweet` `fruit` `spice` `bait` |
| savour | `fish` `red-meat` `greens` `sweet` `grain` `dairy` |
| drink kind | `soft` `stimulant` `ale` `cider` `wine` `mead` `spirit` |
| remedy kind | `quick-draught` `slow-draught` `bandage` `antidote` `tonic` `nerve-draught` `salve` `poultice` `sleeping-draught` |
| field tool kind | `smoke-pot` `net` `fire-flask` `venom-phial` |
| tool kind | `rod`; on floor 4 also `boat`; on floor 5 also `standard` |
| condition slot | `meal` `drink` `stimulant` `mood` `sleep` or none |
| dwelling feature | `bath` `kitchen` `larder` `cellar` `forge` `bench` `loom` `still` `curing-rack` `garden` `shopfront` `dock` `view` `stable` |
| furnishing kind | `bed` `bedding` `table` `chairs` `lamp` `rug` `shelf` `stove` `tub` `curtains` `chest` `mantel-piece` |
| weather | `clear` `overcast` `rain` `fog` `snow` `wind` `heat` |
| harvest state | `intact` `broken` `severed` |
| source `how` | `drop` `forage` `shop` `fish` `find` `boss-part` `quest` `chest` |
| ground | `open` `wooded` `narrow` `overlooked` `loose-footing` `dark` `deep-water` `heights` |
| technique tag (what a node tunes) | `basic` `aimed` `skill` `counter` `riposte` `parry` `feint` `charge` `guard` `dodge` `area` `heavy` |
| reinforcements come `when` | `first-elite-down` `half-down` `alarm-raised` `trap-sprung` |
| side | `forest-elves` `dark-elves` |
| temper kind | `sharpness` `quickness` `accuracy` `heaviness` `durability` |
| stress cause | `friend-died` `saw-death` `near-death` `betrayed` `debt` `slept-rough` `unfed` `craving` `homesick` `fear` |
| verb a skill can better | `treat` `explore` `fish` `make` `travel` `trade` |
| **person stat** | `fatigue-rate` `rest-rate` `mending-rate` `hp-recovery` `alcohol-tolerance` `carry` `notice` `stress-gain` `stress-fade` `shaken-at` `leisure-need` `xp-gain` `belief-capacity` `haggle` `warmth-gain` `persuasion` `comfort-need`; with an argument: `stress-gain:<cause>` `proficiency-gain:<skill>` `family-gain:<weapon type>` `reach:<skill>` `yield:<skill>` `speed:<skill>` `enjoys:<pastime id>` `enjoys:<food group>` `habit-gain:<habit id>`; and in a fight: `might` `agility` `endurance` `perception` `will` |
| *for the rewrites:* channel | `slash` `pierce` `blunt` `fire` |
| role | `fodder` `skirmisher` `bruiser` `pack-hunter` `ambusher` `guardian` `caster` `swarm` `elite` `field-boss` |
| move kind | `basic` `skill` `heavy` `area` `defensive` `mobility` `utility` |
| focus | `nearest` `weakest` `threat` |
| gauge a move can drain | `stamina` `poise` `shock` `focus` `morale` |
| fight stat a status can move | `rate` `accuracy` `evasion` `guard` `power` `perception` `resolve` `fleet` `toughness` `footing` |
| body part tag | `vital` `torso` `head` `sense` `limb` `arm` `hand` `leg` `wing` `tail` `horn` `shell` |

Weapon types, body plans and their parts, creature tags, battle statuses, doctrines,
skills, traits, conditions, habits and pastimes are closed lists too: they are in §5.

## 4. Scales

Stay on these. They are checked. "By floor" means floor 1's figure and how it grows;
floors run to 10.

| Thing | Scale | Reference points |
|---|---|---|
| **Level** of creatures and players, by floor | | F1 1–10, F2 9–15, F3 13–19, F4 17–23, F5 21–27, F6 25–31, F7 29–35, F8 33–39, F9 37–43, F10 41–48. A field boss is at its floor's top; a boss 1–2 above it |
| **Worth** of one bulk material, by floor | common / uncommon | F1 1–2 / 3–4; F2 2–3 / 5–6; F3 3–4 / 7–9; F4 4–6 / 10–13; F5 6–9 / 15–20; F6 9–13 / 22–30; F7 13–20 / 33–45; F8 20–30 / 50–68; F9 30–45 / 75–100; F10 45–68 / 110–150 |
| Bulk **chance** from a creature | permille | common 400–700; uncommon 150–400. A creature leaves one to three things |
| **Fuel a recipe asks**, in units of its floor's common worth | times | part 3–6; plain weapon 10–16; plain armor piece 14–26; furniture 8–20; a pack 8–14; a boat 40–60; a rare thing half again; an epic thing double |
| Recipe **difficulty** (proficiency, 0–1000) | by floor and tier | F1: common 0–150, uncommon 200–350, rare 400–550, epic 600–650. Add 40 per floor. Never above 950 |
| Recipe **minutes** | | part 30–60; plain 60–180; rare 180–360; epic 360–600; a dish 20–90; a remedy or field tool 20–120 |
| **Batch days** (drink, cured goods) | 2–14 | small beer 2; ale 4; cider 6; wine 10; spirits 14 |
| Dish **servings** | 1–12 | most 2–4; a pot for a party 6–8; a feast dish 12 |
| **Prices** in col | by floor | F1: plain fare 3–8, tavern meal 25–40, a fine dish 80–200, coffee 15, ale 12, wine 40–150, a plain quick draught 50. Multiply by about 1.6 per floor. (§5 gives each floor's shop prices: stay near them) |
| Fish **min_proficiency** | by rarity | poor 0; common 0–100; uncommon 150–350; rare 400–650; epic (named) 750–900. Add 30 per floor, cap 950 |
| Catch **weight** | permille of a water's table | a table's weights add to 1000 |
| Named fish **strength** | 0–1000 | 600 on F1 rising to 950 on F10 |
| Drink **strength** | 0–1000 | soft 0; small beer 100; ale 250; cider 300; wine 400; mead 450; spirit 800 |
| Quick draught **heals** | hit points | the plain one of each floor exists (§5): 150 on F1, 160 on F2, then 35 more a floor to 440 on F10. A better one half again; the best of a floor double |
| Slow draught **heals** / **over_ticks** | | twice its floor's plain quick draught, over 1200–3600 ticks |
| A remedy's or field tool's status **ticks** | 100–1200 | a net 150–300; smoke 300–600; a tonic's quickness 400–900 |
| Key **chance** | permille, once its condition is met | from a creature 40–200; from a boss's or field boss's part, a named fish, an errand or a chest 1000; a find 40–80 |
| **Rent** per week, col | by floor | F1: let room 150–450, lease 900–2400 (shared among its beds). Multiply by about 1.6 per floor. One place per floor is nearly free |
| **Deed** price | col | F1 40,000–120,000; multiply by about 1.6 per floor |
| Dwelling **beds** / **comfort** / **furnish_slots** | 1–6 / 1–5 / 2–8 | a garret 1/1/2; a good let room 2/3/4; a lease 3–5/3/6; a hall or a deed 4–6/4/8 |
| Furnishing **comfort** / **holds** | 0–3 / 0–24 places | most comfort 1, a fine bed or a tub 2. A shelf holds 4–8, a chest 8–16, the best strongbox on a floor 24. What holds gives comfort 0 or 1 |
| Pack **places** / **belt** | 6–24 / 2–5 | a satchel 6/2; a field pack 10/3; a frame pack 16/3; the best 24/5 |
| Condition **lasts_minutes** | 30–1440 | a meal 600; a cup of coffee 240; tipsy 180; a hangover 480; draught-sick 30–60; a salve 360 |
| **Modifier** amount | permille for `scale`, small integers for `flat` | per grade, level or rank: scale 10–80, flat 1–3. Fight stats (`might`…): flat 1–2 only |
| Trait **weight** | 1–3; flaws and fears −1 to −3 | a gift that wins fights or keeps someone alive is 3 |
| Liking **amount** | 10–60 | permille more enjoyed per level of the temperament |
| Chest **searching_min** | 0–800 | in plain sight 0; behind a false wall 400; the best on a floor 650–800. Add 30 per floor, cap 950 |
| **stair_difficulty** | 200–900 | 200–350 for the first stair of F1, rising about 40 a level and 30 a floor |
| Trap **difficulty** | 250–900 | a tripwire 250–400; a pressure plate 450–600; the worst on a floor 700. Add 30 per floor |
| Level **band** | two or three levels wide | a labyrinth's levels climb from two below the floor's top to one above it |
| Room: creatures / elites / **returns_after_days** | 2–8 / 0–3 / 2–7 | most rooms 3–5 creatures and 1–2 elites, back in 3–4 days |
| Market **holds** / **rests_at** / **restock** | units | a stock: holds 200–600, rests at a fifth to four fifths of that, restocks a twentieth to a tenth of `holds` a day. A good: holds 40–150 |
| Market **base** price of a stock unit | col | F1 3–12 a unit (hide 4, metal 9). Multiply by about 1.6 per floor |
| Book and manual **copies** | 1–3 for chest and errand ones | shop books: `null` (any number); boss books: 1 |
| Manual **needs_rank** | 2–5 | the rank at which its techniques open |
| Technique **min_proficiency** by rank | | Journeyman 200–390; Adept 400–640; Expert 650–840; Master 850–950 |
| Node **tunes** | per level | `power` ±20–150 (permille), `accuracy` ±1–5, `startup` −20 to −80 (permille quicker), `guard` 1–20, `evasion` 1–3, `toll` −10 to −100 (permille cheaper). A node has one or two tunes and three to five levels |
| Weather weights | add to 1000 | by the floor's climate in §5 |
| *For the rewrites.* **Attributes** | 1–20 | new adventurer 6–7 each; Dire Wolf 7/11/3/9/6; a level-10 armored sentinel 12/10/8/10/12; a floor boss 16–18 in what it is best at. `experience` is about the level, capped at 20 |
| **Bulk** | permille of a grown person | boar 900, wolf 750, ogre 4000, floor boss 9000–14000 |
| **Natural weapon `power`** | 1–10, relative to the creature's level | 5 ordinary, 8 a brute's main weapon, 2 a nuisance |
| Hide **protection**, per channel | 0–12 | soft hide 1–3; scale or shell 5–8; stone or plate 8–11 |
| Move **`damage`** | permille of an ordinary blow | basic 1000; skill 1300–1800; heavy 2400–3600; area 900–1500 |
| Move **timing** in ticks | `startup` 6–36, `active` 1–3, `recovery` 12–44 | quick thrust 7/1/12; plain cut 10/2/18; skill 12–18 to land, 22–30 to recover; heavy 20–36 to land |
| Move **`stamina`** / **`cooldown`** | 0–30 / 0–600 | basic 5–8; skill 12–20; heavy 12–18 for creatures. Every heavy or area move of a creature has a cooldown of 200–400 |
| **World `hp`** | by level | about 48 a level; elites half again; a field boss three to four times a creature of its level; a floor boss eight to ten times |
| **Col** per kill | by floor | F2 80–160; multiply by about 1.6 per floor |
| `boldness`, `retreat_below`, `coverage`, `penetration`, resist/weak `share` | permille, 0–1000 | |

## 5. What already exists

Everything below is in the game. **Do not define any of it again**, except where §6
says a card *takes an existing id* (a material, a boss's part written as a key, a
remedy that is sold and does nothing yet, a labyrinth's first level, every rewritten
creature and boss). Refer to everything else by id.

How to read it:

- An **id** is the thing's name in lower case with every run of other characters one
  hyphen: `Illfang's Chamber` is `illfang-s-chamber`. A `name` is given only where it
  is not simply the id with spaces and capitals.
- `weapon_types`: each with its `techniques` as `[id, kind, min_proficiency]`. Kind
  `skill` and `feint` are the named techniques that count toward a type's twelve.
- `body_plans`: each plan's parts; `*` marks one that can be severed (leave the
  asterisk out of what you write).
- `fight_consumables`: the eight carried things the fight rules already know. Only the
  two draughts exist in the world.
- `fears`: each fear and what sets it off. Three of five are set off by nothing yet.
- Per floor: `zones` (`kind` is what the world has: `town`, `village`, `field`,
  `labyrinth`, `boss`; `terrain` is what the first pack called the place; `about` is
  its one line); `creatures` (their `tags`, the zones whose wandering groups include
  them, and what they leave with its chance: on floors 2 to 10 **these drops are the
  template's and often wrong**, and you re-say them); `field_boss`; `boss` (its
  phases' names, the false story's name, the part that breaks and what it yields);
  `materials`; `weapons`, `armor`, `consumables` (with `source`: `shop`, `quest`,
  `boss-reward` or `made`); `other_items`; `vendors` and what each sells; `quests`.
  Every town also has `<zone>-tavern` and `<zone>-grocer` once it has a `town` card.
- Floor 1 also lists everything the second pack gave it. It is the worked example of
  what each of floors 2 to 10 needs: read it as one.

```json
{
  "weapon_types": {
    "curved-sword": {
      "title": "Curved sword",
      "techniques": [
        ["curved-sword-cut", "basic", 0], ["curved-sword-placed-cut", "aimed", 0], ["curved-sword-parting-arc", "counter", 0], ["crescent-draw", "skill", 240], ["wheel-cut", "skill", 420], ["hooking-moon", "skill", 640],
        ["falling-reed", "skill", 830], ["curved-sword-back-edge", "riposte", 0], ["curved-sword-slide", "parry", 0], ["curved-sword-draw-answer", "counter", 0], ["curved-sword-false-arc", "feint", 450]
      ]
    },
    "greataxe": {
      "title": "Two-handed axe",
      "techniques": [
        ["greataxe-hew", "basic", 0], ["greataxe-placed-hew", "aimed", 0], ["greataxe-parting-butt", "counter", 0], ["timber-fall", "skill", 280], ["broad-reap", "skill", 460], ["grave-arc", "skill", 680], ["red-wedge", "skill", 880],
        ["greataxe-back-swing", "riposte", 0], ["greataxe-haft-catch", "parry", 0], ["greataxe-haft-shove", "counter", 0], ["greataxe-false-hew", "feint", 500]
      ]
    },
    "greatsword": {
      "title": "Two-handed sword",
      "techniques": [
        ["greatsword-hewing-cut", "basic", 0], ["greatsword-placed-hew", "aimed", 0], ["greatsword-receding-cut", "counter", 0], ["iron-gate", "skill", 260], ["cleaving-step", "skill", 430], ["half-sword", "skill", 650],
        ["kings-fall", "skill", 860], ["greatsword-pommel-strike", "riposte", 0], ["greatsword-ward", "parry", 0], ["greatsword-ward-cut", "counter", 0], ["greatsword-false-wind", "feint", 500]
      ]
    },
    "halberd": {
      "title": "Halberd",
      "techniques": [
        ["halberd-cut", "basic", 0], ["halberd-placed-thrust", "aimed", 0], ["halberd-parting-hook", "counter", 0], ["long-reap", "skill", 280], ["crows-beak", "skill", 450], ["gate-break", "skill", 660], ["banner-fall", "skill", 870],
        ["halberd-butt-jab", "riposte", 0], ["halberd-haft-set", "parry", 0], ["halberd-hook-pull", "counter", 0], ["halberd-false-chop", "feint", 500]
      ]
    },
    "hammer": {
      "title": "Hammer",
      "techniques": [
        ["smash", "basic", 0], ["aimed-smash", "aimed", 0], ["parting-blow", "counter", 0], ["concussive-blow", "skill", 350], ["hammer-butt-jab", "riposte", 0], ["hammer-haft-beat", "parry", 0], ["hammer-return-smash", "counter", 0],
        ["hammer-false-heft", "feint", 500]
      ]
    },
    "hand-axe": {
      "title": "Hand axe",
      "techniques": [
        ["hand-axe-chop", "basic", 0], ["hand-axe-placed-chop", "aimed", 0], ["hand-axe-check", "counter", 0], ["bearded-hook", "skill", 260], ["splitter-step", "skill", 430], ["close-hew", "skill", 650], ["returning-bite", "skill", 840],
        ["hand-axe-short-chop", "riposte", 0], ["hand-axe-hook", "parry", 0], ["hand-axe-hook-chop", "counter", 0], ["hand-axe-half-swing", "feint", 450]
      ]
    },
    "katana": {
      "title": "Katana",
      "techniques": [
        ["katana-cut", "basic", 0], ["katana-placed-cut", "aimed", 0], ["katana-passing-cut", "counter", 0], ["draw-cut", "skill", 260], ["rising-cut", "skill", 430], ["crossing-cut", "skill", 650], ["falling-reed-katana", "skill", 850],
        ["katana-draw-return", "riposte", 0], ["katana-deflection", "parry", 0], ["katana-returning-cut", "counter", 0], ["katana-false-draw", "feint", 500]
      ]
    },
    "knife": {
      "title": "Knife",
      "techniques": [
        ["stab", "basic", 0], ["knife-placed-stab", "aimed", 0], ["knife-parting-cut", "counter", 0], ["knife-under-the-ribs", "skill", 300], ["hamstring", "skill", 0], ["knife-quick-stab", "riposte", 0], ["knife-slip", "parry", 0],
        ["knife-slip-stab", "counter", 0], ["knife-flick", "feint", 400]
      ]
    },
    "mace": {
      "title": "Mace",
      "techniques": [
        ["mace-swing", "basic", 0], ["mace-placed-blow", "aimed", 0], ["mace-checking-blow", "counter", 0], ["bell-ringer", "skill", 240], ["iron-knell", "skill", 420], ["shield-breaker", "skill", 640], ["pilgrims-fall", "skill", 840],
        ["mace-short-return", "riposte", 0], ["mace-beat", "parry", 0], ["mace-return-blow", "counter", 0], ["mace-false-heft", "feint", 450]
      ]
    },
    "rapier": {
      "title": "Rapier",
      "techniques": [
        ["rapier-thrust", "basic", 0], ["rapier-placed-thrust", "aimed", 0], ["rapier-slip", "counter", 0], ["needle-line", "skill", 220], ["glass-step", "skill", 400], ["piercing-rain", "skill", 620], ["last-measure", "skill", 820],
        ["rapier-stop-thrust", "riposte", 0], ["rapier-parade", "parry", 0], ["rapier-riposte", "counter", 0], ["rapier-disengage", "feint", 400]
      ]
    },
    "spear": {
      "title": "Spear",
      "techniques": [
        ["thrust", "basic", 0], ["aimed-thrust", "aimed", 0], ["parting-thrust", "counter", 0], ["linear", "skill", 300], ["spear-quick-thrust", "riposte", 0], ["spear-set", "parry", 0], ["spear-counter-thrust", "counter", 0],
        ["spear-false-thrust", "feint", 450]
      ]
    },
    "staff": {
      "title": "Staff",
      "techniques": [
        ["staff-strike", "basic", 0], ["staff-placed-strike", "aimed", 0], ["staff-retreating-jab", "counter", 0], ["long-guard", "skill", 220], ["ash-sweep", "skill", 400], ["vaulting-blow", "skill", 620], ["rooted-thrust", "skill", 820],
        ["staff-butt-strike", "riposte", 0], ["staff-bind", "parry", 0], ["staff-bind-strike", "counter", 0], ["staff-end-switch", "feint", 400]
      ]
    },
    "sword": {
      "title": "One-handed sword",
      "techniques": [
        ["slash", "basic", 0], ["aimed-cut", "aimed", 0], ["riposte", "riposte", 0], ["slant", "skill", 300], ["parry", "parry", 0], ["counter-cut", "counter", 0], ["parting-cut", "counter", 0], ["vertical", "skill", 450],
        ["horizontal", "skill", 400], ["sonic-leap", "skill", 350], ["feint", "feint", 500]
      ]
    },
    "unarmed": {"title": "Bare hands", "techniques": [["punch", "basic", 0]]},
    "war-pick": {
      "title": "War pick",
      "techniques": [
        ["war-pick-strike", "basic", 0], ["war-pick-placed-strike", "aimed", 0], ["war-pick-backstep-blow", "counter", 0], ["nail-driver", "skill", 260], ["raven-pick", "skill", 440], ["plate-cracker", "skill", 650],
        ["quarry-stroke", "skill", 860], ["war-pick-back-spike", "riposte", 0], ["war-pick-beak-catch", "parry", 0], ["war-pick-beak-rip", "counter", 0], ["war-pick-false-cock", "feint", 450]
      ]
    }
  },
  "creature_weapon_types": ["beak", "bite", "breath", "claw", "cleaver", "horn", "kobold-blade", "kobold-maul", "kobold-spear", "lash", "lord-axe", "lord-tail", "mandible", "nodachi", "slam", "sting", "tail", "talwar", "tusk", "wolf-jaws"],
  "body_plans": {
    "kobold-lord": ["torso", "head", "left-arm*", "left-hand*", "right-arm*", "right-hand*", "left-leg*", "right-leg*", "tail*"],
    "humanoid": ["torso", "head", "left-arm*", "left-hand*", "right-arm*", "right-hand*", "left-leg*", "right-leg*"], "quadruped": ["body", "head", "left-foreleg*", "right-foreleg*", "left-hindleg*", "right-hindleg*"],
    "plant": ["stalk", "bulb", "left-vine*", "right-vine*", "roots"], "flowering-plant": ["stalk", "bulb", "bloom*", "left-vine*", "right-vine*", "roots"], "insect": ["thorax", "head", "abdomen", "left-wing*", "right-wing*"],
    "tusker": ["body", "head", "left-foreleg*", "right-foreleg*", "left-hindleg*", "right-hindleg*"], "burrower": ["back", "snout", "left-digger*", "right-digger*", "left-hindleg*", "right-hindleg*"],
    "serpent": ["body", "head", "neck", "tail*"], "bird": ["body", "head", "left-wing*", "right-wing*", "legs"], "giant": ["torso", "head", "left-arm*", "right-arm*", "left-leg", "right-leg"],
    "ox": ["body", "head", "horns*", "forelegs", "hindlegs", "tail*"], "spider": ["abdomen", "thorax", "head", "left-legs", "right-legs", "spinnerets*"], "fish": ["body", "head", "fins*", "tail*"],
    "bat": ["body", "head", "left-wing*", "right-wing*", "legs"], "turtle": ["body", "shell", "head", "forelegs", "hindlegs"], "lizard": ["body", "head", "forelegs", "hindlegs", "tail*"], "ooze": ["body", "core", "pseudopods"]
  },
  "creature_tags": [
    "ambusher", "bat", "beast", "bird", "boss", "bruiser", "elite", "fieldboss", "fodder", "giant", "guardian", "humanoid", "insect", "kobold", "lizard", "ox", "packhunter", "person", "plant", "quadruped", "serpent", "skirmisher",
    "spider", "swarm", "turtle", "tusker"
  ],
  "statuses": [
    "afraid", "armor-cracked", "beating", "berserk", "binding", "bleeding", "blinded", "braced", "broken", "burning", "coated-venom", "collapsed", "constricted", "dazed", "disarmed", "dodging", "downed", "faint", "flowing", "grieving",
    "guarding", "hamstrung", "hasted", "hungry", "lord-enraged", "lord-wary", "netted", "off-balance", "parrying", "pinned", "poisoned", "protecting", "rattled", "reeling", "shaken", "slept-rough", "slipping", "slowed", "smoke-blind",
    "stabilized", "staggered", "stunned", "taunted", "wasp-venom", "winded"
  ],
  "doctrines": ["swing", "idle", "guard-when-low", "bold", "cautious", "opportunist", "skilled", "honorable", "wolf-pack", "kobold-guard", "vanguard", "captain", "support", "duelist", "mob", "adventurer"],
  "fighting_styles": [
    {"id": "careful", "fights_as": "cautious"}, {"id": "fencer", "fights_as": "duelist"}, {"id": "evader", "fights_as": "opportunist"}, {"id": "upright", "fights_as": "honorable"}, {"id": "trained", "fights_as": "skilled"},
    {"id": "reckless", "fights_as": "bold"}
  ],
  "knack_nodes": ["knack-riposte", "knack-parry", "knack-feint", "knack-charge", "knack-aimed-blow", "knack-guard", "knack-dodge", "knack-first-strike"],
  "fight_consumables": [
    {"id": "strong-draught", "does": "drink-draught"}, {"id": "herbal-draught", "does": "drink-draught"}, {"id": "bandage", "does": "bind-wound"}, {"id": "fire-flask", "does": "throw-flask"}, {"id": "smoke-pot", "does": "throw-smoke"},
    {"id": "weighted-net", "does": "throw-net"}, {"id": "venom-phial", "does": "coat-blade"}, {"id": "quickening-tonic", "does": "drink-tonic"}
  ],
  "skills": ["combat", "smithing", "searching", "tailoring", "carpentry", "cooking", "mixing", "fishing"],
  "traits": {
    "temperament": ["boldness", "ambition", "curiosity", "sociability", "loyalty", "greed", "longing"],
    "gift": [
      "keen-eyed", "quick-study", "steady-hands", "strong-backed", "hardy", "cool-under-pressure", "persuasive", "sharp-dealer", "fast-healer", "capacious-memory", "warm-hearted", "restful-sleeper", "light-footed", "iron-will",
      "deft-fingers", "field-sense"
    ],
    "flaw": ["slow-learner", "clumsy", "slight-build", "tires-easily", "rattled-easily", "tongue-tied", "easy-mark", "slow-healer", "forgetful", "cold-natured", "restless-sleeper", "heavy-footed", "weak-nerve", "fumble-fingered"],
    "fear": ["afraid-of-deep-water", "afraid-of-dark-places", "afraid-of-heights", "afraid-of-insects", "afraid-of-blood"],
    "aptitude": [
      "aptitude-curved-sword", "aptitude-greataxe", "aptitude-greatsword", "aptitude-halberd", "aptitude-hammer", "aptitude-hand-axe", "aptitude-katana", "aptitude-knife", "aptitude-mace", "aptitude-rapier", "aptitude-spear",
      "aptitude-staff", "aptitude-sword", "aptitude-unarmed", "aptitude-war-pick", "aptitude-smithing", "aptitude-tailoring", "aptitude-carpentry", "aptitude-cooking", "aptitude-mixing", "aptitude-fishing", "aptitude-searching",
      "aptitude-combat"
    ],
    "knack": ["knack-riposte", "knack-parry", "knack-feint", "knack-charge", "knack-aimed-blow", "knack-guard", "knack-dodge", "knack-first-strike"],
    "appetite": ["small-appetite", "hearty-appetite"],
    "keeping": ["travels-light", "keeps-everything"],
    "lifestyle": ["angler", "tavern-regular", "bath-regular", "field-napper", "sparring-hand", "dice-regular", "walker", "reader", "table-companion", "homebody", "gardener", "home-cook", "market-regular", "restaurant-regular"]
  },
  "fears": [
    {"id": "afraid-of-deep-water", "creature_tags": [], "places": []}, {"id": "afraid-of-dark-places", "creature_tags": [], "places": ["labyrinth", "boss"]}, {"id": "afraid-of-heights", "creature_tags": [], "places": []},
    {"id": "afraid-of-insects", "creature_tags": ["insect"], "places": []}, {"id": "afraid-of-blood", "creature_tags": [], "places": []}
  ],
  "conditions": {
    "meal": ["well-fed", "peckish", "hungry", "food-poisoned"], "none": ["fish-savour", "red-meat-savour", "greens-savour", "sweet-savour", "grain-savour", "dairy-savour", "afraid"],
    "stimulant": ["alert", "jittery", "caffeine-withdrawal"], "drink": ["tipsy", "drunk", "hungover"],
    "mood": ["craving", "dice-craving", "grieving", "homesick", "in-good-spirits", "worn-down", "broken-nerve", "clean-and-rested", "warmed-through"], "sleep": ["slept-well", "slept-badly", "slept-rough", "refreshed"]
  },
  "habits": ["alcohol", "caffeine", "dice"],
  "pastimes": ["fishing", "meal-out", "evening-drinking", "bath", "nap-in-grass", "sparring", "dice", "walk-to-view", "reading", "eating-together", "evening-in", "tending-plot", "cooking-at-home", "market-browsing"],
  "scales": ["temperament-level", "skill-proficiency", "belief-confidence", "belief-age", "warmth", "trust", "respect", "stress", "health-between-fights", "fatigue", "success-chance", "home-comfort", "habit", "armor-protection"],
  "backgrounds": [
    "middle-schooler", "high-schooler", "university-student", "office-worker", "shopkeeper", "tradesman", "cook", "nurse", "teacher", "athlete", "kendo-club-member", "programmer", "hardcore-gamer", "farmers-child", "retired-worker",
    "service-worker"
  ],
  "feast_days": [
    {"id": "midwinter", "day_of_year": 45, "served": "midwinter-cream-cake"}, {"id": "turn-of-the-year", "day_of_year": 56, "served": "rice-cake-soup"},
    {"id": "first-day-of-spring", "day_of_year": 135, "served": "three-colour-dumplings"}, {"id": "midsummer", "day_of_year": 227, "served": "chilled-barley-tea"}, {"id": "harvest-day", "day_of_year": 321, "served": "red-bean-rice"}
  ],
  "cast": [
    "agil", "argo", "asuna", "mito", "coper", "diavel", "lind", "godfree", "griselda", "grimlock", "kibaou", "kirito", "klein", "dale", "harry-one", "dynamm", "kunimittz", "issin", "kuradeel", "lisbeth", "nezha", "nishida", "rosalia",
    "sachi", "keita", "tetsuo", "sasamaru", "ducker", "sasha", "schmitt", "silica", "thinker", "yulier", "yolko", "caynz"
  ],
  "staples": [
    {"id": "flour", "group": "grain", "price": 4}, {"id": "salt", "group": "spice", "price": 3}, {"id": "butter", "group": "dairy", "price": 8}, {"id": "eggs", "group": "fowl", "price": 5}, {"id": "milk", "group": "dairy", "price": 4},
    {"id": "cream", "group": "dairy", "price": 30}, {"id": "rice", "group": "grain", "price": 6}, {"id": "sugar", "group": "sweet", "price": 9}, {"id": "cooking-oil", "group": "spice", "price": 7},
    {"id": "vinegar", "group": "spice", "price": 5}, {"id": "dried-red-beans", "group": "grain", "price": 5}, {"id": "coffee-beans", "group": "spice", "price": 20}, {"id": "tea-leaf", "group": "spice", "price": 8},
    {"id": "hops", "group": "spice", "price": 6}, {"id": "barley", "group": "grain", "price": 3}, {"id": "leaven", "group": "spice", "price": 4}, {"id": "black-pepper", "group": "spice", "price": 12}
  ],
  "plain_dishes": [
    {"id": "black-bread", "savour": "grain", "tavern_price": 4}, {"id": "barley-porridge", "savour": "grain", "tavern_price": 3}, {"id": "boiled-eggs", "savour": "dairy", "tavern_price": 5},
    {"id": "plain-stew", "savour": "red-meat", "tavern_price": 8}, {"id": "fish-on-a-stick", "name": "Fish on a Stick", "savour": "fish", "tavern_price": 6},
    {"id": "butter-and-sugar-toast", "name": "Butter and Sugar Toast", "savour": "sweet", "tavern_price": 7}, {"id": "rice-balls", "savour": "grain", "tavern_price": 6},
    {"id": "tea-over-rice", "name": "Tea over Rice", "savour": "grain", "tavern_price": null}, {"id": "sweet-bean-buns", "savour": "sweet", "tavern_price": null}, {"id": "egg-fried-rice", "savour": "grain", "tavern_price": null},
    {"id": "midwinter-cream-cake", "savour": "sweet", "tavern_price": 30}, {"id": "rice-cake-soup", "savour": "grain", "tavern_price": 26},
    {"id": "three-colour-dumplings", "name": "Three-Colour Dumplings", "savour": "sweet", "tavern_price": 12}, {"id": "red-bean-rice", "savour": "grain", "tavern_price": 25}
  ],
  "plain_drinks": [
    {"id": "warm-milk", "kind": "soft", "strength": 0}, {"id": "pressed-fruit-juice", "kind": "soft", "strength": 0}, {"id": "green-tea", "kind": "soft", "strength": 0}, {"id": "strong-black-tea", "kind": "stimulant", "strength": 0},
    {"id": "coffee", "kind": "stimulant", "strength": 0}, {"id": "milk-coffee", "kind": "stimulant", "strength": 0}, {"id": "chilled-barley-tea", "kind": "soft", "strength": 0}, {"id": "small-beer", "kind": "ale", "strength": 100},
    {"id": "barley-ale", "kind": "ale", "strength": 250}, {"id": "rough-cider", "kind": "cider", "strength": 300}, {"id": "table-wine", "kind": "wine", "strength": 400},
    {"id": "herbal-draught", "kind": "draught", "strength": 0, "heals": 150}, {"id": "strong-draught", "kind": "draught", "strength": 0, "heals": 300}
  ],
  "furnishings": [
    {"id": "plank-bed", "kind": "bed", "comfort": 1}, {"id": "box-bed", "kind": "bed", "comfort": 2}, {"id": "straw-tick", "kind": "bedding", "comfort": 1},
    {"id": "quilt-and-bolster", "name": "Quilt and Bolster", "kind": "bedding", "comfort": 2}, {"id": "trestle-table", "kind": "table", "comfort": 1}, {"id": "joined-table", "kind": "table", "comfort": 2},
    {"id": "three-legged-stools", "name": "Three-Legged Stools", "kind": "chairs", "comfort": 1}, {"id": "ladder-back-chairs", "name": "Ladder-Back Chairs", "kind": "chairs", "comfort": 2},
    {"id": "tallow-lamp", "kind": "lamp", "comfort": 1}, {"id": "horn-lantern", "kind": "lamp", "comfort": 2}, {"id": "rag-rug", "kind": "rug", "comfort": 1}, {"id": "hide-rug", "kind": "rug", "comfort": 2},
    {"id": "wall-shelf", "kind": "shelf", "comfort": 1}, {"id": "standing-bookcase", "kind": "shelf", "comfort": 1}, {"id": "iron-brazier", "kind": "stove", "comfort": 1}, {"id": "box-stove", "kind": "stove", "comfort": 2},
    {"id": "washtub", "kind": "tub", "comfort": 1}, {"id": "soaking-tub", "kind": "tub", "comfort": 2}, {"id": "sacking-curtains", "kind": "curtains", "comfort": 1}, {"id": "plank-chest", "kind": "chest", "comfort": 1},
    {"id": "iron-bound-chest", "name": "Iron-Bound Chest", "kind": "chest", "comfort": 1}, {"id": "mantel-shelf", "kind": "mantel-piece", "comfort": 1}
  ],
  "part_recipes": [
    ["make-ash-haft", "carpentry", "common", "part:haft"], ["make-riven-hafts", "carpentry", "common", "part:haft"], ["make-cask", "carpentry", "common", "part:cask"], ["make-firkins", "carpentry", "common", "part:cask"],
    ["make-cord-grip", "tailoring", "common", "part:grip"], ["make-leather-grips", "tailoring", "common", "part:grip"], ["make-plain-fittings", "smithing", "common", "part:fittings"],
    ["make-fittings-by-the-set", "smithing", "common", "part:fittings"], ["make-pot", "smithing", "common", "part:pot"]
  ],
  "shared_books": [
    {
      "id": "hoops-and-hinges", "title": "Hoops and Hinges", "craft": "smithing", "source": "shop",
      "teaches": ["make-plain-fittings", "make-fittings-by-the-set", "make-pot", "make-tallow-lamp", "make-horn-lantern", "make-iron-brazier", "make-box-stove"]
    },
    {
      "id": "straight-seams", "title": "Straight Seams", "craft": "tailoring", "source": "shop",
      "teaches": ["make-cord-grip", "make-leather-grips", "make-straw-tick", "make-quilt-and-bolster", "make-rag-rug", "make-hide-rug", "make-sacking-curtains"]
    },
    {
      "id": "the-joiner-s-rule",
      "title": "The Joiner's Rule",
      "craft": "carpentry",
      "source": "shop",
      "teaches": [
        "make-ash-haft", "make-riven-hafts", "make-cask", "make-firkins", "make-plank-bed", "make-box-bed", "make-trestle-table", "make-joined-table", "make-stools", "make-ladder-back-chairs", "make-wall-shelf", "make-standing-bookcase",
        "make-washtub", "make-soaking-tub", "make-plank-chest", "make-iron-bound-chest", "make-mantel-shelf", "make-trout-rod"
      ]
    },
    {
      "id": "the-common-pot", "title": "The Common Pot", "craft": "cooking", "source": "shop",
      "teaches": ["black-bread", "plain-stew", "fish-on-a-stick", "rice-balls", "tea-over-rice", "sweet-bean-buns", "egg-fried-rice", "cream-cake", "rice-cake-soup", "three-colour-dumplings", "red-bean-rice"]
    },
    {"id": "small-beer-and-better", "title": "Small Beer and Better", "craft": "mixing", "source": "shop", "teaches": ["small-beer", "barley-ale", "rough-cider", "table-wine", "herbal-draught", "strong-draught"]},
    {"id": "on-keeping-house", "title": "On Keeping House", "craft": null, "source": "shop", "teaches": []}
  ],
  "floors": [
    {
      "floor": 1,
      "name": "The First Floor",
      "environment": "grassland, woods and kobold ruins",
      "climate": "Mild and green for most of the year, with soft rain off the hills, river fog on still mornings and a few days of thin snow at midwinter.",
      "level": [1, 10],
      "zones": [
        {"id": "town-of-beginnings", "name": "Town of Beginnings", "kind": "town", "inn_price": 10}, {"id": "west-field", "kind": "field", "level": [1, 3]}, {"id": "horunka", "kind": "village", "inn_price": 30},
        {"id": "horunka-forest", "kind": "field", "level": [3, 6]}, {"id": "hidden-hollow", "kind": "field", "hidden": true, "level": [4, 7]}, {"id": "east-hills", "kind": "field", "level": [5, 8]},
        {"id": "tolbana", "kind": "town", "inn_price": 60}, {"id": "town-watch-beat", "kind": "labyrinth", "level": [6, 8]}, {"id": "kobold-warrens", "kind": "labyrinth", "level": [7, 9]},
        {"id": "sunken-spider-den", "kind": "labyrinth", "level": [8, 10]}, {"id": "burrow-depths", "kind": "labyrinth", "level": [9, 11]}, {"id": "illfang-s-chamber", "name": "Illfang's Chamber", "kind": "boss", "level": [0, 0]}
      ],
      "creatures": [
        {"id": "frenzy-boar", "level": 1, "body": "tusker", "tags": ["beast"], "doctrine": "mob", "weapon": ["tusk"], "zones": ["west-field"], "drops": {"boar-hide": 600}},
        {"id": "little-nepent", "level": 4, "body": "plant", "tags": ["plant"], "doctrine": "mob", "weapon": ["lash", "bite"], "zones": ["horunka-forest"], "drops": {"wolf-fang": 300, "nepent-stalk": 400, "nepent-vine": 300}},
        {
          "id": "flowering-nepent", "level": 5, "body": "flowering-plant", "tags": ["plant"], "doctrine": "mob", "weapon": ["lash", "bite"], "zones": ["horunka-forest"],
          "drops": {"nepent-ovule": 200, "nepent-stalk": 600, "nepent-vine": 500}
        },
        {
          "id": "ruin-kobold-sentry", "level": 6, "body": "humanoid", "tags": ["humanoid", "kobold"], "doctrine": "ruin-sentry", "weapon": ["unarmed", "kobold-spear"], "wears": ["ruin-hide"], "zones": ["town-watch-beat"],
          "drops": {"kobold-iron": 650}
        },
        {
          "id": "ruin-kobold-guard", "level": 7, "body": "humanoid", "tags": ["humanoid", "kobold"], "doctrine": "ruin-guard", "weapon": ["unarmed", "kobold-blade"], "wears": ["ruin-hide"], "zones": ["kobold-warrens"],
          "drops": {"kobold-iron": 700}
        },
        {
          "id": "ruin-kobold-trooper", "level": 8, "body": "humanoid", "tags": ["humanoid", "kobold"], "doctrine": "ruin-trooper", "weapon": ["unarmed", "kobold-maul"], "wears": ["ruin-hide"], "zones": ["sunken-spider-den"],
          "drops": {"kobold-iron": 750}
        },
        {
          "id": "ruin-kobold-vanguard", "level": 9, "body": "humanoid", "tags": ["humanoid", "kobold"], "doctrine": "ruin-vanguard", "weapon": ["unarmed", "kobold-blade"], "wears": ["ruin-scale"], "zones": ["burrow-depths"],
          "drops": {"kobold-iron": 800}
        },
        {
          "id": "ruin-kobold-sentinel", "level": 10, "body": "humanoid", "tags": ["humanoid", "kobold"], "doctrine": "ruin-sentinel", "weapon": ["unarmed", "kobold-maul"], "wears": ["sentinel-plate"], "zones": [],
          "drops": {"kobold-iron": 1000}
        },
        {"id": "thornback-wasp", "level": 6, "body": "insect", "tags": ["insect"], "doctrine": "mob", "weapon": ["sting"], "zones": ["east-hills"], "drops": {"wolf-fang": 500, "wasp-chitin": 500}},
        {"id": "warren-burrower", "level": 6, "body": "burrower", "tags": ["beast"], "doctrine": "mob", "weapon": ["claw"], "zones": ["hidden-hollow"], "drops": {"burrower-hide": 700}},
        {"id": "dire-wolf", "level": 3, "body": "quadruped", "tags": ["beast"], "doctrine": "mob", "weapon": ["wolf-jaws"], "zones": ["west-field", "horunka-forest"], "drops": {"wolf-fang": 700, "wolf-pelt": 300}},
        {"id": "hill-wolf", "level": 7, "body": "quadruped", "tags": ["beast"], "doctrine": "hill-pack", "weapon": ["wolf-jaws"], "zones": ["east-hills"], "drops": {"wolf-fang": 800, "wolf-pelt": 400}}
      ],
      "field_boss": [],
      "boss": {
        "id": "illfang-the-kobold-lord", "name": "Illfang the Kobold Lord", "body": "kobold-lord", "room": "illfang-s-chamber", "reward": "coat-of-midnight", "sentinel": "ruin-kobold-sentinel",
        "phases": [{"below": 1000, "pattern": "Axe and Buckler"}, {"below": 500, "pattern": "Sentinels"}, {"below": 250, "pattern": "Nodachi"}], "false_story": ["Talwar"], "breakable": [{"part": "tail", "drop": "lord-s-tail-spine"}]
      },
      "materials": [
        {"id": "nepent-stalk", "rarity": "common", "stock": "wood", "worth": 2, "from": ["little-nepent", "flowering-nepent"], "price": 20},
        {"id": "nepent-vine", "rarity": "common", "stock": "fibre", "worth": 1, "from": ["little-nepent", "flowering-nepent"], "price": 16},
        {"id": "wasp-chitin", "rarity": "common", "stock": "bone", "worth": 2, "from": ["thornback-wasp"], "price": 32}, {"id": "burrower-hide", "rarity": "uncommon", "stock": "hide", "worth": 3, "from": ["warren-burrower"], "price": 60},
        {"id": "wolf-pelt", "rarity": "common", "stock": "hide", "worth": 2, "from": ["dire-wolf", "hill-wolf"], "price": 40}, {"id": "boar-hide", "rarity": "common", "stock": "hide", "worth": 1, "from": ["frenzy-boar"], "price": 20},
        {"id": "wolf-fang", "rarity": "common", "stock": "bone", "worth": 1, "from": ["little-nepent", "thornback-wasp", "dire-wolf", "hill-wolf"], "price": 32},
        {"id": "kobold-iron", "rarity": "uncommon", "stock": "metal", "worth": 4, "from": ["ruin-kobold-sentry", "ruin-kobold-guard", "ruin-kobold-trooper", "ruin-kobold-vanguard", "ruin-kobold-sentinel"], "price": 120},
        {"id": "sawn-timber", "rarity": "common", "stock": "wood", "worth": 1, "from": [], "sold_by": ["horunka-potions"], "price": 30},
        {"id": "bolt-of-cloth", "name": "Bolt of Cloth", "rarity": "common", "stock": "fibre", "worth": 1, "from": [], "sold_by": ["tolbana-general"], "price": 36}
      ],
      "keys": [
        {"id": "nepent-ovule", "rarity": "rare", "how": "drop", "from": "flowering-nepent", "harvest": {"part": "bloom", "state": "intact"}, "chance": 200, "wanted_for": ["make-wading-staff"]},
        {"id": "hollow-amber", "rarity": "rare", "how": "find", "from": "hidden-hollow", "chance": 60, "wanted_for": ["make-amber-set-rapier", "make-hollow-charm", "make-the-lords-edge"]},
        {
          "id": "lord-s-tail-spine", "name": "Lord's Tail Spine", "rarity": "rare", "how": "boss-part", "from": "illfang-the-kobold-lord", "harvest": {"part": "tail", "state": "broken"}, "chance": 1000, "wanted_for": ["make-the-lords-edge"]
        },
        {"id": "alpha-fang", "rarity": "rare", "how": "drop", "from": "hill-wolf", "harvest": {"part": "head", "state": "intact"}, "chance": 80, "wanted_for": ["make-fang-edged-falchion"]},
        {"id": "queen-s-sting", "name": "Queen's Sting", "rarity": "rare", "how": "drop", "from": "thornback-wasp", "harvest": {"part": "abdomen", "state": "intact"}, "chance": 40, "wanted_for": ["make-stinger"]},
        {
          "id": "sentinel-s-plate", "name": "Sentinel's Plate", "rarity": "rare", "how": "drop", "from": "ruin-kobold-sentinel", "harvest": {"part": "torso", "state": "intact"}, "chance": 150,
          "wanted_for": ["make-sentinel-coat", "make-kingscale-mail"]
        },
        {
          "id": "burrower-s-claw", "name": "Burrower's Claw", "rarity": "rare", "how": "drop", "from": "warren-burrower", "harvest": {"part": "right-digger", "state": "severed"}, "chance": 160, "wanted_for": ["make-burrower-gauntlets"]
        },
        {"id": "the-old-king-s-scale", "name": "The Old King's Scale", "rarity": "epic", "how": "fish", "from": "the-mere", "chance": 1000, "wanted_for": ["make-kingscale-mail", "make-pike-rod"]}
      ],
      "weapons": [
        {"id": "recruit-s-practice-blade", "name": "Recruit's Practice Blade", "rarity": "poor", "type": "sword", "source": "shop", "price": 100}, {"id": "anneal-blade", "rarity": "rare", "type": "sword", "source": "quest"},
        {"id": "tolbana-iron-sword", "rarity": "common", "type": "sword", "source": "shop", "price": 900},
        {"id": "recruit-s-practice-sabre", "name": "Recruit's Practice Sabre", "rarity": "poor", "type": "curved-sword", "source": "shop", "price": 100},
        {"id": "tolbana-iron-sabre", "rarity": "common", "type": "curved-sword", "source": "shop", "price": 900},
        {"id": "recruit-s-practice-rapier", "name": "Recruit's Practice Rapier", "rarity": "poor", "type": "rapier", "source": "shop", "price": 100},
        {"id": "tolbana-iron-rapier", "rarity": "common", "type": "rapier", "source": "shop", "price": 900},
        {"id": "recruit-s-practice-spear", "name": "Recruit's Practice Spear", "rarity": "poor", "type": "spear", "source": "shop", "price": 100},
        {"id": "tolbana-iron-spear", "rarity": "common", "type": "spear", "source": "shop", "price": 900},
        {"id": "recruit-s-practice-mace", "name": "Recruit's Practice Mace", "rarity": "poor", "type": "mace", "source": "shop", "price": 100},
        {"id": "tolbana-iron-mace", "rarity": "common", "type": "mace", "source": "shop", "price": 900},
        {"id": "recruit-s-practice-knife", "name": "Recruit's Practice Knife", "rarity": "poor", "type": "knife", "source": "shop", "price": 100},
        {"id": "tolbana-iron-knife", "rarity": "common", "type": "knife", "source": "shop", "price": 900},
        {"id": "recruit-s-practice-hatchet", "name": "Recruit's Practice Hatchet", "rarity": "poor", "type": "hand-axe", "source": "shop", "price": 100},
        {"id": "tolbana-iron-hatchet", "rarity": "common", "type": "hand-axe", "source": "shop", "price": 900},
        {"id": "recruit-s-practice-greatsword", "name": "Recruit's Practice Greatsword", "rarity": "poor", "type": "greatsword", "source": "shop", "price": 117},
        {"id": "tolbana-iron-greatsword", "rarity": "common", "type": "greatsword", "source": "shop", "price": 1050},
        {"id": "recruit-s-practice-greataxe", "name": "Recruit's Practice Greataxe", "rarity": "poor", "type": "greataxe", "source": "shop", "price": 117},
        {"id": "tolbana-iron-greataxe", "rarity": "common", "type": "greataxe", "source": "shop", "price": 1050},
        {"id": "recruit-s-practice-staff", "name": "Recruit's Practice Staff", "rarity": "poor", "type": "staff", "source": "shop", "price": 117},
        {"id": "tolbana-ironshod-staff", "rarity": "common", "type": "staff", "source": "shop", "price": 1050},
        {"id": "recruit-s-practice-halberd", "name": "Recruit's Practice Halberd", "rarity": "poor", "type": "halberd", "source": "shop", "price": 117},
        {"id": "tolbana-iron-halberd", "rarity": "common", "type": "halberd", "source": "shop", "price": 1050}, {"id": "amber-set-rapier", "name": "Amber-Set Rapier", "rarity": "rare", "type": "rapier", "source": "made"},
        {"id": "fang-edged-falchion", "name": "Fang-Edged Falchion", "rarity": "rare", "type": "curved-sword", "source": "made"}, {"id": "stinger", "rarity": "rare", "type": "war-pick", "source": "made"},
        {"id": "sap-cured-wading-staff", "name": "Sap-Cured Wading Staff", "rarity": "rare", "type": "staff", "source": "made"},
        {"id": "the-lord-s-edge", "name": "The Lord's Edge", "rarity": "epic", "type": "greatsword", "source": "made"}, {"id": "kobold-iron-sword", "name": "Kobold-Iron Sword", "rarity": "uncommon", "type": "sword", "source": "made"},
        {"id": "kobold-iron-scimitar", "name": "Kobold-Iron Scimitar", "rarity": "uncommon", "type": "curved-sword", "source": "made"},
        {"id": "kobold-iron-rapier", "name": "Kobold-Iron Rapier", "rarity": "uncommon", "type": "rapier", "source": "made"},
        {"id": "kobold-iron-spear", "name": "Kobold-Iron Spear", "rarity": "uncommon", "type": "spear", "source": "made"}, {"id": "kobold-iron-mace", "name": "Kobold-Iron Mace", "rarity": "uncommon", "type": "mace", "source": "made"}
      ],
      "armor": [
        {"id": "novice-s-traveling-cloak", "name": "Novice's Traveling Cloak", "rarity": "common", "slot": "torso", "source": "shop", "price": 150},
        {"id": "kobold-hide-vest", "rarity": "uncommon", "slot": "torso", "source": "shop", "price": 700}, {"id": "coat-of-midnight", "name": "Coat of Midnight", "rarity": "epic", "slot": "torso", "source": "boss-reward"},
        {"id": "hollow-charm", "rarity": "rare", "slot": "arms", "source": "made"}, {"id": "sentinel-coat", "rarity": "rare", "slot": "torso", "source": "made"},
        {"id": "burrower-gauntlets", "rarity": "rare", "slot": "arms", "source": "made"}, {"id": "kingscale-mail", "rarity": "epic", "slot": "torso", "source": "made"}
      ],
      "consumables": [{"id": "herbal-draught", "rarity": "common", "heals": 150, "price": 50}],
      "other_items": [
        {"id": "blank-page", "rarity": "common", "kind": "page"}, {"id": "guide", "rarity": "uncommon", "kind": "guide"}, {"id": "iron-hand", "rarity": "uncommon", "kind": "prosthetic"},
        {"id": "braced-arm", "rarity": "uncommon", "kind": "prosthetic"}, {"id": "peg-leg", "rarity": "uncommon", "kind": "prosthetic"}
      ],
      "vendors": [
        {
          "id": "tob-general",
          "zone": "town-of-beginnings",
          "sells": [
            "recruit-s-practice-blade", "recruit-s-practice-sabre", "recruit-s-practice-rapier", "recruit-s-practice-spear", "recruit-s-practice-mace", "recruit-s-practice-knife", "recruit-s-practice-hatchet", "recruit-s-practice-greatsword",
            "recruit-s-practice-greataxe", "recruit-s-practice-staff", "recruit-s-practice-halberd", "novice-s-traveling-cloak", "herbal-draught", "blank-page", "red-worms", "needle-and-awl", "the-angler-s-almanac"
          ]
        },
        {"id": "horunka-potions", "zone": "horunka", "sells": ["herbal-draught", "blank-page", "sawn-timber", "a-forester-s-table"]},
        {
          "id": "tolbana-general",
          "zone": "tolbana",
          "sells": [
            "tolbana-iron-sword", "tolbana-iron-sabre", "tolbana-iron-rapier", "tolbana-iron-spear", "tolbana-iron-mace", "tolbana-iron-knife", "tolbana-iron-hatchet", "tolbana-iron-greatsword", "tolbana-iron-greataxe",
            "tolbana-ironshod-staff", "tolbana-iron-halberd", "kobold-hide-vest", "herbal-draught", "blank-page", "bolt-of-cloth", "mutton"
          ]
        },
        {"id": "tolbana-smith", "zone": "tolbana", "smith": true, "sells": ["the-apprentice-s-hammer"]}
      ],
      "quests": [{"id": "secret-medicine-of-the-forest", "giver": "horunka", "needs": "nepent-ovule", "quantity": 1, "reward": "anneal-blade"}],
      "floor_life": {"weather": {"clear": 380, "overcast": 260, "rain": 210, "fog": 90, "wind": 40, "snow": 20}, "scarce": "fibre", "tempering_keys": ["hollow-amber", "alpha-fang", "sentinel-s-plate"]},
      "towns": [
        {"zone": "town-of-beginnings", "tavern": "The Silver Shoal", "house_dish": "sardines-on-toast", "house_drink": "honey-milk", "bathhouse_fee": 15, "brewhouse": false, "market_day": null, "grocer_lacks": ["cream"]},
        {
          "zone": "horunka", "tavern": "The Woodcutter's Table", "house_dish": "hunter-s-stew", "house_drink": "horunka-cider", "bathhouse_fee": null, "brewhouse": true, "market_day": null, "grocer_lacks": ["cream", "coffee-beans", "rice"]
        },
        {"zone": "tolbana", "tavern": "The Bell", "house_dish": "mutton-pie", "house_drink": "tolbana-black-ale", "bathhouse_fee": null, "brewhouse": true, "market_day": 5, "grocer_lacks": ["cream", "rice"]}
      ],
      "fish": [
        {"id": "mud-minnow", "rarity": "poor"}, {"id": "pond-loach", "rarity": "poor"}, {"id": "silver-sardine", "rarity": "common"}, {"id": "river-dace", "rarity": "common"}, {"id": "brown-perch", "rarity": "common"},
        {"id": "pond-carp", "rarity": "common"}, {"id": "crayfish", "rarity": "common"}, {"id": "rainbow-trout", "rarity": "uncommon"}, {"id": "speckled-char", "rarity": "uncommon"}, {"id": "whiskered-catfish", "rarity": "uncommon"},
        {"id": "river-eel", "rarity": "uncommon"}, {"id": "golden-koi", "rarity": "rare"}, {"id": "moonscale-salmon", "rarity": "rare"}, {"id": "glass-pike", "rarity": "rare"},
        {"id": "the-old-king-of-the-mere", "name": "The Old King of the Mere", "rarity": "epic", "named": true}, {"id": "the-millrace-widow", "rarity": "epic", "named": true}
      ],
      "waters": [
        {
          "id": "the-mere", "zone": "west-field", "hidden": false, "named_fish": "the-old-king-of-the-mere",
          "catch": ["silver-sardine", "pond-carp", "brown-perch", "pond-loach", "mud-minnow", "whiskered-catfish", "glass-pike", "the-old-king-of-the-mere"]
        },
        {
          "id": "the-millrace", "zone": "tolbana", "hidden": false, "named_fish": "the-millrace-widow",
          "catch": ["river-dace", "crayfish", "rainbow-trout", "mud-minnow", "river-eel", "speckled-char", "moonscale-salmon", "the-millrace-widow"]
        },
        {"id": "horunka-pond", "zone": "horunka", "hidden": false, "named_fish": null, "catch": ["pond-loach", "mud-minnow", "pond-carp", "crayfish"]},
        {"id": "the-amber-pool", "zone": "hidden-hollow", "hidden": true, "named_fish": null, "catch": ["rainbow-trout", "speckled-char", "brown-perch", "golden-koi"]}
      ],
      "ingredients": [
        {"id": "boar-loin", "group": "red-meat", "how": "drop", "from": "frenzy-boar", "price": 12}, {"id": "wolf-haunch", "group": "red-meat", "how": "drop", "from": "dire-wolf", "price": 9},
        {"id": "nepent-shoots", "group": "greens", "how": "drop", "from": "little-nepent", "price": 6}, {"id": "field-hare", "group": "red-meat", "how": "forage", "from": "west-field", "price": 14},
        {"id": "mutton", "group": "red-meat", "how": "shop", "from": "tolbana-general", "price": 16}, {"id": "hill-thyme", "group": "greens", "how": "forage", "from": "east-hills", "price": 5},
        {"id": "watercress", "group": "greens", "how": "forage", "from": "west-field", "price": 4}, {"id": "brown-cap-mushroom", "group": "mushroom", "how": "forage", "from": "horunka-forest", "price": 8},
        {"id": "wild-honey", "group": "sweet", "how": "forage", "from": "horunka-forest", "price": 22}, {"id": "crab-apples", "group": "fruit", "how": "forage", "from": "horunka-forest", "price": 3},
        {"id": "wasp-grubs", "group": "bait", "how": "drop", "from": "thornback-wasp", "price": 10}, {"id": "red-worms", "group": "bait", "how": "shop", "from": "tob-general", "price": 2}
      ],
      "dishes": [
        {"id": "hunter-s-stew", "name": "Hunter's Stew", "savour": "red-meat", "tavern_price": 32}, {"id": "mutton-pie", "savour": "red-meat", "tavern_price": 38},
        {"id": "sardines-on-toast", "name": "Sardines on Toast", "savour": "fish", "tavern_price": 25}, {"id": "black-bread-with-cream", "name": "Black Bread with Cream", "savour": "dairy", "tavern_price": null},
        {"id": "boar-skewers", "savour": "red-meat", "tavern_price": null}, {"id": "grilled-rainbow-trout-with-herb-butter", "name": "Grilled Rainbow Trout with Herb Butter", "savour": "fish", "tavern_price": null},
        {"id": "eel-over-rice", "name": "Eel over Rice", "savour": "fish", "tavern_price": null}, {"id": "fisherman-s-chowder", "name": "Fisherman's Chowder", "savour": "fish", "tavern_price": null},
        {"id": "mushroom-soup", "savour": "greens", "tavern_price": null}, {"id": "honey-cakes", "savour": "sweet", "tavern_price": null}, {"id": "salt-baked-koi", "name": "Salt-Baked Koi", "savour": "fish", "tavern_price": null},
        {"id": "salt-salmon-and-rice", "name": "Salt Salmon and Rice", "savour": "fish", "tavern_price": null}, {"id": "poached-glass-pike-with-cress", "name": "Poached Glass Pike with Cress", "savour": "fish", "tavern_price": null},
        {"id": "the-old-king-served-whole", "name": "The Old King, Served Whole", "savour": "fish", "tavern_price": null}
      ],
      "drinks": [
        {"id": "horunka-cider", "kind": "cider", "strength": 300}, {"id": "tolbana-black-ale", "kind": "ale", "strength": 280}, {"id": "honey-milk", "kind": "soft", "strength": 0}, {"id": "hill-tea", "kind": "soft", "strength": 0},
        {"id": "forest-mead", "kind": "mead", "strength": 450}, {"id": "old-mill-clear", "kind": "spirit", "strength": 800}
      ],
      "tools": [{"id": "trout-rod", "rarity": "uncommon", "kind": "rod", "opens": ["speckled-char"]}, {"id": "pike-rod", "rarity": "rare", "kind": "rod", "opens": ["speckled-char", "the-millrace-widow"]}],
      "furnishings": [{"id": "boar-hide-door-curtain", "name": "Boar-Hide Door Curtain", "kind": "curtains", "comfort": 1}, {"id": "hide-sling-chairs", "kind": "chairs", "comfort": 2}, {"id": "kobold-cresset", "kind": "lamp", "comfort": 1}],
      "books": [
        {
          "id": "the-apprentice-s-hammer",
          "title": "The Apprentice's Hammer",
          "craft": "smithing",
          "source": "shop",
          "teaches": [
            "make-recruit-s-practice-blade", "make-tolbana-iron-sword", "make-tolbana-iron-sabre", "make-tolbana-iron-rapier", "make-tolbana-iron-spear", "make-tolbana-iron-mace", "make-tolbana-iron-knife", "make-tolbana-iron-hatchet",
            "make-tolbana-iron-greatsword", "make-tolbana-iron-greataxe", "make-tolbana-ironshod-staff", "make-tolbana-iron-halberd", "make-kobold-iron-fittings", "make-kobold-cresset"
          ]
        },
        {"id": "needle-and-awl", "title": "Needle and Awl", "craft": "tailoring", "source": "shop", "teaches": ["make-novice-s-traveling-cloak", "make-kobold-hide-vest", "make-boar-hide-door-curtain", "make-hide-sling-chairs"]},
        {"id": "a-forester-s-table", "title": "A Forester's Table", "craft": "cooking", "source": "shop", "teaches": ["boar-skewers", "mushroom-soup", "honey-cakes", "fishermans-chowder", "black-bread-with-cream"]},
        {"id": "on-the-curing-of-hides", "title": "On the Curing of Hides", "craft": "tailoring", "source": "quest", "teaches": ["make-sentinel-coat", "make-burrower-gauntlets"]},
        {
          "id": "kobold-ironwork", "title": "Kobold Ironwork", "craft": "smithing", "source": "chest",
          "teaches": ["make-kobold-iron-sword", "make-kobold-iron-scimitar", "make-kobold-iron-rapier", "make-kobold-iron-spear", "make-kobold-iron-mace", "make-fang-edged-falchion", "make-stinger"], "copies": 2
        },
        {"id": "the-hollow-notebook", "title": "The Hollow Notebook", "craft": "smithing", "source": "chest", "teaches": ["make-amber-set-rapier", "make-hollow-charm"], "copies": 2},
        {
          "id": "lake-and-pan", "title": "Lake and Pan", "craft": "carpentry", "source": "chest",
          "teaches": ["make-wading-staff", "make-pike-rod", "grilled-trout-with-herb-butter", "eel-over-rice", "salt-baked-koi", "salt-salmon-and-rice", "poached-glass-pike", "the-old-king-served-whole"], "copies": 3
        },
        {"id": "the-cellarman-s-hand", "title": "The Cellarman's Hand", "craft": "mixing", "source": "chest", "teaches": ["forest-mead", "old-mill-clear"], "copies": 2},
        {"id": "the-lord-s-armory", "title": "The Lord's Armory", "craft": "smithing", "source": "find", "teaches": ["make-kingscale-mail", "make-the-lords-edge"], "copies": 1},
        {"id": "the-angler-s-almanac", "title": "The Angler's Almanac", "craft": null, "source": "shop", "teaches": []}
      ],
      "chests": [
        {"id": "hollow-root-cache", "zone": "hidden-hollow", "searching_min": 380, "holds": ["the-hollow-notebook"], "col": 250},
        {"id": "fishers-hut-locker", "zone": "hidden-hollow", "searching_min": 520, "holds": ["lake-and-pan"], "col": 120},
        {"id": "old-mill-cellar", "zone": "town-watch-beat", "searching_min": 430, "holds": ["the-cellarman-s-hand"], "col": 200}, {"id": "watch-post-strongbox", "zone": "town-watch-beat", "searching_min": 0, "holds": [], "col": 180},
        {"id": "warrens-forge-niche", "zone": "kobold-warrens", "searching_min": 480, "holds": ["kobold-ironwork"], "col": 450},
        {"id": "den-drowned-shelf", "zone": "sunken-spider-den", "searching_min": 300, "holds": ["stinger"], "col": 150}, {"id": "den-web-sack", "zone": "sunken-spider-den", "searching_min": 560, "holds": ["hollow-amber"], "col": 90},
        {"id": "depths-armour-stand", "zone": "burrow-depths", "searching_min": 720, "holds": ["sentinel-s-plate"], "col": 900}
      ],
      "dwellings": [
        {"id": "the-dairy-loft", "zone": "tolbana", "rung": "let-room", "rent_weekly": 420, "price": null, "beds": 2, "comfort": 3, "features": ["bath", "larder"]},
        {"id": "over-the-whetstone", "zone": "tolbana", "rung": "let-room", "rent_weekly": 300, "price": null, "beds": 1, "comfort": 2, "features": ["bench"]},
        {"id": "the-bell-room", "zone": "tolbana", "rung": "let-room", "rent_weekly": 450, "price": null, "beds": 1, "comfort": 3, "features": ["view"]},
        {"id": "the-tanner-s-back-room", "zone": "horunka", "rung": "let-room", "rent_weekly": 160, "price": null, "beds": 1, "comfort": 1, "features": ["curing-rack"]},
        {"id": "the-gatehouse-garret", "zone": "town-of-beginnings", "rung": "let-room", "rent_weekly": 150, "price": null, "beds": 1, "comfort": 1, "features": []},
        {"id": "the-church-dormitory", "zone": "town-of-beginnings", "rung": "let-room", "rent_weekly": 30, "price": null, "beds": 6, "comfort": 1, "features": []},
        {"id": "miller-s-rest", "zone": "tolbana", "rung": "lease", "rent_weekly": 2000, "price": null, "beds": 4, "comfort": 3, "features": ["kitchen", "cellar", "dock"]},
        {"id": "the-chandler-s-shop", "zone": "tolbana", "rung": "lease", "rent_weekly": 2400, "price": null, "beds": 3, "comfort": 3, "features": ["shopfront", "larder"]},
        {"id": "the-old-forge", "zone": "tolbana", "rung": "lease", "rent_weekly": 1500, "price": null, "beds": 2, "comfort": 2, "features": ["forge"]},
        {"id": "hollow-farm", "zone": "horunka", "rung": "deed", "rent_weekly": null, "price": 90000, "beds": 5, "comfort": 4, "features": ["kitchen", "garden", "stable", "larder"]}
      ],
      "vistas": [{"id": "the-beacon-stone", "zone": "east-hills"}, {"id": "the-rim", "zone": "west-field"}],
      "errands": [
        {"id": "hides-for-the-tanner", "giver": "horunka", "needs": [{"id": "boar-hide", "qty": 10}], "reward": ["on-the-curing-of-hides"]},
        {"id": "wolves-at-the-dairy", "giver": "tolbana", "needs": [{"id": "wolf-fang", "qty": 6}], "reward": ["cream"]},
        {"id": "bait-for-the-old-hunter", "giver": "horunka", "needs": [{"id": "wasp-grubs", "qty": 12}], "reward": ["queen-s-sting"]}
      ]
    },
    {
      "floor": 2,
      "name": "The Table Mountains",
      "environment": "table mountains and highland pasture",
      "climate": "dry, windy, warm by day",
      "level": [9, 15],
      "zones": [
        {"id": "urbus", "kind": "town", "inn_price": 40, "about": "A town hollowed into the crown of a broad mesa."}, {"id": "taran", "kind": "village", "inn_price": 40, "about": "A stockaded village nearest the northern labyrinth road."},
        {"id": "south-pasture", "kind": "field", "level": [9, 12], "about": "Knee-high yellow grass with no cover from a charging herd."},
        {"id": "windcut-shelf", "kind": "field", "terrain": "mountain", "level": [10, 13], "about": "A long ledge where the wind blows dust straight across the path."},
        {"id": "redstone-gully", "kind": "field", "terrain": "mountain", "level": [11, 14], "about": "A dry cut between mesas, littered with loose red stone."},
        {"id": "north-table", "kind": "field", "level": [12, 15], "about": "Broad grazing ground below the labyrinth mesa."},
        {"id": "hornet-cave", "kind": "field", "terrain": "cave", "level": [13, 15], "about": "A shallow limestone cave warmed by dense hornet nests."},
        {"id": "bullbous-den", "kind": "field", "terrain": "hidden", "hidden": true, "level": [14, 15], "about": "A trampled hollow behind a split boulder, marked by broken horns."},
        {"id": "lapis-labyrinth", "kind": "labyrinth", "level": [15, 15], "about": "Blue-veined ramps and chambers built at the scale of horned giants."},
        {"id": "taurus-throne", "kind": "boss", "level": [15, 15], "about": "A round hall of pillars and deep hoof-scored grooves."}
      ],
      "creatures": [
        {"id": "bullbous-bow", "level": 15, "body": "ox", "tags": ["ox", "fieldboss"], "doctrine": "bold", "weapon": ["horn"], "zones": ["bullbous-den"], "drops": {"highland-hide": 650, "bullbous-horn": 1000}},
        {"id": "crag-bull", "level": 14, "body": "ox", "tags": ["ox", "elite"], "doctrine": "captain", "weapon": ["horn"], "zones": [], "drops": {"highland-hide": 450}},
        {
          "id": "jagged-worm", "level": 11, "body": "serpent", "tags": ["serpent", "ambusher"], "doctrine": "cautious", "weapon": ["slam"], "zones": ["north-table", "lapis-labyrinth"],
          "drops": {"hornet-venom-sac": 650, "redstone-core": 250}
        },
        {
          "id": "lesser-taurus-striker", "level": 12, "body": "humanoid", "tags": ["humanoid", "bruiser"], "doctrine": "bold", "weapon": ["sword"], "wears": ["highland-jerkin"], "zones": ["hornet-cave"], "drops": {"windwasp-wing": 650}
        },
        {
          "id": "mesa-goat", "level": 10, "body": "quadruped", "tags": ["quadruped", "skirmisher"], "doctrine": "cautious", "weapon": ["horn"], "zones": ["south-pasture", "redstone-gully"],
          "drops": {"highland-hide": 650, "windwasp-wing": 500}
        },
        {"id": "redstone-burrower", "level": 13, "body": "tusker", "tags": ["tusker", "guardian"], "doctrine": "guard-when-low", "weapon": ["slam"], "zones": ["lapis-labyrinth"], "drops": {"hornet-venom-sac": 650}},
        {"id": "rocky-cow", "level": 9, "body": "ox", "tags": ["ox", "fodder"], "doctrine": "bold", "weapon": ["horn"], "zones": ["south-pasture", "redstone-gully"], "drops": {"highland-hide": 650, "ox-horn": 500}},
        {
          "id": "storm-hornet", "level": 12, "body": "insect", "tags": ["insect", "ambusher"], "doctrine": "cautious", "weapon": ["sting"], "zones": ["windcut-shelf", "north-table"], "drops": {"ox-horn": 650, "taurus-iron-ring": 250}
        },
        {
          "id": "taurus-ironguard", "level": 14, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["sword"], "wears": ["redstone-greaves"], "zones": ["hornet-cave"], "drops": {"windwasp-wing": 450}
        },
        {
          "id": "taurus-ringhurler", "level": 13, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["taurus-mail-sleeves"], "zones": ["hornet-cave"],
          "drops": {"windwasp-wing": 650}
        },
        {"id": "trembling-ox", "level": 10, "body": "ox", "tags": ["ox", "bruiser"], "doctrine": "bold", "weapon": ["horn"], "zones": ["south-pasture", "redstone-gully"], "drops": {"highland-hide": 650}},
        {"id": "windwasp", "level": 10, "body": "insect", "tags": ["insect", "swarm"], "doctrine": "bold", "weapon": ["sting"], "zones": ["windcut-shelf", "north-table"], "drops": {"ox-horn": 650, "hornet-venom-sac": 250}}
      ],
      "field_boss": ["bullbous-bow"],
      "boss": {
        "id": "asterius-the-taurus-king", "name": "Asterius The Taurus King", "body": "giant", "room": "taurus-throne", "reward": "kingbreaker-axe", "sentinel": "trembling-ox",
        "phases": [{"below": 1000, "pattern": "Opening Measure"}, {"below": 600, "pattern": "Broken Rhythm"}, {"below": 300, "pattern": "Last Gate"}], "false_story": ["False Pattern"],
        "breakable": [{"part": "left-arm", "drop": "asterius-king-horn"}]
      },
      "materials": [
        {"id": "highland-hide", "rarity": "common", "from": ["bullbous-bow", "crag-bull", "mesa-goat", "rocky-cow", "trembling-ox"]}, {"id": "ox-horn", "rarity": "common", "from": ["rocky-cow", "storm-hornet", "windwasp"]},
        {"id": "windwasp-wing", "rarity": "common", "from": ["lesser-taurus-striker", "mesa-goat", "taurus-ironguard", "taurus-ringhurler"]},
        {"id": "hornet-venom-sac", "rarity": "uncommon", "from": ["jagged-worm", "redstone-burrower", "windwasp"]}, {"id": "taurus-iron-ring", "rarity": "uncommon", "from": ["storm-hornet"]},
        {"id": "redstone-core", "rarity": "uncommon", "from": ["jagged-worm"]}, {"id": "bullbous-horn", "rarity": "rare", "from": ["bullbous-bow"]}
      ],
      "weapons": [
        {"id": "mesa-fleuret", "rarity": "common", "type": "rapier", "source": "shop", "price": 240}, {"id": "wind-hook", "rarity": "common", "type": "hand-axe", "source": "shop", "price": 252},
        {"id": "herdsman-mace", "rarity": "common", "type": "mace", "source": "shop", "price": 264}, {"id": "redstone-spear", "rarity": "common", "type": "spear", "source": "shop", "price": 276},
        {"id": "ur-broadblade", "rarity": "uncommon", "type": "greatsword", "source": "shop", "price": 288}, {"id": "taurus-pick", "rarity": "uncommon", "type": "war-pick", "source": "shop", "price": 300},
        {"id": "gale-staff", "rarity": "rare", "type": "staff", "source": "quest"}, {"id": "kingbreaker-axe", "rarity": "epic", "type": "greataxe", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "windward-cap", "rarity": "common", "slot": "head", "source": "shop", "price": 790}, {"id": "highland-jerkin", "rarity": "common", "slot": "torso", "source": "shop", "price": 888},
        {"id": "taurus-mail-sleeves", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 985}, {"id": "redstone-greaves", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 1082},
        {"id": "mesa-guard", "rarity": "uncommon", "slot": "off-hand", "source": "shop", "price": 1180}
      ],
      "consumables": [{"id": "highland-draught", "rarity": "common", "heals": 160, "price": 120}],
      "other_items": [
        {"id": "sting-salve", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["urbus-apothecary"], "price": 160},
        {"id": "wind-tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["urbus-apothecary"], "price": 200},
        {"id": "cracked-taurus-seal", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "asterius-king-horn", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "urbus-smith", "zone": "urbus", "smith": true, "sells": ["mesa-fleuret", "wind-hook", "herdsman-mace", "redstone-spear", "ur-broadblade", "taurus-pick"]},
        {"id": "urbus-armorer", "zone": "urbus", "sells": ["windward-cap", "highland-jerkin", "taurus-mail-sleeves", "redstone-greaves", "mesa-guard"]}, {"id": "urbus-general", "zone": "urbus", "sells": ["highland-draught"]},
        {"id": "urbus-apothecary", "zone": "urbus", "sells": ["sting-salve", "wind-tonic"]}
      ],
      "quests": [{"id": "horns-for-the-smith", "giver": "urbus", "needs": "ox-horn", "quantity": 5, "reward": "gale-staff"}]
    },
    {
      "floor": 3,
      "name": "The Wavering Mists",
      "environment": "great misty forest",
      "climate": "cool, wet and still",
      "level": [13, 19],
      "zones": [
        {"id": "zumfut", "kind": "town", "inn_price": 64, "about": "A walled town built through three enormous hollow trees."},
        {"id": "dessel", "kind": "village", "inn_price": 64, "about": "A damp logging village at the edge of the northern roots."},
        {"id": "south-mistwood", "kind": "field", "terrain": "forest", "level": [13, 16], "about": "Pale trunks vanish after twenty paces in the standing fog."},
        {"id": "rootway", "kind": "field", "terrain": "forest", "level": [14, 17], "about": "A maze of giant roots forming bridges, walls and sudden hollows."},
        {"id": "elf-frontier", "kind": "field", "terrain": "forest", "level": [15, 18], "about": "Marked trees and abandoned camps show where the two elf patrols cross."},
        {"id": "spider-glade", "kind": "field", "terrain": "forest", "level": [16, 19], "about": "A clearing roofed in old web, too quiet even for birds."},
        {"id": "queen-spider-cave", "kind": "field", "terrain": "cave", "level": [17, 19], "about": "A low cave where web sheets divide the passages into chambers."},
        {"id": "moonroot-grove", "kind": "field", "terrain": "hidden", "hidden": true, "level": [18, 19], "about": "A ring of silver-barked trees reached only through a false wall of roots."},
        {"id": "mist-labyrinth", "kind": "labyrinth", "level": [19, 19], "about": "A timber and stone tower whose halls are open to drifting fog."},
        {"id": "treant-sanctum", "kind": "boss", "level": [19, 19], "about": "A roofless circular court built around a black-rooted stump."}
      ],
      "creatures": [
        {"id": "brood-spider", "level": 15, "body": "spider", "tags": ["spider", "swarm"], "doctrine": "bold", "weapon": ["bite"], "zones": ["rootway", "spider-glade"], "drops": {"greyback-fang": 650, "spider-venom-sac": 250}},
        {"id": "dark-elf-sentinel", "level": 18, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["sword"], "wears": ["barkward-cloak"], "zones": [], "drops": {"spider-venom-sac": 450}},
        {
          "id": "dark-elf-skirmisher", "level": 16, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["elf-mail-chausses"], "zones": ["mist-labyrinth"],
          "drops": {"spider-venom-sac": 650}
        },
        {"id": "fog-bat", "level": 13, "body": "bat", "tags": ["bat", "swarm"], "doctrine": "bold", "weapon": ["wolf-jaws"], "zones": ["south-mistwood"], "drops": {"mist-wolf-pelt": 650}},
        {
          "id": "forest-elf-lancer", "level": 17, "body": "humanoid", "tags": ["humanoid", "guardian"], "doctrine": "guard-when-low", "weapon": ["sword"], "wears": ["glassweb-bracers"], "zones": ["mist-labyrinth"],
          "drops": {"spider-venom-sac": 650}
        },
        {
          "id": "forest-elf-scout", "level": 15, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["wolfhide-coat"], "zones": ["spider-glade", "mist-labyrinth"],
          "drops": {"spider-venom-sac": 650}
        },
        {
          "id": "glassweb-spider", "level": 14, "body": "spider", "tags": ["spider", "ambusher"], "doctrine": "cautious", "weapon": ["bite"], "zones": ["rootway", "spider-glade"], "drops": {"greyback-fang": 650, "glassweb-silk": 500}
        },
        {
          "id": "greyback-wolf", "level": 16, "body": "quadruped", "tags": ["quadruped", "bruiser"], "doctrine": "bold", "weapon": ["wolf-jaws"], "zones": ["south-mistwood", "elf-frontier"],
          "drops": {"mist-wolf-pelt": 650, "greyback-fang": 500}
        },
        {"id": "ironbark-treant", "level": 18, "body": "plant", "tags": ["plant", "elite"], "doctrine": "captain", "weapon": ["slam"], "zones": ["queen-spider-cave"], "drops": {"glassweb-silk": 450, "elf-tempered-rivet": 250}},
        {"id": "mist-wolf", "level": 14, "body": "quadruped", "tags": ["quadruped", "packhunter"], "doctrine": "wolf-pack", "weapon": ["wolf-jaws"], "zones": ["south-mistwood", "elf-frontier"], "drops": {"mist-wolf-pelt": 650}},
        {"id": "nephila-regina", "level": 19, "body": "spider", "tags": ["spider", "fieldboss"], "doctrine": "bold", "weapon": ["bite"], "zones": ["moonroot-grove"], "drops": {"greyback-fang": 650, "regina-silk-heart": 1000}},
        {
          "id": "walking-sapling", "level": 15, "body": "plant", "tags": ["plant", "fodder"], "doctrine": "bold", "weapon": ["slam"], "zones": ["elf-frontier", "queen-spider-cave"], "drops": {"glassweb-silk": 650, "ironbark-knot": 250}
        }
      ],
      "field_boss": ["nephila-regina"],
      "boss": {
        "id": "nerius-the-evil-treant", "name": "Nerius The Evil Treant", "body": "plant", "room": "treant-sanctum", "reward": "nerius-cleaver", "sentinel": "mist-wolf",
        "phases": [{"below": 1000, "pattern": "Opening Measure (Nerius The Evil Treant)"}, {"below": 600, "pattern": "Broken Rhythm (Nerius The Evil Treant)"}, {"below": 300, "pattern": "Last Gate (Nerius The Evil Treant)"}],
        "false_story": ["False Pattern (Nerius The Evil Treant)"], "breakable": [{"part": "left-vine", "drop": "nerius-black-heartwood"}]
      },
      "materials": [
        {"id": "mist-wolf-pelt", "rarity": "common", "from": ["fog-bat", "greyback-wolf", "mist-wolf"]}, {"id": "greyback-fang", "rarity": "common", "from": ["brood-spider", "glassweb-spider", "greyback-wolf", "nephila-regina"]},
        {"id": "glassweb-silk", "rarity": "common", "from": ["glassweb-spider", "ironbark-treant", "walking-sapling"]},
        {"id": "spider-venom-sac", "rarity": "uncommon", "from": ["brood-spider", "dark-elf-sentinel", "dark-elf-skirmisher", "forest-elf-lancer", "forest-elf-scout"]},
        {"id": "ironbark-knot", "rarity": "uncommon", "from": ["walking-sapling"]}, {"id": "elf-tempered-rivet", "name": "Elf-Tempered Rivet", "rarity": "uncommon", "from": ["ironbark-treant"]},
        {"id": "regina-silk-heart", "rarity": "rare", "from": ["nephila-regina"]}
      ],
      "weapons": [
        {"id": "fog-needle", "rarity": "common", "type": "rapier", "source": "shop", "price": 384}, {"id": "root-crescent", "rarity": "common", "type": "curved-sword", "source": "shop", "price": 403},
        {"id": "mistwood-staff", "rarity": "common", "type": "staff", "source": "shop", "price": 422}, {"id": "silk-cutter", "rarity": "common", "type": "hand-axe", "source": "shop", "price": 442},
        {"id": "elf-pike", "rarity": "uncommon", "type": "spear", "source": "shop", "price": 461}, {"id": "blackbark-maul", "rarity": "uncommon", "type": "hammer", "source": "shop", "price": 480},
        {"id": "sentinel-greatsword", "rarity": "rare", "type": "greatsword", "source": "quest"}, {"id": "nerius-cleaver", "rarity": "epic", "type": "greataxe", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "mist-hood", "rarity": "common", "slot": "head", "source": "shop", "price": 1265}, {"id": "wolfhide-coat", "rarity": "common", "slot": "torso", "source": "shop", "price": 1420},
        {"id": "glassweb-bracers", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 1576}, {"id": "elf-mail-chausses", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 1732},
        {"id": "barkward-cloak", "rarity": "uncommon", "slot": "torso", "source": "shop", "price": 1887}
      ],
      "consumables": [{"id": "mist-draught", "rarity": "common", "heals": 195, "price": 192}],
      "other_items": [
        {"id": "antivenom-paste", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["zumfut-apothecary"], "price": 256},
        {"id": "clear-sight-tonic", "name": "Clear-Sight Tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["zumfut-apothecary"], "price": 320},
        {"id": "split-banner-token", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "nerius-black-heartwood", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "zumfut-smith", "zone": "zumfut", "smith": true, "sells": ["fog-needle", "root-crescent", "mistwood-staff", "silk-cutter", "elf-pike", "blackbark-maul"]},
        {"id": "zumfut-armorer", "zone": "zumfut", "sells": ["mist-hood", "wolfhide-coat", "glassweb-bracers", "elf-mail-chausses", "barkward-cloak"]}, {"id": "zumfut-general", "zone": "zumfut", "sells": ["mist-draught"]},
        {"id": "zumfut-apothecary", "zone": "zumfut", "sells": ["antivenom-paste", "clear-sight-tonic"]}
      ],
      "quests": [{"id": "silk-for-the-weaver", "giver": "zumfut", "needs": "glassweb-silk", "quantity": 6, "reward": "sentinel-greatsword"}]
    },
    {
      "floor": 4,
      "name": "The Waterways",
      "environment": "canals, lakes and reed marsh",
      "climate": "mild, humid and bright",
      "level": [17, 23],
      "zones": [
        {"id": "rovia", "kind": "town", "inn_price": 102, "about": "A canal town of low bridges, mooring posts and wet stone."},
        {"id": "usco", "kind": "village", "inn_price": 102, "about": "A reed-cutters' village standing on timber piles above the shallows."},
        {"id": "canal-reach", "kind": "field", "terrain": "water", "level": [17, 20], "about": "Straight old canals where there is nowhere to land between quays."},
        {"id": "caldera-lake", "kind": "field", "terrain": "water", "level": [18, 21], "about": "A broad clear lake whose black center drops beyond sight."},
        {"id": "reed-marsh", "kind": "field", "terrain": "swamp", "level": [19, 22], "about": "Channels barely wider than a boat wind through head-high reeds."},
        {"id": "drowned-orchard", "kind": "field", "terrain": "swamp", "level": [20, 23], "about": "Rows of old fruit trees stand half-submerged in green water."},
        {"id": "crab-pot-grotto", "name": "Crab-Pot Grotto", "kind": "field", "terrain": "cave", "level": [21, 23], "about": "A limestone inlet where tide pools connect into dry chambers."},
        {"id": "sunken-chapel", "kind": "field", "terrain": "hidden", "hidden": true, "level": [22, 23], "about": "A roofless stone chapel reached through a submerged arch."},
        {"id": "floodgate-labyrinth", "kind": "labyrinth", "level": [23, 23], "about": "Tiered sluice halls where gates alter which passages are dry."},
        {"id": "hippocampus-basin", "kind": "boss", "level": [23, 23], "about": "A stone basin ringed by waist-deep water and four raised platforms."}
      ],
      "creatures": [
        {"id": "canal-leech", "level": 20, "body": "serpent", "tags": ["serpent", "ambusher"], "doctrine": "cautious", "weapon": ["bite"], "zones": ["floodgate-labyrinth"], "drops": {"lake-serpent-fang": 650}},
        {"id": "fishman-captain", "level": 22, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["sword"], "wears": ["canal-mail-sleeves"], "zones": [], "drops": {"marsh-serpent-scale": 450}},
        {
          "id": "fishman-netter", "level": 19, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["reed-cap"], "zones": ["crab-pot-grotto"],
          "drops": {"marsh-serpent-scale": 650, "marsh-oil": 250}
        },
        {
          "id": "fishman-spearman", "level": 20, "body": "humanoid", "tags": ["humanoid", "guardian"], "doctrine": "guard-when-low", "weapon": ["sword"], "wears": ["shell-lamellar"], "zones": ["crab-pot-grotto"],
          "drops": {"marsh-serpent-scale": 650}
        },
        {"id": "great-shellback", "level": 23, "body": "turtle", "tags": ["turtle", "fieldboss"], "doctrine": "bold", "weapon": ["mandible"], "zones": ["sunken-chapel"], "drops": {"reed-crab-shell": 650, "shellback-keel": 1000}},
        {
          "id": "iron-shell-crab", "name": "Iron-Shell Crab", "level": 21, "body": "turtle", "tags": ["turtle", "guardian"], "doctrine": "guard-when-low", "weapon": ["mandible"], "zones": ["canal-reach", "reed-marsh"],
          "drops": {"reed-crab-shell": 650, "iron-shell-plate": 500}
        },
        {
          "id": "lake-serpent", "level": 22, "body": "serpent", "tags": ["serpent", "elite"], "doctrine": "captain", "weapon": ["bite", "tail"], "zones": ["caldera-lake", "drowned-orchard"],
          "drops": {"iron-shell-plate": 450, "lake-serpent-fang": 250}
        },
        {
          "id": "marsh-serpent", "level": 18, "body": "serpent", "tags": ["serpent", "ambusher"], "doctrine": "cautious", "weapon": ["bite", "tail"], "zones": ["caldera-lake", "drowned-orchard"],
          "drops": {"iron-shell-plate": 650, "marsh-serpent-scale": 500}
        },
        {"id": "mud-turtle", "level": 19, "body": "turtle", "tags": ["turtle", "bruiser"], "doctrine": "bold", "weapon": ["bite"], "zones": ["drowned-orchard", "floodgate-labyrinth"], "drops": {"lake-serpent-fang": 650}},
        {"id": "reed-crab", "level": 18, "body": "turtle", "tags": ["turtle", "fodder"], "doctrine": "bold", "weapon": ["mandible"], "zones": ["canal-reach", "reed-marsh"], "drops": {"reed-crab-shell": 650}},
        {
          "id": "reed-fishman", "level": 18, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["floodgate-buckler"], "zones": ["reed-marsh", "crab-pot-grotto"],
          "drops": {"marsh-serpent-scale": 650, "fishman-cord": 250}
        },
        {"id": "reed-heron", "level": 17, "body": "bird", "tags": ["bird", "skirmisher"], "doctrine": "cautious", "weapon": ["beak"], "zones": ["floodgate-labyrinth"], "drops": {"lake-serpent-fang": 650}}
      ],
      "field_boss": ["great-shellback"],
      "boss": {
        "id": "wythege-the-hippocampus", "name": "Wythege The Hippocampus", "body": "serpent", "room": "hippocampus-basin", "reward": "hippocampus-glaive", "sentinel": "reed-crab",
        "phases": [{"below": 1000, "pattern": "Opening Measure (Wythege The Hippocampus)"}, {"below": 600, "pattern": "Broken Rhythm (Wythege The Hippocampus)"}, {"below": 300, "pattern": "Last Gate (Wythege The Hippocampus)"}],
        "false_story": ["False Pattern (Wythege The Hippocampus)"], "breakable": [{"part": "tail", "drop": "wythege-fin-spine"}]
      },
      "materials": [
        {"id": "reed-crab-shell", "rarity": "common", "from": ["great-shellback", "iron-shell-crab", "reed-crab"]},
        {"id": "iron-shell-plate", "name": "Iron-Shell Plate", "rarity": "common", "from": ["iron-shell-crab", "lake-serpent", "marsh-serpent"]},
        {"id": "marsh-serpent-scale", "rarity": "common", "from": ["fishman-captain", "fishman-netter", "fishman-spearman", "marsh-serpent", "reed-fishman"]},
        {"id": "lake-serpent-fang", "rarity": "uncommon", "from": ["canal-leech", "lake-serpent", "mud-turtle", "reed-heron"]}, {"id": "fishman-cord", "rarity": "uncommon", "from": ["reed-fishman"]},
        {"id": "marsh-oil", "rarity": "uncommon", "from": ["fishman-netter"]}, {"id": "shellback-keel", "rarity": "rare", "from": ["great-shellback"]}
      ],
      "weapons": [
        {"id": "rovia-rapier", "rarity": "common", "type": "rapier", "source": "shop", "price": 614}, {"id": "reed-sabre", "rarity": "common", "type": "curved-sword", "source": "shop", "price": 645},
        {"id": "boat-hook-axe", "name": "Boat-Hook Axe", "rarity": "common", "type": "hand-axe", "source": "shop", "price": 676}, {"id": "floodgate-mace", "rarity": "common", "type": "mace", "source": "shop", "price": 707},
        {"id": "long-channel-spear", "name": "Long-Channel Spear", "rarity": "uncommon", "type": "spear", "source": "shop", "price": 737}, {"id": "shell-pick", "rarity": "uncommon", "type": "war-pick", "source": "shop", "price": 768},
        {"id": "quay-halberd", "rarity": "rare", "type": "halberd", "source": "quest"}, {"id": "hippocampus-glaive", "rarity": "epic", "type": "halberd", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "reed-cap", "rarity": "common", "slot": "head", "source": "shop", "price": 2023}, {"id": "shell-lamellar", "rarity": "common", "slot": "torso", "source": "shop", "price": 2272},
        {"id": "canal-mail-sleeves", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 2521}, {"id": "boatman-s-leggings", "name": "Boatman's Leggings", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 2771},
        {"id": "floodgate-buckler", "rarity": "uncommon", "slot": "off-hand", "source": "shop", "price": 3020}
      ],
      "consumables": [{"id": "canal-draught", "rarity": "common", "heals": 230, "price": 306}],
      "other_items": [
        {"id": "marsh-antivenom", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["rovia-apothecary"], "price": 408},
        {"id": "boatman-s-tonic", "name": "Boatman's Tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["rovia-apothecary"], "price": 510},
        {"id": "floodgate-key-tooth", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "wythege-fin-spine", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "rovia-smith", "zone": "rovia", "smith": true, "sells": ["rovia-rapier", "reed-sabre", "boat-hook-axe", "floodgate-mace", "long-channel-spear", "shell-pick"]},
        {"id": "rovia-armorer", "zone": "rovia", "sells": ["reed-cap", "shell-lamellar", "canal-mail-sleeves", "boatman-s-leggings", "floodgate-buckler"]}, {"id": "rovia-general", "zone": "rovia", "sells": ["canal-draught"]},
        {"id": "rovia-apothecary", "zone": "rovia", "sells": ["marsh-antivenom", "boatman-s-tonic"]}
      ],
      "quests": [{"id": "shells-for-the-quay", "giver": "rovia", "needs": "reed-crab-shell", "quantity": 6, "reward": "quay-halberd"}]
    },
    {
      "floor": 5,
      "name": "The Dry Ruins",
      "environment": "old ruins and catacombs under dry hills",
      "climate": "hot, dry and dusty",
      "level": [21, 27],
      "zones": [
        {"id": "karluin", "kind": "town", "inn_price": 164, "about": "A market town built inside the surviving walls of an old forum."},
        {"id": "shiyaya", "kind": "village", "inn_price": 164, "about": "A small hill village whose houses use stones taken from nearby ruins."},
        {"id": "ash-hills", "kind": "field", "level": [21, 24], "about": "Dry slopes of grey grass and pale dust under a hard sun."},
        {"id": "broken-forum", "kind": "field", "terrain": "ruin", "level": [22, 25], "about": "Fallen columns form lanes and blind corners across an abandoned plaza."},
        {"id": "dry-wash", "kind": "field", "level": [23, 26], "about": "A stony riverbed used as the safest road until things climb from its banks."},
        {"id": "grave-field", "kind": "field", "terrain": "ruin", "level": [24, 27], "about": "Low stone markers run in ranks across a treeless ridge."},
        {"id": "lower-catacombs", "kind": "field", "terrain": "dungeon", "level": [25, 27], "about": "Tight burial corridors descend through several generations of tombs."},
        {"id": "sealed-ossuary", "kind": "field", "terrain": "hidden", "hidden": true, "level": [26, 27], "about": "A white-stone chamber behind a wall that sounds hollow when struck."},
        {"id": "colossus-labyrinth", "kind": "labyrinth", "level": [27, 27], "about": "A square tower of dead courts, cisterns and oversized guardian statues."},
        {"id": "vacant-court", "kind": "boss", "level": [27, 27], "about": "A broad sunken court with one empty giant throne."}
      ],
      "creatures": [
        {"id": "ash-scorpion", "level": 22, "body": "insect", "tags": ["insect", "ambusher"], "doctrine": "cautious", "weapon": ["bite"], "zones": ["lower-catacombs"], "drops": {"gargoyle-stone": 650}},
        {
          "id": "catacomb-guardian", "level": 26, "body": "giant", "tags": ["giant", "elite"], "doctrine": "captain", "weapon": ["slam", "unarmed"], "zones": ["broken-forum", "grave-field"],
          "drops": {"old-bronze-clasp": 450, "reaver-buckle": 250}
        },
        {
          "id": "dry-hill-reaver", "name": "Dry-Hill Reaver", "level": 24, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["ossuary-shield"], "zones": ["colossus-labyrinth"],
          "drops": {"guardian-core": 650}
        },
        {"id": "dust-skeleton", "level": 21, "body": "humanoid", "tags": ["humanoid", "fodder"], "doctrine": "bold", "weapon": ["sword"], "wears": ["dust-veil"], "zones": ["ash-hills", "dry-wash"], "drops": {"grave-bone": 650}},
        {
          "id": "grave-soldier", "level": 23, "body": "humanoid", "tags": ["humanoid", "guardian"], "doctrine": "guard-when-low", "weapon": ["sword"], "wears": ["grave-mail"], "zones": ["ash-hills", "dry-wash"],
          "drops": {"grave-bone": 650, "old-bronze-clasp": 500}
        },
        {
          "id": "ossuary-hound", "level": 22, "body": "quadruped", "tags": ["quadruped", "packhunter"], "doctrine": "wolf-pack", "weapon": ["sword"], "zones": ["ash-hills", "dry-wash"], "drops": {"grave-bone": 650, "gargoyle-stone": 500}
        },
        {
          "id": "reaver-champion", "level": 26, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["sword"], "wears": ["dust-veil"], "zones": ["colossus-labyrinth"], "drops": {"guardian-core": 450}
        },
        {
          "id": "ruin-gargoyle", "level": 24, "body": "bird", "tags": ["bird", "ambusher"], "doctrine": "cautious", "weapon": ["slam"], "zones": ["broken-forum", "grave-field"],
          "drops": {"old-bronze-clasp": 650, "ash-scorpion-stinger": 250}
        },
        {"id": "ruin-jackal", "level": 23, "body": "quadruped", "tags": ["quadruped", "packhunter"], "doctrine": "wolf-pack", "weapon": ["bite"], "zones": ["lower-catacombs"], "drops": {"gargoyle-stone": 650}},
        {
          "id": "stone-page", "level": 22, "body": "humanoid", "tags": ["humanoid", "bruiser"], "doctrine": "bold", "weapon": ["slam", "unarmed"], "wears": ["reaver-greaves"], "zones": ["broken-forum", "grave-field"],
          "drops": {"old-bronze-clasp": 650, "guardian-core": 250}
        },
        {
          "id": "the-buried-centurion", "level": 27, "body": "giant", "tags": ["giant", "fieldboss"], "doctrine": "bold", "weapon": ["sword"], "zones": ["sealed-ossuary"], "drops": {"grave-bone": 650, "centurion-crested-helm": 1000}
        },
        {"id": "tomb-beetle", "level": 21, "body": "insect", "tags": ["insect", "swarm"], "doctrine": "bold", "weapon": ["bite"], "zones": ["lower-catacombs"], "drops": {"gargoyle-stone": 650}}
      ],
      "field_boss": ["the-buried-centurion"],
      "boss": {
        "id": "fuscus-the-vacant-colossus", "name": "Fuscus The Vacant Colossus", "body": "giant", "room": "vacant-court", "reward": "vacant-edge", "sentinel": "dust-skeleton",
        "phases": [{"below": 1000, "pattern": "Opening Measure (Fuscus The Vacant Colossus)"}, {"below": 600, "pattern": "Broken Rhythm (Fuscus The Vacant Colossus)"}, {"below": 300, "pattern": "Last Gate (Fuscus The Vacant Colossus)"}],
        "false_story": ["False Pattern (Fuscus The Vacant Colossus)"], "breakable": [{"part": "left-arm", "drop": "fuscus-empty-mask"}]
      },
      "materials": [
        {"id": "grave-bone", "rarity": "common", "from": ["dust-skeleton", "grave-soldier", "ossuary-hound", "the-buried-centurion"]},
        {"id": "old-bronze-clasp", "rarity": "common", "from": ["catacomb-guardian", "grave-soldier", "ruin-gargoyle", "stone-page"]},
        {"id": "gargoyle-stone", "rarity": "common", "from": ["ash-scorpion", "ossuary-hound", "ruin-jackal", "tomb-beetle"]}, {"id": "guardian-core", "rarity": "uncommon", "from": ["dry-hill-reaver", "reaver-champion", "stone-page"]},
        {"id": "ash-scorpion-stinger", "rarity": "uncommon", "from": ["ruin-gargoyle"]}, {"id": "reaver-buckle", "rarity": "uncommon", "from": ["catacomb-guardian"]},
        {"id": "centurion-crested-helm", "rarity": "rare", "from": ["the-buried-centurion"]}
      ],
      "weapons": [
        {"id": "karluin-pick", "rarity": "common", "type": "war-pick", "source": "shop", "price": 983}, {"id": "grave-mace", "rarity": "common", "type": "mace", "source": "shop", "price": 1032},
        {"id": "reaver-sabre", "rarity": "common", "type": "curved-sword", "source": "shop", "price": 1081}, {"id": "bronze-leaf-spear", "name": "Bronze-Leaf Spear", "rarity": "common", "type": "spear", "source": "shop", "price": 1130},
        {"id": "catacomb-greatsword", "rarity": "uncommon", "type": "greatsword", "source": "shop", "price": 1180}, {"id": "ash-halberd", "rarity": "uncommon", "type": "halberd", "source": "shop", "price": 1229},
        {"id": "ossuary-hammer", "rarity": "rare", "type": "hammer", "source": "quest"}, {"id": "vacant-edge", "rarity": "epic", "type": "greatsword", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "dust-veil", "rarity": "common", "slot": "head", "source": "shop", "price": 3237}, {"id": "grave-mail", "rarity": "common", "slot": "torso", "source": "shop", "price": 3636},
        {"id": "stoneguard-vambraces", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 4034}, {"id": "reaver-greaves", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 4433},
        {"id": "ossuary-shield", "rarity": "uncommon", "slot": "off-hand", "source": "shop", "price": 4831}
      ],
      "consumables": [{"id": "dust-draught", "rarity": "common", "heals": 265, "price": 492}],
      "other_items": [
        {"id": "shock-salts", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["karluin-apothecary"], "price": 656},
        {"id": "stoneguard-tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["karluin-apothecary"], "price": 820},
        {"id": "ossuary-tablet", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "fuscus-empty-mask", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "karluin-smith", "zone": "karluin", "smith": true, "sells": ["karluin-pick", "grave-mace", "reaver-sabre", "bronze-leaf-spear", "catacomb-greatsword", "ash-halberd"]},
        {"id": "karluin-armorer", "zone": "karluin", "sells": ["dust-veil", "grave-mail", "stoneguard-vambraces", "reaver-greaves", "ossuary-shield"]}, {"id": "karluin-general", "zone": "karluin", "sells": ["dust-draught"]},
        {"id": "karluin-apothecary", "zone": "karluin", "sells": ["shock-salts", "stoneguard-tonic"]}
      ],
      "quests": [{"id": "names-on-the-tablet", "giver": "karluin", "needs": "ossuary-tablet", "quantity": 3, "reward": "ossuary-hammer"}]
    },
    {
      "floor": 6,
      "name": "The Stone Canyons",
      "environment": "stone canyons and quarries",
      "climate": "hot by day, cold in shadow",
      "level": [25, 31],
      "zones": [
        {"id": "stachion", "kind": "town", "inn_price": 262, "about": "A planned stone city of square courts and numbered streets."},
        {"id": "gosukai", "kind": "village", "inn_price": 262, "about": "A quarry settlement built into a deep amphitheater of worked rock."},
        {"id": "sun-quarry", "kind": "field", "terrain": "mountain", "level": [25, 28], "about": "White quarry benches glare in the day and offer little cover."},
        {"id": "split-ravine", "kind": "field", "terrain": "mountain", "level": [26, 29], "about": "Two narrow shelves face each other across a deep crack."},
        {"id": "red-canyon", "kind": "field", "terrain": "mountain", "level": [27, 30], "about": "Wind has cut red stone into ribs, spires and short blind gullies."},
        {"id": "cliff-road", "kind": "field", "terrain": "mountain", "level": [28, 31], "about": "A cart road clings to a sheer wall under nesting ledges."},
        {"id": "mason-vault", "kind": "field", "terrain": "dungeon", "level": [29, 31], "about": "A cool underground store of half-finished statues and quarried blocks."},
        {"id": "gale-cleft", "kind": "field", "terrain": "hidden", "hidden": true, "level": [30, 31], "about": "A wind-cut crack behind a hanging slab, audible before it is visible."},
        {"id": "pentagonal-labyrinth", "kind": "labyrinth", "level": [31, 31], "about": "A five-sided tower assembled from interlocking stone chambers."},
        {"id": "cube-court", "kind": "boss", "level": [31, 31], "about": "A bare pentagonal chamber scored by straight grooves in the floor."}
      ],
      "creatures": [
        {
          "id": "block-warden", "level": 30, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["slam", "unarmed"], "wears": ["mason-bracers"], "zones": ["mason-vault"],
          "drops": {"cliff-vulture-quill": 450}
        },
        {"id": "canyon-bat", "level": 25, "body": "bat", "tags": ["bat", "swarm"], "doctrine": "bold", "weapon": ["bite"], "zones": ["pentagonal-labyrinth"], "drops": {"golem-chiselstone": 650}},
        {"id": "chisel-golem", "level": 30, "body": "giant", "tags": ["giant", "elite"], "doctrine": "captain", "weapon": ["slam", "unarmed"], "zones": ["mason-vault"], "drops": {"cliff-vulture-quill": 450}},
        {
          "id": "cliff-vulture", "level": 26, "body": "bird", "tags": ["bird", "ambusher"], "doctrine": "cautious", "weapon": ["beak"], "zones": ["split-ravine", "cliff-road"], "drops": {"redscale-plate": 650, "golem-chiselstone": 250}
        },
        {
          "id": "great-stoneback", "level": 31, "body": "lizard", "tags": ["lizard", "fieldboss"], "doctrine": "bold", "weapon": ["bite", "tail"], "zones": ["gale-cleft"], "drops": {"quarry-scale": 650, "stoneback-crown-scale": 1000}
        },
        {"id": "quarry-golem", "level": 27, "body": "giant", "tags": ["giant", "bruiser"], "doctrine": "bold", "weapon": ["slam", "unarmed"], "zones": ["mason-vault"], "drops": {"cliff-vulture-quill": 650, "scree-chitin": 250}},
        {"id": "quarry-lizard", "level": 25, "body": "lizard", "tags": ["lizard", "skirmisher"], "doctrine": "cautious", "weapon": ["bite", "tail"], "zones": ["sun-quarry", "red-canyon"], "drops": {"quarry-scale": 650}},
        {
          "id": "razor-kite", "level": 28, "body": "bird", "tags": ["bird", "skirmisher"], "doctrine": "cautious", "weapon": ["beak"], "zones": ["split-ravine", "cliff-road"], "drops": {"redscale-plate": 650, "warden-joint-pin": 250}
        },
        {
          "id": "redscale-lizard", "level": 27, "body": "lizard", "tags": ["lizard", "bruiser"], "doctrine": "bold", "weapon": ["bite", "tail"], "zones": ["sun-quarry", "red-canyon"], "drops": {"quarry-scale": 650, "redscale-plate": 500}
        },
        {"id": "scree-centipede", "level": 26, "body": "insect", "tags": ["insect", "swarm"], "doctrine": "bold", "weapon": ["bite"], "zones": ["cliff-road", "pentagonal-labyrinth"], "drops": {"golem-chiselstone": 650}},
        {"id": "stone-tick", "level": 28, "body": "insect", "tags": ["insect", "ambusher"], "doctrine": "cautious", "weapon": ["bite"], "zones": ["pentagonal-labyrinth"], "drops": {"golem-chiselstone": 650}},
        {
          "id": "stoneback-gecko", "level": 29, "body": "lizard", "tags": ["lizard", "guardian"], "doctrine": "guard-when-low", "weapon": ["bite", "tail"], "zones": ["sun-quarry", "red-canyon"],
          "drops": {"quarry-scale": 650, "cliff-vulture-quill": 500}
        }
      ],
      "field_boss": ["great-stoneback"],
      "boss": {
        "id": "the-irrational-cube", "name": "The Irrational Cube", "body": "giant", "room": "cube-court", "reward": "right-angle-blade", "sentinel": "quarry-lizard",
        "phases": [{"below": 1000, "pattern": "Opening Measure (The Irrational Cube)"}, {"below": 600, "pattern": "Broken Rhythm (The Irrational Cube)"}, {"below": 300, "pattern": "Last Gate (The Irrational Cube)"}],
        "false_story": ["False Pattern (The Irrational Cube)"], "breakable": [{"part": "left-arm", "drop": "irrational-cornerstone"}]
      },
      "materials": [
        {"id": "quarry-scale", "rarity": "common", "from": ["great-stoneback", "quarry-lizard", "redscale-lizard", "stoneback-gecko"]},
        {"id": "redscale-plate", "rarity": "common", "from": ["cliff-vulture", "razor-kite", "redscale-lizard"]},
        {"id": "cliff-vulture-quill", "rarity": "common", "from": ["block-warden", "chisel-golem", "quarry-golem", "stoneback-gecko"]},
        {"id": "golem-chiselstone", "rarity": "uncommon", "from": ["canyon-bat", "cliff-vulture", "scree-centipede", "stone-tick"]}, {"id": "warden-joint-pin", "rarity": "uncommon", "from": ["razor-kite"]},
        {"id": "scree-chitin", "rarity": "uncommon", "from": ["quarry-golem"]}, {"id": "stoneback-crown-scale", "rarity": "rare", "from": ["great-stoneback"]}
      ],
      "weapons": [
        {"id": "stachion-war-pick", "rarity": "common", "type": "war-pick", "source": "shop", "price": 1573}, {"id": "quarry-maul", "rarity": "common", "type": "hammer", "source": "shop", "price": 1652},
        {"id": "redscale-sabre", "rarity": "common", "type": "curved-sword", "source": "shop", "price": 1730}, {"id": "cliff-pike", "rarity": "common", "type": "spear", "source": "shop", "price": 1809},
        {"id": "mason-staff", "rarity": "uncommon", "type": "staff", "source": "shop", "price": 1887}, {"id": "block-halberd", "rarity": "uncommon", "type": "halberd", "source": "shop", "price": 1966},
        {"id": "golem-splitter", "rarity": "rare", "type": "greataxe", "source": "quest"}, {"id": "right-angle-blade", "name": "Right-Angle Blade", "rarity": "epic", "type": "greatsword", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "quarry-helm", "rarity": "common", "slot": "head", "source": "shop", "price": 5180}, {"id": "redscale-vest", "rarity": "common", "slot": "torso", "source": "shop", "price": 5817},
        {"id": "mason-bracers", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 6455}, {"id": "cliffwalker-greaves", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 7093},
        {"id": "block-ward-shield", "name": "Block-Ward Shield", "rarity": "uncommon", "slot": "off-hand", "source": "shop", "price": 7730}
      ],
      "consumables": [{"id": "quarry-draught", "rarity": "common", "heals": 300, "price": 786}],
      "other_items": [
        {"id": "dust-eye-wash", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["stachion-apothecary"], "price": 1048},
        {"id": "surefoot-tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["stachion-apothecary"], "price": 1310},
        {"id": "mason-mark", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "irrational-cornerstone", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "stachion-smith", "zone": "stachion", "smith": true, "sells": ["stachion-war-pick", "quarry-maul", "redscale-sabre", "cliff-pike", "mason-staff", "block-halberd"]},
        {"id": "stachion-armorer", "zone": "stachion", "sells": ["quarry-helm", "redscale-vest", "mason-bracers", "cliffwalker-greaves", "block-ward-shield"]}, {"id": "stachion-general", "zone": "stachion", "sells": ["quarry-draught"]},
        {"id": "stachion-apothecary", "zone": "stachion", "sells": ["dust-eye-wash", "surefoot-tonic"]}
      ],
      "quests": [{"id": "marks-of-the-masons", "giver": "stachion", "needs": "mason-mark", "quantity": 4, "reward": "golem-splitter"}]
    },
    {
      "floor": 7,
      "name": "The Warm Coast",
      "environment": "warm coast and river plain",
      "climate": "hot, humid and salt-bright",
      "level": [29, 35],
      "zones": [
        {"id": "rixio", "kind": "town", "inn_price": 419, "about": "A bright river-port where stone quays meet broad shaded streets."},
        {"id": "volupta", "kind": "town", "inn_price": 419, "about": "A gambling town of open courtyards, awnings and noisy gaming halls."},
        {"id": "river-levee", "kind": "field", "level": [29, 32], "about": "Raised dry ground above slow brown water and reeds."},
        {"id": "salt-marsh", "kind": "field", "terrain": "swamp", "level": [30, 33], "about": "Shallow brackish pools web the grass into narrow islands."},
        {"id": "palm-shore", "kind": "field", "level": [31, 34], "about": "Hard sand and scattered palms run beside a loud white surf."},
        {"id": "red-dune-estuary", "name": "Red-Dune Estuary", "kind": "field", "level": [32, 35], "about": "A red sandbar country where river channels shift around low dunes."},
        {"id": "tide-cave", "kind": "field", "terrain": "cave", "level": [33, 35], "about": "A sea cave dry at its back and flooded around its entrance."},
        {"id": "smuggler-s-cove", "name": "Smuggler's Cove", "kind": "field", "terrain": "hidden", "hidden": true, "level": [34, 35], "about": "A narrow beach hidden behind a split in the coastal rock."},
        {"id": "wyrm-labyrinth", "kind": "labyrinth", "level": [35, 35], "about": "A dark basalt tower warmed from within, with ramps like coiled ribs."},
        {"id": "wyrm-crucible", "kind": "boss", "level": [35, 35], "about": "A black circular hall cut by four dry channels and a central stone mound."}
      ],
      "creatures": [
        {
          "id": "lizardman-shieldbearer", "level": 34, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["sword"], "wears": ["tide-bracers"], "zones": ["river-levee", "palm-shore"],
          "drops": {"lizardman-scale": 450, "palm-ape-sinew": 500}
        },
        {
          "id": "lizardman-spearman", "level": 31, "body": "humanoid", "tags": ["humanoid", "guardian"], "doctrine": "guard-when-low", "weapon": ["sword"], "wears": ["lizard-scale-coat"], "zones": ["river-levee", "palm-shore"],
          "drops": {"lizardman-scale": 650, "shieldbearer-rivet": 500}
        },
        {"id": "mudjaw-crocodile", "level": 34, "body": "lizard", "tags": ["lizard", "elite"], "doctrine": "captain", "weapon": ["bite", "tail"], "zones": ["tide-cave"], "drops": {"palm-ape-sinew": 450}},
        {
          "id": "palm-ape", "level": 31, "body": "giant", "tags": ["giant", "bruiser"], "doctrine": "bold", "weapon": ["claw", "unarmed"], "zones": ["salt-marsh", "red-dune-estuary"], "drops": {"shieldbearer-rivet": 650, "tide-shell": 250}
        },
        {"id": "razor-claw-crab", "name": "Razor-Claw Crab", "level": 33, "body": "turtle", "tags": ["turtle", "bruiser"], "doctrine": "bold", "weapon": ["mandible"], "zones": ["wyrm-labyrinth"], "drops": {"crocodile-tooth": 650}},
        {
          "id": "red-dune-monitor", "name": "Red-Dune Monitor", "level": 32, "body": "lizard", "tags": ["lizard", "skirmisher"], "doctrine": "cautious", "weapon": ["bite", "tail"], "zones": ["tide-cave"], "drops": {"palm-ape-sinew": 650}
        },
        {"id": "river-crocodile", "level": 31, "body": "lizard", "tags": ["lizard", "ambusher"], "doctrine": "cautious", "weapon": ["bite", "tail"], "zones": ["tide-cave"], "drops": {"palm-ape-sinew": 650}},
        {
          "id": "river-lizardman", "level": 29, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["riverguard-helm"], "zones": ["river-levee", "palm-shore"],
          "drops": {"lizardman-scale": 650}
        },
        {
          "id": "shore-jackal", "level": 29, "body": "quadruped", "tags": ["quadruped", "packhunter"], "doctrine": "wolf-pack", "weapon": ["claw"], "zones": ["salt-marsh", "red-dune-estuary"],
          "drops": {"shieldbearer-rivet": 650, "crocodile-tooth": 250}
        },
        {
          "id": "sunscale-crocodile", "level": 35, "body": "lizard", "tags": ["lizard", "fieldboss"], "doctrine": "bold", "weapon": ["bite", "tail"], "zones": ["smuggler-s-cove"], "drops": {"palm-ape-sinew": 650, "sunscale-jawplate": 1000}
        },
        {
          "id": "surf-turtle", "level": 32, "body": "turtle", "tags": ["turtle", "guardian"], "doctrine": "guard-when-low", "weapon": ["claw"], "zones": ["salt-marsh", "red-dune-estuary"],
          "drops": {"shieldbearer-rivet": 650, "red-dune-hide": 250}
        },
        {"id": "tide-crab", "level": 30, "body": "turtle", "tags": ["turtle", "fodder"], "doctrine": "bold", "weapon": ["mandible"], "zones": ["wyrm-labyrinth"], "drops": {"crocodile-tooth": 650}}
      ],
      "field_boss": ["sunscale-crocodile"],
      "boss": {
        "id": "aghiera-the-igneous-wyrm", "name": "Aghiera The Igneous Wyrm", "body": "bird", "room": "wyrm-crucible", "reward": "igneous-greatblade", "sentinel": "river-lizardman",
        "phases": [{"below": 1000, "pattern": "Opening Measure (Aghiera The Igneous Wyrm)"}, {"below": 600, "pattern": "Broken Rhythm (Aghiera The Igneous Wyrm)"}, {"below": 300, "pattern": "Last Gate (Aghiera The Igneous Wyrm)"}],
        "false_story": ["False Pattern (Aghiera The Igneous Wyrm)"], "breakable": [{"part": "left-wing", "drop": "aghiera-ember-scale"}]
      },
      "materials": [
        {"id": "lizardman-scale", "rarity": "common", "from": ["lizardman-shieldbearer", "lizardman-spearman", "river-lizardman"]},
        {"id": "shieldbearer-rivet", "rarity": "common", "from": ["lizardman-spearman", "palm-ape", "shore-jackal", "surf-turtle"]},
        {"id": "palm-ape-sinew", "rarity": "common", "from": ["lizardman-shieldbearer", "mudjaw-crocodile", "red-dune-monitor", "river-crocodile", "sunscale-crocodile"]},
        {"id": "crocodile-tooth", "rarity": "uncommon", "from": ["razor-claw-crab", "shore-jackal", "tide-crab"]}, {"id": "tide-shell", "rarity": "uncommon", "from": ["palm-ape"]},
        {"id": "red-dune-hide", "name": "Red-Dune Hide", "rarity": "uncommon", "from": ["surf-turtle"]}, {"id": "sunscale-jawplate", "rarity": "rare", "from": ["sunscale-crocodile"]}
      ],
      "weapons": [
        {"id": "rixio-sabre", "rarity": "common", "type": "curved-sword", "source": "shop", "price": 2517}, {"id": "river-pike", "rarity": "common", "type": "spear", "source": "shop", "price": 2642},
        {"id": "volupta-rapier", "rarity": "common", "type": "rapier", "source": "shop", "price": 2768}, {"id": "tide-mace", "rarity": "common", "type": "mace", "source": "shop", "price": 2894},
        {"id": "crocodile-pick", "rarity": "uncommon", "type": "war-pick", "source": "shop", "price": 3020}, {"id": "palmwood-staff", "rarity": "uncommon", "type": "staff", "source": "shop", "price": 3146},
        {"id": "estuary-halberd", "rarity": "rare", "type": "halberd", "source": "quest"}, {"id": "igneous-greatblade", "rarity": "epic", "type": "greatsword", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "riverguard-helm", "rarity": "common", "slot": "head", "source": "shop", "price": 8288}, {"id": "lizard-scale-coat", "rarity": "common", "slot": "torso", "source": "shop", "price": 9308},
        {"id": "tide-bracers", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 10328}, {"id": "dune-greaves", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 11348},
        {"id": "sunscale-shield", "rarity": "uncommon", "slot": "off-hand", "source": "shop", "price": 12368}
      ],
      "consumables": [{"id": "coast-draught", "rarity": "common", "heals": 335, "price": 1257}],
      "other_items": [
        {"id": "salt-bite-salve", "name": "Salt-Bite Salve", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["rixio-apothecary"], "price": 1676},
        {"id": "riverwind-tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["rixio-apothecary"], "price": 2095},
        {"id": "volupta-gaming-token", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "aghiera-ember-scale", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "rixio-smith", "zone": "rixio", "smith": true, "sells": ["rixio-sabre", "river-pike", "volupta-rapier", "tide-mace", "crocodile-pick", "palmwood-staff"]},
        {"id": "rixio-armorer", "zone": "rixio", "sells": ["riverguard-helm", "lizard-scale-coat", "tide-bracers", "dune-greaves", "sunscale-shield"]}, {"id": "rixio-general", "zone": "rixio", "sells": ["coast-draught"]},
        {"id": "rixio-apothecary", "zone": "rixio", "sells": ["salt-bite-salve", "riverwind-tonic"]}
      ],
      "quests": [{"id": "tokens-on-the-water", "giver": "rixio", "needs": "volupta-gaming-token", "quantity": 4, "reward": "estuary-halberd"}]
    },
    {
      "floor": 8,
      "name": "The Giant Trees",
      "environment": "giant trees above a flooded forest floor",
      "climate": "warm, wet and green",
      "level": [33, 39],
      "zones": [
        {"id": "frieven", "kind": "town", "inn_price": 671, "about": "A branch-town built around a ring of platforms above the outer lake."},
        {"id": "sluve", "kind": "village", "inn_price": 671, "about": "A guarded tree settlement near the managed inner forest."},
        {"id": "canopy-road", "kind": "field", "terrain": "forest", "level": [33, 36], "about": "Huge limbs form a road wider than a town street, with nothing below but water."},
        {"id": "bridge-grove", "kind": "field", "terrain": "forest", "level": [34, 37], "about": "Rope and plank bridges bind together a stand of closely grown giants."},
        {"id": "flooded-roots", "kind": "field", "terrain": "water", "level": [35, 38], "about": "The only low route, threading boats between roots thicker than houses."},
        {"id": "resin-glade", "kind": "field", "terrain": "forest", "level": [36, 39], "about": "Amber resin runs down pale bark and draws swarms of heavy insects."},
        {"id": "hollow-trunk", "kind": "field", "terrain": "dungeon", "level": [37, 39], "about": "A vertical dungeon inside a dead giant tree, climbed by shelves and knots."},
        {"id": "high-nest", "kind": "field", "terrain": "hidden", "hidden": true, "level": [38, 39], "about": "A woven platform hidden above the ordinary branch line."},
        {"id": "black-crown-tree", "kind": "labyrinth", "level": [39, 39], "about": "A charcoal-barked giant whose hollow crown contains stacked natural chambers."},
        {"id": "crown-heart", "kind": "boss", "level": [39, 39], "about": "A wide chamber where five main limbs meet around a living central column."}
      ],
      "creatures": [
        {"id": "bark-viper", "level": 37, "body": "serpent", "tags": ["serpent", "ambusher"], "doctrine": "cautious", "weapon": ["bite", "tail"], "zones": ["hollow-trunk"], "drops": {"resin-shell": 650}},
        {"id": "branch-ape", "level": 33, "body": "giant", "tags": ["giant", "bruiser"], "doctrine": "bold", "weapon": ["slam", "unarmed"], "zones": ["canopy-road", "flooded-roots"], "drops": {"ape-sinew": 650}},
        {
          "id": "bridge-mantis", "level": 38, "body": "insect", "tags": ["insect", "elite"], "doctrine": "captain", "weapon": ["sting"], "zones": ["bridge-grove", "resin-glade"], "drops": {"ironarm-knuckle": 450, "canopy-feather": 250}
        },
        {"id": "canopy-hornbill", "level": 33, "body": "bird", "tags": ["bird", "skirmisher"], "doctrine": "cautious", "weapon": ["beak"], "zones": ["black-crown-tree"], "drops": {"mantis-blade": 650}},
        {"id": "green-tree-serpent", "level": 34, "body": "serpent", "tags": ["serpent", "ambusher"], "doctrine": "cautious", "weapon": ["bite", "tail"], "zones": ["hollow-trunk"], "drops": {"resin-shell": 650}},
        {
          "id": "ironarm-ape", "level": 38, "body": "giant", "tags": ["giant", "elite"], "doctrine": "captain", "weapon": ["slam", "unarmed"], "zones": ["canopy-road", "flooded-roots"], "drops": {"ape-sinew": 450, "resin-shell": 500}
        },
        {
          "id": "red-faced-ape", "name": "Red-Faced Ape", "level": 35, "body": "giant", "tags": ["giant", "skirmisher"], "doctrine": "cautious", "weapon": ["slam", "unarmed"], "zones": ["canopy-road", "flooded-roots"],
          "drops": {"ape-sinew": 650, "ironarm-knuckle": 500}
        },
        {
          "id": "resin-beetle", "level": 34, "body": "insect", "tags": ["insect", "guardian"], "doctrine": "guard-when-low", "weapon": ["sting"], "zones": ["bridge-grove", "resin-glade"],
          "drops": {"ironarm-knuckle": 650, "mantis-blade": 250}
        },
        {"id": "ringed-tree-serpent", "level": 36, "body": "serpent", "tags": ["serpent", "packhunter"], "doctrine": "wolf-pack", "weapon": ["bite", "tail"], "zones": ["hollow-trunk"], "drops": {"resin-shell": 650}},
        {"id": "root-turtle", "level": 36, "body": "turtle", "tags": ["turtle", "guardian"], "doctrine": "guard-when-low", "weapon": ["bite"], "zones": ["black-crown-tree"], "drops": {"mantis-blade": 650}},
        {
          "id": "saw-wing-cicada", "name": "Saw-Wing Cicada", "level": 35, "body": "insect", "tags": ["insect", "swarm"], "doctrine": "bold", "weapon": ["sting"], "zones": ["bridge-grove", "resin-glade"],
          "drops": {"ironarm-knuckle": 650, "tree-serpent-scale": 250}
        },
        {"id": "silk-matron", "level": 39, "body": "spider", "tags": ["spider", "fieldboss"], "doctrine": "bold", "weapon": ["sting"], "zones": ["high-nest"], "drops": {"ironarm-knuckle": 650, "matron-silk-bundle": 1000}}
      ],
      "field_boss": ["silk-matron"],
      "boss": {
        "id": "orun-the-canopy-king", "name": "Orun The Canopy King", "body": "giant", "room": "crown-heart", "reward": "canopy-king-s-axe", "sentinel": "branch-ape",
        "phases": [{"below": 1000, "pattern": "Opening Measure (Orun The Canopy King)"}, {"below": 600, "pattern": "Broken Rhythm (Orun The Canopy King)"}, {"below": 300, "pattern": "Last Gate (Orun The Canopy King)"}],
        "false_story": ["False Pattern (Orun The Canopy King)"], "breakable": [{"part": "left-arm", "drop": "orun-crown-tooth"}]
      },
      "materials": [
        {"id": "ape-sinew", "rarity": "common", "from": ["branch-ape", "ironarm-ape", "red-faced-ape"]},
        {"id": "ironarm-knuckle", "rarity": "common", "from": ["bridge-mantis", "red-faced-ape", "resin-beetle", "saw-wing-cicada", "silk-matron"]},
        {"id": "resin-shell", "rarity": "common", "from": ["bark-viper", "green-tree-serpent", "ironarm-ape", "ringed-tree-serpent"]},
        {"id": "mantis-blade", "rarity": "uncommon", "from": ["canopy-hornbill", "resin-beetle", "root-turtle"]}, {"id": "tree-serpent-scale", "rarity": "uncommon", "from": ["saw-wing-cicada"]},
        {"id": "canopy-feather", "rarity": "uncommon", "from": ["bridge-mantis"]}, {"id": "matron-silk-bundle", "rarity": "rare", "from": ["silk-matron"]}
      ],
      "weapons": [
        {"id": "frieven-fleuret", "rarity": "common", "type": "rapier", "source": "shop", "price": 4027}, {"id": "branch-sabre", "rarity": "common", "type": "curved-sword", "source": "shop", "price": 4228},
        {"id": "resin-mace", "rarity": "common", "type": "mace", "source": "shop", "price": 4429}, {"id": "mantis-pick", "rarity": "common", "type": "war-pick", "source": "shop", "price": 4631},
        {"id": "canopy-spear", "rarity": "uncommon", "type": "spear", "source": "shop", "price": 4832}, {"id": "ironarm-staff", "rarity": "uncommon", "type": "staff", "source": "shop", "price": 5033},
        {"id": "crown-halberd", "rarity": "rare", "type": "halberd", "source": "quest"}, {"id": "canopy-king-s-axe", "name": "Canopy King's Axe", "rarity": "epic", "type": "greataxe", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "canopy-cap", "rarity": "common", "slot": "head", "source": "shop", "price": 13261}, {"id": "resin-shell-vest", "name": "Resin-Shell Vest", "rarity": "common", "slot": "torso", "source": "shop", "price": 14893},
        {"id": "ironarm-bracers", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 16525}, {"id": "bridgewalker-greaves", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 18157},
        {"id": "barkcloak", "rarity": "uncommon", "slot": "torso", "source": "shop", "price": 19789}
      ],
      "consumables": [{"id": "canopy-draught", "rarity": "common", "heals": 370, "price": 2013}],
      "other_items": [
        {"id": "venom-leaf-paste", "name": "Venom-Leaf Paste", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["frieven-apothecary"], "price": 2684},
        {"id": "bridgewalker-tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["frieven-apothecary"], "price": 3355},
        {"id": "sluve-bridge-mark", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "orun-crown-tooth", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "frieven-smith", "zone": "frieven", "smith": true, "sells": ["frieven-fleuret", "branch-sabre", "resin-mace", "mantis-pick", "canopy-spear", "ironarm-staff"]},
        {"id": "frieven-armorer", "zone": "frieven", "sells": ["canopy-cap", "resin-shell-vest", "ironarm-bracers", "bridgewalker-greaves", "barkcloak"]}, {"id": "frieven-general", "zone": "frieven", "sells": ["canopy-draught"]},
        {"id": "frieven-apothecary", "zone": "frieven", "sells": ["venom-leaf-paste", "bridgewalker-tonic"]}
      ],
      "quests": [{"id": "marks-on-the-bridges", "giver": "frieven", "needs": "sluve-bridge-mark", "quantity": 4, "reward": "crown-halberd"}]
    },
    {
      "floor": 9,
      "name": "The Black Highlands",
      "environment": "black-rock highlands and a dark elf castle",
      "climate": "cold, windy and overcast",
      "level": [37, 43],
      "zones": [
        {"id": "karn", "kind": "town", "inn_price": 1074, "about": "A slate-roofed town built into the lee of a black ridge."},
        {"id": "veld", "kind": "village", "inn_price": 1074, "about": "A small fortified village where the castle road enters the highlands."},
        {"id": "black-moor", "kind": "field", "level": [37, 40], "about": "Dark grass and basalt boulders stretch under a low grey sky."},
        {"id": "basalt-steps", "kind": "field", "terrain": "mountain", "level": [38, 41], "about": "Natural terraces climb toward the inner ridges in long hard shelves."},
        {"id": "hound-fields", "kind": "field", "level": [39, 42], "about": "Open grazing ground cut by dry walls and patrol tracks."},
        {"id": "wyvern-crags", "kind": "field", "terrain": "mountain", "level": [40, 43], "about": "Knife-edged ridges rise above the road, pocked with nesting holes."},
        {"id": "old-watch-fort", "kind": "field", "terrain": "dungeon", "level": [41, 43], "about": "A ruined outwork of the castle with cramped stairs and half-fallen towers."},
        {"id": "queen-s-way", "name": "Queen's Way", "kind": "field", "terrain": "hidden", "hidden": true, "level": [42, 43], "about": "A concealed paved road behind a basalt fall, still kept strangely clear."},
        {"id": "black-keep", "kind": "labyrinth", "level": [43, 43], "about": "A fortress-labyrinth of narrow baileys, stairs and black iron doors."},
        {"id": "iron-audience", "kind": "boss", "level": [43, 43], "about": "A roofed court with a central dais and chains hanging from high beams."}
      ],
      "creatures": [
        {
          "id": "ash-wing-wyvern", "name": "Ash-Wing Wyvern", "level": 41, "body": "bird", "tags": ["bird", "skirmisher"], "doctrine": "cautious", "weapon": ["beak"], "zones": ["basalt-steps", "wyvern-crags"],
          "drops": {"iron-jaw-fang": 650, "dark-elf-rivet": 250}
        },
        {"id": "basalt-ram", "level": 38, "body": "ox", "tags": ["ox", "bruiser"], "doctrine": "bold", "weapon": ["slam"], "zones": ["wyvern-crags", "black-keep"], "drops": {"ash-wing-talon": 650}},
        {"id": "black-hound", "level": 37, "body": "quadruped", "tags": ["quadruped", "packhunter"], "doctrine": "wolf-pack", "weapon": ["wolf-jaws"], "zones": ["black-moor", "hound-fields"], "drops": {"black-hound-hide": 650}},
        {"id": "blackfang-wyvern", "level": 43, "body": "bird", "tags": ["bird", "fieldboss"], "doctrine": "bold", "weapon": ["beak"], "zones": ["queen-s-way"], "drops": {"iron-jaw-fang": 650, "blackfang-keelbone": 1000}},
        {"id": "blackrock-crawler", "level": 37, "body": "insect", "tags": ["insect", "swarm"], "doctrine": "bold", "weapon": ["slam"], "zones": ["black-keep"], "drops": {"ash-wing-talon": 650}},
        {
          "id": "castle-hound", "level": 42, "body": "quadruped", "tags": ["quadruped", "elite"], "doctrine": "captain", "weapon": ["wolf-jaws"], "zones": ["black-moor", "hound-fields"],
          "drops": {"black-hound-hide": 450, "wyvern-membrane": 500}
        },
        {
          "id": "crag-wyvern", "level": 39, "body": "bird", "tags": ["bird", "ambusher"], "doctrine": "cautious", "weapon": ["beak"], "zones": ["basalt-steps", "wyvern-crags"], "drops": {"iron-jaw-fang": 650, "ash-wing-talon": 250}
        },
        {
          "id": "dark-elf-knight", "level": 42, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["sword"], "wears": ["ridge-vambraces"], "zones": ["old-watch-fort"], "drops": {"wyvern-membrane": 450}
        },
        {
          "id": "dark-elf-lancer", "level": 40, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["dark-elf-cuirass"], "zones": ["old-watch-fort"],
          "drops": {"wyvern-membrane": 650}
        },
        {
          "id": "dark-elf-soldier", "level": 38, "body": "humanoid", "tags": ["humanoid", "guardian"], "doctrine": "guard-when-low", "weapon": ["sword"], "wears": ["black-iron-coif"], "zones": ["old-watch-fort"],
          "drops": {"wyvern-membrane": 650, "basalt-horn": 250}
        },
        {
          "id": "iron-jaw-hound", "name": "Iron-Jaw Hound", "level": 39, "body": "quadruped", "tags": ["quadruped", "bruiser"], "doctrine": "bold", "weapon": ["wolf-jaws"], "zones": ["black-moor", "hound-fields"],
          "drops": {"black-hound-hide": 650, "iron-jaw-fang": 500}
        },
        {"id": "ridge-vulture", "level": 40, "body": "bird", "tags": ["bird", "ambusher"], "doctrine": "cautious", "weapon": ["slam"], "zones": ["black-keep"], "drops": {"ash-wing-talon": 650}}
      ],
      "field_boss": ["blackfang-wyvern"],
      "boss": {
        "id": "varang-the-black-wyvern", "name": "Varang The Black Wyvern", "body": "bird", "room": "iron-audience", "reward": "wyvern-blackblade", "sentinel": "black-hound",
        "phases": [{"below": 1000, "pattern": "Opening Measure (Varang The Black Wyvern)"}, {"below": 600, "pattern": "Broken Rhythm (Varang The Black Wyvern)"}, {"below": 300, "pattern": "Last Gate (Varang The Black Wyvern)"}],
        "false_story": ["False Pattern (Varang The Black Wyvern)"], "breakable": [{"part": "left-wing", "drop": "varang-wing-spur"}]
      },
      "materials": [
        {"id": "black-hound-hide", "rarity": "common", "from": ["black-hound", "castle-hound", "iron-jaw-hound"]},
        {"id": "iron-jaw-fang", "name": "Iron-Jaw Fang", "rarity": "common", "from": ["ash-wing-wyvern", "blackfang-wyvern", "crag-wyvern", "iron-jaw-hound"]},
        {"id": "wyvern-membrane", "rarity": "common", "from": ["castle-hound", "dark-elf-knight", "dark-elf-lancer", "dark-elf-soldier"]},
        {"id": "ash-wing-talon", "name": "Ash-Wing Talon", "rarity": "uncommon", "from": ["basalt-ram", "blackrock-crawler", "crag-wyvern", "ridge-vulture"]}, {"id": "dark-elf-rivet", "rarity": "uncommon", "from": ["ash-wing-wyvern"]},
        {"id": "basalt-horn", "rarity": "uncommon", "from": ["dark-elf-soldier"]}, {"id": "blackfang-keelbone", "rarity": "rare", "from": ["blackfang-wyvern"]}
      ],
      "weapons": [
        {"id": "karn-greatsword", "rarity": "common", "type": "greatsword", "source": "shop", "price": 6442}, {"id": "blackland-pick", "rarity": "common", "type": "war-pick", "source": "shop", "price": 6765},
        {"id": "dark-elf-rapier", "rarity": "common", "type": "rapier", "source": "shop", "price": 7087}, {"id": "castle-halberd", "rarity": "common", "type": "halberd", "source": "shop", "price": 7409},
        {"id": "hound-mace", "rarity": "uncommon", "type": "mace", "source": "shop", "price": 7731}, {"id": "basalt-axe", "rarity": "uncommon", "type": "greataxe", "source": "shop", "price": 8053},
        {"id": "ridge-spear", "rarity": "rare", "type": "spear", "source": "quest"}, {"id": "wyvern-blackblade", "rarity": "epic", "type": "greatsword", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "black-iron-coif", "name": "Black-Iron Coif", "rarity": "common", "slot": "head", "source": "shop", "price": 21217}, {"id": "dark-elf-cuirass", "rarity": "common", "slot": "torso", "source": "shop", "price": 23828},
        {"id": "ridge-vambraces", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 26440}, {"id": "houndskin-greaves", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 29051},
        {"id": "queen-s-road-cloak", "name": "Queen's Road Cloak", "rarity": "uncommon", "slot": "torso", "source": "shop", "price": 31662}
      ],
      "consumables": [{"id": "blackland-draught", "rarity": "common", "heals": 405, "price": 3222}],
      "other_items": [
        {"id": "wyvern-burn-salve", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["karn-apothecary"], "price": 4296},
        {"id": "ridge-tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["karn-apothecary"], "price": 5370},
        {"id": "queen-s-road-seal", "name": "Queen's Road Seal", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "varang-wing-spur", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "karn-smith", "zone": "karn", "smith": true, "sells": ["karn-greatsword", "blackland-pick", "dark-elf-rapier", "castle-halberd", "hound-mace", "basalt-axe"]},
        {"id": "karn-armorer", "zone": "karn", "sells": ["black-iron-coif", "dark-elf-cuirass", "ridge-vambraces", "houndskin-greaves", "queen-s-road-cloak"]}, {"id": "karn-general", "zone": "karn", "sells": ["blackland-draught"]},
        {"id": "karn-apothecary", "zone": "karn", "sells": ["wyvern-burn-salve", "ridge-tonic"]}
      ],
      "quests": [{"id": "seals-on-the-old-road", "giver": "karn", "needs": "queen-s-road-seal", "quantity": 3, "reward": "ridge-spear"}]
    },
    {
      "floor": 10,
      "name": "The Thousand Serpents",
      "environment": "eastern hills and a serpent castle",
      "climate": "cool, clear and breezy",
      "level": [41, 48],
      "zones": [
        {"id": "sazanka", "kind": "town", "inn_price": 1718, "about": "A tiled hill town of straight streets, timber gates and stone drains."},
        {"id": "kuroe", "kind": "village", "inn_price": 1718, "about": "A small fortified village where the castle road begins to climb."},
        {"id": "bamboo-hills", "kind": "field", "terrain": "forest", "level": [41, 44], "about": "Dense bamboo turns every path into a green corridor."},
        {"id": "stone-terraces", "kind": "field", "level": [42, 45], "about": "Dry stepped fields overlook long stairways and retaining walls."},
        {"id": "serpent-road", "kind": "field", "terrain": "mountain", "level": [43, 46], "about": "A paved road coils around the mountain in narrow exposed turns."},
        {"id": "red-gate-pass", "kind": "field", "terrain": "mountain", "level": [44, 47], "about": "A high gate and switchback path watched from stone ledges."},
        {"id": "ronin-shrine", "kind": "field", "terrain": "dungeon", "level": [45, 48], "about": "An abandoned hill shrine with training courts and low timber halls."},
        {"id": "hidden-forge", "kind": "field", "terrain": "hidden", "hidden": true, "level": [46, 48], "about": "A small smithy concealed behind a waterfall and a split rock door."},
        {"id": "thousand-snake-castle", "kind": "labyrinth", "level": [47, 48], "about": "A many-courted castle full of serpent carvings, stairs and narrow galleries."},
        {"id": "serpent-banner-hall", "kind": "boss", "level": [48, 48], "about": "A long polished hall beneath hanging banners, with no cover between the pillars."}
      ],
      "creatures": [
        {"id": "bamboo-viper", "level": 41, "body": "serpent", "tags": ["serpent", "ambusher"], "doctrine": "cautious", "weapon": ["bite", "tail"], "zones": ["ronin-shrine"], "drops": {"castle-rivet": 650}},
        {
          "id": "castle-ashigaru", "level": 42, "body": "humanoid", "tags": ["humanoid", "guardian"], "doctrine": "guard-when-low", "weapon": ["sword"], "wears": ["hill-traveler-greaves"], "zones": ["stone-terraces", "red-gate-pass"],
          "drops": {"white-coil-fang": 650, "samurai-mask-shard": 250}
        },
        {"id": "castle-constrictor", "level": 46, "body": "serpent", "tags": ["serpent", "bruiser"], "doctrine": "bold", "weapon": ["bite", "tail"], "zones": ["ronin-shrine"], "drops": {"castle-rivet": 650}},
        {
          "id": "green-scale-snakefolk", "name": "Green-Scale Snakefolk", "level": 41, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["sazanka-headguard"],
          "zones": ["bamboo-hills", "serpent-road"], "drops": {"green-scale-plate": 650}
        },
        {"id": "hill-boar", "level": 42, "body": "tusker", "tags": ["tusker", "bruiser"], "doctrine": "bold", "weapon": ["tusk"], "zones": ["thousand-snake-castle"], "drops": {"samurai-mask-shard": 650}},
        {
          "id": "iron-mask-samurai", "name": "Iron-Mask Samurai", "level": 47, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["sword"], "wears": ["sazanka-headguard"],
          "zones": ["stone-terraces", "red-gate-pass"], "drops": {"white-coil-fang": 450, "razorback-tusk": 250}
        },
        {"id": "razorback-boar", "level": 45, "body": "tusker", "tags": ["tusker", "bruiser"], "doctrine": "bold", "weapon": ["tusk"], "zones": ["thousand-snake-castle"], "drops": {"samurai-mask-shard": 650}},
        {
          "id": "red-ring-serpent", "name": "Red-Ring Serpent", "level": 44, "body": "serpent", "tags": ["serpent", "packhunter"], "doctrine": "wolf-pack", "weapon": ["bite", "tail"], "zones": ["ronin-shrine"],
          "drops": {"castle-rivet": 650}
        },
        {
          "id": "serpent-castle-duelist", "level": 45, "body": "humanoid", "tags": ["humanoid", "skirmisher"], "doctrine": "cautious", "weapon": ["sword"], "wears": ["white-coil-cloak"], "zones": ["stone-terraces", "red-gate-pass"],
          "drops": {"white-coil-fang": 650, "bamboo-viper-venom": 250}
        },
        {
          "id": "snakefolk-spearman", "level": 43, "body": "humanoid", "tags": ["humanoid", "guardian"], "doctrine": "guard-when-low", "weapon": ["sword"], "wears": ["serpent-scale-do"], "zones": ["bamboo-hills", "serpent-road"],
          "drops": {"green-scale-plate": 650, "white-coil-fang": 500}
        },
        {
          "id": "white-coil-general", "name": "White-Coil General", "level": 48, "body": "humanoid", "tags": ["humanoid", "fieldboss"], "doctrine": "bold", "weapon": ["sword"], "wears": ["serpent-scale-do"], "zones": ["hidden-forge"],
          "drops": {"green-scale-plate": 650, "white-coil-crest": 1000}
        },
        {
          "id": "white-coil-sentinel", "name": "White-Coil Sentinel", "level": 47, "body": "humanoid", "tags": ["humanoid", "elite"], "doctrine": "captain", "weapon": ["sword"], "wears": ["castle-kote"],
          "zones": ["bamboo-hills", "serpent-road"], "drops": {"green-scale-plate": 450, "castle-rivet": 500}
        }
      ],
      "field_boss": ["white-coil-general"],
      "boss": {
        "id": "kagachi-the-samurai-lord", "name": "Kagachi The Samurai Lord", "body": "humanoid", "room": "serpent-banner-hall", "reward": "kagachi-katana", "sentinel": "green-scale-snakefolk",
        "phases": [{"below": 1000, "pattern": "Opening Measure (Kagachi The Samurai Lord)"}, {"below": 600, "pattern": "Broken Rhythm (Kagachi The Samurai Lord)"}, {"below": 300, "pattern": "Last Gate (Kagachi The Samurai Lord)"}],
        "false_story": ["False Pattern (Kagachi The Samurai Lord)"], "breakable": [{"part": "right-arm", "drop": "kagachi-serpent-crest"}]
      },
      "materials": [
        {"id": "green-scale-plate", "name": "Green-Scale Plate", "rarity": "common", "from": ["green-scale-snakefolk", "snakefolk-spearman", "white-coil-general", "white-coil-sentinel"]},
        {"id": "white-coil-fang", "name": "White-Coil Fang", "rarity": "common", "from": ["castle-ashigaru", "iron-mask-samurai", "serpent-castle-duelist", "snakefolk-spearman"]},
        {"id": "castle-rivet", "rarity": "common", "from": ["bamboo-viper", "castle-constrictor", "red-ring-serpent", "white-coil-sentinel"]},
        {"id": "samurai-mask-shard", "rarity": "uncommon", "from": ["castle-ashigaru", "hill-boar", "razorback-boar"]}, {"id": "bamboo-viper-venom", "rarity": "uncommon", "from": ["serpent-castle-duelist"]},
        {"id": "razorback-tusk", "rarity": "uncommon", "from": ["iron-mask-samurai"]}, {"id": "white-coil-crest", "name": "White-Coil Crest", "rarity": "rare", "from": ["white-coil-general"]}
      ],
      "weapons": [
        {"id": "sazanka-rapier", "rarity": "common", "type": "rapier", "source": "shop", "price": 10308}, {"id": "kuroe-spear", "rarity": "common", "type": "spear", "source": "shop", "price": 10823},
        {"id": "serpent-guard-mace", "name": "Serpent-Guard Mace", "rarity": "common", "type": "mace", "source": "shop", "price": 11339},
        {"id": "red-gate-halberd", "name": "Red-Gate Halberd", "rarity": "common", "type": "halberd", "source": "shop", "price": 11854},
        {"id": "hidden-forge-katana", "rarity": "uncommon", "type": "katana", "source": "shop", "price": 12370},
        {"id": "iron-mask-katana", "name": "Iron-Mask Katana", "rarity": "uncommon", "type": "katana", "source": "shop", "price": 12885},
        {"id": "white-coil-nodachi", "name": "White-Coil Nodachi", "rarity": "rare", "type": "greatsword", "source": "quest"}, {"id": "kagachi-katana", "rarity": "epic", "type": "katana", "source": "boss-reward"}
      ],
      "armor": [
        {"id": "sazanka-headguard", "rarity": "common", "slot": "head", "source": "shop", "price": 33947}, {"id": "serpent-scale-do", "rarity": "common", "slot": "torso", "source": "shop", "price": 38126},
        {"id": "castle-kote", "rarity": "uncommon", "slot": "arms", "source": "shop", "price": 42304}, {"id": "hill-traveler-greaves", "rarity": "uncommon", "slot": "legs", "source": "shop", "price": 46482},
        {"id": "white-coil-cloak", "name": "White-Coil Cloak", "rarity": "uncommon", "slot": "torso", "source": "shop", "price": 50660}
      ],
      "consumables": [{"id": "eastern-draught", "rarity": "common", "heals": 440, "price": 5154}],
      "other_items": [
        {"id": "viper-antidote", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["sazanka-apothecary"], "price": 6872},
        {"id": "steady-hand-tonic", "name": "Steady-Hand Tonic", "rarity": "uncommon", "what": "sold as a remedy; does nothing when used yet", "sold_by": ["sazanka-apothecary"], "price": 8590},
        {"id": "hidden-forge-seal", "rarity": "uncommon", "what": "a quest token the first pack named; nothing gives or asks for it"},
        {"id": "kagachi-serpent-crest", "rarity": "epic", "what": "what breaking the boss's part yields; a material nothing asks for yet"}
      ],
      "vendors": [
        {"id": "sazanka-smith", "zone": "sazanka", "smith": true, "sells": ["sazanka-rapier", "kuroe-spear", "serpent-guard-mace", "red-gate-halberd", "hidden-forge-katana", "iron-mask-katana"]},
        {"id": "sazanka-armorer", "zone": "sazanka", "sells": ["sazanka-headguard", "serpent-scale-do", "castle-kote", "hill-traveler-greaves", "white-coil-cloak"]},
        {"id": "sazanka-general", "zone": "sazanka", "sells": ["eastern-draught"]}, {"id": "sazanka-apothecary", "zone": "sazanka", "sells": ["viper-antidote", "steady-hand-tonic"]}
      ],
      "quests": [{"id": "seal-of-the-hidden-forge", "giver": "sazanka", "needs": "hidden-forge-seal", "quantity": 1, "reward": "white-coil-nodachi"}]
    }
  ]
}
```

## 6. What to write

**Delivered already, and not to be written again** (§5 lists every card of them):

| Part of the last request | What it gave |
|---|---|
| `shared-rules` | 13 scales, 29 conditions, 3 habits, 91 traits, 16 backgrounds, 14 pastimes |
| `shared-larder` | 17 staples, 14 plain dishes, 13 plain drinks, 22 furnishings, the recipes for the five parts and the furnishings, six books sold everywhere, five feast days |
| `shared-cast` | 35 cast sheets |
| `floor-01` | the life of floor 1: 10 materials, 8 keys, 12 ingredients, 16 fish, 4 waters, 14 dishes, 6 drinks, 3 towns, 14 made pieces of gear, 2 rods, 3 furnishings, their recipes, 10 books, 8 chests, 10 dwellings, 2 vistas, 3 errands |

**Asked for now.** Parts, in this order: the three shared parts, then for each floor
from 1 to 10 its `-bestiary` part and then its own. One part per message is fine.

**Two kinds of part.** The cards of a `-bestiary` part and of `shared-techniques` are
in the **first pack's kinds** (`monster`, `boss`, `move`, `body-plan`, `status`).
Every other part is in the **second pack's kinds and the new ones**. The two are
checked by different rules and must never be mixed in one object.

### `shared-shelf`

The apothecary, the pack, and room to keep things. Not tied to a floor.

| Card | How many | Notes |
|---|---|---|
| `remedy` | 14 to 18 | at least one plain one of each of the nine kinds, and a better (`uncommon`) one of `slow-draught`, `bandage`, `antidote`, `tonic` and `nerve-draught`. None asks for a key. Write the plain bandage and tonic under the ids the fight already has: `bandage`, `quickening-tonic`. **Do not write `herbal-draught` or `strong-draught`**: they exist and are the plain and the better quick draught |
| `field-tool` | 6 to 8 | the plain one of each kind under the fight's ids (`smoke-pot`, `weighted-net`, `fire-flask`, `venom-phial`) and a better one of two or three |
| `ingredient` | 8 to 12 | what an apothecary's counter sells everywhere (`from.how` = `shop`, `from.id` = null): lamp oil, pitch, beeswax, lint, spirit of wine, sulphur, charcoal, willow bark, dried poppy heads… |
| `condition` | 8 to 10 | `draught-sick`; what a salve, a poultice and a sleeping draught leave; a tonic's fall; what a nerve draught leaves; going without the sleeping draught; and whatever else your remedies' `leaves` name |
| `habit` | 1 | `sleeping-draught` |
| `pack` | 4 or 5 | rising in places and belt, from a satchel anyone can sew to the best a tailor makes without a key |
| `furnishing` | 4 to 6 | things that **hold**: a peg rail, a tool rack, a larder shelf, a strongbox, an herb-drying rack. (The four shelves and chests of §5 hold things too; the game says how much) |
| `recipe` | 8 to 11 | one for each pack and each furnishing above |
| `book` | 3 or 4 | sold everywhere: an apothecary's primer (the plain remedies), a book of field tools, a book of packs and bags, and the furnishings above in one of them or in a fourth |

### `shared-builds`

Skills, their build nodes, and what the second pack left out of people.

| Card | How many | Notes |
|---|---|---|
| `skill` | 27 to 30 | **15 weapon skills**, one per weapon type of §5, id the type's id (`unarmed` is Martial Arts, `taught_by` the second floor's errand `the-rock-that-would-not-break`, which floor 2 writes; `katana` `opens_from` `curved-sword` at rank 4). **9 support skills, with these ids**: `hiding` (person stat `notice`), `acrobatics` (build node), `shield` (build nodes), `light-armor` and `heavy-armor` (a build node each: what a coat costs someone untrained in it), `first-aid` (verb `treat`), `battle-healing` (`hp-recovery` and a build node), `extended-weight` (`carry`), `bargaining` (`haggle`). **3 to 6 more support skills of your own**, each one of the three things a support skill can be, each with a `reader`. `searching`, `fishing` and the crafts exist |
| `node` | 16 to 20 | every skill whose `is` is `build-node` has two nodes, opening at ranks 2 and 4; a few made things of §5's floor 1 may grant one (`from.gear`). No node is a plain bonus: each says what its holder gives up |
| `trait` | 12 to 16 | a gift and its flaw for **holding drink** (`alcohol-tolerance`) and a pair for **taking to it** (`habit-gain:alcohol`); **4 lifestyle traits from what happened** to someone: `scarred`, `survivor`, `oathkeeper`, `oathbreaker`; **5 to 7 new fears**, each with `feared` filled in from creature tags and grounds (of spiders, of snakes, of the dead, of fire, of crowds, of being alone in the wild…). The five fears of §5 are not written again |
| `liking` | 16 to 22 | every pastime of §5 is liked by at least one end of one temperament axis, and every end of every axis likes at least one pastime |
| `cast-member` | 5 | the Legend Braves, who logged in with the smith `nezha` (§5): Orlando, Beowulf, Cuchulainn, Gilgamesh, Enkidu. Tier `extended`, budget 30, friends each other and `nezha`. No one's role is a crime |

### `shared-techniques`

In the first pack's kinds: `move` cards only, `user` the weapon type.

| Weapon type | Named now | Write |
|---|---|---|
| `curved-sword` `greataxe` `greatsword` `halberd` `hand-axe` `katana` `mace` `rapier` `staff` `sword` `war-pick` | 5 each (four skills and a feint) | 7 each: to three at each rank, two ordinary and one rare |
| `hammer`, `spear` | 2 each | 10 each |
| `knife` | 3 | 9 |
| `unarmed` | 0 | 10, all of them taught: Martial Arts has no ordinary techniques |

116 moves in all, and fifteen ultimates after them (below): 131. For every one say its rank by `min_proficiency` (§4). Mark a
technique **rare** by ending its `description` with the word "Rare." (the shape has
no field for it); every rare technique must be taught by exactly one `manual` of a
floor part or one errand. Give every technique tells. Within a rank, make the three
different in what they are *for*. Write look-alike pairs within and across types.

Beyond those, write **one ultimate for each of the fifteen weapon types** (15 moves):
the technique a master is known by. It opens at Master (`min_proficiency` 850) and is
always rare, taught by one manual or one errand of floors 7 to 10. It is paid for with
what a fight builds and not with breath alone, can be used once or twice in a fight,
takes long enough to begin that it can be read and punished, and leaves its user open
afterwards; it should end a fight it is used well in and lose one it is used badly in.
Mark it by ending its `description` with the word "Ultimate." in place of "Rare.".
The tree already has an earlier, lesser ultimate for each type, opened around Adept;
yours must not be the same move made bigger. Give each a name, a tell that is
unmistakable, and a look-alike among that type's ordinary techniques.

### `floor-01-bestiary` and `floor-01`

Floor 1 is built, tuned by hand and has its life. Write **only what it lacks**.

`floor-01-bestiary` (first pack's kinds):

| Card | How many | Notes |
|---|---|---|
| `boss` | exactly 1 | the first floor's **field boss**, new: a kobold warband's captain holding the Town Watch Beat, the labyrinth's first level. Two phases, a false story, one part worth breaking. `room` is `town-watch-beat`; `reward` is the trophy key `floor-01` writes for it. It is a party's fight, not a raid's |
| `monster` | 0 to 2 | a creature the new levels need, if the kobolds of §5 cannot fill them |
| `move` | 6 to 10 | theirs |

Do not rewrite Illfang or any creature of floor 1.

`floor-01`:

| Card | How many | Notes |
|---|---|---|
| `zone-ground` | 12 | one for every zone of floor 1 in §5 |
| `level` | exactly 8 | the first four **take the ids of the four labyrinth zones** in §5, in their order; four new ones go deeper, to Illfang's Chamber. The field boss holds `town-watch-beat`, which is order 1, so on this floor it is order 2 (`kobold-warrens`) that is `barred_by` it |
| `encounter` | 6 to 8 | rooms, on at least five different levels |
| `trap` | 4 to 6 | on stairs and in rooms |
| `kit` | 3 or 4 | for the kobolds of §5 as elites: the Ruin Kobold Sentinel is in no wandering group and is waiting for one |
| `market` | 3 | Town of Beginnings, Horunka, Tolbana |
| `manual` | 2 or 3 | rare techniques of Journeyman rank |
| `ingredient` | 3 to 5 | herbs and the like for this floor's remedies, foraged |
| `remedy` | 4 to 6 | the floor's own: two or three plain ones from its herbs; two rare, each asking one of the floor's keys of §5 |
| `field-tool` | 1 or 2 | one of them rare |
| `key` | exactly 2 | the field boss's trophy, which is its `reward` (`from.how` = `drop`, chance 1000); and what its broken part yields (`boss-part`). Each wanted by one of your rare remedies or field tools, or by `tempering` |
| `chest` | 3 or 4 | on the new levels and in rooms; every manual is in one |
| `book` | exactly 2 | a shop book for this floor's plain remedies and field tool, sold by `horunka-potions`; a chest book for its rare ones |

### Floors 2 to 10: `floor-NN-bestiary`, then `floor-NN`

The same two parts for each floor, written in full.

**`floor-NN-bestiary`** (first pack's kinds). A rewrite: **every id, name, level and
body of §5 is kept**, and everything else about the creature is yours.

| Card | How many | Notes |
|---|---|---|
| `monster` | exactly 11 | the floor's eleven ordinary creatures of §5, same ids. `zones` as §5 has them (a creature with none is placed by your rooms). **`drops` is always `[]`** and every `breakable.drop` is `null`: what a creature leaves is said by the `material`, `key` and `ingredient` cards of `floor-NN` |
| `boss` | exactly 2 | **the field boss** of §5, same id, written as a boss: two phases, a false story, one part worth breaking, `room` the zone §5 lists it in, `reward` the trophy §5 lists for it. And **the floor boss**, same id: three phases with names of their own, a false story, a part worth breaking (keep §5's part unless the body is wrong for it), `reward` and `room` as in §5 |
| `move` | 28 to 40 | every technique these thirteen use. **New ids, each beginning with its creature's or its family's name.** No creature may use a technique of another family. Each ordinary creature has at least two of its own; each boss six to nine, the false story's look-alikes among them |
| `body-plan` | 0 to 2 | only where §5's body is wrong for the creature: a boss called a cube, a wyrm or a hippocampus should not be fighting in a giant's or a bird's body |
| `status` | 0 to 2 | only if nothing in §5 will do |

**`floor-NN`**. Everything floor 1 has in §5, amended by what floor 1 taught, and the
kinds the climb needs.

| Card | How many per floor | Notes |
|---|---|---|
| `floor-life` | exactly 1 | weather, the scarce stock if any, tempering keys |
| `zone-ground` | 10 | one for every zone of the floor in §5 |
| `material` | 8 to 12 | **every** bulk material of the floor in §5, under its id, with its stock, its worth and who leaves it now; and new ones, so that each creature leaves what it is made of and **all five stocks have a source**. If one stock has none, `floor-life.scarce` names it and one `material` of it is `sold_by` a shop of the floor. Keep the item an existing quest of §5 asks for obtainable |
| `key` | 9 to 11 | the boss's part and the field boss's trophy of §5, **under their ids**; one from the field boss's own broken part; one from a named fish; one found in the hidden place; the rest from creatures. At least five with a harvest condition. Every one wanted by a recipe, a remedy or a tempering |
| `ingredient` | 12 to 16 | meat from three or four creature families (`drop`), five or six foraged things (`forage`), two baits, three or four **herbs** your remedies use |
| `fish` | 12 to 16 | 2 poor, 4 or 5 common, 3 or 4 uncommon, 2 or 3 rare, 1 or 2 named (`epic`) |
| `water` | 3 or 4 | in zones of §5; exactly one hidden; each large one with a named fish. A dry floor has cisterns, wells, a tarn |
| `dish` | 12 to 15 | the house dishes; fish dishes at three levels; a dish for each meat; a soup or broth; something sweet; one feast dish for twelve that asks for a named fish or a key; one attempt at the food of home using this floor's things |
| `drink` | 5 to 8 | the house drinks; one or two the floor is known for; two for those who do not drink |
| `remedy` | 6 to 8 | **the floor's plain draught of §5 under its id** (`quick-draught`, heals and price as §5); **the two things §5 marks "sold as a remedy; does nothing when used yet", under their ids**, as whatever their names say they are; one or two more plain ones; **two or three rare**, each asking one key of the floor |
| `field-tool` | 1 to 3 | at least one that this floor's creatures make worth carrying |
| `town` | one for each town and village | its tavern, what the tavern is known for, whether it has a bathhouse, a brewhouse, a market day |
| `market` | one for each town and village | what it starts with, and what it never has |
| `gear` | 14 to 19 | **one uncommon weapon for every weapon type the floor's shops do not sell** (§2: seven or eight of them, nine on floor 10); 5 to 8 rare pieces across at least three crafts, armor among them; 2 epic |
| `tool` | 2 or 3 | fishing rods in rising tiers; the first is uncommon and its recipe is in a shop book; the best asks for a key. Floor 4 adds one `boat` (rare). Floor 5 adds one `standard` (epic; its `status` is one of §5's, or one `floor-05-bestiary` defines) |
| `furnishing` | 2 to 4 | in the floor's materials and style; at least one that holds things |
| `recipe` | 30 to 38 | **plain**: one for every shop weapon and armor piece of the floor in §5 (by id), and this floor's better haft or fittings if any; **uncommon**: one for each uncommon `gear` and the first rod; **rare** and **epic**: one for each such `gear` and `tool`; one for each furnishing |
| `book` | 10 to 12 | 3 or 4 shop books (each craft that has plain recipes here, the floor's cooking, its plain remedies); 1 quest book; 3 or 4 chest books holding the rare recipes and remedies between them; 1 boss book holding the epic ones; 1 book of facts |
| `manual` | 2 or 3 | rare techniques of the rank this floor's front has reached: Journeyman on floor 2, Adept on 3 and 4, Expert on 5 to 7, Master on 8 to 10 |
| `chest` | 8 to 10 | at least three on labyrinth levels, two held by rooms, one in the hidden place; every chest book and manual without an errand is in one; at least two hold keys |
| `dwelling` | 9 to 12 | 6 to 8 let rooms, 2 or 3 leases, at most 1 deed; at least one with a `bath`, one with a `forge`, one with a `kitchen` and `cellar`, one with a `shopfront`; one nearly free and poor; from floor 3 up, one lease fit to be a hall |
| `vista` | 1 or 2 | a place worth walking to |
| `errand` | 2 or 3 | small quests whose reward is a quest book, a manual, a staple found nowhere else, or a key. An errand may ask for the quest token §5 lists for the floor. Floor 2 has `the-rock-that-would-not-break`, the hermit's; floor 4 has the shipwright's, whose reward is the book the boat is in |
| `level` | exactly 6 | order 1 **takes the id of the floor's labyrinth zone** in §5 and is `barred_by` the field boss; five more climb to the boss room |
| `encounter` | 6 to 8 | rooms, on at least four different levels; every creature of §5 with no zone is in one |
| `trap` | 4 to 6 | on stairs and in rooms |
| `kit` | 3 or 4 | for the floor's elites |
| `quest-step` | floor 3: 9; floor 6: 4; floor 9: 6; others: 0 | floor 3: the founders' commission (3 steps) and the war's first chapter (3 steps a side, the first of each excluding the other). Floor 6: 2 steps a side. Floor 9: 3 steps a side, ending it |
| `camp` | floors 3, 6, 9: 2 each; others: 0 | one for each side |

**The ten floors.** Pointers, not a checklist. The base is in §5 and wins where they
differ.

| Floor | Draw on |
|---|---|
| 2 The Table Mountains | a town cut into the top of a mesa; cattle and oxen everywhere, so beef, milk, cream, butter and cheese are plentiful here as nowhere below; the Tremble Shortcake of Urbus, absurdly dear; a hermit in the hills who teaches fighting with the bare hand to whoever can break his rock; bull-men who fight with hammers and rings |
| 3 The Wavering Mists | forest elves and dark elves at war, their camps hidden in the mist; a quest that founds a guild; a town grown through three great trees; elf cooking, better than a town's; a bath in a tent |
| 4 The Waterways | Rovia, a white city of canals where one goes by gondola or does not go; an old shipwright who builds a boat for whoever brings what it is made of; a floor that eats eel, crab and river rice |
| 5 The Dry Ruins | a town built into the ruins themselves; relics and old coin picked out of the rubble by anyone who looks; catacombs under the streets and what walks in them; flatbread, lentils, goat, date wine; a tart that makes small things easier to find; a guild's standard |
| 6 The Stone Canyons | Stachion, a town where every door and chest is a sliding puzzle and people are proud of it; quarries; a floor in five parts round a five-sided tower; the boss a great cube that is solved as much as fought. The war's middle chapter passes through, on a floor with no elves |
| 7 The Warm Coast | two roads from the hub to the labyrinth town, one short and dangerous, one long and easy; the easy one runs through Volupta, a town of gaming tables, a beach and a pit where beasts are set to fight and people bet. Fish, fruit, spirits |
| 8 The Giant Trees | towns in the branches, rope bridges, a flooded forest floor far below; nuts, grubs, fruit, tree-ape. The source says little: choose plainly |
| 9 The Black Highlands | the dark elves' own country and their castle, where the war ends; cold, wind, black rock; mutton, oats, smoked things, strong drink. The source says little else |
| 10 The Thousand Serpents | an eastern cast to everything: tiled roofs, terraces, bamboo; the Castle of a Thousand Snakes and its armored guards; the first katanas. The one floor where the food of home is nearly possible: rice, soy, pickles, tea |

### What makes a card good

The first pack was correct and dull: 108 of its 122 creatures shared one sentence with
the nouns changed, all nine bosses named their phases "Opening Measure", "Broken
Rhythm" and "Last Gate", a hornet fought with a bull-man's shoulder check, and a wasp
dropped ox horn. That is what the rewrites replace, and it will be rejected here.

- **A description is true of one card.** If a sentence would still be true with another
  card's name in it, it is not a description. "A hearty stew popular on Floor 3" fails.
  "Venison and chestnut, thickened with the acorn flour the forest elves grind" passes.
  The checker compares every text field against every other and refuses near-copies.
- **A floor tastes of itself.** The canal floor eats eel, crab and river rice; the dry
  ruins eat flatbread, lentils and goat. Nothing appears on two floors unless trade
  explains it. The same goes for remedies, traps and rooms: the mesa's hazards are
  wind and drop, the canal's are water and what is in it.
- **Keys cost something.** Read the creature's body plan and how you rewrote it before
  writing a harvest condition. Sparing the head of a thing that bites is a cost.
  Severing the tail of a thing that never turns its back is a cost. "Intact body" on a
  creature killed by wounding its body is impossible: do not write it.
- **The economy closes.** Every key is asked for. Every recipe is in exactly one book.
  Every book and manual has a source. Every ingredient is in at least one dish, drink
  or remedy; every fish in at least one water and (except the poorest) one dish. Every
  made thing has exactly one recipe. Every stock has a source. Every shop weapon and
  armor piece has a plain recipe. Every weapon type has a weapon. Every rare technique
  is taught once.
- **Crafts need each other.** On every floor, some smith's recipes need a carpenter's
  `haft` or a tailor's `grip`; some tailor's need `fittings`; a brewer needs a `cask`;
  an apothecary needs a smith for a flask and a tailor for a net.
- **Places are choices.** Each dwelling has a reason to want it and a reason not to:
  the bath and the long walk; the forge and the noise; the view and the stairs; cheap
  and cold. Two rooms that differ only in rent are one room.
- **No two creatures fight alike.** Vary doctrine, group size, how they open, what
  they do when losing, which part matters. A creature's `tell` is one sentence a
  veteran would tell a newcomer, and it must be true of the card. Families (a beast, a
  tribe, something of the environment) share a look and a move or two, not a script.
- **A boss is three fights and a lie.** Each phase changes what the raid must do, not
  how hard it is hit. The false story is plausible: it names a pattern that would fit
  the creature, and its moves share their first cues with real ones.
- **A level is worth a chart.** Something on it is worth knowing before going: a stair
  that hides, a room that seals, a trap, a chest, the one place a key is found.
- **A remedy is a choice of belt.** If the best belt is the same on every floor, the
  shelf failed. This floor's venom, this floor's cold, this floor's long fights.
- **A market is a reason to carry.** Say what a town has too much of and what it
  never has.
- **A skill names its reader.** A support skill says exactly what in the game it
  changes. "Better in fights" fails.
- **Books have titles someone would give a book**: "Kobold Ironwork", "Lake and Pan",
  "The Cellarman's Hand", "A Forester's Table". Not "Floor 3 Smithing Recipes".
- **Named fish are legends.** A name, a water, what anglers say about it.
- **Nothing declares an outcome.** No card says who a person is or what will happen:
  no "the traitor's blade", no room "where the guild will fall".

## 7. Output format

- Write **one JSON object per part**, in a fenced `json` block:
  `{"part": "<name>", "cards": [ ... ]}`. Order: `shared-shelf`, `shared-builds`,
  `shared-techniques`, then `floor-01-bestiary`, `floor-01`, `floor-02-bestiary`,
  `floor-02`, and so on to `floor-10`. If a part is too long for one message, stop at
  the end of a card, close the JSON properly, and continue in the next message with a
  **new object with the same `part`** and the remaining cards.
- Every card is an object with `"card": "<kind>"` and exactly the fields of that kind.
  **Every field is required**; where a shape allows `null` or a list, write `null` or
  `[]`. No comments, no trailing commas, no extra fields, no `...`.
- **Ids** are lowercase words joined by hyphens, unique within their kind across the
  whole pack and against §5, except where §6 says a card takes an existing id. Refer
  to things only by id. A cue id used in a `tell` is defined by using it; begin every
  new cue id with its creature's or weapon type's name.
- After each part, outside the JSON, add one line counting cards by kind. Nothing else:
  no commentary, no design notes.
- Before sending a part, check:
  - every id you refer to is defined in this part, an earlier part, or §5 (a manual may
    name a technique of `shared-techniques`; a kit a move of its floor's bestiary part);
  - every number is on its scale and every list in §3 is used exactly;
  - the tier rule holds for every recipe, remedy, field tool and tool;
  - all five stocks have a source on the floor, or `scarce` and a shop say otherwise;
  - every shop weapon and armor piece of the floor has a plain recipe in a shop book,
    and every weapon type the shops lack has an uncommon made weapon;
  - the first rod's recipe is in a shop book;
  - a catch table's weights add to 1000, and a weather table's too;
  - levels are numbered 1 to 6 (8 on floor 1) with rising bands and stairs, order 1
    takes the labyrinth's id and names the field boss;
  - every boss phase uses only moves its creature has; every false story's moves are
    look-alikes of real ones; every `disables` names a move the creature has;
  - no `monster` has drops, and every creature of the floor leaves something by a
    `material`, `key` or `ingredient` card;
  - every rare technique your manuals teach is of the right rank and taught nowhere
    else; every cast sheet adds up to its budget.

### Shapes

Written as types for precision; your output is JSON. `A | B` means one of; `T[]` a
list; `T | null` may be null. Comments are notes to you, not part of the output.

```ts
type Modifier = { stat: string /* a person stat from §3 */, kind: "flat" | "scale", amount: number, per_level: boolean /* multiply by the trait's level, the condition's grade or the skill's rank */ };
type Source   = { how: "drop" | "forage" | "shop" | "fish" | "find" | "boss-part" | "quest" | "chest", id: string | null /* creature, zone, vendor or camp, water, boss or field boss, errand or quest-step, chest; null for what every such shop sells */ };
type Fuel     = { stock: string, amount: number };
type Need     = { id: string, qty: number };
type Mix      = { id: string | null /* a fish, ingredient or key id */, group: string | null /* or any of a food group */, qty: number };
type Making   = { craft: string, station: string, difficulty: number, minutes: number, makes_qty: number, ingredients: Mix[], fuel: Fuel[], parts: Need[], keys: Need[] };

// ---- people (shared-builds, shared-shelf)
type Condition = { card: "condition", id: string, name: string, slot: string | null, describe: string, lasts_minutes: number,
                   graded: boolean /* true if its strength follows the grade of what caused it */, modifiers: Modifier[],
                   in_a_fight: string | null /* one sentence on what it does to someone who fights in this state; null if nothing */,
                   then: string | null /* condition id it becomes when it ends */ };
type Habit = { card: "habit", id: string, name: string, describe: string, gain_per_use: number /* 0-1000 scale */, fade_per_day: number,
               tolerance_at: number, dependence_at: number, without: string /* condition id when dependent and going without */, dry_days_to_clear: number };
type Trait = { card: "trait", id: string, family: "gift" | "flaw" | "fear" | "lifestyle",
               name: string, low: null, levels: string[] /* five names, I to V; the same word five times if the level is only a numeral */,
               weight: number /* 0 for lifestyle */, describe: string /* what it is like to be that person, one sentence */, modifiers: Modifier[],
               opposite: string | null /* trait id it cannot be held with */,
               about: string | null /* fear: what is feared, in words */,
               feared: { creature_tags: string[] /* from §5 */, grounds: string[] /* from §3 */ } | null /* fear only: at least one of the two lists is not empty */,
               earned_by: string | null /* lifestyle only: what must have happened, in one plain sentence with a number in it */ };
type Liking = { card: "liking", pastime: string /* §5 */, trait: string /* a temperament axis id of §5 */, end: "low" | "high", amount: number };
type CastMember = { card: "cast-member", id: string, tier: "extended", handle: string, real_name: string | null,
                    age: number, background: string /* §5 */, budget: number,
                    temperament: { axis: string, end: "low" | "high", level: number }[],
                    traits: { trait: string, level: number }[] /* levels cost 1, 3, 6, 10, 15 times the trait's weight; flaws and fears refund, to at most a third of the budget; the sheet spends its budget exactly */,
                    weapon: string /* weapon type id */, comfort_food: string,
                    friends: string[], starts: string /* state on day one, one sentence */, guessed: string[] /* fields the source does not settle */ };
type Skill = { card: "skill", id: string, name: string, kind: "weapon" | "support", weapon_type: string | null, describe: string,
               is: "weapon" | "person-stat" | "build-node" | "verb",
               reader: string /* one sentence naming exactly what in the game it changes */,
               modifiers: Modifier[] /* per rank; [] unless `is` is person-stat */, verb: string | null /* from §3, when `is` is verb */,
               taught_by: string | null /* an errand id, if it cannot simply be slotted */, opens_from: { skill: string, rank: number } | null };
type Node = { card: "node", id: string, name: string, describe: string /* what its holder now does differently in a fight, one sentence */, levels: number,
              from: { skill: string | null, rank: number | null, gear: string | null } /* a skill and the rank at which it opens, or a made thing */,
              grants: string[] /* technique ids it adds; usually [] */,
              tunes: { tag: string /* technique tag from §3 */, power: number, accuracy: number, startup: number, guard: number, evasion: number, toll: number, per_level: boolean, when: string | null /* a condition in plain words, or null */ }[],
              gives_up: string /* what holding it costs, one sentence */ };

// ---- the shelf (shared-shelf and floors)
type Remedy = { card: "remedy", id: string, name: string, floor: number | null, rarity: string, kind: string /* remedy kind */, describe: string,
                heals: number | null /* draughts only */, over_ticks: number | null /* slow draught only */,
                treats: string | null /* a battle status of §5 it ends */, gives: string | null /* a battle status it puts on the user */, lasts_ticks: number | null,
                leaves: string | null /* a condition id: its cost, or for salve, poultice and sleeping draught the whole of what it does */,
                habit: string | null, price: number | null, sold_by: string[] /* vendor ids; [] if none */, making: Making };
type FieldTool = { card: "field-tool", id: string, name: string, floor: number | null, rarity: string, kind: string /* field tool kind */, describe: string,
                   puts: string /* the battle status of §5 it puts on what it catches */, lasts_ticks: number, price: number | null, sold_by: string[], making: Making };
type Pack = { card: "pack", id: string, name: string, floor: number | null, rarity: string, places: number, belt: number, describe: string };

// ---- larder
type Ingredient = { card: "ingredient", id: string, name: string, floor: number | null, rarity: string, group: string /* food group */,
                    from: Source, chance: number | null /* permille, for a drop */, price: number, raw_risk: string | null /* condition id if eating it raw can go wrong */, describe: string };
type Fish = { card: "fish", id: string, name: string, floor: number, rarity: string, describe: string, price: number,
              named: boolean, strength: number | null /* named only */, lore: string | null /* named only: what anglers say */ };
type Water = { card: "water", id: string, name: string, floor: number, zone: string, hidden: boolean, describe: string, stock_per_day: number /* 20-200 */,
               named_fish: string | null,
               catch: { fish: string, weight: number, min_proficiency: number, hours: [number, number] | null /* 0-23, from-to */, weather: string | null, bait: string | null /* ingredient id of group bait */ }[] };
type Dish = { card: "dish", id: string, name: string, floor: number | null, rarity: string, savour: string, describe: string,
              station: "kitchen" | "campfire", difficulty: number, minutes: number, servings: number, ingredients: Mix[],
              price: number | null /* what a tavern charges, if a tavern serves it */, home_food: string | null /* the dish of home it is an attempt at, if any */ };
type Drink = { card: "drink", id: string, name: string, floor: number | null, rarity: string, kind: string /* drink kind */,
               strength: number, describe: string, price: number,
               station: "kitchen" | "still" | "cellar", difficulty: number, batch_days: number /* 0 for what is made at once */, ages: boolean /* gains a grade if left */,
               ingredients: Mix[], needs_cask: boolean };

// ---- making
type Material = { card: "material", id: string /* an existing id of §5, or new */, name: string, floor: number, rarity: "poor" | "common" | "uncommon", stock: string, worth: number,
                  from: { creature: string, chance: number }[] /* who leaves it; [] only if it is sold */, sold_by: string | null /* a vendor id */, price: number | null };
type Key = { card: "key", id: string /* existing id if §5 has it, else new */, name: string, floor: number, rarity: "rare" | "epic", describe: string,
             from: Source, harvest: { part: string, state: string } | null, chance: number,
             wanted_for: string[] /* recipe, remedy, field-tool or tool ids, or "tempering"; at least one */ };
type Gear = { card: "gear", id: string, name: string, floor: number, rarity: "uncommon" | "rare" | "epic", describe: string,
              weapon: { type: string /* weapon type id */, power: number /* uncommon: floor+1, as the floor's shop weapons; rare +1; epic +2 */, channel: "slash" | "pierce" | "blunt", accuracy: number /* -10..10 */, penetration: number /* 0-1000 */, durability: number, encumbrance: number /* 0-12 */ } | null,
              armor: { slot: "head" | "torso" | "arms" | "legs" | "shield" | "cloak", class: "cloth" | "leather" | "hide" | "mail" | "scale" | "plate", protection: { slash: number, pierce: number, blunt: number, fire: number } /* 0-12 */, coverage: number /* permille */, encumbrance: number, durability: number } | null
              /* exactly one of weapon and armor is not null */ };
type Tool = { card: "tool", id: string, name: string, floor: number, rarity: string, kind: "rod" | "boat" | "standard", grade_shift: number /* rod: 0-2; else 0 */,
              opens: string[] /* rod: fish ids only this rod can hold; else [] */, status: string | null /* standard only: the battle status of §5 its bearer's guild fights under */, describe: string };
type Furnishing = { card: "furnishing", id: string, name: string, floor: number | null, kind: string, comfort: number, holds: number /* places; 0 for what holds nothing */, describe: string };
type Recipe = { card: "recipe", id: string, craft: string, station: string, tier: string /* rarity of what it makes */,
                makes: string /* a gear, tool, furnishing or pack id of this pack, a part id, or an existing weapon or armor id of §5 */, makes_qty: number,
                difficulty: number, minutes: number, fuel: Fuel[], parts: Need[], keys: Need[], book: string | null /* the one book that teaches it; null for a craft's own trade, a common recipe for a part that whoever has the craft knows */ };
type Book = { card: "book", id: string, title: string, floor: number | null, craft: string | null /* null for a book of facts */, describe: string,
              teaches: string[] /* recipe, dish, drink, remedy and field-tool ids, all of this book's one craft */, facts: string[] /* a book of facts: five to ten true sentences about this floor a reader learns */,
              min_proficiency: number, source: Source, copies: number | null, price: number | null };
type Manual = { card: "manual", id: string, title: string, floor: number, weapon_type: string, describe: string,
                teaches: string[] /* one to three rare technique ids of shared-techniques, of this one weapon type */, needs_rank: number,
                source: Source /* chest or quest */, copies: number };
type Chest = { card: "chest", id: string, floor: number, zone: string /* a zone of §5 or a level id */, describe: string /* where it is and why nobody has found it */, searching_min: number,
               loot: { book: string | null /* a book or manual id */, key: string | null, gear: string | null, col: number } };

// ---- places
type FloorLife = { card: "floor-life", floor: number, weather: { kind: string, weight: number }[], weather_note: string /* what the weather is like here, one sentence */,
                   scarce: string | null /* a stock no creature here leaves */, tempering_keys: string[] /* two or three key ids of this floor that tempering may ask for */ };
type ZoneGround = { card: "zone-ground", zone: string /* a zone of §5 */, ground: string[] /* one to three, from §3 */, note: string /* what about the place makes it so, one sentence */ };
type Town = { card: "town", zone: string, tavern: string /* its name */, describe: string, house_dish: string, house_drink: string,
              bathhouse_fee: number | null, has_brewhouse: boolean, kitchen_fee: number /* per hour */, market_day: number | null /* 0-6 */, grocer_lacks: string[] /* staples this town's grocer never has */ };
type Market = { card: "market", zone: string, describe: string /* what the town has too much of and what it never has, two sentences */,
                stocks: { stock: string, holds: number, rests_at: number, base: number, restock: number }[] /* all five, each once */,
                goods: { id: string /* an item of §5 or of this pack */, holds: number, rests_at: number, base: number, restock: number }[] /* four to eight */,
                never_has: string[] /* stock or item ids */ };
type Dwelling = { card: "dwelling", id: string, name: string, floor: number, zone: string, rung: "let-room" | "lease" | "deed", rent_weekly: number | null, price: number | null,
                  beds: number, comfort: number, features: string[], furnish_slots: number, describe: string, drawback: string /* the reason not to take it */ };
type Vista = { card: "vista", id: string, name: string, floor: number, zone: string, describe: string, best_at: string /* an hour or a weather */ };
type Errand = { card: "errand", id: string, name: string, floor: number, giver: string /* zone id */, summary: string, needs: Need[] /* ingredient, fish, material, key or other item ids */,
                reward: { book: string | null /* a book or manual id */, ingredient: string | null, key: string | null, col: number } };

// ---- the climb
type Level = { card: "level", id: string, name: string, floor: number, labyrinth: string /* the floor's labyrinth zone of §5 (floor 1: town-watch-beat) */, order: number,
               level_min: number, level_max: number, stair_difficulty: number /* to find the way on from here; the last level's is to find the boss room */,
               barred_by: string | null /* order 1 only (on floor 1, order 2): the field boss's id */, describe: string, ground: string[],
               encounters: { monster: string, count_min: number, count_max: number, weight: number }[] /* its wandering groups */, encounters_per_hour: number /* 1-4 */,
               holds: string /* what this level has that no other does, in a few words */ };
type Encounter = { card: "encounter", id: string, name: string, floor: number, at: string /* level id */, describe: string, ground: string[],
                   groups: { monster: string, count: number }[], elites: { monster: string, count: number, kit: string }[],
                   reinforce: { monster: string, count: number, when: string } | null, trap: string | null, holds: string | null /* chest id */,
                   bars_stair: boolean, returns_after_days: number };
type Trap = { card: "trap", id: string, name: string, floor: number, at: string /* a level id (it is on that level's stair) or an encounter id */, describe: string, difficulty: number,
              springs: { status: string | null /* battle status of §5 the party starts its next fight in */, reinforcements: boolean /* the room's reinforcements come at once */, hurts: number /* hit points lost by whoever sprang it; 0 for none */ } };
type Kit = { card: "kit", id: string, name: string, floor: number, monster: string, describe: string /* how this one fights that its kind does not, one sentence */,
             doctrine: string /* §5 */, techniques: string[] /* three to five moves of that creature, in the order it prefers them */,
             carries: string[] /* at most two field-tool or remedy ids */, calls: string | null /* what it shouts for, in words */ };
type QuestStep = { card: "quest-step", id: string, name: string, floor: number, graph: "founders-commission" | "war-in-the-mist", giver: string /* zone or camp id */, describe: string,
                   after: string | null /* the step before it, which may be on a floor below */, excludes: string | null, side: string | null,
                   needs: Need[] /* nothing, or one kind of thing */, col: number /* a fee or surety asked; 0 for none */,
                   reward: { item: string | null, col: number, admits_to: string | null /* a camp id */ } };
type Camp = { card: "camp", id: string, name: string, floor: number, side: string, reached_from: string /* a wild zone of §5 */, describe: string, searching_min: number,
              sells: string[] /* item ids of §5 or this pack */, book: string | null, key: string | null /* a key whose `from` is { how: "shop", id: this camp } */ };

// ---- the first pack's kinds: -bestiary parts and shared-techniques
type Protection = { slash: number, pierce: number, blunt: number, fire: number };
type Tell = { at: number /* ticks after the technique starts */, cue: string, looks_like: string /* a noun phrase: "the axe going up overhead" */, specificity: number /* 1-3 */ };
type MoveEffect = { effect: "apply-status", status: string, ticks: number, on_self: boolean, chance: number /* permille */ }
                | { effect: "drain", gauge: string, amount: number }
                | { effect: "push", bands: number }
                | { effect: "summon", monster: string, count: number }
                | { effect: "heal", amount: number /* permille of vitality, to the user */ };
type Move = { card: "move", id: string, name: string /* what it is when nobody knows its name: "rapid diagonal cut" */, known_as: string | null /* the name it is known by once learned: "Slant"; null for plain attacks */,
              user: string /* a weapon type id, or "natural" for a creature's own */, kind: string /* move kind */, channel: string | null,
              damage: number, accuracy: number /* -20..20 */, startup: number, active: number, recovery: number, stamina: number, cooldown: number,
              aimable: boolean /* can be placed on a chosen body part */, area: boolean, min_proficiency: number /* 0 for a creature's */, interruptible: boolean,
              effects: MoveEffect[], tells: Tell[], lookalike_of: string | null, verbs: string[] /* third person past: "raked", "hewed" */, description: string };
type Status = { card: "status", id: string, name: string, tags: string[], duration: number /* ticks */,
                modifiers: { stat: string /* fight stat from §3 */, kind: "flat" | "permille" | "stage", amount: number }[],
                damage_over_time: number /* vitality per 20 ticks; 0 for none */, control: boolean /* stops its bearer acting; needs immunity */, immunity: number, seen_as: string /* finishes "X was ___ now" */ };
type BodyPlan = { card: "body-plan", id: string, name: string, notes: string,
                  parts: { id: string, parent: string | null, weight: number /* share of blows that land here, relative */, integrity: number /* a man's torso 100, his hand 18 */,
                           tags: string[] /* body part tags from §3 */, vital_share: number /* permille of damage here that life also loses */, severable: boolean }[] };
type Monster = { card: "monster", id: string, name: string, plural: string, floor: number, zones: string[], level: number, role: string, body: string /* body plan id */, bulk: number,
                 attributes: { might: number, agility: number, endurance: number, perception: number, will: number, experience: number },
                 natural_weapons: { id: string, name: string, type: string /* a creature weapon type of §5, or a held weapon type for an armed humanoid */, power: number, channel: string, accuracy: number, penetration: number }[],
                 wears: string[] /* armor ids of §5 */, hide: Protection | null /* its own hide, if it wears nothing */, moves: string[],
                 behavior: { doctrine: string /* §5 */, boldness: number, retreat_below: number /* 0 fights to the death */, focus: string, notes: string /* what it does that the doctrine does not say */ },
                 group_min: number, group_max: number, resists: { channel: string, share: number }[], weak_to: { channel: string, share: number }[],
                 breakable: { part: string, drop: null, disables: string[] }[], drops: [] /* always empty: see §6 */,
                 col_min: number, col_max: number, world: { hp: number, attack: number, defense: number },
                 lore: string /* two sentences: what it is and what meeting one is like */, tell: string /* the thing worth being told beforehand */, verbs: string[] /* at least three */ };
type Boss = { card: "boss", id: string, title: string, floor: number, room: string, creature: Monster /* the boss as a creature; its id is the boss's own */,
              phases: { below: number /* permille of vitality; 1000 for the first */, pattern: string /* what people call it: "Axe and Buckler" */, moves: string[],
                        adds: { monster: string, count: number, per_raiders: number /* that many for every this many raiders; 0 for a fixed number */ } | null,
                        status: string | null /* an enrage */, behavior: string /* how its fighting changes */ }[],
              rumor: { phase: number /* the phase the false story is about, from 1 */, believed: string /* the pattern it names, which this boss never uses */, moves: string[] /* its own moves, each a look-alike of a real one */ },
              reward: string /* an item id of §5; for floor 1's new field boss, the trophy key floor-01 writes */, recommended_party: number /* a field boss 6-12; a floor boss 12-24 */, recommended_level: number };
```

### Example

A small slice that passes the check, to show the shapes and the level of detail, not
the quantity. Its cards are not in the game: if you want any of them, write them
yourself in full. Ids it uses and does not define (`poisoned`, `cautious`, `windwasp`,
`taurus-ringhurler`, `taurus-ironguard`, `lapis-labyrinth`, `windcut-shelf`,
`north-table`, `bullbous-bow`, `urbus`, `urbus-apothecary`, `sting-salve`,
`highland-draught`, `highland-hide`, `trembling-ox`, `rocky-cow`, `boldness`, `bath`,
`dice`) are in §5; the rest would be defined elsewhere in a real pack.

```json
{"part": "shared-shelf", "cards": [
  {"card": "condition", "id": "draught-sick", "name": "Draught-sick", "slot": null, "describe": "A quick draught is still working through them. A second one now would mostly come back up.", "lasts_minutes": 45, "graded": false,
   "modifiers": [], "in_a_fight": "A quick draught drunk in this state gives a third of what it should.", "then": null},
  {"card": "remedy", "id": "willow-bark-slow-draught", "name": "Willow-Bark Draught", "floor": null, "rarity": "common", "kind": "slow-draught", "describe": "A bitter brown decoction that does nothing for a minute and then keeps mending for the next two. Useless to someone who will be dead in thirty seconds.",
   "heals": 300, "over_ticks": 2400, "treats": null, "gives": null, "lasts_ticks": null, "leaves": null, "habit": null, "price": 70, "sold_by": [],
   "making": {"craft": "mixing", "station": "still", "difficulty": 120, "minutes": 60, "makes_qty": 3, "ingredients": [{"id": "willow-bark", "group": null, "qty": 2}, {"id": null, "group": "greens", "qty": 1}], "fuel": [], "parts": [], "keys": []}},
  {"card": "pack", "id": "field-pack", "name": "Field Pack", "floor": null, "rarity": "common", "places": 10, "belt": 3, "describe": "A hide sack on two straps with three loops sewn to the left one, where a hand finds them without looking."}
]}
```

```json
{"part": "shared-builds", "cards": [
  {"card": "skill", "id": "hiding", "name": "Hiding", "kind": "support", "weapon_type": null, "describe": "Going unseen: reading where a creature is looking, and being somewhere else.", "is": "person-stat",
   "reader": "The contest of notice when a party meets a wandering group on a road or while exploring, where the least hidden of the party counts; and getting out of a boss room one only went in to look at.",
   "modifiers": [{"stat": "notice", "kind": "scale", "amount": -60, "per_level": true}], "verb": null, "taught_by": null, "opens_from": null},
  {"card": "node", "id": "interpose", "name": "Interpose", "describe": "Steps into a blow meant for the person beside them and takes it on the shield.", "levels": 3, "from": {"skill": "shield", "rank": 2, "gear": null}, "grants": [],
   "tunes": [{"tag": "guard", "power": 0, "accuracy": 0, "startup": 0, "guard": 8, "evasion": 0, "toll": -40, "per_level": true, "when": "guarding for an ally in reach"}],
   "gives_up": "Their own blows come slower for as long as they are covering someone."},
  {"card": "liking", "pastime": "bath", "trait": "boldness", "end": "low", "amount": 40},
  {"card": "liking", "pastime": "dice", "trait": "boldness", "end": "high", "amount": 50}
]}
```

```json
{"part": "floor-02-bestiary", "cards": [
  {"card": "move", "id": "windwasp-crosswind-dart", "name": "sideways dart on the wind", "known_as": null, "user": "natural", "kind": "skill", "channel": "pierce", "damage": 1400, "accuracy": 6, "startup": 9, "active": 1, "recovery": 26,
   "stamina": 12, "cooldown": 0, "aimable": false, "area": false, "min_proficiency": 0, "interruptible": true, "effects": [{"effect": "apply-status", "status": "poisoned", "ticks": 120, "on_self": false, "chance": 350}],
   "tells": [{"at": 0, "cue": "windwasp-hangs-still", "looks_like": "the wasp hanging dead still against the wind", "specificity": 1}, {"at": 5, "cue": "windwasp-abdomen-tucks", "looks_like": "the abdomen tucking under", "specificity": 3}],
   "lookalike_of": null, "verbs": ["stung", "darted into", "jabbed"], "description": "Lets the crosswind carry it past a guard and stings on the way through."},
  {"card": "move", "id": "windwasp-drop-away", "name": "drop out of reach", "known_as": null, "user": "natural", "kind": "mobility", "channel": null, "damage": 0, "accuracy": 0, "startup": 6, "active": 1, "recovery": 14,
   "stamina": 6, "cooldown": 120, "aimable": false, "area": false, "min_proficiency": 0, "interruptible": false, "effects": [{"effect": "push", "bands": 1}],
   "tells": [{"at": 0, "cue": "windwasp-hangs-still", "looks_like": "the wasp hanging dead still against the wind", "specificity": 1}],
   "lookalike_of": "windwasp-crosswind-dart", "verbs": ["dropped away from", "fell back from", "slid off"], "description": "Folds its wings and lets the wind take it a spear's length off."},
  {"card": "monster", "id": "windwasp", "name": "Windwasp", "plural": "Windwasps", "floor": 2, "zones": ["windcut-shelf", "north-table"], "level": 10, "role": "swarm", "body": "insect", "bulk": 120,
   "attributes": {"might": 5, "agility": 15, "endurance": 4, "perception": 12, "will": 6, "experience": 10},
   "natural_weapons": [{"id": "windwasp-sting", "name": "sting", "type": "sting", "power": 4, "channel": "pierce", "accuracy": 4, "penetration": 250}], "wears": [], "hide": {"slash": 1, "pierce": 2, "blunt": 0, "fire": 0},
   "moves": ["windwasp-crosswind-dart", "windwasp-drop-away"],
   "behavior": {"doctrine": "cautious", "boldness": 400, "retreat_below": 300, "focus": "weakest", "notes": "Never holds ground. Each one stings once and drops away downwind, so a swarm arrives as a string of single stings from the same side."},
   "group_min": 3, "group_max": 6, "resists": [], "weak_to": [{"channel": "blunt", "share": 400}],
   "breakable": [{"part": "left-wing", "drop": null, "disables": ["windwasp-drop-away"]}, {"part": "right-wing", "drop": null, "disables": ["windwasp-drop-away"]}], "drops": [],
   "col_min": 80, "col_max": 130, "world": {"hp": 480, "attack": 44, "defense": 12},
   "lore": "A grey wasp the length of a forearm that lives on the wind off the mesa edges and is rarely seen to land. On the Windcut Shelf they come at a walker from upwind, one after another, and are gone before a blade is round.",
   "tell": "It hangs still before it does anything, and what follows is a sting or a retreat: stand with the wind at your back and it has to come at your face.", "verbs": ["stung", "needled", "harried"]}
]}
```

```json
{"part": "floor-02", "cards": [
  {"card": "zone-ground", "zone": "windcut-shelf", "ground": ["narrow", "heights"], "note": "A ledge two carts wide with the mesa wall on one side and four hundred feet of air on the other."},
  {"card": "material", "id": "highland-hide", "name": "Highland Hide", "floor": 2, "rarity": "common", "stock": "hide", "worth": 2, "from": [{"creature": "trembling-ox", "chance": 650}, {"creature": "rocky-cow", "chance": 550}], "sold_by": null, "price": null},
  {"card": "material", "id": "windwasp-chitin", "name": "Windwasp Chitin", "floor": 2, "rarity": "common", "stock": "bone", "worth": 2, "from": [{"creature": "windwasp", "chance": 500}], "sold_by": null, "price": null},
  {"card": "key", "id": "whole-windwasp-wing", "name": "Whole Windwasp Wing", "floor": 2, "rarity": "rare", "describe": "A wing taken off a windwasp in one piece, clear as horn and veined like a leaf. The wings are the first thing a blade finds, so nearly every one is in rags.",
   "from": {"how": "drop", "id": "windwasp"}, "harvest": {"part": "left-wing", "state": "intact"}, "chance": 90, "wanted_for": ["shelf-walkers-antidote"]},
  {"card": "ingredient", "id": "mesa-feverwort", "name": "Mesa Feverwort", "floor": 2, "rarity": "common", "group": "greens", "from": {"how": "forage", "id": "windcut-shelf"}, "chance": null, "price": 14, "raw_risk": null,
   "describe": "A grey-leaved herb that grows in cracks on the shelf where the hornets nest. Herders chew it for stings and say it works because the hornets hate the smell."},
  {"card": "remedy", "id": "sting-salve", "name": "Sting Salve", "floor": 2, "rarity": "uncommon", "kind": "antidote", "describe": "Feverwort pounded into ox tallow. Rubbed into a hornet sting it stops the arm going numb, and it is no use against anything that is not a sting.",
   "heals": null, "over_ticks": null, "treats": "poisoned", "gives": null, "lasts_ticks": null, "leaves": null, "habit": null, "price": 160, "sold_by": ["urbus-apothecary"],
   "making": {"craft": "mixing", "station": "kitchen", "difficulty": 240, "minutes": 40, "makes_qty": 2, "ingredients": [{"id": "mesa-feverwort", "group": null, "qty": 3}, {"id": "ox-tallow", "group": null, "qty": 1}], "fuel": [], "parts": [], "keys": []}},
  {"card": "remedy", "id": "shelf-walkers-antidote", "name": "Shelf-Walker's Antidote", "floor": 2, "rarity": "rare", "kind": "antidote", "describe": "A clear draught steeped over a whole wasp wing until the wing dissolves. Taken before the shelf, it meets the venom on the way in: the next sting simply does not take.",
   "heals": null, "over_ticks": null, "treats": "poisoned", "gives": null, "lasts_ticks": 1200, "leaves": "draught-sick", "habit": null, "price": null, "sold_by": [],
   "making": {"craft": "mixing", "station": "still", "difficulty": 500, "minutes": 120, "makes_qty": 2, "ingredients": [{"id": "mesa-feverwort", "group": null, "qty": 4}, {"id": "spirit-of-wine", "group": null, "qty": 1}], "fuel": [], "parts": [], "keys": [{"id": "whole-windwasp-wing", "qty": 1}]}},
  {"card": "book", "id": "what-the-herders-chew", "title": "What the Herders Chew", "floor": 2, "craft": "mixing", "describe": "An Urbus apothecary's notebook of highland cures, most of them learned by asking herders what they were chewing and why.", "teaches": ["sting-salve"], "facts": [],
   "min_proficiency": 150, "source": {"how": "shop", "id": "urbus-apothecary"}, "copies": null, "price": 520},
  {"card": "level", "id": "lapis-labyrinth", "name": "Lapis Labyrinth, the Ramp", "floor": 2, "labyrinth": "lapis-labyrinth", "order": 1, "level_min": 13, "level_max": 14, "stair_difficulty": 300, "barred_by": "bullbous-bow",
   "describe": "A single blue-veined ramp, wide enough to drive cattle up, climbing a full turn inside the mesa. It was built for something with hooves and every step is too tall.", "ground": ["open", "loose-footing"],
   "encounters": [{"monster": "taurus-ringhurler", "count_min": 1, "count_max": 2, "weight": 600}, {"monster": "windwasp", "count_min": 3, "count_max": 5, "weight": 400}], "encounters_per_hour": 2,
   "holds": "the only way in, and nowhere on it to stand out of a thrown ring"},
  {"card": "level", "id": "lapis-ringhurlers-gallery", "name": "Lapis Labyrinth, the Gallery", "floor": 2, "labyrinth": "lapis-labyrinth", "order": 2, "level_min": 13, "level_max": 15, "stair_difficulty": 360, "barred_by": null,
   "describe": "A long hall with a balcony down one side and no stair up to it that anyone has found.", "ground": ["narrow", "overlooked"],
   "encounters": [{"monster": "taurus-ironguard", "count_min": 1, "count_max": 2, "weight": 1000}], "encounters_per_hour": 1, "holds": "a strongbox, and the first room that seals behind a party"},
  {"card": "kit", "id": "balcony-thrower", "name": "Balcony Thrower", "floor": 2, "monster": "taurus-ringhurler", "describe": "Stays on the balcony and throws at whoever is furthest from a wall; it has never been seen to come down.",
   "doctrine": "cautious", "techniques": ["ringhurler-long-cast", "ringhurler-skip-ring", "ringhurler-rail-shove"], "carries": [], "calls": "the guards on the floor below, when the first thrower falls"},
  {"card": "trap", "id": "gallery-portcullis", "name": "The Gallery Portcullis", "floor": 2, "at": "the-ringhurlers-gallery", "describe": "A flagstone a third of the way down the hall sits a finger lower than its neighbours. Stepped on, it drops the gate at the door the party came in by.",
   "difficulty": 560, "springs": {"status": null, "reinforcements": true, "hurts": 0}},
  {"card": "encounter", "id": "the-ringhurlers-gallery", "name": "The Ringhurlers' Gallery", "floor": 2, "at": "lapis-ringhurlers-gallery", "describe": "Two guards hold the hall floor while two throwers work from the balcony. The ones on the balcony do not come down.",
   "ground": ["narrow", "overlooked"], "groups": [{"monster": "taurus-ironguard", "count": 2}], "elites": [{"monster": "taurus-ringhurler", "count": 2, "kit": "balcony-thrower"}],
   "reinforce": {"monster": "taurus-ironguard", "count": 2, "when": "first-elite-down"}, "trap": "gallery-portcullis", "holds": "the-gallery-strongbox", "bars_stair": true, "returns_after_days": 4},
  {"card": "manual", "id": "low-guard-high-line", "title": "Low Guard, High Line", "floor": 2, "weapon_type": "rapier", "describe": "A fencing master's notes on answering a heavy blow from underneath, written for someone who already knows why that is a bad idea.",
   "teaches": ["rapier-rising-counter"], "needs_rank": 2, "source": {"how": "chest", "id": "the-gallery-strongbox"}, "copies": 2},
  {"card": "chest", "id": "the-gallery-strongbox", "floor": 2, "zone": "lapis-ringhurlers-gallery", "describe": "Bolted under the balcony at the far end of the gallery, in the one spot the throwers cannot see and so never look at.", "searching_min": 390,
   "loot": {"book": "low-guard-high-line", "key": null, "gear": null, "col": 700}},
  {"card": "market", "zone": "urbus", "describe": "Every herder on the floor sells hide and horn here and nobody brings iron, which comes down from the labyrinth a ring at a time. Wood is carted up the mesa road and priced like it.",
   "stocks": [{"stock": "hide", "holds": 500, "rests_at": 400, "base": 5, "restock": 40}, {"stock": "bone", "holds": 400, "rests_at": 280, "base": 6, "restock": 30}, {"stock": "metal", "holds": 300, "rests_at": 60, "base": 16, "restock": 15},
               {"stock": "wood", "holds": 200, "rests_at": 50, "base": 14, "restock": 10}, {"stock": "fibre", "holds": 300, "rests_at": 150, "base": 8, "restock": 20}],
   "goods": [{"id": "highland-draught", "holds": 80, "rests_at": 60, "base": 120, "restock": 8}, {"id": "sting-salve", "holds": 40, "rests_at": 20, "base": 160, "restock": 3}, {"id": "bandage", "holds": 100, "rests_at": 70, "base": 30, "restock": 10},
             {"id": "mesa-feverwort", "holds": 60, "rests_at": 30, "base": 14, "restock": 6}],
   "never_has": ["shelf-walkers-antidote"]}
]}
```
