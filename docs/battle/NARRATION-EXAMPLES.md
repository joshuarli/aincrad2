# Narration examples

A gallery of how a fight reads. Every "now" block is the unedited output of the command
above it on the current tree; `...` marks a cut. The "earlier" blocks are the telling
from before narration told fights as prose (every begin and resolve, every gauge note,
every arrival with its band number). They are kept for the contrast in register, are not
reproducible, and gauge-only lines were already left out of them. How narration is built
is in [BATTLE.md](../BATTLE.md) section 5; how to write the words is in
[AUTHORING.md](AUTHORING.md).

What to look for:

- A fight is a handful of lines, not a ledger. A blow's damage is quoted in its own sentence
  ("for 55 slash damage"); breath, pain and nerve are in the chip ledger beside each sentence on
  the fight sheet, and prose names the wound ("a deep cut", "a cracked rib").
- A stretch of blows that decided nothing is one sentence with a count and who had the
  better of it.
- Names, not numbered bands: "the first great wolf", not "band 3".
- A deed is told once, in the sentence of the blow that did it, and what it did to
  anyone's heart follows only where it decided something. A death is told by the fall, not
  again by the part that was destroyed in the blow or by a closing line.
- A fight is headlined by its sides and, after a comma, the course it took; never by a label
  before them. Those who "broke and ran" are the ones who lived to run.

## Volume and lint

`battlelab measure --seeds 1..20` (twenty seeds each, first cell) reports how the tellings
read. Every lint count (gauge-only, gauge-prose, unresolved or ambiguous pronouns, restated
sentences, grammar, headline, body, vague, deed told twice) is zero on all fifteen rows
below, which are the standard scenarios the lint reads. The shape columns are the share of a
fight's sentences with one skeleton (names, figures and verb masked); the last column is how
many different skeletons there are for every hundred sentences told, over the twenty fights
(higher is more varied). A fight of five or six sentences has one shape in a large share of
very little, which is why the bound on the commonest shape holds only for fights of sixteen
sentences or more.

| Scenario | Prose lines per fight (max) | Commonest shape, mean / worst (permille) | Distinct skeletons per 100 sentences |
|---|---|---|---|
| floor1-frenzy-boar | 3.5 (5) | 319 / 500 | 51.4 |
| floor1-ruin-kobold-trooper-pair | 9.3 (15) | 114 / 166 | 48.7 |
| party-vs-kobolds | 20.3 (32) | 53 / 83 | 59.9 |
| party-3v3-wolves | 22.8 (36) | 53 / 90 | 59.1 |
| boss-floor1 | 33.0 (42) | 32 / 64 | 41.8 |
| boss-floor2 | 10.0 (15) | 104 / 200 | 59.2 |
| duel-mirror | 11.0 (15) | 98 / 200 | 47.1 |
| party-leader-death | 19.2 (29) | 57 / 95 | 45.2 |
| flee-from-many | 5.7 (9) | 187 / 250 | 34.2 |
| tempo-ambush | 13.4 (22) | 78 / 111 | 39.8 |
| floor1-hill-wolf-party | 16.5 (25) | 66 / 100 | 51.2 |
| floor3-dark-elf-skirmisher | 7.3 (13) | 147 / 200 | 56.2 |
| floor2-storm-hornet | 5.6 (8) | 185 / 250 | 45.1 |
| party-vs-windwasps | 17.1 (25) | 71 / 142 | 52.0 |
| solo-vs-windwasps | 23.2 (29) | 44 / 66 | 59.9 |

## A boss fight

`battlelab narrate boss-floor1 --seed 2 --tier headline` is the one-sentence tier:

```text
Ren, Kaito and Mei against the Kobold Lord and the kobold sentinel, with the lead changing hands; Kaito broke and ran, and Ren and Mei fell.
```

`battlelab narrate boss-floor1 --seed 2` (full tier), now, opening and ending:

```text
Ren, Kaito and Mei met the Kobold Lord and the kobold sentinel.
"I know these," Ren, Kaito and Mei called, and said what to watch for.
The Kobold Lord's Tail Sweep came round at knee height and found nobody: Ren, Kaito and Mei got over the tail.
Ren and Mei gave the word to bring down the Kobold Lord first.
Mei's Slant went high and caught the Kobold Lord's head for 85 slash damage, leaving it berserk.
The fight went back and forth for five blows; two drew blood, and Kaito, Mei and Ren came out ahead.
Half the strength of the Kobold Lord was gone, and the Kobold Lord knew it: it drew back, covered up, and made the company come to it.
Armor rang on stone somewhere behind the lord, and then the kobold sentinel was in the fight.
The Kobold Lord had called, and the kobold sentinel had come. The company no longer faced one.
...
The Kobold Lord's Ukifune got home, and the blow hurt Ren's head for 138 slash damage.
Ren's head was off, and lying apart from them.
Ren died.
The Kobold Lord had caught the movement and was on Ren before the blow could be finished.
The Kobold Lord had been one blow from the end, and it was Ren who lay dead.
Mei died where they lay.
The Kobold Lord and the kobold sentinel held the ground, and Kaito ran.
Neither side kept the tide for long, until the Kobold Lord's side kept the ending.
```

Earlier, the same opening:

```text
It was Ren, Kaito and Mei against the Kobold Lord and the kobold sentinel.
The Kobold Lord changes its fighting form.
The Kobold Lord began a Skull Splitter.
Ren shouted to the others.
Kaito called out.
Mei called out.
"I know these," Ren called, and told the others how they came on.
Kaito had fought this kind before, and said in a few words what to watch for.
Mei called out what they knew of these.
Ren, Kaito and Mei began a sidestep.
Ren, Kaito and Mei gave ground on a slant.
```

The three calls are one sentence; the sweep is one sentence naming who it reached and who
got clear; the lord's turn into wariness is one line that says what it meant.

## A pair of duelists

`battlelab narrate duel-mirror --seed 4`, now (the whole fight):

```text
Ren and Kaito faced each other.
First blood went to Ren: a line opened across Kaito's left arm.
Kaito gave and took five blows with Ren, all drawing blood, and landed the more.
Ren cut into Kaito's right leg where it was already bleeding for 12 slash damage, a deep cut that left Kaito shaken.
Ren gashed Kaito's left leg for a clean 12 slash damage, a deep cut; the cut was long, and deep enough to matter.
Kaito sliced into Ren's torso for 21 slash damage, a gash that left Ren shaken; Ren folded an arm over the place.
Ren's edge went into the meat of Kaito's right leg and came out red for 12 slash damage, a deep cut that left Kaito reeling with pain.
Kaito's right leg lay on the ground nearby.
Kaito's edge crossed Ren's ribs and left the ribs showing for 15 slash damage.
Ren's legs went, and they did not get up.
Ren never woke.
Ren had maimed Kaito and not finished the work; Kaito was the one who finished Ren.
```

Earlier, the same fight began:

```text
Ren and Kaito faced each other.
Ren began a cut.
Kaito began a cut.
Ren's blade opened Kaito's left arm for 10 slash damage, a deep cut; the blood came quickly.
The blood Kaito had lost was beginning to tell.
Kaito was the first to bleed, from the left arm, where Ren's edge had been.
Ren drew the first blood, and stood a little straighter.
Kaito said nothing, and gave ground.
```

## A flight

`battlelab narrate flee-from-many --seed 1`, now (the whole fight). A side that won by
getting away is told as having got away, not as having beaten the other:

```text
Ren and Kaito faced each other.
Ren was the first to bleed, from the left leg, where Kaito's edge had been.
Ren gave and took six blows with Kaito, three drawing blood, and Kaito landed the more.
Ren's whole weight went behind the cut, which cut through meat and into the bone of Kaito's left hand for 5 slash damage, a cut to the bone.
Ren got clear and did not look back.
Kaito could not follow, and the fight was over.
```

Earlier, the telling ran to 27 lines and ended `Ren was gone from the fight, running.
It was decided. Ren beat Kaito and let it end there.`

## A party fight and the fall of a leader

`battlelab narrate party-leader-death --seed 1`, now, the first lines and the last:

```text
Ren, Kaito, Mei and Sora met three kobolds.
Ren's edge went into the meat of the first kobold's left arm and came out red for 10 slash damage, a deep cut.
Kaito bit into the first kobold's torso for 18 slash damage, a gash that left it shaken; the first kobold folded an arm over the place.
The first kobold's bruised torso took Mei's warhammer again and did not take it well for 26 blunt damage, a cracked rib that left it broken and off balance.
The fight went out of the first kobold all at once.
The first kobold showed the cut too early, and Mei hit it before the cut was half begun.
The third kobold cleaved into Kaito's left eye.
Kaito's left eye was useless now.
Sora's point went into the first kobold's torso again, deeper than before for a precise 16 pierce damage.
The first kobold went over on its side and did not move again.
Ren fell and did not rise.
Kaito kept the pressure on and tore the second kobold for 18 slash damage, a gash that left it broken.
...
Sora found a gap and went through at a run.
Mei stopped the second kobold from getting away.
Mei finished the second kobold for 21 blunt damage; the last blow to the torso was heard across the field.
Kaito and Mei were left standing, and the fight went out of the third kobold.
```

