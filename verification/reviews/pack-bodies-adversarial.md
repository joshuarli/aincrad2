# Six pack body readers: independent cumulative-budget review

Implementation reviewed: `4aa4a7624441560e0438de4fc648c654a0383d0e`,
`Aincrad.Content.PackBodies.read`. Final retained tests reviewed:
`70d3e1087fbf29b0d5799c069b9c497180e290bc`, `PackBodiesTests.lean`.
Decision: approved for this pure combined-body contract. The implementation
module is unchanged between these two pins.

This review concerns one ordered pure body read, not release admission. The six
existing complete readers consume World85, Battle17, Narration16, Story9,
Codex4 and Telling5. The combined reader returns all six decoded views and the
last view's accumulated budget. It does not model World runtime reconstruction
and validation, battle runtime validation, cross-pack links, story program
construction, filesystem admission, or the release reader's integration.

## Finding and regression strength

No implementation defect was found in the reviewed combined reader. One
retained-test gap was reproduced: changing the final return to replace
`world.content` with `.text "discarded"` left every original owner guard green.
The original positive guard checked only budgets. The final retained tests now
compare every payload projection with its fresh-reader result and every budget
with its separately accumulated-reader result. Story, Codex and Telling use
distinct nonzero header fingerprints in that guard.

The same actual mutated module was then checked with the final test file, rather
than relying on the new sensitivity helper alone. It compiled and the new
returned-payload guard evaluated false at line 292, with exit status 1. The
unmutated test file passed with exit status 0 at `07ef9c35`. The final
`70d3e108` follow-up leaves this payload guard unchanged and also passed. This
closes the finding.

A separate reset mutation changed only the Telling call's initial budget from
`codex.budget` to `{}`. The retained exact-prefix, 1805-total rejection and
11-item/13-byte prior-prefix guards failed by evaluated false assertions. The
mutated module compiled successfully; the failure was not a build failure.

Independent positive controls compared all six returned decoded payloads with
their fresh-reader results, including the three world fingerprints. Battle
comparison required an existing canonical encoding and equality of its complete
encoding; absent encodings could not count as equal. Those controls passed on
the reviewed implementation.

## Native authority and bounded controls

The authority is `crates/release/src/loader.rs::decode_packs` for role order and
release error categories, each payload owner's codec for framing, and
`crates/base/src/decode.rs` for exact shared accounting. Native release decoding
starts with World, then Battle, Narration, Story, Codex and Telling. World checks
magic before format; the other five roles first check the release format bytes.
The combined reader follows that order and threads each preceding view's exact
`Decode.St`; it neither reconstructs nor resets counters between calls.

A small independent Rust probe decoded the six retained owner buffers using
actual `Content`, `BattlePack`, `NarrationPack`, `ProgramDef`, `Lore` and `Words`
types and one actual `DecodeBudget`. It used raw Postcard bodies at offsets 8
for World/Battle/Narration and 40 for Story/Codex/Telling. Header fingerprints
were not charged as body items or strings.

| Completed role | Total items | String bytes |
| --- | ---: | ---: |
| World | 828 | 4 |
| Battle | 1091 | 4 |
| Narration | 1777 | 393 |
| Story | 1793 | 393 |
| Codex | 1801 | 393 |
| Telling | 1806 | 393 |

The native exact aggregate bound 1806/393 accepted. Total bound 1805 failed
first in Telling; string bound 392 failed first in Narration. Each of the six
bodies accepted independently under a fresh 1805/392 budget. Separate total
bounds at each completed prefix failed in the following role. A real prefix
decode charged 11 items and 13 string bytes before the six bodies, and final
usage was exactly 1817/406, with each intervening prefix also checked.

These controls used container limit 1000 and depth limit 20, below the aggregate
item total, and accepted with local container/depth accounting restored between
roots. The Lean controls produced the same accumulated counts and first failing
role. The actual World owner's bounded entry point also accepted its fixture;
that observation is not complete release acceptance.

Compilation used `kache rustc` with the existing matched dossier cache family:
base `2746a6ca4a1fa040`, content `0e54a62b1add6aa0`, battle
`4c459b25c9eee2f3`, battle-text `1f477b0ff493c1ad`, story
`0f534ec77a9a6fb2`, Postcard `6dedba8966a32183` and Serde
`7c380f0912146205`. Each direct dependency used its matched `.rlib` and full
`.rmeta`, and dependency search paths stayed in that one existing family.
Comparing the cache worktree sources with the reviewed pin found only a prose
helper, combat source-loss behavior/tests and a required-template-name removal;
none changes the selected wire types, codec paths or bounded accounting.
This transfers only the selected codec contract, not current engine identity.

## Focused verification and remaining limits

`lake env lean PackBodiesTests.lean` passed at the implementation pin.
The same focused command passed at test follow-up `07ef9c35` and final test
pin `70d3e108`. Its retained
controls compare all five non-World combined-reader error categories with the
existing Release routes for empty/truncated frames, bad magic, simultaneous bad
magic/format, and trailing data. Separate low-total and invalid-prior guards
exercise the four public local helpers. The final follow-up removes the copied
test-only Codex mapping from those custom-limit/prior comparisons; Codex still
participates in all five actual `headerFault` mutation cases. No production API
was widened for tests. Those checks guard drift at the tested categories; they
do not establish shared-budget Release integration.
Scratch `Adversarial.lean` also passed: complete returned payload retention,
every role's first total crossing, ignored JSON roles, every role's empty-body
decode error, all five non-World magic/format collisions, late-role trailing
errors, and earlier limit/EOF/format errors preceding later faults. Owner guards
covered nonempty supplied counters, invalid initial depth/container state,
out-of-range initial total/string counters, World magic-first behavior and
World embedded-format mapping.

Scratch mutation modules and the bounded native probe live only under the
primary repository's ignored `.work/tmp/review-pack-budget`. No production
code, dependencies, registries or existing reader tests were edited by this
review. No Cargo build, native suite, full Lean package/proof gate, release
build, performance gate or full corpus was run.

This is bounded development evidence for the new pure combined-body boundary.
It does not close REL-04 or R-F16's release integration gap, produce a review
certificate, establish universal six-codec conformance, or qualify a release.
