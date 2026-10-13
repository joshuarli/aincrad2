# game/: the web client prototype, and the static mocks it is drawn from

Two things live here, and `game/` stays self-contained (nothing references a path outside it, nothing
touches the network, no build step, no dependencies):

- **`index.html` is the playable prototype**: a scripted, deterministic click-through client fed by real data
  (see "Prototype architecture"). Open it from a file or serve this folder (`python3 -m http.server`).
- **`NN-*.html` are static mocks**, drawn in the history page's design language (`docs/DESIGN-SYSTEM.md`) with
  no scripts: the visual reference for each screen (`screens.html` is the contact sheet, `mocks.html` browses them).

The client is an `External` controller like any other: it reads one subjective `Observation`
and submits one `Turn` (see `docs/protocol.md`). Nothing here may need a rule, a verb or a piece of
information that a simulated player does not have.

## What the client is

A person is dealt a character on day 0 and lives one life in a realm that does not wait: shared time is
wall-paced, and when no answer arrives the person's standing policy acts for them. Every screen answers
one question the protocol asks or one thing the person is allowed to know:

| Protocol | The client's surface |
|---|---|
| `here` (the place, who is visible, what it offers, ways out) | the Place |
| `action` (one time-consuming verb: travel, hunt, rest, explore, hang out, make, fish...) | the verb palette on the Place |
| `acts` (instant: buy, sell, equip, use, tell, propose, reply, set-policy...) | rows and buttons on the screen that owns the thing |
| `battle` (a fight waiting on this person) | the Fight |
| `self`, `mind` | You, the Mind |
| `beliefs`, `relationships`, `incidents` | What you know, People |
| `inbox`, `commitments`, `opportunities` | Messages |
| `last_outcome`, `failures` | What happened |
| the person's death, `run_end` | the end screens |

## Design language, adapted for play

- The same page: light, serif only, rules and whitespace, color only where it means something
  (rarity, tier dot, kind, gauge, outcome). One rust accent per screen marks the one thing that needs
  the person now.
- The dead are told by the name alone (muted, hollow dot, dagger). Gauges are RPG colors; karma is a
  scale, never a bar. Icons and hover tooltips stay.
- A play screen is operated, not read: it may hold buttons. A primary `.btn` is ink on paper; at most
  one per screen is primary. Everything else is a link or a `.btn.quiet`.
- One decision at a time. A screen opens with the one thing the person is deciding, shows at most four
  facts that bear on it, and puts the verbs where the decision is.
- Desktop first, 1440 wide. Nothing in the client reveals what a simulated player could not see.

## Files

- `game.css`: the shell and the few components play needs beyond `design.css`. A mock links
  `../experiments/visual/design.css` and `game.css` (and its own lane stylesheet, if any); new classes
  are proposed in the mock's notes before they reach `game.css`.
- `NN-name.html` + `NN-name.notes.md` + `NN-name.png`: one mock per screen. The notes say what the
  screen decides, the protocol it maps to, what is cut, and the one bet it makes.
