# Prospective training exposure probe

Source-only continuation of the saved, unmodified day-30 world for seeds 603 and 606. Freeze every living hunter or frontliner at that boundary, regardless of party, level, goals or later career/death. Run to day 32 in hourly steps. The output preserves initial and final actor rows, exact death minute, cohort episode starts and ends, encounters, XP gains, decisions and waiting states, hourly relevant commitment snapshots, daily invariant checks and hashes, checkpoint hash and executable/pack identities. No content graft is applied. Parent supplies verified saves and records checkpoint-file identities and command outcomes separately.

For each seed, denominator is sum of `min(death_minute, 46080) - 43200` across the frozen cohort, divided by 60; survivors use 46080. Match cohort hunt episodes using player plus episode ID and `Action::Hunt`; clip `observed_from..end` to the window. Associate encounter XP by player and episode; do not count an encounter without a matched hunt as hunt XP. Episode XP is an independent total, not another amount to add to encounter XP. Report discrepancy and missing episode associations, especially pre-existing and censored episodes. Productive means positive episode XP; empty means zero, and unknown XP is neither. Report episode counts and observed minutes, explicitly distinguishing interrupted, censored and partially observed episodes. Order each player's hunt episodes by start and compare their locations to identify repeat locations; this does not establish repeat goals or material sources.

Hourly commitment snapshots include existing and newly created commitments involving the cohort, including terminal states; compare snapshots for observed changes. They can miss creation and resolution between samples and do not establish what an actor observed, pending join contention, or goal behind a hunt. The trace has no goal/source attribution: mark those questions unobserved, never infer them from location or commitments. Initial/final level and XP support qualification analysis if the parent records the relevant boss ask; exact death times support denominators. No claim of a candidate effect is possible without a matched candidate and control, and no assumption that these traces measure all XP sources as hunt XP.

For a paired candidate/control diagnostic, use the predeclared primary hunt XP per cohort person-hour and 10% pooled paired useful effect; report each seed, productive hunt minutes per person-hour (at most 10% pooled decline), cohort deaths and all invalid or missing denominators. Ordinary invariant, mortality and later adoption gates remain separate. Boundary hashes are identities, not acceptance based on matching across changed code. Invariant failure or an unreached boundary exits without a valid JSON result.

Coordinator commands, from the worktree root (the copy is deliberately left to the coordinator):

```sh
cp experiments/rapid-results/20261112-training-prospective/probe.rs crates/worldlab/examples/training_prospective.rs
cargo build --profile iteration -p a2-worldlab --example training_prospective
```

Run `target/iteration/examples/training_prospective RUN > OUTPUT.json` for each verified run under the coordinator's resource policy. This source has not been compiled or run by the worker.
