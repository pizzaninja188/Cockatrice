//! Scripted command sequences, split into themed submodules.
//!
//! The scenario tests are spread over `scenario.rs` and `scenario_2.rs` to `scenario_4.rs`, so an
//! edit rebuilds a quarter of them and the four crates compile in parallel. Which crate holds a
//! module has no meaning: add a new module to the crate with the fewest lines. `#[path]` keeps
//! every module under `tests/scenario/`, where Cargo does not see it as a test binary of its own.

#[path = "scenario/helpers.rs"]
mod helpers;

#[path = "scenario/ability_logs.rs"]
mod ability_logs;

#[path = "scenario/agonizing_syphon_batch.rs"]
mod agonizing_syphon_batch;

#[path = "scenario/anti_venom.rs"]
mod anti_venom;

#[path = "scenario/any_color_mana_batch.rs"]
mod any_color_mana_batch;

#[path = "scenario/arachnoid_adaptation_batch.rs"]
mod arachnoid_adaptation_batch;

#[path = "scenario/battle_land_cycle_batch.rs"]
mod battle_land_cycle_batch;

#[path = "scenario/captains_tutelage_batch.rs"]
mod captains_tutelage_batch;

#[path = "scenario/chaos_warp.rs"]
mod chaos_warp;

#[path = "scenario/combat_keywords.rs"]
mod combat_keywords;

#[path = "scenario/conditional_characteristics.rs"]
mod conditional_characteristics;

#[path = "scenario/conditional_spell_costs.rs"]
mod conditional_spell_costs;

#[path = "scenario/counter_creature_spell_batch.rs"]
mod counter_creature_spell_batch;

#[path = "scenario/counter_typed_spells_batch.rs"]
mod counter_typed_spells_batch;

#[path = "scenario/damage_prevention.rs"]
mod damage_prevention;

#[path = "scenario/deck_coverage_ajani_steadfast.rs"]
mod deck_coverage_ajani_steadfast;

#[path = "scenario/deck_coverage_anarchomancer_mastermind.rs"]
mod deck_coverage_anarchomancer_mastermind;

#[path = "scenario/deck_coverage_brokers_ascendancy.rs"]
mod deck_coverage_brokers_ascendancy;

#[path = "scenario/deck_coverage_chimil.rs"]
mod deck_coverage_chimil;

#[path = "scenario/deck_coverage_chromatic_lantern.rs"]
mod deck_coverage_chromatic_lantern;

#[path = "scenario/deck_coverage_chromatic_star.rs"]
mod deck_coverage_chromatic_star;

#[path = "scenario/deck_coverage_copy_aura_cards.rs"]
mod deck_coverage_copy_aura_cards;

#[path = "scenario/deck_coverage_cursed_mirror.rs"]
mod deck_coverage_cursed_mirror;

#[path = "scenario/deck_coverage_darksteel_plate.rs"]
mod deck_coverage_darksteel_plate;

#[path = "scenario/deck_coverage_devoid.rs"]
mod deck_coverage_devoid;

#[path = "scenario/deck_coverage_draw_replacements.rs"]
mod deck_coverage_draw_replacements;

#[path = "scenario/deck_coverage_duplicant.rs"]
mod deck_coverage_duplicant;

#[path = "scenario/deck_coverage_exotic_orchard.rs"]
mod deck_coverage_exotic_orchard;

#[path = "scenario/deck_coverage_fair_steel.rs"]
mod deck_coverage_fair_steel;

#[path = "scenario/deck_coverage_flux_abundance.rs"]
mod deck_coverage_flux_abundance;

#[path = "scenario/deck_coverage_frantic_search.rs"]
mod deck_coverage_frantic_search;

#[path = "scenario/deck_coverage_glorious_sunrise.rs"]
mod deck_coverage_glorious_sunrise;

#[path = "scenario/deck_coverage_hideaway_four.rs"]
mod deck_coverage_hideaway_four;

#[path = "scenario/deck_coverage_ichormoon_gauntlet.rs"]
mod deck_coverage_ichormoon_gauntlet;

#[path = "scenario/deck_coverage_innkeepers_talent.rs"]
mod deck_coverage_innkeepers_talent;

#[path = "scenario/deck_coverage_jace_cunning_castaway.rs"]
mod deck_coverage_jace_cunning_castaway;

#[path = "scenario/deck_coverage_khalni_ambush.rs"]
mod deck_coverage_khalni_ambush;

#[path = "scenario/deck_coverage_krark_clan_ironworks.rs"]
mod deck_coverage_krark_clan_ironworks;

