# Recorded anatomy and source examples

These excerpts use actual `Recorder::Log` records from the frozen merged main96 source candidate,
seed 1, cell 0. They do not require a full trace or the final battle state.
[The acceptance ledger](narration-acceptance.json) retains the selected records,
immutable audience registry, digests, source hashes and focused check evidence.
The final CLI produced these records; the complete CI gate is not claimed.

The production battle fingerprint is
`5df9e87f5bfc02a565079c7660efe7d8e03a07a8f2b6e34e16067abb2e5612ad`;
the test-layer battle fingerprint is
`607b9d883a200c141114b71cdb1f7ab5adb486528eee211f73258d6865a6a8f7`.

## A head stops supplying its bite

`audit-two-headed-drake-heads` gives six hunters a head-targeting order and gives
the drake endurance 40, so local head integrity can fail while it remains alive.
It does not invent a severed head: two heads remain attached.

| Viewpoint | Actual sentence | Evidence |
| --- | --- | --- |
| Omniscient | The two headed drake's left head could not finish its bite. | #705 |
| Hunter 5, ActorId 4 | The two headed drake's bite never landed. | #705 |
| Omniscient | No sentence: a head that works no more is not news, and the sheet's anatomy panel shows the count. | #702 |

At tick 110, #702 records one working head and two working eyes with sight still
true. The telling does not repeat it: only sight lost is told in prose. Interruption #705 names startup #622, instance 0, generation 0, clock 1,
part 2, with reason `SourceLost`. The participant has no exact source descriptor
for that startup, so its sentence does not identify the left head.

The second head has a distinct startup #630, instance 1, clock 2, part 4.
Independent body control #713 cancels it in #714 with `Control(Body)`. The fixture
checks those separate causes; it does not promise a restart during that body
control. The near miss uses the same roster and seed with the targeting order
cleared and lacks the living one-head function change.

Cue evidence must identify the same startup as the interruption. An observation
of #630 cannot prove a reading of #622, even when both use the same bite technique.
Participant prose also omits another actor's private cue interpretation.

## Finite eyes and actual sight

`audit-two-headed-drake-eyes` gives three hunters an eye-targeting order.
Actual eye damage has positive structural damage and zero vitality loss; those
hits are harmful and are no longer described as doing no harm.

| Viewpoint | Actual sentence | Evidence |
| --- | --- | --- |
| Hunter 1, ActorId 0 | The two headed drake had one eye left. | #123 |
| Hunter 1, ActorId 0 | The two headed drake had no eyes left. | #313 |
| Omniscient | Everything went dark for the two headed drake. | #312 |

At tick 30, #121 destroys part 5. Authoritative #122 records one remaining
working eye and sight true. Public #123 records one remaining eye, with working
counts and sight unknown. Audience 0 contains actors `[0, 1, 2, 3]`.

At tick 70, #311 destroys part 6. Authoritative #312 records zero eyes, zero
working eyes and sight false. Public #313 records zero eyes with working counts
and sight unknown; audience 1 contains actors `[0, 1, 2]`. The participant can
tell the observed inventory loss. The omniscient blindness sentence uses the
recorded sight value rather than inferring it from an eye wound.

## A recorded defeat report

The native ordinary-offer fixture emits an actual report, rather than constructing
report rows for the narrator. It uses a minimal pack and explicit dossier role
names; it is not a production balance example.

| Viewpoint | Actual sentence | Evidence |
| --- | --- | --- |
| Omniscient | Witness reported the fall of Boss. | #15, #26 |
| Sender, ActorId 0 | Witness reported the fall of Boss. | #15, #26 |
| Listener, ActorId 3 | Witness reported the fall of Boss. | #15, #26 |
| Excluded guard, ActorId 2 | No report sentence. | None |

Receipt #15 is `Died { actor: 1, by: None }`. Report #26 names that receipt,
sender 0 and defeated actor 1, with confidence 255 and audience set 2: `[0, 3]`.
Both occur at tick 0 in this zero-startup native fixture. The narrator uses only
the log and its immutable audiences. Listener fact #27 and exact morale change
#28 are private consequences and do not enter the public report sentence's proof.
The objective defeat is not repeated as another death or tide award.

## Before and after: volume, variety and correctness

