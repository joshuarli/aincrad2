# Test migration

Tests of the old combat resolver are replaced, not dropped. Each row maps the intent
of a removed test to the test that now carries it. `battlelab check --docs` verifies
that every listed test exists in the listed file.

| Old test | Intent | New test | File |
|---|---|---|---|
| `routine_encounters_leave_no_battle_records` | A routine win leaves no record | a_routine_win_is_fought_and_counted_but_not_kept | crates/sim/src/combat.rs |
| `fatal_encounter_preserves_ordered_hits_and_death_receipt` | A fatal encounter is kept, holds the death receipt, and its record reproduces the fight | a_fatal_fight_is_kept_with_its_death_receipt_and_resolves_again_to_the_same_end | crates/sim/src/combat.rs |
| `a_won_encounter_with_one_death_is_retained` | Any death makes a fight worth keeping, whatever its result; the least significant are dropped first | only_the_most_significant_fights_are_kept_once_the_bound_is_reached | crates/sim/src/combat.rs |
| `raid_encounters_preserve_healing_and_exact_player_damage` | Raid encounters are kept, and what they cost is exactly what the record says | a_raid_fight_is_kept_and_what_it_cost_in_vitality_is_what_it_cost_in_hit_points | crates/sim/src/combat.rs |
| `battle_searching_strength_uses_only_equipped_proficiency` | Searching helps only while its skill is equipped | searching_sharpens_perception_only_while_its_skill_is_equipped | crates/sim/src/combat.rs |
| `victory_before_episode_retreat_keeps_its_result_and_receipt` | A win followed by turning back stays a win, and the retreat is linked to it | a_win_that_leaves_someone_too_hurt_to_go_on_stays_a_win_and_ends_the_episode | crates/sim/src/combat.rs |
| `retreat_from_an_unfinished_raid_encounter_records_retreat` | Leaving a fight unfinished is recorded as leaving, with no win | breaking_off_a_fight_is_a_flight_and_ends_the_episode_without_a_win | crates/sim/src/combat.rs |
| `every_boss_attempt_preserves_phase_preparation_and_outcome` | An attempt on the boss is kept with everything it left in the chronicle, and its record reproduces the fight | an_attempt_is_a_kept_fight_that_carries_its_chronicle_whether_or_not_a_raid_was_called | crates/sim/src/boss.rs |
| `boss_attempts_without_raids_are_retained` | An attempt is kept whether or not a raid was called for it | an_attempt_is_a_kept_fight_that_carries_its_chronicle_whether_or_not_a_raid_was_called | crates/sim/src/boss.rs |
| `retained_battles_survive_restore_and_repeat_exactly` | Kept records survive a snapshot, repeat exactly, and a tampered one is refused | kept_fights_survive_restore_and_repeat_exactly | crates/sim/src/combat.rs |
| `retained_battles_survive_restore_and_repeat_exactly` | A kept attempt survives restore, repeats exactly, and a record naming an event that does not exist is refused | a_kept_attempt_survives_restore_and_repeats_exactly | crates/sim/src/boss.rs |
| `xp_progression_changes_body_without_chronicle_emission` | (unchanged) | xp_progression_changes_body_without_chronicle_emission | crates/sim/src/combat.rs |
| `authored_group_danger_changes_encounter_xp_rewards` | (unchanged) | authored_group_danger_changes_encounter_xp_rewards | crates/sim/src/combat.rs |
| `defeated_monsters_stop_attacking_the_group` | The dead take no further part; kills are counted on the weapon | no_draught_brings_back_the_dead_and_the_dead_strike_no_one | crates/battlelab/src/skill_tests.rs |
| `defeated_monsters_stop_attacking_the_group` | Kills are counted on the weapon that made them | every_kill_is_counted_on_the_weapon_that_made_it | crates/sim/src/combat.rs |
| `lethal_damage_cannot_be_reversed_by_a_potion` | Death is final: no draught is drunk or takes effect after it | no_draught_brings_back_the_dead_and_the_dead_strike_no_one | crates/battlelab/src/skill_tests.rs |
| `lethal_damage_cannot_be_reversed_by_a_potion` | The dead stay dead and what they carried passes on; the fixed-damage helper the old boss loop used is gone, so this is the encounter rule alone | what_the_dead_carried_passes_to_those_who_held_the_field_and_never_to_those_who_ran | crates/sim/src/combat.rs |
| `lethal_damage_cannot_be_reversed_by_a_potion` | What the dead carried goes to those who held the field | what_the_dead_carried_passes_to_those_who_held_the_field_and_never_to_those_who_ran | crates/sim/src/combat.rs |
| `carrying_a_weak_member_cannot_create_xp` | (unchanged) | carrying_a_weak_member_cannot_create_xp | crates/sim/src/combat.rs |
| `retreat_consumes_only_the_encounters_actually_fought` | Turning back spends only the encounters fought | a_win_that_leaves_someone_too_hurt_to_go_on_stays_a_win_and_ends_the_episode | crates/sim/src/combat.rs |
| `boss_uses_briefed_snapshot_and_stale_patterns_hurt` | A raid fights on the plan agreed when it formed; a stale plan clears less often and kills more, is chronicled as a surprise with the plan as its reason, and survivors learn the truth | a_raid_fights_on_the_plan_it_agreed_and_a_stale_plan_costs_it | crates/sim/src/boss.rs |
| `a_failed_attempt_observes_only_reached_phases_and_locks_until_reset` | A failed attempt teaches only the phases it reached and leaves the boss hurt until it has been left alone; the room no longer stays locked after the fight, since a fight in progress is the only thing that occupies it | a_failed_attempt_teaches_only_the_phases_it_reached_and_leaves_the_lord_hurt_until_he_is_left_alone | crates/sim/src/boss.rs |
| `combat_policies_apply_to_both_controller_kinds` | The same policy makes the same combatant, whoever controls the player | the_same_policy_makes_the_same_combatant_whoever_controls_the_player | crates/sim/src/combat.rs |
| `combat_policies_apply_to_both_controller_kinds` | Policy shapes the combatant the same way whoever controls the player; the boss fight has no potion rule of its own any more | the_same_policy_makes_the_same_combatant_whoever_controls_the_player | crates/sim/src/combat.rs |
| `fair_fights_pay_a_share_of_a_level_and_party_loot_rotates` | (unchanged) | fair_fights_pay_a_share_of_a_level_and_party_loot_rotates | crates/sim/src/combat.rs |
| `larger_monster_groups_raise_danger_rewards` | (unchanged) | larger_monster_groups_raise_danger_rewards | crates/sim/src/combat.rs |
| `a_second_group_cannot_engage_an_occupied_boss` | (unchanged) | a_second_group_cannot_engage_an_occupied_boss | crates/sim/src/boss.rs |
| `the_killing_blow_saves_a_member_at_the_authored_hp_threshold` | A companion brought back from the ground is saved, and remembers who did it | a_companion_reached_in_time_is_saved_and_remembers_who_reached_them | crates/sim/src/combat.rs |
| `the_killing_blow_saves_a_member_at_the_authored_hp_threshold` | Being saved is something a companion does inside the fight, by reaching whoever is down in time; the rule that a kill saved everyone below a threshold is gone | a_companion_reached_in_time_is_saved_and_remembers_who_reached_them | crates/sim/src/combat.rs |
| `last_attack_envy_scales_with_ambition` | The prize goes to whoever struck the last blow, and envy of it scales with ambition | the_prize_goes_to_whoever_struck_the_last_blow_and_the_envy_of_it_scales_with_ambition | crates/sim/src/boss.rs |
| `an_injured_member_does_not_force_a_boss_retreat_without_losses` | One member leaving hurt does not end the attempt for the rest, and they share in the clear | one_member_leaving_hurt_does_not_end_the_attempt_for_the_rest | crates/sim/src/boss.rs |
| `a_last_attack_bonus_is_preserved_when_the_winners_inventory_is_full` | (unchanged) | a_prize_the_winner_cannot_carry_is_left_in_the_room | crates/sim/src/boss.rs |
| `combat_metrics_count_ambush_deaths_and_nonlethal_losses` | Attempts, deaths and losses without a death are counted by level band | combat_metrics_count_deaths_and_wins_by_the_level_each_fighter_started_at | crates/sim/src/combat.rs |
| `combat_metrics_count_ambush_deaths_and_nonlethal_losses` | A loss nobody died in counts an attempt and nothing else | breaking_off_a_fight_is_a_flight_and_ends_the_episode_without_a_win | crates/sim/src/combat.rs |
| `combat_metrics_use_each_participants_start_level_and_surviving_wins` | Wins are counted at the level each fighter started the fight with | combat_metrics_count_deaths_and_wins_by_the_level_each_fighter_started_at | crates/sim/src/combat.rs |
| `boss_attempts_are_excluded_from_regular_combat_calibration` | (unchanged) | boss_attempts_are_excluded_from_regular_combat_calibration | crates/sim/src/boss.rs |
| `regular_injury_is_counted_once_even_with_multiple_monster_hits` | An injured episode is counted once | an_injured_episode_is_counted_once_however_many_blows_landed | crates/sim/src/combat.rs |
| `a_lethal_ambush_preserves_selected_wrong_belief_evidence` | A death keeps the wrong-belief evidence and the zone's danger on its receipt | a_lethal_fight_preserves_selected_wrong_belief_evidence | crates/sim/src/combat.rs |
| `briefed_wrong_patterns_attribute_only_the_surprise_damage` | Harm in an attempt made on a wrong plan is laid to the plan; having no plan is ignorance and is attributed to nothing. The fight is one fight, so all of its harm is attributed, not a surprise bonus | harm_taken_on_a_wrong_plan_is_laid_to_the_plan_and_having_no_plan_is_not_being_misled | crates/sim/src/boss.rs |
| `wrong_boss_preparation_is_not_blamed_when_base_damage_was_already_lethal` | A plan is blamed only for phases the fight reached; there is no base damage to compare against any more | harm_taken_on_a_wrong_plan_is_laid_to_the_plan_and_having_no_plan_is_not_being_misled | crates/sim/src/boss.rs |
| `fatal_battle_sheet_uses_recorded_state_and_preserves_order_and_escaping (report)` | A fatal fight's sheet is told from its record and escapes every name | a_fatal_fight_sheet_is_told_from_the_record_and_escapes_every_name | crates/worldlab/src/report/tests.rs |
| `combat_log_keeps_the_calculation_inside_each_hit_until_opened (report)` | Each blow's calculation expands in place, once | a_fight_sheet_switches_tiers_and_keeps_each_calculation_inside_its_blow | crates/worldlab/src/report/tests.rs |
| `a_linked_hunting_retreat_preserves_the_battle_victory (report)` | A retreat linked to a won fight is noted on its sheet and nowhere else | a_linked_hunting_retreat_preserves_the_fight_victory | crates/worldlab/src/report/tests.rs |
| `blows_use_the_attackers_authored_strike_and_name_weapons_once (report)` | What a fighter carried is named as the world names it; verbs by weapon come from the battle phrasebook | a_fatal_fight_sheet_is_told_from_the_record_and_escapes_every_name | crates/worldlab/src/report/tests.rs |
| `monsters_and_boss_patterns_strike_in_their_own_idiom (report)` | Every creature of the floor is told in its own verbs, within the narration quality bounds | kept_fights_from_real_runs_are_narrated_within_the_quality_bounds | crates/worldlab/src/report/tests.rs |
| `strikes_name_every_weapon_monster_and_boss_pattern_exactly_once (cardinal)` | Every world monster, weapon, armor and draught has exactly one battle counterpart | the_bridge_check_ties_every_world_monster_weapon_armor_and_draught_to_one_battle_counterpart | crates/cardinal/src/battle.rs |
| `boss_combat_log_keeps_the_calculation_inside_each_hit_until_opened` | A boss fight has the same sheet as any kept fight: each blow expands in place and carries its own calculation | a_fight_sheet_switches_tiers_and_keeps_each_calculation_inside_its_blow | crates/worldlab/src/report/tests.rs |
| `boss_damage_details_use_the_recorded_attack_cap` | The attack cap belonged to the old boss loop and went with it; a blow's arithmetic is the pipeline's, shown inside the blow | a_fight_sheet_switches_tiers_and_keeps_each_calculation_inside_its_blow | crates/worldlab/src/report/tests.rs |
| `boss_blows_name_each_fighters_weapon_once` | What each fighter carried is named as the world names it, by the narrator | a_fatal_fight_sheet_is_told_from_the_record_and_escapes_every_name | crates/worldlab/src/report/tests.rs |
| `boss_health_bars_measure_the_phase_pool_not_the_whole_fight` | Phase pools are gone: the boss has one body. What remains is that a boss fight is labelled, named and linked as one | boss_and_raid_attempts_are_labelled_and_linked_from_lives_and_chapters | crates/worldlab/src/report/tests.rs |
| `boss_and_raid_beats_link_their_phase_records_in_lives_and_chapters` | Boss and raid attempts are labelled as such and linked from the chapter and from each life | boss_and_raid_attempts_are_labelled_and_linked_from_lives_and_chapters | crates/worldlab/src/report/tests.rs |

Two old tests have no one-to-one successor, by design:

- `a_won_encounter_with_one_death_is_retained` built a fight the party won while one
  member died in it. With a body that goes down before it dies, and companions who reach
  the fallen when they hold the field, that no longer happens by arrangement: a member of
  a winning party dies only by bleeding out first. What the test protected (a death makes
  a fight worth keeping whatever its result) is the retention rule, tested above.
- `monsters_and_boss_patterns_strike_in_their_own_idiom` and
  `strikes_name_every_weapon_monster_and_boss_pattern_exactly_once` tested the `strike`
  content table, which is gone: verbs live in the battle phrasebook, keyed by weapon
  family, and the cross-pack check guarantees every monster and weapon has a battle
  counterpart to be told by.
