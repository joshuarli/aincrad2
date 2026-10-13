# Adversarial proof admission review

Scope: `2f3c16a5` and follow-up `091efa0d`, staged over `1e07e917`;
verification-only dossier admission, retention and reproduction.
No production source, Lean declaration, registry
fingerprint, dependency or contract certificate was changed by this review.

## Decision

The kernel-only admission defect is corrected: proof credit now requires the
adapter-owned fresh build, fixed axiom/statement audit, and fresh kernel replay.
The reproduction retention gap found in the first pass is closed by `091efa0d`.
Approve the scoped admission and copied-input retention changes. There are no
remaining P1/P2 findings in this slice.
The separately owned process-group reservation correction must precede further
real assurance pipelines. Neither this review nor the author's private runtime
diagnostics qualifies a nomination, a closing dossier or the full profile.

## Closed P2: copied runtime was not checked against its nomination

Where at `2f3c16a5`: `verification/adapter/src/reproduce.rs:131`, `:592`, `:763`, `:766`, `:768`;
`verification/adapter/src/dossier.rs:240`.

Before the follow-up, `reproduce` verified the original dossier, then copied its
retained inputs without checking each copied identity against the nomination.
The command runner recorded the copied tree as its immutability baseline. The
proof gate omitted `lean-runtime` from its input-to-pin checks, and reproduction
did not perform the outer dossier verification that supplied that check during
original creation.

Counterexample by path walk: verify nominated runtime R in the original dossier;
edit a compiler, library or `bin/lake` file after that check and before its copy,
leaving `bin/leanchecker` unchanged; copy R' into the reproduction; execute with R'
without further changes. The checker equality check still succeeds, before/after
retained-input identities both describe R', and the gate subject still names R.
If the changed runtime yields the same stage outcomes, reproduction has no
observation that distinguishes it. Parent-directory stability does not prevent
ordinary file-byte edits; the existing trust documentation explicitly promises
copy-to-nomination checks. Creation performs those checks at `dossier.rs:841`;
reproduction does not.

The missing identity check and reachable ordering are established from code.
A full passing reproduction of this schedule was not executed: the old process
owner remains prohibited for real pipelines. This limits the finding to the
demonstrated retention gap, rather than a claimed live forged-proof exploit.

The follow-up matches the exact retained roster, checks each nominated source pin
before creating the copied-input destination, and checks the copied release and
every copied input through its typed retention identity before returning.
`verify_proof_gate` checks all `PROOF_INPUTS`, including the runtime. The new pure
copy regression rejects runtime, release and source-snapshot drift before copying;
its unchanged control preserves the approved presentation alias. The pure gate
regression accepts its artifact-integrity fixture, then rejects runtime drift.

The reserved `release` name resolves only to `request.release`; request validation
rejects it as a normal input name. Unknown retained names and omitted nominated
names fail before copying. A change during a copy fails its destination pin check.
Copy errors return before `run_commands`; a partial new sibling destination remains
diagnostic, while archive containment checks protect the original inputs.
No fallback path or older schema was added. These roster/error branches were
checked by code walk; the focused tests below cover copy drift, unchanged typed
retention and containment rather than injecting every I/O failure.

## Boundaries checked

- The `/5` version and nomination domain reject the older contract. An audited
  proof is available only for `proof-recheck`, through retained `checker`, with
  exactly `--fresh Aincrad`, no nominated environment or observation overrides,
  and the single `execution` case. Other report kinds cannot grant proof classes.
- Ordinary source retention rejects links, special nodes, `.lake`, compiled Lean
  objects and alternate `lakefile.lean` configuration. The Lake TOML, dependency
  manifest, toolchain file and four audit sources must match adapter-embedded
  bytes. The exact closed axiom policy cannot admit `sorryAx` or custom axioms.
- Claimed formal theorem names must occur in the retained registry. The fixed
  audit checks theorem kind, home module, transitive axioms, statement fingerprint
  and registry-module membership in the `Aincrad` import closure. Registry identity
  remains separate from the independently nominated semantic-closure identity.
- All three children use the retained runtime with cleared environment and fixed
  arguments. Build, audit and replay share one process deadline. A failed stage
  stops later stages; incomplete/error results cannot emit proof evidence. The
  expired-deadline regression starts no child. Missing or nonexecutable runtime
  components propagate errors rather than falling back to another installation.
- Sources, compiled declaration tree, audit executable and stage logs are bound
  and checked for drift. Permission bits are not part of the byte identity;
  executable permissions are preserved by ordinary file copying and execution
  failures remain nonpassing. Runtime contents receive both the outer dossier pin
  check and the gate's complete retained-input pin check.
- A syntactically valid observation digest alone is insufficient at dossier
  verification: passing proof results must also retain a complete matching gate.
  There is no public imported-proof sealing capability. Internally fabricated
  unsigned records remain outside authentication claims, as explicitly stated in
  `docs/VERIFICATION-TRUST.md`. Actual independent execution is still required;
  source pins do not attest how a compiled executable was produced.

## Verification

For the follow-up, reused the author's frozen private `verif` test artifact
`proof-admission-091efa0d-tests`. Its supplied SHA256 matches the file checked by
the reviewer. The author worktree is clean at `091efa0d`; the review's staged
adapter and Lean trees compare equal to that commit. The existing compile-time
source-root context remains the author's worktree. This is artifact reuse, not
an independent rebuild or compiled source attestation.

