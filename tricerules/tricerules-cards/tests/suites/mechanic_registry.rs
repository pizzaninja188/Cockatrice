//! Registry regressions share one corpus initialization and executable.

#[path = "../common/mod.rs"]
mod common;

#[path = "../affinity_flying_batch.rs"]
mod affinity_flying_batch;
#[path = "../aura_etb_draw_pump_batch.rs"]
mod aura_etb_draw_pump_batch;
#[path = "../aura_flying_pump_batch.rs"]
mod aura_flying_pump_batch;
#[path = "../authored_operation_reuse.rs"]
mod authored_operation_reuse;
#[path = "../damage_flashback_batch.rs"]
mod damage_flashback_batch;
#[path = "../flash_aura_pump_batch.rs"]
mod flash_aura_pump_batch;
#[path = "../flash_aura_shrink_batch.rs"]
mod flash_aura_shrink_batch;
#[path = "../flying_self_pump_batch.rs"]
mod flying_self_pump_batch;
#[path = "../issue_101_zone_abilities.rs"]
mod issue_101_zone_abilities;
#[path = "../issue_102_activation_limits.rs"]
mod issue_102_activation_limits;
#[path = "../issue_105_harmonize.rs"]
mod issue_105_harmonize;
#[path = "../issue_106_mobilize.rs"]
mod issue_106_mobilize;
#[path = "../issue_110_library_search.rs"]
mod issue_110_library_search;
#[path = "../issue_111_turn_history.rs"]
mod issue_111_turn_history;
#[path = "../issue_115_attachment_observers.rs"]
mod issue_115_attachment_observers;
#[path = "../issue_117_fight.rs"]
mod issue_117_fight;
#[path = "../issue_120_source_relative_abilities.rs"]
mod issue_120_source_relative_abilities;
#[path = "../issue_123_exile_play.rs"]
mod issue_123_exile_play;
#[path = "../issue_128_phase_triggers.rs"]
mod issue_128_phase_triggers;
#[path = "../issue_130_calibration_creatures.rs"]
mod issue_130_calibration_creatures;
#[path = "../issue_141_target_schema.rs"]
mod issue_141_target_schema;
#[path = "../issue_149_airbend.rs"]
mod issue_149_airbend;
#[path = "../issue_155_attachment_actions.rs"]
mod issue_155_attachment_actions;
#[path = "../issue_156_event_observer_cards.rs"]
mod issue_156_event_observer_cards;
#[path = "../issue_161_turn_boundaries.rs"]
mod issue_161_turn_boundaries;
#[path = "../issue_163_calibration_cards.rs"]
mod issue_163_calibration_cards;
#[path = "../issue_178_aggregate_object_payments.rs"]
mod issue_178_aggregate_object_payments;
#[path = "../issue_181_spell_mana_spent.rs"]
mod issue_181_spell_mana_spent;
#[path = "../issue_190_restricted_mana_any_ability.rs"]
mod issue_190_restricted_mana_any_ability;
#[path = "../issue_191_repartee.rs"]
mod issue_191_repartee;
#[path = "../issue_192_calibration_cards.rs"]
mod issue_192_calibration_cards;
#[path = "../issue_193_selected_counter_removal.rs"]
mod issue_193_selected_counter_removal;
#[path = "../issue_194_dynamic_scope_combat_restrictions.rs"]
mod issue_194_dynamic_scope_combat_restrictions;
#[path = "../issue_198_zone_card_filters.rs"]
mod issue_198_zone_card_filters;
#[path = "../issue_201_multi_object_library.rs"]
mod issue_201_multi_object_library;
#[path = "../issue_205_stack_spell_filters.rs"]
mod issue_205_stack_spell_filters;
#[path = "../issue_206_explore.rs"]
mod issue_206_explore;
#[path = "../issue_210_demolition_field.rs"]
mod issue_210_demolition_field;
#[path = "../issue_214_graveyard_land_play.rs"]
mod issue_214_graveyard_land_play;
#[path = "../issue_216_attachment_scoped_blocking_restrictions.rs"]
mod issue_216_attachment_scoped_blocking_restrictions;
#[path = "../issue_217_target_power_scale.rs"]
mod issue_217_target_power_scale;
#[path = "../issue_218_battlefield_exile_cost.rs"]
mod issue_218_battlefield_exile_cost;
#[path = "../issue_225_mass_tap.rs"]
mod issue_225_mass_tap;
#[path = "../issue_228_library_selection.rs"]
mod issue_228_library_selection;
#[path = "../issue_230_winternight.rs"]
mod issue_230_winternight;
#[path = "../issue_231_spell_filters.rs"]
mod issue_231_spell_filters;
#[path = "../issue_237_token_copy_source.rs"]
mod issue_237_token_copy_source;
#[path = "../issue_277_affinity_artifacts.rs"]
mod issue_277_affinity_artifacts;
#[path = "../issue_278_raid_etb_draw.rs"]
mod issue_278_raid_etb_draw;
#[path = "../issue_279_landfall_damage.rs"]
mod issue_279_landfall_damage;
#[path = "../issue_280_increment.rs"]
mod issue_280_increment;
#[path = "../issue_281_etb_recursion.rs"]
mod issue_281_etb_recursion;
#[path = "../issue_294_direct_ron.rs"]
mod issue_294_direct_ron;
#[path = "../issue_296_every_draw.rs"]
mod issue_296_every_draw;
#[path = "../issue_319_saddle.rs"]
mod issue_319_saddle;
#[path = "../issue_321_offspring.rs"]
mod issue_321_offspring;
#[path = "../issue_322_bargain.rs"]
mod issue_322_bargain;
#[path = "../issue_324_gift.rs"]
mod issue_324_gift;
#[path = "../issue_326_converge.rs"]
mod issue_326_converge;
#[path = "../issue_338_additional_costs.rs"]
mod issue_338_additional_costs;
#[path = "../issue_338_direct_ron.rs"]
mod issue_338_direct_ron;
#[path = "../issue_338_direct_ron_batch2.rs"]
mod issue_338_direct_ron_batch2;
#[path = "../issue_338_direct_ron_batch3.rs"]
mod issue_338_direct_ron_batch3;
#[path = "../issue_341_static_spell_cost_filter.rs"]
mod issue_341_static_spell_cost_filter;
#[path = "../issue_342_graveyard_static_scaling.rs"]
mod issue_342_graveyard_static_scaling;
#[path = "../issue_359_direct_ron.rs"]
mod issue_359_direct_ron;
#[path = "../issue_359_direct_ron_batch2.rs"]
mod issue_359_direct_ron_batch2;
#[path = "../issue_359_direct_ron_batch3.rs"]
mod issue_359_direct_ron_batch3;
#[path = "../issue_367_wicks_patrol.rs"]
mod issue_367_wicks_patrol;
#[path = "../issue_370_graveyard_count_cost_reduction.rs"]
mod issue_370_graveyard_count_cost_reduction;
#[path = "../issue_371_graveyard_count_tokens.rs"]
mod issue_371_graveyard_count_tokens;
#[path = "../issue_372_static_count_scaled_pt.rs"]
mod issue_372_static_count_scaled_pt;
#[path = "../issue_373_graveyard_count_resolution.rs"]
mod issue_373_graveyard_count_resolution;
#[path = "../issue_374_graveyard_condition_triggers.rs"]
mod issue_374_graveyard_condition_triggers;
#[path = "../issue_375_graveyard_return.rs"]
mod issue_375_graveyard_return;
#[path = "../issue_377_graveyard_static_conditions.rs"]
mod issue_377_graveyard_static_conditions;
#[path = "../issue_37_control_change.rs"]
mod issue_37_control_change;
#[path = "../issue_384_terror_tide.rs"]
mod issue_384_terror_tide;
#[path = "../issue_402_avatar_destiny.rs"]
mod issue_402_avatar_destiny;
#[path = "../issue_404_additional_combat_phase.rs"]
mod issue_404_additional_combat_phase;
#[path = "../issue_408_winter_misanthropic_guide.rs"]
mod issue_408_winter_misanthropic_guide;
#[path = "../issue_412_modal_mode_registry.rs"]
mod issue_412_modal_mode_registry;
#[path = "../issue_413_cycling_reminder_batch.rs"]
mod issue_413_cycling_reminder_batch;
#[path = "../issue_414_enters_with_minus_counters.rs"]
mod issue_414_enters_with_minus_counters;
#[path = "../issue_415_clue_equipment.rs"]
mod issue_415_clue_equipment;
#[path = "../issue_418_direct_ron.rs"]
mod issue_418_direct_ron;
#[path = "../issue_422_keyword_cost_contributions.rs"]
mod issue_422_keyword_cost_contributions;
#[path = "../issue_423_station_threshold_batch.rs"]
mod issue_423_station_threshold_batch;
#[path = "../issue_424_triggered_modal_etb.rs"]
mod issue_424_triggered_modal_etb;
#[path = "../issue_425_choose_one_or_both.rs"]
mod issue_425_choose_one_or_both;
#[path = "../issue_426_one_mode_modal.rs"]
mod issue_426_one_mode_modal;
#[path = "../issue_427_firebending_batch.rs"]
mod issue_427_firebending_batch;
#[path = "../issue_428_choose_two.rs"]
mod issue_428_choose_two;
#[path = "../issue_429_aura_restriction.rs"]
mod issue_429_aura_restriction;
#[path = "../issue_430_direct_ron.rs"]
mod issue_430_direct_ron;
#[path = "../issue_434_tapped_supertype_scopes.rs"]
mod issue_434_tapped_supertype_scopes;
#[path = "../issue_444_commands.rs"]
mod issue_444_commands;
#[path = "../issue_445_target_player_tokens.rs"]
mod issue_445_target_player_tokens;
#[path = "../issue_448_semantic_mapping.rs"]
mod issue_448_semantic_mapping;
#[path = "../issue_452_direct_ron.rs"]
mod issue_452_direct_ron;
#[path = "../issue_452_fixed_damage_family.rs"]
mod issue_452_fixed_damage_family;
#[path = "../issue_453_newly_eligible_standard.rs"]
mod issue_453_newly_eligible_standard;
#[path = "../issue_454_activated_surveil.rs"]
mod issue_454_activated_surveil;
#[path = "../issue_455_etb_opponent_pump.rs"]
mod issue_455_etb_opponent_pump;
#[path = "../issue_456_conditional_dual_lands.rs"]
mod issue_456_conditional_dual_lands;
#[path = "../issue_457_power_up_exhaust.rs"]
mod issue_457_power_up_exhaust;
#[path = "../issue_458_pump_and_seven_lands.rs"]
mod issue_458_pump_and_seven_lands;
#[path = "../issue_459_devotee_endure_mobilize.rs"]
mod issue_459_devotee_endure_mobilize;
#[path = "../issue_460_reviewed_instances.rs"]
mod issue_460_reviewed_instances;
#[path = "../issue_465_token_blockers.rs"]
mod issue_465_token_blockers;
#[path = "../issue_476_current_flying_anthem.rs"]
mod issue_476_current_flying_anthem;
#[path = "../issue_476_flying_anthems.rs"]
mod issue_476_flying_anthems;
#[path = "../issue_478_targeted_spell_controller.rs"]
mod issue_478_targeted_spell_controller;
#[path = "../issue_479_land_comparison.rs"]
mod issue_479_land_comparison;
#[path = "../issue_480_tainted_treats.rs"]
mod issue_480_tainted_treats;
#[path = "../issue_481_conditional_library_choices.rs"]
mod issue_481_conditional_library_choices;
#[path = "../issue_483_feed_the_swarm.rs"]
mod issue_483_feed_the_swarm;
#[path = "../issue_486_fancy_footwork.rs"]
mod issue_486_fancy_footwork;
#[path = "../issue_487_red_guardian.rs"]
mod issue_487_red_guardian;
#[path = "../issue_490_beza.rs"]
mod issue_490_beza;
#[path = "../issue_494_damage_mana.rs"]
mod issue_494_damage_mana;
#[path = "../issue_49_triggered_creatures.rs"]
mod issue_49_triggered_creatures;
#[path = "../issue_503_zenith_chronicler.rs"]
mod issue_503_zenith_chronicler;
#[path = "../issue_508_scoped_activated_grants.rs"]
mod issue_508_scoped_activated_grants;
#[path = "../issue_509_retained_exile_cohort.rs"]
mod issue_509_retained_exile_cohort;
#[path = "../issue_510_war_room.rs"]
mod issue_510_war_room;
#[path = "../issue_511_maze_of_ith.rs"]
mod issue_511_maze_of_ith;
#[path = "../issue_512_standstill.rs"]
mod issue_512_standstill;
#[path = "../issue_522_granted_regenerate_auras.rs"]
mod issue_522_granted_regenerate_auras;
#[path = "../issue_523_regenerate_spell.rs"]
mod issue_523_regenerate_spell;
#[path = "../issue_524_color_graveyard.rs"]
mod issue_524_color_graveyard;
#[path = "../issue_529_counter_drain.rs"]
mod issue_529_counter_drain;
#[path = "../issue_52_composite_activated_costs.rs"]
mod issue_52_composite_activated_costs;
#[path = "../issue_53_additional_spell_costs.rs"]
mod issue_53_additional_spell_costs;
#[path = "../issue_545_ambitious_dragonborn.rs"]
mod issue_545_ambitious_dragonborn;
#[path = "../issue_546_carrion_grub.rs"]
mod issue_546_carrion_grub;
#[path = "../issue_54_activation_restrictions.rs"]
mod issue_54_activation_restrictions;
#[path = "../issue_65_granted_activated_abilities.rs"]
mod issue_65_granted_activated_abilities;
#[path = "../issue_67_board_state_trigger_conditions.rs"]
mod issue_67_board_state_trigger_conditions;
#[path = "../issue_69_opponent_targets.rs"]
mod issue_69_opponent_targets;
#[path = "../issue_70_source_excluding_targets.rs"]
mod issue_70_source_excluding_targets;
#[path = "../issue_71_power_keyword_filters.rs"]
mod issue_71_power_keyword_filters;
#[path = "../issue_75_opponent_mass_scopes.rs"]
mod issue_75_opponent_mass_scopes;
#[path = "../issue_79_name_counter_scopes.rs"]
mod issue_79_name_counter_scopes;
#[path = "../issue_80_protection.rs"]
mod issue_80_protection;
#[path = "../issue_84_dynamic_amounts.rs"]
mod issue_84_dynamic_amounts;
#[path = "../issue_85_creature_damage.rs"]
mod issue_85_creature_damage;
#[path = "../issue_87_untargeted_life_loss.rs"]
mod issue_87_untargeted_life_loss;
#[path = "../issue_89_battlefield_to_library.rs"]
mod issue_89_battlefield_to_library;
#[path = "../issue_94_player_auras.rs"]
mod issue_94_player_auras;
#[path = "../issue_removal_batch.rs"]
mod issue_removal_batch;
#[path = "../lifelink_pump_batch.rs"]
mod lifelink_pump_batch;
#[path = "../mass_shrink_batch.rs"]
mod mass_shrink_batch;
#[path = "../q97_batch_a.rs"]
mod q97_batch_a;
#[path = "../q97_batch_b.rs"]
mod q97_batch_b;

