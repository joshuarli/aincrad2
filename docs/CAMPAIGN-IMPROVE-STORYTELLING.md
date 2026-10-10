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

**Outcome.** Implemented, not accepted. Every mandatory behaviour was built and the redundancy, grouping, truth and
battle-prose gates were met on the reference runs, but several content gates are unmet (section 4), the page is larger than
its budget, and the owner has not read the final packets. The audit lane records the final outcome in section 6.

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

Gate misses (values as last measured; "r3" is the 200-person reference run).

- **Counted life lines** 48.7% against a limit of 25% (checkpoint 7; checkpoint 3 had reported quantifier-word lines at 0.6%,
  so the audit must re-measure which measure applies).
- **Tie specificity** 8.6% against 80%. Tie rows name only the other person: the act's object is not yet told.
- **Retell test** 7 of 10 against 8 (readers 2 and 3). Reader 3 read the program before the last wave.
- **Prose-gate rows still failing** after checkpoint 8: 14 rows other than `death-sections`; reader 3 found these gates
  unsupported by the pages: chips repeating, page size, the retell test, the owner's reading.
- **Page size and sheets**: r3 11.7 MB and 4,855 sheets against 8.5 MB and 2,500 (r1 meets the sheet count). The page is
  markup, not text: the icon sprite, link fragments and inline SVGs dominate.
- **Death** is still told on more than one surface after the fix pass; the boss's name appears twice in a lead.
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
- **Battlelab fast-check suite** needs network for its dependency step.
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
- **The report's viewport rule** is documented; the audit confirms in the CSS that no narrow-screen media query remains and
  that the notice is present.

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

| ID | Result | Evidence |
|---|---|---|
| A1 | | |
| A2 | | |
| A3 | | |
| A4 | | |
| A5 | | |
| A6 | | |
| A7 | | |
| A8 | | |
| A9 | | |
| A10 | | |
| A11 | | |
| A12 | | |
| A13 | | |
| A14 | | |
| A15 | | |
| A16 | | |
| A17 | | |
| A18 | | |
| A19 | | |
| A20 | | |
| A21 | | |
| A22 | | |
| A23 | | |
| A24 | | |
| A25 | | |
| A26 | | |
| A27 | | |
| A28 | | |

### Audit evidence: gate measures

| Measure | Final R1 / R3 / fresh seed | Result |
|---|---|---|
| Chapter lines sharing (chapter, day) with an earlier line | | |
| Lines telling one death, across the page | | |
| Chips repeated within a section | | |
| In-sheet links repeating a target in the same card | | |
| Why sheets explaining an event by an unrelated plan | | |
| Why sheets that name a specific reason (of those shown on the page) | | |
| Chronicle kinds leaving a schema field unspoken | | |
| Vague-referent and machine-token hits in told text | | |
| Weddings told (life, tie or `Rest`) | | |
| Recall of the notable (top 3%, `stakes >= 500`) | | |
| Verdict spread (largest share of told outings) | | |
| Specificity of told outing, company, tie sentences | | |
| Life-story mean length | | |
| Lives with no stake word | | |
| Felt clauses grounded in a recorded event | | |
| Quantifier-word life lines | | |
| Titles unique within a tab; equal across tabs | | |
| `history.html` size; sheet count | | |
| Sentence variants: kinds with ≥ 2 genuinely different wordings among death, grief, accusation, refusal, widowed, reconciled | | |
| `worldlab prose` runtime on R3 | | |

### Audit evidence: outcome

Outcome (complete, implemented but not accepted, or blocked), the commit audited, the commands run, and anything the owner
must decide: to be written by the audit.
