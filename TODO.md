Prefix: AINC
Next: 6

### AINC-3 · P4 · Gateway closes excess connections without a busy reply or a count while an overload reply is in flight

- **Area:** Concurrency
- **Where:** `crates/gateway/src/server.rs:120-128`
- **Problem:** At capacity (`connections.len() >= MAX_BRIDGE_REQUESTS`), only one `overloaded` reply task runs at a time. A connection accepted while it runs is dropped by the `continue`, so the client sees an immediate close rather than a 503, and the operator has no count of refusals. It does not hang. The gateway is a trusted-local operator tool, so more than 64 concurrent connections is unlikely.
- **Recommendation:** Answer each overloaded connection with the existing busy reply (bounded), and count refusals.
- **Fix with:** lifecycle-concurrency
- **Effort:** S
