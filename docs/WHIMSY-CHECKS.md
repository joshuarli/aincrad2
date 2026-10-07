# Whimsy focused verification

Verified on 2026-10-07 in the isolated Whimsy worktree, with the compiler cache
wrapper disabled and existing local artifacts reused. No formatter, release
build, workspace test run or full gate was used.

- Simulation: 39 focused tests passed: five retained-work cases, twelve
  countryside cases, ten rituals cases and twelve existing moment/journal cases.
  These cover real acquisition and making, timed signs and persistent mishaps,
  higher trained quality, replay and invalid snapshots, ownership and lot/lore
  transfer, spoilage, death interruption, exact carrying capacity, unsafe ordinary
  recipes, all six inspiration flavours and native/owned subjective stats.
- Cardinal life compiler: seven focused tests passed, including malformed input,
  loaded-pack constraints and the first floor's exact authored catalogue.
- Native choices: picnic and field offering tests passed. Protocol: typed gift and
  picnic wire round-trip passed. Analysis: gifted keepsake and countryside
  biography subject/purity tests passed. Registry sortedness passed.
- `python3 content/cards/whimsy/check.py` passed for 36 finds, 30 fares,
  25 creature tastes and 12 doubles, covering all fifteen rules and seven harms.
- `cargo check --offline -p a2-worldlab` passed.
- `a2-cardinal check-bridge content content` passed: every world monster,
  weapon, armor, remedy and field tool has its battle counterpart.

The targeted simulation command was `cargo test --offline --profile
iteration-test -p a2-sim --lib -- bridge::work life::countryside life::rituals
life::whimsy --test-threads=1`. The compiler command selected only
`life::tests` in `a2-cardinal`.

Expanded authored content changed the compiler's exact catalogue counts; those
expectations were updated rather than relaxed. Three test fixtures assumed
empty startup state or a recipe family absent from the shipped tree; they now
preserve condition end events, compare actual startup ownership and use a real
ordinary recipe. Existing moment eligibility tests exclude the newly added
flavours only in their isolated weather/hour/day fixture. Their all-flavour
replacement and projection check now exercises all six.

The combined campaign exercise, full gate, three-seed 180-day counters and a
human controller playing inside a work bout were not run. Resolve's completed
fight consumption and the latest history presentation are integration seams with
the Tempo and observer lanes; this worktree supplies their typed condition and
read-only retained-record telling interfaces.
