# Current mutation failure triage

## `swapped-tie-break`

The mutant produces the expected semantic contrast, but the run does not qualify
as a detection because the clean baseline has one unrelated failing case.

The retained certificate at
`.work/evidence/closing-v4-mutations/world-time/swapped-tie-break.certificate.json`
records `detected: false`, detector `divergence:result`, and the exact expected
and observed failing set: `mt-ask-order`, `mt-restore-request`, and `mt-stale`.
Both clean and mutant builds succeeded. The retained mutant report shows those
three cases diverging at transition result on step 1; for example,
`mt-ask-order` has model pending count 0 and production pending count 2. This
confirms the named tie-break mutation is observable.

The retained clean report has one failure, `mt-guard-trips`. Its trace report
records that the production and model both return the `decision-guard`
integrity failure, with no divergence, but classifies the case as failed. The
clean runner exits 1 for this single case. The mutation runner therefore
rejects credit on the clean-prerequisite check, not because the named mutant
escaped detection. Do not change the generator, turn this panic into a
refusal, or weaken integrity-failure handling to force a pass; the clean
conformance prerequisite must be resolved within the existing frozen
contract/profile/input constraints.

Evidence:

- `.work/evidence/closing-v4-mutations/world-time/swapped-tie-break.log`
- `.work/evidence/closing-v4-mutations/world-time/scratch/swapped-tie-break.clean.json` (BLAKE3 `41d8be65f344fad98faa79b1950d72e04f6644c9013021545a735ecd24662e04`)
- `.work/evidence/closing-v4-mutations/world-time/scratch/swapped-tie-break.mutant.json` (BLAKE3 `fd36c8449150d282ab6d122ae40e02dc662ef8e93da326ae38298eaa489edb1e`)
- `.work/evidence/closing-v4-mutations/world-time/scratch/swapped-tie-break.clean.run.stdout`
- `.work/evidence/closing-v4-mutations/world-time/scratch/swapped-tie-break.mutant.run.stdout`

Status: uncredited mutation detection due to a failed clean prerequisite; no
in-scope semantic defect has been identified in the mutant detector itself.

## `ignored-stale-generation`

This is the same clean-prerequisite failure, not a detector miss. The
certificate records the expected and observed mutant failing set as exactly
`mt-stale`, but `detected: false` because the clean baseline again fails only
`mt-guard-trips` on the matched `decision-guard` integrity failure. The mutant
report has both that baseline case and the named `mt-stale` divergence, where
the transition result differs at step 7. Thus the stale-generation contrast
is observed; credit is rejected solely because the clean report exits 1.

Certificate-pinned evidence:

- `.work/evidence/closing-v4-mutations/world-time/ignored-stale-generation.certificate.json`
- `.work/evidence/closing-v4-mutations/world-time/scratch/ignored-stale-generation.clean.json` (BLAKE3 `41d8be65f344fad98faa79b1950d72e04f6644c9013021545a735ecd24662e04`)
- `.work/evidence/closing-v4-mutations/world-time/scratch/ignored-stale-generation.mutant.json` (BLAKE3 `9e8a8391fddf38fa97988791d07f60236317f7800a1c4b6c9245d6fda76640bc`)
- `.work/evidence/closing-v4-mutations/world-time/ignored-stale-generation.log`

## `lost-pending-input-on-restore`

The named mutation contrast is observed, but this run is uncredited because
the clean baseline again fails only `mt-guard-trips` on the matched
`decision-guard` integrity failure. The certificate's expected and observed
mutant failing sets are both exactly `mt-restore-request`; the mutant report
shows a step-2 `post` divergence, with the model retaining pending player 0
and production returning `pending: null`. This is a clean-prerequisite
failure, not a detector miss, build failure, or report-admission failure.

Certificate-pinned evidence:

- `.work/evidence/closing-v4-mutations/world-time/lost-pending-input-on-restore.certificate.json`
- `.work/evidence/closing-v4-mutations/world-time/scratch/lost-pending-input-on-restore.clean.json` (BLAKE3 `41d8be65f344fad98faa79b1950d72e04f6644c9013021545a735ecd24662e04`)
- `.work/evidence/closing-v4-mutations/world-time/scratch/lost-pending-input-on-restore.mutant.json` (BLAKE3 `fad27323d81573458dc9042607f26daa2a12165bfe557f7253dffb695e25447d`)
- `.work/evidence/closing-v4-mutations/world-time/lost-pending-input-on-restore.log`

## `guard-reset-by-yield`

