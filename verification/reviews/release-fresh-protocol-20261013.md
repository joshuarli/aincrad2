# Fresh release statement review

Reviewer: `RV-protocol-fresh-20261013`. Subject: `984f2d77cd07aa6ca39dddf083f56fa33d04b0c8`.
This is an independent X12 review of REL-01 through REL-12 and the new closed battle
instances. Before completing findings I read the campaign in full, the public release
contract rows and their registered Lean definitions/statements/proofs. I did not read
Rust, corpus files, generators, extraction inventories or earlier reviews. The campaign
and register mention historical findings; those mentions were not used as evidence.

The listed proofs are coherent for their stated mathematical slices. They do not prove
whole shipped-release validity. No closing release was nominated or read in this review.
The historical identity constants in `Content.ShowcaseEvidence` are not a qualification
of the closing subject. The extraction census in the contract register was not independently
recounted here.

## Exact scope and outstanding obligations

| Contract | What the reviewed formal evidence establishes | What remains outside it |
|---|---|---|
| REL-01 | `graphFault_none` gives dense location/edge IDs, endpoint bounds and ordered level ranges; body-plan checks add selected anatomy bounds. | Encounter-table references, all remaining world content, other pack bodies, nonempty retired-ID lists, whole-release structural acceptance. |
| REL-02 | `planFault_none` gives part-count bounds, capacity totals, selected tag/tissue bounds, positive integrity, parent bounds/root reachability and species-body bounds. | Source/target/effect/material compatibility and declared survival semantics. The theorem's conclusion also omits some checks present in `planOk`, including survival-tag, stump-treatment and capacity-contribution bounds. |
| REL-03 | `mirrorFault_none` establishes name membership and exactly one species per listed monster name; `stampFault_none` establishes equality of two optional stamps. | Distinct monster IDs, item mirrors, boss/world links, all six calibration stamps and absent-stamp authenticity. Header fingerprints assume canonical retained pack encodings. |
| REL-04 | The event-accounting machine charges presented items/bytes exactly, enforces limits, stops at its first failure and shares totals across concatenated traces. | The real decoder emits every required charge before construction, its events are properly nested, and its six actual pack traversals match this abstraction. This is not a pack decoder proof. |
| REL-05 | Unknown-key/integer-domain helper properties, manifest-core checks, a conditional whole-document property, and freshness/fold lemmas. | Number/string/UTF-8 token correctness, actual partial-reader duplicate rejection, typed controls, all pack-body rejection and trailing bytes. `buildMembers_nodup` proves a helper the reader does not use. |
| REL-06 | Equal successful canonical encodings determine equal normalized JSON values; member permutations preserve text for distinct keys; UTF-16 key order is proved. | Fidelity to production encoding and byte extraction, which require implementation evidence. Duplicate-key rejection belongs to the parser; integer acceptance is restricted to magnitude at most `2^53-1`. |
| REL-07 | Successful modeled roster/payload reads bind the retained bytes to declared length/digest and allowed regular-file names. | Filesystem race behavior and listing uniqueness. `checkRoster_ok_iff` permits repeated listing names; exactly nine distinct physical entries needs the actual-directory-list assumption. |
| REL-08 | Successful `inspect` parses the two JSON payloads and frames/archives the same retained payload list; archived manifest bytes have the retained manifest digest. | Actual execution/archival I/O refinement, immutability/race assumptions and full body decoding. The theorem does not itself conclude `parseManifest a.manifestBytes = .ok a.manifest`; that relationship is enforced by `inspect` but needs a connecting statement if exported as evidence. |
| REL-09 | `load` is inspection followed by complete host-descriptor equality, including contract, source, features and time. | The host descriptor's authenticity, approved-engine nomination and full content compatibility beyond the inspect slice. |
| REL-10 | No registered theorem. | The entire loading/no-fallback/no-RNG/no-scheduling obligation. |
| REL-11 | `validateCore_ok` establishes manifest role format/length rules. | Encode/decode round trips, snapshots, checkpoint suffix preservation and incompatible-save rejection. |
| REL-12 | Manifest/payload subject binding in the inspect slice; two closed instance predicates; a separate executable checker compares selected terms with historical bytes. | Closing-subject extraction fidelity, whole-input coverage, proof/checker identities and dossier/result rebinding. Neither instance theorem mentions release bytes or a release identity. |

The current inconclusive/not-run statuses of full REL-01/02/03/05/10/11/12 should remain.
Passing REL-04/06/07/08/09 model slices must retain the qualifications above; they are not
universal implementation or shipped-release proofs.

## Findings

