# Against a Ruin Kobold Vanguard: battle sheet, busiest (round 4; 3,004 px before, 2,367 px after)

The fighter cards stay (two columns); the five-beat story is gone and the full move-by-move log is
back, under the cards, one move per line, grouped in rounds, with each move's working opening
inline. Everything is from the run (e3257): numbers, names, parts, wounds, statuses and the
calculation; gear tooltips are those of the very items each fighter carries.

## Restored: the full log

- **Every move on its own line**, numbered, in order: the creature's two misses and the party's six
  hits, with the beats that carry something of their own (the opening, who knew this kind of
  enemy, who called the target, the fall).
- **Damage coloring**: the number is bold; "high" damage is red (23 and 35), "extreme" (56) red on a
  sunken chip; small hits stay ink. The run's own emphasis levels decide.
- **Meaning colors**: wounds red (a crippling one, severity 3, bold), harmful statuses red,
  helpful statuses green, misses and grazes muted, the kill red and bold, the fallen creature told
  by its name (muted, dagger).
- **Actor and target are colored names**: players blue with their tier dot, the creature in the
  creature color with its icon.
- **Click-to-reveal calculation**: each hit and miss ends with a muted "calculation"; the tide-turning
  move (Sota Abe's, round 3) is open, showing attack, defense, margin, where it landed, armor,
  damage, wound depth and threshold, lasting effect, nerve and effects, with the engine's ids
  and random-stream numbers left out. This is the one disclosure the page keeps.
- **Rounds**: Opening, then Round 1 to 3. The run has no round field; a round here is a 30-tick
  window from the first move, which is how the moves fall (ticks 30–56, 68–74, 90–102).

## How a line is composed

Every hit reads: *actor* **hit** *target's part* with *a move*: **N** damage, *wound*.
Then, only when true: "First blood." · "The *part* was crippled / severed." · "It dropped its *item*." ·
"It was left *harmful statuses*." · "It broke and fled." · "*Allies* were *helpful statuses*." A move that
fails reads: *actor* **missed** *target* with *a move*. A turn of the tide adds one muted line,
"The tide turned: the party is pressing / surging" (the surging one takes the accent).

## Wording improved

- One verb set ("hit", "missed", "grazed") instead of a different verb phrase on almost every line ("pricked", "crushed",
  "carved", "buried the knife in", "swung wide of", "had no answer to").
- The damage word in the same place on every line; the channel ("slash", "pierce") is no longer
  repeated after a move that already says it.
- The wound named the same way each time (deep cut, torn flesh, hewn bone, a puncture); the run's
  "laceration" and "a cut to the bone" are the same wounds under flowery names.
- "Was seen before seeing anyone, and used the moment" became "saw the party first, and used the
  moment"; "said in a few words what to watch for" became "told the others what to watch for";
  "kicked once and lay dead" became "died. Honoka Yamaguchi struck the last blow."
- The three names every beat repeated are "the party".

## Cut as an echo (principle 7)

- "Everything went dark for the kobold vanguard" (the staggered status on the line above) and
  "The kobold vanguard wanted only to be away" ("It broke and fled" on its line).
- The effect chips on every beat (pain, footing, nerve, blood, momentum) and the Tide boxes now live
  in the opened calculation and the one tide line, not beside every row.
- The crafting footnote is the last link: "The Tolbana Iron Sword was made by Takumi Yamazaki".

## Cards, form and the dead

- Vitality and nerve are `.meter` gauges (health green, nerve blue); the creature's vitality is empty
  (0 of 148) and low-state red, its nerve a sliver.
- No "Alive" or "Dead" tag: the creature is `data-gone` (muted, dagger) in the lede, the card and the
  kill line, and its tooltip says "Fell on day 25". The only outcome words left are "last blow".
- Tooltips drop "Alive"; the open one is Aoi Sasaki's practice rapier (poor edge).

## Colors, and what each carries

Players blue with tier dots; the place (Burrow Depths) green; gear by rarity (poor gray, common slate);
the creature in the creature color; damage, wounds and harmful statuses red; helpful statuses
green; the one rust accent is the tide-turning move.

## Notes for design.css

- `.ref[data-gone]::after` (the dagger) and `[data-tip]:hover::after` (the tooltip) share a pseudo-
  element: a fallen name's tooltip and its dagger cannot both show.
- `.ic.pad` is made for a line's start; in running text its negative left margin reaches over the
  word before it, so the mock shrinks it there (`.lede .ic.pad`, `.log .ic.pad`).
- Proposed additions (in sheet-battle.css): `.cards` and `.card`; `.mrow`; the `.round` and `.log`
  rows with their inline `<details>` calculation; `.dmg`, `.wound`, `.status`, `.miss`, `.kill`.
