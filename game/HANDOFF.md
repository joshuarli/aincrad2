# Handoff: the web client prototype (game/) and the history-page work around it

Written at the end of a long session. Everything below is committed on `main`; nothing is in flight, no worktrees remain, no stash. Read this first, then `game/README.md` ('Prototype architecture') and `game/FOLIO.md` (the next task).

## Where things stand

- **The history page** (`crates/worldlab/src/report/`, `experiments/visual/`): the accepted round-three mocks are promoted into `experiments/visual/after/` and the report parity build was integrated from the other machine (`parity-integrate`). Bug fixes (report and the engine's dead-actor rule) are merged. The skills `design-review`, `bug-hunt` (with `vis lint`) and `design-parity` exist in `.claude/skills/`. Open backlog: `TODO.md` (Known report issues, protocol gaps, banner art, the body wireframe, the stale Lean theorem, "earn the numbers" for foe health).
- **The game** (`game/`, self-contained, plain HTML/CSS/JS, no build step): a working click-through client of the realm as an `External` controller. Scripted and deterministic; every number comes from real `worldlab play` runs and `content/`. Run it: open `game/index.html` (or `python3 -m http.server` inside `game/`). Deep links for any state: `index.html?tutorial=0&play=take-seat;travel:to=1;hunt:hours=1#/fight`.
- **Design direction: chosen. F, "The Open Folio"** (round three of the design review). The spec is `game/review3/f/` (13 mocks with PNGs, notes and `f.css`) and `game/review3/philosophy.md`. Rejected: A, B (the Console), C and D, E. The owner's taste, in their words: likes the Illuminated Chronicle (open book, plates, illuminated initials, sky wash, sundial) and its shop; dislikes cockpits and HUDs; wants it alive, not a toy and not a spreadsheet.
- **The live app today is NOT F yet.** It is the interim instrument version: left rail of 12 places, top strip, right day-log column, a JRPG-style focus-layout fight. It meets all the rules below and all tests pass. The folio rebuild had just been started (a shell agent was stopped before changing any file): the brief is `game/FOLIO.md`.

## The owner's hard rules for the game (all enforced by tests)

1. **No scrolling**, anywhere (page, panes, lists, modals), at 1440x900 and 1280x720; 1920x1080 uses the room.
2. **Nothing is cut:** no ellipsis, line-clamp, clipped or size-hidden text, no strings shortened by code. Density steps change type size (floor 12px), spacing, columns, never content.
3. **Nothing is revealed:** every action a visible button; no 'More' tiles/trays, no second-level menus (a fight shows all 17 moves and the aim parts at once).
4. **Lists:** what fits plus one 'All <things>' button opening a window-sized modal of every item in columns. No page counters ('8 / 34').
5. **No layout animation** (nothing slides on resize or layout change); render in place (`ui.morph`) so scroll, focus and hover never jump.
6. Tooltips/hover cards and click sheets on every name; the dead told by the name alone (muted, hollow dot, dagger); subjective only (foe health is bands plus 'Your work: N of M blows landed'); real data only; the You screen follows the simulation's accepted player sheet; the day arc (sun and moon by minute) instead of plaintext time; a banner/plate slot for place concept art (art is a TODO); a first-time tutorial with a Beginner view that can be dismissed entirely.

## Tests and tools (all green at the end of the session)

- Open in Chrome headless (`"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --window-size=1440,900 --virtual-time-budget=90000 --dump-dom file://.../game/test.html`): `test.html` (core, self, people, world, battle suites), `test-fit.html` (run at 1280x720, 1440x900 and 1920x1080), `test-layout.html` (nothing moves, no layout animation), `test-tutorial.html`, `test-battle.html`.
- `python3 scripts/visual/game_fitcheck.py`: the fit, truncation, content-parity-across-sizes and source checks at the three sizes. Run it before any commit that touches `game/`.
- `python3 scripts/visual/game_localize.py` then `python3 scripts/visual/game_index.py`: keep `game/` self-contained (icons, design tokens) and regenerate `screens.html`/`mocks.html`. `scripts/visual/game_assets.py` refreshes `game/report-style/` from the report's styles; `game_capture.py` and `game_battle_data.py` regenerate the real data (`app/data.js`, `app/data-battle.js`: never hand-edit).
- `scripts/visual/vis`: `mocks --dir game/review3/f`, `pdf --triptych game/review3` (before/candidate PDFs), `lint`, `shots --extra`. Chrome crashes with `--jobs 2` on some mocks: use `--jobs 1`. A headless `--window-size=1280,720` gives about 633px of page height: that is the browser chrome, the layout test at inner 720 is the one that counts.
- On a new machine: `vis refs --regenerate` (the reference runs are gitignored; the 90-day hash should be `438eb26b…`), then `vis page 30d`. Tools: Chrome, `odiff`, Python 3, the pinned Rust toolchain.

## Next steps (in order)

1. **Rebuild the live app as F.** Brief: `game/FOLIO.md` (it is the exact brief the stopped shell agent had). Shell first (folio frame, 12 ribbon bookmarks, left leaf = plate + day diary, right leaf = the present, the sundial at the gutter as the decision clock, gauges in the foot, new view contract with a shim so un-ported views keep rendering), then port each area to F's mocks: self (You 07, Pack 08, Shop 09, Policy, Make, Home), people (Messages 10, Tavern 11, People, Knowledge, Mind, Propose), world (Map 03, Explore, Realm, Away, Waiting, Death 12, End), battle (Fight 05: left leaf = foe plate/beat/clock/aim/log, right leaf = all 17 options as cards). Core screens: Arrival 01, Here 02, Hunt 04, Result 06, Travel, Rest, Journal. F drew 12 views plus 6 ribbons with no screen: lanes extend the same system. Use one lane per area with disjoint files (`app/views/<lane>.js`, `app-<lane>.css`, `data-<lane>.js`, `smoke-<lane>.js`) as before.
2. When the **history-page parity build** is finished on the other machine, refresh `game/report-style` (`game_assets.py`) and keep the You screen on the accepted player sheet (TODO.md has the line).
3. Backlog in `TODO.md`: banner concept art for places, the body wireframe on body-plan sheets, "earn the numbers" (foe vitality revealed by a skill/bestiary: a contract change), protocol gaps the prototype hit (`Observation.mind` empty for external controllers, no fight log or deadline in the battle request, dead relationships carry no day or cause, `set-policy` refused during a fight), the stale Lean theorem in `verification/`, and the report issues the bug sweep could not fix.

## Gotchas learned

- Lanes work well when each owns disjoint files and a shared contract is documented first (`app/router.js` header, `game/README.md`). Shared files (`index.html`, `app.css`, `ui.js`, `router.js`) have one owner at a time.
- The report styles now define `.rail`, `.card`, `.log`, `.mrow`, `.ladder`, `.pips`, `.dstrip`, `.mini`: the game's classes must not collide (the shell once broke because of this).
- A check that matches a label is brittle: when a label changes on purpose, update the check; do not weaken it.
- Design reviews: show candidates as numbered before/after in one PDF (`vis pdf --triptych`); the owner answers by view number and letter.
- Tool/brief files used by the agents lived in `.work/tmp/` (disposable, not committed). The durable ones are copied here: `game/FOLIO.md`, `game/review*/philosophy.md`, and the rules above.
