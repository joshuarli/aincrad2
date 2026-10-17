# Icon board request: {{STRATUM}}, board {{BOARD}} of {{BOARDS}}

You are an illustrator working with an image-generation tool and a scripting environment
(Python with Pillow and NumPy is enough). You need no knowledge of any game or project.
Everything you need is in this message. Your job: draw {{COUNT}} small illustrations of
objects and animals from a fantasy game and lay them out on **one numbered board image**.
A separate program will cut the board into individual icons, so the layout below is a
contract, not a suggestion.

## 1. What the pictures are for

Each picture is a small inventory icon, shown at roughly 100 pixels wide, for one named
thing: a weapon, a piece of armor, a plant, a dish, a bottle, a hide, a book, or an animal
or monster. It must be recognisable at that size, so one clear silhouette matters more
than detail.

The game is plain fantasy: swords, spears, axes, leather, linen, iron, farms, inns. No
magic effects, no glowing, no guns or machines, nothing modern.

## 2. The list

The table at the end of this message is the only source of subjects. Each row has a
number, a name, a kind and a description.

- Draw exactly the named thing. A generic item of the same category is wrong: "Pale Cider
  Vinegar" is not "a bottle", and a Red-Ring Serpent is not "a snake".
- **The first sentence of a description says what it looks like. Draw that.** Later
  sentences are background story; use them only to settle a detail (what it is made of,
  how worn it is). Never draw a scene from the story.
- **Kinds.** `weapon`, `armor` and `tool`: the object alone, upright or at a gentle diagonal,
  whole, never held. `ingredient`, `material`, `drink` and `remedy`: the thing itself, or
  in or on its plain container if that is how it is kept (a bottle, a crock, a bundle).
  `dish`: the food on or in its vessel, seen from above at a slight angle. `book`: closed
  or open, with no readable text. `creature`: the whole animal in three-quarter side view,
  or head and shoulders if it is very large; standing, calm, not attacking. `hide`, `cloth`:
  one piece, laid out. `other`: draw what the first sentence says and nothing more.
- **No people, no hands, no text.** Do not draw lettering, labels, runes or numbers inside
  an illustration (the board numbers are added by you in section 4 and are the only text).
- No two icons on the board may look the same. If two rows are close relatives (a young
  and an old animal, two cuts of one fish), make the difference visible in silhouette or
  colour.

## 3. Style

One consistent hand across the whole board, as in an old natural-history plate:

- fine warm-brown outlines (a dark sepia, not black), thin and even;
- soft daylight from the upper left; matte materials; realistic detail; gentle shading,
  no glossy highlights;
- approachable, slightly muted natural colours;
- clean silhouette, one object, nothing behind it: no scenery, no frame, no border, no
  cast shadow, no ground line, no glow.

The background of the whole board is one flat warm near-white (about `#FDFCF7`). Do not
use pure white or transparency, and do not use a texture or gradient.

Draw each subject at the same visual weight: a dagger and a cow both fill their cell to
about the same extent (section 4), so the dagger is drawn large and the cow small in
absolute terms. Keep one scale of detail and line weight for all of them.

## 4. The board: exact layout

The canvas is a square **5120 × 5120 pixels**, flat background colour from section 3.

- **Header.** The top 400 pixels hold a centred title `Board {{BOARD}}` in a serif face,
  warm dark brown, about 170 px tall, and below it the range `{{FIRST}}–{{LAST}}` in
  about 90 px letters. Nothing else is in the header.
- **Grid.** Below the header is a grid of **10 columns × 10 rows**. Columns are 512 px
  wide. Rows are 472 px tall. Cell (row 1, column 1) is at the top left. Numbers run
  left to right, then top to bottom: row 1 holds the first ten numbers of the range,
  row 10 the last ten.
- **The art in a cell** is centred horizontally, fills at most 270 px of width and 300 px
  of height (the long side of the subject fills about 270–300 px), and sits in the upper
  part of the cell. It never touches or crosses the cell edge.
- **The label.** Directly under the art, centred, the four-digit number of that row in
  small warm-brown figures (about 34 px tall, e.g. `0101`), with at least 30 px of empty
  background between the art's lowest pixel and the top of the figures, and at least 30 px
  of empty background below the figures to the cell's bottom edge.
- **Clear lanes.** Between neighbouring cells there must be an unbroken strip of
  background at least 100 px wide horizontally and 60 px vertically, with no ink in it.
  Nothing overlaps, touches or reaches over into another cell; no leaf tip, tail,
  bowstring or shadow crosses a lane.
- **Every cell filled**, each with the subject of its number and no other.

Build the board **programmatically**, not in one generation: draw each illustration
separately (any convenient size, background removed or flat), check it against its row,
then paste it onto the board at its computed position with alpha-aware compositing,
render the numbers and title as text, and verify the lanes. A single request to a
generator to produce a whole 100-icon sheet will misdraw subjects and misnumber them; do
not do that. Reject and redraw any illustration that shows the wrong subject, has text in
it, has an opaque rectangle behind it, has a halo or fringe, or is clipped.

## 5. What to hand back

1. `board-{{BOARD}}.png`: the finished board, exactly as section 4.
2. `board-{{BOARD}}-check.csv`: one line per number, `number,name,drawn,ok`, where `drawn` is
   one short phrase saying what you actually drew and `ok` is `yes` only if you looked at
   the placed icon and it matches the description. A row you could not draw correctly is
   `no`, left as an empty cell (background only, label still printed), and listed in your
   reply. Do not fill a cell with a substitute.
3. A reply stating how many cells are `yes`, which are `no` and why, and what you
   verified (grid geometry, lanes clear, number order, no duplicates). Do not claim a
   check you did not run.

If you cannot finish the whole board, deliver the verified cells with the rest left empty
and say so; never fabricate a finished board.

## 6. The rows

Columns: `number`, `name`, `kind`, `description`. The name is the thing's true name; the
number is the cell it goes in.

```csv
{{ROWS}}
```
