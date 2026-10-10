# Battle audit completion review

## Current merged disposition

The 2026-10-09 rebase preserves owner updates through `873b14d9`. The focused
results and semantic/narration ledgers below describe the implementation before
this latest pull. No tests or builds were run after reconciliation; refreshing
those ledgers and qualification remains deferred at the user's request. The
combined schemas use battle pack 17, protocol 38 and World save 59.

The implementation has been merged with the current owner changes and
portability work. The findings below preserve the original review of the older
working tree; they do not describe unresolved implementation gaps in the merged
code.

The merged implementation supplies exact source instances, source-local control
and lifecycle rules, retained physiology and stable injury origins, grouped
observer evidence, typed prose claims, compiler diagnostics and the pre-pull named
semantic review. All ten production floors remain built. Regenerating sources
remain explicitly unsupported and cannot reuse a retired identity.

Pre-pull focused evidence includes 84 native tests, 41 runtime audit tests, nine
semantic review checker tests and all 106 historical repository test names,
each rerun in an exact passing invocation. The
[disposition ledger](repository-failure-disposition.json) records the names,
targets, binary and transcript hashes, and reproduced causes. No historical
failure is waived as a baseline exception.

The final literal acceptance additions prove clock 255 acts on a 64-part body;
two abilities offer the exact 141 choices across 70 real targets plus waiting;
height profiles produce standing, prone and low-body contact; fresh cutting
depth distinguishes destruction from severance after blunt weakening; and an
actual gel limb rejects organic wounds while retaining a compatible burn.
The large instance test submits instance 76799 in a real two-actor scene.
The separate owned projection proves more than `u32` logical source/target
pairs without Cartesian storage. This is not a claim of a native 65536-actor
fight.

The named semantic review checks 2081 contracts and 15302 required field
subjects against the pre-pull production fingerprint. There are 64 event kinds.
Actual narration examples retain event evidence and privacy, including the
defeat report's exact death/report receipts. The
[compiler ledger](compiler-acceptance.json) and
[narration ledger](narration-acceptance.json) preserve their earlier failures
and record the merged checks.

**Full qualification is deferred at the user's request.** No complete `make ci`,
full joint matrix, final three-seed World campaign or paired candidate release
measurement is claimed. Focused closure does not certify the complete audit
gate.

## Original review

Reviewed on 2026-10-09 against the complete requirements in
[BATTLE-SYSTEM-AUDIT.md](../BATTLE-SYSTEM-AUDIT.md), on the uncommitted work
based on `fd13ecea2d49ea7ed3f0dfac418bc095774b4ad9`.

**The original campaign was incomplete.** Passing the 32 focused regressions and the
fast health suites establishes useful behavior, but does not establish the full
acceptance matrix or definition of done. The qualification record's coverage
map is a sample of evidence, not a completed matrix. Optional hydra/regeneration
content is not a blocker; the required source lifecycle is still a blocker.

## Confirmed implementation gaps

