# Storytelling II: record of the campaign

Status: **the plan's work queue is empty.** This document is the record of the storytelling campaign that ran from 2026-10-09
to 2026-10-10: what it set out to do, what it decided, what landed and what it measured, what is unmet, and the acceptance
register the final audit completes. The plan, the per-phase design and the weak-spot catalogue that the campaign worked from
were removed once the work was done; version history keeps them. The design that survives is in [STORY.md](STORY.md),
[STORYLETS.md](STORYLETS.md) and [STORY-STYLE.md](STORY-STYLE.md); how the report is built and read is in
[worldlab.md](worldlab.md). The three independent reader reports, with their page dumps and answer sheets, are in
[story-reading/](story-reading/reader-1.md): [reader 1](story-reading/reader-1.md), [reader 2](story-reading/reader-2.md),
[reader 3](story-reading/reader-3.md).

## 1. What the campaign set out to do, and the outcome

**The brief** (the owner, 2026-10-09). The history report read as a ledger with sentence punctuation: too much text, not
enough curation, no grouping, fixed phrases that named no thing ("they turned up something worth the walk"), no feeling,
no answer to "why did they rob Argo", redundant links and tooltips, one death told in about 25 lines in 7 places. The
simulation underneath was already rich; the tellers read a small fraction of it. An earlier storytelling campaign had been
declared done on counters alone and left the words weak.

**What was built.** The unit of telling became the episode (a scene with a cast, one cause cluster and a turning point)
rather than the event or the person. Concretely:

- Read-side episodes, folds, highlights and a motive digest in `a2-analysis` (`episodes`, `highlights`, `motive`, `why`),
  with one death teller shared by every surface; storylets became episode templates in the story pack (cards in four tiers).
- A telling pack of reader-facing sentences with frames, subjects, folds and `unsaid=` reasons, which Cardinal checks for
  completeness; the Rust-built sentence frames were moved into it.
- Sim records for what could not be derived: the outing's purpose, resolver evidence on acts, cause edges, unique band names,
  what a party departure was about, a scored theft target with its terms.
- A rewritten battle narrator (varied, folded, terse; inline damage kept) and a report without dropdowns, with one body per
  sheet, links once per card and a desktop-only layout.
- Dependency and tooling work the owner added on the way: a synchronous PostgreSQL client without tokio, no schemars, a fast
  development loop (`make quick`, `make refs`), shared worlds and a replayed-decisions cache.

**Outcome.** Partial (the final audit, section 6). The redundancy, title, mourner-count and battle-prose gates are met on the
reference runs, but the audit found one mandatory behaviour unmet (no vague referent or machine token in told text) and eight
only partly met; the grouping gate fails on r3 and r5 (a death told in three or four sections), several content gates are
unmet (section 4), the 200-person pages are larger than their budget, and the owner has not read the final packets.

## 2. Decisions that still bind

Each holds for any later work on the telling, the report or the story pack.

1. **Read-side determinism.** The telling is a pure function of the chronicle, the packs and the saved fight records; no
   `f32`/`f64` in `a2-analysis`, `a2-story`, `a2-battle-text`; `hashbrown` for lookup only, any iteration that reaches output
   is sorted with ties ending in ascending ID; reading a run never changes it.
2. **Recognise, never manufacture.** A told feeling, motive or consequence comes from a recorded event, a recorded reason or a
   content definition, or it stays unsaid. A highlight with no recorded reaction has no feeling clause. Silence is allowed.
3. **Words are content.** Reader-facing sentences live in the packs (`content/rules/telling/`, the narration pack), not in Rust
   strings; rewording never changes a world fingerprint. A Cardinal test fails if a kind is worded by event number.
4. **Variety is keyed by IDs and recorded features**, never by a random draw, never by `id % n` alone, never a synonym
   rotation of one skeleton. A variant exists because the situation differs.
5. **Telling-pack format rules.** Every chronicle kind has a sentence, a frame (`chose`, `acted`, `answered`, `reacted`,
   `befell`, `settled`) and either speaks each schema field or declares `unsaid=` with a reason; a vague referent or a
   machine token in told text is a lint failure; `TELLING_FORMAT` is bumped when the required templates change, and a run
   saved under an older telling format does not load.
6. **Reasons are recorded only for what was a decision.** Kinds that do not declare `decided-by` carry the explicit evidence
   their resolver names and never inherit the actor's plan; a why sheet explains an event only by what produced it, and a
   why with no evidence is omitted, not padded.
7. **One fact, one telling per page.** Mirrored events are one beat; a recognised story replaces the lines it absorbs; a
   higher surface claims an event and a lower one links to it; folding precedes truncation so counts are of the folded set.
8. **Link once per card, chip once per section; a tooltip only when it adds something the text lacks.**
9. **No dropdowns** (owner, 2026-10-10). No `<details>`, `<summary>` or click-to-expand control anywhere in the report or the
   battle sheets; a long page is summarised, not folded away (test `report/tests/no_dropdowns.rs`; DECISIONS D89).
10. **1440 px minimum viewport** (owner, 2026-10-10). No mobile layout and no narrow-screen media query; under 1440 px the page
    shows only "Minimum viewport width required: 1440px." The earlier 390 px gate is dropped (DECISIONS D90).
11. **Inline battle damage.** A blow's damage is quoted in its sentence ("for 55 slash damage"); the pills may repeat it
    (DECISIONS D91).
12. **Sim changes are judged by batch.** A behaviour change is judged with `worldlab batch` over three seeds and `worldlab
    compare`; one seed only smoke-tests. A sim-side record is added only for what cannot be derived.
