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
| `transitions/release-findings.md` | R-F1 | safety candidate | the calibration profile is never compared with the values frozen in the packs | release | open |
| same | R-F2 | safety candidate | the calibration stamp check passes when both stamps are absent | release | open |
| same | R-F3 | safety candidate | pack fingerprints are BLAKE3 of the re-encoded value, not the retained bytes | release | open |
| same | R-F4 to R-F16 | behavior | decode-budget accounting, snapshot decode outside a budget, others | release | open |
| `contracts/foundation-findings.md` | F-01 | behavior | battle `RngTag` discriminants have no pin test (`battle/src/num.rs:32`); the build's table is now checked by `rng-tag-entry` | found | checked, unpinned in production |
| same | F-02 | behavior | raw tag `0x686974` at `battle/src/effects.rs:16` is in neither enum and not extractable from the build | found | open |
| same | F-03 | safety (latent) | `SimInstant` struct literal with `subminute_millis >= 60000` serializes but cannot be restored; no legitimate input produces one (O1 not applied). Reproducer: `ops::foundation::tests::a_literal_fraction_of_sixty_thousand_serializes_but_does_not_restore` in `verification/adapter` | found | reproduced, not fixed |
| same | F-04 | observed | `Score` decodes any `i32` | found | open |
| same | F-05 | observed | production `+= 1` counters with generic overflow panics (battle `engine.rs:380,399,687,863,1069,913`, `anatomy.rs:250`, `statuses.rs:105`, `nerve.rs:16`; sim `social.rs:1292,1391,1529`); not drivable through a public pure entry point | found | open |
| same | F-06, F-07, F-08 to F-13 | observed | signed `ceil_div` tests, `try_mul_div_wide` assertion, `Curve` tail slots, key aliasing, last counter value, dead branches, `PartId` cast | found | open |
| `info` lane | I-L01 | limitation | the adapter reaches `World::observe`, `apply`, `journal` and `a2_agent::decide`; the borrowed `AgentView` of a wake (`observe_view_minding`) is `pub(crate)` and is compared only by the owner-crate paired tests. A read-only hook would let the adapter compare it | info | open |
| same | I-L02 | limitation | concealed anatomy, hidden cooldown and an unseen enemy's health inside a fight are not driven: a fight is not reachable through the public API without a harness (battle tranche, INF-05/06) | info | open |
