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

Seventy shapes and thirty materials give more icons than the castle has items, all
plainly from one hand. A new floor costs a few materials and perhaps two shapes.

## 2. How it should look

The register is a woodcut, a herbal, a field-guide plate, a heraldic charge. Things
drawn plainly by someone who knew what they were for.

- **Grid.** A 24 by 24 box. Points sit on whole and half units. The drawing keeps one
  unit clear on every side.
- **It reads at 16 pixels.** Judge every shape by its silhouette filled solid black
  at 16 pixels. If two shapes cannot be told apart that way, one of them is wrong.
  Detail that vanishes at 20 pixels is removed, not kept for larger sizes.
- **Flat.** Solid fills. No gradients, no blur, no glow, no drop shadow, no texture,
  no text, no transparency except the plate behind.
- **One outline.** A single dark line round the silhouette and between slots, the
  same weight everywhere, in the ink colour: a deep brown, never black.
- **Three tones a material.** Base, a shade and a light. Light comes from the upper
  left on every icon. The light is one small plane or edge, not a shine.
- **Composition.** Long things lie on the diagonal from lower left to upper right,
  with the hand's end at the lower left. Everything else sits upright and centred, a
  little below the middle so it has ground under it. A creature faces left.
- **Proportion.** True, a little sturdy. A sword's blade is as long as a blade is. No
  heads grown large, no weapons grown wide, no curves for charm.
- **A creature is a whole animal in profile**, standing as it stands when nothing is
  happening. No bared teeth, no eyes that look at the viewer, no pose.
- **Nothing is said twice.** Rarity is the plate's border and is the report's to
  draw. Quality, plus and wear are never in the drawing.
- **The plate.** Every icon sits on a small square of one warm pale ground with
  rounded corners, the same in the light theme and the dark, so that a material's
  colour means one thing wherever it is seen.

Not wanted: sparkle, speed lines, cute, gore, skulls for danger, glossy game-store
gems, anything that reads as an emoji, anything that reads as a photograph.

## 3. Colour

- About thirty materials for the whole castle, fewer than twelve for the Lowlands.
  Muted and earthy; a material is the colour the stuff is, in shade, not the colour
  of its name.
- Within a stratum the materials sit near each other; strata differ. The Lowlands are
  bog iron, bronze, sandstone, cowhide, linen, ash and oak.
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
```

A shape is one SVG with `viewBox="0 0 24 24"` holding only paths and simple forms.
It names no colour. Each filled element carries one class: `a`, `b` or `c` for a
slot's base tone, `a-shade` or `a-light` (and so for `b` and `c`) for its other
tones. Every stroke is class `ink`. The file's first comment says what each slot
is: `<!-- a: blade  b: grip  c: guard and pommel -->`.

```kdl
// content/icons/palette.kdl
pack "codex"

ink "#3a2e26"
plate "#efe6d2"
material "kobold-iron" base="#5c5a58" shade="#3f3e3d" light="#8a8884"
```

```kdl
// content/floors/6/codex.kdl
icon "Redscale Sabre" shape="sabre" a="plain-iron" b="red-scale" c="plain-iron"
icon "Quarry Lizard" shape="lizard" a="quarry-grey"
```

An `icon` line names an item or a creature of the world pack, a shape that exists,
and a material for every slot that shape uses and no other. Cardinal refuses the
rest. `codex-gaps` lists what has no icon.

The report writes each shape once as a `<symbol>` and each use as a small `<svg>`
that sets the slot colours as custom properties and refers to the symbol, so ten
thousand icons cost seventy drawings and a line each.

## 5. Judging a set

One icon cannot be judged alone. Every change is looked at on a contact sheet: every
shape in a neutral material at 16, 24 and 48 pixels, then every recipe of a floor in
rows by kind, on the plate, in both themes of the report. Looked at, as a picture,
not read as markup.

The questions, in order:

1. Squint. Can the kinds be told apart? Sword from sabre from rapier; hide from
   pelt; draught from tonic.
2. Does the sheet look like one person drew it? Line weight, light, how much each
   icon fills its box.
3. Cover the names. Can a floor's row be told from another floor's by its colours?
4. Does anything look like it came from a different game?
