# Task: draw and wire the icons for floors 4 to 10 (and the whimsy things of floors 1 to 3)

You are working in the Rust repository at `/Users/josh/d/aincrad2` (a deterministic life simulation of a floating
castle of a hundred floors; read `AGENTS.md` at the repo root and obey it: no formatters, no clippy work, no
`git push`, no new dependencies, never use floats in the simulation crates). The words of floors 1 to 10 are finished.
**What is missing is pictures.** Every item and every creature of the world pack should have a small icon, and about
1,240 do not. You are making them. You do not change any game rules, numbers, descriptions or names.

## What an icon is

A small picture shown beside a name in the HTML report, at about the height of a line of text. An icon is **not
drawn per item**. There are three layers, and only the first is drawing:

1. **A shape**: one SVG drawing of one kind of thing (a sabre, a greave, a hide, a fish, a bottle, a wolf head),
   drawn once with care, with no colours of its own and up to three **slots** `a`, `b`, `c` that take a material.
2. **A material**: three tones (base, shade, light) of one substance (bog iron, bronze, cowhide, linen, ash, oak,
   horn, red scale ...). The set is shared by the whole castle; `content/icons/palette.kdl` holds all of them.
3. **A recipe**: one line of data saying this thing is that shape in these materials:

```kdl
item "Tolbana Iron Sabre" "A plain curved blade..."
icon "Tolbana Iron Sabre" shape="sabre" a="steel" b="oak" c="bog-iron"
```

An `icon` line names an item or creature of the world pack, a shape that exists, and **a material for every slot that
shape uses and no other**. A thing has exactly one icon. A recipe should be derivable from the thing's description
(if the description says the grip is scaled in red plate, the grip is red scale). Most of your work is writing
recipes with the shapes and materials that already exist (137 shapes, 25 materials); you draw a **new shape** only
when no existing one reads as the thing, and add a **new material** only when a floor has a colour the palette lacks.
A new floor costs roughly a few materials and perhaps ten shapes. Prefer reuse.

Read `docs/ICONS.md` in full before you start: it is the design spec (register, grid, outline, tones, creature
conventions, how to judge a set). The essentials follow, but the document wins on any disagreement.

## Look

- Hand-coloured woodcut: a herbal, a field-guide plate, a heraldic charge. Plain, engraved, not outlined clip art.
- **Reads at 24 px.** Judge every shape by its silhouette filled solid black at 16 px; if two shapes cannot be told
  apart that way, one is wrong. Fine detail belongs to the engraving and may be lost.
- Design box 24 x 24, written on a 240 unit grid (`viewBox="0 0 240 240"`), one unit of margin kept clear on every side
  (`tools/icons/bounds.py --fix` slides and shrinks overshoots).
- One thin dark ink outline (deep brown, never black), engraved hatching (class `h`) in ink following the form,
  small light strokes (`la`, `lb`, `lc`) in the material's light tone. **No** gradient, blur, glow, drop shadow, text,
  or transparency (except the plate behind).
- Light from the upper left. Hard things (metal, joinery, bone) are straight with crisp corners; soft things (hide,
  cloth, food, plants, fish, glass) are long flowing curves.
- Long things lie on the diagonal, hand end at lower left. Everything else sits upright, centred, a little low.
- **A large creature is a head**, in profile or three quarters, facing left, no bared teeth, not looking at the viewer
  (a wolf, boar, bull, ape, hound, crocodile, kobold, elf). Small creatures recognised by whole shape (wasp, moth,
  worm, serpent, spider, bat, crab, beetle, scorpion) are drawn whole.
- Nothing is said twice: rarity is the plate's border (the report draws it); quality, plus and wear are never drawn.
- Not wanted: sparkle, speed lines, cute, gore, skulls for danger, glossy gems, anything that reads as an emoji or a photograph.
- Materials are muted and earthy, three tones each, a colour the stuff *is* in shade, not the colour of its name. No pure
  black or white, no fully saturated colour. Check every tone against the plate (`plate "#efe6d2"`) and ink
  (`ink "#3a2e26"`): a light that disappears into the plate or a shade that disappears into the ink gets moved.
  Within a stratum materials sit near each other; floors 4 to 10 should be told apart from each other by colour
  (floor 4 water and pale limestone and reed; 5 dry grey, ash and bone; 6 red and white quarry stone; 7 warm coast,
  palm, coral, red sand; 8 black water, bark, resin amber; 9 black basalt, wet wool, heather, red petal; 10 lacquer red,
  bamboo green, white cord, dark iron).