The leader's fall is one line; what it did to the others is the sentences around it, and
a rout is told for the first to break, the rest by their flights. Earlier, the fall shared
the page with a dozen notes of nerve (`Mei was exultant now.`, `The second kobold's nerve
was going.`, `Kaito and Mei were wavering.`).

## An ambush

`battlelab narrate tempo-ambush --seed 3`, now, the opening and the ending. It says who saw whom first
and stops; the ending names the reversal if there was one.

```text
Two hill wolves stood in the way of Ren and Kaito.
Ren and Kaito never saw two hill wolves until the fight was on.
Ren's edge bit to the bone of the first hill wolf's left hindleg for a clean 19 slash damage, a dead nerve.
Ren's whole weight went behind the cut, which cut through meat and into the bone of the first hill wolf's right hindleg for a telling 19 slash damage, a dead nerve that left it reeling with pain.
A hard cut from Kaito left the first hill wolf's right foreleg hanging open for a precise 19 slash damage, a deep cut that left it off balance.
"I know these," Ren called, and said what to watch for.
...
Ren's edge opened the second hill wolf's body again, beside the earlier wound and deeper for a precise 5 slash damage.
The second hill wolf collapsed and was still.
Two hill wolves did not survive Ren and Kaito.
Ren had been caught out, and won anyway.
```

## Viewpoints

The chronicler sees everything; a participant tells what they saw and names a technique
only if they know it. Viewpoints are `omniscient` or a combatant's scenario name
(`battlelab narrate boss-floor1 --seed 2 --viewpoint illfang`). The raiders' telling
differs from the chronicler's by a single sentence (the lord's reading of a flight), but
the lord, who has not learned the raiders' sword skills, tells Mei's blow as
`Mei's rapid diagonal cut went high and marked the Kobold Lord's head, leaving it
berserk.` where the chronicler names it: `Mei's Slant went high and caught the Kobold
Lord's head, leaving it berserk.`

The anatomy fixtures show the split sharply. `battlelab narrate audit-two-headed-drake-eyes
--seed 1` from the chronicler's seat:

```text
Kaito laid open the two headed drake's left eye.
The two headed drake could not make the left eye do anything.
Mei landed the blow on the two headed drake's left eye.
The two headed drake's left eye was beyond saving.
The two headed drake had one eye left.
Kaito hewed into the two headed drake's right eye.
The blow destroyed the two headed drake's right eye.
Everything went dark for the two headed drake.
```

With `--viewpoint hunter-1` the last line is `The two headed drake had no eyes left.`
instead: the hunters see the inventory change, and only the chronicler is told sight
itself was lost, from the recorded sight value rather than from the eye wound.

`audit-two-headed-drake-heads` (`--viewpoint hunter-5 --explain`) shows the same rule for
actions. When a head can no longer supply its bite, the participant is told `The two
headed drake's bite never landed.`, and `--explain` prints the phrase and the evidence
events behind it:

```text
The two headed drake's bite never landed.
    from phrase "action-interrupted" variant 0 (0 conditions), beat 402; evidence #714
```

A hunter has no exact descriptor of which head started the bite, so the sentence does not
say "left head"; a head that works no more is not news by itself, and the sheet's anatomy
panel shows the count. A report of a defeat is told only to the speaker, those who heard
it and the chronicler (`defeat_reports_use_the_exact_receipt_and_only_reach_the_recorded_audience`
in `crates/battle-text/src/narrate.rs`).

## Reproduce

```sh
battlelab measure --seeds 1..20            # the table above (the last column reads many fights at once)
battlelab narrate party-vs-windwasps --seeds 1..8   # many fights in one go, each under its seed and headline
battlelab measure boss-floor1 --detail     # each finding, with the phrase and wording behind it
battlelab narrate boss-floor1 --seed 2 --tier headline
battlelab narrate boss-floor1 --seed 2 --viewpoint illfang
battlelab narrate audit-two-headed-drake-eyes --seed 1 --viewpoint hunter-1
battlelab check --only narration-reads-well
```
