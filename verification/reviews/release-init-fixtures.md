# A39 release initialization fixture inputs

Status: authored inputs; source-checked only. The named Native adapter and Lean oracle
have not been run on these retained paths. No release artifact or execution evidence is
included here.

## Pair

`verification/corpus/paired/a39-release-init-extra-payload.json` names the two actual
Init IDs in `verification/corpus/matrix/release-init/a39-extra-payload.jsonl`. Both
requests use wire v2, profile `reference-v1`, domain `release`, and params schema
`release.params/1`. Their only semantic request difference is `/params/release`:
`release/a39-extra-payload` versus `release/a39-control`.

The expected case refusal is source-checked independently on both readers. Rust's
`a2_release::loader::check_roster` rejects an unrecognized root entry as
`ReleaseError::UnexpectedPayload`; the adapter maps that variant to
`unexpected-payload`. Lean's `Aincrad.Content.Release.checkRoster` rejects an unrecognized
listed name as `.unexpectedPayload`, whose wire token is also `unexpected-payload`.
Both checks run before parsing the manifest or payloads. The control's expected Applied
class follows from using the exact unmodified nominated release; it still needs an
actual Native and oracle run to establish that the nominated release is accepted by
both.

## Retained fixture construction

After selecting a fresh nominated `reference-v1` release, build it once at
`$A2_EVIDENCE_ROOT/release/a39-control`. Copy that directory's ordinary immediate
files byte-for-byte to `$A2_EVIDENCE_ROOT/release/a39-extra-payload`, then add one
ordinary file named `a39-extra.payload` with bytes `A39\n` (hex `4133390a`). Keep the
control directory untouched. Set the matrix request's explicit evidence root to the
private retained root containing these relative paths. The producer captures these
already-materialized directories; it must not inspect and reconstruct them as part of
the pair.

The existing release-corpus recipe operation expresses the sole case change exactly as
`{"op":"add","file":"a39-extra.payload","hex":"4133390a"}` when applied to a
private copy of the nominated release. This records a reproducible transformation; the
matrix pair itself selects only the two retained fixture references and does not invoke
the recipe runner.

This regular-file roster case does not cover links or directories, and the A38 zero-size
sequence accounting obligation remains separate. It is not an R8 pass, execution
qualification, closing-subject result, nomination, or runtime admission.
