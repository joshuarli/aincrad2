# Collection audit, 2026-10-07

The audit covered all 547 map/set mentions across 90 source files at c2c542f.
There were two std hash maps and no obsolete fxhash dependency.

The changed structures, preserved ordering contracts, and intentionally retained
trees are listed below. No persisted state or wire format changes.

## Measurements and verification

Three alternating native pairs used 200 players, seed 42, three built floors and
30 days. Median wall time was 9.814 s before and 9.618 s after (2.0% lower);
simulation-only time was 8.429 s and 8.390 s (0.5% lower). All six world hashes,
3,160 non-timing metrics and availability lists match exactly. Final world
invariants pass. Peak process RSS medians were 525,352 and 522,892 KiB.
These are modest iteration-profile gains, not a release acceptance result.

Three separate report pairs read the same saved run. Median command time fell
from 2.610 s to 2.436 s (6.7% lower). All six 16,660,005-byte HTML outputs match
exactly, SHA256 `9c0837f9d197f7203c48ba87a12e8d2d9c5c682c1b236b59abdcbc1dfc3f01d0`.
Report process RSS medians were 437,652 and 438,688 KiB: no memory improvement is
claimed. HTML rendering is confined to this separate report benchmark.

Five samples per implementation compacted the expanded real report. Median
compaction time was 204.616 ms with std maps, 197.125 ms with default hashbrown,
and 194.933 ms with hashbrown/FxBuildHasher. Each output is byte-identical.
The roughly 1.1% Fx advantage does not justify another production dependency;
only hashbrown and its transitive foldhash were added. No obsolete fxhash existed.
[Timing rows, commands and binary hashes](collections-2026-10-07.json) retain the
measurement scope and variability.

The all-target/all-feature compiler check passed. The new gossip legacy oracle,
inventory output regression, sparse causal index regression, legacy name-order
regression, fragment-order regression, dense coverage regression, and hash guard
test passed. Existing agent, story and narration suites passed. The broad test
run exposed additional content/combat/presentation fixture failures and was stopped;
full workspace/CI success is not claimed. The new dependency allowlist failure was
corrected to admit hashbrown only in narration; the engine allowlist stays unchanged.
No failing test was weakened or removed. Further investigation of those broader
failures is outside this collection pass.

The failed stat iterator experiment was discarded: its median command time grew
from 9.89 s to 13.57 s. Inline/identity alone showed no convincing repeatable gain
and was also discarded. The previously committed stat optimization remains.

## Remaining collection opportunities

Compiler composite-name lookups still construct owned string keys. Frozen gossip
belief snapshots still copy their records. Persistent sparse state maps remain
ordered because their public borrowed interfaces and snapshot contracts require
separate review. Runtime profiling continues to point primarily at stat calculation.



## Cardinal and Cards collection audit

Scope: every map/set occurrence in `crates/cardinal/src` and `crates/cards/src`, baseline c2c542f. Relevant instructions, VISION, ROADMAP, definitions, collection consumers and tests read before edits. No ordinary std HashMap/HashSet existed in this scope. No tree range query occurs. All references below name uses, rather than assuming one replacement per import/file.

### Trust and contracts

The compilers and card checkers consume explicitly selected local KDL/JSON files through CLI commands. They have no server/request path or remotely accessible persistent state. Default hashbrown/foldhash is appropriate for private temporary lookup indexes here; introducing a future untrusted service interface would require revisiting the hasher. No dependency manifests or documentation edited by this worker; root owns those. No public API, schema, permissions, transaction boundary, pack format or protocol version changes. Private Ids.values and private import lookup types change implementation type. Serialized Inventory.entries, floor order, source traversal, generated IDs, lock text, first diagnostic, templates, fingerprints and fixture expectations remain contracts.

### Cardinal per-use decisions

| File / use | Lifecycle and observable order | Decision |
| --- | --- | --- |
| source.rs Ids.values | Source-order assignment, then repeated name resolution across world/battle/text readers; ordinary production code never iterates values | CHANGED to hashbrown HashMap; source traversal still writes every ID/lock row |
| source.rs Ids.retired | Legacy lookup plus ordered traversal in tables::compile appends retired pack rows | RETAIN BTreeSet; ascending category/name pack order |
| source.rs assign_dense_ids next | Small fixed category vocabulary; counters updated during source traversal | CHANGED to category-position Vec<u16>; checked increment unchanged |
| lib.rs floors_table floors | Build sparse u8 floor rows, emit into_values ascending by floor | RETAIN BTreeMap; output contract and sparse numbering |
| lib.rs assign_legacy_ids values | Test-only older lock index has same Ids type | CHANGED with Ids; removal diagnostic now explicitly sorts keys before choosing first missing key |
| lib.rs legacy next | Category counters plus traversal reports first category with nondense IDs | RETAIN BTreeMap; test diagnostic contract |
| lib.rs legacy numeric_ids | Duplicate rejection and per-category counts | RETAIN BTreeSet in legacy tests; not production cost |
| lib.rs legacy active | Build-once membership for ordered removed-key check | RETAIN BTreeSet in legacy tests; not production cost |
| lib.rs expand_names names | Membership guards, source-order generated/handle Vec owns observable output | CHANGED HashSet; no set iteration |
| lib.rs name_pool seen | Membership guards, authored argument order returned in Vec | CHANGED HashSet; no set iteration |
| lib.rs tests pack.names/first/comfort-food sets | Test uniqueness cardinalities | RETAIN test-only trees |
| battle.rs scenario kits / briefings | Build named lists; combatant matrix traversal uses get, no index iteration | CHANGED HashMap; duplicate errors still arise in source order |
| battle.rs tests monsters / armors | Test grouping and duplicate insert checks | RETAIN test-only BTreeMaps |
| story.rs parse_pattern seen | Tiny unique child-kind guard, no iteration | RETAIN pending direct tiny Vec pass; no need to add hash allocation |
| story.rs validate_shape seen and unique_child parameter | Tiny field-kind duplicate guard, no iteration | RETAIN pending direct tiny Vec pass |
| story.rs fixture names | Event aliases inserted/read in authored fixture order, no map iteration | CHANGED HashMap; causal event names resolve identically |
| story.rs fixture members | Sorted/deduplicated EntityId group exported into Value::Group | RETAIN BTreeSet; canonical group representation |
| story.rs why_not empty map | Required ordered caller API | RETAIN BTreeMap; API owner elsewhere |
| fare.rs seen | Small schema child duplicate guard | RETAIN pending tiny Vec pass |
| tables.rs quest_fact seen | At most a/b child argument guard | RETAIN pending direct fixed/tiny Vec pass |
| tables.rs chronicle_schema names | Small role/field duplicate guard, authored iteration emits errors | RETAIN pending tiny Vec pass |
| tables.rs population once seen | Per-share duplicate guard | RETAIN pending tiny Vec pass |
| tables.rs reach reachable | Dense LocationId membership, monotonically updated in exact edge order until fixed point | CHANGED Vec<bool>; same start insertion, edge exclusions, gate conditions and sequential two-way propagation |
| tables.rs encounter seen | Per-location monster duplicate warning guard, warnings emitted in encounter order | RETAIN pending tiny Vec pass |
| tables.rs abandon_if collected set | Distinct condition count bounded by 256 | RETAIN pending sorted/tiny Vec pass; no order output |
| tables.rs shape seen | Per-declaration field duplicate guard | RETAIN pending tiny Vec pass |
| life.rs check seen/written | Tiny field/property duplicate guards; written also checks required properties | RETAIN pending direct tiny Vec pass |
| life.rs validate held materials/keys/ingredients/fish/dishes/drinks/books | Build item classifications once, many membership reads, no mutation or output iteration | CHANGED sorted/dedup Vec<ItemKindId> and binary_search |
| life/whimsy.rs traits | Distinct lifestyle TraitIds only | RETAIN pending indexed/tiny Vec pass |
| remaining Cardinal Rust files | No map/set declarations | No changes |