#[path = "scenario/deck_coverage_looting.rs"]
mod deck_coverage_looting;

#[path = "scenario/deck_coverage_mana_reflection.rs"]
mod deck_coverage_mana_reflection;

#[path = "scenario/deck_coverage_memory_jar.rs"]
mod deck_coverage_memory_jar;

#[path = "scenario/deck_coverage_mithril_coat.rs"]
mod deck_coverage_mithril_coat;

#[path = "scenario/deck_coverage_monument_to_endurance.rs"]
mod deck_coverage_monument_to_endurance;

#[path = "scenario/deck_coverage_mycosynth_lattice_mana.rs"]
mod deck_coverage_mycosynth_lattice_mana;

#[path = "scenario/deck_coverage_myr_battlesphere.rs"]
mod deck_coverage_myr_battlesphere;

#[path = "scenario/deck_coverage_nesting_grounds.rs"]
mod deck_coverage_nesting_grounds;

#[path = "scenario/deck_coverage_opponent_draw.rs"]
mod deck_coverage_opponent_draw;

#[path = "scenario/deck_coverage_pentad_prism.rs"]
mod deck_coverage_pentad_prism;

#[path = "scenario/deck_coverage_pentavus.rs"]
mod deck_coverage_pentavus;

#[path = "scenario/deck_coverage_proft_eidetic_memory.rs"]
mod deck_coverage_proft_eidetic_memory;

#[path = "scenario/deck_coverage_psychosis_crawler.rs"]
mod deck_coverage_psychosis_crawler;

#[path = "scenario/deck_coverage_solemn_simulacrum.rs"]
mod deck_coverage_solemn_simulacrum;

#[path = "scenario/deck_coverage_summoning_station.rs"]
mod deck_coverage_summoning_station;

#[path = "scenario/deck_coverage_sword_of_war_and_peace.rs"]
mod deck_coverage_sword_of_war_and_peace;

#[path = "scenario/deck_coverage_teferi_master_of_time.rs"]
mod deck_coverage_teferi_master_of_time;

#[path = "scenario/deck_coverage_teferi_temporal_archmage_minus_ten.rs"]
mod deck_coverage_teferi_temporal_archmage_minus_ten;

#[path = "scenario/deck_coverage_tekuthal.rs"]
mod deck_coverage_tekuthal;

#[path = "scenario/deck_coverage_thran_dynamo.rs"]
mod deck_coverage_thran_dynamo;

#[path = "scenario/deck_coverage_titan.rs"]
mod deck_coverage_titan;

#[path = "scenario/deck_coverage_trading_post.rs"]
mod deck_coverage_trading_post;

#[path = "scenario/deck_coverage_vraska_betrayals_sting.rs"]
mod deck_coverage_vraska_betrayals_sting;

#[path = "scenario/deck_coverage_windfall.rs"]
mod deck_coverage_windfall;

#[path = "scenario/deck_coverage_zenith_chronicler.rs"]
mod deck_coverage_zenith_chronicler;

#[path = "scenario/deploy_the_gatewatch.rs"]
mod deploy_the_gatewatch;

#[path = "scenario/desert_cycling_batch.rs"]
mod desert_cycling_batch;

#[path = "scenario/destroy_attacking_batch.rs"]
mod destroy_attacking_batch;

#[path = "scenario/destroy_tapped_batch.rs"]
mod destroy_tapped_batch;

#[path = "scenario/dies_drain_batch.rs"]
mod dies_drain_batch;

#[path = "scenario/dies_gain_life_batch.rs"]
mod dies_gain_life_batch;

#[path = "scenario/dies_shrink_opponent_batch.rs"]
mod dies_shrink_opponent_batch;

#[path = "scenario/double_strike_grants_batch.rs"]
mod double_strike_grants_batch;

#[path = "scenario/draw_discard_tail.rs"]
mod draw_discard_tail;

#[path = "scenario/draw_three_discard_batch.rs"]
mod draw_three_discard_batch;

#[path = "scenario/entering_trigger_suppression.rs"]
mod entering_trigger_suppression;

#[path = "scenario/etb_damage_any_target_batch.rs"]
mod etb_damage_any_target_batch;

#[path = "scenario/etb_team_pump_batch.rs"]
mod etb_team_pump_batch;

#[path = "scenario/exile_target_creature_batch.rs"]
mod exile_target_creature_batch;

#[path = "scenario/first_strike_batch.rs"]
mod first_strike_batch;

