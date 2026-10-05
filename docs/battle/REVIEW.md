# Battle system review notes

Artifacts for the owner to look at, per milestone. Generated files live under
`runs/battle-review/<milestone>/` (gitignored); regenerate them with the commands
listed. Nothing here waits for feedback.

## Known gaps

- The `wasm32-wasip1` determinism comparison is wired but not run at gates (owner's
  instruction; see DEVIATIONS.md).
- Balance of the first duel content is relational, not tuned for feel: armor is very
  strong (a mail shirt alone takes a mirror duel from 50% to 75%), a sword does almost
  nothing to mail or plate, and a rate advantage of 20% wins 85% of duels. All three
  are authored numbers in `content/battle/`.

## M0. Kernel

- The loop exists end to end: KDL → battle pack → scenario → engine → digest.
- `battlelab run kernel-mirror-pair --seed 3` prints the raw typed log (no prose yet).
- `battlelab check` runs seven suites: content, dependencies, determinism,
  recorder-equivalence, order-independence, snapshot-resume, limits.
- Bench baseline: `docs/battle/BENCH.md`.
- Artifacts: `runs/battle-review/m0/` (sample logs, check and bench output).

## M1. Vertical-slice duel and first narrator

- Two humans now fight with anatomy (8 parts), three weapon families, twelve armor
  pieces, twelve wound kinds, guard, dodge, called shots, stamina debt, bleeding,
  fractures, severing, disarming and taking a weapon back up, collapse and death.
- The narrator tells any fight at three tiers. `battlelab narrate duel-mirror --seed 3
  --tier summary` reads: a blow cripples a torso, the fighter folds, is finished.
  `--explain` lists the phrase and evidence events behind every sentence.
- `battlelab explain <scenario> --seed N --event ID` prints a blow's calculation in
  pipeline order from the Trace: stats, margin and its named perturbation, location,
  each armor piece, the damage that got through, the wound and what it cost.
- Weapon identities from `duel-channel-matrix` (attacker win rate vs a longsword):
  unarmored sword 51% / spear 55% / hammer 44%; against mail 3% / 38% / 47%;
  against plate 2% / 30% / 36%. Swords are close to useless against armor: see
  "Known gaps" if that is not the intent.
- Artifacts in `runs/battle-review/m1/`: narrated duels (`*-full.txt`,
  `*-summary.txt`, `*.html`), a hammer against plate (`hammer-vs-plate-s4.html`),
  and the four duel sweeps as JSON. Regenerate with `battlelab narrate|html|sweep`.
