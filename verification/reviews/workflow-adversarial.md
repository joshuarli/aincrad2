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

`corpus/foundation/run-exhaustive.sh:30-31` and
`corpus/battle/recipe/exhaustive.sh:27` pipe adapter output into `tail -1` under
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

## Fix recheck: b0ebfda3

The fix `b0ebfda341d20b3050d09ee54ac6ef569d96d17a` was consumed as `1e79d8ca`
above the original workflow subject and this review's earlier documentation.
The exhaustive scripts were inspected at root checkpoint `984a`, including
`a76e2f47`, `ba662e80` and `1658c30a`. The previous findings above remain the
historical results for the original subject; the dispositions below apply to this
new combined subject.

### Closed and improved boundaries

- WF1's roster and per-shard count admission is corrected. The actual-source probe
  confirmed the independently specified 795 commands total 75,792,533 cases;
  canonical input passes, unrelated commands fail, moving one case between two
  canonical shards fails despite an unchanged grand total, and a changed manifest
  total fails. The earlier recommendation to reject all zero counts was too broad:
  the declared `E-curve-small curve-shard 3 3` domain is intentionally empty because
  two increasing successor abscissae do not exist. Reject unexpected zero counts,
  while preserving this exact declared empty domain.
- WF2's ordinary unsupported/inconclusive/not-run and partial-step tails now stay
  nonpassing. Actual-source admission probes rejected summary-only logs, missing
  logs, foreign identities, duplicate generated or reported identities, changed
  requested-step counts and partial step completion. Complete matching logs pass;
  full-step semantic mismatches retain bounded completion and failed conformance.
  The zero-step exception below remains open.
- WF3's discarded pipeline exits are corrected by the script changes. Inspection
  confirmed producers write their raw logs before statuses are checked, workers
  are explicitly waited on, and successful battle logs are retained at the exact
  filename consumed by the dispatch. No real script workload was rerun here.
- WF4 is corrected: the real cached scratch test with Cargo quiet mode plus
  `-- --format pretty --test-threads=1` emitted `test expected_named_test ... ok`.
  Actual-source settlement admission accepted the clean five-test report and
  rejected duplicate identities and multiple summaries.
- The arithmetic-v1 corpus is now routed through stateless comparison and removed
  from the stateful conformance list. The child evidence-binding helper explicitly
  sets both `A2_EVIDENCE` and `A2_EVIDENCE_ROOT`; a command-environment probe verified
  both exact values. The remaining in-process binding gap is described below.

### WF2 remains open — P2: zero-step model startup failures count as complete

`workflow_cli.rs:1330-1345` treats any pass/fail case with
`steps_agreed == generated_steps` as complete. Parent-array cases request zero
steps, so a case that never started its model also satisfies this equality.
`trace.rs:499-503` records model-start failures as failed reports with their
initialized zero agreed-step count.

Reproduction used generated maps and complete logs for all three canonical shard
counts. All 256 parent rows were changed to
`fail parents-probe-N (0 of 0 steps) cannot start the model: Io(missing)`, with
a consistent failed parent summary; both loss logs retained complete passes.
The actual-source admission returned bounded-exhaustive `pass` and conformance
`fail`. Initialization was never checked for those 256 cases. A zero requested-step
count cannot substitute for successful initialization/validation or an actual
completed mismatch comparison. The overall workflow remains nonpassing.

### WF5 — P2: small-state oracle failures and panics receive completion credit

`workflow_cli.rs:1636-1646` counts any `fail` or `integrity-failure` as a terminal
outcome without consulting the detector or whether the required policy comparison
ran. The real information runner records an unavailable oracle as
`{"status":"fail","detector":"oracle-unavailable"}` and a panic during world
construction/comparison as `integrity-failure`.

Reproduction supplied exact expected IDs `small-a`, `small-b`, count two and two
oracle-unavailable failures to the unmodified `small_state_completion`:
`small_state_oracle-unavailable: status=pass, terminal=2`. Two integrity-failure
records produced `small_state_integrity-failure: status=pass, terminal=2`.
Both cases lack the completed comparison necessary for exhaustive coverage.
Their separate conformance statuses still fail; this is completion-class
overcredit, not an overall pass. Distinguish completed disagreements from runner,
model and integrity failures.

