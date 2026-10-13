# Retained encounter settlement boundary

The adapter cases call the public `World::apply`,
`advance_encounters_through`, `snapshot` and `restore` APIs against the shipped
content compiled by the existing small-world fixture. No gameplay tuning or
content definitions are changed. The two-person fixture relocates and levels one
participant before admission; the second person supplies unrelated world state.

Run the bounded checks after the settlement module is wired:

```sh
PATH="$HOME/.cargo/bin:$PATH" TMPDIR="$PWD/.work/tmp" CARGO_BUILD_JOBS=2 RUSTC_WRAPPER=kache \
  cargo test --manifest-path verification/adapter/Cargo.toml --profile verif \
  --bin a2-verification settlement::tests
```

| Case | Concrete boundary | Valid control |
|---|---|---|
| hunt settlement | one public Hunt; each real encounter occurrence restores; terminal retry preserves the entire canonical snapshot | uninterrupted execution from the same admitted frame |
| boss reward | public FightBoss; actual boss death; one prize, one last-attack, one boss-cleared and one causal fight | same settled frame retried through encounter advancement |
| identity corruption | duplicated held body or changed body-binding encounter index | untouched held frame restores successfully |
| recorder and bridge | kept boss FightRecord and actual Hunt frame replay with Log, Full and Off; Log/Full replay events agree; terminal causal state and carryover agree | the original terminal frame and its recorded choices |
| supply cap | a real quick draught is carried, consumed, and charged by settlement | an empty public encounter supply cap prevents consumption |
| injury identity | a valid preexisting body injury enters and returns with the same identity and cursor | unchanged canonical frame after every-occurrence restore |

The two additional semantic patches in `mutants/` target injury cursor reset and
failure to release body ownership. Their proposed detectors are respectively
`carried_injury_keeps_its_identity_through_live_settlement_and_restore` and
`hunt_settlement_restore_and_terminal_retry_preserve_complete_world`. They are
unapplied candidates, not claimed consolidated-harness detections. Existing
repeated-extraction and boss-reward mutations are owned by other execution lanes.

The selected Lean model is conditional on a terminal payload. Its clock, minted
money, loot and receipt effects are explicit inputs and are applied only through
the retained frame's `settled` guard. It proves the guard algebra; it does not
derive the payload, validate boss credit, or compute world anatomy from battle
carryover. The Rust checks compare concrete complete worlds and replayed battle
outcomes; they are not cross-language conformance to that symbolic payload model.

Private medical death, part destruction, condition publication, and raw
settlement callbacks cannot be invoked by this adapter. In particular, retrying
public encounter advancement is not evidence that invoking the private
`settle_engagement` or `settle_boss_attempt` twice is harmless. The body's
temporarily removed execution frame and inheritance interactions therefore remain
open. Ordinary repeated Hunt actions allocate new episodes and are outside the
same-causal-identity retry claim.

Live terminal logs are consumed before the world stores its final engine
snapshot. The three failed approaches and the required inspection seam are
retained in `parked-terminal-log.md`; terminal-log equality is not claimed.

All full WLD-10, WLD-11 and BTL-20 statements remain inconclusive. This lane adds
only selected-frame model proofs and public-API metamorphic implementation cases;
closing-release binding, private callbacks, full session/controller parity and
independent statement review remain required.
