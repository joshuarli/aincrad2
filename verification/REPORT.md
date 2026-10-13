# Verification status report

Status: **developmental; campaign open**. This report describes the integrated
development tree at `fab31c7076ffd5affb78029bf64a2754781f4854` on 2026-10-13. It is
not a release qualification, certification, or proof that the Rust simulation
implements every modeled rule.

## What the current evidence establishes

The registered Lean gate contains 718 theorems in 59 modules, reports zero
non-allow-listed axioms, and passed fresh kernel replay on this development
subject. These are claims about the registered Lean closure and its axiom policy;
they do not establish Rust refinement. The proof source and theorem registry are
under `verification/lean/` and `verification/contracts/registry`.

The R6 mutation campaign has developmental detections for all 24 canonical
mutations across two pinned subjects. It is not a complete 24-mutation run on one
subject, and the records do not bind all source, oracle, adapter, corpus and
profile inputs required for current R6 evidence. The recorded baseline and
follow-up limitations are in [mutation-run-results.md](mutation-run-results.md).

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

The current 50-row R8 matrix has no qualified closing release. Its evidence
records mark all 50 rows `not-run`; historical narrow observations for A42 and
A44 do not satisfy their case/control/detector requirements
([matrix-evidence.json](corpus/matrix-evidence.json)).

The source snapshot v4 and runtime report-handler work remain in flight and are
not treated as ready evidence interfaces. The full session oracle, fine-input
sorting proof and entrywise transfer-balance proof remain parked after three
failed approaches; the session handoff records its supported slice and gaps
([time-session-w2-handoff.md](time-session-w2-handoff.md)).

## Closing work still required

The campaign has not nominated a closing release and release-profile executable,
produced a passing full profile with all matrix controls, or run the closing
workflow. Still required are full CI and determinism checks, the requested
three-seed release/build comparison and O1 checks, a fresh proof rebuild from
pinned source in a clean clone, independent dossier reproduction, and the final
ultrareview. Loop performance, memory and binary-size gates are also unmeasured
or unmet; the proposed budgets remain unset
([loop-cost/README.md](loop-cost/README.md)).

Therefore the present result is a useful developmental specification and a set
of bounded observations, with material scope gaps still visible. It does not
meet the campaign's profile, subject, reproduction or close acceptance criteria.