`RP-R01` — The named `minimal_release_instance` is a conjunction of three disconnected
validator witnesses: an eight-role zero-length core, a roster and a separately supplied
location graph. It contains no `Snapshot`, retained pack bytes or successful `inspect`/
`load`. Its empty battle payload fails the pack header decoder. Calling it an instance
proof of an accepted minimal release overstates the theorem. Keep the theorem as a
component witness, or supply a complete retained-byte accepted-release witness. The
high-impact inspect/load hypotheses have no closed accepted-directory witness among the
registered statements inspected here; successful core/roster witnesses do not discharge
that obligation.

`RP-R02` — `showcase_plan_instance_valid` proves exactly
`planOk 302 9 showcasePlanInstance = true`; `illfang_bridge_instance_valid` proves exactly
`bossBridgeOk 302 184 71 166 675 illfangBridgeInstance = true`. Both have no hypotheses,
and both are satisfiable by kernel evaluation. The first checks one seven-part literal's
structure/totals, not anatomical survival behavior. The second checks one literal's ID
bounds, initial/decreasing phase thresholds and sentinel/add constraints, not world
mirrors, pattern/drop names or carried weapons. `ShowcaseEvidence` compares decoded terms
and predicates to one historical battle payload at runtime. That is separate checker-run
evidence; its bytes and checker executable were not run or qualified here. It cannot bind
these proofs to a newly nominated release.

`RP-R03` — New bridge validity is not connected to generic release acceptance.
`bridgeBossFault_none` proves each selected bridge satisfies its boolean predicate, but
`planFault` and `Release.crossFault` do not call `bridgeBossFault`. A view can pass body
validation with an invalid bridge. This agrees with the register's explicit selected-
instance scope, but blocks any claim that generic accepted releases have valid bridges.
Add a contract mapping for the bounded bridge predicate if its generic lemma is credited;
do not use it to close semantic compatibility.

`RP-R04` — Name-based mirror checks cannot establish ID correspondence without a
distinct-name premise: two listed world names `a,a` pass against one species mirroring
`a`. World monster IDs are discarded by this projection. Dangling encounter tables are
also accepted by `graphFault`. These are omitted obligations, not discovered production
defects. The accounting machine similarly accepts an unbalanced close/leave trace; a
well-formed actual-decoder trace is an external coupling assumption, not a consequence
of `accepted_within_limits`.

`RP-R05` — Retained-byte and descriptor proofs are not circular: acceptance is a
computation's success, and the consequences follow its checks. However, `Snapshot`
permits inconsistent metadata/listings/bytes, while its theorem boundary assumes a real
single directory observation. Make listing uniqueness, coherent retained-file observation
and trusted-parent/immutable-buffer assumptions explicit wherever exact physical roster
and resource limits are credited. No digest equality theorem establishes content equality.

## Approval of the changed semantic closures

I approve an integrator-controlled fingerprint refresh, against this reviewed subject,
for exactly these eight current statements at their bounded scopes:

- `Aincrad.Content.Battle.planFault_none`: selected body structure and species-body bounds.
- `Aincrad.Content.Battle.plan_witness`: one satisfiable single-part view; no bridge validity.
- `Aincrad.Content.afterPayloads_ok`: retained-list/frame/document associations after checks.
- `Aincrad.Content.inspect_accepted`: modeled manifest/core/roster/payload bindings.
- `Aincrad.Content.inspect_uses_one_read`: the retained document/frame/archive associations.
- `Aincrad.Content.load_ok_iff`: inspection plus full descriptor equality.
- `Aincrad.Content.inspected_is_not_approved`: descriptor mismatch refuses execution approval.
- `Aincrad.Content.load_requires_exact_compatibility`: host descriptor fields match the model.

The new `View` counters/bridge fields expand their transitive dependency closure without
discharging whole-release semantics. No registry or fingerprint was changed by this
review. The integrator should record this scope approval, refresh only the affected
fingerprints and rerun the audit; another definition/statement change needs another review.

## Independent kernel challenges and controls

The following complete source is retained here and was compiled outside the accepted
model and registry. It is not a corpus fixture, and no source corpus informed it.