#[path = "scenario/first_strike_scry_batch.rs"]
mod first_strike_scry_batch;

#[path = "scenario/flash_aura_pump_batch.rs"]
mod flash_aura_pump_batch;

#[path = "scenario/flying_cant_block_batch.rs"]
mod flying_cant_block_batch;

#[path = "scenario/flying_creatures_batch.rs"]
mod flying_creatures_batch;

#[path = "scenario/flying_cycling_two_batch.rs"]
mod flying_cycling_two_batch;

#[path = "scenario/flying_protection_batch.rs"]
mod flying_protection_batch;

#[path = "scenario/font_of_mythos.rs"]
mod font_of_mythos;

#[path = "scenario/graveyard_type_recursion_batch.rs"]
mod graveyard_type_recursion_batch;

#[path = "scenario/hand_size_upkeep_cohort.rs"]
mod hand_size_upkeep_cohort;

#[path = "scenario/hieromancers_cage_batch.rs"]
mod hieromancers_cage_batch;

#[path = "scenario/investigate_lands_batch.rs"]
mod investigate_lands_batch;

#[path = "scenario/issue_107_graveyard_actions.rs"]
mod issue_107_graveyard_actions;

#[path = "scenario/issue_113_characteristic_setting.rs"]
mod issue_113_characteristic_setting;

#[path = "scenario/issue_115_attachment_observers.rs"]
mod issue_115_attachment_observers;

#[path = "scenario/issue_116_condition_branches.rs"]
mod issue_116_condition_branches;

#[path = "scenario/issue_119_self_combat_restrictions.rs"]
mod issue_119_self_combat_restrictions;

#[path = "scenario/issue_121_player_set_zone_effects.rs"]
mod issue_121_player_set_zone_effects;

#[path = "scenario/issue_126_opponent_hand_exile.rs"]
mod issue_126_opponent_hand_exile;

#[path = "scenario/issue_127_trigger_event_filters.rs"]
mod issue_127_trigger_event_filters;

#[path = "scenario/issue_130_calibration_creatures.rs"]
mod issue_130_calibration_creatures;

#[path = "scenario/issue_139_pending_trigger_publication.rs"]
mod issue_139_pending_trigger_publication;

#[path = "scenario/issue_152_exhaust.rs"]
mod issue_152_exhaust;

#[path = "scenario/issue_158_predicates.rs"]
mod issue_158_predicates;

#[path = "scenario/issue_160_blocker_constraints.rs"]
mod issue_160_blocker_constraints;

#[path = "scenario/issue_177_multi_option_cast_costs.rs"]
mod issue_177_multi_option_cast_costs;

#[path = "scenario/issue_178_aggregate_object_payments.rs"]
mod issue_178_aggregate_object_payments;

#[path = "scenario/issue_181_spell_mana_spent.rs"]
mod issue_181_spell_mana_spent;

#[path = "scenario/issue_182_teamwork.rs"]
mod issue_182_teamwork;

#[path = "scenario/issue_187_base_pt.rs"]
mod issue_187_base_pt;

#[path = "scenario/issue_188_chosen_equipment_attachment.rs"]
mod issue_188_chosen_equipment_attachment;

#[path = "scenario/issue_192_calibration_cards.rs"]
mod issue_192_calibration_cards;

#[path = "scenario/issue_194_dynamic_scope_combat_restrictions.rs"]
mod issue_194_dynamic_scope_combat_restrictions;

#[path = "scenario/issue_200_enduring_curiosity.rs"]
mod issue_200_enduring_curiosity;

#[path = "scenario/issue_202_hidden_lair.rs"]
mod issue_202_hidden_lair;

#[path = "scenario/issue_207_stack_abilities.rs"]
mod issue_207_stack_abilities;

#[path = "scenario/issue_209_entry_life_payment.rs"]
mod issue_209_entry_life_payment;

#[path = "scenario/issue_211_reflexive_counter_placement.rs"]
mod issue_211_reflexive_counter_placement;

#[path = "scenario/issue_212_passages.rs"]
mod issue_212_passages;

#[path = "scenario/issue_218_battlefield_exile_cost.rs"]
mod issue_218_battlefield_exile_cost;

#[path = "scenario/issue_229_sunderflock.rs"]
mod issue_229_sunderflock;

#[path = "scenario/issue_230_winternight.rs"]
mod issue_230_winternight;

#[path = "scenario/issue_233_multiversal_passage.rs"]
mod issue_233_multiversal_passage;

