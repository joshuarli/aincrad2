# Verification debt register

Findings from the P0 inventories, unreproduced until a domain lane runs its reproducer. A finding is `safety`
(candidate for an O1 fix: panic or overflow, ownership or money-accounting violation, information leak, corrupted
save/restore) or `behavior` / `policy-question` (recorded, never fixed by the campaign). The owning domain lane
reproduces its candidates with a minimal failing test before any fix; an unreproduced candidate stays here.

| Source | ID | Class | Summary | Owner lane | State |
|---|---|---|---|---|---|
| `contracts/profiles/reference-v1.world.json` | W-F1 | safety candidate | `advance_encounters_through` sets `self.time` directly (`encounters.rs:437`); an encounter instant on the DayStart minute skips the `fame_days` seal and restore then fails "fame calendar history is incomplete" | world | open |
| same | W-F2 | safety candidate | `apply_external_policy` has no player guard and panics on an out-of-range id | world | open |
| same | W-F3 | safety candidate | unchecked `wake_gen += 1` at `social.rs:1292,1391` | world | open |
| same | W-F4 | behavior | `run_until` with `until` before `time` panics when a later event is queued | world | open |
| `transitions/battle-findings.md` | B-F05 | safety candidate | unchecked `u32` counters, `u8` zone id `+1`, `uses -= 1` in `interrupt` | battle | open |
| same | B-F13 | safety candidate | `Battle::new` skips `validate_setup`; every world fight uses it | battle | open |
| same | B-F04, F06, F07, F09, F11, F12 | behavior | see the findings note | battle | open |
| `surfaces-findings.md` | I-F03 | policy-question (was safety candidate) | `AnnounceRaid` answers `BossFallen`/`RouteBarred` for any boss id (`social.rs:726-731`). Reproduced by adapter case `announce-raid-for-a-fallen-boss` (reports differ with the boss's fall, the actor holding no belief). The code comment declares it ("whoever tries is told so"), so it is observed as a consequence disclosure. Reading A: the attempt authorizes the disclosure. Reading B: INF-07 allows a refusal to name only what the actor holds. Not changed: closing it would change what a caller learns by trying | info | recorded |
| same | I-F04 | safety | `guild_works.rs:43` read `BossDef.location` ungated by `knows_location`: a marshal ordered members to a room they had no way to know. Reproduced by `a_marshal_does_not_muster_members_to_a_boss_room_they_do_not_know`; fixed in `fix(agent): gate a marshal's boss-room order on knowing the room` | info | fixed |
| same | I-F07 | safety | journal reasons cited events their reader is not party to (476 of 2,484 cited events in a six-day town run). Reproduced by `blindness_tests::a_journal_reason_cites_only_events_its_reader_knows`; fixed in `fix(sim): show a journal reason's cited event only to a reader who knows it`. Other surfaces that carry reasons (mind plans) are not examined | info | fixed |
| same | I-F01, F02, F05, F06, F08 to F16 | policy-question | species/threat for unseen or blind viewers, dense IDs, counters, projector disagreement, others | info | open |
<<<<<<< HEAD
| `transitions/release-findings.md` | R-F1 | safety candidate | the calibration profile is never compared with the values frozen in the packs | release | open |
| same | R-F2 | safety candidate | the calibration stamp check passes when both stamps are absent | release | open |
| same | R-F3 | safety candidate | pack fingerprints are BLAKE3 of the re-encoded value, not the retained bytes | release | open |
| same | R-F4 | behavior | missing optional keys read as null | release | reproduced: recipe `debt-optional-key-absent` (accepted; one recipe digest for two byte strings) |
| same | R-F5 | behavior | JSON payload bytes need not be canonical | release | reproduced: recipes `control-payloads-reformatted`, `control-manifest-reformatted` (accepted) |
| same | R-F6 | behavior | decode budget charges items, not options, newtypes or variants | release | reproduced: `decode-budget` fixtures and model theorem `wrap_costs_depth_only` (observed clause) |
| same | R-F7 | behavior | semantics source ID covers the causal crates only | release | recorded reason: by design (docs list `CAUSAL_CRATES`); showing it needs a second engine build with an edited `links.rs`, not run |
| same | R-F8 | behavior | inspection refuses a foreign contract or time contract as `invalid-manifest` | release | reproduced: recipes `engine-contract-2`, `engine-time-contract-other` |
| same | R-F9 | behavior | failure classes for one defect differ by site; the format pre-check precedes the magic check | release | reproduced: recipes `pack-bad-magic-story`, `pack-bad-format-battle`, `pack-truncated-*`, `pack-empty-codex`, `manifest-oversize`, `payload-*` |
| same | R-F10 | behavior | snapshots and checkpoints decode outside a budget and carry no engine descriptor | release | recorded reason: belongs to the world and runtime lanes (REL-11 snapshot half, TIM); no release driver reaches `World::restore` |
| same | R-F11 | behavior | the world decoder skips `validate_runtime` when sources are empty or an ID is retired | release | recorded reason: needs a pack with retired IDs, which no compiler produces; not reproduced |
| same | R-F12 | behavior | development variant and recipe sources are validated for shape only | release | reproduced: recipe `variant-valid` (a variant claiming a subsystem removed over unchanged packs is accepted) |
| same | R-F13 | behavior | `check_world_battle_links` is public and indexes unguarded | release | recorded reason: reaching it needs a decoded battle pack with an out-of-range slot passed around `validate_world_battle`, an owner-test, not a release driver; not reproduced |
| same | R-F14 | behavior | release staging uses the system temp directory | release | recorded reason: static (`crates/cardinal/src/release.rs:28`), no runtime reproducer |
| same | R-F15 | behavior | redundant validation and stale text | release | recorded reason: static, no behavior to reproduce |
| same | R-F16 | behavior | decode headroom not stated | release | baseline recorded: 332,879 of 2,000,000 items and 12,345,844 of 67,108,864 string bytes |
| `contracts/foundation-findings.md` | F-01 | behavior | battle `RngTag` discriminants have no pin test (`battle/src/num.rs:32`); the build's table is now checked by `rng-tag-entry` | found | checked, unpinned in production |
| same | F-02 | behavior | raw tag `0x686974` at `battle/src/effects.rs:16` is in neither enum and not extractable from the build | found | open |
| same | F-03 | safety (latent) | `SimInstant` struct literal with `subminute_millis >= 60000` serializes but cannot be restored; no legitimate input produces one (O1 not applied). Reproducer: `ops::foundation::tests::a_literal_fraction_of_sixty_thousand_serializes_but_does_not_restore` in `verification/adapter` | found | reproduced, not fixed |
| same | F-04 | observed | `Score` decodes any `i32` | found | open |
| same | F-05 | observed | production `+= 1` counters with generic overflow panics (battle `engine.rs:380,399,687,863,1069,913`, `anatomy.rs:250`, `statuses.rs:105`, `nerve.rs:16`; sim `social.rs:1292,1391,1529`); not drivable through a public pure entry point | found | open |
| same | F-06, F-07, F-08 to F-13 | observed | signed `ceil_div` tests, `try_mul_div_wide` assertion, `Curve` tail slots, key aliasing, last counter value, dead branches, `PartId` cast | found | open |
| `info` lane | I-L01 | limitation | the adapter reaches `World::observe`, `apply`, `journal` and `a2_agent::decide`; the borrowed `AgentView` of a wake (`observe_view_minding`) is `pub(crate)` and is compared only by the owner-crate paired tests. A read-only hook would let the adapter compare it | info | open |
| same | I-L02 | limitation | concealed anatomy, hidden cooldown and an unseen enemy's health inside a fight are not driven: a fight is not reachable through the public API without a harness (battle tranche, INF-05/06) | info | open |
||||||| parent of 8ee910a (feat(verification): add release mutations, debt reproducers and the release registers)
| `transitions/release-findings.md` | R-F1 | safety candidate | the calibration profile is never compared with the values frozen in the packs | release | open |
| same | R-F2 | safety candidate | the calibration stamp check passes when both stamps are absent | release | open |
| same | R-F3 | safety candidate | pack fingerprints are BLAKE3 of the re-encoded value, not the retained bytes | release | open |
| same | R-F4 to R-F16 | behavior | decode-budget accounting, snapshot decode outside a budget, others | release | open |
| `contracts/foundation-findings.md` | FND | pending | unpinned battle `RngTag`, raw tag `0x686974`, `SimInstant` literal bypass, `Score` deserialize | found | open |
=======
| `transitions/release-findings.md` | R-F1 | behavior | the calibration profile is never compared with the values frozen in the packs. Reproduced: recipe `debt-profile-misdescribes-packs` (profile raises `remedy_grade_floor`, which the world pack freezes, every identity recomputed) is accepted by the loader. Not a restore corruption: the world is built from the packs, never from the profile; the report is "never reapplied". Left unfixed (integrity-check gap; the producer is the only guard) | release | reproduced, recorded |
| same | R-F2 | behavior | the calibration stamp check passes when both stamps are absent. Reproduced: recipe `debt-stamp-absent-in-both` is accepted; control `control-stamp-differs` (only the battle stamp changed) is refused as `pack-link-mismatch-other`. Not reachable from a compiled release (compilers always write the stamp); no accounting or restore corruption | release | reproduced, recorded |
| same | R-F3 | behavior | pack fingerprints are BLAKE3 of the re-encoded value, not the retained bytes. Established: postcard 1.1.3 accepts a padded (overlong) varint (`try_take_varint_*` stops at the first byte without the continuation bit and checks only the last byte of the width). Reproduced: recipe `debt-padded-varint-world` (`00` to `8000` as the retired count) is accepted; payload digest D' differs from the world fingerprint F that story, codex, telling and the report bind. Both retained byte strings decode to the same value and one fingerprint, so snapshots and saves bind F consistently; two release IDs name one content. The independent reader (digest binding) refuses it as `pack-link-mismatch-story`: a recorded, expected divergence | release | reproduced, recorded |
| same | R-F4 to R-F16 | behavior | decode-budget accounting, snapshot decode outside a budget, others. Reproduced by recipe or operation: F4 `debt-optional-key-absent`; F5 `control-payloads-reformatted`, `control-manifest-reformatted`; F6 the `decode-budget` operation and `Decode.wrap_costs_depth_only` (options, newtypes, variants cost depth only, observed); F8 `engine-contract-2`, `engine-time-contract-other`; F9 the `pack-*` recipes (a wrong format number is `unsupported-pack-format` before magic is read); F16 baseline: the shipped release decodes with 332,879 container items and 12,345,844 string bytes against 2,000,000 and 67,108,864. F7, F10 to F15 are not reproduced by this lane | release | partly reproduced |
| `contracts/foundation-findings.md` | FND | pending | unpinned battle `RngTag`, raw tag `0x686974`, `SimInstant` literal bypass, `Score` deserialize | found | open |
>>>>>>> 8ee910a (feat(verification): add release mutations, debt reproducers and the release registers)