```lean
import Aincrad.Content.Release
import Aincrad.Content.Canon
import Aincrad.Content.Decode

namespace FreshReleaseReviewer
open Aincrad.Content

theorem graph_accepts_dangling_encounter_table :
    Body.graphFault { locations := [⟨0, 1, 5, some 65535⟩], edges := [] } = none := by
  decide

theorem bridge_names_are_unchecked :
    Battle.bossBridgeOk 302 184 71 166 675
      { Battle.illfangBridgeInstance with mirrors := "no-world-boss", patterns := [("no-world-pattern", 101)], drops := [(20, "no-world-item")] } = true := by
  decide

def invalidBridge : Battle.BossBridge :=
  { Battle.illfangBridgeInstance with species := 184 }

def bridgeView : Battle.View :=
  ⟨302, 9, 675, 166, 71, [Battle.showcasePlanInstance], [], some [invalidBridge], none⟩

theorem body_validation_does_not_validate_bridge :
    Battle.planFault bridgeView = none ∧
    Battle.bridgeBossFault bridgeView = some "boss-bridge" := by
  decide

theorem duplicate_listing_is_accepted :
    checkRoster ((manifestName, Kind.file) :: rosterNames.map (fun n => (n, Kind.file))) = .ok () := by
  rw [checkRoster_ok_iff]
  constructor
  · intro e he
    rcases List.mem_cons.mp he with rfl | he
    · exact ⟨by decide, rfl⟩
    · obtain ⟨n, hn, rfl⟩ := List.mem_map.mp he
      exact ⟨hn, rfl⟩
  · intro n hn
    exact ⟨(n, Kind.file), List.mem_cons_of_mem _ (List.mem_map.mpr ⟨n, hn, rfl⟩), rfl⟩

theorem minimal_certificate_does_not_load_empty_battle :
    validateCore
      { format := 1, id := "", recipe := "", engine := ⟨1, "", [], timeContract⟩,
        entries := Role.all.map fun r => ⟨r, r.filename, "0", "", r.format⟩ } = .ok () ∧
    Pack.headerError .battle ByteArray.empty = some (.packDecode .battle) :=
  ⟨core_witness, by decide⟩

theorem positive_instances :
    Battle.planOk 302 9 Battle.showcasePlanInstance = true ∧
    Battle.bossBridgeOk 302 184 71 166 675 Battle.illfangBridgeInstance = true :=
  ⟨Battle.showcase_plan_instance_valid, Battle.illfang_bridge_instance_valid⟩

theorem broken_parent_is_rejected :
    Battle.planOk 302 9
      { Battle.showcasePlanInstance with
        parts := Battle.showcasePlanInstance.parts.modify 0 (fun p => { p with parent := some 0 }) }
      = false := by
  decide

theorem wrong_bridge_species_is_rejected :
    Battle.bossBridgeOk 302 184 71 166 675 invalidBridge = false := by
  decide

theorem shared_budget_control :
    Decode.runAll ⟨10, 3, 100, 8⟩ [Decode.zeroSeq 2, Decode.zeroSeq 2] = .error .totalItems :=
  Decode.shared_budget_is_shared.2

theorem duplicate_monster_names_are_not_distinct_ids :
    Battle.mirrorFault ["a", "a"] [⟨"A", 0, some "a"⟩] = none := by
  decide

theorem accounting_accepts_unbalanced_trace :
    Decode.run ⟨10, 3, 100, 8⟩ {} [.close, .leave] = .ok {} := rfl

theorem canonical_control :
    Json.encode (.obj [("b", .int 1), ("a", .int 2)]) =
    Json.encode (.obj [("a", .int 2), ("b", .int 1)]) := by
  apply Canon.encode_member_order_invariant
  · exact List.Perm.swap _ _ []
  · decide

#print axioms graph_accepts_dangling_encounter_table
#print axioms bridge_names_are_unchecked
#print axioms body_validation_does_not_validate_bridge
#print axioms duplicate_listing_is_accepted
#print axioms minimal_certificate_does_not_load_empty_battle
#print axioms positive_instances
#print axioms broken_parent_is_rejected
#print axioms wrong_bridge_species_is_rejected
#print axioms shared_budget_control
#print axioms duplicate_monster_names_are_not_distinct_ids
#print axioms accounting_accepts_unbalanced_trace
#print axioms canonical_control
end FreshReleaseReviewer
```

Verification: targeted `lake build Aincrad.Content.Battle Aincrad.Content.Release
Aincrad.Content.Decode Aincrad.Content.Canon Aincrad.Durability.Protocol` passed. Compiling
the above as `.work/tmp/ReleaseFreshChallenges.lean` with `lake env lean
--root=../../.work/tmp -o ../../.work/tmp/ReleaseFreshChallenges.olean
../../.work/tmp/ReleaseFreshChallenges.lean` passed; all 12 theorem axiom reports contain
only the allowed `propext`, `Classical.choice`, `Quot.sound`, or no axioms. Fresh kernel
replay uses `LEAN_PATH=<worktree>/.work/tmp:$LEAN_PATH leanchecker --fresh
ReleaseFreshChallenges` inside `lake env` and exited 0. No production build, corpus/suite run, storage
drill, nominated-release checker run or full verification gate was performed.

Trust boundaries: approved specification meaning; Lean/kernel/toolchain; BLAKE3 and
subject association; generated schema fidelity; partial-reader runtime fidelity; compiler
and adapter fidelity; real directory observations and immutable buffers. No new dependency,
production contract or accepted model changed.
