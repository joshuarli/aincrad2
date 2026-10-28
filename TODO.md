Prefix: AINC
Next: 6

### AINC-1 · P2 · Effective tuning has two owners and the KDL default silently loses

- **Area:** Config
- **Where:** `content/rules/world/tuning.kdl:86`, `content/rules/world/tuning.kdl:112`, `crates/base/src/calibration.rs:1138-1143`
- **Problem:** The shipped value of `raid_grace_minutes` is 180 via the `Calibration::tuning` override, while the authored `tuning.kdl` default is 60; `gossip-facts` is pinned to 2 in both places, so one pin is redundant. A tuner editing `tuning.kdl` sees no effect on grace, and the docs disagreed until the 2026-10-28 refresh (`BALANCE.md` said three hours, `STORYLETS.md` said 60). Test fixtures hardcode a third pair of values (`crates/agent/src/agent/life/fixtures.rs:12`, `crates/sim/src/tests.rs:56`). Impact times likelihood: every tuning change during the speed campaign risks editing a dead default; no crash, so P2 not P1.
- **Recommendation:** Name `Calibration::tuning` the only effective-value owner: delete redundant pins where the override equals the authored value, and add a pack-compile or calibration-unit check that fails when an override and its authored default differ without a comment saying so. Keep the precedence sentence in `docs/TUNING.md`.
- **Fix with:** single-source-of-truth
- **Effort:** S

### AINC-2 · P3 · Scheduler livelock assert kills the worker instead of stalling the run

- **Area:** Concurrency
- **Where:** `crates/sim/src/world.rs:173-179`, `crates/sim/src/world.rs:505-518`
- **Problem:** When one clock minute collects more than `DECISIONS_A_MINUTE_EACH` (64) decisions per person, `advance_to` panics with the deciders named instead of ending the run as stalled. A panic in the release profile loses the whole batch worker, including up to 60 days of simulated time. Likelihood is low (the bound is generous: 640,000 decisions in a minute at 10,000 people), so P3.
- **Recommendation:** Return `EndReason::Stalled` with the same `who_kept_deciding` evidence attached (chronicle event or result value) instead of asserting; keep a debug-only assert if a loud signal in tests is wanted.
- **Fix with:** lifecycle-concurrency
- **Effort:** S

### AINC-3 · P3 · Gateway drops connections silently while an overload reply is in flight

- **Area:** Concurrency
- **Where:** `crates/gateway/src/server.rs:120-128`
- **Problem:** When at-capacity (`connections.len() >= MAX_BRIDGE_REQUESTS`) and an `overloaded` reply task already exists, the accept loop `continue`s without answering the new stream: that client hangs until its own timeout with no 503/busy signal and no dropped-connection count. Contrast `BridgeSocket::reply_busy` (`crates/server/src/bridge_socket.rs:410-439`), which returns a typed Busy. The gateway is a trusted-local operator tool, so bursts past 64 concurrent connections are unlikely; P3.
- **Recommendation:** Answer every accepted connection while overloaded (immediate 503/busy via the existing `spawn_overloaded_connection` path or a bounded queue) and count dropped/refused accepts for the operator.
- **Fix with:** lifecycle-concurrency
- **Effort:** S

### AINC-4 · P3 · `Failure::InvalidParams` is a catch-all callers cannot act on

- **Area:** Errors
- **Where:** `crates/protocol/src/turn.rs:412-435`, `crates/sim/src/verbs.rs:76`, `crates/sim/src/verbs.rs:90-94`
- **Problem:** Dead-or-ended and unknown-player (`verbs.rs:76`), too-many-acts and busy-episode (`verbs.rs:90-94`), and retired-content, budget, window and romance-withdraw paths all report `InvalidParams`. An external controller reading `failures` in the next observation cannot tell "retry later" from "never valid", and mechanically the same conflation sits in `worldlab play`. Changing the enum touches the versioned wire contract, so this is a deliberate-shape decision, P3.
- **Recommendation:** Split the name into `NotReady`/`WrongState`/`BadContent` (with a `PROTOCOL_VERSION` bump) or document on the `InvalidParams` variant that it never means retry and that callers must not branch on it.
- **Fix with:** error-model
- **Effort:** M
- **Design:** none yet; needs owner sign-off on the wire change, which would add an RFC here.

### AINC-5 · P3 · A ByHand fight probe clones the whole World per finished episode

- **Area:** Performance
- **Where:** `crates/sim/src/world.rs:427-430`, `crates/sim/src/world.rs:536-550`
- **Problem:** When a finished travel/hunt/explore/boss episode `fights_may_wait`, the scheduler clones the entire `World` (`trial`) to probe whether a fight stops for a choice. At realm scale that clone carries the players, chronicle and propagation histories (gigabytes at 10,000 people per `docs/SCALING.md`). Proven scope limit, verified 2026-10-28: the probe fires only when a group member fights `ByHand`, which heuristic agents never do (`FightMode::Habit` at spawn, `crates/sim/src/world.rs:292`); it is absent from the headless batch path and matters only for live/external sessions, which are post-10,000-player work. Hence P3, not a balance-loop blocker.
- **Recommendation:** Probe without the clone (e.g. run the episode-completion fight check against a borrowed or cached `fights_may_wait` state) when live sessions return to scope.
- **Fix with:** make-it-fast
- **Effort:** M
