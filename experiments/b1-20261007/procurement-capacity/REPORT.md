# Full-pack procurement and the stranded solo raid

## Saved-run proof

Authoritative campaign: `.work/guild-200-90-muster-fixed-20261008`, 200 players,
three floors, cap 90. Seed 1 producer identity is
`1ae90ac99b591b5149f83dc1498a8d4086092f50f62d136dae73d4531ae74302`;
its saved final hash is
`87d03d2dc6a60f7c5040bd12f6407ef451db3637a4371f3f8f3c02790febd227`.
The read-only helper checked both before inspecting snapshots. Its exact library
selection and build command are in `.work/recruitment-muster-audit/compiled-inputs.json`.

Keiko Mori (61) called Nerius in commitment 29814 at minute 99740. At 100520,
the raid formed with her alone: raid 13, active, leader 61, members `[61]`.
Her attendance is Met and the commitment Closed. She knows room 41, Treant
Sanctum, and the known route is viable. She has 8 used pack places out of 8 at
the inspected day 70, 75 and 90 snapshots.

This is not an orphaned scheduler or missing raid leader. At day 90 she is alive,
in raid 13, waiting from 129460 to 129660, with a valid Wake at 129660 matching
generation 1844. A bounded historical controller replay shows actual progress
toward the room followed by a procurement detour:

| Minute | Recorded action / plan |
| --- | --- |
| 101900 | At Zumfut (27), choose `continue-formed-raid`, travel to 28. |
| 101915 | Continue toward room 41, travel to 30. |
| 101940 | Continue toward room 41, travel to 31. |
| 101970 | Raid plan protection has expired; choose `buy-weapon-for-boss`, return to 30. |
| 102000–102040 | Return through 28 to Zumfut (27). |
| 102160 | Wait with the Buy step still pending. |

The procurement method scores 3800; the viable raid method scores 3152. The
supplier selector admits a distant, affordable superior weapon without checking
known pack capacity. Initial binding stops after the valid Travel step. On
arrival, the existing immediate Buy capacity check rejects the extra equipment
place. Repeated reviews therefore make another attractive but unusable trip.
Initial waits immediately after muster also retain an earlier quest plan; this
batch changes no quest-retention policy.

Raw evidence: `.work/recruitment-muster-audit/evidence.jsonl`,
`.work/recruitment-muster-audit/interrupted-raid-trace.json`, and
`.work/recruitment-muster-keiko-trace.txt`. Inspection used the saved content,
verified snapshots and subjective controller inputs. No campaign was launched.

## Mechanical fix and contract

Both weapon and armor supplier candidates now require room for the offered kind,
quantity one, before a procurement trip can bind. A narrow internal helper in
`agent/life.rs` shares the existing capacity accumulator with immediate Buy and
BuyStock checks. It uses no fabricated vendor identity and changes no stack,
grade, bulk-conversion, multi-act accounting or authored unbounded-pack rule.

The capacity invariant already existed at purchase execution; planning now
honors the same known constraint. No public API, observation, persistent state,
schema, controller exception, route knowledge, score or content number changed.
The agent still reads only its subjective view. This is a mechanical feasibility
fix; these targeted checks make no claim about campaign clears or balance gates.

## RED and focused GREEN

Before the production fix, the minimal full-pack raid regression failed because
it selected the higher scoring procurement method over the viable boss journey.
The local/distant supplier regression independently failed because the full-pack
distant supplier remained available. Logs: `red-raid.log`, `red-suppliers.log`.

The raid regression asserts actual next Travel to the boss route with a full
pack, then admits the unchanged higher scoring purchase when one place is free.
The supplier regression covers weapons and armor, local and remembered distant
quotes, full and available capacity, and existing unbounded packs. Existing
capacity tests exercise multiple simultaneous buys, stacks, grades and stock
conversion; the existing formed-raid test exercises next travel and fighting.

Focused commands reuse `.work/root-integration-target` with profile
`iteration-test`, package `a2-agent`:

```sh
CARGO_TARGET_DIR=.work/root-integration-target /home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-agent full_pack_cannot_divert
CARGO_TARGET_DIR=.work/root-integration-target /home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-agent equipment_suppliers_require_room
CARGO_TARGET_DIR=.work/root-integration-target /home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-agent agent::routes::tests
CARGO_TARGET_DIR=.work/root-integration-target /home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-agent agent::life::tests
CARGO_TARGET_DIR=.work/root-integration-target /home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-agent every_formed_raid_member_can_plan_the_known_boss
```

GREEN: **23 route tests, 10 life/capacity tests and 1 formed-raid controller test**
passed (34 total). Adjacent logs: `green-routes.log`, `green-capacity.log`,
`green-raid.log`. No full CI, formatter, dependency change or new world run.
