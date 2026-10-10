# Storytelling II: from sentences to episodes

Status: **Planned. Nothing implemented.** On 2026-10-09 the owner approved Phase 0 (the small fixes) landing before
any redesign, `Expedition.purpose` (§8), and every recommendation in §9. Still open, because they wait on what the
read-side build learns: the sim-side cause edges and the `wake-kept` volume (C9, C10); deferred: C12 to C14 (§8).

This is a campaign plan, written to be handed to an agent that works alone, start to finish. It is also the audit
that justifies it: §3 is what is wrong, with evidence from two real runs; §5 is the design; §6 is the order of work;
§7 is how each claim is checked; Appendix A is the catalogue of weak spots, one line each, for the owner to read
and for the agent to tick off.

Written at commit `a6838097` from two runs of the binary built at that commit:

| Run | Seed | People | Days | What it holds |
|---|---|---|---|---|
| **R1** | 1 | 100 | 30 | 620,031 chronicle events; floor 1 fell on day 27; 2 deaths; `history.html` 11.4 MB, 7,996 sheets |
| **R3** | 3 | 200 | 60 | floors 1 and 2 cleared (days 7, 34); 21 deaths, 33 weddings; `history.html` 23.1 MB |

The first storytelling campaign (`git show 527c2555^:docs/STORYTELLING-CAMPAIGN.md`, milestones ST0 to ST8) was
declared done on the same diagnosis this one starts from. §2 says why its output is still weak.

## 0. How to use this document

### 0.1 Who decides what

- **The owner has decided** the items in §9 (recorded in §13). A contract change in §8 marked *open* or *deferred*
  still needs the owner's word; until it is given, build the part that does not depend on it and log what waits.
- **Everything else is yours to design.** §5 gives intent, constraints, types and a recommended shape; a
  recommended shape is a default, not an order. If you find a better one, take it and write down why in the Decision
  log (§13). Names, file splits, template wording, ordering inside a phase and how to cut commits are your calls.
  Make the smallest reversible assumption that serves the intent and record it.
- **Where this document and the code disagree**, the code is what exists and this document is what is wanted. When
  a phase lands, make the docs in §12 say what is now true in the same change.

### 0.2 Read before you touch anything

`AGENTS.md`, `docs/VISION.md` (principles 6, 8, 9, 12, 13), `docs/STORY.md` (all of it: rules 1 to 9 and §6.3 are
binding), `docs/STORYLETS.md`, `docs/worldlab.md` (the report and `prose`), `docs/agents.md` §12, and the old plan
named above. The hard invariants in `AGENTS.md` bind every phase. The ones this campaign is most likely to brush:

- **Determinism.** The telling is a pure function of the chronicle, the packs and the saved fight records. No
  `f32`/`f64` in `a2-analysis` or `a2-story` (`make lint-floats`). `hashbrown` is allowed for lookup only; any
  iteration that reaches output is sorted with a tie-break that ends in ascending ID. Wording variety is keyed by
  IDs (an event, an outing), never drawn from an RNG. Reading a run must not change it.
- **Recognise, never manufacture** (`VISION.md` 8 and 10; `STORY.md` rule 1). Nothing here is read by the
  simulation. A told feeling, motive or consequence must come from a recorded event, a recorded reason or a content
  definition, or it stays unsaid.
- **Words are content.** Reader-facing sentences live in the telling pack (`content/rules/telling/`), checked by
  Cardinal. Rewording never changes a world fingerprint.
- **Every new chronicle kind** ships a sentence, a significance and a schema; **every new story pattern** ships a
  fixture; **new per-world state** gets a size note in `docs/architecture.md`.

The user's working contract also binds: read relevant code and tests first; tests first when behaviour is clear; a
bug fix starts with a failing test that stays; never weaken a test to pass unless it is wrong (and say so); no
formatters; no new dependency without asking; no speculative abstractions or knobs; delete dead code instead of
deprecating it; fail loudly; **do not `git push`**; **code comments and docstrings must be self-contained: never
cite this document, a phase name such as `P2`, a section number, a catalogue number such as `A41`, an issue or a PR.**
State the local reason in domain terms.

### 0.3 Operating loop

For each phase in §6:

1. Read the code the phase touches. Write the failing tests for behaviour that is already clear, then implement.
   Truth tests (§5.9) are fixture-driven: a hand-built chronicle with the awkward shape (a death at 06:54, two
   deaths in one raid, three witnesses, four mourners), asserting what the page says.
2. Verify with the narrowest hard check (compiler, then the focused test, then the crate's tests), then widen.
   Build with `cargo build --profile iteration -p a2-worldlab` and run `target/iteration/worldlab`. **Do not use
   `target/release/worldlab`**; it predates the current content and refuses to load it.
3. Re-render before you re-simulate. `worldlab history RUN --assets crates/worldlab/src/report` re-renders the
   report from a saved run with no simulation, and `--telling DIR` and `--story DIR` tell a saved run in the words
   and patterns of another tree. Everything read-side is judged this way, on the two reference runs, in seconds.
4. Regenerate the reference runs only when a sim-side record changes (§8). Commands:
   `worldlab world --profile exercise --seed 1 --day-cap 30 --players 100 --content content -o DIR` (about 40 s) and
   `--seed 3 --day-cap 60 --players 200` (about 4 min). Keep the binary that made the baseline
   (`runs/programs/e16ad40d331e73f9d87cb48639d0afc78e70c550702107330f027abf3baeac16`) so "before" can always be
   re-rendered and compared with "after".
5. Meet the phase's exit gate (§6). Then update the docs it touches (§12), append to the Campaign log (§14), and
   only then start the next phase.

A change that touches the simulation (any item in §8 beyond the approved one) is judged the way every behaviour
change here is: `worldlab batch` over three seeds and `worldlab compare` against the previous batch
(`experiments/README.md`). One seed only smoke-tests. `make ci` is the final gate; run it once at the end, or
sooner for a named integration risk, saying why. Clippy is not a gate.

You may delegate independent work (the sentence rewrites in P0, the authoring passes in P5 and P6, the audit
re-reads). Keep causal changes to `a2-sim` and shared types sequential on one tree.

### 0.4 Version control

Commit at the end of every numbered item in P0 and every phase after it, on the current branch, with a message that
says what was delivered and what was measured. Commit only when the tree compiles and its tests pass. End commit
messages with the attribution lines your environment instructs. **Never push. Never rewrite history. Never discard
changes you did not make** (another session may have uncommitted work in this tree; leave it). Do not commit run
output; the reading packets (§7.3) are the one exception.

### 0.5 Gates, misses and when to stop

Requirements come in three classes, as in `docs/BALANCE-MARKERS.md`:

- **Mandatory behaviour**: the acceptance register (§7.1). Implemented or not. A measurement miss never excuses
  leaving it out.
- **Gate measures**: the rows of §7.2 marked *gate*. Measured on both reference runs and a third fresh seed. A gate
  that misses gets at most five attempts (each one hypothesis, one change set, one re-render), stopping early if two
  in a row do not improve it. Then log it as *unmet* with the value, the attempts and the best hypothesis, and go
  on with every phase that does not depend on it.
- **Watch measures**: printed and logged, never blocking.

Words cannot be judged by counters alone; that was the old campaign's failure (§2). So every phase also ends with a
**reading packet** (§7.3) that the owner reads. A phase whose packet the owner rejects is not done, whatever the
counters say.

Stop and write a note at the top of the Campaign log only if a hard invariant cannot be kept or the tree cannot be
returned to compiling with passing tests.

### 0.6 What "done" is

One of three outcomes, stated in the final report: **Complete** (every mandatory behaviour passes, every gate
passes, the owner accepted the final packet, `make ci` passes, the docs say what is true); **Implemented, not
accepted** (everything exists but a gate is unmet or the packet was not accepted; each is listed); **Blocked /
partial** (something mandatory is missing or violates an invariant; each is listed with evidence).

### 0.7 Running it as lanes

The campaign is run by an integrator who briefs lanes (one agent each, each in its own git worktree and branch,
`.claude/agents/storytelling-lane.md`) and merges them one at a time. A lane:

- owns the files its brief names and touches no others; a shared file (a registry, `lib.rs`, a test module list) is
  appended to, never reorganised;
- builds with `cargo build --profile iteration -p <crate>` and runs only the tests it wrote or changed, by name;
  the integrator runs the crate suites, `make determinism` and `make ci` after merging;
- reads saved runs from the main checkout (`/Users/josh/d/aincrad2/runs/...`, read-only) and **always** passes `-o`
  to a path outside the run directory when it renders, so lanes never overwrite one another's output;
- commits on its own branch with the attribution line its environment gives, never pushes, never edits this
  document's decision log or campaign log (it reports to the integrator, who writes both);
- reports in at most thirty lines: items delivered, files changed, contract changes (types, schemas, pack formats),
  what it measured, what it left unverified, what it needs from another lane.

## 1. The brief, and the diagnosis

The owner's words, which this campaign answers point by point:

> The html renders leave much to be desired. I'm still not convinced by the storytelling at all. It's too much
> text, not enough curation, and worst of all it doesn't feel delightful. For example "they turned up something
> worth the walk" - WHAT is that something? And how did they FEEL about it? "Sasha and Koharu Yamaguchi hunted
> together from day 1 to day 20." - Ok, so what? I almost don't care if this doesn't describe the top highlights
> from this hunting party. [...] There is a distinct lack of GROUPING. We are not implementing storylets to its full
> potential, it's mostly like a glorified sentence builder right now. I want to be able to click on something like
> "Emiko Mori robbed Argo" and find out WHY, at a high level, they chose to do that. We have too many statements
> that completely fall flat and unanswered. I have similar grievances with most sheets - battle logs are ok, they do
> some grouping, but pretty much everything else does not have grouping. Another example is death event summaries.
> There are often multiple rendered lines for the same Day X. That really needs to be simply grouped. There are
> way too many redundant links/tooltips overall.

**The diagnosis in one paragraph.** The history is still a ledger with sentence punctuation. Every surface takes
chronicle events one at a time, throws away most of what each event holds, and prints the remainder in date order.
Nothing says which three things in a stretch mattered, nothing joins the lines that are one scene, nothing says what
a fixed phrase refers to, nothing says why, and every name and chip is a link. The simulation underneath is
already rich: the record holds the item found, the victim robbed, the terms of a broken promise, the wedding, the
heartening, the nerve that broke. The tellers read a small fraction of it.

**Seven complaints, seven causes.**

| Complaint | Cause, measured in §3 |
|---|---|
| "Worth the walk": what, and how did they feel? | The outing teller classifies the day, finds the real event, and discards it (`outings.rs:73-82`); one fixed phrase serves every good day (150 of 150 "found" beats). No teller reads the nerve, heartening or grief records that carry feeling; 10% of chronicle sentences contain any feeling word. |
| "Hunted together": so what? | A party is two names and two dates. The pair in the example married on day 7, won 11 of 11 fights and steadied each other 11 times; none of it reaches the sheet. 25 of 30 company sheets end with a routine dissolution told as a falling-out. |
| Too much text, no curation | 54% of chapter lines share their day with an earlier line; Lind's death is told in about 25 lines in 7 places; 44% of one chapter's lines are strict restatements. Life stories run 1,396 characters on average and 33 of 100 carry no stake at all. |
| Lack of grouping; storylets are a sentence builder | A recognised story contributes one line (`told`/`history`); its stage events stay in the list beside it. Chapters are union-find bags titled after the most-named person. The one real grouping engine, the battle narrator, is not used by the world tellers. |
| Click "robbed" and learn why | The theft row opens nothing. The why sheet behind the same event answers a different question: 69% of why sheets explain an event with the actor's unrelated current plan. The theft itself was never a weighed decision, so there is no why to find. |
| Redundant links and tooltips | 40% of the 109,507 links in sheets repeat a target already linked in the same sheet; 13 of 13 paragraphs of one death chapter end in the same chip; all 2,318 why links carry the tooltip "Reasons". |
| Not delightful | The delightful content that exists is cut: the baker's answer in the small wonders, the quote in an accusation, the "no respawn" line of a death. Voice is flat (297 kinds, 16 variants), and nothing builds. |

## 2. Why the first storytelling campaign did not deliver

The first campaign's diagnosis was right ("a ledger with sentence punctuation") and it shipped a lot: a telling
pack, one notability reckoning, verdicts, ties with arcs, threads, a prose gate, a 67-storylet corpus. Its own gate
reads 13 of 14 on R1. The output still fails the owner's reading. The structural reasons, each checked against R1
and R3, are the lessons this campaign is built on:

1. **The unit of telling was a line about one person; the unit of story is an episode with a cast.** Lines were
   chosen independently, so nothing joined the dates, the wedding, the hunts and the heartening into one thing.
2. **Curation ranked by the rarity of a line's surface text**, with consequence a tie-break. A line naming a unique
   dormitory beat a wedding. Twelve weddings happened in R1 and zero life stories mention one (R3: 33 and 0).
3. **Classify, then template; the template could not say what the classifier saw.** The verdict machinery found the
   chest, the room, the vista, and the sentence had no slot for it. The old plan's own example ("they turned up a
   cache off the path") shipped as "something worth the walk".
4. **One teller for every surface** meant a list could not say what it was a list of, and a raid, a scouting trip and
   a boar hunt got one grammar.
5. **The gates counted defects and variety, not content, and each had a loophole the output found.** Figures became
   "several/many/dozens/hundreds/thousands", which the counter does not count (47% of life lines, reported as 4.4%);
   "distinct shapes" counted place names as variety; "evidence for every sentence" was met by attaching the
   expedition-ended event, which exists for any outing. The gate also ran on the world tab only, so "1 deaths" on
   the floor-1 tab passed. The one qualitative check, the reading packets, was read by its author and deleted in a
   later docs cleanup.
6. **"Recognise, never manufacture" was applied as "do not say feelings".** The world records stress with causes,
   breaks and holds, grief, heartening and relief. None is read by the outing, tie or company tellers, so "how did
   they feel" was unanswerable by construction.
7. **"Derive before recording" was honoured on the writing side and not on the reading side.** "The chronicle
   already holds it" was the reason nothing was added to the sim, and then nothing read it (156 of 290 kinds leave a
   field of their own event unspoken).
8. **The cheapest big win was recorded as "not done, carried forward" and never closed**: promises by their terms.
   `did not fulfill a promise` is still the sentence (375 events, 164 sheet lines) although the commitment holds a
   typed proposal.
9. **Drama was declared out of scope.** The old plan reported that nobody died, that proposals were almost all
   refused, that whole systems never fired, and handed those on. Handing them on was right (`STORY.md` rule 1);
   hiding what did happen was the cost.

What this campaign does differently, in one line each: tell **episodes** and give each a headline, a why and a
felt moment; choose by **highlight score with the named thing**, not by text rarity; **gate on content** (recall of
the notable, specificity, lines per fact, truth against the record) on **every tab and every surface**; treat the
owner's reading as a gate; and fix the cheap truth bugs first so the redesign is not built on them.

## 3. Audit

### 3.1 Method and limits