13. **Judging words by reading.** Counters are not enough (the earlier campaign's failure): each phase ends in a reading
    packet, a reader answers six questions per item (what happened, the named thing, the felt moment and its recorded event,
    why, what to cut, what was expected and not found), and the retell test requires 8 of 10 items to name something concrete.
    The owner's read is the last gate of the lives, motive and voice phases.
14. **Lanes never touch `docs/NUMERIC-ENVELOPE.md`** (it is hashed into the engine identity), never `git push`, never rewrite
    history, never cite this document, a phase name, a section number or a catalogue number in a code comment, and never edit
    the decision or campaign logs (the integrator writes both).
15. **The campaign stops when its plan is done** (owner, 2026-10-10). No further ideas, own-initiative lanes or extra reader
    rounds; items outside the plan are dropped, not queued.

Contract changes that landed, by owner decision of 2026-10-09 unless noted: the outing's purpose recorded on the expedition;
resolver evidence on acts and non-decisions no longer inheriting the plan (chronicle 11.1% smaller); unique band titles; cause
edges for death, grief, wake-kept, home-inherited, fidelity-breached, affair-discovered, commitment kept and broken, raid-left,
goal-adopted and injuries, with `wake-kept` folded to one event per host, dead friend and night; keep-versus-alternative scores
for a broken promise built analysis-only; a scored theft target (SIM-D); decisions replayed at export for the displayed
`chose`/`answered` events (`--no-decisions` skips; more than 3,000 is a hard error); the in-game journal left ungrouped. Formats
now: `SAVE_FORMAT` 69, `RUN_FORMAT` 27, `PACK_FORMAT` 72, `STORY_FORMAT` 9, `TELLING_FORMAT` 5, `NARRATION_FORMAT` 16.

## 3. The checkpoints

Dates are 2026-10-09 (checkpoint 1) and 2026-10-10. "Lines" counts are grep counts on the reference run r3 (200 people, 60
days) unless marked. Reference runs: R1 seed 1, 100 people, 30 days; R3 seed 3, 200 people, 60 days; R5 as R3 with seed 5.

| # | What landed | Measured, before to after |
|---|---|---|
| 1 | Phase 0 fixes: `Expedition.purpose` (SAVE_FORMAT 60, RUN_FORMAT 18); the repaired `worldlab prose` gate (per tab and surface, `--json`, `--dump`); thread clocks, titles, counts, rosters, chips once, no cut quotations; outings, companies, ties and lives (weddings mandatory in lives); sentence completeness check (`unsaid=`, 128 kinds on a burn-down list); false sentences and storylets; sheet text and why sheets (reasons only for `decided-by` kinds) | Baseline R1: 620,031 events, `history.html` 11.4 MB, 7,996 sheets; R3 23.1 MB. Chapter lines sharing a day 54%; a death told in about 25 lines in 7 places; why sheets by an unrelated plan 69.4% / 71.3%; weddings told 0 of 12 / 0 of 33. Carried forward: biography boss-clear alive-at check, 128 pending kinds, plural bugs, gazette lines |
| 2 | Battle narration (`NARRATION_FORMAT` 16, `battlelab measure`, the `narration-reads-well` suite) | Lines per fight: boss-floor1 138 to 53, 3v3 wolves 82 to 43, ambush 73 to 21, duel 29 to 14; gauge-only, unresolved-pronoun, restated-sentence, grammar and headline findings 0 on ten scenarios. Real fights in r3 still carried 232 "between blows" lines and anatomy boilerplate (fixed at checkpoint 5) |
| 3 | Episodes (`analysis::episodes`, `worldlab episodes`, one death teller, titles unique in a tab and equal across tabs); lives (`highlights`, `biography`, `couple`, `felt`); resolver evidence and non-decisions stop inheriting the plan; unique band titles (SAVE 62, RUN 21, PACK 67); `pending.kdl` burned down 128 to 0 | Chapter lines sharing a day 72-86% to 0%; sections telling one death 3-4 to 2; mourner counts differing across surfaces 1 of 4/14/17 to 0; life story length about 1,400 to 593 chars; quantifier-word life lines 48.7% to 0.6%; commonest life line 32% to 4%; weddings told 33/33, 10/10, 35/35; padded lives 22 to 0; recall of the notable 26.8% to 98.4%; felt clauses about 7% of highlights (watch 40%) |
| 4 | Redundancy policy as a markup pass, one sheet body per key with an as-of note, engine-reference sheets folded under parents; cause edges and `wake-kept` fold (SAVE 64, RUN 23, PACK 68); motive digests with frames (telling format 4), decisions replayed at export; reader 1 | Page size r1 11.78 to 8.49 MB (target met), r3/r5 about 25.5 to 15 MB; repeated links in a card 0.0%, repeated chips 0, empty or "Reasons" tooltips 0; cause coverage of the spine kinds 0 to 100%; `wake-kept` seed 1 2,956 to 311; motive-from-ambient rows 0; reader 1: 9 keep, 23 skim, 13 stop of 45. Cost: decisions replay 40 s for 584 decisions, page 57 to 83 s, peak memory 6.4 to 12.5 GB |
| 5 | Real-fight battle prose; sentence fixes; sheet skeleton, navigation, print (153 sentences moved to `sheets-skeleton.kdl`); chapter folding and leading with the turn | Prose lines in 21 r3 fights 872 to 414; "between blows" 232 to 0; "in working order" 33 to 0; "worth the walk" 0; "it took them" 0; "broke under strain" chapter lines 22 to 1; bridged joins grief 89% to 0, wake-kept 60% to 0, home-inherited 100% to 0, fidelity-breached 100% to 81%; page size +0.3% over checkpoint 4 |
| 6 | Lives and ties; sim records for party departures, act objects, explicit evidence for bribes, refusals and broken outings (SAVE 67, RUN 26); storylets as episode templates, cards and tiers (`STORY_FORMAT` 7); reader 2 | "broke faith with" 371 to 17; "It happened N times" 338 to 0; highlights told with a feeling 6.6% to 55%; tie specificity 0 to 8.6% (gate 80%); 2,261 of 2,984 party leavers had never hunted with the party (the event was true, the telling wrong); reader 2: 13 keep, 19 skim, 13 stop of 45; retell 7 of 10; of reader 1's 25 defects 11 fixed, 13 partly, 1 unchanged |
| 7 | Rust sentence frames moved to the pack (`TELLING_FORMAT` 5, about 1,100 templates, outing verdicts chosen from what is recorded); shared copy-on-write worlds, bounded replay, replayed-decisions cache; field boss and lone raider told as such; one reading of the cause of a death; inline damage restored; failing tests repaired | Rust sentence frames reading wrongly 16 of 73 to 2 of 4; "Cardinal's witness" 2,353 to 0; wrong causes of death 0 of 18; "Besides these" 38 to 0; "Of the promises" 194 to 0; peak of a cold history with decisions 12.8 to 7.7 GB; render of the same build 188 to 50 s (a cold replay is about 110 s CPU, so +15 s cold was not met); counted life lines 48.7% vs 25% limit |
| 8 | Story pack clauses `horizon`, `bind-pair`, `bind-group`, `unordered`, `also-this-stretch`, `expect-outcome` (`STORY_FORMAT` 9); schemars and the generated schemas removed; PostgreSQL client without tokio | Cards 27 to 52; matches reaching a surface 152 to 162; "to their face" 58 to 11; 45 packages left `Cargo.lock`; the 897-parameter calibration catalogue unchanged; `death-sections` on floor 2 still 3 (limit 2) and 14 other prose-gate rows failing |
| 9 | Development loop: `make quick`, `make refs` / `scripts/refs.sh`, `make clean-incremental`, `debug = 0` in the iteration profiles | `make quick` about 3 min; sim view test 23 min to 25-73 s; sim lib suite 26 min to 106 s; full test run 336 s on a warm build; refs about 5 min |
| 10 | Boss and link wording (the floor's lord line, the death chapter title "The loss of X", the Kibaou theft days); reader 3 | `death-sections` floor 2 from 3 to 2; reader 3 on the pre-wave-5 program: 10 keep, 25 skim, 13 stop of 48; retell 7 of 10; of reader 2's 25 defects 5 fixed, 15 partly, 5 unchanged; r3 16.96 MB, 11,128 sheets, 7,771 `<details>` |
| 11 | Battle log pass (text pack fingerprint moved); scored theft target with recorded terms (PACK 72, SAVE 69, RUN 27); every dropdown removed | Headlines opening with a label 345 to 0; "turned the fight" with no deed 34 to 0; numbered eyes 58 to 0; first blood after a death 13 to 0; orders called by someone alone 261 to 0 (22 scenarios x 20 seeds); prose rows per fight 16.2 to 14.5; skeletons per 100 sentences 44.4 to 50.1; thefts took 20 col always, now 22 to 243 (median about 80); victims on ids 0 to 4 50-64% to 8-14%; `<details>` 0; page r1 9.36 to 9.03 MB, r3/r5 16.6 MB |
| 12 | Owner removes mobile styling (1440 px minimum viewport, handed to the layout lane with a test); four worldlab tests broken by the merges handed to a test-fix lane | 294 of 298 worldlab tests passing at the checkpoint |

| 13 | Fix pass after reader 3, part one: boss credit from the last blow (new `boss-credit-is-the-last-blow` gate row), kill told before spoils, mirrored affairs told once, unanswered thefts off the front page, gazette pairs, "made a pact" names both companies; part two: "Why" leads with the recorded trigger and never a trait that lost the replay, ties skip trivial broken words, nerve in one line, outing sheets agree with their log, expeditions page leaks, place headings folded, vague referents named | Wrong boss credit on the world tab 3 to 0; "because they were bold/ambitious" 4/8/21 to 0; "a place in a party" 2,971 to 0; "over a lesson in making" 52 to 0; "left its marks" 131 to 0; "here are a vendor, a vendor..." 21 to 0; prose gate on r3 43 to 44 passes with no regressions; modal tie skeleton 11.8% to 8.5% |
| 14 | Layout lane: why sheets become lines unless they hold scored courses, way-of-life sheets a line in the character section, name-only entries as bare elements, death sheets tell the choice in one sentence, fame/karma/purse/day-count/pack fixes, kitchen bouts as sentences, company wedding first, chips once, as-of note only when it differs; all mobile styling removed (1440 px minimum notice); four worldlab tests broken by the wave-5 merges fixed (article agreement on the linked path was a real bug); docs pass | r1 page 7.54 to 6.24 MB and sheets 5,293 to 2,057 (target met); r3 14.30 to 11.70 MB and 9,926 to 4,855 sheets (target not met); worldlab 312 library and 210 binary tests pass; docs 1.90 to 1.66 MB, `worldlab.md` 172 to 99 KB, this record 189 to 27 KB |

The final audit fills section 6.

## 4. Unmet gates and open items for the owner

Gate misses (values as measured by the final audit on r1 / r3 / r5, section 6; "r3" is the 200-person reference run).

- **Counted life lines.** The audit resolved the two measures: lines with a quantity word (several, many, dozens, hundreds,
  thousands, once, twice, again and again) are 17.3% / 16.9% / 22.1%, under the 25% limit as the register defines it; the
  prose gate's row also counts lines whose only count is a figure and reads 49.4% / 54.4% / 51.1%. Which one binds is the
  owner's call.
- **Recall of the notable** (top 3% by notability, stakes 500 or more, told to each person they name) 38.0% / 25.4% / 24.6%
  against 95%. Checkpoint 3's 98.4% does not hold on the current runs.
- **Specificity** against 80%: ties 2.6% / 7.3% / 3.3% (tie rows name only the other person: the act's object is not yet
  told), companies 14.2% / 16.6% / 24.0%, outings 70.8% / 52.0% / 40.6%.
- **Padded lives** 1 / 1 / 4 against 0.
- **Retell test** 6 of 10 against 8 (the audit, on r3; readers 2 and 3 had 7 of 10 on older programs).
- **Prose-gate rows still failing**: 15 / 16 / 15, among them vague referents and machine tokens, the beat spread (Cost 75.0% of
  told outings on r1), told sentences with no evidence, and one Rust frame; three of the failing or empty rows are defects of the
  checker, not of the page (section 6).
- **Page size and sheets**: r3 11.75 MB and 4,855 sheets, r5 13.08 MB and 5,306, against 8.5 MB and 2,500 (r1 meets both at
  6.27 MB and 2,057). The page is markup, not text: the icon sprite, link fragments and inline SVGs dominate.
- **Death** is still told on more than one surface after the fix pass: the most-told death is in 3 sections on r3 and 4 on r5
  (limit 2); the boss's name appears twice in a lead.
- **Morale cascade**: the battlelab `morale-cascade` suite reports 54.7% of fights routing after the leader is removed against
  a bound of 60%. A balance finding, reported and not tuned.

Open items that need a decision or work outside the plan.

- **Stolen amount.** The `told` and `history` lines of the story pack cannot name the stolen amount: it needs span support in
  `crates/story`, which is not built.
- **Battle log lacks the spouse and the errand.** It needs a `Relation::Spouse` pair and an errand from
  `analysis/fights.rs`, and a `recall-spouse` key in `COMPOSED_KEYS` of Cardinal and release. Also open: head-anatomy words for
  insects, a graze carrying large damage, deaths by bleeding with no cause line.
- **Hard-coded English.** The "Companions" row label in `crates/worldlab/src/report/why.rs` is a Rust string; words are content.
- **Dead templates** `way-lapsed` and `company-open` are no longer used; they stay in the pack and the required-template list
  for saved-run compatibility, and removing them needs a `TELLING_FORMAT` bump. A run saved under an older telling format
  does not load at all.
- **The daily thief.** The longest streak is 29 days (baseline top thieves 9 to 17). No rate limit was added: it needs the
  owner's word; the integrator recommends none.
- **Battlelab fast-check suite** was reported to need network for its dependency step; in the audit's `make ci` its
  `dependencies` row passed and the suite failed only on `morale-cascade`.
- **The owner's reading of the packets** is a gate of the lives, motive and voice phases and cannot be satisfied by agents.
- **`docs/NUMERIC-ENVELOPE.md`** is hashed into the engine identity; any cut to it (56 KB) changes the identity, which is the
  owner's call and was not made.
- **ROADMAP rule against breadth.** `ROADMAP.md` "Never" says no floor is listed in `pack.kdl` until the floors below produce
  lives worth reading, yet ten floors are listed; `DECISIONS.md` D64 and D80 explain the exception, and the wording is the
  owner's to settle.
- **Battle audit gaps G01 to G10 and `prepare_opening` stealth** are named in the integrator's handoff; their detail is not kept in
  this repository.
- **Cost of motive replay.** A cold history with decisions replays about 110 s of CPU and peaks at 7.7 GB; `REPLAY_WORKERS`
  stays 3 (4 peaks at 8.5 GB).
- **The report's viewport rule** is documented; the audit confirmed in the CSS that no narrow-screen media query remains
  besides the 1440 px notice, and that the notice is present in every page.

## 5. The work queue

Empty. Nothing is queued: the plan's phases are done, the taste backlog and the own-initiative lanes were dropped by the
owner's instruction to stop when the plan is done, and the open items in section 4 are the owner's to take up or leave.

## 6. Final verification (to be completed by the audit)

The register and the gate table below are the campaign's definitions, copied as they stood. The audit fills the evidence
tables after them; nothing here is a claim that a row passes. Two rows were overtaken by owner decisions and are judged under
those: A20's disclosure (lists over six are summarised, not collapsed: no dropdowns) and A21's 390 px layout (the page
shows only the minimum-viewport notice below 1440 px, and still prints chapters and sheets). The two tables keep their
original headings, 7.1 and 7.2, so earlier references find them.

### 7.1 Acceptance register (mandatory behaviour)

Each row has a test and a place it is checked. IDs are for the Campaign log only; do not cite them in code.

| ID | Behaviour | Phase |
|---|---|---|
| A1 | A thread's clock words equal the event's `minute_of_day` for every timed line | P0 |
| A2 | A chapter's title names the lead event's subject; two deaths in one scene name both; equal titles in a tab are disambiguated; one story has one title on every tab | P0 |
| A3 | "It happened N times" equals the number of member events, including events cut from display | P0 |
| A4 | Every Rust frame pluralises and groups digits correctly at 0, 1, 2 and many | P0 |
| A5 | The mourner count is the same on the chapter, the Monument and the death sheet; rosters over three are "A, B and N others" | P0 |
| A6 | A chip target appears once per section; a chip never restates its sentence | P0 |
| A7 | `said()` never truncates a quotation or a small wonder | P0 |
| A8 | A good-day outing names what was found, or the takings, or the harm; no outing says "something worth the walk"; harm is never "home unbroken" when HP was lost | P0 |
| A9 | A company's end is told only for a death, a recorded quarrel or "still together" | P0 |
| A10 | Every wedding and every own event with `stakes >= 700` is told in the life of its people or counted in a `Rest` line | P0, P3 |
| A11 | No told sentence contains a vague referent, a machine token or developer text | P0 |
| A12 | A why sheet shows reasons only for events that were decisions; otherwise the cause chain and no motive | P0 |
| A13 | Every row of the crime ledger and every chapter beat has a why link | P0, P4 |
| A14 | One episode per death; the chapter, Monument, Records and sheet are the same text; the headline states time and place once; grief is one crowd beat | P2 |
| A15 | No event is the lead of more than one rendered line per tab; a recognised story replaces the lines it absorbs | P2 |
| A16 | Folding precedes truncation, so every count is over the folded set | P2 |
| A17 | A thread header never claims dates or counts for events it does not show | P2 |
| A18 | A link appears once per card; a heading's subject is not linked again in its body; no tooltip is empty, "Reasons" or equal to its label; no tooltip cycle or nesting beyond one level | P1 |
| A19 | One sheet body per key, with an as-of rule stated on the sheet | P1 |
| A20 | Every sheet opens with a lede and highlights; lists over six collapse behind a disclosure | P1 |
| A21 | The page has no horizontal scroll at 390 px and prints chapters and sheets | P1 |
| A22 | An outing's purpose is the method's own `says` from the recorded `purpose` | P0, P3 |
| A23 | Every highlight carries evidence; every felt clause carries an actor-matching recorded event in its window | P3 |
| A24 | A frame is declared for every chronicle kind; a motive digest never asserts what is not in recorded or regenerated evidence, and says which | P4 |
| A25 | The digest for every `chose` and `answered` event shown on the page names a specific reason | P4 |
| A26 | An observe storylet with an `episode` block has a fixture with a near miss and a flatness check | P5 |
| A27 | Every must-tell event (death, maiming, break with cause, accusation, floor clear) is covered by a beat | P2 |
| A28 | The same run tells the same page byte for byte; rewording changes no world hash | all |

### 7.2 Gate measures

Measured on R1, R3 and one fresh seed (200 people, 60 days, seed 5 suggested). *Gate* rows can block; others are watch.

| Measure | Today (R1 / R3 where known) | Target | Kind |
|---|---|---|---|
| Chapter lines sharing (chapter, day) with an earlier line | 54% | ≤ 10% | gate |
| Lines telling one death, across the page | about 25 in 7 places | 1 episode + 1 Monument row + counted mentions | gate |
| Chips repeated within a section | 13 of 13 paragraphs | 0 | gate |
| In-sheet links repeating a target in the same card | 17% (40% in the same sheet) | ≤ 5% | gate |
| Why sheets explaining an event by an unrelated plan | 69.4% / 71.3% | 0% | gate |
| Why sheets that name a specific reason (of those shown on the page) | 0.3% / 0.2% | every `chose`/`answered` row | gate |
| Chronicle kinds leaving a schema field unspoken | 156 of 290 | each listed with `unsaid=` | gate |
| Vague-referent and machine-token hits in told text | many (Appendix A) | 0 | gate |
| Weddings told (life, tie or `Rest`) | 0 of 12 / 0 of 33 | all | gate |
| Recall of the notable (top 3%, `stakes >= 500`) | not measured | ≥ 95% | gate |
| Verdict spread (largest share of told outings) | one verdict ≈ 97% | ≤ 60% | gate |
| Specificity of told outing, company, tie sentences | not measured | ≥ 80% | gate |
| Life-story mean length | 1,396 characters | ≤ 600 | gate |
| Lives with no stake word | 33 of 100 | padded lives 0 (a quiet life is two sentences) | gate |
| Felt clauses grounded in a recorded event | not measured | 100% (≥ 40% of highlights have one: watch) | gate / watch |
| Quantifier-word life lines | 47% | ≤ 25% | gate |
| Titles unique within a tab; equal across tabs | 6 extra copies in 56 | 0 | gate |
| `history.html` size; sheet count | 11.4 MB; 7,996 (23.1 MB at R3) | ≤ 8.5 MB; ≤ 2,500 (estimate; log the measured value) | watch |
| Sentence variants: kinds with ≥ 2 genuinely different wordings among death, grief, accusation, refusal, widowed, reconciled | 10 of 297 kinds have any | all kinds on the front page | watch |
| `worldlab prose` runtime on R3 | | within the report budget in `docs/PERF.md` | watch |
### Audit evidence: acceptance register

Audited at `b24718e1`. Tests were run by name with `cargo test --profile iteration -p <crate> --lib -- <names>`; every test
named below passed. "Gate" means a row of `runs/ref21/worldlab prose RUN --telling content --story content` on r1 / r3 / r5
(tables verbatim under the gate evidence). Paths are under `crates/`.

| ID | Result | Evidence |
|---|---|---|
| A1 | MET | `report::tests::told_threads::a_death_is_told_at_the_clock_it_happened_at_and_a_death_is_one_card` ok. Gate "a stage line's clock word against the minute of its event": 0 wrong on all three (r5 0 of 1; r1 and r3 show no timed stage line, so the run check holds little). |
| A2 | MET | `a_card_is_titled_for_who_its_turning_point_is_about_and_not_for_who_is_named_most`, `two_who_die_in_one_scene_are_one_card_titled_for_both_of_the_dead`, `two_cards_under_one_title_are_told_apart_by_place_and_then_by_the_day_they_began` ok. Gate: title against lead subject 0 wrong; titles repeating in a tab 0 of 16 / 24 / 32; one story under two titles 0 of 4 on each run. |
| A3 | MET | `how_often_a_thing_happened_counts_every_time_and_says_when` ok; gate 0 of 0 on r3 and r5. The r1 row FAILs 1 of 1, and that is a checker defect, not a page defect: the page says "It happened four times" over 4 events, and `worldlab/src/report/prose/truth.rs:173` still expects the older word from `history::times_word` ("several times"). |
| A4 | PARTLY | `report::tests::sheet_text::a_count_is_grouped_and_agrees_with_its_noun_at_nought_one_two_and_many` ok. Gate "Rust sentence frames that read wrongly at 0, 1, 2 or many" FAILs 1 of 3 on every run: the company tooltip at `worldlab/src/report/ties.rs:225` (`format!("{} hunts together, {span} · {} fights won")`) reads "1 hunts together" at 1, and it is English in Rust. Gate "bad plurals and ungrouped numbers": library 46 / 277 / 582. |
| A5 | MET | `a_death_counts_its_mourners_once_each_the_same_on_the_sheet_the_monument_and_the_card`, `episodes::tests::forty_nine_mourners_are_one_beat_with_a_roster_of_forty_nine` ok. Gate: deaths counted differently 0 of 2 / 14 / 23; the longest roster before "mourned" 0 / 0 / 3 names. |
| A6 | MET | `a_section_offers_each_chip_once_and_an_outing_it_told_in_its_own_words_is_not_offered_again` ok. Gate: chips repeating a target in a section 0 (r3 world 0 of 51, library 0 of 347); chips restating their line 0, all runs. |
| A7 | MET | `a_thing_is_told_in_all_of_its_sentences_and_a_sentence_is_ended_only_outside_a_quotation` ok. |
| A8 | MET | `verdicts::tests::{each_verdict_is_reached_by_what_decides_it_and_missed_without_it, a_costly_day_is_hurt_even_where_the_ground_usually_costs_nothing, a_good_day_rests_on_what_was_found_or_on_the_takings, a_real_run_judges_every_ended_outing_and_no_one_verdict_is_most_of_them}`, `outings::tests::the_listing_of_an_outing_that_found_things_names_what_it_found` ok. `grep -c 'worth the walk\|home unbroken\|turned up something'` on the three pages: 0. Largest verdict share 38.5% / 30.2% / 29.1%. (The one-beat row fails: Cost is 75.0% / 45.8% / 31.2% of told outings against 40%.) |
| A9 | MET | `ties::tests::a_company_ends_in_a_death_or_a_recorded_wrong_and_never_in_a_routine_party_leaving` ok. |
| A10 | PARTLY | Weddings: gate 12 of 12 / 35 of 35 / 21 of 21; `biography::tests::{the_events_that_put_most_at_stake_are_told_up_to_a_few_and_a_figure_of_the_rest_is_counted_once, a_marriage_the_story_program_recognised_is_told_once_as_the_wedding}` ok. Other own events with stakes of 700 or more are not all told: the recall gate (top 3%, stakes 500 or more, told to each person they name) is 38.0% / 25.4% / 24.6% against 95%. |
| A11 | UNMET | Developer notes 0 on every tab (`no_entry_tells_a_reader_that_nothing_reads_a_stat_or_a_rule_does_nothing_yet`, `history::tests::no_event_of_a_real_run_is_told_with_an_id_a_name_in_arguments_or_a_stray_stop` ok). Gate vague referents: world 2 / 4 / 4, library 74 / 210 / 170; machine tokens: world 14 / 10 / 13, library 265 / 590 / 618. Some hits are lint false positives ("a pact between Hillfolk and Blue Pennant", codex ", that"), some are real ("stress rose to 50 of 100", score rows "being able to make something +0"). |
| A12 | MET | `report::tests::why::{a_why_with_no_chain_to_list_is_a_line_under_its_statement_and_one_with_a_chain_is_a_sheet, a_run_saved_without_its_decisions_tells_the_reasons_and_says_what_was_not_kept}`, `motive::tests::{a_theft_is_explained_by_the_nature_its_resolver_recorded_and_by_nothing_else, a_refusal_is_explained_by_what_weighed_against_taking_the_offer_up}` ok. Gate: motive lines built from ambient reasons 0 of 204 / 652 / 570. Left at the record level, not shown as motive: 5 / 17 / 10 events of a non-decision kind still carry a plan's considerations (gate FAIL). |
| A13 | PARTLY | A crime-ledger row and a chapter beat carry a why only where the event's record names a reason (`worldlab/src/report/crime.rs:32`, `report/threads.rs:154` appends `ytok(beat.lead)`, resolved by `report/why.rs:307-311`). `report::tests::crime::thefts_show_the_richest_few_with_how_they_ended_and_count_the_rest` asserts that a theft with no recorded motive has no why. Watch: chosen or answered rows with no link 3 of 40 / 12 of 135 / 9 of 134. Decision 6 (omit a why with no evidence) overrides "every row". |
| A14 | PARTLY | One death teller (`analysis/src/episodes/death.rs`); `a_death_is_told_once_where_a_story_holds_it_and_its_widowing_is_not_a_second_telling` and `a_death_at_ten_to_seven_is_one_scene_with_its_fight_its_grief_and_the_bookkeeping_beside_it` ok. Gate "sections of the page that tell the same death": r1 2 (pass), r3 3 (Emiko Ito, floor-1 and world tabs), r5 4 (Kibaou, world tab), so FAIL; lines 3 / 4 / 5. |
| A15 | PARTLY | `episodes::tests::a_recognised_story_replaces_the_lines_it_summarises_and_keeps_their_events` ok. No run check counts an event leading two lines of a tab; the deaths above lead lines in three or four sections of one tab, and the watch row "one thing twice from either side" is 12 / 3 / 6 on the world tab. |
| A16 | MET | `forty_nine_mourners_are_one_beat_with_a_roster_of_forty_nine`, `the_same_thief_seventeen_times_over_eighteen_days_is_one_story_with_one_series_of_seventeen`, `how_often_a_thing_happened_counts_every_time_and_says_when` ok. A chapter's cut (`report/threads.rs:300`) ranks beats that are already folded. |
| A17 | MET | Code, no test of its own: `report/threads.rs:307-308` take the header's first and last day only from the beats shown and the turn. Gate "chapter lines on a day an earlier line already told" 0.0% on every tab. |
| A18 | MET | `report::tests::redundancy::a_rendered_run_meets_the_redundancy_policy_on_every_tab_and_sheet` ok. Gate: links repeating in a card 0.0% on every tab; library 2 of 42,214 / 4 of 88,992 / 3 of 96,403 (under the 5% gate, not zero); tooltips "Reasons" or equal to their label 0; nested or cyclic tooltips 0. |
| A19 | MET | `a_sheet_the_tabs_would_have_told_differently_is_stored_once_and_says_when_it_is_told` ok. Gate: extra copies of a key 0 of 4,462 / 7,360 / 7,936; sheets stored once with an as-of note 0 / 1,149 / 1,576. |
| A20 | PARTLY | Counted in the rendered pages with the fragment bank expanded: sheets opening with a lede 1,928 of 2,057 / 4,524 of 4,855 / 4,900 of 5,306 (missing on record, group, part, creature, technique, gear and battle sheets); sheets with a highlights row 1,000 / 1,963 / 1,988. Lists are summarised, not folded (amended row): `a_long_list_shows_its_first_rows_and_says_in_one_sentence_how_many_it_left_out` and the four `no_dropdowns` tests ok; `<details` and `<summary` 0 on all three pages. |
| A21 | MET | As amended (1440 px notice, print kept): `report::tests::the_page_is_laid_out_for_1440_px_and_says_so_below_that_without_a_narrow_layout` ok; the only narrow-screen query is `worldlab/src/report/style.css:1540` (`@media screen and (width < 1440px)`), the notice is in `templates/document.html:36` and appears once in each page. Headless Chrome on r1: at 1200 px only "Minimum viewport width required: 1440px." shows, at 1500 px the page; printed to PDF it is 23 pages of chapters (`@media print`, `style.css:1546`). Printing an open sheet was not exercised. |
| A22 | MET | `outings::tests::an_outing_is_for_the_method_it_recorded_and_an_old_one_says_its_purpose_is_inferred` ok. |
| A23 | PARTLY | Felt clauses grounded 134 of 134 / 383 of 383 / 266 of 266; `highlights::tests::a_felt_clause_is_read_only_from_the_persons_own_event_near_the_anchor_and_a_break_outranks_a_relief`, `biography::tests::a_felt_clause_is_told_from_the_persons_own_recorded_break_and_carries_its_event` ok. But gate "told sentences with no evidence" FAILs: 10 / 13 / 11 life, tie or chapter sentences. |
| A24 | MET | `cardinal` `telling::tests::{a_kind_without_a_frame_or_with_an_unknown_one_is_refused, the_shipped_tree_tells_every_kind_and_every_offer}` and `motive::tests::a_digest_keeps_to_its_budget_and_says_nothing_it_cannot_back` ok; each digest line carries a "recorded" or "worked out again" mark (`.prov`, `style.css:1573`); digests over budget 0. |
| A25 | MET | Gate "chosen or answered events the page links a why on whose digest names a reason": 37 of 37 / 123 of 123 / 125 of 125. |
| A26 | MET | `cardinal/src/story.rs:50` refuses a storylet without an expecting and a near-miss fixture, `:54` an episode without `expect-lead`, `:61` a precedent or circumstance without `miss-why`; flatness lints in `story/src/lint.rs`. `story` `episode_tests::a_flat_episode_does_not_build`, `cardinal` `a_lead_that_is_the_chronicles_own_sentence_does_not_build` and `an_episode_that_awaits_something_must_prove_each_way_it_can_stand` ok. |
| A27 | PARTLY | Must-tell kinds (death, bled out, infection death, accusation, affair accusation, boss cleared, maiming, break: `analysis/src/episodes/world.rs:19-43`) are never absorbed into a story line (`analysis/src/episodes.rs:533`), and every death has a Monument row and a sheet (`a_death_is_told_as_an_obituary_with_what_followed_and_the_monument_lists_every_death_in_order` ok). No test or gate row checks that every must-tell event of a run is covered by a beat on the page. |
| A28 | MET | r1 rendered twice by the same command gave identical bytes (sha256 `b1aca78f…`); `cardinal` `rewording_a_sentence_leaves_the_world_pack_as_it_was` ok; the determinism step of `make ci` is in the outcome table. |

Counts: 19 MET, 8 PARTLY, 1 UNMET, 0 not verifiable by an agent.

### Audit evidence: gate measures

Runs: `runs/ref21/{r1,r3,r5}` (r1 seed 1, 100 people, 30 days; r3 and r5 seeds 3 and 5, 200 people, 60 days), read by the
program that made them, `runs/ref21/worldlab`, with the content tree at `b24718e1`. Commands, one at a time:
`worldlab prose RUN --telling content --story content` (exit 1, "the prose gate is not met", on all three) and
`worldlab history RUN --telling content --story content --assets crates/worldlab/src/report -o /tmp/p7/RUN.html`. "Before" is
the 7.2 column or the checkpoint table. Rows are numbered G1 to G20 in table order.

| Measure | Final R1 / R3 / fresh seed | Result |
|---|---|---|
| Chapter lines sharing (chapter, day) with an earlier line | G1. 54% before; 0.0% (0/8) / 0.0% (0/7, 0/4, 0/5 by tab) / 0.0% (0/3, 0/4, 0/5, 0/5) | MET |
| Lines telling one death, across the page | G2. About 25 lines in 7 places before; the most-told death outside the Monument and the sheets is in 2 sections (Kunimittz) / 3 (Emiko Ito) / 4 (Kibaou), and 3 / 4 / 5 lines | UNMET (2 sections at most) |
| Chips repeated within a section | G3. 13 of 13 paragraphs before; 0 / 0 / 0 (r3 world 0 of 51, library 0 of 347) | MET |
| In-sheet links repeating a target in the same card | G4. 17% before; 0.0% on every tab; library 2 of 42,214 / 4 of 88,992 / 3 of 96,403 | MET |
| Why sheets explaining an event by an unrelated plan | G5. 69.4% / 71.3% before; motive lines from ambient reasons 0 of 204 / 0 of 652 / 0 of 570 | MET |
| Why sheets that name a specific reason (of those shown on the page) | G6. 0.3% / 0.2% before; every linked chosen or answered row: 37 of 37 / 123 of 123 / 125 of 125 (3 / 12 / 9 such rows have no link because nothing is recorded) | MET |
| Chronicle kinds leaving a schema field unspoken | G7. 156 of 290 before; 0 of 343 kinds left unlisted, 122 sentences carry `unsaid=`, `content/rules/telling/pending.kdl` is empty; `the_shipped_tree_tells_every_kind_and_every_offer` ok | MET |
| Vague-referent and machine-token hits in told text | G8. Many before; vague: world 2 / 4 / 4, library 74 / 210 / 170; machine: world 14 / 10 / 13, library 265 / 590 / 618 (part of these are lint false positives) | UNMET |
| Weddings told (life, tie or `Rest`) | G9. 0 of 12 / 0 of 33 before; 12 of 12 / 35 of 35 / 21 of 21 | MET |
| Recall of the notable (top 3%, `stakes >= 500`) | G10. Checkpoint 3 reported 98.4%; now 38.0% (695/1,826) / 25.4% (2,067/8,121) / 24.6% (1,522/6,176) | UNMET (95%) |
| Verdict spread (largest share of told outings) | G11. About 97% before; 38.5% narrow / 30.2% paid-for / 29.1% good-day. The beat spread fails: Cost 75.0% / 45.8% / 31.2% against 40% | MET (verdict) |
| Specificity of told outing, company, tie sentences | G12. Not measured before; outings 70.8% / 52.0% / 40.6%, ties 2.6% / 7.3% / 3.3%, companies 14.2% / 16.6% / 24.0% | UNMET (80%) |
| Life-story mean length | G13. 1,396 characters before; 363 / 464 / 417 (every tab) | MET |
| Lives with no stake word | G14. 33 of 100 before; padded lives 1 of 100 / 1 of 200 / 4 of 200 | UNMET (0) |
| Felt clauses grounded in a recorded event | G15. Not measured before; 134 of 134 / 383 of 383 / 266 of 266; highlights with a felt clause 51.3% / 53.4% / 43.0% (watch 40%) | MET |
| Quantifier-word life lines | G16. 47% before. Life lines with a quantity word (several, many, dozens, hundreds, thousands, once, twice, again and again): 49 of 283 = 17.3% / 123 of 726 = 16.9% / 139 of 629 = 22.1%. The prose gate's row also counts lines whose only count is a figure: 49.4% / 54.4% / 51.1%, FAIL. Words standing where a figure belongs, as the lives are built: 0.5% / 0.2% / 0.3% | MET as the register defines it (quantity words, 25%); the gate row that counts figures as well is UNMET |
| Titles unique within a tab; equal across tabs | G17. 6 extra copies in 56 before; repeats 0 of 16 / 24 / 32; one story under two titles 0 of 4 / 4 / 4 | MET |
| `history.html` size; sheet count | G18. 11.4 MB, 7,996 (R3 23.1 MB) before; 6.27 MB, 2,057 / 11.75 MB, 4,855 / 13.08 MB, 5,306 (bytes / 10^6; `grep -o '<template data-sheet'`) | Watch: met on r1, not on r3 or r5 |
| Sentence variants: kinds with ≥ 2 genuinely different wordings among death, grief, accusation, refusal, widowed, reconciled | G19. 10 of 297 kinds before; each of the six has two or more wordings chosen by a recorded feature: death 4 by cause (`telling/chronicle.kdl:11-14`), grief 4 by presence and tie (`leisure.kdl:102-105`), accusation 6 (`crime.kdl:38-43`), refusal by friend or spouse (`chronicle.kdl:56-57`), widowed 4 by how soon (`chronicle-relationships.kdl:35-38`), reconciled over an accusation (`:41`). Every front-page kind was not enumerated | Watch: met for the six named |
| `worldlab prose` runtime on R3 | G20. r3 174 s wall, 271 s user, 7.23 GB maximum resident (r1 41 s / 1.5 GB, r5 103 s / 5.0 GB; `/usr/bin/time -l`) against the 8 GB budget of `docs/PERF.md` | Watch: met |

**Retell test** (7.3), done by the audit on ten lives of r3 drawn with `random.Random(20261010).sample(range(200), 10)` and read
with `worldlab bio runs/ref21/r3 ID --telling content --story content`. A retell is concrete if it names a thing, an act and a
person. Before: 7 of 10 (readers 2 and 3). After: **6 of 10, UNMET** (target 8).

1. Kibaou (10): was in the company that brought down Illfang the Kobold Lord on day 30, Emiko Ito putting heart back into them; lost their nerve 12 times; turned down Asuna and Sakura Takahashi, who had broken their word first. Concrete.
2. Kaito Hashimoto (59): mourned Hayato Yamamoto and Diavel; was let down by Yui Mori and Sora Nakamura four times; shared intimacy with Sora Nakamura, who was married. Not concrete (no thing: what was broken is not said).
3. Ren Kato (65): married Yuna Sato in Horunka on day 54, and Yuna broke the vow with Honoka Suzuki the same day; Koharu Mori stopped their bleeding in Tolbana on day 5; mourned three. Concrete.
4. Daichi Sato (83): broke their word seven times, mostly to Kaede Ikeda; lost their nerve in the dark at Taurus Throne; came on a seam of lapis across the path in North Table. Concrete.
5. Taro Sasaki (84): an angler who landed 227 fish, the best a Golden Koi; mourned Mio Yamada; saw the herd like a cloud in South Pasture. Concrete.
6. Daichi Yamaguchi (89): broke their word 12 times; broke under a trap in Burrow Depths; refused a proposal from Yulier, who had broken their word on day 49. Concrete (the trap, weakly).
7. Kaede Abe (91): married Aoi Mori on day 10, each named the other heir; broke the vow with Yuto Yamazaki on day 36; mourned Akari Ito. Concrete.
8. Honoka Shimizu (102): lost their nerve 11 times, worst in the dark of Illfang's Chamber; mourned Shigeru Watanabe and Diavel. Not concrete (a mood count and two names).
9. Riku Hayashi (169): lost their nerve 11 times; learned that Klein had broken a marriage vow with Issin; mourned three. Not concrete.
10. Ayaka Kimura (187): broke faith with Koharu Yamaguchi (over what is not said); mourned Sota Suzuki; broke under the death of a friend. Not concrete.

The four empty lives are each a nerve count, people who broke or kept faith over nothing named, and mourning.

**Page checks** (`grep -c '<details\|<summary'` and `grep -c 'Minimum viewport width required: 1440px.'` on the three
renders): `<details` 0 and `<summary` 0 on r1, r3 and r5; the notice once in each. `crates/worldlab/src/report/style.css` has
five `@media` rules: two `prefers-color-scheme: dark`, `prefers-reduced-motion`, `print`, and `screen and (width < 1440px)`
(line 1540), which hides everything but the notice. No `max-width` media query and no other `width <` query remain.

**Prose gate tables, verbatim** (the `summary` section of each run's output; runs of alignment spaces squeezed to two).

r1:

```
lives with a told story  PASS  world 100 of 100  (target all)
dated life lines, as the lives are built, that say a quantity in a word where a figure belongs (several, many, dozens, hundreds, thousands)  PASS  world 0.5% (2/354)  (target under 25.0%)
dated life lines that carry any count, a figure or an exact word such as twice  WATCH  world 41.8% (148/354)  (target watch)
lives sharing their commonest line  PASS  world 4.0% ("§ from § drunk in § of § what was meant to be kept.")  (target under 20.0%)
ended outings told without a verdict  PASS  world 0  (target 0)
outings told twice in one life  PASS  world 0  (target 0)
tie rows cut off with 'and N more'  PASS  world 0.0% (0/298)  (target 0)
modal tie sentence skeleton, share of told tie rows  PASS  world 12.7% (38/298)  (target under 15.0%)
crowded words shown as if they told people apart (fame)  PASS  world 0  (target 0)
known grammar defects in told sentences  FAIL  world 13  (target 0)  [fixed by P0.2]
known grammar defects in chronicle sentences  FAIL  world 124  (target 0)  [fixed by P0.2]
distinct sentence shapes per 100 life lines that tell no event with something at stake  PASS  world 94  (target at least 66)
told sentences with no evidence  FAIL  world 10  (target 0)  [fixed by P0.7]
storylets matching in over a tenth of lives  PASS  world 0  (target 0)
chronicle kinds a storylet reads  PASS  world 119 of 343  (target at least 100)
largest share of told outings with one verdict  PASS  world 38.5% narrow (37/96)  (target at most 60.0%)
largest share of told outings with one beat  FAIL  world 75.0% Cost (72/96)  (target at most 40.0%)  [fixed by P0.5]
events in the top 3% by notability with stakes of 500 or more, told to each person they name  FAIL  world 38.0% (695/1826)  (target at least 95.0%)  [fixed by P0.6, P3]
weddings told in the life or a tie of either spouse  PASS  world 12 of 12  (target all)
told lives with no line resting on an event that put something at stake and more than two sentences (padded)  FAIL  world 1 of 100  (target 0 padded)  [fixed by P3]
mean characters of a life story: its lines, outings, nerve and close, without who they were on arrival  PASS  world 328 (of 100 told lives)  (target at most 600)
mean share of a life's lines (of lives with three or more) that rest on a kind of event no other line of that life rests on  WATCH  world 96%  (target watch)
felt clauses read from an event of their person's own that the line rests on  PASS  world 134 of 134  (target every one)
highlights told with a felt clause  WATCH  world 51.3% (134/261)  (target at least 40% (watch))
told outing, tie and company sentences that name a creature, item, boss or person beyond who and where  FAIL  outings 70.8% (68/96) · ties 2.6% (8/298) · companies 14.2% (2/14)  (target at least 80.0%)  [fixed by P0.5, P0.6, P3]
motive lines built from ambient reasons (a plan the event only inherited)  PASS  0 of 204  (target 0)
events recorded with the considerations of a plan though their kind is no decision  FAIL  5 of 1087253  (target 0)  [fixed by P4]
digests over four sentences, 75 words, 28 words a sentence  PASS  0 of 204  (target 0)
events a row could open a why on whose digest has nothing to say, so that the row has no link  WATCH  20 of 204  (target watch)
chosen or answered events in a list whose record names no reason, so that the row has no link  WATCH  3 of 40  (target watch)
chosen or answered events the page links a why on whose digest names a reason  PASS  37 of 37  (target every one)
vague referents in told sentences  FAIL  floor-1 2 · world 2 · library 74  (target 0)  [fixed by P0.7]
machine tokens (ids, calls, stray marks, signed numbers)  FAIL  floor-1 14 · world 14 · library 265  (target 0)  [fixed by P0.7, P0.8, P0.9]
bad plurals and ungrouped numbers  FAIL  floor-1 0 · world 0 · library 46  (target 0)  [fixed by P0.2, P0.9]
developer notes shown to a reader  PASS  0 (every tab)  (target 0)
grammar defects in rendered sentences  FAIL  floor-1 0 · world 0 · library 67  (target 0)  [fixed by P0.2]
dated life lines that say a quantity in a word (several, many, dozens, hundreds, thousands, once, twice, again and again) or count with a figure  FAIL  49.4% (140/283) (words 49, figures only 91) (every tab)  (target at most 25.0%)  [fixed by P3]
mean characters of a life story  PASS  363 chars over 100 lives (every tab)  (target at most 600)
chapter lines on a day an earlier line of the chapter already told  PASS  0.0% (0/8) (every tab)  (target at most 10.0%)
sections of the page that tell the same death (the most told, outside the Monument and the sheets)  PASS  2 (Kunimittz) (every tab)  (target at most 2)
lines that tell the same death (the most told, outside the Monument and the sheets)  WATCH  3 (Kunimittz) (every tab)  (target watch)
lines in one surface that say one thing twice from either side (same shape, same names)  WATCH  12 (every tab)  (target 0)
adjacent lines in one surface of one shape with the names and figures taken out  WATCH  4 (every tab)  (target watch)
front-page by-lines that repeat a headline word for word  WATCH  0 of 6 (every tab)  (target 0)
adjacent life lines of one shape  WATCH  library 0 of 283  (target watch)
gazette sentences of a shape an earlier sentence of the same gazette already had  WATCH  4 of 26 (every tab)  (target watch)
chips that repeat a target an earlier chip of the same section already showed  PASS  floor-1 0 of 36 · world 0 of 36 · library 0 of 144  (target 0)
chips whose label is already words of the line they follow  PASS  floor-1 0 of 36 · world 0 of 36 · library 0 of 144  (target 0)
the most paragraphs of one section that carry one chip  WATCH  0 of 0 (every tab)  (target watch)
links to a target already linked in the same paragraph, row or card  PASS  floor-1 0.0% (0/563) · world 0.0% (0/563) · library 0.0% (2/42214)  (target at most 5.0%)
rows of facts, before the first heading, whose words are the sheet's opening line's  PASS  library 0 of 900  (target 0)
tooltips that read 'Reasons' or are the label they hang from  PASS  library 0 of 4462  (target 0)
entries with nothing to say on hover, whose mentions show no tooltip  WATCH  library 2406 of 4462  (target watch)
sheets whose whole body is their tooltip (they are stored as the tooltip alone)  PASS  library 0 of 4462  (target 0)
entries stored as a tooltip alone, which a click on a mention pins  WATCH  library 2406 of 4462  (target watch)
entries whose explanation is kept in the sheet they belong under: their tooltip stays, a click opens that sheet at the term  WATCH  library 0 of 4462  (target watch)
entries that are a sheet of their own (neither a tooltip alone nor folded into another)  WATCH  library 2056 of 4462  (target watch)
tooltips with a link in them whose own tooltip has links, and tooltips that lead back to themselves  PASS  library 0 nested, 0 in a cycle (of 62 with links)  (target 0)
extra copies stored of a sheet key (one body for each key)  PASS  library 0 of 4462  (target 0)
sheets whose tabs would have told them differently, stored once with their as-of note  WATCH  library 0 of 4462  (target watch)
'brought down' a boss: credited to the one who struck its last blow, never to a leader who did not  PASS  0 of 0 (every tab)  (target 0 wrong)
a chapter's title against the person its lead event is about  PASS  0 of 2 (every tab)  (target 0 wrong)
a stage line's clock word against the minute of its event  PASS  0 of 0 (every tab)  (target 0 wrong)
a comeback that 'found their nerve again' only with nerve mended on record  PASS  0 of 0 (every tab)  (target 0 wrong)
'company' only for two or more (never 'nobody stood beside them')  PASS  0 of 0 (every tab)  (target 0 wrong)
what a life, the Monument, a chapter or a death sheet says killed someone against the cause the death cites  PASS  0 of 12  (target 0 wrong)
'It happened N times' against the events of the thread that say it  FAIL  1 of 1 (every tab)  (target 0 wrong)  [fixed by P0.2]
a level 'reached' and a death in one line  PASS  0 of 0  (target 0)
'stood beside' a boss-clear leader: only those alive when the boss fell  PASS  0 of 0 (every tab)  (target 0 wrong)
'stood over' someone only where and when they died  PASS  floor-1 0 of 0 · world 0 of 0 · chronicle 0 of 5  (target 0 wrong)
one story under different titles in different tabs  PASS  0 of 4  (target 0)
chapter titles that repeat inside one tab  PASS  0 of 16  (target 0)
deaths whose mourners are counted differently by the Monument, the death sheet or another tab  PASS  0 of 2  (target 0)
the longest roster of names one place lists before 'mourned'  PASS  0  (target at most 4 names then 'N others')
Rust sentence frames that read wrongly at 0, 1, 2 or many  FAIL  1 of 3  (target 0)  [fixed by P0.2]

43 pass · 15 fail · 17 watch
time: structure 4.6s · motive 2.1s · render 6.3s · language 0.1s · redundancy 0.0s · truth 15.8s · frames 0.0s · total 29.2s
```

r3:

```
lives with a told story  PASS  world 200 of 200  (target all)
dated life lines, as the lives are built, that say a quantity in a word where a figure belongs (several, many, dozens, hundreds, thousands)  PASS  world 0.2% (2/945)  (target under 25.0%)
dated life lines that carry any count, a figure or an exact word such as twice  WATCH  world 44.7% (423/945)  (target watch)
lives sharing their commonest line  PASS  world 3.5% ("§ way # times; the worst, under betrayal in § left its mark: picky.")  (target under 20.0%)
ended outings told without a verdict  PASS  world 0  (target 0)
outings told twice in one life  PASS  world 0  (target 0)
tie rows cut off with 'and N more'  PASS  world 0.0% (0/600)  (target 0)
modal tie sentence skeleton, share of told tie rows  PASS  world 7.8% (47/600)  (target under 15.0%)
crowded words shown as if they told people apart (fame)  PASS  world 0  (target 0)
known grammar defects in told sentences  FAIL  world 3  (target 0)  [fixed by P0.2]
known grammar defects in chronicle sentences  FAIL  world 654  (target 0)  [fixed by P0.2]
distinct sentence shapes per 100 life lines that tell no event with something at stake  PASS  world 85  (target at least 66)
told sentences with no evidence  FAIL  world 13  (target 0)  [fixed by P0.7]
storylets matching in over a tenth of lives  PASS  world 0  (target 0)
chronicle kinds a storylet reads  PASS  world 119 of 343  (target at least 100)
largest share of told outings with one verdict  PASS  world 30.2% paid-for (29/96)  (target at most 60.0%)
largest share of told outings with one beat  FAIL  world 45.8% Cost (44/96)  (target at most 40.0%)  [fixed by P0.5]
events in the top 3% by notability with stakes of 500 or more, told to each person they name  FAIL  world 25.4% (2067/8121)  (target at least 95.0%)  [fixed by P0.6, P3]
weddings told in the life or a tie of either spouse  PASS  world 35 of 35  (target all)
told lives with no line resting on an event that put something at stake and more than two sentences (padded)  FAIL  world 1 of 200  (target 0 padded)  [fixed by P3]
mean characters of a life story: its lines, outings, nerve and close, without who they were on arrival  PASS  world 447 (of 200 told lives)  (target at most 600)
mean share of a life's lines (of lives with three or more) that rest on a kind of event no other line of that life rests on  WATCH  world 96%  (target watch)
felt clauses read from an event of their person's own that the line rests on  PASS  world 383 of 383  (target every one)
highlights told with a felt clause  WATCH  world 53.4% (383/716)  (target at least 40% (watch))
told outing, tie and company sentences that name a creature, item, boss or person beyond who and where  FAIL  outings 52.0% (50/96) · ties 7.3% (44/600) · companies 16.6% (4/24)  (target at least 80.0%)  [fixed by P0.5, P0.6, P3]
motive lines built from ambient reasons (a plan the event only inherited)  PASS  0 of 652  (target 0)
events recorded with the considerations of a plan though their kind is no decision  FAIL  17 of 4925855  (target 0)  [fixed by P4]
digests over four sentences, 75 words, 28 words a sentence  PASS  0 of 652  (target 0)
events a row could open a why on whose digest has nothing to say, so that the row has no link  WATCH  101 of 652  (target watch)
chosen or answered events in a list whose record names no reason, so that the row has no link  WATCH  12 of 135  (target watch)
chosen or answered events the page links a why on whose digest names a reason  PASS  123 of 123  (target every one)
vague referents in told sentences  FAIL  floor-1 2 · floor-2 4 · world 4 · library 210  (target 0)  [fixed by P0.7]
machine tokens (ids, calls, stray marks, signed numbers)  FAIL  floor-1 12 · floor-2 9 · world 10 · library 590  (target 0)  [fixed by P0.7, P0.8, P0.9]
bad plurals and ungrouped numbers  FAIL  floor-1 0 · floor-2 0 · world 0 · library 277  (target 0)  [fixed by P0.2, P0.9]
developer notes shown to a reader  PASS  0 (every tab)  (target 0)
grammar defects in rendered sentences  FAIL  floor-1 0 · floor-2 0 · world 0 · library 324  (target 0)  [fixed by P0.2]
dated life lines that say a quantity in a word (several, many, dozens, hundreds, thousands, once, twice, again and again) or count with a figure  FAIL  54.4% (395/726) (words 123, figures only 272) (every tab)  (target at most 25.0%)  [fixed by P3]
mean characters of a life story  PASS  464 chars over 200 lives (every tab)  (target at most 600)
chapter lines on a day an earlier line of the chapter already told  PASS  floor-1 0.0% (0/7) · floor-2 0.0% (0/4) · world 0.0% (0/5)  (target at most 10.0%)
sections of the page that tell the same death (the most told, outside the Monument and the sheets)  FAIL  floor-1 3 (Emiko Ito) · floor-2 2 (Emiko Ito) · world 3 (Emiko Ito)  (target at most 2)  [fixed by P2]
lines that tell the same death (the most told, outside the Monument and the sheets)  WATCH  floor-1 3 (Diavel) · floor-2 3 (Emiko Ito) · world 4 (Emiko Ito)  (target watch)
lines in one surface that say one thing twice from either side (same shape, same names)  WATCH  floor-1 2 · floor-2 1 · world 3  (target 0)
adjacent lines in one surface of one shape with the names and figures taken out  WATCH  floor-1 3 · floor-2 1 · world 2  (target watch)
front-page by-lines that repeat a headline word for word  WATCH  floor-1 0 of 3 · floor-2 0 of 5 · world 0 of 3  (target 0)
adjacent life lines of one shape  WATCH  library 0 of 726  (target watch)
gazette sentences of a shape an earlier sentence of the same gazette already had  WATCH  floor-1 8 of 28 · floor-2 9 of 38 · world 9 of 38  (target watch)
chips that repeat a target an earlier chip of the same section already showed  PASS  floor-1 0 of 42 · floor-2 0 of 40 · world 0 of 51 · library 0 of 347  (target 0)
chips whose label is already words of the line they follow  PASS  floor-1 0 of 42 · floor-2 0 of 40 · world 0 of 51 · library 0 of 347  (target 0)
the most paragraphs of one section that carry one chip  WATCH  0 of 0 (every tab)  (target watch)
links to a target already linked in the same paragraph, row or card  PASS  floor-1 0.0% (0/611) · floor-2 0.0% (0/667) · world 0.0% (0/767) · library 0.0% (4/88992)  (target at most 5.0%)
rows of facts, before the first heading, whose words are the sheet's opening line's  PASS  library 0 of 2227  (target 0)
tooltips that read 'Reasons' or are the label they hang from  PASS  library 0 of 7360  (target 0)
entries with nothing to say on hover, whose mentions show no tooltip  WATCH  library 2507 of 7360  (target watch)
sheets whose whole body is their tooltip (they are stored as the tooltip alone)  PASS  library 0 of 7360  (target 0)
entries stored as a tooltip alone, which a click on a mention pins  WATCH  library 2507 of 7360  (target watch)
entries whose explanation is kept in the sheet they belong under: their tooltip stays, a click opens that sheet at the term  WATCH  library 87 of 7360  (target watch)
entries that are a sheet of their own (neither a tooltip alone nor folded into another)  WATCH  library 4766 of 7360  (target watch)
tooltips with a link in them whose own tooltip has links, and tooltips that lead back to themselves  PASS  library 0 nested, 0 in a cycle (of 77 with links)  (target 0)
extra copies stored of a sheet key (one body for each key)  PASS  library 0 of 7360  (target 0)
sheets whose tabs would have told them differently, stored once with their as-of note  WATCH  library 1149 of 7360  (target watch)
'brought down' a boss: credited to the one who struck its last blow, never to a leader who did not  PASS  floor-1 0 of 8 · floor-2 0 of 0 · world 0 of 6  (target 0 wrong)
a chapter's title against the person its lead event is about  PASS  0 of 3 (every tab)  (target 0 wrong)
a stage line's clock word against the minute of its event  PASS  0 of 0 (every tab)  (target 0 wrong)
a comeback that 'found their nerve again' only with nerve mended on record  PASS  0 of 0 (every tab)  (target 0 wrong)
'company' only for two or more (never 'nobody stood beside them')  FAIL  floor-1 0 of 0 · floor-2 0 of 0 · world 0 of 0 · chronicle 1 of 2  (target 0 wrong)  [fixed by P0.8]
what a life, the Monument, a chapter or a death sheet says killed someone against the cause the death cites  PASS  0 of 6  (target 0 wrong)
'It happened N times' against the events of the thread that say it  PASS  0 of 0 (every tab)  (target 0 wrong)
a level 'reached' and a death in one line  PASS  0 of 0  (target 0)
'stood beside' a boss-clear leader: only those alive when the boss fell  PASS  floor-1 0 of 0 · floor-2 0 of 0 · world 0 of 0 · chronicle 0 of 2  (target 0 wrong)
'stood over' someone only where and when they died  PASS  floor-1 0 of 0 · floor-2 0 of 0 · world 0 of 0 · chronicle 0 of 9  (target 0 wrong)
one story under different titles in different tabs  PASS  0 of 4  (target 0)
chapter titles that repeat inside one tab  PASS  0 of 24  (target 0)
deaths whose mourners are counted differently by the Monument, the death sheet or another tab  PASS  0 of 14  (target 0)
the longest roster of names one place lists before 'mourned'  PASS  0  (target at most 4 names then 'N others')
Rust sentence frames that read wrongly at 0, 1, 2 or many  FAIL  1 of 3  (target 0)  [fixed by P0.2]

42 pass · 16 fail · 17 watch
time: structure 23.5s · motive 17.7s · render 48.3s · language 0.4s · redundancy 0.0s · truth 27.5s · frames 0.0s · total 117.6s
```

r5:

```
lives with a told story  PASS  world 200 of 200  (target all)
dated life lines, as the lives are built, that say a quantity in a word where a figure belongs (several, many, dozens, hundreds, thousands)  PASS  world 0.3% (3/808)  (target under 25.0%)
dated life lines that carry any count, a figure or an exact word such as twice  WATCH  world 41.3% (334/808)  (target watch)
lives sharing their commonest line  PASS  world 4.0% ("§ as a brewer: # things made, the best of them poor.")  (target under 20.0%)
ended outings told without a verdict  PASS  world 0  (target 0)
outings told twice in one life  PASS  world 0  (target 0)
tie rows cut off with 'and N more'  PASS  world 0.0% (0/600)  (target 0)
modal tie sentence skeleton, share of told tie rows  PASS  world 12.5% (75/600)  (target under 15.0%)
crowded words shown as if they told people apart (fame)  PASS  world 0  (target 0)
known grammar defects in told sentences  FAIL  world 4  (target 0)  [fixed by P0.2]
known grammar defects in chronicle sentences  FAIL  world 274  (target 0)  [fixed by P0.2]
distinct sentence shapes per 100 life lines that tell no event with something at stake  PASS  world 92  (target at least 66)
told sentences with no evidence  FAIL  world 11  (target 0)  [fixed by P0.7]
storylets matching in over a tenth of lives  PASS  world 0  (target 0)
chronicle kinds a storylet reads  PASS  world 119 of 343  (target at least 100)
largest share of told outings with one verdict  PASS  world 29.1% good-day (28/96)  (target at most 60.0%)
largest share of told outings with one beat  PASS  world 31.2% Cost (30/96)  (target at most 40.0%)
events in the top 3% by notability with stakes of 500 or more, told to each person they name  FAIL  world 24.6% (1522/6176)  (target at least 95.0%)  [fixed by P0.6, P3]
weddings told in the life or a tie of either spouse  PASS  world 21 of 21  (target all)
told lives with no line resting on an event that put something at stake and more than two sentences (padded)  FAIL  world 4 of 200  (target 0 padded)  [fixed by P3]
mean characters of a life story: its lines, outings, nerve and close, without who they were on arrival  PASS  world 381 (of 200 told lives)  (target at most 600)
mean share of a life's lines (of lives with three or more) that rest on a kind of event no other line of that life rests on  WATCH  world 94%  (target watch)
felt clauses read from an event of their person's own that the line rests on  PASS  world 266 of 266  (target every one)
highlights told with a felt clause  WATCH  world 43.0% (266/618)  (target at least 40% (watch))
told outing, tie and company sentences that name a creature, item, boss or person beyond who and where  FAIL  outings 40.6% (39/96) · ties 3.3% (20/600) · companies 24.0% (6/25)  (target at least 80.0%)  [fixed by P0.5, P0.6, P3]
motive lines built from ambient reasons (a plan the event only inherited)  PASS  0 of 570  (target 0)
events recorded with the considerations of a plan though their kind is no decision  FAIL  10 of 2746400  (target 0)  [fixed by P4]
digests over four sentences, 75 words, 28 words a sentence  PASS  0 of 570  (target 0)
events a row could open a why on whose digest has nothing to say, so that the row has no link  WATCH  54 of 570  (target watch)
chosen or answered events in a list whose record names no reason, so that the row has no link  WATCH  9 of 134  (target watch)
chosen or answered events the page links a why on whose digest names a reason  PASS  125 of 125  (target every one)
vague referents in told sentences  FAIL  floor-1 2 · floor-2 3 · floor-3 4 · world 4 · library 170  (target 0)  [fixed by P0.7]
machine tokens (ids, calls, stray marks, signed numbers)  FAIL  floor-1 10 · floor-2 11 · floor-3 14 · world 13 · library 618  (target 0)  [fixed by P0.7, P0.8, P0.9]
bad plurals and ungrouped numbers  FAIL  floor-1 0 · floor-2 0 · floor-3 0 · world 0 · library 582  (target 0)  [fixed by P0.2, P0.9]
developer notes shown to a reader  PASS  0 (every tab)  (target 0)
grammar defects in rendered sentences  FAIL  floor-1 1 · floor-2 0 · floor-3 0 · world 0 · library 334  (target 0)  [fixed by P0.2]
dated life lines that say a quantity in a word (several, many, dozens, hundreds, thousands, once, twice, again and again) or count with a figure  FAIL  51.1% (322/629) (words 139, figures only 183) (every tab)  (target at most 25.0%)  [fixed by P3]
mean characters of a life story  PASS  417 chars over 200 lives (every tab)  (target at most 600)
chapter lines on a day an earlier line of the chapter already told  PASS  floor-1 0.0% (0/3) · floor-2 0.0% (0/4) · floor-3 0.0% (0/5) · world 0.0% (0/5)  (target at most 10.0%)
sections of the page that tell the same death (the most told, outside the Monument and the sheets)  FAIL  floor-1 2 (Kibaou) · floor-2 2 (Kibaou) · floor-3 2 (Akira Sasaki) · world 4 (Kibaou)  (target at most 2)  [fixed by P2]
lines that tell the same death (the most told, outside the Monument and the sheets)  WATCH  floor-1 2 (Kibaou) · floor-2 3 (Kibaou) · floor-3 3 (Akira Sasaki) · world 5 (Kibaou)  (target watch)
lines in one surface that say one thing twice from either side (same shape, same names)  WATCH  floor-1 2 · floor-2 8 · floor-3 2 · world 6  (target 0)
adjacent lines in one surface of one shape with the names and figures taken out  WATCH  floor-1 4 · floor-2 0 · floor-3 7 · world 1  (target watch)
front-page by-lines that repeat a headline word for word  WATCH  floor-1 0 of 5 · floor-2 0 of 3 · floor-3 0 of 3 · world 0 of 4  (target 0)
adjacent life lines of one shape  WATCH  library 0 of 629  (target watch)
gazette sentences of a shape an earlier sentence of the same gazette already had  WATCH  floor-1 5 of 27 · floor-2 6 of 39 · floor-3 5 of 36 · world 3 of 35  (target watch)
chips that repeat a target an earlier chip of the same section already showed  PASS  floor-1 0 of 34 · floor-2 0 of 41 · floor-3 0 of 38 · world 0 of 47 · library 0 of 401  (target 0)
chips whose label is already words of the line they follow  PASS  floor-1 0 of 34 · floor-2 0 of 41 · floor-3 0 of 38 · world 0 of 47 · library 0 of 401  (target 0)
the most paragraphs of one section that carry one chip  WATCH  0 of 0 (every tab)  (target watch)
links to a target already linked in the same paragraph, row or card  PASS  floor-1 0.0% (0/542) · floor-2 0.0% (0/646) · floor-3 0.0% (0/581) · world 0.0% (0/818) · library 0.0% (3/96403)  (target at most 5.0%)
rows of facts, before the first heading, whose words are the sheet's opening line's  PASS  library 0 of 2533  (target 0)
tooltips that read 'Reasons' or are the label they hang from  PASS  library 0 of 7936  (target 0)
entries with nothing to say on hover, whose mentions show no tooltip  WATCH  library 2633 of 7936  (target watch)
sheets whose whole body is their tooltip (they are stored as the tooltip alone)  PASS  library 0 of 7936  (target 0)
entries stored as a tooltip alone, which a click on a mention pins  WATCH  library 2633 of 7936  (target watch)
entries whose explanation is kept in the sheet they belong under: their tooltip stays, a click opens that sheet at the term  WATCH  library 143 of 7936  (target watch)
entries that are a sheet of their own (neither a tooltip alone nor folded into another)  WATCH  library 5160 of 7936  (target watch)
tooltips with a link in them whose own tooltip has links, and tooltips that lead back to themselves  PASS  library 0 nested, 0 in a cycle (of 84 with links)  (target 0)
extra copies stored of a sheet key (one body for each key)  PASS  library 0 of 7936  (target 0)
sheets whose tabs would have told them differently, stored once with their as-of note  WATCH  library 1576 of 7936  (target watch)
'brought down' a boss: credited to the one who struck its last blow, never to a leader who did not  PASS  floor-1 0 of 0 · floor-2 0 of 6 · floor-3 0 of 6 · world 0 of 6  (target 0 wrong)
a chapter's title against the person its lead event is about  PASS  floor-1 0 of 1 · floor-2 0 of 3 · floor-3 0 of 3 · world 0 of 3  (target 0 wrong)
a stage line's clock word against the minute of its event  PASS  floor-1 0 of 1 · floor-2 0 of 0 · floor-3 0 of 0 · world 0 of 0  (target 0 wrong)
a comeback that 'found their nerve again' only with nerve mended on record  PASS  0 of 0 (every tab)  (target 0 wrong)
'company' only for two or more (never 'nobody stood beside them')  FAIL  floor-1 0 of 0 · floor-2 0 of 0 · floor-3 0 of 0 · world 0 of 0 · chronicle 2 of 5  (target 0 wrong)  [fixed by P0.8]
what a life, the Monument, a chapter or a death sheet says killed someone against the cause the death cites  PASS  0 of 0  (target 0 wrong)
'It happened N times' against the events of the thread that say it  PASS  0 of 0 (every tab)  (target 0 wrong)
a level 'reached' and a death in one line  PASS  0 of 0  (target 0)
'stood beside' a boss-clear leader: only those alive when the boss fell  PASS  floor-1 0 of 0 · floor-2 0 of 0 · floor-3 0 of 0 · world 0 of 0 · chronicle 0 of 6  (target 0 wrong)
'stood over' someone only where and when they died  PASS  0 of 0 (every tab)  (target 0 wrong)
one story under different titles in different tabs  PASS  0 of 4  (target 0)
chapter titles that repeat inside one tab  PASS  0 of 32  (target 0)
deaths whose mourners are counted differently by the Monument, the death sheet or another tab  PASS  0 of 23  (target 0)
the longest roster of names one place lists before 'mourned'  PASS  3  (target at most 4 names then 'N others')
Rust sentence frames that read wrongly at 0, 1, 2 or many  FAIL  1 of 3  (target 0)  [fixed by P0.2]

43 pass · 15 fail · 17 watch
time: structure 7.9s · motive 5.9s · render 24.6s · language 0.4s · redundancy 0.0s · truth 29.9s · frames 0.0s · total 69.0s
```

Three gate rows are wrong about the page rather than the page about the record: "It happened N times" on r1 (the checker
expects the older quantity word, `prose/truth.rs:173`); "'company' only for two or more" in its chronicle column (it counts
every boss cleared by one person as wrong, `prose/truth.rs:350`, though the sentence now says "alone": "Tetsuo brought down
Bullbous Bow at Bullbous Den alone."); and "what ... says killed someone" checks 0 of 0 deaths on r5, which had 23.

### Audit evidence: outcome

| Item | Finding |
|---|---|
| Outcome | **Partial.** Most of the register is built and holds (19 of 28 MET), but one mandatory behaviour is unmet (A11, vague referents and machine tokens in told text) and eight are partly met (A4, A10, A13, A14, A15, A20, A23, A27); six gate measures miss (G2, G8, G10, G12, G14 and the retell test); and the owner has not read the final packets. By section 0.6 of the plan, a missing mandatory behaviour makes it partial, not "implemented, not accepted". |
| Commit audited | `b24718e1` (the audit's worktree was fast-forwarded to it from `795c18db`; no code, content or test was changed). Reference runs `runs/ref21/{r1,r3,r5}` made at the same commit; renders under `/tmp/p7`. |
| Commands | `worldlab prose` and `worldlab history` on the three runs (above); `worldlab bio runs/ref21/r3 ID` for the retell; `worldlab history` of r1 twice and `shasum -a 256` for A28; headless Chrome for the viewport and print checks; the named tests in the register; `make ci`; `cargo tree -i tokio`; `cargo tree -i schemars`. |
| What changed | The telling moved from one line per event to episodes: folds, crowds, series and stories in `a2-analysis` with one death teller; highlights with felt clauses that cite their event; motive digests by frame with no ambient reasons; storylets as episode cards with fixtures, near misses and flatness lints; a telling pack that speaks or excuses every schema field; a report with one body per sheet, links once per card, chips once per section, no dropdowns and a 1440 px notice. Measured gains: chapter lines sharing a day 54% to 0%; why sheets explained by an unrelated plan 69% to 0%; weddings told 0 to all; life story 1,396 to 363-464 characters; links repeated in a card 17% to 0.0%; verdict spread 97% to 29-39%; r1 page 11.4 MB / 7,996 sheets to 6.27 MB / 2,057. |
| Unmet gates | G2 one death in at most two sections: 2 / 3 / 4. G8 vague referents and machine tokens: world 2-4 and 10-14, library 74-210 and 265-618. G10 recall of the notable: 38.0% / 25.4% / 24.6% against 95%. G12 specificity: ties 2.6-7.3%, companies 14-24%, outings 41-71% against 80%. G14 padded lives: 1 / 1 / 4 against 0. Retell test: 6 of 10 against 8. Watch G18: r3 11.75 MB / 4,855 sheets and r5 13.08 MB / 5,306 over 8.5 MB / 2,500. Other prose-gate rows failing (15 / 16 / 15 in all): beat spread (Cost 75.0% on r1, 45.8% on r3), told sentences with no evidence (10 / 13 / 11), grammar defects (world 13 / 3 / 4), plan considerations left on non-decision events (5 / 17 / 10), the Rust frame at `report/ties.rs:225`; and three rows that are checker defects (named under the gate tables). |
| `make ci` | Fails on one known item only. Bans (floats, hash collections, clocks) pass; tests 3,396 passed, 1 failed, 32 ignored; determinism passes (5 world seeds and 200 battle scenario runs reproduced in separate processes, 1,331 s); layout check passes; 28 min in all. The one failure is `morale-cascade` (54.7% of fights rout after the leader is removed, bound 60%), seen twice: as a row of `battlelab check` and as `a2-battlelab` `tests::every_fast_check_suite_passes_on_the_shipped_packs`. The fast-check suite's dependency step did not fail here (its `dependencies` row passed). Ignored, and so not run: 20 tests that need a local PostgreSQL, 7 that need `A2_RELEASE_FIXTURE`, 5 heavy or saved-run tests ignored by design. |
| Dependencies | `cargo tree -i tokio` and `cargo tree -i schemars`: "did not match any packages"; neither is in `Cargo.lock`. |
| Contract changes | Formats from the campaign's start (`a6838097`) to `b24718e1`, read from the constants: `SAVE_FORMAT` 47 to 69 (`crates/sim/src/world.rs:16`), `RUN_FORMAT` 16 to 27 (`crates/worldlab/src/storage.rs:12`), `PACK_FORMAT` 54 to 72 (`crates/content/src/lib.rs:7`), `STORY_FORMAT` 5 to 9 (`crates/story/src/lib.rs:34`), `TELLING_FORMAT` 3 to 5 (`crates/content/src/telling.rs:15`), `NARRATION_FORMAT` 14 to 16 (`crates/battle-text/src/pack.rs:12`). `PROTOCOL_VERSION` went 27 to 38 in the same range through mechanics work outside this campaign (gardens, taverns, cooking, battle persistence); no storytelling change touched the protocol. Runs saved before these formats do not load. Sim records added (section 2), the report's link and layout contract (D89, D90), tokio and schemars gone. |
| For the owner to decide | Whether to read the final packets and accept or reopen; whether the counted-life-lines gate counts figures (as the prose gate does, 49-54%) or only quantity words (as the register defines it, 17-22%); whether the recall and specificity targets stand, since they miss by a wide margin on every run; the page budget for 200-person runs; the three checker defects in the prose gate; the morale-cascade bound; and the open items of section 4 (daily thief rate limit, dead templates and a `TELLING_FORMAT` bump, `docs/NUMERIC-ENVELOPE.md`, the ROADMAP floor rule). |
