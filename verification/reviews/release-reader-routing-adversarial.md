# Story and Narration release routing review

Subject: routing checkpoint `ea9b280d`, combined with the approved corrected
Story and Narration readers on root baseline `b552614f`.
Verdict: the finite routing controls pass; exactly seven changed Release
statement closures are approved at the bounded scopes below. No new reader
correctness theorem or complete release qualification is established.

## Authority, precedence and budget boundary

The reference authority is actual `crates/release/src/loader.rs::decode_packs`
and `LoadedPacks::new`, read directly alongside the bounded pack entry points.
The native decoder visits World, Battle, Narration, Story, Codex, Telling in
that order using one DecodeBudget. Its macro checks an available four-byte
format number at bytes 4..8 before calling each non-World standalone decoder.
Thus a wrong format outranks wrong magic or subsequent header truncation for
Story and Narration. Standalone decoding remains magic-first.

Both new role helpers first call Pack.headerError, then decode the complete
typed body. Native Limit, TrailingBytes, Format, and remaining decode errors
map respectively to decode-limit-exceeded, trailing-pack-data,
unsupported-pack-format, and pack-decode with the targeted role suffix.
The model's invalidBudget result maps to pack-decode; it is a model-only
invalid supplied-state control, not a separate native error variant.

Native decoding finishes before runtime construction and pack-link checking.
The model likewise runs headerFault before crossFault and linkFault.
A complete Story/Narration body refusal consequently precedes link errors.
The later presentation checks and Story.program()/Program::build remain outside
the readers and this routing review.

The helpers accept supplied counters, but headerFault calls each body reader
with Decode.releaseLimits and an empty state. That is deliberately local
accounting, not the native shared six-pack budget. The source constants and
field correspondence were checked directly: container 65,536; aggregate items
2,000,000; aggregate string bytes 67,108,864; depth 128. Existing Decode
trace theorems do not connect the six actual traversals to this caller.

The selected loader, release limits, bounded wrapper, Story definition/loader,
and Narration pack/storylet source files are byte-identical between this review
tree and the primary checkout at this review. The corrected Lean Story,
Narration and Decode sources are unchanged by the routing checkpoint.

## Checks actually run

The new independent mapping harness applies the native format precheck and
error-class mapping to retained standalone native outputs, then compares the
new helpers on the exact same buffers, limits and prior successful counters:

- 151 existing Story controls: zero routing mismatches.
- 1,932 existing Narration controls: zero routing mismatches.
- 51 independent pure model controls: zero failures.
- Both approved standalone test files with the owner's twelve new routing
  guards: compile successfully.

The cached Story table is the earlier actual StoryPack::to_bytes/
from_bytes_bounded probe documented in story-reader-adversarial.md.
The Narration table comes from the approved standalone review's actual
NarrationPack::to_bytes/from_bytes_bounded probe. Its constructor, native
decoder calls, budget setup and error normalization were inspected, not a
copied Rust decoder. Its matched cache uses a2-battle-text
`1f477b0ff493c1ad`, a2-battle `4c459b25c9eee2f3`, and a2-base
`2746a6ca4a1fa040` under the dossier adapter's `target/verif/build`.
This task replays cached outcomes; it runs no new Rust probe or native build.
These 2,083 mappings reuse earlier finite input cases and add no raw-case,
typed-body, current-engine or native-release qualification credit.

The 51 controls include helper success; body EOF/trailing refusal; combined
magic/version and seven/eight-byte header precedence; exact and one-below
container, total, byte and depth limits; valid/invalid UTF-8; accumulated
counters; invalid active-depth state; and Battle-before-Narration,
Narration-before-Story, Story-before-Codex/Telling precedence. Earlier roles
are first shown accepted by the modeled header/body readers. The world fixture
uses the explicitly opaque nonempty-retired branch and the battle fixture is
the existing layout's minimal zero body; these are not native runtime-valid
release fixtures.

A deliberately mismatched Narration battle link is separately demonstrated.
Four additional checks within the 51 call afterPayloads itself with parsed
JSON documents and matching computed recipe, proving targeted body EOF and
trailing errors survive that caller before downstream checks. They are stage
witnesses, not successful inspect/load witnesses: their synthetic manifest and
calibration are not claimed as a valid release.

New scratch lives under primary `.work/tmp/review-release-routing`:
RouteMappings.lean and RoutingControls.lean hold the controls; story-mappings.txt,
narration-mappings.txt and model-controls.txt hold results. The cached inputs
remain in review-story-probe/rust-controls-expanded.txt and
review-narration/rust-controls.tsv. All are disposable. The two new committed
corpus recipes were inspected but no corpus runner or actual release was run.

