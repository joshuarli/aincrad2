# Review subject export

The adapter's `checks::review_subjects(root)` function returns the current subject for
each contract whose `model-proof` or `instance-proof` status is `pass`. Subjects are
sorted by contract ID. The JSON report has schema
`a2-verification-review-subjects/1`:

```json
{
  "schema": "a2-verification-review-subjects/1",
  "subjects": [
    {
      "contract": "FND-01",
      "reviewer": "independent-reviewer",
      "subject": {
        "statement_blake3": "…",
        "profile_id": "reference-v1",
        "profile_blake3": "…",
        "formal": [
          {
            "theorem": "Aincrad.Semantics.example",
            "registry_fingerprint": "…"
          }
        ],
        "claim_blake3": "…"
      }
    }
  ]
}
```

`reviewer` is the nullable declaration copied from the contract register. The subject
uses the same `review_subject` computation as strict review-certificate validation:
the current statement digest, profile ID and profile-tree digest, registered theorem
fingerprints, and digest of the reviewed claim fields. The CLI entry point is
`a2-verification contracts subjects --root ROOT [--report FILE]`.

The export is read-only and records identity inputs for an independent reviewer. It
computes hashes from current files on demand, but does not authenticate a subject or
reviewer, persist refreshed hashes, run or validate Lean proofs, check kernel freshness
or registry policy, read review documents, approve a review, write a certificate, or
report passing status. Consumers still require the fresh kernel and registry gate and
an independent review of the actual complete claim. Reviewing only a slice does not
approve a larger claim.

Inputs must be a trusted, frozen tree whose parents, paths and bytes remain stable
throughout the export. Separate reads are not an atomic snapshot or a path-confinement
boundary; the registry loader follows its supplied path normally. "Current" means
the observed identity inputs, not proof that the registry matches current elaborated
source. The separate fresh proof gate supplies that check. The CLI prints the complete
JSON report to stdout, and creates the optional report file without overwriting an
existing file. A refused export prints no partial subject list or report file.

Malformed contract registers, duplicate contract IDs, unknown semantic profiles,
unregistered formal theorem names, and model or instance proof passes without
statements fail the export; no partial subject list is returned. Changes to the
statement, profile tree, theorem registry, or reviewed claim fields change the
corresponding exported subject when the export is run again.
