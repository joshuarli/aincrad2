# Backlog

Deferred work, not the next task. Start with [Deep Simulation](DEEP-SIMULATION.md).
Subsystem design gaps stay in their owning docs; this file keeps cross-cutting
acceptance work and unresolved findings from retired plans.

## Confirmed code gaps

- **Fact-sale accounting.** Each fact in a bundled sale inherits the whole sale price
  in `crates/analysis/src/knowledge.rs` (`travels`, `board`). Deduplicating the legs on
  a person's sheet does not establish a per-fact price. Define the recorded allocation
  before presenting per-fact proceeds or ranking facts by money earned.
## Storytelling and release readiness

The latest ten-seed, 100-person, five-floor, 90-day release diagnostic passes the
sampled owned-state allocation bound (388,762 B/player against 393,216), encoded
chronicle budget (1,907 B/player-day against 2,048), invariants, native determinism,
and native replay. External-input replay still needs its local scripted witness. The
release speed gate fails: the slowest run took 38,101,182 µs against 5,000,000 µs.
This batch is diagnostic evidence, not progression qualification.

The latest seed-1 `worldlab prose` report has no text-lint hits, but three prose
checks fail: 21.0% of lives share the most common line (limit 20%), sentence-shape
variety is 36 per 100 life lines (minimum 66), and mean life-story length is 627
characters (maximum 600). This report rendered the page and took 75.8 seconds; it is
not a release-speed measurement.

The official 100-biography `qualitative-review.json` remains
`pending-human-grades`. An independent advisory pass on the current release packet
scored a median 6/12, with 8% at 4 or below. It misses the required median of 8. The
user approved these draft scores for continued cognition work. They are not owner grades
and do not complete acceptance. The earlier provisional review is a separate, prior
sample ([record](story-reading/biography-review-100-2026-10-22.md)). The career-origin Keep Company goal fix
preserves a goal whose tavern method can find company while still expiring a goal tied
to an unavailable friend; in seed 1, Hina's Keep Company abandonments fell from 74 to
29. Continue the
[biography review rule](worldlab.md#biography-review) with the current sample before
using a draft score to claim that cognition acceptance has passed.

The cost-aware gate runner is documented in
[tiered verification gates](VERIFICATION-GATES.md). Its bounded checks do not replace the
release-speed budget or make progression qualification ready. Gate-command durations are
observational and do not provide paired release measurements. No simulator optimization
was selected from this work.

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

Progression qualification is not ready. The sampled state and chronicle budgets now
pass, but release speed fails, external-input replay lacks its scripted witness, and
the official biography owner-grade record remains pending. The advisory score for the
current release sample is also still open. Visual acceptance and pin parity are out of
scope. The [roadmap](ROADMAP.md) owns the remaining prerequisites and the progression
sequence.

Theft-story amount wording remains conditional on the optional amount span. Historical
battle-narration questions about spouse or errand context, insect head, graze and
bleeding-death wording remain in [STORY](STORY.md#8-open). Daily theft streaks were
observed, but no rate-limit policy was adopted. Other recognition and telling work
belongs to [STORY](STORY.md#8-open).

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
