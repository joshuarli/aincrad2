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

## M2. Decision layer

- Fighters now decide from what they can perceive. An ordinary eye sees that a blow is
  coming but cannot time it; timing takes sharper perception or knowing the technique's
  signature, which is learned by watching it land a few times in the same fight.
- Three doctrines play differently from the same rules: bold only attacks; cautious
  blocks what it sees coming, answers with a quick riposte in the recovery, and leaves at
  30% vitality; opportunist watches, slips the blow and punishes. Blocking is paid for in
  breath and footing, so a guard beaten on long enough breaks.
- Retreat and potion thresholds are quantities a doctrine's rules act on, not built-in
  behavior; surrender is a rule conditioned on believing the other side takes prisoners,
  and a wrong belief is refused on the field.
- Narration from a participant names a sword skill ("Slant") only if that participant
  knows it; otherwise it is "a rapid diagonal cut".
- Balance note: opportunist beats bold 84% of the time. Bold has no answer to a timed
  dodge except that novices mistime it; feints arrive with knowledge warfare.
- Artifacts in `runs/battle-review/m2/`: the doctrine matrix sweep and three narrated
  doctrine duels (bold vs cautious, bold vs opportunist, cautious vs opportunist).

## M3. Party combat

- Fights now have a line: bands, a front rank that stops whoever advances into it,
  engagements, careful and careless withdrawal, opportunity reactions, parry and the
  answering cut, protecting a companion, stabilizing and rousing the fallen.
- Morale is a gauge. Wounds alone never break anyone; losing companions does, harder as
  cohesion thins, and hardest when the leader falls. A leader who is alive steadies the
  rest and can rally them. A broken fighter can only try to leave.
- Wolves fight as a pack (all on the weakest, break off when hurt) and kobolds as a line.
  A level-appropriate pack is a real fight: the party wins about 78% and loses 18% of
  its members per fight, most of them run down after the party breaks.
- Summaries of party fights stay within twelve sentences and still tell every death,
  severing, rout and rescue (`runs/battle-review/m3/wolves-s2-summary.txt`).
- Shallow wounds now clot; before that, winners routinely bled to death from scratches.
- Artifacts in `runs/battle-review/m3/`: five sweeps, three narrated wolf fights and
  a leader-death fight (text and HTML).
