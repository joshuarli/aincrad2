# Adversarial proof admission review

Scope: `2f3c16a5`, staged over `1e07e917`; verification-only dossier admission,
retention and reproduction. No production source, Lean declaration, registry
fingerprint, dependency or contract certificate was changed by this review.

## Decision

The kernel-only admission defect is corrected: proof credit now requires the
adapter-owned fresh build, fixed axiom/statement audit, and fresh kernel replay.
One reproduction retention gap remains below. Approve the admission design;
withhold approval of complete same-runtime reproduction until that gap is closed.
The separately owned process-group reservation correction must precede further
real assurance pipelines. Neither this review nor the author's private runtime
diagnostics qualifies a nomination, a closing dossier or the full profile.

## P2: reproduction can retain a runtime different from its nomination

Where: `verification/adapter/src/reproduce.rs:131`, `:592`, `:763`, `:766`, `:768`;
`verification/adapter/src/dossier.rs:240`.

`reproduce` verifies the original dossier, then copies its retained inputs without
checking each copied identity against the nomination. The command runner records
the copied tree as its immutability baseline. The proof gate deliberately omits
`lean-runtime` from its input-to-pin checks, and reproduction never performs the
outer dossier verification that supplies that check during original creation.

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

Smallest correction: match every copied nominated input and the copied release
against its expected digest before `run_commands` starts. A pure regression can
pin a small runtime tree, edit one source byte before `copy_retained_inputs`, and
require rejection before child execution. Also verify the expected runtime pin
at the gate boundary, or document and enforce the caller check there.
Fix with: `os-boundaries`, `durable-state`, `reference-parity`.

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
  failures remain nonpassing. Runtime contents receive the outer dossier pin
  check; the reproduction exception described above needs correction.
- A syntactically valid observation digest alone is insufficient at dossier
  verification: passing proof results must also retain a complete matching gate.
  There is no public imported-proof sealing capability. Internally fabricated
  unsigned records remain outside authentication claims, as explicitly stated in
  `docs/VERIFICATION-TRUST.md`. Actual independent execution is still required;
  source pins do not attest how a compiled executable was produced.

## Verification

Reused the author's private `verif` test artifact, suffix `c540474ad0b8b028`, from
the clean `proof-admission` worktree at `2f3c16a5`. Its dependency file names that
compile-time source root. The staged adapter and Lean trees compare equal to the
author commit. This is artifact reuse, not an independent rebuild or compiled
source attestation.

`TEST_BINARY proof_admission --nocapture --test-threads=1`: six pass, two real-Lean
tests ignored. Both `policy::tests::dossier_policy_*` tests pass individually.
`dossier::tests::dossier_create_refuses_contained_archive_before_first_write`
passes from the artifact's compile-time source root. An initial reviewer-worktree
run of that test failed its existing current-directory prefix assumption before
the assertion under review; it was rerun with the required source-root context.

Read the author’s positive/stale/rebinding and genuine forbidden-axiom test paths;
did not rerun them, start host process groups, rebuild the adapter, run native/full
gates, or create a nomination. No performance result is claimed.
`git diff --check` passes. The scoped `mdtool check --untracked` was stopped after
over a minute without output; its repository-context scan was not counted as a
pass. The review has no new Markdown links or external references to validate.
