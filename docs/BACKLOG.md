# Backlog

Deferred work, not the next task. Start with [Deep Simulation](DEEP-SIMULATION.md).
Subsystem design gaps stay in their owning docs; this file keeps cross-cutting
acceptance work and unresolved findings from retired plans.

## Confirmed code gaps

- **Benchmark setup prerequisites.** `tools/sdk-server/aincradbench-setup.sh` still
  requires sibling `h12tiny`, `hyper-futures-lite` and `h2-futures-lite` manifests even
  though the gateway now uses registry dependencies. Remove or justify the guard in
  a code change and update its setup guide together.

- **Fact-sale accounting.** Each fact in a bundled sale inherits the whole sale price
  in `crates/analysis/src/knowledge.rs` (`travels`, `board`). Deduplicating the legs on
  a person's sheet does not establish a per-fact price. Define the recorded allocation
  before presenting per-fact proceeds or ranking facts by money earned.
- **Solo-clear prose check.** `crates/worldlab/src/report/prose/truth.rs`
  (`chronicle_claims`) counts every solo boss clear as a company-wording failure,
  regardless of whether its sentence says "alone." Check the claim actually told and
  retain controls for a false claim of company; do not change combat to satisfy it.

## Storytelling acceptance

The previous implementation queue closed with partial acceptance. Its old runs do
not establish today's results. Reevaluate a fixed current run set with `worldlab
prose`, the reading packet and the [story standard](STORY-STYLE.md), recording
checker defects separately from prose defects.

- Eliminate vague referents, machine tokens, incorrect grammar and feelings or motives
  without recorded evidence. Review repeated outing beats and ambient plan reasons
  attached to events that were not decisions.
- Recheck the unmet gates: one death in at most two page sections outside the Monument
  and sheets; at least 95% recall of events in the top 3% by notability with stakes at
  least 500; 80% specificity in outing, company and tie sentences; no padded lives;
  and at least eight of ten reading items retold with something concrete.
- Settle whether the 25% counted-life-line limit counts quantity words alone or also
  figures. The old register and prose gate used different definitions.
- Reconsider the 200-person page budget against current markup and reading quality;
  the old 8.5 MB / 2,500-sheet target was unmet. Profile cold motive replay before
  increasing replay parallelism.
- Keep the human reading gates explicit: the final lives, motive and voice packets
  were not owner-accepted. The broader 100-biography review remains in
  [worldlab's success criteria](worldlab.md#success-criteria).
- Reproduce the remaining checker findings: repeated-event wording versus
  `history::times_word`, and death-cause coverage that reported zero checked deaths
  despite deaths in the run. A check that examined nothing is not evidence.

Historical gaps to verify before implementing: story text cannot name a stolen
amount without span support; battle narration lacks spouse and errand context;
insect head words, damaging grazes and bleeding deaths may read incorrectly. Confirm
the needed event or pack fields in the current implementation. Daily theft streaks
were observed, but no rate-limit policy was adopted. Other recognition and telling
work belongs to [STORY](STORY.md#8-open).

## History report

The redesign shipped. Remaining visual acceptance requires mocks and pins drawn from
the current reference world: the old name/number comparisons were waived because the
mocks described another world. Preserve the full battle log and other accepted design
choices in [DESIGN-SYSTEM](DESIGN-SYSTEM.md). Do not raise a budget to hide a mismatch.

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
- Investigate label-parity false positives: adjacent text nodes are joined without a
  separator, and a word-specific waiver may not apply to that word in another class.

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
