# Backlog

Deferred design and qualification context from earlier plans. The [roadmap](roadmap.md)
owns sequencing and the current task; [TODO](../TODO.md) owns prioritized findings.
Subsystem design gaps stay in their owning docs. Historical profiles and acceptance
results below need their recorded workload and revision; they are not current benchmarks.
The fact-sale accounting gap is tracked by [AINC-12](rfc/AINC-12-bundled-fact-prices.md).

## Scaling follow-ups

Measured limits and the order of work are in [SCALING](SCALING.md); what is not done:

- **A smaller event.** An event is 112 bytes (2026-12-22) with its reasons beside it, and old ones are
  sealed at about 11 bytes in runs, restored worlds and played games. Only the last two days are held in full, so little is left to gain.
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
- **Reprofile the remaining population scans.** Settled local attention uses indexed occupants;
  travelling attention still walks the local crowd. Wanted-board reads are cached, though rebuilding
  and distribution still visit players. Decision evidence uses an episode-company fast path with
  an all-player fallback; narrowing it to the actor's place previously changed output because
  episode companions can stand elsewhere. The old `observe_projection` profile is an unverified
  lead, not evidence of a current bottleneck. The known-craft relation scan is tracked in [TODO](../TODO.md).
- **Qualification after the 2026-10-26 changes.** The names ([content-cardinal](content-cardinal.md#generated-player-names)), the location
  index and [D204](DECISIONS.md#d204--record-no-learning-event-for-a-deed-tally-a-person-watches) change run
  hashes. Inputs and propagation were byte-identical on the runs compared, so stage results should
  stand, but stages A and B ([BALANCE](BALANCE.md#open)) were not re-run on the final tree.
- **A by-hand fight probe clones the whole `World`.** When live encounters are disabled,
  `wake_player` in `crates/sim/src/world.rs` uses `fights_may_wait` to probe a completed
  encounter-capable activity if someone in its group fights `ByHand`. The condition is the
  fight policy, not the controller type. Default heuristic batches spawn `Habit` and avoid
  it; explicitly configured `ByHand` players can reach it too. Probe without the clone when
  those sessions return to scope.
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

- **A good named inside a promise's terms may stand unlinked.** `bundle_words` writes "1 Barley Porridge of grade 1" into a broken promise's line,
  and the report's sheet of a person can carry the name without a link to the kind's own sheet. `no_sheet_names_a_followed_item_kind_without_linking_it`
  caught it on 2026-12-24 in a world of an unlanded change and passes on the worlds it follows today.

## Player-contract questions from the retired prototype

Settle these in the headless player contract; verify the current protocol first:

- **An act can be offered to someone the world still holds busy.** `what_is_offered_freely_can_be_done` met one on day 20 of an unlanded world (2026-12-24): every shop purchase
  was offered and then refused as `InvalidParams`, on the turn's one-minute wait and not on the purchase. It passes on today's world of that seed.
- An external controller's Mind view does not expose the native plan; the prototype
  substitutes a native twin. Define the view of a standing plan without borrowing
  another controller's private state.
- Fight requests lack a durable log and a deadline display; the prototype reconstructs
  changes between requests. Clarify policy changes while a by-hand fight is waiting.
- Death relationships lack day/cause detail, and a dead controller has no final
  observation. Decide what a final subjective view may reveal; the omniscient history
  page must not silently become a live information source.
- Keep foe health bands unless the character has earned a more precise estimate;
  any perception, bestiary or repeated-fight mechanism must preserve subjective
  information for simulated and external controllers alike.

## Deferred deep-simulation work

- **Written incidents:** guides and boards do not teach incidents.
- **Absence with a cause:** needs fresh measurements before implementation.
- **Affair evidence:** `AffairBelief` remains a separate store.
- **Broader belief-use capture:** attribution covers only route and zone-danger beliefs.
- **Expected-answer decay:** repeated refusals can suppress future proposals of that class
  indefinitely; any decay needs a design and evidence.
- **Societal impact:** the roster result changed sign between trees, briefings had no batch
  stakes, and only fixtures exercised lie-driven paths.

## Other retained acceptance

Cooking's poorest-tenth guard and demonstrated use of each extension remain in
[COOKING](COOKING.md); battle findings and the old morale-cascade bound need current
evidence under [battle status](BATTLE.md#historical-battle-qualification).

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

## Battle findings

The historical tournament and open qualification findings are in [BATTLE](BATTLE.md#historical-battle-qualification). Recheck the weapon and style tournament, floor 2–10 joint balance, use of knacks and orders, and injury distribution. Resolve the `monster-technique` export and `recall-wound` questions and verify the obsolete `craft-prosthetic` protocol description against current code.
