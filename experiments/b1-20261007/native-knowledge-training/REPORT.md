# Integrated native knowledge and training repair

This is implementation evidence, not a balance-stage result. The parent integrates
the source, economy, medical and pacing components before one combined screen.
No independent world simulation or balance adoption is claimed here.

## Mechanical planning changes

- A completed training Repeat that returns no wins, character XP, cash or loot
  invalidates its source without abandoning the unmet level or boss goal.
  Damage, remedy use, new facts, combat or avoidance receipts and an incomplete
  requested hunt prevent that inference. The memory says the actor's attempt
  was unproductive; it makes no statement about world stock.
- `MindStatus.unproductive_training` stores sorted unique `{location, day}` rows
  only from the actor's active level/raid-level training Repeat. Training selection
  avoids those grounds through intervening waits. Own productive hunts disprove
  the local memory. The next public calendar day permits retry. This matches the
  existing daily opportunity clock: elapsed minute 360 starts day 1, followed by
  1800, 3240, and so on; time zero is day 0 at 18:00.
- Missing danger knowledge for known reachable ground no longer counts as proof
  that no safe hunting ground exists. Held dangerous ground can still satisfy the
  authored abandonment condition. Unknown or unsafe alternatives remain subject
  to the existing admission and risk rules.
- Charting a waypoint can finish the discovery count before an authored Explore.
  A still-valid scout plan finishes that field work. Successfully achieved
  discovery purposes configured by the current career renew at the next wake
  with the normal `known_locations + 1` target. Failed or abandoned discovery and
  every other career goal retain their existing daily proposal cadence.

The initial regression cases reproduced repeated hunting of the same empty
source, cancellation of planned exploration into a 360-minute Wait, and rejection
of an exact beneficial closed-wound support prognosis.

## Knowledge and coordination content

The non-ID `briefing "Town of Beginnings"` declaration teaches just the accurate
danger of West Field using the existing typed quest teaching shape. Perception
resolves its value through the same truth and observed-belief machinery as quest
teaching, uniformly for native and external controllers at the hub. It neither
visits that field on the player's map nor teaches other field danger, hidden
places or a boss route. Cardinal and the pack loader validate safe Town/Village
targets, unique rows, active typed zone-danger facts and public location arguments.

## Connected economy and care integration

Optional weapon/armor improvements and paid tempering use the living reserve
provided by the economy component; already queued charges share that budget.
Essential missing/broken equipment and repairs can use uncommitted funds.

`InjuryStatus.support_until` projects the exact beneficial own trained-hand course
from the medical resolver. `PracticeQuote.supports_closed_wound` publishes the
available practitioner's patient-specific benefit without exposing their private
skill or battle metadata. The native core can take an own supporting course once
and use bed rest while a serious temporary injury still has a future mending
deadline. Paid-practitioner selection and reservation are owned by the economy
and medical components.

Selected treatment and mandatory recovery fees are reserved before passing
purchases. A still-mending serious temporary injury now starts recovery without
waiting for low HP or exhaustion. It can follow a company toward a safe hub or
join compatible bed rest; incompatible shared work is left while the unfinished
purpose remains in the mind.

## Pacing content

The authored Hunt maximum is 60 minutes. Existing duration binding and fatigue
budgeting therefore reevaluate training after each full hour. Other source
frequency, capacity and XP changes belong to the pacing component and must be
reported separately when the combined candidate is measured.

## Contracts and verification

World pack format 44 adds public briefings. Controller protocol 24 adds training
memory and the own/practitioner recovery projections. Snapshot format 43 stores
the new subjective memory. Old layouts are rejected; no migration or compatibility
fallback was added. The memory accounting includes vector capacities and public
briefing teaching rows.

All scratch and verification logs are under `.work/navigation-training/`.
Focused native component verification currently passes 134 tests: methods 28,
careers 9, actions 37, routes 20, social 40. The economy owner verifies the last
recovery and fee-reservation caller changes in the shared final agent check.

The final focused schema and integration build succeeded:

```sh
PATH=/home/josh/.cargo/bin:$PATH TMPDIR="$PWD/.work/navigation-training/tmp" \
  cargo test --profile iteration-test -p a2-cardinal -p a2-content -p a2-sim --no-run
```

The resulting test artifacts were reused for these narrow checks:

| Check | Passed |
|---|---:|
| Cardinal authored briefing and malformed declarations | 2 |
| Content loader rejects malformed briefing layouts | 1 |
| Medical care, including one reservation per shared party course | 20 |
| Exact training/briefing backing accounting | 1 |
| Native, owned and frozen subjective projection tests | 6 |
| Native/protocol/serialized mind roundtrips | 3 |
| Player and daily-life inline allocation sizes | 1 |
| World snapshot roundtrip | 1 |

The shared-party medical reservation regression first failed when a follower's
clone of the patient's episode was counted as a second booking; the medical owner
fixed exclusion by the existing globally unique EpisodeId. It then passed with
the complete medical set. The public briefing test first failed with the previous
compiler's `unknown category briefing` error.

Measured sizes on the existing iteration toolchain: Player 3,496 B (24 B added),
Mind 1,176 B, projected MindStatus 1,168 B, training memory row 8 B. The audit
charges retained vector capacity, including spare rows. Both briefing facts and
unproductive training memory preserve native/owned observation equality; nonempty
training memory survives snapshots, and duplicate rows are rejected on restore.

Two new fixture import errors were corrected during the final build. Existing
assertions were not weakened. Source remains unstaged for the parent's coherent
integration commit, and Cargo ownership was explicitly released to economy.

No formatter, new dependency, push, full CI or campaign run was used.