#[path = "../q98_batch_a.rs"]
mod q98_batch_a;

#[path = "../q98_batch_b.rs"]
mod q98_batch_b;

#[path = "../q98_batch_c.rs"]
mod q98_batch_c;

#[path = "../q99_batch_a.rs"]
mod q99_batch_a;

#[path = "../q99_batch_b.rs"]
mod q99_batch_b;

#[path = "../q99_batch_c.rs"]
mod q99_batch_c;

#[path = "../q100_batch_a.rs"]
mod q100_batch_a;

#[path = "../q100_batch_b.rs"]
mod q100_batch_b;

#[path = "../q100_batch_c.rs"]
mod q100_batch_c;

#[path = "../q101_batch_a.rs"]
mod q101_batch_a;

#[path = "../q101_batch_b.rs"]
mod q101_batch_b;

#[path = "../q101_batch_c.rs"]
mod q101_batch_c;

#[path = "../q102_batch_a.rs"]
mod q102_batch_a;

#[path = "../q102_batch_b.rs"]
mod q102_batch_b;

#[path = "../q102_batch_c.rs"]
mod q102_batch_c;
#[path = "../q103_batch_a.rs"]
mod q103_batch_a;

#[path = "../q104_batch_a.rs"]
mod q104_batch_a;

#[path = "../q103_batch_b.rs"]
mod q103_batch_b;
#[path = "../q103_batch_c.rs"]
mod q103_batch_c;
#[path = "../q104_batch_bc.rs"]
mod q104_batch_bc;

#[path = "../q105_batch.rs"]
mod q105_batch;

#[path = "../q106_batch.rs"]
mod q106_batch;

#[path = "../q107_batch.rs"]
mod q107_batch;
#[path = "../q108_batch.rs"]
mod q108_batch;

