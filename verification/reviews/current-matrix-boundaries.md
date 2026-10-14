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
`evaluate_recorded` returns `Unsupported` for that variant. Independently, the
public D6 nomination boundary is structurally unable to qualify a full profile:
85 required contract occurrences are mutation-detection evidence, but
`ReportKind::MutationDetection` returns false from `supports`, and
`validate_request` unconditionally rejects that report kind as not qualified.
This is separate from the three R6 mutation operations that lack registered
execution/detector implementations (`repeated-extraction`, `wrong-recipient`,
and `stale-attestation-reuse`). The other 29 runnable operations are not thereby
qualified, and developmental matrix execution does not change either limit.

| Row | Current disposition |
|---|---|
| A01 | No registered executable pair definition; the matrix names input slices but no case/control producer request. |
| A02 | No case/control pair is registered. |
| A03 | No case/control pair is registered. |
| A04 | No case/control pair is registered. |
| A05 | No case/control pair is registered. |
| A06 | Actual V4 `/5` developmental capture completed: `w-a06-insufficient-transfer-case--w-a06-exact-wallet-transfer-control.json`, contrast `/steps/0/input/turn/acts/0/give-purse/amount`, pair definition `verification/corpus/paired/a06-transfer-boundary.json` (digest `7f6841380740513b2e61e30e9dfc604bafc031ffbd981ef6ae0b1c48079ff4bd`). It covers insufficient versus exact transfer, not retry/request identity. |
| A07 | Actual V4 `/5` developmental capture completed: `w-a07-owned-item-stow-case--w-a07-other-owner-stow-control.json`, contrast `/steps/0/input/turn/acts/0/group-stow/items/0`, pair definition `verification/corpus/paired/a07-item-ownership.json` (digest `44027ea84ccd3c6d336b1c5398a14c732f9b06b62ddf8e93a66af82112ebed1c`). Item stow ownership only, not equip/trade/drop/interruption. |
| A08 | Actual V4 `/5` developmental capture completed: `w-a08-dead-actor-wait-case--w-a08-living-actor-wait-control.json`, contrast `/params/players/2/alive`, pair definition `verification/corpus/paired/a08-dead-actor.json` (digest `d735f3ab6a4274e4b9f0ce388b539a493248b7805e39274a98d5039788bfac29`). Dead/living wait only, not death with a queued action and released projectile. |
| A09 | Actual V4 `/5` developmental capture completed: `w-a09-leader-leaves-case--w-a09-member-leaves-control.json`, contrast `/steps/0/input/turn/actor`, pair definition `verification/corpus/paired/a09-group-succession.json` (digest `f3539ca0a10b2b3e2e0ef25fa31d966d95ec21489f366309dda7531aa44d3275`). Leader/member leave only, not shared-episode succession after death. |
| A10 | Actual V4 `/5` developmental capture completed: `w-a10-repeat-leave-case--w-a10-distinct-member-leave-control.json`, contrast `/steps/1/input/turn/actor`, pair definition `verification/corpus/paired/a10-membership-leave.json` (digest `acf569d83bab18e910bdfdf585eefc9c7944e078b235ffe095d37a3010c95f51`). Repeated leave only, not expiry/settlement. |
| A11 | Actual V4 `/5` developmental capture completed: `t-a11-stale-wake-after-supersede-case--t-a11-current-wake-after-supersede-control.json`, contrast `/params/queue/7/generation`, pair definition `verification/corpus/paired/a11-stale-wake-after-supersede.json` (digest `eef1f8041d56c9b807f03fcc313cb2c217c6331af9edb2265d9f02b39e177599`). Stale/current wake before decision only, not restore. |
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
controls. The six A06–A11 V4 reports above share schema `a2-matrix-pair/5`,
producer `captured-wire-boundary`, evidence type `boundary`, and qualification
`developmental-unqualified`. They bind authored-content digest
`1b2c85b46bf959ea10635ff54e422fada3055c7a64db775417b1f4dc4bfaed2c`,
execution-source digest
`35db06cc248adcf00e4163aebea13d8c8cde47c3426111547fd6af9884cac2fa`, and an
adapter-linked subject with adapter/driver digest
`9722adb51091490f31d773aefa5f5d4cf7979a84bb2362580df3984f2652fee4` and oracle
digest `d11187191261c86e20e9af3e0247259822ec5024b8d975581d9c40456360f25e`.
Their common release ID is `23c9dbf1415209ec4b47e1c8865949177c102812eafd40128fd5f88d97285b9e`
with manifest digest `4776a2b77c0f270ce1ce36fe39fa0101b043fd34a7ed4c90bc269726d7c26528`.
The reports are actual developmental executions, but their pair scopes remain
narrower than the registered R8 scenarios. No status is inferred from a
filename, a matching observed result, or source review.