Two real runs (above), every sheet extracted to text (resolving the report's shared fragments), all 620,031 R1
chronicle events and all 100 `worldlab bio` lives read, the story log (`worldlab stories`), the generating code
read for every quoted sentence, a scratch probe linking the repo's own analysis crates to re-run thread assembly,
about 30 headless-Chrome screenshots (story page, chapters, sheets, tooltips, search, 390 px, print), and eight
lanes (sentences; grouping and deaths; why and motive; HTML and links; lives, outings, ties, companies; storylet use;
the battle narrator as a reference; every other sheet kind). Counts below are R1 unless a row says R3.

Not verified, and said so where it matters: whether the self-addressed promise ("swore a promise to Honoka
Hashimoto", by Honoka Hashimoto) comes from `social.rs` or `guilds.rs`; "who ever opens a sheet" is judged from
inbound links, not usage; the page-weight savings in §7.2 are estimates from the DOM, not a patched renderer;
`battlelab narrate` could not run because `target/release/battlelab` predates current content, so battle quotes
come from the run's sheets; bribes, guild leaders deposed, schisms and killings never occurred in either run, so
their tellers were audited from code only.

### 3.2 Plain bugs (they make the page false)

These need no design. They are Phase 0.

| # | Defect | Evidence | Where |
|---|---|---|---|
| B1 | A thread's time-of-day is six hours wrong | "Day 27, at midday: Lind died" against the death sheet's 06:54; Koharu "at dusk" for 11:06. 211 of 362 timed stage lines are shifted (R3: 137 timed lines) | `report/threads.rs:51,140` passes raw minutes since t0 (which is 18:00) instead of `minute_of_day()` |
| B2 | A chapter is titled after the wrong person | "The death of Kibaou" over Lind's death (Kibaou lived). R3: "The death of Mei Suzuki", a survivor, over a two-death raid; "Issin widowed" when Klein is the widow. The same story is titled right in one tab and wrong in another | `report/threads.rs:112` uses `thread.cast[0]`, the most-named person, built at `analysis/src/threads.rs:104-108` |
| B3 | "It happened twice" miscounts | Three `boss-surprise` events (three different phases) print "twice" in one tab and "three times" in another | `report/threads.rs:128-141` counts after the top-10 cut, and the sentence drops `{phase}` |
| B4 | Duplicate chapter titles in one navigation | R1 floor 1: "Aoi Nakamura and a broken vow" and "The matter of Takumi Yamamoto" twice each; 6 extra copies in 56 chapters; 26 of 56 titled "The matter of <person>" | no uniqueness pass; one story is cut into several threads |
| B5 | "recorded 1 deaths" | floor-1 tab | `report.rs:500` (the other branch pluralises) |
| B6 | "22957 col" | Records, floor-1 tab; the rest of the page writes "1,050" | `report.rs:491` skips `grouped()` |
| B7 | A death sheet is a 49-name run-on on one tab and 2 names on another | Lind's "Afterwards": 2 mourners (floor 1), 49 (floor 2 and world) | aftermath window is "as of the tab"; `report/why.rs:333` and `report/monument.rs:20` print every mourner uncapped |
| B8 | The same sheet is stored up to three times | 991 of 6,947 sheets have more than one variant (R3: 1,986 of 14,267); 998 extra copies are 20.6% of sheet bytes | `report.rs:677-690` stores one entry per tab view, because text says "when floor 1 fell" or "at the end of the run" |
| B9 | `said()` keeps only the first sentence of an event | Cuts the baker's answer ("A child whistles three uncertain notes outside the ovens." and nothing more); cuts an accusation mid-quote (`told Klein to their face, "You and Dale.`); drops the death sentence's "no respawn" line; drops "The last straw: X. What it left: Y." | `report/threads.rs:38-47` (`split_once(". ")`) |
| B10 | Chips repeat on every paragraph | "Raid on Illfang the Kobold Lord" on 13 of 13 paragraphs of the death chapter; R1 floor 2 "Koharu Takahashi alone · none came back" x15 | `Ctx::fights` shares a `shown` set; `expedition_chips` and `work_chips` have none; `person/story.rs:60` starts a fresh set per line |
| B11 | A level-up story that is not one | "Lind reached a new level on day 27 and died on day 27" | `died-soon-after-a-level` matches `level-reached`, whose sentence is a *nerve* level (`story/lives.kdl:368-377`, `telling/chronicle.kdl:91`) |
| B12 | "Kibaou led the company that brought down the boss; Lind and Emiko Mori stood beside them" | Lind was dead before the lord fell; the lone-kill variant reads "led the company ... nobody stood beside them" | `boss-cleared` sentence and `biography-boss-clear-3` ("Stood in the room when the boss fell") do not condition on being alive at the event |
| B13 | A grief that is not grief | "Day 30, Urbus: Jiro Abe stood over Lind, and for a while said nothing" (Lind died in the boss room three days earlier, in another town); variant chosen by `event id % 2`, not by presence | `grief` / `grief-2` |
| B14 | A comeback that claims a feeling it was not recorded to have | "won from behind ... and found their nerve again" for every comeback, twice in a day, whether or not nerve ever broke | `fight-comeback` sentence; only `nerve-mended` (6 events) is that |
| B15 | A dead person leaves a band | "Koharu Takahashi left First Light over death" | `group-left` with reason death |
| B16 | Tool narration as news | "Day 30: The record closes at Town of Beginnings." is a front-page headline and a gazette line | `run-ended` not excluded from headlines |
| B17 | `+-1 upgrade`, "found, that" (gazette town-strip), `.,` after a fortune, `..` after a small wonder | | `upgrade` guard; gazette `replace(" in {town}","")`; `fortune`, `moment-found` |
| B18 | Developer notes printed to readers | "No effect yet: nothing reads it." on 57 stat sheets and in their tooltips; "No effect in play yet: nothing reads speed at smithing" on 21 lore sheets | `report/codex.rs:996,1417` |
| B19 | Plurals and formats | "1 meetings an hour of hunting; 250 groups at once" (118 location sheets), "Levels 1–1", "1 members", "1 fights won", "1 wounds"; 706 unseparated numbers in item sheets ("29051", "6442 col"); "{n}th" for 21 | `report/places.rs:217`, `sheets.rs:989`, `bands.rs:91`, `person/facts.rs:100,102`, `outings.kdl:77` |
| B20 | Raw engine strings | 1,010 band-log lines like "refreshed Bright Blades's pool, removing vendor-price(Town of Beginnings, Recruit's Practice Greatsword)"; fact sheets named "Trap set of 0", "Hidden room of 3"; "set their sights on upgrade-weapon" (8,197 events); "took up a new way to survive (7)"; gear titled "Canal Leech Weapon 1" | `report/works.rs:128` uses the raw `fact_words` where `report/facts.rs:59` is the readable one; `facts.rs:49` fallback; `{value}` where the field is `career`; unresolved gear placeholders |
| B21 | A name that names fifteen things | 48 bands share 12 names in R1 (First Light x10); 85 bands, 12 names in R3 (Oaken Table x15) | content name bank; `STORY.md` §8 lists it as open |

### 3.3 The sentences

- **156 of 290 chronicle kinds have a sentence that leaves a field of their own event unspoken** (205 counting
  commitment ids). `fact-learned` (395,550 events, 64% of the chronicle) drops the fact; `fact-sold` drops what was
  sold; `buy`/`sell` drop item and price; `stole` drops victim, thing and amount (all three are recorded);
  `last-attack` drops the reward; `fidelity-breached` drops whose vow; `intention-change` drops the method, which
  has authored `says` text; guild events drop `other` (both "cast a member out of First Light" events name Takumi
  Yamamoto, the thief posted on day 10, and the page says "a member").
- **Only 31 of 297 sentences (10%) carry any feeling word.** Of the twelve kinds on the R1 front page only `grief`
  does. Of the feeling kinds, three speak in numbers ("stress rose to 17 of 100").
- **Variety is thin:** 313 sentences = 297 kinds + 16 extra wordings; ten kinds have more than one; `biography-death`
  and `biography-death-2` are byte-identical; variants are chosen by `event id % n`, so two mourners of one death
  are told in different registers for no reason in the story. 100 templates have a counted `many=` form; no
  chronicle sentence does.
- **Quantity words stand in for figures:** 473 of 998 dated life lines (47%) carry several/many/dozens/hundreds/
  thousands ("thousands of conversations"), against the 4.4% the gate reports.
- **Frame boilerplate:** "It began on day N, at X on floor 1, and was last heard of on day M. It was about A, B, C
  and D." and "The last of it came on day M." appear 24 times each on the R1 page and carry nothing. The Records
  chapter is Rust strings and the Overview is word-for-word identical in every run.
- **Admin on the page:** guild registered/aim/standard/level as four consecutive stage lines; "Kirito restored the
  works of Hillfolk" as a floor-2 headline ("works" is never explained); "Shun Mori paid 109 col in dues to First
  Light" as a stage of a death chapter; two guild storylets are 52% of all story matches.
- **Mirrored and repeated:** every friendship recorded twice (78 events = 39 pairs) with the same 14-word gloss;
  every duel two sentences plus a storylet line; one theft morning told seven ways; one fight told three ways
  (`hunt`, `fight-comeback`, `turned-fight`); six of twelve front-page "people it was about" lines repeat a headline.
- **`worldlab prose` stayed green** because it measures the world tab only; skips the notable lists, Monument,
  companies, guild histories and why sheets; has no vague-referent, raw-id or punctuation check; counts figures, not
  quantity words; inflates "distinct shapes" with names; has no within-page duplication check; has no check of a
  sentence against its record (clock, title subject, presence); and does not measure volume.

The full catalogue, with `file:line`, rendered text, count and a rewrite for each, is Appendix A.

### 3.4 Grouping

How a chapter is built today (`analysis/src/threads.rs`, `report/threads.rs`): take the top 900 events of the tab by
notability; join them with union-find on four edges (direct cause, same commitment, same outing, and "company": two
shared people within two days); cap a thread at 40; rank by the best six events; title it from the lead kind and the
most-named person; show the best ten events as date-ordered sentences with reasons stripped; add up to three
storylet lines; add an open line and a close line. Nothing is grouped except exact-string equality.

- 214 of 395 chapter item lines (54%) share their (chapter, day) with an earlier line. Hand-classified, 23 of 52 lines
  of one chapter (44%) are strict restatements. A crude family-by-first-actor prototype cuts 61 displayed lines to 29.
- Lind's death in R1 floor 1 is told in about 25 lines in seven places (front page x5, a 13-line chapter, Records x4,
  Gazette x2, Notable events x2, Monument, Ending). Four tellers (chapter, Monument, Records, sheet) say it with
  different mourner counts, which is how 2-versus-49 arose.
- 45 of 106 member events of one chapter vanish silently, 17 of them one man's thefts; the header dates still cover
  them. Takumi Yamamoto's 17 thefts over 18 days are not displayed; his five witnesses are five lines.
- A single-actor event can join a thread only through a cause, a commitment or an outing, so connective tissue is
  whatever happens to be recorded. `death` records no cause (0 of 2 in R1, 0 of 21 in R3); `grief`, `home-inherited`,
  `fidelity-breached`, `affair-discovered`, `wealth-loss` are not `caused`; `commitment-broken` has no edge to its
  proposal (0 of 375).
- The data supports much better grouping than is used (§5.2): the direct-cause graph, commitments, outings, kept
  fights, raids, place plus time, same-actor series, same-victim runs, mirrored pairs, guild runs, storylet matches,
  telling `family` tags (used only by the front page and gazette) and propagation chains.

### 3.5 Lives, outings, companies, ties

**"Turned up something worth the walk"** is the template `outing-beat-found` (`telling/outings.kdl:26`), the only
beat the verdict machinery ever picks for a good day:

- it is chosen for any good day, including one that was good only because the takings beat the median, or because a
  member stood in a place for the first time (`verdicts.rs:78` counts "reached" as a find);
- the classifier finds the real event (chest, room, vista, key) and `outings.rs:73-82` discards it
  (`let _ = outing;`);
- harm is invisible: `hurt` switches off when the median outing lost 0 HP. Kibaou's 489-HP trip, Dale's 646-HP trip
  and Kirito's 1,344-HP trip are told "home unbroken";
- the eight verdicts collapse to one: about 200 good-day sentences, 6 triumph, 1 disaster, nothing else on the page;
- purpose is the goal of the leader's last intention in the two days before (six phrases), so a boy hunting boars
  at West Field "went to find the way to the boss", and the raid that killed the boss "went to find the way to the
  boss and brought down the boss". About 45 authored per-method `says` phrases ("train until they were ready for
  the raid") exist and go unused;
- "Notable expeditions" ranks by a record ratchet dominated by days 0 to 7 (the least eventful by construction), so
  every row is the same sentence and "The richest" never states a figure while Honoka Inoue's 4,808-col solo trip is
  in no list.

**"Hunted together from day X to day Y"** is `company-row` (`telling/ties.kdl:107`) over a roster and two dates.
`Ended::Left` is computed from the first `party-left` after the last hunt, which exists after every outing (3,103
`party-formed`, 3,091 `party-left`), so 25 of 30 company sheets (R3: 92 of 99) tell a routine dissolution as a
falling-out. What the chronicle holds for Sasha and Koharu Yamaguchi: 11 hunts, all won; 11 mutual heartenings (7
and 4); two dates kept; married day 7; four shared intimacies; each named the other heir on day 17; still married and
still talking on day 30. Their tie row says "They fell out with Koharu Yamaguchi, and mended it", built from a belief
that merely turned out wrong.

**The 100 lives:** mean 1,396 characters and 12 sentences; 20% housing and rent, 11% leisure, 8% conversation
counts, 7% codex vignettes repeated verbatim in 10 to 11 lives; 11% of sentences carry any stake word; 33 lives carry
none; about 8 of 100 have a recognisable arc; 0 of 12 weddings told. **Ties:** exactly 6 rows per person; 80% begin
with "promise kept" or "proposal turned down"; "again and again, twice" appears 193 times (R3: 1,044).

### 3.6 Why

`worldlab` has 2,318 why sheets in R1 (R3: 7,300). They answer a different question than the owner asks:

- Event #41964, "Emiko Mori robbed Argo" (the verb is `lift`, a pickpocket; the ledger prints "robbed"), day 3,
  Tolbana, 20 col. Its why sheet says "Because they believed zone danger of Town Watch Beat, they were bold and the
  frontier was no more dangerous than they would bear." Those are the reasons of the plan she adopted the same
  minute, "scout the way to the boss".
- Cause: `crates/sim/src/receipt.rs:154`. When a writer passes no reasons, the event copies the first actor's current
  intention's top three reasons. Only 33 kinds declare `decided-by`. Of 174,228 events that carry reason terms in
  R1, 123,737 are kinds that are not the actor's scored decision (89,376 are `conversation`). `docs/agents.md` §12
  says reasons attach only to career changes, goal adoption, achievement, abandonment and refusals; the code
  attaches them to nearly everything.
- Grading all 2,318: **69.4% explain the event by the actor's unrelated plan; 17.7% show no reason; 11.2% say only
  "Because of what had happened on day N"; 1.3% give a plausible decision-level reason; 0.3% (7 sheets: accusation,
  refusal, career change) a specific one.** R3 is the same. About one sheet in sixty answers why. Worst:
  "shared intimacy ... breaking their marriage vow. Because they believed zone danger of East Hills"; grief "because
  they were bold and ambitious"; an eviction "because their weapon could be tempered further".
- With `worldlab keep-decisions` the sheet gets worse: it adds a confident score table of the method choice of that
  minute ("had 7 courses open and chose to scout the way to the boss") for 70% of sheets whose event was not that
  decision.
- **The theft was never a weighed choice.** `crates/agent/src/agent/renown.rs:66` is a rule: if light-fingered (or
  evil and under 20 col), take the first visible non-friend request. Nothing is scored or recorded, and
  `Decision::of` drops `turn.acts`, so even a regenerated trace has no entry. The victim is the lowest player id
  present who is not a friend: 18 of 38 traced thefts fell on ids 0 to 4. Emiko stole on days 0 to 6 from players 2, 0,
  1, 1, 4, 2, 1 and stopped when she joined a band. A serial thief (Takumi Yamamoto) lifted once a day for 30 days.
  Kirito's accusation weighed 297 against the 1,200 needed to post her, and Argo never learned of it. "Why Argo"
  has no honest answer today beyond his ID.
- The crime ledger rows (`report/crime.rs:86`) carry no why link at all; only 6 of 43 thefts have a sheet.
- Reason phrases are decision-time attribute clauses ("they were bold"); read after any other event they assert a
  causal link that does not exist. Event, memory and commitment reasons render as "of what had happened on day N",
  "they remembered Lind", "of a promise they had made", naming nothing; beliefs name no value ("zone danger of Town
  Watch Beat"); the career-change sentence prints "(7)".
- Tracing: `worldlab keep-decisions` is never run by `run`, `history` or `make`, which is why every history says "saved
  without the scoring of its decisions". Measured: 32 s and 1.1 GB at R1 scale; 81 s and 3.5 GB at R3 scale with
  7,897 decisions (99% of the 8,000 cap; truncation is silent and drops high player IDs first). The docs' "can cost
  more than the original run" is wrong: it measured 0.35 to 0.8 of the original wall time.

What a reader should be able to get for that theft, and which parts the record already holds, is in Appendix B.

### 3.7 Sheets and the HTML

- **Weight:** 11.38 MB (1.75 MB gzipped), 7,996 sheets. Player sheets are 32.9% of the file, record 6.9%, why 6.0%,
  battle 5.0%. The 2,529 engine-reference sheets (technique, gear, creature, part, status, stat, wound, rule, gauge,
  channel, word, lore) are 31.6% of sheets and 10.8% of bytes; none of the 951 technique or 650 gear sheets is linked
  from the main page, and 848 of 951 technique sheets have at most one inbound link anywhere. 998 sheets are tab
  copies. 2,287 of 2,318 why sheets are not on the main page.
- **Links:** 109,507 links in sheets, one per 37 characters; 40% repeat a target already linked in the same sheet and
  17% repeat inside one card; player sheets average 181 links; relationship rows link the same person 4.1 times.
  Every link is underlined in a family colour, so a paragraph is a field of underlines with dots, medals and daggers
  that have no legend.
- **Chips** fragment the paragraph and are louder than the text: 39% of the height of a death chapter; 38% of work
  chips in player sheets restate the sentence before them (63% with near matches); 46% of chips in a player sheet are
  duplicates within the sheet.
- **Tooltips:** all 2,318 why links carry the tooltip "Reasons"; rule, word, why and some stat sheets are exactly
  their own tooltip; 22% of tooltips contain links, chains run four deep, 102 cycle (Mandible Shear, Slash, Cut,
  Slash); two stacked XP tooltips reproduced in a screenshot.
- **First screen:** only death, expedition and battle sheets open with a headline over data. Item (999 of 1,013),
  location (186 of 204), monster, boss, band open on a raw label/value list. The player sheet is the worst case: a
  2,000-character life-story blob, a 15-heading flat stack of equal weight, a Standing/Work/Living list of about 40
  rows, a Knowledge section whose lines are 96% "Kept word day 0, by their own eyes" and raw lines like
  `player skill of Argo: combat: holds 52; it is 78 Lind's word`.
- **Navigation:** nothing says where to start (the first screen is a developer caveat and a generic Overview); the
  default World tab repeats floors 1 and 2; "Records" names both a chapter and a sidebar group; search results are
  flooded with why stubs ("Kibaou" returns 12 of 20).
- **Narrow screens:** at 390 px the page scrolls sideways (539 px) and the reading column shrinks to about 70 px beside
  the 288 px sidebar; sheets never print. `docs/worldlab.md` says "The page keeps its desktop layout at every width".
- **Strengths to keep:** the Floor guide, Notable events (day gutter, group headings, right-aligned chip), the death
  and expedition sheets' headline-over-data shape, deferred battle links, search, coherent colour tokens and the
  legible sparklines.
- **Other kinds:** 800 "Way of life" sheets with ungrammatical ledes ("Agil is oathkeeper.", "Harry One is seasoned
  cultured.", 123 titled just "Oathkeeper"); 199 of 199 cooking records read "stood 11th of 100 at cooking: 44 pieces
  made · best poor ×44" because every dish is the lowest grade; band histories are 80% bookkeeping; a household
  sheet repeats "Day 1 on Coper lives here." 24 times; 90 of 106 places no one visited have full sheets.

### 3.8 What works, and why (the battle narrator)

The owner finds battle logs acceptable. The reasons, from `crates/battle-text`:

- **The unit is a cause-closed beat.** Every event joins its causal parent's beat unless its kind opens a new one
  (`reading.rs:190-232`). One action plus everything it caused is one sentence. Compression is by folding, not
  dropping: about 860 to 915 events become about 100 lines (8-9 to 1) and the folded events stay reachable.
- **Layers:** one-line headline ("A rout: Lind, Kibaou and Emiko Mori against the Kobold Lord and the kobold
  sentinel."), a roster that holds the counts, one sentence per beat, a ledger of chips beside it, and the recorded
  calculation behind each strike in a disclosure. Prose carries no figures.
- **Significance and exceptions:** a beat's weight is its heaviest event plus an eighth of the rest; beats under a
  threshold fold into runs; wounds, falls and flights are always told.
- **Simultaneous events** become one sentence naming up to four people, then "and N others" (`choruses()`,
  `GROUP_NAMES`). Phrases are ranked by specificity, rotated with a recent-six window, and a rendered sentence is
  said once. Storylets cast up to four roles from an anchor event, fire once per cast, and can supersede a plainer
  reading.
- **Tests:** coverage of every death and wound, no placeholders, under 10% duplicate sentences, damage figures that
  sum to the tally.

What it still gets wrong, so it is not copied: about a third of 584 lines across 13 fights are boilerplate; the
counted deed forms look unreachable; deed phrases ignore which side the witnesses are on; the headline gives shape
and parties but no outcome or cost ("A ambush"); one fatal fight runs 99 lines including 22 identical "took 1 pierce
damage between blows"; explanations cover how a blow resolved, never why an actor chose it.

### 3.9 Storylets

"Glorified sentence builder" is confirmed, and it is worse than the owner puts it.

- **A match carries almost nothing.** `StoryMatch` is `{pattern, cast, values, completed, evidence, repeat}`
  (`crates/story/src/model.rs:125`): no role names, no title, no reasons, no outcome, no stage narration. Its only
  products are a per-person `told` line and a `history` line. `cast "a" "b"` is a bare variable list.
- **The page shows one line per storylet.** `report.rs::recognised` (`:167-180`) keeps one match per storylet per
  chapter per tab. R1's 893 matches become at most 29 page lines per tab; R3's 3,336 become at most 38. In lives, only
  15% of (storylet, person) pairs that earn a `told` line appear in that person's sheet (R3: 9%).
- **Threads are built without storylets.** Union-find over notable events (`analysis/src/threads.rs`), titled from the
  lead event's kind and `cast[0]`; storylet lines are stapled on afterwards (at most three per thread, by evidence
  overlap, `report/threads.rs:144-150`) and sit beside the stage lines they restate. One thing is sometimes two
  chapters (Takumi x2, Aoi x2).
- **What survives is decided by page order, not score.** Everything no thread took goes to "Meanwhile", capped at 12,
  filled in chapter-then-storylet-index order, so the nerve storylet `broke-at-the-door` (96 matches) never appears.
- **Almost nothing joins by cause.** 59 of 67 storylets join only on "same people within N days"; 8 use `because` or
  `directly-because` and 5 of those never match. 23 chronicle kinds with significance ≥ 700 are read by no storylet;
  none reads `raid-formed`, `raid-left`, `boss-attempt`, `boss-cleared`, `last-attack`, `robbed`, `expedition-ended`,
  `killed-player`, the bribe, bounty or false-witness kinds. 20 of 67 are tallies, 18 of those habit counters, which
  `STORY.md` rule 8 says are statistics, not stories.
- **21 of 67 storylets match in neither run.** Some are written the wrong way round: `intimacy-then-vow` (12 of 12
  stop at "no candidate", because intimacy follows the wedding in this world: rule 1, patterns follow histories);
  `the-leader-who-pushed-on` starts from a `pushed-on` event that does not exist; `death-caused-career-change` (none of
  105 career changes cites a death). The one `required` storylet, `recurring-party`, matches in neither run.
- **A storylet can match a lot and tell nothing, or match once and tell many:** `guild-called-to-order` is 258 of
  R1's 893 matches and 1,623 of R3's 3,336 (49%, from 36 lives, 248 by one member); `reconciliation-after-confession`
  matched 21 times for one couple (one confession, 21 `reconciled`, no `many` form, no cooldown); `thief-seen` makes one
  match per witness, so a crowd is a pile of matches; the two marriage storylets match 12 times and tell 0.
- **Examples.** *Aoi Nakamura:* the chronicle holds her wedding to Takumi Yamazaki on day 13, a date with Shun Yamamoto
  on day 7, six breaches over 14 days and eight hearings by three people (the husband never hears); the page splits
  this into two chapters, names no spouse, no wedding and no reason, and the why sheet says "Because they believed
  zone danger of East Hills". Nothing joins `wedding` to `fidelity-breached`, though both carry a `bond` of type
  marriage (`faithful-care` already joins `spouse-cared` that way). *Emiko Mori robbed Argo:* the ledger sentence is a
  Rust format string (`report/crime.rs:86`); the chronicle sentence says "took goods" and drops the victim; `thief-seen`
  never binds `victim`; no storylet reads `robbed`; Takumi Yamamoto stole 16 more times after being marked and no line
  says so. *Illfang:* 313 calls and four musters (days 4, 5, 20, 27), the first three coming apart through
  `raid-left`, the fourth taking the door; one storylet touches it, `died-soon-after-a-level` ("Lind reached a new
  level on day 27 and died on day 27"), a coincidence of timestamps told as a cause.
- **Not a flaw to fix by making storylets cleverer:** a pattern's count is never a target (`STORY.md` rule 1). The
  fix is that a match should carry and tell an episode, and that a pattern should be written when a history shows its
  shape.

### 3.10 Findings about the world, not about its telling

Handed on, not fixed here (`STORY.md` rule 1: *simulate causes, not desired outcomes*; a pattern's count is never a
tuning target). Each is a finding for whoever owns that system.

- 2,940 of 3,521 outings are solo and 3,010 never enter a labyrinth; the commonest hunt is a Frenzy Boar in West
  Field. `VISION.md` principle 11 describes the opposite.
- A light-fingered person can lift once a day for the whole run (Takumi Yamamoto, 30 days); the victim is the lowest
  player ID present; Argo never learns he was robbed.
- 1,042 `wake-kept` events for one death (884 within three days from 37 people, about 24 per mourner), 13
  `commitment-void` events in one raid hour, 6,596 `guild-pool-fact-removed`, 395,550 `fact-learned`.
- 12 weddings in R1, and people name heirs on day 1 between strangers.
- `lasting-injury` and `bleeding-stopped` record no cause: Ren Mori's tendon damage follows four lost duels to Agil in
  two days and the page shows them as unrelated.
- Nobody died for 26 days, then Lind did; proposals are refused 15 times for every promise broken.
- Duels record no stake or grievance; whether a wronged spouse ever hears of an affair, and from whom, is not
  recorded.

## 4. Rules for this campaign

1. **Recognise, never manufacture, and read the feeling that was recorded.** Stress, breaks, holds, heartening,
   grief, relief, a trait acted against: these are recorded and may be said, in words the pack already authors.
   An unrecorded feeling stays unsaid. A highlight with no recorded reaction has no feeling clause. Silence is
   allowed.
2. **The unit of telling is an episode** (a scene with a cast, one cause cluster and a turning point), not a line
   about a person and not an event.
3. **Highlights first.** Every surface leads with at most three highlights that name the thing (the monster, the
   item, the room, the person, the act), states a figure only where the figure is the point, and compresses the rest
   into one counted line that opens a disclosure.
4. **Everything the event holds, the sentence may not hide.** A sentence speaks every non-structural field of its
   event, or says in the pack, beside the sentence, why it does not (`unsaid=`). Vague referents ("something",
   "another person's goods", "a promise", "a member", "it") are lint failures.
5. **One fact, one telling per page.** Mirrored events are one beat; repeats and crowds are one beat with a count and
   a roster; a recognised story *replaces* the stage lines it summarises; a higher surface claims an event and a
   lower surface links to it instead of retelling. Folding happens before notability truncation, so counts are of
   the folded set.
6. **Why is one click from every statement, and answers the right question.** Each kind has a frame (chose, acted,
   answered, reacted, befell, settled) that decides what "why" means. An event is never explained by a decision it
   did not come from. A why with no evidence is omitted, not padded.
7. **Link once per card; chip once per section; a tooltip only when it adds something the text lacks.**
8. **Group before you cut.** A list shows its top items and a counted disclosure; nothing is dropped silently, and a
   header never claims dates or counts for items it does not show.
9. **Gates measure content and run everywhere.** Recall of the notable, specificity, lines per distinct fact and
   truth against the record, on every tab and every surface, at count edges (0, 1, 2, many). The owner's reading is a
   gate (§7.3) and its packets are kept in the repo.
10. **Words are content; variety is keyed by IDs.** No reader-facing sentence is a Rust string. Variants are chosen by
    the thing told (an event, a pair, an outing) and by features of it, never by a random draw and never by `id % n`
    alone.
11. **Read-side first.** Anything that can be derived is derived. A sim-side record is added only for what cannot be
    derived, is surfaced (§8), and a behaviour change is judged with `worldlab batch`.
12. **Delight is built from specifics.** A named thing, an irony or contrast between two recorded facts, a callback
    to something known before the scene, a short sentence at the moment that matters, a title that names the turn,
    silence where nothing happened. These are authored in the pack and selected by recorded features; nothing is
    invented.

## 5. Design

### 5.1 The pipeline

```
 chronicle ──► recognise ──► FOLD ──► EPISODES ──► HIGHLIGHTS ──► tell ──► surfaces
 (typed       (a2-story      beats     scene +      1..3 named     (telling   front page, chapters,
  events,      matches)      (crowd,   cause        things +       pack:      Monument, gazette,
  causes)                    repeat,   cluster      one felt       words,     lives, ties, outings,
                             mirror,                clause         frames)    sheets, why
                             series)                    │
                                       MOTIVE (why digest per event/episode) ┘
```

- **Fold** is one pass over the chronicle that turns events into beats before anything truncates or ranks. It is
  the one place that decides what is the same thing said twice.
- **Episodes** group beats into scenes and scenes into threads.
- **Highlights** choose what to say of an episode, an outing, a company, a tie, a chapter of a life.
- **Motive** answers "why" for an event or an episode from recorded evidence.
- **The told-once ledger** is passed through the surfaces in a fixed order (deaths, threads, front page, people,
  meanwhile, gazette, records, notable lists). An event claimed by an earlier surface is linked, not retold, by a
  later one.
- **Layering.** Recognition stays in `a2-story` (depends on `a2-base` only). The fold, episodes, highlights and
  motive live in `a2-analysis`, which already hosts every teller and the cause and notability indexes; the pure core
  is written over a small input type (`Ev`: id, time, place, kind, roles, fields, causes) and a rules value, not over
  `World`, so it can move to a base-only crate if the in-game journal ever wants grouping (§9 D5). Rules and words
  live in the telling pack. Do not extend `a2-battle-text` with world knowledge; where a kept fight is the thing told,
  use the existing `analysis::fights` adapter to pull the fight's headline and promoted beats into the episode.
  All of it is read-side: the simulation never reads it, and rewording never moves a world fingerprint.

### 5.2 Episodes

A new module `crates/analysis/src/episodes.rs` replaces `threads.rs` (delete the old flat `Thread`, do not keep it
beside the new one). Illustrative types; shape them as you see fit:

```rust
/// A story: connected scenes about one subject, named by its turning point.
pub struct Thread { pub subject: Subject, pub turning_point: EventId, pub episodes: Vec<Episode>, pub score: i64,
                    pub cast: Vec<PlayerId> /* subject first */ }
pub enum Subject { Person(PlayerId), Pair(PlayerId, PlayerId), Place(LocationId), Band(GroupId) }

/// A scene: one place, one time window, one cause cluster.
pub struct Episode { pub scene: SceneKey, pub shape: EpisodeShape, pub place: LocationId,
                     pub span: (SimTime, SimTime), pub beats: Vec<Beat>,
                     pub because: Vec<EventId> /* at most 3 causal ancestors outside the scene */, pub score: i64 }
pub enum SceneKey { Outing(ExpeditionId), Fight(FightId), Promise(CommitmentId), Aftermath(PlayerId),
                    Moment { place: LocationId, from: SimTime } }
pub enum EpisodeShape { Death { dead: Vec<PlayerId> }, Theft { thief: PlayerId }, Liaison { pair: (PlayerId, PlayerId) },
                        Duels { pair: (PlayerId, PlayerId) }, Founding { band: GroupId }, March { raid: RaidId }, Other }

/// One rendered line: a set of events told as one thing.
pub struct Beat { pub phase: Phase, pub kind: BeatKind, pub lead: EventId, pub events: Vec<EventId> /* ascending */,
                  pub roster: Vec<PlayerId> /* ascending; the role that varies */, pub span: (SimTime, SimTime),
                  pub story: Option<u16> /* the storylet that absorbed it */ }
pub enum BeatKind { Single, Repeat, Crowd { role: u8 }, Mirror, Series, Story }
pub enum Phase { Why, How, Event, Cost, Grief, Change }
```

Formation, in this order, all deterministic with ties ending in ascending ID:

1. **Candidates:** the events of the stretch the tab tells that have a reckoning above zero (one `Reckoning`, built
   once from the final world and sliced by stretch, so a story scores and is titled the same on every tab), but bookkeeping (no stakes, no cause, no story, no
   commitment: `item-transferred`, `nerve-recovered`, `fact-learned`, "plan changed", `group-left`, `group-dues`,
   guild admin) appears only inside an episode's disclosure, never as a line. **Folding happens before any cut.**
2. **Episodes** join on tight edges only: same outing and place within 120 minutes (chained), so a 17-day outing
   becomes one episode per stay, not one blob; direct cause plus same place within 120 minutes; same commitment
   within a day (a raid's call, muster and attempt may chain across days into one `March`); **same actor, same place,
   same minute** (this fixes the hole where events recorded after a death carry no outing id); and an aftermath
   (`grief`, `loot-after-death`, `home-inherited`, `heir-named`, `wake-kept` naming the dead as second actor) joins the
   death's episode within a fixed window, independent of place.
3. **Beats inside an episode:**
   - **Crowd**: same kind or telling family, same place, within 120 minutes, the actor lists differing in exactly one
     position; that position is the roster ("Kibaou, Emiko Mori and 47 others mourned Lind"). Witnesses, mourners,
     heirs, hearers of an affair.
   - **Repeat**: identical actor lists: a count and a span ("fell back three times between day 11 and day 15").
   - **Mirror**: same commitment, or same minute and place with swapped roles inside one family (`duel`+`duel-lost`,
     `intimacy-shared` + both `fidelity-breached`, `friend-added` pairs): one beat told from the subject's side.
   - **Series**: same family and first actor over any time inside a thread (`stole` x17 over 18 days, `wake-kept`):
     count, span and the most notable member.
   - **Story**: a recognised `StoryMatch` whose evidence overlaps the episode **absorbs** those events and replaces
     them with its authored line; the absorbed events become the beat's disclosure. This ends the doubling of a
     storylet line beside the events it summarises. Matches that overlap no episode are grouped by storylet in
     "Meanwhile" ("51 friendships that broke faith; the most notable...") and are no longer limited to one per
     storylet.
4. **Threads** join episodes that share a `Subject` and an edge: a cause chain across episodes, the same pair and
   kind within 14 days (the affair on days 14 to 17 and days 21 to 26 is one thread), the same person and kind within
   three days, the same band. This makes person-less bags and split stories (Takumi twice, Aoi twice) impossible.
   Cap: 12 episodes a thread.
5. **Order inside an episode is by phase, then time**, not by clock alone.

**Titles name the turning point's own subject role**, never the most-named person: a `subject="<role>"` attribute on
the sentence of each titled kind, authored in the pack. "The fall of Lind at Illfang's Chamber", "Ren Kato and Nanami
Shimizu fall on the march" (two deaths, both named), "Takumi Yamamoto, seen thieving and posted", "Aoi Nakamura and
Shun Yamamoto: an affair, found out". Equal titles within a tab get the place, then the first day, appended by the
page assembler (so uniqueness does not depend on luck). The same thread gets the same title on every tab.

**Budgets** (starting values, in `crates/base/src/calibration.rs`, tuned by reading; the ranked tiers of §5.6 apply to
episodes as they do to storylet cards): a page shows at most 8 threads and at most 2 of a telling family; every death
in the tab gets an episode, the top three in full and the rest as Monument rows that reuse the episode's headline (no
second teller); an episode shows its headline and at most 5 beats, then a counted disclosure; a roster of more than 3
names is "A, B and N others" behind one link; an event may lead one rendered line per tab; the front page, gazette and
records link to a thread rather than retell it.

**Per-tab sheets:** one body per sheet key, with an explicit as-of rule. A sheet is computed from the final world of
the run unless it is explicitly "as of the fall of floor N"; if it is as-of, the text says "so far" and the later
count ("49 by day 30") is the same on every surface. (This removes the 998 tab copies.)

### 5.3 A death is one episode, told once

`EpisodeShape::Death` is the single teller used by the chapter, the Monument row, the Records lines and the death
sheet. Built from `why::death_story`, `Aftermath::of`, the outing and the kept fight. In this order:

1. **Headline**, one sentence that carries the title's subject and states time and place once: "Lind fell to Illfang
   the Kobold Lord in Illfang's Chamber at 06:54 on day 27, on the march that took the floor."
2. **Why**: the call or decision and its cause chain (at most three ancestors) in reader-ready words.
3. **How**: the fight, one line and one chip: "Three went in; the lord changed its fighting form three times, each a
   different phase, and none of it had been planned for; Kibaou and Emiko Mori stood to the end." (The three
   `boss-surprise` phases are three moments, as the battle sheet tells them.)
4. **The death**, folded into the headline unless two people die in one scene (then the headline names both).
5. **Cost**: what was dropped and who took it (a crowd beat), what the dead left, who was named heir.
6. **Grief**: one crowd beat with a count and a roster behind one link ("49 people mourned Lind by day 30, among
   them Kibaou and Emiko Mori; 37 kept wakes"). The one named witness is chosen by tie strength or inheritance, ties
   to the lowest ID, and is said to have *stood over* the dead only when present in that place within the hour.
7. **Change**: who took the room, who changed course, drift recorded as consequence.

The same shape, with its own phases, serves `Theft` (the series count, who saw, who accused, posted, marked, the cost
to the victim), `Liaison` (the liaison, who learned, how the news spread as a crowd of hearers), `Duels` ("Agil beat
Ren Mori in four duels on days 8 and 9"), `Founding` (registered, aim, standard, level as one beat saying what each
was) and `March` ("the fourth call on Illfang, which took it").

### 5.4 Highlights: say what, say how it landed, compress the rest

`crates/analysis/src/highlights.rs` serves outings, notable expeditions, companies, ties and the chapters of a life.
For one *frame* (an outing, a company, a tie between two people, a chapter of a life):

1. **Gather** the frame's events (chronicle events stamped with the outing; events naming a roster or pair inside a
   window; a person's own events inside a chapter) and its kept fights.
2. **Score** each candidate on four integer parts: *surprise* (how far from ordinary for this frame, not the world:
   takings per head over the median of that ground, monster level above the fighter's, first of its kind for this
   person or party, acting against a trait), *stakes* (the sentence's `stakes=`: death 1500, near-death 1000, wedding
   700, left-behind 700; a lasting wound; harm as a share of the HP pool; a boss; a tie that turned), *specificity*
   (can the sentence name a monster, item, room, trap, water, book, place or other person), *emotion* (a recorded
   reaction). Weights live in calibration.
3. **Select** one to three, no two of one family, none under a per-frame floor. If nothing clears the floor, the
   frame is one plain line with no verdict adjective.
4. **Say what**, with the named thing and a figure only if the figure is the point.
5. **Say how it landed** with at most one `Felt` clause derived from a recorded event of the people there:

   ```rust
   pub enum Felt {
       Strain { who: PlayerId, from: NerveLevel, to: NerveLevel, cause: StressCauseId, event: EventId },
       Broke { who: PlayerId, entry: NerveEntryId, cause: StressCauseId, event: EventId },
       Held { who: PlayerId, cause: StressCauseId, event: EventId },
       Steadied { by: PlayerId, who: PlayerId, event: EventId },   // heartened
       Eased { who: PlayerId, relief: ReliefId, event: EventId },
       Mourned { who: PlayerId, of: PlayerId, event: EventId },
       Turned { who: PlayerId, by: PlayerId, why: Why },            // companions turned back for them
       Against { who: PlayerId, trait_: TraitId, level: u16 },      // an act against a recorded trait
   }
   ```

   Guard rails: built only from a chronicle event whose actor is one of the people in the highlight, inside a window
   of the anchor (same outing or place, 30 minutes before to 90 after); priority Broke, Held, Mourned, a nerve level
   crossing, Steadied, Eased; words only from what the pack authors (nerve level names, the break entry's title and
   its cause title, "put heart back into", "mourned"); every `Felt` carries its event ID and a gate fails any told felt
   clause without one. "Carried" is said only at a 3:1 ratio and at least six events. Outcome against purpose is said
   only when a `goal-achieved`, `level-reached` or `quest-completed` of the leader falls in the window; never "failed"
   from absence. A fall-out requires recorded harm in both directions; a belief that turned out wrong is "found out
   something was wrong", not a lie.
6. **Everything else** is one counted line with a link ("and 14 other hunts at West Field").

**Selection for a life** (`biography::select`) changes from rarity of text to: mandatory = the person's own events with
`stakes` at or above a threshold (death, wedding, boss, lost home, lasting injury, a break with its cause, mourning,
heir) up to a cap; then total score; `shape` becomes the template kind plus coarse slots (not surface text) and is
used only to discount same-kind-same-object repeats across lives (a codex vignette is told in full to its first finder
and not repeated verbatim); housing, talk, leisure, trait trivia and hunting totals fold into at most one
working-life line unless nothing else exists. A life has three to five highlights, one working-life line and the
closing, under about 600 characters; a life with nothing above the floor gets two honest sentences.

**Outings** use the method's own `says` for purpose, via a recorded `Expedition.purpose` (approved, §8): "to gather
materials to temper their weapon", not "to find the way to the boss". `verdicts.rs` is fixed (§6 P0) and its verdict
becomes a badge and a sort key rather than the sentence's first word. **Notable expeditions** rank by the top
highlight's total with a floor and say the facet ("The richest": the takings; "The furthest down": the depth and what
was at the bottom). **Companies** get `highlights()` and tell an end only for a death, a recorded quarrel, or still
together. **Ties** tell the single highest-scoring thing between two people, at most three per person, with
`Bond::{Wed, Intimate, DateKept, Steadied, FoughtBeside, Affair}` added and the trivial first-meeting kinds removed.

### 5.5 Motive: "why" for an event, at a high level

`crates/analysis/src/motive.rs`. A digest is two to four sentences assembled deterministically from recorded
evidence; a click on any statement opens it first.

**Frames** (declared per chronicle kind in the telling pack; a kind with no frame is refused by Cardinal, as for
sentences):

| Frame | Meaning | Examples | The digest uses |
|---|---|---|---|
| `chose` | the actor's scored decision | travel, hunt, buy, sell, raid-announced, quest-taken, party-formed, upgrade, career-change, goal-adopted | goal origin, method `says`, top reasons, the kept runner-up and margin |
| `acted` | an act from a rule or a daily-life candidate | stole, robbed, accused, duel challenge, fidelity-breached, group-joined, household-formed, book-bought, confided | typed motive evidence (trait, relationship memory, belief with its value, condition) and the opportunity |
| `answered` | a reply to a proposal or demand | commitment-refused, commitment-broken, party-left | memories for and against, appeal, keep-versus-alternative |
| `reacted` | a response to an earlier event | caught-stealing, grief, affair-discovered, nerve-strained, heartened | the cause event, told, and the tie to its subject |
| `befell` | happened to them | trap-sprung, wound-infected, near-death, fortune, way-earned | never "because": what they were doing, said as circumstance |
| `settled` | a rule's consequence | evicted, rent-missed, wealth-loss, trait-drift, level-reached | the counted condition |

**Slots, in order:** Trigger (the earliest direct cause that is not the intention receipt, told with its own
sentence), Want (typed evidence through authored `want-*` phrases keyed by the thing, not the consideration: the
trait's own `describe`, a memory, a belief *with its value*), Alternatives (only where one existed: a kept runner-up;
a promise's keep-versus-alternative; the best other career), Opportunity (from event fields only: "20 col in reach",
"with five watching"), Consequence (forward closure of the cause relation to depth three, ranked by notability, at
most two). Budget: at most 4 sentences and 75 words, each at most 28 words, at most three named people besides the
actor; when over budget drop Alternatives, then Opportunity, then Consequence, then Trigger, then Want. A slot with no
evidence is omitted, never padded. Each sentence carries a provenance chip: *recorded*, or *worked out again*
(regenerated from the day snapshot and labelled as such).

**Sheet layout:** (1) the event told, now naming victim, amount and what of; (2) the digest with provenance chips;
(3) "what it rests on", a disclosure of the traits, relations and events used, each linked; (4) "how it came about"
and "what followed", from the cause relation; (5) the existing figures. Every row of every list (the crime ledger,
notable works, the timeline dots, chapter beats) links here.

**Regeneration is for `chose` and `answered` only**, where a runner-up or keep-versus-alternative exists; it is
useless for rule-gated acts until they are given terms. So: read recorded evidence first, the kept decision second.
Trace at export, not at run time, for the few hundred decisions behind events the page actually shows, with a hard
error (not silent truncation) at the cap, in place of today's thousands of decisions at 70% irrelevance. The saved run
keeps only the reasons on events; determinism is the compression.

Worked examples, from real events, are in Appendix B. Which can be built from recorded data today, and which need a
recorded field (§8), is set out in §6 P4.

### 5.6 Storylets as episode templates

An observe storylet today is a recogniser with two lines of prose. Its stages already carry what an episode needs:
roles, ordered events, causal links, `unless` clauses, tallies. What is missing is the **episode layer**: roles with
names, a title, a lead, a why, a felt moment, an ending, what it absorbs, and how its repeated stages collapse.
The unit changes from a *shape* that returns a cast to an *episode* that is told. Every addition is in the story
pack, so no world fingerprint changes; `STORY_FORMAT` is bumped; a storylet without a `lead` stays exactly as it is
today, so the 67 existing ones compile unchanged and migrate one at a time.

**Match and card, kept apart so `STORY.md`'s rules keep holding.** The **match** is as today (identity, cast, core
evidence), plus a roster and fold counts, and depends only on events up to the event that completes its core: it is
rebuild-equivalent to an incremental run. The **card** (new, in `a2-analysis`) is a match plus everything attached *as
of the moment being told*: setup found backwards, aftermath found forwards, the outcome (`resolved`, `lapsed` or
`open`), why lines and beats. It is computed at telling time, never saved as part of identity, so a floor tab told at
an earlier moment gets the card as it stood then (the same trick `report.rs::standing` already uses for matches).
This needs one added sentence in `STORY.md` rule 4 and §3.3: an optional stage *after* the core is a keyed forward read
of later events, limited by a horizon, not a pool of half-finished matches, so the forward-recognition costs in §8 do
not apply.

**New clauses**, each compile-checked:

| Clause | Meaning |
|---|---|
| `form "episode"`, `"habit"`, `"moment"` | what it is; default inferred (a tally is a habit, one stage a moment, else an episode). Only episodes get cards and chapters; habits tell in lives and the people index; moments tell as gazette or front-page lines by notability |
| `family`, `stakes` | the same tags the telling pack uses on sentences; read by notability, never a pacing rule |
| `role "<name>" "<var>" [optional] [many=N]` | names a part; replaces the bare `cast` list. `many=N` is a roster (distinct values of the folded stage, ascending, capped, with an "and k more" count), not part of identity |
| `identity "<var>"…` and `episode-gap days=N` | which variables make two matches one episode, and how long a quiet period ends it; this is what makes one thief or one triangle one episode and 21 `reconciled` repeats one count |
| stage `phase "setup"/"act"/"complication"/"turn"/"resolution"/"aftermath"/"feeling"` | the stage's part in the telling (the `stage` lines still list the order things happened) |
| stage `optional`, `many`, `horizon days=N` | a stage that may be absent (setup is found backwards; aftermath forwards, as-of); repeated events of one identity fold into `{stage.count}`, `{stage.first-day}`, `{stage.last-day}`, `{stage.people}`; how long an after-core stage is awaited before the card says `lapsed` rather than `open` |
| `bind-pair`, `member()` | symmetric roles (wedding, date, friendship, party) and group-valued variables |
| `title`, `lead`, `dek` | one each. Title: a noun phrase naming the roles. Lead: the headline, one sentence with the concrete who, what, where and when. Dek: one sentence on why it matters, normally ending in `{outcome}` |
| `beat "<stage>" "<line>"` | a stage told *as* a stage, from the match's variables (a `bind "event" "e"` variable already renders as that event's sentence, `Teller::value`, and is used nowhere today) |
| `why "motive"/"precedent"/"circumstance" [from=]` | up to three reasons. `motive` is the recorded reasons of the stage event, allowed only for kinds whose writer records the act's own reasons (§8 C6) or that declare `decided-by`; `precedent` is an earlier event between the same people, told as chronology; `circumstance` is a state read through the events that made it (`STORY.md` §3.5), such as the wedding the day before |
| `outcome "<stage>"/"lapsed"/"open" "<line>"` | the closing line by how it ended; `lapsed` and `open` are required whenever there is an after-core stage |
| `feel "<stage>" "<line>"` | the cost, from a reaction event that cites the act (`nerve-strained`, `grief`) |
| tokens | `{stage.place}`, `{stage.sentence}`, `{stage.time-of-day}`, `{stage.reasons}`, `{stage.count}`, `{stage.people}`, `{a.gap b}` ("two days"), `{a.since b}` ("the day after"), `{as-of.day}`, `{outcome}`, optional span `{?role\|words}` |
| fixtures: `expect-lead`, `expect-why`, `expect-outcome "<name>" as-of day=N`, `miss-why` | golden strings and as-of states, so the words are reviewed in the diff and the compiler can run the lints below |

Rule 2 of `STORY.md` (three causal words, never aliases) holds: a `beat` or `why` may say "because" only after a
`because` or `directly-because` stage; precedent and circumstance are told as "earlier", "had already", "the day
after", and the compiler checks the template's word list.

**A worked sketch** (illustrative: roles and kinds must be checked against the schemas; new clauses are the ones
above). One thief is one episode, however many witnesses and repeats:

```kdl
storylet "theft-exposed" {
    kind "observe"; form "episode"; family "crime"; stakes "a name"
    identity "t"; episode-gap days=14
    role "thief" "t"; role "victim" "v" optional=#true; role "witness" "w" many=6; role "accuser" "a" optional=#true
    stage "company" { phase "setup"; optional; kind "heartened"; bind "who" "t"; bind "companion" "v" }
    stage "habit"   { phase "setup"; optional; many; kind "stole" "robbed"; bind "thief" "t" }
    stage "taking"  { phase "act"; kind "stole" "robbed"; bind "thief" "t"; bind "victim" "v"; bind "amount" "n"
                      within "company" days=7; within "habit" days=14 }
    stage "seen"    { phase "complication"; many; kind "caught-stealing"; bind "thief" "t"; bind "witness" "w"
                      directly-because "taking" }                      // the core: an unseen theft is a moment
    stage "named"   { phase "turn"; optional; horizon days=3; kind "accused"; bind "accuser" "a"; bind "accused" "t"
                      because "taking" }
    stage "posting" { phase "resolution"; optional; horizon days=3; kind "posted"; bind "accused" "t" }
    stage "again"   { phase "aftermath"; optional; many; kind "stole" "robbed"; bind "thief" "t"; after "seen" minutes=1 }
    title "{thief} and the goods taken{?victim| from {victim}}"
    lead  "{thief} took {taking.amount} col{?victim| from {victim}} at {taking.place} on day {taking.day}, \
           and {seen.people} saw it."
    dek   "{again.count} more thefts by day {again.last-day}. {outcome}"
    why "precedent" from="habit"  "It was not the first time: {habit.count} thefts before it."
    why "motive" from="taking" "{taking.reasons}"      // refused by the compiler for stole/robbed until C6; then printed
    outcome "posting" "The Registry posted {thief} on day {posting.day}."
    outcome "lapsed"  "By day {as-of.day} the Registry had not posted {thief}."
    outcome "open"    "Nobody had yet named {thief}."
}
```

Told for R1: Emiko Mori (seven thefts, days 0 to 6, named once, never posted) and Takumi Yamamoto (41 takings, seen by
six people, Coper's accusation, posted and marked on day 10, "went on taking goods: 16 more times, the last on day 26")
become one episode each. The other two sketches to write in P5 are **a vow broken and found out** (the Aoi Nakamura
shape: `wedding` joined to `fidelity-breached` through their shared marriage `bond`, the breaches folded into one
count, the hearers a roster, the wronged spouse's absence from the hearers an `open` outcome, uses `bind-pair` and
`member()`) and **the call that held** (`raid-announced` and `raid-formed` through `raid-left` to `boss-attempt`,
`boss-cleared` and the death: four musters, three came apart, the fourth took the door and cost a life). Every
proposed clause is needed by at least two of the three; `bind-pair`/`member()` only by the vow and the raid, and could
be avoided by writing two storylets.

**Ranking and bounding.** One ranked list of cards per tab, ranked once in `a2-analysis`, and each surface takes a
prefix with its own filter (this closes the `STORY.md` §8 gap "each surface keeps its own bound rather than one list
with per-surface budgets", and builds the `notable --cut` it names). Score, in integers with ties ending in the
ascending ID of the core event: the sum of the card's events' notability (core counted twice, best twelve only); +100
permille for each filled phase among turn, resolution, aftermath and feeling (at most +400); rarity by the existing
formula, with `times` the number of episodes of this storylet in this world; the storylet's `stakes` tag; and +100
permille when a motive or precedent line was produced (a bonus for being explained, never a penalty for silence).
Tiers: **A** the top 3 (front-page lead and full chapter), **B** the next 5 (chapter), **C** the next 12 (one line each
in "Also this stretch", which replaces "Meanwhile" and is never starved by chapter order), **D** the rest (lives and
the people index only). Episodes of one identity merge first, then at most two of a family per surface. The union-find
threads of §5.2 remain only as the fallback for notable events no episode holds. "Records" keeps figures only; any
sentence there that names a person and an act becomes a moment card or a figure row.
`worldlab stories RUN --cut` lists what no surface showed and why (budget, family cap, tier, merged into X); that is
the audit this document had to do by hand.

**Lints and fixtures that catch a flat episode.** At compile time (Cardinal runs them with the fixtures, so a flat
episode does not build):

- *lead-is-concrete*: the lead names at least two roles and at least one specific noun that is not a cast person
  (place, item or amount, boss, number), and at least three distinct tokens. "Aoi Nakamura shared intimacy with Shun
  Yamamoto, breaking their marriage vow" fails: two people, no noun, no spouse.
- *lead-is-not-an-event*: with the fixture filled in, the lead must not equal the sentence of any single stage event
  after names are masked (this catches a storylet that restates the thread).
- *every-role-is-told*: every non-roster role appears in the lead, dek, a why line or an outcome (`thief-seen` fails
  today: the victim is never bound).
- *why-or-gap*: at least one `why` line, or an explicit `why-gap "<what the record lacks>"`; `why "motive"` is refused
  on any kind that records only its actor's ambient intention. The build prints the gap list, which is the work list
  for C6.
- *outcome-complete*, *golden-words* (`expect-lead` required, so the words are in the diff), *causal-words*, and
  *good-with-only-the-core* (fill the fixture with the required stages only and re-run the first three: an episode that
  is only good when its optional stages are found is flat in every world where they are not); and a `miss-why` fixture:
  a correct core with a precedent between different people must not print the precedent.

At run time (`worldlab prose`): role coverage of rendered cards; duplicate leads after masking names; the share of
cards with at least one why line (a report first, since motive depends on C6); any card still `open` past its horizon
(a bug); **motive lines built from ambient reasons = 0 (a hard gate)**; the visibility of matches and told lines with
`--cut` reasons; a storylet touching more than a tenth of lives (`STORY.md` §7: a storylet is noise; today
`a-name-earned-and-lost` touches 68% of R3's lives and is told in none).

**Folding the runs call for:** Takumi's two chapters and Aoi's two become one each; the 21 `reconciled` repeats become
`repair.count`; the 1,623 `guild-called-to-order` matches become one episode per guild and week, or `form "habit"`;
mirrored lines (`friend-who-broke-faith` told to both people) become one card with two roles.

**Literature, only where it changes a decision.** Winnow (Kreminski, Dickinson and Mateas, AIIDE 2021): patterns are
ordered clauses with `unless-event … between` and return bindings only; keep rebuild recognition, get `open` and
`lapsed` from an as-of keyed read rather than a live pool of partials, and keep title, why and outcome outside the
matcher, in the card (the layer Winnow leaves to the host). Storylets and quality-based narrative (StoryNexus; Emily
Short, "Beyond Branching"; from memory): the authored unit is a card that carries its title, body and endings
together; an observe storylet should carry its words and endings, not just a predicate (effects stay out; event
storylets are not built). Dwarf Fortress Legends (from memory and a loose check): related events are grouped into
typed, nestable collections; the known weakness is listing children without saying why, hence lead, why and outcome
come first and beats are folded. Crusader Kings events and schemes (from memory): trigger is separate from text, and a
scheme ends with success or failure; so `why` reads state through earlier events as of then, and `outcome` includes
"did not happen". RimWorld's play log (from memory) and the repo's own battle-log grouping: consecutive entries form
one named battle that closes after a quiet period, which is `episode-gap`.

**Migration order** follows exposure (§6 P5). New patterns cover the shapes the pages now tell as bags: a serial thief
and the town's slow answer; a vow broken and found out (with the wronged spouse named); a raid called three times and
turned back, then carried by three; a duel that kept being called; a band founded, fed and abandoned; a guild's slow
deposition; a feud with its grievance; a friendship that broke and was mended; a household that filled; a first of its
kind. Appendix B has worked outcomes.

### 5.7 The telling pack

All new words are content. Changes to `content/rules/telling/` and `crates/content/src/telling.rs`:

- **`sentence` completeness.** Cardinal checks that every non-structural field of a kind's event is named by the
  sentence, or listed in an `unsaid=` allowance beside it; today 156 of 290 kinds fail. `{promise}` renders from the
  commitment's typed `Proposal` (meet, exchange, commission, escort, outing, date, lesson, loan, raid sign-up, duel),
  not as "commitment 42". Facts render per kind ("what Lind could do with a blade", "that Tetsuo keeps their word"),
  not as `name(args)`. Goal and career ids render through the existing English (`outing-purpose-*`, `life-after-*`).
- **Frames and fold rules.** `sentence` gains `frame=` (§5.5), `subject=` (titles), `opens=#true`,
  `folds-into="<kind>"` and `chorus=#true` (§5.2). A kind with neither a fold rule nor a standalone sentence is
  refused. Settings for thresholds and group sizes follow the precedent of `content/rules/text/settings.kdl`.
- **Variants chosen by features, not `id % n`:** a `when=` feature set on a sentence or template (relation, stakes,
  count, first or last, direction, presence, tie strength), as the battle phrasebook does, ranked by specificity with
  a recent-six window and said-once. Counted `many=` forms for chronicle sentences. Death, grief, accusation,
  refusal, and the small wonders get several genuinely different wordings.
- **Short forms.** Where a surface wants a shorter line than the authored sentence, the pack authors a `short`, so
  the report never splits a sentence at a full stop (B9).
- **Motive phrases:** `want-trait-<name>` (default: the trait's own `describe`), `want-memory-<kind>`,
  `want-belief-<fact>`, with `{value}`; `reason-event` and `reason-memory` render the named, linked event or the
  broken promise ("Lind broke a promise on day 12").
- **Feeling vocabulary:** cause phrases per stress cause ("the death of a friend", "being let down", "the dark")
  instead of the heading-case titles that are ungrammatical as objects ("Broke under friend died"); nerve-level and
  relief words reused.
- **`TELLING_FORMAT` bump; `REQUIRED_TEMPLATES` additions; `AGENTS.md` gains the rule** that every new chronicle kind
  ships a frame, a fold rule and a complete sentence.

### 5.8 The report (HTML)

**Redundancy policy** (each rule is a test over a rendered fixture and over the real run; they replace the promise
in `docs/worldlab.md` that every entity in the prose is a link):

- RP1. Inside one card (a paragraph, a tie, a story entry, a table row) a target is linked once; later mentions are
  the same text and styling, inert. Measured effect on R1: 8,611 links (8%) at paragraph scope, 18,579 (17%) at card
  scope, 33% of player-sheet links.
- RP2. When a card's heading links X, the body does not link X (ties, front-page by-lines, "Who" rows).
- RP3. A chip is shown once per section and only when it adds something; a chip whose target is the section's anchor
  (the raid in a death chapter) is hoisted into the header once, with its outcome ("Raid on Illfang the Kobold Lord ·
  boss fell"). Chips per paragraph are at most a third.
- RP4. A chip label is not a substring (normalised) of the sentence it follows or its section header.
- RP5. A tooltip only when it adds information the visible text lacks: none whose body is empty, "Reasons", or equal to
  the label; a why link is a bare glyph that opens inline; term tooltips fire on the first occurrence per card only.
- RP6. A tooltip contains no mention links beyond one level and never a cycle.
- RP7. Sheets that are their own tooltip are not sheets: rule, word, stat and why sheets with only a lede become
  tooltip-only (a click pins the tooltip). Saves about 480 sheets and the matching search noise.
- RP8. More than six rows show three to five and a `<details>` ("and 99 more", the dues list, the Sold list);
  `Ctx::more` returns a `<details>`, not text.
- RP9. A chronicle event told in a life story is not repeated as a chip in Notable events or Relationships of the same
  sheet; chip identity dedupe is per sheet, not per line.
- RP10. A sheet row never restates its lede or another row ("Who" against the lede; "Outside" against the life story).
- RP11. A link is drawn only if the target adds something over the tooltip; otherwise a plain styled name.

**One skeleton for every sheet kind:** a header lede (one sentence that says what this is and the one fact worth
keeping); a highlights row (three to five figures or chips); then sections whose `<summary>` is a lead sentence (a
claim, not a label) with a count, collapsed by default after the first. Per kind: the **player** sheet leads
"Kibaou: #1 frontliner, level 4, alive when floor 1 fell, led the raid that killed Illfang", pulls the lifeline
figures to the top, splits the life story into its chapters with a day gutter, shows Relationships as rows (name
once, role badge, one-sentence arc, chip), turns Knowledge into one sentence plus disclosures ("105 facts, almost all
promises kept; four beliefs were wrong"), and collapses Kit, Character, Standing, Work and Living into one-line
summaries. **Item, monster, boss** lead with a headline sentence above the facts. **Location** leads with its
description and one fact line. **Episode card** (the chapter unit): header with date, title and one chip carrying the
outcome; a cast line with each person linked once; three to five dated full-sentence beats in a day gutter; a
`<details>` for the rest. Notable events' row (`day | line | right-aligned chip`) is the model to reuse. Records and
Gazette get a headline sentence and sub-heads (Deaths, Work, Exploration), the Gazette as a table.

**Fewer, better sheets.** Merge, in order of weight saved (an estimate, to be measured): the 2,318 why sheets become
inline reasons with the digest (679 KB); one sheet per key (about 1.26 MB); the 800 Way-of-life sheets fold into the
player sheet's lifestyle row; the 198 Bands record sheets fold into the 48 band sheets with the ledger collapsed; the
513 Tell sheets fold into their Action sheet; the 438 remaining techniques sit under their weapon family or creature;
gear folds into the item "In a fight" row and the creature sheet; the 119 combatant-kind and 171 body-part sheets fold
into monster sheets or one body-plan table; the 90 of 106 places nobody visited collapse into one "floors not yet
reached" index; the roughly 540 rulebook sheets become one glossary. Estimate: about 2,100 sheets and 25 to 27% off
the file. Hide developer notes and unvisited far-floor catalogue entries.

**Navigation and layout:** a first screen that says where to start (the front page's lead episode and the two or
three threads worth reading), the caveat once and small; the default tab is the current floor, not World; "Records" is
one name; search shows a kind filter and ranks stories and people above why stubs; sheets get a legend for dots,
medals and daggers; a narrow layout at 390 px (collapsible sidebar, no horizontal scroll) and a print stylesheet that
prints chapters and sheets; chip height and tooltip placement (tips must not cover the line above) fixed. Changing
"The page keeps its desktop layout at every width" is a contract change to `docs/worldlab.md` (§9 D4).

### 5.9 Measures

`worldlab prose` is repaired and extended (and its blind spots are listed in §3.3). New or changed measures; each is a
number printed per tab and per surface:

| Measure | Meaning |
|---|---|
| **vague referents** | denylist hits (`something`, `another person's`, `a promise` without terms, `an item`, `a quest`, `a pact`, `a member`, `an officer`, an unnamed guild, `it` after "without"/"found that", `what was theirs`, `a way of life`), each matched to the field that should have filled it |
| **machine tokens** | kebab-case content ids, `name(args)`, `(7)` after a noun, `commitment 42`, `event 42`, `+-`, `.,`, `..`, `, that`, a title-case chip after a colon, signed numbers, "of 100", "per thousand" |
| **quantifier lines** | `carries_count` counts several/many/dozens/hundreds/thousands/once/twice; gate under 25% of life lines |
| **unspoken schema fields** | per kind; gate: every non-structural field is spoken or `unsaid=` |
| **lines per distinct fact** | per thread, life, gazette day and front page; mirrored pairs, same-skeleton adjacent lines, a headline repeated verbatim in by-lines |
| **recall of the notable** | for each person, the events they name in the top 3% by notability with `stakes >= 500` must be told in their life, in a tie or party they are in, or counted in a `Rest` line. Today 0 of 12 weddings |
| **specificity** | at least 80% of told outing, company and tie sentences name a monster, item, room, trap, water or person beyond the subject and place |
| **verdict and beat spread** | no verdict above 60% and no beat template above 40% of told outings, on the real run |
| **felt grounding** | 100% of felt clauses carry an actor-matching event in the window; at least 40% of highlights have one (informational) |
| **truth fixtures** | clock word equals `minute_of_day`; title subject equals the lead event's subject role; "stood over" only when present; "company" only for two or more; "stood beside" only for the living; "It happened N times" equals the member count; mourner counts equal across chapter, Monument and sheet |
| **coverage of the must-tell** | every death, maiming, break with cause, accusation and floor clear is covered by a beat (the battle suite's `covers`) |
| **variety by kind** | distinct template kinds per 100 life lines, not distinct text; a codex vignette told in full to its first finder only |
| **surfaces measured** | every tab; notable lists, Monument, companies, guild histories, why sheets and their Reasons; every Rust frame at counts 0, 1, 2, many; stable across tabs |
| **length** | words per surface; life story mean under 600 characters |

## 6. Phases

Order: P0 first, alone. Then P1 and P2 in parallel (different modules). P3 needs P2's fold and ledger. P4 needs P2.
P5 needs P2 and P4. P6 runs across P3 to P5 as content is written. P7 last. Each phase ends with its exit gate
(§7.2), a reading packet (§7.3), docs updated (§12), a Campaign log entry (§14).

### P0. Stop the bleeding (approved to land first)

Small, independent, each with a failing test first and its own commit. Read-side except P0.0. Do P0.11 first, so that
each fix after it is held by the repaired gate, then P0.0, then the rest in any order. The point of doing
these first: they change what the owner sees on the current page, and the redesign is not built on a false clock or a
wrong title.

- **P0.0 Record the outing's purpose** (approved contract change, §8). `Expedition.purpose: Option<MethodId>` set in
  `begin_expedition` from the leader's current intention; payload only, no decision changes; bump the snapshot and run
  format; add the size note to `docs/architecture.md`. Land it first so every run generated afterwards carries it.
  Regenerate the reference runs once after it.
- **P0.1 Clock and title** (B1, B2): `hour_words` takes `minute_of_day()`; the title subject is the lead event's
  subject role (a dead person for a death; all of them when a thread holds several deaths); order `cast` by role then
  count. Tests: a death at 06:54 and one at 11:06; the R3 two-death raid names both dead; the same story has the same
  title on every tab.
- **P0.2 Counts and grammar** (B3, B5, B6, B19): repeat counts are over all members of the same event, before the
  cut, and the boss-surprise sentence says its `{phase}`; plurals and `grouped()` in every Rust frame (a frame test at
  0, 1, 2 and many); "Level 1" when min equals max; "{n}th" ordinals; `1 meetings`.
- **P0.3 Cap and dedupe** (B7, B10, B4): rosters in `aftermath_said` and the Monument show three names and "N others"
  (the mourner count equals across chapter, Monument and sheet); `expedition_chips`, `work_chips` and
  `person/story.rs` share the chapter's `shown` set; a title uniqueness pass in the assembler (place, then day).
- **P0.4 Stop cutting sentences** (B9): `said()` never splits inside quotation marks or a `{moment}` expansion; the
  baker's answer, the accusation and the death sentence's full text reach the page.
- **P0.5 The outing verdicts** (§3.5; `verdicts.rs`, `outings.rs`, `outings.kdl`): `found` is chest, find, room, key
  (never "reached"); `hurt` is harm per head over the smaller of twice the ground's median and a fraction of the HP
  pool, and is not disabled by a zero median; `Beat::Found` carries its event and the template names it ("opened the
  watch post strongbox"); if there is no event there is no "something"; a good day that was good only on takings says
  the takings; purpose is the method's own `says` from the recorded `purpose` (older runs: the intention-change
  fallback, labelled); a rout is told from the log, not `Beat::Nothing`; "with no one but X" becomes "alone". A test
  over a *real* run asserts no verdict above 60% and every `Found` has an event.
- **P0.6 Companies, ties, lives** (§3.5): a company's end is told only for a death, a recorded quarrel or "still
  together", never from the routine `party-left`; `Bond::{Wed, Intimate, DateKept, Steadied}` added and
  `Tie.met` skips `commitment-kept/refused`, `conversation`, `fact-learned`; `Misled` becomes "found out something
  was wrong"; marriage and any own event with `stakes >= 700` is mandatory in `biography::candidates`; print the
  `{pastime}` on "Waited ... who never came" and the quest on "Took an errand".
- **P0.7 Say the WHAT the event already holds** (§3.3): first wave, by exposure: `stole` and `caught-stealing` (victim,
  amount, thing), `accused` (the deed), `commitment-broken` and `-refused` (the terms, from the proposal),
  `fact-sold`, `buy`, `sell`, `chest-opened`, `loot-after-death`, `last-attack`, `intention-change` (method `says`),
  goal and career ids, `fidelity-breached` (whose vow), `item-transferred` (direction), guild events (`other`),
  `boss-attempt` (the odds), `near-death`, `upgrade` (guard and weapon name), `fortune` and `moment-found`
  punctuation, `kind-of-fact` names. `lasting-injury` gets a read-side stopgap (the nearest earlier duel or fight of
  the same actor within the hour) until a cause is recorded.
- **P0.8 Say fewer false things** (B11 to B17): fix `died-soon-after-a-level`; `boss-cleared` and the boss-clear life
  line condition on being alive; `grief` variant chosen by presence and tie, not `id % 2`; `fight-comeback` stops
  claiming nerve; a death is not a departure; `run-ended` is never a headline; the gazette town-strip and `upgrade`
  guard; "after the opening days" becomes "Nobody died for 26 days. Then Lind did."
- **P0.9 Sheet text** (B18 to B21): raw `fact_words` replaced by the readable formatter in band logs and fact sheets
  (`Trap set of 0` named from its kind); developer notes hidden; Way-of-life ledes grammatical and titled with the
  owner; cooking records say nothing when every dish is the lowest grade; gear placeholder titles resolved from the
  recorded name; number formatting everywhere; band names disambiguated read-side ("Kibaou's First Light", "the
  second First Light") until names are unique; the self-addressed promise located and suppressed or phrased.
- **P0.10 Stop answering the wrong question** (§3.6): a why sheet shows reasons only for `decided-by` kinds; for any
  other kind it shows the cause chain and says nothing of motive; the unscored notice is on the sheet that is partial,
  once, not three times on the page; no tooltip is the word "Reasons"; the crime ledger rows get a why link.
- **P0.11 Repair the gate.** `worldlab prose` runs on every tab and every surface, counts quantity words, adds the
  vague-referent and machine-token lints and the truth fixtures of §5.9, renders Rust frames at counts 0 to many, and
  reports lines per distinct fact. Land it *first in P0* so each fix above is held by it.
- **P0.12 Storylets with the clauses they already have** (content only, no engine change; judged with
  `worldlab stories` and `why-not`): bind `victim` in `thief-seen` and add a `told` for the victim; join with
  `directly-because` where a cause exists instead of `within`; give `reconciliation-after-confession`,
  `affair-learned` and `friend-who-broke-faith` a `many` form and a cooldown; write the joins that use only what is
  recorded (`wedding.bond` = `fidelity-breached.bond`, in both orientations; `raid-formed` then `raid-left`;
  `boss-attempt` then `boss-cleared` with the `death`); retire or re-aim what cannot match (`intimacy-then-vow` is
  written backwards; `the-leader-who-pushed-on` starts from an event that does not exist; the `boss-door` table in
  `broke-at-the-door` is every boss-kind place); gate `a-name-earned-and-lost` to level 2 or a week; order
  "Meanwhile" by score instead of (chapter, index) so the nerve chapter stops starving; let a `history` line narrate a
  stage through a bound event variable.

**Exit gate:** re-render R1 and R3 (no simulation is needed for P0.1 to P0.12; P0.0 needs one regeneration); every
Appendix A row marked P0 is gone; the repaired `prose` passes on every tab; the reading packet shows the same ten
spots before and after.

### P1. The redundancy policy and the sheet skeleton (parallel with P2)

RP1 to RP11 of §5.8 as tests (D4); the shared sheet skeleton; one body per sheet key with the as-of rule; why, rule, word and
stat sheets become tooltip-only; all engine-reference sheets folded under their parents (D7); the floor guide kept; the player sheet
rebuilt (§5.8); narrow layout and print; navigation and search; page-weight work. Update the tests that assert "every
entity is a link" (`repeated_mentions_share_one_link_and_one_sheet...`,
`entities_render_as_links_whose_sheets_and_tooltips_live_once_in_the_library`, and the tie, knowledge and why tests in
`report/tests*.rs`, plus the JS search tests).

**Exit gate:** links repeated within a card under 5%; no chip repeated in a section; no tooltip "Reasons"; no
tooltip cycle; page 8.5 MB or less and 2,500 sheets or fewer; no horizontal scroll at 390 px; the reading packet's
screenshots.

### P2. Episodes (read-side)

`analysis::episodes` (§5.2), the fold, the told-once ledger, titles by turning point, the one death teller (§5.3)
used by chapter, Monument, Records and sheet, storylet absorption (`Story` beats) for the existing 67 patterns, the
front page and people as by-lines of episodes, the gazette from episodes, the Records chapter derived from the
single most notable fact (not a template that is identical in every run), "Meanwhile" grouped by storylet. Decide the
cause-edge gaps (C9: `death` records its fight or attempt, the aftermath kinds become `caused`; C10: `wake-kept`
volume) as read-side first (same-actor-same-minute scene rule, aftermath window) and sim-side only on the owner's
word (§8).

**Exit gate:** ≤10% of chapter lines share a (chapter, day) with an earlier line (from 54%); a death is told in at
most one episode, one Monument row and one counted mention elsewhere (from about 25 lines in 7 places); titles
unique within a tab and equal across tabs; every must-tell event covered by a beat; "A, B and N others" for every
roster over three.

### P3. Highlights

`analysis::highlights` (§5.4) for outings, then notable expeditions, then companies, then ties, then lives
(`biography::select`), with `Felt`. The calibration constants land in `calibration.rs`. Weddings and every other
own event with `stakes >= 700` reach lives and ties.

**Exit gate:** recall of the notable 12 of 12 weddings told in a life or counted in a `Rest` line (R3: 33 of 33);
specificity ≥ 80%; no verdict above 60%; life story mean under 600 characters and no life padded to reach a length;
felt grounding 100%; the retell test (§7.3) passes.

### P4. Motive and why

`analysis::motive` and the telling frames (§5.5) for all kinds. Build, from recorded data now: accusation (belief,
cause, threshold), refusal (memories for and against), caught-stealing, group left (typed reason), career change
(the careers it chose between, from `Decision.careers`), raid called, quest taken, buy, upgrade, grief (the cause
event and the tie), eviction and rent (events), and every `befell`/`settled` kind. The `acted` kinds (theft, duel
challenge, affair and the rest) need a recorded field, and the owner has approved it (D1): land **C6** (resolver-derived
evidence on acts) first, then **C5** (non-decisions stop inheriting the actor's plan), each as its own change with a
three-seed `worldlab batch` and `compare`, regenerating the reference runs after each. A broken promise's keep versus
alternative is built analysis-only (C7); grief's edge to the death waits on C9. Trace at export for displayed `chose`
and `answered` events only, by default, with a hard error at the cap (C17). Every row of every list links to its
digest. Correct `docs/agents.md` §12 and `docs/worldlab.md`.

**Exit gate:** why sheets that explain an event by an unrelated plan: 0 (from 69.4%); every `chose`/`answered` event
shown on the page has a digest that names a specific reason; every list row has a why link; the Appendix B theft reads
as written for the `acted` frame once C6 lands.

**After the gate, the C8 experiment (D2):** a scored theft-target choice (resentment, believed purse, how little they
would notice, who is alone) with its terms recorded, as a separate change judged with `worldlab batch` over three
seeds and `compare` against the batch before it. Report the deltas in crime, karma and Registry numbers and in the
victim distribution (today 18 of 38 traced thefts fall on IDs 0 to 4). Adopt the scored choice if no gate regresses.
A rate limit on a daily compulsion is reported as a world finding and is not adopted without the owner's word.

### P5. Storylets as episode templates

Extend `a2-story` and Cardinal (§5.6), in four steps that each leave the 67 existing storylets compiling and each be
judged on both reference runs: (1) text slots and tokens (`title`, `lead`, `dek`, `beat`, `why`, `outcome`, `feel`,
`form`, `family`, `stakes`) on the current matcher, the card, the one ranked list with tiers, `worldlab stories --cut`,
and the lints that need no new matching; (2) roles, optional setup stages, `many` folds, `identity` and `episode-gap`;
(3) after-core stages with `horizon` and the `lapsed`/`open` outcomes, as-of the tab; (4) `bind-pair` and `member()`.
Migrate the existing 67 by exposure; write the new shapes (the theft, the vow, the call that held, and the shapes
listed in §5.6); fold the guild-bookkeeping storylets into habits or per-guild-per-week episodes; add the
cause-reading storylets `STORY.md` §8 names (a career or trait turn, a death after acting on something untrue).
Judge each storylet by the worlds it matches in and the lives it touches (`worldlab batch` reports both), never by a
count it should reach.

**Exit gate:** every storylet with an episode has a fixture with a near miss, golden words and a `miss-why`; no
storylet touches more than a tenth of lives; motive lines built from ambient reasons: 0; the share of matches and told
lines that reach some surface (with `--cut` reasons) is reported and no card is `open` past its horizon; every theft,
vow, march and duel episode in R1 and R3 reads as one scene with a title, a lead and a why or an honest gap.

### P6. Voice and corpus (runs across P3 to P5)

Feature-conditioned variants, counted forms, `short` forms, the feeling vocabulary, cause phrases, several genuinely
different wordings for death, grief, accusation, refusal and the small wonders; contrast and callback (a recorded
fact set against another: "the largest purse in the world belonged to the posted thief"; "had gone through the door
beside Kibaou, whom he counted a friend", with the citation verified in a test, as the battle dossier does); the
page premise line from the single most notable fact ("Nobody died for twenty-six days. Then Lind did."). Land unique
band names in a world (C11, D6) here, and drop the read-side disambiguation of P0.9 when it does.

**Exit gate:** the owner's reading (§7.3) of ten lives, five deaths, five episodes and the front page.

### P7. Final verification

`make ci`; both reference runs and a third fresh seed re-rendered; the final reading packet and before/after screenshots
committed; every §12 doc true; the Campaign log's final report (§0.6).

## 7. Acceptance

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

### 7.3 Reading packets and the owner's read

The old campaign's reading packets were deleted. Keep them. At the end of every phase, write a packet under
`docs/story-reading/<phase>/` (committed; the one place run output is allowed in the repo): for ten random lives
(five of them in the bottom half by length), five deaths, five episodes or chapters, five outings or companies, and
the front page, the *same items before and after*, as plain text and a screenshot each. For every item answer six
questions in one line each: *What happened, in one sentence? What was the named thing? Is there a felt moment, and
what recorded event is behind it? Why did they do it, if a person did? What would you cut? What did you expect and not
find?* **The retell test**: a reader writes one sentence per item; at least 8 of 10 name something concrete.
**The owner's read** is the last gate of P3, P4 and P6: the owner reads the packet and says in the Campaign log
whether they would keep reading. A "no" re-opens the phase.

## 8. Contract changes to surface

AGENTS.md: surface changes to APIs, types, schemas, invariants and transaction boundaries, and update code, tests and
docs together. Status is the owner's decision of 2026-10-09 (§9, §13); this document makes none of the changes itself.

| ID | Change | Class | Status | Why it is needed | Cost and side effects |
|---|---|---|---|---|---|
| C1 | `Expedition.purpose: Option<MethodId>`, set in `begin_expedition` from the leader's current intention | sim record, payload only | **approved** | method-level purpose; removes the two-day intention heuristic and the goal-level phrase | a few bytes per kept outing; snapshot and run format bump; `docs/architecture.md` size note |
| C2 | `TELLING_FORMAT` bump; `REQUIRED_TEMPLATES` additions; `frame=`, `subject=`, `opens=`, `folds-into=`, `chorus=`, `unsaid=`, `short`, `when=` on telling sentences and templates | telling pack | follows from the approved plan | §5.7 | no world fingerprint change |
| C3 | `a2-story` / Cardinal: the episode clauses of §5.6 (`form`, `role`, `identity`, `episode-gap`, stage `phase`/`optional`/`many`/`horizon`, `bind-pair`, `title`/`lead`/`dek`/`beat`/`why`/`outcome`/`feel`, the new fixture clauses); `STORY_FORMAT` bump; `STORY.md` rule 4 and §3.3 gain one sentence for after-core as-of attachment; `story-log.bin` carries rosters and fold counts | story pack | follows from the approved plan | §5.6 | story pack only; a story overlay still leaves the world fingerprint alone. A schema flag that marks a kind as recording its own reasons (needed so the compiler can tell them from ambient ones) would change the world fingerprint; see C6 |
| C4 | `AGENTS.md`: "every new chronicle kind ships a sentence, a significance, a schema, **a frame and a fold rule**" | project rule | follows from the approved plan | §5.5, §5.7 | |
| C5 | Kinds that do not declare `decided-by` stop inheriting the actor's intention reasons (`receipt.rs:154`); they record explicit evidence only | sim semantics | **approved** (D1; lands after C6) | the root cause of the wrong why (69%). A read-side filter (P0.10) hides it; this removes it | about 124,000 events in R1 lose terms; every world hash and the chronicle encoding change (`SAVE_FORMAT`/`PACK_FORMAT` bump); notability's reversal bonus and biography lines that read reasons change; decisions are unaffected (reasons are write-only); show with the usual batch comparison. `docs/agents.md` §12 is wrong either way |
| C6 | Resolver-derived evidence on acts, in the style of `violence_evidence`: `stole`/`robbed` record `Trait(light-fingered or evil)`; a duel challenge `Trait(vain)` + `Memory(rival)`; `fidelity-breached` the traits for and against and the spouse tie; `group-joined`, `household-formed`, `friend-added`, `book-*`, `confided` what drew them; `career-change` the from-career. Existing `ReasonRef` variants only | sim record | **approved** (D1; lands first) | the digest for every `acted` frame (theft, affair, duel) | no protocol change; no behaviour change; world hash changes |
| C7 | `commitment-broken` records the obligation's keep and alternative scores | sim record | **approved as analysis-only** (D1); recording the scores in the sim stays open | keep-versus-alternative for the broken promise | prefer building it analysis-only from the kept `ObligationScore` |
| C8 | Scored theft-target selection (resentment, believed purse, how little they would notice, who is alone) with its terms recorded; consider a rate limit on a daily compulsion | sim behaviour | **approved as a separate experiment** after P4 (D2) | today the victim is the lowest ID present who is not a friend; "why Argo" has no answer | a behaviour change: judge with `worldlab batch` over three seeds and `compare`; may move crime, karma and Registry numbers |
| C9 | Cause edges that are absent: `death` cites its fight or attempt; `grief`, `home-inherited`, `heir-named`, `wake-kept`, `affair-discovered`, `fidelity-breached` become `caused` and cite what they follow; `commitment-broken`/`-kept` cite their proposal; `goal-adopted` cites the career change that gave it; `raid-left` cites its muster rather than a goal adoption; `lasting-injury` and `bleeding-stopped` gain a cause or opponent | chronicle schema | **open**: P2 builds read-side first and reports whether the heuristics hold | the cause graph's spine; removes three-day heuristics | schema change changes the world fingerprint |
| C10 | `wake-kept` volume (1,042 events for one death): one event per (mourner, dead, night) or a counted record | sim rule | **open**: decided with C9 after P2 | noise in rarity counts and storage | changes the wake verb |
| C11 | Unique band names in a world | sim/content | **approved** (D6; read-side disambiguation in P0 meanwhile) | 48 bands share 12 names (R3: 85 bands, 12 names) | changes hashes |
| C12 | An optional per-act `because` on `Turn` for external controllers | protocol | **deferred**; not needed for the digest | an external player's stated motive as a recorded input | `PROTOCOL_VERSION` bump; "one verb, one definition" applies |
| C13 | `Tally.top_drop` / `Logged::Fight.loot`, `Expedition.pool` | sim record | **optional**, only if highlights need them after P3 | "what they got" on ordinary hunts; harm as a share of strength | `pool` can be derived from level |
| C14 | Duels record a stake or grievance; an affair records whether and how the wronged spouse hears | sim record | **deferred**, a world finding | "over nothing the record names"; the husband never appears | |
| C15 | `docs/worldlab.md`: "Every entity in the prose is a link" becomes "linked on first mention in a card"; "The page keeps its desktop layout at every width" changes | docs contract | **approved** (D4) | RP1, RP5, RP11; the 390 px layout | |
| C16 | `docs/agents.md` §12 and `docs/worldlab.md` corrected: which kinds carry reasons; `keep-decisions` cost; the unscored notice | docs | follows from the approved plan | code and docs disagree | |
| C17 | A world's `keep-decisions` default at export for the displayed `chose`/`answered` events, hard error at the cap, `--no-decisions` to skip | tooling | **approved** (D8) | the digest's alternatives | a third to half of the run's wall time on 8 cores |

## 9. Decisions taken

The owner accepted every recommendation below on 2026-10-09. Each is a decision, not a suggestion; §13 records them.

- **D1. C5, C6, C7 (reasons recorded only for what is a decision; explicit evidence on acts; promise scores).** Yes.
  Land C6 before C5. C7 is built analysis-only first. Without them, "why did they rob Argo" can say "no reason is
  recorded" honestly (P0.10) but cannot say "because they are light-fingered and Argo was the only one there".
- **D2. C8 (scored theft target; a rate limit on a daily compulsion).** A separate experiment after P4, judged with
  `worldlab batch` over three seeds and `compare`. Today the chosen victim is a quirk of ID order. Whether a thief who
  lifts once a day for 30 days is the intended story or a missing rate limit is a world question: the experiment
  reports it and a rate limit is not adopted without the owner's word.
- **D3. One reckoning.** Build one `Reckoning` from the final world and slice it by stretch, with titles stable by
  subject, instead of one reckoning per tab.
- **D4. Link once per card; a narrow layout** (C15). `docs/worldlab.md` no longer promises that every entity in the
  prose is a link or that the page keeps its desktop layout at every width.
- **D5. The in-game journal (`world.journal`, in `a2-sim`) does not group, for now.** The fold core stays written over
  `Ev` so a later move below sim is a file move.
- **D6. Unique band names** (C11). The read-side disambiguation is a stopgap until then.
- **D7. Fold all engine-reference sheets** (technique, gear, creature, part, status, stat, wound, rule, gauge, channel,
  word, lore: 2,529 sheets) under their parents.
- **D8. Trace at export by default** (C17), for displayed `chose`/`answered` events only.
- **D9. The numbers in §5.2 budgets and §7.2 targets** are starting values, tuned by reading.
- **D10. Reading packets live in the repo** (§7.3).

Still open: C9 and C10 (decided after P2 shows whether the read-side heuristics hold), and the deferred C12 to C14.

## 10. Risks

- **Patterns become a checklist** (`STORY.md` §7). A storylet's match count is never a target; a pattern that matches
  nowhere is a finding about the pattern or a missing cause.
- **Highlights invent.** Feelings and motives are the temptation. Guard rails in §5.4 and §5.5; a test that every felt
  clause and every motive sentence cites a recorded event; silence is the default.
- **Folding hides.** A group sentence is not an individual event (`VISION.md` 13): it carries its count and a roster
  disclosure, and the must-tell kinds can never be absent from every beat (A27).
- **Cause coverage is uneven** (grouping, motive, and the battle chorus all depend on it). The fold keys on (kind,
  moment or place, target) as a fallback, as battle does when there is no cause; report the cause share per kind.
- **Volume.** R1 has 620,031 events; 76% sit in same-kind same-day runs of three or more. The fold is one pass with
  per-kind tables and nothing per pair of events; measure it against the report budget in `docs/PERF.md`.
- **The gate game again.** Any new measure will have a loophole. Hence the owner's read and the retell test as gates,
  and the rule that a measure is added with its near-miss fixtures.
- **A sim change moves worlds.** C5 to C11 change hashes and saved-run compatibility. Land each as its own change
  with a three-seed `compare`; keep the baseline binary to re-render "before".
- **Test churn.** About ten report tests and the JS search tests move with P1 (§5.8); update them in the same change
  and say so.
- **Wording debt.** The pack grows by hundreds of sentences. Author by exposure; every kind on the front page first;
  have Cardinal refuse the incomplete.

## 11. What this does not do

- It does not tune the simulation to produce stories. World findings in §3.10 are handed on.
- It does not let any model write the history (`VISION.md` 10): templates and recognition only.
- It does not add a director, an in-game journal, or any surface for the human player; the grouping core is built so a
  later one can reuse it.
- It does not build forward recognition (live threads) or the incremental story runtime (`STORY.md` §8).
- It does not build floors, content or mechanics. New chronicle kinds are added only where a sentence cannot be
  complete without one.

## 12. Docs to update, in the same change as the code

`docs/STORY.md` (§6.3 rules 3, 4, 6, 8; §6.4 the tellers; §8 open items; the storylet notation in §4 and §5);
`docs/STORYLETS.md` (the episode layer); `docs/worldlab.md` (the report, `prose`, link and layout rules, history and
`keep-decisions`); `docs/agents.md` §12 (reasons); `docs/architecture.md` (size notes: `Expedition.purpose`, any new
retained state; the telling and story pack formats); `AGENTS.md` (the new-chronicle-kind rule, the layout block only if
a crate is added); `docs/PERF.md` (report budget); `docs/DECISIONS.md` (an entry per direction change); `docs/ROADMAP.md`
(list this campaign under "In flight" when it starts).

## 13. Decision log

One entry per decision: date, the question, the choice, why, what it costs. Append; do not edit earlier entries.

- 2026-10-09, owner: the small fixes (P0) land before the redesign.
- 2026-10-09, owner: `Expedition.purpose` (C1) is approved and lands first in P0.
- 2026-10-09, owner: D1 to D10 of §9 accepted as recommended. C6 then C5 (acts record their own reasons; non-decisions
  stop inheriting the plan), C7 analysis-only first, C8 a separate experiment after P4, one reckoning for the final
  world (D3), link once per card and a narrow layout (D4), the journal does not group yet (D5), unique band names (D6),
  engine-reference sheets folded under their parents (D7), trace at export by default (D8), starting numbers
  accepted (D9), reading packets in the repo (D10). Cost: C5 to C6 and C11 change world hashes and the chronicle
  encoding, so every saved run before them stops loading and the reference runs are regenerated once after each.

- 2026-10-09, owner ("go with your recs on all decisions"): (1) A10 prevails over the two older gates. Every wedding is
  told in the lives of its people; the gates "commonest life line" and "no storylet in more than a tenth of lives"
  are measured after masking names and numbers and exempt lines and storylets that tell a mandatory stakes event
  (a wedding, a death), which every world has some of; the wedding line itself must carry the spouse and the day so
  that it is a different sentence for each couple (P3 owns the retuned gates). (2) `NARRATION_FORMAT` 16 is accepted;
  the reference runs are regenerated after the sim lane lands. (3) Lanes stay on Sonnet; difficult phases get a
  second review pass instead of a bigger model. (4) The `a2-release` engine-identity test failure belongs to the
  owner's release work and is not chased here. (5) C9 and C10 are decided by what P2 reports (read-side heuristics
  first; a sim-side record only for an edge the heuristics miss more than 10% of the time).

## 14. Campaign log

### Checkpoint 1: P0 lanes merged (2026-10-09, integrator)

Landed on `main` (merged lane by lane; later rebased by the owner onto their pulled release work, reconciled at
`614e3076`): P0.0 `Expedition.purpose` (SAVE_FORMAT 60, RUN_FORMAT 18); P0.11 the repaired `worldlab prose` (per tab and
surface, `--json`, `--dump`); P0.1 to P0.4 threads (clock, titles by role tokens in `thread-title-<kind>`, counts,
rosters, chips once per section, no cut quotations); P0.5 and P0.6 outings, companies, ties and lives (weddings
mandatory in lives; `Ended::Quarrel`; `Bond::{Wed,Intimate,DateKept,Steadied}`); P0.7 the what of the first wave of
kinds plus Cardinal's sentence-completeness check (`unsaid=`, `pending.kdl` burn-down list of 128 kinds,
`a2-cardinal telling-gaps`); P0.8 and P0.12 false sentences and storylets (see the L3 notes in git history);
P0.9 and P0.10 sheet text and why sheets (reasons only for `decided-by` kinds). Also a fight-roster fix (a reserve
never called in has no card). Shared token grammar now lives in `a2_content::telling` (`token_names`, `EVENT_WORDS`)
and is used by Cardinal and by release validation.

Not delivered from P0, carried forward: biography boss-clear line needs an alive-at check (`biography.rs`);
"Meanwhile" still fills in chapter order; the grief variant is chosen by presence only, not tie strength;
`boss-attempt` names no odds (not in the event); ungrouped col figures in `analysis/fields.rs`; plural bugs in
`board.rs:48` and two fare telling files; gazette "Rambler faded to level 0" lines; 128 kinds in `pending.kdl`.
Open question for the owner: A10 (every wedding told) conflicts with the old gates "commonest life line <= x%" and
"no storylet in more than a tenth of lives": 32 of 100 people married in r1 and all say "Married X".
Known test fallout: `a2-release` `declared_template_alias_records_target_bytes_and_rejects_retargeting` fails with a
workspace-prefix error in `tools/engine_identity.rs` (comes with the pulled release work, not this campaign).
The notability test for a death's stakes now follows rarity (the 12-day run has more deaths than the rarity limit).

Wave 2 running: P2 (episodes), P1A (redundancy policy and sheet machinery), SIM-A (C6, C5, C11), and BT (battle
narration) from wave 0.

Arbiter's read of real kept fights in `runs/ref16/r3` (21 fight sheets, program after the BT merge), for BT2: 12 of
21 sheets say 'X was down to one head and two eyes, with one head and two eyes in working order' (also 'the kobold
sentinel ... with no heads and no eyes in working order') for ordinary bodies where nothing was lost: the anatomy
telling must fire only for a creature that really lost or regained a head or eye (or sight), never to state a normal
body; 232 'took N pierce damage between blows' lines survive across those 21 fights (the folding BT measured on
scenarios does not reach the real ones: find why, e.g. damage over time from venom or bleeding); the roster table is a
wall ('cut on the right hand by Storm Hornet 2 of 3 x2 ...', 'wasp venom by Storm Hornet 2 of 3 x27'): fold repeats
into counts per source, and name individual monsters ('the second hornet') the way the prose does.

### Work queue (integrator's standing order, updated at every checkpoint)

Standing order (owner, 2026-10-09): do not stop improving until the owner stops the campaign; when the written plan is
finished, run further read-and-improve rounds (reader lane, then fixes) instead of declaring done.
Autonomy granted by the owner on 2026-10-09: keep improving beyond the written scope where it serves the brief
(delightful, curated, grouped, truthful tellings; battle logs terse and varied), never push, never rewrite shared
history, commit on `main` only after the merged tree compiles and its focused tests pass.

1. Merge in flight: BT (resolving `main` into its branch), P2, P1A, SIM-A. After SIM-A and BT land: regenerate
   `runs/ref/{r1,r3,r5}` with the new program (`worldlab world --profile exercise --seed N --day-cap D --players P
   --content content -o runs/ref/rN`, relative paths from the repo root) and keep the old program for "before".
2. After P1A: lane P1B (sheet skeleton per kind, player sheet, navigation, search, narrow layout, print).
3. After P2 and SIM-A: P3 highlights, P4 motive (needs C6 and C5), then P5 storylets as episode templates, P6 voice
   and corpus, P7 final verification (`make ci`). Retune the two life gates per the 2026-10-09 decision in P3.
4. After each phase: an independent reader lane (fresh agent, no knowledge of the diff) reads the rendered page as
   the owner would, answers the six questions of §7.3 on the same items before and after, and lists what still
   reads flat or false; its findings feed the next lane's brief. Packets go under `docs/story-reading/<phase>/`.
5. Carry-forward from P0 (see Checkpoint 1) and the `pending.kdl` burn-down list (128 kinds) are filler for idle lanes.
7. Taste backlog (arbiter's read of r1 at checkpoint 1; see `docs/STORY-STYLE.md`; assign after P2 merges, since
   several sit in P2's files): gazette 'Klein found that a day without it had become a day to be got through' ('it'
   = drink; name it) and 'came to an end after 0 lessons'; 'a raid of 1' (a raid of one is 'X alone'); notable
   expedition rows say the boss fell twice ('the lord of the floor was brought down: out on the raid against
   Illfang'); small wonders print '<Name>'s The baker whistles back' (possessive on a title) and a blank 'Day 1 |'
   before each; Monument rows end with a redundant 'died day 15' tag and 'mourned them' for one person;
   'accused ... saying what X did: took another person's goods' (name victim and thing from the cause event);
   wedding lines ('accepting a shared marriage agreement'); the heir/bunk line ('what was theirs ... first call on
   the bed'); chips with no names ('Raid battle · Victory' x3); the identical Overview paragraph.

8. Reader 1's ranked defects (`docs/story-reading/reader-1.md`, r3; 45 items: 9 keep reading, 23 skim, 13 stop) are the
   acceptance list of the next wave, by owner: P2B (running): 2, 3 (tautological Why), 4, 5, 7, 14, 17, 22, 23, 24 and
   the spouse on the death page; BT2 (running): 10, 11, 12; P4 (running): 1, 3, 6 (name the charge), 8 (callbacks).
   Queued, in this order as slots free: L2C telling sentences: 2 (boss-fall line wording), 6, 9 ('it took them' for a
   death and a graze), 13 ('worth the walk' finds unnamed; link the Small Wonders text), 15 (HP 'cost' and 'turned
   back'), 16 (floor-boss naming and day contradictions), 25 (households 'what was theirs', 'moved out while others
   stayed', gazette 'An evening in.'); P3L2 lives and ties: 8 (lead a life with its marriage, widowhood or death), 18
   (ties name the deed; 371 'broke faith with' lines), 19 (cut the 'Besides these, they were let down 17 times' tail
   in every life), 20, 21, 22; P1B sheet skeleton, player sheet, navigation, narrow layout and print, no why link on
   an empty why, death-sheet junk ('The fight | Kept blow by blow:'); SIM-C sim records the reader found missing:
   the party of one (#14), a field boss versus a floor boss in names and days (#16), the act's object in ties.
   Reader 2 runs after this wave on a fresh run and must compare against reader-1.md's counts.

9. Owner requests of 2026-10-10: (a) docs cleanup, quality/concision/accuracy/dedupe (lanes Docs A to E running: evidence and
   records; floors and floor1.md; simulation design references; architecture/contracts/indexes; battle docs). Deferred until the
   code wave lands because code lanes still edit them: docs/worldlab.md (170 KB), STORY.md, STORYLETS.md, STORY-STYLE.md, and this
   campaign document (condense to a short record with the decisions that still bind once the campaign is stopped by the owner;
   the work queue and checkpoints can move to docs/story-reading/ or be cut). Docs F does those. (b) A dev-loop lane
   ('PERF-DEV'): a fast core test subset for lanes (full set only after merge), a one-command regenerate-refs script, split of
   the slowest worldlab/cardinal/sim tests, shared build cache, shared token and required-template lists that do not conflict
   (one name per line is done); start when fewer than 6 agents are running.

10. Owner instruction of 2026-10-10: once the current wave is integrated, the integrator itself gets the failing tests passing:
   `a2-release` `declared_template_alias_records_target_bytes_and_rejects_retargeting` (workspace-prefix error in
   `tools/engine_identity.rs`), the worldlab bin test `a_floors_fall_is_stored_at_its_exact_minute_and_checked_when_the_run_is_loaded`
   (error text after the integrity changes), battlelab `every_crate_appears_in_both_layout_blocks` (Docs D fixes the blocks) and the
   battlelab `morale-cascade` fast-check suite (54.7% rout after the leader is removed: decide whether the check or the world is
   wrong, and report; do not tune the sim to pass).
11. Owner instructions of 2026-10-10 (standing, they bind every lane):
   (a) **No new lanes until the perf lanes (PERF, PERF-DEV) have finished and settled.**
   (b) **Inline per-blow HP damage in battle prose is restored** (done on main: `dealt` phrase " for N slash damage", no gate in
   `Hole::Damage`); the earlier rule that figures live only in the ledger/pills is withdrawn. Pills may repeat it.
   (c) **No dropdowns in the report, as a rule.** Not for character sheets, not anywhere: no `<details>`/`<summary>`, no
   click-to-expand sections. The reason is that a collapsed section looks compact and hides bloat; with everything visible, the
   places that need better summarising show. A reference page measured 4,900 to 7,900 `<details>` elements (r1 9 MB, r3/r5
   16 MB). Running lanes are told not to add any. A **NO-DROP lane** (after the perf lanes settle) removes every existing one
   (`<details>` in 13 templates and in `crates/battle-text` step ledgers), restores the compact all-at-once sheet layout the owner
   liked before, and then trims what the exposed content shows by summarising (not by hiding): measure page size and sheet
   length before and after, and add a test that fails if the report emits a `<details>` element.
12. **Owner instruction of 2026-10-10, supersedes the standing order to keep improving without end (item 1):** when the original
   plan is done, stop. No further ideas, no own-initiative lanes, no extra reader/fix rounds after it. "Done" is: the phases
   P0 to P7 of this document, plus the owner's own requests (items 9 to 11: docs cleanup, dev-loop lane, failing tests, inline
   damage, no dropdowns). The remaining work is therefore: merge the running lanes; P1C, SIM-D and BT3 as the plan's own
   items; the NO-DROP lane; Reader 3 as the plan's acceptance read; Docs F; the P7 audit. Items from the taste backlog and
   the integrator's own initiatives that are not in the plan are dropped, not queued.
13. Owner requests of 2026-10-10, outside the storytelling plan, decided with the owner: (a) **drop tokio from the dependency tree**:
   `postgres`/`tokio-postgres` are the only users and tokio-postgres needs tokio even without its runtime feature, so the
   driver is replaced by a small synchronous client over `postgres-protocol` (sans-io, no tokio) and a std `TcpStream`,
   for the queries `a2-server` runs; no async runtime enters the tree. (b) **drop schemars**: delete the generated schemas
   (`calibration/profile.schema.json`, the card schemas), keep validation in Rust, update docs and checkers. Both touch
   `a2-base`, so they change the engine identity; run as a **DEPS lane** after the perf lanes settle and the plan's lanes
   have merged. No new dependency is added except `postgres-protocol` (owner-approved by choosing this option).
   **Re-prioritised by the owner the same day: schemars first, then tokio, then the rest of the queue.** Both lanes (DEPS-1 schemars,
   DEPS-2 the Postgres client) were launched at once, ahead of the hold on new lanes, which the owner thereby lifted for them.
14. Owner decisions of 2026-10-10 ("take your recommendations for all decisions"): P1C, SIM-D and BT3 are part of the plan and run before
   the audit, with one fix pass after Reader 3 for plan gates it shows still failing (no further rounds); the fight-log
   "The floor's lord was dead" lines in `content/floors/1/boss.kdl` are reworded and the world fingerprint is allowed to move (it moves
   anyway with the dependency work); the `death-sections` gate on floor 2 is met by rewording the "More: The death of X" link text,
   not by merging the death chapter into the story chapter. Order after PERF-DEV settles: refs, Reader 3 and NO-DROP, P1C, SIM-D and
   BT3 (wave 5, at most five code lanes at once), the fix pass, Docs F, the P7 audit.

6. Own initiatives, to start when lanes are free: battle sheets in the world report judged on real fights; the same
   fold-and-group treatment for the in-run `worldlab history` Monument and Gazette; the wording of sentences that
   Cardinal now checks but that still read stiffly ("broke their word to X on a place in a party").

### Checkpoint 2: battle narration merged (2026-10-10, integrator)

BT merged (NARRATION_FORMAT 16; `battlelab measure`; the `narration-reads-well` suite). Lines per fight: boss-floor1
138 to 53, 3v3 wolves 82 to 43, ambush 73 to 21, duel 29 to 14; gauge-only, unresolved-pronoun, restated-sentence,
grammar and headline findings 0 on the ten standard scenarios. Reference runs for the merged program are in
`runs/ref16/{r1,r3,r5}` (the older `runs/ref` stays for lanes that have not merged yet). Known failing tests on main
at this point, none from the campaign's own areas: `a2-release` `declared_template_alias_...` (workspace-prefix path),
battlelab `every_crate_appears_in_both_layout_blocks` (AGENTS.md lacks `crates/release`), battlelab
`morale-cascade` suite (54.7% of fights rout after the leader is removed; a balance finding), and the worldlab test
`a_work_is_told_in_the_chronicles_own_words...` (two wordings of one fact; L2B is unifying them).

Arbiter's read of the new battle text (`battlelab narrate party-vs-kobolds --seed 2`, 56 lines for a 3v3): far
better and varied, but still (a) morale chatter dominates ('took heart', 'faltered', 'turned the fight' about eight
times; a kobold's blow 'turned the fight' while the party is winning), (b) 'Ren had broken something in the third
kobold' is vague, (c) every blow still carries its damage figure in the prose although the chip ledger holds it
(the design says prose carries no figures), (d) 'The nerve Mei found in a companion's deed carried this blow' is
strained causality. Queued as lane BT2: fold morale reactions into one line per change of the fight's course,
state only turning points, drop per-blow figures from prose (keep the wound class and the fatal blow), target about
25 lines for a 3v3 and about 35 for a boss fight, rewrite the vague 'broken something' lines.

### Checkpoint 3: P2, P3 (lives), SIM-A, L2B merged (2026-10-10, integrator)

- **P2 episodes** (`analysis::episodes`, `worldlab episodes`, one death teller `report/deaths.rs`/`told.rs`, titles
  unique in a tab and equal across tabs, budgets in `calibration::storytelling`). `worldlab prose` gates on r1/r3/r5:
  chapter lines sharing a day 72-86% to 0%; sections telling the same death 3-4 to 2; mourner counts differing across
  surfaces 1 of 4/14/17 to 0; longest roster before 'mourned' 54/88/37 to 0/3/3. Still failing: chips repeated within a
  section (P1A), long 'broke under strain' runs fill a 'more lines' disclosure, a thief taken as the first actor when
  the first actor is the witness. C9/C10 findings (r3, 4.6 M events): death, grief, wake-kept, home-inherited,
  fidelity-breached, affair-discovered, commitment-broken record no causes; 90% of grief and 100% of home-inherited,
  wake-kept and fidelity-breached events needed the read-side bridge; about 1000 wake-kept per death. By the owner's
  10% rule SIM-B records the cause edges and folds the wake volume.
- **P3 lives** (`analysis::highlights`, `biography` rework, `couple`, `felt`; ties tell at most three acts): life story
  length ~1400 to 593 chars (r3); quantifier-word life lines 48.7% to 0.6%; commonest life line 32% to 4%; weddings
  told 33/33, 10/10, 35/35; padded lives 22 to 0; recall of the notable 26.8% to 98.4%; storylets over a tenth of
  lives 3 to 0 (gates retuned per the owner's decision). Unmet: felt clauses cover ~7% of highlights (watch 40%); tie
  rows name only the other person (needs the act's object recorded); the closing count has noise ('had word of an
  affair of theirs go round 230 times'). Packet: `docs/story-reading/p3-lives/` (author's own read).
- **SIM-A** C6 (acts record resolver evidence; `sim/evidence.rs`), C5 (only decided-by kinds take the plan as their
  reasons; chronicle -11.1%), C11 (unique band titles via an epithet bank; `Group::title`). Formats SAVE 62, RUN 21,
  PACK 67. Three-seed batch compares: hashes change on every seed; paired differences for crime, karma, Registry,
  money and funnel rows are zero.
- **L2B**: `pending.kdl` burned down from 128 kinds to 0 (every field spoken or `unsaid=` with a reason); report and
  history share one fact wording (`World::fact_words_by`); accusation, wedding, widowing, reconciliation, grief,
  affair kinds are worded from the record; small-wonder headings read 'The baker whistles back, found by X'.
  Remaining id-keyed variants: death, refusal, fortune.
- Disk: worktrees of merged lanes are removed after merging (each is 4-12 GB).
- Running: P1A, BT2, SIM-B, P4. Next: regenerate refs (`runs/ref17`), P1B after P1A, reader lane, P5.

### Checkpoint 4: P1A, SIM-B, P4 merged; reader 1 read; wave 3 running (2026-10-10, integrator)

- **P1A**: redundancy policy as a markup pass (`report/cards.rs`), one body per sheet key with an as-of note, tooltip-only
  sheets, engine-reference sheets folded under their parents (`report/folds.rs`), long lists as `<details>`. Page size r1
  11.78 to 8.49 MB (target 8.5 met), r3/r5 about 25.5 to 15 MB; every redundancy gate PASS on r1/r3/r5 (links repeated in a
  card 0.0%, repeated chips 0, empty or 'Reasons' tooltips 0, nested tooltips 0).
- **SIM-B** C9 (cause edges for death, grief, wake-kept, home-inherited, fidelity-breached, affair-discovered,
  commitment-kept/broken, raid-left, goal-adopted, injuries; coverage 0 to 100% on those kinds) and C10 (wake-kept folded to
  one event per host, dead friend and night: seed 1 2,956 to 311; effects unchanged). SAVE 64, RUN 23, PACK 68. Three-seed
  batch compares: no gameplay metric moved. Notability: consequence of seed-1 deaths 444/44/0/0 to 1153/679/258/259.
- **P4** motive: `frame=` on every kind (Cardinal refuses a kind without one), `analysis::motive` digests (budget 4
  sentences/75 words, provenance chips), why links only where the digest speaks, replay of the decisions behind displayed
  chose/answered events at export (`--no-decisions` skips; more than 3,000 is a hard error), `worldlab motive`, gate 'motive
  lines built from ambient reasons' = 0. Cost: seed 3 (200 people, 60 days) 584 decisions took 40 s; page 83 s against 57 s;
  peak memory 12.5 GB against 6.4 GB (a concern on a 32 GB machine with other builds: P7 must re-measure or reduce).
  Weak: nine of 75 listed chose/answered events have no recorded reason (outing-broken, duel-refused, bribe kinds);
  refusals read like a form; boss-attempt digests thin. Telling pack format 4.
- Reader 1 (`docs/story-reading/reader-1.md`) drove wave 3: P2B (grouping and folds, running), BT2 (battle, running),
  L2C (sentences, running), P1B (skeleton, navigation, layout, running), P3L2 (lives and ties, running).
- Known failing tests on main: `a2-release` template-alias and the worldlab bin test about a floor's fall are from the
  owner's upstream work; the rest pass (cardinal 235, content 88, analysis 209, worldlab lib 276).

### Checkpoint 5: wave 3 merged: BT2, L2C, P1B, P2B (2026-10-10, integrator)

All counts are grep counts on r3's dump (Reader 1's measure), before to after, from the lane reports.
- **BT2 (battle, real fights)**: 21 fight sheets of r3: prose lines 872 to 414; 'between blows' 232 to 0; 'in working order'
  33 to 0; 'A comeback:' headlines 5 to 0; no per-blow figures in prose. `battlelab measure` zero findings; boss 34 lines,
  3v3 about 22, boar 5.5. Open: one two-boss rout 46 lines, a death can be told twice when winners are named, utility
  ability names ('pull at a draught').
- **L2C (sentences)**: 'faced Y with it' 0 (now names the charge); 'it took them' 0 (killed / unhurt / scratch / hurt);
  'worth the walk' 0 (finds named); 'cost N HP' 0; field bosses no longer 'the lord of the floor'; 'what was theirs' 0, 'moved
  out while others stayed' 0. Death, refusal, mercy, fortune are worded from recorded features; a Cardinal test now fails if
  a kind is worded by event number. `Words.variants`/`sentence_for` are dead code (removal needs a TELLING_FORMAT bump).
- **P1B (skeleton, nav, layout)**: one skeleton (`report/skeleton.rs`) for player, item, creature, boss, place, lot sheets; start
  block and key per tab; default tab = the unfinished floor; search kind chips; folds at 52 rem; print; 153 sheet sentences
  moved to the pack (`sheets-skeleton.kdl`, now required templates). Page size +0.3% over P1A. Headless Chrome at 390 px:
  no horizontal scroll, no JS errors (print and the Playwright test file unverified).
- **P2B (fold, lead with the turn)**: 'broke under strain' chapter lines 22 to 1; 'bared a new blade' 11 to 0; 'stood beside'
  false lines 0; raid lists one line per boss; mourner walls exclude the dead within the hour and name the widow; spouse on
  the death line; joins use SIM-B's recorded edges (bridged share: grief 89% to 0, wake-kept 60% to 0, home-inherited 100%
  to 0, fidelity-breached 100% to 81%); read-side wound-cause guess removed.
- Tests on main after the merges: cardinal 222, battle-text 42, analysis 236, worldlab lib 284, content 88 pass. Known failures
  unchanged: `a2-release` template-alias test, worldlab bin floor-fall storage test (owner's upstream work), battlelab layout
  and morale-cascade suites.
- Running: P3L2 (lives and ties), SIM-C (party-left, act objects, reasons for outing-broken/duel-refused/bribes), P5a (storylets
  as episode templates, steps 1-2). Next: refs `runs/ref19`, Reader 2, P5b, a lane for the id-keyed outing verdict wordings
  and the remaining Rust-built chapter/fact sentences.

### Checkpoint 6: P3L2, SIM-C, P5a merged; Reader 2 read (2026-10-10, integrator)

- **P3L2 lives and ties** (r3 library lines): 'broke faith with' 371 to 17; 'against the record' 193 to 0; 'It happened N times' 338 to 0;
  'other turns as heavy' 187 to 0; the stray '?' 186 to 0 (it was the why button leaking into text dumps); highlights told with a
  feeling 6.6% to 55%; lives lead with marriage, widowhood or a boss clear; tie specificity 0 to 8.6% (gate 80% still failed).
- **SIM-C records** (formats SAVE 67, RUN 26): `party-left` carries `hunts` and `came-apart` (2,261 of 2,984 leavers had never
  hunted or travelled with the party: the event is true, the telling was wrong); `saved`, `heir-named`, `duel-refused` record what
  they were about; `bribe-*`, `duel-refused`, `outing-broken` record explicit evidence. Three-seed batches: no gameplay metric
  moved. New fields are `unsaid` until a telling lane words them (L2D does).
- **P5a storylets as episode templates** (STORY_FORMAT 7): the episode layer, cards, tiers, `worldlab stories --cards --cut`; four
  storylets migrated (theft-exposed, vow-broken-and-found-out, the-call-that-held, the-duel-that-kept-being-called); tier A to C
  cards wired into the Meanwhile page only. Reach of matches to a surface is flat (74 of 432 to 75 of 438 on r1): the page's 12 lines
  and the life sheet are the bottleneck, which P5b addresses by making cards the chapters.
- **Reader 2** (`docs/story-reading/reader-2.md`, r3 plus r1/r5 fronts): 45 items: 13 keep reading, 19 skim, 13 stop (reader 1: 9/23/13).
  Of reader 1's 25 defects: 11 fixed, 13 partly, 1 unchanged, 0 worse; 18 new defects found. Not specific to r3. Worst remaining:
  field boss called the floor's lord and a solo kill 'the company'; the two solo boss kills told with no why or feeling; every
  death 'Why' restating the death; one accusation sentence and quote everywhere (58 lines); thefts always 20 col (a sim finding);
  three epitaph templates; bookkeeping tails; a false cause of death in a life; time running backwards in a date;
  'Under Cardinal's witness' 2,353 times. Retell test 7 of 10 (target 8).
- Wave 4 launched from it: P5b (cards as chapters, horizon/lapsed/open, bind-pair; accusations, callbacks, solo-boss why),
  L2D (sentences: field boss naming, epitaphs, time order, witness, mood labels, vague referents, expeditions headings,
  wording of SIM-C's new fields), P3L3 (lives, ties, death sheet: false cause of death, bookkeeping tails, the 'Why' row from the
  digest, score ledger, labels, companies, tie labels, orphaned small wonders). Still running from wave 3: PERF, W-RUST.
  Queued: P1C (layout: chips that repeat or contradict, outings as ledgers, Overview and Records, small-wonder links);
  SIM-D (the owner-approved scored theft-target experiment C8 and the constant 20 col take, judged by a three-seed batch compare,
  no rate limit without the owner's word); BT3 (remaining battle defects from reader 2 section 1.6); Reader 3.

### Checkpoint 7: W-RUST, PERF, L2D, P3L3 merged; owner requests handled (2026-10-10, integrator)

- **W-RUST** (TELLING_FORMAT 5): `Words.variants` and `sentence_for` deleted; outing verdicts chosen from what is recorded, never
  by id; about 1,100 new telling templates; codex.rs 219 frames to 12; Rust sentence frames that read wrongly in the gate 16 of 73 to 2
  of 4 (seed 1). A run saved under an earlier telling format no longer loads at all.
- **PERF**: shared copy-on-write worlds, bounded replay, replayed-decisions cache. Peak of a cold history with decisions 12.8 to 7.7 GB,
  prose measure 13.3 to 7.3 GB, output byte-identical. Wall time did not meet +15 s cold (a cold replay is about 110 s CPU; the next
  render of the same build replays nothing: 188 to 50 s). `REPLAY_WORKERS` stays 3 (4 peaks at 8.5 GB).
- **L2D**: field boss and lone raider told as such; 'Cardinal's witness' 2,353 to 0; 'broke under strain' 1,365 to 0; 'another
  person's goods' 23 to 0; repeat theft says 'again'; wording for SIM-C's fields. Left: 'The floor's lord was dead' (4 fight-log lines)
  lives in `boss.kdl` and rewording it moves the world fingerprint: not done.
- **P3L3**: one reading of the cause of a death (`a2_analysis::why::death_cause`) shared by life, Monument, card and sheet (wrong
  causes 0 of 18 on r3); 'Besides these' 38 to 0; 'Of the promises' 194 to 0; tie badges other than spouse or mourned 487 to 0; small
  wonders told in lives 0 to 26; wonder sheet. Unmet: counted life lines 48.7% (limit 25%), tie specificity 8.6% (80%), independent
  retell not yet measured.
- **Owner requests handled by the integrator**: inline per-blow damage restored in battle prose (`dealt` ' for N slash damage');
  the tests that asserted the opposite follow. The a2-release template-alias test fails only under a symlinked temp directory
  (macOS `/var`): fixed in `tools/engine_identity.rs`. The worldlab bin floor-fall test passes again. `morale-cascade` still fails
  (54.7% of fights see a rout after the leader is removed, bound 60%): a balance finding, reported, not tuned. The battlelab
  fast-check suite also needs network for a dependency download.
- **Owner decisions** (queue items 11 to 13): no new lanes until the perf lanes settle; no dropdowns anywhere; stop when the original
  plan is done; replace the Postgres driver with a synchronous `postgres-protocol` client (drops tokio), delete the schemars schemas.

### Checkpoint 8: P5b, DEPS-1, DEPS-2 merged; main green for worldlab (2026-10-10, integrator)

- **P5b** (STORY_FORMAT 9): `horizon`, `bind-pair`, `bind-group`, `unordered`, `also-this-stretch`, `expect-outcome`; tier A leads the page,
  B are chapters, C one line each under 'Also this stretch', D in lives; cards 27 to 52 and matches reaching a surface 152 to 162 (r3);
  'to their face' 58 to 11; solo boss kills and the Sasha/Sota and Hina Sato callbacks told. Unmet: `death-sections` on floor 2 (3, limit 2),
  14 other prose-gate rows, two cards can still tell one scene.
- **DEPS-1**: `schemars` and the generated schemas gone (`profile.schema.json`, `calibration schema`, `cards-schema`); the 897-parameter
  catalogue is key-for-key identical (only `legal_range` dropped); every removed range attribute has a matching check in
  `Calibrator::validate` (none unenforced); card shapes now come from `docs/content/card-format.md`, held complete by a test.
- **DEPS-2**: `tokio`, `tokio-postgres`, `postgres` and 45 more packages gone from `Cargo.lock`; `a2-server` talks through `crates/server/src/pg.rs`
  over `postgres-protocol`, trust authentication only, drills pass against PostgreSQL 18.4 (15 + live recovery + 4 client tests).
- Main after the merges: worldlab lib 294 passed, bin 210 passed; analysis, cardinal, content, story, base, cards, release, server unit tests
  pass; `battlelab check --only dependencies` ok. Known failing: `morale-cascade` only (balance finding), and the fast-check suite's
  dependency step needs network offline.

### Checkpoint 9: PERF-DEV merged; wave 5 launched (2026-10-10, integrator)

- **PERF-DEV**: `make quick` (check, then the fast crates minus `tools/slow-tests.txt`) about 3 minutes end to end; the sim view test 23 min
  to 25 to 73 s (it reads the same views live at start, day 1 and day 21, and still asserts the finished world); sim lib suite 26 min to 106 s;
  full test run 336 s on a warm build; `make refs` / `scripts/refs.sh [N]` builds the program and the three reference runs in about 5 minutes;
  `make clean-incremental`. No test was removed or weakened. Contract change: the iteration profiles set `debug = 0` (Cargo.toml is an input of
  the engine identity, which changes once; the release profile is untouched).
- **Wave 5 (launched from main at this commit)**: NO-DROP (every dropdown out, exposed bloat summarised, test that none is emitted), SIM-D (scored
  theft target with its terms recorded, amounts that vary, three-seed batch compare), BT3 (battle-log defects from readers 1 and 2), CT (boss
  'The floor's lord was dead' lines, the death-sections link text, the Kibaou theft line). Reference runs `runs/ref20` generated in parallel.
  Queued behind them: Reader 3, P1C (after NO-DROP merges, same templates), the fix pass, Docs F, the P7 audit.

### Checkpoint 10: CT merged; Reader 3 read; fix pass launched (2026-10-10, integrator)

- **CT**: 'The floor's lord was dead' reworded (world pack hash moved, as agreed); the death chapter's title is 'The loss of X' so the
  `death-sections` gate passes on r3 (floor 2 from 3 to 2); the Kibaou theft lines give the days and no longer say 'day 0'. Unmet: the told
  and history lines of the story pack cannot name the stolen amount (needs span support in `crates/story`, not built).
- **Reader 3** (`docs/story-reading/reader-3.md`, ref20 = the program before wave 5): 10 keep / 25 skim / 13 stop on 48 items (reader 2: 13/19/13);
  retell 7 of 10 (target 8); of reader 2's 25 defects 5 fixed, 15 partly, 5 unchanged, 0 worse; r3 page 16.96 MB, 11,128 sheets, 7,771
  `<details>` (6,793 closed). Worst: the front page credits a dead leader with the boss kill (a regression, also r5); dropdowns; a 17 MB page;
  death sheets that are scoring ledgers; the same trait sentence as every raider's 'Why'. Inline battle damage present and good; battle
  prose tails still repeat. Gates unsupported by the pages: chips repeating, dropdowns, page size, the retell test, the owner's reading.
- **Fix pass launched** (the one pass; no further rounds): FIX-A (boss credit, one death told once, front-page ranking and mirror items,
  loot order, gazette pairs: reader 3 #1, #7, #8, #13, #22), FIX-B (Why sentences, ties, nerve, lives, outing contradictions, expedition
  leaks, place headings, vague referents: #5, #6, #9 to #12, #14, #17, #23). Owned by P1C when NO-DROP has merged: #3, #4, #15, #16, #20,
  #21, #24, #25 (page size and sheet count, the ledger death sheets, fame/karma labels, purse and level contradictions, kitchen tables, chips
  as decoration, the as-of boilerplate). BT3 has #18, #19; SIM-D the 20 col thefts of #7.

### Checkpoint 11: BT3, SIM-D, NO-DROP merged; P1C launched (2026-10-10, integrator)

- **BT3** (text pack fingerprint moved): over 22 scenarios x 20 seeds: headlines opening with a label ('A rout:', 'A grind:') 345 to 0; 'turned the
  fight' with no deed 34 to 0; numbered eyes 58 to 0; part destroyed told after the kill 87 to 0; first blood after a death 13 to 0; orders
  called by someone alone 261 to 0. Prose rows per fight 16.2 to 14.5; distinct sentence skeletons per 100 sentences 44.4 to 50.1.
  `battlelab narrate --seeds A..B`; measure has a skeleton column; 10 reader tests. Inline damage kept. Open: the spouse and the reason for being there
  are not in the battle log (needs a `Relation::Spouse` pair and an errand from `analysis/fights.rs` and a `recall-spouse` key in `COMPOSED_KEYS`
  of cardinal and release); head-anatomy words for insects; a graze carrying large damage; deaths by bleeding with no cause line.
- **SIM-D** (PACK_FORMAT 72, SAVE_FORMAT 69, RUN_FORMAT 27): a thief weighs every non-friend in sight (resentment, believed purse, unnoticed, alone) via
  `a2_model::theft`, shared by agent and resolver; takes a share of the believed purse rising with need (22 to 243 col, median ~80, was always 20);
  the terms are recorded (`CrimeRecord.weighed`, `stole.grounds`); 12 calibration constants. Three seeds, 60 days: thefts per day 0.67-1.00 to 0.73-0.85;
  victims on ids 0 to 4 50-64% to 8-14%; distinct victims 13-20 to 32; wealth gini and every headline metric inside noise except `karma_min`.
  The daily thief: the longest streak is 29 days (baseline top thieves 9 to 17); no rate limit added (owner's word needed; the integrator recommends none).
- **NO-DROP**: no `<details>` anywhere in the report or battle sheets (test `no_dropdowns.rs`); player sections in two columns; page r1 9.36 to 9.03 MB
  (r3, r5 16.6 MB): the page is markup, not text (icon sprite 1.35 MB, link fragments 1.08 MB, 65 inline SVGs), so the 8.5 MB and 2,500 sheet gates
  went to P1C. Five worst bloat sources summarised (blow ledgers, story card tails, knowledge section, why sheets, long lists). Contract changes:
  a why '?' opens its sheet like any link; death and story cards list only their first few lines; why sheets show 3 causes and 3 effects.

### Checkpoint 12: owner removes mobile styling; test-fix lane (2026-10-10, integrator)

- **Owner instruction**: remove all mobile styling from the report; below a 1440 px viewport the page shows only 'Minimum viewport width
  required: 1440px.' The plan's 'no horizontal scroll at 390 px' gate is dropped. Given to P1C (it owns the CSS and templates), with a test that the
  notice and the threshold are present and no narrow-screen media query remains.
- **After the BT3, SIM-D, NO-DROP and CT merges** four worldlab tests fail on main (294 of 298): an 'a Iron Brazier' article in the linked path, a tie row's
  told text, the timeline's field-boss mark, and the death sheet's 'who was with them' line. Lane TF finds the root causes (a test is changed only
  where a deliberate change made its assertion obsolete).

(Empty. One entry per checkpoint: phase, commit hash, what landed, measured values against §7.2, the packet path, the
owner's read, anything unmet. The final report goes at the end: outcome (§0.6), what changed, every §7.2 measure before
and after, the acceptance register with evidence, every unmet gate, and anything the owner must decide.)

---

## Appendix A. The catalogue of weak spots

One line each. *Where* is the surface; quotes are exact from R1 unless marked R3. *Fix* is the direction; *P* is the
phase that owns it. The generating code is named in §3 where it is known; for any other line, search `content/` and
`crates/` for the quoted sentence. Counts are events or sheets in R1.

### A.1 Vague referent: the WHAT is on the record and the sentence drops it

| # | Where | Quote | What is missing | Fix | P |
|---|---|---|---|---|---|
| 1 | Notable expeditions; every good-day outing | "they turned up something worth the walk" (150 of 150 found beats) | the find, the cost, the feeling; Dale's day cost 646 HP and seven traps | name the found event or the takings or the harm; felt clause | P0.5, P3 |
| 2 | chapter stage | "Kibaou saw Takumi Yamamoto with another person's goods" x5 witnesses | whose goods, how much, what the witness did | crowd beat: "six people saw it over a week and only Coper spoke" | P0.7, P2 |
| 3 | stage, ledger | "Keiko Mori took goods at Town of Beginnings" (43) | victim, thing, amount (all recorded) | "lifted 20 col from Koharu Suzuki" | P0.7 |
| 4 | everywhere | "did not fulfill a promise" (375; 164 sheet lines; stakes 700) | promised what, to whom, what it cost; the proposal holds a meeting, exchange, commission, escort, outing, date, lesson, loan, raid sign-up or duel | tell the terms per proposal kind | P0.7 |
| 5 | 12,594 / 7,971 / 6,755 events | "swore a promise ... under Cardinal's witness"; "kept their sworn word"; "promise lapsed: nothing was left to keep or break" | the terms; the line is flavour or says nothing happened | tell only when it was something; otherwise counts | P0.7, P2 |
| 6 | stage | "Coper learned something true at Tolbana" (`fact-learned`, 64% of the chronicle) | what | never a stage unless the fact is the story | P0.7, P2 |
| 7 | notable | "Dale sold hard-won knowledge to Kunimittz for 280 col" | what was sold | "sold the way to the Amber Pool" | P0.7 |
| 8 | notable | "spent col with a merchant"; "sold loot for col" | item and price | "paid 1,050 col for a Hardened Greatsword" | P0.7 |
| 9 | notable | "found the watch post strongbox and opened it" | what was in it | "took a Warden's Key" | P0.7 |
| 10 | stage | "Trestle Table came into or left Harry One's keeping" | direction, how | bought, stored, lost | P0.7 |
| 11 | chapter, Records | "Kibaou lifted Lind's dropped item"; "received an item after Lind died" | which item | "took up Lind's blade" | P0.7 |
| 12 | stage | "received the last-attack bonus of the boss kill" | the reward item | "struck the last blow and took the Coat of Midnight" | P0.7 |
| 13 | stage (13,776 events) | "Takumi Yamamoto's plan changed at Burrow Depths" | from what to what; every method has a `says` | name the new plan or drop the stage | P0.7 |
| 14 | stage (8,197) | "set their sights on upgrade-weapon at Tolbana" | English for a goal id (raw id leaks) | reuse the `outing-purpose-*` English | P0.7 |
| 15 | stage | "watched a fortune bleed away" | the loss figure | "lost 840 col in a week" | P0.7 |
| 16 | stage | "Honoka Inoue accepted a quest" | which | name it and its reward | P0.7 |
| 17 | stage | "stepped through the boss door" | the boss, the odds | "three level-4 players, with no word of what the lord would do" | P0.7 |
| 18 | stage | "the boss bared a new blade ... It happened twice" | which blade, which phase, what they had planned | three phases, three moments | P0.2, P0.7 |
| 19 | notable, gazette | "found, that a day without it had become a day to be got through" (x8 in one gazette, R3) | what "it" is | name the habit | P0.7 |
| 20 | front page x7/13/4 | "shared intimacy with Shun Yamamoto, breaking their marriage vow" | whose vow (the husband appears nowhere) | "the day after marrying Takumi Yamazaki" | P0.7 |
| 21 | front page x7 | "heard a sourced claim of an affair" | from whom; what they did; the wronged is never the listener | "Asuna heard from Lisbeth" | P0.7 |
| 22 | stage | "shared private intimacy. The moment passed quietly, leaving them closer." | a fixed consequence not read from state | once per couple, in the tie | P0.7 |
| 23 | front page #3 | "Ren Mori came away from Town of Beginnings with tendon damage" | how: four lost duels to Agil | link the injury to the duels (stopgap), then a recorded cause | P0.7, C9 |
| 24 | stage, front page | "Kibaou cast a member out of First Light" (x2) | the member: Takumi Yamamoto, posted on day 10 | name `other` | P0.7 |
| 25 | every sentence naming a band | "left First Light" (10 bands share the name) | which | disambiguate | P0.9 |
| 26 | front page | "Kirito restored the works of Hillfolk" | what "works" are; why anyone cares | tell guilds by consequence only | P0.8, P2 |
| 27 | stage | "Day 7: Argo registered Hillfolk. / set the weekly aim / chose a standard / raised the level" | what the aim or standard was | one founding beat | P2 |
| 28 | Records, R3 | "One exchange involved Dale and Sho Shimizu on day 27" | | derive from the notable fact | P2 |
| 29 | life lines | "Took an errand and saw it through"; "Waited ... who never came"; "Founded a guild or changed its standing"; "Came to every outing Sasamaru asked them to"; "had withdrawn from eight promises" | which errand, pastime, guild, outings, promises | print the typed field | P0.6 |
| 30 | notable, life | "Aoi Nakamura's The baker whistles back" | possessive on a title; the punchline cut | fix the token | P0.4 |
| 31 | R3 front page | "nearly flatlined at Lapis Labyrinth"; "declared a feud with Oaken Table" (a name fifteen bands share); "led the company ... nobody stood beside them" | who hit them; the grievance; "company" for one | name the cause, the guild, the lone kill | P0.7 |
| 32 | R3 | `"No," Kirito told Yuna Yamamoto.` | what was refused | "turned down Yuna's call to the march on Nephila Regina" | P0.7 |

### A.2 Raw ids, jargon and artefacts

| # | Where | Quote | Fix | P |
|---|---|---|---|---|
| 33 | why sheet | "Agil took up a new way to survive (7)." | `{career}` | P0.7 |
| 34 | stage | "Tetsuo's Sociability changed by -140" (twice) | tell the cited shock or drop | P0.7 |
| 35 | band logs | "refreshed Bright Blades's pool, removing vendor-price(Town of Beginnings, Recruit's Practice Greatsword)" (1,010 lines) | readable fact formatter | P0.9 |
| 36 | `misinformed` | "found that something Sasamaru had told them, deed(Tetsuo, Kept word.), was wrong" | render per kind | P0.7 |
| 37 | chronicle | "with a luck lean of 14 per thousand"; ".," | drop engine terms | P0.8 |
| 38 | chronicle | "risked steel and col on a +-1 upgrade" | guard; name the weapon | P0.8 |
| 39 | gazette, 1,016 + 485 sheet lines | "A widening journal made Argo Rambler, at level 1."; "Rambler faded to level 0"; "Ren Mori was Bath regular no longer" | tell a way of life only on a band crossing or a loss after a long hold | P0.9, P5 |
| 40 | stress family (3,462 + 2,654 events) | "Broke under friend died"; "from this: Betrayed"; "The last straw: Trap." | cause phrases as nouns; no "of 100" in prose | P6 |
| 41 | why sheet | "they believed zone danger of Horunka" | belief with its value, in words | P4 |
| 42 | log | "Eating together" as a title-case chip after a colon | "left Diavel waiting for supper" | P0.7 |
| 43 | 10,965 events | "Lind made an offer at Town of Beginnings (armor-benefit, belief zone-danger(0,0), armor-available, event 39)" | use the offer storylet's own sentence | P0.7 |
| 44 | stage | "Day 28: Shun Mori paid 109 col in dues to First Light" | never a stage | P2 |
| 45 | stage | "moved in with Agil, Coper, ... (27 names)" (64 words); gazette "stayed on" lists | "took a bunk, with 27 others" | P0.7, P2 |
| 46 | sheet | "Tolbana: 1 meetings an hour of hunting; 250 groups at once, 11 more an hour"; "Levels 1–1" | plural; spawn-pool jargon out | P0.2, P0.9 |
| 47 | sheet | "No effect yet: nothing reads it." x57; "No effect in play yet" x21 | hide | P0.9 |
| 48 | sheet | "Trap set of 0"; "Hidden room of 3"; "Moment place of Swallows under the arch" | name from its kind | P0.9 |
| 49 | sheet | "the The King's Measure pattern, fought by the asterius the taurus king phase 1 doctrine"; "1 of its guard arrive for every 3"; "weaver s beech staff" | articles, slugs, apostrophes | P0.9 |
| 50 | sheet | "Canal Leech Weapon 1" (143 gear sheets); "stone page weapon 1" | the recorded name ("jaws") | P0.9 |
| 51 | sheet | "a bed at the inn for 1718 col a night"; "Buy 29051"; "Col 6875–7925" | digit grouping; label | P0.9 |
| 52 | sheet | "Vendor: Buys at 100 · sells at 25 col" (inverted) | from the player's side | P0.9 |
| 53 | sheet | "The piece: Tallow Lamp · ... 0 killed with it" | not for a lamp | P0.9 |
| 54 | sheet | "Their own sheet / Silica" (217 sheets): a one-row table whose only content is a link already in the lede | drop | P1 |
| 55 | sheet | "Each piece: 1 · 2 · 3" with digits as link labels | "3 Tallow Lamps, all crude" | P1 |

### A.3 Bookkeeping that is not a story

| # | Where | Quote | Fix | P |
|---|---|---|---|---|
| 56 | stages | `fight-fought` (3,988), `hunt` (3,974: "a hunt for col and steel", the same for every hunt), `hunt-episode`, `travel-arrived` (9,667), `rest`, `party-hunt`, `party-formed` ("linked HP bars"), `conversation` (101,981), `expedition-ended`, `convalesced`, `explore` | fold into a beat's counted ledger; never a stage unless promoted | P2 |
| 57 | band logs | 80% bookkeeping: promises 45%, pool maintenance 20%, "put 25 col into Y purse" x504, "paid 12 col in dues" x478, "promise lapsed" x313 | group by kind with counts; keep joins, leaves, founding, betrayals, feuds | P1, P2 |
| 58 | band logs | "joined" / "left over the cost" / "joined" / "left" within four days | "drifted in and out three times in four days" | P2 |
| 59 | band logs | "207 more lines between these, not told here" (head 8 + tail 16: the dullest) | choose by significance; say which kinds were left out | P1 |
| 60 | household sheet | "Day 1 on Coper lives here." x24, then 12 near-identical heir lines | "28 people have lived here since day 1; the largest dormitory" | P1 |
| 61 | work sheets | "Dale gave what they know of location exists, what they know of route, what they know of route, ..." (x4 lines) | collapse | P1 |
| 62 | Records | "Possessions outlasted their owners too. Kibaou received an item after Lind died." | derived premise | P2 |
| 63 | cooking records | "Silica stood 11th of 100 at cooking: 44 pieces made · best poor ×44" (199 of 199); "The run holds none of it piece by piece..." | say nothing when all are the lowest grade | P0.9 |
| 64 | way-of-life | 800 sheets, one fact stated four times in 160 characters | fold into the player sheet | P1 |
| 65 | household | "A 38-person dormitory" as a household; "heir-named" on day 1 between strangers | world finding; read-side: not news | P2 |

### A.4 Mirrored and repeated

| # | Where | Quote | Fix | P |
|---|---|---|---|---|
| 66 | 78 events | "Argo and Lind became friends; on this floor, that means someone who watches your back" (every friendship twice, same 14-word gloss) | one per pair; gloss once in the world | P2 |
| 67 | chapter | duel: two sentences plus a storylet line that counts three where there were four | "Ren Mori called Agil out four times in two days and lost every time" | P2 |
| 68 | chapter | the "thief posted" morning told seven ways | the storylet replaces its stage lines | P2, P5 |
| 69 | chapter | "prevailed over Windwasp ... / won from behind ... found their nerve again / turned a losing fight" x2 fights = six of nine stages | one line per fight | P2 |
| 70 | front page | "Ren Mori: Ren Mori came away from ..." (6 of 12 people lines repeat a headline) | by-lines | P2 |
| 71 | R3 chapter | "Kirito, Shun Takahashi, Yuki Yoshida and Shun Takahashi walked away" (duplicate name); "Asuna, Kenta Takahashi and Asuna" | de-duplicate rosters | P0.3 |
| 72 | gazette | "Griselda found, that a day without it..." x8, a different person each day | crowd | P2 |
| 73 | R3 chapter | "The matter of Nanami Shimizu": three "did not fulfill a promise" beside a call sounded that day | the March episode | P2, P5 |

### A.5 No stakes, no consequence, no feeling

| # | Where | Quote | Fix | P |
|---|---|---|---|---|
| 74 | `clear-missed` (17 identical) | "Kunimittz missed the clear though their heart was set on it" | "was six levels short, in Town of Beginnings, when Illfang fell" | P0.7 |
| 75 | notable | "Kibaou stood over Lind" / "Emiko Mori mourned Lind" (49 events; 25 and 24 by `id % 2`) | one chorus with one named witness | P2 |
| 76 | Monument | "Kibaou, Emiko Mori, Kaito Inoue, ... and Jiro Abe mourned them" (50 names) | "Kibaou and Emiko Mori, who were in the room, mourned Lind. Forty-eight others heard by nightfall." | P0.3, P2 |
| 77 | obituary | "They are remembered for this: Left The Lamplighters' Hall ... to Shun Mori. Nobody was with them." | rank by notability, not by bequest | P2 |
| 78 | Records | "By day 27 ... 1 deaths"; "after the opening days" | "Nobody died for twenty-six days. Then Lind did." | P0.8 |
| 79 | Records | "The largest surviving purse belonged to Takumi Yamamoto, with 22957 col" | he is the posted thief (karma -256, 41 thefts): the irony the paragraph misses | P0.2, P6 |
| 80 | Overview | "100 players began in Town of Beginnings. ... Some lives stayed close to the opening town; others reached the farthest paths." identical in every run | derive from the most notable fact | P2 |
| 81 | thread | "It began on day 14 ... was last heard of on day 17. It was about Aoi Nakamura, Shun Yamamoto, Asuna and Lisbeth." x8; "The last of it came on day 26." x24 | one sentence of premise from the lead episode | P2 |
| 82 | thread | "It stands where it does because of gravel." / "The rim ledge." | the place's codex clause is cut at the first full stop; tell it whole or not at all | P2 |
| 83 | ties | "Between them and X, nothing was ever settled." (104); "With Aoi Nakamura it held." (97); "X was a constant." (89); "X was a rival, wronged both ways." (84, in a world with 8 duels); "again and again, twice" (193) | lead with the act it turned on | P3 |
| 84 | life | "Moved in with Coper, Nishida, Ducker and three more at The Lamplighters' Hall and The Church Dormitory, two moves in all." (17% of lives share the skeleton) | one working-life line | P3 |
| 85 | life | "thousands of conversations"; "hundreds of col went on it" | pick the one fact | P3 |
| 86 | life | "Turned back in Town Watch Beat when Dale could not face going on" told in Kunimittz's and Lisbeth's lives (twice in hers), not in Dale's, who has the stake | tell it of the person with the stake | P3 |
| 87 | death sheet | "Because they believed zone danger of Illfang's Chamber, they were ambitious and they were bold." | the call and its cause chain | P4 |
| 88 | death sheet | "Nothing they believed of the place was false: they took it for level 0 and it was level 0." (boss room level 0) | say nothing when nothing is interesting | P2 |

### A.6 Wrong or misleading

| # | Where | Quote | Fix | P |
|---|---|---|---|---|
| 89 | chapter | "Day 27, at midday: Lind died" (06:54) | B1 | P0.1 |
| 90 | chapter | "The death of Kibaou" over Lind's death | B2 | P0.1 |
| 91 | chapter | "Lind reached a new level on day 27 and died on day 27" | B11 | P0.8 |
| 92 | chapter | "Kibaou led the company ... Lind and Emiko Mori stood beside them." (Lind dead first) | B12 | P0.8 |
| 93 | why sheet | 82% (1,907 of 2,318) show a "Because..." that is the actor's last intention | B-why | P0.10 |
| 94 | sheet | raid sheet "still out" / "Came back still out" for a raid whose boss fell; "Led by Emiko Mori" while the log says "Kibaou led the company" | status from the outing's end | P1 |
| 95 | tooltip | "Sho Takahashi's party of 2" for a party that dissolved at departure; "1 person / 2 fights / did not come back" under "alone to South Mistwood" | say died | P1 |
| 96 | stage | "Day 14: fell back ... It happened twice" (two events a day apart) | repeat beat with span | P2 |

### A.7 Sheets: first screen, links, tooltips

| # | Where | Observation | Fix | P |
|---|---|---|---|---|
| 97 | player sheet | one 2,000-character life-story blob; 15 equal-weight h3s; ~40-row Standing/Work/Living list; 181 links on average | skeleton (§5.8) | P1 |
| 98 | knowledge | 96% "Kept word day 0, by their own eyes"; `player skill of Argo: combat: holds 52; it is 78 Lind's word`; "and 99 more" as plain text | one sentence plus disclosures | P1 |
| 99 | relationships | every row repeats the name 4x (4.1 links per person on average); wheel labels 5 of 12 spokes | RP1/RP2 | P1 |
| 100 | location | opens on raw rows; "Ground: dangerous ground" tautology; the description is sixth; "None of the 99 living hold a belief of its danger; it is level 9." x146 for unvisited places; 90 of 106 places unvisited with full sheets | lead with the description and one fact line; collapse the unvisited | P1 |
| 101 | item | 910 of 1,013 open on `dl.facts` with no lede; 171 byte-identical twins ("Novice's Traveling Cloak" x77) | one kind sheet "78 worn" | P1 |
| 102 | tips | all 2,318 why tooltips are "Reasons"; tips that restate the sheet; chains 4 deep; 102 cycles | RP5, RP6 | P0.10, P1 |
| 103 | lore, stat, rule, word, status, wound | 35 of 35 rule sheets and 26 of 42 word sheets equal their tooltip; "Courage" is a 1,955-character AI-behaviour spec shown as lore | tooltip-only; two sentences and the run's boldest/most craven | P1 |
| 104 | gear/technique | "Told as", "In the world", engine ticks ("15 ticks startup, 26 recovery"); 513 Tell sheets with the same rule line; 152 body-part sheets for 19 body plans | fold under parents | P1 |
| 105 | search | "Kibaou" returns 12 why stubs of 20; 123 indistinguishable "Oathkeeper" hits; floor copies are separate hits | filter and rank | P1 |
| 106 | mobile, print | 539 px at 390 px; sheets never print | layout | P1 |

### A.8 The best things to preserve and extend

The death sheet's "How it came to this" and "The last 12 hours"; the expedition sheet's headline-over-data; Notable
events' day gutter; the floor guide; the small wonders ("A child whistles three uncertain notes outside the ovens. From
inside, a baker answers with the missing fourth."); "Lind was dead before they finished falling."; "Kibaou stood over
Lind, and for a while said nothing."; the `affair-*` spoken variants in R3 ("I know about you and Dale," Klein said to
Issin); the battle headline; the refusal's for-and-against data (rendered as a run-on today).

## Appendix B. Target quality: worked examples

These are calibration, not text to hard-code. Each names the recorded fields behind it; where a clause is not
recorded the example says so.

### B.1 The theft ("Emiko Mori robbed Argo", event #41964, day 3, Tolbana)

What is recorded: the kind `stole` (the verb is `lift`), actors Emiko Mori and Argo, 20 col, 02:15, Tolbana; Emiko's
innate trait Light-fingered I ("Lifts things when the hand can go unseen, for the having of them."); her purse of 969
col at that minute (regenerable from the day snapshot); karma already -64 and four earlier thefts; her relation to Argo
(trust 76, affinity 13, not a friend); Kirito's sighting (#41967) and his accusation next day (#61721, belief weight 297
against the 1,200 needed to post); stress rising to 4 ("Having harmed a person"); no event for Argo.

The digest, in the `acted` frame (the first clause needs C6; the victim clause needs C8):

> Emiko Mori is light-fingered: she lifts things when the hand can go unseen, for the having of them. At 2 a.m. on
> day 3, in Tolbana with 969 col in her purse, she took 20 col from Argo, the first person there she did not call a
> friend. It was her fourth theft in four days. Kirito saw it and accused her at the Registry next day; his word counted
> 297 of the 1,200 it takes to post a name, so she was not posted and stole again that night.

Before C6 and C8 the same sheet says, honestly: "No reason for this is recorded. What is recorded: she is
light-fingered; it was her fourth theft in four days; Kirito saw it." The page row reads "Emiko Mori lifted 20 col from
Argo at Tolbana (her fourth theft in four days)" with a why glyph. The chapter episode (shape `Theft`) tells the
series, not one theft: "Emiko Mori, light-fingered, lifted 20 col seven times in seven days, from four people. Kirito
saw the fourth and named her at the Registry the next day; it was not enough to post her. On day 6 she joined a band and
stopped." (Seven thefts, days 0 to 6, from players 2, 0, 1, 1, 4, 2 and 1.)

### B.2 A death as one episode (R1, floor 1, day 27)

> **The fall of Lind** · day 27, 06:54 · Illfang's Chamber · [Raid on Illfang the Kobold Lord · boss fell]
> Lind fell to Illfang the Kobold Lord in the boss's room, on the march that took the floor.
> **Why** He had joined the raid at 05:28 that morning, to go on with it (the death sheet's own "why there"); he
> believed the room to be level 0 and it was.
> **How** Three went in. The lord changed its fighting form three times, each a different phase of the fight, and the
> three had not been ready for any of it. Kibaou and Emiko Mori stood to the end.
> **Cost** Kibaou was left his Recruit's Practice Sabre and Emiko Mori his Kobold Hide Vest. He left Diavel his place in
> The Carters' Yard.
> **Grief** Forty-nine people mourned him by day 30; Kibaou stood over him and said nothing for a while.
> *(about 25 events · the fight · the outing)*

Every clause is in the R1 chronicle or the existing death sheet; none is invented. The march's call and the
"no word of what the lord does" clause are told only if the raid's recorded plan is empty (`RaidStory`).

### B.3 A hunting party

Before: "Sasha and Koharu Yamaguchi hunted together from day 1 to day 20."
After: "Sasha and Koharu Yamaguchi hunted West Field eleven times and won every fight; Koharu steadied Sasha seven times and
Sasha Koharu four. They kept two dates, married on day 7, and on day 17 each named the other heir. Koharu left the
party on day 20; they were still married on day 30." Fields: `Company.hunts`, `heartened` by direction, `date-kept`,
`wedding`, `heir-named`, `party-left`, the relation state. A highlight, a felt clause grounded in `heartened`, no
manufactured quarrel.

### B.4 A quiet outing and a notable row

Before (Dale, day 2): "Out with no one but Dale to see what lay past the known map, they got as far as Burrow Depths,
level 2 of the labyrinth, and they turned up something worth the walk."
After: "Day 2. Dale went alone into Burrow Depths for the first time. Seven traps, among them a snare, a dart trap and a
snuffer, and two Ruin Kobold Vanguards cost 646 HP. They killed both for 400 XP and 325 col, drank at a spring, bound
their own wounds and were back in Tolbana two hours after setting out. Their nerve had gone from 3 to 21 of 100:
uneasy." Fields: the kept fights' monsters, count, XP and col; trap marks; the chance mark (a spring); own wounds
dressed; `tally.harm`; `MemberNerve{entered 3, after 21}` and the `nerve-strained` crossing to level 1.

Before (Kibaou, day 7, "The furthest down"): the same sentence. After: "Day 7. The furthest down by day 7: Kibaou walked
alone into Illfang's Chamber, the boss's own room, for upgrade materials, and stayed from evening past noon, their
nerve climbing to strained. On the way out they killed a Ruin Kobold Vanguard and a Trooper without losing a point of
HP: 1,661 XP and 591 col in all." No claim about the materials (no `goal-achieved`).

### B.5 A life (Sasha, p21): 1,448 characters to about 450

> A 24-year-old teacher, unyielding and lavish. They married Koharu Yamaguchi on day 7, after two dates, and fought
> beside her in 11 fights at West Field, every one won; Koharu steadied them seven times, they her four. On day 17 each
> named the other heir. Koharu left the hunting party on day 20; they stayed married and met every day to the last. The
> rest of the 30 days was a bunk in the Lamplighters' Hall, baths and dinners in Town of Beginnings. By the end a
> townie, level 2, still after coin.

### B.6 Two storylet-built episodes

**The marches on Illfang (R1).** The Raid companies list holds four calls that mustered: Kaede Kimura's on day 4 (four
answered, never set out), Ducker's on day 5 (three answered, never set out), Yuki Watanabe's on day 20 (three
answered, never set out), Emiko Mori's on day 27 (three answered, and took it). Many more calls were sounded on days
26 and 27 that mustered nobody (`raid-announced` is 313 events in the run); a crowd beat counts them. Told as one
thread, titled by its turning point: "Four marches on Illfang: three turned back, the fourth took it and cost Lind."
The lead states who called each, who did not come, what turned each back (the nerve or leader cause where recorded),
what the fourth did differently, and what it cost. The death episode (B.2) is the last beat of this thread, not a
separate chapter.

**An affair found out (R1).** "Aoi Nakamura married Takumi Yamazaki on day 13; on day 14 she slept with Shun Yamamoto,
and again on day 21 and day 26. Asuna, Lisbeth and Lind heard of it, Asuna more than once; none of the hearers the
page shows is the husband." Fields: `wedding` #248076, `fidelity-breached` #283035 and its repeats,
`affair-discovered` with its hearers (a crowd beat); whether the husband ever hears is not recorded as an event
(§3.10), so the sentence says only what the page shows.

## Appendix C. What each audit lane was asked and where it stopped

Sentences (about ninety weak sentences traced to code); grouping and deaths; why and motive (53 sheets graded); the
HTML render (about 30 screenshots by DevTools protocol; Chrome headless with `--screenshot` produced blank images
because the layout is JS-driven and the viewport scrolled); lives, outings, ties and companies (all 100 lives);
storylet use; the battle narrator; every other sheet kind (103 numbered candidates, the 15 worst traced to code). The
lane reports were working notes kept outside the repo; this document carries what the plan needs. Re-running them:
extract the sheets of a run (resolve the `<!--fXXXX-->` fragment markers from the `report-fragments` template bank,
then strip tags), run `worldlab chronicle`, `worldlab bio`, `worldlab stories`, `worldlab why --deep` and `worldlab
trace` against the run directory, and read the generating code named in the tables above.