The routing checkpoint's add/add test conflicts were resolved by preserving
current baseline tests and appending the exact owner routing guards/import.
No feature semantics, reader, registry or corpus recipe was authored here.

## Exact registered closure approval

All 38 main registered Release/Decode rows were independently printed and
compared against `b552614f`: seven Release changes, all 14 Decode and the
other 17 Release rows identical. The dedicated three-row registry is not the
authority for this comparison. Root `d584` has identical Release/Decode source
but an older recorded battle-order fingerprint; that stale registry value
must not be mistaken for another semantic change.

Each changed elaborated type and its affected definition closure was inspected.
The new helpers introduce additional early refusals; they do not alter retained
payload construction, canonical digests, descriptor equality, or the preceding
World/Battle branches. Fresh `leanchecker --fresh Aincrad.Content.Release`
exits 0. The existing audit executable with a scratch candidate containing all
38 actual fingerprints accepts, with no axioms outside propext,
Classical.choice and Quot.sound. No main or dedicated registry was edited.

Approval is for exactly these replacement fingerprints:

| Registered theorem | Approved replacement |
|---|---|
| `inspect_accepted` | `cacfc807ce8a5303dd7f35be4bfd670bf3a92b542c9927c7e6ce21591e92717b` |
| `inspect_uses_one_read` | `9cf8d3afc6e01005f99e053f8dde2e37d73d161f098f4e56f747bb123d0fc41e` |
| `load_ok_iff` | `1964d2fdb433d59a8d4f3b0e8ff790548d36d45f5b7aed8f0c9fd5dcd160893a` |
| `inspected_is_not_approved` | `c0bf8b068e5c4f10cb0c4666d00670803344fe3bb78b2d281dfc2b51462f7c84` |
| `load_requires_exact_compatibility` | `81b2593015a7948d9ed6debf922d068c81a87dfccb9a5af6769ff0e25ac31eaa` |
| `afterPayloads_ok` | `26697312f58b41b1efeed6887ce93ead5ccf42d8a3b57a2f9792bb2335f9ac45` |
| `headerFault_battle_decode_precedes_links` | `92f710e34f92ab16a17e05534038946543bc63ed3603e2604b589508961c1b04` |

afterPayloads_ok, inspect_accepted and inspect_uses_one_read remain conditional
modeled retained-document/frame/manifest/roster/archive associations.
load_ok_iff, inspected_is_not_approved and load_requires_exact_compatibility
remain modeled inspection plus exact descriptor equality and its consequences.
At this checkpoint, headerFault_battle_decode_precedes_links still established
the earlier Battle refusal under its accepted-World premises. The later World
full-body route below replaces that premise; this historical checkpoint does
not approve the current theorem contract or closure.

There is no new registered Story or Narration reader theorem. Finite parser
successes do not prove an accepted complete Snapshot exists, universal Rust
refinement, extraction of every field in all packs, Program construction,
full six-pack budget coupling, or shipped-release validity. Whole kernel,
whole corpus, actual release, production builds, PostgreSQL and performance
checks were neither requested nor run.

## Source-epoch follow-up

After upstream `c3940348` was integrated as parent `5c1b2577`, direct
`git diff 359dbe47 c3940348` checks find no changes to the selected native
loader, release limits, base decode/IDs, Story loader/model, Narration
pack/storylet, battle pack/IDs/record/state/tempo, battle-text tempo, content
definitions/Codex, or release presentation source files. Cached outcomes
therefore remain finite evidence for these unchanged selected wire sources;
this source comparison is not a new native execution or whole-engine check.

The only telling.rs difference removes `codex-rule-of-damage-to-it-also` from
REQUIRED_TEMPLATES. Its consumer is the later validate_telling presentation
check, not TellingPack serialization or bounded decoding. Native full-release
acceptance is thus a changed contract even though this wire reader is unchanged.
Five authored KDL files also change: biographies-fare, chronicle-fare,
references, sheets and ties. They change text/plural values and remove that
template. Newly compiled content bytes and their identity must not be assumed
equal to prior content; no current content/release fingerprint was computed.

Parent `5c1b2577` retains the pre-route Lean sources of `b552614f`.
The seven approvals above remain for the exact combined `ea9b280d` routing
subject, whose additions are still pending integration at that parent
checkpoint, not for a newly qualified release. No cached cases, native builds,
corpus, certificate, or kernel replay were rerun for this source-only follow-up.

## Battle full-body route follow-up