The named mutation contrast is present, but detection is uncredited because
the clean baseline's only failure is again `mt-guard-trips`, a matched
`decision-guard` integrity failure. The certificate records exactly the
expected mutant failing case, `mt-guard-yield`; its report shows a step-1
`post` divergence in `decided` (model 100, production 0). This is solely a
clean-prerequisite failure, not a detector miss or build/admission failure.

Certificate-pinned evidence:

- `.work/evidence/closing-v4-mutations/world-time/guard-reset-by-yield.certificate.json`
- `.work/evidence/closing-v4-mutations/world-time/scratch/guard-reset-by-yield.clean.json` (BLAKE3 `41d8be65f344fad98faa79b1950d72e04f6644c9013021545a735ecd24662e04`)
- `.work/evidence/closing-v4-mutations/world-time/scratch/guard-reset-by-yield.mutant.json` (BLAKE3 `5c3e17b5609831755bdf35a19fb492b930dbb217e36b14c1a983ec7641d8d295`)
- `.work/evidence/closing-v4-mutations/world-time/guard-reset-by-yield.log`

## `released-projectile-overcancellation`

This run is neither a build failure nor a clean-prerequisite rejection. The
adapter built successfully, then aborted while admitting the mutant conform
report with `conform report has an incomplete case
f-projectile-outlives-its-source`; no mutation certificate or pinned per-ID
scratch reports were produced, so the result earns no detection credit.

The diagnostic working report present in the engine clone showed one step-11
`events` divergence: the model's encoded event list was nonempty and the
production event list was empty. The adapter constructs event-list divergence
values by joining encoded events, so an empty event list becomes `""`
(`verification/adapter/src/trace.rs`, `differing_fields`). But the mutation
report admission check rejects empty model/production divergence strings as
incomplete (`verification/adapter/src/mutation.rs`,
`actual_detector_report`). This is consistent with the exit error and suggests
the semantic difference was observed but rejected by a harness completeness
check; the mutable working report is not retained evidence, so this remains a
candidate diagnosis, not mutation credit. Preserve the run as an admission
failure pending a pinned report; do not treat it as a detector escape or a
clean-prerequisite failure.

Evidence available for this failure:

- `.work/evidence/closing-v4-mutations/battle/released-projectile-overcancellation.log`
- The log's final error is `a2-verification: conform report has an incomplete case f-projectile-outlives-its-source`.
- No `.certificate.json` or per-ID `scratch/released-projectile-overcancellation.*.json` exists in the battle evidence root.

V5 disposition: the report fix admits this case and the mutation is detected
with the exact expected case `f-projectile-outlives-its-source`, no clean
mismatches, and detector `divergence:events`. Pinned reports:

- `.work/evidence/closing-v5-mutations/projectile/released-projectile-overcancellation.certificate.json`
- `.work/evidence/closing-v5-mutations/projectile/scratch/released-projectile-overcancellation.clean.json` (BLAKE3 `74cb86edf4adc8e67d7859e8db4d67573b9e653c26ac4cb3d69aa60d7cf34421`)
- `.work/evidence/closing-v5-mutations/projectile/scratch/released-projectile-overcancellation.mutant.json` (BLAKE3 `bdf7984a2d6edaf6125641dbc3122dd8b4cae1d8532a67b64b5f3bc11496993d`)

Candidate in-scope harness issue: empty values can be valid for a semantic
field whose value is an empty collection. A future fix should preserve the
strict report completeness checks while representing that case distinctly
from an omitted field; this triage makes no source change.

## `repeated-eye-destruction`

This is another report-admission failure, not a build or clean-prerequisite
failure. The retained log ends after the adapter build succeeds with
`conform report has an incomplete case a21-eye-destroyed-twice`. No mutation
certificate or pinned per-ID scratch reports were produced. The mutable clone
report (diagnostic only) has a step-2 `events` divergence with an empty model
event list and a nonempty production list. Since `trace.rs` encodes an empty
event list as an empty string and the strict mutation parser rejects empty
divergence values, this is consistent with the same empty-collection report
admission issue identified above. It supplies no mutation credit and is not
evidence of a clean-baseline failure.

Evidence available for this failure:

- `.work/evidence/closing-v4-mutations/battle/repeated-eye-destruction.log`
- The log's final error is `a2-verification: conform report has an incomplete case a21-eye-destroyed-twice`.
- No `.certificate.json` or per-ID `scratch/repeated-eye-destruction.*.json` exists in the battle evidence root.

