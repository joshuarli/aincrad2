# Graphics request: the first Aincrad webgame pack

You are producing a **finished, plug-compatible graphics pack**, not a mood board,
not a UI mockup, and not a folder of unrelated concept images.

Read this entire request before generating anything. Your final output is one ZIP file
whose directory structure, manifest, asset keys and image dimensions follow this
request exactly. A program will validate the pack and the webgame will address art by
the string keys defined here. Missing files, wrong dimensions, keys based on numeric
runtime IDs, illegible small assets, inconsistent atlases or artwork baked together so
that individual pieces cannot be replaced are failed output.

**This request is completely self-contained. Do not assume access to a source-code
repository, private files, a design document, Sword Art Online reference sheets, or any
other material. Do not ask for repository access. Everything you need to identify and
design the initial pack is specified below.**

For provenance only, this request describes the content snapshot internally known as:

```text
project: aincrad2
content snapshot: enrichment@dceb9fe064785a5f588158daef146f8ff5760954
```

That identifier is metadata, not something you need to fetch.

The pack is deliberately **Floor 1 first**. Do not attempt ten floors. Do not draw the
canon cast. Do not create Kirito, Asuna, Klein, Agil, Argo, or any other named source
character. The initial webgame uses one randomized player and needs monsters, objects,
places, status/action language and a compact dungeon kit.

---

## 1. The game

Aincrad is a browser JRPG set inside a simulated MMORPG death game. Players are trapped
in a floating castle composed of floors that are lands of their own. Dying in the game
is dying. The human-controlled player is mechanically the same kind of player as every
other simulated person.

The webgame's normal surface is mostly **text and semantic HTML**: prose, links,
character state, inventory, journal, compact actions and battle choices. It should feel
closer to a very refined classic browser RPG than to a modern MMO HUD. A part of
labyrinth exploration becomes a **small square tile-based dungeon board** inside that
textual interface.

Graphics therefore have four jobs:

1. **Recognition.** A kobold, draught, condition or route becomes faster to identify
   without replacing its text label.
2. **Character.** Monsters and signature objects should be memorable enough that a
   prose-heavy game acquires a visual identity.
3. **Place.** Small location vignettes should make Tolbana, the Hidden Hollow and the
   Burrow Depths feel unlike one another without becoming cinematic splash screens.
4. **Spatial clarity.** Dungeon cells must read immediately at 64 CSS pixels: floor,
   wall, door, stairs, water, web, chest, monster, player and knowledge/fog state.

Graphics do **not** carry authoritative gameplay information. Text and structured
state remain primary. A color-blind player or an agent with no image access must not
lose game rules because an icon contained the only clue.

Kingdom of Loathing is a useful interaction precedent only in this sense: a largely
textual web game can suddenly expose a compact tiled exploration surface and still
feel like one game. **Do not copy KoL's art, line style, compositions or assets.**

The setting is plain grounded fantasy in the general register of early Aincrad:
weapons, armor, stone roads, inns, taverns, mills, forests, fields and rough labyrinth
works. No guns, machinery, science-fiction ornament, neon magic interfaces or glossy
mobile-game fantasy. The inhabitants are present-day Japanese players trapped in the
world, but this pack deliberately avoids named canon people.

---

## 2. Visual thesis

Use one coherent visual direction across the pack:

> **An adventurer's field journal rendered as game art: confident ink contours,
> compact gouache-like color, restrained earth/mineral hues, strong silhouettes,
> grounded fantasy, and enough graphic simplification to survive browser scale.**

This is not literal parchment, sepia filtering or faux-aged UI chrome. The surrounding
web UI will be warm, editorial and restrained; the art should sit naturally beside
serif prose and plain controls.

### 2.1 Line and shape

- Use a strong dark outer contour when it improves recognition.
- Interior line work should be lighter and less dense than the silhouette.
- Slight hand-made irregularity is welcome; fuzzy uncontrolled edges are not.
- At small size, silhouette and massing beat surface detail.
- Monsters must feel physical and potentially dangerous, not toy mascots.
- Ordinary equipment should look made, used and repairable.
- Rare equipment may be more distinctive but should still look like something a
  skilled smith, tailor or carpenter could physically make.

Avoid:

- glossy icon bevels;
- 3D-render/material-library surfaces;
- photorealism;
- chibi proportions as a default;
- strict SNES-style pixel art;
- faux anime screenshots;
- ornamental frame art around every object;
- visual-effects particles used to make an otherwise generic object seem important.

### 2.2 Color

Base family:

- warm charcoal / ink;
- bone / warm off-white;
- stone gray;
- muted iron blue;
- moss and forest green;
- leather and earth brown;
- restrained rust/red for danger;
- muted amber/gold for rare or important objects.

Different locations and creatures should have distinct accents. Do **not** force every
asset through one sepia wash. Rare objects may be richer, never neon.

### 2.3 Shading

Favor compact painted value shapes over airbrushed gradients. Two or three clear value
steps read better at runtime than tiny painterly noise.

### 2.4 Camera and composition

**Entity illustrations**

- three-quarter or profile view, whichever gives the best silhouette;
- centered on a transparent background;
- enough safe margin that a card or sheet can place it without clipping;
- no scenic background except a tiny grounding shadow if essential.

**Dungeon sprites**

- orthographic square-grid presentation, not isometric diamonds;
- a slight three-quarter view of a creature is acceptable;
- feet/contact point must be unambiguous;
- consistent bottom-center anchor.

**Dungeon terrain**

- top-down square cells;
- enough side/edge value to make walls read against floors;
- no perspective that makes adjacency ambiguous.

**Location vignettes**

- wide editorial miniatures;
- a place, not a character portrait;
- should still leave the page visually quiet beside prose.

### 2.5 Never bake these into game art

- names;
- UI labels;
- generated text;
- numbers;
- HP bars;
- rarity frames;
- button chrome;
- quest markers with letters;
- long cast shadows that make atlas cropping ambiguous.

Book covers may use abstract bands, marks, line drawings and symbols but **no legible
title text**.

---

## 3. Production method

Do not generate 150 unrelated images independently and hope that they match.

### Pass A — style benchmark

Create a benchmark/contact sheet from actual candidate assets containing at minimum:

1. Frenzy Boar — animal monster.
2. Flowering Nepent — strange plant monster.
3. Ruin Kobold Sentinel — armored humanoid enemy.
4. Illfang the Kobold Lord — boss.
5. Anneal Blade — weapon.
6. Herbal Draught — consumable.
7. Coat of Midnight — armor.
8. `status/bleeding` — combat status icon.
9. `status/guarding` — combat status icon.
10. Town of Beginnings — location vignette.
11. worked-stone floor/wall/door — dungeon terrain.
12. generic player + Ruin Kobold Sentry — dungeon sprites at intended scale.

Use this to lock contour weight, color density, silhouette language and value structure.
Critique it at actual runtime size before proceeding. Include the final board as:

```text
proof/style-board.png
```

Do not wait for user approval during this task. Revise it yourself until the direction
holds together.

### Pass B — actual-size dungeon benchmark

Build a **9×7 room at exactly 64×64 runtime pixels per cell**, therefore exactly
`576×448` pixels overall, using candidate runtime assets rather than painting a fake
mockup.

It must contain:

- unknown cells;
- remembered/dim cells;
- visible floor;
- exterior walls;
- a wall corner;
- closed door;
- open door;
- stairs;
- rubble;
- chest;
- torch/sconce;
- shallow water;
- web;
- generic player;
- one ruin kobold;
- one dropped-loot marker;
- a target or selection overlay.

If this board is not instantly readable at 100% browser scale, simplify the source art.
Do not solve legibility by assuming zoom.

Final file:

```text
proof/dungeon-9x7.png
```

### Pass C — family production

Generate or paint in coherent visual families of roughly 16–36 siblings so each batch
shares the same visual reference. Useful families include:

