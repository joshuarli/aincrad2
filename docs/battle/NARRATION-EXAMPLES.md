# Narration: reading a telling and what keeps it honest

How to produce a telling and the rules about what it may claim. The narrator reads the
event log and its audience registry only (see [BATTLE.md §5](../BATTLE.md#5-narration-battle-storylets));
the phrases are in `content/rules/text/`. Sample tellings are not kept here: they drift
with every phrase change, so regenerate them.

## Produce a telling

```sh
battlelab narrate boss-floor1 --seed 2                    # whole fight, summary tier
battlelab narrate duel-mirror --seed 4 --tier full --explain   # phrase and evidence behind each sentence
battlelab narrate audit-two-headed-drake-eyes --seed 1 --viewpoint hunter-1 --explain
battlelab narrate audit-two-headed-drake-eyes --seed 1 --viewpoint omniscient --explain
battlelab measure boss-floor1 --detail                    # each lint finding with its wording
```

The `audit-*` scenarios (`audit-two-headed-drake-heads`, `-eyes`, `audit-cyclops`,
`audit-headless-gel`, `audit-large-party`) exercise the anatomy and source rules through
the ordinary engine; read a participant's telling beside the omniscient one.

## What a telling may claim

- **A sentence needs its evidence.** Every sentence names the event ids it rests on
  (`--explain`). A functional claim such as blinded, severed or disarmed is made only by a
  phrase marked `claims=` and reachable only from an event that establishes it. Blindness
  is told from the recorded sight value, never inferred from an eye wound.
- **Viewpoint knowledge.** The omniscient chronicler is told the authoritative record
  (working eyes, sight, which head). A participant is told the public record: the
  observed inventory loss ("had one eye left") but not working counts or sight, and never
  another actor's private cue interpretation. A head that stops supplying its bite while
  two heads remain attached is told as an interrupted action, not as a lost head.
- **Source identity.** A cue observation proves a reading only when it names the same
  startup as the interruption it explains; another startup of the same technique does not.
  A participant with no source descriptor for that startup does not learn which head it was.
- **A defeat report is a record.** `defeat-reported` is emitted by the engine, names its
  death receipt, sender, confidence and audience, and is told only to those in the
  audience. The objective defeat is not repeated as another death or tide award.
- **Say a thing once.** Runs of small exchanges are told as a count and who had the
  better of them; a repeated lapse, flight or rescue is told first and last with its count;
  gauge movements live in the ledger chips beside each line, not in prose.

## What the checks hold

`battlelab check --only narration-reads-well` runs the standard scenarios over seeds
1..=10 and fails on any of: an unresolved or ambiguous pronoun, a gauge told in prose, a
grammar slip, a headline that names or omits what the telling does not, a body told
unchanged, a sentence that only says a gauge moved, one sentence shape or one verb over
150 permille of a long fight, nerve sentences over 120 permille, or restated sentences
in more than 50 permille of fights. `--only narration-quality` checks that every event kind
that occurs reaches prose or is bookkeeping, that beats vary, and that nothing is said twice
in a row. `battlelab measure` reports the same quantities per scenario for tuning phrases.