## Shape file format

One SVG per shape in `content/icons/shapes/<name>.svg` (lowercase letters, digits, dashes), holding only absolute-command
paths and no colours. The first comment says what each slot is: `<!-- a: blade  b: grip  c: guard and pommel -->`.
Each filled path carries one class: `a`/`b`/`c` (slot base tone; add `in` for a piece with no outline), `a-shade`/`a-light`
(and the same for b, c), `k` ink, `h` hatching, `la`/`lb`/`lc` light strokes, `ink` a detail line. The cardinal compiler
refuses anything else and rewrites the markup canonically. **Do not hand-edit shapes**: they are generated.

## Tooling (already in the repo, read `tools/icons/README.md`)

```
tools/icons/author.py, sp.py            writing a shape: splines, polygons, hatching, stitching, ribbons
tools/icons/engrave.py, engrave2.py     form-driven engraving (height field gives the light; strokes follow form)
tools/icons/weapons3, worn, waters, c_* (creatures), f_* (larder, table, kit, household), d_eight*, wolf_head
                                        one script per family: copy their method for your new family
tools/icons/materials.py, mkpalette.py  materials, three tones derived from a base colour
tools/icons/recipes.py                  EVERY recipe lives here; it rewrites the `icon` lines in the codex files
tools/icons/sheet.py, shot.js           contact sheets (neutral material at 16/24/48 px; recipes by floor; report context, both themes)
tools/icons/bounds.py                   every shape must keep the margin
tools/icons/build.sh                    regenerates palette.kdl and every shape (add your new scripts to its list)
```

Add new shape scripts as new files (for example `c_water.py`, `c_stone.py`, `f_upper.py`); add new materials in
`materials.py` and regenerate the palette. **Do not change existing shapes or materials** (floors 1 to 3 are tuned
and judged); if you must, say why.

`recipes.py` currently covers **floors 1 to 3 only**. Extend its `FILES` list with
`floors/4..10/codex.kdl` and with `floors/1..10/whimsy-codex.kdl`, add a recipe for every thing, and run
`python3 recipes.py` (checks nothing is missing or unused) then `python3 recipes.py --write` to write the `icon` lines
into the codex files beside each `item`/`creature` line. It keeps every non-`icon` line of those files, so the
descriptions, `sign` and `eats` lines stay as they are.

## The work: what has no icon

Run this to list exactly what is missing (it prints one line per thing, then a count):

```
RUSTC_WRAPPER= CARGO_TARGET_DIR=/tmp/a2-icons cargo build -p a2-cardinal   # RUSTC_WRAPPER= avoids a broken compile cache wrapper
/tmp/a2-icons/debug/a2-cardinal codex-gaps content
```

Expect lines of the form `item X has no icon` and `creature X has no icon`, and a final `N unsaid`. At the time of
writing N is 1,242 and every remaining line is an icon line. By floor and kind:

| Floor | items | creatures | notes |
|---|---:|---:|---|
| 1, 2, 3 (each) | 30 | 0 | only the whimsy larder: 16 foraged ingredients, 9 dishes, 5 drinks (in `whimsy-codex.kdl`) |
| 4 to 10 (each) | 114 to 116 | 13 | everything on the floor, see below |

Per upper floor the 114 to 116 items break down as about: 41 ingredients, 23 foods, 10 drinks, 22 weapons (shop gear
plus boss trophies), 9 armour, 9 consumable remedies/draughts, 9 books, 9 keys (boss parts), 7 raw materials, 6 to 9
keepsakes, 3 furnishings, 2 field tools. Totals across the pack: 336 ingredients, 188 foods, 85 drinks, 156 weapons,
63 armour, 63 consumables, 63 books, 63 keys, 49 materials, 50 keepsakes, 21 furnishings, 14 tools, 91 creatures.

