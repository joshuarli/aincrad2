# Backlog

Deferred work and unresolved findings from earlier plans. The [roadmap](ROADMAP.md)
owns sequencing and the current task. Subsystem design gaps stay in their owning docs;
this file keeps cross-cutting acceptance work and unresolved findings from retired plans.

## Confirmed code gaps

- **Fact-sale accounting.** Each fact in a bundled sale inherits the whole sale price
  in `crates/analysis/src/knowledge.rs` (`travels`, `board`). Deduplicating the legs on
  a person's sheet does not establish a per-fact price. Define the recorded allocation
  before presenting per-fact proceeds or ranking facts by money earned.
- **Three `a2-analysis` tests fail on `HEAD`.** `expeditions::tests::a_life_tells_an_outing_by_how_they_went_how_far_and_how_it_went`,
  `verdicts::tests::each_verdict_is_reached_by_what_decides_it_and_missed_without_it` and
  `motive::tests::a_plan_whose_goal_was_taken_up_for_temperament_alone_is_told_by_the_goal_not_by_the_temperament`
  fail on commits that predate the 2026-10-25 and 26 work (checked at `3c563a39`), and no gate runs
  them (the suite takes about 35 minutes). The first reads real chronicle events stamped with the
  outing number it also makes up by hand, the second expects a lasting-injury event on an outing whose
  tally counts wounds, and the third compares counts over a seeded world (1,552 told by the goal
  against 1,625 by temperament). Find each cause before changing an expectation.
- **One `a2-worldlab` test fails on `HEAD`.** `tests::peak_memory_components_capture_the_live_observer_and_capacity_at_the_peak`
  pushes a propagation record and then expects the world's snapshot unchanged; it fails the same way at
  `b1fe6728`, before the 2026-10-26 speed work. Decide which half of the test is wrong.
- **The SDK fixture was edited, not run.** The one name in
  `tests/conformance/paired-hidden-worlds-v43.json` changed with the larger name pool
  ([content-cardinal §5](content-cardinal.md)); `packages/sdk/tests/bot/helpers.test.ts` reads the file
  and its tests were not run.

## Scaling follow-ups

Measured limits and the order of work are in [SCALING](SCALING.md); what is not done:

- **An `EventLog` type** behind the roughly 700 reads of the chronicle, backed first by a `Vec`, then by
  sealed segments, so a run's resident size stops growing with its length; the evaluation then streams.
- **A smaller event.** 168 to 220 bytes today (`Reason` carries a `String`); 40 to 60 is the aim.
- **Battle content for floors 11 to 100.** The runtime pack stops at floor 10 because lords, named
  fish and monsters beyond it have no battle counterpart (floors 11 to 20 alone lack 20 lords, 20 fish
  and 130 monsters). Generate the declarations from the floor tables and review a sample.
- **Quadratic terms that remain at 10,000 players.** The local-attention draw of strangers, the
  `observe_projection` closure, the crime board, and `capture_decision_evidence` (narrowing it to the
  actor's place changed output; find who shares the episode and stands elsewhere first).
- **Qualification after the 2026-10-26 changes.** The names ([content-cardinal](content-cardinal.md#generated-player-names)), the location
  index and [D204](DECISIONS.md#d204--record-no-learning-event-for-a-deed-tally-a-person-watches) change run
  hashes. Inputs and propagation were byte-identical on the runs compared, so stage results should
  stand, but stages A and B ([BALANCE](BALANCE.md#open)) were not re-run on the final tree.
- **Branches left unmerged.** `fix/memory-audit-lifecycle` (conflicts in seven places; it removes a
  memory capture that `main` has since added, and its own message calls it incomplete),
  `park/visual-acceptance-review` (parked on purpose), and the remotes `campaign-webgame` and
  `prototype/vendored-minisearch`.

## Storytelling

- **Lives without a thread.** In the 100-life reading accepted by
  [D196](DECISIONS.md#d196--accept-the-diagnostic-biographies-and-stop-the-speed-campaign), repeated
  betrayals, money losses and mourning often lack a continuing pursuit or a causal connection; the
  stronger lives show goals, skills or belief-led choices.
- **Prose.** Two vague referents (an unnamed guild on floor 4, a promise without terms on floor 5) have
  template fixes with passing render and lint tests; `worldlab prose` has not been rerun on a saved world.
- **Open wording.** Whether battle narration needs spouse or errand context, and whether insect head,
  damaging-graze and bleeding-death wording reads correctly. Daily theft streaks were observed; no rate
  limit was adopted. Other recognition and telling work belongs to [STORY](STORY.md#8-open).
- **Body-plan sheets** should show a wireframe with named parts and where blows land, not only a list.
- **Release speed** misses its budget (about 24,000,000 µs against 5,000,000); [PERF](PERF.md) owns the
  measurement. Speed is the current priority ([D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients)).

## Browser prototype

Frozen by [D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients) until 10,000 players over 100 floors are worked out.

`game/` is a captured prototype, not proof that a live browser client supports these
contracts. Verify the current protocol before implementing its old findings:

- An external controller's Mind view does not expose the native plan; the prototype
  substitutes a native twin. Define the view of a standing plan without borrowing
  another controller's private state.
- Fight requests lack a durable log and a deadline display; the prototype reconstructs
  changes between requests. Clarify policy changes while a by-hand fight is waiting.
- Death relationships lack day/cause detail, and a dead controller has no final
  observation. Decide what a final subjective view may reveal; the omniscient history
  page must not silently become a live information source.
- Expand captures beyond Town of Beginnings, West Field and East Hills. Verify the
  quoted +2 temper, hide yield and draught timing instead of carrying prototype guesses
  into a live client.
- Keep foe health bands unless the character has earned a more precise estimate;
  any perception, bestiary or repeated-fight mechanism must preserve subjective
  information for simulated and external controllers alike.
- Add place banners and time/weather variants. Refresh copied report styles with
  `python3 scripts/visual/game_assets.py`, then bring the You screen and shared
  components into the shipped report design.

## Other retained acceptance

Cooking's poorest-tenth guard and demonstrated use of each extension remain in
[COOKING](COOKING.md); battle findings and the old morale-cascade bound need current
evidence under [battle status](battle/STATUS.md). SDK/gateway/Harbor implementation is
complete; its closeout did not run full workspace CI or optional model trials.
