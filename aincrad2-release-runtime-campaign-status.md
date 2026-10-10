# Release/runtime campaign status

M1 was approved by the owner on 2026-10-10. M2–M5 engineering work is complete.
Initial checkout: `e08f532d96c971d29ab4697245162c0baa531fa1`, clean.
The campaign changes calibration input/report formats, controller/session contracts,
world saves and live scheduling/ownership semantics. No content rebalance is authorized.

| Work package | Status | Evidence / remaining acceptance |
|---|---|---|
| 2A — Typed complete profiles and schema | verified | Strict profile/schema/parent/range tests. |
| 2B — Compiler input and resolved effects | verified | Equal default/import packs; three archived legacy states match. |
| 2C — Release experiment plans | verified | Final immutable artifacts: 12 initial + 12 relocated runs reproduce. |
| 2D — Bounded candidates and comparison | verified | Reproducible bounded grid, retained failures and complete release diff. |
| 2E — Qualification report | verified | Four guardrails pass; 18 unmeasured gates remain incomplete. |
| 3A — Session root and complete digest | verified | Complete restore and work-budget parity. |
| 3B — Fine time and host pacing | verified | Checked fine time, exact cutoffs, explicit pacing and outage freeze. |
| 3C — Nonblocking opportunities and fallback | verified | Delayed/absent external actors progress with native actors. |
| 3D — Plans and control generations | verified | Consent, takeover, resource and gross-spending caps. |
| 3E — Delay and absence replay | verified | Relocated timed session archive verifies exactly. |
| 4A — Retained encounters and bounded stepping | verified | Sliced/unsliced combat, fine boundary restore and exact replay. |
| 4B — Activity continuations | verified | Actual elapsed combat time and interrupted work ownership. |
| 4C — Single owner body/items | verified | Condition, medical and stress callbacks route through the owner. |
| 4D — Immediate effects and settlement | verified | Every-occurrence restore, one-time settlement and boss milestones. |
| 4E — Concurrent encounters | verified | Concurrent fights, unrelated trader, silent control and PvP. |
| 4F — Cost and duration evidence | verified | 24/24 exact retained replays, memory and CPU bounds, 52 durations; no sampled budget overrun. |
| 5A — PostgreSQL boot and restore | verified | Compiler-free boot; exact artifact/build and recovery validation. |
| 5B — Durable ingress and receipts | verified | Duplicate/conflict/delay/revocation receipt drills pass. |
| 5C — Atomic journal receipts outbox | verified | Real lost COMMIT acknowledgement and rollback injection pass. |
| 5D — Fencing and takeover | verified | Concurrent live stale writer cannot commit. |
| 5E — Checkpoint replay outage recovery | verified | Process killed mid-fight; takeover matches virtual continuation. |
| 5F — Backpressure health and drain | verified | Bounded queues, visible lag, explicit pause and durable drain. |

## Ownership and verification

Calibration: base/Cardinal profile contract and artifact diff. Experiments: frozen
Worldlab plans and reports. Session: transport-free runtime and scheduler. Encounters:
battle/bridge continuations and settlement. Server: PostgreSQL journal and writer.
Integration: dependency/lint/engine inventories, design docs and retained evidence.
Two full integration gates ran. Full-gate determinism passes; final artifact
repetitions reproduce exactly, and a final legacy no-op
replay regression passes focused verification after the second run. The inherited
morale-cascade threshold remains unchanged. Exact artifact
bindings and retained results are in [the evidence packet](docs/RELEASE-M2-M5-EVIDENCE.md).
All work packages are engineering-verified. Full-gate success, balance qualification,
production capacity and operational promotion are not claimed.

Local PostgreSQL 18.6 is provisioned solely for development failure/recovery tests.
Public deployment, real accounts and operational promotion remain outside this work.
Aincrad3 foundation work proceeds against a committed pin, separate from dirty runtime changes.
