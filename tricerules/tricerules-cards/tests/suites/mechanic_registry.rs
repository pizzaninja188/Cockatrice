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
#[path = "../issue_106_mobilize.rs"]
mod issue_106_mobilize;
#[path = "../issue_110_library_search.rs"]
mod issue_110_library_search;
#[path = "../issue_115_attachment_observers.rs"]
mod issue_115_attachment_observers;
#[path = "../issue_120_source_relative_abilities.rs"]
mod issue_120_source_relative_abilities;
#[path = "../issue_130_calibration_creatures.rs"]
mod issue_130_calibration_creatures;
#[path = "../issue_141_target_schema.rs"]
mod issue_141_target_schema;
#[path = "../issue_155_attachment_actions.rs"]
mod issue_155_attachment_actions;
#[path = "../issue_156_event_observer_cards.rs"]
mod issue_156_event_observer_cards;
#[path = "../issue_163_calibration_cards.rs"]
mod issue_163_calibration_cards;
#[path = "../issue_178_aggregate_object_payments.rs"]
mod issue_178_aggregate_object_payments;
#[path = "../issue_181_spell_mana_spent.rs"]
mod issue_181_spell_mana_spent;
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
#[path = "../issue_206_explore.rs"]
mod issue_206_explore;
#[path = "../issue_210_demolition_field.rs"]
mod issue_210_demolition_field;
#[path = "../issue_217_target_power_scale.rs"]
mod issue_217_target_power_scale;
#[path = "../issue_218_battlefield_exile_cost.rs"]
mod issue_218_battlefield_exile_cost;
#[path = "../issue_225_mass_tap.rs"]
mod issue_225_mass_tap;
#[path = "../issue_228_library_selection.rs"]
mod issue_228_library_selection;
#[path = "../issue_237_token_copy_source.rs"]
mod issue_237_token_copy_source;
#[path = "../issue_279_landfall_damage.rs"]
mod issue_279_landfall_damage;
#[path = "../issue_280_increment.rs"]
mod issue_280_increment;
#[path = "../issue_281_etb_recursion.rs"]
mod issue_281_etb_recursion;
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
#[path = "../issue_341_static_spell_cost_filter.rs"]
mod issue_341_static_spell_cost_filter;
#[path = "../issue_342_graveyard_static_scaling.rs"]
mod issue_342_graveyard_static_scaling;
#[path = "../issue_359_direct_ron.rs"]
mod issue_359_direct_ron;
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
#[path = "../issue_404_additional_combat_phase.rs"]
mod issue_404_additional_combat_phase;
#[path = "../issue_408_winter_misanthropic_guide.rs"]
mod issue_408_winter_misanthropic_guide;
#[path = "../issue_414_enters_with_minus_counters.rs"]
mod issue_414_enters_with_minus_counters;
#[path = "../issue_422_keyword_cost_contributions.rs"]
mod issue_422_keyword_cost_contributions;
#[path = "../issue_423_station_threshold_batch.rs"]
mod issue_423_station_threshold_batch;
#[path = "../issue_424_triggered_modal_etb.rs"]
mod issue_424_triggered_modal_etb;
#[path = "../issue_425_choose_one_or_both.rs"]
mod issue_425_choose_one_or_both;
#[path = "../issue_427_firebending_batch.rs"]
mod issue_427_firebending_batch;
#[path = "../issue_428_choose_two.rs"]
mod issue_428_choose_two;
#[path = "../issue_429_aura_restriction.rs"]
mod issue_429_aura_restriction;
#[path = "../issue_444_commands.rs"]
mod issue_444_commands;
#[path = "../issue_445_target_player_tokens.rs"]
mod issue_445_target_player_tokens;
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
#[path = "../issue_479_land_comparison.rs"]
mod issue_479_land_comparison;
#[path = "../issue_481_conditional_library_choices.rs"]
mod issue_481_conditional_library_choices;
#[path = "../issue_490_beza.rs"]
mod issue_490_beza;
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
#[path = "../issue_52_composite_activated_costs.rs"]
mod issue_52_composite_activated_costs;
#[path = "../issue_546_carrion_grub.rs"]
mod issue_546_carrion_grub;
#[path = "../issue_54_activation_restrictions.rs"]
mod issue_54_activation_restrictions;
#[path = "../issue_67_board_state_trigger_conditions.rs"]
mod issue_67_board_state_trigger_conditions;
#[path = "../issue_79_name_counter_scopes.rs"]
mod issue_79_name_counter_scopes;
#[path = "../issue_85_creature_damage.rs"]
mod issue_85_creature_damage;
#[path = "../issue_89_battlefield_to_library.rs"]
mod issue_89_battlefield_to_library;
#[path = "../lifelink_pump_batch.rs"]
mod lifelink_pump_batch;
#[path = "../mass_shrink_batch.rs"]
mod mass_shrink_batch;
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

#[path = "../q103_batch_c.rs"]
mod q103_batch_c;
#[path = "../q104_batch_bc.rs"]
mod q104_batch_bc;

#[path = "../q106_batch.rs"]
mod q106_batch;

#[path = "../q107_batch.rs"]
mod q107_batch;
#[path = "../q108_batch.rs"]
mod q108_batch;

#[path = "../prowess_creatures_batch.rs"]
mod prowess_creatures_batch;

#[path = "../flying_etb_scry_batch.rs"]
mod flying_etb_scry_batch;

#[path = "../colorless_double_mana_batch.rs"]
mod colorless_double_mana_batch;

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

#[path = "../flier_regenerate_batch.rs"]
mod flier_regenerate_batch;

#[path = "../trample_self_pump_batch.rs"]
mod trample_self_pump_batch;

