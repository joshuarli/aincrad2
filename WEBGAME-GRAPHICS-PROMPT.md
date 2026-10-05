# Graphics request: the first Aincrad webgame pack

You are producing a **finished graphics pack**, not a mood board and not a set of
loose concept images.

Read all of this before generating anything. Your final output is one zip file whose
directory structure, manifest and image dimensions follow §8 exactly. A program will
validate the pack and the webgame will refer to assets by the keys defined here.
Anything missing, mislabeled, keyed by a runtime numeric id, or baked together so it
cannot be replaced individually is a failed pack.

The target repository is:

```
https://github.com/joshuarli/aincrad2
branch: enrichment
commit: dceb9fe064785a5f588158daef146f8ff5760954
```

Use that commit as the content reference. In particular read:

- `docs/VISION.md`
- `docs/ENRICHMENT.md`
- `docs/content/ENRICHMENT-PROMPT.md`
- `docs/BATTLE.md`
- `docs/battle/STATUS.md`
- `docs/mvp/floor1.md`
- `content/floors/1/`
- `content/ids.lock`
- `content/battle.ids.lock`
- `content/rules/world/conditions.kdl`
- `content/cards/pack-02/README.md`
- `content/cards/pack-02/floor-01.json`
- `crates/worldlab/src/report/style.css`

The graphics are for the campaign described by `docs/WEBGAME.md` (if it is present in
your checkout). If it is not present, this prompt is the complete visual contract.

The pack is deliberately Floor 1 first. Do not attempt ten floors. Do not draw the
canon cast. Do not create portraits of Kirito, Asuna or other source characters.
The initial webgame uses one randomized player and needs monsters, objects, places,
status/action language and a compact dungeon tileset.

## 1. The game and what the art is doing

Aincrad is a serious browser RPG built on a deterministic simulation. The normal
surface is textual: prose, links, compact actions, character state, inventory,
journal, battle choices. A part of labyrinth exploration becomes a small square
tile-based dungeon board.

Graphics have three jobs:

1. **Recognition.** A kobold, draught, condition or route should become easier to spot
   without replacing its text label.
2. **Place.** A small vignette should make Tolbana and the Burrow Depths feel unlike
   each other without turning the page into a splash-screen game.
3. **Spatial clarity.** Dungeon cells must read at 64 CSS pixels: floor, wall, door,
   water, web, chest, monster, player, unknown/known state.

Graphics do **not** carry gameplay truth. The UI always has semantic text/state. An
icon may be imperfectly interpreted and the game must still be playable.

Kingdom of Loathing is an interaction reference: a mostly textual web page can
suddenly become spatial through a small tiled exploration area. **Do not copy KoL's
line art, assets, compositions or exact visual style.** This pack needs an original
visual language compatible with Aincrad's existing editorial report.

## 2. Art direction

Use one coherent direction across the pack:

> **An adventurer's field journal rendered as game art: confident ink contours,
> compact gouache-like color, restrained earth/mineral palette, strong silhouettes,
> grounded fantasy, crisp enough for a modern browser.**

This is not literal parchment and not a watercolor filter.

### 2.1 Line and shape

- Strong dark contour where it helps a silhouette.
- Interior lines fewer and lighter than the outer silhouette.
- Slight human irregularity is welcome; fuzzy uncontrolled edges are not.
- At small size, shape beats detail.
- No glossy game-icon bevels.
- No 3D-render/material-library look.
- No photorealism.
- No strict pixel-art requirement.
- No chibi proportions unless the creature itself demands compactness.
- Monsters should feel physical and potentially dangerous, not toy mascots.

### 2.2 Color

Base family:

- warm charcoal / ink;
- bone / warm off-white;
- stone gray;
- muted iron blue;
- moss/forest green;
- leather/earth brown;
- restrained rust/red for danger;
- muted amber/gold for rare or important objects.

Individual locations/creatures can have distinct accents. Do not force every image
through one sepia wash.

Rare items may be richer, never neon.

### 2.3 Shading

Compact painted value shapes, not airbrushed gradients. A two- or three-step value
structure is better than tiny painterly noise.

### 2.4 Camera

**Entity illustrations:** three-quarter or profile as best for silhouette; centered,
transparent background.

