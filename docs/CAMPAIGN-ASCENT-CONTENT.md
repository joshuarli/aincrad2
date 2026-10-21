# Ascent content: floors 11 to 100

Status: **active 2026-10-21** (preflight 2026-10-16, base commit `2d6b25b2`). The campaign writes
the content of floors 11 to 100 from [CASTLE.md](CASTLE.md), by the process of [CONTENT.md §2](CONTENT.md#2-how-a-floor-is-made),
and ends by delivering the prompts that ask for their icons and for a full album soundtrack of the whole game. The simulation does not read it: floors stay out of `pack.kdl`
(`floors 1 … 10`).

## Current integration handoff (2026-10-21)

The active branch is `ascent-content` at `083e2592`; local `main` is at `e3d5a73f`. The branch is in a merge with `2b1d3e69` whose conflicts have been resolved in the worktree but are not staged. Keep the user-owned `AGENTS.md` edit and `tools/protocol-export/target/` untracked output out of campaign changes. The older pause notes below are historical.

- The futures-lite patch points to `../h12tiny/crates/laputa-hyper-futures-lite`, whose package name matches; the focused cards test compiles with that patch. The Floor 99 chest rewards, material bait, quiet field chests, `nut` group, `slick`/`dim`/`broken` ground, world-only utility tools, game species, material-source origins, Crown body plans, interaction-triggered creatures, and other approved schema changes are integrated. Decisions D139–D189 record the contract and content calls.
- The full card import completed: 2,062 files written, 4,178 notes, and 170 hand-maintained files retained. Floor 100 `--all-held` built and bridged the floors and reported `0 unsaid`; the import includes Floor 98's Key Room as its second hidden country place.
- Card validation passes against the all-held tree: 299 parts, 8,626 cards, 0 problems, 1 allowed, and 95 superseded. The legacy level-id rule now recognizes matching compiled labyrinth locations, and Floor 98's country card includes both hidden places.
- Icon prompts exist for all nine delivered strata: 118 board files total, with no placeholders. The OST prompt has 848 tracks and 663,480 characters; its `###` count is 848. Both artifacts live under `.work/`.
- The first requested workspace test run failed because the new `scion-tree` plan and modified `statue` body plan lacked current semantic-review rows. Those rows are now recorded, and the focused `reviewed_production_contracts_match_their_fields_and_acceptance_fixtures` test passes. The focused frontier checker suite also passes all 65 tests. The full workspace test and `make determinism` remain pending.
- Remaining work: complete the content review and owner reading list, run `scripts/floor-check.sh` for floors 11–100 and the final 1–100 build/bridge/codex checks, run `make test` and `make determinism`, then stage the resolved merge and merge locally after the gates pass. Never push.

## Previous handoff (paused 2026-10-18)

**Resume.** Start the lead Codex session with model `gpt-6-luna` and high reasoning. Prompt: "Resume the ascent content campaign from the handoff in docs/CAMPAIGN-ASCENT-CONTENT.md." First command: `git worktree add .work/wt/fl-82 lane/fl-82`. Use `scripts/ascent/floor-lane.md` and the import helpers in `scripts/ascent/` to finish floor 82 before taking another floor.

**State.** The integration branch is `ascent-content`; local `main` remains at `78e3eb63`. This winddown pushed nothing. Floors 85 and 86 were merged here. Their lane checks passed before merge. Integrated checks stop because floor 83 names `The Nests`, which floor 82 has not created yet. Both failures trace to floor 82's missing import. No full test suite ran.

**Open lanes.** These branches hold committed work. Recreate each checkout at `.work/wt/<lane>` from its branch.
- `lane/fl-82` (`d31e86f0`), WIP. Three card files and initial dwellings, items, town and workshop files are committed. Finish the remaining cards and import-generated world, boss and labyrinth files. Complete FLB, then run `scripts/floor-check.sh 82`. Its missing import output causes the current `The Nests` failure.
- `lane/fl-87` (`d2ca8a67`), WIP. Eighteen files are committed. Finish missing floor files and review the content. Run `scripts/floor-check.sh 87`.
- `lane/fl-88` (`b1c70b4b`), parked when its worker reported a weekly API limit on 2026-10-18 at 08:47 UTC. The cutoff response named whimsy-larder, whimsy-codex, moments and the stalking rows as remaining. Finish those items, complete the floor and review it. Run `scripts/floor-check.sh 88`. The limit was reported to reset 2026-10-23 at 7 p.m. Pacific.
- `lane/fl-89` (`4ff141e8`), WIP. Seven files are committed. Finish the country file and remaining floor work, then review it. Run `scripts/floor-check.sh 89`. The invalid `pack.kdl` expansion was not committed.

**Cleanup.** Removed 48 lane worktrees and one temporary verification worktree. Before removal, `du` counted about 7.3 GiB under `.work/wt`. The filesystem free-space change cannot be attributed to this cleanup because unrelated host work was running. Lane caches remain under `.work/preserved/worktree-caches/<lane>`. Optional validation runs remain under `.work/preserved/`: `integration-validate-before-floor85`, `floor85-failed-stalking-parse`, `lane-fl-85-previous-validation`, `lane-fl-86-previous-validation`, `integration-floor85-missing-nests`, `lane-fl85-winddown-own-check`, `lane-fl86-winddown-own-check` and `integration-floor86-missing-nests`. `.work/tmp` also remains. The root `ascent-content` checkout is the only worktree. No other worktree has a consumer.

**Not started.** Continue in this order:
1. Finish floor 82, then 87 to 89. Continue with floors 90 to 100.
2. Finish legacy FLB for floors 42, 44 to 47, 50 to 58, 60 to 67, 69 and 70. Import floors 52, 56, 60, 65 and 67 first.
   Floors 42, 44 to 47, 50, 51, 53 to 55, 57, 58, 61 to 64 and 70 lack FLB. Floor 52 has a bestiary draft but no country or places cards. Floors 56 and 65 have cards. Floor 60 has bestiary and hand files. Floor 67 has cards but fails the ten-creature gate with nine.
3. Review floors 41 to 70. Run HRD-1 and HRD-2. Finish OST-2 to OST-4, ICN-1 and ICN-2, then FIN-1. Report before `make test` and `make determinism`.
4. Implement the importer-limits lane for creature reach, bow use at far range, pull, withdraw and status-reading doctrines.
5. Widen `FamilyId` to `u16` only if the 256-family limit becomes a problem. The last count found 217 families.

Owner decisions still open:
- Floors 61 to 70: the card check asks for ten creatures and 34 moves, while the books give nine. Floors 62, 67, 68 and 70 each added a tenth. Decide whether to relax the check or keep adding creatures.
- Decide whether cards may apply `waning`, `drawn` and `taunted` to a target or user. Floors 42, 45 and 55 worked around the current refusal.
- Ratify the boss-trade convention: a flight is a road for goods only after its floor boss falls. Ratify the Crown lane's seven decisions.
- Resolve Hollin on floor 39 as the oldest oak but not the first cut, the wedge-eagle child line in book 42, the grocer template stock, and the 31 to 40 stratum page's classification of Kennel Hound and Herd Wolf as wolf-pack instead of harry.
- Floor 84's stratum page calls Fog Beetle and Gallery Tortoise non-creatures, while the floor lane treats them as creatures. Confirm the intended classification.
- Inspect the unexplained pushes to `origin/ascent-content` on 2026-10-17 before merging `ascent-content` into `main`. The campaign charter forbids pushing.

**Verified.** Floor 85 and 86 `--own` checks passed on their lane branches. Integrated checks for both floors stop at floor 83's missing `The Nests` location. `git worktree list` shows only this checkout. `git branch --no-merged ascent-content` lists the four parked branches above. `.work/` is in `.git/info/exclude` and resides on `/System/Volumes/Data`. No campaign process or matching scheduled wakeup remained. The clean-environment resume rehearsal passed. Codex settings already trust the configured Stop hook; this interface could not run `/hooks`. `codex-campaign-closeout.py begin` succeeded. The old `make quick` pass predates floors 41 to 70. No full test suite ran.

Deliverables:

1. **Ladder and widening.** One source for the level, money and growth ladder of floors 11 to 100, and the money fields of the content
   schema widened from `u16` to `u32`.
2. **Tooling.** `a2-cards` checks floors 11 to 100 against that ladder; `scripts/floor-check.sh N` proves a floor complete.
3. **The spine.** `docs/floors/SPINE.md`: the interface table of all 100 floors.
4. **Nine strata of ten floors** (Marches 11 to 20 through the Crown 91 to 100): each a stratum sketch, shared arsenal and rules, and for every
   floor a book, words, cards and KDL in `content/floors/<n>/`, reviewed.
5. **Icon prompts.** The template [content/icon-prompt.template.md](content/icon-prompt.template.md), an `a2-cards` command that fills it
   from the codex of a stratum, and the prompts for floors 11 to 100 written to `.work/icons/`. Drawing icons is not part of it.
6. **Soundtrack mega-prompt.** The authored track list of the whole game (floors 1 to 100 and the global set, about 850 tracks), a style bible, and one command that
   assembles them into a single prompt file, `.work/ost/OST-MEGA-PROMPT.md`, with a prescribed filename for every track. Generating audio is not part of it.

## Charter

- **Content standard.** The best of floors 1 to 10 is the floor, not the ceiling: every floor lane reads the books and codex of floors 5, 8 and 10 before writing, and a floor that reads thinner than them is rejected. The fortieth entry is written as well as the fourth.
  No filler, no sentence a neighbour could share, no padding to reach a count (a count below the volume table is better than a weak entry), no invented fact that contradicts the spine or CASTLE. REV-f may send a floor back twice; after the second return the integrator rewrites or reassigns the weak parts rather than lowering the bar.
- Decide, log the call in the decision log, keep going. Run until every deliverable is met or every remaining item is parked.
- Run the campaign in Codex. Use only `gpt-6-luna` with high reasoning for the lead session and every Codex subagent. If that model or effort is unavailable, stop and report the blocker. Do not switch models or providers.
- The lead Codex agent owns integration and verification. Codex subagents use the model and effort above, receive disjoint worktrees, and do not delegate further.
- **Authority granted by the owner:** commit to local branches; merge the campaign branch `ascent-content` into `main` (local only) at the close of each
  stratum and at the end, after its checks pass. **Never push.** Never `git reset --hard`, force-delete a branch or rewrite history.
- Hard stops, each parks the item: any action outside the repo or `.work/`; a change to the value of any content of floors 1 to 10 (types and
  tests of the widening are allowed; prices, pay and levels stay as written); listing a floor above 10 in `pack.kdl`; adding a dependency; changing
  the pinned Rust nightly; CI or workflow edits; running a formatter.
- Fix on the way, in its own commit: a command over 5 minutes that has a faster narrow form; a baseline-red test that blocks an item. Record anything else seen.
- Parity before polish: P4 does not start while a floor of P2 or P3 lacks a passing `floor-check`.
- No bookkeeping beyond the two logs. No provenance, hashes or registers.
- Width: at most 12 lanes, at most 10 floor lanes. Budget 2 GB a lane; a content lane runs no `cargo` (code lanes FND-1, FND-2 and ICN-1 may build and run tests by name in their own worktree): the integrator builds `a2-cardinal` and `a2-cards`
  from the campaign branch into `.work/bin/` and lanes use those. Read load and memory after the first lanes start, then set the width.
- Worktrees at `.work/wt/<lane>`, scratch at `.work/tmp`. Keep campaign files under `.work/`. Follow `orchestrate`'s worktree lifecycle. A lane that stops is replaced in the
  same turn; the next wave starts from the unintegrated branch; integrate in small groups while the next lanes run.
- Every commit is a Conventional Commit scoped to the area (`content`, `cards`, `docs`, `base`), item ID in the body only. Do not add an AI coauthor trailer. Code comments never cite this doc.
- A failing item gets 3 attempts with the cause found before each retry, then is parked with a finding while independent items continue.
- Follow AGENTS.md: no code comments, no CI work, narrow checks, a contract change listed for the owner and its code, tests and docs changed together.

## Decisions

**Owner-decided (2026-10-16).**
- Commits and merge to `main` as in the Charter; no push.
- The `u32` widening of the money fields is approved.
- The executor picks the ladder numbers inside the bounds below and records them in `docs/DECISIONS.md`.
- Icon prompt templates are the last stage; no image work is in the campaign.
- Soundtrack (added 2026-10-16): the music generator is Suno-style text-to-music; the album is fully instrumental (no lyrics, no voice); about 8 tracks a floor plus a global set; everything in one mega-prompt file.

**Prescribed.**
- *Ladder bounds* (reason: measured envelope). Creature and boss levels stay at most 105 (`xp_to_next` panics past level 110 at `xp-growth` 1150).
  Level equals the floor number to floor 10, as in the tree (floor 10: levels 10 and 11, boss `raid-min-level` 11), then about 1.2 a floor to floor 75
  (about 88), flattening to about 100 on floor 100. Money growth after floor 10 is between 1.03 and 1.08 a floor, and the kill pay of floor 100 is under 10% of
  the `u32` wallet. Floor 10 anchors it: kill pay 17,315 to 18,265, weapons to 12,370, an inn bed 1,718. The ladder lives in one place read by `frontier_check`, the
  card prompt and the lanes.
- *The scale reference is the tree*, not the old `bounds` table in `crates/cards/src/frontier_check.rs` (floor 2 top level 15) and not the retired scale in
  `docs/content/pack-prompt.template.md`. Both are rewritten from the ladder. Reverse only if FND-1 finds the tree itself inconsistent.
- *Route:* cards (`a2-cards check-cards` and `import-cards`) for bestiary, country and places; hand KDL for the rest. Lanes write the cards; no external service.
- *Floors live in `content/floors/<n>/`*, unlisted in `pack.kdl`. The tree allows this and `import-cards` builds with every floor the tree holds.
- *Volume (species cards per floor):* 11 to 30: 13; 31 to 50: 12; 51 to 60: 11; 61 to 70: 10; 71 to 80: 8; 81: 5; 82 to 83: 3; 84 to 85: 2; 86 to 87: 3; 88 to 89: 2; 90: 3; 91 to 100: 7, 4, 3, 4, 4, 2, 3, 4, 3 and 3. Floors 91 and 98 count their tower strays; Floor 93's three species are noncombat `game-species` cards.
  Floors 81 to 90 each have one hamlet. Crown floors have three zones. Floor 100 has no field boss. A field boss and a floor boss appear on each other floor unless CASTLE says otherwise.
- *No battle sweep scenarios.* They cannot build while their floor is unlisted and calibration is deferred; they are written when a floor is listed.
- *Canon:* use CASTLE §11's anchors; marks † are unchecked, so choose plainly and claim no canon (CONTENT §3). Web reads for the real country of a floor are allowed; nothing is downloaded or run.
- *Name uniqueness* is enforced by building with every floor held (duplicate names are compile errors) and by `rg` over the books before naming.
- *The ninth of the First Company and floor 100's boss* are the Crown lane's call inside CASTLE §8: it rewards nothing, starts no quest chain, claims no whole account.

- *Soundtrack vibe* (the owner's brief): intimate, lyrical and a little austere, warm in small things, and about time passing. Four registers, named here by their musical traits and never by artist or work in any track prompt:
  (a) quiet chamber orchestra, solo piano, harp, flute, oboe and warm strings, nostalgic and restrained, the music of a long journey remembered; (b) the original castle's register: wordless layered choir, dramatic strings,
  minor-key pathos with a touch of Celtic modal colour, and guitar-and-orchestra drive in battle; (c) pastoral whimsy: pizzicato, accordion, clarinet, bassoon, piano ostinato and small waltzes; (d) tender, sweeping romantic piano and strings, a music box, long melodic lines.
  Composer and work names appear only in the style bible's reference note for the owner, not in any prompt line the generator is fed.
- *Tracks per floor, fixed roles in this order:* `town`, `day`, `night`, `labyrinth`, `field-boss`, `boss-1`, `boss-2`, `quiet`. The roles map to the floor's book: the town; the country by day and its one sound; the night the book names; the tower; the field boss; the floor boss in two phases; and one small moment (the edge, the flower or the day of the year). The quiet floor of a stratum keeps all eight but its `boss-*` tracks are the only ones above a walking tempo; a feared floor leads with its ground or dark before any creature.
- *Global set* (48, spelled out in `docs/content/ost/STYLE.md`): `g-title`, `g-menu`, `g-login`, `g-gate`, `g-inn`, `g-tavern`, `g-raid-gather`, `g-boss-clear`, `g-loss`, `g-nerve`, `g-feast-<day>` (five), `g-season-<name>` (four), `g-rain`, `g-snow`, `g-battle-<kind>` for each kind of encounter the battle pack has (ordinary, elite, ambush, duel, flight, victory), `g-stratum-<n>` an overture for each of the nine strata and the Lowlands, `g-company-<k>` a motif for the First Company in nine variations (one per figure: scoring thins as floors climb, so a listener can count the figures left), `g-finale` and `g-credits`.
- *Motifs.* One theme for the castle, one for the First Company (carried by solo instruments, one fewer voice at each stratum), each stratum's theme named in its sketch. Floor tracks quote them; no track states an outcome.
- *Filenames.* Each track has an `id` (`f<FF>-<role>` with FF the floor number to two digits, or the `g-…` forms above), unique, lowercase, hyphenated. The file is `<NNN>_<id>.mp3`, NNN the track's place in album order, three digits from 001. Album order: the global set by section, then floors 1 to 100 in role order. The generator assigns NNN; nobody types it. Any file maps back by its id alone.
- *Track prompt shape* (Suno-style): a title (at most 6 words, concrete, in the repo's voice), a style prompt of at most 900 characters naming instrumentation, tempo in BPM, key or mode, mood and arc in plain musical words and one image drawn from the floor's book, an `instrumental` marker, a short exclude list (`vocals, lyrics, electronic drums, synth leads`), a length target in minutes and whether it loops. No artist, composer, work or character names in any prompt line.
- *Mega-prompt size.* About 860 rows at about 800 characters is roughly 700 KB. The owner asked for a single file; the generator writes one by default and, with `--split stratum`, writes the identical preamble with one section per stratum as a fallback if the agent's context cannot take the whole.

**Delegated** (inside bounds, log each): the exact ladder numbers; creature counts within the volume table; which new lineages a stratum adds (added to CASTLE §5 first); the order of floors inside a stratum after the pilot.

## Baseline

At `2d6b25b2`, macOS, 10 CPUs, 32 GB:

- Known red: `a2-cards check-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected --world content --battle content` reports 36 problems
  (63 superseded, 1 allowed) on the old packs, so it is not an acceptance command. New cards are checked as their own directory.
- Timings: cold `cargo build --profile iteration -p a2-cardinal -p a2-cards` 1 m 44 s, then cached by `kache`; `a2-cardinal build` of a tree 0.25 s; `check-bridge` 0.47 s;
  `codex-gaps` 0.31 s; old-pack `check-cards` 2.5 s; `make check` 13 s. `make quick` is stated by the Makefile as about 2 minutes and was not run.
- Proved: a copy of `content/` without `icons/` builds, bridges and reports `0 unsaid`; an empty listed floor 11 also compiles, so a successful build says nothing about completeness (hence
  `floor-check.sh`); an unlisted floor directory leaves `make check` green.
- Not proved: that `make quick` and the worldlab fixtures (`crates/worldlab/src/test_support.rs` reads every directory under `floors/`) stay green with unlisted floors. FND-3 proves it with a stub floor and each CLOSE-n repeats it.
- Template dry run: `docs/content/icon-prompt.template.md` filled with the 100 rows of atlas board 001 is 29,593 characters, leaves no placeholder and contains no project words. Whether a board drawn from it
  cuts cleanly with `~/d/icons/scripts/decompose.py` is unproven and needs an image.
- Performance gates: the widening changes struct sizes. Measure pack size and binary size before and after (always). Time gates run only when `perf-gate-ready` exits 0; if the host is busy write
  "perf gate deferred: host busy" in the report, which blocks calling FND-1 done.

## Sequence

An item is delivered end to end by one lane: code, tests, docs. Prerequisites across workstreams are written on the item.

### P0 Ground (integrator)
- **G0** Create branch `ascent-content`; commit this doc, the icon template and the `AGENTS.md` and `CONTENT.md` links as `docs(campaign): …`. Build `.work/bin/`.

### P1 Foundation (four disjoint lanes, run together)
- **FND-1** (owns `crates/content`, `crates/cardinal`, `crates/release`, docs `NUMERIC-ENVELOPE`, `RELEASE-FORMAT`, `STRUCTURE`, `DECISIONS`). Settle the ladder and write its single source. Widen monster
  `col_min` and `col_max`, item `buy_price` and `sell_price`, `VendorStockDef.price`, `inn_price` and every other money field the ladder reaches to `u32`, following the format-version checklist in `docs/STRUCTURE.md`.
  Tests: `xp_to_next` fits at the top level; the ladder at floor 100 fits every field; floors 1 to 10 compile to the same values. Merge the ladder function first as the seam for FND-2.
- **FND-2** (owns `crates/cards/src/frontier*.rs`, `import_floors.rs`, `docs/content/pack-prompt.template.md`; needs the FND-1 seam). Replace the hard-coded `bounds` table and the floors-1-to-10 and six-level assumptions
  with the ladder and three labyrinth levels; floors 1 to 10 keep behaving as now; the template's inventory section works for any floor.
- **FND-3** (owns `scripts/floor-check.sh`). `floor-check.sh N`: copy `content/` minus `icons/` to `.work/validate/`, list floors 1 to N in its `pack.kdl`, run build, `check-bridge` and `codex-gaps` (fail unless `0 unsaid` and no gaps), and
  compare floor N's files with the floor lane file set below. Prove it on a stub floor in the real tree (it must fail), then run `make quick` once with the stub present to settle the open baseline question.
- **SPN-1** (owns `docs/floors/SPINE.md`, `CASTLE.md`). Extend the table of `docs/floors/01-10-stratum.md` to floors 11 to 100: water in, what falls over the rim, what the tower shows of the floor above,
  the day of the year, the First Company trace, quiet or feared or rich, the one sound, the edge. Water runs down, so each floor's water comes from the floor above. Lanes read the spine as law.

### P2 Pilot (needs FND-1 to FND-3 and SPN-1)
- **PIPE-1** (added at execution; owns `crates/cards` apart from the prompt commands, `docs/content-cardinal.md`). Make the card pipeline take new floors: derive the closed lists, let shared cards add statuses and body plans, allow a frontier-only floor, prove it on the prompt example, document the workflow. Cards for shared pieces and floors start after it merges.
- **STR-M** Marches sketch (`docs/floors/11-20-stratum.md`) and the shared pieces of the stratum (weapon types, statuses, doctrines, body plans, natural weapons) as cards. Then **FLA-11**: book, `codex.kdl`, bestiary, country and places cards, world,
  boss, field boss, labyrinth, town, dwellings, lodgings, items, workshop, making, shelf, waters. Then **FLB-11**: larder, whimsy larder and codex, moments, library, quests, gardens, game, dungeon. Then **REV-11**: a fresh reviewer with only the book and the gates below.
- The pilot ends with `floor-check.sh 11` green. If the process changed, update the lane brief and CONTENT.md §2 before fan-out.

### P3 Strata (after the pilot; the next stratum's sketch and shared lane may start while this stratum's floor lanes run)
Order: Marches 11 to 20, Lakes and North 21 to 30, Deep Woods 31 to 40, Bloom 41 to 50, Iron and Ice 51 to 60, Old Works 61 to 70, Last Charted 71 to 80, Islands 81 to 90, Crown 91 to 100. For each:
- **STR-n** sketch and shared lane (owns `docs/floors/NN-NN-stratum.md`, `arsenal/`, shared rules, CASTLE §5). Runs before the stratum's floor lanes.
- **FLA-f**, **FLB-f**, **REV-f** for every floor f. A floor's lanes own only `content/floors/f/`, `content/cards/pack-<f>/` and `docs/floors/<f>-*.md`. FLB-f starts the moment FLA-f merges. A lane needing a shared thing the stratum lane lacks reports it and the integrator has STR-n add it.
- **CLOSE-n:** `floor-check.sh` on every floor of the stratum, `make quick`, merge to `main`.
- The Crown is written after every other stratum's books exist: each of 91 to 99 reads its stratum's books and keeps their finest branches; 100 is the palace.

### P4 Hardening (after P3)
- **HRD-1** The final quality and coherence pass over everything the campaign wrote (owner request, 2026-10-16). It runs after P3 and the OST rows exist, as fresh lanes with no memory of writing any of it, in three layers; each reports findings and fixes the ones that are plainly defects, in the files they belong to, never in the spine:
  1. *Per stratum, a quality reader* (nine lanes, one per stratum): read the stratum's sketch, every book, and a sample of the KDL and codex (the first, the fortieth and the last entry of each floor's codex, three moments, the larder and the quests) as a stranger and as a veteran. Hold it to the content standard: reject filler, a shared sentence shape, a generic description, a creature that fights like its neighbour, a book that has grown past reason, a moment that foretells. Fix or send back the weakest three entries of every floor.
  2. *Across the castle, a coherence lane per law* (six laws and the First Company, in parallel): the water chain and what falls over each rim (floor N+1 to N, every floor); what each tower shows of the floor above; lineage continuity (the same creature on neighbouring floors changes in the way CASTLE §5 says, and no creature repeats a role); names unique across floors, strata, items, creatures and places (build with every floor held: duplicates fail); trade directions and stair counts; the First Company's figures and traces by floor against the settled arithmetic; quiet, feared and rich once per stratum; the ladder (levels, money) and the volume table; trade and what each floor must buy (law 5); and the cross-stratum pairs the sketches logged (Plug Lizard, the Clinker Kobold and Coppice Boar strays, kin-column differences, the tower of 50 and 51, the Crown's kept branches against the strata they keep).
  3. *The music and icon rows*: every OST row reads true of its floor and no two tracks could swap prompts; the icon prompts' first sentences each describe a look.
  Finish with `scripts/floor-check.sh` on every floor 11 to 100 and `a2-cardinal build` of a copy that lists floors 1 to 100 (not the real pack), `check-bridge` and `codex-gaps` clean. The pass is done when each layer's findings are fixed or logged with a reason in the decision log and the owner's reading list names what remains.
- **HRD-2** Reconcile docs: CONTENT.md §1 and §4, CASTLE §12, ROADMAP "The full castle", `docs/STRUCTURE.md`, the AGENTS.md topic table.

### P5 Optimization
None. The content is read by nothing yet. The one measured item is the widening's size and speed (Baseline).

### P6 Close
- **ICN-1** (owns `crates/cards`, `docs/content/icon-prompt.template.md`). `a2-cards icon-prompts --world W --stratum S --template T --out DIR`: for a stratum of ten floors, one prompt per board of 100 icons. Rows are the item and creature
  codex entries of the stratum's floors in floor then codex order, `number,name,kind,description` with the kind from the template's closed list. A name whose icon slug already has a file in `content/icons/` is skipped, and two names with one slug are one row.
  The last board may be short and its `{{COUNT}}` is truthful. Reuse `icon_slug` of `crates/cardinal/src/codex.rs`; do not copy it. Tests: a 250-name fixture gives three boards, skips an existing slug, merges a shared slug, leaves no placeholder, and fails on an entry with no description.
- **ICN-2** Run it for floors 11 to 100 into `.work/icons/<stratum>/board-NNN.md` and report the board counts. No images are made.
- **OST-1** (owns `docs/content/ost/STYLE.md`, `docs/content/ost-prompt.template.md`; may start any time after SPN-1, since it needs only CASTLE and the spine). The style bible and the self-contained preamble of the mega-prompt, for an agent that knows nothing of the project:
  what is being made, the four registers above with their instruments and the shared palette per stratum (a stratum's instruments follow its materials and its one sound, as the spine records), the motif system, loop and length rules, the filename rule, the row format, and what not to write. Include a table that gives each stratum's palette and tempo range.
- **OST-2** Track rows, one lane per stratum, after that stratum's books exist (the global set and the Lowlands rows after the strata they overture; the Crown's after all): `docs/content/ost/<stratum>.csv` with columns `id,floor,role,title,minutes,loop,bpm,prompt,exclude`. Every row is written from its floor's book, codex and spine row, so the instruments, the hour and the image are true of that floor and no other. A reviewer lane per file applies the content standard: read the rows as a listener would, reject any pair of tracks that could swap their prompts, and any stock phrase ("epic", "cinematic journey") used in place of an image.
- **OST-3** (owns `crates/cards`). `a2-cards ost-prompt --template T --tracks DIR --out FILE [--split stratum]`: assemble the preamble and all rows, assign NNN, print each row with its filename. It fails loudly on a duplicate id, a prompt over 900 characters, a missing role on any floor, a floor with other than eight tracks, an unfilled placeholder, or any denied name (`rg`-style list in the template's source: the composers, works and characters named in the owner's brief and in CASTLE §10 and §11). Tests on a fixture of two floors and three global rows.
- **OST-4** Run it into `.work/ost/OST-MEGA-PROMPT.md` and report the track count, size in characters and the per-stratum counts.
- **FIN-1** `code-review` at high effort on the Rust changes; fix P1 and P2 findings. Run full `make test` and `make determinism` once (report before running; expensive) and the perf gate per Baseline. Delete dead code. Final report.

## Acceptance

| Deliverable | Proof |
|---|---|
| 1 | `cargo test -p a2-content -p a2-cardinal -p a2-cards -p a2-release`; `a2-cardinal build content` and `check-bridge` pass; the DECISIONS entry exists; pack and binary sizes before and after are in the report |
| 2 | `a2-cards check-cards` reports no problems on the old packs after recognizing compiled labyrinth locations, and on a new floor's cards; `scripts/floor-check.sh 11` exits 0, and non-zero when a required file is removed |
| 3 | `rg` finds a row for every floor 11 to 100 with every column filled; `mdtool check --untracked docs/floors/SPINE.md` is clean |
| 4 | For each floor f: `scripts/floor-check.sh f` exits 0; its cards pass `check-cards`; REV-f lists no failed gate (each failure fixed and re-reviewed); `make quick` passes at each CLOSE-n; `git diff main -- content/floors/1 … content/floors/10` shows no value change |
| 6 | The OST-3 tests pass; `.work/ost/OST-MEGA-PROMPT.md` exists, holds 8 tracks for each of floors 1 to 100 plus the global set, every id unique, every prompt at most 900 characters, no denied name (the command's own checks), and `rg -c '^### '` equals the report's track count |
| pass | The three HRD-1 layers report with every finding fixed or logged; `scripts/floor-check.sh N` exits 0 for every N from 11 to 100; a copy of the tree listing floors 1 to 100 builds, bridges and has `0 unsaid`; the duplicate-name build check passes |
| 5 | The ICN-1 tests pass; `.work/icons/` holds a prompt set per stratum and `rg -l '\{\{' .work/icons` finds none |

Open content-review findings and their owner reading list belong in the current handoff; schema decisions belong in `docs/DECISIONS.md`.

## Gates for every floor (REV-f applies these)

- The floor reads as well as the best of floors 5, 8 and 10: the reviewer quotes the weakest three entries and each must stand beside theirs.
- A sentence of the book could not move to another floor and stay true.
- Every creature, plant, dish and material comes from a named animal or place on this floor or below; every `eats` names only what this floor or a lower one names.
- Two creatures do not fight or read alike; entries do not share one sentence shape.
- A scarce floor grows only what its book says; a creature's taste follows its `eats` line.
- One trace of the First Company and one of what falls over the rim appear in a moment, without foretelling, naming a day of the year, or saying what the floor has wrong.
- The book answers CASTLE §3, names the one flower, the edge, the night, the day of the year and the unnamed things, and says where it departs from canon and from its real country.
- `docs/ingredient-judgement.tsv` has a row for each new ingredient and fish.

## Execution boundary

Authorized: local commits and merges to `main` as in the Charter; builds into `.work/`; web reads for facts. Forbidden: pushing; effects outside the repo; changing floors 1 to 10 values; listing floors; dependencies; CI; formatters.
**Contract changes this campaign makes, for the owner at the close:**

- Content data uses `u32` money fields and one ladder source. `a2-cards` checks those bounds.
- Food and trade support the `nut` group, `Preparation::CookThrough`, poisonous non-edible look-alikes, non-edible fish key catches, counted chest rewards, named material errand needs and material fishing bait.
- Frontier cards support torso, outer-torso and shield armor, quiet book-authored zones, boss-gated connections, game species, material sources and world-only utility tools. They also mark interaction-triggered creatures and species-specific boss reinforcements.
- World and battle authoring support `Ground::Broken`, `Ground::Slick`, `dim` phase ground, new body plans and the lineage rules in `CASTLE.md` §5.
- `a2-cards` provides `icon-prompts` and `ost-prompt` commands.

## Non-goals

Drawing icons or cutting boards; generating, mixing or naming audio beyond the filename rule; listing floors in `pack.kdl`; battle sweeps and world-batch calibration; engine behavior beyond FND-1; changing the content of floors 1 to 10; new gameplay systems for the frontier (ROADMAP); optimization.

## Reference

**What the code says** (verified at `2d6b25b2`):
- Money widths are `u16`: `MonsterDef.col_min` and `col_max`, `ItemKindDef.buy_price` and `sell_price`, `VendorStockDef.price`, `inn_price` (`crates/content/src/definitions.rs`). The XP cost is a `u32` with checked growth in `xp_to_next`.
- Icons are keyed by item and creature name (`icon_slug`, `read_icons` in `crates/cardinal/src/codex.rs`). A picture whose name matches no built thing is refused, so icon files for unlisted floors cannot sit in `content/icons/`.
- `import-cards` builds the tree with every floor it holds (`floors_held`, `crates/cards/src/import.rs`).
- A floor is about 200 KB of KDL in 23 files plus a 220 to 430 line book; floors 1 to 10 are `content/floors/1` to `10`.

**Floor lane file set** (floor 10 is the reference): `world.kdl boss.kdl field-boss.kdl labyrinth.kdl dungeon.kdl codex.kdl whimsy-codex.kdl whimsy-larder.kdl moments.kdl larder.kdl items.kdl
town.kdl dwellings.kdl lodgings.kdl workshop.kdl making.kdl shelf.kdl waters.kdl game.kdl gardens.kdl library.kdl quests.kdl bestiary/<creature>.kdl`.

**Icon pipeline** (outside the repo): `~/d/icons` holds the atlas, `manifest.csv` and `scripts/decompose.py`. The template is built to the layout that cutter expects: a 10 by 10 grid, the label under the icon and clear lanes between cells.

## Decision log

(one line per judgment call: the call and why)

- 2026-10-16: Plug Lizard is a native of floor 69 (Old Works sketch) and of floor 77 (Last Charted sketch) with the same tail-first fight; the Last Charted entry is to be redesigned and renamed in its floor lane or in HRD-1. Done: book 77 replaced it with the Midden Lizard, a shell-cracker that breaks armour, and the 71-80 sketch now says so. Rain Leech on floor 70 is a tower stray of floor 71's native (kept: the tower leaks). Clinker Kobold and Coppice Boar on 50 and 51 are the same stray pair (kept).
- 2026-10-16: sketches asked one piece under two ids (doctrine `lurk` and `lurker`; natural weapon `tongue` and `lash`, where `lash` already exists as a whip; body plan `amphibian` and `frog`). Canonical ids: `lurk`, `tongue`, `amphibian`; the shared-pieces step uses them and the sketches are edited to match when their stratum's shared lane runs.
- 2026-10-16: FND-2 found the card pipeline cannot yet take a new floor (closed lists of weapon types, natural weapons, doctrines and creature kinds; hand-kept statuses and body plans; a floor needs an arsenal `floor` card). Added item PIPE-1 (crates/cards) and held the Marches shared-pieces cards and FLA-11's cards until it merges; BOOK-11 and the sketches are prose and go ahead. Floors 2 to 10 keep six labyrinth levels in the checker (their cards have six); floors 11 to 100 ask for three.
- 2026-10-16: OST-1 followed the spine's company count (voices drop at the eight stopper floors), not 'one fewer per stratum'; kept `g-battle-victory` as a sting although the battle pack has no victory encounter kind; the album is 848 tracks (48 global).
- 2026-10-16: a commit `begin` landed on `ascent-content` before G0 and holds the planning docs; kept, history is not rewritten.
- 2026-10-16: SPN-1 read CASTLE §8's nine stoppers plus the one who went on as one more than nine; it counts one figure left from floor 73 to 86 and "1, as told" above; CASTLE §12 item 4 records it. The Crown lane settles it (Decisions), the spine stands.
- 2026-10-16: floor 88 is "the Salar" in the spine because "Salt" is an item name already.
- 2026-10-17: the Crown lane (book 100) settled the company: nine stoppers and no tenth; "the ninth" of the Decisions is read as the last to stop, the one who went on alone and sat down on 86, since the fountain's ninth is the boatwright of 7. Floor 100 has no household and no teller, so its trace has no telling; floor 100's boss is the Usher, a made keeper that holds no account of anyone, drops only its own iron, and starts or ends no chain. The spine's stale note above 86 was corrected.

## Campaign log

(one line per phase end)

- 2026-10-18: the previous run wound down after its floor 88 worker reported a weekly API limit at 08:47 UTC. Floors 85 and 86 merged; floors 82 and 87 to 89 remain on four parked branches. Integrated checks stop because floor 82 has not imported `The Nests`.
- 2026-10-20: owner approved two Floor 82 card-contract extensions: the Waterhole Monitor's `On the Plain` phase carries soft battle ground, and source kinds distinguish forage fields, game animals and garden crops. The card contract keeps world zone ground separate from battle ground; garden sources name no id because crops define their yield.
- 2026-10-20: owner approved multiple species-specific reinforcements per boss phase for Floor 91. `The Yard` opens with Plough Team, Bell Hounds and Hurdle Kobold, so the first phase's entries join encounter setup; later-phase entries keep their threshold trigger.
- 2026-10-20: Crown country and ground request counts now follow the named non-boss zones; labyrinth levels carry their own ground. Floor 98's Dung Yard is authored from its book. The exact monster request counts the two tower strays, while Floor 93's three quiet animals remain game-species only.
- 2026-10-20: owner approved a poisonous, non-edible look-alike outcome for Floor 87. It has no cooked dish counterpart and cannot be named directly or through a food group in any food or drink recipe.
- 2026-10-20: owner approved world-only utility tools for Floor 88, noncombat game-species cards for Floor 93, and the `scion-tree` body plan for Floor 94. Floors with explicitly quiet labyrinth levels or open country zones accept zero encounters and rates; safe town or village zones may also be empty.
- 2026-10-20: owner approved `dim` battle ground for Floor 97. Floor 87's commons gardens and the corresponding pack-format changes follow the book's location-bound plots.
- 2026-10-20: Floor 88's Wool Camp beds grow Fringe Aconite among Frost Potatoes; the content model links the garden crop to its poisonous stray without making it a forage source or assigning it a small food effect.
- 2026-10-20: owner approved `broken` as a world ground value for the split pavement and undermined flags on Floors 89 and 90. It remains distinct from the battle phase's ground value.
- 2026-10-20: owner approved errands that require named material items without bulk-stock mappings; Floor 89's grit and whetstones use this item path while gathering and bulk trade remain unmapped.
- 2026-10-21: Floor 98 connects the Keeper's Gallery to the Winch Loft through a Tiger-Gated country route. The Gallery Tiger opens the shortcut after defeat; the normal tower path remains the route to the boss room (D184).
- 2026-10-21: the Crown adds four Floor 98 body plans for book-named breakable parts; frontier recipes may use ingredients from lower floors; Floor 98 cards now include the quiet hidden Key Room; and the checker recognizes matching compiled labyrinth locations as legacy level rewrites (D185–D188).
- 2026-10-21: Floor 99's Weathering Ground now spans levels 99–100 to hold the Roof Tortoise the book places there (D189).
- 2026-10-21: battle pack format 18 now records the `BossPhase` reinforcement list and optional ground; format 17 packs must be rebuilt (D190). Opening-phase guards restored from a prior attempt are no longer spawned twice.
- 2026-10-21: poisonous look-alikes have no food group, so they cannot enter recipes through an `AnyOf` group; ordinary ingredients still require one (D191; `PACK_FORMAT` 94).
- 2026-10-20: owner approved a fourth Floor 88 shop weapon, the book's Wool-Sling. The country-card target now follows the four shop weapons the book names.
- 2026-10-20: owner approved torso and shield armor cards for Floor 88's felt coat and bone-hoop shield, raising its shop armor count from two to four.
- 2026-10-20: Floor 97's frontier request follows its book: five shop weapons, no trophy gear, and no dwelling offers where the book gives no rent or lease terms (D155).
- 2026-10-20: Floor 97 reuses Floor 58's `Hung Stockfish`; Haulout on 83 does not trade it, and the existing item judgement avoids a duplicate ingredient (D156).
- 2026-10-20: Floor 97's dust veil is named `Cutters' Dust Veil` to distinguish it from Floor 5's item of the same name (D157).
- 2026-10-20: `slick` is a world-ground value for slippery surfaces on Floors 97 and 99, distinct from loose or unstable footing (D158; `PACK_FORMAT` 91).
- 2026-10-20: owner approved `nut` as Floor 98's Walk Walnut food group. It is distinct from fruit and is not a dish savour (D159; `PACK_FORMAT` 92). The first import after this change exposed the missing Dung Yard; that zone is now authored, and the current trial reaches Floor 99's chest item fields without writing files.
- 2026-10-20: restored the reviewed Crown and Islands soundtrack rows; the full album prompt assembles 848 tracks. Icon prompts are generated for floors 11–90 while Crown awaits the Floor 91 import.
- 2026-10-20: the 848-track soundtrack prompt regenerates cleanly. The direct `BossReward` worldlab wording and its focused test pass. The workspace `make test` has not been rerun after the Nut change.

## For the owner afterwards

- Read each stratum sketch and the spine first, then one floor book per stratum.
- Listen to a handful of generated tracks (a town, a boss, `g-company-9`) before generating the album, and adjust `STYLE.md` and the rows that miss.
- Draw one board from `.work/icons/` and run it through `decompose.py` before trusting the template at scale.
- The contract changes above.