- Floor 1 creatures;
- current items and signature crafted objects;
- location vignettes;
- UI glyphs;
- combat/world conditions;
- dungeon terrain;
- dungeon occupants.

Keep contact sheets in:

```text
proof/contact-sheets/
```

Contact sheets are QA artifacts. **Individual masters are canonical.**

### Pass D — crop, clean, downsample, validate

Every canonical asset must be its own image file. Clean alpha halos. Keep anchors
consistent. Downsample with a high-quality deterministic filter.

### Pass E — pack runtime atlases

Produce the atlases and rectangle metadata in §11. Individual masters remain in the
ZIP so any asset can be replaced later without regenerating a giant sheet.

---

## 4. Asset identity

The game's simulation uses dense numeric content IDs internally. **Never use those
numbers in art keys.** They may change when content is rebuilt.

Presentation keys are stable strings. Use:

```text
<kind>/<slug>/<role>
```

or, for global families:

```text
ui/<slug>
status/<slug>
condition/<slug>
dungeon/<slug>
fallback/<slug>
```

Examples:

```text
monster/frenzy-boar/illustration
monster/frenzy-boar/dungeon-sprite
item/herbal-draught/illustration
gear/amber-set-rapier/illustration
location/tolbana/vignette
status/bleeding
condition/well-fed
ui/hunt
dungeon/floor-worked-stone-01
```

Slugs are lowercase ASCII words separated by hyphens.

**This prompt is the authority for keys and content.** There is no external
"repository wins" rule.

---

# 5. Embedded Floor 1 content snapshot

This section replaces all private-source lookups. Use it as the physical/content
reference for the art.

## 5.1 Creature anatomy and fighting identity

### Frenzy Boar

Keys:

```text
monster/frenzy-boar/illustration
monster/frenzy-boar/dungeon-sprite
```

A compact, low, aggressive boar. Its danger is concentrated in its head and tusks.
Four stout legs, bristled body, heavy neck/head, visible tusks. It normally butts and
gores; its signature heavy attack is a committed charge telegraphed by pawing the
ground and lowering itself. It should look like a dangerous early monster, not a farm
pig with red eyes.

### Little Nepent

Keys:

```text
monster/little-nepent/illustration
monster/little-nepent/dungeon-sprite
```

A mobile carnivorous plant built from a central **stalk**, a bulb/maw near the top,
two long fighting vines, and roots that function as its locomotion/footing. The vines
lash and coil for heavy slams. It should look like a plant organism that can drag itself
through a field, not a humanoid flower.

### Flowering Nepent

Keys:

```text
monster/flowering-nepent/illustration
monster/flowering-nepent/dungeon-sprite
```

The same ecological/body family as Little Nepent, but visibly mature. A prominent
**bloom sits above the maw**. The bloom is fragile and harvest-relevant: hunters trying
to obtain a Nepent Ovule deliberately avoid destroying it. The Flowering version must
read at dungeon size through silhouette, not merely a different petal color.

### Thornback Wasp

Keys:

```text
monster/thornback-wasp/illustration
monster/thornback-wasp/dungeon-sprite
```

A large hostile wasp with head, compact thorax, distinct abdomen, two fragile wings and
a dangerous rear stinger. "Thornback" may be expressed through a spined/ridged dorsal
carapace, but keep the insect anatomy plausible. It is quick and attacks by diving
stings; the heavy sting comes from an arched abdomen and plunging barb. The stinger can
leave venom behind.

### Warren Burrower

Keys:

```text
monster/warren-burrower/illustration
monster/warren-burrower/dungeon-sprite
```

A long, low digging beast. Small blunt snout carried close to the ground, broad back,
**enormous paired forelimbs/diggers with great claws**, and smaller hind legs. Those
forelimbs both support it and strike; it can rear and make a two-clawed heavy sweep.
Avoid making it a generic bear or mole. The huge digging forequarters are the identity.

### Dire Wolf

Keys:

```text
monster/dire-wolf/illustration
monster/dire-wolf/dungeon-sprite
```

The lower-level field wolf: quadruped, strong jaws, quick rather than enormous. It is a
solitary/ordinary predator compared with the hill packs. Choose a grounded coat and
build; no supernatural glow.

### Hill Wolf

Keys:

```text
monster/hill-wolf/illustration
monster/hill-wolf/dungeon-sprite
```

A more dangerous wolf of the East Hills. Larger/stronger than the Dire Wolf and built
for coordinated pack pursuit. Its heavy bite commits at the legs to stop prey leaving.
Differentiate it at sprite size by build, posture and head/coat silhouette, not by a
simple hue shift. Exact coat coloration is not prescribed; choose a grounded natural
contrast that remains within one ecology.

### Ruin Kobold family

All ruin kobolds share one species grammar: compact humanoid canine/reptilian fantasy
kobolds occupying old stone defenses. They are a garrison, not comedy goblins. Their
rank is conveyed chiefly through weapon, armor mass and posture.

Do not recolor one identical model. Make each rank recognizable at 64 px.

#### Ruin Kobold Sentry

Keys:

```text
monster/ruin-kobold-sentry/illustration
monster/ruin-kobold-sentry/dungeon-sprite
```

- early garrison rank;
- two-handed **spear**;
- light rough **hide torso armor**;
- watchful/point-forward posture;
- signature heavy move is a long committed lunge, often aimed low at a leg.

#### Ruin Kobold Guard

Keys:

```text
monster/ruin-kobold-guard/illustration
monster/ruin-kobold-guard/dungeon-sprite
```

- one-handed **cleaver**;
- rough **hide torso armor**;
- more defensive doorway-holding posture than the Sentry;
- heavier/chopping silhouette.

#### Ruin Kobold Trooper

Keys:

```text
monster/ruin-kobold-trooper/illustration
monster/ruin-kobold-trooper/dungeon-sprite
```

- one-handed **mace**;
- rough **hide torso armor**;
- sturdier close-quarters soldier;
- heavy attacks emphasize crushing the weapon arm.

#### Ruin Kobold Vanguard

Keys:

```text
monster/ruin-kobold-vanguard/illustration
monster/ruin-kobold-vanguard/dungeon-sprite
```

- one-handed **falchion**;
- visibly stronger **scale torso armor**, with some arm coverage;
- aggressive forward-weighted posture;
- attacks rather than covering up.

#### Ruin Kobold Sentinel

Keys:

```text
monster/ruin-kobold-sentinel/illustration
monster/ruin-kobold-sentinel/dungeon-sprite
```

- elite Floor 1 kobold;
- heavy two-handed **poleaxe**;
- substantial **plate armor** over torso with visible arm/leg protection;
- more rooted/defensive posture than the Vanguard;
- should be unmistakably the most armored ordinary kobold.

### Illfang the Kobold Lord

Keys:

```text
monster/illfang-the-kobold-lord/illustration
monster/illfang-the-kobold-lord/dungeon-sprite
```

Illfang is the Floor 1 boss. He is **about half again a man's height and several times
a man's weight**, a much larger kobold lord rather than an ordinary kobold scaled up by
a few percent. Humanoid anatomy plus a long combat tail. Heavy mail covers the torso
and parts of arms/legs.

His signature visible equipment/identity:

- a heavy one-handed **bone axe** in the initial phase;
- a long two-handed blade carried on his back and drawn late in the fight;
- a strong tail used for knee-height sweeping attacks;
- heavy mail;
- brutal mass and physical poise.

At low health he throws the axe away and draws the long blade, becoming faster and
more dangerous. The ordinary illustration should therefore show the axe as the active
weapon and make the long blade visibly carried/sheathed on the back so both identities
are present without depicting a specific phase animation.

**Do not show a talwar.** "Talwar" is an in-world false/obsolete story about Illfang's
patterns; the actual boss does not use one. Do not accidentally turn misinformation
into visual truth.

The boss's tail can be broken and yields the Lord's Tail-Spike. The tail should
therefore end in a credible bony/spined tip.

