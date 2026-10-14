# Current captured battle pairs: unsupported native projection reload

At the parent execution freeze `f3540193`, all 27 ordinary battle pair
requests stop at native initial-state validation with
`unsupported boundary: battle-load`. The unsupported peer is the Rust
adapter, not Lean. No nominal battle transition or control case executes
through this producer. This is a concrete unsupported transport boundary;
the source-input approval in `matrix-executable-pairs.md` remains a separate
source review and supplies no executed battle conformance or R8 row pass.

This review reads the frozen closing source, the parent's logs, and its six
world/time reports. It performs no new executable invocation, build, gate,
oracle run, source fix, fixture rewrite or semantic-claim narrowing.

## Execution subject and retained records

The parent's selected request binds these actual paths and identities:

| Subject | Frozen identity |
| --- | --- |
| Source | `f3540193`, `/home/josh/d/aincrad2/.work/wt/closing` |
| Adapter/driver | `c133a189470da3c7121beb6daa2056f26dfa0d57a15bf1abc5e04a02049f4815`, closing `verification/adapter/target/verif/a2-verification` |
| Oracle | `d11187191261c86e20e9af3e0247259822ec5024b8d975581d9c40456360f25e`, `/home/josh/d/aincrad2/.work/wt/fresh-proof/verification/lean/.lake/build/bin/oracle` |
| Release | `b2776da1a72b31b426b94133ed4cc86044e3eb0ec1f0a04f565907f6534ea172`, `/home/josh/d/aincrad2/.work/evidence/o1-candidate-f3540193/release` |
| Manifest bytes | `3cac11c2c4e91f1b2909efb9e63d0d876ab23f525fc29acaa90f7eddb9e39f9f` |

The request directory is
`/home/josh/d/aincrad2/.work/wt/matrix-producer/.work/tmp/captured5-closing-f354/fresh-candidate/`.
The failure census comes from primary
`.work/evidence/closing-captured-pairs-all.log`. The earlier
`.work/evidence/closing-captured-pairs.log` contains six successful report
bindings, then the first A12 `battle-load` refusal. The all-pairs batch repeats
those six world/time requests and gets `File exists` for their immutable
destinations, followed by the 27 distinct battle refusals. Its final
`failed requests: 33` means six existing-file refusals plus 27 unsupported
battle requests, not 33 semantic divergences.

The logs are stderr/report bindings, not retained raw battle peer replies.
The precise failing call and peer below are established from the frozen
source together with the unique `battle-load` result. The earlier A12 and
the all-pairs A12 entries are two observed invocations. This review does not
invent a third attempt or turn a census of different fixtures into repeated
attempts at one fixture.

## Exact 27-request census

Every stem below names `<stem>.request.json` in the selected request directory.
Every entry has the same native `v0` projection-load failure and no control
execution. There are 20 `battle-fight` requests and seven `battle` requests,
covering 17 distinct R8 row IDs.

| Row | Request stems | Count |
| --- | --- | --- |
| A12 | `a12-executable` | 1 |
| A17 | `a17-executable` | 1 |
| A18 | `a18-executable` | 1 |
| A19 | `a19-head-lost-startup` | 1 |
| A20 | `a20-neck-sever`, `a20-redundant-heads` | 2 |
| A21 | `a21-eye-destruction` | 1 |
| A22 | `a22-bone-on-vine`, `a22-flesh-on-made-part` | 2 |
| A23 | `a23-head-clock-source` | 1 |
| A24 | `a24-projectile-after-release`, `a24-projectile-pre-release`, `a24-sustained-source-loss`, `a24-tail-startup` | 4 |
| A25 | `a25-two-handed-draw` | 1 |
| A26 | `a26-row-reach` | 1 |
| A27 | `a27-wound-before-sever` | 1 |
| A28 | `a28-stale-generation` | 1 |
| A29 | `a29-boss-tide-bound` | 1 |
| A30 | `a30-absent-killer`, `a30-boss-phase`, `a30-delayed-bleed`, `a30-downed-boss`, `a30-two-bosses` | 5 |
| A31 | `a31-friendly-kill`, `a31-guard-boss-strike` | 2 |
| A32 | `a32-boss-phase` | 1 |

