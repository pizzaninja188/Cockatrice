//! Scripted command sequences, split into themed submodules.
//!
//! The scenario tests are spread over `scenario.rs` and `scenario_2.rs` to `scenario_4.rs`, so an
//! edit rebuilds a quarter of them and the four crates compile in parallel. Which crate holds a
//! module has no meaning: add a new module to the crate with the fewest lines. `#[path]` keeps
//! every module under `tests/scenario/`, where Cargo does not see it as a test binary of its own.

#[path = "scenario/helpers.rs"]
mod helpers;

#[path = "scenario/activation_restrictions.rs"]
mod activation_restrictions;

#[path = "scenario/ajani_revealed_top.rs"]
mod ajani_revealed_top;

#[path = "scenario/attack_each_combat_batch.rs"]
mod attack_each_combat_batch;

#[path = "scenario/attack_haste_batch.rs"]
mod attack_haste_batch;

#[path = "scenario/attack_pump_batch.rs"]
mod attack_pump_batch;

#[path = "scenario/attack_tap_batch.rs"]
mod attack_tap_batch;

#[path = "scenario/aura_cant_attack_block_batch.rs"]
mod aura_cant_attack_block_batch;

#[path = "scenario/aura_tap_lock_batch.rs"]
mod aura_tap_lock_batch;

#[path = "scenario/auras.rs"]
mod auras;

#[cfg(feature = "authoring")]
#[path = "scenario/authoring_drafts.rs"]
mod authoring_drafts;

#[path = "scenario/board_state_trigger_conditions.rs"]
mod board_state_trigger_conditions;

#[path = "scenario/bounce_draw_batch.rs"]
mod bounce_draw_batch;

#[path = "scenario/cameo_artifacts_batch.rs"]
mod cameo_artifacts_batch;

#[path = "scenario/cant_block_batch.rs"]
mod cant_block_batch;

#[path = "scenario/combat.rs"]
mod combat;

#[path = "scenario/convoke_batch.rs"]
mod convoke_batch;

#[path = "scenario/copy_effects.rs"]
mod copy_effects;

#[path = "scenario/cycling_color_lands_batch.rs"]
mod cycling_color_lands_batch;

#[path = "scenario/cycling_two_batch.rs"]
mod cycling_two_batch;

#[path = "scenario/damage_flashback_batch.rs"]
mod damage_flashback_batch;

#[path = "scenario/darkness_batch.rs"]
mod darkness_batch;

#[path = "scenario/deck_coverage_ajani_sleeper_agent.rs"]
mod deck_coverage_ajani_sleeper_agent;

#[path = "scenario/deck_coverage_anger.rs"]
mod deck_coverage_anger;

#[path = "scenario/deck_coverage_arena.rs"]
mod deck_coverage_arena;

#[path = "scenario/deck_coverage_ashiok_dream_render.rs"]
mod deck_coverage_ashiok_dream_render;

#[path = "scenario/deck_coverage_astral_cornucopia.rs"]
mod deck_coverage_astral_cornucopia;

#[path = "scenario/deck_coverage_beast_within.rs"]
mod deck_coverage_beast_within;

#[path = "scenario/deck_coverage_bello.rs"]
mod deck_coverage_bello;

#[path = "scenario/deck_coverage_berserkers_onslaught.rs"]
mod deck_coverage_berserkers_onslaught;

#[path = "scenario/deck_coverage_blue_suns_zenith.rs"]
mod deck_coverage_blue_suns_zenith;

#[path = "scenario/deck_coverage_boseiju.rs"]
mod deck_coverage_boseiju;

#[path = "scenario/deck_coverage_case.rs"]
mod deck_coverage_case;

#[path = "scenario/deck_coverage_clock_of_omens.rs"]
mod deck_coverage_clock_of_omens;

#[path = "scenario/deck_coverage_codex_shredder.rs"]
mod deck_coverage_codex_shredder;

#[path = "scenario/deck_coverage_commander_mana.rs"]
mod deck_coverage_commander_mana;

#[path = "scenario/deck_coverage_cycling_taplands.rs"]
mod deck_coverage_cycling_taplands;

#[path = "scenario/deck_coverage_darksteel_forge.rs"]
mod deck_coverage_darksteel_forge;

#[path = "scenario/deck_coverage_deepglow_skate.rs"]
mod deck_coverage_deepglow_skate;

#[path = "scenario/deck_coverage_empty_draw_win.rs"]
mod deck_coverage_empty_draw_win;

