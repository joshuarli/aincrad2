# P3 lives, third pass: reading packet

Ten lives of r3 (seed 3, 60 days, 200 people; a fresh run from this branch after `git merge main`), chosen with
`random.Random(3)`: five from the bottom half by length of the life story and five from the top half. `lives.txt` has each
life's Life story, Nerve, Closest-to blocks as plain text, BEFORE (the run the reader read, `runs/ref19`-era code) and
AFTER (this branch). `[...]` is a link chip that plain text cannot draw. No screenshots; the owner's read of the rendered
pages is still open. The lives are chosen again from this run's lengths, so they are not the ten of the second pass.

## Counts on the r3 dump (library and world lines, before => after)

| text | before | after |
| --- | --- | --- |
| `Besides these` | 38 | 0 (a counted turn is told where it began, as a sentence of its own) |
| `bargains struck` | 81 | 1 |
| `chiefly with` | 32 | 0 |
| `Traded words and goods` | 19 | 0 |
| `each citing a promise` | 30 | 0 |
| `Of the promises` (tie rows) | 194 | 0 |
| tie badges other than spouse and mourned (rival, soured, mended, estranged, owed a favour, one-sided, companion, acquaintance; player sheets) | 487 | 0 |
| `Why Earlier that day` (death chapters) | 14 | 0 |
| `Why there ... had set out to` (death sheets) | 13 | 0 |
| `Kept blow by blow` / `The outing they were on` (death sheets) | 8 / 14 | 0 / 0 |
| `sure of it` (death sheets, danger believed) | 11 | 0 |
| `twice in all` | 8 | 0 |
| `trap nobody saw` | 3 | 2 (both deaths cite the trap) |
| `remembered for this` | 14 of 14 death sheets | 5 of 14 (a wedding, a lord brought down, a rescue or a wonder; nothing otherwise) |
| `the lord of floor` | 3 | 2 (floor lords with a company) |
| mourning with the closest named (`... the closest to them`) | 0 | 46 |
| a small wonder found, in a life (player sheets) | 0 | 26 |

Gates (`worldlab prose`, same run, before => after): mean life story 524 => 481 characters; modal tie skeleton 13.7% =>
11.8%; `death-cause-agrees` (new: what a life, the Monument, a chapter or a death sheet says killed someone against the
death's own cause) 0 of 18 wrong; dated life lines that say a quantity in a word or a figure 49.0% => 48.7% (limit 25%,
still failing; the lines fell from 1,001 to 895, the counts that remain are the figures of broken words and breaks of
nerve); tie sentences naming something beyond who and where 8.6% => 8.6% (limit 80%, still failing: the deed of a
promise is a phrase, not a named creature or item, so the gate does not see it); events in the top 3% by notability told
to each person they name 18.4% => 17.5% (limit 95%, failing; it fell by 111 events, which I take to be the mourning
collapsed to one name beside the count, and have not separated from the other changes).

## The ten lives, six answers each (from the AFTER text)

H what happened, N the named thing, F a felt moment and its event, W why, C what I would cut, E what I expected and
did not find.

### 44, a 13-year-old farm child (bottom)
- H: Lost two fights they were winning, gave way twice, broke faith with a friend, mourned Koharu Mori.
- N: Aoi Sasaki, Koharu Mori, Shigeru Ikeda (a meeting at Town of Beginnings).
- F: "Gave way twice under a trap and the dark" (the two breaks are the events).
- W: none for the lost fights.
- C: nothing; there is no closing tally.
- E: which fights the two losses were.

### 96, a 22-year-old gamer (bottom)
- H: Mourned Shun Takahashi; kept a date with Rin Takahashi; broke their word to Hayato Takahashi twice over a trade of hide.
- N: Shun Takahashi, Rin Takahashi, Hayato Takahashi, the hide.
- F: none.
- W: none.
- C: nothing.
- E: any turn; the life is one line, which is all the record holds that scored.

