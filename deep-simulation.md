# Deep simulation follow-up: incident sharing in the text client

Status: preflighted; the follow-up has not started. The original deep-simulation campaign closed on 2026-10-12; its outcomes and deferred work are recorded in [CAMPAIGN-DEEP-SIMULATION.md](docs/CAMPAIGN-DEEP-SIMULATION.md).

Goal: let a human using worldlab play inspect the incidents they hold and tell one to another person as they hold it.

Deliverables:

1. A text inspection lists the controller's own incidents and gives the fields needed to select one.
2. A text command tells one selected incident as held.
3. The text-client instructions and focused tests cover the new commands.

Last accepted checkpoint: code at main, 716ce139, checked during preflight. Rebase the baseline to current main when execution starts; no code change from this follow-up is accepted.

Provisional work: none.

Current steering decision: deliver one serial, end-to-end text-client item. Preserve the existing protocol and simulation behavior.

Next substantive milestone: complete item I1 and its focused acceptance checks.

Provisional-work cap: one item. New per-person memory: zero; display is bounded by the existing incident limit.

## Charter

The original campaign's P0 through P7 work is closed. Use its final report as the evidence for that work. This follow-up addresses only the recorded gap that the text client cannot tell an incident.

Preserve the simulation's point of view. Decisions and displays may use only the controller's Observation. An incident is what its holder believes happened, not world truth.

Use existing protocol and simulation behavior. Do not add or change a public protocol field or type, dependency, saved-state value, format bump, or content pack rule. The internal worldlab inspection type may gain an incidents variant. An incident tell must carry the selected IncidentRef with no doer override. Existing validation rejects incidents the teller does not hold or has withdrawn.

Work serially in the current checkout. This item is small and all code changes touch the same worldlab client surface. Do not create lanes or worktrees. Keep unrelated owner changes intact.

Do not commit or push. The owner has not authorized either.

Do not run formatters. Keep the implementation within worldlab and the text-client documentation. If the existing protocol cannot support the item without a public contract or saved-state change, park it and report the exact boundary.

Use the narrowest tests and documentation check below. Do not run make ci, make exercise, a release build, or a simulation batch: this item changes only external text input and inspection.

At the I1 checkpoint, review the accepted diff and evidence before selecting any follow-up. Do not open another item in this campaign.

## Decisions

### Owner-decided

None.

### Prescribed

- The completed campaign is the baseline. Do not reopen its built P0 through P7 deliverables.
- Add an incidents inspection that reads only the current controller's own Observation.me.incidents. Show kind, doer, target, day, source, and status so the controller can choose an incident and distinguish withdrawn claims.
- Add the command form: tell-incident PLAYER KIND DOER TARGET-OR-NONE DAY. Resolve players by the current name or ID rules and the incident kind by its pack name. Accept none as the missing target.
- A text command tells one incident as held. It sets IncidentAssertion.doer to none. Do not add a text command for making a false claim.
- Let World::apply remain the authority for whether an incident is held and tellable. Keep its existing invalid-params result for missing or withdrawn incidents.
- Keep tell PLAYER as an introduction and preserve the existing fact form of tell.
- Do not change protocol versions, snapshots, formats, tuning, content, or simulation resolvers.

### Delegated

Choose the display wording and ordering to match neighboring inspections in crates/worldlab/src/reader.rs. Keep incident ordering stable and use the Observation's order. Log only decisions that change behavior or the interface in the short campaign log below.

## Baseline

At preflight, main was 716ce139. The completed campaign report is the authority for its old measurements and known limitations; those measurements are not assumed current.

Current code supports incident assertions in Act::Tell and IncidentRef names an incident by kind, doer, optional target, and day. The simulation checks that a tellable incident is held and not withdrawn. Its incident tests cover successful telling, propagation, and invalid or withdrawn claims.

The text client currently parses tell as an introduction or a fact tell. It initializes incidents as empty. The Observation already contains the controller's own incidents. The human reader does not render them yet. The JSON Turn input to worldlab play already accepts the protocol shape.

These facts bound the change to worldlab's client parser, reader, in-run help, and the text-client instructions in docs/protocol.md. They do not require a simulation or protocol change.

## Sequence

### P0: establish the execution baseline

Before editing, inspect git status and current main. Preserve owner changes and identify the exact revision used.

Run the existing worldlab client test that covers introductions and fact telling. Record its result and elapsed time. Do not assume the failures listed in the 2026-10-12 report still exist. If the test fails before the change, trace its cause before editing and keep the baseline failure separate from this item.

    cargo test --profile iteration-test -p a2-worldlab client::tests::text_commands_map_to_protocol_without_advancing_the_world

Build the iteration worldlab binary and record its byte size and build time:

    time cargo build --profile iteration -p a2-worldlab
    wc -c < target/iteration/worldlab

Repeat both measurements after I1 with the same commands. docs/PERF.md defines no worldlab binary-size ceiling, so report the size delta without inventing a threshold. No persistent simulation memory is added; the requested display allocates rows bounded by incident-limit.

After adding the parser and reader tests, run:

    cargo test --profile iteration-test -p a2-worldlab text_incident

    cargo test --profile iteration-test -p a2-sim incidents::tests::a_told_incident_reaches_the_hearer_as_told_one_hop_further_and_as_sure_as_a_fact_from_the_same_mouth

If a focused test or the iteration build takes more than three minutes on an otherwise quiet host, inspect compilation and check scope once. Make one bounded loop repair only if it can be done without widening this feature. If the same acceptance failure remains after one root-cause fix and retry, park I1 with the reproducer and result instead of repeating the attempt.