This section records the Battle-only checkpoint before the World full-body
route below; its then-current accepted-World premise is superseded there.

The current Release route checks `Pack.headerError .battle` before calling the
approved format-17 `BattlePackReader.read` with `Decode.releaseLimits` and an
empty budget. Its complete-body `.decode`, `.trailing`, and `.limit` errors map
to the Battle release refusal classes; invalid supplied budget state remains a
model-only `.packDecode` case. The projection is not runtime validation, and
the empty per-pack budget does not model the native shared six-pack budget.
`crossFault` still uses `Battle.read` to extract the selected semantic fields
after body parsing.

This changes the premise of `headerFault_battle_decode_precedes_links`: the
prior approval assumed `Battle.read ... = none`; the current theorem instead
assumes the full reader returns `.error .decode`, in addition to accepted World
and Battle headers and an accepted World body. The earlier closure fingerprint
`92f710e34f92ab16a17e05534038946543bc63ed3603e2604b589508961c1b04` therefore
does not approve this statement. The candidate replacement fingerprint is
`ad5edebe4df796c2b91c2acac498ad76105e85766579c8772d6a7b2fe369c983` (1,166
constants in its closure; only the three allowed axioms). Its changed premise
and complete closure require independent review. No registry fingerprint was
refreshed here, and this route does not establish release conformance, full
runtime validity, or shared-budget coupling.

The focused 24-row Release audit found seven additional affected closures;
these six post-payload, inspection and load closures depend on the changed
`headerFault`, and the unchanged cross-fault theorem's closure also moves. A scratch candidate audit
with exactly these eight replacements passes all 24 Release rows and the
allowed-axiom check. This records candidates for review, not registry approval.

| Theorem | Previous fingerprint | Candidate fingerprint |
|---|---|---|
| `afterPayloads_ok` | `26697312f58b41b1efeed6887ce93ead5ccf42d8a3b57a2f9792bb2335f9ac45` | `3253b772e12f83b7eb3def5fa3aeb1a052da688051dfabc9d04560b185d3eb24` |
| `inspect_accepted` | `cacfc807ce8a5303dd7f35be4bfd670bf3a92b542c9927c7e6ce21591e92717b` | `3445e29fdeb381cd30fa242a1ce02b7d15951d5ed4bab6e6be490f74bfe9a88b` |
| `inspect_uses_one_read` | `9cf8d3afc6e01005f99e053f8dde2e37d73d161f098f4e56f747bb123d0fc41e` | `332f74b9ef237c8f951f92eaeb285b61a18ffcf01713290978fddecb75393be1` |
| `load_ok_iff` | `1964d2fdb433d59a8d4f3b0e8ff790548d36d45f5b7aed8f0c9fd5dcd160893a` | `e6b9ac391608be2e9ada7453ce97438340a610ec1f0ac78efb6d27a7c842a5f5` |
| `inspected_is_not_approved` | `c0bf8b068e5c4f10cb0c4666d00670803344fe3bb78b2d281dfc2b51462f7c84` | `2728aaa82497826bca5d2d4108d953370f89681041373a64c7a97afe0fe13da8` |
| `load_requires_exact_compatibility` | `81b2593015a7948d9ed6debf922d068c81a87dfccb9a5af6769ff0e25ac31eaa` | `6ae27295264c7ebcf36963a1ea9db654485cdce8133ab354801485be679bc4df` |
| `crossFault_none_requires_battle_bridge` | `3f4e00362c06d35ce504ee73ec0bed50c2338b8b1234031a8d7a724179abfe94` | `1f03ebc817dace7ca6524d6302a0efe86bd7a6815a88fb13eedf00990a12eded` |
| `headerFault_battle_decode_precedes_links` | `92f710e34f92ab16a17e05534038946543bc63ed3603e2604b589508961c1b04` | `ad5edebe4df796c2b91c2acac498ad76105e85766579c8772d6a7b2fe369c983` |

## Independent Battle route acceptance

Subject: `d04ba073` combined with approved full Battle reader baseline
`1162d640`. The 38 main registered Release/Decode rows at that baseline are
unchanged from `1734ffeb` and `fcf7cc9a`; neither the secondary registry
nor the owner's 24-row printout is the comparison authority.

The new battlePackFault preserves the native non-World format-first release
precheck, then maps complete-body decode, limit and exact trailing refusals
before later roles or link checks. Native loader.rs and unframe_bounded were
inspected directly. crossFault still uses the selected semantic Battle.read
projection afterward. No native release was executed.

