# TODO

- History page, body-plan sheets (`sheet-body-*`): draw a wireframe outline of the body with the parts marked on it, where blows land, instead of only a list or strip. Owner asked for it as a later addition, not part of the current redesign build.

## Known report issues

Real, unfixed, found by `vis lint` or while drawing mocks from real runs. Delete a line when it is fixed.

- Report cannot show nerve on entering and leaving a raid: the raid sheet has only the end value, and its figures (18, 12, 10 of 100) disagree with the battle's end values (241 of 400, 68 of 100, 7 of 100). Needs the report to carry nerve at both ends (accepted raid mock draws before -> after).
- "Solitary" names two traits (the low end of Sociability, and a mark earned by breaking). Renaming one changes the content fingerprint: needs owner.
- `weapon-1` and `family-1` tell the same subject twice (same weapons, techniques and aptitude, each linking to the other); unverified after the gear lane reconciled them.
- Item sheets g212: base Attack 30 and an empty gauge against a tooltip that says Attack 17 and durability 0 of 120; unverified.
- Nerius march 11: "8 mustered" but four named.
- Figure captions name the dead as plain text, not as a dead mention: "Dale's purse" and "Sho Mori's hand" in w209279 and w2408764. They are built as plain words (figure labels).
- e14173 (90d): "100 of 90 nerve", a fighter's nerve above its maximum at the end. Battle or model: needs owner.
- A fact's "col fetched" and the knowledge board's most-sold fact give each fact of a bundled sale the whole sale's price (`analysis/src/knowledge.rs` `sold`): the price of one fact is not recorded. Needs owner (sim records a share per fact).
- Test `the_life_the_monument_and_the_sheet_name_the_one_cause_of_a_death` (a2-worldlab) fails on `main`: its test world no longer has a death with a nameable cause since the engine stopped dead actors acting. Needs a fixture that has one, or a different assertion: needs owner.

## History page parity: what the accepted mocks still lack

The page was rebuilt to `experiments/visual/after/`. These are the gaps that remain, with their cause. A cut that needs engine,
model or telling-pack changes is the owner's call (they change world hashes or the content fingerprint).

- Player sheets stay at 12.2% (busiest) and 8.3% (typical) against the 8% target, with height 1.09 and 0.96 of the mock. What is
  left is authored text, not layout: the lede ends "By the end they were a smith, level 4" and repeats the facts strip; injuries
  read "the X hurt" ten times; ties repeat the person's name instead of a pronoun. It needs three telling-pack changes
  (the `life-now` template wording, a grouped-hurt template, pronoun forms for tie tales) and a regenerated reference run.
- Battle sheets (e3962) stay at 10.7% and the boss sheet (b0) at 15.4%: the pinned fights differ in structure from the mocks'
  (one against four over eight rounds, five marches against three), not in layout. Foe cards show a vitality bar the mock's fallen
  foes do not.
- `index-places` (14.9%) and the small-wonders sheet (14.9%) differ from their mocks in how many things the world holds (63
  unvisited places against 29; nine wonders against eleven). Chapter 3 (13.2%) carries two dated lines the mock's march lacks.
- `sheet-creature-kind-92` keeps the blows strip, the doctrine row and the bare-fists row that its mock drew without, because its
  own notes call that an inconsistency with Crag Bull; its height and odiff are waived in `spec.json`.
- The person card keeps "#N in fighting" where the mock drew a bare "#33": a bare rank said nothing about what it ranked.
- Chapters no longer carry the per-line "why" mark (the accepted chapter sheets draw none), so a why sheet is reached from the
  death strip, a life's lines and the ledger, not from a chapter's lines.
- Data the mocks draw and the report does not carry: nerve at the first and last blow of a boss fight; per-day hunts at a place;
  the places ahead of an outing's deepest point; per-place signs for creatures, boss kind icons and levels; a significance
  field for the front page's "Worth noting"; per-floor Creatures, Expeditions and Raids destinations; the "that night X bled
  out" row of floor 1's fall; a dead player's health, fatigue and stress gauges.
- Telling-pack wording the lanes could not reach: the sentence of a boss's guard (`sheet-row-of-its-guard-for-every` should read
  " join, {adds} for every {adds_per} who came"), "of hunting" in the meetings line (`tables.kdl`), the item story rows
  ("It was the prize...", "At the end of the run...") and the draught's "Not draught sick" for "Healthy".
- The mocks were drawn from another world (`mocks_world` differs from the reference run), so name and number parity is waived on
  every surface. Redrawing the mocks from the current reference run would restore it.
- A page listing every march of a boss, so "and N more marches" can be a link; a sheet listing a person's facts of note, wrong
  beliefs and sales in full, so their "and N more" can be a link.
## Web client prototype (game/)

Gaps the prototype hit against the protocol, each a contract question for the owner:

- `Observation.mind` is empty for an external controller, so a person cannot read their own plan; the Mind screen shows a native twin's plan with a note. The standing plan is not in the observation either.
- A `battle` request carries no log; the fight screen composes its log from changes between requests.
- A by-hand fight has no deadline in the observation, and `set-policy` is refused while one waits.
- `relationships[].dead` carries no day or cause; after death a person gets no final observation.
- The history page spoils the world: the prototype opens its link only after death (owner to confirm).
- Prototype data covers only the Town of Beginnings, West Field and East Hills (levels 1 to 3, one starter policy); more floors need more captures (`scripts/visual/game_capture.py`).
- The +2 temper (50 col and 4 bone) was quoted but never tried; "hide units" per take is a guess; Steeped Draught lands all at once instead of over hours.
- Foe health in a fight is shown only as bands, as the protocol carries it. Design idea (needs owner and a contract change): earn the numbers. Bands by default; exact or estimated foe vitality only when something reveals it (a perception skill, a bestiary book, or fighting the same creature repeatedly: "you have learned the frenzy boar has about 90 vitality"). It keeps the information game and gives knowledge a reason to exist. Option rejected for now: expose foe vitality to every controller (it changes what simulated players decide on and the world hash).
- Game art: banner concept art for each place (a wide header image per place: the Town of Beginnings' fountain square at dusk, West Field's hedges and the mere, East Hills...), plus time-of-day and weather variants. The prototype's place headers carry a banner slot (a tinted placeholder band) so the art can drop in without a layout change.
- Game, after the history-page redesign parity build lands: refresh the game's copy of the report styles (`python3 scripts/visual/game_assets.py`, which copies `crates/worldlab/src/report/style/*.css` into `game/report-style/`) and rebuild the You screen as the accepted player sheet (`experiments/visual/after/sheet-player-busiest`: Life lines, the five-lane chart, ties, gauges, belongings, traits) in its self view; the rest of the screens adopt the new components and layouts the same way. Until then the You screen is the interim instrument version.
- Six surfaces measure above their pristine baseline on the 90-day spec gate, and their budgets were left at the baseline rather than raised: `sheet-world-timeline` (20.2% against 11.2%), `sheet-world-monument` (47.7% against 43.9%), `tab-floor-2` (20.9% against 16.6%), `overlay-tip-fallen` (32.4% against 27.2%), `sheet-world-chapter-3` (13.4% against 11.8%) and `sheet-item-g379` (19.0% against 18.5%). Their mocks were drawn from a shorter world; check them again once the mocks are redrawn from the current reference run.
- The visual harness's label check glues adjacent text nodes ("pageday", "groundshunts") and matches a word by class, so a label-word waiver is ignored for a word that also appears in another class. A few "labels missing" lines (for example `sheet-record-n29` "more") are that, not a missing label.
