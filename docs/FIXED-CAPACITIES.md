# Bounded sequence contracts

The audit starts at `2899eab993644e93631bc9e9b0aa050eaeb733ab`. At that pin production used twelve distinct inline capacities:
3, 4, 6, 7, 8, 16, 32, 47, 48, 49, 63 and 64. The four lifecycle receipt
lists formerly using 49 are replaced by growable sequences: a raid has at most 48
pending signers, but withdrawals permit more historical signers. The remaining
production capacities (eleven distinct values) are 3, 4, 6, 7, 8, 16, 32, 47, 48, 63 and 64.
The inventory covers 54 original concrete production instantiations, including
45 native receipt fields. Replacing four receipt fields leaves 50 concrete
instantiations and 41 native receipt fields. Generic implementations and test-only
instantiations are excluded from those counts. There are no production aliases
hiding another `FixedVec` instantiation.

`FixedVec::push`, `insert`, `extend`, collection and array conversion panic on
excess elements. `try_push` returns the rejected element without changing the
sequence; `TryFrom<Vec>` returns an oversized vector intact. Serde decode rejects
oversized sequences rather than truncating them. Serialization remains the same
ordered sequence as `Vec`, in JSON and postcard; capacity is absent from the wire.
These failures indicate a violated producer invariant or unsupported input, not
a game action that silently loses actors.

| Capacity and owners | Origin and producer bound | Exceeded-bound behavior |
|---|---|---|
| 3: `MindStatus.goals`, native `Mind.goals` | Design limit of three concurrent goals; `agent/careers.rs` admits sorted proposals only while fewer than three goals are held. | Fourth direct push panics; decoded observation/state rejects it. |
| 3: `IntentionStatus.reasons` | Explanation design limit: `agent/scoring.rs::top_reasons` retains the three largest absolute utility contributions. | Excess direct construction or decode fails. |
| 3: `StoryletOffer.cast` | Content limit: three authored roles in addition to the separately recorded anchor; Cardinal checks `storylet.roles.len() <= 3`. | Invalid authoring is rejected; a malformed receipt panics. |
| 4: `IntentionStatus.assumptions`, `agent/methods.rs::assumptions` return | Deliberation design limit: sorted relevant beliefs retain the four most consequential plan assumptions. | Excess direct construction or decode fails. |
| 4: `SecretSlipped.listeners` | Existing witness projection: `MAX_SLIP_WITNESSES = 4`; everyone present still receives the fact, while the receipt names four listeners. | Producer bounds the projection; excess direct receipt construction panics. |
| 4: `CookOffWon.rivals`, local judging scratch | Existing result projection: the winning entry plus the next four ranked rivals; `entrants` separately records the complete count. | Producer uses `skip(1).take(4)`; excess direct receipt construction panics. |
| 6: `PartyFormed.members`, `PartyHunt.members` | Game party limit: six members including the leader and pending invitations; `validate_party_join` refuses a full party and restore validates the same sum. Hunting emits `PartyHunt` only for an active, unsuspended party episode; a retained party handle during a raid does not select this receipt. | Joining returns `PartyFull`; malformed direct receipt/decode fails. |
| 7: `FeastShared.cooks`, local sharing scratch | Existing contributor projection: one separately named cook plus seven other contributing cooks; `servings` records the complete serving count. | Producer uses `skip(1).take(7)`; excess direct receipt construction panics. |
| 8: `IntentionStatus.steps` | Content and deliberation limit `MAX_INTENTION_STEPS = 8`, including expanded submethods. Cardinal validates authored/expanded size, and binding/materialization assert the same budget. | Unsupported authoring is rejected; invalid direct construction or expanded plan panics; decode rejects it. |
| 16: `HouseEventHeld.patrons` | Existing named-attendee projection: `life/tavern.rs::hold_event` records the first sixteen patrons; the complete attendance still drives the event. | Producer uses `take(16)`; excess direct receipt construction panics. |
| 32: instrumentation `Touched.inline` | Storage choice, with no semantic maximum: `try_push` spills every additional key into `Touched.overflow: Vec<GateKey>` in insertion order. | No capacity rejection or lost tally; allocation failure remains an integrity failure. |
| 47: `FloorReached.companions`, `BossCleared.raiders` | Derived from the forty-eight-person raid limit with one pioneer/raid leader recorded separately. | Full raids fit; malformed direct receipt construction panics. |
| 48: fight, raid, hunting, exploration, rest and travel receipt lists below | Game raid limit of forty-eight pending signers including the organizer. Parties have only six members. `reply` refuses the forty-ninth pending signer; formed raids derive from those pending obligations. | Admission returns `PartyFull`; oversized direct receipts/decode fail. |
| 63: `ExpeditionEnded.members` | One separately recorded leader plus a group role whose authored schema permits sixty-four people in total; ordinary expeditions derive from parties/raids and are at most forty-eight. This retains the existing content contract's spare room. | Malformed direct receipt construction panics. |
| 63: household receipt lists and `StoreEmptied.owners` below | Derived from the content limit of sixty-four occupied beds, minus the separately recorded primary tenant. `DwellingDef::validate_beds` enforces this in authoring, decoded packs and direct world construction. Owners named by `move_out` are a subset of the other current tenants. | A pack above sixty-four beds is rejected; full homes fit; excess direct receipts/decode fail. |
| 64: dungeon and countryside receipt lists below | Existing authored actor-group limit of sixty-four, covering the complete party/raid group (at most forty-eight). This is a declared content capability, not a population cap or a truncation rule. | Excess direct receipts/decode fail; no producer drops a group member. |
| Former 49: lifecycle participant lists | No valid fixed derivation: pending raid capacity does not bound withdrawn signers. Lists now grow to the roster-derived bound of 65,534 distinct *other* people. `terminal_obligation` excludes its primary actor, sorts and deduplicates historical obligation owners, proposer and recipient. | No arbitrary lifetime signup refusal. Recorder checks the explicit schema bound; invalid actor references remain integrity failures. |