## `duplicate-boss-surge-or-reward`

This is a third confirmed occurrence of the same conform-report admission
failure. The retained log ends after a successful adapter build with
`conform report has an incomplete case
f-boss-struck-down-then-medical-death-again`; there is no certificate or
pinned per-ID scratch report. The mutable clone report (diagnostic only)
shows a step-8 `events` divergence with an empty model event list and a
nonempty production list containing `died`, `boss-defeated`, and
`tide-changed`. As above, the empty event collection is encoded as `""` and
then rejected as an incomplete divergence value. This does not establish a
clean-prerequisite failure and earns no mutation credit. Include this ID with
`released-projectile-overcancellation` and `repeated-eye-destruction` in the
V5 rerun list after the separately owned empty-collection report fix.

Evidence available for this failure:

- `.work/evidence/closing-v4-mutations/battle/duplicate-boss-surge-or-reward.log`
- The log's final error is `a2-verification: conform report has an incomplete case f-boss-struck-down-then-medical-death-again`.
- No `.certificate.json` or per-ID `scratch/duplicate-boss-surge-or-reward.*.json` exists in the battle evidence root.

V5 disposition: the report fix admits this case and the mutation is detected
with the exact expected case `f-boss-struck-down-then-medical-death-again`, no
clean mismatches, and detector `divergence:events`. Pinned reports:

- `.work/evidence/closing-v5-mutations/boss/duplicate-boss-surge-or-reward.certificate.json`
- `.work/evidence/closing-v5-mutations/boss/scratch/duplicate-boss-surge-or-reward.clean.json` (BLAKE3 `74cb86edf4adc8e67d7859e8db4d67573b9e653c26ac4cb3d69aa60d7cf34421`)
- `.work/evidence/closing-v5-mutations/boss/scratch/duplicate-boss-surge-or-reward.mutant.json` (BLAKE3 `4512f480aed4c0f53013e2f3c2b39f796421c8786d0bba5b33b02a8db2183d48`)

V5 reevaluated `repeated-eye-destruction` after the report fix. The two
expected cases (`a21-eye-destroyed-twice`, `destroy-twice`) now produce the
named event divergences, but the mutation remains uncredited: both clean and
mutant reports also fail the unrelated `body-parent-width-wraparound` case.
The clean mismatch is still model `dangling-parent` versus production
`unrepresentable-parent-id`; this is a clean-prerequisite failure, not a
report-admission problem. Pinned V5 reports:

- `.work/evidence/closing-v5-mutations/eye/repeated-eye-destruction.certificate.json`
- `.work/evidence/closing-v5-mutations/eye/scratch/repeated-eye-destruction.clean.json` (BLAKE3 `aaa6d85baafc6486e6a1f2d13622aba08b9169e3cbf64b693ebd9ea259bdaa81`)
- `.work/evidence/closing-v5-mutations/eye/scratch/repeated-eye-destruction.mutant.json` (BLAKE3 `645d507f79b60b9bcabb28c8d2d0261a6bd8b0f63b12f0b87e38c37d119e63e2`)

## `detached-tissue-bleed`

The mutation reaches a semantic verdict but is uncredited because the clean
baseline has one unrelated mismatch. The certificate records the exact
expected mutant cases (`a27-new-battle-from-carryover` and
`a27-severed-part-old-wound`) plus one extra failing case,
`body-parent-width-wraparound`; the clean run also fails that extra case.
Both named mutation cases diverge on `post` in the mutant report, so the
detached-tissue behavior was observed. The clean-prerequisite failure is an
initialization-result mismatch: the model refuses as `dangling-parent`, while
production refuses as `unrepresentable-parent-id`. This is not a detector
miss or a build/admission failure; no mutation credit is warranted until the
clean corpus prerequisite is resolved under its existing contract.

Certificate-pinned evidence:

- `.work/evidence/closing-v4-mutations/battle/detached-tissue-bleed.certificate.json`
- `.work/evidence/closing-v4-mutations/battle/scratch/detached-tissue-bleed.clean.json` (BLAKE3 `aaa6d85baafc6486e6a1f2d13622aba08b9169e3cbf64b693ebd9ea259bdaa81`)
- `.work/evidence/closing-v4-mutations/battle/scratch/detached-tissue-bleed.mutant.json` (BLAKE3 `e20b897cdd28a185d08129e49d4f0526cc4a3d1f2b2d42b71b99eadb3e430122`)
- `.work/evidence/closing-v4-mutations/battle/detached-tissue-bleed.log`
