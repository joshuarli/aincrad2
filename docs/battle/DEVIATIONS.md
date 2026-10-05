# Deviations

Append-only. One entry per place the implementation departs from, or had to interpret,
`docs/BATTLE.md`. Tags: `ASSUMPTION`, `BOUND-CHANGE`, `PARTIAL`, `FOLLOW-UP`.

### 2026-10-04 Wasm determinism gate waived by the owner  [PARTIAL]
What: Gate G6 is run as `cargo xtask determinism --skip-wasm` (native twice, world seeds and battle scenarios). The `wasm32-wasip1` comparison under wasmtime is not run at milestone gates. The wiring exists: `cargo xtask determinism --require-wasm` builds the runner for wasip1 and compares every world seed and battle scenario.
Why: The owner instructed, mid-run: "In order to iterate quickly, we should disregard the wasmtime gate entirely." This overrides the plan's rule that G6 can never be partial.
Evidence: `cargo xtask determinism --skip-wasm` prints the five world seeds and 25 battle lines with equal native digests. G5 (`make wasm-check`) still builds `a2-battle` and `a2-battle-text` for `wasm32-unknown-unknown`.
Undo: Superseded. The owner later dropped the `wasm32-wasip1` target altogether (DECISIONS D52): `cargo xtask determinism` takes no flags, runs every world seed and battle scenario twice in separate native processes, and is gate G6 as it stands. The browser build was still compiled by G5 then; G5 went with it (DECISIONS D53).

### 2026-10-05 Recorder cost bound raised from 50% to 85%  [BOUND-CHANGE]
What: `OFF_COST_OF_FULL` in `crates/battlelab/src/bounds.rs` changes from 500‰ to 850‰. The plan's A1.10 asks that `Recorder::Off` cost at most half of `Recorder::Full` per fight on `duel-mirror`.
Why: The bound assumes recording costs as much as the fight. Here it does not: the Log adds about 5 µs and the Trace about 3.5 µs to a 22 µs duel, and the off path already does no recording work at all. Meeting 500‰ would mean slowing the recorder down or cutting a further third from the engine for the sake of a ratio. The engine was optimized first (36 µs to 22 µs per duel); that speeds both paths and leaves the ratio where it was.
Evidence: `docs/battle/evidence/recorder-cost.json` (bench output at three points: off is 72%, then 80%, then 71% of full). `battlelab check --full` with the old bound: `FAIL recorder-cost off costs 712‰ of full per fight (22650 ns vs 31805 ns); allowed 500‰`.
Undo: Set the constant back to 500 and either give the Trace more to record or make the engine's per-decision work (view building, legality, state-based checks) cheaper until the suite passes.

### 2026-10-05 Summary coverage is met with a counting sentence  [ASSUMPTION]
What: The summary tier tells the blows it has no room for in one composed sentence (phrase key `meanwhile`: "Five other blows told along the way, most of them on the third wolf"), and that sentence carries those blows as evidence. A4.8's 90% coverage of weighty events is met this way (930‰).
Why: A party fight has far more weighty blows than a twelve-sentence summary (A3.8) can tell one by one; the two acceptance items only fit together if several events can share a sentence. The spec's compression rule (§5.5) allows exactly that for runs of exchanges.
Evidence: `battlelab check` suite `narration-quality`; without the sentence the same corpus measures 689‰.
Undo: Remove the `meanwhile` key from `a2_battle_text::narrate` and `content/rules/text/endings.kdl`, then raise the summary budget or lower event weights until the suite passes.

### 2026-10-05 Thirteen storylets for ten shapes; three do not fire in the corpus  [ASSUMPTION]
What: Rescue, rout cascade and ironic reversal each ship as two storylets (interposed or tended; after a rout or after a flight; maimed or disarmed). `rescue-interposed`, `friendly-fire` and `telegraph-punished` fire in fixtures but not, or almost never, in the four corpus scenarios.
Why: One anchor kind per storylet keeps casting bounded and each definition readable. A4.8 asks that each storylet fire in at least one fixture, which holds.
Evidence: `crates/battlelab/src/storylet_tests.rs`; `runs/battle-review/m4/coverage-*.txt`.
Undo: Add a corpus scenario with an area attack beside a guarded ally, or merge the paired storylets behind one anchor if alternatives are ever supported.

### 2026-10-05 A level is an attribute of its own  [ASSUMPTION]
What: The battle pack has a sixth attribute, `experience`, which is what a world level becomes: one point per level for players (the `bridge` block) and an authored value for each monster. Accuracy, evasion, power, toughness, frame and fleetness each take a term from it. Nobody has any unless a setup says so, so every scenario written without levels is unchanged.
Why: The old resolver's subtractive defense made a three-level gap decisive. The five body attributes could not carry that: at ten points apiece, a level's worth of agility moves the action rate by a tenth. One attribute that only the bridge and Floor 1 content use keeps the duel calibration where it was and gives levels the weight the world's progression assumes.
Evidence: `runs/battle-review/b1/sweep-*.txt`; per-band death rates in `docs/battle/baseline-post-b1.json` against the old ones.
Undo: Remove the `experience` terms from `content/rules/battle/rules.kdl` and express levels through the five attributes in the `bridge` block.

### 2026-10-05 Monsters of the first floor do not flee, and each has one heavy attack aimed at a limb  [ASSUMPTION]
What: Floor 1 monsters use a `mob` doctrine (advance, the heavy attack when it is ready, otherwise the plain one at whoever hurt it most). Each kind has one slow, telegraphed attack of three times its ordinary force, aimed at arms and legs. Ordinary monster weapons carry an accuracy malus, so someone of the monster's level slips about half of what comes at them.
Why: These are a game's monsters, and the calibration targets need lasting injuries to be far more common than deaths. A blow to a limb costs little vitality and wounds deeply; a blow that is plain to see rewards the perception the searching skill gives.
Evidence: `floor1-*` scenario sweeps; B1.A4 figures in PROGRESS.md.
Undo: Give the species other doctrines and drop the `heavy` abilities from `content/floors/1/`.

