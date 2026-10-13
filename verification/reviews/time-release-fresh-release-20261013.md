# Fresh release statement review

Reviewer: fresh X12 lane `review-time-release`, pinned input `de85239d8b14701f183a30fc926c7421a12b908f`.

Independent inputs: public campaign REL-02/11 and evidence-class rules, `contracts/release.json`, `Content.WorldSave`, `Content.Release`, and the required battle reader/bridge definitions. Findings preceded all access to Rust, corpus, generators, or prior reviews; none of those artifacts was used for this review.

Disposition: approve the exact five new entries and six explicitly examined changed old closures below, as slices. This does not approve full REL-02 or REL-11, whole-world snapshots, canonical postcard state, complete pack semantics, production conformance, extraction identity, or a closing release. The current full obligations remain inconclusive.

The world-save model reads eight header bytes: exact ASCII A2SV and uint32 little-endian version 77. Bodies are opaque ByteArrays. `truncated_header_is_refused` proves only the empty input, not the entire family of truncated lengths; the independent seven-byte witness below supplies an additional case but does not enlarge that registered theorem. `format_is_the_supported_world_save_version` is a local constant equality, not a theorem about the production constant. `parse_preserves_state_slice` preserves a byte slice under satisfiable size, magic, version and acceptance premises. Acceptance is redundant given the other premises, not circular: the implementation constructs the Frame from the extracted suffix. `parse_rejects_unsupported_version` rejects any supplied unsupported decoded version under a present valid magic header. Wrong magic has precedence over version checking.

Empty bodies and arbitrary invalid postcard payloads are accepted as frames. There is no body length, checksum, content fingerprint, schema or canonical-state field. The payload counterexample below is therefore a model-boundary witness, not a decoder bug. No encode function or encode/decode inverse is proved by these entries. No migration is modeled.

`crossFault_none_requires_battle_bridge` inspects the separate condition that battle reading returned a particular View and establishes that its bridge validator returned none. Its acceptance premise is the executable decision tree, whose bridge check is actually reached after plan validation. It does not merely assume bridge validity under another name. Crucially, `crossFault` returns none if battle reading fails; the successful-read premise cannot be removed. Full inspection separately runs headerFault first, so crossFault is not a stand-alone decoder. The conditional reader-failure control below establishes that distinction. A closed kernel witness of Battle.read succeeding together with crossFault acceptance was not obtained: the reader depends on opaque partial functions. Structural View controls below prove semantic-check satisfiability, not byte extraction or complete inspection satisfiability.

The bridge validator rejects absent bridges and out-of-range species, sentinel, doctrine, status, equipment and pattern/drop tags. It requires nonempty phase lists, initial threshold 1000, strictly decreasing later thresholds in 1..999, and the local adds/sentinel constraints. A present empty boss list is valid. Valid Illfang and a nonempty View are genuine positive controls; wrong sentinel, threshold and species are paired negative controls. Plan-only validation misses a wrong bridge, which is the cheapest weakened control for the newly added bridge check. Pattern labels, item names, mirror strings, duplicate boss identities and world-side consistency are not checked. The forgotten-fields witness below deliberately changes these strings while retaining structural acceptance. No ability source/target/effect/material/survival semantics follow.

I examined the changed Release closure from crossFault through afterPayloads, inspect, and load, together with the six old theorem statements and proofs. `afterPayloads_ok` identifies the passed manifest and retained byte list, parsed documents and framed bytes; it does not prove that supplied manifest bytes parse to the supplied manifest. `inspect_accepted` establishes validated manifest identity, roster and payload bindings. `inspect_uses_one_read` establishes retained documents, frame construction and archive payload/manifest bytes, but its conclusion still does not bind the typed manifest to parsing the archived manifest bytes. No filesystem race, cryptographic injectivity, or canonical postcard claim follows. `load_ok_iff` and `inspected_is_not_approved` enforce full descriptor equality, while `load_requires_exact_compatibility` gives the enumerated source, feature, contract and time relations. Adding the bridge rejection changes these hypotheses' acceptance domain, not these retained-byte or compatibility conclusions. That is the reason for the six fingerprint changes.

This approval concerns exactly those six closures and the five additions. It authorizes no mass refresh of other registry entries. A scoped audit of all 21 Content.Release entries found only the six changes named below; the other 15 had matching fingerprints and were not independently re-approved. The four Time.Session changes are approved separately. No old Content.Battle fingerprint update is authorized by this document.

Exact new approved fingerprints:

```text
Aincrad.Content.WorldSave Aincrad.Content.WorldSave.truncated_header_is_refused 9946b65726df7b2c4c76e0830e483e2121bff2bc915778743b443be6bc32b4c3
Aincrad.Content.WorldSave Aincrad.Content.WorldSave.format_is_the_supported_world_save_version 31b1c3f08c8acf28cf857b424efb47d8bb912f8bf2a90e8e6ca152535826a24d
Aincrad.Content.WorldSave Aincrad.Content.WorldSave.parse_preserves_state_slice deb65fa9693c14f84c7d3862e8f63f1c7c26093bbd025fc74a08bff3cd325630
Aincrad.Content.WorldSave Aincrad.Content.WorldSave.parse_rejects_unsupported_version a2701552e6e64b616072e3bd2bb6a905976ccbc9dd00b6a4c34ab52322f16e5b
Aincrad.Content.Release Aincrad.Content.crossFault_none_requires_battle_bridge a06dfc92568215687a86ab185591b8961cdab0d3fdc9ec050e1c99e13d2d3176
```

Exact replacements approved for the six old changed shared-registry entries:

```text
Aincrad.Content.Release Aincrad.Content.inspect_accepted 6dc2690044067ab0ad54771a86d12b45093115bb8d69bc45c90fae6cdc6f8c8b
Aincrad.Content.Release Aincrad.Content.inspect_uses_one_read cfae46f64337354bc69659277b66f0c0547e6bf3d7777c4477fce06118180d25
Aincrad.Content.Release Aincrad.Content.load_ok_iff 4be4a0ef0b948ca592561648bdd4c5dcbd66f10b2ce11cd5ecbfb3e6f55846cd
Aincrad.Content.Release Aincrad.Content.inspected_is_not_approved d5f23520f3bb68d5206503a801c39c3147b00cb69d127918b343c1dbd048aae7
Aincrad.Content.Release Aincrad.Content.load_requires_exact_compatibility 641586d783c3b35f7900af8e856d082454d458d6f3567ceea04dc4deaa79885b
Aincrad.Content.Release Aincrad.Content.afterPayloads_ok 65833ed91b6fe1d7c07e51cf2a9fad84501267d5cbf7e50e1122dbd8aa107d88
```

Retained independent controls, outside the accepted import and registry closure:

```lean
import Aincrad.Content.Release
open Aincrad.Content
namespace FreshReleaseReview
set_option maxRecDepth 2048
def header : ByteArray := ByteArray.mk #[65, 50, 83, 86, 77, 0, 0, 0]
theorem empty_body_positive :
    WorldSave.parse header = .ok ⟨77, ByteArray.empty⟩ := by rfl
theorem opaque_payload_positive :
    WorldSave.parse (header ++ ByteArray.mk #[255]) = .ok ⟨77, ByteArray.mk #[255]⟩ := by rfl
theorem seven_bytes_refused :
    WorldSave.parse (ByteArray.mk #[65, 50, 83, 86, 77, 0, 0]) = .error .truncatedHeader := by rfl
theorem wrong_magic_refused :
    WorldSave.parse (ByteArray.mk #[0, 50, 83, 86, 77, 0, 0, 0]) = .error .wrongMagic := by rfl
theorem old_version_refused :
    WorldSave.parse (ByteArray.mk #[65, 50, 83, 86, 76, 0, 0, 0]) = .error (.unsupportedFormat 76) := by rfl
theorem high_version_byte_refused :
    WorldSave.parse (ByteArray.mk #[65, 50, 83, 86, 77, 0, 0, 1]) =
      .error (.unsupportedFormat 16777293) := by rfl
theorem no_magic_check_is_weaker :
    WorldSave.versionOf (ByteArray.mk #[0, 50, 83, 86, 77, 0, 0, 0]) = some 77 := by decide
def view : Battle.View :=
  { tagCount := 302, capacityCount := 9, equipmentCount := 675, statusCount := 166,
    doctrineCount := 71, bodies := [Battle.showcasePlanInstance],
    species := List.replicate 184 ⟨"species", 0, none⟩,
    bridgeBosses := some [Battle.illfangBridgeInstance], stamp := none }
theorem bridge_positive : Battle.bridgeBossFault view = none := by decide
theorem plan_positive : Battle.planFault view = none := by decide
theorem species_bound_negative :
    Battle.bossBridgeOk 302 184 71 166 675 { Battle.illfangBridgeInstance with species := 184 } = false := by decide
theorem sentinel_bound_negative :
    Battle.bossBridgeOk 302 184 71 166 675 { Battle.illfangBridgeInstance with sentinel := some 184 } = false := by decide
theorem threshold_negative :
    Battle.bossBridgeOk 302 184 71 166 675 { Battle.illfangBridgeInstance with
      phases := [⟨none, 1000, 6, 0, 0, none⟩, ⟨none, 1000, 7, 0, 0, none⟩] } = false := by decide
theorem plan_only_misses_bridge :
    let bad := { view with bridgeBosses := some [{ Battle.illfangBridgeInstance with species := 184 }] }
    Battle.planFault bad = none ∧ Battle.bridgeBossFault bad = some "boss-bridge" := by decide
theorem forgotten_strings_are_not_semantic_validation :
    Battle.bossBridgeOk 302 184 71 166 675 { Battle.illfangBridgeInstance with
      mirrors := "nonexistent", patterns := [("", 101), ("", 101)], drops := [(20, "missing item")] } = true := by decide
theorem cross_fault_is_not_a_decoder (bytesOf : Role → ByteArray)
    (readFails : Battle.read (bytesOf .battle) (Pack.headerLen .battle) = none) :
    crossFault bytesOf = none := by simp [crossFault, readFails]
end FreshReleaseReview
```

Verification: targeted Lake build and the five-entry scoped registry/axiom audit passed. The scoped old Content.Release/Time.Session audit rejected exactly ten stale fingerprints (six release and four time), with no outside-policy axiom rejection. `--print` displayed the elaborated statements, closure sizes and permitted axioms; it is not a fingerprint-acceptance check. Both `leanchecker --fresh Aincrad.Content.WorldSave` and `leanchecker --fresh Aincrad.Content.Release` exited 0. The independent control block above passed `lake env lean --stdin` after extraction by `awk`: ordinary kernel `rfl`, `decide`, and `simp`, with no added axioms. Initial controls failed on the absence of Except equality decisions, default recursion limits for replicated species, and opaque partial reader evaluation; the successful correction uses direct definitional equality for frames, a larger recursion allowance for the same 184 species, and the explicitly conditional reader-failure theorem. It introduces no native evaluation. An accepting audit over the exact eleven entries extracted from this document passed, including the six replacement fingerprints, with zero axioms outside `propext`, `Classical.choice`, `Quot.sound`. No model, register, registry, or imports were edited; no native Rust build, corpus, suite, or parked Queue retry was performed.