### Cards per-use decisions

| File / use | Lifecycle and observable order | Decision |
| --- | --- | --- |
| cards.rs Inventory.entries and Inventory::of entries | Exposed Serialize/Deserialize field and ordered inventory/prompt rendering | RETAIN BTreeMap; avoid API/schema/output churn |
| cards.rs Inventory::of part_tags | Sorted unique tags emitted as Vec | RETAIN BTreeSet; output order |
| cards.rs check defined / names | Incremental source-order duplicate detection and known-name lookup, no map iteration | CHANGED HashMap; insert still replaces latest owner exactly as baseline |
| cards.rs check floors | Floor rows iterated to produce ascending-floor diagnostics | RETAIN BTreeMap |
| near.rs prepare alphabet | Characters assigned dense ordinal on first source encounter; later lookup only | CHANGED HashMap<char,u16>; letter ordinal assignment and bitsets unchanged |
| frontier.rs by_floor floors | Build sparse rows, consumed by ascending-floor validation/import | RETAIN BTreeMap; public-in-crate callers depend on ordered traversal |
| frontier_check.rs ids seen | Source-order duplicate detection, no map iteration | CHANGED HashMap |
| frontier_check.rs bestiary met / said | Equality plus sorted met values rendered in diagnostic | RETAIN BTreeSets; exact diagnostics |
| frontier_check.rs bestiary patterns | Tiny boss phase duplicate guard | RETAIN pending direct tiny Vec pass |
| frontier_check.rs country had / has | Canonical edge-pair equality | RETAIN BTreeSets; possible sorted Vec pass, no measured need |
| frontier_check.rs grounds distinct set expression | One to three ground words, duplicate count | RETAIN pending direct slice check |
| frontier_check.rs climb stood | Chest duplicate lookup; diagnostics emitted in authored level/chest order | CHANGED HashMap |
| frontier_check.rs climb creatures | Build-once creature membership | RETAIN pending sorted Vec/index pass |
| frontier_check.rs creature kinds distinct set expression | One to three words duplicate count | RETAIN pending direct slice check |
| frontier_check.rs lodging features distinct set expression | Tiny feature duplicate count | RETAIN pending direct slice check |
| life_check.rs Table / Pack fields (conditions, habits, traits, backgrounds, pastimes, ingredients, fish, waters, dishes, drinks, materials, keys, gear, tools, furnishings, recipes, books, chests, towns, errands, cast) | Build once with first-definition-wins, then sorted map iteration emits checks, report/closure diagnostics; teaching Vec order embedded in messages | RETAIN BTreeMaps; sorted Vec may help read-many use but larger migration requires measured evidence |
| life_check.rs Pack::asking / key wanted | Canonical sorted recipe sets embedded in diagnostics | RETAIN BTreeSets |
| life_check.rs water seen | Per-catch-table duplicate guard | RETAIN pending tiny Vec pass |
| life_check.rs book tiers | Small membership/cardinality guard | RETAIN pending tiny Vec pass |
| life_check.rs floor_life fed | Distinct five stock names, len/contains only | RETAIN pending tiny Vec pass |
| life_check.rs cast held | Sorted trait traversal controls opposite-trait errors and checked integer cost accumulation | RETAIN BTreeMap; both diagnostics and arithmetic order matter |
| life_check.rs ids defined / names / strange | Source-order duplicate/label/unknown-part guards, no index iteration | CHANGED HashMap/HashSet |
| life_check.rs closes in_dish/in_drink/baits/caught | Build once, read membership only | RETAIN pending sorted Vec pass |
| life_check.rs closes names and counts names | Ordered unique part traversal emits report entries | RETAIN BTreeSets |
| life_check.rs keys_in_chests/families/crafts/shapes | Build-and-count distinct membership | RETAIN pending sorted Vec pass |
| import.rs Importer.cues | Source-order first cue emitted; set only membership | RETAIN pending sorted Vec/hash pass |
| import.rs bodies slots | Collected slots emitted lexicographically | RETAIN BTreeSet |
| import.rs applied shared / owned and statuses parameter | Build-once membership indexes shared with Writer signatures | RETAIN pending sorted Vec pass |
| import.rs brought files | Path-to-import-mark cache read through source-ordered declarations; no cache iteration | CHANGED HashMap |
| import.rs floors_held / Reading::of floors / built | Sorted manifests/scratch floor lists and public private signatures | RETAIN BTreeSets; manifest byte order |
| import.rs tests sources | Canonical source-path maps compare imports byte-for-byte | RETAIN test-only BTreeMap |
| import_frontier.rs Rewrites.floors / deepen | Ascending floor traversal drives imports, errors and names fallback precedence | RETAIN BTreeMap/BTreeSet |
| import_frontier.rs kinds | Build-once creature-name lookup, no iteration after collect | CHANGED HashMap |
| import_frontier.rs making pages | Groups recipes by book and emits lexicographic pages blocks | RETAIN BTreeMap |
| import_floors.rs Names.names and local names | Exact get plus alias `.iter().find` chooses lexicographically first matching key | RETAIN BTreeMap; hash iteration would change words on alias collision |
| import_floors.rs Writer.kinds | Read-only get index from Rewrites::kinds | CHANGED HashMap |
| import_floors.rs Writer owned/shared | Membership indexes shared with import.rs | RETAIN pending sorted Vec pass |
| import_floors.rs Writer.written | Growing first-source-definition membership guard | RETAIN pending hash pass |
| import_floors.rs creature seen / boss seen | Tiny drop/pattern first-occurrence guards | RETAIN pending tiny Vec pass |
| import_floors.rs world ways | Source-order undirected edge duplicate guard, normalized endpoint tuple | RETAIN pending sorted Vec/hash pass |
| import_floors.rs floors by_floor | Ascending floor import sequence affects notes/removals and floor links | RETAIN BTreeMap |
| import_life.rs unwritten_traits and left parameters | Build-once lookup-only omitted trait reasons, card traversal drives notes/output | CHANGED HashMap |
| import_life.rs floors | Sorted floor set consumed by Reading::of | RETAIN BTreeSet |
| import_life.rs test source maps / floor sets | Canonical source keys and equality fixtures | RETAIN test-only trees |
| import_goods.rs Goods.written | First occurrence recipe membership guard | RETAIN pending hash/sorted Vec pass |
| import_goods.rs town feast | Read-only membership index of feast foods | RETAIN pending sorted Vec pass |
| import_goods.rs import floors | Sorted Option<u8> imports shared part before numbered floors | RETAIN BTreeSet |
| remaining Cards Rust files | No map/set declarations | No changes |