#[path = "../damage_any_target_batch.rs"]
mod damage_any_target_batch;

#[path = "../pump_team_batch.rs"]
mod pump_team_batch;

#[path = "../equipment_batch.rs"]
mod equipment_batch;

#[path = "../forestwalk_batch.rs"]
mod forestwalk_batch;

#[path = "../regenerate_batch.rs"]
mod regenerate_batch;

#[path = "../shrink_batch.rs"]
mod shrink_batch;

#[path = "../pump_self_batch.rs"]
mod pump_self_batch;

#[path = "../pump_self_cohort.rs"]
mod pump_self_cohort;

#[path = "../pump_trample_batch.rs"]
mod pump_trample_batch;

#[path = "../pump_aura_batch.rs"]
mod pump_aura_batch;

#[path = "../warped_landscape_batch.rs"]
mod warped_landscape_batch;

#[path = "../arachnoid_adaptation_batch.rs"]
mod arachnoid_adaptation_batch;

#[path = "../hieromancers_cage_batch.rs"]
mod hieromancers_cage_batch;

#[path = "../captains_tutelage_batch.rs"]
mod captains_tutelage_batch;

#[path = "../viashino_racketeer_batch.rs"]
mod viashino_racketeer_batch;

#[path = "../agonizing_syphon_batch.rs"]
mod agonizing_syphon_batch;

#[path = "../glint_batch.rs"]
mod glint_batch;

#[path = "../high_rise_sawjack_batch.rs"]
mod high_rise_sawjack_batch;

#[path = "../puncturing_blow_batch.rs"]
mod puncturing_blow_batch;

#[path = "../soothsayer_adept_batch.rs"]
mod soothsayer_adept_batch;

#[path = "../darkness_batch.rs"]
mod darkness_batch;

#[path = "../izzet_chronarch_batch.rs"]
mod izzet_chronarch_batch;

#[path = "../urborg_volcano_batch.rs"]
mod urborg_volcano_batch;

#[path = "../dueling_rapier_batch.rs"]
mod dueling_rapier_batch;

#[path = "../recollect_batch.rs"]
mod recollect_batch;

#[path = "../aggressive_urge_batch.rs"]
mod aggressive_urge_batch;

#[path = "../quirion_explorer_batch.rs"]
mod quirion_explorer_batch;

#[path = "../mindstatic_batch.rs"]
mod mindstatic_batch;

#[path = "../colorless_two_mana_batch.rs"]
mod colorless_two_mana_batch;

#[path = "../timber_gorge_batch.rs"]
mod timber_gorge_batch;

#[path = "../ronom_unicorn_batch.rs"]
mod ronom_unicorn_batch;

#[path = "../brazen_freebooter_batch.rs"]
mod brazen_freebooter_batch;

#[path = "../gaeas_anthem_batch.rs"]
mod gaeas_anthem_batch;

#[path = "../sylvan_ranger_batch.rs"]
mod sylvan_ranger_batch;

#[path = "../breath_of_life_batch.rs"]
mod breath_of_life_batch;

#[path = "../tap_dual_remnants_batch.rs"]
mod tap_dual_remnants_batch;

#[path = "../any_color_mana_batch.rs"]
mod any_color_mana_batch;

#[path = "../graveyard_two_to_hand_batch.rs"]
mod graveyard_two_to_hand_batch;

#[path = "../entering_trigger_suppression.rs"]
mod entering_trigger_suppression;
#[path = "../enters_tapped_creatures_batch.rs"]
mod enters_tapped_creatures_batch;

#[path = "../prowess_creatures_batch.rs"]
mod prowess_creatures_batch;

#[path = "../flying_etb_scry_batch.rs"]
mod flying_etb_scry_batch;

#[path = "../flying_creatures_batch.rs"]
mod flying_creatures_batch;

#[path = "../colorless_double_mana_batch.rs"]
mod colorless_double_mana_batch;

#[path = "../destroy_artifact_batch.rs"]
mod destroy_artifact_batch;

#[path = "../tap_target_activated_batch.rs"]
mod tap_target_activated_batch;

#[path = "../destroy_land_batch.rs"]
mod destroy_land_batch;

#[path = "../attack_pump_batch.rs"]
mod attack_pump_batch;

#[path = "../etb_counter_target_batch.rs"]
mod etb_counter_target_batch;

#[path = "../exile_artifact_enchantment_batch.rs"]
mod exile_artifact_enchantment_batch;

#[path = "../destroy_tapped_batch.rs"]
mod destroy_tapped_batch;

#[path = "../landfall_pump_batch.rs"]
mod landfall_pump_batch;

#[path = "../attack_each_combat_batch.rs"]
mod attack_each_combat_batch;

#[path = "../counter_creature_spell_batch.rs"]
mod counter_creature_spell_batch;

#[path = "../flying_cant_block_batch.rs"]
mod flying_cant_block_batch;

#[path = "../flying_prowess_batch.rs"]
mod flying_prowess_batch;

#[path = "../etb_team_pump_batch.rs"]
mod etb_team_pump_batch;

#[path = "../dies_draw_batch.rs"]
mod dies_draw_batch;

#[path = "../etb_gain_four_life_batch.rs"]
mod etb_gain_four_life_batch;

#[path = "../aura_tap_lock_batch.rs"]
mod aura_tap_lock_batch;

#[path = "../destroy_all_enchantments_batch.rs"]
mod destroy_all_enchantments_batch;

#[path = "../draw_three_discard_batch.rs"]
mod draw_three_discard_batch;

#[path = "../pinger_batch.rs"]
mod pinger_batch;

#[path = "../exile_target_creature_batch.rs"]
mod exile_target_creature_batch;

#[path = "../etb_damage_any_target_batch.rs"]
mod etb_damage_any_target_batch;

#[path = "../combat_damage_draw_batch.rs"]
mod combat_damage_draw_batch;

#[path = "../dies_shrink_opponent_batch.rs"]
mod dies_shrink_opponent_batch;

#[path = "../aura_cant_attack_block_batch.rs"]
mod aura_cant_attack_block_batch;

#[path = "../put_creature_on_top_batch.rs"]
mod put_creature_on_top_batch;

#[path = "../etb_loot_batch.rs"]
mod etb_loot_batch;

#[path = "../flying_etb_loot_batch.rs"]
mod flying_etb_loot_batch;

#[path = "../mana_any_color_batch.rs"]
mod mana_any_color_batch;

#[path = "../filter_lands_batch.rs"]
mod filter_lands_batch;

#[path = "../pain_lands_batch.rs"]
mod pain_lands_batch;

#[path = "../cycling_lands_batch.rs"]
mod cycling_lands_batch;

#[path = "../cycling_color_lands_batch.rs"]
mod cycling_color_lands_batch;

#[path = "../vivid_lands_batch.rs"]
mod vivid_lands_batch;

#[path = "../explore_etb_batch.rs"]
mod explore_etb_batch;

#[path = "../dies_damage_any_target_batch.rs"]
mod dies_damage_any_target_batch;

#[path = "../dies_gain_life_batch.rs"]
mod dies_gain_life_batch;

#[path = "../team_pump_activated_batch.rs"]
mod team_pump_activated_batch;

#[path = "../refuge_lands_batch.rs"]
mod refuge_lands_batch;

#[path = "../talisman_cycle_batch.rs"]
mod talisman_cycle_batch;

#[path = "../islandwalk_batch.rs"]
mod islandwalk_batch;

#[path = "../mountainwalk_batch.rs"]
mod mountainwalk_batch;

#[path = "../etb_target_pump_batch.rs"]
mod etb_target_pump_batch;

#[path = "../aura_pump_values_batch.rs"]
mod aura_pump_values_batch;

#[path = "../sliver_anthem_batch.rs"]
mod sliver_anthem_batch;

#[path = "../attack_pump_values_batch.rs"]
mod attack_pump_values_batch;

#[path = "../self_pump_once_batch.rs"]
mod self_pump_once_batch;

#[path = "../swampwalk_batch.rs"]
mod swampwalk_batch;

#[path = "../protection_red_flying_batch.rs"]
mod protection_red_flying_batch;

#[path = "../signet_cycle_batch.rs"]
mod signet_cycle_batch;

#[path = "../filter_land_cycle_batch.rs"]
mod filter_land_cycle_batch;

#[path = "../damage_target_creature_batch.rs"]
mod damage_target_creature_batch;

#[path = "../pump_first_strike_batch.rs"]
mod pump_first_strike_batch;

