# Browser prototype

**Historical.** [D222](DECISIONS.md#d222--the-tolbana-mvp-is-a-server-backed-2d-jrpg) retires this
prototype as a product direction. The active graphical client is `client/`, designed in
[TOLBANA-MVP](TOLBANA-MVP.md). This document and [game/](../game/README.md) are kept as history and for
their generators until the MVP's M8 removal; do not extend them.

The browser in [game/](../game/README.md) is a local, scripted prototype.
It plays captured scenarios through JavaScript state; it does not connect to the
Rust simulator or a live realm. Current development priority is in
[ROADMAP](ROADMAP.md); remaining browser and protocol gaps belong in
[BACKLOG](BACKLOG.md).

## Prototype architecture

The implemented design is H, the Report Ledger, from
[round four](../game/review4/philosophy.md) and its [reference screens](../game/review4/h/).
It retains the two leaves, ribbons and sundial from the earlier F design.
The F shell rebuild and the screen ports are complete.

The ledger makes the current decision visible while keeping the day's context
beside it. Use the report's typography, semantic colors and restrained rows;
place illustrations have a reserved banner slot. [DESIGN-SYSTEM](DESIGN-SYSTEM.md)
owns the report's visual language. Browser layout rules and their checks live
with the shell and tests below.

| Change | Start here |
|---|---|
| Screen, route or navigation | [router.js](../game/app/router.js), whose header owns the view contract; [here.js](../game/app/views/here.js) is a worked screen |
| Shared shell | [folio.js](../game/app/views/folio.js) and [app-folio.css](../game/app-folio.css) |
| Components, cards, sheets, lists or stable rendering | [ui.js](../game/app/ui.js) |
| Action or local state | [state.js](../game/app/state.js) and [acts.js](../game/app/acts.js) |
| First-time guide | [tutorial.js](../game/app/tutorial.js) |
| Script and style loading | [index.html](../game/index.html) and the test HTML entrypoints below |

The app uses classic scripts and one `G` global so it can open from a local file.
The HTML entrypoints each carry their own load order: adding a script or style
requires updating the relevant test entrypoints too. The shared stylesheet
vocabulary can collide with report classes; check both leaves after changing it.
The old adapter in the router and [stubs.js](../game/app/views/stubs.js) remain in
source, but their presence does not mean the screen ports are still queued.

Tooltip positioning in `ui.js` was adapted from the report's
[app.js](../crates/worldlab/src/report/app.js) by hand. Asset regeneration does
not port changes to that logic. Report sheets contain world truth, so a future
live client must obtain its knowledge through [the protocol](protocol.md).

## Reproduce a screen

Open this path relative to the repository root:

```text
game/index.html?tutorial=0&play=take-seat;travel:to=1;hunt:hours=1#/fight
```

The `play` query starts fresh, runs the named actions and holds the local clock.
Its parser and the `sheet` and `tip` inspection parameters are in
[router.js](../game/app/router.js). Use a reproducible URL with a screenshot when
reporting a prototype defect; a saved browser session is not a reproducible run.

## Refresh assets and captured data

Run generators from the repository root. Change their inputs or generator
source rather than generated outputs.

| Input changed | Generator |
|---|---|
| Report styles or icons used by the app | `python3 scripts/visual/game_assets.py` ([source](../scripts/visual/game_assets.py)) |
| Battle move definitions in the content pack | `python3 scripts/visual/game_battle_data.py` ([source](../scripts/visual/game_battle_data.py)) |
| Static mock files or screenshots | `python3 scripts/visual/game_localize.py`, then `python3 scripts/visual/game_index.py` ([localizer](../scripts/visual/game_localize.py), [index generator](../scripts/visual/game_index.py)) |

For the core captured scenarios, [build worldlab](OPERATIONS.md#try-the-laboratory-from-a-source-checkout),
then run:

```sh
WORLDLAB=target/iteration/worldlab python3 scripts/visual/game_capture.py capture
python3 scripts/visual/game_capture.py build
```

The [capture generator](../scripts/visual/game_capture.py) owns the capture
arguments and raw-cache location. It writes `game/app/data.js`; use **Begin
again** after regenerating to discard state from the previous dataset.

The other datasets have provenance in their headers:
[data-self.js](../game/app/data-self.js), [data-people.js](../game/app/data-people.js)
and [data-world.js](../game/app/data-world.js). Their complete generation tooling
is not shipped: the people generator lived in disposable scratch space. Some
scenes use reference data beyond an external controller's observation, including
the Mind screen's native-player twin; some world-end cases were never captured,
and capped fatigue rows were adjusted from preceding observations. Treat these
as prototype fixtures, not proof of current protocol behavior.

## Check a browser change

The test pages print results into the page. Use the suites relevant to the
change; shared shell or stylesheet changes need the layout and fit suites.

| Entrypoint | Coverage |
|---|---|
| [test.html](../game/test.html) | Core, self, people, world and battle actions |
| [test-fit.html](../game/test-fit.html) | Fit, clipping and reachable content at 1280×720, 1440×900 and 1920×1080 |
| [test-layout.html](../game/test-layout.html) | Stable rendering and layout motion |
| [test-tutorial.html](../game/test-tutorial.html) | Tutorial flow |
| [test-battle.html](../game/test-battle.html) | Battle layout |

`python3 scripts/visual/game_fitcheck.py` runs the fit page at all three sizes,
compares its content digests and checks source for truncation and layout
transitions. The [runner](../scripts/visual/game_fitcheck.py) currently hardcodes
the macOS Chrome application path; its advertised Chrome-path argument is not
implemented. Use the HTML test pages directly where Chrome lives elsewhere.

For visual review, [vis](../scripts/visual/vis) provides
`scripts/visual/vis mocks --dir game --jobs 1` and
`scripts/visual/vis pdf --sheet game`. The single-job setting avoids the Chrome
crashes previously encountered while shooting some mocks in parallel.
Historical decisions and test results remain in [HANDOFF](../game/HANDOFF.md)
and the review notes; they are not current test results.