`TEST_BINARY proof_admission --nocapture --test-threads=1`: seven pass, two
real-Lean tests ignored. Four focused copied-input/reproduction checks also pass:
`dossier_copied_inputs_reject_verified_source_byte_drift`,
`dossier_retained_input_copy_preflights_parent_before_mkdir`,
`dossier_create_refuses_contained_archive_before_first_write`, and
`dossier_reproduction_preflights_original_directory_before_verification_or_writes`.
Both `policy::tests::dossier_policy_*` tests passed in the first pass. The first
pass archive test initially hit its current-directory prefix assumption in the
reviewer worktree; all archive checks use the artifact's source root thereafter.

Read the author’s positive/stale/rebinding and genuine forbidden-axiom test paths;
did not rerun them, start host process groups, rebuild the adapter, run native/full
gates, or create a nomination. No performance result is claimed.
`git diff --check` passes. The scoped `mdtool check --untracked` was stopped after
over a minute without output; its repository-context scan was not counted as a
pass. The review has no new Markdown links or external references to validate.

## Lifecycle consumer review

Additional scope: `c526518b` for reproduction and proof stages;
`6f9ca957`, `adf0f003` and `ab55f48e` for workflow consumers. The independently reviewed
shared reservation helper is assumed here. Approve the reproduction owner
migration within this scope. Workflow ownership and sticky cleanup recording are
sound locally; the follow-up closes the dispatch fence below. Approve the scoped
workflow consumer changes. No P1/P2 finding remains in these reviewed slices.

### Closed P2: full-workflow continuation bypassed the terminal guard

Where before `ab55f48e`: `verification/adapter/src/workflow.rs:182`,
`verification/adapter/src/workflow_cli.rs:266`, `:439`, `:501`, `:556`, `:1595`.

The workflow intentionally continues after a failing row. Its owned command
helper checked the guard, but the full-check dispatcher did not. Thus a cleanup
failure or retained pending child from the proof or negative-fixture step leaves
the guard terminal while reference conformance still starts oracle sessions via
`conform::run`, `compare::run` and the recipe model factory. Information checks
also start their existing oracle work without an invocation fence.

The counterexample is an exact reachable ordering: the proof step records a
cleanup failure; the negative-fixture owned command refuses its terminal guard;
the next reference-conformance row dispatches without consulting that guard and
launches an oracle. The cleanup failure remains visible at final shutdown, but
does not stop the intervening effects. The existing continuation test proves
later callbacks run after failure; downstream oracle spawns and the missing guard
are established from source. No complete full workflow was executed.

`ab55f48e` checks the guard before dispatching any full-check branch. Reference
conformance also checks before each conformance invocation, each compare corpus,
the recipe phase and each recipe session factory. Terminal failures produce
required failed rows without launching the refused work. The new focused test
observes zero dispatches and all 18 failed check rows with a terminal guard;
the existing ordinary-failure continuation control still passes. The empty
compare-corpus control remains `not-run` with an active guard.

The source was staged from the frozen commit and compares equal to the author's
relevant workflow files. Those three focused tests pass in the reused private
artifact. No additional native or proof-pipeline check was run for this follow-up.

### Cleared ownership paths

Reproduction and both workflow child wrappers transfer the member to the
invocation immediately on the first wait error, before retries or diagnostic
formatting. Cleanup retains deadline-limited members as owned children and
lost-wait members as observe-only children. The group helper holds the anchor
through its signal helper's lifetime; consumers never signal a reaped leader's
numeric group themselves. Completed cleanup errors are recorded in the guard
before owner Drop or a later reproduction phase. The reproduction cached-error
path also records its error. Ordinary child nonzero exits remain semantic
failures with clean ownership, and do not themselves make cleanup terminal.

Proof stages share one execution deadline; incomplete or failed stages prevent
later proof stages. A cleanup failure is fatal to the stage/recipe loop. Error
strings retain the original wait error, timeout or child exit alongside cleanup
diagnostics. Pending ownership remains typed in the invocation rather than being
represented only by those strings.

Focused private controls passed: two reproduction supervisor tests, two
reproduction runner tests, three `child_owner` workflow tests, four pure full-report
tests, the make-owner success/failure/timeout control, and the nonzero-exit/output
control. The make-owner control initially lacked its required `TMPDIR`; it passes
with the primary repository's `.work/tmp`. These artifacts compile the current
consumer source against reused native dependencies from before the presentation
merge. They exercise harness lifecycle only and do not qualify current native
semantics, the actual CLI entry path, a real proof pipeline or a nomination.

### Root integration conditions

The final driver must route every effectful entry through one invocation owner
and its guard, including dossier creation, parity, reproduction, workflow, and
the separately reviewed matrix consumers. Setup failure must still reach bounded
shutdown and retain its primary diagnostic. All guards, reserved groups and owned
wrappers must be released before mutable shutdown. A shutdown error must force a
nonpassing CLI result even if the operation's own result was successful.

`04e1a35f` supplies the required setup-error/shutdown ordering and recognizes the
literal anchor/probe modes only as the sole argument; root-owned final caller
plumbing preserves that behavior in the three staged files examined over
`177b11e9`: `main.rs`, `dossier.rs` and `matrix_server_cli.rs`. Dossier creation
and parity forward the same guard to reproduction, and the effectful main entry
arms call `with_reaping`. Matrix bindings are printed only after that call has
returned through shutdown. This is source approval of the staged wiring.
An independently built current actual
driver must check those hidden modes and all migrated entry signatures before
any claim of CLI qualification. The current helper explicitly refuses unaudited
targets; it must not silently restore numeric-group signaling on them.