#[path = "../tap_target_two_batch.rs"]
mod tap_target_two_batch;

#[path = "../landfall_pump_remnant_batch.rs"]
mod landfall_pump_remnant_batch;

#[path = "../battle_land_cycle_batch.rs"]
mod battle_land_cycle_batch;

#[path = "../tapped_dual_basic_batch.rs"]
mod tapped_dual_basic_batch;

#[path = "../snow_tapped_dual_basic_batch.rs"]
mod snow_tapped_dual_basic_batch;

#[path = "../all_creature_shrink_batch.rs"]
mod all_creature_shrink_batch;

#[path = "../targeted_evasion_batch.rs"]
mod targeted_evasion_batch;

#[path = "../loot_activated_batch.rs"]
mod loot_activated_batch;

#[path = "../put_land_from_hand_batch.rs"]
mod put_land_from_hand_batch;

#[path = "../pay_life_any_color_batch.rs"]
mod pay_life_any_color_batch;

#[path = "../any_color_mana_activation_batch.rs"]
mod any_color_mana_activation_batch;

#[path = "../self_pump_negative_batch.rs"]
mod self_pump_negative_batch;

#[path = "../cant_block_batch.rs"]
mod cant_block_batch;

#[path = "../cant_be_blocked_batch.rs"]
mod cant_be_blocked_batch;

#[path = "../protection_cycle_batch.rs"]
mod protection_cycle_batch;

#[path = "../flying_blocks_only_flying_batch.rs"]
mod flying_blocks_only_flying_batch;

#[path = "../cycling_two_batch.rs"]
mod cycling_two_batch;

#[path = "../flying_cycling_two_batch.rs"]
mod flying_cycling_two_batch;

#[path = "../etb_scry_two_batch.rs"]
mod etb_scry_two_batch;

#[path = "../flying_dies_draw_batch.rs"]
mod flying_dies_draw_batch;

#[path = "../etb_destroy_artifact_batch.rs"]
mod etb_destroy_artifact_batch;

#[path = "../tap_gain_life_batch.rs"]
mod tap_gain_life_batch;

#[path = "../tap_untap_land_batch.rs"]
mod tap_untap_land_batch;

#[path = "../destroy_attacking_batch.rs"]
mod destroy_attacking_batch;

#[path = "../etb_destroy_land_batch.rs"]
mod etb_destroy_land_batch;

#[path = "../wither_batch.rs"]
mod wither_batch;

#[path = "../flying_protection_batch.rs"]
mod flying_protection_batch;

#[path = "../vanilla_colorless_batch.rs"]
mod vanilla_colorless_batch;

#[path = "../vanilla_green_batch.rs"]
mod vanilla_green_batch;

#[path = "../vanilla_gold_batch.rs"]
mod vanilla_gold_batch;

#[path = "../attack_haste_batch.rs"]
mod attack_haste_batch;

#[path = "../bounce_draw_batch.rs"]
mod bounce_draw_batch;

#[path = "../tap_ping_self_batch.rs"]
mod tap_ping_self_batch;

#[path = "../regenerate_green_batch.rs"]
mod regenerate_green_batch;

#[path = "../red_pump_one_batch.rs"]
mod red_pump_one_batch;

#[path = "../red_pump_two_batch.rs"]
mod red_pump_two_batch;

#[path = "../vanilla_remnants_batch.rs"]
mod vanilla_remnants_batch;

#[path = "../blue_gain_flying_batch.rs"]
mod blue_gain_flying_batch;

#[path = "../white_gain_vigilance_batch.rs"]
mod white_gain_vigilance_batch;

#[path = "../vanilla_red_batch.rs"]
mod vanilla_red_batch;

#[path = "../first_strike_batch.rs"]
mod first_strike_batch;

#[path = "../trample_batch.rs"]
mod trample_batch;

#[path = "../self_pump_black_batch.rs"]
mod self_pump_black_batch;

#[path = "../self_pump_red_batch.rs"]
mod self_pump_red_batch;

#[path = "../self_pump_green_batch.rs"]
mod self_pump_green_batch;

#[path = "../convoke_batch.rs"]
mod convoke_batch;

#[path = "../prowess_batch.rs"]
mod prowess_batch;

#[path = "../protection_red_batch.rs"]
mod protection_red_batch;

#[path = "../flier_blocker_batch.rs"]
mod flier_blocker_batch;

#[path = "../flash_hexproof_aura_batch.rs"]
mod flash_hexproof_aura_batch;

#[path = "../etb_scry_value_batch.rs"]
mod etb_scry_value_batch;

#[path = "../aura_menace_batch.rs"]
mod aura_menace_batch;

#[path = "../first_strike_scry_batch.rs"]
mod first_strike_scry_batch;

#[path = "../shrink_draw_batch.rs"]
mod shrink_draw_batch;

#[path = "../landfall_trample_batch.rs"]
mod landfall_trample_batch;

#[path = "../etb_damage_creature_batch.rs"]
mod etb_damage_creature_batch;

#[path = "../team_pump_on_enter_batch.rs"]
mod team_pump_on_enter_batch;

#[path = "../wall_regenerate_batch.rs"]
mod wall_regenerate_batch;

#[path = "../flier_regenerate_batch.rs"]
mod flier_regenerate_batch;

#[path = "../wall_pump_batch.rs"]
mod wall_pump_batch;

#[path = "../flash_etb_pump_batch.rs"]
mod flash_etb_pump_batch;

#[path = "../equipment_vigilance_batch.rs"]
mod equipment_vigilance_batch;

#[path = "../vanilla_vehicles_batch.rs"]
mod vanilla_vehicles_batch;

#[path = "../soft_counter_cycling_batch.rs"]
mod soft_counter_cycling_batch;

#[path = "../fog_cycling_batch.rs"]
mod fog_cycling_batch;

#[path = "../artifact_sac_ping_batch.rs"]
mod artifact_sac_ping_batch;

#[path = "../regenerate_activated_batch.rs"]
mod regenerate_activated_batch;

#[path = "../self_pump_activated_batch.rs"]
mod self_pump_activated_batch;

#[path = "../tap_target_mana_batch.rs"]
mod tap_target_mana_batch;

#[path = "../grant_flying_activated_batch.rs"]
mod grant_flying_activated_batch;

#[path = "../gain_life_draw_batch.rs"]
mod gain_life_draw_batch;

#[path = "../vigilance_crew_batch.rs"]
mod vigilance_crew_batch;

#[path = "../cycling_keyword_batch.rs"]
mod cycling_keyword_batch;

#[path = "../tap_grant_haste_batch.rs"]
mod tap_grant_haste_batch;

#[path = "../changeling_keyword_batch.rs"]
mod changeling_keyword_batch;

#[path = "../dies_counter_target_batch.rs"]
mod dies_counter_target_batch;

#[path = "../dies_drain_batch.rs"]
mod dies_drain_batch;

#[path = "../sacrifice_draw_batch.rs"]
mod sacrifice_draw_batch;

#[path = "../etb_edict_batch.rs"]
mod etb_edict_batch;

#[path = "../etb_cant_block_batch.rs"]
mod etb_cant_block_batch;

#[path = "../etb_draw_lose_life_batch.rs"]
mod etb_draw_lose_life_batch;

#[path = "../etb_basic_search_tapped_batch.rs"]
mod etb_basic_search_tapped_batch;

#[path = "../flying_neg_pump_batch.rs"]
mod flying_neg_pump_batch;

#[path = "../aura_pump_haste_batch.rs"]
mod aura_pump_haste_batch;

#[path = "../flying_any_mana_batch.rs"]
mod flying_any_mana_batch;

#[path = "../equipment_haste_batch.rs"]
mod equipment_haste_batch;

#[path = "../mana_target_pump_batch.rs"]
mod mana_target_pump_batch;

#[path = "../haste_self_pump_batch.rs"]
mod haste_self_pump_batch;

#[path = "../trample_self_pump_batch.rs"]
mod trample_self_pump_batch;

#[path = "../naturalize_lifegain_batch.rs"]
mod naturalize_lifegain_batch;

#[path = "../damage_creature_lifegain_batch.rs"]
mod damage_creature_lifegain_batch;

#[path = "../prevention_shield_batch.rs"]
mod prevention_shield_batch;

#[path = "../etb_vanilla_tokens_batch.rs"]
mod etb_vanilla_tokens_batch;

#[path = "../sac_lands_cc_batch.rs"]
mod sac_lands_cc_batch;

#[path = "../investigate_lands_batch.rs"]
mod investigate_lands_batch;

