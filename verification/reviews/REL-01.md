# REL-01 review (structural slice)

## Contract

"Structural acceptance implies declared ranges, references and graph invariants." Campaign coverage: every
in-scope variant; all accepted body shapes. Register status: `model-proof`, `instance-proof`, `conformance`
`inconclusive`, `checker-run` `not-run`; no reviewer before this file.

## Statement

```
Body.graphFault_none : ∀ g, graphFault g = none →
    (∀ i (hi : i < g.locations.length), g.locations[i].id = i) ∧ (∀ i (hi : i < g.edges.length), g.edges[i].id = i) ∧
    (∀ e ∈ g.edges, e.src < g.locations.length ∧ e.dst < g.locations.length) ∧ (∀ l ∈ g.locations, l.levelMin ≤ l.levelMax)
Body.denseLocs_iff / denseEdges_iff : denseLocs n ls = true ↔ ∀ i (h : i < ls.length), ls[i].id = n + i
Body.graph_witness : graphFault {locations := [⟨0,1,5,none⟩, ⟨1,1,5,some 0⟩], edges := [⟨0,0,1⟩]} = none     -- no axioms
Aincrad.Content.minimal_release_instance : validateCore ⟨1,"",⟨1,"",[],timeContract⟩,"", Role.all.map (⟨r, r.filename, "0", "", r.format⟩)⟩ = ok ()
    ∧ checkRoster (rosterNames.map (·, file)) = ok () ∧ graphFault {locations := [⟨0,1,5,none⟩, ⟨1,1,5,some 0⟩], edges := [⟨0,0,1⟩, ⟨1,1,0⟩]} = none
```
Axioms: `graphFault_none` `propext, Quot.sound`; `graph_witness` none; `minimal_release_instance` standard three.
Companion negatives `no_endpoint_check_accepts_dangling_edge` and `no_density_check_accepts_sparse_ids` elaborate.

## Verdict

`weaker-than-the-contract`, declared as a slice. Is the register honest about it? Mostly yes, with two overclaims.

What is proved: a validator `graphFault` over a `Body.Graph` (locations and edges as decoded by the hand-written
reader `Body.read`) returns `none` only if identifiers are dense, every edge endpoint is a location index and every
level range is ordered. These are exactly the Rust checks `dense!(locations, edges)`, `fk!(edge.from/to,
locations)` and "location level range is reversed" in `Content::validate_integrity` (integrity.rs). I compared
the layouts: `readLoc` and `readEdge` match `LocationDef` and `EdgeDef` field for field, and the prefix layout
matches `Content`. The checks run only when the retired list is empty; otherwise the body is `.opaque`.

What the contract asks and is not proved or decoded: every other table of the world pack (monsters, encounter
tables, bosses, items, vendors, quests, ... about 40 tables); the encounter-table reference of a location
(decoded, unresolved: the instance graph carries `table := some 0` with no table in scope); edge `opens`
references and `encounter_rate ≤ 1000`; the numeric and calibration ranges; the battle, narration, story, codex
and telling bodies. These are listed in `gaps` (first four) and the status is `inconclusive`, not `pass`.

## Preconditions

`graphFault_none` is unconditional given its hypothesis, which `graph_witness` inhabits (decide). Note the
hypothesis is about the Lean `Graph`, not about acceptance by the loader.

## Weakened model

`no_endpoint_check_accepts_dangling_edge` (dangling edge accepted when endpoints go unchecked) and
`no_density_check_accepts_sparse_ids` (a location numbered 5 in a table of one; this one is a statement about the
registered `graphFault` and contains no weakened function, so it is a positive refusal example, not a weakened
variant). Missing: a level-range variant, and anything for the references the slice does not decode.

## Implementation mapping

`a2_content::Content::validate_integrity` (crates/content/src/integrity.rs) and `LoadedPacks::new`; reader wired
through `headerFault` (Release.lean:395) for the world pack only. Conformance recipes run in this review, both
sides `invalid-runtime-content-world`: `body-location-id-not-dense`, `body-edge-id-not-dense`,
`body-edge-to-missing-location`, `body-level-range-inverted`; `control-shipped` agrees (3 of 3 steps).
Check-order difference (informational): Rust tests the level range before the edge endpoints; `graphFault` tests
endpoints first. Both refuse with the same class when both faults are present; fault names differ.

## Findings

1. No theorem connects loader acceptance to the validator (medium). `inspect s = ok a → ∀ g, Body.read world =
   graph g → graphFault g = none` is neither stated nor proved; `grep` finds `graphFault` used only in the
   definition of `headerFault` and in `minimal_release_instance`. The claim "structural acceptance implies" is
   thus about the validator, with the wiring by reading. It is provable by unfolding `afterPayloads`.
2. `minimal_release_instance` is not an instance of a release (medium for the evidence class). It is a conjunction
   of three validators on three unrelated hand-built values. The manifest declares eight payloads of length 0, so
   its world payload is the empty file, which the same model refuses (`Pack.headerError .world empty =
   some pack-decode-world`, evaluated); its engine `semantics := ""` and entry digests `""` are not digests
   (`decodeManifest` would reject them). The graph is a Lean literal, not decoded from any bytes. R2 defines
   `instance-proof` as "one exactly identified formal input"; the register gap sentence "a minimal release is
   checked in the kernel" overstates it. Correction: rename it to what it is (three sub-validator witnesses) or
   build one input: a byte literal for a minimal world pack with a two-location graph, and prove
   `Body.read bytes = graph g` by `decide`.
3. Coverage is the location graph only and the register sentence is the whole contract (low, declared). The
   `statement` should be narrowed or prefixed "location graph of the world pack" in the contract-of-record so the
   `formal` list is not read as the sentence. `depends` lists `Layout.*`, so changes to the generated layouts
   will invalidate the slice (good).
4. `instance-proof` and `checker-run` are named in `evidence` for a slice that has neither the showcase body nor a
   checker run (low); statuses are honest (`inconclusive`/`not-run`).