### WF6 — P2: explicit evidence selection does not bind in-process release reads

`execute` now accepts the normalized explicit `--evidence` directory. Exhaustive
children receive its two environment variables, but in-process release comparison
and extraction still use the ambient release driver's evidence root.
`run_with_evidence_root` materializes recipes under the explicit directory, then
emits relative release references. `ops/release.rs:838` resolves those references
through `evidence_root()`; the oracle's release reader also reads ambient
`A2_EVIDENCE_ROOT`. `oracle::exchange` and `Session::open` inherit the environment
without setting the explicitly selected root. Extraction calls the same driver
with relative `release/shipped`.

A probe of the actual root-resolution functions observed
`selected_in_process_root=/home/josh/d/aincrad2/.work/tmp/review-workflow-adversarial`
and `ambient_release_driver_root=.work/evidence` in the same invocation, while both
child command variables correctly held the explicit path. The exact call chain
therefore resolves different stores whenever the selected path differs from the
ambient path. No real release run was needed or claimed. Either propagate the
selected context through every in-process reader and oracle or reject differing
selections until that context is supported.

### WF7 — P2: retained exhaustive output is no longer isolated per workflow run

The new `run_foundation_exhaustive` and `run_battle_exhaustive` pass the shared
selected evidence root directly to the scripts. The unique scratch alias isolates
only source lookup. Every run now uses the same Foundation log/shard filenames and
Battle case/log filenames under `EVIDENCE/foundation` and `EVIDENCE/battle`.
Foundation truncates its shared log before running. Battle stops on its first failed
producer and leaves later-shard artifacts from an earlier run in place; the dispatch
then reads all three fixed paths without a per-run identity or exclusive ownership.

This is a source-established regression from the original unique scratch output
root. Concurrent runs can overwrite/delete one another's files; sequential failure
can combine fresh early-shard output with old later-shard completion. The WF2
zero-step repro demonstrates that such a mixture can receive bounded completion
credit even though the current run stopped in its first shard. Use an exclusive
per-run evidence directory and retain its canonical artifacts after completion.
No concurrent real exhaustive execution was attempted.

### Inspected additional gap: an empty arithmetic subcorpus is silently omitted

`run_compare_corpus` returns no rows when its required input contains no requests
and the oracle exits zero: `compare::run` accepts the empty request vector and the
new helper maps its empty report to an empty vector. Other reference-conformance
rows can keep that check nonempty, so the empty required arithmetic/decode-budget
subcorpus never receives its own not-run/failing row. This path was inspected,
not executed end to end. The stateful `read_suite_rows` already has the appropriate
explicit empty-report handling; apply the same requirement to stateless corpora.

The new actual-source admission suite completed twice with cached verif libraries,
without recompiling production. It exercised synthetic maps/logs rather than real
finite-domain execution. The cached isolated scratch test verified pretty output.
No full/shard workload, production build, PostgreSQL, mutation campaign or perf
measurement was run. No certificate was issued. Open findings were sent to owners.

## Fix recheck: e2d7de1d

`e2d7de1dd9e19b69d81b638492e5d6fbad380d14` was consumed as `f1dfd3ae` above
the preceding workflow changes and review history. The checked
`workflow_cli.rs` has no diff against the supplied commit. The original remaining
counterexamples are now closed in the focused probes below.

- WF2: the exact parent log from the previous review, with all 256 zero-step cases
  failing to start their model, now returns bounded-exhaustive `inconclusive`.
  Matching complete case logs still pass. A completed semantic mismatch with a
  concrete divergence detail retains bounded completion and failed conformance;
  unsupported, inconclusive and not-run tails remain nonpassing.
- WF5: exact small-state rosters of unavailable-oracle and integrity-failure
  outcomes now return `inconclusive`, with zero completed comparisons. An exact
  roster containing an agreeing observation and a completed `paired-view-differs`
  comparison returns bounded completion `pass` while its disagreement remains a
  separate conformance failure.
