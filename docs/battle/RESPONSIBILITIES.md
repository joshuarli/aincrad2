# Old combat duties and their new owners

`sim::combat` does more than damage. Nothing on this list may be silently lost. A row is
ticked when its new owner has a test, and the test is named beside it.

- [x] **Exchange loop, variance, ambush first strike, searching-skill check** → Engine: timeline, pipeline, perception (searching is a perception stat)
  Tested by `searching_sharpens_perception_only_while_its_skill_is_equipped`, `an_encounter_draws_its_fight_from_the_episode_and_its_place_in_it` (`crates/sim/src/combat.rs`); the timeline and pipeline by `battlelab check`. There is no ambush any more: a searcher's keener perception lets them read a heavy blow in time to step out of it.
- [x] **Party XP, `xp_per_level`, `party_xp`, danger share and group danger, level-gap bands** → World (bridge reads `Outcome.contribution` and applies existing tuning)
  Tested by `fair_fights_pay_a_share_of_a_level_and_party_loot_rotates`, `larger_monster_groups_raise_danger_rewards`, `carrying_a_weak_member_cannot_create_xp`, `authored_group_danger_changes_encounter_xp_rewards`.
- [x] **Loot, col, drops, loot-owner rotation** → World
  Tested by `fair_fights_pay_a_share_of_a_level_and_party_loot_rotates`, `what_the_dead_carried_passes_to_those_who_held_the_field_and_never_to_those_who_ran`. Col and drops are paid for monsters that died, to those still on the field.
- [x] **Weapon durability per encounter, `durability_per_encounter`** → Carryover (per-piece integrity from hits and blocks); the tuning key is retired
  Tested by `a_weapon_loses_the_share_of_its_durability_that_the_fight_took_from_its_integrity`. The old boss loop was the key's last reader; the key went with it.
- [x] **Weapon kill counts** → `Outcome.contribution`, applied by the bridge
  Tested by `every_kill_is_counted_on_the_weapon_that_made_it`.
- [x] **Potion rule (`potion_below`); lethal damage cannot be reversed by a potion** → Doctrine and abilities; engine invariant
  Tested by `a_person_enters_a_fight_as_their_level_gear_and_policy_make_them` (the threshold reaches the doctrine), `no_draught_brings_back_the_dead_and_the_dead_strike_no_one` (`crates/battlelab/src/skill_tests.rs`).
- [x] **Retreat rule (`retreat_below`), "retreat consumes only the encounters actually fought", victory-before-retreat** → Doctrine flee plus bridge episode handling
  Tested by `a_win_that_leaves_someone_too_hurt_to_go_on_stays_a_win_and_ends_the_episode`, `breaking_off_a_fight_is_a_flight_and_ends_the_episode_without_a_win`.
- [x] **`saved_survivors` and relation effects (`party-hunt` etc.)** → Rule-level social events applied by the bridge; the boss loop's own "a kill saves whoever is below a threshold" rule is gone with it
  Tested by `a_companion_reached_in_time_is_saved_and_remembers_who_reached_them`; abandonment, a blow on an ally, mercy and surrender are applied the same way from the engine's social events.
- [x] **Death receipts with `Reason`s, `zone-danger` belief reason** → Bridge, from briefing facts and death events
  Tested by `a_lethal_fight_preserves_selected_wrong_belief_evidence`, `a_fatal_fight_is_kept_with_its_death_receipt_and_resolves_again_to_the_same_end`.
- [x] **`combat_metrics` (bands, deaths, wins) read by `analysis/metrics.rs`** → Bridge computes from `Outcome`; keys migrated (B1.9)
  Tested by `combat_metrics_count_deaths_and_wins_by_the_level_each_fighter_started_at`; the analysis keys keep their names, and `injuries.*`, `encounters.fought`, `encounters.kept`, `encounters.flights`, `encounters.rescues` are new.
- [x] **`validate_battles` and the retained-record rule (fatal, raid, boss)** → Engine invariants plus the bridge's retention rule
  Tested by `kept_fights_survive_restore_and_repeat_exactly`, `only_the_most_significant_fights_are_kept_once_the_bound_is_reached`; every invariant check resolves each kept fight again and compares its end.
- [x] **Boss occupancy ("a second group cannot engage an occupied boss"), reset timer, last-attack envy, briefed snapshot, stale patterns** → `sim::boss` (`World::attempt_boss`) around a fight resolved by the engine; the plan becomes knowledge of the pattern's techniques
  Tested in `crates/sim/src/boss.rs` by `a_second_group_cannot_engage_an_occupied_boss`, `a_failed_attempt_teaches_only_the_phases_it_reached_and_leaves_the_lord_hurt_until_he_is_left_alone`, `the_prize_goes_to_whoever_struck_the_last_blow_and_the_envy_of_it_scales_with_ambition`, `a_prize_the_winner_cannot_carry_is_left_in_the_room`, `a_raid_fights_on_the_plan_it_agreed_and_a_stale_plan_costs_it`, `what_a_failed_attempt_taught_raises_the_odds_of_the_next`, `harm_taken_on_a_wrong_plan_is_laid_to_the_plan_and_having_no_plan_is_not_being_misled`. The room is occupied only while a fight is under way; after a failed attempt it is open at once and the boss keeps its wounds until the reset. The prize goes to the last blow, not to a weighted draw.
- [x] **Raid plumbing** → Raid encounters and the boss fight both use the engine through `engage`
  Tested by `a_raid_fight_is_kept_and_what_it_cost_in_vitality_is_what_it_cost_in_hit_points`, `an_attempt_is_a_kept_fight_that_carries_its_chronicle_whether_or_not_a_raid_was_called`, `one_member_leaving_hurt_does_not_end_the_attempt_for_the_rest`.
- [x] **Roughly 16 `sim::combat` tests** → `TEST-MIGRATION.md`: each intent mapped to a new test
  Tested by `docs/battle/TEST-MIGRATION.md`, checked by `battlelab check --docs`.

## What `sim::boss` owns

`crates/sim/src/boss.rs` is the world's part of a boss attempt and nothing of the
fight itself:

- what a group goes in believing (`boss_preparation`): the raid's agreed plan, or
  the surest member belief, turned into knowledge of each believed pattern's
  techniques (`boss_setup`);
- what the boss still has left from earlier attempts (its vitality share on entry),
  and the script that carries it through its phases, built from the bridge's `boss`
  block for the size of the company;
- what follows from the outcome: the phases reached become observed beliefs, wrong
  or missing plans become `boss-surprise` events, a wrong plan for a reached phase
  is what the attempt's harm is laid to (`misleading_briefing`), broken parts yield
  their drops, and a clear or a retreat is chronicled with its prize, relation
  effects, reset timer and the end of the raid;
- attaching every chronicle event of the attempt to the kept fight.

Everything else (who enters as what, wounds, draughts, flight, rescues, durability,
keeping the fight) is `engage` in `sim::combat` and the bridge, shared with every
encounter.