**Dungeon sprites:** square-grid orthographic/top-down presentation. Not isometric
diamonds. A slight three-quarter view of a creature is fine as long as its feet/anchor
are unambiguous.

**Dungeon terrain:** top-down square cells with enough side/edge indication to read
walls at 64 px.

**Location vignettes:** wide editorial miniatures, not cinematic loading screens.

### 2.5 What not to bake into an image

- no item/monster/location names;
- no UI labels;
- no generated text;
- no numbers;
- no HP bars;
- no status words;
- no button chrome;
- no rarity frame;
- no shadows extending so far that atlas cropping becomes ambiguous.

The web UI draws text and chrome.

Book covers may have abstract marks, bands and symbols but **no legible title text**.

## 3. Production method

Do not generate 150 unrelated images one at a time and hope they match.

Work in this order internally:

### Pass A — style benchmark

Make a benchmark/contact sheet containing, at minimum:

1. Frenzy Boar — creature/animal.
2. Flowering Nepent — strange plant.
3. Ruin Kobold Sentinel — humanoid enemy.
4. Illfang the Kobold Lord — boss.
5. Anneal Blade — weapon.
6. Herbal Draught — consumable.
7. Coat of Midnight — armor.
8. `bleeding` — status icon.
9. `guarding` — status icon.
10. Town of Beginnings — location vignette.
11. stone floor/wall/door — dungeon terrain.
12. player + kobold — dungeon sprites at their intended visual scale.

Use this sheet to lock contour, palette, value density and proportions before the
bulk passes. Include the final benchmark in `proof/style-board.png`.

You are not waiting for user approval during this task. Make the direction above work,
critique it yourself at actual size, revise it, then use the successful result as the
reference for every batch.

### Pass B — actual-size dungeon benchmark

Compose a **9×7 room at exactly 64 px per cell** from candidate runtime assets. It
must contain:

- unknown cells;
- remembered/dim cells;
- visible floor;
- exterior walls;
- a corner;
- closed door;
- open door;
- stairs;
- rubble;
- chest;
- torch/light feature;
- shallow water;
- web;
- player;
- one ruin kobold;
- one dropped item or loot marker.

If the board is not instantly readable at 100% browser scale, simplify the source art.
Do not solve readability by assuming the player zooms in.

Put the final composition in `proof/dungeon-9x7.png`.

### Pass C — coherent family sheets

Generate/edit in families of roughly 16–36 siblings so the images see the same style
reference. Include contact sheets in `proof/contact-sheets/`.

The contact sheets are QA artifacts. **Individual masters are canonical.**

### Pass D — crop, clean, downsample, validate

Every canonical asset must be its own file.

Clean alpha halos. Center anchors consistently. Downsample with a high-quality
deterministic filter where a smaller runtime size is required.

### Pass E — pack atlases

Produce the runtime atlases and exact rectangle metadata in §8. Individual masters
remain in the zip so any one asset can be replaced later.

## 4. Asset identity

Never key art by the dense numeric ids in `ids.lock` or `battle.ids.lock`. Those ids
follow source order and can change between content packs.

Keys are stable presentation strings:

```
<kind>/<slug>/<role>
```

or for global UI/tiles:

```
ui/<slug>
status/<slug>
condition/<slug>
dungeon/<slug>
fallback/<slug>
```

Examples:

```
monster/frenzy-boar/illustration
monster/frenzy-boar/dungeon-sprite
monster/ruin-kobold-sentry/illustration
item/herbal-draught/illustration
location/tolbana/vignette
status/bleeding
condition/well-fed
ui/hunt
dungeon/floor-stone-01
```

Slugs are lowercase ASCII words joined by hyphens.

If repository names and this prompt differ, the repository at the pinned commit wins.
Record aliases in the manifest only where a presentational name has changed; do not
silently invent a new identity.

## 5. The required art

This section is the minimum pack. More art is not automatically better.

### 5.1 Floor 1 monsters

Make **both** a large transparent `entity-illustration` and a `dungeon-sprite` for
each:

- Frenzy Boar
- Little Nepent
- Flowering Nepent
- Ruin Kobold Sentry
- Ruin Kobold Guard
- Ruin Kobold Trooper
- Ruin Kobold Vanguard
- Ruin Kobold Sentinel
- Thornback Wasp
- Warren Burrower
- Dire Wolf
- Hill Wolf
- Illfang the Kobold Lord

