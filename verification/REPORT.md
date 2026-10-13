# Verification status report

Status: **developmental; campaign open**. This report describes the current
integration on 2026-10-13. It is not a release qualification, certification,
or proof that the Rust simulation implements every modeled rule.

## What the current evidence establishes

The latest recorded central Lean gate, at `fab31c7076ffd5affb78029bf64a2754781f4854`,
contains 718 registered theorems in 59 modules, reports zero non-allow-listed
axioms, and passed fresh kernel replay. Commit `ea08d600` adds two theorem rows;
the central gate has not been rerun on them, so they are not included in a new
passing total. These results concern the registered Lean closure and axiom policy;
they do not establish Rust refinement. The source and registry are under
`verification/lean/` and `verification/contracts/registry`.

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

Typed source-snapshot retention is now integrated in dossier `/4`. It preserves
the one exact in-tree presentation alias; ordinary inputs, including releases and
executables, still reject links. The runtime report handler remains in flight.
The independent recheck confirms the snapshot-retention guards and found no new
snapshot defect, but the mutation-certificate reader is still unwired and does not
admit a passing mutation report.
The full session oracle, fine-input sorting proof and entrywise transfer-balance
proof remain parked after three failed approaches; the session handoff records
its supported slice and gaps ([time-session-w2-handoff.md](time-session-w2-handoff.md)).

An independent evidence-admission recheck found an open P2 defect in
release-corpus mutation evidence: the admission subject binds recipes but omits
the materialized release consumed by the detector. Changing that release can
therefore leave an old record admitted. The review is in progress and does not
approve qualification ([evidence-admission-recheck.md](reviews/evidence-admission-recheck.md)).
The core/schema update is underway; release-corpus mutation evidence remains
nonpassing until the actual artifact identity is bound and rechecked.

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
