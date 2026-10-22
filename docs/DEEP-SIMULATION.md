# Deep simulation

## Completed: share a held incident in the text client

**Status: complete.** `worldlab play` now displays the player's held incidents and
accepts `tell-incident PLAYER KIND DOER TARGET-OR-NONE DAY`. The command uses only the
player's observation, queues the selected claim without replacing its doer and submits
it through the existing action loop. JSON inspection returns the existing incident
list. Focused parser and reader tests, the existing incident propagation and rejection
tests, and the iteration build pass. The text client's internal inspection enum has a
new `Incidents` variant. There is no external API, protocol, saved-state or
incident-format change.

The original deep-simulation implementation closed on 2026-10-12. Aincrad3 is paused.
The unfinished Lean verification work is not a prerequisite; retain the existing
verification, determinism and subjective-view guards.

The original deep-simulation implementation closed on 2026-10-12. Incidents,
impressions, presumed knowledge, expected answers, causal attribution, raid roster
input and muster briefings are already built. Their contracts belong in
[knowledge and social behavior](knowledge-and-social.md),
[agent cognition](agents.md) and [the protocol](protocol.md); do not rebuild them.

### Why this task remains

The protocol already carries the controller's own incidents, and `Act::Tell`
accepts incident assertions. Complete JSON turns continue to use that existing
incident contract.

| Part | Owner |
|---|---|
| Command parsing and existing player-name/ID resolution | [client.rs](../crates/worldlab/src/client.rs) |
| Human and JSON inspections | [reader.rs](../crates/worldlab/src/reader.rs) |
| In-run help and queued-act submission | [main.rs](../crates/worldlab/src/main.rs) |
| Incident identity and assertion shape | [turn.rs](../crates/protocol/src/turn.rs), [incident.rs](../crates/protocol/src/incident.rs) |
| Existing propagation and rejection tests | [incidents.rs](../crates/sim/src/incidents.rs) |
| User instructions | [Text client](protocol.md#8-the-text-client-worldlab-play) |

### Delivered

1. Add `Inspect::Incidents` and the `incidents` command. Human output must provide
   the kind name, doer ID, target ID or `none`, day, source and status needed to
   select a claim. Keep the observation's order and distinguish withdrawn claims.
   JSON output is the existing incident list.
2. Add `tell-incident PLAYER KIND DOER TARGET-OR-NONE DAY`. Resolve the recipient,
   doer and optional target with the current name/ID rules, and the kind by its
   pack name. Queue one `Act::Tell` with no facts, one `IncidentAssertion`,
   `doer: None` and `via: None`. An action submits the queued act through the
   existing text-client loop.
3. Update in-run help and the text-client instructions with the syntax and one
   inspect/tell/action example. The command tells the selected incident as held.
4. Add focused parser and reader tests using the `text_incident` name prefix.
   Cover both a target and `none`, withdrawn status, a missing or malformed
   argument, an unknown kind and JSON inspection. Preserve introduction and
   fact-tell behavior.

Use `Observation.me.incidents` as the sole source of subjective claims. Reuse
existing pack labels and name resolution without querying another person's
incident store or the chronicle. Let the existing resolver reject an incident
that is missing or withdrawn; an inspection never advances simulation time.

The implementation belongs in the three worldlab files above and
`docs/protocol.md`. It needs no protocol change, saved-state or format bump,
content change, dependency, new per-person memory or simulation tuning.
If a concrete resolver defect blocks the feature, preserve its reproducer and
record it separately from this client task.

### Acceptance

The parser tests must prove that a selection yields the exact incident reference
with no doer override. The reader tests must prove that only the supplied
observation's incidents are rendered, with enough information to use the command.
Include an empty inspection and a withdrawn claim.

Reuse the existing simulation tests for propagation, provenance and rejection.
Add the smallest worldlab integration test joining parsed input to submission if
the existing fixtures can exercise it: a valid claim reaches the receiver as told,
without teaching the underlying deed belief; unheld and withdrawn claims remain
`invalid-params`. Do not add public simulation helpers just for this test.

Run the existing parser test before editing, then rerun it with the new tests:

```sh
cargo test --profile iteration-test -p a2-worldlab text_commands_map_to_protocol_without_advancing_the_world
cargo test --profile iteration-test -p a2-worldlab text_incident
cargo test --profile iteration-test -p a2-sim a_told_incident_reaches_the_hearer
cargo test --profile iteration-test -p a2-sim a_teller_may_name_another_doer
cargo build --profile iteration -p a2-worldlab
```

Run `mdtool check docs/protocol.md docs/DEEP-SIMULATION.md` when available;
otherwise check their relative links and headings. Report baseline failures
separately. This client-only feature does not require a simulation batch, a
release build or a population-performance claim.

**Done means:** a human can inspect a held incident, select it from the displayed
fields, queue it, submit it with an action and see the existing resolver's result.
Update this document's status when those checks pass; choose the next item
explicitly instead of reopening the completed implementation.

## Deferred simulation work

These are separate candidates, not prerequisites for incident sharing:

- **Written incidents:** guides and boards do not teach incidents.
- **Absence with a cause:** the old campaign did not meet its trigger for this
  bridge; it must be justified with fresh measurements before implementation.
- **Affair evidence:** `AffairBelief` remains a separate store.
- **Broader belief-use capture:** attribution remains limited to route and
  zone-danger beliefs.
- **Expected-answer decay:** repeated refusals can suppress future proposals of
  that class indefinitely; any decay needs a separate design and evidence.
- **Societal impact:** the old roster result changed sign between trees, briefings
  had no batch stakes, and lie-driven paths were exercised only by fixtures.
  These are limits on demonstrated impact, not missing implementations.

The original measurements and reader packets are historical evidence, not current
qualification. The [completed report at its retained revision](https://github.com/joshuarli/aincrad2/blob/47db304edb7bd3a387dbec8060c2c0f31811df70/docs/CAMPAIGN-DEEP-SIMULATION.md#15-final-report-2026-10-12)
records them. Current qualification priorities belong in [ROADMAP](ROADMAP.md).
