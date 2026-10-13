# Independent review of the current REL formal claims

Reviewer: Codex formal review lane `/root/formal_release`.

This is a fresh review of the current public contract fields and the `reference-v1`
release profile. The candidates are REL-02, REL-04, REL-06, REL-07, REL-08,
REL-09 and REL-12, selected because their model-proof or instance-proof field
claims pass. The decision below concerns each whole current public claim, with
its published assumptions and gaps. A valid smaller theorem or finite instance
does not approve a larger claim.

I read D123 and the campaign's frozen-statement rule, R9 and R10, and inspected
every listed formal declaration's elaborated type using the accepted frozen
Lean artifact. There were 56 listed occurrences, including repeated names.
I read the transitive project definitions: Release, Schema, Json, Canon,
Decode, Pack, Blake3, Body, Battle, Ty, Layout, PackBodies and all six complete
body readers. Pinned Lean/core-library definitions remain the stated toolchain
trust boundary. I did not consult prior reviews, author notes, implementation
evidence, NativeRust, historical reports, or other reviewers' conclusions.

| Candidate | Whole-claim verdict | Certificate eligibility |
|---|---|---|
| REL-02 | Rejected: unsupported compatibility clauses | None |
| REL-04 | Approved in its explicit abstract accounting domain | Exact current subject |
| REL-06 | Approved in its restricted, duplicate-free JSON value domain, modulo member order | Exact current subject |
| REL-07 | Approved for the snapshot loader's roster and retained-payload bindings under the published filesystem assumptions | Exact current subject |
| REL-08 | Rejected: runtime execution is absent | None |
| REL-09 | Rejected: the content-fingerprint clause does not match the current profile for accepted noncanonical pack encodings | None |
| REL-12 | Rejected: checker/certificate records and their identity binding are absent | None |

These approvals do not qualify Rust execution, a current release, or the full
reference profile. No source, theorem, contract, assumption, profile or primary
registry was changed by this review. Exact-subject certificates must use the
coordinator's exporter-supplied ReviewSubject without reconstruction or reuse.

## REL-02

`planFault_none` establishes body length, capacity totals, selected tag/tissue
bounds, positive integrity, bounded parent references, root reachability and
species-body bounds. Its formal conclusion does not establish a source/target
contract, ability/effect compatibility, material compatibility, or a survival
rule. `Part.survival` is only an optional tag index in `partOk`; it has no
survival semantics. `bossBridgeOk` checks species/sentinel, doctrine/status/
equipment/tag indices and phase order, including first threshold 1000 and the
rules for additions. It does not relate these records to world-side bosses,
patterns, drops or carried weapons.

The showcase plan and Illfang bridge are inhabited, nontrivial closed values:
seven parts with two head branches and matching totals, and three descending
boss phases with a sentinel and a drawn equipment index. Their proofs establish
exactly `planOk 302 9 showcasePlanInstance = true` and
`bossBridgeOk 302 184 71 166 675 illfangBridgeInstance = true`. They contain no
file identity, byte-to-value equality or universal compatibility relation.
`plan_witness` supplies a one-part nonempty plan, but its bridge is absent.
`bridgeBossFault` refuses an absent bridge, while `some []` succeeds; the
universal bridge theorem can therefore also have an empty quantifier domain.
The nonempty Illfang value prevents confusing that empty case with the only
positive case.

`crossFault_none_requires_battle_bridge` has the explicit premise that the
selected `Battle.read` projection succeeds. `crossFault` returns `none` when
that projection fails. Neither that conditional theorem nor the separate
complete Battle body decoder proves an unconditional full semantic validator.
The contract itself lists the missing ability, effect, wound and non-boss
bridge semantics. Those admissions explain the unsupported boundary; they
cannot turn the two finite instances into the whole compatibility claim.

Registration-only decision: `Aincrad.Content.Battle.bridgeBossFault_none` is an
accurate theorem about the current `bridgeBossFault` and `bossBridgeOk`
definitions and is approved for registration alone. Its exact elaborated
claim is `∀ v, bridgeBossFault v = none → ∀ boss ∈ v.bridgeBosses.getD [],
bossBridgeOk v.tagCount v.species.length v.doctrineCount v.statusCount
v.equipmentCount boss = true`. The existing fingerprint tool reports
`d7bf53e614a0744e9c9868e8474d3f8235dde2d9874a6e6f788143a3440875cb`,
88 closure constants, and only `propext`, `Classical.choice`, `Quot.sound`.
This authorizes no REL-02 whole-claim certificate.

## REL-04

This statement expressly names the abstract decoder. Its mathematical objects
are unbounded natural-number limits/counters and event streams, not byte
deserialization or heap allocation. `step` checks an item against the current
container and pooled item limit before incrementing; checks a byte charge
before adding it; and checks the depth before entering a call. Empty-container
items are refused. The zero-element sequence places each item charge before
the element's enter/leave events. Actual allocation and the correspondence
between a real pack type and its events remain the published assumptions/gaps.

