# The album: style bible

The soundtrack of the whole game is one instrumental album of 848 tracks: eight for each of the
hundred floors and a global set of 48. It is made by a text-to-music generator from one prompt
file, and every track in that file is one row written to this page. The rows are authored by
lanes, reviewed as a listener would read them, and assembled by `a2-cards ost-prompt` into
`.work/ost/OST-MEGA-PROMPT.md` through [ost-prompt.template.md](../ost-prompt.template.md).

Readers: a human deciding what the album should sound like, and a lane writing rows. Sections 1
and 8 are the contract a row must meet. Sections 2 to 7 say what a row must sound like. Section 9
says what each global track is. The prompt-file preamble restates sections 2 to 7 in short form
for an agent that knows nothing of the project; a change to a register, a palette, a motif or a
loop rule is made in both files.

## 1. Track rows: the CSV contract

Each stratum has one file, `docs/content/ost/<stratum>.csv`, with a header row and one row per
track, and the global set has `global.csv`. Stratum file names: `lowlands`, `marches`,
`lakes-north`, `deep-woods`, `bloom`, `iron-ice`, `old-works`, `last-charted`, `islands`, `crown`.

```csv
id,floor,role,title,minutes,loop,bpm,prompt,exclude
```

| Column | Rule |
|---|---|
| `id` | Unique, lowercase, hyphenated. Floor tracks are `f<FF>-<role>`, FF the floor to two digits (`f07-town`) and `f100-boss-2` for the palace. Global tracks are the `g-` ids of section 9. A file maps back to its row by the id alone. |
| `floor` | 1 to 100, or `0` for a global row. |
| `role` | A floor row takes one of the eight floor roles of section 3: `town`, `day`, `night`, `labyrinth`, `field-boss`, `boss-1`, `boss-2`, `quiet`. A global row takes its section of section 9: `front`, `place`, `battle`, `turn`, `year`, `overture`, `company`, `close`. |
| `title` | At most 6 words, Title Case, concrete, in the voice of [CONTENT §3](../../CONTENT.md#3-voice) ("Clappers Against the Boars", not "Theme of the Night"). No proper name, no floor number, unique across the album. |
| `minutes` | Length target, a decimal with a dot in steps of 0.25 (`3.5`, `2.75`), within the range of section 7. The generator prints it as `m:ss`. |
| `loop` | `yes` or `no`, as the role requires in section 7. |
| `bpm` | A whole number from 36 to 180: the beat the listener taps. A track in free time gives its notional beat. The number must also stand in the prompt. |
| `prompt` | The style prompt of section 8, at most 900 characters counted after unquoting. |
| `exclude` | The exclude list of section 8, comma separated. |

**Quoting.** Fields follow RFC 4180. A field that holds a comma, a double quote or a newline is
wrapped in double quotes and each inner double quote is doubled. Every `prompt` and every
`exclude` holds commas, so both are always wrapped. No field contains a double quote or a
newline, so there is nothing to double. Write ASCII only: keys are `E-flat dorian` and
`F-sharp minor`, never a flat or sharp sign; use a plain apostrophe or none.

**Counts and order.** Eight rows for each floor in the role order above (800 rows) and 48 global
rows. The campaign's "about 60" global tracks is 48 once every id of section 9 is written out.
Album order is the global set by section in the order of section 9, then floors 1 to 100 in role
order. `global.csv` lists its rows in album order. The generator assigns the number NNN of the
filename `<NNN>_<id>.mp3`; no lane types it. The generator prints each row as a `### ` heading,
so no row field may begin a line with `### `.

**Worked rows** (floor 10, to show shape; a floor's own rows are written from its own book):

```csv
id,floor,role,title,minutes,loop,bpm,prompt,exclude
f10-town,10,town,Noodle Board Evening,3.5,yes,96,"Instrumental. Pastoral small ensemble: nylon-string guitar and flute carry the tune, pizzicato cello, a hand-held wooden clapper, a soft frame drum, one bowed viola pad. 96 BPM, 4/4 with a light skip, D mixolydian. Opens on the wooden clapper tipping and knocking in a slow even pulse; the guitar joins on the third bar; the flute plays a lilting phrase that leaps up a sixth and walks down the scale, repeated with one small change. The middle gives the viola a held fifth while the guitar thins to two notes; the phrase returns an octave lower and the clapper alone closes the loop where it began. Picture: a noodle shop built round its board while bamboo clappers tick on the terraces outside. Seamless loop, ends on the opening pulse.","vocals, lyrics, electronic drums, synth leads, drum kit, brass"
f10-night,10,night,Clappers Against the Boars,4,yes,56,"Instrumental. Chamber trio: solo piano with the soft pedal down, alto flute, a low cello in long bows, and one wooden clapper far off. 56 BPM, 3/4, A dorian. Opens on the clapper alone, one knock to a bar; the piano answers in its high register; the flute plays a phrase that falls a sixth and climbs back by step, over an open fifth in the cello. Once, in the middle, three even taps and a rest, like a blade practised behind a shrine wall. No build: it thins to the clapper and the cello and returns to the start. Picture: a dark hillside ticking like a room of clocks while lamps move along a gallery until morning. Seamless loop, ends on the opening knock.","vocals, lyrics, electronic drums, synth leads, drum kit, brass, crescendo"
f10-boss-2,10,boss-2,Long Hall Doubled in the Floor,3.5,yes,148,"Instrumental. Dark chamber orchestra with drive: wordless choir pads, full strings in unison and octaves, low brass, timpani and bass drum, palm-muted rhythm guitar doubling the cellos, solo violin on the melody. 148 BPM, 4/4, F-sharp aeolian. Opens at once on driving eighths in strings and guitar; the violin leaps up a sixth and walks down the minor scale, hard-bowed; every accent is followed an eighth later by a soft echo, like a reflection. Then the horn states the castle theme, three steps and a leap with the last note held, over the choir; at the climax the horn and the violin sound together and nothing resolves. Picture: a black blade and its reflection in a polished hall floor between hanging banners. Ends on the opening chord, seamless loop.","solo vocal, sung words, lyrics, electronic drums, synth leads, drum kit, fade out"
```

**A row is ready for review when:**

- the prompt is at most 900 characters, contains the word `instrumental`, the bpm of the column
  and a key or mode, and carries no proper name (no capitalised word after the first of a
  sentence except `BPM` and key letters);
- the id, floor and role agree with each other and the role's loop and length fit section 7;
- the exclude list starts with the baseline of section 8 (with `vocals` replaced as section 8 says for a row that asks for wordless choir);
- it passes the swap test of section 8: no other row of the album could take its prompt.

## 2. The four registers

The owner's brief for the album: intimate, lyrical and a little austere, warm in small things,
and about time passing. It has four registers, named here by their musical traits. Every
floor uses at least three of the four across its eight tracks and no register more than three
times, except `choral`, which may take four.

**chamber.** A small ensemble of solo piano, harp, flute, oboe, clarinet and warm strings, one or
two of each and never a section. One melody over one accompaniment layer. Quiet (mostly piano to
mezzo-piano), restrained, with long breaths and some rubato. Mixolydian, dorian or natural
minor over plain triads with added sixths and suspensions, one chord to a bar or two. Moves at
48 to 90 BPM. It is the music of a long road remembered.

**choral.** The castle's own register. Wordless layered choir pads (vowels only, no words), full
strings in long dramatic lines in unison and octaves, low brass sparingly, timpani and bass drum.
Minor-key pathos: natural minor and dorian with a raised sixth, with a touch of modal colour from
open-fifth drones, a flattened seventh and grace-note ornaments on a flute or violin. In battle
it gains drive: palm-muted rhythm guitar doubling the low strings in even eighths or
sixteenths under string ostinati, snare and timpani. It rises by adding layers and lifting the
melody a fourth, not by volume alone.

**pastoral.** Whimsy. Pizzicato strings, accordion, clarinet, bassoon, a piano ostinato, small
woodwinds and hand percussion. Light staccato, countermelodies passed from one wind to another,
small waltzes in 3/4 and lilting 6/8, major and mixolydian. The humour is in small details: a
bassoon that answers a beat late, a stopped note, a hand bell on the off-beat.

**tender.** Sweeping romantic piano and strings. Long singing melodic lines of eight bars and
more in violin, cello or piano over arpeggiated piano or harp; a music box or celesta for the
high register. Rich harmony of seventh chords and suspensions, often a lift up a third in the
second half. Slow to moderate, 40 to 76 BPM, with phrases that swell and release.

Which register a role takes is in section 3, and which a stratum takes is in section 5. The labyrinth
and every boss are choral in every stratum, and the home registers of a stratum (never choral) serve
the other four roles. A stratum may add wordless choir pads to one of those as colour where its row
of section 5 allows it.

## 3. Roles: what each track is, and how it moves

Eight roles on every floor, written from the floor's book, codex and spine row.

| Role | What it is, from the book | Register | Mode | Forces | Arc |
|---|---|---|---|---|---|
| `town` | The town: its trade, its dish, its tavern, why it stands where it does | the stratum's first home register | major leaning: ionian, mixolydian, dorian | 4 to 6 voices | the town's tune, a middle that thins to two voices, the tune back lower, an ending that returns to the opening |
| `day` | The country by day, built on the floor's one sound | the stratum's first home register | ionian, lydian, mixolydian, dorian | 3 to 5 | the one sound alone, the instruments joining one by one, the stratum theme's first phrase once, thinning |
| `night` | What is abroad after dark and the night the book names | tender or chamber | aeolian, dorian, a phrygian touch | 2 to 4 | the one sound far off, a single melody in the high register, the stratum theme upside down, no build |
| `labyrinth` | The tower: stairs, tells, and what it shows of the floor above, one true thing and one half-true | choral, held back | aeolian, phrygian, dorian | 4 to 7 | a drone, low strings and choir pads, the castle theme's first three notes once and never completed, a stair that always has another turn |
| `field-boss` | The one strong beast of the open country, by its body and how it fights | choral with drive | aeolian, dorian, phrygian | 6 to 9 | the beast's weight stated in the low strings, the stratum theme in the minor in the second half, a pulse that does not let go |
| `boss-1` | The floor boss in the phases before the last | choral with drive | aeolian, dorian | 7 to 10 | opens at once, the pattern of its first phases in the rhythm section, the castle theme in full late on horn or choir, no resolution |
| `boss-2` | The floor boss in its last phase | choral with drive over a tender line | the tonic of `boss-1` raised a whole tone or a minor third | 7 to 10 | harder than `boss-1`, a changed accent pattern, the castle theme and the stratum theme sounding together at the climax, no resolution |
| `quiet` | One small moment: the floor's edge, its flower or its day of the year | tender or chamber | lydian, dorian, mixolydian | 1 to 4, one voice leading | one image held, the First Company's theme with the voices the floor has left (section 4), an ending on a hush |

Across the ten floors of a stratum each of the three moments (edge, flower, day of the year)
is used at least twice for `quiet`. A boss with three phases gives `boss-1` its first two and
`boss-2` its last. A floor whose book has no town, night or tower of its own (the palace of floor 100)
writes the role for the nearest thing the book has: the hall for `town`, its dark hours for `night`,
its stair for `labyrinth`.

**Walking tempo is 100 BPM.** Tempos by role and by kind of floor (the kind is the Which column
of [SPINE](../../floors/SPINE.md)):

| Role | Plain floor | Quiet floor | Feared floor | Rich floor |
|---|---|---|---|---|
| `town` | 88 to 112 | 76 to 96 | 66 to 88 | 100 to 120 |
| `day` | 66 to 96 | 56 to 84 | 56 to 80 | 80 to 104 |
| `night` | 48 to 68 | 42 to 58 | 44 to 60 | 52 to 72 |
| `labyrinth` | 60 to 84 | 50 to 72 | 50 to 72 | 60 to 84 |
| `field-boss` | 118 to 144 | 72 to 96, half-time feel | 118 to 144 | 118 to 144 |
| `boss-1` | 128 to 152 | 128 to 152 | 128 to 152 | 128 to 152 |
| `boss-2` | 140 to 168 | 140 to 168 | 140 to 168 | 140 to 168 |
| `quiet` | 40 to 66 | 40 to 56 | 40 to 60 | 44 to 70 |

Meter is spread, not defaulted: at most four of a floor's eight tracks are in 4/4. Tonic and
mode are never the same for one role on two neighbouring floors, and not every track sits in A
minor or C major. `boss-2` is 8 to 16 BPM above `boss-1`, or the same tempo with the accents
moved (the weight on beats 2 and 4, or a seven-beat bar).

### The four kinds of floor

**Quiet** (little hunts there, and the reason is the country's own). Every track except `boss-1`
and `boss-2` is at or under walking tempo, from the table above. The `field-boss` is a heavy
slow thing in half-time, not a chase. The `labyrinth` has nothing pursuing: its dread is distance
and echo. Forces are small, two to four voices at a time, and silences are written in.

**Feared** (the fear is of the ground, the dark or the cold before any creature). The floor leads
with its ground or its dark: in `day`, `night` and `labyrinth` the first third of the track is only
the floor's one sound and low held tones, and no creature figure enters before the second third.
The scoring is thinner and the mode darker (aeolian, phrygian). The `town` is the one warm room on
the floor, smaller than a plain town's.

**Rich** (the stratum's trade at its best, a town larger than it should be). `town` and `day` take
the fullest scoring of the stratum, up to seven voices including the stratum's lead and two colour
voices, in a brighter mode, and the `town` may run to 5 minutes. The other six are plain.

**Plain** (country to be crossed, done exactly). The stratum's default scoring, three to five
voices, and no ornament the floor's book does not earn: its one sound and one material carry the
track. A plain floor's rows are the most exact in their images and never borrow drama from a
neighbour.

## 4. The First Company's count

Only the First Company's theme counts the figures. Its voices are nine solo instruments, one for
each of the nine, and a voice leaves the score on the floor where its figure stopped (CASTLE §8;
the spine's "Went on" column). A listener who counts the entries in a `quiet` track knows how far
up the castle they are. No other track thins this way; the rest of a floor is scored to its stratum.

| Entry | Voice | Figure | Present on floors |
|---|---|---|---|
| 1 | solo oboe | the one who went on | 1 to 100 |
| 2 | solo violin | the healer | 1 to 71 |
| 3 | solo piano | the mason | 1 to 61 |
| 4 | solo horn | the old soldier | 1 to 59 |
| 5 | solo harp | the gardener | 1 to 46 |
| 6 | solo bassoon | the forester | 1 to 38 |
| 7 | solo flute | the fisher | 1 to 21 |
| 8 | solo clarinet | the one who terraced a hillside | 1 to 12 |
| 9 | solo cello | the boatwright | 1 to 6 |

A figure's voice is present on the floors below the one where it stopped, so the count on a floor is
its "Went on" figure: nine voices on floors 1 to 6, eight on 7 to 12, seven on 13 to 21, six on 22 to
38, five on 39 to 46, four on 47 to 59, three on 60 and 61, two on 62 to 71, one oboe on 72 to 100.
The first `k` rows of the table are the `k` voices.

**The rule.** A floor's `quiet` track states the Company's theme once (section 6.2) with that many
voices, entering one at a time a bar apart in the order of the table, the oboe first. The prompt names
every voice and the order, so the entries can be counted.

**As told.** The spine reads floors 87 to 100 as one walker "as told": the floors' own tellings, which
no book may confirm. On those floors the oboe plays the theme alone with one note moved by a
semitone, and the prompt says which note and which way, so neighbouring floors do not err alike. On
floors 72 to 86 the single oboe plays it exactly.

The voice count falls at each of the eight floors where a figure stopped, as the spine has it, and
not once a stratum as the brief's shorter statement reads.

## 5. The palettes of the strata

A stratum's instruments follow what it is made of ([CASTLE §6](../../CASTLE.md#6-what-things-are-made-of))
and the one sound of each of its floors (the spine). Each floor may add one instrument from its
real country if it fits the stratum's materials and the book earns it; a country is never named
as a style (no "world", "tribal" or "ethnic" label).

| Stratum (floors) | Made of | The one sound of its floors in the spine rows | Lead voices | Colour voices | Keep out |
|---|---|---|---|---|---|
| Lowlands (1 to 10) | bog iron, bronze, sandstone; cowhide, linen, ash, oak | a lark, a crosswind, dripping, boat chains, grit moving, stone warming, surf, water down bark, wind in wall gaps, bamboo knocking | flute, solo piano | nylon-string guitar, viola, cello, a soft handbell (bronze), a skin-head frame drum (cowhide), a wooden clapper (ash) | brass, harpsichord |
| Marches (11 to 20) | wrought iron, chalk, flint; wool, hemp, fruitwood, cork | a wether's bell, rooks, water in stone channels, gas pops in black pools, gorse pods, millstones, a sinkhole drinking, a thin whistle, leaves letting go, acorns under hooves | clarinet, accordion | pizzicato strings, bassoon, a recorder (fruitwood), small sheep-bells, a plainly played solo fiddle, a piano ostinato | brass, choir pads (only on the feared floor) |
| Lakes and the North (21 to 30) | hard steel, basalt; fur, felt, birch bark, sinew | birch leaves hushing, loons, a weir's roar, reed hulls creaking, wind in column gaps, meltwater, doves, a dry grass hush, biting flies, reindeer feet | harp, alto flute | oboe, cello and double bass in long bows, a felt-damped piano, a plucked zither (sinew), a lone struck triangle (steel), a low drone | marimba, vibraphone |
| Deep Woods (31 to 40) | little metal; bark cloth, cedar, resin, vine | gravel rolling, tree frogs, fern fronds rasping, trunks groaning, apes answering, a thicket breathing, a pit's roar, bullfrogs, woodpeckers drumming, hoist ropes humming | bass clarinet, bassoon | clarinet, wooden flute, a cedar log drum, marimba with wooden bars, soft bowed cello and bass, harp, wordless choir pads | every metal voice: bells, cymbals, triangle, brass, steel strings |
| Bloom (41 to 50) | brass and copper; silk, chitin, wax, dyed cotton | prairie dogs yipping, mounds rustling, thorn galls whistling, a hive's hum, caterpillars rasping, marching feet, flies on flowers, forge hammers, firing pans, pigeon wings | marimba, pizzicato violins | vibraphone, flugelhorn or muted horn (brass), harp or mandolin (copper), shimmering high violins (silk), accordion, a small snare with brushes | heavy low brass |
| Iron and Ice (51 to 60) | ore steels, crystal, obsidian; thick wool, horn, scale | bellows, gullies moaning, a glacier creaking, crevasses booming, ore carts, water in lava tubes, cattle lowing, a fjord's late echo, sheep tearing grass, steam venting | French horn, trombone | cello and double bass, timpani and bass drum, bowed vibraphone and crotales (crystal), a glass harmonica, one struck steel bar, choir pads | pizzicato bounce, accordion |
| Old Works (61 to 70) | salvaged alloys, marble, glass; brocade, gilded leather | bells over water, wind in an arcade, water slapping streets, fountains in empty basins, crypt vents, banner cloth, parakeets, goats on cliffs, singing sand, palm fronds | harpsichord, pipe organ | strings bowed lightly as in old music, a recorder consort, theorbo or lute, a glass harmonica (glass), small bells, wordless choir pads (crypts and tombs) | marimba, accordion |
| Last Charted (71 to 80) | black-sand steel, volcanic glass; reptile hide, teak, rattan | rain on teak, a hill grumbling, snapping shrimp, drums answering, a crowd's roar in tiers, frogs in black pools, wind clicking through spines, resin pinging, a pulse of booming, tortoise shells rasping | marimba, a metallophone of tuned bars | bamboo flute, bass clarinet, double bass harmonics, bowed gongs, frame and log drums, a rattan shaker, a plucked lute | harpsichord, accordion |
| Islands (81 to 90) | bone, shell, whatever was carried up; feather, tortoiseshell, driftwood | seabirds crying, dry grass rasping, kelp creaking, lichen rustling, blowholes thudding, dead wood keening, swiftlet calls falling, wind over salt, frost cracking, wind grinding clay | solo violin, solo piano | a lap harp, a bone flute (plain end-blown), shell chimes, hollow driftwood knocks, solo cello, long silences | full sections; one or two voices at a time except in the bosses |
| Crown (91 to 100) | lacquer, lead, marble, glass and every material below, kept | geese, a tap running, snow settling, wind in every leaf, a stove drawing, blades ringing in racks, hollow statues murmuring, cages answering, birdsong, one low wind note | floors 91 to 99: the lead voices of the stratum each kept (91 Lowlands, 92 Marches, 93 Lakes and the North, 94 Deep Woods, 95 Bloom, 96 Iron and Ice, 97 Old Works, 98 Last Charted, 99 Islands); floor 100: pipe organ pedal and the nine voices of the First Company | the colour voices of the kept stratum, played clean and even, with no rubato, as things tended and no longer used | nothing the kept stratum keeps out; floor 100 keeps out everything but the organ and the nine voices, except in its bosses |

| Stratum | Home registers (the first for `town` and `day`, the second for `night` and `quiet`) | Pulse and meter | Modes | BPM outside the bosses |
|---|---|---|---|---|
| Lowlands | pastoral, chamber | plain and walking, 4/4 and 6/8 | ionian, mixolydian, dorian | 60 to 112 |
| Marches | pastoral, chamber | waltz and lilt, 3/4 and 6/8 | mixolydian, dorian; aeolian on the feared floor | 72 to 116 |
| Lakes and the North | chamber, tender | slow open bowing, 4/4 and 3/4 | aeolian, dorian, lydian | 48 to 96 |
| Deep Woods | chamber, tender | canons that overlap, no heavy downbeat, 5/4 and 6/4 common | dorian, phrygian, aeolian | 44 to 88 |
| Bloom | pastoral, tender | running small notes, 6/8, 12/8, light 4/4 | lydian, mixolydian, major pentatonic | 84 to 132 |
| Iron and Ice | chamber, tender | heavy and slow, hammered 4/4 | aeolian, dorian; lydian on the quiet floor | 48 to 96 |
| Old Works | chamber, tender | sarabande in 3/4, stately 4/4, long empty reverberation | aeolian with a raised seventh, dorian; ionian on the rich floor | 52 to 104 |
| Last Charted | pastoral, tender | cycles of five and seven beats | minor pentatonic, dorian, phrygian | 56 to 112 |
| Islands | tender, chamber | free time, rests as long as the notes | lydian, dorian, open fifths | 40 to 80 |
| Crown | floor 100: tender, chamber; floors 91 to 99: the home registers of the stratum each keeps | even and tended; floors 91 to 99 inside the kept stratum's range, floor 100 slow over a pedal | as the kept stratum; aeolian on floor 100 | 91 to 99 as their stratum, 100 at 44 to 66 |

**From a sound to an instrument.** A floor's one sound becomes an instrument, never a recording.
The prompt names the instrument and what it does.

| Sound | Instrument |
|---|---|
| a hollow knock or click (bamboo, acorns, hooves, warming stone, hammers) | wooden clapper, woodblock, low marimba note, pizzicato played with the wood of the bow |
| a roar or rumble (a weir, millstones, surf, a crowd) | timpani roll, low string tremolo, bass drum rolled softly |
| a thin whistle or keen (reeds, dead wood, grass) | flute harmonics, high bowed harmonics, glass harmonica |
| a drone or hum (hives, wind in gaps, a stove) | bowed double bass, a held contrabassoon or bass flute note, organ pedal, an accordion chord held |
| a patter (dripping, rain, snapping shrimp, gorse pods) | staccato piano or harp harmonics in irregular order, scattered pizzicato |
| a call (loons, rooks, doves, apes, birds) | a flute or clarinet slide, two instruments answering one another |
| bells and metal (a wether's bell, boat chains, ore carts, blades) | handbells, crotales, a struck triangle or steel bar, harp |
| a hush or rustle (leaves, lichen, snow settling, grass) | brushed snare, a shaker, bowed tremolo over the fingerboard, played very quietly |
| a creak (hulls, trunks, a glacier) | a slow bowed double bass, a slow bowed slide |
| running water | fast harp or piano arpeggio in 6/8 |

## 6. Motifs

The album has three kinds of theme. Each is written below by its intervals, rhythm and carrier.
Scale degrees are counted from the track's own tonic; where a degree differs between modes (3 or
flat 3) the mode named in the row decides. A floor track quotes a theme as the table of section 6.4
says, and never at the first bar or the last, so loops stay clean; the global tracks are as section 9
says. No track states an outcome:
none ends on a full-force tonic chord or on a lament; the tracks end open or on a hush. The
three cues for an event (`g-boss-clear`, `g-battle-victory`, `g-loss`) are plain and short and
stay under that rule.

### 6.1 The castle theme

Three steps and a leap: degrees 1, 2, 3, 5 in four even quarter notes, the last tied into a whole
bar and held, so a statement is two bars. The held fifth is not answered by the tonic in the same
voice. It is carried by a solo horn, by cellos and basses in unison, or, for a full statement, by
wordless choir on one vowel. It climbs and does not arrive.

### 6.2 The First Company's theme

Four notes falling: degrees 5, 4, 3, 1, in 3/4. The first two notes share the first bar (a half
note and a quarter), the third is a half note followed by a quarter rest, and the last is a dotted
half. It ends low on the tonic, alone. The castle theme climbs and does not arrive; this one
settles, which is what the company did.

Nine solo voices play it, one for each figure of the First Company, and how many play on a floor is
the count of section 4.

### 6.3 Stratum themes

One for each stratum, recognisable by its leading voice and its contour. A theme is five to seven
notes and is stated once in a track.

| Stratum | Theme | Contour and rhythm | Carried by |
|---|---|---|---|
| Lowlands | the lark | leaps up a major sixth from degree 5 to the high 3, then walks down the scale to the high 1 and settles on 5; short-long pairs in a lilting 6/8 | flute over plain nylon guitar |
| Marches | the hedge turn | 3 2 3 1, then 3 2 3 5: a turn around the third that falls home the first time and ends open and higher the second; 3/4, quarter notes | clarinet over pizzicato |
| Lakes and the North | the long fifths | 1, 5, high 2, 5, 1: a wide arch of stacked fifths, one note a bar | harp with an open-fifth drone, flute an octave above |
| Deep Woods | the answering | a three-note cell, 1, flat 2, 1, answered in canon a fifth above one bar later and a fourth below one bar after that | clarinet, bassoon and bass clarinet, with no vibrato |
| Bloom | the swarm | five repeated notes on 5, then 6 and 5: 5 5 5 5 5 6 5, in running triplet eighths, answered by a long 1 to 5 | marimba and pizzicato violins, a muted horn answering |
| Iron and Ice | the hammer | three equal strokes on 1, a bar of rest for the ring, then a leap down to the low 5 and back to 1 | low brass with timpani, open fifths beneath |
| Old Works | the sarabande | falling thirds in sequence, each a step lower: 5 3, 4 2, 3 1; 3/4 with the long note on beat two | harpsichord answered by the organ |
| Last Charted | the rains | minor pentatonic 1, flat 3, 4, 5, flat 7 in a cycle of five or seven beats, split between two instruments, the second a beat late | marimba and metallophone over a held bass clarinet 1 |
| Islands | the gaps | three notes, 1, 5, flat 7, each followed by a rest as long as the note | solo violin or a bone flute |
| Crown | the household chorale | four even half-note chords I, IV, I, V, melody on top 3, 4, 3, 2, ending on the V | strings in four parts with wordless choir |

### 6.4 Where each role quotes a theme

| Track | Quotes | How |
|---|---|---|
| `town` | the floor's stratum theme | once, in the middle, in the stratum's lead voice |
| `day` | the stratum theme | its first phrase, once, in the second half |
| `night` | the stratum theme | upside down (every interval turned over), slow, one voice |
| `labyrinth` | the castle theme | its first three notes, 1 2 3, once, in low strings, never completed |
| `field-boss` | the stratum theme | in the minor, rhythmically hard, in the second half |
| `boss-1` | the castle theme | in full, late, on horn or choir |
| `boss-2` | the castle theme and the stratum theme | sounding together at the climax |
| `quiet` | the First Company's theme | once, with the floor's voices of section 4 |

Floors 91 to 99 take the stratum theme of the stratum each keeps (91 the lark, 92 the hedge turn,
and so on to 99 the gaps) in place of the Crown's own. Floor 100 quotes the castle theme and the
Company's theme and no stratum theme.

## 7. Length and loops

| Track | Minutes | Loop | Why |
|---|---|---|---|
| `town`, `day`, `night`, `labyrinth` | 3 to 4.5 (`town` of a rich floor to 5) | yes | the player stays as long as they like |
| `field-boss` | 2 to 3 | yes | the length of a fight is not known beforehand |
| `boss-1`, `boss-2` | 2.5 to 4 | yes | the same |
| `quiet` | 1.5 to 3 | yes | a small moment may be stood in |
| `g-title`, `g-menu`, `g-inn`, `g-tavern`, `g-raid-gather`, the five `g-feast-*`, the four `g-season-*`, `g-rain`, `g-snow` | 3 to 4.5 | yes | each plays as long as its place or day lasts |
| `g-login`, `g-gate` | 0.5 to 1.25 | no | a passage, not a place |
| `g-battle-ordinary`, `-elite`, `-ambush`, `-duel`, `-flight` | 2 to 3 | yes | as for a boss |
| `g-battle-victory` | 0.5 to 1 | no | a cue |
| `g-boss-clear`, `g-loss` | 1.5 to 2 | no | a cue |
| `g-nerve` | 2.5 to 3.5 | yes | it plays as long as the strain does |
| `g-stratum-<n>` | 3.5 to 5 | no | an overture |
| `g-company-<k>` | 1.25 plus 0.25 per voice: 1.5 for one voice, 3.5 for nine | no | one statement of the theme |
| `g-finale`, `g-credits` | 5 to 6 and 5.5 to 7 | no | the end |

The generator may cap a track below its target. A track of at least three quarters of its target
that is otherwise right is accepted.

**A looping track** ends where it began: its last bar has the first bar's chord and texture, there
is no fade, no final stroke and no ring-out, and its prompt says "seamless loop, ends on the
opening ..." with what the opening is. A non-looping track ends on a held chord or a deliberate
close of its own and its prompt says how, and it never fades.

## 8. Writing a track prompt

A prompt is a short paragraph of plain musical statements in this order. Budget characters so the
whole is at most 900. Aim for 450 to 800.

1. **The word `instrumental`, then the forces** (up to 260 characters). Name three to seven
   instruments, the lead first, and say what each does. The register is stated by what it plays,
   not by its name.
2. **Tempo, meter and mode** (up to 60). `96 BPM, 4/4 with a light skip, D mixolydian.`
3. **The arc** (up to 330). Three or four clauses: how it opens, what the theme of section 6.4 does
   and where, how it thins or turns, how it closes. Say what each voice does at each stage.
4. **One image from the floor's book** (up to 150): one thing seen or heard, true of this floor and
   no other, in plain nouns and verbs. Introduce it as `Picture:`. The image is not a place name;
   it is the bamboo clapper, the wether's bell, the polished hall floor. For `quiet` it is the edge,
   the flower or the day of the year. For `boss-*` it is the beast's body or its manner, never
   its name.
5. **The loop sentence** (up to 70). `Seamless loop, ends on the opening pulse.` or a named final
   chord for a track that does not loop.

**Write like this.** Name instruments and what they do. Give the number, the key, the meter. Say how
a quiet voice answers a loud one. Say what the listener hears first.

**Do not write.** The words *epic, cinematic, journey, adventure, heroic, majestic, haunting, ethereal,
atmospheric, emotional, beautiful, stunning, powerful, immersive, soundscape, evocative, anthemic,
mystical, magical, enchanting, dramatic* (the dramatic quality of the castle register is in its
unison strings, not in the word), *video game, RPG, anime, fantasy, soundtrack, OST, BGM*. No genre
label without its musical traits beside it. No artist, composer, work, character or place name, and
no franchise or studio. No mood adjective in place of a musical fact: "sad" is a slow falling line
in a minor key, and the prompt says that.

**Quoting a theme.** The music generator has never heard of the castle theme. A prompt that quotes
one describes it by its notes ("rises one, two, three and leaps to five, the last held") and says
which voice plays it and where.

**The swap test.** Take two rows of the album and swap their prompts. If both still read as true,
both fail. Two rows in one stratum do not open their arcs with the same five words, and no
sentence of one prompt repeats in another.

**The exclude list** starts with the baseline `vocals, lyrics, electronic drums, synth leads` and adds up
to four more that guard against what this row could drift into, at most 120 characters in all.
Useful additions: `drum kit` and `electric guitar` for every non-battle track, `brass` where the
palette keeps it out, `sound effects` and `field recordings` for rain and snow, `fade out` for a
loop, `crescendo` for a night, `pop beat`, `spoken word`. A row that asks for wordless choir
replaces `vocals` with `solo vocal, sung words`, because a vowel-only pad is the one voice the album
allows.

**The title** is at most six words, concrete, and is the thing the track is about.

## 9. The global set

48 tracks with floor 0. The real names are taken from the content: the five feast days of
`content/rules/world/calendar.kdl` and the four seasons of `content/rules/world/garden.kdl`. For the
battle tracks, the content has these kinds of encounter: the ordinary creature (the roles `fodder`,
`skirmisher`, `bruiser`, `pack-hunter`, `guardian`, `caster` and `swarm`), the `elite` role, the ambush
(an `ambusher`, or the `lying-in-wait` approach), the agreed duel and the flight (the `escaped`
ending). `g-battle-victory` is the exception: a won fight is an ending, not a kind of encounter, and
it is kept because the brief names it and every fight a side wins and holds ends this way.

| Id | Role | Register | BPM | Minutes | Loop | Intent |
|---|---|---|---|---|---|---|
| `g-title` | `front` | choral | 66 | 3.5 | yes | The first thing anyone hears: the castle theme stated whole by a single horn over low strings, widening to choir pads and drawing back to the horn, ending where it began. |
| `g-menu` | `front` | chamber | 66 | 3 | yes | Under the menus: solo piano and cello turning over the castle theme's first three notes and leaving them unfinished, music a player can wait in for an hour. |
| `g-login` | `front` | tender | 72 | 1 | no | Someone arriving into a place they cannot leave: one rising line on piano and strings that opens onto a major chord with its sixth left in, like waking in a room not known. |
| `g-gate` | `front` | pastoral | 96 | 0.75 | no | The town gate, with its fee paid: pizzicato and one clarinet phrase as someone steps from a street out onto a road, ending on a raised chord rather than a close. |
| `g-inn` | `place` | tender | 56 | 3.5 | yes | A bed paid for: slow piano and harp over a held low string in 3/4, a fire low in the room, nothing moving faster than breathing. |
| `g-tavern` | `place` | pastoral | 104 | 3.5 | yes | An evening in the common room: accordion, clarinet, bassoon and pizzicato strings in a lopsided 6/8 over a piano ostinato, one tune passed from player to player. |
| `g-raid-gather` | `place` | choral | 88 | 3.5 | yes | Names signed for a floor boss in a hall: low strings on a repeated fifth, one horn call answered by another, no drum yet, a held breath that builds and does not break. |
| `g-battle-ordinary` | `battle` | choral | 138 | 2.5 | yes | A fight on the road with creatures of the floor: palm-muted guitar and low strings in a driving 4/4 ostinato, a short minor phrase in the violins that turns and returns, timpani on the off-beats. |
| `g-battle-elite` | `battle` | choral | 120 | 2.5 | yes | The one stronger than its kind: heavy and half-time, bass drum on one and three, a low brass figure moving by semitones, strings entering a bar late because the creature is in no hurry. |
| `g-battle-ambush` | `battle` | choral | 152 | 2 | yes | Struck from cover: a bar of held silence broken by one hard accent, then a scramble of tremolo strings and snare, the pulse not found until the third bar. |
| `g-battle-duel` | `battle` | chamber | 100 | 3 | yes | Two people by agreement, watched: solo violin and solo cello trading phrases over a ticking pulse with room between the blows, a held string chord beneath for the ring of onlookers. |
| `g-battle-flight` | `battle` | choral | 164 | 2 | yes | Breaking off: breathless running strings and a snare roll, a figure climbing a step at a time that never reaches the top, no cadence. |
| `g-battle-victory` | `battle` | choral | 84 | 0.75 | no | A side holds the field: a horn phrase in the major coming down by step and breathing out, strings sustained, tired and plain, no fanfare. |
| `g-boss-clear` | `turn` | choral | 72 | 1.75 | no | The floor boss has fallen and the stair is open: the castle theme in the horn answered by strings, a half-closed cadence, worn and relieved, one more floor ahead. |
| `g-loss` | `turn` | tender | 50 | 1.75 | no | A fighter has died: solo cello and piano on a slow falling line with a single bell stroke, the loss said once and without a climax. |
| `g-nerve` | `turn` | chamber | 60 | 3 | yes | A person at the end of their nerve: one repeated piano note under pulsing string tremolo and a second interval that sits slightly wrong, rising a half step over a minute and never settling. |
| `g-feast-midwinter` | `year` | tender | 72 | 3.5 | yes | The shortest day in a lit room with a cream cake: harp, solo piano, hand bells and soft strings in 3/4, warm and small, the dark held outside. |
| `g-feast-turn-of-the-year` | `year` | pastoral | 108 | 3.5 | yes | The first morning of the year: wooden mallets pounding rice are the pulse (marimba, woodblock), clarinet and accordion carry a plain tune, and the count of years rises a step every phrase. |
| `g-feast-first-day-of-spring` | `year` | pastoral | 96 | 3.5 | yes | Fields declared green whether or not: pizzicato, flute and bassoon in a skipping 6/8, a picnic under the nearest flowering tree, three tunes for three colours in turn. |
| `g-feast-midsummer` | `year` | pastoral | 60 | 3.5 | yes | The longest day, hot and slow: nylon guitar, a drowsy accordion and a held cello in 12/8, a jug of barley tea on a step, nobody going far. |
| `g-feast-harvest-day` | `year` | pastoral | 84 | 4 | yes | The grain counted in: the fullest scoring of the five, strings, accordion, clarinet, bassoon and piano in 3/4, red rice on every table and a harvest nobody here planted. |
| `g-season-winter` | `year` | chamber | 52 | 4 | yes | The long dark: sparse piano and bowed vibraphone, notes far apart, the year at its lowest. |
| `g-season-spring` | `year` | pastoral | 92 | 4 | yes | The thaw: harp and flute running figures like water in a gutter, a clarinet answering, the first bird as a single piccolo note. |
| `g-season-summer` | `year` | pastoral | 76 | 4 | yes | The long light: guitar and clarinet in an easy 6/8, a bassoon walking beneath, a held violin note like heat over a road. |
| `g-season-autumn` | `year` | tender | 66 | 4 | yes | The year turning: cello and oboe on falling lines in 3/4, the harvest in, the days shortening a bar at a time. |
| `g-rain` | `year` | chamber | 58 | 4 | yes | Rain on a roof: piano in irregular staccato patter over a held string in 6/8, played by the instruments and not by a recording. |
| `g-snow` | `year` | tender | 48 | 4 | yes | Snow: celesta, music box and muted strings very high and very quiet, almost no pulse, each note falling and settling. |
| `g-stratum-1` | `overture` | pastoral | 88 | 4 | no | The Lowlands: old settled country, a farm, a mill and a ford held by other peoples. The lark theme in the flute, the castle theme once, the company theme with eight voices to close. |
| `g-stratum-2` | `overture` | pastoral | 96 | 4 | no | The Marches: farmland going back to the wild, hedge, orchard and granary left to themselves. The hedge turn in the clarinet, the castle theme once, seven voices to close. |
| `g-stratum-3` | `overture` | chamber | 66 | 4.5 | no | The Lakes and the North: colder country, fewer kinds of thing in greater numbers. The long fifths on the harp, the castle theme once, six voices to close. |
| `g-stratum-4` | `overture` | chamber | 58 | 4.5 | no | The Deep Woods: forest that defeats the eye. The answering in canon between wooden winds, the castle theme once, five voices to close. |
| `g-stratum-5` | `overture` | pastoral | 112 | 4 | no | The Bloom: small things in very large numbers. The swarm in marimba and pizzicato, the castle theme once, four voices to close. |
| `g-stratum-6` | `overture` | choral | 72 | 4.5 | no | Iron and Ice: ore, cold and height, a town wherever there is a seam. The hammer in low brass, the castle theme once, three voices to close. |
| `g-stratum-7` | `overture` | chamber | 76 | 4.5 | no | The Old Works: country that was built and then emptied. The sarabande on harpsichord and organ, the castle theme once, two voices to close. |
| `g-stratum-8` | `overture` | choral | 90 | 4 | no | The Last Charted: hot, wet and steep. The rains in marimba and metallophone, the castle theme once, the oboe alone to close. |
| `g-stratum-9` | `overture` | tender | 54 | 4 | no | The Islands: small, bare, windy ground. The gaps for solo violin, the castle theme once, the oboe alone, slightly wrong, to close. |
| `g-stratum-10` | `overture` | tender | 64 | 4.5 | no | The Crown: the nine strata kept in small. The household chorale, the castle theme once, the oboe alone, slightly wrong, to close. |
| `g-company-9` | `company` | chamber | 68 | 3.5 | no | The First Company at full strength: nine solo voices entering a bar apart, the oboe first and the cello last, the theme settling on the tonic. |
| `g-company-8` | `company` | chamber | 66 | 3.25 | no | Eight voices; the cello is gone and a bar of rest stands where its entry would be. |
| `g-company-7` | `company` | chamber | 64 | 3 | no | Seven voices; the clarinet is gone and a bar of rest stands where its entry would be. |
| `g-company-6` | `company` | chamber | 62 | 2.75 | no | Six voices; the flute is gone and a bar of rest stands where its entry would be. |
| `g-company-5` | `company` | chamber | 60 | 2.5 | no | Five voices; the bassoon is gone and a bar of rest stands where its entry would be. |
| `g-company-4` | `company` | chamber | 58 | 2.25 | no | Four voices; the harp is gone and a bar of rest stands where its entry would be. |
| `g-company-3` | `company` | chamber | 56 | 2 | no | Three voices; the horn is gone and a bar of rest stands where its entry would be. |
| `g-company-2` | `company` | chamber | 54 | 1.75 | no | Two voices; the piano is gone and a bar of rest stands where its entry would be. |
| `g-company-1` | `company` | chamber | 52 | 1.5 | no | The oboe alone, plainly, the theme settling on the tonic, played exactly; the violin is gone and a bar of rest stands where its entry would be. |
| `g-finale` | `close` | choral | 66 | 5.5 | no | The album's end that states no outcome: the castle theme in full by horn, strings and choir, thinning to the Company's oboe alone, and the opening bar of `g-title` returning quietly. |
| `g-credits` | `close` | tender | 60 | 6 | no | A long quiet suite: the ten stratum themes in order, each on its own solo voice, the Company's oboe between them, ending on a held piano chord left to ring out. |

The `g-company-<k>` tracks use the first `k` voices of the section 4 table, with tempo 50 BPM
plus 2 for each voice; the `g-stratum-<n>` overtures close with the company's voices on the stratum's
last floor, so the Last Charted overture closes on the oboe played exactly and the Islands and Crown
overtures close on it "as told" (section 4).

## 10. Reference listening

For the owner and for a human tuning the album. These are the works whose spirit the four registers
translate. Do not copy a name, a title or a melody from them into any track line, title or
prompt; the generator refuses their names (`denied-names.txt`).

- The anime *Frieren: Beyond Journey's End*, music by Evan Call: a long journey remembered, chamber
  strings, piano and woodwind, nostalgic and restrained (the chamber register).
- The original *Sword Art Online* Aincrad soundtrack, music by Yuki Kajiura: wordless layered
  choir, dramatic strings, minor-key pathos with modal colour, guitar and orchestra in battle
  (the choral register).
- The Studio Ghibli films, music by Joe Hisaishi: pizzicato, accordion, small waltzes, piano
  ostinato and whimsy (the pastoral register).
- The anime *Violet Evergarden*, music by Evan Call: tender, sweeping piano and strings, a music box
  and long melodic lines (the tender register).

## 11. What the generator and the template hold

- [`denied-names.txt`](denied-names.txt): one name per line, matched as a case-insensitive
  substring against every prompt, title and exclude. A line beginning with `#` is a comment. A
  denied name that is a substring of an ordinary word breaks real rows (`enya` is in "Kenyan",
  `agil` in "agile"), so each entry is a whole name that is not part of a common word.
- [`../ost-prompt.template.md`](../ost-prompt.template.md): the preamble of the mega-prompt, with
  two placeholders, `{{TRACK_COUNT}}` and `{{TRACKS}}`. It restates sections 2, 5, 6 and 7 in short form.
  No line of it begins with `### `, because the generator prints each row as a `### ` heading and the
  count of those lines is the count of tracks.
- Rows reach the generator as the CSV files of section 1.
