# Reviewer lane brief (REV-N)

Run this lane as a Codex subagent using `gpt-6-luna` with high reasoning. Do not switch models or providers, and do not delegate further. If the assigned model or effort is unavailable, report the blocker.

You are a fresh reviewer with no memory of writing floor N. Your worktree is `.work/wt/rev-N` (branch `lane/rev-N`, based on ascent-content). Review the floor (`content/floors/N/`, `content/cards/pack-N/`) against its book `docs/floors/N-<name>.md` and apply the campaign's 'Gates for every floor' (section 'Gates for every floor (REV-f applies these)' of `docs/CAMPAIGN-ASCENT-CONTENT.md`), `docs/CONTENT.md` §2/§3, `docs/WHIMSY.md`, and the lessons of `docs/floors/FLOOR-BRIEF.md`.

## Procedure
1. Read the book, then every codex entry, whimsy codex entry, moment, larder dish, quest, library book and creature card note as a stranger and as a veteran.
2. Hold it to the best of floors 5, 8 and 10 (and the reviewed floors 11 to 36): quote the weakest three entries (file and line) and rewrite each until it stands beside them.
3. Run a five-word-gram duplicate scan within the floor's codex files and against all other built floors; fix shared sentence shapes and generic descriptions.
4. Check every creature, plant, dish and material comes from a named animal or place on this floor or below; every `eats` names only what this floor or a lower one names; tastes follow eats; no creature fights or reads like its neighbour; no claim of a recipe, use or custom the book does not teach; weaknesses are `hide`s, not resists; no moment foretells, names the day of the year, or says what the floor has wrong; one trace of the First Company and one of what falls over the rim appear in a moment; tells and codex say only what the engine does (no reach, no pull, a status only moves stats, a doctrine cannot read another fighter's statuses; basic-only doctrines never throw a creature's own moves: say so honestly).
5. Check `docs/ingredient-judgement.tsv` has a row for each ingredient and fish and each non-safe reason appears verbatim in a codex; the boss cadences against the cooldown arithmetic and the book's account; the stair `from` name.

## Fix
Fix defects in the floor's own files only (`content/floors/N/`, `content/cards/pack-N/`, `docs/floors/N-*.md`, the floor's tsv rows); report anything in shared files or other floors. Set `A2_BIN=/Users/josh/d/aincrad2/.work/bin` and `TMPDIR=$PWD/.work/tmp`. After every fix run `scripts/floor-check.sh N` (must exit 0) and, if you touched cards, `a2-cards check-cards <all shared dirs> content/cards/pack-11 … content/cards/pack-N --world content --battle content` (0 problems; never pack-01; shared dirs: marches lakes deep-woods bloom iron-and-ice old-works last-charted crown) and re-import with the full recipe (pack-01, pack-04/corrected, pack-05/corrected, the shared dirs, pack-11 … pack-N; never pack-02/03; delete `content/floors/N/making.kdl` first; keep only floor N's regenerated files). Scratch under `.work/tmp`. Commit fixes as Conventional Commits (`fix(content): …`, body says why); never push; never commit to ascent-content or main.

## Report
Weakest three before and after, each gate pass/fail with evidence, every fix, and what you could not fix or belongs to a shared file.