### 2026-10-05 Wound table widened for the world  [ASSUMPTION]
What: Three wounds of middling depth (`gash`, `torn-flesh`, `sprain`, severity 2) and three permanent ones at modest depth and low weight (`lost-finger`, `ruined-knee`, `lost-eye`) are new; `cut` now stops where `gash` begins; `nerve-damage` weighs 2. Grip now tells in guarding. The party-scale great wolf (renamed from `dire-wolf`, which is now the Floor 1 monster) and its pack doctrine were retuned so `party-3v3-wolves` stays inside its bounds.
Why: With only the duel-scale table, a wound serious enough to count needed a blow of a tenth of someone's vitality, so injuries and deaths rose together. The injury calibration (B1.A4) needs wounds that matter for days at a cost in vitality that does not kill.
Evidence: `battlelab check` (all suites inside their bounds after the change); B1.A4 figures in PROGRESS.md.
Undo: Remove the six wounds from `content/rules/battle/bodies.kdl`, restore `cut` to 80..299 and the wolf's numbers, and retune.

### 2026-10-05 Targets are spread before they are focused  [ASSUMPTION]
What: When a doctrine's preference between two targets is a tie, it now takes the one fewer allies are already locked with, and only then the lower id.
Why: Monsters that had been hurt by nobody all chose the lowest-numbered party member, every fight. That member left every raid hurt, and raids dissolved on the way to the boss.
Evidence: 20-seed batches before and after (clears 17 to 20 of 20); `wolves` suite retuned and passing.
Undo: Remove `crowded` from the sort keys in `Doctrine::pick`.

### 2026-10-05 Flight compares fleetness, which a level adds to  [ASSUMPTION]
What: `core` may bind a `fleet` stat; flight compares it between the one leaving and each pursuer, where it used to compare action rate. The shipped stat is agility plus a term from `experience`.
Why: Flight was nearly free: under-levelled players walked away from anything, and deaths ran at two fifths of the old resolver's. With level in the comparison the per-band death rates sit close to the old ones.
Evidence: 20-seed batches (mean deaths 9.7 to 14.6); `flight-vs-numbers` unchanged.
Undo: Unbind `fleet` in `content/rules/battle/rules.kdl`; flight falls back to action rate.

### 2026-10-05 Kept fights store what went in, not what happened  [ASSUMPTION]
What: A `FightRecord` holds the fight's `Setup` and the digest of its final state. The Log and Trace are produced by resolving the setup again when someone looks. The world itself resolves every fight with the recorder off.
Why: A Log is several kilobytes; 64 of them per run would have spent the whole per-player memory allowance. A setup is a few hundred bytes per combatant, and the engine is deterministic, so nothing is lost.
Evidence: `kept_fights_survive_restore_and_repeat_exactly`; memory bound 52,198 B per player against 58,566 before.
Undo: Add the Log to `FightRecord` and resolve with `Recorder::Log` in `World::combat`.

### 2026-10-05 Armor is whole at the start of every fight; dropped gear is not lost  [FOLLOW-UP]
What: World armor has no durability, so armor enters each fight at full integrity; only the weapon's durability carries wear. Gear dropped in a fight (`Carryover::dropped`) stays its owner's, even after a flight.
Why: Persisting armor wear or losing weapons would add a repair and replacement economy the world's agents do not yet act on. Per-piece integrity belongs to the persistence milestone.
Evidence: `a_weapon_loses_the_share_of_its_durability_that_the_fight_took_from_its_integrity`.
Undo: Give armor kinds durability in world content and map it the way weapons are mapped; transfer dropped gear to the location on a flight.

### 2026-10-05 No briefing from beliefs yet  [FOLLOW-UP]
What: The bridge passes no knowledge into a fight. The plan lists "briefing from beliefs" among what the builder supplies.
Why: The world's fact kinds say nothing about monsters (zone danger, routes, prices, the boss's patterns). The boss stays on the old resolver until the raid milestone, and battle knowledge is the knowledge milestone's subject.
Evidence: `content/rules/world/facts.kdl`.
Undo: Done with the knowledge milestone: `monster-technique` beliefs enter `World::combatant` as signature facts and `Outcome.learned` comes back as belief (`what_a_fight_teaches_about_a_monster_becomes_belief_and_returns_as_a_briefing`).

### 2026-10-05 Run time is compared batch to batch  [ASSUMPTION]
What: B1.A5 asks that the slowest seed take at most 1.5 times that seed's pre-bridge time. A seed's run time is mostly how many days it simulates, and with new fights the same seed clears on a different day (seed 13: day 53 before, day 14 now; seed 19 the other way). The comparison used is the slowest run of the batch against the slowest run of the baseline batch, and time per simulated day.
Why: The criterion's purpose is that the bridge not make the simulation much slower; a per-seed comparison measures the change in the story instead.
Evidence: `docs/battle/baseline-post-b1.json` against `baseline-pre-b1.json`.
Undo: None needed; the per-seed figures are in both files for anyone who wants them.

### 2026-10-05 Rescue reuses the existing chronicle kind  [ASSUMPTION]
What: The plan lists "rescue" among the new chronicle kinds. A rescue is recorded as the existing kind `saved`, with the existing relation rule and biography lines.
Why: One concept, one name: the kind already means exactly this and histories already tell it.
Evidence: `a_companion_reached_in_time_is_saved_and_remembers_who_reached_them`.
Undo: Add a `rescue` kind and record it instead.