| Gap | Required contract | Source evidence and remaining work |
|---|---|---|
| G01 | Ability-instance selection, T03/A08/R01 | `LegalIntent` and `AnatomicalChoice` identify only an ability definition and target; `ActionIntent` has no instance selector. `Known` distinguishes gear/item/clock internally, but `space::unusable` and `engine::begin` choose the first matching source. Separate head clocks work; selecting among equivalent sources on one clock is incomplete, and the first source's cooldown can hide another ready instance. Expose stable instance identity and use it consistently in offers, doctrine, submission, commitment and revalidation. |
| G02 | Local head stun versus body-wide stagger, A08/A11 | `StatusState` and `Applying` have no part/source scope. `apply_status` interrupts the actor and `blocked_until` blocks every clock for `no_act`. A head-contact filter determines whether a status applies, not which head it disables. Add scoped control and test that the other head continues acting and sensing. |
| G03 | World equipment round trip, B05/R06 | `World::combatant` reconstructs player equipment with `visor_open:false`, `part:None`, and the definition's slot. `wear_equipment` retains durability and dropped ownership, not holding slot/mount or visor. The visor regression verifies engine carryover only. Persist per-item holding/visor state through the actual world bridge and test an off-hand draw after main-hand loss. Boss equipment already retains these fields. |
| G04 | Attribution of carried persistent damage, B04/B09 | `WoundState` has `by` and `cause`, but `Injury` and world `Wounding` do not. `engine::enter` reconstructs carried wounds with both fields `None`. Within-fight bleed attribution works; an ongoing wound cannot retain its attacker across battle/world/battle. Define stable world attribution and explicit retirement rather than reusing encounter-local actor indices. |
| G05 | Source-aware event presentation, §2.10 | `ActionStarted`, `ActionInterrupted`, `ActionResolved` and `ActionIntentObserved` do not record the emitting part/clock. Views expose clocks, but event-only narration cannot reliably name which identical Bite was canceled. `reading::Features` has no live head/eye counts. Add event-derived source identity/counts and perspective tests, including recorder-off outcome equivalence. |
| G06 | Compiler-backed mechanical claims, §2.10/Package 6 | `cardinal::battle::text` checks holes, roles, conditions, event keys and fallback coverage. Literal `Piece::Text` is accepted without requiring evidence for severed, shattered, blinded, disarmed or two-handed. Define typed claims and require supporting event/condition contracts; add negative compiler fixtures. A fallback for every event is not proof of truthful functional claims. |
| G07 | Complete content review, T05/A04/Package 6 | `battlelab audit` exports definitions and shared metadata; its test checks row counts. It does not record a reviewed claim-to-mechanism disposition for every shipped ability, natural attack, status, body and phase. It globally labels absent fields not applicable, without distinguishing missing contracts. Complete the per-entry semantic review, give missing fields actionable dispositions, and explicitly gate unconverted future-floor templates. |
| G08 | Release and sustained-source lifecycle, A09/R05 | All due usable startup actions are released together immediately before the resolution batch. `Action::released` has no authored launch, projectile travel or sustained-source policy. This proves same-tick trades, not a projectile launched earlier surviving later source death or a sustained effect stopping on source loss. Add explicit supported policies and their regressions, or reject unsupported authored contracts. Regeneration remains optional. |
| G09 | Hidden-anatomy/choice equivalence, A11/§4 | Existing twins vary private gauges and cooldowns. A targeted probe reproduces a range leak: two blind-view enemies project identically, but true band distance changes legal choices. `targetable_via` checks true distance even when nonvisual `Perceived` reports unknown distance. Qualify hidden anatomy, protection, local sensing and source changes as well. Extend observations and legality together rather than merely removing view fields. |
| G10 | Static semantic validation, §3 | Anatomy cycles, duplicate names, source bounds, restricted aim and mount existence are checked. `battle::lint::check` does not establish the required wound/material compatibility or suspicious two-hand/eye-inventory claim checks. `shipped_species_can_grip_their_carried_weapons` is a corpus test, not a rejection of unsupported authored contracts. Add compiler diagnostics and negative fixtures for these contracts, preserving explicitly authored biological exceptions. |

These are source-grounded findings; G01's cooldown starvation and G09's range
leak were also reproduced through public setup/view/snapshot APIs in this pass.

### Targeted reproductions

Both probes use the compiled production pack, seed 1, two human actors, no
opening, Kill objectives, Off recording, 20,000-event/3,000-tick limits, and
two range bands. They compare the first decision of actor 0.

- **G01:** Give actor 0 a longsword in each hand. Both mounted weapons are
  usable and grant Slash on the same clock. Restore a snapshot with the first
  Slash instance's `ready_at` set to 10,000 and the second still zero. Slash is
  offered before the edit and absent afterward despite the ready second instance.
- **G09:** Remove both of actor 0's eyes as treated permanent losses. In one
  setup actor 1 is in band 0; in its twin actor 1 is in band 1. Hearing detects
  both. The entire projected enemy lists compare equal, while legal choices
  differ: 16 in the near case and 14 in the far case. The view hides distance
  but legal availability reveals it. Define what a sense observes and enforce
  the same information contract in legality.

Observed output is also archived under `completion_review.reproductions` in
[audit-results.json](audit-results.json). These probes identify failures, not
passing acceptance tests.

## Findings register disposition

“Focused” means implementation plus named focused evidence exists. It does not
mean every subcase in §4 passed. “Partial” identifies an outstanding part of the
finding. “Unqualified” means the required wider evidence is missing.

