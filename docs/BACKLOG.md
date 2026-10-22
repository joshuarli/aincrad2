# Backlog

Deferred work, not the next task. Start with [Deep Simulation](DEEP-SIMULATION.md).
Subsystem design gaps stay in their owning docs; this file keeps cross-cutting
acceptance work and unresolved findings from retired plans.

## Confirmed code gaps

- **Fact-sale accounting.** Each fact in a bundled sale inherits the whole sale price
  in `crates/analysis/src/knowledge.rs` (`travels`, `board`). Deduplicating the legs on
  a person's sheet does not establish a per-fact price. Define the recorded allocation
  before presenting per-fact proceeds or ranking facts by money earned.
## Storytelling acceptance

The current seed-1, 100-person, five-floor, 90-day exercise run passes every blocking
row in `worldlab prose`. Notable recall is 95.5%. Company, outing and tie specificity
is 97.2%, 95.8% and 94.0%. Counted life lines are 18.2% in biographies and 20.5% on
the page. No life is padded, and no page tab has more than two death sections. The
grammar, vague-referent, machine-token, repeated-chip and chip-restatement checks have
no hits. Vague-quantity lines remain a watch at 0.9% of page life lines.

The owner-grade record remains open. At the user's direction, a provisional assistant
review was used to guide cognition work. The fresh ten-seed, 100-person, five-floor,
90-day sample scored a median of 6/12; two biographies (2%) scored 4 or below. The low
tail passes, but the median misses the required 8. Category medians are Distinct 1,
Coherent 1, Relational 2, Epistemic 0, Material 1 and Persistent 1. See the
[provisional review](story-reading/biography-review-100-2026-10-22.md). The official
`qualitative-review.json` remains `pending-human-grades`; the draft scores are not
owner grades.

The sample exposed a cognition defect: a friendless career-origin Keep Company goal
was adopted and immediately abandoned as unavailable, even though its tavern method
could find company. Goal review now keeps that career goal while preserving expiry for
a goal tied to a specific unavailable friend. In seed 1, Hina's Keep Company
abandonments fell from 74 to 29. The change reduced churn but did not lift the draft
median; biographies still rarely show knowledge changing a choice or a pursuit lasting
beyond repeated reactions. Continue the
[biography review rule](worldlab.md#biography-review): cognition, not more story content.

The page-size gate is closed. A fresh seed-1, 100-person, five-floor, 90-day run
renders a no-decisions page of 8,034,942 bytes with 2,160 sheets. A fresh seed-3,
200-person, five-floor, 60-day run renders 8,335,677 bytes with 2,437 sheets. Both
saved runs pass `worldlab verify` and both pages are below the old 8.5 MB and
2,500-sheet targets. The report shares unchanged gear through a represented item-kind
sheet and omits item-kind sheets with no run representation. Inventory, lots, equipment,
fight rewards, kept cooking or fishing bouts, and first dish, fish or plant records keep
their item-kind sheets.
Profile cold motive replay before increasing its parallelism.

The theft story names an amount only when its optional amount span is present.
Remaining historical questions are whether battle narration needs spouse or errand
context and whether insect head, damaging-graze and bleeding-death wording reads
correctly in current fights. Daily theft streaks were observed, but no rate-limit
policy was adopted. Other recognition and telling work belongs to
[STORY](STORY.md#8-open).

## History report and deferred visual diagnostics

The current seed-1 history page has zero hits in all 12 `scripts/visual/vis lint` rules
across 2,165 surfaces. The HTML reader now preserves spaces between adjacent label
nodes, covered by the dues labels regression test.

Visual acceptance is out of scope for progression qualification. The approved
`experiments/visual/spec.json` still names an older reference world, and its parity
waiver remains in place. A diagnostic pin scan against the current 100-person page
found six surfaces below 60% mock-name match:
`sheet-player-typical` (58%), `sheet-expedition-typical` (55%), `sheet-item-busiest`
(12%), `sheet-death-d51` (42%), `sheet-doctrine-56` (18%) and `sheet-why-y210` (12%).
Current-page captures and re-shot approved mocks are in
`.work/wt/visual-acceptance-review/.work/vis/` for comparison. Keep the mismatches and
waiver deferred. Do not refresh the mock images, update `mocks_world` or remove the
parity waiver as part of progression readiness.
Preserve the full battle log and the other accepted design choices in
[DESIGN-SYSTEM](DESIGN-SYSTEM.md). Do not raise a budget to hide a mismatch.

The page-size gate is closed above. The post-cognition ten-seed diagnostic passes
determinism, replay and invariants, but still fails two hard gates: sampled state
allocation peaks at 1,425,027 bytes per person against 393,216, and encoded chronicle
reaches 3,998 bytes per person-day against 2,048. It also leaves release speed pending.
The batch is a diagnostic, not a progression qualification run. These budgets remain
unchanged and the retained history remains part of their measurement.

Progression qualification is not ready. The provisional median misses the threshold,
the official owner-grade record is pending and the memory and chronicle hard gates
fail. Visual acceptance is excluded. The roadmap owns the remaining prerequisites and
progression sequence.

The following are observations from older runs, not newly reproduced failures.
Recheck with `scripts/visual/vis` and remove an item when fixed:

- Raid nerve before/after values disagree with the fight, and one fight ended above
  its reported maximum. Carry both endpoints and establish the owning model/report
  defect before changing the display.
- "Solitary" names both a sociability trait and an earned mark; decide which name to
  change with the resulting content-fingerprint change recorded.
- Weapon/family sheets duplicate a subject; item attack/durability disagree between
  tooltip and sheet; a muster count exceeds its named roster; figure captions fail to
  mark a dead person as a dead mention. Old examples were `weapon-1` / `family-1`,
  `g212`, Nerius march 11, `e14173`, `w209279` and `w2408764`; locate equivalent current
  subjects rather than assuming those keys still identify them.
- Player ledes repeat the facts strip, injury rows repeat the same skeleton, and tie
  rows repeat names. Verify current telling templates before changing them.
- Missing source data or destinations: per-day hunts at a place; places beyond an
  outing's deepest point; per-place creature signs and boss icons/levels; a recorded
  basis for "Worth noting"; per-floor Creatures, Expeditions and Raids destinations;
  the delayed bleeding-death row; and final health, fatigue and stress for the dead.
- Recheck boss-guard add counts, the meetings wording, item-story wording and the
  draught's "Healthy" label against current templates.
- Provide destinations for all marches of a boss and a person's complete notable
  facts, wrong beliefs and sales, so truncated lists can link to what they omit.
- Recheck visual budgets for the timeline, Monument, floor 2, fallen-person tooltip,
  chapter and item surfaces after refreshing their mocks.
- Investigate label-parity false positives: a word-specific waiver may not apply to
  that word in another class.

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