The narration lane changed the full tier from a log of every begin, resolve and gauge note
into the prose of the fight. Measured with `battlelab measure --seeds 1..20` (twenty seeds of
each scenario, its first cell; "before" is the commit before the lane's first change, "after" the
current tree). Lines per fight is what the sheet shows as prose; the old telling's lines include
the gauge notes ("Ren's breath stood at 100, having been 97") that the chip ledger beside each step
already carries, which is why the old numbers are large. The counts of gauge-only, unresolved,
ambiguous and restated sentences are totals over the twenty fights. Commonest shape is the share
of a fight's sentences that have one skeleton (names, figures and verb masked); `*` marks fights of
five or six sentences, where one shape is a large share of very little.

| Scenario | Lines per fight | Commonest shape (mean, permille) | Gauge-only sentences | Unresolved pronouns | Ambiguous pronouns | Restated sentences |
|---|---|---|---|---|---|---|
| floor1-frenzy-boar | 15.3 -> 6.4 | 200 -> 250* | 797 -> 0 | 0 -> 0 | 15 -> 0 | 30 -> 0 |
| floor1-ruin-kobold-trooper-pair | 74.6 -> 16.7 | 89 -> 76 | 8703 -> 0 | 45 -> 0 | 196 -> 0 | 414 -> 0 |
| party-vs-kobolds | 73.2 -> 35.8 | 129 -> 58 | 4566 -> 0 | 83 -> 0 | 148 -> 0 | 247 -> 0 |
| party-3v3-wolves | 81.5 -> 43.1 | 117 -> 44 | 4641 -> 0 | 166 -> 0 | 120 -> 0 | 442 -> 0 |
| boss-floor1 | 137.8 -> 51.3 | 174 -> 62 | 10883 -> 0 | 146 -> 0 | 393 -> 0 | 508 -> 0 |
| boss-floor2 | 40.0 -> 15.7 | 191 -> 76 | 5208 -> 0 | 29 -> 0 | 130 -> 0 | 144 -> 0 |
| duel-mirror | 29.0 -> 14.2 | 200 -> 111 | 3489 -> 0 | 107 -> 0 | 90 -> 0 | 111 -> 0 |
| party-leader-death | 62.3 -> 35.2 | 127 -> 54 | 2319 -> 0 | 118 -> 0 | 149 -> 0 | 115 -> 0 |
| flee-from-many | 21.1 -> 5.2 | 200 -> 250* | 1914 -> 0 | 73 -> 0 | 27 -> 0 | 31 -> 0 |
| tempo-ambush | 73.0 -> 19.1 | 124 -> 83 | 3162 -> 0 | 82 -> 0 | 90 -> 0 | 233 -> 0 |

The headline of every fight now says how it ended and what it cost from recorded events only
(`A see-saw: Ren, Kaito and Mei against the Kobold Lord and the kobold sentinel; Ren, Kaito and Mei
broke and ran, and Ren and Mei fell.`). `battlelab check --only narration-reads-well` fails when any
column above other than lines per fight and the commonest shape goes above zero (restated sentences may
appear in at most one fight in twenty), when one shape stands in more than 15% of a fight of sixteen
sentences or more, or when a headline names a party the telling never mentions.

The excerpts below are real tellings from `battlelab narrate`.

### A boss fight

`battlelab narrate boss-floor1 --seed 2`. Opening of the lord's fight.

Before: 129 lines in all (gauge-only lines left out; the sheet showed them as chips). After: 51 lines.