### I1: inspect and tell a held incident

Owned files:

- crates/worldlab/src/client.rs
- crates/worldlab/src/reader.rs
- crates/worldlab/src/main.rs
- docs/protocol.md

Implement the incidents inspection and tell-incident command. Follow the existing inspection and parser patterns. Keep the human command limited to incidents present in the controller's own Observation. Do not add a second source of incident truth.

Add a client test named with the text_incident_command prefix that constructs an Observation with a held incident and asserts the parsed Act::Tell names the exact incident and has no doer override. Add a reader test named with the text_incident_inspection prefix that verifies the incidents inspection shows the fields needed by the command, including a withdrawn status. Cover a missing or malformed argument and an unknown incident kind. Keep the existing introduction and fact-tell cases passing.

Reuse the existing simulation tests for tell propagation and invalid or withdrawn incidents. Do not duplicate simulation mechanics in worldlab. If the parser and resolver cannot be joined by the existing test fixtures, add the smallest worldlab test that submits the parsed act to World::apply with a held incident; do not expose a simulation test helper solely for this test.

Update docs/protocol.md §8 with the inspection and command syntax. State that the command tells the incident as held.

Acceptance:

- The text incidents inspection lists only the controller's own incidents from Observation.me.incidents, including status.
- The new command produces one IncidentAssertion for the exact kind, doer, target, and day selected, with doer set to none.
- A valid selected incident reaches the receiver through the existing Act::Tell resolver.
- A missing or withdrawn claim still fails with invalid-params. The receiver learns a told claim; it does not gain the underlying deed belief from the incident.
- Existing text introduction and fact-tell behavior is unchanged.
- The command and display do not read World state for subjective incidents.
- Both text_incident worldlab tests pass, the iteration worldlab binary builds, and mdtool check docs/protocol.md reports no new error.

Run the focused test first. Then build with:

    cargo build --profile iteration -p a2-worldlab

Run mdtool check docs/protocol.md after editing the documentation. Do not widen verification unless a changed consumer is not covered by these checks.

## Acceptance review

Judge the gate against four cases:

- Improvement: the new test fails when the parser drops the selected incident and passes when it creates the expected Tell.
- Regression: existing introduction and fact-tell parser tests continue to pass.
- Invalid input: a malformed selection is rejected; an incident the controller does not hold remains rejected by World::apply.
- Harmless relocation: moving an unchanged helper within worldlab does not count as a behavior failure; update the focused test filter and keep the same assertions.
- Unchanged consumer: JSON Turn input and direct protocol callers keep the same Act::Tell contract.

The simulation incident tests are the downstream behavioral proof for source, hops, evidence, and learning. The new worldlab test proves the text client supplies that existing contract. Do not infer population impact from a parser test.

## Execution boundary

This plan records a proposed local, reversible worldlab text-client change and its documentation. It does not authorize implementation. Start only after the owner requests execution. It does not authorize commits, pushes, publishing, new dependencies, protocol changes, saved-state changes, or simulation tuning. Park any work that needs one of those and report the evidence and smallest owner decision required.

No performance measurement is required: the added display is bounded by the existing incident limit and runs only when requested; command parsing is outside simulation decision code. If implementation adds work to a simulation hot path, stop and report before adding it.

## Non-goals

The original campaign's other deferred items stay deferred. This follow-up does not add written incidents from guides or boards, absence-with-a-cause incidents, AffairBelief conversion, broader belief-use capture, expected-answer decay, social mechanics, or new population claims. The report records the evidence and rationale for those deferrals.

Do not fix unrelated baseline failures or the report's other open observations in this item. If the incident-telling path exposes a specific correctness defect, capture a minimal reproducer and park it for owner direction rather than expanding the scope.

## Reference

- [Campaign completion and remaining limitations](docs/CAMPAIGN-DEEP-SIMULATION.md), especially §15 and Appendix A.
- [Protocol and text-client contract](docs/protocol.md), especially §8.
- crates/protocol/src/incident.rs and crates/protocol/src/turn.rs define IncidentRef, IncidentAssertion, and Act::Tell.
- crates/sim/src/incidents.rs owns incident telling and its existing behavioral tests.
- crates/worldlab/src/client.rs parses text commands; crates/worldlab/src/reader.rs renders observations; crates/worldlab/src/main.rs prints in-run help.
- [Performance budgets](docs/PERF.md): no simulation or batch performance gate applies unless the change reaches a measured hot path.

## Decision log

- 2026-10-21, prescribed: the original deep-simulation campaign is already closed. This draft is a one-item follow-up for its explicit text-client incident-telling gap.
- 2026-10-21, prescribed: tell incidents as held through the existing protocol shape. Keep lying and protocol changes out of scope.

## Campaign log

- Preflight: current code supports protocol incident telling and rejects unheld or withdrawn claims. The worldlab text parser emits no incidents for its tell command, and the human reader has no incidents inspection.
- Proof: the existing incident-propagation test passed (1 test, 0.57 seconds). The existing text introduction/fact-tell parser test passed (1 test, 0.22 seconds); its first compile took 1 minute 30 seconds and reported existing dead-code warnings in sim and worldlab.
- Preflight check: mdtool check --untracked deep-simulation.md reported zero errors and warnings; its sole note is the intentionally removed ascent campaign context file.
- Accepted work: none.

## For the owner afterwards

Review the text-client command and the updated protocol instructions. Decide separately whether any limitation listed in the original campaign report should become a future campaign.
