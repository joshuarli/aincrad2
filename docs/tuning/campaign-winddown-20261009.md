# Campaign work at the executive-order boundary

The owner stops campaign expansion on 2026-10-09 and requests bounded Rust
simplification before a Goose port. This records the existing work; it does not
qualify the unfinished campaign stages.

## Committed fixes

- `8d0d6faf`: giants can mount carried weapons on their existing gripping arms.
  Asterius's newly usable axe is calibrated to power 10 to retain roughly the
  requested early-floor difficulty. The carried-weapon regression and shipped
  battle pack compile, round-trip, lock and scenario checks pass.
- `4a78cecc`: guild leaders reconsider boss aims from confident held completion
  news; marshals and captains stop issuing new movement orders toward that
  known-fallen objective. Nine focused tests and all 386 agent unit tests plus
  the compile-fail documentation test pass.
- `bed503a0`: the earlier autonomous paid guild food chain is documented,
  including physical reserve preservation, consumption and evidence limits.

The owner's intervening story, icon and content corrections are preserved.
No later-floor difficulty experiment has been copied into shipped content.

## Completed current-source checks

The frozen iteration executable has producer identity
`811e103aab528d20ba55cf12a9ac9ea4085305ccf3d257b6892af523e1f51794`.
Current shipped content with 200 players, three floors, a 90-day cap and seeds
1, 2 and 42 clears Floor 3 on days 35, 23 and 30. Saved runs and evaluation are
under `.work/rebased-qualification-20261008/native-stale-aim-current-200-3/`.
Its exact producer libraries and sources are retained and verified.

A separate numerical content experiment with 500 players, five floors, seed 1
and a 90-day cap clears Floor 5 on day 71. The experiment preserves current
lower-floor, shared-rule, story and icon sources while changing later-floor
boss endurance, damage and party asks and ordinary encounter damage. Its inputs,
saved run and evaluation are retained under
`.work/rebased-qualification-20261008/native-curve-e-current-500-5-s1/`.
This single experimental seed does not establish the required fresh clear rate.

## Known failed exploratory campaign

An older frozen ten-floor experiment uses 1,000 players, seed 1 and a 180-day
cap. It clears Floors 1–7 on days 5, 21, 28, 38, 93, 102 and 130, then stalls.
One eleven-person Floor 8 fight flees on day 152. The final observer validates
world and ledger invariants, with 653 survivors and 119 wounded survivors.
Its native save, input log, daily checkpoints, packs and diagnostic artifacts
remain under `.work/rebased-qualification-20261008/native-curve-d-1000-10-s1/`.
This producer predates the latest fixes and telling format 3.

The remaining batch evaluation was stopped on the executive order. Its final
batch evaluation and wrapper manifest are incomplete; full gate success is not
claimed. The verified older producer-library snapshot and an exact copied build
target remain available for reproducing its native records.

The locked twenty fresh 200-player seeds remain unused. The 200-player guild
strength judgment and the five- and ten-floor fresh-seed qualifications remain
unfinished. No formatter, dependency change, push or final full CI was performed
as part of this wind-down.
