# Backlog

Deferred work and unresolved findings from earlier plans. The [roadmap](ROADMAP.md)
owns sequencing and the current task. Subsystem design gaps stay in their owning docs;
this file keeps cross-cutting acceptance work and unresolved findings from retired plans.

## Confirmed code gaps

- **Fact-sale accounting.** Each fact in a bundled sale inherits the whole sale price
  in `crates/analysis/src/knowledge.rs` (`travels`, `board`). Deduplicating the legs on
  a person's sheet does not establish a per-fact price. Define the recorded allocation
  before presenting per-fact proceeds or ranking facts by money earned.
- **The SDK fixture was edited, not run.** The one name in
  `tests/conformance/paired-hidden-worlds-v43.json` changed with the larger name pool
  ([content-cardinal §5](content-cardinal.md)); `packages/sdk/tests/bot/helpers.test.ts` reads the file
  and its tests were not run.

## Scaling follow-ups

Measured limits and the order of work are in [SCALING](SCALING.md); what is not done:

- **An `EventLog` type** behind the roughly 700 reads of the chronicle, backed first by a `Vec`, then by
  sealed segments, so a run's resident size stops growing with its length; the evaluation then streams.
- **A smaller event.** 168 to 220 bytes today (`Reason` carries a `String`); 40 to 60 is the aim.
- **The end of a metrics-only run doubles its peak.** At 2,000 people over ten floors for 60 days a worker
  holds about 1.1 GiB while simulating and peaks at 2.3 GiB in `batch_release_kernel`: the chronicle is
  unsealed into one `Vec` (cloning the resident events), then `typed_events` copies it again as story
  events, and `Index::build` indexes those. Recognising stories from a streamed read of the sealed
  chronicle, before the unseal, should bring the peak to about 1.5 GiB (estimated, not measured) and let
  more ten-floor workers run at once; `Teller::lines`, `Reader` and `Causes::new` index the unsealed
  chronicle directly and would have to stream too. Results must stay identical (seed 601 at that size
  ends on hash `3bf207ec87a30dbe…`). At 10,000 people over 20 floors for 100 days a worker holds 3.3 GiB
  simulating and about 8.6 GiB measuring, for about two minutes; a batch lets only two finished seeds
  measure at once, so six workers fit in about 31 GiB and the host's ten cores, not memory, bound a
  screen. Streaming is needed before runs of several hundred days, where one unsealed chronicle would
  pass 40 GiB.
- **Content a hundred-floor pack carries costs a ten-floor run.** The compiler keeps every built
  floor's places, items and recipes in the tables, and decisions walk them: with the same code a
  10,000-person ten-floor day on the hundred-floor content costs about six times the same day on
  the ten-floor content. A run now builds only the floors it asks for, which keeps the balance
  loop where it was; the hundred-floor world still needs its per-decision reads bounded to the
  content a person knows or can use. Profile, 2026-11-01 (10,000 people, 20 days, seed 3): the
  growth is in the mind, not the world. Review goes from 14.5 to 80.9 s (5.6 times, 124 allocation
  requests a call against 52) and decision from 30.8 to 123.9 (4.0 times, 142 against 73), while
  view 2.0, apply 2.0 and event 1.9 grow only with the decisions and the crowd. The hottest leaves
  were the map's `ways()` bitset scan behind `known_routes` (18.5 thousand samples), the cooking
  candidate walking every cooking recipe (`cookings`, `sound_in`, `makes_dish`, `public_station`,
  `ingredients_from`), `observe_facts` on the daily review, and the inventory iterator. The map scan and the
  cooking candidate are fixed (2026-11-01); what the profile leaves now is a meal's means, a perceived
  person's nerve level, cooking soundness, crafting practice and its shortfalls, and the inventory scan.
- **The floor content above ten has not been reviewed against its contracts.** Two fish declared
  their raw risk twice, sixteen floors priced their cheapest bed away from the ladder (both
  fixed); ten floors add creatures at one end of their ladder band only, upper labyrinths hide
  their stairs, and the hundredth floor has no guarded labyrinth level. That review belongs with
  the 100-floor rung runs.