#[path = "../etb_vanilla_tokens_batch.rs"]
mod etb_vanilla_tokens_batch;

#[path = "../blocks_pump_batch.rs"]
mod blocks_pump_batch;

#[path = "../keyword_only_batch.rs"]
mod keyword_only_batch;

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

#[path = "../q33_keyword_only_remnants_batch.rs"]
mod q33_keyword_only_remnants_batch;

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

#[path = "../q39_tap_ping_batch.rs"]
mod q39_tap_ping_batch;

#[path = "../q39_targeted_utility_lands_batch.rs"]
mod q39_targeted_utility_lands_batch;

#[path = "../q43_cohorts_batch.rs"]
mod q43_cohorts_batch;
#[path = "../q45_cohorts_batch.rs"]
mod q45_cohorts_batch;

#[path = "../q46_cohorts_batch.rs"]
mod q46_cohorts_batch;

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

#[path = "../q56_batch_b.rs"]
mod q56_batch_b;

#[path = "../issue_485_run_away_together.rs"]
mod issue_485_run_away_together;

#[path = "../q62_batch_a.rs"]
mod q62_batch_a;

#[path = "../q63_batch_a.rs"]
mod q63_batch_a;

#[path = "../q64_batch_a.rs"]
mod q64_batch_a;

#[path = "../q83_batch_a.rs"]
mod q83_batch_a;

#[path = "../issue_325_equipment_entry_tokens.rs"]
mod issue_325_equipment_entry_tokens;
#[path = "../issue_346_suspect.rs"]
mod issue_346_suspect;
#[path = "../issue_409_combat_damage_immunity.rs"]
mod issue_409_combat_damage_immunity;
#[path = "../issue_482_mass_damage_players.rs"]
mod issue_482_mass_damage_players;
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
#[path = "../issue_557_preparation_cards.rs"]
mod issue_557_preparation_cards;
#[path = "../issue_564_untap_symbol.rs"]
mod issue_564_untap_symbol;
#[path = "../q84_batch_a.rs"]
mod q84_batch_a;

#[path = "../issue_558_protection_qualities.rs"]
mod issue_558_protection_qualities;

#[path = "../issue_303_connive.rs"]
mod issue_303_connive;
#[path = "../issue_320_plot.rs"]
mod issue_320_plot;
#[path = "../issue_345_disguise.rs"]
mod issue_345_disguise;
#[path = "../issue_361_paradigm.rs"]
mod issue_361_paradigm;

#[path = "../issue_441_turn_face_up.rs"]
mod issue_441_turn_face_up;

#[path = "../issue_559_ability_source_library_top.rs"]
mod issue_559_ability_source_library_top;

#[path = "../issue_559_shadow.rs"]
mod issue_559_shadow;

#[path = "../issue_420_spell_cast_prohibitions.rs"]
mod issue_420_spell_cast_prohibitions;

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
#[path = "../issue_357_counter_placement_replacements.rs"]
mod issue_357_counter_placement_replacements;
#[path = "../issue_520_damage_receipt_exile.rs"]
mod issue_520_damage_receipt_exile;

#[path = "../blink.rs"]
mod blink;
#[path = "../each_player_who.rs"]
mod each_player_who;
#[path = "../graveyard_functioning_triggers.rs"]
mod graveyard_functioning_triggers;
#[path = "../issue_349_red_herring.rs"]
mod issue_349_red_herring;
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
#[path = "../issue_366_graveyard_keywords.rs"]
mod issue_366_graveyard_keywords;
#[path = "../issue_562_saddle_record.rs"]
mod issue_562_saddle_record;
#[path = "../q109_batch.rs"]
mod q109_batch;

#[path = "../q121_batch_a.rs"]
mod q121_batch_a;

#[path = "../q136_batch_a.rs"]
mod q136_batch_a;

#[path = "../q137_batch_a.rs"]
mod q137_batch_a;

#[path = "../q149_batch_a.rs"]
mod q149_batch_a;

#[path = "../q150_batch_a.rs"]
mod q150_batch_a;

#[path = "../q150_batch_b.rs"]
mod q150_batch_b;

#[path = "../q151_batch_a.rs"]
mod q151_batch_a;

#[path = "../q155_batch_a.rs"]
mod q155_batch_a;

#[path = "../q156_batch_a.rs"]
mod q156_batch_a;

#[path = "../q158_batch_a.rs"]
mod q158_batch_a;
#[path = "../q159_batch_a.rs"]
mod q159_batch_a;
#[path = "../q162_batch_a.rs"]
mod q162_batch_a;

#[path = "../q165_batch_a.rs"]
mod q165_batch_a;

#[path = "../q169_batch_a.rs"]
mod q169_batch_a;

#[path = "../q171_batch_a.rs"]
mod q171_batch_a;

#[path = "../q173_batch_a.rs"]
mod q173_batch_a;

#[path = "../q178_batch_a.rs"]
mod q178_batch_a;

#[path = "../q179_batch_a.rs"]
mod q179_batch_a;

#[path = "../q182_batch_a.rs"]
mod q182_batch_a;

#[path = "../q183_batch_a.rs"]
mod q183_batch_a;

#[path = "../q189_batch_a.rs"]
mod q189_batch_a;

#[path = "../q191_batch_a.rs"]
mod q191_batch_a;

#[path = "../issue_292_chosen_color.rs"]
mod issue_292_chosen_color;

#[path = "../issue_566_linked_choices.rs"]
mod issue_566_linked_choices;

#[path = "../issue_305_mayhem.rs"]
mod issue_305_mayhem;

#[path = "../issue_293_mill_choice.rs"]
mod issue_293_mill_choice;

#[path = "../q105_batch.rs"]
mod q105_batch;
