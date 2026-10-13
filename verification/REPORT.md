# Verification status report

Status: **developmental; campaign open**. This report describes the current
integration at `d7770066` on 2026-10-13. It is not a release qualification, certification,
or proof that the Rust simulation implements every modeled rule.

## What the current evidence establishes

The central Lean gate at `09f0b49c` passed `make verification-check` (exit 0):
720 registered theorems in 59 modules and zero axioms outside
`[propext, Classical.choice, Quot.sound]`. The retained output is
`.work/evidence/proof-check-codex-integrated.log`. The gate includes
`CodexReaderTests` guards and fresh `leanchecker` replay for Aincrad and imports.
These results concern the registered Lean closure and axiom policy; they do not
establish Rust refinement.

Historical R6 records show developmental detections for all 24 canonical
mutations across two pinned subjects, not one complete current-subject run. The
release-corpus admission finding is closed: release-corpus schema `/3` records
bind the inspected materialized release, and the independent review rechecked
source, recipe, oracle and alternate-valid-release controls. This was an admission
recheck, not a fresh mutation execution. Runtime mutation report admission
remains globally disabled pending stable fresh mutant artifacts. Older
`a2-verification-mutation-detection/2` records are rejected; see
[mutation-run-results.md](mutation-run-results.md) and the [independent
recheck](reviews/evidence-admission-recheck.md).
Ignored-IPC mutation preparation is ready but not integrated; no actual mutation
was run from it.

Thirteen narrow native server and hybrid recovery records passed twice against
the development server/release subject at `984f2d77`. They do not qualify the
closing executable, the complete R8 controls, alternate implementations, or a
closing dossier. The case distinctions and the explicitly unestablished claims
are described in [VERIFICATION-OPERATIONS](../docs/VERIFICATION-OPERATIONS.md)
and the durability contract entries.

## Open evidence

The full `reference-v1` profile is nonpassing. Registered contracts keep evidence
classes separate; proof, review, implementation, extraction and scenario evidence
remain incomplete across the profile. No blanket approval is inferred from
review documents or theorem registration. The release extraction audit is
explicitly inconclusive where source and reader observations are absent
([extraction-audit-findings.md](extraction-audit-findings.md)).

The typed matrix pair writer is available, and the structural contrast correction
passed its integrated checks. The writer cannot attest that caller-supplied
observations came from the named execution. All 50 R8 rows therefore remain
`not-run` in the current evidence record; historical narrow observations for A42
and A44 still lack the required
case/control/detector binding ([matrix-evidence.json](corpus/matrix-evidence.json),
[matrix review](reviews/matrix-runner-adversarial.md)).

Paired A38/A42 inputs with labels `1632` are integrated. The A42 actual producer
`478` and fix `11c093cb` are integrated; independent review closed four original
findings, confirmed five guards, and records 12 owner-focused tests in review
`2c9`. Strict CLI wrapper `46` is integrated on `lean` but not yet dispatched by
`adapter/main.rs`.
No PostgreSQL run, nomination or run metadata is claimed.

A18-F17 is integrated for one 12-to-3 ward-tick leaf pair. Adapter/old CLI `0b`
and oracle `09f` agree on two cases total, with nine steps per case: an active
12-tick ward hits protector actor 2/part 0 (arm), and an expired 3-tick ward hits
original actor 1/part 1 (head). No anatomy count changes. This is developmental
evidence only; all 50 R8 rows remain `not-run`.

Typed source-snapshot retention is now integrated in dossier `/4`. It preserves
the one exact in-tree presentation alias; ordinary inputs, including releases and
executables, still reject links. The actual caller now preflights archive
containment before writes; the helper-only fix did not cover the caller. The
caller fix `9bfe` is integrated at `93b3c90e`. The final independent review
exercised four owner-caller regressions plus additional
independent probes. It confirmed containment, alias, equality, ordinary/release,
root-copy and reproduction preflight, as well as source-copy and parity guards;
sibling controls preserve bytes and stop on later census/read/pin errors. These
checks do not validate semantic parity or establish engine execution, a qualified
reproduction, or export approval. Mutation plan `/2` and certificate staging `/3`
are prepared, but runtime mutation admission remains globally disabled pending
stable fresh mutant artifacts.

The Codex v4 manual reader covers the frozen format. Rust comparison covers
decoded fields, accounting and standalone errors, with bad-magic/truncated-header
errors normalized to `Codex.ReadError.decode`. The seven Lean routing controls
check release tokens, not actual Rust release-loader parity; the 127 paired inputs
do not compare all token-role classes. Scoped evidence also includes 12 witness
cases and 19 exact proof-closure fingerprints reviewed and replaced. This does not
establish a universal reader-correctness theorem, the full 6,490-field extraction,
the shared six-pack budget, or an actual closing release claim. The strict core
producer emits breaking typed-reference `a2-mutation-certificates/2`;
`DetectionRecord/3` is unchanged. Its compile and focused mutation (16/16) and
wire (2/2) tests passed. Consumer/runtime admission remains disabled.
Independent review has reproduced incomplete/ambiguous raw-report handling (R3),
interrupted self-test handling (R4), and clean-baseline alias writes before later
rejection (R5). Owners are fixing these; none is closed. The independent review
reports are integrated at `917c89ed`.

Shared producer change `362` is ready but not root-merged; 21 owner-focused serial
tests passed. Its R3/R4/R5 recheck is still running, so consumer/runtime admission
remains disabled.

The full session oracle, fine-input sorting proof and entrywise transfer-balance
proof remain parked after three failed approaches; the session handoff records
its supported slice and gaps ([time-session-w2-handoff.md](time-session-w2-handoff.md)).

The evidence-admission review closed the release-corpus R1 finding after the
actual materialized release identity was added to the subject and independently
rechecked. This closes that admission defect only; it supplies no fresh mutant
execution and no full-profile mutation credit
([evidence-admission-recheck.md](reviews/evidence-admission-recheck.md)).

The held-out test now asserts the exact case roster, and the native choice-privacy
path asserts admission requirements ([held-out test](adapter/tests/heldout_session.rs),
[choice-privacy adapter](adapter/src/ops/choice_privacy.rs)). The matrix
structural-contrast false pass is fixed and independently rechecked. These
verification updates changed no production simulation code. The ER script fix
passed six central checks and seven independent probes; these are integrated at
`984a`. Workflow correction `e2` is ready but not integrated; independent recheck
closed the prior zero-step, small-state, root, shard and empty-arithmetic findings.
A new WF8 release false-pass finding remains open (0/2 agreed); its owner fix is
running. No full workflow run has qualified the profile.

## Closing work still required

The campaign has not nominated a closing release and release-profile executable,
produced a passing full profile with all matrix controls, or run the closing
workflow. Still required are full CI and determinism checks, PostgreSQL closing
drills, the requested three-seed release/build comparison and O1 checks, a fresh
proof rebuild from pinned source in a clean clone, independent dossier
reproduction, and the final ultrareview. Loop performance, memory and binary-size
gates are unmeasured or unmet; proposed budgets remain unset
([loop-cost/README.md](loop-cost/README.md)).

Therefore the present result is a useful developmental specification and a set
of bounded observations, with material scope gaps still visible. It does not
meet the campaign's profile, subject, reproduction or close acceptance criteria.