The census was checked read-only with `jaq` over the actual log: select each
line exactly equal to the failure message, take its preceding request path,
then count unique basenames and group their row prefixes. Both total and
unique request counts are 27. Inspection of the actual source domains gives
the seven anatomy-only requests: both A20, A21, both A22, A25 and A27.

## Why the native peer stops before a transition

The external producer opens the selected adapter as `call-stream` and the
oracle as its ordinary wire peer
(`adapter/src/matrix_boundary.rs:551`). It executes the case first and only
starts the control after that entire trace succeeds (`:553`).

`execute_case` first calls both peers' Init and requires agreeing usable
states (`matrix_boundary.rs:995`). It then immediately calls Validate with
suffix `v0` (`:1005`), before entering the transition loop. `agreed_call`
asks the adapter first (`:977`), then the oracle (`:978`). `Peer::ask`
parses the reply before returning (`:690`); `parse_answer` turns any
Unsupported result into the observed error (`:835`).

The Native `call-stream` dispatcher delegates every wire request to
`ErasedDriver::answer` (`adapter/src/main.rs:612`). For Validate,
`answer` calls `self.load(state)` before native validity
(`adapter/src/driver.rs:289`); Transition would also call `load(pre)`
(`:300`). The two battle loaders are unconditional:

- `adapter/src/ops/battle.rs:1107`: `load(_projection)` returns
  `StartError::Unsupported("battle-load")`.
- `adapter/src/ops/battle_fight.rs:711`: the same unconditional result.

They do not inspect the projection or fixture. Consequently, in each logged
request the case Init has already agreed on usable Native/oracle state;
the case's Native `v0` answers Unsupported; oracle `v0` is not sent;
`s1` and the remaining nominal steps are not sent; the control's Init is
not sent. Identity checking and release inspection precede those calls.
The producer never constructs its completed-pair capability or immutable
pair report for any of these 27 requests.

Lean has its own projection readers and validation operations:
`Oracle/Ops/Battle.lean::readState`/`validateOp` and
`Oracle/Ops/BattleFight.lean::readFS`/`validateOp`. Their presence does not
establish their current answers: the failing Native call prevents the
producer from asking the oracle's `v0`. It is therefore incorrect to record
Lean `battle-load`, a Lean semantic divergence, an invalid fixture shape,
or an unsupported battle action as the cause of these logs.

The prior Rust `conform` trace path differs materially. It retains the
actual `D::State` returned by `init_record`
(`adapter/src/trace.rs:341`), calls `validate_record` on that live state
(`:439`), and calls `step_record` with the same live state (`:381`). It
does not reload Native state from a wire projection between calls. Historical
live-state diagnostics can therefore run while the captured external
producer cannot. They are not evidence that this external transport supports
restore, and cannot be substituted for its missing completed reports.

## Separate completed world/time captures

The six initial world/time reports are real current parent captures at the
same frozen adapter/oracle/release subject. They are stored under closing
`.work/evidence/matrix/A06/` through `A11/`, rather than the primary evidence
directory. Read-only inspection confirms both members are completed and all
initialization, validation and transition records agree after removing only
`impl`.

| Rows | Per-member nominal steps completed | Per-member validations |
| --- | --- | --- |
| A06, A07, A08, A09 | 1 of 1 | 2 |
| A10 | 2 of 2 | 3 |
| A11 | 9 of 9 | 10 |

Their headers explicitly state `a2-matrix-pair/5`,
`captured-wire-boundary`, `adapter-linked`,
`qualification: developmental-unqualified`, and
`release_usage: inspected-compatibility-only`. The parent's successful
producer results and the retained record equality are developmental passes
for those six narrow inputs. The later batch's immutable-file refusal does
not negate those earlier captures and is not an additional successful
capture. None establishes full A06–A11 row requirements, a nominated release
execution, or battle conformance.

## Disposition

Park all 27 captured battle requests as unsupported at Native projection
reload before `v0` completion. Their complete case/control execution and
semantic boundaries remain unexecuted through this producer; their R8 rows
receive no pass. This is an unsupported component boundary, not a timeout or
an inference that three campaign attempts occurred. The six world/time
captures retain their distinct developmental status.

No Native loader, stateful peer bypass, no-op step, model adjustment or
corpus/profile replacement is introduced by this review. Source inputs and
their broad R8 obligations are unchanged. No Lean proof, refinement,
mutation, release qualification or full-matrix credit follows from these
findings.