---

## 5.2 Current Floor 1 world items

Create one transparent `entity-illustration` for every item below.

### `item/boar-hide/illustration` — Boar Hide

A rough cured hide from the Frenzy Boar. Irregular natural shape, coarse bristle at
edges, ordinary common material. It is not a finished leather cuirass.

### `item/wolf-fang/illustration` — Wolf Fang

A clean curved wolf canine, common crafting material. Ivory/bone rather than magical
white glow.

### `item/nepent-ovule/illustration` — Nepent Ovule

A pale seed-bulb that swells beneath a Flowering Nepent's bloom. Organic, fragile,
slightly fleshy/plant-like; not a gem. This same master is also used by the enrichment
key alias `key/nepent-ovule/illustration`.

### `item/hollow-amber/illustration` — Hollow Amber

A thumb-sized bead of clear yellow resin from ancient roots under the Hidden Hollow.
Polishes like glass but is resin, not a faceted jewel; slightly irregular rounded
piece. This same master is aliased as `key/hollow-amber/illustration`.

### `item/kobold-iron/illustration` — Kobold Iron

Rough low-grade iron salvaged from ruin-kobold work: dark, hammered, slightly crude.
Depict as a compact forgeable piece/scrap bar, not a modern machined ingot and not ore
crystals.

### `item/recruits-practice-blade/illustration` — Recruit's Practice Blade

Plain low-tier one-handed straight sword issued/sold to beginners. Functional, simple
crossguard and grip, little ornament, slightly blunt/practical look. It should read as
a real weapon but clearly cheaper and less refined than later swords.

### `item/anneal-blade/illustration` — Anneal Blade

Rare early-floor straight sword. A refined, carefully heat-treated blade: elegant
proportions and better fittings than the practice blade, but still grounded steel.
Subtle temper/finish differences are acceptable; no glowing runes.

### `item/tolbana-iron-sword/illustration` — Tolbana Iron Sword

Sturdy locally forged one-handed iron sword: practical frontier-town work, more robust
and finished than the practice blade, less special than the Anneal Blade.

### `item/novices-traveling-cloak/illustration` — Novice's Traveling Cloak

Thin travel cloak hanging roughly to the knee, ordinary common protection. Simple
cloth, clasp/fastening, weather gear first and armor second. Do not make it a heroic
black protagonist coat.

### `item/kobold-hide-vest/illustration` — Kobold Hide Vest

Thick rough hide vest stopping around shoulder/hip, heavier and more protective than
the cloak. Visible reinforced seams or straps are fine; sleeveless/shorter armor
silhouette.

### `item/coat-of-midnight/illustration` — Coat of Midnight

An epic early-floor coat/armor with high body coverage: dark, long enough to cover
upper legs, reinforced through torso and arms. It may be strikingly elegant, but it is
still an early-Aincrad garment, not cosmic endgame armor. **Do not resemble Kirito's
canonical black-coat costume.** Use an original cut, closures and reinforcement
language.

### `item/herbal-draught/illustration` — Herbal Draught

Common healing consumable. Small corked fantasy bottle/flask, medicinal herbal
contents, practical enough to carry on a belt. No glowing potion aura required.

### `item/blank-page/illustration` — Blank Page

A clean blank writing page or small tied stack suitable for guide-writing. No text.

### `item/guide/illustration` — Guide

Generic player-written guide booklet, hand-bound/stitched and used. Not a specific
book title. No legible text.

### `item/iron-hand/illustration` — Iron Hand

A simple forged prosthetic hand built to grip a hilt at reduced capacity. Mechanical
only in a pre-industrial sense: forged joints/plates, leather straps, no robotics,
wires or steampunk gears.

### `item/braced-arm/illustration` — Braced Arm

A replacement/braced arm assembly that restores some grip after losing an arm:
wood/iron splint structure, leather harness, practical socket and simple gripping end.
No advanced prosthetics.

### `item/peg-leg/illustration` — Peg Leg

Plain shaped wooden prosthetic leg with leather attachment and perhaps an iron wear
cap. Utilitarian.

### `item/lords-tail-spine/illustration` — Lord's Tail Spine / The Lord's Tail-Spike

A large bony spike broken from the end of Illfang's tail. Heavy, curved/organic,
weathered bone. Use aliases:

```text
key/lord-s-tail-spine/illustration
key/lords-tail-spike/illustration
```

Do not make it a dragon horn or magical crystal.

---

## 5.3 Enrichment keys

Some are aliases to current items above. Produce new masters for the rest.

### Alias: `key/hollow-amber/illustration`

Use `item/hollow-amber/illustration`.

### Alias: `key/nepent-ovule/illustration`

Use `item/nepent-ovule/illustration`.

### `key/alpha-fang/illustration` — Alpha Fang

The upper canine of the largest wolf in a hill pack, about twice an ordinary wolf fang.
Large but still clearly a canine tooth, root intact, not a saber-tooth fossil.

### `key/queens-sting/illustration` — Queen's Sting

A black wasp barb about as long as a hand, removed intact from the abdomen of a rare
Thornback Wasp. Organic chitinous barb, sharp and slightly hooked, not a metal dagger.

### `key/sentinels-plate/illustration` — Sentinel's Plate

The intact breast section of a Ruin Kobold Sentinel's armor, taken off whole. Heavy
hammered plate shaped for a kobold torso; scratches and rivets, not a human knight
breastplate.

### `key/burrowers-claw/illustration` — Burrower's Claw

One huge digging claw cut cleanly from a Warren Burrower's forelimb with the knuckle
still attached. Thick, earth-stained, built for excavation as much as combat.

### Alias: `key/lord-s-tail-spine/illustration`

Use `item/lords-tail-spine/illustration`.

### `key/old-kings-scale/illustration` — The Old King's Scale

One scale from the Old King of the Mere, **broad as a saucer and the color of old
brass**. Clearly a giant carp scale, with fish-scale growth rings/texture; not a dragon
scale.

---

## 5.4 Enrichment gear and tools

These are signature Floor 1 crafted objects. Create transparent illustrations.

### `gear/amber-set-rapier/illustration` — Amber-Set Rapier

A narrow kobold-iron rapier with a bead of Hollow Amber seated where the blade meets
the guard. The amber absorbs shock so the blade can be drawn unusually thin. Grounded
smithing, not magic fencing gear.

### `gear/hollow-charm/illustration` — Hollow Charm

A band of kobold-iron rings worn around the sword wrist, closed by a clasp holding one
bead of Hollow Amber. Light protection, more wrist-band/bracer charm than full armor.

### `gear/fang-edged-falchion/illustration` — Fang-Edged Falchion

Broad single-edged blade in a kobold-like pattern, with slivers of Alpha Fang forge-set
along the last hand's breadth of the edge, creating a rough sawing section near the tip.

### `gear/stinger/illustration` — Stinger

A war pick with a Queen's Sting used as the beak, socketed in iron on an ash haft. The
organic barb should visibly be the piercing head.

### `gear/sentinel-coat/illustration` — Sentinel Coat

Knee-length hide coat with pieces of Sentinel's Plate cut into panels and riveted **on
the inside**, so it reads externally as a heavy coat rather than exposed plate armor.
Heavy across shoulders, quiet to move in.

### `gear/burrower-gauntlets/illustration` — Burrower Gauntlets

Elbow-length doubled-hide gloves/gauntlets faced over knuckles and backs of hands with
slips sawn from a Burrower's Claw. Robust defensive striking gloves.

### `gear/wading-staff/illustration` — Sap-Cured Wading Staff

Shoulder-high ash staff, iron-shod, darkened by curing in Nepent Ovule sap. Fisherman's
staff first, useful weapon second. No magical glow.

### `gear/kingscale-mail/illustration` — Kingscale Mail

Shirt of small iron scales, backed at the chest with Sentinel plate, with the Old King's
large brass-colored fish scale riveted over the heart as the dominant plate. The fish
scale must still read as fish-derived.