#[path = "scenario/deck_coverage_esikas_chariot.rs"]
mod deck_coverage_esikas_chariot;

#[path = "scenario/deck_coverage_fruition_tower.rs"]
mod deck_coverage_fruition_tower;

#[path = "scenario/deck_coverage_garruk_cursed_huntsman.rs"]
mod deck_coverage_garruk_cursed_huntsman;

#[path = "scenario/deck_coverage_garruks_packleader.rs"]
mod deck_coverage_garruks_packleader;

#[path = "scenario/deck_coverage_gemstone_caverns.rs"]
mod deck_coverage_gemstone_caverns;

#[path = "scenario/deck_coverage_ghalta.rs"]
mod deck_coverage_ghalta;

#[path = "scenario/deck_coverage_gratuitous_violence.rs"]
mod deck_coverage_gratuitous_violence;

#[path = "scenario/deck_coverage_guardian_project.rs"]
mod deck_coverage_guardian_project;

#[path = "scenario/deck_coverage_ichor_wellspring.rs"]
mod deck_coverage_ichor_wellspring;

#[path = "scenario/deck_coverage_lotus_petal.rs"]
mod deck_coverage_lotus_petal;

#[path = "scenario/deck_coverage_magistrates_scepter.rs"]
mod deck_coverage_magistrates_scepter;

#[path = "scenario/deck_coverage_manifold_key.rs"]
mod deck_coverage_manifold_key;

#[path = "scenario/deck_coverage_maximum_hand_size.rs"]
mod deck_coverage_maximum_hand_size;

#[path = "scenario/deck_coverage_maze_of_ith.rs"]
mod deck_coverage_maze_of_ith;

#[path = "scenario/deck_coverage_mh3_mdfcs.rs"]
mod deck_coverage_mh3_mdfcs;

#[path = "scenario/deck_coverage_mimic_vat.rs"]
mod deck_coverage_mimic_vat;

#[path = "scenario/deck_coverage_mind_stone.rs"]
mod deck_coverage_mind_stone;

#[path = "scenario/deck_coverage_mutational_advantage.rs"]
mod deck_coverage_mutational_advantage;

#[path = "scenario/deck_coverage_myr_retriever.rs"]
mod deck_coverage_myr_retriever;

#[path = "scenario/deck_coverage_natures_will.rs"]
mod deck_coverage_natures_will;

#[path = "scenario/deck_coverage_onakke_oathkeeper.rs"]
mod deck_coverage_onakke_oathkeeper;

#[path = "scenario/deck_coverage_pongify.rs"]
mod deck_coverage_pongify;

#[path = "scenario/deck_coverage_portal_to_phyrexia.rs"]
mod deck_coverage_portal_to_phyrexia;

#[path = "scenario/deck_coverage_prized_statue.rs"]
mod deck_coverage_prized_statue;

#[path = "scenario/deck_coverage_prosperity.rs"]
mod deck_coverage_prosperity;

#[path = "scenario/deck_coverage_quicksmith_genius.rs"]
mod deck_coverage_quicksmith_genius;

#[path = "scenario/deck_coverage_rings_of_brighthearth.rs"]
mod deck_coverage_rings_of_brighthearth;

#[path = "scenario/deck_coverage_ripples_of_potential.rs"]
mod deck_coverage_ripples_of_potential;

#[path = "scenario/deck_coverage_sacrifice_artifacts.rs"]
mod deck_coverage_sacrifice_artifacts;

#[path = "scenario/deck_coverage_scavenger_grounds.rs"]
mod deck_coverage_scavenger_grounds;

#[path = "scenario/deck_coverage_search_lands.rs"]
mod deck_coverage_search_lands;

#[path = "scenario/deck_coverage_skullclamp.rs"]
mod deck_coverage_skullclamp;

#[path = "scenario/deck_coverage_sorin_grim_nemesis.rs"]
mod deck_coverage_sorin_grim_nemesis;

#[path = "scenario/deck_coverage_staff_of_compleation.rs"]
mod deck_coverage_staff_of_compleation;

#[path = "scenario/deck_coverage_thassa_oracle.rs"]
mod deck_coverage_thassa_oracle;

#[path = "scenario/deck_coverage_trailtracker_scout.rs"]
mod deck_coverage_trailtracker_scout;

#[path = "scenario/deck_coverage_ugin_spirit_dragon.rs"]
mod deck_coverage_ugin_spirit_dragon;

#[path = "scenario/deck_coverage_unnatural_growth.rs"]
mod deck_coverage_unnatural_growth;

