# Workflow evidence dispatch adversarial review

Subject: `a7bdfe496f5c392aab4782d39f75fc992626d3eb`, consumed unchanged as
`2df3a08a` on `lean-review-workflow`. This is an independent review record, not
an approval certificate or new mutation-detection evidence.

The review covers `workflow.rs`, `workflow_cli.rs`, evidence-class serialization,
the workflow README, and the Foundation/Battle exhaustive runners and downstream
report semantics. It applies the campaign's P6/P8 and R2/R6/R7/X2 requirements.
The existing nonpassing full profile, absent 50-pair execution report, and open
public coverage are not new findings.

## Findings

### WF1 — P2: Foundation admits an unrelated or empty shard domain

`workflow_cli.rs:770-929`, especially the roster and `complete` predicates at
782-789 and 860-870, uses `shards.txt` as its own expected set. The only independent
domain checks are 795 distinct lines and a grand total of 75,792,533 cases from
the manifest. It never compares the actual commands to the declared recipes or
checks each shard's expected nonzero count.

Reproduction: pass the unmodified `foundation_exhaustive_rows` function a command
list `unrelated-domain fake-0` through `unrelated-domain fake-794`. Supply matching
log identities, with 75,792,533 cases for the first command and zero for all other
commands, zero mismatches and oracle exit zero. Set stdout to `shards run: 795`,
process success true, timeout false and truncation false. The returned
bounded-exhaustive, conformance and checker-run rows are all `pass`, with
`explored 75792533 cases across 795 compare summaries`.

Thus a broken generator or runner can replace the finite domain while retaining
its total and receive the original coverage credit. Recording the generator's
digest in a detail string does not check the declared domain. Bind the expected
command identities and per-shard counts independently; reject zero-count shards
and test actual case identities where enumeration can repeat cases.

### WF2 — P2: Battle credits exhaustive completion for unexecuted tails

`workflow_cli.rs:1048-1070` computes `complete` from generated file lengths,
digests, shard names and the printed case counts without checking completion of
the cases. `conform.rs:51` prints `report.cases.len()`; `trace.rs:472-483` explicitly
includes unexecuted budget tails as inconclusive case records. Unsupported or
early-aborted cases also remain records without completing their requested steps.

Reproduction: call the unmodified `battle_exhaustive_rows` with the three exact
shards, counts 256/32000/32000, corresponding file counts and nonempty digest map.
For each shard supply `conform: inconclusive (COUNT cases, mode trace)` after its
`shard NAME: COUNT cases` line. With successful wrapper exit, no timeout and no
truncation, bounded-exhaustive is `pass`, conformance is `inconclusive`, and the
runner is `pass`. Replacing every status with `unsupported` or `not-run` produces
the same bounded-exhaustive `pass`.

This is individual evidence-class overcredit, not an overall workflow pass: the
nonpassing conformance rows still keep the aggregate nonpassing. A mismatch after
a completed comparison may coexist with completed coverage, but a missing model,
timeout or unsupported transition cannot. Admit explicit completed-case and
completed-step evidence instead of interpreting the loaded-case count as explored.

The information small-state roster predicate at `workflow_cli.rs:1250-1258` has
the same structural risk: `cases.len()` includes cases that the information runner
retains after integrity failures or oracle failures. That related site was
inspected, not independently executed in this review.

### WF3 — P2: Exhaustive scripts lose the adapter's exit status

`corpus/foundation/run-exhaustive.sh:32-33` and
`corpus/battle/recipe/exhaustive.sh:30` pipe adapter output into `tail -1` under
`set -eu`. POSIX shell reports the final pipeline command's status. The Foundation
script also uses bare `wait` rather than retaining each worker's status. The new
dispatch checks the script's exit and lexical summary, but cannot recover the
adapter or worker exits discarded by the script.

Reproduction with the exact pipeline form, requiring no corpus execution:

```sh
set -eu
sh -c 'printf "conform: pass (256 cases, mode trace)\n"; exit 9' | tail -1
printf 'pipeline_exit=%s\n' "$?"
```

Observed output is a conform `pass` summary followed by `pipeline_exit=0`.
The parser accepts that summary shape. The equivalent Foundation summary is
accepted by its parser. This proves that a producer can emit an apparently valid
terminal line and then fail without the dispatch noticing its failure. It does
not claim that the unchanged adapter currently takes that path, or that a new
semantic mutant was detected. Preserve each adapter and worker exit independently
and fail admission on any unsuccessful execution regardless of terminal text.

### WF4 — P2: Settlement's command output disagrees with its admission format

`workflow_cli.rs:1555-1564` runs Cargo with `--quiet`, while
`workflow_cli.rs:1595-1645` requires each exact `test NAME ... ok` line. Cargo's
quiet mode forwards terse output to the test harness. A passing narrow test emits
`running 1 test`, a dot, and the passing summary, with no named test line.

Reproduction used a one-test, dependency-free, isolated scratch crate with the
same `cargo test --offline --quiet ... -- --test-threads=1` shape and the kache
wrapper. It exited zero with the terse output above. For the production command's
five passing tests, the admission function therefore reports each expected test
`not-run` and the runner `fail`. Force pretty output or remove the quiet flag so
genuine executions supply the identities that the parser requires.

The parser also accepts contradictory duplicates: supply each expected test once
as `ignored` and again as `ok`, followed by the exact five-pass summary prefix.
`observed.insert` silently overwrites each first result. The unmodified parser
returns all five tests and its runner as `pass`. This synthetic admission probe
shows duplicate records are not fail-closed; it is not a claim that libtest emits
such contradictory lines during an ordinary run. Reject duplicate identities and
multiple contradictory terminal summaries.

## Checked boundaries and limits

The focused probe compiled unchanged source bodies for the Foundation/Battle
admission functions, settlement admission, scratch ownership and process ownership,
along with the actual `Status`, evidence enum and result types. It reused the
existing check worktree's verif serde/serde_json `.rmeta` and `.rlib` artifacts via
`kache rustc`; this Cargo layout stores them in `target/verif/build/*/*/out`, not
the supplied nonexistent `target/verif/deps` path. No production crate was rebuilt.
All helper source was copied mechanically from the reviewed subject, not replaced
with independently implemented predicates.

Process/scratch probes passed in two complete runs: concurrent scratch allocations
and exhaustive aliases were distinct; descendants were stopped after successful
and exit-9 parent completion; an immediate timeout stopped its child; a nonexistent
command returned an error; explicit cleanup removed both scratch roots. These
results cover ordinary success, failure, timeout and spawn-error paths on this
Linux host, not every OS or filesystem failure.

The exact adapter/oracle canonical-path prerequisite is present and rejects a
different executable before exhaustive scripts run. Reference comparisons use the
explicit oracle. Native session restore, choice privacy and observation traces
retain checker-run labels and explicit absence of Lean comparison. Matrix dispatch
aggregates the actual strict matrix evaluator's 50 row statuses, and an absent or
nonpassing pair report is not promoted merely for having structural rows. The
release workflow validates independent nomination, executable/release paths and
profile before delegating to the typed dossier policy; this review issued no dossier
and no approved certificates.

No full or real exhaustive run, PostgreSQL drill, production/workspace build,
mutation campaign, performance measurement, formatter or push was performed.
Synthetic admission and process probes cannot establish fresh mutation detection,
release conformance, completed exhaustive coverage or closing acceptance. Findings
are routed to owners; this review changes documentation only.