### `gear/the-lords-edge/illustration` — The Lord's Edge

Two-handed sword with Illfang's Tail-Spike forge-welded down the back/spine of the
blade and a bead of Hollow Amber in the pommel for balance. Very long for a human,
physically derived from boss material, not a glowing legendary sword.

### `tool/trout-rod/illustration` — Trout Rod

Two-piece split-ash fishing rod, waxed cord wrappings and iron rings. Flexible enough
to bend deeply before breaking.

### `tool/pike-rod/illustration` — Pike Rod

Short, stiff fishing rod with a slip of the Old King's Scale spliced into the tip so
the top section springs instead of snapping. Designed by someone pursuing another
legendary fish.

---

## 5.5 Important books

Create one compact book-object illustration for each. No legible title text. Use
binding, wear, closures, diagrams and symbolic cover marks to differentiate them.

### `book/the-apprentices-hammer/illustration`

A careful smithing manual sold in Tolbana. Working notebook quality, weights/heats and
precise margins. Motif: hammer/anvil geometry or measured bars.

### `book/needle-and-awl/illustration`

Tailoring pattern book whose patterns can fold out; awl-hole marks/pricking layout are
part of its character. Motif: seam/pattern geometry, needle/awl marks.

### `book/a-foresters-table/illustration`

Woodman's cookbook intended for one pot, one fire and whatever came back from the day.
Practical, food-stained, simple field sketches rather than refined gastronomy.

### `book/on-the-curing-of-hides/illustration`

Horunka tanner's working book: liming, scraping, hide processing and guarded advanced
patterns. Heavily used workshop volume, hide/leather binding appropriate.

### `book/kobold-ironwork/illustration`

Player's cloth-bound notes studying kobold low-heat ironwork and adapting it. Rough
weapon section sketches and forge annotations, no readable text.

### `book/the-hollow-notebook/illustration`

Loose pages in a waxed wrapper from someone who camped in the Hidden Hollow. Half
messy map-like markings, half technical drawings of an amber-set rapier and wrist
charm. No readable writing.

### `book/lake-and-pan/illustration`

Fisher's daybook from a hidden pool: rod splices in front, food/fish preparation in
back. Weathered by water, practical sketches.

### `book/the-cellarmans-hand/illustration`

Old mill cellarman's ledger with brewing mixed into grain-account columns. Neat, aged,
utilitarian book; cask/still motifs are appropriate.

### `book/the-lords-armory/illustration`

Not a conventional book: a **roll of kobold hide**, inked with armory patterns, found
in Illfang's chamber. Show it as a rolled/unrolled hide pattern sheet with mail/large
blade diagrams, no readable writing.

### `book/the-anglers-almanac/illustration`

Pocket field guide to Floor 1 waters and fish. Compact weatherproof-ish booklet with
fish/water/hook diagrams.

---

## 5.6 Named fish

Only these two legendary fish receive bespoke art in this first pack. Ordinary fish
use `fallback/fish`.

### `fish/old-king-of-the-mere/illustration` — The Old King of the Mere

A carp **the size of a hall door**, grey-gold, with a notch missing from its tail fin.
Lives in the deep middle of the Mere and comes shallow on fog mornings. Huge old fish,
scarred/aged rather than monstrous-dragonlike. Its scales explain the Old King's Scale
asset.

### `fish/millrace-widow/illustration` — The Millrace Widow

A hen pike as long as a tall man's leg, black along the back, living in the pool below
Tolbana's old mill wheel. Predatory, long-bodied, hard/angular pike head. She is famous
for cutting lines against the mill stones.

---

## 5.7 Floor 1 location grammar

Create one `location-vignette` for each key below. These descriptions are sufficient;
do not seek external maps.

### `location/town-of-beginnings/vignette`

Ordered starter city built to receive a very large influx of new players. Broad public
square/fountain, stone and timber, clean functional streets, many inns/benches. It is a
starting city, **not** a royal capital or huge cathedral metropolis. One notable public
room is the Silver Shoal tavern: long low room off the fountain square, many benches,
full of people who have not yet left the walls.

### `location/west-field/vignette`

Open first-floor grassland and road beyond the starting city. Boars and occasional
wolves, broad sky, low danger at first glance. The edge of the floating floor is a
real visual idea: one vista called **The Rim** is a low wall past which there is only
sky and cloud tops far below. Do not turn the whole field into a cliff scene.

### `location/horunka/vignette`

Small quiet working village close to the forest. Woodcutting/tanning/ordinary food and
lodging. Public room: the Woodcutter's Table, six tables and a stew pot, cider cask,
forest workers talking about nepents. Behind the last house lies a shallow village
pond where children can fish.

### `location/horunka-forest/vignette`

Close trunks, green/brown understory, disappearing paths, Nepents and wolves. Damp
ordinary woodland, not enchanted fairy forest.

### `location/hidden-hollow/vignette`

Concealed enclosed hollow with old roots, earth and stone; subtle amber/root clues.
At its back, under a root wall, is the hidden **Amber Pool**, spring-fed, clear and
cold. A collapsed one-room fisher's hut can be suggested at distance, but do not turn
this into a magical crystal cave.

### `location/east-hills/vignette`

Wind, height, scrub, grass and exposed rock; wolves and Thornback Wasps. Long views.
The Beacon Stone is a leaning gray stone on the highest hill; in fog the valleys fill
white below it while hilltops and the labyrinth tower stand above.

### `location/tolbana/vignette`

Established frontier town at the approach to the labyrinth: smithing, trade and raid
staging, but not a metropolis. Main square, the Bell inn under a bell turret, smithing
activity and the old mill/millrace. The Millrace is a fast clear stone-walled channel
running past the old mill and under the town bridge; it can be fished safely inside the
walls.

### `location/town-watch-beat/vignette`

Worked old defensive stone: watch posts, stairs, old doors and masonry. Outermost
labyrinth layer tied to Tolbana's old defenses. One bricked-up old-mill cellar is
reachable from this side through what looks like a roof fall. This is the cleanest/
most human-built dungeon layer.

### `location/kobold-warrens/vignette`

Same architectural ancestry as the watch beat, roughened by kobold occupation: crude
timber braces, scrap iron, barricades, weapon storage and a still-active forge area.
Should look occupied and militarized rather than like a natural cave.

### `location/sunken-spider-den/vignette`

Damp lower dungeon: black/shallow water, slick old stone, layered webs, drowned ledges
and silk sacks. Do not add giant glowing crystals. The existing dungeon kit uses water
and web overlays to distinguish this layer.

### `location/burrow-depths/vignette`

Earth and root intruding into older stone, clawed cuts, narrower/rougher paths, signs
of huge diggers. The floor feels less architectural and more physically excavated the
deeper it goes.

### `location/illfang-s-chamber/vignette`

Broad deliberate boss room: cut stone, high enough for a huge kobold lord, iron/weapon
traces and restrained rust/red accent. Enough empty floor to imagine a raid spreading
out. A rear/side doorway can imply summoned Sentinel guards. Do not cover the room in
banners or make it a throne-room cliché.

### Shared dungeon relationship

Town Watch Beat, Kobold Warrens, Sunken Spider Den, Burrow Depths and Illfang's
Chamber should visibly share one underlying dungeon construction language. Their
identity comes from material/overlay changes:

```text
Town Watch Beat     worked stone, watch architecture
Kobold Warrens      rough stone + timber + iron occupation
Sunken Spider Den   wet stone + water + webs
Burrow Depths       rough stone/earth + roots + claw marks
Illfang's Chamber   worked/heavy stone + iron + boss mark
```

---

# 6. Required game art

Everything in this section is mandatory unless explicitly marked as an alias.

## 6.1 Monster assets

For each creature below, create both roles:

```text
monster/<slug>/illustration      entity-illustration
monster/<slug>/dungeon-sprite    dungeon-sprite
```

