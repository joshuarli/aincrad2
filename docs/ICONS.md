# Icons

Small pictures for the things of the world: what a person can hold, and what they
can meet. They appear in the report beside a name, at the size of a line of text or a
little larger. They are not illustrations. An icon's job is to let the eye sort a
list before it reads it, and then to say one thing about where the thing is from.

## 1. The idea: shapes, materials, recipes

Nobody draws an icon for each item. There are three layers, and only the first is
drawing.

- **A shape** is one drawing of one kind of thing: a sabre, a greave, a hide, a fish,
  a bottle, a wolf. It is drawn once, with care, and has no colours of its own. It
  has up to three **slots** that take a material: for a sabre, the blade, the grip
  and the fitting.
- **A material** is three tones of one substance: kobold iron, red scale, ash wood,
  boar hide, lapis. The set is small and shared by every icon in the castle. It
  follows the ladder in [CASTLE.md](CASTLE.md) §6, so that a thing's colours say which
  stratum made it.
- **A recipe** is one line of data: this item is that shape in these materials. A
  recipe is written from the item's description, and should be derivable from it. If
  the description says a grip is scaled in red plate, the grip is red scale.

A hundred and forty shapes and thirty materials give more icons than the castle has
items, all plainly from one hand. A new floor costs a few materials and perhaps ten shapes.

## 2. How it should look

The register is a hand-coloured woodcut: a herbal, a field-guide plate, a heraldic
charge. Things drawn plainly by someone who knew what they were for, and engraved
rather than outlined. The report around them is quiet, serif and ruled in thin lines;
an icon has to sit in it like a figure in a printed page, not like a sticker.

*Why this changed.* The first version of this section asked for flat fills, one even
outline and "no texture". Drawn that way the shapes read as clip art, rounder and
heavier than anything else on the page. The set now has a hairline outline, engraved
shading in the shape's own ink, and it was judged against the report itself, not on a
contact sheet alone.

- **Grid.** A 24 by 24 design box, written on a 240 unit grid so that a line can be
  a tenth of a unit. Points sit on a twentieth of a design unit. The drawing keeps
  one unit clear on every side; `tools/icons/bounds.py --fix` slides and shrinks what
  overshoots at the end of the build.
- **It reads at 24 pixels.** The report shows an icon at about the height of a line of
  text. Judge every shape by its silhouette filled solid black at 16 pixels. If two
  shapes cannot be told apart that way, one of them is wrong. Detail that disappears
  at that size is the engraving's job, not the silhouette's, and costs nothing when it
  is lost.
- **Engraved, not flat.** Tone comes from short hatching strokes (class `h`) in the ink
  colour that follow the form, and small light strokes (`la`, `lb`, `lc`) in the
  material's light tone. No gradient, blur, glow or drop shadow, no text, and no
  transparency except the plate behind.
- **One thin outline.** A dark line round the silhouette, in the ink colour, a deep
  brown, never black. It is drawn as a stroke painted behind the fill (`paint-order:
  stroke`), so overlapping pieces of one slot have one outline, only its outer half
  shows, and it stays thin where a thicker line would blur at 24 pixels. Inner pieces
  that must not be outlined (a wash, a seam) carry class `in`; solid ink forms (an eye,
  a hole) are class `k`.
- **Three tones a material.** Base, a shade and a light. Light comes from the upper
  left on every icon.
- **Hard things are straight, soft things are curved.** Metal, joinery and bone are
  drawn with straight edges and crisp corners. Hide, cloth, food, plants, fish and glass
  are drawn with long flowing curves; a hide vest with a squared outline reads as a
  card, a fish drawn from polygons reads as a kite.
- **Composition.** Long things lie on the diagonal from lower left to upper right,
  with the hand's end at the lower left. Everything else sits upright and centred, a
  little below the middle so it has ground under it.
- **A creature is a face, not a body.** Every monster is drawn as a head portrait, like
  an erased head on a coat of arms: no shoulders, limbs, held weapons or tails. A whole
  animal at this size is a smudge of legs, and a bust with a weapon is a body in all but
  name. Variants of one kind (kobold spear from kobold axe) differ by what the head
  carries: helm, crest, ear, scar, colour. A creature faces left, neither bares its
  teeth nor looks at the viewer. Symmetric arthropods (spider, beetle, crab, wasp,
  moth, cicada, bat and the like) are drawn face-on instead, since a profile says
  nothing about them.