All receipt names below come from the shared native schema macro. The authoring
compiler compares each corresponding authored schema with this native contract.

| Capacity | Complete native receipt field inventory |
|---|---|
| 48 | `FightFought.members`, `FightComeback.who`, `FightCollapse.companions`, `FightRout.who`, `SlippedPast.who`, `BossAttempt.raiders`, `BossRetreat.raiders`, `BossSurprise.raiders`, `Explore.explorers`, `Hunt.hunters`, `HuntEpisode.hunters`, `RaidFormed.raiders`, `Rest.resters`, `Retreated.retreaters`, `Travel.travelers`, `TravelArrived.travelers` |
| 63 household | `HouseholdFormed.housemates`, `HouseholdSplit.housemates`, `RentMissed.housemates`, `Evicted.housemates`, `HomeFurnished.housemates`, `StoreEmptied.owners` |
| 64 | `TrapSpotted.spotters`, `RoomFound.discoverers`, `RoomRested.resters`, `ChanceStranger.travelers`, `ChanceCollapse.diggers`, `ChanceSpring.drinkers`, `ChanceCache.finders`, `Forage.foragers`, `Stalk.stalkers` |
| Growable | `CommitmentBroken.wronged`, `CommitmentKept.beneficiaries`, `CommitmentVoid.participants`, `CommitmentWithdrawn.participants` |

A second producer defect used a retained, suspended party handle to classify a raid
hunt as `PartyHunt`, whose six actors cannot hold a lawful larger raid. Raid hunt
episodes now use `HuntEpisode` with their complete roster and do not increment the
suspended party's hunt count. The raid classification is captured before encounters
can dissolve that raid and restore its parties. Ordinary party episodes retain
their receipt and counter behavior. This also deliberately corrects previously
misclassified raid hunts of six or fewer people; it is an observable event/counter
change, not merely a capacity change. Keeping `PartyHunt` at six preserves the
shipped three-person recurring-party observer's twenty possible combinations.

The witness, rival, contributor and patron projections are pre-existing gameplay
recording rules. This change neither extends nor truncates them. Conversely,
commitment lifecycle receipts describe the complete historical participant set;
they must not adopt one of those projection rules.

Chronicle and story group schema maxima now use `u16`, matching the existing
population domain. The four lifecycle schemas use 65,534 because their primary
actor is excluded from their deduplicated group. One-person story bindings traverse
every actual member linearly; multiple-member bindings retain the existing named
refusal when their possible combinations exceed 64. No participant is dropped to
meet that recognition budget. Existing chronicle event actor sequences already
use `Vec<PlayerId>`; the event encoding is unchanged.