Required slugs:

```text
frenzy-boar
little-nepent
flowering-nepent
ruin-kobold-sentry
ruin-kobold-guard
ruin-kobold-trooper
ruin-kobold-vanguard
ruin-kobold-sentinel
thornback-wasp
warren-burrower
dire-wolf
hill-wolf
illfang-the-kobold-lord
```

Illfang's illustration may use the 768×768 boss master size. His dungeon sprite still
resolves to one 64×64 marker/cell in this first pack.

## 6.2 Generic player dungeon set

The first player is randomized. Do not imply a canon protagonist.

Create:

```text
player/generic/dungeon-sprite-north
player/generic/dungeon-sprite-east
player/generic/dungeon-sprite-south
player/generic/dungeon-sprite-west
player/unknown/dungeon-sprite
```

The generic adventurer should plausibly wear early Floor 1 traveling gear and carry an
ordinary one-handed sword. Neutral dark/earth clothing is fine, but **do not create a
Kirito-like black coat, hairstyle or silhouette**.

The `unknown` sprite is a deliberately generic person silhouette for future cases where
identity is known semantically but not visually specified.

## 6.3 Current item assets

Required keys:

```text
item/boar-hide/illustration
item/wolf-fang/illustration
item/nepent-ovule/illustration
item/hollow-amber/illustration
item/kobold-iron/illustration
item/recruits-practice-blade/illustration
item/anneal-blade/illustration
item/tolbana-iron-sword/illustration
item/novices-traveling-cloak/illustration
item/kobold-hide-vest/illustration
item/coat-of-midnight/illustration
item/herbal-draught/illustration
item/blank-page/illustration
item/guide/illustration
item/iron-hand/illustration
item/braced-arm/illustration
item/peg-leg/illustration
item/lords-tail-spine/illustration
```

## 6.4 Enrichment key assets

New required masters:

```text
key/alpha-fang/illustration
key/queens-sting/illustration
key/sentinels-plate/illustration
key/burrowers-claw/illustration
key/old-kings-scale/illustration
```

Aliases, not duplicate masters:

```text
key/hollow-amber/illustration        -> item/hollow-amber/illustration
key/nepent-ovule/illustration        -> item/nepent-ovule/illustration
key/lord-s-tail-spine/illustration   -> item/lords-tail-spine/illustration
key/lords-tail-spike/illustration    -> item/lords-tail-spine/illustration
```

## 6.5 Crafted gear and tools

```text
gear/amber-set-rapier/illustration
gear/hollow-charm/illustration
gear/fang-edged-falchion/illustration
gear/stinger/illustration
gear/sentinel-coat/illustration
gear/burrower-gauntlets/illustration
gear/wading-staff/illustration
gear/kingscale-mail/illustration
gear/the-lords-edge/illustration

tool/trout-rod/illustration
tool/pike-rod/illustration
```

## 6.6 Important books

```text
book/the-apprentices-hammer/illustration
book/needle-and-awl/illustration
book/a-foresters-table/illustration
book/on-the-curing-of-hides/illustration
book/kobold-ironwork/illustration
book/the-hollow-notebook/illustration
book/lake-and-pan/illustration
book/the-cellarmans-hand/illustration
book/the-lords-armory/illustration
book/the-anglers-almanac/illustration
```

## 6.7 Named fish

```text
fish/old-king-of-the-mere/illustration
fish/millrace-widow/illustration
```

## 6.8 Location vignettes

```text
location/town-of-beginnings/vignette
location/west-field/vignette
location/horunka/vignette
location/horunka-forest/vignette
location/hidden-hollow/vignette
location/east-hills/vignette
location/tolbana/vignette
location/town-watch-beat/vignette
location/kobold-warrens/vignette
location/sunken-spider-den/vignette
location/burrow-depths/vignette
location/illfang-s-chamber/vignette
```

---

# 7. UI glyph language

UI glyphs are small supporting marks shown beside text. They should be readable at
20–24 px, mostly monochrome/duotone, with one dominant silhouette and at most one
secondary mark. They do **not** need to communicate perfectly without labels.

Use the same ink grammar as the game art, simplified. Do not make a separate glossy
vector-product icon set.

## 7.1 Action glyphs

Create exactly these keys:

| Key | Meaning / visual idea |
|---|---|
| `ui/travel` | move along a route; road/boot/directional route |
| `ui/rest` | ordinary rest; bed/blanket |
| `ui/hunt` | seek monsters in a zone; tracks + weapon |
| `ui/explore` | search a place; compass/torch/search mark |
| `ui/hang-out` | spend time socially at a tavern; table/cup + people |
| `ui/upgrade` | improve equipment; hammer + incremental notch |
| `ui/repair` | restore damaged gear; hammer/anvil or mend |
| `ui/write-guide` | create a guide; quill + booklet |
| `ui/copy-guide` | duplicate a guide; two pages/books |
| `ui/fight-boss` | enter boss fight; large threat/crown-like enemy mark + blade |
| `ui/wait` | deliberately pass time; hourglass/simple clock |
| `ui/buy` | coin/value moving toward player |
| `ui/sell` | item/value moving away for coin |
| `ui/take-quest` | accept quest; scroll + inward/check mark |
| `ui/turn-in` | complete/hand in quest; scroll + completion mark |
| `ui/equip` | put gear on; sword/belt/body-slot motif |
| `ui/use` | consume/use held object; hand + item |
| `ui/read` | open book |
| `ui/set-skill-slot` | assign skill to limited slots; two small slots + mark |
| `ui/set-policy` | configure reflex policy; compact sliders/dials |
| `ui/npc-service` | use visible vendor/smith service; counter/tool motif |
| `ui/tell` | tell someone information; speech bubble + outward fact mark |
| `ui/propose` | make an offer/commitment; two sides + document/handshake |
| `ui/reply` | respond to message/proposal; return speech arrow |
| `ui/withdraw` | retract own proposal; document + retreat/cancel mark |
| `ui/leave-party` | one figure leaving a small group |
| `ui/announce-raid` | call a raid; horn/banner-like call + group |
| `ui/treat` | treat wound/injury; bandage/medical wrap, no modern cross required |
| `ui/rest-to-heal` | bed/rest + bandage |
| `ui/craft-prosthetic` | forged artificial limb; hand/leg + hammer |
| `ui/battle-move` | choose offered battle option; weapon + target/cursor |

## 7.2 System/navigation glyphs

Create:

```text
ui/enter
ui/character
ui/inventory
ui/journal
ui/world
ui/inspect
ui/close
ui/back
ui/forward
ui/menu
ui/target
ui/aim
ui/health
ui/xp
ui/col
ui/fatigue
ui/stress
ui/warning
ui/locked
ui/hidden
ui/unknown
ui/visible
ui/remembered
```

`col` is the game's ordinary currency. Use a generic small coin/stack motif, no real
currency symbol.

Enrichment will later add actions such as `make`, `fish` and `relax`; **do not invent
those production glyphs in v1**. Generic fallbacks cover future additions.

---

# 8. Combat status icons

Create every key in this section as `status-icon`. Text accompanies all of them, so
focus on family recognition and state valence rather than pictographic trivia.

