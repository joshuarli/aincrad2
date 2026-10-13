# Future-profile corpus (battle)

Declarations and inputs the `reference-v1` anatomy model does not state. Each case here
must be refused or reported unsupported by both sides; none is part of a passing gate and
a case that ever passes means the profile gained the feature and the case moves to
`../anatomy.*.jsonl`.

| case | what it asks | why reference-v1 cannot |
|---|---|---|
| `fut-capability-edge` | a part whose capability depends on a part it is not attached to | capability dependency is the attachment chain (`BodyDef.capDeps = ancestors`); the params carry no separate edge list |
| `fut-regrowth` | a lost part grows back or is replaced | no engine path replaces a part; `BossReset` restores a body wholesale on the world side |
| `fut-group-quorum` | a survival group that needs more than one member left | a group survives while any member stands (`partLost`) |

Run: `a2-verification conform --oracle ... --cases future-profile.jsonl --mode trace`; the
expected outcome is `fail` with a protocol error from production (`unknown-key`,
`unknown-op`), never `pass`.

## Fight domain

- A28 regrowth: a part replaced or regrown while an old action and reward are pending is
  future-profile. Reference-v1 drives the clock-generation rebinding path only
  (`f-stale-generation-refused`, `f-interrupt-bumps-the-clock-generation`).
- Deeds that move the tide, reactions and their per-tick cap, statuses and covering protectors
  are outside the driven packs.
