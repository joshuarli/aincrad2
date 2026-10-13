# Proof admission correction

The dossier previously let `kernel-replay` grant model/instance proof credit from
exit 0 alone. Both genuine `Negative.DirectSorry` and `Negative.CustomAxiom`
return 0 under `leanchecker --fresh`; the existing audit separately rejects their
forbidden axioms. The kernel-only nomination and raw-success evidence regressions
were each run RED before changing production admission.

## Verification-only contract change

Dossier `/5` rejects earlier requests and changes the nomination digest domain to
v5. `audited-proof` replaces `kernel-replay`. Its only command is `proof-recheck`
through retained `checker`, with exact arguments `["--fresh", "Aincrad"]`, no
environment overrides or observations, and the `exit` aggregate boundary.

Two additional ordinary retained inputs and matching bindings are mandatory:

- `proof-registry`: nonempty UTF-8 rows `<module> <theorem> <fingerprint>`, using
  the existing registry format. Every formal theorem named by a claimed proof
  contract must be present. This input does not redefine `semantic-closure`,
  which remains a distinct independently nominated reviewed identity.
- `lean-runtime`: the complete trusted pinned Lean installation, including
  `bin/lake`, `bin/leanchecker`, compiler support and standard libraries. The
  retained `checker` must have exactly the runtime checker's bytes.

`spec-source` is an ordinary cache-free Lean project. It contains the exact
adapter-embedded Lake project, dependency manifest, toolchain pin and four Audit
source files. `.lake`, `.olean`, `.ilean`, alternate `lakefile.lean`, symlinks and
special files are refused. `lean-toolchain` and `lean-dependencies` retain the
matching toolchain and manifest files. `axiom-policy` has the closed JSON shape
`{"schema":"a2-proof-axiom-policy/1","allowed_axioms":["propext","Classical.choice","Quot.sound"]}`;
no additional allowed axiom is accepted.

The adapter copies sources into a fresh owned project and runs fixed stages:
`lake build Aincrad audit`; the newly compiled audit with the exact retained
registry and `--closure-of Aincrad`; then `lake env` with the retained checker
and `--fresh Aincrad`. All stages share one deadline and existing child ownership.
The source bytes, compiled declaration tree and audit executable must remain
unchanged across the audit and replay. The gate record binds every retained proof
input, stage exit, stage logs and resulting compiled closure. Proof evidence needs
that completed gate, and dossier verification checks its retained artifacts.

These are local unsigned execution records. The independently nominated runtime,
compiler, reviewed specification and contract interpretation remain trusted;
neither copied receipts nor this gate authenticate the toolchain. A valid model
proof does not establish production implementation refinement.

## Review still required

Focused adapter checks pass seven admission regressions, the three-case copied
input drift regression, and the existing copy/archive containment regressions.
The explicitly invoked real-Lean diagnostics exercise a
stale statement, a reviewed positive statement through all three stages, input
and compiled-object rebinding, and genuine sorry/custom-axiom rejections. They use
the installed pinned runtime directly in the private helper to avoid copying a
complete toolchain per unit fixture; they do not create or qualify a dossier.

An independent reviewer must inspect the adapter-owned entry path, exact input
binding, source/configuration override refusals, partial-stage failures, actual
sorry/custom-axiom refusals, changed statement and compiled-closure rebinding.
The root owner separately owns integration tests, complete proof gates, closing
nomination/reproduction, and replacement of the existing process owner.
The existing owner's first-signal process-group reuse gap is not repaired by this
slice; migration to the reserved-group owner must precede further assurance runs.

The independent review also found a verify-to-copy byte-drift window: reproduction
copied whatever bytes remained after original verification and treated them as a
new immutable baseline. A separate correction compares the exact retained roster
and every source/destination digest with the independent nomination, including
the release and typed source snapshots. Known source drift fails before copying
or starting a child. The proof verifier also checks the Lean runtime pin without
an exemption. Both byte-drift regressions were run RED before their guards changed;
these are local integrity tests and execute no proof pipeline.

No dependency, production format, Lean declaration or registered fingerprint is
changed. No full profile qualification or performance gate is claimed; perf gate
deferred: host busy.