### Existing correctness evidence to run

- Cardinal world compilation roundtrip and committed lock; generated names deterministic order/uniqueness; missing/duplicate name diagnostics; legacy removal/append/retirement tests.
- Cardinal graph disconnected/tiers/labyrinth/gate fixtures exercise monotone dense reachability; life tests exercise classification membership and rejected recipes/items.
- Cardinal battle/text/story existing pack roundtrips, locks, source errors and story fixtures cover name index consumers.
- Cards entire existing tests preserve authored error order, allowed reports, serialization/schema, near-copy bitset matching and imported source files byte-for-byte.
- Root baseline command artifacts permit direct comparison of world/battle/text/story pack bytes, inventory output, checked-pack stdout/stderr, generated locks, and import dry-run artifacts.

Verification and performance measurements are deliberately held until root confirms the native benchmark is finished. No formatter, release build, test, benchmark, git push or unrelated file edit was performed by this worker during the initial batch.

### Handoff / verification ownership

The approved first batch is complete in 14 Rust source files. Source is frozen. `git diff --check -- crates/cardinal/src crates/cards/src` passes. Root centralizes all cargo checks, tests and timing so this worker ran no cargo build/test/benchmark.

Added `tests::legacy_removal_reports_the_first_name_in_category_order`: appends `z-last-skill` followed by `a-first-skill`, recompiles the legacy lock, removes both definitions, and requires the former lexicographic first diagnostic (`a-first-skill`). This covers the single hash-index iteration boundary introduced by the conversion. Existing fixture assertions were not changed.

Recommended existing suites: `cargo test -p a2-cardinal -p a2-cards`. Highest-value filters if root narrows: `legacy_removal_reports_the_first_name_in_category_order`, `generated_names`, `generated_name_pools`, `offers_cannot_read_history_and_disconnected_maps_fail`, `floor_pack_roundtrip_and_stable_ids`, `the_shipped_battle_pack_compiles_roundtrips_and_matches_its_committed_lock`, `the_shipped_narration_compiles_roundtrips_and_matches_its_committed_lock`, `every_kind_of_a_floors_life_compiles_from_its_declaration_and_roundtrips`, `near::tests`, `the_shipped_arsenal_pack_goes_into_the_shipped_tree_and_changes_nothing`, `importing_the_shipped_life_pack_into_the_shipped_tree_changes_nothing`, `the_shipped_pack_is_whole_but_for_what_is_allowed_by_name`, `every_kind_of_mistake_is_named_where_it_is`.

No second batch was applied to tiny sets or retained read-many ordered tables; these remain explicitly identified candidates requiring measurement before further work.

### Central compiler correction

Root all-target check identified missing `Hash` implementations on `cards::Kind` and `life::Kind`, which now key private hash indexes. Added standard `Hash` derives to both enums. This is an additive trait implementation in the CLI binary, with no enum variant, equality, order, serialization or schema change. Final owned source scope is 15 Rust files (including life.rs). No worker build/test was run; root retains central verification ownership. Source frozen again.

## Analysis, story, and battle narration collection audit

Scope: every map/set occurrence in `crates/analysis/src`, `crates/story/src`, and `crates/battle-text/src` at c2c542f. Changes are private reader/compiler structures except the additive `Hash` implementations described below. No persistent world state, serialization representation, schema, content fingerprint, caller signature, or transaction boundary changes.

### Changed collections