#[path = "scenario/deck_coverage_urban_retreat.rs"]
mod deck_coverage_urban_retreat;

#[path = "scenario/deck_coverage_voltaic_key.rs"]
mod deck_coverage_voltaic_key;

#[path = "scenario/deck_coverage_wash_out.rs"]
mod deck_coverage_wash_out;

#[path = "scenario/destroy_artifact_batch.rs"]
mod destroy_artifact_batch;

#[path = "scenario/dies_counter_target_batch.rs"]
mod dies_counter_target_batch;

#[path = "scenario/draw_two_lose_two_batch.rs"]
mod draw_two_lose_two_batch;

#[cfg(feature = "authoring")]
#[path = "scenario/entry_copy_auras.rs"]
mod entry_copy_auras;

#[path = "scenario/equipment_batch.rs"]
mod equipment_batch;

#[path = "scenario/etb_cant_block_batch.rs"]
mod etb_cant_block_batch;

#[path = "scenario/etb_counter_target_batch.rs"]
mod etb_counter_target_batch;

#[path = "scenario/etb_damage_creature_batch.rs"]
mod etb_damage_creature_batch;

#[path = "scenario/etb_destroy_artifact_batch.rs"]
mod etb_destroy_artifact_batch;

#[path = "scenario/etb_gain_four_life_batch.rs"]
mod etb_gain_four_life_batch;

#[path = "scenario/etb_scry_two_batch.rs"]
mod etb_scry_two_batch;

#[path = "scenario/flash_aura_shrink_batch.rs"]
mod flash_aura_shrink_batch;

#[path = "scenario/flying_any_mana_batch.rs"]
mod flying_any_mana_batch;

#[path = "scenario/flying_etb_scry_batch.rs"]
mod flying_etb_scry_batch;

#[path = "scenario/flying_grant_activated_batch.rs"]
mod flying_grant_activated_batch;

#[path = "scenario/flying_neg_pump_batch.rs"]
mod flying_neg_pump_batch;

#[path = "scenario/flying_once_pump_batch.rs"]
mod flying_once_pump_batch;

#[path = "scenario/flying_prowess_batch.rs"]
mod flying_prowess_batch;

#[path = "scenario/fog_cycling_batch.rs"]
mod fog_cycling_batch;

#[path = "scenario/generator_servant.rs"]
mod generator_servant;

#[path = "scenario/graveyard_functioning_triggers.rs"]
mod graveyard_functioning_triggers;

#[path = "scenario/horizon_canopy_cycle_batch.rs"]
mod horizon_canopy_cycle_batch;

#[path = "scenario/issue_100_omen.rs"]
mod issue_100_omen;

#[path = "scenario/issue_103_ward.rs"]
mod issue_103_ward;

#[path = "scenario/issue_104_optional_cast_costs.rs"]
mod issue_104_optional_cast_costs;

#[path = "scenario/issue_108_graveyard_aggregates.rs"]
mod issue_108_graveyard_aggregates;

#[path = "scenario/issue_109_temporary_exile.rs"]
mod issue_109_temporary_exile;

#[path = "scenario/issue_125_death_replacement.rs"]
mod issue_125_death_replacement;

#[path = "scenario/issue_148_warp_void.rs"]
mod issue_148_warp_void;

#[path = "scenario/issue_155_attachment_actions.rs"]
mod issue_155_attachment_actions;

#[path = "scenario/issue_161_turn_boundaries.rs"]
mod issue_161_turn_boundaries;

#[path = "scenario/issue_162_tapped_tokens.rs"]
mod issue_162_tapped_tokens;

#[path = "scenario/issue_163_calibration_cards.rs"]
mod issue_163_calibration_cards;

#[path = "scenario/issue_169_actor_aware_taps.rs"]
mod issue_169_actor_aware_taps;

#[path = "scenario/issue_179_sneak.rs"]
mod issue_179_sneak;

#[path = "scenario/issue_193_selected_counter_removal.rs"]
mod issue_193_selected_counter_removal;

#[path = "scenario/issue_197_discard.rs"]
mod issue_197_discard;

#[path = "scenario/issue_201_multi_object_library.rs"]
mod issue_201_multi_object_library;

#[path = "scenario/issue_204_land_animation.rs"]
mod issue_204_land_animation;

#[path = "scenario/issue_210_demolition_field.rs"]
mod issue_210_demolition_field;

#[path = "scenario/issue_219_surrak.rs"]
mod issue_219_surrak;

