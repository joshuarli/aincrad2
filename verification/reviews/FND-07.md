# FND-07 review (identity and generation allocation)

## Contract
"Runtime identities and generations are issued from monotonic counters: consecutive allocations are
consecutive and pairwise distinct, exhaustion is an integrity failure and never a wrap to a smaller or live
value, and bumping a generation invalidates every event scheduled under an earlier one. Counter-shaped
allocation never issues the maximum value (the last usable identity is max-1) while length-shaped allocation
(items) issues it. A part index cast to u8 is the identity on every validated body (1..=64 parts)."

## Statement
(`F` = `Aincrad.Foundation`)
- `F.allocCounter_applied : allocCounter kind maxValue n = .applied (id, next) → id = n ∧ next = n+1 ∧ n < next
  ∧ next ≤ maxValue`; `F.allocCounter_fails_iff : (∃ f, allocCounter … = .integrityFailure f) ↔ maxValue < n+1`.
- `F.bump_kinds_agree` (checked and `+= 1` shapes agree except for the failure class).
- `F.allocRun_issues_consecutive : allocRun kind maxValue k n = some (ids, last) → last = n+k ∧ ids = idsFrom k n ∧
  ids.Nodup ∧ (0<k → last ≤ maxValue)`; `F.allocRun_fails_when_exhausted`; `F.idsFrom_nodup`.
- `F.last_counter_identity`, `F.last_length_identity` (instances at `u32Max`).
- `F.bump_invalidates_old_events : allocCounter kind maxValue g = .applied (g', next) → old ≤ g →
  ¬eventLive old next` with `eventLive e o := e = o`; `F.bump_at_maximum_fails`.
- `F.castU8_identity_on_validated_bodies : 1≤len∧len≤64 → 0≤i∧i<len → castU8 i = i`, `castU8_aliases_at_256`.

## Verdict
`weaker-than-the-contract` (the model is right about the arithmetic shape; the register sentence about "the
maximum is never issued" and the site mapping are not what the theorems show).

1. Two different shapes are in production and the model has one. Shape A (`let id = X(self.n); self.n =
   self.n.checked_add(1)…`, or `+= 1`): episode (`relationships.rs:90`), injury (`bridge.rs:456`,
   `anatomy.rs:23`), battle `next_event`, `seq`, `next_uid`. Shape B (bump then use the new value):
   `World::schedule` (`world.rs:344`, `self.seq = self.seq.checked_add(1)…; queue.insert((time, self.seq), …)`)
   and `wake_gen` (`person.wake_gen = person.wake_gen.checked_add(1)…`, the new value is the event's
   generation). `allocCounter` returns `(id = n, next = n+1)`; for shape A the issued identity is `id`
   and the maximum is never issued, for shape B the issued value is `next` and **the maximum is issued**. The
   production test pins exactly this: `numeric_envelope_scheduler_sequence_exhaustion_is_fatal` sets
   `seq = MAX-1`, schedules once successfully, asserts `world.seq == MAX`, and the next schedule panics. So the
   register sentence "counter-shaped allocation never issues the maximum" is false for two of its own listed
   symbols. The fail-at-`n = max` threshold (`allocCounter_fails_iff`) is right for both.
2. `World.seq` is `u64` (`world.rs:57`) while every witness (`last_counter_identity`, corpus
   `E-counter-last-values`) is `u32Max`. The theorems are parametric in `maxValue`, so the statement covers
   it, but the named instance for the scheduler is not the production width.
3. `bump_invalidates_old_events` is arithmetic over a definitional `eventLive := (=)`. That a wake handler
   compares the event's generation to the owner's current one is not modeled here; nothing in this contract
   ties each handler to `eventLive`. The theorem is true and weak: the real obligation is TIM-04.
4. "Pairwise distinct" is within one run of `allocRun` from one counter; `Nodup` of the issued list says
   nothing about liveness versus other generations of the same owner (no live-set is modeled). The FND-07
   obligation text in the campaign ("no silent wrap or live-generation reuse; tombstones") is not reached; the
   register gap states tombstones are a world-domain matter.
Casts: `castU8` is `n % 256` and `part as u8` on a `usize` truncates mod 256, same; the identity theorem
needs `i < len ≤ 64`, which `pack_validation.rs:156` (`(1..=64).contains(&body.parts.len())`) provides.
The `WoundId(chosen as u8)` and `by as u16` casts at neighbouring sites are not covered.

## Preconditions
Satisfiable: `allocRun_issues_consecutive .checkedNamed u32Max 3 0 [0,1,2] 3 (by decide)` elaborates; witnesses
`last_counter_identity`, `last_length_identity`, `castU8_identity_on_validated_bodies`. `bump_invalidates_old_events`
needs an applied allocation and `old ≤ g`, both reachable.

## Weakened model
`Weakened.not_counter_total` (`allocCounter .checkedNamed u32Max u32Max` fails: a wrapping bump would make the
allocator total, which is the exact danger), `not_cast_injective` (`256` aliases `0`). Real. Missing: no
weakened model separates shape A from shape B, which is how finding 1 escaped.

## Implementation mapping
Statement symbols are 13 production sites; none is driven: the adapter lists `alloc-counter`,
`alloc-by-length` and `tick-instant` under `undriven_ops` (private state), so conformance is `unsupported`,
correctly. The 20 `alloc-counter` corpus lines have model-computed expected values and no executor. What the
production test suite pins independently: scheduler sequence and wake generation exhaustion
(`numeric_envelope_tests.rs:52-67`, episode `next_episode` as well); the unchecked `+= 1` sites rely on
`overflow-checks = true` (`Cargo.toml` `profile.dev`, `profile.release`; `iteration` inherits release), which
the register records as an assumption.

## Findings
1. (medium, statement) Split the allocation shape: `allocPostRead` (identity = old counter, maximum never
   issued) for episode, injury, battle counters; `allocPreBump` (identity = new counter, maximum issued, the
   increment fails at `n = max`) for `World::schedule` and `wake_gen`. Re-word the register sentence and add
   a witness at `u64Max` for the scheduler. Owner: found lane.
2. (low-medium, statement) `eventLive` is a definition, not a handler property; either say in the contract
   that handler comparison is assumed (cite TIM-04) or move the clause out of FND-07.
3. (low, evidence) `cases`/`E-counter-last-values` list ops that nothing executes; mark them model-only.
   Add an owner-crate test hook (as the manifest note suggests) or leave conformance `unsupported` and drop the
   case id from `cases`.
4. (info, outside this contract) `ItemId`, `PlayerId` etc. are `pub` tuple newtypes (`ids.rs:20`); the
   typed-ID discipline is a convention, not a type invariant, so "never reused" rests on every constructor site
   using an allocator.