- **Quadratic terms that remain at 10,000 players.** The local-attention draw of strangers, the
  `observe_projection` closure, the crime board, and `capture_decision_evidence` (narrowing it to the
  actor's place changed output; find who shares the episode and stands elsewhere first).
- **Qualification after the 2026-10-26 changes.** The names ([content-cardinal](content-cardinal.md#generated-player-names)), the location
  index and [D204](DECISIONS.md#d204--record-no-learning-event-for-a-deed-tally-a-person-watches) change run
  hashes. Inputs and propagation were byte-identical on the runs compared, so stage results should
  stand, but stages A and B ([BALANCE](BALANCE.md#open)) were not re-run on the final tree.
- **A by-hand fight probe clones the whole `World`.** For each finished travel, hunt, explore or boss
  episode where someone in the group fights `ByHand`, `advance_bounded_within` in
  `crates/sim/src/world.rs` clones the world to see whether a fight stops for a choice. Heuristic agents
  spawn `Habit` and never reach it, so it costs nothing in the headless batch path; it matters for live
  and external sessions. Probe without the clone when those return to scope.
- **Branches left unmerged.** The remotes `campaign-webgame` and `prototype/vendored-minisearch`.

## Storytelling

- **Lives without a thread.** In the 100-life reading accepted by
  [D196](DECISIONS.md#d196--accept-the-diagnostic-biographies-and-stop-the-speed-campaign), repeated
  betrayals, money losses and mourning often lack a continuing pursuit or a causal connection; the
  stronger lives show goals, skills or belief-led choices.
- **Prose.** Two vague referents (an unnamed guild on floor 4, a promise without terms on floor 5) have
  template fixes with passing render and lint tests; `worldlab prose` has not been rerun on a saved world.
- **Open wording.** Whether battle narration needs spouse or errand context, and whether insect head,
  damaging-graze and bleeding-death wording reads correctly. Daily theft streaks were observed; no rate
  limit was adopted. Other recognition and telling work belongs to [STORY](STORY.md#8-open).
- **Body-plan sheets** should show a wireframe with named parts and where blows land, not only a list.
- **Release speed** misses its budget (about 24,000,000 µs against 5,000,000); [PERF](PERF.md) owns the
  measurement. Speed is the current priority ([D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients)).

## Browser prototype

Frozen by [D206](DECISIONS.md#d206--make-the-simulation-fast-and-freeze-the-clients) until 10,000 players over 100 floors are worked out.

`game/` was a captured prototype, not proof that a live browser client supports these
contracts. It was removed at the Tolbana MVP's M8; these findings remain because the questions
outlive it. Verify the current protocol before implementing them:

- An external controller's Mind view does not expose the native plan; the prototype
  substitutes a native twin. Define the view of a standing plan without borrowing
  another controller's private state.
- Fight requests lack a durable log and a deadline display; the prototype reconstructs
  changes between requests. Clarify policy changes while a by-hand fight is waiting.
- Death relationships lack day/cause detail, and a dead controller has no final
  observation. Decide what a final subjective view may reveal; the omniscient history
  page must not silently become a live information source.
- Expand captures beyond Town of Beginnings, West Field and East Hills. Verify the
  quoted +2 temper, hide yield and draught timing instead of carrying prototype guesses
  into a live client.
- Keep foe health bands unless the character has earned a more precise estimate;
  any perception, bestiary or repeated-fight mechanism must preserve subjective
  information for simulated and external controllers alike.
- Add place banners and time/weather variants. The retired prototype copied report styles with its
  own generator; a live client must use the report's own assets directly instead.

## Other retained acceptance

Cooking's poorest-tenth guard and demonstrated use of each extension remain in
[COOKING](COOKING.md); battle findings and the old morale-cascade bound need current
evidence under [battle status](battle/STATUS.md). SDK/gateway/Harbor implementation is
complete; its closeout did not run full workspace CI or optional model trials.

## Battle expansion follow-ups

Deferred from the retired campaign ([D218](DECISIONS.md#d218--put-the-battle-expansion-ahead-of-the-speed-work));
none blocks the speed work, each needs an owner call:

- **Variant knowledge, gossip, bounty and raids.** Alphas spawn and kill within budget
  but seeing one creates no `alpha-sighted` fact, no gossip, no hunter bounty or guild
  raid target. Wire the fact through knowledge-and-social with a death-budget cap.
- **Fletching recipes and typed ammo tiers.** Arrows buy from shops; no Carpentry/Smithing
  recipe makes shafts/heads, and bodkin/broadhead exist in the battle pack with world
  kinds but no shops, tiers or balance. Add recipes, tiered shops and a sweep.
- **Daily affix draws.** Flooded-passage fires as a chance event; blacked out, echoing
  and overgrown have no daily draw. Add a per-level daily stream and ground/zone effects.
- **Persistent variant individuals.** A surviving Alpha is not the same scarred creature
  next time. Needs bridge carryover for monsters; reconsider after variants are measured.
- **The A1 screen after the later expansion commits.** Seeds 1 to 8, 500 people, five floors,
  60 days die 46 to 82 (median 64) and clear floor 5 on days 51 to 60 with one stall. The
  recorded phase4 screen (43 to 70) does not reproduce from the commit it names: a fresh build
  of `53db08306` gives 85 deaths on seed 2, not 57, and the batch's options were not saved.
  Treat 46 to 82 as the A1 baseline. On fresh seeds 421 to 440,
  stage B cleared floor 5 in 19 of 20 by day 68 against D213's 18 of 20 within 90. An
  eight-seed screen of variants disabled, halved and softened moved deaths and clear days by
  several seeds in both directions, so no variant lever is justified at that sample; re-screen
  A1 at twenty seeds before tuning the hundred-floor balance.