`run_exact` proves additive item and string accounting for every successful
stream, even from an arbitrary supplied initial state. Bounds require a valid
initial state: `accepted_within_limits` starts at zero, and `run_inv` preserves
its four bounds on each successful prefix. `run_failure_is_final` forbids a
suffix from undoing a failure in that run. It does not model retrying a real
deserializer or host allocation after failure.

`runAll` flattens streams and starts once at zero; it does not reset counters
between packs. The theorem is stronger than a six-stream special case. The
registered two-stream witness fits each stream separately and refuses their
pooled total. A new kernel probe also accepted six one-element streams with
total six, and a three-byte string charge with strings total three. The
zero-size, wrapper-depth and variant-chain examples provide positive and
negative controls. Their bounds are satisfiable; wrapper 128/129 and enum
126/127 are distinct because the enum identifier takes a transient call.
Arbitrary malformed streams are not a model of correctly balanced Serde
calls; the stated call-structure assumption supplies that correspondence.
No hypothesis was added or strengthened for approval.

## REL-06

`JV` contains null, booleans, integers, scalar-valid Lean strings, arrays and
object lists. There is no floating-point value. `encode` returns `none` for
integers outside `[-(2^53-1), 2^53-1]`, including nested values. It preserves
array order, escapes strings with the stated rule, and sorts object members
by UTF-16 code units. No normalization of Unicode spelling occurs.

The exact uniqueness result is equality of `norm`, not equality of the
original list order. `encode_eq_iff_norm_eq` requires that the first encoding
is present, so two failed encodings cannot count as one representation.
`unamb_of_size` uses an ordinary satisfiable size bound; choosing `sizeOf a`
supplies it. Its remainder predicate permits end/comma/closing delimiters,
which excludes ambiguities from concatenated decimal digits. UTF-16
injectivity uses valid scalar characters and yields a strict total key order.

The public gaps explicitly restrict accepted objects to duplicate-free keys.
`encode` itself does not refuse duplicates; its reader boundary supplies that
restriction. The member-permutation theorem has the corresponding `Nodup`
premise. Approval includes this published domain restriction and does not
claim duplicate refusal by the encoder. Empty and mixed values inhabit the
domain. New kernel probes accepted a mixed array and both safe integer
endpoints and refused the next positive integer. The registered order and
unbounded-integer negatives distinguish weakened encoders.

## REL-07

`checkRoster_ok_iff` establishes both directions of exact name-set membership:
every listed name belongs to the nine-name roster and is a regular file, and
every roster name appears. `validateCore_ok` establishes the exact ordered
eight-role list, fixed role paths/formats, canonical declared lengths,
per-role limits and the pooled declared-length limit. This supplies the
`Nodup` premise required by `readPayloads_ok`; it is not an independently
assumed manifest property.

`readPayloadWith_ok` works for any digest function and establishes equality
of the actual retained buffer size to the declaration, a regular-file
observation of that very buffer, and equality of its digest to the declared
digest. `inspect_accepted` composes these facts with manifest format, core
validation, release identity and roster success. There is no inference from
digest equality to byte equality. Published BLAKE3 correctness and storage
assumptions remain external to these implications.

The filesystem boundary matters. `Snapshot` is supplied data, not an OS
operation: root kind, listing, metadata size and retained bytes are separate
fields. Trusted parents and no rewrite during a request are assumed, and no
theorem establishes an OS no-follow open or a race-free metadata/read
transition. A real directory has unique entry names. `checkRoster` allows
duplicate occurrences of one approved name in an arbitrary synthetic list;
a new kernel probe confirms this. Its conclusion is exact name-set coverage,
not a theorem that every arbitrary list has length nine. Repeated observations
of the same name are not an extra distinct filesystem file. Approval uses the
published actual-directory boundary and does not extend to arbitrary-list
cardinality or invent a new snapshot-coherence premise.

Metadata checks are also distinct from bounded reads. `readManifestBytes`
tests the supplied metadata size, while the payload reader checks both the
metadata upper bound and retained-buffer length. There is no modeled bounded
OS read/allocation. Those distinctions do not remove any roster or retained
payload binding from the current claim, but must not be promoted to a new
resource-safety claim. Positive roster and core witnesses and a new kernel
positive `readPayload` probe with its actual modeled hash show the selected
validators/read do not reject everything. The public witnesses are not a
kernel proof of a completely accepted `inspect` snapshot.

## REL-08

The retained-data portion is well supported. `afterPayloads` parses the two
JSON payloads, runs complete body decoders, selected graph and battle checks,
frames and metadata/link checks from one retained payload list.
`PackBodies.WorldStage` has a proof field tying its decoded view/budget to
the exact source bytes, limits and initial state. `headerFault` runs selected
World graph checks before carrying that budget through the other five
readers. This is a body-decode and selected-validation route, not World
phase-four reconstruction or complete pack runtime validation.

`inspect_uses_one_read` concludes equality of parsed JSON values and header
frames, regular-file/digest observations of retained payloads, and archive
lookup equalities. `archive` is a returned list of byte buffers; it does not
perform filesystem creation or copying. The manifest is parsed from the
retained manifest bytes and provides the engine requirement.