- Icons are `../content/icons/*.webp` (the pack's own).

## Real data

Every name, number and sentence comes from a real run, never invented. A live observation:

```
printf 'look\nstatus\nmind\nmap\nbeliefs\nrelationships\nmessages\ncommitments\njournal 5\nquit\n' \
  | target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9
```

`--json` prints the Observation exactly as the protocol carries it (ids, not names; look names up in
`content/`). `worldlab play` accepts the verbs (`hunt 3h`, `travel`, `rest`, `set-policy`...) so a later
state (a fight waiting, a wound, a death) can be reached by playing; `help` lists them. The reference
character is Mio Nakamura (player 58, seed 1) arriving at the Town of Beginnings on day 0 at 18:00.

## Browsing the static mocks

`screens.html` lists every mock with its picture, what it decides and its bet, and `mocks.html` frames them
with a picker. Both are generated: run `python3 scripts/visual/game_index.py` after adding or re-shooting mocks
(it never writes `index.html`, the prototype).

## Shooting

`scripts/visual/vis mocks --dir game` shoots every mock in this folder (PNGs land in
`.work/vis/mock-shots-game/`; copy the final one beside the HTML) and `scripts/visual/vis pdf --sheet game`
writes one numbered contact-sheet PDF.

## Prototype architecture

Three columns at 1440: the **left rail** (nav with counts, the You card: level and XP, health/fatigue/stress dials, purse,
paper-doll of what is worn, the belt), the **centre** (the one decision) and the **context column** (what a screen puts there:
who is here, the town's offers and a mini-map on the Place; the log in a fight; then always the day strip, the decision
clock and the feed of what just happened). Classic `<script>` tags and one global, `G` (no ES modules, so it opens from
`file://`); routes are URL hashes (`#/here`, `#/fight`), so back/forward and links work.

```
index.html            the app (script order is the load order)       test.html + app/smoke.js   scripted runs through G.act, PASS/FAIL in the DOM
app/data.js           GENERATED real data (G.data); header = provenance   app/icons.js           GENERATED object-view-box of the icons in use (G.icons)
app/ui.js             G.ui helpers, clicks, tooltips, find box            app/state.js           G.state, persistence, G.act, G.defineAct, the clock
app/acts.js           the rules of the core loop as acts                  app/router.js          hash routes, the shell, the view contract, G.nav
app/views/*.js        one file per screen group: G.views.<id> = (s, route) => ({ main, right, title, bare })
app.css               layout + components; tokens only                    report-style/          the report's own tokens/base/components CSS (generated)
```

**One state, one door.** `G.state` is a plain JSON object kept in `sessionStorage` (`reset` in the strip starts over). Every
change goes through `G.act(name, args)`: it validates (a refusal is a `Failure` the screen shows, costs nothing), advances the
clock (the realm moves on: messages arrive and lapse, wounds mend, conditions run out), applies the effect, appends to the
feed/journal, saves, re-renders. A lane adds a rule with `G.defineAct('buy', (s, args, api) => {...})` (contract at the top of
`app/state.js`: mutate the working copy `s`, return `{minutes, route, feed, journal}`, `throw api.fail(kind, text)` to refuse).
While a fight waits every other act is refused, as the protocol says. Acts never touch the DOM; views never change state.

**A screen** is `G.views.<id> = (s, route) => ({ main, right, title, bare })` returning HTML built with `G.ui.html` (escapes by
default; helpers `ui.item/place/person/foe` give names with the report's colours, tier dots and tooltips, `ui.meter`, `ui.dial`,
`ui.btn(act, args, label)`, `ui.section`, `ui.row`, `ui.now` (the one accent block), `ui.facts`; full list in `app/ui.js`).
`G.failureBox(route)` shows the refusal of the screen's own act. **Nav items** for screens nobody has built point at
`G.views` stubs (`app/views/stubs.js`) that say "not built yet" and name the static mock: a lane replaces a stub by assigning
`G.views.<id>` in its own file loaded after `stubs.js` (add the `<script>` to `index.html` and `test.html`). Open
`index.html?play=take-seat;travel:to=1;hunt:hours=1;battle-move:ability=slash` to start a run and play those acts first
(`go:route=travel` moves to a screen first so a refusal shows there; `&tip=.ref` opens the first tooltip): a click path
as a link, for screenshots and bug reports.

**Real data only.** `app/data.js` is generated by `scripts/visual/game_capture.py` (read its docstring and the header of
`data.js`): it drives `target/debug/worldlab play --as 58 --seed 1 --players 100 --floors 5 --day-cap 9` (text and `--json`)
and reads the pack's own words from `content/`. Places, vendors, prices, people, messages, the four foes' exchanges
(25 strategies x 2 grounds, every request and answer), hunt takes, rests, levels are rows of what really happened, picked by
a seeded counter so a click path repeats. Never edit `data.js`; extend a capture. Run `capture` (about three minutes)
then `build`; point `WORLDLAB=` at a copy of the binary if someone may rebuild it meanwhile. After regenerating, press `reset`.

**What is reused from the history page** (`python3 scripts/visual/game_assets.py` refreshes it, so it does not rot):
`report-style/{tokens,base,components}.css` are the report's shipped stylesheet partials (names with tier dot, rarity, the dead
told by a dagger, `.meter`, `.tag`, `.phases`, `.figure`, the `.tip` card); `app/icons.js` and `icons/` are the pack's pictures cut to
what they draw by the same `object-view-box` insets the report computes from `crates/worldlab/src/report/icons/extents.txt`.
The tooltip placement in `app/ui.js` is `openTip` of `crates/worldlab/src/report/app.js` adapted by hand (a change there is a change
to port). The find box (`/`) is a small substring search over what the person has met, not the report's MiniSearch (its source is TypeScript built
with the page). Nothing of the generated history page's sheets is embedded: they hold world truth a person could not know.
The static mocks keep linking `design.css` (a snapshot of the same tokens). `scripts/visual/game_localize.py` still reports
anything in the folder that reaches outside it or the network.

**Verify.** `Chrome --headless=new --disable-gpu --virtual-time-budget=20000 --dump-dom test.html` prints PASS/FAIL lines and
`SMOKE: n passed, m failed`; shoot a screen with `--screenshot=out.png "file:///.../game/index.html?play=...#/fight"`.

**Core slice built:** Arrival, the Place, Travel (ways, minutes, the barred-gate refusal) and the Map, Hunt, an interactive Fight
(one move a turn from the real options against a frenzy boar at West Field, a dire wolf there, a hill wolf and a thornback wasp at East
Hills), the Result, Rest at the inn (and rest to heal), the Journal and the feed, the standing-policy beat (let the decision clock run
out, or press "Let the clock run out": the policy walks you to an inn and rests you), accepting or refusing a proposal. **Stubs:** You,
Pack, Shop, Policy, Make, Home, People, Messages, Tavern, What you know, Mind, Propose, Explore, the realm, the end screens (a
minimal Death screen tells the facts and offers a new life).

**Decisions and gaps worth knowing.** The prototype starts the person with fights by hand and `always-fight` (the pack starts them by
habit); the hunt screen flips it. `hunt 2h` to `hunt 6h` answer `invalid-params` in `worldlab play` although the simulator accepts
1..6, so the prototype hunts an hour at a time. A person who falls ends the `worldlab play` session with no last observation, so the
death screen has no real record to show beyond the vitality that led to it. Levels beyond 3 and grounds beyond West Field and East
Hills (Horunka Forest, Tolbana's watch beat) were not captured: the prototype says so when you try.
