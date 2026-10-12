# Deep simulation: reading packets and reader reports

What this is: ten refusals that name an impression, five `warn-a-friend` offers and three ordinary lives, read by
three agent readers who were told nothing of the campaign. The owner's read is still to come (register row 18).

**Rule, fixed before any final run was opened.** One seed (1), 200 people, three floors, 180 days, the shipped pack
and the same pack with `experiments/deep-sim/off.kdl`, both saved with `worldlab world`. Items are the ten
`commitment-refused` events of highest notability whose reasons name an impression, ties by ascending event ID,
each with its counterpart by first person and day in the off run; up to five `warn-a-friend` offers; lives 3, 50
and 120 chosen by ID beforehand. The same runs and commands give byte-identical packets.

```
worldlab world --seed 1 --floors 3 --day-cap 180 --overlay experiments/exercise.kdl -o runs/deep-sim/final-on
worldlab world --seed 1 --floors 3 --day-cap 180 --overlay experiments/exercise.kdl \
  --overlay experiments/deep-sim/off.kdl -o runs/deep-sim/final-off
worldlab packet runs/deep-sim/final-on --rule refusals-naming-impression --top 10 \
  --other runs/deep-sim/final-off --lives 3,50,120 -o <dir>/impression
worldlab packet runs/deep-sim/final-on --rule warnings-told --top 5 --other runs/deep-sim/final-off -o <dir>/warnings
```

`--rule refusals-naming-answer` is reported as it is: it matches nothing, because the expected answer is recorded
on the proposal's reasons and not on a refusal, so the rule says it is unavailable.

## Who read what

| Reader | Items |
|---|---|
| 1 | impression refusals 01 to 10 |
| 2 | impression refusals 01 to 05 and warnings 01 to 05 |
| 3 | impression refusals 01 to 05 and lives 3, 50, 120 |

Keep / skim / stop: reader 1 3 / 6 / 1 of ten; reader 2 5 / 3 / 2 of ten; reader 3 2 / 3 / 0 of five.

## What the readers found, read by the integrator

- **The counterpart is not the same event.** The off run has another content fingerprint and ends two days
  sooner, so most counterparts by person and day are another offer entirely, one has none, and three warnings share
  one craft tip. "The same person on the same day" is too loose a pairing to read a difference from; a pairing by
  the same offer, or the same proposal in a world with one switch off, would serve. What a reader could notice
  without it: the main run's refusals carry impression weights of 300 to 1000 and the counterparts hold no
  impressions, as designed.
- **A positive impression sits among the reasons of a refusal** (items 04, 08, 09, 10: "stood by them" +300 on a
  refusal whose heaviest reason is the person's own plan or a "greed" term). The rule selects any refusal that
  names an impression; the page then reads as an impression that points the other way. The reasons are as
  recorded; the selection rule should have asked for a negative term.
- **Held acts omit one's own breaches.** Readers expected the refuser's own breach of the same day to be weighed
  (items 01, 02, 03, 05, 06). An impression counts what was done to the holder; that is by design (§5.3) and is
  worth the owner's reading.
- **Wording.** "Asuna promised Asuna a payment of 567 col" (counterpart of item 01) and "Diavel promised Diavel a
  payment of 117 col" (item 03): a promise to oneself, in the pack for both runs, which predates this work and is
  reported as a finding. "learned of when Klein meets the raid on Illfang the Kobold Lord" (items 04, 08, 09) and
  "refreshed First Light's pool, removing when Asuna meets the raid" (item 03) are garbled sentences from the
  telling pack's fact words. One event naming several victims is read as one event with several incidents.
- **The lives lists are not the last year.** Each life's chronicle section shows only the first one to three days
  and then "(N more not shown)", though its header says "days 0 to 70": `worldlab packet --lives` takes the
  first events, not the last 365 days it documents. A tool defect, owed.
- **Duplicates.** Warnings 04 and 05 repeat 03 (one warning told to three people in the same minute); item 06 has
  no counterpart and repeats the template of 02.

The three reports follow in `reader-1.md`, `reader-2.md` and `reader-3.md`.
