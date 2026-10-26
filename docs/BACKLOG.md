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

## Storytelling and release readiness

The retained ten-seed review diagnostic uses 100 people, five floors, 90 days and
`exercise.kdl`, with code identity
`3484c694db2e049be9bc270a8746588d19d6df18e89cae7d21183c95df5b98a1` and content
fingerprint `bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`.
All ten runs pass invariants, native determinism and replay. The matching scripted
external-input witness also passes with four input frames and no paid calls.
Sampled owned state peaks at 39,249,766 B total, or 392,498 B/player rounded up,
against 393,216. Encoded chronicle peaks at 2,011 B/player-day against 2,048.
The release memory gate's sampled daily bound remains a sample, not allocator RSS.
The initial audit replay omitted daily validation and checkpoint cache allocations,
and initialized packs through a different ownership path. Those lifecycle differences
are corrected, and the audit now measures validation decoded-page peaks and tuning
observer finalization. It writes `memory-audit.json` only when that measured peak
covers the saved sample and is under 393,216 bytes per player. The earlier lower
peak reports are not certificates for the original workload. The current tree has
no new certificate for that workload.
The normal executable must be frozen again before current-tree qualification.
The observer sampled
4,784,259,072 B of process-tree RSS during the complete batch and evaluation;
that is a separate memory scope. Release speed fails at 21,817,781 µs against
5,000,000. The performance lease and interval host checks covered the command.
This overlay batch is a 90-day review diagnostic, not full release acceptance or
progression qualification. Its retained worlds have a current review-validation
consumer under `.work/tmp/frozen-review-bindable/`.

The [current delegated AI review](../experiments/review-3484c694db2e/README.md)
contains 100 completed biographies with validated source identities. It fails at
median 6/12 against 8/12. Five percent score 4 or below, satisfying that separate
limit. The owner asked the assistant to do the reading. This assessment does not
establish the human review required by the existing acceptance contract. Owner decision,
2026-10-24 (D196): the owner accepts this 100-life packet as the human review. The acceptance
binds the code and content identities recorded above; reuse after a freeze must re-establish
matching runs and review text. Repeated
betrayals, money losses and mourning often lack a continuing pursuit or a causal
connection. The stronger entries show goals, skills or belief-led choices.
Cognition acceptance has not passed. The earlier ungraded review packets and
advisory scores remain historical inputs.

The release profile now uses one codegen unit. Five additional valid interleaved pairs on the
same seed-10 workload measured a baseline median of 26,674,159 µs and a candidate median of
25,833,873 µs. All five pairs favored the candidate by 751,921–1,112,349 µs, with a median
paired difference of -875,574 µs. Final hashes and the 39,184,158-byte owned-state bound were
unchanged. The worldlab executable is now 36,809,352 bytes, down from 53,258,632 bytes. The
`a2-server` binary is 15,283,256 bytes, down from 23,330,392 bytes. The Linux x86_64 gateway
binary size gate is unavailable on this macOS arm64 host. The speed gate still fails; one run
of the normal Cargo artifact took 25,078,652 µs. These seed-10
comparisons remain diagnostic and are not the ten-seed review packet.

The current frozen seed-1 rendered `worldlab prose --no-decisions` report passes
the three P3 prose checks: 5.0% shared lines, 80 sentence shapes per 100 lines,
and mean life-story length 580 characters in the world measure and 556 rendered.
The overall command fails on two vague referents: an unnamed guild on floor 4
and a promise without terms on floor 5. Watch measures remain diagnostic.
The authored templates now name the bound guild and describe the refusal as
turning down an offer. Both focused render/lint regression tests pass. The saved
world's complete prose command has not been rerun with the revised packs.
The earlier 4.0%, 78 and 558/552 results belong to an older diagnostic world.

The cost-aware gate runner is documented in
[tiered verification gates](VERIFICATION-GATES.md). Its bounded checks do not replace the
release-speed budget or make progression qualification ready. Gate-command durations are
observational and do not provide paired release measurements. No simulator optimization
was selected from the gate-runner work. The current performance candidate reuses a
`CommitmentReader` in the `attended_player_mask` loop, caches up to four decoded sealed pages,
and uses bounded zstd level-1 decoding for propagation and commitment history. Five valid
paired seed-10 release runs favored the commitment codec by 1,751,726–3,142,732 µs, with a
median paired difference of -2,376,304 µs and identical world hashes. Owned state is
39,184,158 bytes (391,842 B/player against 393,216), and the worldlab executable is
36,809,352 bytes after the release profile change, down from 53,258,632 bytes. The
release-speed gate remains failed. The current matching packet and failed delegated review are recorded above. A later
performance candidate requires matching runs and review text before reusing that reading.
This comparison does not qualify progression.

The seed-1, 100-person, five-floor, 90-day history page is 8,919,115 bytes and has
2,244 sheets. The user accepted this page despite its size being above the
former 8.5 MB target. Keep this as the accepted 100-person reference; the separate
200-person page is diagnostic only. The report shares unchanged gear through a
represented item-kind sheet and omits item-kind sheets with no run representation.
Inventory, lots, equipment, fight rewards, kept cooking or fishing bouts, and first
dish, fish or plant records keep their item-kind sheets.

The theft story names an amount only when its optional amount span is present.
Remaining historical questions are whether battle narration needs spouse or errand
context and whether insect head, damaging-graze and bleeding-death wording reads
correctly in current fights. Daily theft streaks were observed, but no rate-limit
policy was adopted. Other recognition and telling work belongs to
[STORY](STORY.md#8-open).

## Qualification status

Progression qualification is not ready. The [roadmap](ROADMAP.md#next) owns its
prerequisites and sequence.

Later addition: body-plan sheets should show a wireframe with named parts and where
blows land, rather than only a list or strip.

## Browser prototype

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
Formal-verification obligations belong to [verification status](VERIFICATION-STATUS.md).