- WF6: the actual release-corpus and extraction wrapper bodies now spawn the
  current executable with both evidence variables pointing at their isolated
  run roots. The probe deliberately supplied `/unselected-ambient` for both
  inherited variables. Synthetic child reporters asserted the two overridden
  values were equal and used the private verified `release/shipped` copy; a nested
  child also inherited those overridden values. The wrapper accepted the complete
  synthetic release report and retained an honestly inconclusive extraction report.
  The real cached release library inspected an existing retained release, copied
  it through the actual `copy_release_into_run` helper, and confirmed equal release
  identity, manifest identity and every payload byte. No release was built.
- WF7: two actual `create_evidence_run_root` calls allocated distinct directories.
  An old later-shard log placed in the first was preserved there and absent from
  the second. The source call sites now read only their allocated run paths.
- The required arithmetic helper now returns a dedicated `not-run` row for an
  empty/whitespace input file before starting a comparator or oracle. The probe
  used a comparator stand-in that panics if called, so this tested the actual
  early-return boundary. A nonempty agreeing report passed the actual report
  admission helper with its source-qualified identity.

These were actual-source wrapper/admission probes. The release/extraction child
reporters were deliberately synthetic; their reports verify dispatch and subject
binding, not fresh release conformance or extraction evidence. The private release
copy used the previously built production release library. No full workflow,
native broad gate, real exhaustive shard run, release build, PostgreSQL or perf
measurement was executed.

### WF8 — P2: the new release admission omits completed-step checking

`release_corpus_rows` checks that requested steps match the generated case but
does not check agreed steps or apply `battle_case_completed`. Its per-case row
also copies the reported status when only requested-step counts match.

Reproduction supplied one required recipe `recipe-a` and a generated case
`rel-recipe-a` with two steps. Stdout contained:

```text
ok recipe-a production applied reader applied
release-corpus: 1 recipes, 0 answered otherwise than written
pass rel-recipe-a (0 of 2 steps)
conform: pass (1 cases, mode trace)
```

With successful process exit, no timeout and no output truncation, all rows
aggregate to `pass`. The complete `(2 of 2 steps)` positive control passes as
expected. This is a reproduced admission false pass on synthetic execution
evidence, not a claim that an unchanged real conformance runner emits this
contradictory report or that a semantic mutant was detected. Apply the shared
completion predicate to release case rows and their aggregate. The finding was
routed to the workflow owner for a focused follow-up.

## Final focused recheck: 8504dd98

`8504dd98c15f502e5e48e39dae702ca9024b1ffc` was consumed as `c1506af6` above
the exact `e2d7de1d` subject. The reviewed `workflow_cli.rs` again has no diff
against the supplied commit. WF8 is now closed: release admission calls the same
completion predicate as battle admission for both individual rows and the
conformance aggregate.

The focused actual-source probe exited zero with these observed outcomes:

- The original forged `pass rel-recipe-a (0 of 2 steps)` report returns
  `inconclusive` for that case and conformance aggregate, and `fail` for its
  success-exit runner. It cannot qualify the workflow.
- A forged zero-step pass carrying `cannot start the model: Io(missing)` stays
  nonpassing. The genuine zero-step startup-failure form remains excluded from
  completed battle coverage as well.
- A zero-step initialization mismatch with a concrete `step 0 init` divergence
  is recognized as a completed comparison. A full two-step mismatch with a
  concrete final-validation divergence is also complete. Both retain failed
  release conformance; their correctly unsuccessful processes receive a passing
  runner-completion row. The corresponding complete battle mismatches retain
  bounded completion and failed conformance.
- Full agreeing release reports still pass; the actual release/extraction wrapper
  bodies still isolate the selected root, copy verified release bytes and override
  both inherited evidence variables for their synthetic child reporters.
- Small-state unavailable-oracle/integrity outcomes still receive no completed
  comparisons; completed semantic disagreements retain bounded completion and
  separate failed conformance. A prior run's later-shard log remains absent from
  the next exclusive run directory. Empty required arithmetic inputs still return
  an explicit not-run row before launching the comparator, and a nonempty agreeing
  report retains its positive admission control.

All counterexamples recorded in this review are closed on this subject within
the stated probe scope. Historical findings above describe earlier commits;
they are not a claim that this workflow, the full profile, release, mutation set
or campaign now qualifies. Child report probes were synthetic and establish only
dispatch/admission behavior. The reused release library and retained release were
not rebuilt. No full workflow, real exhaustive workload, broad native gate,
release build, PostgreSQL, performance gate or approved certificate was produced.