| Finding | Disposition | Evidence or outstanding contract |
|---|---|---|
| T01 | Focused | Illfang doctrine corrected; leg override and exact-head regression. |
| T02 | Focused | Restricted targeting differs from preferred aim; selected-head identity. |
| T03 | Partial | Shared live part reasons work; source-instance boundary remains G01. |
| T04 | Focused | Typed impact records actual part, surface and separate damage dimensions; actual-contact followup regression. |
| T05 | Partial | Representative arsenal changes and local-contact regression; exhaustive review remains G07. |
| T06 | Focused | Row secondary reach regression and all-shape range filtering; existing `area_shapes_land_on_exactly_who_the_line_of_bands_puts_in_them_friend_or_foe` covers cone/line/chain/row and friendly fire. |
| T07 | Partial | Authored height and prone/reach handling; full low-creature/posture matrix not qualified. |
| A01 | Focused | Neck/head hierarchy, severability and survival content; single-head/subtree regressions. |
| A02 | Focused | Individual eyes and finite one/many/multihead eye regressions. |
| A03 | Focused | Capability-specific wound effects; eye loss leaves casting unchanged. |
| A04 | Partial | Tissue predicates and inorganic/prosthetic regressions; all material exceptions and terminology remain G07. |
| A05 | Focused | Survival groups and one/final drake head regression. |
| A06 | Focused | Fixed-point subtree resolution and parent-after-child regression. |
| A07 | Partial | Destruction and detachment have distinct state/events; mixed-channel weakened-attachment matrix not fully qualified. |
| A08 | Partial | Duplicate natural mounts and independent head clocks exist; G01/G02. |
| A09 | Partial | Startup source cancellation and same-tick release tested; G08. |
| A10 | Focused | Wound-reduced grip, ancestor impairment, natural-source cutoff and hand allocation. |
| A11 | Partial | Blindness/alternate-sense projection and clock-aware telegraphs; G02/G09. |
| A12 | Focused | Removed tissue retires physiology; stump/history/prosthetic regressions. |
| A13 | Partial | Treatment masks and bandage/fracture regression; `stabilization_halts_blood_loss_without_restoring_the_fallen` distinguishes stabilization from restoration. Time-window/closure qualification remains. |
| A14 | Focused | Structural condition/damage/care carry through bridge; fracture reentry and world history regressions. |
| B01 | Focused | Decisive defeat produces Surging with guards and no killer. |
| B02 | Focused | Decisive and commander declarations separate from nerve profile. |
| B03 | Focused | Hostile-side deed check and tempo friendly-fire regressions. |
| B04 | Partial | Objective tide works without attribution/witness; carried-effect attribution remains G04. |
| B05 | Partial | Real held/stowed/dropped draw and grip failure; player reentry remains G03. |
| B06 | Focused | Boss body/equipment/guards and actual form retained; explicit world reset. |
| B07 | Focused | Detached-instance extraction and deduplication; cripple does not qualify. |
| B08 | Focused | Actual phase-entry ledger and witness export replace final-vitality inference. |
| B09 | Partial | Target-specific boss death record replaces generic last hit; G04 and full no-attribution/assists matrix remain. |
| R01 | Partial | 48+ choices work without truncation; factorization still lacks ability-instance identity, G01. |
| R02 | Focused | 70 affected actors have distinct stable RNG keys. |
| R03 | Partial | Wound/armor loops are complete; extra-candidate/layer behavioral regressions still need explicit evidence. |
| R04 | Partial | Boundary/snapshot checks and invalid-input regressions; full stale-source/target-generation matrix not qualified. |
| R05 | Focused | Due actions release as a batch and victory follows it; lethal trade regression. |
| R06 | Partial | Ground band, grip/reach recovery and world ownership transfer; G03 and movement/retreat recovery matrix remain. |
| R07 | Unqualified | New Floor 1 battle/world measurements exist; ledger-wide current-code reconciliation and world combat-diversity exercise are incomplete. |
| R08 | Focused | Changed pack/save/protocol/replay formats versioned; snapshot header/fingerprint and malformed-frame rejection. |
| R09 | Focused | Last meaningful tide side survives neutral; unchanged clamped tide does not emit a change. |

## Acceptance matrix status

**No suite below is certified complete.** This lists missing evidence or
implementation beyond the existing coverage map. Related general health tests
cannot substitute for the particular required regression.