| Key | State to depict |
|---|---|
| `status/wasp-venom` | Thornback Wasp venom after a sting; barb/venom motif |
| `status/lord-wary` | Illfang has backed off, set guard, and is holding the middle |
| `status/lord-enraged` | Illfang's last-quarter rage: harder/faster, less defensive |
| `status/guarding` | active block/guard stance; force braced behind defense |
| `status/dodging` | active evasive movement/side-step |
| `status/staggered` | footing/poise broken; brief open vulnerability |
| `status/downed` | on the ground, helpless |
| `status/faint` | weak from blood loss; slower/less accurate |
| `status/winded` | breath/fatigue failure; less power/evasion |
| `status/reeling` | pain has destabilized accuracy/guard |
| `status/collapsed` | pain/control failure; helpless/open |
| `status/disarmed` | weapon dropped while fighter can still recover it |
| `status/shaken` | nerve failing; uncertain hands |
| `status/broken` | nerve gone; panic/escape compulsion |
| `status/protecting` | interposing/protective stance for another |
| `status/taunted` | provoked/fixated on the taunter |
| `status/parrying` | active weapon deflection/turned blow |
| `status/stabilized` | down but no longer slipping toward death |
| `status/bleeding` | persistent open bleeding wound |
| `status/poisoned` | generic poison sickness over time |
| `status/burning` | body/gear actively burning |
| `status/stunned` | brief senseless/control loss, open to attack |
| `status/slowed` | tempo heavily reduced |
| `status/hasted` | tempo increased |
| `status/netted` | movement constrained by a weighted net |
| `status/coated-venom` | weapon edge deliberately coated in venom |
| `status/flowing` | combat rhythm/momentum going well |
| `status/berserk` | rage: more power, no interest in defense/escape |
| `status/smoke-blind` | vision/perception lost in smoke |
| `status/hungry` | carried empty-stomach combat penalty |
| `status/grieving` | carried unresolved grief reducing resolve |
| `status/slept-rough` | carried stiffness/poor-rest penalty early in fight |
| `status/off-balance` | balance lost but not fully downed |
| `status/pinned` | held/pinned so movement is constrained |
| `status/dazed` | disorientation after impact |
| `status/armor-cracked` | armor integrity compromised/cracked |
| `status/hamstrung` | leg/tendon mobility injury |
| `status/braced` | rooted defensive posture prepared for force |
| `status/constricted` | body/limb wrapped and squeezed/restraint |

Where states form a progression, make them a visual family without making them
identical:

```text
staggered -> reeling -> downed/collapsed
shaken -> broken
guarding / parrying / braced
poisoned / wasp-venom / coated-venom
slowed / hasted
```

---

# 9. World condition icons

Create every key below as `status-icon` role but under the `condition/` namespace.
These are longer-lived world states rather than moment-to-moment battle statuses.

| Key | Meaning |
|---|---|
| `condition/well-fed` | proper meal in reserve; work/recovery feel easier |
| `condition/peckish` | last meal wearing off; mild hunger beginning |
| `condition/hungry` | running on empty; slower recovery, more fatigue |
| `condition/fish-savour` | well-cooked fish leaves senses unusually keen |
| `condition/red-meat-savour` | dense meat meal gives staying power |
| `condition/greens-savour` | greens/broth support mending/recovery |
| `condition/sweet-savour` | something sweet gives an immediate mood lift |
| `condition/grain-savour` | bread/rice/porridge gives steady long-day energy |
| `condition/dairy-savour` | dairy steadies nerves against sudden shock |
| `condition/alert` | coffee/strong tea has pushed sleepiness back |
| `condition/jittery` | too much stimulant; hands hurry/tremble |
| `condition/tipsy` | caution softened; company and disclosure come easier |
| `condition/drunk` | judgement/coordination substantially blurred |
| `condition/hungover` | heavy head, fatigue and short patience after drinking |
| `condition/craving` | dependent drinker preoccupied by missing expected drink |
| `condition/caffeine-withdrawal` | usual stimulant missing; woolly/sluggish attention |
| `condition/dice-craving` | habitual gambler fixates on stakes/opportunity |
| `condition/grieving` | someone important is gone; loss keeps returning |
| `condition/homesick` | memory of unreachable real-world home has become painful |
| `condition/in-good-spirits` | world feels manageable; easy warmth and resilience |
| `condition/worn-down` | too many hard days; every new demand costs too much |
| `condition/broken-nerve` | fear outruns discipline; ordinary danger feels intolerable |
| `condition/clean-and-rested` | hot water, clean clothes, road taken off the body |
| `condition/slept-well` | full proper night's sleep, no sleep debt |
| `condition/slept-badly` | noise/worry/poor mattress fragmented sleep |
| `condition/slept-rough` | night on boards/earth/common-room floor with gear as pillow |
| `condition/food-poisoned` | badly handled/raw food has caused stomach sickness |
| `condition/warmed-through` | bath/fire/hot cup has put heat back into hands/shoulders |
| `condition/refreshed` | short useful nap cleared the edge of tiredness |

If a world condition and a combat status are semantically the same (`hungry`,
`grieving`, `slept-rough`), one canonical visual motif may be reused, but **both keys
must exist in the manifest**. You may point both keys to one master/rect if your
manifest implementation supports aliases cleanly.

Do not reduce every good condition to a sparkle and every bad condition to an
exclamation mark. Build meaningful subfamilies:

```text
food/savour      plate, ingredient or body-reserve motifs
sleep/rest       bed, posture, sunrise/body motifs
mood/nerve       face/body/weight motifs without emoji styling
stimulant/drink  cup/bottle/body-state motifs
habit/craving    repeated-loop/empty-place motifs
```

---

# 10. Dungeon graphics contract

The initial crawler is an **orthographic square grid**. Runtime cell size is exactly
`64×64` pixels. The webgame may show 7×7, 9×7, 9×9 or another viewport, but every
canonical runtime tile/sprite is authored for one 64 px cell.

Dungeon graphics are layered:

```text
base floor
+ wall/feature as appropriate
+ knowledge/fog treatment (mostly applied by CSS)
+ occupant or loot sprite
+ interaction/target overlay
```

Do not bake monster+floor combinations.

## 10.1 Base floors

Create three variants of each:

```text
dungeon/floor-worked-stone-01
dungeon/floor-worked-stone-02
dungeon/floor-worked-stone-03

dungeon/floor-rough-stone-01
dungeon/floor-rough-stone-02
dungeon/floor-rough-stone-03

dungeon/floor-wet-stone-01
dungeon/floor-wet-stone-02
dungeon/floor-wet-stone-03

dungeon/floor-packed-earth-01
dungeon/floor-packed-earth-02
dungeon/floor-packed-earth-03
```

Variants must sit beside one another without obvious seams or giant repeated cracks.
They are visual variation, not different mechanics.

## 10.2 Wall autotiles

Use one **16-mask cardinal connectivity convention** for each of three wall themes.
This is mandatory so runtime selection is unambiguous.

Bits:

```text
N = 1
E = 2
S = 4
W = 8
```

The suffix is lowercase hexadecimal `0` through `f`; its bits indicate which cardinal
neighbors are also wall cells. Example: `mask-5` connects north+south, `mask-a`
connects east+west, `mask-f` connects all four.

Create all 16 masks for each theme:

```text
dungeon/wall-worked-stone-mask-0 ... dungeon/wall-worked-stone-mask-f
dungeon/wall-rough-kobold-stone-mask-0 ... dungeon/wall-rough-kobold-stone-mask-f
dungeon/wall-packed-earth-mask-0 ... dungeon/wall-packed-earth-mask-f
```

The three themes mean:

- **worked stone** — Town Watch Beat / boss architecture: cut masonry, old defensive
  construction;
- **rough kobold stone** — inherited masonry roughened/repaired by kobolds, crude
  iron/timber traces but still fundamentally stone;
- **packed earth** — Burrow Depths: compacted earth/root/rough excavation.

A wall tile still occupies one square cell. Keep joins exact at runtime resolution.

## 10.3 Doors and traversal

Create:

```text
dungeon/door-stone-ns-closed
dungeon/door-stone-ns-open
dungeon/door-stone-ew-closed
dungeon/door-stone-ew-open
dungeon/gate-kobold-closed
dungeon/gate-kobold-open
dungeon/stairs-up
dungeon/stairs-down
dungeon/threshold-arch
dungeon/boss-doorway
```

Open and closed must differ instantly at 64 px. `boss-doorway` should be heavier and
more deliberate than an ordinary door but still compatible with the same masonry.

## 10.4 Features/overlays