Independent scratch BattleRouting.lean consumes only 20 selected preexisting
native-cache rows, not the entire 1,343-case standalone suite. All 20 role-error
mappings pass, including exact/one-below limits, prior successful counters,
invalid UTF-8, enum/depth ordering and width overflow. It also compares the
complete returned projection and successful budget state for two actual writer
fixtures against their retained native serde_json projections:

- Empty default: 293 bytes, 263 items, zero text bytes.
- Populated: 925 bytes, 737 items, 68 text bytes.

Those complete projection comparisons pass. Both fixtures are accepted by
battlePackFault and integrated headerFault; each with one appended byte returns
trailing-pack-data-battle there. The 33 additional model controls all pass:
exact local bounds; accumulated counters; EOF; version/magic collisions; invalid
model budget state; earlier World refusal; and Battle refusal before later
Narration/Story errors. A downstream Narration link mismatch is independently
demonstrated behind bodies that headerFault accepts. The earlier World uses
the scoped opaque-retired branch, not a native runtime-valid fixture. Valid
full-body Battle decoding also makes no runtime-valid Battle claim.

The owner's eight original ReleaseReaderTests guards compile. They did not
include full-body success/trailing guards at this checkpoint; the independent
fixtures above cover that seam in this review's disposable controls. No reader
or test implementation was edited by this reviewer. A test ancestry conflict
was resolved by keeping the exact current baseline corrected Telling tests.

The public battle-order theorem has an intentionally breaking last premise:
partial Battle.read = none is replaced by full BattlePackReader.read with
releaseLimits and an empty state returning error decode. The other premises
and conclusion remain unchanged. A truncated complete default fixture satisfies
the new decode premise and gives pack-decode-battle at headerFault. The accepted
At this checkpoint, the accepted World premises still permitted opaque
reading. The theorem did not state limit/trailing cases universally or
establish native World validity. The current theorem's World premise is
replaced by the full-body route described below.

Exactly eight Release fingerprints move, with all 14 Decode and the other
16 Release fingerprints unchanged. Every changed elaborated statement and
affected definition was inspected; fresh leanchecker --fresh Content.Release
exits 0, and the scratch candidate audit accepts all 38 rows with no forbidden
axioms. These are the independently approved exact replacements:

| Registered theorem | Approved replacement |
|---|---|
| `inspect_accepted` | `3445e29fdeb381cd30fa242a1ce02b7d15951d5ed4bab6e6be490f74bfe9a88b` |
| `inspect_uses_one_read` | `332f74b9ef237c8f951f92eaeb285b61a18ffcf01713290978fddecb75393be1` |
| `load_ok_iff` | `e6b9ac391608be2e9ada7453ce97438340a610ec1f0ac78efb6d27a7c842a5f5` |
| `inspected_is_not_approved` | `2728aaa82497826bca5d2d4108d953370f89681041373a64c7a97afe0fe13da8` |
| `load_requires_exact_compatibility` | `6ae27295264c7ebcf36963a1ea9db654485cdce8133ab354801485be679bc4df` |
| `afterPayloads_ok` | `3253b772e12f83b7eb3def5fa3aeb1a052da688051dfabc9d04560b185d3eb24` |
| `crossFault_none_requires_battle_bridge` | `1f03ebc817dace7ca6524d6302a0efe86bd7a6815a88fb13eedf00990a12eded` |
| `headerFault_battle_decode_precedes_links` | `ad5edebe4df796c2b91c2acac498ad76105e85766579c8772d6a7b2fe369c983` |

The six after-payload/inspection/load statements keep their previously stated
conditional retained-byte and descriptor scopes. The battle-order statement
got the explicit bounded premise above at this checkpoint. The crossFault theorem still
requires the selected Battle view and crossFault = none to conclude its bridge
predicate is clear; it acquires no full-reader or universal runtime claim.

The otherwise unchanged crossFault closure movement was independently traced:
the old elaboration reused generated headerFault.match_3 for an Option
Battle.View match. Removing that partial route makes it use crossFault.match_5.
Dumped non-toolchain closure declarations become byte-identical after replacing
only that generated matcher name and sorting. Its predicate/type and closure
size of 456 constants are unchanged. The new fingerprint nevertheless received
fresh review; matcher naming is not additional semantic coverage.

Scratch results and closure diagnostics are under primary
.work/tmp/review-release-routing/battle. No registered theorem was added,
registry refreshed, native probe rebuilt, full standalone suite/corpus run, or
whole kernel checked. Complete six-pack shared budgeting, full World decoding,
runtime pack compatibility, Program construction and release qualification
remain outside this approval.

### Retained Battle route guards

