# Handoff: the web client prototype (game/) and the history-page work around it

> Historical session record. Its next steps and test results describe that session.
> Current work is in [ROADMAP](../docs/ROADMAP.md); browser maintenance is in
> [BROWSER-PROTOTYPE](../docs/BROWSER-PROTOTYPE.md), and open issues are in
> [BACKLOG](../docs/BACKLOG.md). The H ledger and screen ports are implemented;
> the earlier F rebuild brief is retired.

Written at the end of a long session. Everything below is committed on `main`; nothing is in flight, no worktrees remain, no stash.

## Where things stand

- **The history page** (`crates/worldlab/src/report/`, `experiments/visual/`): the accepted round-three mocks are promoted into `experiments/visual/after/` and the report parity build was integrated from the other machine (`parity-integrate`). Bug fixes (report and the engine's dead-actor rule) are merged. The skills `design-review`, `bug-hunt` (with `vis lint`) and `design-parity` exist in `.claude/skills/`. Open backlog: [BACKLOG](../docs/BACKLOG.md) (Known report issues, protocol gaps, banner art, the body wireframe, the stale Lean theorem, "earn the numbers" for foe health).
- **The game** (`game/`, self-contained, plain HTML/CSS/JS, no build step): a working click-through client of the realm as an `External` controller. Scripted and deterministic; every number comes from real `worldlab play` runs and `content/`. Run it: open `game/index.html` (or `python3 -m http.server` inside `game/`). Deep links for any state: `index.html?tutorial=0&play=take-seat;travel:to=1;hunt:hours=1#/fight`.
- **Design direction: chosen. H, "The Report Ledger"** (round four, over F's open folio from round three). The spec is `game/review4/h/` (8 mocks with PNGs, notes and `h.css`) and `game/review4/philosophy.md`; F's layout (`game/review3/f/`, `game/review3/philosophy.md`) is the base it keeps: ribbons, two leaves, the sundial at the gutter, the diary, the gauges in the foot. Not chosen: A, B (the Console), C, D, E, G (the Plain Page). The owner's taste, in their words: likes the open book and the sundial; dislikes cockpits and HUDs and too many graphics; wants it alive, not a toy and not a spreadsheet.
- **The live app is the report ledger, every screen ported** (`app/router.js`, [browser architecture](../docs/BROWSER-PROTOTYPE.md#prototype-architecture)). The banner strip is the art slot (art is a TODO); lists are ledger rows under small-caps heads; chips are the report's tags; the diary is the report's day-log. Drawn to the H mocks: Here, Map, Hunt, Fight, You, Pack, Shop, Messages; the rest (Travel, Rest, Result, Journal, Policy, Make, Home, People, Tavern, Knowledge, Mind, Propose, Explore, Realm, End, Death, Arrival) follow the same system with no mock. `#/history` bounces to Death when dead (router guard); the Pack's 'All wares' modal closes on each buy.

## The owner's hard rules for the game (all enforced by tests)

1. **No scrolling**, anywhere (page, panes, lists, modals), at 1440x900 and 1280x720; 1920x1080 uses the room.
2. **Nothing is cut:** no ellipsis, line-clamp, clipped or size-hidden text, no strings shortened by code. Density steps change type size (floor 12px), spacing, columns, never content.
3. **Nothing is revealed:** every action a visible button; no 'More' tiles/trays, no second-level menus (a fight shows all 17 moves and the aim parts at once).
4. **Lists:** what fits plus one 'All <things>' button opening a window-sized modal of every item in columns. No page counters ('8 / 34').
5. **No layout animation** (nothing slides on resize or layout change); render in place (`ui.morph`) so scroll, focus and hover never jump.
6. Tooltips/hover cards and click sheets on every name; the dead told by the name alone (muted, hollow dot, dagger); subjective only (foe health is bands plus 'Your work: N of M blows landed'); real data only; the You screen follows the simulation's accepted player sheet; the day arc (sun and moon by minute) instead of plaintext time; a banner strip as the slot for place concept art (art is a TODO); a first-time tutorial with a Beginner view that can be dismissed entirely.

## Tests and tools (all green at the end of the session)

- Open in Chrome headless (`"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --window-size=1440,900 --virtual-time-budget=90000 --dump-dom file://.../game/test.html`): `test.html` (core, self, people, world, battle suites), `test-fit.html` (run at 1280x720, 1440x900 and 1920x1080), `test-layout.html` (nothing moves, no layout animation), `test-tutorial.html`, `test-battle.html`.
- `python3 scripts/visual/game_fitcheck.py`: the fit, truncation, content-parity-across-sizes and source checks at the three sizes. Run it before any commit that touches `game/`.
- `python3 scripts/visual/game_localize.py` then `python3 scripts/visual/game_index.py`: keep `game/` self-contained (icons, design tokens) and regenerate `screens.html`/`mocks.html`. `scripts/visual/game_assets.py` refreshes `game/report-style/` from the report's styles; `game_capture.py` and `game_battle_data.py` regenerate the real data (`app/data.js`, `app/data-battle.js`: never hand-edit).
- `scripts/visual/vis`: `mocks --dir game/review3/f`, `pdf --triptych game/review3` (before/candidate PDFs), `lint`, `shots --extra`. Chrome crashes with `--jobs 2` on some mocks: use `--jobs 1`. A headless `--window-size=1280,720` gives about 633px of page height: that is the browser chrome, the layout test at inner 720 is the one that counts.
- On a new machine: `vis refs --regenerate` (the reference runs are gitignored; the 90-day hash should be `438eb26b…`), then `vis page 30d`. Tools: Chrome, `odiff`, Python 3, the pinned Rust toolchain.

## Next steps (in order; superseded)

1. Look at the ledger with the owner at 1280x720 and 1920x1080 and revise against `review4/h/`.
2. When the **history-page parity build** is finished on the other machine, refresh `game/report-style` (`game_assets.py`) and keep the You screen on the accepted player sheet ([BACKLOG](../docs/BACKLOG.md) owns the open issues).
3. Backlog in [BACKLOG](../docs/BACKLOG.md): banner concept art for places, the body wireframe on body-plan sheets, "earn the numbers" (foe vitality revealed by a skill/bestiary: a contract change), protocol gaps the prototype hit (`Observation.mind` empty for external controllers, no fight log or deadline in the battle request, dead relationships carry no day or cause, `set-policy` refused during a fight), the stale Lean theorem in `verification/`, and the report issues the bug sweep could not fix.

## Gotchas learned

- Lanes work well when each owns disjoint files and a shared contract is documented first (`app/router.js` header, [browser architecture](../docs/BROWSER-PROTOTYPE.md#prototype-architecture)). Shared files (`index.html`, `app.css`, `ui.js`, `router.js`) have one owner at a time.
- The report styles now define `.rail`, `.card`, `.log`, `.mrow`, `.ladder`, `.pips`, `.dstrip`, `.mini`: the game's classes must not collide (the shell once broke because of this).
- A check that matches a label is brittle: when a label changes on purpose, update the check; do not weaken it.
- Design reviews: show candidates as numbered before/after in one PDF (`vis pdf --triptych`); the owner answers by view number and letter.
- Tool/brief files used by the agents lived in `.work/tmp/` (disposable, not committed). The durable ones are copied here: [the retired F brief](https://github.com/joshuarli/aincrad2/blob/47db304edb7bd3a387dbec8060c2c0f31811df70/game/FOLIO.md), `game/review*/philosophy.md`, and the rules above.
