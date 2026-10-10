# Icons

Small pictures for the things of the world: what a person can hold and what they can
meet. They appear in the report beside a name, at the size of a line of text or a little
larger. They are not illustrations. An icon lets the eye sort a list before it reads it,
then says one thing about where the thing is from.

## 1. Shapes, materials, recipes

Nobody draws an icon per item. Three layers, and only the first is drawing.

- **A shape** is one drawing of one kind of thing (a sabre, a greave, a hide, a fish, a
  wolf), drawn once, with no colours of its own. It has up to three **slots** that take
  a material: for a sabre, the blade, the grip and the fitting.
- **A material** is three tones of one substance (kobold iron, red scale, ash, boar
  hide, lapis). The set is small and shared by every icon, and follows the ladder in
  [CASTLE.md](CASTLE.md) §6 so a thing's colours say which stratum made it.
- **A recipe** is one line of data: this item is that shape in these materials. It is
  derived from the item's description: if the description says a grip is scaled in red
  plate, the grip is red scale.

`content/icons/shapes/` holds about 280 shapes and `palette.kdl` about 60 materials;
they draw every item and creature of the ten floors. A new floor costs a few materials
and perhaps ten shapes.

## 2. How it should look

The register is a hand-coloured woodcut: a herbal, a field-guide plate, a heraldic
charge. The report around it is quiet, serif and ruled in thin lines; an icon sits in
it like a figure in a printed page, not like a sticker. Flat fills with one even outline
read as clip art, so the set has a hairline outline and engraved shading in the shape's
own ink, and is judged against the report itself, not on a contact sheet alone.

- **Grid.** A 24 by 24 design box written on a 240 unit grid (a line can be a tenth of a
  unit). The drawing keeps one unit clear on every side; `tools/icons/bounds.py --fix`
  slides and shrinks what overshoots at the end of the build.
- **It reads at 24 pixels.** Judge every shape by its silhouette filled solid black at
  16 pixels. If two shapes cannot be told apart that way, one is wrong. Detail that
  vanishes at that size is the engraving's job and costs nothing when lost.
- **Engraved, not flat.** Tone comes from short hatching strokes (class `h`) in the ink
  colour that follow the form, and small light strokes (`la`, `lb`, `lc`) in the
  material's light tone. No gradient, blur, glow, drop shadow, text or transparency
  (except the plate behind).
- **One thin outline** in the ink colour, a deep brown, never black. It is a stroke
  painted behind the fill (`paint-order: stroke`), so overlapping pieces of one slot share
  one outline and only its outer half shows. Inner pieces that must not be outlined (a
  wash, a seam) carry class `in`; solid ink forms (an eye, a hole) are class `k`.
- **Three tones a material**: base, shade, light. Light comes from the upper left on
  every icon.
- **Hard things are straight, soft things curved.** Metal, joinery and bone have
  straight edges and crisp corners. Hide, cloth, food, plants, fish and glass have long
  flowing curves.
- **Composition.** Long things lie on the diagonal from lower left to upper right, the
  hand's end at the lower left. Everything else sits upright and centred, a little below
  the middle.
- **A creature is a face, not a body.** Every monster is a head portrait, like an erased
  head on a coat of arms: no shoulders, limbs, held weapons or tails. Variants of one
  kind differ by what the head carries (helm, crest, ear, scar, colour). A creature
  faces left, neither bares its teeth nor looks at the viewer. Symmetric arthropods
  (spider, beetle, crab, wasp, moth, bat and the like) are drawn face-on.
- **Proportion.** True, a little sturdy.
- **Nothing is said twice.** Rarity is the plate's border and is the report's to draw.
  Quality, plus and wear are never in the drawing.
- **The plate.** Every icon sits on a small rounded square of one warm pale ground, the
  same in the light and dark themes so a material's colour means one thing everywhere;
  in the dark theme the report dims the whole picture (`brightness(.88)`) so the plate
  is not the brightest thing on the page.

Not wanted: sparkle, speed lines, cute, gore, skulls for danger, glossy game-store gems,
anything that reads as an emoji or a photograph.

## 3. Colour

- Muted and earthy. A material is the colour the stuff is, in shade, not the colour of
  its name. Things made want few; fish, food, fur, scale, leaf, bloom and glass each
  want one of their own.
- Within a stratum the materials sit near each other; strata differ.
- One or two stronger materials per floor, where the floor has a thing that colour (the
  lapis of floor 2, a nepent's bloom), are for that thing.
- Every tone is checked against the plate and the ink: a light that vanishes into the
  plate, or a shade that vanishes into the outline, is moved.
- No pure black, no pure white, no fully saturated colour.

## 4. Where it lives

```
content/icons/
  palette.kdl          pack "codex": the ink, the plate, and every material
  shapes/<name>.svg    one shape each
content/floors/<n>/codex.kdl   an `icon` line beside each thing's description
content/{apothecary,larder,garden}/codex.kdl, content/rules/codex/*.kdl
                               the same, for the things that belong to no one floor
tools/icons/                   the scripts the shapes are drawn with (see its README)
```

A shape is one SVG with `viewBox="0 0 N N"` (24 to 1000; the shipped shapes use 240)
holding only absolute-command paths (`M L H V C Q Z`). It names no colour. Each path has
a class:

| Class | Meaning |
|---|---|
| `a`, `b`, `c` | a slot's base tone (add `in` for a piece with no outline) |
| `a-shade`, `a-light` (likewise `b`, `c`) | the slot's other tones |
| `la`, `lb`, `lc` | light strokes in a slot's light tone |
| `k`, `h`, `ink` | solid ink, hatching, a detail line |

The file's first comment says what each slot is: `<!-- a: blade  b: grip  c: guard -->`.
Cardinal refuses anything else (`crates/cardinal/src/icons.rs`) and rewrites the markup in
a canonical form.

The drawings are not edited by hand. `tools/icons/*.py` make them, `recipes.py` and the
`recipes_*.py` modules hold every recipe and write the `icon` lines, and `build.sh`
regenerates all of it.

```kdl
// content/icons/palette.kdl
pack "codex"
ink "#3a2e26"
plate "#efe6d2"
material "bog-iron" base="#6a6d70" shade="#5e5e5e" light="#8f8f8b"
```

```kdl
// content/floors/1/codex.kdl, beside the description
item "Tolbana Iron Sabre" "A plain curved blade..."
icon "Tolbana Iron Sabre" shape="sabre" a="bog-iron" b="cowhide" c="bog-iron"
```

An `icon` line names an item or a creature of the world pack, a shape that exists, and a
material for every slot that shape uses and no other. A thing has one icon. Cardinal
refuses the rest; `codex-gaps` lists what has no icon once a pack has any shapes. Icons
are part of the codex pack, which the world's fingerprint does not include.

The report writes each shape the page uses once as a `<symbol>` and each recipe once as
a rule that sets its slot colours as custom properties. A mention carries nothing; the
entry it opens says `data-icon`, and the page's script draws a small `<svg>` with a
`<use>` before the name and a larger one in the dialog's head.

## 5. Judging a set

One icon cannot be judged alone. Look at a contact sheet (`tools/icons/sheet.py`): every
shape in a neutral material at 16, 24 and 48 pixels, then every recipe of a floor in
rows by kind, then the report itself in both themes. Look at it as a picture, not as
markup. The questions, in order:

1. Squint. Can the kinds be told apart (sword from sabre from rapier, hide from pelt,
   draught from tonic)?
2. Does the sheet look like one person drew it (line weight, light, how much each icon
   fills its box)?
3. Cover the names. Can a floor's row be told from another's by its colours?
4. Does anything look like it came from a different game?