#[path = "scenario/issue_236_hydro_man.rs"]
mod issue_236_hydro_man;

#[path = "scenario/issue_240_hand_bottom_cost.rs"]
mod issue_240_hand_bottom_cost;

#[path = "scenario/issue_242_heated_argument.rs"]
mod issue_242_heated_argument;

#[path = "scenario/issue_248_prowess.rs"]
mod issue_248_prowess;

#[path = "scenario/issue_252_generated_recipe_batch.rs"]
mod issue_252_generated_recipe_batch;

#[path = "scenario/issue_257_generated_recipe_batch.rs"]
mod issue_257_generated_recipe_batch;

#[path = "scenario/issue_260_generated_creature_triggers.rs"]
mod issue_260_generated_creature_triggers;

#[path = "scenario/issue_265_generated_modal_spells.rs"]
mod issue_265_generated_modal_spells;

#[path = "scenario/issue_267_generated_static_templates.rs"]
mod issue_267_generated_static_templates;

#[path = "scenario/issue_276_generated_power_damage.rs"]
mod issue_276_generated_power_damage;

#[path = "scenario/issue_277_affinity_artifacts.rs"]
mod issue_277_affinity_artifacts;

#[path = "scenario/issue_279_landfall_damage.rs"]
mod issue_279_landfall_damage;

#[path = "scenario/issue_281_generated_etb_recursion.rs"]
mod issue_281_generated_etb_recursion;

#[path = "scenario/issue_283_generated_graveyard_to_library_bottom.rs"]
mod issue_283_generated_graveyard_to_library_bottom;

#[path = "scenario/issue_286_generated_equipment_defending_tap.rs"]
mod issue_286_generated_equipment_defending_tap;

#[path = "scenario/issue_287_generated_recruit_etb.rs"]
mod issue_287_generated_recruit_etb;

#[path = "scenario/issue_289_discard_batch.rs"]
mod issue_289_discard_batch;

#[path = "scenario/issue_290_generated_library_partition.rs"]
mod issue_290_generated_library_partition;

#[path = "scenario/issue_292_chosen_color.rs"]
mod issue_292_chosen_color;

#[path = "scenario/issue_296_every_draw.rs"]
mod issue_296_every_draw;

#[path = "scenario/issue_298_generated_aura_etb_keywords.rs"]
mod issue_298_generated_aura_etb_keywords;

#[path = "scenario/issue_301_generated_beginning_of_combat.rs"]
mod issue_301_generated_beginning_of_combat;

#[path = "scenario/issue_303_connive.rs"]
mod issue_303_connive;

#[path = "scenario/issue_313_generated_station.rs"]
mod issue_313_generated_station;

#[path = "scenario/issue_316_generated_single_clause_cohort.rs"]
mod issue_316_generated_single_clause_cohort;

#[path = "scenario/issue_317_generated_six_clause_batch.rs"]
mod issue_317_generated_six_clause_batch;

#[path = "scenario/issue_320_plot.rs"]
mod issue_320_plot;
#[path = "scenario/issue_320_plot_cohort.rs"]
mod issue_320_plot_cohort;

#[path = "scenario/issue_353_flash_permission.rs"]
mod issue_353_flash_permission;
#[path = "scenario/issue_421_flash_for_two_more.rs"]
mod issue_421_flash_for_two_more;

#[path = "scenario/issue_332_library_top.rs"]
mod issue_332_library_top;

#[path = "scenario/issue_323_generated_eight_clause_batch.rs"]
mod issue_323_generated_eight_clause_batch;

#[path = "scenario/issue_326_converge.rs"]
mod issue_326_converge;

#[path = "scenario/issue_328_generated_eight_clause_batch.rs"]
mod issue_328_generated_eight_clause_batch;

#[path = "scenario/issue_329_generated_warp_flashback.rs"]
mod issue_329_generated_warp_flashback;

#[path = "scenario/issue_333_generated_hand_landfall_mana_batch.rs"]
mod issue_333_generated_hand_landfall_mana_batch;

#[path = "scenario/issue_335_generated_eight_clause_batch.rs"]
mod issue_335_generated_eight_clause_batch;

#[path = "scenario/issue_338_direct_ron.rs"]
mod issue_338_direct_ron;

#[path = "scenario/issue_344_generated_eight_clause_batch.rs"]
mod issue_344_generated_eight_clause_batch;

#[path = "scenario/issue_347_endure_cohort.rs"]
mod issue_347_endure_cohort;