Before:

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
The Kobold Lord's Tail Sweep came round at knee height and found nobody: Ren, Kaito and Mei got over it.
Ren, Kaito and Mei slipped aside.
The Kobold Lord's Skull Splitter was slow enough to see. Ren was not there for it.
Ren called out.
Mei shouted to the others.
```

After:

```text
Ren, Kaito and Mei met the Kobold Lord and the kobold sentinel.
The Kobold Lord changed its fighting form.
"I know these," Ren, Kaito and Mei called, and said what to watch for.
The Kobold Lord's Tail Sweep came round at knee height and found nobody: Ren, Kaito and Mei got over the tail.
Ren and Mei gave the word to bring down the Kobold Lord first.
Mei's Slant went high and caught the Kobold Lord's head for 85 slash damage, leaving it berserk.
First blood went to the Kobold Lord: a line opened across Mei's torso.
The Kobold Lord shifted into another way of fighting.
Ren, Kaito and Mei had been told this would come; their feet stayed planted.
Half the strength of the Kobold Lord was gone, and the Kobold Lord knew it: it drew back, covered up, and made the company come to it.
Armor rang on stone somewhere behind the lord, and then the kobold sentinel was in the fight.
The Kobold Lord had called, and the kobold sentinel had come. The company no longer faced one.
The Kobold Lord's edge went into the meat of Mei's right arm and came out red: a precise 31 slash damage, a deep cut.
Mei lost hold of their iron sword.
The Kobold Lord had made Mei lose the iron sword, and Mei never got it back.
The Kobold Lord had broken something in Mei: the kobold sentinel took heart, and Ren and Kaito faltered.
```

Each call, begin and resolve pair, and gauge note is gone; the party's calls are one sentence, the sweep is one sentence naming who it reached and who got clear, and the lord's turn into wariness is one line that says what it meant.

### A pair of duelists

`battlelab narrate duel-mirror --seed 4`. A whole mirror duel.

Before: 30 lines in all (gauge-only lines left out; the sheet showed them as chips). After: 15 lines.

Before:

```text
Ren and Kaito faced each other.
Ren began a cut.
Kaito began a cut.
Ren's blade opened Kaito's left arm for 10 slash damage, a deep cut; the blood came quickly.
The blood Kaito had lost was beginning to tell.
Kaito was the first to bleed, from the left arm, where Ren's edge had been.
Ren drew the first blood, and stood a little straighter.
Kaito said nothing, and gave ground.
Kaito's edge crossed Ren's ribs and left them showing: 21 slash damage, a gash.
Ren drew the edge across Kaito's left leg and it parted to the muscle: 12 slash damage, a deep cut.
Kaito's edge opened Ren's torso again, beside the earlier wound and deeper, for 21 slash damage, a gash.
A hard cut from Ren left Kaito's right leg hanging open: 12 slash damage, a deep cut.
Kaito drew the edge across Ren's left arm and it parted to the muscle: 10 slash damage, a deep cut.
Ren drew the edge across Kaito's right leg and it parted to the muscle: 12 slash damage, a deep cut that left them shaken.
The right leg had carried Kaito hurt; it would not carry them any longer.
What Ren broke in Kaito gave the others hope.
```

After:

```text
Ren and Kaito faced each other.
First blood went to Ren: a line opened across Kaito's left arm.
Five blows went each way between Kaito and Ren, five drawing blood, and Kaito landed more.
Ren cut into Kaito's right leg where it was already bleeding for 12 slash damage, a deep cut that left Kaito shaken.
Kaito's right leg had been going for a while, and now it was gone.
Ren gashed Kaito's left leg for a precise 12 slash damage, a deep cut; the cut was long, and deep enough to matter.
That was one blow too many for Kaito's left leg: it folded.
Kaito sliced into Ren's torso for 21 slash damage, a gash that left Ren shaken; Ren folded an arm over the place.
Ren's edge went into the meat of Kaito's right leg and came out red: 12 slash damage, a deep cut that left Kaito reeling with pain.
Kaito's right leg lay on the ground nearby.
Kaito's edge crossed Ren's ribs and left the ribs showing: 15 slash damage.
Ren's legs went, and they did not get up.
Ren never woke.
Ren had maimed Kaito and not finished the work; Kaito was the one who finished Ren.
Kaito walked away; Ren did not.
```

Begin/resolve pairs, repeated first-blood lines, and the breath, pain and footing notes are folded: the sheet's chips carry the gauges. Five exchanges that decided nothing are one sentence with a count.

### A party fight

`battlelab narrate party-3v3-wolves --seed 2`. The first lines, then how it ended.

Before: 118 lines in all (gauge-only lines left out; the sheet showed them as chips). After: 60 lines.

Before:

```text
It was Ren, Kaito and Mei against three great wolves.
Mei began a effort to get the fallen up.
The first great wolf slunk forward, hackles up, from band 4 to band 3.
The second great wolf padded closer, from band 4 to band 3.
The third great wolf came on, low to the ground, from band 4 to band 3.
Ren moved up into the line, from band 2 to band 3.
Kaito came forward from band 2 to band 3.
Three great wolves began a bite.
Ren began a cut.
Kaito began a swing.
The first great wolf pulled Ren down for 7 pierce damage; they did not get up.
The first great wolf was the first to taste blood: Ren's, from the right arm.
```

After:

```text
Ren, Kaito and Mei met three great wolves.
The first great wolf was the first to taste blood: Ren's, from the right arm.
Ren fought for the opening and tore the second great wolf for 10 slash damage, a deep cut.
The second great wolf's left hindleg buckled, and from then on it fought on what was left.
Kaito and Mei saw what Ren had done to the second great wolf and took heart.
Kaito hammered the second great wolf's left hindleg for a precise 13 blunt damage, a crushed bone.
Kaito's blow turned the fight, and two great wolves faltered.
The second great wolf found room at last and sank teeth into Kaito for 4 pierce damage, a puncture.
Kaito's warhammer slid out of fingers that could no longer hold it.
Ren saw what the second great wolf had done to Kaito and faltered.
The third great wolf sank its teeth into Ren's left hand and shook: 4 pierce damage, a puncture.
Ren's fingers had stopped obeying.
```

The wolves close in as one beat (not three arrivals and a band for each), an exchange is its blow and what it left, and the heart anyone took is said once, naming who, in the sentence of the blow that moved it.

### A flight

`battlelab narrate flee-from-many --seed 1`. Ren gets away from Kaito. The old telling had no word for escaping; it said Ren *beat* Kaito.

Before: 27 lines in all (gauge-only lines left out; the sheet showed them as chips). After: 6 lines.

Before:

```text
Ren and Kaito faced each other.
Kaito began a cut.
Kaito's edge went into the meat of Ren's left leg and came out red: 12 slash damage, a deep cut.
That was the first blood of the fight, Ren's, off the edge of Kaito's longsword.
Kaito drew the first blood, and stood a little straighter.
Ren said nothing, and gave ground.
Ren began a quick return cut.
Ren cut deep into Kaito's right arm for 6 slash damage, a gash; the cut was long, and deep enough to matter.
Ren began a parry.
Ren waited on the blow with the blade ready.
Ren's parry beat Kaito's longsword aside and left them open.
Seeing Ren turn the blow aside steadied the others.
Ren opened a long cut across Kaito's body for 18 slash damage, a gash.
Ren angled the blade to turn what was coming.
Ren met the blow with a parry and turned it; Kaito stumbled past.
Ren's deed changed how the watching fighters held themselves.
Ren's blade opened Kaito's left arm for 9 slash damage, a deep cut; the blood came quickly.
Ren was set to parry now.
Ren's parry took Kaito's longsword off its line.
Ren was flowing now.
Ren's edge bit to the bone of Kaito's left hand: 5 slash damage, a cut to the bone.
Kaito's fingers had stopped obeying.
What Ren broke in Kaito gave the others hope.
Kaito's edge crossed Ren's ribs and left them showing: 21 slash damage, a gash.
Ren was gone from the fight, running.
It was decided.
Ren beat Kaito and let it end there.
```

After:

```text
Ren and Kaito faced each other.
Ren was the first to bleed, from the left leg, where Kaito's edge had been.
Ren's whole weight went behind the cut, which cut through meat and into the bone of Kaito's left hand for 5 slash damage, a cut to the bone.
Kaito's left hand hung, and would not lift.
Ren got clear and did not look back.
Kaito could not follow, and the fight was over.
```

A side that won by getting away is told as having got away (`ending=escaped`), and the headline says so too: "Ren got away from Kaito, and nobody fell."

### A death

`battlelab narrate party-leader-death --seed 1`. Ren, the party's leader, falls. The lines around it.

Before: 78 lines in all (gauge-only lines left out; the sheet showed them as chips). After: 41 lines.

Before:

```text
That changed the fight. Sora had made them look again.
Mei was exultant now.
The second kobold's nerve was going.
The third kobold's nerve broke.
The first kobold had broken first, and the third kobold had watched it happen; now it was the third kobold's turn.
The third kobold's side had most of its strength left. Its nerve went first.
With the first kobold fallen, Sora's companions held their ground.
Ren fell, and that was all.
Kaito and Mei were wavering.
The fight went out of Sora all at once.
The second kobold began a cut.
```

After:

```text
Fear had gone from the first kobold to the third kobold like fire along a rope.
Most of the strength on the third kobold's side was still there when the nerve went.
Ren fell and did not rise.
Sora's nerve broke.
Kaito kept the pressure on and tore the second kobold for 18 slash damage, a gash that left it broken.
The second kobold wanted only to be away.
The second kobold had held until the first kobold gave way. After that there was nothing left to hold for.
The blows had taken less than fear took from the second kobold's side.
```

Before, the death shared the page with a dozen notes of nerve; after, the fall is one line and what it did to the others (Sora's nerve breaking) follows it.

### An ambush

`battlelab narrate tempo-ambush --seed 3`. The opening of a fight Ren and Kaito were caught in.

Before: 99 lines in all (gauge-only lines left out; the sheet showed them as chips). After: 28 lines.

Before:

```text
It was Ren and Kaito against two hill wolves.
One side was on them before the other knew there was a fight.
Ren and Kaito were surprised now.
Ren turned an ambush into a victory.
Ren could not see.
Kaito could not see.
The first hill wolf called out.
The second hill wolf shouted to the others.
The first hill wolf stepped up to meet them, from band 2 to band 1.
The second hill wolf moved up into the line, from band 2 to band 1.
Ren had one head and two eyes left; one head and two eyes still worked.
Kaito had one head and two eyes left; one head and two eyes still worked.
Ren shouted to the others.
Two hill wolves began a lunge for a limb.
```

After:

```text
Two hill wolves stood in the way of Ren and Kaito.
Ren and Kaito never saw two hill wolves until the fight was on.
Ren's edge bit to the bone of the first hill wolf's left hindleg: a precise 19 slash damage, a dead nerve.
The first hill wolf could put no weight on the left hindleg after that.
The first hill wolf was the first to bleed, from the left hindleg, where Ren's edge had been.
Ren's whole weight went behind the cut, which cut through meat and into the bone of the first hill wolf's right hindleg for a precise 19 slash damage, a dead nerve that left it reeling with pain.
The first hill wolf's right hindleg buckled, and from then on it fought on what was left.
A hard cut from Kaito left the first hill wolf's right foreleg hanging open: a precise 19 slash damage, a deep cut that left it off balance.
The first hill wolf's right foreleg would no longer take weight.
The first hill wolf could see nothing now.
"I know these," Ren called, and said what to watch for.
Ren picked the spot and tore the first hill wolf's left eye, a precise blow.
```

The opening says who saw whom first and stops; the retrospective `turned an ambush into a victory` is told when the fight ends, not before it begins, and the two ambushed fighters are no longer said to be blind when only their heads had stopped working for the first instant.

### A pair of troopers

`battlelab narrate floor1-ruin-kobold-trooper-pair --seed 1`. Ren against two kobold troopers.

Before: 75 lines in all (gauge-only lines left out; the sheet showed them as chips). After: 15 lines.

Before:

```text
It was Ren against two kobold troopers.
Ren began a cut.
Two kobold troopers began a wound-up swing.
Ren only skimmed the first kobold trooper's torso: a grazing 5 slash damage.
Ren drew the first blood, and stood a little straighter.
The fight swung, and those still standing felt it.
Ren began a sidestep.
Ren moved off the line.
The first kobold trooper's wound-up swing went through the place Ren had been standing.
Ren was already moving when the second kobold trooper's wound-up swing came, and it found nothing.
Ren drew the edge across the first kobold trooper's right arm and it parted to the muscle: 9 slash damage, a gash.
The first kobold trooper was the first to bleed, from the right arm, where Ren's edge had been.
Two kobold troopers began a swing.
A hard cut from Ren left the first kobold trooper's right arm hanging open: 9 slash damage, a gash.
The first kobold trooper brought the mace round and battered Ren's torso for 2 blunt damage.
The second kobold trooper thumped Ren's left eye.
```

After:

```text
Ren met two kobold troopers.
First blood went to Ren: a line opened across the first kobold trooper's right arm.
Two kobold troopers had the better of six blows with Ren, though not by much: two of the blows drew blood.
Ren called out what they knew of these.
Another swing from the first kobold trooper, timed like all the others, and Ren let the blow pass through empty air.
The second kobold trooper went to the swing again, and Ren had seen enough of those to be gone before the blow landed.
Ren cut at two kobold troopers through 16 blows, six drawing blood, and nothing came back.
Two kobold troopers had no answer for five blows from Ren, and one of the blows drew blood.
Ren ended the fight: one more blow to the torso for 13 slash damage. The first kobold trooper was still.
Twelve blows went each way between Ren and the second kobold trooper, six drawing blood, and Ren landed more.
The second kobold trooper's left arm had one cut in it already, and Ren gave it a worse one for 9 slash damage, a gash.
The second kobold trooper's left arm had taken one hurt too many, and dropped to its side.
Ren cut at the second kobold trooper through ten blows, five drawing blood, and nothing came back.
Ren finished the second kobold trooper for 4 slash damage; it had nothing left to stop the blow with.
Ren was left standing over two kobold troopers.
```

Thirty-odd small exchanges are told as four stretches with a count and who had the better of each, and the finish is named.

## Second pass on real fights

These are fights kept by exercise-profile worlds, not scenarios: seed 3, 60 days,
200 players, rendered once by the program before this pass and once after (the narration
pack is baked into a saved run, so the "after" world was generated again with the same
seed). Across that world's fight sheets the prose went from 872 lines to 414. Lines
below are the told prose only; headings and ledger rows are left out. Shortened where
marked `...`.

### A boss fight the party won without being touched (fight e11009)

Before (41 lines; the headline calls a one-sided win a comeback, "none told" is
followed by a damage line, five lines of "took heart", the same count of injuries twice):

```
A comeback: Diavel, Kibaou, Taro Abe and Ren Kato against the Taurus King; ...
Earlier injuries still affected Kibaou in the left leg, the torso, the right leg, the left arm and the head; there were five of them.
Taro Abe's blow told, and Kibaou and Ren Kato took heart.
the Taurus King took 16 slash damage between blows.
Taro Abe's blow turned the fight, and Diavel took heart.
Taro Abe's deed turned the fight, and Diavel stood straighter for the sight.
the Taurus King took 37 slash damage between blows.
Taro Abe and Ren Kato saw Diavel's blow land and took heart.
...
Seven blows came and went between Taro Abe, Diavel, Kibaou and Ren Kato and the Taurus King, and none told.
the Taurus King took 195 slash damage between blows.
...
```

After (20 lines):

```
A one-sided fight: Diavel, Kibaou, Taro Abe and Ren Kato against the Taurus King; ...
Kibaou carried five earlier injuries into the fight, among them the left leg, the torso, the right leg and two more.
Taro Abe's deed turned the fight, and Diavel stood straighter for the sight.
## Kibaou's Slant came exactly as meant and slashed the Taurus King's right leg, leaving it reeling with pain and off balance.
## Ren Kato's Slant was faster than the Taurus King could follow, and the blow caught its torso, leaving it on the ground and berserk.
Diavel, Kibaou, Taro Abe and Ren Kato had not expected this, and their nerve wavered.
## Taro Abe, Diavel, Kibaou and Ren Kato kept at the Taurus King for 20 blows without being touched, and two of the blows drew blood.
## Kibaou's Slant finished the Taurus King, a precise 94 slash damage, with nothing left to stop the blow.
That was the blow that ended the Taurus King, and it was Kibaou's. Everyone in the room knew what the last blow was worth.
```

The label follows the shape of the fight, the injuries are named or counted once, a
turning point is told once, the damage between blows moved into the ledger, and the three
quiet stretches became one count. The praised lines are unchanged.

### A rout with a flight (fight e5532)

Before (73 lines) the Kobold Lord "was down to one head and two eyes, with one head and
two eyes in working order", "The room went dark" for three different combatants, a damage line after
nearly every beat, and Shigeru Hayashi, who ran, was listed among those who "held the
field". After (46 lines; two bosses, a death, a flight and a rescue):

```
A rout: Asuna, Mito and Shigeru Hayashi against the Kobold Lord and the kobold sentinel; Mito, the Kobold Lord and the kobold sentinel fell, and Asuna held the field.
The Kobold Lord stopped pressing, backed to the middle of the room, set its guard and waited to be come for.
## The Kobold Lord's bone axe went through Mito's left leg and did not stop; the limb fell, a dead nerve that left them on the ground, shaken, berserk and off balance.
Mito was down: the kobold sentinel took heart, and Shigeru Hayashi wavered.
Shigeru Hayashi was gone from the fight, running.
Asuna got to Mito and bound what could be bound.
Asuna had reached Mito in time two times now.
Three quarters of the Kobold Lord lay on the floor in blood. The quarter still standing was the worst part.
Asuna had struck last. Whatever the Kobold Lord had kept in that room belonged to the company now, ...
```

Anatomy is told only where it differs from a normal body, the runner is not a winner,
and a rescue repeated is told first and last with its count.

### Windwasps and a death by a thousand stings (fight e5579)

Before: 99 lines. A lone hunter against four windwasps got "Another sting from the
second windwasp, timed like all the others" and "The room went dark for the second
windwasp" for each of three wasps, "Hina Sato took 12 pierce damage between blows" six
times, and the flight attempts one line each. After: 27 lines.

```
Hina Sato had fought this kind before, and said in a few words what to watch for.
## Hina Sato and three windwasps traded seven blows, two drawing blood, and three windwasps landed the more.
Hina Sato turned to their kit with the fourth windwasp in reach, and paid for it.
Hina Sato tried 29 times to get clear and was headed off every time.
## The fourth windwasp jabbed Hina Sato's torso again.
Hina Sato went down.
The second windwasp did not leave Hina Sato alive.
```

The 29 failed flights are one sentence with the count, and the eyes of an insect that
has the eyes it should are not recited.

### A lone hunter and a wolf pack (fight e11551)

Before: 58 lines, 23 of them "took N pierce damage between blows" or "the first greyback
wolf took N blunt damage between blows", and three separate "tried to flee" lines.
After: 17 lines.

```
Three greyback wolves and Mei Ikeda traded 24 blows, six drawing blood, and three greyback wolves landed the more.
## Mei Ikeda's fists drove into the first greyback wolf's right hindleg, a wrenched joint that left it off balance.
Three times Mei Ikeda tried to break away, and each time was run down.
## Mei Ikeda dropped the first greyback wolf. The end had been coming for some time.
Mei Ikeda's legs went, and they did not get up.
The second greyback wolf made an end of Mei Ikeda.
```

The damage figures are in the ledger chips beside each line, not in the prose.

### A roster that listed every source (fight e6073)

Before, the player's "Statuses put on them" cell for one hornet fight (the fight sheet's
roster; the same card also showed 0/0 stress and healing rows for creatures that had none):

```
wasp venom by Storm Hornet 1 of 4 ×5 wasp venom by Storm Hornet 2 of 4 ×18 wasp venom by Storm Hornet 3 of 4 ×15 wasp venom by Storm Hornet 4 of 4 ×15 downed by Storm Hornet 3 of 4
Healed
+0
```

After, the sources fold into one status with its total, the monsters are named the way
the prose names them, and rows that are zero are not shown:

```
wasp venom ×53 (by the second storm hornet ×18, by the third storm hornet ×15, by the fourth storm hornet ×15, by the first storm hornet ×5) downed by the third storm hornet
```

### Counts across the 21 fight sheets of that world

| phrase or label | before | after |
| --- | --- | --- |
| "took N <channel> damage between blows" | 232 | 0 |
| "in working order" (anatomy of a normal body) | 33 | 0 |
| "Earlier injuries still affected ... there were five of them" | 5 | 0 |
| headlines "A comeback:" | 5 | 0 |
| prose lines | 872 | 414 |

The four "A rout:" headlines after (three before) are the fights that were routs.
Counted with the sheets' prose, headings and ledger rows left out.

## Reproduce the before and after

```sh
battlelab measure --seeds 1..20            # the table above
battlelab measure boss-floor1 --detail     # each finding, with the phrase and wording behind it
battlelab check --only narration-reads-well
battlelab narrate boss-floor1 --seed 2
```

## Reproduce the tellings

```sh
battlelab narrate audit-two-headed-drake-heads --seed 1 --viewpoint hunter-5 --explain
battlelab narrate audit-two-headed-drake-heads --seed 1 --viewpoint omniscient --explain
battlelab narrate audit-two-headed-drake-eyes --seed 1 --viewpoint hunter-1 --explain
battlelab narrate audit-two-headed-drake-eyes --seed 1 --viewpoint omniscient --explain
```

The focused presentation fixtures also cover a retained dead body with positive
blood, carried body control, and a concealed old eye injury. Admission records one
correct baseline; it does not manufacture an initial living interval or a new
blindness episode. Foreign carried injury names are omitted until individual
injury-observation evidence exists; exact own injuries remain available.
