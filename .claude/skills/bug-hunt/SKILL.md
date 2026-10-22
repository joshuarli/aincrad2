---
name: bug-hunt
description: "Hunt report and engine bugs and figure disagreements headlessly across every stored sheet and tab of the history page with `vis lint`. Use before a design review or a release, or after report changes, to find a wrong plural, an ungrouped figure, a name that does not draw as dead, a fallen fighter shown alive. Skip layout, wording and taste judgments."
---

# Bug hunt

The history page holds about 1,200 sheets (30-day run; more at 90 days) as `<template data-sheet="KEY">`
beside the tabs, and a mock lane or a reviewer sees a dozen. `scripts/visual/vis lint` reads all of them
in seconds with no browser: it expands the page's fragment bank, parses each sheet and each tab's page
once, and judges them with rules in `scripts/visual/lint.py`. Every rule comes from a bug found in real
data and carries a one-line why in the code; the sweep only grows by turning new bugs into rules.

## The loop

1. **Render.** `vis page 30d` (the 90-day run has deaths and late-game sheets; lint both). `vis lint`
   reuses `.work/vis/page-<run>.html`, or renders one if there is none; `--run PAGE.html` lints any page,
   such as one rendered by another worktree's binary.
2. **Lint.** `vis lint --run 30d` (`--rule NAME` to repeat one rule, `--json` for every hit, `--limit 0`
   to print all). Output is per rule, `sheet KEY: evidence`; exit status 1 on any hit.
3. **Triage** each hit as real, by design, or a design choice. Read the sheet in the page when the
   evidence is not enough. A rule that is wrong in a context is narrowed in `lint.py` with the reason
   beside the exemption; it is never silenced.
4. **Fix real ones** by handing a bug-fix lane the hit and a failing test first. Report-only bugs
   (`crates/worldlab/src/report/`) go ahead. If the root cause is in sim, model, agent or battle, **stop and
   ask the owner**: the fix changes world hashes. A real bug nobody fixes in the session goes to
   `docs/BACKLOG.md` under "History report": the rule, one sheet key, one line of evidence, and "needs
   owner" when it is not a report fix; delete the line when it is fixed. A by-design hit is not
   recorded there: it becomes an exemption in `lint.py` with its reason. The `*-inconsistencies.md` files
   beside the mocks are drawing-time notes, not the backlog.
5. **Compound.** Reading real sheets (and design-review mocks drawn from real data, which find the
   unknown unknowns) turns up bug classes no rule knows. For each, add a rule with its real example
   as the why, run it on both pages and check it fires on that example before relying on it.

## Rules and the bug each came from

| Rule | Real example |
|---|---|
| `number_grouping` | "paid 1203 col" beside "1,203 col" |
| `plural_agreement` | "and 1 more places", "1 deaths here", "1 hands from the first" |
| `article_agreement` | "Part of a ox body" |
| `duplicate_entry` | Mio's Gifts row listed "Steady hands I" twice |
| `same_event_twice` | the lead story retold as an "Also told" row; a death on Hornet Cave told as "Fell here" and as an event |
| `dead_name_plain` | the lead story names the dead Kaito Hashimoto without the dead styling |
| `tier_consistency` | 56 of 100 people had two tiers between the front page and a floor tab |
| `dead_end_label` | footer "Work and rankings" styled as a link, no target |
| `impossible_figure` | "4 hunts · 76 won"; "9 of 8 places" |
| `fallen_but_alive` | windwasps shown fallen with bars half full; an actor attacking after its fall |
| `foreign_place_event` | a Town of Beginnings event listed on Hornet Cave |
| `repeated_phrase` | "Part of a ox body" eight times; "for 340 col" on six legs of one sale |

Mechanics sheets (glossary, gear, techniques, parts) are lean by design and exempt from the figure and
phrase rules; battle logs and ledgers repeat by nature and are exempt from `repeated_phrase`.

## Exemptions (each has its reason beside it in `lint.py`)

- `impossible_figure` skips "N of M places": a pack over its places is told "9 of 8 places" on purpose.
- `repeated_phrase` ignores "and N more", which closes every capped list.
- `same_event_twice` skips person sheets (the Life row and the Closest card restate the same breaks and
  mournings until the accepted player mocks are built; lift the exemption then), and on a place needs a
  shared non-name word, so a death and the same person's guild closing its store are not one event.
- Identical sentences are a question, not a verdict: two real events can read the same (two kills of the
  same monster on one day); the reader still cannot tell them apart, so look at the evidence first.

## State on the first full run (fresh 30-day and 90-day worlds, engine fix and report fixes merged)

Quiet on both runs: `tier_consistency`, `dead_end_label`, `foreign_place_event`, `fallen_but_alive` (the
engine fix holds across the whole run), `impossible_figure`. Real and still open: ungrouped figures in
the floor guide, repeated ledger rows, article/plural slips, the same line told twice on union and why
sheets, injuries listed twice on person sheets, the dead named plain in ledger rows and death/why prose.
Render pages from regenerated runs (`vis refs --regenerate`, then `vis page`): a page from a run that
predates an engine fix reports bugs the code no longer has.

## What it cannot catch

Wording, whether a tier means what the owner wants, layout and look: those are judgment, and the
design review's mock-drawing finds them. A hit is a question, not a verdict: `same_event_twice` on
person sheets (a Life row restated in the Closest card) and `impossible_figure` on "9 of 8 places" can be
design choices. Event-log invariants ("no event from an actor after its Died") belong in sim and battle
tests over the log, where they cover every run; the page rule `fallen_but_alive` only shows that one
reached the page.

## Gotchas

- The page stores a mention bare (`<a data-ref="p42">`); its tier, rank and dead mark are added at
  runtime from the tab's floor guide. Lint reads the markup as stored, so `tier_consistency` compares the
  floor guides and tab pages, and a sheet's own mentions carry none.
- A repeated mention inside a card is a `span.quiet`, not a link: not a dead end unless it wears `.more`.
- A sheet stored once per group of tabs is named with its group (`directory-floor [floor-1]`).