#[path = "scenario/issue_355_end_the_turn.rs"]
mod issue_355_end_the_turn;

#[path = "scenario/issue_359_remaining_spree.rs"]
mod issue_359_remaining_spree;

#[path = "scenario/issue_360_tiered_cards.rs"]
mod issue_360_tiered_cards;

#[path = "scenario/issue_364_graveyard_distinct_types.rs"]
mod issue_364_graveyard_distinct_types;

#[path = "scenario/issue_370_graveyard_count_cost_reduction.rs"]
mod issue_370_graveyard_count_cost_reduction;

#[path = "scenario/issue_371_graveyard_count_tokens.rs"]
mod issue_371_graveyard_count_tokens;

#[path = "scenario/issue_376_graveyard_returns.rs"]
mod issue_376_graveyard_returns;

#[path = "scenario/issue_384_terror_tide.rs"]
mod issue_384_terror_tide;

#[path = "scenario/issue_408_winter_misanthropic_guide.rs"]
mod issue_408_winter_misanthropic_guide;

#[path = "scenario/issue_409_combat_damage_immunity.rs"]
mod issue_409_combat_damage_immunity;

#[path = "scenario/issue_423_station_thresholds.rs"]
mod issue_423_station_thresholds;

#[path = "scenario/issue_424_triggered_modal_etb.rs"]
mod issue_424_triggered_modal_etb;

#[path = "scenario/issue_426_one_mode_modal.rs"]
mod issue_426_one_mode_modal;

#[path = "scenario/issue_429_aura_restriction.rs"]
mod issue_429_aura_restriction;

#[path = "scenario/issue_440_remove_all_counters.rs"]
mod issue_440_remove_all_counters;

#[path = "scenario/issue_445_target_player_tokens.rs"]
mod issue_445_target_player_tokens;

#[path = "scenario/issue_452_direct_ron.rs"]
mod issue_452_direct_ron;

#[path = "scenario/issue_457_power_up_exhaust.rs"]
mod issue_457_power_up_exhaust;

#[path = "scenario/issue_487_red_guardian.rs"]
mod issue_487_red_guardian;

#[path = "scenario/issue_524_color_graveyard.rs"]
mod issue_524_color_graveyard;

#[path = "scenario/issue_529_counter_drain.rs"]
mod issue_529_counter_drain;

#[path = "scenario/issue_546_carrion_grub.rs"]
mod issue_546_carrion_grub;

#[path = "scenario/issue_551_fear.rs"]
mod issue_551_fear;

#[path = "scenario/issue_553_library_arrangement.rs"]
mod issue_553_library_arrangement;

#[path = "scenario/issue_564_untap_symbol.rs"]
mod issue_564_untap_symbol;

#[path = "scenario/issue_574_discard_type_gates.rs"]
mod issue_574_discard_type_gates;

#[path = "scenario/issue_63_attachment_event_triggers.rs"]
mod issue_63_attachment_event_triggers;

#[path = "scenario/issue_64_granted_delayed_triggers.rs"]
mod issue_64_granted_delayed_triggers;

#[path = "scenario/issue_73_grouped_targets.rs"]
mod issue_73_grouped_targets;

#[path = "scenario/issue_85_creature_damage.rs"]
mod issue_85_creature_damage;

#[path = "scenario/issue_86_related_player_recipients.rs"]
mod issue_86_related_player_recipients;

#[path = "scenario/issue_89_battlefield_to_library.rs"]
mod issue_89_battlefield_to_library;

#[path = "scenario/issue_90_evolving_wilds.rs"]
mod issue_90_evolving_wilds;

#[path = "scenario/issue_etb_batch.rs"]
mod issue_etb_batch;

#[path = "scenario/issue_misc15_batch.rs"]
mod issue_misc15_batch;

#[path = "scenario/issue_misc16_batch.rs"]
mod issue_misc16_batch;

#[path = "scenario/issue_misc23_batch.rs"]
mod issue_misc23_batch;

#[path = "scenario/issue_misc24_batch.rs"]
mod issue_misc24_batch;

#[path = "scenario/issue_misc25_batch.rs"]
mod issue_misc25_batch;

#[path = "scenario/issue_misc26_batch.rs"]
mod issue_misc26_batch;

#[path = "scenario/issue_misc31_batch.rs"]
mod issue_misc31_batch;

#[path = "scenario/issue_misc34_batch.rs"]
mod issue_misc34_batch;

#[path = "scenario/issue_misc39_batch.rs"]
mod issue_misc39_batch;

