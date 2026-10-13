# Parked native terminal-log comparison

The hunt's complete restored/uninterrupted world snapshots, terminal causal
digest, carryover, deaths, phases, impacts, contributions and learned/social
outcomes agree. Log versus Full replay events also agree. Equality between those
replay logs and a restored terminal execution frame's log cannot be certified by
the public frame API used here.

Three failed fixture/check approaches were retained during implementation:

1. Clearing every scheduled world event made public admission validation fail:
   `a held condition has no end scheduled`. The fixture now removes voluntary
   wakes only and preserves condition deadlines.
2. Requiring an ordinary Hunt to retain a FightRecord failed:
   `a causal fight record must witness the comparison`. Production retention can
   discard an unremarkable fight, so the actual execution frame supplies the
   selected terminal-state comparison instead.
3. Comparing replay events to a restored terminal frame failed:
   `terminal frame causal log differs from replay`. `Battle::outcome` consumes
   `State.log` and `State.trace` with `mem::take`; World saves the engine snapshot
   after receiving Done. The terminal frame's log is consequently empty. A full
   Log/Full replay comparison is retained, but a live-output event comparison
   needs inspection of the returned outcome before this consumption boundary.

The failed command was the focused `cargo test --manifest-path
verification/adapter/Cargo.toml --profile verif --bin a2-verification
settlement::tests`. This finding does not assert an engine defect: all selected
causal state agreed, and ordinary log retention is a separate policy. No
production hook, callback, persistence format or retention policy was changed.