#[path = "scenario/issue_235_soul_guide_lantern.rs"]
mod issue_235_soul_guide_lantern;

#[path = "scenario/issue_237_token_copies.rs"]
mod issue_237_token_copies;

#[path = "scenario/issue_241_koya.rs"]
mod issue_241_koya;

#[path = "scenario/issue_250_etb_explore.rs"]
mod issue_250_etb_explore;

#[path = "scenario/issue_251_generated_naturalize.rs"]
mod issue_251_generated_naturalize;

#[path = "scenario/issue_254_generated_utility_lands.rs"]
mod issue_254_generated_utility_lands;

#[path = "scenario/issue_255_generated_lands.rs"]
mod issue_255_generated_lands;

#[path = "scenario/issue_263_generated_creature_triggers.rs"]
mod issue_263_generated_creature_triggers;

#[path = "scenario/issue_266_generated_permanent_triggers.rs"]
mod issue_266_generated_permanent_triggers;

#[path = "scenario/issue_269_generated_modal_spells.rs"]
mod issue_269_generated_modal_spells;

#[path = "scenario/issue_271_generated_targeted_ordered.rs"]
mod issue_271_generated_targeted_ordered;

#[path = "scenario/issue_280_increment.rs"]
mod issue_280_increment;

#[path = "scenario/issue_285_generated_attack_pump_indestructible.rs"]
mod issue_285_generated_attack_pump_indestructible;

#[path = "scenario/issue_288_generated_opponent_hand_exile.rs"]
mod issue_288_generated_opponent_hand_exile;

#[path = "scenario/issue_291_generated_mutagen.rs"]
mod issue_291_generated_mutagen;

#[path = "scenario/issue_293_mill_choice.rs"]
mod issue_293_mill_choice;

#[path = "scenario/issue_300_generated_land_sacrifice_draw.rs"]
mod issue_300_generated_land_sacrifice_draw;

#[path = "scenario/issue_306_extra_land_plays_this_turn.rs"]
mod issue_306_extra_land_plays_this_turn;

#[path = "scenario/issue_319_saddle.rs"]
mod issue_319_saddle;

#[path = "scenario/issue_321_offspring.rs"]
mod issue_321_offspring;

#[path = "scenario/issue_337_generated_eight_clause_batch.rs"]
mod issue_337_generated_eight_clause_batch;

#[path = "scenario/issue_338_direct_ron_batch2.rs"]
mod issue_338_direct_ron_batch2;

#[path = "scenario/issue_339_conditional_investigate.rs"]
mod issue_339_conditional_investigate;

#[path = "scenario/issue_340_graveyard_departures.rs"]
mod issue_340_graveyard_departures;

#[path = "scenario/issue_339_investigate.rs"]
mod issue_339_investigate;

#[path = "scenario/issue_343_generated_eight_clause_batch.rs"]
mod issue_343_generated_eight_clause_batch;

#[path = "scenario/issue_345_disguise.rs"]
mod issue_345_disguise;

#[path = "scenario/issue_352_generated_eight_clause_batch.rs"]
mod issue_352_generated_eight_clause_batch;

#[path = "scenario/issue_366_graveyard_keywords.rs"]
mod issue_366_graveyard_keywords;

#[path = "scenario/issue_367_wicks_patrol.rs"]
mod issue_367_wicks_patrol;

#[path = "scenario/issue_372_static_count_scaled_pt.rs"]
mod issue_372_static_count_scaled_pt;

#[path = "scenario/issue_374_graveyard_condition_triggers.rs"]
mod issue_374_graveyard_condition_triggers;

#[path = "scenario/issue_412_modal_modes.rs"]
mod issue_412_modal_modes;

#[path = "scenario/issue_414_enters_with_minus_counters.rs"]
mod issue_414_enters_with_minus_counters;

#[path = "scenario/issue_420_spell_cast_prohibitions.rs"]
mod issue_420_spell_cast_prohibitions;

#[path = "scenario/issue_455_etb_opponent_pump.rs"]
mod issue_455_etb_opponent_pump;

#[path = "scenario/issue_460_reviewed_instances.rs"]
mod issue_460_reviewed_instances;

#[path = "scenario/issue_465_token_blockers.rs"]
mod issue_465_token_blockers;

#[path = "scenario/issue_478_targeted_spell_controller.rs"]
mod issue_478_targeted_spell_controller;

#[path = "scenario/issue_481_conditional_library_choices.rs"]
mod issue_481_conditional_library_choices;