#[path = "scenario/issue_misc42_batch.rs"]
mod issue_misc42_batch;

#[path = "scenario/issue_misc45_batch.rs"]
mod issue_misc45_batch;

#[path = "scenario/issue_misc46_batch.rs"]
mod issue_misc46_batch;

#[path = "scenario/issue_misc47_batch.rs"]
mod issue_misc47_batch;

#[path = "scenario/issue_misc9_batch.rs"]
mod issue_misc9_batch;

#[path = "scenario/landfall_pump_batch.rs"]
mod landfall_pump_batch;

#[path = "scenario/mill_two_batch.rs"]
mod mill_two_batch;

#[path = "scenario/mountainwalk_batch.rs"]
mod mountainwalk_batch;

#[path = "scenario/other_anthems_batch.rs"]
mod other_anthems_batch;

#[path = "scenario/pay_life_any_color_batch.rs"]
mod pay_life_any_color_batch;

#[path = "scenario/performance.rs"]
mod performance;

#[path = "scenario/players_matching_count.rs"]
mod players_matching_count;

#[path = "scenario/protection_red_batch.rs"]
mod protection_red_batch;

#[path = "scenario/prowess_batch.rs"]
mod prowess_batch;

#[path = "scenario/pump_self_batch.rs"]
mod pump_self_batch;

#[path = "scenario/pump_team_batch.rs"]
mod pump_team_batch;

#[path = "scenario/q100_batch_a.rs"]
mod q100_batch_a;

#[path = "scenario/q102_batch_c.rs"]
mod q102_batch_c;

#[path = "scenario/q105_batch_c.rs"]
mod q105_batch_c;

#[path = "scenario/q107_batch_a.rs"]
mod q107_batch_a;

#[path = "scenario/q108_batch_b.rs"]
mod q108_batch_b;

#[path = "scenario/q110_batch_a.rs"]
mod q110_batch_a;

#[path = "scenario/q118_batch_a.rs"]
mod q118_batch_a;

#[path = "scenario/q120_batch_a.rs"]
mod q120_batch_a;

#[path = "scenario/q132_batch_a.rs"]
mod q132_batch_a;

#[path = "scenario/q138_batch_a.rs"]
mod q138_batch_a;

#[path = "scenario/q141_batch_a.rs"]
mod q141_batch_a;

#[path = "scenario/q146_batch_a.rs"]
mod q146_batch_a;

#[path = "scenario/q148_batch_a.rs"]
mod q148_batch_a;

#[path = "scenario/q151_batch_b.rs"]
mod q151_batch_b;

#[path = "scenario/q155_batch_b.rs"]
mod q155_batch_b;

#[path = "scenario/q157_batch_a.rs"]
mod q157_batch_a;

#[path = "scenario/q161_batch_a.rs"]
mod q161_batch_a;

#[path = "scenario/q162_batch_a.rs"]
mod q162_batch_a;

#[path = "scenario/q163_batch_a.rs"]
mod q163_batch_a;

#[path = "scenario/q166_batch_a.rs"]
mod q166_batch_a;

#[path = "scenario/q167_batch_a.rs"]
mod q167_batch_a;

#[path = "scenario/q169_batch_a.rs"]
mod q169_batch_a;

#[path = "scenario/q170_batch_a.rs"]
mod q170_batch_a;

#[path = "scenario/q172_batch_a.rs"]
mod q172_batch_a;

#[path = "scenario/q174_batch_a.rs"]
mod q174_batch_a;

#[path = "scenario/q175_batch_a.rs"]
mod q175_batch_a;

#[path = "scenario/q181_batch_a.rs"]
mod q181_batch_a;

#[path = "scenario/q183_batch_a.rs"]
mod q183_batch_a;

#[path = "scenario/q195_batch_a.rs"]
mod q195_batch_a;

#[path = "scenario/q201_batch_a.rs"]
mod q201_batch_a;

#[path = "scenario/q205_batch_a.rs"]
mod q205_batch_a;

#[path = "scenario/q29_dies_another_counter_batch.rs"]
mod q29_dies_another_counter_batch;

#[path = "scenario/q30_destroy_creature_filtered_batch.rs"]
mod q30_destroy_creature_filtered_batch;

#[path = "scenario/q30_tap_looters_batch.rs"]
mod q30_tap_looters_batch;

#[path = "scenario/q31_bounce_lands_batch.rs"]
mod q31_bounce_lands_batch;

#[path = "scenario/q32_elder_lands_batch.rs"]
mod q32_elder_lands_batch;