#[path = "../artifact_lands_bridge_batch.rs"]
mod artifact_lands_bridge_batch;

#[path = "../tri_mana_obelisks_batch.rs"]
mod tri_mana_obelisks_batch;

#[path = "../sac_creature_three_batch.rs"]
mod sac_creature_three_batch;

#[path = "../blocks_pump_batch.rs"]
mod blocks_pump_batch;

#[path = "../becomes_target_sacrifice_batch.rs"]
mod becomes_target_sacrifice_batch;

#[path = "../flying_grant_activated_batch.rs"]
mod flying_grant_activated_batch;

#[path = "../unblockable_power_two_batch.rs"]
mod unblockable_power_two_batch;

#[path = "../horizon_canopy_cycle_batch.rs"]
mod horizon_canopy_cycle_batch;

#[path = "../slow_lands_batch.rs"]
mod slow_lands_batch;

#[path = "../fast_lands_batch.rs"]
mod fast_lands_batch;

#[path = "../abandoned_outpost_batch.rs"]
mod abandoned_outpost_batch;

#[path = "../desert_cycling_batch.rs"]
mod desert_cycling_batch;

#[path = "../botanical_plaza_batch.rs"]
mod botanical_plaza_batch;

#[path = "../sac_creature_self_pump_batch.rs"]
mod sac_creature_self_pump_batch;

#[path = "../cameo_artifacts_batch.rs"]
mod cameo_artifacts_batch;

#[path = "../sliver_anthem_controlled_batch.rs"]
mod sliver_anthem_controlled_batch;

#[path = "../pain_taplands_batch.rs"]
mod pain_taplands_batch;

#[path = "../cluestones_batch.rs"]
mod cluestones_batch;

#[path = "../lockets_batch.rs"]
mod lockets_batch;

#[path = "../banners_batch.rs"]
mod banners_batch;

#[path = "../other_anthems_batch.rs"]
mod other_anthems_batch;

#[path = "../flying_once_pump_batch.rs"]
mod flying_once_pump_batch;

#[path = "../etb_lose_life_flyers_batch.rs"]
mod etb_lose_life_flyers_batch;

#[path = "../etb_pump_flying_batch.rs"]
mod etb_pump_flying_batch;

#[path = "../mill_two_batch.rs"]
mod mill_two_batch;

#[path = "../blocked_by_power_two_batch.rs"]
mod blocked_by_power_two_batch;

#[path = "../max_one_blocker_batch.rs"]
mod max_one_blocker_batch;

#[path = "../counter_typed_spells_batch.rs"]
mod counter_typed_spells_batch;

#[path = "../graveyard_type_recursion_batch.rs"]
mod graveyard_type_recursion_batch;

#[path = "../bounce_spells_batch.rs"]
mod bounce_spells_batch;

#[path = "../etb_freeze_batch.rs"]
mod etb_freeze_batch;

#[path = "../dies_destroy_land_batch.rs"]
mod dies_destroy_land_batch;

#[path = "../graveyard_to_top_batch.rs"]
mod graveyard_to_top_batch;

#[path = "../look_three_batch.rs"]
mod look_three_batch;

#[path = "../team_counters_batch.rs"]
mod team_counters_batch;

#[path = "../keyword_only_batch.rs"]
mod keyword_only_batch;

#[path = "../multi_mana_producers_batch.rs"]
mod multi_mana_producers_batch;

#[path = "../double_strike_grants_batch.rs"]
mod double_strike_grants_batch;

#[path = "../x_pumps_batch.rs"]
mod x_pumps_batch;

#[path = "../draw_two_lose_two_batch.rs"]
mod draw_two_lose_two_batch;

#[path = "../attack_tap_batch.rs"]
mod attack_tap_batch;

#[path = "../untap_self_batch.rs"]
mod untap_self_batch;

#[path = "../sac_artifact_pump_batch.rs"]
mod sac_artifact_pump_batch;

#[path = "../q29_sac_artifact_ping_batch.rs"]
mod q29_sac_artifact_ping_batch;

#[path = "../q29_dies_another_counter_batch.rs"]
mod q29_dies_another_counter_batch;

#[path = "../q29_attack_may_tap_batch.rs"]
mod q29_attack_may_tap_batch;

#[path = "../q29_target_sacrifice_batch.rs"]
mod q29_target_sacrifice_batch;

#[path = "../q29_snow_basics_batch.rs"]
mod q29_snow_basics_batch;

#[path = "../q29_ally_counter_batch.rs"]
mod q29_ally_counter_batch;

#[path = "../q29_opponent_shrink_batch.rs"]
mod q29_opponent_shrink_batch;

#[path = "../q29_destroy_islands_batch.rs"]
mod q29_destroy_islands_batch;

#[path = "../q29_search_top_lose_two_batch.rs"]
mod q29_search_top_lose_two_batch;

#[path = "../q30_counter_draw_batch.rs"]
mod q30_counter_draw_batch;

#[path = "../q30_destroy_creature_filtered_batch.rs"]
mod q30_destroy_creature_filtered_batch;

#[path = "../q30_free_sac_outlets_batch.rs"]
mod q30_free_sac_outlets_batch;

#[path = "../q30_tap_looters_batch.rs"]
mod q30_tap_looters_batch;

#[path = "../q30_protection_remnants_batch.rs"]
mod q30_protection_remnants_batch;

#[path = "../q30_no_flying_block_batch.rs"]
mod q30_no_flying_block_batch;

#[path = "../q30_etb_naturalize_batch.rs"]
mod q30_etb_naturalize_batch;

#[path = "../q30_etb_bounce_batch.rs"]
mod q30_etb_bounce_batch;

#[path = "../q30_exile_creature_filtered_batch.rs"]
mod q30_exile_creature_filtered_batch;

#[path = "../q31_checklands_batch.rs"]
mod q31_checklands_batch;

#[path = "../q31_bounce_lands_batch.rs"]
mod q31_bounce_lands_batch;

#[path = "../q31_turbulent_lands_batch.rs"]
mod q31_turbulent_lands_batch;

#[path = "../q31_sphere_lands_batch.rs"]
mod q31_sphere_lands_batch;

#[path = "../q31_metalcraft_batch.rs"]
mod q31_metalcraft_batch;

#[path = "../q31_heroic_counters_batch.rs"]
mod q31_heroic_counters_batch;

#[path = "../q31_battle_cry_batch.rs"]
mod q31_battle_cry_batch;

#[path = "../q31_treasure_loot_batch.rs"]
mod q31_treasure_loot_batch;

#[path = "../q31_graveyard_top_draw_batch.rs"]
mod q31_graveyard_top_draw_batch;

#[path = "../q32_diamond_artifacts_batch.rs"]
mod q32_diamond_artifacts_batch;

#[path = "../q32_ramos_artifacts_batch.rs"]
mod q32_ramos_artifacts_batch;

#[path = "../q32_elder_lands_batch.rs"]
mod q32_elder_lands_batch;

#[path = "../q32_crystal_cycle_batch.rs"]
mod q32_crystal_cycle_batch;

#[path = "../q32_plus_minus_auras_batch.rs"]
mod q32_plus_minus_auras_batch;

#[path = "../q32_self_sac_ping_batch.rs"]
mod q32_self_sac_ping_batch;

#[path = "../q32_activated_lifegain_batch.rs"]
mod q32_activated_lifegain_batch;

#[path = "../q32_flying_untap_batch.rs"]
mod q32_flying_untap_batch;

#[path = "../q32_untap_pump_batch.rs"]
mod q32_untap_pump_batch;

#[path = "../q33_upkeep_damage_batch.rs"]
mod q33_upkeep_damage_batch;

#[path = "../q33_lifegain_counter_batch.rs"]
mod q33_lifegain_counter_batch;

#[path = "../q33_soul_warden_batch.rs"]
mod q33_soul_warden_batch;

#[path = "../q33_etb_team_counter_batch.rs"]
mod q33_etb_team_counter_batch;

#[path = "../q33_graveyard_self_return_batch.rs"]
mod q33_graveyard_self_return_batch;

#[path = "../q33_cost_reduction_batch.rs"]
mod q33_cost_reduction_batch;

#[path = "../q33_creature_mana_abilities_batch.rs"]
mod q33_creature_mana_abilities_batch;

#[path = "../q33_tapland_remnants_batch.rs"]
mod q33_tapland_remnants_batch;

#[path = "../q33_keyword_only_remnants_batch.rs"]
mod q33_keyword_only_remnants_batch;

#[path = "../q34_shrink_spells_batch.rs"]
mod q34_shrink_spells_batch;