| Suite | Evidence still required before marking the entire row passed |
|---|---|
| Restricted targeting | Target death or selected-head loss during startup; protector interception; raised shield/arm; protected-head rejection and AI fallback as explicit cases. |
| Contact-local effects | Shield-breaker without a shield; torso versus head control; fully blocked/armored, graze, zero-vitality structural contact, transferred force and intercepted wound followup as one attributable matrix. |
| Material eligibility | Calcified plant exception, plant vine, wing/carapace, undead subtypes, and matching injury terminology. Existing inorganic and showcase tests are insufficient. |
| Eye function | Temporary versus permanent local impairment; covered/already-destroyed eye; world save/reload and reentry. Engine carryover is not world persistence. |
| Survival and detachment | Body-core construct survival, destroyed versus severed heads and duplicate death/tide prevention across descendants in explicit regressions. |
| Source lifecycle | G01/G02/G08; loss on the release tick; no orphan scheduled work. Optional regeneration may remain unauthored, but identity reuse must not silently simulate it. |
| Hands and equipment | G03; disarm before phase, natural attached jaw disable, fallback and occupied off-hand; recovery after movement/retreat with world ownership. |
| Tide and command | Maximum opposing tide, swapped IDs, several bosses, down-then-die, false fall/phase, dead killer, explicit report, fanatical/mindless guards and restored milestone deduplication. |
| Boss aftermath | Survivor retreat, mutual fall, retained tail before/after reset, target boss killer versus later guard killer and unobserved lethal phase skip as explicit world regressions. |
| Injury and care | Two equal wounds on one part remain distinct through world reentry; specific eye-loss potion case; stabilization expiry versus wound closure; save/reload equality. Existing `a_draught_restores_strength_and_never_structure` covers a missing hand and fracture, and stabilization has a separate blood-loss test. |
| Scale and boundaries | Extra eligible wounds and armor layers; every invalid source/stance/zone/stale identity case; maximum instances through offers/submission, beyond setup acceptance. |
| Determinism and presentation | G05/G06/G09; event-derived head/eye counts, source cancellation and tide summaries at participant knowledge; whole repository gate. |

## Qualification work still owed

The saved sweeps cover representative scenarios and Floor 1 preparation; they
do not qualify the requested joint level/weapon/armor/doctrine/company/body
matrix. Add and record boss-defeat-to-end duration, guard surrender/flee,
disabled-source attacks, rejected/no-op choices, legal-choice omission and
target-specific contribution/loot checks. Record actual perspective narration
examples alongside correctness assertions. The drake benchmark has no baseline
comparison; the large-party comparison alone does not meet the multi-source
baseline requirement. Future-floor compilation is not semantic conversion or
balance qualification.

## Checks from this pass

- Focused battle campaign: **32 passed, 0 failed**.
- The first `make ci` attempt exposed a new `a2-cards` test-build error:
  fields from battle `Gear` had been added to unrelated `life::Gear`.
  Removed those fields from `import_goods.rs` and restarted the gate.
- The wider build also exposed analysis fixtures that did not initialize the
  expanded injury and boss layouts. Updated the biography fixture to use
  `Wounding::fresh` and the climb fixture to retain the world's initial boss
  fields when constructing its fallen-boss state.
- Corrected the codex's generic “last enemy” last-blow definition to describe
  target-specific boss attribution, and replaced the obsolete dropped-gear
  paragraph in `STATUS.md` with the current behavior and remaining persistence gap.
- The completed `make ci` attempt **failed**: 106 individual tests across
  eight targets failed. Core battle/text passed 17/14 and battlelab passed
  all 174 tests, including its health wrapper. Float/container lints, all 30
  fast battle suites and layout passed. World seed 3 stopped at minute 200,177
  after 12,801 decisions in that minute (`world.rs:294`); this is an execution
  failure, not an established hash mismatch. The broader failures and this
  world failure have not all been classified against baseline.
- One subsequently corrected corpus assertion had assumed every carried weapon
  was already held. A belt-stowed blade now requires both its stowed mount and
  an available gripping holding mount, while preserving the required hand count.
  This matches the real nodachi draw contract. Its focused test passed (1/1);
  the full gate has not been rerun after that test-only correction.

The next implementation work should start with G01/G02, then G03/G04,
then source-aware events/claims and the missing lifecycle contracts. Completion
requires closing the mandatory rows with specific evidence; it must not be
inferred from an inventory's row count or a general health pass.