#[path = "scenario/q33_creature_mana_abilities_batch.rs"]
mod q33_creature_mana_abilities_batch;

#[path = "scenario/q33_etb_team_counter_batch.rs"]
mod q33_etb_team_counter_batch;

#[path = "scenario/q33_soul_warden_batch.rs"]
mod q33_soul_warden_batch;

#[path = "scenario/q34_death_life_loss_batch.rs"]
mod q34_death_life_loss_batch;

#[path = "scenario/q35_cant_block_batch.rs"]
mod q35_cant_block_batch;

#[path = "scenario/q35_prevent_creature_batch.rs"]
mod q35_prevent_creature_batch;

#[path = "scenario/q35_self_first_strike_batch.rs"]
mod q35_self_first_strike_batch;

#[path = "scenario/q35_trample_pump_batch.rs"]
mod q35_trample_pump_batch;

#[path = "scenario/q36_damage_scry_batch.rs"]
mod q36_damage_scry_batch;

#[path = "scenario/q36_pump_scry_batch.rs"]
mod q36_pump_scry_batch;

#[path = "scenario/q36_self_unblockable_batch.rs"]
mod q36_self_unblockable_batch;

#[path = "scenario/q36_untap_reach_pump_batch.rs"]
mod q36_untap_reach_pump_batch;

#[path = "scenario/q37_cycling_fetch_lands_batch.rs"]
mod q37_cycling_fetch_lands_batch;

#[path = "scenario/q37_grant_keyword_batch.rs"]
mod q37_grant_keyword_batch;

#[path = "scenario/q37_prevention_activated_batch.rs"]
mod q37_prevention_activated_batch;

#[path = "scenario/q38_attacking_sweep_batch.rs"]
mod q38_attacking_sweep_batch;

#[path = "scenario/q38_creature_player_sweep_batch.rs"]
mod q38_creature_player_sweep_batch;

#[path = "scenario/q38_flyer_sweep_batch.rs"]
mod q38_flyer_sweep_batch;

#[path = "scenario/q38_spiketail_counters_batch.rs"]
mod q38_spiketail_counters_batch;

#[path = "scenario/q39_aura_static_keyword_batch.rs"]
mod q39_aura_static_keyword_batch;

#[path = "scenario/q39_draw_discard_batch.rs"]
mod q39_draw_discard_batch;

#[path = "scenario/q40_etb_look_choose_batch.rs"]
mod q40_etb_look_choose_batch;

#[path = "scenario/q40_etb_surveil_batch.rs"]
mod q40_etb_surveil_batch;

#[path = "scenario/q40_remaining_cohorts_batch.rs"]
mod q40_remaining_cohorts_batch;

#[path = "scenario/q41_etb_spell_batch.rs"]
mod q41_etb_spell_batch;

#[path = "scenario/q42_activated_self_pump_batch.rs"]
mod q42_activated_self_pump_batch;

#[path = "scenario/q42_explore_etb_batch.rs"]
mod q42_explore_etb_batch;

#[path = "scenario/q42_pump_keyword_batch.rs"]
mod q42_pump_keyword_batch;

#[path = "scenario/q42_regenerate_self_batch.rs"]
mod q42_regenerate_self_batch;

#[path = "scenario/q43_power_unblockable_batch.rs"]
mod q43_power_unblockable_batch;

#[path = "scenario/q53_batch_b.rs"]
mod q53_batch_b;

#[path = "scenario/q54_batch_a.rs"]
mod q54_batch_a;

#[path = "scenario/q54_batch_c.rs"]
mod q54_batch_c;

#[path = "scenario/q55_batch_a.rs"]
mod q55_batch_a;

#[path = "scenario/q55_batch_b.rs"]
mod q55_batch_b;

#[path = "scenario/q56_batch_a.rs"]
mod q56_batch_a;

#[path = "scenario/q56_batch_b.rs"]
mod q56_batch_b;

#[path = "scenario/q62_batch_a.rs"]
mod q62_batch_a;

#[path = "scenario/q64_batch_a.rs"]
mod q64_batch_a;

#[path = "scenario/q74_flashback_utility.rs"]
mod q74_flashback_utility;

#[path = "scenario/q75_surveil_cantrips.rs"]
mod q75_surveil_cantrips;

#[path = "scenario/q76_activated_draw.rs"]
mod q76_activated_draw;

#[path = "scenario/q76_subtype_lords.rs"]
mod q76_subtype_lords;

