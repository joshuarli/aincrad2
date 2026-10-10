# Rust simplification before the Goose port: handoff

## Numeric follow-up implementation (2026-10-10)

The numeric follow-up is implemented. Seven-day current-source view/controller comparisons and snapshot/replay checks
passed; see [BOUNDED-PORTABILITY-EVIDENCE.md](BOUNDED-PORTABILITY-EVIDENCE.md). Full CI, full-year controller runs, battle qualification and
performance qualification remain deferred; implementation closure is not final gate success. Historical
verification below qualifies its recorded source, not this changed revision.

| Item | Implementation disposition |
|---|---|
| A: shared wide quotients | Done: all 45 production quotients use checked shared helpers, including Gini's unsigned divisor and fallible timing ratios. Existing floors, caps and narrowing order are retained. [WIDE-ARITHMETIC.md](WIDE-ARITHMETIC.md). |
| B: positive divisors | Done: each site has a source-derived constant, guard or positive construction recorded beside the migration inventory. |
| C: numeric envelope | Done: [NUMERIC-ENVELOPE.md](NUMERIC-ENVELOPE.md) records 114 owner/field/loop rows, exact bounds or explicit checked failure, saturation, full-width inputs and earlier calendar limits. Trip identity wrapping and a legacy market-price signed cast were reproduced and repaired. |
| D: checked clock | Done: const `SimTime::plus_minutes` checks addition. Ordinary healing and trap deadlines use it, with checked day-to-minute conversion. Existing window sentinels and intentional retrospective clamps remain. |
| E: progress contract | Done within implementation scope: existing instant-journey/supplier repairs retained; the shared minute budget, diagnostic, unsaved restart and integrity stop are documented and tested. A separate per-person threshold is declined to preserve accepted shared wake batches. Final year completion is unverified. |
| F: inline capacities | Done: all 54 original instantiations audited; four historical participant lists now grow. Their native/authored group bound is the roster minus the primary actor. Raid hunt classification now respects the acting group rather than its suspended party handle. [FIXED-CAPACITIES.md](FIXED-CAPACITIES.md). |
| G: RNG hooks | Done: read-only `Pcg32::state()` and exhaustive tests for all 33 append-only tag names/discriminants; no RNG constants, wrapping or draw order changed. |
| H: template integers | Done: `document.seed` and margin explanation `counter` are raw full-`u64` display fields. Rust remains exact; a future Goose adapter must encode them as plain decimal strings. [TEMPLATE-NUMBERS.md](TEMPLATE-NUMBERS.md). |

World pack format is now 65 and story pack format 6; compiled packs must be
rebuilt. Event actor sequences were already growable, so protocol 38 and world
save 59 are unchanged. A changed content fingerprint still prevents rebinding
an old snapshot to a different pack. Larger historical groups are retained
without imposing a new lifetime signup cap. Single-person story bindings are
linear; existing multi-person recognition limits remain explicit.

Supported numeric results retain their rounding and widths. Deliberate behavior
changes are named quotient-overflow diagnostics, fatal clock/trip exhaustion,
fatal unrepresentable legacy market means, stricter restored roster/actor bounds,
and correct raid-sized hunt receipts/counters. Successful raid hunts previously
mislabelled as party hunts now emit `HuntEpisode` and do not increment a
suspended party's hunt counter. No whole-world outcome equivalence is inferred
from focused tests after that repair.

Focused execution evidence is in `.work/numeric-handoff/` and the linked owner
documents. The coordinator's compact command/result register is
[NUMERIC-HANDOFF-EVIDENCE.md](NUMERIC-HANDOFF-EVIDENCE.md). Final qualification is
a separate task; the owner explicitly excludes full-year verification from the
next release-artifact milestone as well.

## Implementation

The portability implementation is committed as `3c3daa9e`. [PORTABILITY.md](PORTABILITY.md)
records its numeric and compiler contracts, semantic boundaries and verification.
The Goose port remains future work.

- Fixed arithmetic uses checked signed products. Curve construction and decoding
  validate interpolation products while retaining the serialized padding.
- All 419 remaining helper calls have resolved dispositions: 383 production and
  36 test calls. Genuine wide calculations stay local and retain intermediate floors.
- KDL uses signed `i64` and explicit unsigned `u64`, with checked gameplay readers
  and full scenario seeds and exercise budgets.
- HTML presentation shares its strict environment and streaming escape policy;
  recorded choices use `view.me.id`.
- Restored state enforces existing roster, episode, rest, signup and log bounds.
  Causal persistence rows retain repeated days from shared episode completion.

The owner's pull moved the reference to `a6838097`. The fare conflict was resolved
without losing ration fields, named seats or departure margins. Incoming meal
reporting overflows were reproduced and fixed, including the final partial week
at full `u32` simulation time. Invalid synthetic catch tables were corrected;
a neutral calibration test now clears the shipped tuning overrides, and the
cooking belief fixture supplies its required evidence fields. Assertions remain.

## Verification and evidence

The candidate reproduces the exact complete world hashes of the frozen seven-day
baselines for seeds 1, 2 and 42 at 200 people and three floors. Fresh state and pack
payloads match with the existing compiler provenance stamp accounted for explicitly.
Battle digests, snapshot resume, view isolation and complete HTML comparison pass.
Focused checks cover the changed contracts, including full-time meal reporting.
This is a portability comparison, not a campaign gate. The 319 bounded checks
passed at the portability reference. Its full-year native/owned check failed on
seed 42's same-minute decision loop before the final comparison. Subsequent
execution fixes are merged; that full-year check has not been rerun on the final
integration. No full CI success or performance improvement is claimed.

Source manifests, caller proofs, reproduced failures, build logs, frozen tools,
exact native comparisons and focused results are in `.work/portability-resume/`,
with current evidence in `post-pull/`. Historical shutdown preparation is retained
in `.work/portability-20261009/`; its results qualify only its original source.

## Battle integration and deferred verification

The battle implementation and pull conflict resolutions are merged into `main`
through `cbc30f2b`, preserving the owner's cooking changes, checked arithmetic,
unsigned KDL values and controller routing. Pre-pull focused verification passed all 84
native battle tests and exact reruns of all 106 historical repository failures.
The [battle completion review](battle/AUDIT-COMPLETION-REVIEW.md) records the
implementation, evidence and remaining qualification.

Native battle nerve durations now retain their full unsigned minute/rate product;
World export uses checked deadlines and the shared unsigned ceiling helper.
Protocol and save format changes are recorded in [AUTHORING.md](battle/AUTHORING.md).
The Goose port remains future work.

On 2026-10-09 the user prioritized merging and committing before incoming changes.
Full CI, the final full-year controller comparison, complete battle qualification,
paired World runs and final candidate release measurements are deferred at that
request. The repository is committed; the complete audit gate is not claimed.

## Latest pull reconciliation

On 2026-10-09 the rebase onto `873b14d9` retained incoming cooking, stalking,
gardens, taverns and other owner changes alongside portability and battle work.
Dense battle ID locks retain both sets of declarations. The combined schemas
use World pack 64, battle pack 17, protocol 38 and World save 59. Work profiles
retain stalking game data in construction and heap accounting. Importer probes
respect current manual content ownership. No tests or builds were run for this
reconciliation; earlier results above qualify their original source. Updated
semantic/narration evidence and full qualification remain deferred.
