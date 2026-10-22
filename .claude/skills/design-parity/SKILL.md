---
name: design-parity
description: "Build the generated history page to match the owner-accepted mocks in experiments/visual/after/, surface by surface, judged by vis gates and by looking. Use when asked to build, implement, ship or bring the page to parity with the accepted mocks, after a design-review round is closed. Skip drawing or revising mocks (design-review) and hunting data bugs (bug-hunt)."
---

# Design parity

`experiments/visual/after/` holds the mocks the owner accepted; each `NAME.notes.md` says what was cut,
merged and added and ends with an "Owner review" section (the decision and any change the owner asked
for). This skill builds `crates/worldlab/src/report/` (templates, CSS, Rust) to match them. Mocks are
drawn in `design-review`; do not redraw them here. If a mock cannot be built, say why and ask.

## Before anything (a fresh host has none of this)

- Tools: Python 3, headless Chrome or Chromium, `odiff` (`A2_ODIFF`, `PATH` or `/opt/homebrew/bin`), the
  pinned Rust toolchain. `scripts/visual/vis` needs nothing else.
- `runs/ref/` and `.work/` are not checked in. `scripts/visual/vis refs --regenerate` makes the 30-day
  and 90-day reference runs (minutes; it builds worldlab), `vis refs --verify` checks them.
- A regenerated world changes names and numbers: `vis pins --run 30d` re-points the pinned sheets in
  `spec.json`, `vis shots --run 30d` captures the page as it is. While `mocks_world` in `spec.json` differs
  from the 90-day final hash, the mocks are drawn from another world and name/number parity is waived.
- Bug fixes come first: `vis lint --run 30d` should be quiet for what was fixed, so the build does not
  re-draw a wrong figure.

## What the notes mean

- "Accepted as drawn": match the mock. "Accepted with one change": match it with that change.
- A rejected proposal was not promoted: its older mock in `after/` (or the current page, if none) stands.
- Dead players use the same layout as living players; the dead are told by the name alone (muted,
  hollow dot, dagger) and nothing else differs. There is no separate dead-player mock.
- A mock may draw something the report does not carry (a value, a per-day count). Do not fake it: build
  what the data allows, say what is missing, and ask before adding data to the report or touching
  simulation, model, agent or battle-engine code (that changes world hashes).

## The loop

1. **Cover.** Every mock in `after/` needs a surface in `spec.json` (name, kind, key, `mock_html`,
   `mock_png`); add the missing ones from `vis pins`. Re-shoot the mocks (`vis mocks`; `--force` after
   changing CSS they link) and settle any difference from the committed PNG before judging against it.
2. **Tokens first.** The classes the accepted mocks share (listed in their notes as proposals, held in
   the lane stylesheets beside them) move into `experiments/visual/design.css` and
   `docs/DESIGN-SYSTEM.md`; `vis tokens` regenerates `tokens.json`; the mocks then use `design.css`
   alone and are re-shot. Only what an accepted mock uses goes in.
3. **Lanes.** One lane per area (tabs; people sheets; world sheets; mechanics; reference pages),
   each in its own worktree `.work/wt/<name>` on its own branch, editing only
   `crates/worldlab/src/report/` and its tests. Shared partials and tokens are the integrator's.
4. **Per surface.** Build from the mock and its notes; render with `worldlab history RUN --assets
   crates/worldlab/src/report --telling content` (no rebuild; `vis page` does this); capture with
   `vis shots`; judge with `vis gates --spec`, `--conformance` and `--contract`; then look at the capture
   beside the mock (a gate cannot see a wrong picture). A failing gate is fixed, or waived in `spec.json`
   with a written reason; `vis ratchet` lowers a budget that improved.
5. **Keep the report's rules:** serif only; no disclosure widgets except a fight move's calculation;
   desktop only; no external assets; dead told by the name; battle sheets keep the full move log.
6. **Checks.** Narrow cargo tests for what changed (for example `cargo test -p a2-worldlab --lib
   report::`); never the whole workspace by default. No formatters. Conventional Commits, one commit
   per surface or tight group.
7. **Finish.** Merge the lane branches, run all gates once and `vis lint`, record deferrals in
   `docs/BACKLOG.md`, remove the worktrees, report what is built, what is deferred and why, and what you did not
   verify.

## Gotchas

- A mock renders from its HTML, `design.css` and the stylesheets it links; the capture cache keys on
  all of them. Pixel parity is a budget, not zero: judge by the label parity, heights and the picture.
- Lane worktrees share one git stash: never `git stash`; commit work in progress instead.
- A real page of tens of thousands of px (a glossary) is judged on its first screens against the mock,
  and exhaustive means every entry, ungrouped, where the owner said so.
