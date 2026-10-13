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
- **No scrolling, as a rule.** The client is viewport-locked: nothing scrolls (page, panes, lists, tables, logs, dialogs, sidebars), at 1440x900 and at the 1280x720 minimum. Everything fits: a long list shows the items that fit and one button, 'All 34 people' or 'The whole day', that opens a viewport-sized modal of every item at once (no page numbers, no 'n / m'), categories are tabs, logs show the newest entries that fit. A headless fit test fails a build that reintroduces scroll.
- **Nothing is revealed.** Every action is a visible button: no 'More' tiles or trays, no menus that open a second level, no 'show' toggles that hide controls. A fight shows all its moves at once; a place shows all its verbs. Long lists of things (people, wares) page with an always-visible pager and a find box, never hide an action. Detail lives in hover cards and sheets, never behind a click that gates a verb.
- **Nothing is cut.** No ellipsis, line-clamp, clipped text, size-based hiding or strings shortened by code: every string shows in full at 1440x900 and 1280x720 (density steps change type size, spacing and columns, never content). Long lists show what fits plus one 'All <things>' button that opens a window-sized modal of every item in columns; there are no page counters. No layout animation: nothing slides when the window or layout changes (`html.resizing` freezes transitions). `scripts/visual/game_fitcheck.py` enforces all of this at three window sizes.
- The interface is a book (the open folio): the left leaf holds the picture of the moment and what helps in the current mode (the day's diary by default; in a fight the foe, the beat and the log), the right leaf is the present and what can be done.
- Desktop first, 1440 wide (the folio steps its metrics for 1280 x 720 and 1920 x 1080). Nothing in the client reveals what a simulated player could not see.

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

**The rules the shell enforces** (each has a test that fails when it is broken; details at the top of `app/router.js`):

1. **Nothing scrolls.** `html` and `body` do not scroll, the stage is a flex column of fixed height, and nothing may exceed its region. A list is a `ui.pager(items, {key, render})`
   (or `ui.pagedTable(head, rows, {key})`: it measures its region, shows the rows or tiles that fit and one visible button, `All <n> <noun>`, that opens a modal of every item);
   a log is a `ui.tail(items, {key, render})` (the newest lines that fit, no cursor, and the same button); `and n more` is a `ui.fold(n, {id, title, render})`. All of them keep
   their call signatures and take `noun` ('people' gives 'All 34 people'), `all` (the whole button text, e.g. 'The whole day', 'All rounds'), `title` (the modal's heading) and
   `open` (a `G.sheet` ref to open instead of the generated modal, e.g. `fight:<id>`). The modal is the sheet shell, sized to the window, with every item in as many columns as it
   takes to fit (`fitAll` tries 1..n columns), a find box over 20 items, and Esc or a click outside closes it; it never scrolls and never pages. There are no `[` / `]` / PageUp /
   PageDown keys and nothing to count. The parity digest reads the modal's full list as reachable content. Categories are `ui.tabs(tabs, key)`. Regions are flex items with `min-height: 0` (class `.fill`). Density steps down by custom
   properties (`--pad-y --nav-h --tile-h --banner-h --doll`) below 860, 760 and 700 px of window height. `test-fit.html` loads every route, a sheet, a card and the tutorial at
   1280x720, 1440x900 and 1920x1080 and fails on a scrollbar, an overflowing document, a region that holds more than it shows, or clipped content; a lane's route that is not
   fitted yet is in `PENDING` in `app/smoke-fit.js` (printed, not failing) and leaves the list when it passes. Headless:
   `Chrome --headless=new --window-size=1440,987 --dump-dom --virtual-time-budget=120000 file:///.../game/test-fit.html` (the window adds 87 px of its own chrome to the 900).
   **Nothing is cut either (the no-truncation rule).** The no-scroll rule is met by design, never by cutting content: no `text-overflow: ellipsis`, no line clamp, no word cut off by its box,
   no `display: none` or `visibility: hidden` inside a height or width media query, no type below `--t-small` (12 px), no string shortened by code. Density steps change type size, spacing,
   columns, row heights, which region a thing lives in and how a list pages; never the words. Long text lives in a region that wraps (a side panel, a wider column); short labels are
   written short at the source (a verb's detail is at most six words). `test-fit.html` fails on a computed ellipsis or clamp, a cut-off word, and clipped text in routes, sheets, cards and
   the tutorial; it prints the visible words of every route and state as `DIGEST` lines, and `scripts/visual/game_fitcheck.py` runs it at 1280x720, 1440x900 and 1920x1080, diffs the
   digests (any word missing at one size is listed), greps the source, and prints the offenders by lane.
2. **Nothing is revealed.** There is no `More`: every action is a visible button. A long list shows what fits and a visible `All <things>` button; detail is a hover card or a sheet.
   `ui.moreTile`/`ui.moreTray` are legacy (no tile, a tray that is always open) so a lane that still calls them does not break while it moves its items onto the screen.
3. **The page does not jerk.** `G.render` draws with `ui.morph`, not `innerHTML`: a node that is still there keeps its scroll, focus, hover, animation and picture. Controls are matched by
   their act, ref, ui patch or link; give a `data-key` to anything that can move within its parent (rows) and never reuse one within a parent. Entrance classes (`enter`, `fresh`)
   go only on new nodes and come off on `animationend`. Reserve space (tabular figures, fixed icon sizes, a stepper keyed `step-<key>-less|more`). `test-layout.html` measures the
   landmarks before and after acts, clicks, hovers and a whole fight and fails if the frame moves more than 1 px or a focus, a scroll position or a breathing animation is lost.
4. **Everything is a spread.** There are no layouts: the folio is two leaves, and a view returns `{title, kind, heading, plate, left, main, footL, footR, tone, shut, until}`
   (the **Folio** section below, and the header of `app/router.js`). The old `left`, `right`, `rightTitle` and `layout` props are shimmed until a lane ports its views.

## Folio (the shell, and how to port a view to it)

**What the shell is.** No app frame: the window is an open book (`app/views/folio.js`, `app-folio.css`, `app/router.js`). Twelve **ribbon bookmarks** hang from the head in three
colours (Play: Here, Map, Journal, Messages; You: You, Pack, Policy, Mind, Knowledge; World: People, Home, Realm; the open one hangs longer, Messages carries a count, each has a hover
card, a locked one shows a lock); they are real links, Tab reaches each and the arrow keys walk them. The **left leaf** is the plate of the moment and, by default, the day's
**diary** (a rail of times and dots by kind, 'The day so far' and a dashed 'Ahead today', day arrows, `The whole day` for every line); the **right leaf** is the present. The **sundial**
sits at the gutter: the day as a half circle (midnight to midnight, the sky of the hours, a brass arc for the day spent, the sun and the moon on the band), the hour large in the
middle, `Day 0 · dusk`, the weather at its left and the clock's word at its right; **the ring about the sun is the decision clock**, and clicking the dial holds or releases the
clock (the word at its right, a visible button, lets the clock run out now). The **gauges of the body** are the foot of each leaf (left: health, fatigue, stress and the conditions;
right: experience, blade, purse). The footer line is `Aincrad · the chronicle of <name>` and `Find /`, `Begin again`, `Help ?`. The sky of the hour washes the book (`body.t-dawn|day|dusk|night`,
set by the router) and the kind of the page tints its initial and its plate frame (`body.k-place|battle|player|item|start`, from the view's `tone`).

**Steps, never scale.** Metrics are custom properties on `body` (`app-folio.css`): the base is 1440 x 900; `(max-width: 1300px), (max-height: 799px)` is the 1280 x 720 step (type loses
one or two px and never goes below 12, plates become cropped banners, rows lose padding); `(min-width: 1700px) and (min-height: 1000px)` is the 1920 x 1080 step (larger type steps, and
the component lengths are the base's x 1.15). Nothing is scaled by a transform and nothing is hidden at a step: the parity digest compares the words at the three sizes.

**The view contract** (all props but `main` are optional; the exact text is at the top of `app/router.js`):

| prop | what it is |
|---|---|
| `title` | the document title (text) |
| `kind`, `heading` | the kind line above the title (`Today · floor 1 · town · danger level 0`) and the 32 px title (text or html). **Returning `heading` or `plate` marks the view as ported**: the shell draws kind, heading and the ornament, and the folio's component styles apply |
| `main` | html of the right leaf under the title: `ui.story`, runs of `ui.line`, `ui.fork`, tables. A flex column bounded by the foot; a list that may be long is a `ui.pager` / `ui.pagedTable` / `ui.tail` (`fill`), so it shows what fits and one `All <things>` button |
| `plate` | `ui.plate({place \| scene, ...})`: the picture of the moment at the head of the left leaf (none if omitted) |
| `left` | html under the plate. Omitted: `ui.diary(s)`. Give your own ('Here with you', belongings, the foe's beat and log) and put `ui.diary(s)` in it where the day belongs |
| `footL`, `footR` | `ui.gauges([...], {title})` for a foot; omitted: the body / experience, blade, purse; `false`: none |
| `tone` | `'place'` (default), `'battle'`, `'player'`, `'item'`, `'start'`: tints the initial and the plate frame |
| `until` | a minute the view is about to spend the day up to (a night's sleep): the sundial draws the stretch |
| `shut` | `'begin'` (the arrival: ribbons dimmed and not walked, sundial `not begun`) or `'end'` (a life that ended: also drained of colour) |

**The helpers** (`app/ui.js`; the classes are the mocks' own, so markup can be lifted from `review3/f/*.html` unchanged):

- `ui.plate({place, scene, tone, title, caption, ph, phc, top, art, legend, key, cls})`: the plate. `place` takes the scene by kind of place, its name and one sentence of the pack's;
  `scene` is a `ui.scenes` kind (`town field hills labyrinth boss person room gates`, a lane adds its own: `ui.scenes.shelf = (id) => '<g>...</g>'` in a 588 x 224 box);
  `ph`/`phc` are its height at the 900 and 720 steps; `art` replaces the painted scene with html (a map graph); `top` puts the legend at the top (a foe plate).
  **Art slot:** the plate is `.plate[data-banner="<place id>"][data-tone]`; concept art drops in with `--banner-image: url(...)` on that element or a rule for `[data-banner="1"]`,
  covering the scene with no layout change, and `.slotcap` names the art to make (`plate art · 588 × 224`).
- `ui.story(sentence, {sm, key})`: the story line with its illuminated initial (the first letter, in the colour of the page's kind).
- `ui.line(icon, text, chips, {sub, first, big, cur, off, ic, ico, thumb, hash | act+args | set | ref, tip, key, cls, chipIn})`: the illustrated line (a round icon plate or, with
  `thumb`, a landscape thumbnail; the line; price or cost chips). `icon` is a glyph name, a `ui.icon(slug)`, or a `ui.scene(kind, {key})`; `chips` are strings or `{text, tone}`
  (`col xp fat st ink bad good`). It is an `<a>`, a `<button data-act>` or a `<div>` by what it is given.
- `ui.fork({say, sub, answers: [{label, act, args, primary, tone}]})`: the one decision, a letter with a wax seal and its answers.
- `ui.gauges([{label, value, max, kind, text, unit, share, prev, gain: {text, tone}, purse, tip}], {title, aside})`: a foot. `kind` is a meter kind (`hp fatigue stress xp stamina focus
  morale blade`); `prev` and `gain` draw the lighter stretch and the `+400` under a bar (the result); `purse: n` is a counted figure.
- `ui.diary(s, {quiet})`: the day's diary; `G.ahead.push((s) => [{t, text | html, kind}])` adds lines to 'Ahead today' (the tavern's sessions, for the people lane).
- `ui.sect(title, body, {aside, key})`, `ui.pill(text, tone)`; and the list helpers that already existed: `ui.pager({bodyCls})`, `ui.pagedTable`, `ui.tail({tag: 'ol', bodyCls})`.

**The shim (until a lane ports its views).** A view that returns neither `heading` nor `plate` is drawn as it always was, inside the shell: its `main` fills the right leaf (it draws its
own kind line and `h1.display`, in the old vocabulary, which keeps its old look: the folio's classes are scoped under `.ported`); its old `left` and `right` panels, if it returns
any, are set side by side in the left leaf (named `.lpanel` and `.ctx` as before, the right one as the old `Log | Day` tabs), and with none the left leaf is a small plate of the place and
the diary and the right leaf is wider (a 1:2 spread, with the sundial on the fold). `bare: true` shuts the book. The focus and wide layouts are gone (`G.layouts` no longer exists).

**Worked example: porting Here** (`app/views/here.js`; the old view drew a banner, four facts, a `.now` block, a grid of verb tiles and a `split` of a people table and a minimap).

1. Say what the page is: `kind: G.placeKicker(s, p)` (`Today · floor 1 · town · danger level 0`) and `heading: ui.place(p.id)` (the name is a mention, so it has its card and sheet).
   Drop the h1, the banner and the facts strip: the title is the shell's, and a fact that matters goes in the kind line, a line's sub text or a gauge.
2. Give the left leaf its picture: `plate: ui.plate({place: p.id, ph: 220, phc: 120})`.
3. Say what is here in `left`: the people as a `ui.pager(here, {key, noun: 'people', bodyCls: 'prs', render})` of `.pr` rows under a `.lh` head (the `All 34 people` button
   sits at the head's right end by `.peoplehere`), then `ui.diary(s)`. Anything you leave out of `left` is the diary.
4. Write the right leaf as a story, one decision and illustrated lines: `ui.story(fmt.first(p.lede), {sm: true})`; the proposal as `ui.fork({say, sub, answers})`; the ways out as
   `ui.line(ui.scene(tone, {key}), 'Walk to West Field, 10 minutes.', ['a first visit', {text: '+80 XP', tone: 'xp'}], {thumb: true, act: 'travel', args: {to}})` in a `.grid2.walks`;
   what the place offers as `ui.line(glyph, 'Rest in a bunk', [{text: '10 col', tone: 'col'}], {hash: '#/rest', sub, ic, ico: '36px', chipIn: 'name'})` in a `.grid2.flowcols`
   (`style="--rows:N"`). Every action is a visible line or button; nothing is behind a click.
5. Leave the gauges alone (the defaults are the body and experience, blade, purse); give `footL`/`footR` only when the page has its own (the result shows what an hour cost under
   each bar).
6. Delete the old rules your screen no longer uses from `app-<lane>.css`. A class that exists in both vocabularies (`.carry`, `.go`, `.kind`, `.slot`, `.row`) is the folio's inside a
   ported view, so a leftover rule of the same name will fight it: `app-folio.css` has a few resets at its end for the ones the core screens met (`.ported .carry`, `.ported .gnode.go`).
7. Check it: `test-fit.html` at the three sizes (nothing scrolls, nothing is cut, the same words everywhere), `test-layout.html`, and look at it at 1440 x 900 and 1280 x 720 against the mock.

**The ribbons** are `G.nav` (`{id, label, glyph, group: 'play' | 'you' | 'world', hash, tip, count?}`); a screen that is not a ribbon hangs the one it is reached from (`G.navFor`). Shop,
Tavern and Make are lines of Here (and the Pack offers Shop and Make); Explore is on the Map and in the fields; Propose is on People. The tutorial's beginner view locks every place
except Here, Map and Pack until it ends.

**The diary** (`ui.diary`, `G.dayLog` is its old name): the left leaf's default. A header `The day so far · day 0` with previous and next arrows (`ui.state.logDay`, null is today; any
act returns it to today), then the day's entries in time order, the latest marked, then `Ahead today` (the windows of proposals that close before midnight, and what lanes add through
`G.ahead`) drawn dashed. Each entry is a time, a dot by kind (`place`, `fight`, `person`, `trade`, `rest`, `hurt`, `self`) and one sentence whose names are mentions (`ui.mentions`);
a wound is told in the rust accent; an entry that carries a fight opens the fight sheet (`ui.know.fight`: the outcome and every round). The entries are `s.feed` (state.js): `{id, t, text,
kind, hurt?, minor?, minutes?, fight?, after?}`, up to 600, so earlier days stay browsable. Every act writes one (`{feed, kind, entry}` in its outcome,
and `{entries: [...]}` for what it leaves behind: a wound, a level) and the realm writes the rest as time passes: a message arriving or lapsing, a
condition wearing off, a wound mending (`advance` in state.js); a lane may `s.feed.push({t, text, kind})` itself. Consecutive entries with the same `minor` ('wait', 'rest') fold into
one with a count ('Waited 3 hours' x3, the times in its hover card). The Journal screen is the long view (the pack's own lines for the whole life).

What a rule means and what a number is are hover cards (`data-tip`) or an `i` hint, never a paragraph. Classic `<script>` tags and one global, `G` (no ES modules, so it opens from
`file://`); routes are URL hashes (`#/here`, `#/fight`), so back/forward and links work.

**The first-time guide** (`app/tutorial.js`, `app-tutorial.css`; loaded last in `index.html`, never in `test.html`). On a first visit it starts when
the seat is taken: a six-callout tour (the sundial and its clock, the ribbons, the gauges of the body, the one thing that needs you, the diary, hover and click), then nine tasks on
Mio's first hour (answer Yuto Ito, open Travel, walk to West Field, hunt, win the fight, find it in the diary, rest at the inn, open the Pack, on your
own) that advance when the person does the real thing: a ring marks the control, a small card with an arrow stands beside it and never covers it, a
`First day` checklist collapses in the corner. State is `localStorage['aincrad-tutorial']` (`new|active|done|dismissed`), outside the run, so a new life
does not reset it. While it is active the beginner view dims the ribbons of places not yet introduced (with a lock) and shows today only in the diary, without its day arrows,
until the tour has shown it; the realm clock is held while a card waits. Every card has Skip step and Turn the
tutorial off; Esc pauses it (a `Tutorial` pill resumes); `Help ?` in the footer opens a menu (resume, restart, turn off, keyboard, about); the checklist chip and the pill stand in the footer line, at its middle. It is off for
`?tutorial=0` and any `?play=...`. The shell hooks are `G.tutorial.locked/hides/quiet` (read by `app/views/folio.js`), `data-open="menu"` (`ui.js`) and three wrapped
entry points (`G.act`, `G.render`, `G.reset`); no act, state or datum changes. `test-tutorial.html` drives it headlessly (`app/smoke-tutorial.js`).

**The fight** (`app/views/fight.js`, `app-battle.css`) is a screen with side panels (a legacy `focus` layout, drawn through the shim until the battle lane rebuilds it as the folio's fight spread) drawn as a JRPG battle in the page's language. Left panel: you (level, experience, the four gauges, what is hurt, the blade, and the belt's draughts as a tile that drinks on a click). Right panel: what is known of the foe (the pack's first sentence, what your fights showed, the cue now), then the fight's log as a `ui.tail` of the report's rounds (`report-style/battle.css`: one move to a line, mentions, damage and wounds coloured; older rounds are 'earlier', and the sheet in the day log has them all). Centre: a message window (the last beat), the scene (the foe's art, its health in bands as the person perceives it, what is hurt, and its parts always visible as buttons to aim at), the clock (the move under the cursor as startup, resolve and recovery against the blow's `lands in N`), and the command window: every move a visible button in five columns (Strike, Pace, Defend, Help, Leave) with its cost chips, then the description of the one under the cursor (arrows move over the grid, Enter confirms, 1-9 and a-h jump, `,` and `.` step the aim; a hover or focus moves the cursor without a redraw). Every move's cost, timing, power and effect are the battle pack's own (`app/data-battle.js`, GENERATED by `scripts/visual/game_battle_data.py` from `content/arsenal/*.kdl`, `content/rules/battle/actions.kdl` and `statuses.kdl`); what the person's own fights showed of it is counted from this life's rounds and the captured exchanges, and a move never tried says so. LAYOUT CONTRACT: every region has a fixed height for the window height (custom properties on `.bt`, stepped at 860, 760 and 700 px), the scene takes what is left, and what changes inside a region has a reserved slot, so nothing moves, resizes, scrolls or clips; `test-battle.html` (`app/smoke-battle-layout.js`) holds it at 1280x720, 1440x900 and 1920x1080. The tour's hooks are `data-tour="move-menu"`, `"move-slash"` and `"battle-log"`.

**Vibrancy** (the shell's light, colour and motion; no words). `ui.dayArc(t, {size: 'small'|'log'|'large', key, windows, until, clock})` is a half circle of sky:
the sun crosses it 06:00 to 18:00, the moon the same arc 18:00 to 06:00, the dome tinted dawn, day, dusk or night from the tokens (`--col`, `--accent`,
`--c-player`, `--ink`, `--surface` with `color-mix`), stars at night, open proposal windows laid on the rim, a ring round the body for the decision clock, and
for a sleep to come (`until`) the stretch of sky it crosses with a dashed ghost body. It is no longer in the shell (the sundial is its own drawing) and stays for a lane that wants a small arc. Bodies, rings
and counted figures (`ui.counted`, the dials) are drawn at their last value and swept to the new one by `ui.settle()` after every draw: a registered `--a`
angle transitions the sun round the dome, `stroke-dasharray` the rings, a short `requestAnimationFrame` count the numbers. The page's head carries a faint wash
of the hour (`body[data-phase]` and `--wash`), a screen change fades in, new log entries slide in, tiles lift on hover and press, the paper-doll breathes and
tints with vitality, the one thing that needs you pulses slowly. The place's plate (`ui.plate`, above) heads the left leaf; `ui.banner(placeId, inner)` stays for a place's sheet:
`header.banner[data-banner="<place id>"][data-tone="town|field|hills|labyrinth|boss"]`, with art through `--banner-image` as on the plate.
Under `prefers-reduced-motion` every animation and transition is off and `ui.settle()` jumps to the final value.

**Nothing animates layout.** No transition or animation on width, height, min/max, grid-template-columns, flex-basis, margin, padding, gap, font-size, top/left or a layout transform
in `app.css`, `app-*.css` or a shell rule. A global guard, `html.resizing` (set by `ui.calm(ms)` on every window resize and for 200 ms after the last, and for 300 ms when a route
switches the layout), forces `transition: none !important; animation: none !important`, so a resize or a layout switch snaps. What stays is non-layout: hover and press colour,
count-ups, opacity-only entrance of new log entries and screens, the sun arc, the dials, the doll's breathing, the needs pulse and the foe's bob; all of it freezes under the guard.
`test-layout.html` fails if a shell element has a layout transition or animation, or if a resize leaves an animation running; `game_fitcheck.py` greps the CSS for a transition on a layout property.

**Where every route is reached from.** The ribbons (twelve places), the lines of Here (Travel, Hunt, Rest, Talk, Make, Relax, Buy, Wait, Home, and the walks: all visible), the Map's Explore and the realm's own guards (fight, result, death, end). Nothing is behind a click.

```
index.html            the app (script order is the load order)       test.html + app/smoke.js   scripted runs through G.act, PASS/FAIL in the DOM
app/data.js           GENERATED real data (G.data); header = provenance   app/icons.js           GENERATED object-view-box of the icons in use (G.icons)
app/ui.js             G.ui helpers, clicks, tooltips, find box            app/state.js           G.state, persistence, G.act, G.defineAct, the clock
app/acts.js           the rules of the core loop as acts                  app/router.js          hash routes, the shell, the view contract, G.nav
app/views/folio.js    the shell's parts: ribbons, sundial, diary, foot gauges, composer
app/views/*.js        one file per screen group: G.views.<id> = (s, route) => ({ title, kind, heading, plate, left, main, ... })
app.css               the old vocabulary's primitives; tokens only        app-folio.css          the open folio: shell + the mocks' components (scoped to .ported)
report-style/         the report's own tokens/base/components CSS (generated)
```

**Primitives** (documented at the top of `app/ui.js`, styled in `app.css`; a screen is built from these). The v4 pass moved them toward an
instrument; the signatures are stable, what changed is noted:

| What | Helper | Classes | Changed in v4 |
|---|---|---|---|
| verb tile | `ui.verb(label, {glyph, icon, detail, cost, tip, act+args \| hash \| set, primary, off, on, cls})` | `.vtile` (`.primary .off .on .needs .sm`), `.vgrid` | a 52px row (glyph, name, short `detail`, cost chips) instead of a 112px square; `detail` is new |
| item tile | `ui.itemTile(name, {qty, price, stat, badge, size, rarity})`, `ui.foeTile`, `ui.statOf(name)` | `.itile` (`.sm .lg .xl .foe .blank`), `.tiles` | 56px art with a `stat` chip (attack, durability, heals) as well as qty/price; 4px corners |
| person chip | `ui.personChip(id, {word})` | `.pchip`, `.chips` | plain text with the tier dot, no pill |
| table | `ui.table(head, rows, {align, cls})` | `.tbl` (hairline rows) | new |
| facts strip | `ui.facts([[k, v, cls]])` | `.facts` | now at most four, small labels |
| bar | `ui.bar(label, value, max, kind, {text})`, `ui.meter` | `.bar`, `.meter` | `ui.bar` is new |
| ring | `ui.dial({label, value, max, kind, tip, show, glyph})` | `.dial` | unchanged |
| stepper, hint, chips | `ui.stepper`, `ui.hint`, `ui.badge`, `ui.danger`, `ui.ladder` | `.stepper .hint .badge .danger .rung` | smaller; `badge` has a `stat` tone; corners 4px not pills |
| card | `ui.card({head, glyph, aside}, body)` | `.card` | quieter head |
| place graph | `ui.graph({nodes, edges, height})`, `ui.placeGraph(s, {walk})`, `ui.minimap(s)` | `.graph .gnode .gedge .gelabel` | boxed, smaller type |
| pages, tails, folds, side panels | `ui.pager`, `ui.pagedTable`, `ui.tail`, `ui.fold`, `ui.tabs`, `ui.sidePanel`, `ui.sideTabs` | `.pager .pbody .allbar .allbtn .tail .cats .sidepanel .modal[data-size=all]` | new: nothing scrolls, nothing is paged |
| buttons | `ui.btn`, `ui.primary`, `ui.link`, `ui.setUi` | `.btn` (`.quiet`) | 13px, hairline; ink is the one primary |
| names in a sentence | `ui.mentions(text)` | `.ref` | new |
| glyph | `ui.glyph(name)` | `.gl` | for state and verbs only; `prev`, `next` added |

**Hover cards and sheets.** Every name, tile and node shows the report's tip card on hover and opens a stacked "what you know" dialog on
click. Both are drawn from one record per kind (`ui.know.player|place|item|foe|trait|condition(id)` in `app/ui.js`), built only from `G.data`
and `G.state`: what this person has seen, been told or holds, with the pack's own words as the lede (cut to its first sentence, never
reworded). The card's edge takes the colour of the rarity, tier or kind; a name that shows its own title gets the facts alone, a tile
or node gets the kind and title above them; the dead's card gives the day they fell; a card is one level deep (no mention inside a card).
The sheet is the report's `.modal-layer > .modal` (880 px, each stacked one a step down and right, Esc closes the top one, a click outside
closes it, opening one already open returns to it) holding a `.kind`, a `.title`, one `.lede` sentence, at most four `.facts` and at most two
sections. Wire it by using the helper: `ui.item(name)`, `ui.place(id)`, `ui.person(id)`, `ui.foe(kind)`, `ui.trait(name)`, `ui.condition(key)`,
`ui.ref(kind, text, {id})`, the tiles above, or `data-ref="item:Herbal Draught"` (card and sheet) / `data-hover="place:1"` (card only);
`G.sheet(kind, id)` opens one from code and `?sheet=place:1;item:Herbal Draught` from a link. A plain `data-tip="Title\nline"` stays for a short
hint and wins over the record. Skills have no description in the captured data, so only gifts, flaws, aptitudes and conditions have sheets.

**One state, one door.** `G.state` is a plain JSON object kept in `sessionStorage` (`Begin again` in the footer starts over). Every
change goes through `G.act(name, args)`: it validates (a refusal is a `Failure` the screen shows, costs nothing), advances the
clock (the realm moves on: messages arrive and lapse, wounds mend, conditions run out), applies the effect, appends to the
feed/journal, saves, re-renders. A lane adds a rule with `G.defineAct('buy', (s, args, api) => {...})` (contract at the top of
`app/state.js`: mutate the working copy `s`, return `{minutes, route, feed, journal}`, `throw api.fail(kind, text)` to refuse).
While a fight waits every other act is refused, as the protocol says. Acts never touch the DOM; views never change state.

**A screen** is `G.views.<id> = (s, route) => ({ title, kind, heading, plate, left, main, ... })` (the Folio section above) returning HTML built with `G.ui.html` (escapes by
default; helpers `ui.item/place/person/foe` give names with the report's colours, tier dots and tooltips, `ui.meter`, `ui.dial`,
`ui.btn(act, args, label)`, `ui.section`, `ui.row`, `ui.now` (the one accent block), `ui.facts`; full list in `app/ui.js`).
`G.failureBox(route)` shows the refusal of the screen's own act. **Nav items** for screens nobody has built point at
`G.views` stubs (`app/views/stubs.js`) that say "not built yet" and name the static mock: a lane replaces a stub by assigning
`G.views.<id>` in its own file loaded after `stubs.js` (add the `<script>` to `index.html` and `test.html`). Open
`index.html?play=take-seat;travel:to=1;hunt:hours=1;battle-move:ability=slash` to start a run and play those acts first
(`go:route=travel` moves to a screen first so a refusal shows there; `&tip=.pchip` opens the first card of a selector; `&sheet=place:1;item:Herbal Draught` opens sheets): a click path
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

**Core slice built (v4):** Arrival, the Place, Travel (ways, minutes, the barred-gate refusal) and the Map, Hunt, an interactive Fight
(one move a turn from the real options against a frenzy boar at West Field, a dire wolf there, a hill wolf and a thornback wasp at East
Hills), the Result, Rest at the inn (and rest to heal), the Journal and the feed, the standing-policy beat (let the decision clock run
out, or click the word at the right of the sundial: the policy walks you to an inn and rests you), accepting or refusing a proposal. **Stubs:** You,
Pack, Shop, Policy, Make, Home, People, Messages, Tavern, What you know, Mind, Propose, Explore, the realm, the end screens (a
minimal Death screen tells the facts and offers a new life).

**Decisions and gaps worth knowing.** The prototype starts the person with fights by hand and `always-fight` (the pack starts them by
habit); the hunt screen flips it. `hunt 2h` to `hunt 6h` answer `invalid-params` in `worldlab play` although the simulator accepts
1..6, so the prototype hunts an hour at a time. A person who falls ends the `worldlab play` session with no last observation, so the
death screen has no real record to show beyond the vitality that led to it. Levels beyond 3 and grounds beyond West Field and East
Hills (Horunka Forest, Tolbana's watch beat) were not captured: the prototype says so when you try.