#[path = "../q34_prevention_shields_batch.rs"]
mod q34_prevention_shields_batch;

#[path = "../q34_targeted_lifegain_batch.rs"]
mod q34_targeted_lifegain_batch;

#[path = "../q34_death_shrink_batch.rs"]
mod q34_death_shrink_batch;

#[path = "../q34_death_life_loss_batch.rs"]
mod q34_death_life_loss_batch;

#[path = "../q34_blocked_pump_batch.rs"]
mod q34_blocked_pump_batch;

#[path = "../q34_power_evasion_batch.rs"]
mod q34_power_evasion_batch;

#[path = "../q34_during_turn_pump_batch.rs"]
mod q34_during_turn_pump_batch;

#[path = "../q34_self_first_strike_batch.rs"]
mod q34_self_first_strike_batch;

#[path = "../q35_prevent_creature_batch.rs"]
mod q35_prevent_creature_batch;

#[path = "../q35_trample_pump_batch.rs"]
mod q35_trample_pump_batch;

#[path = "../q35_self_first_strike_batch.rs"]
mod q35_self_first_strike_batch;

#[path = "../q35_target_first_strike_batch.rs"]
mod q35_target_first_strike_batch;

#[path = "../q35_cant_block_batch.rs"]
mod q35_cant_block_batch;

#[path = "../q35_campus_lands_batch.rs"]
mod q35_campus_lands_batch;

#[path = "../q35_reach_pump_batch.rs"]
mod q35_reach_pump_batch;

#[path = "../q35_two_target_pump_batch.rs"]
mod q35_two_target_pump_batch;

#[path = "../q35_double_pump_shrink_batch.rs"]
mod q35_double_pump_shrink_batch;

#[path = "../q36_pump_scry_batch.rs"]
mod q36_pump_scry_batch;

#[path = "../q36_shrink_scry_batch.rs"]
mod q36_shrink_scry_batch;

#[path = "../q36_damage_scry_batch.rs"]
mod q36_damage_scry_batch;

#[path = "../q36_etb_mill_batch.rs"]
mod q36_etb_mill_batch;

#[path = "../q36_team_haste_batch.rs"]
mod q36_team_haste_batch;

#[path = "../q36_self_deathtouch_batch.rs"]
mod q36_self_deathtouch_batch;

#[path = "../q36_pump_fight_batch.rs"]
mod q36_pump_fight_batch;

#[path = "../q36_untap_reach_pump_batch.rs"]
mod q36_untap_reach_pump_batch;

#[path = "../q36_self_unblockable_batch.rs"]
mod q36_self_unblockable_batch;

#[path = "../q37_panorama_lands_batch.rs"]
mod q37_panorama_lands_batch;

#[path = "../q37_cycling_fetch_lands_batch.rs"]
mod q37_cycling_fetch_lands_batch;

#[path = "../q37_prevention_activated_batch.rs"]
mod q37_prevention_activated_batch;

#[path = "../q37_self_keyword_activated_batch.rs"]
mod q37_self_keyword_activated_batch;

#[path = "../q37_target_keyword_activated_batch.rs"]
mod q37_target_keyword_activated_batch;

#[path = "../q37_pump_keyword_batch.rs"]
mod q37_pump_keyword_batch;

#[path = "../q37_grant_keyword_batch.rs"]
mod q37_grant_keyword_batch;

#[path = "../q37_landfall_keyword_batch.rs"]
mod q37_landfall_keyword_batch;

#[path = "../q37_tap_keyword_activated_batch.rs"]
mod q37_tap_keyword_activated_batch;

#[path = "../q38_creature_player_sweep_batch.rs"]
mod q38_creature_player_sweep_batch;

#[path = "../q38_hand_damage_batch.rs"]
mod q38_hand_damage_batch;

#[path = "../q38_flyer_damage_batch.rs"]
mod q38_flyer_damage_batch;

#[path = "../q38_flyer_sweep_batch.rs"]
mod q38_flyer_sweep_batch;

#[path = "../q38_attacking_sweep_batch.rs"]
mod q38_attacking_sweep_batch;

#[path = "../q38_spiketail_counters_batch.rs"]
mod q38_spiketail_counters_batch;

#[path = "../q38_tap_power_batch.rs"]
mod q38_tap_power_batch;

#[path = "../q38_mountain_damage_batch.rs"]
mod q38_mountain_damage_batch;

#[path = "../q38_aura_pump_batch.rs"]
mod q38_aura_pump_batch;

#[path = "../q39_aura_static_keyword_batch.rs"]
mod q39_aura_static_keyword_batch;

#[path = "../q39_equipment_static_keyword_batch.rs"]
mod q39_equipment_static_keyword_batch;

#[path = "../q39_land_etb_target_batch.rs"]
mod q39_land_etb_target_batch;

#[path = "../q39_draw_discard_batch.rs"]
mod q39_draw_discard_batch;

#[path = "../q39_destroy_gain_life_batch.rs"]
mod q39_destroy_gain_life_batch;

#[path = "../q39_exile_simple_batch.rs"]
mod q39_exile_simple_batch;

#[path = "../q39_counter_rider_batch.rs"]
mod q39_counter_rider_batch;

#[path = "../q39_tap_ping_batch.rs"]
mod q39_tap_ping_batch;

#[path = "../q39_targeted_utility_lands_batch.rs"]
mod q39_targeted_utility_lands_batch;

#[path = "../q40_cohorts_batch.rs"]
mod q40_cohorts_batch;

#[path = "../q41_cohorts_batch.rs"]
mod q41_cohorts_batch;

#[path = "../q42_cohorts_batch.rs"]
mod q42_cohorts_batch;
#[path = "../q43_cohorts_batch.rs"]
mod q43_cohorts_batch;
#[path = "../q44_cohorts_batch.rs"]
mod q44_cohorts_batch;

#[path = "../q45_cohorts_batch.rs"]
mod q45_cohorts_batch;

#[path = "../q46_cohorts_batch.rs"]
mod q46_cohorts_batch;

#[path = "../q47_cohorts_batch.rs"]
mod q47_cohorts_batch;

#[path = "../q48_cohorts_batch.rs"]
mod q48_cohorts_batch;

#[path = "../q49_cohorts_batch.rs"]
mod q49_cohorts_batch;

#[path = "../q49_batch_b.rs"]
mod q49_batch_b;

#[path = "../q49_batch_c.rs"]
mod q49_batch_c;

#[path = "../q50_cohorts_batch.rs"]
mod q50_cohorts_batch;

#[path = "../q51_cohorts_batch.rs"]
mod q51_cohorts_batch;

#[path = "../q52_cohorts_batch.rs"]
mod q52_cohorts_batch;
#[path = "../q53_batch_a.rs"]
mod q53_batch_a;
#[path = "../q53_batch_b.rs"]
mod q53_batch_b;
#[path = "../q53_batch_c.rs"]
mod q53_batch_c;

#[path = "../q54_batch_a.rs"]
mod q54_batch_a;

#[path = "../q54_batch_b.rs"]
mod q54_batch_b;

#[path = "../q54_batch_c.rs"]
mod q54_batch_c;

#[path = "../q55_batch_a.rs"]
mod q55_batch_a;

#[path = "../q55_batch_b.rs"]
mod q55_batch_b;

#[path = "../q55_batch_c.rs"]
mod q55_batch_c;

#[path = "../q56_batch_a.rs"]
mod q56_batch_a;

#[path = "../q56_batch_b.rs"]
mod q56_batch_b;

#[path = "../q56_batch_c.rs"]
mod q56_batch_c;

#[path = "../battlebond_lands_batch.rs"]
mod battlebond_lands_batch;

#[path = "../issue_433_infinite_guideline_station.rs"]
mod issue_433_infinite_guideline_station;

#[path = "../issue_485_run_away_together.rs"]
mod issue_485_run_away_together;

#[path = "../q57_batch_a.rs"]
mod q57_batch_a;

#[path = "../q58_batch_a.rs"]
mod q58_batch_a;

#[path = "../q59_batch_a.rs"]
mod q59_batch_a;

#[path = "../q60_batch_a.rs"]
mod q60_batch_a;

#[path = "../q61_batch_a.rs"]
mod q61_batch_a;

#[path = "../q62_batch_a.rs"]
mod q62_batch_a;

#[path = "../q63_batch_a.rs"]
mod q63_batch_a;

#[path = "../q64_batch_a.rs"]
mod q64_batch_a;

#[path = "../q65_batch_a.rs"]
mod q65_batch_a;

