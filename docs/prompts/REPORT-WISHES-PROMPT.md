# Prompt: five things the history page should show

You are working in aincrad2, a deterministic Rust simulation of a death game: two hundred
people trapped in a castle of floors, each with beliefs that can be wrong, a trade, friends,
wounds and a room somewhere. A run is read through one offline HTML file,
`history.html`, written by `make run` (`worldlab world`; code in
`crates/worldlab/src/report.rs` and `crates/worldlab/src/report/`; queries in
`crates/analysis`). Read `AGENTS.md` first and obey it: determinism, no floats in the
deterministic crates, no formatters, never push, comments never cite documents or
milestones, code is dense and unformatted with very long lines (match it, never reformat).
Read `docs/worldlab.md` §9 for the page as it stands.

The page already has: a tab for each floor's fall; a four-column Floor guide with players
ranked by fighting and every recorded field, plus bestiary, places, bosses and rank
progression across floors; the economy at a glance;
chapters; notable works and things with a history; every person's
sheet with a life story, a livelihood block and what they carried; every kept fight told
blow by blow with its calculation; a codex whose tooltips state each rule with its numbers.
Everything named is a link that opens a sheet (`report/sheets.rs`).

What it does not show is below. Build all five. Each must work in the one file, follow the
floor tabs (a view is the world at that tab's moment, and an entry byte-identical across
tabs is stored once: read how `report.rs` shares entries), use no JavaScript library and no
new dependency (plain HTML, CSS and inline SVG; `report/app.js` is the page's only script),
and state mechanics and figures, never vague prose. Where something worth showing is not
recorded by the simulation, add the smallest record that makes it showable (a chronicle
kind with a template and a significance weight, or a small field with its size noted in the
memory test in `crates/sim/src/memory.rs`); never re-simulate in the report.

The owner is separately changing the fight sheet so that the blow-by-blow log is spaced
vertically by the tick each event happened at. Stay out of the fight log's layout in
`report/fight.rs` and `style.css`; take the same idea elsewhere, as below: time should be
something the reader sees, not only reads.

## 1. Time made visible: the world's timeline and each person's lifeline

- **World timeline**, under the masthead: one horizontal axis of the run's days with lanes
  for the floors (when each opened, was first stood on, when its field boss and its boss
  fell), the living (a falling line), deaths by day (ticks, heavier where many died), raids
  (called, mustered, fought), and the notable works and fights as markers. Hovering a marker
  names it; clicking opens its sheet. A floor tab shows the axis up to its moment.
- **A lifeline on every person's sheet**: the same axis for one life. Where they were, as
  coloured bands by place; level and purse as two small lines; bands for each condition
  held (wounded, infected, drunk, strained, housed); markers for what the life story tells.
  Clicking a marker scrolls to that line of the story, and each story line highlights its
  marker.
- Dead ends are visible: a life that stops, a week nothing happened in, a month in one town.

## 2. Who knew whom: relationships and groups

- On a person's sheet, the people who mattered to them, ranked by what passed between them
  and not by a count: friends made and lost, party-mates and how many fights they shared,
  who saved whom, who abandoned whom, who they traded with and owed, who refused them, who
  they housed with, who they outlived. Each row says the standing now (affinity, trust,
  whatever the relationship record keeps) and the two or three events that made it, linked.
- A small ego diagram per person (inline SVG: the person in the middle, the dozen who
  mattered around them, lines by kind and weight).
- **Groups as things with sheets**: every party that hunted together more than a few times,
  every household, every raid's company. Who, from when to when, what they did together,
  how it ended. A person's sheet links to theirs; the page lists the notable ones.

## 3. Why it happened: decisions and deaths

- The simulation keeps why each decision was taken (`worldlab why`, `worldlab trace`; the
  decision trace with candidates, scores and reasons, and each chronicle event's reasons
  citing beliefs and earlier events). The page shows almost none of it. On every life-story
  line and chronicle line that came from a decision, a "why" that opens: what the person
  believed that mattered here and whether it was true; what they were choosing between,
  with each option's score and the terms that made it up; which trait or need tipped it.
- **A death sheet for every death**: the chain that led there, backwards from the last
  blow: the fight (linked), why they were in that place, what they believed of its danger
  against what it was, who told them, what they carried and had run out of, who was with
  them and what those people did, and the earliest point at which another choice was scored
  close. Say plainly when a death followed from a false belief and whose word it was.
- If full traces are too large to keep for everyone, keep them for the decisions the page
  links to and say what the budget is.

## 4. What people knew: knowledge, rumour and its cost

- For every fact of note (a hidden place, a boss's pattern, where a key falls, that a floor
  opened, what a creature does): **how it travelled**. Who found it, who they told or sold
  it to, in what order and for how much, as a small tree by day; who never heard; who heard
  it wrong, from whom, and what acting on it cost them. The propagation record is kept
  (`propagation.bin`, `worldlab fact`); the page does not show it.
- On a person's sheet: what they knew and when they learned it, what they believed that was
  false at the tab's moment, and what they sold or gave away.
- A board of the world's knowledge: the best-kept secret, the most-sold fact, the costliest
  lie, the person most often first to know.

## 5. Where it happened: a map and place sheets

- **A schematic map of each floor** (inline SVG from the pack's places and routes: towns,
  fields, labyrinth levels as a column, boss rooms; closed ways shown closed). At the tab's
  moment: how many people are in each place, where the dead fell (heavier where more),
  which ways are open. Hovering a place shows its figures; clicking opens its sheet.
- **A sheet for every place**: what it is and what lives there, with the numbers; who hunted
  there most; deaths there and of what; what was found there (chests, hidden ways, vistas,
  waters and their catches); what is sold and lived in there; its own chronicle; and how
  dangerous people believed it against how dangerous it was.
- Traffic over time: for the floor, a small strip of where the population was by week.

## Rules of work

- Tests in `crates/worldlab/src/report/tests/` (one module per feature) and
  `crates/analysis`: each view is built from a real saved run and its figures agree with the
  world they are drawn from; every marker and row links to an entry that exists; a tab shows
  nothing later than its moment; an entry shared across tabs is stored once.
- Check by eye: `make run SEED=1`, open the page, and read it. Quote what you see in your
  report (the timeline's lanes for one run, one lifeline, one death sheet in full, one
  fact's tree, one place's sheet).
- Page size matters: say what it was and is for seed 1, and what each of the five costs.
  If one would add more than a fifth to the page, render its detail on demand from data
  already in the page rather than as markup.
- No clippy, no release builds, no formatters. At the end `make check` and
  `cargo test --workspace`; regenerate and commit locks if you add a chronicle kind.
- Commit each of the five as its own commit, in the order above, each passing its tests
  (message in a file, `git commit -F`). Never push. Update `docs/worldlab.md` §9.

## Report back

For each of the five: what it shows, quoted from a real page; what you added to the
simulation to make it possible; what it costs in page size and in state; and what the
world turned out not to record that you could not show.