Creatures per floor (use `docs/floors/NN-*.md` for the look of each kind): 4 fish-men, crabs, turtles, serpents, a
heron, a leech, a drip eel; 5 skeletons and grave soldiers, jackals, scorpions, beetles, a moth, gargoyle and stone
page, reavers; 6 golems, lizards, a salamander, a gecko, a tick, bats, kites and vultures, a centipede, a mason;
7 lizard-men, crocodiles, a monitor, crabs, a turtle, a skate, jackals, apes; 8 apes, serpents, a mantis, a hornbill,
a beetle, spiders, a cicada, a turtle, a centipede; 9 wyverns, hounds, a ram, a spider, a crawler, a vulture, dark
elves, a door bearer; 10 snakefolk, ashigaru, a samurai, constrictors and serpents, boars, a bell spider, stoneguard.
Existing creature shapes (wolf, boar, bull, spider, wasp, moth, bat, serpent, worm, burrower, elf-lancer,
elf-cloaked, elf-sentinel, treant, warden, kobold weapon shapes ...) should be reused where they fit; most of the
rest need new heads or whole small forms.

Item kinds are in the pack, e.g. `kind "weapon"` with a `weapon-type` (mace, halberd, greataxe, greatsword, war-pick,
spear, staff ...). Pick the shape from the weapon type (existing: sword, sabre, rapier, spear, halberd, greataxe,
greatsword, mace, hammer, hatchet, pick, staff, rod, knife, kobold-* ...) and materials from the description in the
codex and the floor book.

## Where to read what a thing is

- `content/floors/<n>/codex.kdl` and `whimsy-codex.kdl`: the description of every item and creature (what it is made of
  and from where). Recipes must follow these.
- `docs/floors/NN-name.md`: the floor book (country, creatures, what people make); use it for look and palette.
- `docs/CASTLE.md` section 6 ("what things are made of"): the material ladder, so colours say which stratum made a thing.
- `content/icons/palette.kdl`: the materials that exist. `content/icons/shapes/`: the shapes that exist.

## Judging (do this, as pictures, not as markup)

One icon cannot be judged alone. After each family and each floor, render contact sheets with `tools/icons/sheet.py`
and look at them (`node tools/icons/shot.js out.html out.png 1100 light`, then also `dark`). In order:

1. Squint. Can the kinds be told apart? (sword / sabre / rapier; hide / pelt; draught / tonic; crab / beetle.)
2. Does the sheet look like one person drew it? Line weight, light, how much each icon fills its box.
3. Cover the names. Can a floor's row be told from another floor's by colour?
4. Does anything look like it came from a different game?

Fix what fails before moving on. Also run `python3 tools/icons/bounds.py` (every shape keeps the margin).

## Verification (narrow checks, do not run the full gate)

```
python3 tools/icons/recipes.py             # nothing missing, nothing unused
/tmp/a2-icons/debug/a2-cardinal codex-gaps content   # must end in "0 unsaid"
/tmp/a2-icons/debug/a2-cardinal build-codex content -o /tmp/codex.pack   # the codex pack still compiles
/tmp/a2-icons/debug/a2-cardinal build content -o /tmp/world.pack         # the world pack is unchanged and compiles
```

Do **not** run `make ci`, the whole test suite, formatters or release builds. `content/ids.lock` should not change from
icon work (icons are in the codex pack, which the world's fingerprint does not include); if it does, stop and find out why.

## Rules and hand-off

- Work one floor at a time, lowest first, and commit each finished floor (shapes, palette, recipes, `icon` lines) on its
  own with a plain message. Do not push.
- Do not edit descriptions, names, items, numbers, floor books, `CASTLE.md` or anything outside `content/icons/`,
  `tools/icons/`, and the `icon` lines of the codex files. Another person owns the rest.
- If a description is too vague to derive a recipe, choose the plain reading and note it; do not edit the description.
- Report at the end, in a few lines: how many shapes and materials you added (and which), anything you reused that you
  think looks wrong, anything in `ICONS.md` that the work showed to be wrong or thin, and the final `codex-gaps` line.