#[path = "scenario/q80_sliver_pump.rs"]
mod q80_sliver_pump;

#[path = "scenario/q83_artifact_death_draw.rs"]
mod q83_artifact_death_draw;

#[path = "scenario/q83_heroic_counter.rs"]
mod q83_heroic_counter;

#[path = "scenario/q84_dies_draw_riders.rs"]
mod q84_dies_draw_riders;

#[path = "scenario/q84_etb_gain_life_riders.rs"]
mod q84_etb_gain_life_riders;

#[path = "scenario/q84_etb_scry_riders.rs"]
mod q84_etb_scry_riders;

#[path = "scenario/q85_batch_a.rs"]
mod q85_batch_a;

#[path = "scenario/q86_batch_a.rs"]
mod q86_batch_a;

#[path = "scenario/q91_batch_a.rs"]
mod q91_batch_a;

#[path = "scenario/q92_batch_a.rs"]
mod q92_batch_a;

#[path = "scenario/q97_batch_a.rs"]
mod q97_batch_a;

#[path = "scenario/q97_batch_b.rs"]
mod q97_batch_b;

#[path = "scenario/q97_batch_c.rs"]
mod q97_batch_c;

#[path = "scenario/q98_batch_c.rs"]
mod q98_batch_c;

#[path = "scenario/recollect_batch.rs"]
mod recollect_batch;

#[path = "scenario/red_pump_two_batch.rs"]
mod red_pump_two_batch;

#[path = "scenario/refuge_lands_batch.rs"]
mod refuge_lands_batch;

#[path = "scenario/regenerate_activated_batch.rs"]
mod regenerate_activated_batch;

#[path = "scenario/regenerate_green_batch.rs"]
mod regenerate_green_batch;

#[path = "scenario/resultless_battlefield_search.rs"]
mod resultless_battlefield_search;

#[path = "scenario/ronom_unicorn_batch.rs"]
mod ronom_unicorn_batch;

#[path = "scenario/sac_creature_self_pump_batch.rs"]
mod sac_creature_self_pump_batch;

#[path = "scenario/self_pump_activated_batch.rs"]
mod self_pump_activated_batch;

#[path = "scenario/self_pump_negative_batch.rs"]
mod self_pump_negative_batch;

#[path = "scenario/self_pump_once_batch.rs"]
mod self_pump_once_batch;

#[path = "scenario/semantic_fixtures.rs"]
mod semantic_fixtures;

#[path = "scenario/shrink_batch.rs"]
mod shrink_batch;

#[path = "scenario/sliver_anthem_controlled_batch.rs"]
mod sliver_anthem_controlled_batch;

#[path = "scenario/slow_lands_batch.rs"]
mod slow_lands_batch;

#[path = "scenario/soothsayer_adept_batch.rs"]
mod soothsayer_adept_batch;

#[path = "scenario/source_excluding_targets.rs"]
mod source_excluding_targets;

#[path = "scenario/standard_deck_mainboards.rs"]
mod standard_deck_mainboards;

#[path = "scenario/tap_dual_remnants_batch.rs"]
mod tap_dual_remnants_batch;

#[path = "scenario/tap_untap_land_batch.rs"]
mod tap_untap_land_batch;

#[path = "scenario/targeted_evasion_batch.rs"]
mod targeted_evasion_batch;

#[path = "scenario/team_pump_activated_batch.rs"]
mod team_pump_activated_batch;

#[path = "scenario/team_pump_on_enter_batch.rs"]
mod team_pump_on_enter_batch;

#[path = "scenario/trample_self_pump_batch.rs"]
mod trample_self_pump_batch;

#[path = "scenario/turn_history.rs"]
mod turn_history;

#[path = "scenario/tutor_search.rs"]
mod tutor_search;

#[path = "scenario/type_adding_effects.rs"]
mod type_adding_effects;

#[path = "scenario/untap.rs"]
mod untap;

#[path = "scenario/urborg_volcano_batch.rs"]
mod urborg_volcano_batch;

#[path = "scenario/vanilla_colorless_batch.rs"]
mod vanilla_colorless_batch;

#[path = "scenario/viashino_racketeer_batch.rs"]
mod viashino_racketeer_batch;

#[path = "scenario/vronos_animation.rs"]
mod vronos_animation;

#[path = "scenario/white_gain_vigilance_batch.rs"]
mod white_gain_vigilance_batch;

#[path = "scenario/issue_400_graveyard_play.rs"]
mod issue_400_graveyard_play;