Use repository bestiary/battle content to distinguish the kobold ranks by equipment,
posture and silhouette rather than recoloring one body. A player should be able to
tell Sentry from Sentinel at dungeon size.

Illfang must not look like "ordinary kobold scaled 180%." Read his equipment, body,
patterns and boss content.

### 5.2 Player dungeon sprite

The first webgame player is randomized, not a named canon character.

Create one **neutral early-floor adventurer** sprite set with:

- north;
- east;
- south;
- west.

The design should plausibly carry ordinary Floor 1 sword/armor without implying a
specific canonical protagonist. No black-coat Kirito likeness.

Also create a generic `player/unknown/dungeon-sprite` silhouette for later use when a
player identity is not visually specified.

### 5.3 Current world items

Create one transparent `entity-illustration` for each current Floor 1 world item:

- Boar Hide
- Wolf Fang
- Nepent Ovule
- Hollow Amber
- Kobold Iron
- Recruit's Practice Blade
- Anneal Blade
- Tolbana Iron Sword
- Novice's Traveling Cloak
- Kobold Hide Vest
- Coat of Midnight
- Herbal Draught
- Blank Page
- Guide
- Iron Hand
- Braced Arm
- Peg Leg
- Lord's Tail Spine

"Guide" is a generic written guide item, not a book title. Do not bake text onto it.

### 5.4 Floor 1 enrichment keys

The current card pack defines these keys. Create illustrations for every one, reusing
the current-item illustration when it is literally the same object:

- Hollow Amber
- Nepent Ovule
- Alpha Fang
- Queen's Sting
- Sentinel's Plate
- Burrower's Claw
- The Lord's Tail-Spike / current `Lord's Tail Spine`
- The Old King's Scale

The manifest may map an alias to one canonical asset where the plan/current item name
differs.

### 5.5 Floor 1 enrichment gear and tools

Create one illustration for:

**Gear**

- Amber-Set Rapier
- Hollow Charm
- Fang-Edged Falchion
- Stinger
- Sentinel Coat
- Burrower Gauntlets
- Sap-Cured Wading Staff
- Kingscale Mail
- The Lord's Edge

**Tools**

- Trout Rod
- Pike Rod

These are in `content/cards/pack-02/floor-01.json` even if the simulation has not yet
imported every card kind. They are worth drawing now because they are signature Floor
1 objects and the manifest identity is stable.

### 5.6 Important books

Create compact book-object illustrations for:

- The Apprentice's Hammer
- Needle and Awl
- A Forester's Table
- On the Curing of Hides
- Kobold Ironwork
- The Hollow Notebook
- Lake and Pan
- The Cellarman's Hand
- The Lord's Armory
- The Angler's Almanac

Differentiate them with binding, wear, closures, sketches/symbolic cover marks and
materials. No legible generated title text.

### 5.7 Named fish

Create illustrations for:

- The Old King of the Mere
- The Millrace Widow

These are legendary catches and may appear in sheets/journal later. Ordinary fish use
a generic fallback in this first pack.

### 5.8 Location vignettes

Create one wide vignette for each current Floor 1 location:

- Town of Beginnings
- West Field
- Horunka
- Horunka Forest
- Hidden Hollow
- East Hills
- Tolbana
- Town Watch Beat
- Kobold Warrens
- Sunken Spider Den
- Burrow Depths
- Illfang's Chamber

Read `content/floors/1/world.kdl`, bestiary context and the enrichment Floor 1 cards.
The image should communicate the location in one glance without revealing a hidden
fact the location's public identity does not require.

Do not put characters front-and-center; these are place miniatures.

The dungeon locations should visibly relate to the tile themes in §5.12.

### 5.9 UI action glyphs

Make one glyph for every current world verb at the pinned commit, plus the generic
navigation/system glyphs below.

Current verb glyphs:

- travel
- rest
- hunt
- explore
- hang-out
- upgrade
- repair
- write-guide
- copy-guide
- fight-boss
- wait
- buy
- sell
- take-quest
- turn-in
- equip
- use
- read
- set-skill-slot
- set-policy
- npc-service
- tell
- propose
- reply
- withdraw
- leave-party
- announce-raid
- treat
- rest-to-heal
- craft-prosthetic
- battle-move

System glyphs:

- enter
- character
- inventory
- journal
- world
- inspect
- close
- back
- forward
- menu
- target
- aim
- health
- xp
- col
- fatigue
- stress
- warning
- locked
- hidden
- unknown
- visible
- remembered

Enrichment will eventually replace/add verbs (`make`, `fish`, `relax`, etc.). Do not
invent their production art in this initial pack unless the pinned repo already
contains them. The generic fallbacks keep the webgame from blocking.

Glyph rule: a user should distinguish the shape at **20–24 px beside a text label**.
They do not need to communicate alone.

### 5.10 Battle status icons

Create one `status-icon` for each current battle status:

- wasp-venom
- lord-wary
- lord-enraged
- guarding
- dodging
- staggered
- downed
- faint
- winded
- reeling
- collapsed
- disarmed
- shaken
- broken
- protecting
- taunted
- parrying
- stabilized
- bleeding
- poisoned
- burning
- stunned
- slowed
- hasted
- netted
- coated-venom
- flowing
- berserk
- smoke-blind
- hungry
- grieving
- slept-rough
- off-balance
- pinned
- dazed
- armor-cracked
- hamstrung
- braced
- constricted

Related statuses can share a visual family but must not be identical.

Text always accompanies these icons, so prioritize family recognition and state
valence over tiny pictographic cleverness.

### 5.11 World condition icons

Create one for every current world condition:

- well-fed
- peckish
- hungry
- fish-savour
- red-meat-savour
- greens-savour
- sweet-savour
- grain-savour
- dairy-savour
- alert
- jittery
- tipsy
- drunk
- hungover
- craving
- caffeine-withdrawal
- dice-craving
- grieving
- homesick
- in-good-spirits
- worn-down
- broken-nerve
- clean-and-rested
- slept-well
- slept-badly
- slept-rough
- food-poisoned
- warmed-through
- refreshed

Read `content/rules/world/conditions.kdl` before designing them. Do not reduce every
positive condition to a sparkle and every negative one to an exclamation mark.

If a battle status and world condition are semantically the same (`hungry`,
`grieving`, `slept-rough`), one canonical motif may be reused, but both manifest keys
must resolve.

### 5.12 Dungeon kit

The board is square orthographic, **64×64 runtime cells**.

Create the following canonical dungeon assets.

#### Base floor tiles

At least three visually compatible variants each where a variant is requested:

- `floor-worked-stone` ×3
- `floor-rough-stone` ×3
- `floor-wet-stone` ×3
- `floor-packed-earth` ×3

The variants must tile beside each other without obvious seams or repeated edge
features.

#### Walls

Provide a coherent wall system for:

- worked stone;
- rough kobold stone;
- packed earth/burrow.

Use **one documented autotile convention**. Preferred first-pack convention:

- full wall cell;
- edge overlays `n`, `e`, `s`, `w`;
- inner/outer corner overlays `ne`, `nw`, `se`, `sw`;

or an equally clear 16-mask set if you can make it more reliable.

State the convention in `README.md` and manifest metadata. Do not deliver an
undocumented sheet that requires guessing which tile joins which.

#### Doors and traversal

- stone door closed, north/south orientation;
- stone door open, north/south;
- stone door closed, east/west;
- stone door open, east/west;
- crude kobold gate closed/open;
- stairs up;
- stairs down;
- threshold/arch;
- boss doorway.

#### Features

- pillar;
- rubble;
- torch/sconce;
- chest closed;
- chest open;
- dropped-loot marker;
- shallow-water overlay;
- web light;
- web heavy;
- root overlay;
- clawed-earth overlay;
- crude timber brace;
- iron scrap/barricade;
- boss-floor mark/sigil with **no text**.

#### Selection/interaction overlays

Transparent overlays:

- cursor/selected cell;
- reachable path;
- hostile target;
- inspectable;
- exit/route;
- danger;
- current player cell.

Keep these restrained. The UI should not become neon tactics-grid graphics.

#### Fog/knowledge

Do **not** make duplicate art for every fog state.

Provide only:

- a neutral unknown-cell texture/void that works in light and dark surroundings;
- optionally one subtle edge fade.

The webgame handles remembered/desaturated/visible treatment through CSS.

### 5.13 Generic fallbacks

Required:

- fallback/item
- fallback/monster
- fallback/player
- fallback/ingredient
- fallback/fish
- fallback/dish
- fallback/drink
- fallback/book
- fallback/key
- fallback/gear
- fallback/tool
- fallback/furnishing
- fallback/dwelling
- fallback/chest
- fallback/location
- fallback/status
- fallback/action

These should look intentional, not like broken-image placeholders.

## 6. Dimensions

Canonical master dimensions:

| Role | Master | Runtime target | Background |
|---|---:|---:|---|
| `ui-glyph` | 128×128 | 24×24 | transparent |
| `status-icon` | 128×128 | 24×24 | transparent |
| `entity-illustration` ordinary | 512×512 | 128×128 typical | transparent |
| `entity-illustration` boss/location-scale object | 768×768 allowed | 160–192 typical | transparent |
| `location-vignette` | 1024×576 | 512×288 typical | opaque |
| `dungeon-sprite` | 256×256 | 64×64 cell | transparent |
| `dungeon-tile` | 256×256 | 64×64 | opaque or alpha overlay as appropriate |
| `dungeon-overlay` | 256×256 | 64×64 | transparent |

A runtime target is not permission to draw four pixels of information and rely on the
master. Evaluate at target size.

Sprites should fit within the logical cell with a consistent bottom-center anchor.
Large bosses may visually occupy more than one cell later, but this first pack's boss
sprite should still have a 64×64 icon/sprite form for markers. The larger illustration
carries the grandeur.

## 7. Raster rules

- PNG, sRGB.
- RGBA for anything transparent.
- No premultiplied-alpha fringe.
- Transparent masters have at least a small safe margin.
- No watermarks.
- No external stock/copyrighted sprite fragments.
- Lossless optimization is encouraged.
- Indexed PNG is allowed where it is genuinely lossless for the artwork.
- Do not convert the only master to a lossy format.
- Do not upscale a tiny generated image and call it a master.

For generated assets, synthesize original art. Do not scrape or trace Sword Art Online,
Kingdom of Loathing or another game's images.

## 8. Output zip

Return exactly one zip named:

```
aincrad2-webgame-graphics-v1.zip
```

Its root directory is:

```
aincrad2-webgame-graphics-v1/
```

Contents:

```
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
      ... individual optimized runtime illustrations/vignettes ...

  proof/
    style-board.png
    dungeon-9x7.png
    ui-at-size.png
    status-at-size.png
    contact-sheets/
      ...
