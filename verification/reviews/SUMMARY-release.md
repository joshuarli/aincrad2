# Review summary: release (REL-01, REL-04 to REL-09), re-review of 2026-10-13

Re-review after the owning lane corrected the statements the first review found weak. Statements were
re-elaborated; `release-corpus` was re-run at the reviewed commit (108 recipes, 0 wrong; conformance 97 cases
pass).

| Contract | First review | Re-review | Earlier findings addressed / partly / not |
|---|---|---|---|
| REL-01 | not reviewed | weaker-than-the-contract (an honest slice with two overclaims) | n/a |
| REL-04 | says-the-contract | says-the-contract | 2 / 0 / 2 |
| REL-05 | weaker | weaker (the register is now honest: `model-proof: inconclusive`) | 3 / 1 / 0 |
| REL-06 | says-the-contract | says-the-contract | untouched by the lane |
| REL-07 | says-the-contract | says-the-contract | untouched by the lane |
| REL-08 | weaker | weaker (improved) | 0 / 1 / 1 |
| REL-09 | weaker | says-the-contract (model level) | 2 / 0 / 1 |

Verified fixed: `-0` is refused by `Json.parse` (recipe `json-negative-zero` passes on both sides); variant
depth 126 accepted and 127 refused, matching the real `bounded` decoder; the REL-04 loader recipe
`decode-limit-container-world` returns `decode-limit-exceeded-world` in production; REL-09 models `load` and
`inspected_is_not_approved`; the REL-05 register is narrowed to what is proved.

Remaining serious findings:
1. REL-08 does not pin the manifest to its bytes: `inspect_uses_one_read` never says `a.manifest` is the parse
   of `a.manifestBytes`; an arbitrary engine requirement or empty manifest bytes still satisfy its conclusion,
   and the register's gap text claims the execution leg is covered.
2. No accepted snapshot exists in Lean, so every `inspect` hypothesis is oracle-only (`inspect_accepted`,
   REL-08, REL-09 `inspected_is_not_approved`, the REL-01 wiring). `minimal_release_instance` is three unrelated
   validator witnesses over values its own model refuses; nothing connects `inspect` acceptance to
   `graphFault g = none`.
3. REL-04's shared budget is model-proof only: no loader recipe splits a total over 2,000,000 across packs, no
   weakened variant or mutation builds a budget per pack; `decode-limit-container-world` is production-only (the
   reader answers `pack-link-mismatch-story`); "before construction" has no formal event.
Also: a stale "abstract function (`Aincrad.Content.Hash`)" sentence remains in REL-04, 05, 07, 08, 11, 12 and
`Blake3.lean` cites a non-existent `Hash.CollisionResistant`; the reader accepts an unknown `profile.controls`
key that production refuses and no recipe records that divergence.

Not checked by the reviewer: REL-02, 03, 10, 11, 12; whether the 65,537-element world recipe trips the
container limit rather than the total (argued from arithmetic only).