## Focused evidence

The first two bug regressions were added and run before the repairs, in the working tree
based on `2899eab9`. Other handoff edits were already present, but neither defect's
producer/recognition contract had changed:

- `/home/josh/.cargo/bin/cargo test -p a2-sim --lib replacement_raid_signers_retain_every_historical_participant_in_receipts`: one failure, `fixed vector capacity exceeded`, on the fiftieth replacement signer's withdrawal. Compile 43.92 s; test 2.05 s.
- `/home/josh/.cargo/bin/cargo test -p a2-story --lib a_single_group_binding_preserves_every_member_past_the_combinatorial_budget`: one failure, because a one-member binding of a group with declared maximum 65 exceeded the former 64-choice budget. Compile 1.57 s; test below 0.01 s.

A later caller audit added and ran the seven-person raid-hunt regression before
the producer repair, using the current test artifact directly:

- `target/debug/build/a2-sim/a2bdbfd80c5f9a0f/out/a2_sim-a2bdbfd80c5f9a0f social::tests::a_raid_hunt_with_a_suspended_party_records_every_raider --exact --nocapture`: one failure, `fixed vector capacity exceeded`, after the lawful hunt action was accepted. Test 2.07 s.

After the repairs, these exact commands passed in the ordinary debug profile.
The group/schema commands use world pack format 65 and story format 6. No release
build, workspace test gate, portability campaign or full-year run was performed.

| Command (prefix `/home/josh/.cargo/bin/cargo test`) | Result |
|---|---|
| `-p a2-base --lib fixed_vec` | 5 passed; all twelve historical capacities plus zero accept their maximum and reject an excess value intact. |
| `-p a2-protocol --lib bounded_sequence_tests` | 2 passed; JSON bytes and negative decode at every historical capacity plus zero. |
| `-p a2-model --lib capacity_tests` | 1 passed; 65 distinct keys spill after 32 inline entries, retain every count and drain exactly once. |
| `-p a2-story --lib` | 9 passed; the new regression now enumerates all 65,534 members, while existing multi-member complexity refusals remain covered. All tests complete in 0.12 s. |
| `-p a2-content --lib chronicle_groups_load_full_roster_bounds_and_reject_zero_or_wider_storage` | 1 passed; maxima 1, 64, 65,534 and 65,535 load; zero and an encoded 65,536 are rejected. |
| `-p a2-content --lib dwelling_household_receipt_capacity_is_checked_when_loading` | 1 passed; 64 beds load and 65 are rejected. |
| `-p a2-sim --lib replacement_raid_signers_retain_every_historical_participant_in_receipts` | 1 passed; 51 historical actors are preserved in the last receipt and after snapshot restore. Test 2.06 s. |
| `-p a2-sim --lib a_raid_hunt_with_a_suspended_party_records_every_raider` | 1 passed; an ordinary six-person party retains its receipt/counter, while raids of 3, 7 and 48 people record their complete roster without counting a suspended party hunt. Compile 13.17 s; test 2.05 s. |
| `-p a2-sim --lib receipt::tests` | 8 passed; each of the four lifecycle variants retains a full 65,535-person actor sequence, including its primary actor; live count-bound and causal reason behavior remain covered. |
| `-p a2-sim --lib fixed_vec_tests` | 2 passed; postcard bytes and negative decode at every historical capacity plus zero. |
| `-p a2-cardinal --lib the_shared_source_module_reproduces_the_committed_world_lock_and_a_stable_fingerprint` | 1 passed; shipped world authoring matches native schemas without changing the ID lock. Test 2.05 s. |
| `-p a2-cardinal --lib shipped_nerve_tempo_story_fixtures_compile_and_use_the_nerve_chapter` | 1 passed; the complete shipped story pack compiles its fixtures with the widened lifecycle schemas. Test 1.42 s. |

Total: 33 distinct focused tests passed. The nine story tests were also rerun after
the hunt producer repair and passed again in 0.14 s. The complete numeric portability comparison and
long campaign qualification remain separate final verification and are not
claimed here. The parent change also validates restored raid rosters and restored
chronicle actor counts with the same live actor-count calculation; its separate
test results belong to the handoff's restore evidence.