There is no runtime execution consumer in `Accepted`, `inspect`, `load` or
the listed formal theorems. `load` returns the same `Accepted` value after a
descriptor equality check. Reading an execution requirement from the
manifest does not show that runtime execution consumes the verified buffers.
The public gap describes precisely the execution-requirement subset. The
statement also claims execution itself. That additional clause remains
unsupported, so the whole claim is rejected without a subset certificate.

## REL-09

The complete descriptor gate is correct: `executes_iff` equates success with
all four Engine fields being equal. `load_ok_iff` composes inspection success
with descriptor equality. `load_requires_exact_compatibility` derives the
supported contract/time constants from validated core metadata rather than
assuming them. The supplied host descriptor is not computed or authenticated
by the model. Inspection of a differing descriptor is not permission to load
it; inspection itself still checks descriptor shape. New kernel probes use
well-shaped 64-character source identities for both equal and foreign-engine
controls, avoiding the short identity strings of the registered negative.

The whole current claim also includes content compatibility. The published
profile says pack fingerprints hash packs re-encoded with `to_bytes()`,
not retained payload bytes. `Release.linkFault` instead compares header
fingerprints with `hex (bytesOf .world)` and `hex (bytesOf .battle)`. It
explicitly requires canonical retained encoding in its definition comment,
but REL-09's public assumptions supply no such restriction. `Pack.varint`
accepts padded encodings; new kernel probes decode `[0]` and `[128,0]` to the
same integer while retaining different byte spans. An immutable buffer and
a trusted parent do not make those bytes canonical. The raw-byte and
re-encoded fingerprints cannot be identified under the current premises.

REL-03's gap mentions the canonical-byte boundary, but a different entry's
gap is not a premise of this current candidate. Neither full descriptor
equality nor a proof of `inspect_accepted` establishes the missing relation.
The engine/time subset is valid; the complete content-compatibility claim
is rejected. No new canonicality hypothesis was inserted to obtain approval.

## REL-12 and verification limits

The listed hash theorem proves that arbitrary hash functions can collide.
`inspect_accepted` supplies manifest/core and retained-payload bindings. Both
are meaningful and satisfiable in their local domains. Neither theorem
defines a checker-result record, an instance certificate, proof/checker
identity, coverage/assumption fields, or a stale-subject/rebinding predicate.
The two finite battle witnesses again have no input bytes or certificate
association. Thus none of the missing record clauses follows from these
objects. The public gaps acknowledge the separate dossier boundary. The
whole result/certificate identity claim remains unsupported.

The read-only `lake env lean` elaborated-type probe and focused kernel
positive/control probe passed using the accepted artifact. The latter
includes the padded-varint and synthetic-duplicate-list observations above.
An additional attempt to construct an executable full synthetic `inspect`
snapshot was parked because its generator could not access the complete
World reader's private shape declarations; it produced no accepted-release
evidence. The selected roster/core/read positive probes must not be described
as a full `inspect` witness. I did not run a private Lake build, a kernel
suite, Cargo, NativeRust, actual release inspection, conformance or full
profile qualification. The coordinator owns the already-completed frozen
axiom/kernel gates and the exact subject export.

## Exact certificate binding

The current review certificates for REL-04, REL-06 and REL-07 use reviewer
`formal-release-current` and decision `approved`. Each `subject` is copied
unchanged from the coordinator's successful current
`a2-verification-review-subjects/1` export at commit `6e89d148`; no subject
digest was reconstructed and no earlier certificate was reused. Direct
JSON comparison with that commit confirms that the reviewed statement,
profile, formal names, dependencies, assumptions, witnesses, negatives and
gaps of all three claims are unchanged, and the complete release profile
is unchanged. Direct JSON equality checks confirm each certificate's
subject equals its corresponding exported object and that its reviewer
equals the exported reviewer. The four rejected whole claims receive no
certificate; the registration-only approval remains separate.

## Exact rejected-decision records

REL-02, REL-08, REL-09 and REL-12 now have exact-subject records with reviewer
`formal-release-current` and decision `rejected`. Their subjects were copied
unchanged from the coordinator's successful current retention export using
schema `a2-verification-review-subjects/1`. Direct JSON comparison confirms
that all four subject objects equal the corresponding subjects in the
reviewed current export; no digest was reconstructed and no earlier
certificate was reused. Each new record also passes direct subject equality
against the supplied retention export.

These records preserve the whole-claim decisions above: REL-02 lacks the
claimed compatibility semantics; REL-08 lacks runtime execution; REL-09
lacks the required relation between retained and re-encoded fingerprints;
REL-12 lacks checker-result and certificate record identity semantics.
Proper registration of `bridgeBossFault_none` records only its separately
reviewed theorem and does not approve REL-02. A rejected decision is meant
to fail the review decision gate visibly, rather than appear as an absent
review. None of these four records authorizes approval or qualification.