Create transparent overlays unless the object logically replaces the base tile:

```text
dungeon/pillar
dungeon/rubble
dungeon/torch-sconce
dungeon/chest-closed
dungeon/chest-open
dungeon/dropped-loot
dungeon/shallow-water
dungeon/web-light
dungeon/web-heavy
dungeon/root-overlay
dungeon/clawed-earth-overlay
dungeon/timber-brace
dungeon/iron-barricade
dungeon/boss-floor-mark
```

`boss-floor-mark` is a painted/carved floor sigil/mark with no text and no modern UI
shape.

Water/web/root/claw overlays must let the base terrain remain readable.

## 10.5 Interaction overlays

Create restrained transparent overlays:

```text
dungeon/selected-cell
dungeon/reachable-path
dungeon/hostile-target
dungeon/inspectable
dungeon/exit-route
dungeon/danger
dungeon/current-player-cell
```

Do not turn the dungeon into a neon tactics grid. These should be subtle enough that
the art remains the dominant visual material.

## 10.6 Fog/knowledge

The simulation distinguishes what the player actually knows. The client may eventually
render:

```text
UNKNOWN     never discovered
REMEMBERED  mapped/known but not currently perceived
VISIBLE     currently perceived
```

Do **not** produce duplicate terrain sets for each state. Provide only:

```text
dungeon/unknown-cell
dungeon/unknown-edge-fade
```

`unknown-edge-fade` is optional in appearance but mandatory as a key; it may be a very
subtle alpha fade. The web client will desaturate/dim remembered terrain with CSS or
shader treatment.

No hidden creature or loot may be faintly visible through `unknown-cell` in the proof
board.

## 10.7 Dungeon monster/player sprites

All monster `dungeon-sprite` assets from §6.1 and all player sprites from §6.2 belong
in the dungeon runtime atlas. They must share a consistent anchor and visual scale.

Small monsters can occupy less of the cell; Illfang can fill it heavily. Do not let
feet/roots float above the ground plane.

---

# 11. Generic fallbacks

Required assets:

```text
fallback/item
fallback/monster
fallback/player
fallback/ingredient
fallback/fish
fallback/dish
fallback/drink
fallback/book
fallback/key
fallback/gear
fallback/tool
fallback/furnishing
fallback/dwelling
fallback/chest
fallback/location
fallback/status
fallback/action
```

These must look intentional and compatible with the art direction, not like broken
image placeholders. They should be generic enough not to assert false specifics.

---

# 12. Dimensions and raster rules

## 12.1 Canonical master sizes

| Role | Master size | Runtime target | Background |
|---|---:|---:|---|
| `ui-glyph` | 128×128 | 24×24 | transparent |
| `status-icon` | 128×128 | 24×24 | transparent |
| ordinary `entity-illustration` | 512×512 | usually 128×128 in UI | transparent |
| boss `entity-illustration` | 768×768 | usually 160–192 px in UI | transparent |
| `location-vignette` | 1024×576 | usually 512×288 | opaque |
| `dungeon-sprite` | 256×256 | 64×64 cell | transparent |
| `dungeon-tile` | 256×256 | 64×64 | opaque unless overlay |
| `dungeon-overlay` | 256×256 | 64×64 | transparent |

The runtime target is the actual readability target. Do not hide unusable detail in a
large master.

Sprites use a consistent bottom-center anchor. Normal runtime anchor:

```text
[32, 60]
```

Minor exceptions are allowed if the manifest records them and the sprite still rests
naturally in the cell.

## 12.2 Raster rules

- PNG only for canonical game images in this pack.
- sRGB.
- RGBA for anything with transparency.
- No premultiplied-alpha black/white fringe.
- Transparent masters keep a small safe margin.
- No watermarks.
- No embedded generated labels.
- Lossless optimization is encouraged.
- Indexed PNG is allowed when genuinely lossless for the artwork.
- Do not convert the only master to a lossy format.
- Do not upscale a tiny generated image and call it a master.

For generated imagery, synthesize original art. Do not scrape, trace or reproduce
Sword Art Online, Kingdom of Loathing or another game's assets.

---

# 13. Runtime atlas strategy

Canonical masters are individual files. Atlases are **derived runtime artifacts**.

Required atlases:

1. `ui` — all `ui/*` glyphs and `fallback/action` where appropriate.
2. `status` — `status/*`, `condition/*`, and `fallback/status`.
3. `dungeon` — dungeon terrain, dungeon overlays, all monster/player dungeon sprites,
   `fallback/monster`, `fallback/player`, `fallback/chest` as useful.

Entity illustrations and location vignettes remain individual optimized PNGs under
`runtime/entities/`; do not force large paintings into one enormous atlas.

Atlas rules:

- maximum 4096×4096 each; split only if genuinely required;
- no sprite rotation;
- at least 2 physical pixels padding around packed runtime sprites;
- edge extrusion is allowed/encouraged for opaque tiles if needed to prevent sampling
  bleed;
- rectangle coordinates must be exact physical pixels;
- runtime dungeon tiles/sprites are exactly 64×64 rects;
- runtime glyph/status rects are exactly 24×24.

---

# 14. Output ZIP contract

Return exactly one ZIP named:

```text
aincrad2-webgame-graphics-v1.zip
```

Its root folder is exactly:

```text
aincrad2-webgame-graphics-v1/
```

Required structure:

```text
aincrad2-webgame-graphics-v1/
  PACK.json
  README.md
  PROVENANCE.md

  masters/
    ui/
    status/
    condition/
    monsters/
    player/
    items/
    enrichment/
      keys/
      gear/
      tools/
      books/
      fish/
    locations/
    dungeon/
      tiles/
      overlays/
      sprites/
    fallback/

  runtime/
    ui.png
    ui.json
    status.png
    status.json
    dungeon.png
    dungeon.json
    entities/
      ... individual optimized runtime illustrations and vignettes ...

  proof/
    style-board.png
    dungeon-9x7.png
    ui-at-size.png
    status-at-size.png
    monster-at-size.png
    contact-sheets/
      ...
```

You may add sensible subdirectories beneath these. Do not rename the top-level
contract.

---

# 15. `PACK.json`

Use this exact top-level shape:

```json
{
  "format": 1,
  "pack": "aincrad2-webgame-graphics-v1",
  "source": {
    "project": "aincrad2",
    "content_snapshot": "enrichment@dceb9fe064785a5f588158daef146f8ff5760954",
    "contract": "WEBGAME-GRAPHICS-PROMPT self-contained v1"
  },
  "dungeon_cell_px": 64,
  "assets": [],
  "atlases": []
}
```

Every asset entry follows:

```ts
type Asset = {
  key: string,
  role:
    "ui-glyph" |
    "status-icon" |
    "entity-illustration" |
    "location-vignette" |
    "dungeon-tile" |
    "dungeon-overlay" |
    "dungeon-sprite",
  master: string,
  master_size: [number, number],
  runtime: string | null,
  runtime_size: [number, number] | null,
  atlas: string | null,
  rect: [number, number, number, number] | null,
  anchor: [number, number] | null,
  aliases: string[]
}
```

Rules:

- `key` is unique.
- Paths are relative to ZIP root and use `/`.
- `master` always exists.
- If an asset is in an atlas, `atlas` names the atlas ID and `rect` is
  `[x,y,width,height]` in physical pixels.
- If an illustration/vignette remains an individual runtime PNG, `runtime` names the
  file and `atlas`/`rect` are null.
- Dungeon sprites include `anchor`.
- Tiles usually have null anchor.
- `aliases` contains alternative presentation keys, never numeric IDs.
- Proof/contact sheets are not listed as game assets.

For an alias-only identity such as `key/hollow-amber/illustration`, put that string in
the `aliases` array of the canonical `item/hollow-amber/illustration` asset rather than
creating duplicate pixels.

Atlas entries follow:

```ts
type Atlas = {
  id: string,
  image: string,
  metadata: string,
  width: number,
  height: number,
  padding: number
}
```

The separate runtime metadata files must agree exactly with `PACK.json`.

---

# 16. Runtime atlas JSON

Use this shape for each atlas metadata file:

```json
{
  "atlas": "dungeon",
  "image": "runtime/dungeon.png",
  "sprites": {
    "dungeon/floor-worked-stone-01": {
      "x": 0,
      "y": 0,
      "w": 64,
      "h": 64,
      "anchor": null
    }
  }
}
```

For dungeon sprites, `anchor` is normally `[32,60]`.

Keys must match `PACK.json`; aliases do not need duplicate atlas entries unless your
packer makes that convenient.

---

# 17. README and provenance

## `README.md`

Keep it practical and short. It must state:

- the art direction in one paragraph;
- that the content specification was embedded in this request and required no source
  repository access;
- target content snapshot string;
- master/runtime dimensions;
- dungeon projection and 64 px cell size;
- the 16-mask wall convention and bit meanings;
- atlas padding convention;
- alias behavior;
- that individual masters are canonical and atlases are derived;
- any genuinely necessary caveat.

Do not write an art essay.

## `PROVENANCE.md`

State what was generated/painted/edited specifically for this task and the tools used.

Do not include third-party copyrighted source images. If you used public-domain or
permissively licensed brushes/textures, list source and license precisely. Prefer
needing none.

Do not claim a license on the game/project itself.

---

# 18. Required proof sheets

## `proof/ui-at-size.png`

Show every `ui/*` glyph at exactly 24×24 beside its real text label. Proof labels are
not game assets; render labels with a normal clean font after generation.

If two adjacent glyphs are indistinguishable at 24 px, revise one.

## `proof/status-at-size.png`

Show every `status/*` and `condition/*` icon at exactly 24×24 beside its real label.
Keep world conditions and combat statuses in visibly separate sections.

## `proof/monster-at-size.png`

Show all 13 monster dungeon sprites at 64×64 on the same neutral floor tile, with text
labels outside the cells. This proof exists specifically to verify:

- Little vs Flowering Nepent;
- Dire vs Hill Wolf;
- all five kobold ranks;
- ordinary kobold vs Illfang;
- Wasp and Burrower silhouette clarity.

## `proof/dungeon-9x7.png`

Must be built from final runtime atlas rectangles, not separately painted. Exact size
`576×448`.

## Contact sheets

At minimum include:

- all monster illustrations;
- all item/key/gear/tool/book/fish illustrations;
- all location vignettes;
- dungeon terrain themes;
- dungeon occupants.

---

# 19. Quality gates

Run these checks before zipping.

## 19.1 Completeness

- every required key in §§6–11 exists in `PACK.json` or is explicitly present as an
  alias to a canonical asset;
- every `master` path exists;
- every runtime path exists where specified;
- every required atlas exists;
- no duplicate canonical key;
- no numeric runtime ID appears in any key;
- no named canon cast portrait appears;
- all required proof files exist.

## 19.2 Dimensions

- every master exactly matches an allowed role dimension;
- every atlas rect lies inside the image;
- no packed rect overlaps another including configured padding;
- dungeon runtime rects are 64×64;
- UI/status runtime rects are 24×24;
- `proof/dungeon-9x7.png` is exactly 576×448.

## 19.3 Alpha

For transparent assets:

- corners are transparent unless artwork intentionally reaches them;
- no black/white matte halo;
- silhouette is not cropped;
- no accidental opaque background patch.

## 19.4 Monster specificity

The following pairs/groups must be distinguishable **by shape/equipment**, not only
color:

- Little Nepent / Flowering Nepent;
- Dire Wolf / Hill Wolf;
- Ruin Kobold Sentry / Guard / Trooper / Vanguard / Sentinel;
- Sentinel / Illfang.

Kobold rank cues are mandatory:

```text
Sentry     spear + hide
Guard      cleaver + hide
Trooper    mace + hide
Vanguard   falchion + scale
Sentinel   poleaxe + plate
Illfang    huge lord + mail + bone axe + tail + long blade on back
```

## 19.5 Object specificity

- Hollow Amber reads as yellow resin, not generic faceted crystal.
- Nepent Ovule reads as a pale plant seed-bulb, not an egg/gem.
- Queen's Sting reads as a large insect barb, not a forged dagger.
- Old King's Scale reads as a giant carp scale, not dragon scale.
- Sentinel's Plate reads as kobold armor.
- Burrower's Claw reads as an excavation claw.
- Coat of Midnight is original and not Kirito cosplay.
- The Lord's Edge visibly incorporates bone spine/tail material without becoming a
  glowing magical sword.
- The Lord's Armory is a hide roll, not a bound book.

## 19.6 Location specificity

Town of Beginnings, Horunka and Tolbana may share Floor 1 materials but cannot be the
same generic fantasy town with roof colors swapped.

Dungeon layers must share one construction grammar while remaining distinct:

```text
Watch Beat     clean worked defense masonry
Warrens        occupied/roughened stone + timber/iron
Spider Den     wet stone + water/web
Burrow Depths  earth/root/claw intrusion
Boss Chamber   broad worked/heavy stone + restrained rust/iron
```

## 19.7 Dungeon readability

At native 576×448 proof size:

- player obvious;
- kobold obvious;
- wall vs floor obvious;
- open vs closed door obvious;
- stairs obvious;
- chest reads as a feature;
- water/web do not erase terrain;
- selection/target overlay does not cover occupant;
- unknown cells reveal nothing below;
- remembered treatment is visibly different but still readable;
- wall masks join correctly without seams.

## 19.8 Cohesion

If one monster, location or item looks as if it came from a different game or model
session, revise it. Family consistency matters more than microscopic detail.

## 19.9 Restraint

The webgame remains a document. Avoid filling every asset with:

- magic particles;
- bloom/backlight;
- elaborate frame ornament;
- high-frequency surface texture;
- extreme cinematic perspective.

A quiet, specific asset that reads at runtime is better than a dramatic painting that
demands half the screen.

---

# 20. What not to draw in v1

Do not spend this pack on:

- canon character portraits;
- procedural/random player portrait generators;
- Floors 2–10;
- all ordinary Floor 1 fish;
- all dishes and drinks;
- dwelling interiors;
- every battle technique as an icon;
- every weapon family as a bespoke icon when current item art covers the interface;
- animation frames;
- VFX sheets;
- audio;
- logos/marketing art;
- a giant world map;
- isometric maps;
- UI mockups in place of actual assets.

The generic fallbacks and semantic text cover everything else initially.

---

# 21. Final use-case check

Imagine the assets on this page:

```text
AINCRAD                                  Floor 1 · Day 3 · 16:20

HARUTO                 HORUNKA FOREST
Level 4                [small location vignette]
HP ...
Anneal Blade           The trees close over the old road...

[conditions]            You hear movement ahead.

                        [Ruin Kobold Sentry illustration]
                        Ruin Kobold Sentry
                        wounded · guarding
                        preparing: Low Sweep

                        [Horizontal Slash] [Guard] [Withdraw]

                        ┌ small tile dungeon when spatial play applies ┐
                        │ ...                                           │
                        └───────────────────────────────────────────────┘
```

The artwork should make this richer without turning it into a collage. If a 512 px
monster painting only works when displayed at 500 px tall, it is wrong for this pack.
If a dungeon sprite needs a tooltip to tell Sentry from Sentinel, it is wrong for this
pack.

---

# 22. Deliverable

Return **only the final ZIP file**:

```text
aincrad2-webgame-graphics-v1.zip
```

Do not substitute a prose explanation, mood board, external gallery or list of image
prompts.

The ZIP must be usable without contacting you again and without access to any private
repository: canonical masters, runtime atlases, `PACK.json`, atlas metadata, proof
sheets, `README.md` and `PROVENANCE.md` must all be included.