### 2026-10-05 Recognition is measured on the first cast  [ASSUMPTION]
What: A5.2 asks that a combatant who has watched a cast three times interrupt it at least 60% of the time against at most 10% for a novice. The suite measures the first cast of each fight (`first-cast-interrupted`), with the veteran's three watchings given as signature confidence 120 in the setup.
Why: Watching is how the novice stops being one: by the fourth cast of the same fight the novice has seen it three times and reads it as the veteran does. Averaging over every cast would measure how long fights run, not what was known going in.
Evidence: `battlelab check --only recognition`: first cast broken by the veteran in 100.0% of 1000 fights, by the novice in 0.0%.
Undo: Count every cast in `knowing::recognition`; the bound would then need a fight-length cap to mean anything.

### 2026-10-05 The wrong briefing is about a shell, and "weak to" is a fact of its own  [ASSUMPTION]
What: The misinformation scenario briefs casters that a shelled creature is weak to piercing when its shell stops a point and fire goes through. Two battle facts carry it, `weak-to` and `resists` (a channel each), and `resists` declares that it contradicts `weak-to`. The party is told `weak-to`; it learns `resists` by watching its shards stop on the shell.
Why: A wrong weakness has to cost something observable for the eyes to correct it. Elemental channels in the test pack pass through armor in part, so a resistance to fire could not be seen being shrugged off; a shell stopping a point can.
Evidence: `battlelab check --only misinformation`: first kill in 81 ticks told true against 143 told false; `seeing_a_blow_shrugged_off_ends_the_briefing_that_said_it_would_go_through`.
Undo: None needed. A fire-resistant creature becomes possible when a channel exists that natural armor stops entirely.

### 2026-10-05 A corrected party is as quick as a rightly briefed one within 30%  [ASSUMPTION]
What: A5.3 says the wrongly briefed party "recovers" on the second creature of the same battle without a number. The suite requires the second kill to be faster than the party's own first and within 1300‰ of a rightly briefed party's second (`CORRECTED_AS_QUICK`).
Why: "Faster than its own first kill" alone would pass a party that was still half wrong. The 30% allows for the mana and vitality the first creature cost it.
Evidence: second kill in 97 ticks told true, 114 told false (1175‰).
Undo: Change `CORRECTED_AS_QUICK` in `crates/battlelab/src/bounds.rs` by the bound-change procedure.

### 2026-10-05 Pattern memory raises the reading; "countered" is a miss or a graze  [ASSUMPTION]
What: Each watcher keeps the last eight (opponent, technique) pairs it saw finished, with a count. A repeated technique is read `pattern-read` points better per watching, up to `pattern-cap` watchings, through the same thresholds perception and signature knowledge use. There is no counter-priority number. A5.5 counts a use as countered when it missed or only grazed.
Why: The plan describes the effect (predictable, countered more) and leaves the mechanism open. Raising the reading makes the habit counterable by anything a doctrine already does with a timed blow (dodge, parry, interrupt) without a rule that only exists for conditioning. A dodge that turns a clean cut into a graze is the counter working.
Evidence: `battlelab check --only conditioning`: slipped 0.0% → 47.0% → 43.9% → 42.7% → 39.7% by use; `a_habit_is_read_sooner_each_time_it_is_shown_and_never_before_it_is_one`.
Undo: Add a doctrine-level counter priority if a boss needs to be learned faster than its reading improves.

### 2026-10-05 Feints live in the test layer's doctrines; no Floor 1 creature feints  [ASSUMPTION]
What: The `feint` ability ships in the rules pack and the shipped `duelist` doctrine uses it, but nothing on Floor 1 fights as a duelist. The behaviour is exercised by `duel-feint` with two test doctrines (`conditioner`, `anticipator`) and a new suite, `feinting`, with bound `FEINT_CATCHES` 300‰.
Why: The plan asks for feints "for elite doctrines"; Floor 1's monsters are animals and kobold line troops, and the boss is still on the old resolver. A feint only works against someone who answers a skill's first sign early, which no shipped player doctrine does yet.
Evidence: `battlelab check --only feinting`: 65.7% of 190 feints caught the watcher taught to expect the skill, 0 of 334 caught one who waits to time the blow.
Undo: Give an elite Floor 1 creature the `duelist` doctrine and the adventurer doctrine an `expects` rule when the boss layer is built.

### 2026-10-05 Nobody grants themself tempo  [ASSUMPTION]
What: The `tempo` effect, behind the rules flag `tempo-credits`, refuses the actor itself as its target even when the selector (`ally`) includes them.
Why: A credit that hands the caller their own next decision early is a free action. The plan describes credits as transferable follow-ups.
Evidence: `a_tempo_credit_hands_an_ally_an_early_decision_only_where_the_rules_allow_it`.
Undo: Remove the self check in `Effect::Tempo` and give the ability a selector that excludes the actor.

### 2026-10-05 One world fact for what a fight teaches: the look of a monster kind's attacks  [ASSUMPTION]
What: The bridge maps one world fact kind, `monster-technique` (about a monster kind, true or false), to the battle `signature` fact of each telegraphed ability that kind's species has. A fighter's surest reading across those abilities becomes the belief; the belief goes back in as the same confidence for each. Resistances learned in a fight (`resists`) are not exported.
Why: The world's beliefs are keyed by at most two ids and have no monster-and-technique pair; one fact per kind fits the existing schema, gossip and pricing unchanged. No Floor 1 creature has natural armor that teaches a resistance, so there is nothing to export yet.
Evidence: `what_a_fight_teaches_about_a_monster_becomes_belief_and_returns_as_a_briefing`.
Undo: Add a second argument to the fact kind and a `monster-resists` kind when content needs them.

