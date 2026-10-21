# Floor lane brief (FL-N)

Run this lane as a Codex subagent using `gpt-6-luna` with high reasoning. Do not switch models or providers, and do not delegate further. If the assigned model or effort is unavailable, report the blocker.

You build floor N in full, FLA then FLB, from its book `docs/floors/N-<name>.md` (the file whose name starts with N), until `scripts/floor-check.sh N` exits 0 with `0 unsaid`. The floor's book is law; the spine (`docs/floors/SPINE.md`) and the stratum page are law for the rest. A stopper floor (CASTLE §8: 7, 13, 22, 39, 47, 60, 62, 72, 86) follows the spine and book for the trace and the company count.

## What to build
FLA: the hand files that must build first (town, dwellings, lodgings, items, workshop incl. the plain-gear models; the importer writes shelf, world, boss, field-boss and labyrinth), then the cards in `content/cards/pack-N`, then the import. FLB: larder, whimsy-larder, whimsy-codex, codex, moments, library, quests, gardens, game, waters, dungeon, the re-import and the floor's rows in `docs/ingredient-judgement.tsv`.

## Read, in this order
1. `docs/floors/FLOOR-BRIEF.md` (all of it, every lesson of floors 11 to 40, incl. items 23 to 31 on recipes).
2. `docs/content-cardinal.md` ('A new floor above the tenth'), `docs/CONTENT.md` §2.
3. The stratum page (`docs/floors/NN-NN-stratum.md`): its shared pieces are DONE and merged in `content/cards/<stratum dir>/` (table below). Section 'Creature weapon families' names the family each creature uses: a creature card names its family from there. The battle pack allows at most 256 weapon families in the whole tree and about 217 are used: DO NOT add weapon families unless the page says you may (at most 3 in 71 to 80).
4. Finished reviewed floors 21 to 30 and 31+ (`content/floors/M`, `content/cards/pack-M`) as the measure and templates: copy their file shapes and the fixes they needed.

| Floors | Stratum page | Shared cards dir |
|---|---|---|
| 31-40 | 31-40-stratum.md | content/cards/deep-woods |
| 41-50 | 41-50-stratum.md | content/cards/bloom |
| 51-60 | 51-60-stratum.md | content/cards/iron-and-ice |
| 61-70 | 61-70-stratum.md | content/cards/old-works |
| 71-80 | 71-80-stratum.md | content/cards/last-charted |
| 81-90 | 81-90-stratum.md | (none: new doctrines `unafraid`, `stalk`, zone state `mist` only) |
| 91-99 | 91-100-stratum.md | content/cards/crown |

## Rules that failed before (apply them)
- Set `breakable.disables` to `[]`.
- Keep groups at four or fewer.
- Use the number of open-zone cards requested by the current `a2-cards pack-prompt` output. Add one boss-room zone card. Put extra rooms and waters in their matching card types.
- A boss may have no reinforcement phase. Add reinforcements in at most one phase, and only when the book supports them.
- Do not use a dish ingredient as a drink.
- Set a fish key's `from` id to its water.
- Copy each non-safe judgement reason verbatim into a codex line.
- When an ingredient uses `prepare "soak"` or `"boil"`, add that step to every recipe that uses it.
- An ordinary creature key must name a body part in its body plan.
- A severed boss key must also name the breakable part that drops it.
- The stair `from` is the previous floor's boss room spelled EXACTLY (read it from the previous floor's `content/floors/<N-1>/` in the tree or in `.work/wt/fl-<N-1>/` if it is not merged; else from its book). Floor lanes 31 to 43 are merged or in progress; if the floor below yours is not in your tree, copy its `content/floors/<N-1>` and `content/cards/pack-<N-1>` (and any lower missing ones) from `.work/wt/fl-<N-1>` as UNCOMMITTED scratch to run the checks, and remove them before committing.
- Importer limits (stratum page 'blockers'): creature weapons carry no reach, no pull effect, no withdraw/disengage, a doctrine cannot read another fighter's statuses, a status only moves stats. Say only what the engine does in tells and codex.
- Do not repeat sentence shapes of other floors in your codex; reviewers rewrote many. Write each entry from this floor's own things. No invented customs, uses or recipes the book does not teach.
- Names must be unique across the tree and the other lanes' worktrees (`.work/wt/fl-*`): `rg` every new name (items, recipes, moments, phases, places, fodder, moves) before committing; a collision is a failure.
- Own only `content/floors/N/`, `content/cards/pack-N/`, `docs/floors/N-*.md` and the floor's rows of `docs/ingredient-judgement.tsv`. Shared lines in `content/rules/battle/work-stalking.kdl`: append yours at the end of the right line only. Never edit `.git/info/exclude`. Do not push.

## Tools
Use the tools built by the integrator in `/Users/josh/d/aincrad2/.work/bin`. Set `A2_BIN=/Users/josh/d/aincrad2/.work/bin`, then run `scripts/floor-check.sh N`. Card check: `$A2_BIN/a2-cards check-cards content/cards/marches content/cards/lakes content/cards/deep-woods content/cards/bloom content/cards/iron-and-ice content/cards/old-works content/cards/last-charted content/cards/crown content/cards/pack-11 … content/cards/pack-N --world content --battle content` (list every pack-NN that exists; never pack-01); it must be clean on your floor. Import with the full recipe: `$A2_BIN/a2-cards import-cards content/cards/pack-01 content/cards/pack-04/corrected content/cards/pack-05/corrected content/cards/marches content/cards/lakes content/cards/deep-woods content/cards/old-works content/cards/iron-and-ice content/cards/bloom content/cards/last-charted content/cards/crown content/cards/pack-11 … content/cards/pack-N --into content` (never pack-02/03; delete `content/floors/N/making.kdl` before a re-import; keep only your floor's regenerated files, revert others). Run no cargo. Scratch under `.work/tmp` in your worktree. The three `*.ids.lock` files and `tests/battle/content/ids.lock` are generated: never hand-merge them (take the other side and re-import).

## Deliver
Merge `ascent-content` into your branch before you finish (shared tsv/stalking lines conflict: keep both sides). Commit in steps as Conventional Commits (`feat(content): …`, body says why); never push; never commit to ascent-content or main. Report: commits, exact check outputs, departures from the book (also written in the book's last section), what a reviewer should read hardest, what is unverified, and the exact name of your boss room.