### 137, a 45-year-old gamer (bottom)
- H: Married Sasha on day 51, was let down by Keita, mourned Shun Takahashi.
- N: Sasha, Keita, Sota Kobayashi (who named them heir to the Lamplighters' Hall).
- F: "Their nerve eased there, with someone to confide in" (backed by the confiding).
- W: none.
- C: "Was let down by Keita, whom they had made a friend": the break is not named.
- E: what Keita did; the tie row for Taro Abe now names the lesson (Sleepy Pear Preserve).

### 142, a 21-year-old gamer (bottom)
- H: Broke their word 19 times, most often to Shigeru Abe; mourned Sota Suzuki; lost their nerve four times.
- N: Shigeru Abe, Sota Suzuki; in the ties, a trade of hide, a place in a party, an outing for a bath.
- F: "Lost their nerve 4 times under betrayal".
- W: none.
- C: the Nerve block says the four again.
- E: the old closing "Their conversation was in Town of Beginnings, and it was mostly Shigeru Abe" is gone; nothing took its place and nothing is missed.

### 167, a 24-year-old athlete (bottom)
- H: Lost money seven times; never won a fight; lived by talk in the town, mostly with Daichi Abe.
- N: Daichi Abe, the town.
- F: none.
- W: none.
- C: "Lost money 7 times".
- E: anything done; this is the one life where the working line is told, because nothing else is.

### 10, a 24-year-old gamer (top)
- H: Was among the company that brought down Asterius on floor 2; gave way 16 times; mourned ten, Coper the closest; missed a floor's clear.
- N: Asterius The Taurus King, Coper, Akari Yamazaki, Diavel.
- F: the sixteen breaks.
- W: none.
- C: the narrator's "that was the blow that ended the Taurus King, and it was Kibaou's" sits inside a life that was not Kibaou's.
- E: whether the company was a company (the clear's record lists others).

### 29, a 21-year-old student (top)
- H: Married Kaede Kobayashi on day 16 after a date and hunting; each named the other heir; she broke the vow with Keiko Yamazaki on day 31; they refused her proposal because she had broken her word to them on day 36; mourned three, Coper the closest.
- N: Kaede Kobayashi, Keiko Yamazaki, Coper, the days.
- F: none for the marriage.
- W: the refusal cites the broken word by its day.
- C: nothing.
- E: that she refused the woman she was married to is told and is not remarked on: the callback is there for a reader to make.

### 74, an 18-year-old student (top)
- H: Married Shun Sasaki on day 7; named him heir; broke the vow nine times, the first with Rin Inoue on day 34; mourned Shun Takahashi.
- N: Shun Sasaki, Rin Inoue, Haruto Suzuki (the second private hour, day 43).
- F: none; the Nerve block says five breaks.
- W: none.
- C: nothing.
- E: that Rin Inoue's row is the affair ("They shared a private hour with Rin Inoue, day 34") and not a promise ledger, as it used to be.

### 100, a 12-year-old student (top)
- H: Broke their word 19 times, mostly to Yuki Sato; turned back from the boss's room after Emiko Ito fell; ran and left her; mourned her.
- N: Emiko Ito, Yuki Sato, Illfang's Chamber.
- F: "Around then their nerve eased, with the fight" (twice, each backed).
- W: the flight and the mourning are one night; the tie row to Emiko Ito says "They ran and left Emiko Ito on the ground, day 16."
- C: "eased" beside a flight.
- E: the day Emiko died in the first line (it is in the tie row).

### 156, a 60-year-old retiree (top)
- H: Married Takumi Takahashi on day 18; he broke the vow five times, the first with Mio Yamaguchi on day 40; they refused his proposal on day 43 because he had broken his word on day 43.
- N: Takumi Takahashi, Mio Yamaguchi, Tatsuya Yoshida.
- F: "Gave way 11 times under betrayal".
- W: the refusal names the break it cites, with its day.
- C: "Takumi Takahashi and Tatsuya Yoshida broke faith with them 4 times" after the marriage already said he broke the vow.
- E: nothing.

## Retell test

One sentence per life from the AFTER text alone, and whether it names something concrete:

1. 44: lost two winning fights and broke faith with a friend, Aoi Sasaki. Concrete.
2. 96: mourned Shun Takahashi and broke their word to Hayato Takahashi over a hide trade. Concrete (thin).
3. 137: married Sasha on day 51 and was let down by Keita. Concrete.
4. 142: broke their word 19 times, mostly to Shigeru Abe. Concrete.
5. 167: never won a fight and lived by talk in town. Concrete.
6. 10: helped bring down Asterius on floor 2, gave way 16 times, mourned ten, Coper the closest. Concrete.
7. 29: married Kaede Kobayashi, who broke the vow, and refused her proposal on day 36. Concrete.
8. 74: married Shun Sasaki and broke the vow nine times, first with Rin Inoue. Concrete.
9. 100: turned back from the boss's room, ran and left Emiko Ito, mourned her. Concrete.
10. 156: married Takumi Takahashi, who broke the vow five times, and refused his proposal on day 43. Concrete.

Ten of ten name something concrete. This is the author's own reading, not an independent reader's.

## What changed in how a life ends

- The closing "how they got by" line (where they talked, what they traded, how many bargains) is told only of a life with
  nothing else to tell, or where it marks the person: the most talk or fights in the world, more fights run from than won,
  or a trade plied. Life 167 is the one of the ten that has it.
- What could not be told one by one ("were let down 26 times, most often by X") is one sentence told where it began, with
  no "Besides these".
- Mourning is one line: two are named, three or more are counted with the closest named, closest by the relation the
  mourner holds to the dead (friend, then familiarity, then affinity).
- A boss brought down is told as a floor's lord or a field boss, with a company or alone.
- The first person to find a small wonder is told it, with the wonder's own words and a link to its sheet; the wonder's
  card and sheet name and link its finder.
- A life that accused someone of an affair is told the accused's death when it came within two days.

## Open from this reading

- Tie specificity stays under the gate: a deed is a phrase of the promise, and the gate counts only named creatures,
  items, bosses and people. A fair trade and a sale of knowledge still say only "traded" and "sold knowledge".
- The merged "Broke faith with X, whom they had made a friend" (story program) and "Broke their word twice: to X" (the
  plain line) can both be in one life for the same friend; they rest on different events, so neither is dropped.
- An event of the top 3% that is told to the person it names is still far below the gate; the mourning collapse costs a
  little of it by design.