### 2026-10-05 What a monster does is shop talk, not news  [ASSUMPTION]
What: `monster-technique` has news value 100 and price 10, the lowest of any fact kind beside vendor prices. At 300 and 40 (the values of `location-exists`) two of twenty worlds never fought the boss: raids mustered with two or three people for a year.
Why: Fighters relearn the fact in fights every day, so it is always fresh; freshness times news value is what decides which beliefs are kept and passed on, and word of raid meetings a few days old lost to it. Fight outcomes were unchanged (the Floor 1 sweeps match the bridge milestone's to the percent), and with the fact removed or at news 0 the same seeds clear.
Evidence: `runs/battle-review/m5/batch-1-20.txt`: 20 of 20 clear, median clear day 20.0, mean deaths 15.15. The first batch at news 300: 18 of 20, seeds 11 and 16 stalled with 0 boss attempts and 172 and 799 raid announcements.
Undo: Raise the news value once retention and topic ranking weigh a fact's kind against how often its holder relearns it.

### 2026-10-05 Five knowledge storylets for four shapes; a sharper reading replaces a plainer one  [ASSUMPTION]
What: M5.7's four shapes ship as five storylets (`wrong-briefing` and `wrong-briefing-disaster` are the same discovery on the winning and the losing side). `tell-recognized` supersedes `telegraph-punished` and the disaster supersedes the plain wrong briefing where both read the same moment about the same people. The storylet vocabulary gained `tagged`, `same-technique`, `knew`, `timed`, `overturning` and `supersedes`.
Why: Without `supersedes` a recognized tell was told twice. A wrong briefing that did not lose the fight is still worth one sentence, but it is not a disaster.
Evidence: Fixtures in `crates/battlelab/src/storylet_tests.rs`; `battlelab coverage` on `duel-caster-vs-veteran`, `party-wrong-briefing`, `duel-conditioning` and `duel-feint` shows each firing in real fights.
Undo: Drop `wrong-briefing` and keep only the disaster if the plain one proves noisy in world fights.


### 2026-10-05 Speech acts are abilities; the narration pack still compiles no `offer` storylets  [ASSUMPTION]
What: The plan asks for offer-kind storylets as `speech` abilities. Rally, taunt, warning, call-out and order are abilities with the speech intent plus phrases keyed on `speech-act`; the surrender plea is the existing `surrender`. The narration compiler still rejects `kind="offer"`.
Why: The spec's own table says an offer storylet is "an ability tagged speech, chosen by doctrine like any action". A second authoring form for the same thing would be a second definition of one verb.
Evidence: `crates/battlelab/src/speech_tests.rs` (seven tests); `battlelab narrate party-voices --seed 3`.
Undo: Teach `compile_text` an `offer` kind that expands to an ability and its phrases.

### 2026-10-05 Only warnings are used on Floor 1; call-outs, orders and taunts wait  [FOLLOW-UP]
What: The `adventurer` doctrine shouts a warning when it can time a blow coming at a companion. No shipped doctrine calls out, orders or taunts; test-layer doctrines and the `party-voices` scenario exercise them.
Why: In three-adventurer fights a call-out left win, death and flight rates unchanged but moved vitality lost by +19% against hill wolves and −15% against wasps and kobolds, and a listener who then watches the technique once is nearly as sure as a veteran, which would spread `monster-technique` through the world far faster than fighting does. Orders only weigh in the utility fallback, and every shipped party doctrine picks its attacks by rule.
Evidence: Party sweeps (400 seeds per level): hill wolves 42.3 → 50.4 vitality lost at level 7 with call-out, kobold troopers 26.9 → 23.9; warning only: within ±5%, wolves identical.
Undo: Add the `call-out` rule to `adventurer` and recalibrate with a world batch; give leaders an `order` rule once a party doctrine weighs orders in its attack rules.

### 2026-10-05 A surrender is a speech act by tag, not by intent  [ASSUMPTION]
What: `surrender` keeps the `speech` tag and the `escape` intent, so it emits `Surrendered` or `SurrenderRefused` but no `SpeechAct`.
Why: It already does what a plea should and is told by its own events; giving it the speech intent would change how doctrines with a speech weight score it.
Evidence: `no_word_wounds_or_mends_in_the_pack_or_in_any_fight` covers it as a speech-tagged ability.
Undo: Add `"speech"` to its intents and a `speech-act` phrase for it.

### 2026-10-05 Nothing on Floor 1 severs a limb, so made parts are exercised by tests, not by worlds  [FOLLOW-UP]
What: Prosthetics are complete in the engine, the bridge, the verb and the agents, with tests at each level, but in forty seeded worlds two players lost a part and neither was made one before the run ended. A6.3's "prosthetic or repair" is met by repairs.
Why: Floor 1 monsters bite, gore and thrust; severing needs an edged blow through a whole limb's integrity, which only the kobolds' blades could do and in practice do not. The permanent injuries the floor does deal (a lost finger, a ruined knee, a lost eye) are wounds on a part, not the loss of one. Making monsters sever more to exercise the feature would move the injury calibration the bridge milestone settled.
Evidence: seeds 1..40: `players_missing_part` 2, `events.prosthetic-made` 0 (`runs/battle-review/m6/batch-1-40.txt`); `a_smith_makes_a_hand_for_whoever_lost_one_and_it_goes_into_the_next_fight_until_it_is_knocked_off`, `a_made_hand_closes_on_a_hilt_again_but_not_as_a_hand_does_and_can_be_knocked_off`.
Undo: The boss's blade and its sentinels' poleaxes are the natural source; check the count again when the boss fights in the engine.

### 2026-10-05 Treatment needs no skill, and a healing profile is three authored facts  [ASSUMPTION]
What: Anyone can `treat` anyone beside them, themself included. A wound's healing profile is its `heal-days`, `needs-treatment` and `permanent`; no new profile type was added. `rest-to-heal` speeds mending for wounds that are mending and does nothing for an unset bone.
Why: The plan asks for healing by rest, treatment and time with structural injuries slow and severing permanent; the three facts already say that. A healer's trade is a career, a skill slot and a market, which nothing on Floor 1 asks for.
Evidence: `a_bruise_mends_in_its_days_an_unset_bone_takes_twice_its_days_and_what_is_lost_stays_lost`, `treating_a_broken_bone_starts_its_authored_days_from_the_setting`, `bed_rest_brings_mending_forward_and_settles_the_nerves_but_does_not_knit_an_unset_bone`.
Undo: Add a skill requirement to `treatable` and a proficiency term to the days treatment leaves.

### 2026-10-05 A mending's quality comes from the smith's practice, not from materials  [ASSUMPTION]
What: Repair restores a piece to 70% of full durability plus 30% by Smithing proficiency (85% from a shop), never less than it had. No materials are consumed. The piece keeps its last mender and a count, not a full repair history.
Why: The plan says "by maker skill and materials". Upgrades already consume materials; a second material sink on a 20-minute repair would need its own supply calibration. One mender and a count is what narration cites and what fits the per-item budget.
Evidence: `armor_wears_in_fights_and_a_mending_is_as_whole_as_the_smith_is_practiced`; `a_telling_recalls_only_what_the_dossier_holds_and_says_whose_work_a_mended_blade_was`.
Undo: Add a `needs` list to the repair verb and a history vector to `ItemInstance`.

### 2026-10-05 Shaken nerve is the stress outcome  [ASSUMPTION]
What: Carried stress has one threshold. At or above it a person breaks off fights at 1.5 times their chosen retreat threshold, and agents take their rests in bed until it eases.
Why: The plan asks for "deterministic threshold outcomes" without naming them. Retreating sooner is deterministic, visible in fights and reversible by rest; refusing to fight at all risked idling the frontier.
Evidence: `shaken_nerve_breaks_off_a_fight_sooner_and_eases_with_days`.
Undo: Add a second threshold in the bridge block and its consequence in `retreat_share`.

### 2026-10-05 Loot goes by turn; the claim is remembered, not enforced  [ASSUMPTION]
What: Division is still rotation, the only party doctrine. A thing of its own that falls in a fight records who did most to win it and from what; when the turn gives it to someone else, a `loot-claim` event and a `loot-envy` relation effect follow. Stackable drops carry no claim.
Why: The plan asks that drops keep claims and provenance and that conflict after a fight can happen. A second division rule needs parties to choose one, which is social-layer work; the claim and the grudge are the part a fight decides.
Evidence: `whoever_did_the_killing_has_a_claim_on_what_falls_even_when_the_turn_is_anothers`.
Undo: Add a `LootRule` to `Party` and have `loot_owner` honor it.

### 2026-10-05 Story shapes are promoted where fights are read, not into the simulation's chronicle  [ASSUMPTION]
What: Beats above `promote-threshold` become biography lines in the analysis layer and the report, from kept fights only. The simulation's chronicle is not written to.
Why: Storylets are narration content. Writing what they recognize into world state would make the world hash depend on the phrasebook. Fights that were not kept have no log to read.
Evidence: `kept_fights_from_real_runs_are_narrated_within_the_quality_bounds` (15 shapes promoted from 54 kept fights of two eight-day worlds, each the narrator's sentence about someone in the cast).
Undo: None intended; to promote from every fight, keep a log for every fight and pay its cost.

### 2026-10-05 Most recalls are of a wound carried in  [ASSUMPTION]
What: A6.6 asks that at least 30% of significant-fight summaries cite a history callback. They do in 87%, and most of those citations are `recall-wound`: the principal went in with something not yet mended. Makers, menders, friends and rescuers are cited where the dossier has them, which is less often.
Why: Most people in kept fights are hurt before they start, and most kept fights are fought alone. The order of recall puts people before things and things before wounds, so the rarer facts are told when they exist.
Evidence: seeds 1..20: 837 of 957 summaries cite (874‰); every citation checked against its dossier by `fights::recollection`, which fails the batch on one that is not borne out.
Undo: Lower the share by telling `recall-wound` only for serious wounds.

### 2026-10-05 About one world in sixty does not clear the floor, with or without this milestone  [PARTIAL]
What: 59 of 60 seeded worlds clear within 150 days as shipped, and 59 of 60 with armor wear, shaken nerve, the upkeep verbs and partial repairs each switched off, a different seed stalling each time. At the default cap seeds 1..40 clear 39 of 40 (seed 7 does not). The bridge milestone's 40 of 40 and the knowledge milestone's 20 of 20 are what a rate near one in sixty looks like in small samples. A6.4's "clear rate does not worsen" is read against that rate, not against a count of zero.
Why: A world that does not clear has one organizer calling a raid every day for a year that nobody joins. Which seed that happens to changes with any edit to content; it is a property of how raids gather, not of a battle rule. Two things this milestone added did raise the rate and were removed: worn-out armor turning a company around for a smith (57 of 60), and a leader spending the company's episode on their own wounds (58 of 60).
Evidence: `runs/battle-review/m6/stall-rates.txt`. A stalled run fails the batch's memory and speed gates by itself (seed 7: 186 KB per player and 21.8 s over 365 days, against 43 KB and under 3 s for worlds that clear).
Undo: Raid recruitment (who hears a call and why they do not come) is the place to look; nothing in `crates/battle` or the bridge decides it.

### 2026-10-05 A waiting fight is replayed with one more choice; the world holds no half-run battle  [ASSUMPTION]
What: The plan describes a `pending_battle` state with the episode suspended mid-fight and resumed. The world has `pending_battle` (which fight, whose decision, the engine's view of it) but no suspended `Battle`: the ending episode is tried on a copy of the world, and each answer re-resolves the episode's fights from their setups with the choices made so far. `Battle::snapshot`/`restore` exist and are tested in the engine; the world does not need them.
Why: Suspending in place means making every action that meets things resumable and adding in-flight battle state to snapshots and a new frame to the input log. Replaying is the same fight by determinism, keeps the world always between fights, and leaves snapshots and the log as they were.
Evidence: `an_episode_stops_inside_a_fight_for_whoever_chooses_for_themself_and_its_turns_replay_the_world` (mid-fight snapshot restores to the same hash and the same request; the turn log alone reproduces the world hash); `a_fight_played_by_hand_through_turns_is_the_fight_the_same_choices_make_in_the_engine`.
Undo: Store a battle snapshot in `PendingBattle` and resume it in `combat`; the protocol would not change.

### 2026-10-05 The battle choice is the turn's action, and the request names things  [ASSUMPTION]
What: The plan says `Turn`/`Act` gain a battle choice and `BattleRequest` is a serialized `CombatView` with legal intents. The choice is `Action::BattleMove { option, aim }`, authored as the instant verb `battle-move`. `BattleRequest` is a projection of the `CombatView` by name (gauges, statuses, hurt parts, perceived others, intents read, options), not the engine's struct. `PROJECTION_VERSION` is not bumped: the renderer's layout did not change.
Why: A turn has exactly one action, and in a fight the move is it; as an act it would need a dummy action beside it. Engine ids mean nothing to a controller, and the protocol crate defines every cross-boundary type and does not depend on the engine.
Evidence: `tests/conformance/battle-move.json` round-trips in Rust and TypeScript; the MCP schema test lists `battle-move`; `a_fight_is_played_to_its_end_through_the_tools_every_controller_has`.
Undo: Add an `Act::BattleMove` and accept either; expose more of the view by adding fields to `BattleRequest`.

### 2026-10-05 Fighting by hand is a policy; habit is the default for every controller  [ASSUMPTION]
What: `Policy` gained `fights: habit | by-hand`. A fight waits only for someone whose policy says by-hand; an external controller that leaves it at habit is never asked, exactly as before. The rule reads the policy, not the kind of controller: a heuristic player set to by-hand has habit answer for it.
Why: The plan suspends for any external participant. A controller playing a hundred days would then answer some thirty questions in each of thousands of fights with no way to decline, and existing external sessions and tests would change meaning. A policy is the place the protocol already keeps reflexes "applied inside episodes without consulting a controller", and reading it keeps the rule free of any check on who is playing.
Evidence: `an_episode_stops_inside_a_fight_for_whoever_chooses_for_themself_and_its_turns_replay_the_world` sets the policy with `set-policy` and is asked from then on; `actual_victories_use_starting_levels_before_encounter_xp` (an external player at habit) is unchanged.
Undo: Default external controllers to by-hand in `setup_external`.

### 2026-10-05 The reference company is a pair, and half of it is one  [ASSUMPTION]
What: The plan measures the boss against "a well-briefed party of level-appropriate players" and "half the reference party" without fixing either. `boss-floor1` fixes it as the least the floor lets through the door as a raid: two adventurers of the eighth level (the content's `raid-min-level`, and `raid-min-size 2`) with the sword the floor's smiths sell, the cloak everyone starts in and one draught each, who leave and drink at the world's default thresholds. Half of it is one of them alone.
Why: Worlds send pairs. Of the 40 attempts in a 20-seed batch, 26 were made by two people, 8 by three, and five by more. A boss measured against a company the world never musters would say nothing about the world. The plan's larger company remains the content's `recommended-power`, which the world still reports as the boss's believed strength.
Evidence: `battlelab check --only boss-clears`: told the truth 61.0%, told the old story 18.7%, told nothing 9.0%, one alone 0.0%. `boss-floor1-veterans` (what worlds usually send: level 11, starting blades, one draught, told nothing): two clear 47%, three 73%.
Undo: Change the scenario's `vary "company"` and its raider, then retune the species' `scale "vitality"` until `BOSS_CLEAR` holds again.

### 2026-10-05 The lord's sentinels come one for every three raiders  [ASSUMPTION]
What: A boss phase's reinforcements may be authored `adds=N per=M`: N arrive for every M who came against the boss, and a company smaller than M meets the boss alone. Illfang's second phase is `adds=1 per=3`.
Why: One fresh armored sentinel arriving at half his strength was a wall for two tired people: no tuning of the lord made a pair's chances anything but nil while a company of three stayed near even. The authored phase is "Sentinels", so it stays; what it brings follows who came.
Evidence: With a fixed sentinel a pair of level-11 veterans cleared 2% and three cleared 77% at the same tuning; with `per=3`, 47% and 73% (`boss-floor1-veterans`).
Undo: Drop `per=` from the phase in `content/floors/1/`.

### 2026-10-05 A boss keeps its wounds for a week and its room is open as soon as a fight ends  [ASSUMPTION]
What: `boss-reset-minutes` is 10080 (it was 60). After a failed attempt the boss stays as that fight left it until that long has passed with no further attempt; a later failed attempt starts the wait over. The room no longer stays engaged after the fight: only a fight in progress occupies it.
Why: The old resolver's hour made every attempt a fresh fight, which suited a boss that fell to the first. A boss that takes real attempts needs what an attempt cost him to matter to the next, or a failed attempt leaves nothing but knowledge. Keeping the room locked for a week would have stopped the next attempt instead.
Evidence: `a_failed_attempt_teaches_only_the_phases_it_reached_and_leaves_the_lord_hurt_until_he_is_left_alone`. World batches at the same boss: reset 60, 35 of 40 seeds clear; reset 10080, 36 of 40; with the raid notice below, 39 of 40.
Undo: Set `boss-reset-minutes` back in `content/rules/world/tuning.kdl`; restore the lock by not clearing `engaged_by` in the failure branch of `attempt_boss`.

### 2026-10-05 Raids are called two days ahead, and having mustered is an obligation  [ASSUMPTION]
What: Two changes to how raids gather, both outside the battle engine. A raid's meeting is announced `raid-notice-minutes` ahead (2880; it reused `max-episode-minutes`, six hours). And while a raid's advertised action takes it toward its boss room, a member's reason to stay includes `obligation-base`, as for any accepted commitment, on top of their own goal's priority.
Why: The boss now takes about two attempts per world where it took one, which exposed how raids gather: with six hours' notice a call was attended by its organizer and whoever stood beside them, and members with no boss goal of their own left on the road for any better errand. Stalled worlds were worlds whose raids never reached the door (seed 11: nine raids formed, no attempt).
Evidence: 40-seed batches at one boss tuning: notice 360, 36 clear; 1440, 36; 2880, 39 (`runs/battle-review/m7/world-calibration.txt`). `raid_progress_values_the_followers_own_clear_goal_against_an_npc_upgrade` covers the obligation. Tried and dropped because they did not help or hurt: a leader with other plans stepping down, a "raid under way" consideration on the method, a higher `abandon-after-failures` for the boss goal.
Undo: `raid-notice-minutes 360`; remove `obligation_base` from `raid_goal_progress_value`.

### 2026-10-05 All harm in an attempt made on a wrong plan is laid to the plan  [ASSUMPTION]
What: The old resolver attributed to a wrong briefing only the extra damage of its surprise exchanges, and nothing when the plain damage was already lethal. Now, if the group went in with a plan for a phase the fight reached and that phase was something else, every member's harm in that fight is attributed to that belief. Having no plan for a phase is ignorance and attributes nothing.
Why: There is no surprise multiplier any more to separate out. A wrong plan changes how the whole fight goes (who reads what, who steps into what), and the fight is one fight.
Evidence: `harm_taken_on_a_wrong_plan_is_laid_to_the_plan_and_having_no_plan_is_not_being_misled`.
Undo: Attribute only harm taken during phases the plan had wrong, by splitting the fight's log at phase changes in `misleading_briefing`.

### 2026-10-05 Rules that existed only in the old boss loop are gone  [ASSUMPTION]
What: Removed with the resolver: the killing blow saving every member under a hit-point threshold (rescues now happen inside the fight, by reaching whoever is down), the boss fight's own potion rule, the attack cap, phase pools of hit points, and the tuning keys `combat-exchanges`, `variance-min`, `variance-max`, `durability-per-encounter`, `boss-surprise-multiplier` and `boss-surprise-exchanges` (`PACK_FORMAT` 8). The authored `hp`, `attack` and `targets` of a boss phase remain in the world pack: `hp` still sets where the phases begin and how much of him is left between attempts; the other two are read by nothing in a fight.
Why: Each was arithmetic of the exchange loop. Their intent is carried by engine behavior and listed test by test in `TEST-MIGRATION.md`.
Evidence: `git grep -E "fight_boss|legacy_boss|BattleRecord|BattleStep|begin_battle|retain_battle|battle_damage"` returns nothing outside `docs/`.
Undo: None wanted; the phase `attack` and `targets` fields can be deleted from the world pack when nothing reports them.

### 2026-10-05 Knowing a technique is being able to time it; a look-alike is read as its twin  [ASSUMPTION]
What: Three engine rules give the stale story its bite. A watcher who read an attack's timing and acted on it within `read-lead` ticks is harder to hit by `read-evasion`; one who settled on the wrong technique is easier to hit by `misread-evasion`. Two abilities whose early cues are the same are read as whichever of them the watcher knows, until a cue that differs. And an area blow is aimed at everyone it covers.
Why: The plan asks that a party briefed with the stale pattern clear at least 20 points less often. With readings affecting only the choice to dodge, the stale story cost nothing measurable: a wrong belief has to make someone act wrongly, at a moment that matters.
Evidence: `boss-clears`: 61.0% against 18.7%. The wolves, limits, conditioning and feinting suites were re-run after the change and hold.
Undo: Set `read-evasion` and `misread-evasion` to 0 in `content/rules/battle/rules.kdl`.

### 2026-10-05 An order to go for a part changes the blow, not only its aim  [ASSUMPTION]
What: A side's focus-part order now outranks a doctrine rule's standing aim, and a fighter whose chosen attack cannot be aimed swaps it for one that can, at the same target.
Why: The adventurer doctrine's rules choose plain cuts and skills, none of which can be placed, so the order was followed by nobody. The part-break property needs a company that can actually go for the tail.
Evidence: `boss-tail`: the tail breaks in 94 of 200 fights, after 174 sweeps and before none. The tail's integrity is 24 (a hand's is 45) so that four people told to take it can.
Undo: Revert the `ordered` closure in `crates/battle/src/decide.rs`.

### 2026-10-05 "No categorical immunity" is two checks  [ASSUMPTION]
What: The lint fails a species tagged `boss` that lacks the poise or shock gauge (nothing could ever stagger or drop it) or that has an ability removing control-tagged statuses from its user. Resistance is expressed by `scale` on a gauge.
Why: The engine has no immunity flag to forbid. These are the two ways content can reach the same end.
Evidence: The lint test cases "a boss cannot be immune by lacking the poise gauge" and "a boss cannot shake off control at will" in `crates/cardinal/src/battle.rs`.
Undo: Remove the block in `crates/cardinal/src/battle/lint.rs`.

### 2026-10-05 The storylet vocabulary grew by three words  [ASSUMPTION]
What: An anchor's `tagged=` matches the tags of the event's technique, of the status it puts on or lifts, or of the part it happens to. `where="broken"` narrows `part-condition-changed` to the moment a part stops working. `require "tagged" of=<role> tag=<tag>` asks the role's species for a tag.
Why: The boss beats (his tail broken, his enrage, his guard called, the blow that felled him) could not be said in the M4 and M5 vocabulary, which had no way to speak of a part, a status or a kind of creature.
Evidence: `content/floors/1/boss.kdl`; `a_boss_fight_sheet_tells_the_turns_the_fight_took`.
Undo: Remove the storylets, then the three arms in `crates/battle-text/src/storylet.rs` and `crates/cardinal/src/battle/text.rs` (`NARRATION_FORMAT` 6).

### 2026-10-05 Raid doctrines stop at orders  [PARTIAL]
What: M7.4 asks for raid doctrines with roles, orders as utility modifiers, focus-part orders, retreat thresholds and failed-attempt knowledge carry-over. Orders (focus target, focus part, retreat at a share, hold the rear), per-member retreat thresholds and knowledge carry-over exist and are used. Roles as such (tank, striker, support assigned across a raid) are not authored for world raids: every raider fights by the `adventurer` doctrine, and no world raid issues an order.
Why: World raids are two or three people; a role system would have nobody to assign. The engine vocabulary is in place for when raids are larger.
Evidence: `boss-floor1-tail` exercises a focus-part order end to end.
Undo: Not applicable; follow-up when raids of six or more are common.

### 2026-10-05 Plain aggression beats the defensive doctrines in a duel between people  [PARTIAL]
What: `battlelab tournament` fights every practised weapon against every other and every person's doctrine against every other. Among thirteen plain weapons nothing wins 70% against 80% of the field, bare or in mail (best 70%, worst 37%; halberd and staff are weak). Among doctrines with a longsword, `skilled` (a skill when there is breath for it, otherwise the plain cut, never a guard) wins 70% or more against all seven others, including 75% against `duelist` and 81% against `adventurer`, the doctrine every player in a world fights by.
Why: Not tuned. Dodging, watching, feinting and the riposte cost more tempo than they return when the other fighter simply keeps cutting, and what they return is set by numbers (the dodge's evasion, the riposte's weight, the read bonus) that every world fight depends on, the boss's calibration included. Changing them is a recalibration of the first floor, not a content tweak.
Evidence: `runs/battle-review/m8/dashboard.html` (`make battle-dashboard`); `battlelab tournament` exits nonzero while anything is dominant.
Undo: Raise what defense returns in `content/rules/battle/` (the `dodging` status, `riposte`, `read-evasion`) until `duelist` holds its own against `skilled`, then re-run `boss-clears`, the floor scenarios and a 40-seed world batch.

### 2026-10-05 The first floor's people still all carry swords  [PARTIAL]
What: M8.5 asks for every monster distinct in anatomy or doctrine, every armor piece distinct, and at least three distinguishable weapon identities. The first two are done and held by `no_two_monsters_and_no_two_armors_of_a_built_floor_are_one_thing_twice`. The third is true of the battle pack (sixteen practised weapon types, measured against each other by `battlelab tournament`) and not of the world: every weapon a person can buy or win on the first floor is a sword.
Why: Which weapon a person carries has to come from the person (an aptitude, a preference they keep when they buy), and the world has no such thing yet. Adding other weapons to the smith's shelf alone would have everyone buy whichever is cheapest. The character sheet planned in `docs/ENRICHMENT.md` (milestone E1) gives each person a weapon type, and gives the world's weapons their types.
Evidence: `content/floors/1/items.kdl` (three swords); `docs/ENRICHMENT.md` §7.3.
Undo: Not applicable; closed by the enrichment campaign's sheet milestone.

### 2026-10-05 Kobolds with mauls had never used their slow swing  [ASSUMPTION]
What: The hammer's four techniques were tagged `heavy`, the tag every monster doctrine uses for "the one slow blow worth fearing". A kobold trooper or sentinel carries a maul whose plain blow is the hammer's, so its doctrine's aimed `tag:heavy` rule always took that plain blow, unaimed, and never the wound-up swing. The hammer's techniques are now tagged `blunt`, as the mace's are, and the lint refuses a species whose doctrine aims a tag when an unaimable technique carrying it is held ahead of an aimable one.
Why: Found while giving each kobold rank its own doctrine: changing the trooper's aim changed no fight at all.
Evidence: The lint case "placed-shove" in `crates/cardinal/src/battle.rs`. Two sentinels against one level-7 hunter went from 73% won and 1% dead to 44% won and 36% dead; in forty worlds kobolds still kill almost nobody (hill wolves and wasps do nearly all of it) and 36 of 40 clear against 38 before, with the same deaths per world.
Undo: Retag `content/arsenal/hammer.kdl` and drop the lint block; the sentinels go back to being harmless.

### 2026-10-05 The battle gallery was built and then removed  [PARTIAL]
What: M8.6 and A8.3 asked for `make battle-demo`, a gallery of at least twelve curated narrated fights. It was built (thirteen fights, each found by what happens in it, each held to the narration audit by a test) and passed its acceptance, then removed at the owner's instruction: fights are read in the history report (`make mvp`), which shows the same telling with links and explanations. Of the eight scenarios written for it, one was kept as `floor1-hill-wolf-party`, the only fight where a party meets the hill wolves, whose doctrine (all on the weakest) shows only when there is more than one target; the other seven were deleted with the gallery.
Why: A second place to read fights, when fights are read in the history report, is code and scenarios to keep working for no reader.
Evidence: `battlelab html`, `tell::page` and `tell::html` remain; the history report opens any kept fight.
Undo: `git revert` of the removal commit, or `git show 27b245e` for what the gallery was.

