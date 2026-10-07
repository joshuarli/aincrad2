# Dwelling capacity validation

## Reproduced failure

The rental-bed-capacity-fivefold diagnostic authored 120 beds in The Church
Dormitory, 140 in The Lamplighters' Hall, and 110 in The Carters' Yard. The native
`household-formed` receipt records one joining tenant and a fixed vector of at most
63 housemates. The 65th tenant therefore crashes when `World::move_in` collects
64 existing tenants into that vector, after changing household occupancy.

The economy agent preserved the original failed seed 1 (`job.json` exit 101),
and its independent reproduction backtrace is at
`/home/josh/d/a2-balance-1000-2026-10-07/b1-corrected-smoke/rental-bed-capacity-fivefold-failure-repro-s1.log`.
This unsupported candidate remains failed; its incomplete outcomes cannot supply
balance denominators. No content numbers or simulation behavior were changed here.

## Contract and fix

Dwelling capacity is now limited to the participant capacity of the authoritative
native `HouseholdFormed` schema: currently 64 beds. `DwellingDef::validate_beds`
sums native person roles and group-role capacities. It introduces no second tuning
constant. Cardinal checks each parsed dwelling with its source path, including
overlay patches; `Content::from_bytes` checks every loaded pack unconditionally,
including source-less and retired-slot packs; `Content::validate_runtime` uses
the same check.

This tightens authoring and loading validation for previously accepted inputs that
could crash a resolver. The receipt representation, serialized content layout,
PACK_FORMAT 43, and PROTOCOL_VERSION 23 remain unchanged. Packs with supported
capacities retain the same serialized bytes and fingerprint.

## Focused verification

Both minimal tests were added and run before the production change. A 64-bed
dwelling compiled/loaded successfully, while the expected rejection of 65 beds
failed because both entry points returned `Ok`. Logs: `red-compile.log` and
`red-load.log`.

Commands, run sequentially with existing iteration artifacts:

```sh
/home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-content dwelling_household_receipt_capacity_is_checked_when_loading -- --exact tests::dwelling_household_receipt_capacity_is_checked_when_loading
/home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-cardinal dwelling_household_receipt_capacity_is_checked_at_the_native_boundary
/home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-content --lib
/home/josh/.cargo/bin/cargo test --profile iteration-test -p a2-cardinal --lib life::tests
```

The loader regression covers the source-less bypass. The authored-pack regression
covers compilation at 64, runtime validation, normal serialized loading, loading
with retired slots, source rejection at 65, and rejection of an overlay with its
overlay filename. Errors name the dwelling, supplied capacity, and supported
maximum. Content unit tests: **43 passed** (`content-focused.log`). Cardinal life
tests: **7 passed** (`cardinal-focused.log`), including the new regression. No
world runs, full CI, dependency changes, or formatters were used.