#[path = "../q66_batch_a.rs"]
mod q66_batch_a;

#[path = "../q67_batch_a.rs"]
mod q67_batch_a;

#[path = "../q68_batch_a.rs"]
mod q68_batch_a;

#[path = "../q69_batch_a.rs"]
mod q69_batch_a;

#[path = "../q70_batch_a.rs"]
mod q70_batch_a;

#[path = "../q71_batch_a.rs"]
mod q71_batch_a;

#[path = "../q72_batch_a.rs"]
mod q72_batch_a;

#[path = "../q73_batch_a.rs"]
mod q73_batch_a;

#[path = "../q74_cycling_control.rs"]
mod q74_cycling_control;

#[path = "../q74_flashback_utility.rs"]
mod q74_flashback_utility;

#[path = "../q74_scry_riders.rs"]
mod q74_scry_riders;

#[path = "../q75_treasure_riders.rs"]
mod q75_treasure_riders;

#[path = "../q75_proliferate_riders.rs"]
mod q75_proliferate_riders;

#[path = "../q75_surveil_cantrips.rs"]
mod q75_surveil_cantrips;

#[path = "../q76_sliver_keywords.rs"]
mod q76_sliver_keywords;

#[path = "../q76_subtype_lords.rs"]
mod q76_subtype_lords;

#[path = "../q76_activated_draw.rs"]
mod q76_activated_draw;

#[path = "../q77_quality_removal.rs"]
mod q77_quality_removal;

#[path = "../q77_land_sac_life.rs"]
mod q77_land_sac_life;

#[path = "../q77_sac_artifact_destroy.rs"]
mod q77_sac_artifact_destroy;

#[path = "../q78_ritual_mana.rs"]
mod q78_ritual_mana;

#[path = "../q78_attack_removal_rider.rs"]
mod q78_attack_removal_rider;

#[path = "../q78_team_untap.rs"]
mod q78_team_untap;

#[path = "../q79_gain_life_drain.rs"]
mod q79_gain_life_drain;

#[path = "../q79_cast_damage.rs"]
mod q79_cast_damage;

#[path = "../q79_counter_riders.rs"]
mod q79_counter_riders;

#[path = "../q80_sliver_pump.rs"]
mod q80_sliver_pump;

#[path = "../q80_protection_keywords.rs"]
mod q80_protection_keywords;

#[path = "../q80_kicker_spells.rs"]
mod q80_kicker_spells;

#[path = "../q81_etb_target_pump.rs"]
mod q81_etb_target_pump;

#[path = "../q81_exile_nonland_rider.rs"]
mod q81_exile_nonland_rider;

#[path = "../q81_untap_team_rider.rs"]
mod q81_untap_team_rider;

#[path = "../q82_etb_tap_riders.rs"]
mod q82_etb_tap_riders;

#[path = "../q82_etb_stun_riders.rs"]
mod q82_etb_stun_riders;

#[path = "../q82_etb_food_riders.rs"]
mod q82_etb_food_riders;

#[path = "../q83_batch_a.rs"]
mod q83_batch_a;

#[path = "../q84_batch_a.rs"]
mod q84_batch_a;
#[path = "../q85_batch_a.rs"]
mod q85_batch_a;
#[path = "../q86_batch_a.rs"]
mod q86_batch_a;

#[path = "../issue_535_bounty_hunter.rs"]
mod issue_535_bounty_hunter;
#[path = "../issue_536_heroes_for_hire.rs"]
mod issue_536_heroes_for_hire;

#[path = "../issue_538_depletion_lands.rs"]
mod issue_538_depletion_lands;

#[path = "../issue_325_equipment_entry_tokens.rs"]
mod issue_325_equipment_entry_tokens;
#[path = "../issue_346_suspect.rs"]
mod issue_346_suspect;
#[path = "../issue_409_combat_damage_immunity.rs"]
mod issue_409_combat_damage_immunity;
#[path = "../issue_482_mass_damage_players.rs"]
mod issue_482_mass_damage_players;
#[path = "../issue_540_char_rumbler.rs"]
mod issue_540_char_rumbler;
#[path = "../issue_542_static_combat_prevention.rs"]
mod issue_542_static_combat_prevention;
#[path = "../issue_550_phase_schedule.rs"]
mod issue_550_phase_schedule;
#[path = "../issue_551_fear.rs"]
mod issue_551_fear;
#[path = "../issue_552_power_toughness_counters.rs"]
mod issue_552_power_toughness_counters;
#[path = "../issue_553_bone_harvest.rs"]
mod issue_553_bone_harvest;
#[path = "../issue_554_any_number_divided_damage.rs"]
mod issue_554_any_number_divided_damage;
#[path = "../issue_555_graveyard_count_cdas.rs"]
mod issue_555_graveyard_count_cdas;
#[path = "../issue_557_preparation_cards.rs"]
mod issue_557_preparation_cards;
#[path = "../issue_564_untap_symbol.rs"]
mod issue_564_untap_symbol;

#[path = "../issue_558_protection_qualities.rs"]
mod issue_558_protection_qualities;

#[path = "../spell_reflexive_triggers.rs"]
mod spell_reflexive_triggers;

#[path = "../issue_303_connive.rs"]
mod issue_303_connive;
#[path = "../issue_320_plot.rs"]
mod issue_320_plot;
#[path = "../issue_345_disguise.rs"]
mod issue_345_disguise;

#[path = "../issue_441_turn_face_up.rs"]
mod issue_441_turn_face_up;

#[path = "../issue_559_ability_source_library_top.rs"]
mod issue_559_ability_source_library_top;

#[path = "../issue_559_shadow.rs"]
mod issue_559_shadow;

#[path = "../issue_420_spell_cast_prohibitions.rs"]
mod issue_420_spell_cast_prohibitions;

#[path = "../q87_batch_a.rs"]
mod q87_batch_a;

#[path = "../q88_batch_a.rs"]
mod q88_batch_a;

#[path = "../q89_batch_a.rs"]
mod q89_batch_a;

#[path = "../q90_batch_a.rs"]
mod q90_batch_a;

#[path = "../q91_batch_a.rs"]
mod q91_batch_a;

#[path = "../q92_batch_a.rs"]
mod q92_batch_a;

#[path = "../q93_batch_a.rs"]
mod q93_batch_a;

#[path = "../q94_batch_a.rs"]
mod q94_batch_a;

#[path = "../q95_batch_a.rs"]
mod q95_batch_a;

#[path = "../q96_batch_a.rs"]
mod q96_batch_a;

#[path = "../issue_306_extra_land_plays_this_turn.rs"]
mod issue_306_extra_land_plays_this_turn;
#[path = "../issue_355_end_the_turn.rs"]
mod issue_355_end_the_turn;
#[path = "../issue_356_stack_departures.rs"]
mod issue_356_stack_departures;
#[path = "../issue_357_counter_placement_replacements.rs"]
mod issue_357_counter_placement_replacements;
#[path = "../issue_520_damage_receipt_exile.rs"]
mod issue_520_damage_receipt_exile;

#[path = "../chosen_mana.rs"]
mod chosen_mana;

#[path = "../blink.rs"]
mod blink;
#[path = "../each_player_who.rs"]
mod each_player_who;
#[path = "../graveyard_functioning_triggers.rs"]
mod graveyard_functioning_triggers;
#[path = "../issue_349_red_herring.rs"]
mod issue_349_red_herring;
#[path = "../multikicker_colored_fee.rs"]
mod multikicker_colored_fee;
#[path = "../odyssey_eggs.rs"]
mod odyssey_eggs;
#[path = "../players_matching_count.rs"]
mod players_matching_count;

#[path = "../issue_347_endure_cohort.rs"]
mod issue_347_endure_cohort;

#[path = "../issue_561_attacking_self_statics.rs"]
mod issue_561_attacking_self_statics;

#[path = "../issue_304_roles.rs"]
mod issue_304_roles;
#[path = "../issue_308_speed.rs"]
mod issue_308_speed;
#[path = "../issue_330_graveyard_exile.rs"]
mod issue_330_graveyard_exile;
#[path = "../issue_330_leylines.rs"]
mod issue_330_leylines;
#[path = "../issue_366_graveyard_keywords.rs"]
mod issue_366_graveyard_keywords;
#[path = "../issue_562_saddle_record.rs"]
mod issue_562_saddle_record;
#[path = "../q109_batch.rs"]
mod q109_batch;

#[path = "../q110_batch_a.rs"]
mod q110_batch_a;

#[path = "../q110_batch_b.rs"]
mod q110_batch_b;