#[path = "scenario/issue_482_mass_damage_players.rs"]
mod issue_482_mass_damage_players;

#[path = "scenario/issue_483_feed_the_swarm.rs"]
mod issue_483_feed_the_swarm;

#[path = "scenario/issue_485_run_away_together.rs"]
mod issue_485_run_away_together;

#[path = "scenario/issue_494_damage_mana.rs"]
mod issue_494_damage_mana;

#[path = "scenario/issue_507_replicating_ring_program.rs"]
mod issue_507_replicating_ring_program;

#[path = "scenario/issue_515_combat_roles.rs"]
mod issue_515_combat_roles;

#[path = "scenario/issue_518_becomes_blocked_pump.rs"]
mod issue_518_becomes_blocked_pump;

#[path = "scenario/issue_522_granted_regenerate_auras.rs"]
mod issue_522_granted_regenerate_auras;

#[path = "scenario/issue_536_heroes_for_hire.rs"]
mod issue_536_heroes_for_hire;

#[path = "scenario/issue_542_static_combat_prevention.rs"]
mod issue_542_static_combat_prevention;

#[path = "scenario/issue_554_any_number_divided_damage.rs"]
mod issue_554_any_number_divided_damage;

#[path = "scenario/issue_557_preparation_cards.rs"]
mod issue_557_preparation_cards;

#[path = "scenario/issue_566_linked_choices.rs"]
mod issue_566_linked_choices;

#[path = "scenario/issue_59_resolution_choices.rs"]
mod issue_59_resolution_choices;

#[path = "scenario/issue_72_planeswalkers_battles.rs"]
mod issue_72_planeswalkers_battles;

#[path = "scenario/issue_80_protection.rs"]
mod issue_80_protection;

#[path = "scenario/issue_82_attached_untap.rs"]
mod issue_82_attached_untap;

#[path = "scenario/issue_misc13_batch.rs"]
mod issue_misc13_batch;

#[path = "scenario/issue_misc18_batch.rs"]
mod issue_misc18_batch;

#[path = "scenario/issue_misc19_batch.rs"]
mod issue_misc19_batch;

#[path = "scenario/issue_misc20_batch.rs"]
mod issue_misc20_batch;

#[path = "scenario/issue_misc28_batch.rs"]
mod issue_misc28_batch;

#[path = "scenario/issue_misc29_batch.rs"]
mod issue_misc29_batch;

#[path = "scenario/issue_misc2_batch.rs"]
mod issue_misc2_batch;

#[path = "scenario/issue_misc32_batch.rs"]
mod issue_misc32_batch;

#[path = "scenario/issue_misc33_batch.rs"]
mod issue_misc33_batch;

#[path = "scenario/issue_misc37_batch.rs"]
mod issue_misc37_batch;

#[path = "scenario/issue_misc3_batch.rs"]
mod issue_misc3_batch;

#[path = "scenario/issue_misc40_batch.rs"]
mod issue_misc40_batch;

#[path = "scenario/issue_misc48_batch.rs"]
mod issue_misc48_batch;

#[path = "scenario/issue_misc5_batch.rs"]
mod issue_misc5_batch;

#[path = "scenario/lifelink_pump_batch.rs"]
mod lifelink_pump_batch;

#[path = "scenario/loot_activated_batch.rs"]
mod loot_activated_batch;

#[path = "scenario/mana_any_color_batch.rs"]
mod mana_any_color_batch;

#[path = "scenario/mill_results.rs"]
mod mill_results;

#[path = "scenario/multi_mana_producers_batch.rs"]
mod multi_mana_producers_batch;

#[path = "scenario/multikicker_colored_fee.rs"]
mod multikicker_colored_fee;

#[path = "scenario/myriad_search_prerequisites.rs"]
mod myriad_search_prerequisites;

#[path = "scenario/opponent_life_loss.rs"]
mod opponent_life_loss;

#[path = "scenario/pain_taplands_batch.rs"]
mod pain_taplands_batch;

#[path = "scenario/priority_and_turns.rs"]
mod priority_and_turns;

#[path = "scenario/protection_red_flying_batch.rs"]
mod protection_red_flying_batch;

#[path = "scenario/pump_trample_batch.rs"]
mod pump_trample_batch;

#[path = "scenario/put_creature_on_top_batch.rs"]
mod put_creature_on_top_batch;

#[path = "scenario/q102_batch_b.rs"]
mod q102_batch_b;

#[path = "scenario/q103_batch_a.rs"]
mod q103_batch_a;