- **Proportion.** True, a little sturdy. A sword's blade is as long as a blade is.
- **Nothing is said twice.** Rarity is the plate's border and is the report's to
  draw. Quality, plus and wear are never in the drawing.
- **The plate.** Every icon sits on a small rounded square of one warm pale ground. The
  plate is the same pale ground in the light theme and the dark, so that a material's
  colour means one thing wherever it is seen; in the dark theme the report dims the whole
  picture by an eighth so that the plate is not the brightest thing on the page.

Not wanted: sparkle, speed lines, cute, gore, skulls for danger, glossy game-store
gems, anything that reads as an emoji, anything that reads as a photograph.

## 3. Colour

- About fifty materials for the whole castle, about thirty for the Lowlands. The
  first estimate of twelve was for things made; the Lowlands also have fish, food,
  fur, scale, leaf, bloom and glass, each of which wants its own colour. Muted and
  earthy; a material is the colour the stuff is, in shade, not the colour of its name.
- Within a stratum the materials sit near each other; strata differ. The Lowlands are
  bog iron, bronze, cowhide, linen, ash, oak, horn, wolf grey, boar brown, leaf, silver,
  red scale and the rest of `content/icons/palette.kdl`.
- One or two materials on a floor may be stronger than the rest, where the floor has
  a thing that colour: the lapis of floor 2, a nepent's bloom. They are for that
  thing.
- Every tone is checked against the plate and against the ink. A light that
  disappears into the plate, or a shade that disappears into the outline, is moved.
- No pure black, no pure white, no fully saturated colour.

## 4. Where it lives

```
content/icons/
  palette.kdl          pack "codex": the ink, the plate, and every material
  shapes/<name>.svg    one shape each
content/floors/<n>/codex.kdl   an `icon` line beside each thing's description
content/{apothecary,larder}/codex.kdl, content/rules/codex/*.kdl
                               the same, for the things that belong to no one floor
tools/icons/                   the scripts the shapes were drawn with (see its README)
```

A shape is one SVG with `viewBox="0 0 240 240"` holding only absolute-command paths. It
names no colour. Each filled path carries one class: `a`, `b` or `c` for a slot's
base tone (add `in` for a piece with no outline), `a-shade` or `a-light` (and so for `b`
and `c`) for its other tones, `k` for ink, `h` for hatching, `la`/`lb`/`lc` for light strokes
in a slot's light tone and `ink` for a detail line. The file's first comment says what
each slot is: `<!-- a: blade  b: grip  c: guard and pommel -->`. Cardinal refuses anything
else, and rewrites the markup in a canonical form.

The drawings are not edited by hand. `tools/icons/*.py` make them (splines, hatching that
follows the form, a height field that decides where the light falls), `recipes.py` holds
every recipe and writes the `icon` lines, and `build.sh` regenerates all of it.

```kdl
// content/icons/palette.kdl
pack "codex"

ink "#3a2e26"
plate "#efe6d2"
material "bog-iron" base="#6a6d70" shade="#5e5e5e" light="#8a8f94"
```

```kdl
// content/floors/1/codex.kdl, beside the description
item "Tolbana Iron Sabre" "A plain curved blade..."
icon "Tolbana Iron Sabre" shape="sabre" a="steel" b="oak" c="bog-iron"
```

An `icon` line names an item or a creature of the world pack, a shape that exists,
and a material for every slot that shape uses and no other. A thing has one icon. Cardinal
refuses the rest. `codex-gaps` lists what has no icon once a pack has any shapes.
The icons are part of the codex pack, which the world's fingerprint does not include.

The report writes each shape the page uses once as a `<symbol>` and each recipe once as
a rule that sets its slot colours as custom properties. A mention carries nothing: the
entry it opens says `data-icon`, and the page's script draws a small `<svg>` with a `<use>`
in front of the name, and a larger one in the dialog's head. A report with several hundred
distinct things pays for the shapes it shows, and a line of rule for each recipe.

## 5. Judging a set

One icon cannot be judged alone. Every change is looked at on a contact sheet: every
shape in a neutral material at 16, 24 and 48 pixels, then every recipe of a floor in
rows by kind, on the plate, and then the report itself, in both its themes (`tools/icons/sheet.py`). Looked at, as a picture,
not read as markup.

The questions, in order:

1. Squint. Can the kinds be told apart? Sword from sabre from rapier; hide from
   pelt; draught from tonic.
2. Does the sheet look like one person drew it? Line weight, light, how much each
   icon fills its box.
3. Cover the names. Can a floor's row be told from another floor's by its colours?
4. Does anything look like it came from a different game?