Guard-only checkpoints `0e562a38` and `38c097b7` close the previously noted
committed-test seam. Their empty and populated literal buffers were independently
compared byte for byte with the retained actual native fixtures: exactly 293
and 925 bytes. Raw-reader positives assert the 263/0 and 737/68 budget outcomes
and selected decoded fields. Four integrated trailing guards refuse tails
0, 128, 255 and the three-byte control before malformed later Narration.

The final four positives require battlePackFault(empty/full) = none and
headerFault(withBattle(empty/full)) = pack-decode-narration. The latter witnesses
passage through accepted modeled World and complete Battle bodies to the next
missing role, not complete release acceptance. Unlike the raw-reader positives
alone, these guards reject an always-refusing wrapper; the paired trailing
guards reject an always-accepting wrapper.

The focused ReleaseReaderTests file compiles at both checkpoints. Release and
BattlePackReader source files are unchanged from `d04ba073`, so the exact
eight approvals above remain unchanged. No native cases, standalone suite,
kernel replay, 38-row audit or wider gate was repeated for this guard-only
follow-up; no reader, routing or registry was edited by this reviewer.

## World full-body route follow-up

This is an owner change awaiting independent review. `Release.worldPackFault`
now calls the frozen World85 reader before the selected layout graph checks.
It preserves native magic-before-frame-format order, maps complete-body decode,
limit and exact-end refusals, and checks embedded `meta.format` only after EOF;
the graph projection runs only after wire decoding succeeds. `headerFault` uses
the helper at the World slot with a fresh local `Decode.releaseLimits` budget.
That is not native shared six-pack accounting or full runtime validation.
`crossFault` and its selected `Body.read` extraction are unchanged.

The public theorem `headerFault_battle_decode_precedes_links` has a breaking
World premise replacement. The prior version required `Pack.headerError .world
(bytesOf .world) = none` and acceptance of the selected `Body.read` graph
projection (opaque was allowed). It now requires exactly
`worldPackFault (bytesOf .world) Decode.releaseLimits {} = none`; the Battle
header and full-reader `.error .decode` premises and conclusion are unchanged.
The earlier Battle-route candidate `ad5edebe4df796c2b91c2acac498ad76105e85766579c8772d6a7b2fe369c983`
does not approve this changed premise. The current candidate is
`afeb1664aad2dd5e922f6bc600c559a8dc014c403d4ddcb24a211cb3f97fa1e6`
(1,268 constants in its closure; only the three allowed axioms).

A scratch print of the 38 registered Release/Decode statements found seven
changed fingerprints. The six downstream statements depend on `headerFault`;
the selected `crossFault` closure remains unchanged. These are candidates only:

| Registered theorem | Previous fingerprint | Current candidate |
|---|---|---|
| `inspect_accepted` | `3445e29fdeb381cd30fa242a1ce02b7d15951d5ed4bab6e6be490f74bfe9a88b` | `a762ef7bbc6e8a69c7ec06275734ce3f7c4ea4ca2fbac393c2f5d385fd037f00` |
| `inspect_uses_one_read` | `332f74b9ef237c8f951f92eaeb285b61a18ffcf01713290978fddecb75393be1` | `6817b5120e5df6d333a94df1b3f81d26293d4dbe28237d24037248ac9bb99135` |
| `load_ok_iff` | `e6b9ac391608be2e9ada7453ce97438340a610ec1f0ac78efb6d27a7c842a5f5` | `e7aa89b74434345bebd4ce5e3b9fafd79037f8481fc295fc74a6f6fc986feefb` |
| `inspected_is_not_approved` | `2728aaa82497826bca5d2d4108d953370f89681041373a64c7a97afe0fe13da8` | `3cb99433437138f37a5c56d317865693ed54df10a65cba6ac2e6d469a1fb0399` |
| `load_requires_exact_compatibility` | `6ae27295264c7ebcf36963a1ea9db654485cdce8133ab354801485be679bc4df` | `d4ee14a4732a8fea1423b65788e5bf18f517d7e44d8b122b5e9f4d2e1c085874` |
| `afterPayloads_ok` | `3253b772e12f83b7eb3def5fa3aeb1a052da688051dfabc9d04560b185d3eb24` | `e9a7807e4660c3b2fa1b74d0c0eacca2e25f809b1b8e544e88bbd623795af79f` |
| `headerFault_battle_decode_precedes_links` | `ad5edebe4df796c2b91c2acac498ad76105e85766579c8772d6a7b2fe369c983` | `afeb1664aad2dd5e922f6bc600c559a8dc014c403d4ddcb24a211cb3f97fa1e6` |

