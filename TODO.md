Prefix: AINC
Next: 6

### AINC-1 · P3 · The authored `raid-grace-minutes` default is dead while a calibration override is set

- **Area:** Config
- **Where:** `content/rules/world/tuning.kdl:112`, `crates/base/src/calibration.rs:1138-1143`
- **Problem:** The shipped `raid_grace_minutes` is 180 through `Calibration::tuning`; the authored `tuning.kdl` value is 60 and has no effect. `docs/TUNING.md` states the precedence, so this is by design, but nothing at the KDL line says so. `gossip_facts: Some(2)` pins the authored 2 and is redundant by value. Removing either override is not a small edit: `calibration/baseline.json` is a checked-in export of the profile, the calibration digest feeds release identity, and `complete_profile_serialization_lists_nullable_overrides_in_the_catalogue` uses the `gossip_facts` pin as its example. Tried and reverted 2026-10-28: three `a2-cardinal` tests fail until the export is regenerated and that test names another override.
- **Recommendation:** If it keeps costing tuners time, move `raid_grace_minutes` to 180 in the KDL, drop both overrides, regenerate `calibration/baseline.json` and `parameters.json`, and point the catalogue test at an override that is still set. Do not add a check that demands a comment.
- **Fix with:** single-source-of-truth
- **Effort:** M

### AINC-3 · P4 · Gateway closes excess connections without a busy reply or a count while an overload reply is in flight

- **Area:** Concurrency
- **Where:** `crates/gateway/src/server.rs:120-128`
- **Problem:** At capacity (`connections.len() >= MAX_BRIDGE_REQUESTS`), only one `overloaded` reply task runs at a time. A connection accepted while it runs is dropped by the `continue`, so the client sees an immediate close rather than a 503, and the operator has no count of refusals. It does not hang. The gateway is a trusted-local operator tool, so more than 64 concurrent connections is unlikely.
- **Recommendation:** Answer each overloaded connection with the existing busy reply (bounded), and count refusals.
- **Fix with:** lifecycle-concurrency
- **Effort:** S