| Use | Classification and replacement | Ordering / lifecycle / input trust |
| --- | --- | --- |
| analysis biography `Context.by_id` | Read-many EventId index: sorted `Vec<(EventId, &ChronicleEvent)>` | Sorted once, binary searched. Supports sparse IDs and IDs that do not rise with time. Keeps unique-ID assertion. Whole biography construction lifetime; borrowed immutable chronicle. |
| analysis biography event `actors` | Tiny ordered cast uniqueness: cloned `Vec<PlayerId>`, sort/dedup | Same ascending unique actor order when filling per-player event lists; one tiny vector per event replaces tree-node allocations. |
| analysis biography `Context.templates` | Lookup-only authored template name index: hashbrown `HashMap` | Never iterated. Duplicate-key replacement follows existing source insertion order. Borrowed local compiled content; one biography construction lifetime. |
| analysis history `Causes.positions` | Read-many EventId-to-position index: sorted `Vec<(EventId, usize)>` | Binary search, explicit final chronological sort of output. Sparse IDs supported. Repeated ID selects its last record as the old map did. Borrowed reader lifetime. |
| analysis history `Causes.carrying` | Sparse commitment-to-event-list index: hashbrown `HashMap` | Only looked up; each event list is filled in chronicle order and direct causes are explicitly sorted/deduplicated. One reader lifetime. |
| analysis history causal-chain `visited` | Membership-only EventId set: hashbrown `HashSet` | Never iterated; pending stack and final `(time,id)` sort control the result. One chain query lifetime. |
| analysis works `by_person`, `by_kind` | Dense PlayerId and ChronicleKindId indexes: `Vec<Vec<EventId>>` | Sized from world players and compiled kinds; per-key lists keep chronicle order. Existing runtime IDs must address the owning vectors. One report construction lifetime. |
| analysis works `by_commitment`, `by_item` | Sparse lookup-only event indexes: hashbrown `HashMap` | No map iteration. Keep insertion order inside each event vector, including fixture references with no corresponding live entity. One report lifetime. |
| analysis metrics `sequences` | Dense PlayerId-indexed `Vec<Vec<u16>>` | Per-player method order remains chronicle order. Outer iteration feeds only unique-gram membership and integer totals. One metrics pass lifetime. |
| analysis fields `craft_of` | Dense ItemKindId-indexed `Vec<Option<SkillId>>` | First recipe for a kind remains its craft; iteration stays in content recipe order. Item-kind IDs address compiled content. One craft report lifetime. |
| analysis Things `by_item`, `by_lot`, `carried`, `won_in`, `named`, `into`, `by_origin`, `kills` | Eight sparse lookup-only indexes/caches: hashbrown `HashMap` | Each map is exclusively accessed by key. Per-key event, fight, commitment and child-lot vectors keep source insertion order. Lazy replay cache lifetime is the Things reader lifetime. Sparse representation avoids allocating arrays for rarely referenced items, lots, fights and event IDs. |
| story recognizer `Index.keyed` outer and inner maps | Lookup-only compiled `(KindId,Access)` and `Value` indexes: hashbrown `HashMap` | Per-value position vectors remain ascending; cross-kind results retain explicit sorting. One recognition/diagnostic pass lifetime. |
| story recognizer validation `seen` | Lookup-only EventId validation/index construction: hashbrown `HashMap` | Earlier-cause and duplicate-ID errors are unchanged. Conversion to the read-only ID vector explicitly sorts by EventId before binary search. Supports IDs that differ from chronology. |
| story tally `buckets`, `latched`, private `progress` | Lookup-only keyed tally state: hashbrown `HashMap` | Updates happen in the original ordered instance loop. Buckets retain contribution order; evidence is explicitly sorted/deduplicated. No map iteration. One recognition/diagnostic pass lifetime. |
| story cooldown `told` | Lookup-only `(pattern,cast)` state: hashbrown `HashMap` | The ordered final matches vector drives all cooldown changes. Never iterated. One recognition pass lifetime. |
| story diagnostics `matched` | Membership-only completed-event set: hashbrown `HashSet` | Ordered trigger trace vector drives output. Never iterated. One diagnostic pass lifetime. |
| battle narration `Narrator.said` | Lookup-only wording repetition counter: hashbrown `HashMap` | Ordered phrase candidate selection drives updates; counts do not depend on key iteration. Narrator copies clone state without changing wording order. One telling lifetime. |
| battle sheet `vitality_delivered` actor vitality and event delivery maps | Sparse lookup-only ActorId/EventId state: hashbrown `HashMap` | Ordered event loop drives damage clipping and gauge changes. Preserve trimmed logs and sparse actor/event IDs. No map iteration. One sheet render lifetime. |
| battle sheet `told`, mechanic-note `seen` / `noted` | Membership-only sets: hashbrown `HashSet` | Sentence/evidence order determines first mention and note placement. Never iterated. One sheet render lifetime. |
| battle reading `moves` | Action-to-blow grouping: hashbrown `HashMap` | Values are iterated solely to annotate disjoint beat groups. Every beat belongs to one action; its group vector retains beat order and fixes its first sweep beat. A local comment states this invariant. Final narration order remains explicitly ranked. One reading construction lifetime. |

All hash collections use the workspace hashbrown 0.17.1 default hasher. These readers process local compiled content, local saved campaigns, numeric IDs, structurally typed story values, and authored/derived presentation prose. They are not an exposed network service accepting attacker-controlled hash keys. Foldhash is not a cryptographic collision defense: any future untrusted service boundary must choose or preserve an appropriate hasher there. No generic collection aliases or custom wrappers were introduced.

### Intentionally retained maps and sets, per use

The following is the complete retained-tree inventory. A use that needs order stays ordered. Some small/cold uses need only membership or key lookup; they remain unchanged in this bounded batch because allocation or hashing work is not established as important there. Test-only expected sets remain ordered to make assertions and failures readable.