The focused guards use exact retained World85 writer frames of 872 and 1,033
bytes. Both succeed under local limits with final budgets 828 items/4 string
bytes and 915/94, respectively; exact and one-below local budget guards,
bad-magic/format order, EOF/trailing/embedded-format precedence, truncation,
and World-before-Battle routing are covered. `Release.lean` and
`ReleaseReaderTests.lean` build; the candidate print has no forbidden axioms.
No registry was refreshed, and no native mutation, release, corpus, full
kernel, PostgreSQL, or performance check was run. The changed premise and all
seven closures require independent review before any registry update.

## Independent World route acceptance

Subject: `67fc4a23`, compared with the actual main 38-row Release/Decode
registry at `15962e0a` (identical scoped rows at `9d6b9f76`).
No prior fingerprint approval substitutes for review of the new premise.

The native World path was read directly: release decode_packs does not apply
its other-role version precheck to World. Content::from_bytes_bounded checks
magic, frame version, bounded full-body deserialization, exact EOF, embedded
meta.format, then its much wider runtime validation. The new helper follows
the first three phases before retaining the selected Body.graphFault check.
Its role/error mappings were inspected individually. Invalid model initial
state remains pack-decode-world, not an invented native error variant.

The original minimal routing test uses the retained cached
bad-magic-and-format.pack, whose native owner result is NotAPack. Before this
checkpoint, headerFault returned unsupported-pack-format-world and the test
exited 1. The exact unchanged input now returns pack-decode-world and exits 0.
Both outputs are retained separately in the world review scratch.

The complete World reader is unchanged from the approved standalone subject.
Only 22 selected preexisting cache outcomes were mapped through the new helper,
with zero mismatches; the native 58-case suite was not rerun. These are cached
phase-1–3 outcomes, not full native runtime acceptance. They include complete
empty/populated bodies, all local-limit classes, successful prior counters,
malformed UTF-8/enum/count precedence, bad magic/version, embedded format,
EOF/trailing order and the complete retired-body control. They add no raw
native-case or whole-value projection credit to the earlier 58-case review.

The two owner literals were independently byte-compared with those cache files:
872-byte empty, 1,033-byte populated. Their prior native accounting is 828/4
and 915/94 items/string bytes. The whole modified ReleaseReaderTests file
passes, as do the existing Story, Narration and corrected Telling focused tests.
The latter did not require fixture edits. Original target-role assertions in
ReleaseReaderTests remain intact; its obsolete nine-byte World prefix is
replaced by the complete verified empty frame.

32 additional pure-model controls pass. A nonempty one-location/one-edge
graph is spliced into the verified complete empty wire body, using the actual
Rust record field order. The splice is checked against the empty graph's two
encoded zero counts. The full reader accepts that complete wire value and the
selected graph predicate and helper accept it. Five minimally changed graphs
remain wire-valid but are refused by the selected invariant checks:

- Non-dense location ID.
- Non-dense edge ID.
- Source endpoint outside the location table.
- Destination endpoint outside the location table.
- Reversed level range.

Each independently checks full wire success, its specific Body.graphFault
token and invalid-runtime-content-world mapping. A valid complete graph permits
a subsequent Battle decode error; graph faults, World trailing data and
malformed World bodies precede that later refusal. Trailing data, embedded
format mismatch and EOF also precede graph runtime checking in the tested
combinations. These synthetic graph controls were not run through native phase
4 and confer no native runtime qualification.

The old nine-byte nonempty-retired prefix still makes Body.read opaque, but
the new helper refuses its incomplete full wire body. A complete retired body
can still leave only the selected semantic graph opaque after full decoding
succeeds. That is no fallback from a full-reader refusal and no claim that its
retired references satisfy native integrity checks.

The breaking battle-order premise is now exactly
worldPackFault(worldBytes, releaseLimits, emptyState) = none. Its Battle header
and full-reader decode-error premises and its conclusion are unchanged. The
empty complete World control satisfies that helper premise, and the retained
Battle failure is reached. The statement covers this modeled route condition,
not native full World validation or all World semantic invariants.

All 38 registered rows were independently printed and compared: exactly seven
Release closures change, all 14 Decode and the other 17 Release rows remain
identical, including crossFault_none_requires_battle_bridge. Every changed
elaborated type and affected definition was inspected. Fresh
leanchecker --fresh Aincrad.Content.Release exits 0; a scratch candidate audit
accepts all 38 with no forbidden axioms. Independently approved replacements:

| Registered theorem | Approved replacement |
|---|---|
| `inspect_accepted` | `a762ef7bbc6e8a69c7ec06275734ce3f7c4ea4ca2fbac393c2f5d385fd037f00` |
| `inspect_uses_one_read` | `6817b5120e5df6d333a94df1b3f81d26293d4dbe28237d24037248ac9bb99135` |
| `load_ok_iff` | `e7aa89b74434345bebd4ce5e3b9fafd79037f8481fc295fc74a6f6fc986feefb` |
| `inspected_is_not_approved` | `3cb99433437138f37a5c56d317865693ed54df10a65cba6ac2e6d469a1fb0399` |
| `load_requires_exact_compatibility` | `d4ee14a4732a8fea1423b65788e5bf18f517d7e44d8b122b5e9f4d2e1c085874` |
| `afterPayloads_ok` | `e9a7807e4660c3b2fa1b74d0c0eacca2e25f809b1b8e544e88bbd623795af79f` |
| `headerFault_battle_decode_precedes_links` | `afeb1664aad2dd5e922f6bc600c559a8dc014c403d4ddcb24a211cb3f97fa1e6` |

The six downstream statements retain their conditional modeled retention,
roster/archive/document and descriptor-equality consequences. The battle-order
statement is approved only with the explicit new World helper premise above
(1,268 constants). No new reader theorem, registry change, whole-engine audit,
shared six-pack accounting or release qualification is established.

An integration gap remains in the unchanged corpus recipe pack-trailing-world:
its reader expectation still says pack-link-mismatch-story instead of the
new trailing-pack-data-world. This is a stale expected outcome, not an observed
reader defect; the coordinator was notified. No corpus recipe was edited or
corpus runner executed by this reviewer.

Source/controls/results and the scratch 38-row candidate are under primary
.work/tmp/review-release-routing/world. No native probe/build, 58-case replay,
actual release, full kernel, PostgreSQL, performance gate or certificate ran.
Native phase-4 validation, runtime-reference resolution, and actual shared
six-pack budgets remain explicitly unqualified.

## Coupled staged admission: independent final review

Subjects: initial `09593d2f`, corrected `024048e2`; exact main baseline
`69db8ffb` and its `56073800` scoped registry approvals. Verdict: the initial
stage invariant was false; the corrected proof-carrying stage and coupled model
route pass the scoped checks below. Seven replacement fingerprints are approved
only for that corrected subject.

### Found and corrected stage forgery

The initial WorldStage made its constructor and both storage fields private,
but an external module could construct unchecked storage using ordinary Lean
tactics, with no axioms, sorry or private qualified names:

```lean
def forgedStage : PackBodies.WorldStage := by
  constructor
  · exact ByteArray.empty
  · exact { content := .record "Content" [], budget := {} }
```

It compiled and ran; sourceBytes was empty and the retained budget zero.
Named structure-update syntax was rejected by constructor privacy, so checking
only that syntax would have missed the defect. HeaderFault internally obtained
a genuine stage and was not itself shown to accept this forged input; the
public readRemaining interface could receive it. The minimal reproduction was
reported before the owner changed any source.

Correction `024048e2` stores the original limits and initial state and the
proof WorldPackReader.read(source, limits, initial) = ok(decoded), alongside
the source and view. Privacy is now ergonomics, not the claimed invariant.
The external constructor probe supplies every data field with named tactic
cases, including the actual limits/initial and unchecked zero-budget view.
It fails specifically at the decoder-success proof, not because a new field
was omitted: read(empty, releaseLimits, emptyState) cannot equal ok(unchecked).

Genuine readWorld results retain the exact source, entire decoded World value
and cumulative budget. Updating a returned view copy does not alter the
stage's stored counters. A retained pure example in PackBodiesTests proves
every stage's source is nonempty using its decoder witness. Its decomposition
does not name or count the storage fields. Removing only the witness field
and assignment in a scratch mutation makes that unchanged example fail with
the logical unsolved goal False, not a changed field-pattern error. This test
is outside the accepted declaration closure and adds no public proof API or
registered theorem.

### Coupled policy, meaningful reds and scope

Source inspection confirms Release.headerFault calls readWorld once, applies
worldGraphFault immediately to the retained original source, then calls
readRemaining only on that accepted stage. The remaining chain uses the exact
World, Battle, Narration, Story and Codex output budgets in order, never fresh
states or fallbacks. Individual local helper names delegate normalization to
PackBodies; the public route now requires explicit limits and initial state.
The coupled caller passes the same limits throughout. The standalone staged
API also accepts explicit continuation limits; this review does not claim its
type forces every external caller to use the original configuration.

