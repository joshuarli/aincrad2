# Tempo and combat nerve verification

Source implementation: 2026-10-07. This records focused checks; it makes no world
exercise, balance sweep, performance, or full gate claim.

## Checks

Checks use `RUSTC_WRAPPER=''`, `CARGO_BUILD_JOBS=2`, an isolated worktree target,
and the `iteration-test` profile. Disabling the global wrapper avoids reuse of
metadata from concurrently changing worktrees. Raw transcripts stay in `.work`.

- Battle nerve: five tests cover armed crossings, accepted strain, reprieve,
  freezing, running, standing broken nerve, equal thresholds, and retained
  results with recording disabled.
- Teamwork: two tests cover personal bonds and timely switches versus strangers.
- Resolve: engine entry and bridge tests cover heartened entry without an attack
  bonus; preparation, pending input and snapshots retain the mood; completion
  consumes it exactly once.
- Guild standards: same-company support and shield neighbours are tested; moving
  out of the line stops shield support.
- Tempo: nineteen tests retain prior invariants and cover pace, reactions,
  seven fight shapes, and twelve storylet positive and near-miss fixtures.
- Speech: seven tests cover accepted morale/stress changes and call-outs at the
  authored rumour confidence.
- World bridge: three tests cover ledger/marks/arming/reprieve persistence,
  personal bonds and same-side fight history, owned switch observations, and
  Resolve across pending input and snapshot restore.
- World stories: the shipped story fixture test compiles ten new observer
  patterns with their positive and near-miss fixtures.
- Biography: the nerve chapter test uses retained events after current state
  has changed, preserving named marks and explicit personal choices.
- Memory: the relationship backing test confirms the fight counter occupies
  existing padding and each native relationship remains 64 bytes.

All 44 existing combat resolver tests pass and retain their body, carryover, replay,
death, attribution, loot and episode assertions. Their inputs now declare
complete nerve tables where they supply levels, explicitly start below the
actual retreat threshold, and select the intended killer in a loot claim case.
The legacy stress-rate test accepts the new combat relief and still requires
relief to remain unscaled.

The worldlab compiler check passes with the new exhaustive codex predicates.

## Integration contracts

Only the simulation bridge combines world and engine types.
`battle_nerve_outcome(party, setup, outcome, location, source)` runs once after a
completed real fight and returns its common `fight-fought` event. It consumes
entered Resolve, applies retained engine stress and tests without drawing again,
and saves arming/reprieve. Legacy stress scaling and world crossing tests apply
only when the entering combatant has no engine nerve setup. Sparring consumes
Resolve on completion but discards fictional injury, stress and marks.

Guild standards require the same opaque `CompanyId`; the bridge injects only
eligible frozen support. Fellowship persists as world fade support afterward.
Each recipient can enter with `ScopedOrder { by, order, authority }`, keeping
captain orders within their assigned squad on a mixed side. Authority is a frozen
0–1000 share of the recipient's regard; it scales existing doctrine preferences.
Zero regard contributes no utility and stays visible in the recipient's owned
observation and fight sheet. The bridge chooses authority from the world contract.
Declared scoped command speech updates only the issuer's existing recipient list and retains its
authority shares. Three focused regressions check mixed guild/squad scope, changed
commands, scaled judgment, zero-authority visibility, and private sheet projection.
An ordinary party leader remains side-wide regardless of company membership; an
explicit scoped commander with no recipients has no side-wide fallback.
`incoming_switch` and `switch_enemy` in the owned protocol observation come only
from the requesting fighter's frozen subjective view.

The reports use `svg.stress-bar`, `gauge-chip[data-stress=true]`, and
`li[data-tide-turn=true]`. The integration owner adapts these to the concurrent
report renderer and reconciles format/version bumps and generated content locks.

## Remaining exercise observations

Integrated world exercises and calibration remain to be run on the merged pack.
The rout-to-refusal and collapse-to-departure observer patterns require explicit
causal refusal/departure receipts. This base does not yet supply those event
references through native relationship memories; coincident later choices do not
count as evidence. Their fixtures validate recognition, and their absence in an
exercise must be reported as an unobserved provider.