```

You may add subdirectories under the named ones. Do not rename the top-level contract.

### 8.1 `PACK.json`

Exact top-level shape:

```json
{
  "format": 1,
  "pack": "aincrad2-webgame-graphics-v1",
  "source": {
    "repository": "joshuarli/aincrad2",
    "ref": "enrichment",
    "commit": "dceb9fe064785a5f588158daef146f8ff5760954"
  },
  "dungeon_cell_px": 64,
  "assets": [],
  "atlases": []
}
```

Every asset entry:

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

- `key` unique.
- Paths are relative to pack root and use `/`.
- `master` always exists.
- If an asset lives in an atlas, `atlas` names the atlas id and `rect` is
  `[x,y,width,height]` in physical pixels.
- If an entity illustration stays as an individual runtime PNG, `runtime` names it and
  `atlas`/`rect` are null.
- Dungeon sprites have `anchor`, in runtime pixel coordinates, normally bottom center
  such as `[32, 60]`.
- Tiles normally have null anchor.
- Aliases are presentation keys only, never numeric ids.
- Do not list proof/contact sheets as game assets.

Atlas entry:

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

The separate `runtime/*.json` metadata must agree with `PACK.json`.

### 8.2 Atlas packing

Required atlases:

- `ui`: UI glyphs.
- `status`: battle status + world condition icons.
- `dungeon`: tiles, overlays, player/monster dungeon sprites and fallbacks used on the
  board.

Entity illustrations and location vignettes may remain individual optimized PNGs.
There is little value in forcing 512-pixel paintings into one enormous sheet.

Atlas rules:

- power-of-two dimensions are preferred but not mandatory;
- maximum 4096×4096 per atlas; split if required;
- at least 2 physical pixels padding between runtime sprites;
- duplicate/extrude edge pixels for opaque tile regions if your packing method needs it
  to avoid sampling bleed;
- no rotation during packing;
- metadata coordinates exact.

### 8.3 `runtime/*.json`

Use this simple shape:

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

Keys must match `PACK.json`.

## 9. README

`README.md` is short and practical. It must state:

- art direction in one paragraph;
- source repo/commit;
- master/runtime dimensions;
- dungeon projection/cell size;
- wall/autotile convention;
- atlas padding convention;
- how aliases are used;
- that individual masters are canonical and atlases derived;
- any genuinely necessary caveat.

Do not write an art essay.

## 10. Provenance

`PROVENANCE.md` must say what was generated/painted/edited for this task and what tools
were used.

Do not include third-party copyrighted source images in the zip.

If you used a public-domain or permissively licensed texture/brush asset, list its
source and license precisely. Prefer needing none.

Do not claim a license on the game/repository itself.

## 11. Quality gates

Before zipping, run your own checks.

### 11.1 Completeness

- every required asset in §5 has a manifest key;
- every manifest path exists;
- no duplicate key;
- no runtime numeric id in a key;
- no accidental canon cast portrait;
- all three required atlases exist and metadata matches.

### 11.2 Dimensions

- every master exactly matches the role's allowed dimensions;
- every atlas rect lies inside its image;
- no atlas rect overlaps another including padding;
- dungeon runtime cells are 64×64;
- glyph/status runtime entries are 24×24.

### 11.3 Alpha

For transparent assets:

- corners are transparent unless the art intentionally touches them;
- no white/black matte halo;
- silhouette is not cut by crop.

### 11.4 Small-size visual test

`proof/ui-at-size.png` must show every UI glyph at 24×24 beside its real text label.
`proof/status-at-size.png` must show every status/condition at 24×24 beside its real
label.

The proof labels are not part of the game assets, so render them with a normal clean
font in the proof image rather than asking the image model to spell them.

If two adjacent icons are indistinguishable at 24 px, revise one.

### 11.5 Dungeon test

`proof/dungeon-9x7.png` is built from the final `runtime/dungeon.png` rectangles, not a
separate painting.

It must read at native 576×448 without zoom.

Check:

- player is obvious;
- kobold is obvious;
- walls/floor are obvious;
- open/closed door differ;
- stairs differ from floor;
- chest reads as a feature;
- water/web do not erase the terrain;
- selection/target overlays do not cover the sprite;
- unknown cells do not reveal what is under them.

### 11.6 Cohesion

Put all monster illustrations on one contact sheet. If one looks like it came from a
different game, revise it.

Do the same for:

- location vignettes;
- current items + enrichment signature objects;
- dungeon sprites;
- UI/status language.

### 11.7 Specificity

The kobold ranks must differ by real content/equipment cues, not hue shifts.

Town of Beginnings, Horunka and Tolbana cannot be the same fantasy town with different
roof colors.

Town Watch Beat, Kobold Warrens, Sunken Spider Den and Burrow Depths must share one
dungeon system while reading as different layers through overlays/material.

Hollow Amber cannot be "generic glowing gem" if the content suggests a more grounded
piece; the Old King's Scale cannot be a random dragon scale; the Coat of Midnight
should feel like a rare early-floor garment, not endgame cosmic armor.

### 11.8 Restraint

The webgame is still a document. Location vignettes and illustrations must leave
visual room for prose and controls.

Avoid filling every asset with:

- magical particles;
- backlights;
- complex decorative frames;
- high-frequency texture;
- dramatic perspective.

A quiet asset that reads is better.

## 12. How to use the content reference

The repository is the authority for physical details.

For monsters:

- read the bestiary KDL;
- read mirrored battle species/equipment;
- read boss patterns/equipment for Illfang;
- let equipment/body plan distinguish silhouettes.

For items:

- read current world item definitions and mirrored battle equipment where available;
- preserve the difference between world item name and battle implementation without
  inventing mechanics.

For locations:

- read `world.kdl`;
- read which encounters live there;
- read Floor 1 enrichment cards for waters, dwellings, chests/vistas only as
  atmosphere;
- do not put every future feature into the vignette.

For statuses/conditions:

- read their actual modifier/description text;
- design the icon for the state, not merely its name.

If a detail is not specified, choose the plainest grounded fantasy answer consistent
with the art direction. Do not invent lore the image cannot justify.

## 13. Floor 1 visual grammar

Use these distinctions.

### Town of Beginnings

Ordered starter city, broad enough to receive thousands, stone/wood public square,
functional rather than rich. It is not a royal capital.

### West Field

Open first-floor grassland and road, low danger at first glance, exposed sky/edge
feeling.

### Horunka

Smaller, quieter village; working place, close to forest and ordinary food/lodging.

### Horunka Forest

Close trunks, green/brown, nepent/wolf territory, paths disappearing quickly.

### Hidden Hollow

Concealed, enclosed, amber/roots/stone clues; attractive and slightly uncanny, not a
magic crystal cave.

### East Hills

Wind and height, scrub/grass/rock, wasps and wolves, long views.

### Tolbana

More established frontier town at the approach to the labyrinth; smithing/trade/raid
staging energy without becoming a metropolis.

### Town Watch Beat

Worked old defensive stone: watch posts, stairs, old doors, masonry.

### Kobold Warrens

The same architectural ancestry roughened by occupation: braces, scrap iron, crude
barricades, weapon storage.

### Sunken Spider Den

Damp, lower, webbed, shallow water and slick stone. Do not add giant fantasy crystals.

### Burrow Depths

Earth and root intruding into stone, clawed cuts, narrower/rougher paths.

### Illfang's Chamber

Broad, deliberate boss space; cut stone, iron, enough red/rust accent to signal the
lord without covering everything in banners.

## 14. Monster differentiation

### Nepents

Little Nepent and Flowering Nepent are the same ecological family, but flowering must
read at sprite size through the bloom and body silhouette, not just flower color.

### Wolves

Dire Wolf and Hill Wolf must differ in build/coat/posture. Do not make one a scaled
copy.

### Kobolds

Shared species grammar, distinct rank:

- Sentry: early spear/watch silhouette.
- Guard: heavier defensive presence.
- Trooper: more martial/equipped.
- Vanguard: aggressive forward-weighted equipment/posture.
- Sentinel: elite silhouette and recognizable polearm/plate cues.

Read the actual battle equipment before finalizing.

### Illfang

Read every boss asset/content reference. His weapon/phase identity should survive the
illustration even if the small dungeon marker simplifies it.

## 15. UI/status design grammar

UI and status art is not a separate flat-vector product pasted onto painted game art.

Use the same ink grammar simplified:

- one dominant silhouette;
- at most one supporting mark;
- no tiny internal illustration;
- mostly monochrome/duotone;
- positive/negative semantic color can be applied by CSS, so do not depend on color
  baked into the icon.

Where two states form a progression, make them a family:

```
peckish → hungry
tipsy → drunk → hungover
slept-well / slept-badly / slept-rough
guarding / parrying / braced
staggered / reeling / downed / collapsed
```

They still need distinct silhouettes.

## 16. What not to draw yet

Do not spend the pack on work the initial webgame cannot use well:

- cast portraits;
- procedural/random-player portrait sets;
- Floors 2–10;
- every ordinary Floor 1 fish;
- every dish/drink;
- every dwelling interior;
- every battle technique;
- every weapon type as a bespoke icon when the current item art already covers the
  player's equipment;
- animated sprite frames;
- VFX sheets;
- audio;
- logos/marketing art;
- a giant world map;
- isometric maps;
- UI mockups instead of assets.

The generic fallbacks and semantic text cover the rest.

## 17. Final check against the webgame

Imagine the finished pack in this page:

```
AINCRAD                                  Floor 1 · Day 3 · 16:20

HARUTO                 HORUNKA FOREST
Level 4                [small location vignette]
HP ...
Anneal Blade           The trees close over the old road...

[conditions]            You hear movement ahead.

                        [Ruin Kobold illustration]
                        Ruin Kobold Sentry
                        wounded · guarding
                        preparing: Low Sweep

                        [Horizontal Slash] [Guard] [Withdraw]

                        ┌ tile dungeon board when appropriate ┐
                        │ ...                                 │
                        └─────────────────────────────────────┘
```

The art must make this page richer without turning it into a collage. If a 512-pixel
monster painting demands half the viewport to justify itself, it is wrong for this
pack.

## 18. Deliverable

Return **only the final zip file**:

```
aincrad2-webgame-graphics-v1.zip
```

Do not return a prose explanation in place of it.

The zip must be usable without contacting you again: canonical masters, manifest,
runtime atlases, metadata, proof sheets, README and provenance all included.