| File / use | Reason retained |
| --- | --- |
| analysis `metrics::Metrics.values` and the measuring function signatures in apothecary, climb, expeditions, fare, medicine, metrics | Public sorted report representation and stable serialized metric field order. Changing this type would change the reader API. |
| analysis metrics `friendships`, `grams`, water `told`, making `hands` and `distinct`, leisure `routines` | Distinct cardinalities; membership only, bounded report-local sets. Not established hot; future replacement needs measured value. |
| analysis metrics `duration_counts` | Ordered histogram consumed by exact weighted median. |
| analysis metrics hidden-knowledge outer `learned`, inner player maps, per-location `days` | Sparse local histogram/projection. Inner values produce commutative counts, outer metrics emission follows content order. Currently modest, untouched with its reference-based order-independence tests. |
| analysis statistics `histogram_median` argument and fixtures | Public ordered histogram contract; cumulative median traversal requires ascending duration. |
| analysis fare `people` distinct-actor set | Report-local cardinality only, not established hot. |
| analysis medicine `counted` | Small snapshot of metrics event fields used by key; public metrics container stays a tree. |
| analysis apothecary `belts` | Small structural remedy-configuration histogram; currently used for cardinality/count aggregates, not established hot. |
| analysis biography life `shape` set and `Commonness.holders` / `Commonness.several` / per-life `several` | Small grouping/cardinality structures in prose selection; per-life map iterates to accumulate sample vectors. Preserve complete prose behavior with bounded change scope. |
| analysis biography selection `covered`, `texts`, `themes` | Small membership and count collections bounded by 12 selected lines. Could use tiny vectors after measurement; no hash conversion needed for important indexes. |
| analysis biography merged `kinds` | Iteration orders groups before stable selection, so equal candidates retain grouping order. |
| analysis biography lifestyle `held`, `passed`, `ended` | Tiny per-life pairing/membership structures. All only lookup or membership; remain in this batch to keep prose selection edit scope bounded. |
| analysis biography/work Ledger `won`, `beside`, `talks`, `talked_with`, `told_to`, `dealt_with` | Small sparse counts with `most` explicitly resolving equal counts by lower key. Domain order and count/tie behavior remain exact. |
| analysis works story `found` | Ascending event evidence output. |
| analysis works `groups` | Ascending subject group traversal affects stable report ordering and first/maximum choices. |
| analysis works per-group actor uniqueness set | Report-local distinct-person count, not established hot. |
| analysis works `told`, `absorbed` | Lookup/membership priority pruning; final work sort is explicit. Retain pending profiling; core chronicle indexes changed first. |
| analysis works shown `kinds` | Tiny selection counter bounded by selected report entries. |
| analysis Things per-commitment `named` | Tiny sorted unique item list; its traversal fills per-item commitment lists in existing order. |
| analysis Things `came` / `found` event sets | Ordered origin/evidence returned to readers. |
| analysis Things lot `had` | Per-person quantities become ordered output. |
| analysis knowledge `found` | Its values directly emit fact reports in ascending FactKey order. |
| analysis knowledge propagation `told`, `heard` | Lookup/membership only, run-local. Potential subsequent hotspot, not changed in approved batch. |
| analysis knowledge dealings distinct told-to set | Report-local cardinality, not established hot. |
| analysis knowledge board `out`, `firsts`, `most` input | Small sparse player counts with explicit lower-ID tie resolution. |
| analysis places map traversal `reached` | Lookup plus commutative maximum; tiny floor map. Preserve graph traversal/report layout scope. |
| analysis places `hunters` | Per-location sparse player aggregation. Final ranking already explicit, potential later hash candidate if measured. |
| analysis ties `Ties.by` | Per-person sparse relations with explicit final weighted/friend/ID sort. Potential later conversion if measured; large tie reader otherwise unchanged. |
| analysis ties `friends` | Small friendship membership set used in final tie ranking. |
| analysis ties company `rosters` | Iteration produces ascending roster-group report order. |
| analysis ties company `grounds` | Small location counts; existing maximum choice has explicit key tie and stays unchanged. |
| analysis ties household distinct people set | Cardinality only and report-local. |
| analysis ties `homes` and `close` parameter | Iteration emits household rows in dwelling ID order and updates live tenancies in that order. |
| analysis stories event group `members` | Sorted unique EntityId group is part of the recognizer's schema contract. |
| analysis stories `Recognised.counts` | Public sorted authored-pattern counts report representation. |
| analysis stories `shared` | Group traversal produces authored story-line output order. |
| analysis stories `others`, `evidence` | Sorted people produce exact prose; sorted unique evidence fixes the displayed event order. |
| analysis fields event `others` and fishing `legends` / sale `buyers` | Bounded report-local distinct counts, no demonstrated hotspot. |
| analysis fields craft `bests` | Small per-entry grade lookup; dense craft lookup changed first. |
| analysis fields final skill `covered`, `crafts` | Small membership sets against compiled skill IDs. |
| story build `Program.lookups` | Canonical sorted unique `(kind,access)` traversal when constructing recognition lookup vectors. |
| story build `kinds`, `domains`, `constants`, `table_names`; Compiler references to constants/tables | Cold compiler name resolution and ambiguity detection. Names are externally authored input to a public builder; unchanged representation avoids broadening this batch/security review. |
| story build schema-field, pattern-name, stage-name uniqueness sets | Tiny compiler validation sets. |
| story build stage `bound` and bind-variable distinctness set | Tiny binding validation; no runtime lookup hotspot. |
| story recognize ancestors `found` | Produces descending chronological-position output used for causal candidate priority. |
| story recognize public `why_not` bindings map | Public API plus deterministic order of invalid-binding diagnostics. |
| all remaining test-only map/set occurrences | Expected memberships, reference metric projections, and public-API fixtures; untouched to retain independent assertions. |

### Contract effects and verification plan

`KindId`, `DomainId`, `EntityId`, `Value`, and battle-text `KeyId` gain additive `Hash` trait implementations; private `Access` also gains `Hash`. Their equality, ordering, serialization, discriminants, and fields are unchanged. No schema/version bump is needed. All changed collections are private.

Verify focused a2-story/a2-battle-text suites, and analysis history/biography/works/things/fields/metrics tests. Added `causal_indexes_preserve_sparse_ids_and_chronological_commitment_causes`: high/non-monotone event IDs, sparse commitment IDs, chronological cause sorting/deduplication, exclusion of future commitment events, and missing-ID empty chain. Existing story fixtures already exercise event IDs that differ from chronological positions. Existing analysis combat-fixture failures at pristine c2c542f are known and must be reported rather than weakened. Parent coordinates real headless metrics, biography prose, story matches, fingerprints, world hash comparisons and performance runs.

## Collections audit: sim, battle, model, agent

Scope: all Rust tree collection uses in these crate sources, excluding root-owned model/reckon.rs. Read AGENTS.md, VISION.md and ROADMAP.md. Battle has no tree maps or sets. No hash table was introduced anywhere in this scope.

### Changed

| Use | Representation and reason | Order, lifecycle, boundary |
| --- | --- | --- |
| sim/social.rs gossip capacity | Session-local attendee-aligned Vec<u8>; each candidate capacity lookup becomes indexed, replacing a PlayerId tree lookup. | Sorted attendee PlayerId order explicit. Does not allocate a population-size sparse array. Conversation pair tree still emits ascending IDs. |
| sim/social.rs gossip original beliefs | Vec<Vec<Belief>> aligned to attendees, frozen before conversations. | Belief content and original ordering unchanged; disabled exchange creates no snapshots. Lookup by attendee binary search only during actual sharing. |
| sim/social.rs gossip topic contexts | Attendee-aligned frozen Vec<TopicContext>. | Earlier conversations cannot modify later speakers' stakes. All capture occurs at the same pre-conversation boundary. |
| sim/storylet.rs selector cache | Five OnceCell<Vec<&PlayerId>> slots for five supported offer-role selectors. | Lazy construction, candidate sampling stream, sorted candidates, and unsupported-selector panic unchanged. No heap allocation for cache nodes. |
| sim/world.rs daily review pinned assumption membership | Scan borrowed bounded intention assumptions. | Only membership is required. Belief retain order and friend protection unchanged, removing temporary set allocation. |
| sim/observation.rs active/completed quest IDs | Build-once Vec, sort_unstable, dedup. | Same ascending unique quest IDs in protocol observation. |
| sim/observation.rs offered item IDs | Build-once Vec, sort_unstable, dedup, including commission target. | Same ascending unique item IDs, no repeated item emitted. |
| sim/observation.rs offered item fact keys | Build-once Vec, sort_unstable, dedup. | Same full FactKey order and unique fact references. |
| sim/observation.rs vendor buyback kinds | Build-once Vec, sort_unstable, dedup. | Same ascending unique ItemKindId quotations. Inventory and unique-item overlap deduplicates. |
| sim/life/home.rs census dwelling counts | Dense DwellingId-indexed Vec<u32>. | Scratch only, every dwelling slot present, counting includes the same dead and living census participants. |
| agent/agent/life.rs purchases_fit stack totals | Tiny sorted Vec<((ItemKindId,Option<u8>),u32)> with binary search and insertion. | Duplicate purchases accumulate in input order; final kind/grade order remains identical. Capacity and overflow rules unchanged. Only subjective views are read. |
| sim/world.rs scheduled condition-end membership and sim/conditions.rs helper | Build-once sorted/deduplicated Vec<(PlayerId,ConditionId,SimTime)>, binary search. | Full tuple preserves condition and expiry identity; duplicate queued ends still count as one membership entry. Private helper now accepts a sorted slice instead of a tree reference. |
| sim/world.rs active goal duplicate validation | At most three slots scanned against previous slots. | Identical duplicate detection even with empty slots; no scratch allocation. Error message and other checks unchanged. |
| sim/verbs.rs EpisodeBefore inventory | Frozen sorted Vec<(ItemKindId,u16)> collected from ordered inventory, binary search. | Private episode scratch snapshot only. Loot stays ordered by current inventory followed by taken goods, using the same saturating positive deltas; learned facts unchanged. |

