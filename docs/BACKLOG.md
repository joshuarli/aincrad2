# Backlog

Deferred work and unresolved findings from earlier plans. The [roadmap](ROADMAP.md)
owns sequencing and the current task. Subsystem design gaps stay in their owning docs;
this file keeps cross-cutting acceptance work and unresolved findings from retired plans.

## Confirmed code gaps

- **Fact-sale accounting.** Each fact in a bundled sale inherits the whole sale price
  in `crates/analysis/src/knowledge.rs` (`travels`, `board`). Deduplicating the legs on
  a person's sheet does not establish a per-fact price. Define the recorded allocation
  before presenting per-fact proceeds or ranking facts by money earned.
## Storytelling and release readiness

The saved ten-seed review diagnostic uses 100 people, five floors, 90 days, and the
`exercise.kdl` overlay. It is not the final freeze packet. Its runs match code identity
`5bf8eac1018c5aaccee75df1aeba4dec9e615d409d959b4f8c5403c6ad95904e` and content
fingerprint `bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`.
Invariants pass and sampled owned state peaks at 391,842 B/player against 393,216.
Encoded chronicle peaks at 2,011 B/player-day against 2,048. Raw postcard chronicle ranges
from 6,545 to 13,510 B/player-day; it is a diagnostic, not the encoded chronicle gate.
This overlay batch is a review diagnostic, not release acceptance or progression
qualification. The earlier no-overlay values of 388,762 B/player and 1,907 B/player-day
belong to a different build and content identity and are stale. The batch timing overlapped
with Chromium and is not timing evidence.

The scripted external-input witness passes in `experiments/acceptance.py`, but the saved
diagnostic reports are not the final freeze packet. Regenerate the witness with the ten
release runs after the binary and content freeze. An earlier seed-10 release comparison after
the zstd commitment-page change used five
valid interleaved pairs: median elapsed time fell from 29,483,327 µs to 27,181,148 µs,
with every pair favoring the candidate and identical final hashes. Its slowest candidate
run was 27,360,228 µs against the 5,000,000 µs release-speed limit, so the gate remains
failed. This is diagnostic evidence, not progression qualification.

The release profile now uses one codegen unit. Five additional valid interleaved pairs on the
same seed-10 workload measured a baseline median of 26,674,159 µs and a candidate median of
25,833,873 µs. All five pairs favored the candidate by 751,921–1,112,349 µs, with a median
paired difference of -875,574 µs. Final hashes and the 39,184,158-byte owned-state bound were
unchanged. The worldlab executable is now 36,809,352 bytes, down from 53,258,632 bytes. The
`a2-server` binary is 15,283,256 bytes, down from 23,330,392 bytes. The Linux x86_64 gateway
binary size gate is unavailable on this macOS arm64 host. The speed gate still fails; one run
of the normal Cargo artifact took 25,078,652 µs. These seed-10
comparisons remain diagnostic and are not the ten-seed review packet.

An earlier saved seed-1 rendered `worldlab prose` report has no text-lint hits and passes
the three P3 prose checks: 4.0% of lives share the most common line (limit 20%),
sentence-shape variety is 78 per 100 life lines (minimum 66), and mean life-story
length is 558 characters in the world measure and 552 in the rendered pages (limit
600). These are prose results on an earlier saved diagnostic world, not release-speed
evidence.

The official 100-biography review at `experiments/final-review` is
`pending-human-grades`. Its saved ten-seed runs under
`batches/review-2026-10-23` are diagnostic inputs, not the final freeze packet. Regenerate
ten matching release runs after the binary and content freeze, then grade that packet. The
saved runs have code identity
`5bf8eac1018c5aaccee75df1aeba4dec9e615d409d959b4f8c5403c6ad95904e` and content
fingerprint `bf7a6a0b2dc50b8de6f25232bf8e822acee1fddec30b387b2d95e1ad7569f885`.
`experiments/assess_review.py` verified all 100 source records and leaves their grades
blank for the owner. The prior independent advisory pass scored a median 6/12, with
8% at 4 or below; those scores are from the earlier sample and are stale after the
biography selector change. They were approved as draft guidance for cognition work,
not as owner grades. The earlier provisional review is recorded
[here](story-reading/biography-review-100-2026-10-22.md). The career-origin Keep
Company goal fix preserves a goal whose tavern method can find company while still
expiring a goal tied to an unavailable friend; in seed 1, Hina's Keep Company
abandonments fell from 74 to 29. Use the owner's grades from the current packet before
claiming that cognition acceptance has passed. The
[biography review rule](worldlab.md#biography-review) remains required.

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
release-speed gate remains failed. The saved owner-review packet needs
refreshing after the binary and content freeze; its 100 biography grades remain pending. This
comparison does not qualify progression.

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
