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