### Retained

| Use | Reason retained | Ordering / serialization / lifecycle |
| --- | --- | --- |
| sim/world.rs scheduler queue | Genuine ordered mutable event queue: first_key_value and pop_first process minimum (SimTime,sequence). | Persistent serde state, exact causal total order, snapshot hash. Tree fits required minimum extraction and arbitrary ordered reinsertion. |
| sim/world.rs storylet_cooldowns | Persistent sparse composite (StoryletId,cast) keys; casts are not a dense index domain. | Ordered snapshot representation, mutable insert/expiry retain. Migration would affect public field type and storage contract. |
| sim/state.rs Player inventory | Sparse bounded item holdings; public field plus borrowed model views and numerous mutating entry paths. | Persistent ordered map encoding and exact snapshot hash; requires explicit API/storage migration to replace safely. No hash-table migration. |
| sim/state.rs Player proficiency | Sparse mutable skill holdings, shared borrowed SkillsView/PlayerState fields. | Public typed map boundary and persistent ordered snapshot state. |
| sim/state.rs Player traits/base_traits | Sparse authored temperament family among all trait definitions. | Public fields; ordered mind trait projection and serde snapshots. Dense table would contain non-temperament entries or need Option presence semantics. |
| sim/state.rs trait_drift/pending_drift/drift_week | Persistent sparse per-temperament changes, removal/take/entry semantics. | Public typed map fields, ordered application and snapshot encoding. Kept with trait representation rather than split public contract. |
| sim/state.rs CombatMetrics bands | Sparse composite level-difference/group-size histogram, arbitrary signed differences. | Public serialized metrics and exact snapshot representation. |
| sim/state.rs CombatMetrics wins_by_level/styles/families | Sparse public metrics maps, missing buckets differ from present zero buckets in serialized state. | Ordered exposed reporting data and snapshot bytes; changing to dense Vec requires representation agreement, despite dense possible IDs. |
| sim/cognition_metrics.rs intention_durations | Sparse arbitrary-duration histogram, not a dense bounded ID. | Public serialized map, ordered reporting/median consumers and snapshot bytes. |
| sim/tuning_trace.rs TraceBuffer open episodes | Optional observer-only mutable player episode map. | Private and skipped from world serialization; could use Vec<Option<OpenEpisode>> in a separate observer allocation pass, but retained to keep this batch focused on ordinary simulation work. Memory accounting currently explicitly counts tree nodes. |
| sim/memory.rs tree_backing and metric/player accounting | Describes retained persistent trees. | Estimator has no collection lookup/iteration affecting behavior; changing it without changing storage would make estimates wrong. |
| model/view.rs PlayerState, InventoryView, SkillsView map references | Borrowed interfaces to retained sim state maps. | Public Rust API contract; no runtime duplicate collection to modernize independently. |
| sim/social.rs gossip pairs | Genuine mutable membership plus causal ordered iteration. | Composite PlayerId pair order determines conversation receipt order; membership queried while constructing pair graph. |
| sim/social.rs required_commitment_refs | Bounded <=8 commitment IDs with existing set semantics. | Scratch only; direct scan/Vec is a possible tiny cleanup, lower value than profiled hot snapshots and offers. No serialized change. |
| sim/social.rs validate_bundle stacks/graded totals/items/facts | Sparse aggregation and duplicate rejection of caller-controlled goods. | Scratch validation preserves first invalid-good/error precedence, sum overflow behavior, and atomic two-party validation; retained rather than expand unprofiled transaction code in this batch. |
| sim/social.rs bundle_fits stacks/pantry | Mutable counterfactual holdings including incoming/outgoing goods. | Scratch sparse signed counts permit negative/overflow validation; ordered item-place sum and capacity rules preserved. |
| sim/guilds.rs group_stow/group_take unique item sets | Duplicate rejection followed by ascending-ID ownership mutation. | Scratch, caller-controlled bundle; no hash use. Ordering is causal and preserves transactional rollback. Tiny sorted Vec is possible but lower-value transaction cleanup. |
| sim/life/crafting.rs asked item totals | Sparse duplicate ingredient aggregation for availability validation. | Scratch only; no evidence this small map dominates compared with ordinary decision/episode hot collections. |
| sim/renown.rs registry deeds | Mutable sparse deed aggregation across holders, then explicit greatest confidence/lowest DeedKindId winner. | Scratch only, deterministic tie semantics; dense deed counts are an available later optimization, but many person-by-town loops would require scratch reuse to avoid replacing sparse allocation with larger repeated allocations. |
| sim/life/whimsy.rs cultured journal domains | Scratch distinct-domain cardinality for threshold >=3. | Suitable direct tiny domain scan in a future small pass; left to avoid further unrelated changes after approved batch. |
| sim/state_groups_tests.rs legacy serialized state maps | Test-only model of older snapshot schema. | Required historical wire fixture; changing it would weaken compatibility coverage. |
| sim/sheet.rs test sets, sim/storylet.rs cast uniqueness test, sim/life/whimsy.rs distinct prose test, sim/social.rs belief eviction reference sets | Test oracle collections or assertions of identity uniqueness. | Not production/performance collections. Ordered trees provide independent native references and avoid introducing hashes into banned crate source. |

### Security and contract