#[path = "scenario/q105_batch_a.rs"]
mod q105_batch_a;

#[path = "scenario/q106_batch_a.rs"]
mod q106_batch_a;

#[path = "scenario/q108_batch_a.rs"]
mod q108_batch_a;

#[path = "scenario/q109_batch_a.rs"]
mod q109_batch_a;

#[path = "scenario/q109_batch_b.rs"]
mod q109_batch_b;

#[path = "scenario/q117_batch_a.rs"]
mod q117_batch_a;

#[path = "scenario/q121_batch_a.rs"]
mod q121_batch_a;

#[path = "scenario/q126_batch_a.rs"]
mod q126_batch_a;

#[path = "scenario/q130_batch_a.rs"]
mod q130_batch_a;

#[path = "scenario/q133_batch_a.rs"]
mod q133_batch_a;

#[path = "scenario/q135_batch_a.rs"]
mod q135_batch_a;

#[path = "scenario/q137_batch_a.rs"]
mod q137_batch_a;

#[path = "scenario/q150_batch_a.rs"]
mod q150_batch_a;

#[path = "scenario/q150_batch_b.rs"]
mod q150_batch_b;

#[path = "scenario/q152_batch_c.rs"]
mod q152_batch_c;

#[path = "scenario/q153_batch_a.rs"]
mod q153_batch_a;

#[path = "scenario/q153_batch_b.rs"]
mod q153_batch_b;

#[path = "scenario/q155_batch_a.rs"]
mod q155_batch_a;

#[path = "scenario/q156_batch_a.rs"]
mod q156_batch_a;

#[path = "scenario/q158_batch_a.rs"]
mod q158_batch_a;

#[path = "scenario/q159_batch_a.rs"]
mod q159_batch_a;

#[path = "scenario/q164_batch_a.rs"]
mod q164_batch_a;

#[path = "scenario/q173_batch_a.rs"]
mod q173_batch_a;

#[path = "scenario/q182_batch_a.rs"]
mod q182_batch_a;

#[path = "scenario/q193_batch_a.rs"]
mod q193_batch_a;

#[path = "scenario/q202_batch_a.rs"]
mod q202_batch_a;

#[path = "scenario/q206_batch_a.rs"]
mod q206_batch_a;

#[path = "scenario/q29_ally_counter_batch.rs"]
mod q29_ally_counter_batch;

#[path = "scenario/q29_destroy_islands_batch.rs"]
mod q29_destroy_islands_batch;

#[path = "scenario/q29_opponent_shrink_batch.rs"]
mod q29_opponent_shrink_batch;

#[path = "scenario/q29_target_sacrifice_batch.rs"]
mod q29_target_sacrifice_batch;

#[path = "scenario/q30_counter_draw_batch.rs"]
mod q30_counter_draw_batch;

#[path = "scenario/q30_exile_creature_filtered_batch.rs"]
mod q30_exile_creature_filtered_batch;

#[path = "scenario/q30_no_flying_block_batch.rs"]
mod q30_no_flying_block_batch;

#[path = "scenario/q31_graveyard_top_draw_batch.rs"]
mod q31_graveyard_top_draw_batch;

#[path = "scenario/q31_treasure_loot_batch.rs"]
mod q31_treasure_loot_batch;

#[path = "scenario/q32_self_sac_ping_batch.rs"]
mod q32_self_sac_ping_batch;

#[path = "scenario/q32_untap_pump_batch.rs"]
mod q32_untap_pump_batch;

#[path = "scenario/q33_graveyard_self_return_batch.rs"]
mod q33_graveyard_self_return_batch;

#[path = "scenario/q33_lifegain_counter_batch.rs"]
mod q33_lifegain_counter_batch;

#[path = "scenario/q34_prevention_shields_batch.rs"]
mod q34_prevention_shields_batch;

#[path = "scenario/q34_shrink_spells_batch.rs"]
mod q34_shrink_spells_batch;

#[path = "scenario/q35_campus_lands_batch.rs"]
mod q35_campus_lands_batch;

#[path = "scenario/q36_etb_mill_batch.rs"]
mod q36_etb_mill_batch;

#[path = "scenario/q36_shrink_scry_batch.rs"]
mod q36_shrink_scry_batch;

#[path = "scenario/q37_landfall_keyword_batch.rs"]
mod q37_landfall_keyword_batch;

#[path = "scenario/q37_target_keyword_activated_batch.rs"]
mod q37_target_keyword_activated_batch;

#[path = "scenario/q38_flyer_damage_batch.rs"]
mod q38_flyer_damage_batch;

