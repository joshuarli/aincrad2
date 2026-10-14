# Closing recipe and information report review

Scope: `31765aea` and `04af5de6`, inspected at `04af5de6`.
Approve these bounded expectation/report-completeness corrections. No new P1/P2
finding is established in this slice. The pending mutation staging identity
investigation is outside this review.

## The two reader expectations match the existing decoding contract

The recipes change only their independent-reader expected class; operations,
contract IDs and Native expected classes are unchanged. Neither fix changes a
Lean declaration, fingerprint, production decoder, refusal class or decode limit.

`decode-limit-container-world` inserts 65,537 retired-ID entries. The production
limit is 65,536 items in any single container (`crates/release/src/lib.rs:30`),
shared with the Lean reader's `Decode.releaseLimits`. World decoding runs first
and propagates its limit error before cross-pack link checks
(`crates/release/src/loader.rs:231`; `Aincrad/Content/Release.lean:441`, `:578`).
`PackBodies.worldError` maps that error to `decodeLimitExceeded .world`, so the
correct expected class is `decode-limit-exceeded-world`. A later story-link
mismatch is not the first refusal for this recipe.

`pack-trailing-battle` appends one byte after the complete Battle body and rebinds
the surrounding artifact identities. Complete-buffer consumption remains
mandatory: production maps `TrailingBytes` to `TrailingPackData` for that role
(`loader.rs:224`), and `PackBodies.battleError` maps `.trailing` to
`.trailingPackData .battle`. Existing Lean reader controls explicitly require
that result for appended byte values 0, 128 and 255
(`verification/lean/ReleaseReaderTests.lean:329`). The expected class is therefore
`trailing-pack-data-battle`, not generic `pack-decode-battle`.

The unchanged release decode budget is 65,536 items per container, 2,000,000
aggregate items, 67,108,864 string/explicit-byte-buffer bytes and depth 128.
These are decode limits; encoded file-size limits remain distinct. The new
recipe regression pins both literal expectations, but does not itself execute
either reader. Actual release-corpus replay remains necessary.

## The information producer describes only its case-name lookup

`check_scenarios` now sets its expectation before either outcome branch and
reports `register unreadable` on filesystem/JSON-read failure. Existing statuses,
detectors, notes and known-case lookups remain unchanged (`ops/info.rs:2036`).
The expectation states that listed hidden/control case IDs resolve to known
information cases. It does not say those cases passed, that controls exist, or
that all required scenario rows are present.

For a readable register, unknown names still produce
`scenario-names-a-case-that-does-not-exist`; unreadable input still produces
`scenario-register-unreadable`. Neither becomes a passing row. The strict mutation
consumer continues to require the exact case census, nonempty expectation and
observation, and consistent status/detector pairs (`mutation.rs:1739`). The fix
completes the producer rather than loosening that reader.

The existing parser treats absent/nonarray `rows`, `hidden` and `controls` as
empty arrays. Thus empty or structurally malformed parsed registers can still
produce a vacuous pass with a row count. This known legacy limitation is outside
the patch; this review grants no general schema, nonempty-register, required-row
or control-presence validation credit. Nonstring listed IDs are still treated
as an empty name and checked against the known set. The new tests cover a known
pair, a missing name and an unreadable register, not universal parser validation.

Verification: code/spec/caller/test inspection, `jaq` parsing of the recipe file
and the two corrected rows, and `git diff --check`. No tests, build, native run,
suite, PostgreSQL run, full gate or performance measurement was invoked here.
The parent’s normal next-build checks and actual release, information and mutant
reruns remain pending; this approval grants no closing qualification.