No persistent type, serde schema, protocol schema, save format, pack format, permission, transaction boundary, controller-visible behavior, or causal RNG/order change. The one private helper signature change (validate_conditions) changes a tree reference to a documented sorted slice; only its existing invariant-validation caller provides it. All changed scratch keys are typed integers/enums, not attacker-controlled strings, so no hash collision or randomized hasher issue exists. Bundle validation and ownership transaction trees were retained.


## worldlab and battlelab collections audit

Scope: all Rust files under crates/worldlab and crates/battlelab; baseline c2c542f.
Read AGENTS.md, docs/VISION.md, docs/ROADMAP.md. main.rs and experiments.rs audited only, root owns implementation. No formatter, dependency edits, pushes or broad gates by this lane.

### Changes

- report/fragments.rs: groups and collisions use hashbrown 0.17.1 default hasher. Keys are (DefaultHasher HTML fingerprint, byte length). Full markup equality remains mandatory for ordinary and collision buckets. Group first occurrence/repeat vectors unchanged; candidates sorted by descending byte length then complete markup before bank IDs assigned; selected ranges sorted by position. No hash table iteration affects HTML. occupied retains BTreeMap for immediate predecessor/successor interval queries.
- report/sheets.rs: BattleIndex.by_event is sorted Vec<(EventId, Vec<recorded fight index>)>, constructed from explicitly sorted event/index pairs. Event IDs are sparse durable references, so indexing max EventId would be incorrect and potentially unbounded. Lookup binary search; collected fight indices sorted/deduplicated before chips emitted. Library.known hash set is membership-only, Library.queued VecDeque still defines first mention expansion order. Library.sheets BTreeMap remains lexical serialized HTML entry order. featured now player-slot Vec<bool>, valid dense PlayerId world references only.
- report/works.rs: WorkIndex.by_event sorted sparse Vec, binary search. Reverse/dedup/reverse preserves the former map's last work for a repeated event. works source Vec retained unchanged for selection/order. between BTreeMap remains lexical text aggregation.
- report/codex.rs: NamedTerms.by_first build once/read many sorted Vec. Input whole names already lexical, first-word groups contiguous. Inner name lists keep stable descending-length order. Binary search first word; shared-name suppression and plain-word exclusions unchanged.
- report/timeline.rs: only same-day mark stack counters move to HashMap. Read/update follows original fights/works Vec, no iteration. Death by_day map and lifeline places map retained for day and location markup order.
- report/places.rs: floor-map spur count is Vec<i64> indexed LocationId; chronicle-kind row cap is Vec<usize> indexed ChronicleKindId. Both IDs dense in saved pack; both used only while traversing original content/event order.
- anomalies.rs: seen_fights and seen_episodes hash sets for duplicate validation, trace Vec retains failure order. No other change.
- progression_health.rs: seen episode hash set, no iteration.
- subsystem_health.rs: closed actor/episode hash set, row collection remains two ordered trace scans; tiny lot ancestry cycle membership uses Vec and linear contains, preserving explicit error. Other maps/sets retained.
- health.rs: duplicate seed validation hash set; requested/discovered path Vec still controls report row order.
- matrix.rs: seeds/names/overlays duplicate validation and paired seed membership hash sets. paired_baseline/paired_variant still produced by filtering original row vectors, not iterating sets.
- exercise.rs: duplicate field/budget and counter name validation hash sets. counters and budgets source Vec still determines behavior/diagnostics.
- tuning_catalogue.rs: private Types.fields outer/inner maps, fields local, functions, unique-owner map, aliases, dependencies hash maps; excluded/conflicted hash sets. Sources remain sorted path Vec, type definitions processed in original token/file order. Ambiguous owner lists are fully inserted into ordered final ReadSite BTreeSet; dependency conflict closure reaches fixed point before decisions. No unordered iteration selects one owner. Generic container type skip list adds HashMap/HashSet alongside original BTreeMap/BTreeSet so new container names do not become domain types.
- battlelab/coverage.rs: Coverage.tellers hash map; text already collects and explicitly sorts by reverse count then Teller (full tie). Coverage.keys dense pack KeyId counter Vec; distinct count counts positive entries, not total dense capacity. Teller derives Hash.
- battlelab/prose.rs: cardinality/membership sets wordings, used verbs, distinct sentences, prior five-word runs, heavy evidence become hash sets. heavy iteration only sums coverage counts, order independent. vocabulary build-once sorted/dedup Vec; vocabulary iteration remains lexical. Sentence count tree retained because first excess-repetition error is lexical.

### Tool API change

Coverage public tellers field changes BTreeMap to hashbrown::HashMap. Former public keys map replaced by private dense counters, public key_count(KeyId) -> u64 and distinct_keys() -> usize. A valid unused key returns zero. Invalid pack KeyId fails on indexing, same dense pack invariant as selected/storylet counters. All existing callers adapted; wire JSON, content fingerprint, saved-run/protocol schemas unchanged.

### Retained production trees, every use

#### worldlab report

- report.rs events in explained: ascending durable event output across tabs, caller replays requested explanations in this order.
- report.rs visited/customers/partners: ordered tiny/cohort membership and count projections; no measured hot path, retaining avoids allocating population/content-size bitmaps repeatedly or forcing hash use for small aggregate counts.
- report.rs careers: complete rank sort includes original readable name and CareerId, but table remains small and built once per tab; tree kept pending evidence of useful gain.
- report.rs earlier in by_floor: descending floor output uses reversed tree iteration.
- report.rs Page.entries and library keys: lexical key output and first-tab distinct-template groups; exact HTML order observable.
- report.rs shown per chapter; report/sheets.rs Ctx.fights shown argument; report/person/story.rs and report/places.rs transient shown: tiny cross-passage fight membership API. Chips now dedup sorted Vec first; existing interface and test fixtures retained to limit unrelated signature churn.
- report/works.rs between: lexical summaries before duration entry is appended; stable prose output.
- report/craft.rs made_in return/local map: descending grade then ascending ItemKindId determines table order and selection between good/poor.
- report/renown.rs weeks: ascending posting chronology for sparks; posted per-person map+day sets preserve week dedup and reference access; tiny weekly state. judged: stable equal-result ordering currently inherited from (kind, amount), used before sorting by magnitude/kind. Hash substitution without amount tie would change HTML.
- report/timeline.rs by_day: chronological death marks plus explicit worst-day tie; places: ascending location markup.
- report/things.rs hands and passed: only counts; small per-item histories, kept absent benchmark evidence. No dense bitmap over full player population for these small lists.
- report/fragments.rs occupied: both predecessor and successor range lookups while incrementally selecting nested elements.
- report/sheets.rs Library.sheets and entries return: lexical HTML output; VecDeque queued: first appearance and recursive library expansion order.

