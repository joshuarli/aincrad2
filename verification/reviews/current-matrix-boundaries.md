# Current R8 row dispositions

Read-only audit of the R8 inventory on `lean` at `69c8ccd9`, with the two
subsequent V4 producer runs listed below. The matrix evidence register still
has all 50 rows `not-run`; a completed developmental pair is useful execution
evidence, not an R8 pass.

The producer headers for A39 and A42 were read from the exact retained V4
reports. Both say `a2-matrix-pair/5` and
`qualification: developmental-unqualified`. A39 has a completed Native and
oracle init refusal for the extra-file fixture and an applied control. The two
fixtures share authored release `23c9dbf1…`, with only the four-byte ordinary
`A39\n` file added in the case. A42's actual-server case was fenced and its
current-owner control committed. The parent-owned PostgreSQL 18 container was
removed; its disposable data is absent.

The matrix evaluator cannot promote these records: `PairQualification` in
`adapter/src/matrix.rs` has only `DevelopmentalUnqualified`, and
`evaluate_recorded` returns `Unsupported` for that variant. Full profile
nomination also remains unavailable while the current mutation handler lacks
qualified evidence for three of 32 required mutations. These are qualification
limits; they do not make the runnable rows below unavailable for bounded actual
execution.

| Row | Current disposition |
|---|---|
| A01 | No registered executable pair definition; the matrix names input slices but no case/control producer request. |
| A02 | No case/control pair is registered. |
| A03 | No case/control pair is registered. |
| A04 | No case/control pair is registered. |
| A05 | No case/control pair is registered. |
| A06 | A `/2` world pair is runnable; the frozen f354 capture is developmental and contrasts over-wallet with exact transfer, not retry/request identity. Current V4 recapture remains useful partial evidence. |
| A07 | A `/2` world pair is runnable; the frozen f354 capture is developmental and covers item stow ownership only, not equip/trade/drop/interruption. Current V4 recapture remains useful partial evidence. |
| A08 | A `/2` world pair is runnable; the frozen f354 capture is developmental and contrasts dead/living wait, not death with a queued action and released projectile. Current V4 recapture remains useful partial evidence. |
| A09 | A `/2` world pair is runnable; the frozen f354 capture is developmental and contrasts leader/member leave, not shared-episode succession after death. Current V4 recapture remains useful partial evidence. |
| A10 | A `/2` world pair is runnable; the frozen f354 capture is developmental and covers repeated leave, not expiry/settlement. Current V4 recapture remains useful partial evidence. |
| A11 | A `/2` time pair is runnable; the frozen f354 capture is developmental and covers stale versus current wake before decision, not restore. Current V4 recapture remains useful partial evidence. |
| A12 | Battle execution is unsupported: Native projection reload refuses at `v0` as `battle-load`; no transition or control executes. |
| A13 | Its pair file is schema `/1`, while the executable boundary producer requires `/2`; its scope also omits complete `GameSession` state and random-request-log comparison. |
| A14 | No case/control pair is registered. |
| A15 | No case/control pair is registered. |
| A16 | No case/control pair is registered. |
| A17 | Battle execution is unsupported at Native `battle-load` before `v0` completes; no control executes. |
| A18 | Battle execution is unsupported at Native `battle-load` before `v0` completes; no control executes. |
| A19 | No matrix case/control is registered; the available battle request is blocked at Native `battle-load`. |
| A20 | No matrix case/control is registered; both available battle requests are blocked at Native `battle-load`. |
| A21 | No matrix case/control is registered; the available battle request is blocked at Native `battle-load`. |
| A22 | No matrix case/control is registered; both available battle requests are blocked at Native `battle-load`. |
| A23 | No matrix case/control is registered; the available battle request is blocked at Native `battle-load`. |
| A24 | Battle execution is unsupported at Native `battle-load`; the four requested lifecycle cases do not complete or reach controls. |
| A25 | Battle execution is unsupported at Native `battle-load` before `v0` completes; no control executes. |
| A26 | Battle execution is unsupported at Native `battle-load` before `v0` completes; no control executes. |
| A27 | No matrix case/control is registered; the available battle request is blocked at Native `battle-load`. |
| A28 | No matrix case/control is registered; the available battle request is blocked at Native `battle-load`. |
| A29 | Battle execution is unsupported at Native `battle-load` before `v0` completes; no control executes. |
| A30 | No matrix case/control is registered; all five available battle requests are blocked at Native `battle-load`. |
| A31 | No matrix case/control is registered; both available battle requests are blocked at Native `battle-load`. |
| A32 | No matrix case/control is registered; the available battle request is blocked at Native `battle-load`. |
| A33 | Matrix labels a case/control, but no row-specific executable pair definition/request is registered. |
| A34 | Matrix labels a case/control, but no row-specific executable pair definition/request is registered. |
| A35 | No case/control pair is registered. |
| A36 | No case/control pair is registered. |
| A37 | Matrix labels a case/control, but no row-specific executable pair definition/request is registered. |
| A38 | A decode-budget case/control fixture exists, but no matrix producer captures this helper-only pair as a typed release execution. |
| A39 | Actual V4 developmental pair completed; extra ordinary file refused as `unexpected-payload`, control applied. Report `.work/wt/closing-v4/.work/evidence/matrix/A39/a39-release-init-extra-payload--a39-release-init-extra-payload-control.json`, BLAKE3 `a026be32fe5b018a14b2eb8b4f7e73c3621230c911e09aea79d3852156630993`. This is the extra-file slice only. |
| A40 | No case/control pair is registered. |
| A41 | No case/control pair is registered; retained server fault records lack the R8 control and detector. |
| A42 | Actual V4 server pair completed: stale owner fenced, current owner committed. Report `.work/wt/closing-v4/.work/evidence/matrix/A42/A42--A42-current-owner.json`, BLAKE3 `3656af96a0e36525c2ae502345c5528a94aa20153cd93b061b1f35dd0d74f795`. It remains developmental. |
| A43 | No case/control pair is registered; available release-rejection records do not provide an R8 pair. |
| A44 | No case/control pair is registered; the old development-server observation has no valid control or detector. |
| A45 | No case/control pair is registered. |
| A46 | No case/control pair is registered. |
| A47 | Matrix labels a case/control, but no row-specific executable pair definition/request is registered. |
| A48 | Matrix labels a case/control, but no row-specific executable pair definition/request is registered. |
| A49 | Matrix labels a case/control, but no row-specific executable pair definition/request is registered. |
| A50 | Matrix labels a case/control, but no row-specific executable pair definition/request is registered. |

The 27 battle requests span 17 IDs and all stop at Native initial-state
validation, before the oracle's corresponding validation, nominal steps, or
controls. The known six f354 world/time captures are separate: their reports
are developmental and their pair scopes are narrower than the registered R8
scenarios. No status is inferred from a filename, a matching observed result,
or source review.