World stays magic-first. All five later headers remain format-first. A
non-dense but wire-valid World graph wins before later Battle EOF, trailing
data or pooled-limit failure; a valid graph permits the later limit refusal.
Unknown Telling Frame at tight depth 4 remains pack-decode-telling behind
complete earlier bodies. No World phase-four, runtime pack compatibility,
fingerprint-link or Story Program construction obligation was discharged.

The independent six-fixture controls have exact cumulative totals
828 → 1,091 → 1,777 → 1,793 → 1,801 → 1,806 and string totals
4 → 4 → 393 → 393 → 393 → 393. Each pack fits alone at both limiting
configurations. Exact pooled limits 1,806/393 accept; total 1,805 refuses Telling
and strings 392 refuses Narration. All 23 independent staged controls pass,
including exact stage preservation, graph precedence and header/Frame order.

For genuine earlier-policy reds, the original main local loop was mechanically
extracted and only parameterized by limits, replacing its hardcoded release
limits while retaining every fresh empty state and its actual old helpers.
Under those same small limits and unchanged fixtures, both pooled assertions
fail because the old policy returns none. This is explicitly a faithful
low-bound instantiation of the old local policy, not a claim that the unmodified
old public headerFault accepted custom limits. Default-bound multi-million-item
or 64-MiB release exhaustion was not tested.

A separate exact counter-reset mutation of the current five-reader chain
changes only the five incoming budgets to empty states, preserving World
decoding and immediate graph ordering. The same controls return five failures,
including both pooled Release checks and both continuation checks.
The retained owner guards already assert both aggregate Release refusals and
that all six bodies fit alone; no duplicate fixture suite was added.

PackBodiesTests and ReleaseReaderTests pass. The six individual reader sources
are unchanged by this integration. Their cached wire/fixture evidence remains
historically source-scoped; no current native loader or rebuilt native CLI
was invoked, and no fresh native engine/release qualification is inferred.

### Exact final closure approval

All 38 main registered Release/Decode statements were independently printed
against `69db8ffb`: exactly seven Release changes, all other 31 identical,
including all 14 Decode rows and the crossFault theorem. Each changed type,
stage invariant and transitive definition closure was inspected. The six
downstream statements keep their conditional modeled retention, document/
archive, roster and descriptor consequences under the new admission policy.

The battle-order theorem now requires an actual readWorld success equation,
clear selected graph check, accepted Battle header, and BattleReader decode
error using that stage's exact budget. This is a genuine staged conditional
claim; it is not weakened to assume the conclusion or silently reset counters.
It does not universally state every limit/trailing outcome or native runtime
World validity. Its corrected closure contains 1,291 constants.

The first fresh Release replay hit the command's 60-second deadline and is
not a pass. The narrowly scoped retry with a larger deadline exits 0.
The scratch 38-row candidate audit accepts with no axioms outside propext,
Classical.choice and Quot.sound. Exact approved replacements after the
witness correction:

| Registered theorem | Approved replacement |
|---|---|
| `inspect_accepted` | `195493ced0bf8486d6ff94ed92dbf1abf20c4300af5c6ff5fe0a5c76e1d0c60a` |
| `inspect_uses_one_read` | `0d20e1a72797e811aac784e53ba4255d98a153c3f5b045a0d38f28bdb676170d` |
| `load_ok_iff` | `8850d95494f9a5828a7b16012bf13a8c66b1990380a140dd5864784578bb6087` |
| `inspected_is_not_approved` | `ab8bcb9bcc172e91ad1c438b07d7232a6e93e8af9d77b5ca7da69ad693250e47` |
| `load_requires_exact_compatibility` | `1ba876d09dd0408abc11510b456ffde881f0394210c5f85ade121457401e4496` |
| `afterPayloads_ok` | `d1cadf51f3ee2a7787016af8e550e99b29b65bef44de2e6d47f8f8111d24ab4e` |
| `headerFault_battle_decode_precedes_links` | `920ad20fa8100cff81ad91704e420a7171d1f3a07dbf6c955aaa839e0eb6c485` |

Original forgery output, completed failed witness attempt, old-policy reds,
counter-reset reds, corrected controls, witness-removal red, scoped audit and
kernel retry remain under primary .work/tmp/review-release-routing/staged.
No producer, reader, registry or native code was edited by this reviewer;
only this review and the approved retained pure test were authored.
No Native Cargo/full suite, current release admission, full kernel, R8/whole-loader
qualification, PostgreSQL or performance check was run. This establishes
finite coupled model behavior, not universal Rust refinement or a qualified
native six-pack release.