#[path = "../q110_batch_c.rs"]
mod q110_batch_c;

#[path = "../q111_batch_a.rs"]
mod q111_batch_a;

#[path = "../q112_batch_a.rs"]
mod q112_batch_a;

#[path = "../q113_batch_a.rs"]
mod q113_batch_a;

#[path = "../q114_batch_a.rs"]
mod q114_batch_a;

#[path = "../q115_batch_a.rs"]
mod q115_batch_a;

#[path = "../q116_batch_a.rs"]
mod q116_batch_a;

#[path = "../q117_batch_a.rs"]
mod q117_batch_a;

#[path = "../q118_batch_a.rs"]
mod q118_batch_a;

#[path = "../q119_batch_a.rs"]
mod q119_batch_a;

#[path = "../q120_batch_a.rs"]
mod q120_batch_a;

#[path = "../q121_batch_a.rs"]
mod q121_batch_a;

#[path = "../q122_batch_a.rs"]
mod q122_batch_a;

#[path = "../q123_batch_a.rs"]
mod q123_batch_a;

#[path = "../q124_batch_a.rs"]
mod q124_batch_a;

#[path = "../q125_batch_a.rs"]
mod q125_batch_a;

#[path = "../q126_batch_a.rs"]
mod q126_batch_a;

#[path = "../q127_batch_a.rs"]
mod q127_batch_a;

#[path = "../q128_batch_a.rs"]
mod q128_batch_a;

#[path = "../q129_batch_a.rs"]
mod q129_batch_a;
#[path = "../q130_batch_a.rs"]
mod q130_batch_a;
#[path = "../q131_batch_a.rs"]
mod q131_batch_a;

#[path = "../q132_batch_a.rs"]
mod q132_batch_a;

#[path = "../q133_batch_a.rs"]
mod q133_batch_a;

#[path = "../q134_batch_a.rs"]
mod q134_batch_a;

#[path = "../q135_batch_a.rs"]
mod q135_batch_a;

#[path = "../q136_batch_a.rs"]
mod q136_batch_a;

#[path = "../q137_batch_a.rs"]
mod q137_batch_a;

#[path = "../q138_batch_a.rs"]
mod q138_batch_a;

#[path = "../q139_batch_a.rs"]
mod q139_batch_a;

#[path = "../q140_batch_a.rs"]
mod q140_batch_a;

#[path = "../q141_batch_a.rs"]
mod q141_batch_a;

#[path = "../q142_batch_a.rs"]
mod q142_batch_a;

#[path = "../q143_batch_a.rs"]
mod q143_batch_a;

#[path = "../q144_batch_a.rs"]
mod q144_batch_a;

#[path = "../q145_batch_a.rs"]
mod q145_batch_a;

#[path = "../q146_batch_a.rs"]
mod q146_batch_a;

#[path = "../q147_batch_a.rs"]
mod q147_batch_a;

#[path = "../q148_batch_a.rs"]
mod q148_batch_a;

#[path = "../q148_batch_b.rs"]
mod q148_batch_b;

#[path = "../q148_batch_c.rs"]
mod q148_batch_c;

#[path = "../q149_batch_a.rs"]
mod q149_batch_a;

#[path = "../q149_batch_b.rs"]
mod q149_batch_b;

#[path = "../q149_batch_c.rs"]
mod q149_batch_c;

#[path = "../q150_batch_a.rs"]
mod q150_batch_a;

#[path = "../q150_batch_b.rs"]
mod q150_batch_b;

#[path = "../q150_batch_c.rs"]
mod q150_batch_c;

#[path = "../q151_batch_a.rs"]
mod q151_batch_a;

#[path = "../q151_batch_b.rs"]
mod q151_batch_b;

#[path = "../q151_batch_c.rs"]
mod q151_batch_c;

#[path = "../q152_batch_a.rs"]
mod q152_batch_a;

#[path = "../q152_batch_b.rs"]
mod q152_batch_b;

#[path = "../q152_batch_c.rs"]
mod q152_batch_c;

#[path = "../q153_batch_a.rs"]
mod q153_batch_a;

#[path = "../q153_batch_b.rs"]
mod q153_batch_b;

#[path = "../q155_batch_a.rs"]
mod q155_batch_a;

#[path = "../q155_batch_b.rs"]
mod q155_batch_b;

#[path = "../q155_batch_c.rs"]
mod q155_batch_c;

#[path = "../q156_batch_a.rs"]
mod q156_batch_a;

#[path = "../q157_batch_a.rs"]
mod q157_batch_a;
#[path = "../q158_batch_a.rs"]
mod q158_batch_a;
#[path = "../q159_batch_a.rs"]
mod q159_batch_a;
#[path = "../q160_batch_a.rs"]
mod q160_batch_a;
#[path = "../q161_batch_a.rs"]
mod q161_batch_a;

#[path = "../q162_batch_a.rs"]
mod q162_batch_a;

#[path = "../q163_batch_a.rs"]
mod q163_batch_a;

#[path = "../q164_batch_a.rs"]
mod q164_batch_a;

#[path = "../q165_batch_a.rs"]
mod q165_batch_a;

#[path = "../q166_batch_a.rs"]
mod q166_batch_a;

#[path = "../q167_batch_a.rs"]
mod q167_batch_a;

#[path = "../q168_batch_a.rs"]
mod q168_batch_a;

#[path = "../q169_batch_a.rs"]
mod q169_batch_a;

#[path = "../q170_batch_a.rs"]
mod q170_batch_a;

#[path = "../q171_batch_a.rs"]
mod q171_batch_a;

#[path = "../q172_batch_a.rs"]
mod q172_batch_a;

#[path = "../q173_batch_a.rs"]
mod q173_batch_a;

#[path = "../q174_batch_a.rs"]
mod q174_batch_a;

#[path = "../q175_batch_a.rs"]
mod q175_batch_a;

#[path = "../q176_batch_a.rs"]
mod q176_batch_a;

#[path = "../q177_batch_a.rs"]
mod q177_batch_a;

#[path = "../q178_batch_a.rs"]
mod q178_batch_a;

#[path = "../q179_batch_a.rs"]
mod q179_batch_a;

#[path = "../q180_batch_a.rs"]
mod q180_batch_a;

#[path = "../q181_batch_a.rs"]
mod q181_batch_a;

#[path = "../q182_batch_a.rs"]
mod q182_batch_a;

#[path = "../q183_batch_a.rs"]
mod q183_batch_a;

#[path = "../q184_batch_a.rs"]
mod q184_batch_a;

#[path = "../q185_batch_a.rs"]
mod q185_batch_a;

#[path = "../q186_batch_a.rs"]
mod q186_batch_a;

#[path = "../q187_batch_a.rs"]
mod q187_batch_a;

#[path = "../q188_batch_a.rs"]
mod q188_batch_a;

#[path = "../q189_batch_a.rs"]
mod q189_batch_a;

#[path = "../q190_batch_a.rs"]
mod q190_batch_a;

#[path = "../q191_batch_a.rs"]
mod q191_batch_a;

#[path = "../q192_batch_a.rs"]
mod q192_batch_a;

#[path = "../q193_batch_a.rs"]
mod q193_batch_a;

#[path = "../q194_batch_a.rs"]
mod q194_batch_a;

#[path = "../q195_batch_a.rs"]
mod q195_batch_a;

#[path = "../q196_batch_a.rs"]
mod q196_batch_a;

#[path = "../q197_batch_a.rs"]
mod q197_batch_a;

#[path = "../q198_batch_a.rs"]
mod q198_batch_a;

#[path = "../q199_batch_a.rs"]
mod q199_batch_a;

#[path = "../q200_batch_a.rs"]
mod q200_batch_a;

#[path = "../q201_batch_a.rs"]
mod q201_batch_a;

#[path = "../q202_batch_a.rs"]
mod q202_batch_a;

#[path = "../q203_batch_a.rs"]
mod q203_batch_a;

#[path = "../q204_batch_a.rs"]
mod q204_batch_a;

#[path = "../q205_batch_a.rs"]
mod q205_batch_a;

#[path = "../q206_batch_a.rs"]
mod q206_batch_a;

#[path = "../issue_292_chosen_color.rs"]
mod issue_292_chosen_color;

#[path = "../issue_566_linked_choices.rs"]
mod issue_566_linked_choices;

#[path = "../issue_305_mayhem.rs"]
mod issue_305_mayhem;

#[path = "../issue_293_mill_choice.rs"]
mod issue_293_mill_choice;

#[path = "../issue_295_hand_land.rs"]
mod issue_295_hand_land;