#### worldlab health, tuning and CLI

- health.rs histogram, per-skill living/casualties histograms, fishing counts, terminal reasons: output objects, preserve lexical serialization (serde_json also orders object keys), no extra conversion. Not hot causal simulation.
- progression_health.rs recovery categories and final category map: ordered output keys, tiny two-category aggregation, values union independent.
- subsystem_health.rs flows source/loss maps: ordered JSON output enum-name tables. labor by_activity/by_player/episode_counts: JSON object maps, includes stringified numeric player key serialization. benefits rows+inner conditions and condition_changes: Vec JSON arrays emitted ascending kind/condition order. fish/dishes/fish_meal_kinds/rods/bait: build-once small ordered authored kind sets; fish_meal_kinds ordered array explicitly observable, remaining consumers passed through shared sorted-kind interfaces. Avoid separately rewriting entire physical-flow/provenance contract without evidence.
- anomalies.rs Window locations/danger: ascending ID/delta JSON arrays. activities: JSON object counters. encounter_days: unique-day count merged repeatedly across ordered windows, small <=14 days per review window. Actor.days: range(start..end) in sliding review windows. Actor.instant: ascending skill/source candidate output.
- tuning.rs SkillTrack.sources: stable JSON object/source order. attained: tiny scale rung membership preserving prior attainment. tracks: sparse (player,skill) entries, source/header may omit skill, output skill summaries ascending player/skill; avoid dense Cartesian slots.
- tuning_catalogue.rs actual: active path-set equality; paths in copy_active_tree: stable file write/error order; sites and final out: full ReadSite sort/dedup defines catalogue output.
- client.rs ids: tiny in-view matching players, sorted unique candidates before single/ambiguous resolution. Does not consume unbounded remote input collections.
- examples/tuning_inventory.rs paths: alphabetical file coverage output.
- exercise.rs values: tiny six-counter output map and deterministic report ordering.
- matrix.rs no retained production map/set after membership changes.

#### Root-owned files, audited not edited

- worldlab/main.rs story_bindings return/local values: story-program BTreeMap input contract. print_summary counts: dense PlayerId counter candidate; root to decide. experiment_seeds seen: membership candidate HashSet. write_batch_metrics names: lexical CSV column contract, retain sorted order. evaluation counts/metric_counts/clears_by_floor: emitted output maps, retain output order. cast tally counts: HashMap candidate only because output sorted by (reverse count, full value). Actual/expected trait sets in tests: order-independent equality oracle retained.
- worldlab/experiments.rs paired indexed local map: ascending seed iteration affects bootstrap input and pairing reproducibility; names: sorted metric output. Both retain sorted order, possible sorted Vec independently reviewable. User expectation of pair seed order is stronger than mathematical order independence.
- battlelab/main.rs no collection declaration.

#### battlelab

- sweep.rs CellStats.matrix/side_wins/metrics: public serialized maps; alphabetic side and metric text; mutable merge built on original event/order traversal. Retain API/output contract. Alternative private hash accumulator would be a new wrapper and requires evidence.
- prose.rs audit counts: first lexical duplicate diagnostic; retained.
- coverage.rs no retained tree after explicit teller sort/dense counters.

#### Tests and assertions

- battlelab/tests.rs taken_by_blow return/taken and left, multi-blow actions map: fixture/check aggregation; sorted iteration gives deterministic assertion diagnostics. in_prose/in_calculation sets: equality oracle.
- worldlab/report/tests.rs shown sets: existing production shown interface; missed map/kinds set: sorted missing diagnostics; distinct/heavy sets: test independent oracle for prose coverage; keys set: link consistency oracle; ids set: uniqueness assertion. Kept independent test oracles rather than mirroring production hash/vector implementation.
- anomalies tests map fixtures and encounter day set: explicitly construct retained Window types.
- all trees inherited through super::* audited at declaration/use (health/subsystem/progression/tuning/matrix/exercise/main), not only imports.

### Hash key trust and denial-of-service boundary

Changed hash tables contain generated integers, simulation trace identities, generated report library keys, authored local CLI matrix/profile strings/paths, locally compiled Rust identifiers, or locally generated narration text. These are local offline tools, not remote adversarial request caches. Names in a hostile dossier are escaped by the report, and hash-set cardinality only processes finite locally resolved fight output. No remote endpoint added, no public adversarial web/user-token table moved off a hardened hasher. No fixed-seed hash iteration affects report content or causal run state. Fragment prehash remains original DefaultHasher; equality collision handling retained. No rustc-hash dependency or custom table wrapper added.

### Verification and measurement plan

Narrow checks once root permits CPU work: cargo check -p a2-worldlab -p a2-battlelab, worldlab library report tests, worldlab binary health/progression/subsystem/anomalies/matrix tests, tuning_catalogue tests, battlelab library tests and existing narration suites. New regressions: sparse EventId(u32::MAX) miss; reversed/repeated fight evidence chips still recorded-order; exact equal-sized fragment bank bytes independent of table iteration; hash generic container parsing; cyclic lot ancestry rejection; Coverage.key_count/distinct_keys equals full+summary sentence observations and excludes headline-only.

Root owns performance comparison. Useful bounded workloads: existing saved 200/1000-player HTML rendering against identical saved-run artifacts (byte comparison after intentional textual metadata handling); catalogue read-site scans comparing serialized sorted evidence; battle narration quality/coverage and sweep, same scenarios/seeds and complete text equivalence. Hash adoption alone is not evidence of global speedup; report construction and scan gain should be measured at full workload level. Tree output/range paths intentionally retained until benchmarks justify more complexity.

## Remaining foundation and command-layer uses

- content/runtime.rs schema name and slot duplicate sets: retained cold validation
  guards; their authored first-error order and schema checks are unchanged.
- base, protocol, allocation-audit: no map/set declarations.
- xtask: only collection names in guard diagnostics; no runtime tree declarations.
- worldlab/main.rs summary/cast/seed scratch counts: retained cold command-local
  trees in this pass; no measured bottleneck. CSV columns, story bindings, metric
  objects and clear summaries retain their public sorted output contracts.
- worldlab/experiments.rs seed indexes and metric names: retained ascending pairing
  and bootstrap input order, with sorted comparison output.

## Additional verification wording

The global working contract and project instructions now default to focused checks,
reuse existing artifacts, and require a specific uncovered integration risk or an
explicit wider-run request before workspace tests or full CI. Generic checklists
use targeted repository equivalents. Full gate success remains a separate claim.

