# Battle system status

The current state of the checks and the open findings, measured on 2026-10-10 with
`target/iteration` builds. What the system is: [../BATTLE.md](../BATTLE.md). How to add to
it: [AUTHORING.md](AUTHORING.md). Earlier measurements (duel and party rates, the
forty-world batch, per-style tables) predate the ten-floor pack and are in git history; do
not quote them.

## Checks

`battlelab check` (every suite is described in BATTLE.md §10; bounds are in
`crates/battlelab/src/bounds.rs`):

| Suite | Result |
|---|---|
| all but the two below | pass |
| `morale-cascade` | **fails**: 54.7% of fights see a rout after the leader is removed, below the bound |
| `dependencies` | not evaluated here: `cargo metadata --offline` could not fetch a crate |
| `--full` suites (`no-stalls`, `recorder-cost`) | not run for this pass |

Measurements from that run, for orientation: mirror duels split left 48.6% / right 45.4%
over 2,000; a front-liner cuts what reaches the rear ally by 65.2%; flights get away in
94.8%, 88.7%, 83.2% and 79.0% of attempts against one to four pursuers; the party beats a
level-appropriate wolf pack 72.3% of the time and loses 11.8% of its members per fight; a
veteran breaks a cast's first use in 97.9% of fights and a novice in 0.0%; a repeated cut is
slipped 0.0% on the first use and about 76% on later ones; 65.5% of 116 feints catch a
watcher taught to answer the first sign and none of 138 catch one who waits; the tail
breaks in 200 of 200 company fights. The narration corpus shows 33 beat kinds and 14 of 33
storylets firing, with no unresolved or ambiguous pronoun, gauge prose, grammar slip or
restated sentence over 100 fights.

`battlelab audit --check` passes (2110 production contracts have complete semantic review
evidence). `battlelab check --docs` passes. `battlelab measure --seeds 1..20` reports zero
for every lint column on the ten standard scenarios.

## Tournament

`battlelab tournament` (150 seeds a pairing) exits nonzero with 46 findings:

- Weapons: the field is every weapon in the pack (52 entrants, monsters' included), and
  `longsword`, `war-pick`, `hand-axe`, `katana` (unarmored) and `mace` (in mail) each win
  70% or more of their fights against 80% of it. Whether the field should be limited to
  weapons people are handed, or the dominance is real, is undecided.
- Styles: on six weapons (`curved-sword`, `greataxe`, `hand-axe`, `rapier`, `staff`,
  `longsword`) some pairing goes past the 80 to 20 bound (`cautious` over `honorable` with
  the staff, 99.0%), and on many monster weapons `bold`, `duelist` or `opportunist` wins
  70% or more against all but one style.

## Open findings

1. `morale-cascade` is below its bound (above). A balance finding for the integrator.
2. The tournament findings above.
3. Floors 2 to 10 are built and their abilities, bodies, wounds, statuses and boss phases
   are semantically reviewed, but their joint balance is not qualified: it needs the
   roadmap's 200-player, three-floor screening and the joint weapon and body matrix.
4. World use of the guard, aim, closing-distance and feint knacks, of fighting styles and
   of company orders is wired but unmeasured: count actual uses in fights before changing
   style rules.
5. The injury distribution (permanent injuries and serious ones that mend per death, against
   the 1 : 2-4 : 15-30 target) was last measured on forty Floor 1 worlds (2.0 and 11.0 per
   death) and must be re-measured with the ten-floor pack.
6. A fight teaches the world one `monster-technique` belief per monster kind; resistances and
   technique learning are not exported.
7. The `recall-wound` phrase key is never requested by the full tier (a carried wound is
   told by the `entered-hurt` sentence); delete it or use it.
8. `crates/protocol/src/observation.rs` documents a `craft-prosthetic` verb that does not
   exist; a prosthetic is made with `make` and a patient.

## Where to start

1. `make run SEED=1`, then the history it writes: click anything underlined, open a fight
   from someone's life.
2. `battlelab narrate floor1-hill-wolf-party --seed 3` (`--explain` for the evidence behind
   every sentence; `--tier headline` for the one-sentence form), then `narrate
   boss-floor1-veterans --seed 2 --cell 1`; `battlelab sweep <scenario>` for many seeds,
   `battlelab explain <scenario> --seed N --event ID` for one blow's calculation.
3. `make battle-dashboard`: who beats whom, and the technique budget.
4. `make battle-check` (`FULL=1` for the heavy suites) and the gates in BATTLE.md §10.
5. Qualification and audit records: [../BATTLE-SYSTEM-AUDIT.md](../BATTLE-SYSTEM-AUDIT.md),
   [AUDIT-QUALIFICATION.md](AUDIT-QUALIFICATION.md),
   [AUDIT-COMPLETION-REVIEW.md](AUDIT-COMPLETION-REVIEW.md).