#[path = "scenario/q38_hand_damage_batch.rs"]
mod q38_hand_damage_batch;

#[path = "scenario/q38_mountain_damage_batch.rs"]
mod q38_mountain_damage_batch;

#[path = "scenario/q38_tap_power_batch.rs"]
mod q38_tap_power_batch;

#[path = "scenario/q39_counter_rider_batch.rs"]
mod q39_counter_rider_batch;

#[path = "scenario/q39_exile_simple_batch.rs"]
mod q39_exile_simple_batch;

#[path = "scenario/q39_tap_ping_batch.rs"]
mod q39_tap_ping_batch;

#[path = "scenario/q41_static_keyword_batch.rs"]
mod q41_static_keyword_batch;

#[path = "scenario/q42_attacking_pump_batch.rs"]
mod q42_attacking_pump_batch;

#[path = "scenario/q42_combat_damage_counter_batch.rs"]
mod q42_combat_damage_counter_batch;

#[path = "scenario/q42_landfall_pump_batch.rs"]
mod q42_landfall_pump_batch;

#[path = "scenario/q43_goblin_tokens_batch.rs"]
mod q43_goblin_tokens_batch;

#[path = "scenario/q49_batch_b.rs"]
mod q49_batch_b;

#[path = "scenario/q49_batch_c.rs"]
mod q49_batch_c;

#[path = "scenario/q49_cohorts_batch.rs"]
mod q49_cohorts_batch;

#[path = "scenario/q51_cohorts_batch.rs"]
mod q51_cohorts_batch;

#[path = "scenario/q52_cohorts_batch.rs"]
mod q52_cohorts_batch;

#[path = "scenario/q53_batch_a.rs"]
mod q53_batch_a;

#[path = "scenario/q53_batch_c.rs"]
mod q53_batch_c;

#[path = "scenario/q56_batch_c.rs"]
mod q56_batch_c;

#[path = "scenario/q57_batch_a.rs"]
mod q57_batch_a;

#[path = "scenario/q58_batch_a.rs"]
mod q58_batch_a;

#[path = "scenario/q63_batch_a.rs"]
mod q63_batch_a;

#[path = "scenario/q65_batch_a.rs"]
mod q65_batch_a;

#[path = "scenario/q66_batch_a.rs"]
mod q66_batch_a;

#[path = "scenario/q67_batch_a.rs"]
mod q67_batch_a;

#[path = "scenario/q69_batch_a.rs"]
mod q69_batch_a;

#[path = "scenario/q71_batch_a.rs"]
mod q71_batch_a;

#[path = "scenario/q74_scry_riders.rs"]
mod q74_scry_riders;

#[path = "scenario/q75_treasure_riders.rs"]
mod q75_treasure_riders;

#[path = "scenario/q76_sliver_keywords.rs"]
mod q76_sliver_keywords;

#[path = "scenario/q77_sac_artifact_destroy.rs"]
mod q77_sac_artifact_destroy;

#[path = "scenario/q78_ritual_mana.rs"]
mod q78_ritual_mana;

#[path = "scenario/q79_cast_damage.rs"]
mod q79_cast_damage;

#[path = "scenario/q79_counter_riders.rs"]
mod q79_counter_riders;

#[path = "scenario/q79_gain_life_drain.rs"]
mod q79_gain_life_drain;

#[path = "scenario/q80_protection_keywords.rs"]
mod q80_protection_keywords;

#[path = "scenario/q81_exile_nonland_rider.rs"]
mod q81_exile_nonland_rider;

#[path = "scenario/q81_untap_team_rider.rs"]
mod q81_untap_team_rider;

#[path = "scenario/q82_etb_stun_riders.rs"]
mod q82_etb_stun_riders;

#[path = "scenario/q86_batch_c.rs"]
mod q86_batch_c;

#[path = "scenario/q90_batch_a.rs"]
mod q90_batch_a;

#[path = "scenario/q93_batch_a.rs"]
mod q93_batch_a;

#[path = "scenario/q96_batch_a.rs"]
mod q96_batch_a;

#[path = "scenario/q98_batch_b.rs"]
mod q98_batch_b;

#[path = "scenario/red_pump_one_batch.rs"]
mod red_pump_one_batch;

#[path = "scenario/regenerate_batch.rs"]
mod regenerate_batch;

#[path = "scenario/sac_lands_cc_batch.rs"]
mod sac_lands_cc_batch;

#[path = "scenario/scry.rs"]
mod scry;

#[path = "scenario/self_pump_black_batch.rs"]
mod self_pump_black_batch;

#[path = "scenario/shrink_draw_batch.rs"]
mod shrink_draw_batch;

#[path = "scenario/signet_cycle_batch.rs"]
mod signet_cycle_batch;

#[path = "scenario/spell_effects.rs"]
mod spell_effects;

#[path = "scenario/swampwalk_batch.rs"]
mod swampwalk_batch;

#[path = "scenario/sylvan_ranger_batch.rs"]
mod sylvan_ranger_batch;

#[path = "scenario/talisman_cycle_batch.rs"]
mod talisman_cycle_batch;

#[path = "scenario/tap_grant_haste_batch.rs"]
mod tap_grant_haste_batch;

#[path = "scenario/targeting.rs"]
mod targeting;

#[path = "scenario/tekuthal_runtime.rs"]
mod tekuthal_runtime;

#[path = "scenario/trample_batch.rs"]
mod trample_batch;

#[path = "scenario/tri_mana_obelisks_batch.rs"]
mod tri_mana_obelisks_batch;

#[path = "scenario/unblockable_power_two_batch.rs"]
mod unblockable_power_two_batch;

#[path = "scenario/untap_self_batch.rs"]
mod untap_self_batch;

#[path = "scenario/vanilla_red_batch.rs"]
mod vanilla_red_batch;

#[path = "scenario/vanilla_vehicles_batch.rs"]
mod vanilla_vehicles_batch;

#[path = "scenario/vigilance_crew_batch.rs"]
mod vigilance_crew_batch;

#[path = "scenario/vronos_delayed_phasing.rs"]
mod vronos_delayed_phasing;

#[path = "scenario/wither_batch.rs"]
mod wither_batch;

#[path = "scenario/zone_view.rs"]
mod zone_view;

#[path = "scenario/issue_334_counter_deaths.rs"]
mod issue_334_counter_deaths;

#[path = "scenario/issue_341_spell_cost_statics.rs"]
mod issue_341_spell_cost_statics;

#[path = "scenario/issue_567_replacement_order.rs"]
mod issue_567_replacement_order;

#[path = "scenario/issue_382_chosen_discards.rs"]
mod issue_382_chosen_discards;

#[path = "scenario/issue_383_modal_allowance.rs"]
mod issue_383_modal_allowance;

#[path = "scenario/issue_388_look_land_or_hand.rs"]
mod issue_388_look_land_or_hand;

#[path = "scenario/issue_389_conditional_search.rs"]
mod issue_389_conditional_search;

#[path = "scenario/issue_391_craft.rs"]
mod issue_391_craft;

#[path = "scenario/issue_393_becoming_a_copy.rs"]
mod issue_393_becoming_a_copy;

#[path = "scenario/issue_394_myriad_pools.rs"]
mod issue_394_myriad_pools;

#[path = "scenario/issue_395_counted_mana.rs"]
mod issue_395_counted_mana;

#[path = "scenario/issue_397_graveyard_entry_targets.rs"]
mod issue_397_graveyard_entry_targets;

#[path = "scenario/issue_398_counted_graveyard_targets.rs"]
mod issue_398_counted_graveyard_targets;

#[path = "scenario/issue_399_modified_returns.rs"]
mod issue_399_modified_returns;

#[path = "scenario/issue_403_noncombat_damage.rs"]
mod issue_403_noncombat_damage;

#[path = "scenario/issue_406_surveil_kept_count.rs"]
mod issue_406_surveil_kept_count;

#[path = "scenario/issue_407_transforms_into.rs"]
mod issue_407_transforms_into;

#[path = "scenario/issue_410_cast_target_graveyard_card.rs"]
mod issue_410_cast_target_graveyard_card;

#[path = "scenario/issue_411_targeted_discards.rs"]
mod issue_411_targeted_discards;

#[path = "scenario/issue_419_saga_transforms.rs"]
mod issue_419_saga_transforms;

#[path = "scenario/issue_442_linked_exile_casts.rs"]
mod issue_442_linked_exile_casts;

#[path = "scenario/issue_443_observed_spell_copies.rs"]
mod issue_443_observed_spell_copies;

#[path = "scenario/issue_488_repeated_search.rs"]
mod issue_488_repeated_search;

#[path = "scenario/issue_489_chosen_player_gains_control.rs"]
mod issue_489_chosen_player_gains_control;

#[path = "scenario/issue_527_collect_evidence.rs"]
mod issue_527_collect_evidence;
