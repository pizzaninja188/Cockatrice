//! Scripted command sequences, split into themed submodules.
//!
//! The scenario tests are spread over `scenario.rs` and `scenario_2.rs` to `scenario_4.rs`, so an
//! edit rebuilds a quarter of them and the four crates compile in parallel. Which crate holds a
//! module has no meaning: add a new module to the crate with the fewest lines. `#[path]` keeps
//! every module under `tests/scenario/`, where Cargo does not see it as a test binary of its own.

#[path = "scenario/helpers.rs"]
mod helpers;

#[path = "scenario/affinity_flying_batch.rs"]
mod affinity_flying_batch;

#[path = "scenario/aggressive_urge_batch.rs"]
mod aggressive_urge_batch;

#[path = "scenario/all_creature_shrink_batch.rs"]
mod all_creature_shrink_batch;

#[path = "scenario/any_color_mana_activation_batch.rs"]
mod any_color_mana_activation_batch;

#[path = "scenario/artifact_sac_ping_batch.rs"]
mod artifact_sac_ping_batch;

#[path = "scenario/aura_menace_batch.rs"]
mod aura_menace_batch;

#[path = "scenario/aura_pump_haste_batch.rs"]
mod aura_pump_haste_batch;

#[path = "scenario/authoring_actions.rs"]
mod authoring_actions;

#[path = "scenario/banners_batch.rs"]
mod banners_batch;

#[path = "scenario/battlebond_lands_batch.rs"]
mod battlebond_lands_batch;

#[path = "scenario/blink.rs"]
mod blink;

#[path = "scenario/blocking_restrictions.rs"]
mod blocking_restrictions;

#[path = "scenario/bounce_spells_batch.rs"]
mod bounce_spells_batch;

#[path = "scenario/brazen_freebooter_batch.rs"]
mod brazen_freebooter_batch;

#[path = "scenario/casting_and_lands.rs"]
mod casting_and_lands;

#[path = "scenario/chosen_mana.rs"]
mod chosen_mana;

#[path = "scenario/cluestones_batch.rs"]
mod cluestones_batch;

#[path = "scenario/colorless_double_mana_batch.rs"]
mod colorless_double_mana_batch;

#[path = "scenario/colorless_two_mana_batch.rs"]
mod colorless_two_mana_batch;

#[path = "scenario/composite_activated_costs.rs"]
mod composite_activated_costs;

#[path = "scenario/control.rs"]
mod control;

#[path = "scenario/custom_resolution.rs"]
mod custom_resolution;

#[path = "scenario/damage_creature_lifegain_batch.rs"]
mod damage_creature_lifegain_batch;

#[path = "scenario/deck_coverage_alhammarrets_archive.rs"]
mod deck_coverage_alhammarrets_archive;

#[path = "scenario/deck_coverage_aligned_hedron_network.rs"]
mod deck_coverage_aligned_hedron_network;

#[path = "scenario/deck_coverage_all_is_dust.rs"]
mod deck_coverage_all_is_dust;

#[path = "scenario/deck_coverage_ancient_grudge.rs"]
mod deck_coverage_ancient_grudge;

#[path = "scenario/deck_coverage_arcane_denial.rs"]
mod deck_coverage_arcane_denial;

#[path = "scenario/deck_coverage_artifact_tutors.rs"]
mod deck_coverage_artifact_tutors;

#[path = "scenario/deck_coverage_audacious_reshapers.rs"]
mod deck_coverage_audacious_reshapers;

#[path = "scenario/deck_coverage_austere_decimate.rs"]
mod deck_coverage_austere_decimate;

#[path = "scenario/deck_coverage_beacon_chandra.rs"]
mod deck_coverage_beacon_chandra;

#[path = "scenario/deck_coverage_black_vise.rs"]
mod deck_coverage_black_vise;

#[path = "scenario/deck_coverage_carth_the_lion.rs"]
mod deck_coverage_carth_the_lion;

#[path = "scenario/deck_coverage_coveted_jewel.rs"]
mod deck_coverage_coveted_jewel;

#[path = "scenario/deck_coverage_doubling_season.rs"]
mod deck_coverage_doubling_season;

#[path = "scenario/deck_coverage_everflowing_chalice.rs"]
mod deck_coverage_everflowing_chalice;

#[path = "scenario/deck_coverage_fanatic_of_rhonas.rs"]
mod deck_coverage_fanatic_of_rhonas;

#[path = "scenario/deck_coverage_fire_lit_thicket.rs"]
mod deck_coverage_fire_lit_thicket;

#[path = "scenario/deck_coverage_flameshadow_conjuring.rs"]
mod deck_coverage_flameshadow_conjuring;

#[path = "scenario/deck_coverage_flusterstorm.rs"]
mod deck_coverage_flusterstorm;

#[path = "scenario/deck_coverage_hand_size_mana.rs"]
mod deck_coverage_hand_size_mana;

#[path = "scenario/deck_coverage_kaya_the_inexorable.rs"]
mod deck_coverage_kaya_the_inexorable;

#[path = "scenario/deck_coverage_liliana_dreadhorde_general.rs"]
mod deck_coverage_liliana_dreadhorde_general;

#[path = "scenario/deck_coverage_liquimetal_torque.rs"]
mod deck_coverage_liquimetal_torque;

#[path = "scenario/deck_coverage_luxior.rs"]
mod deck_coverage_luxior;

#[path = "scenario/deck_coverage_millennium_calendar.rs"]
mod deck_coverage_millennium_calendar;

#[path = "scenario/deck_coverage_minds_aglow.rs"]
mod deck_coverage_minds_aglow;

#[path = "scenario/deck_coverage_mirrorworks.rs"]
mod deck_coverage_mirrorworks;

#[path = "scenario/deck_coverage_mycosynth_gardens.rs"]
mod deck_coverage_mycosynth_gardens;

#[path = "scenario/deck_coverage_mycosynth_lattice.rs"]
mod deck_coverage_mycosynth_lattice;

#[path = "scenario/deck_coverage_narset_emblem_capability.rs"]
mod deck_coverage_narset_emblem_capability;

#[path = "scenario/deck_coverage_nevinyrrals_disk.rs"]
mod deck_coverage_nevinyrrals_disk;

#[path = "scenario/deck_coverage_oath_of_teferi.rs"]
mod deck_coverage_oath_of_teferi;

#[path = "scenario/deck_coverage_professor_onyx.rs"]
mod deck_coverage_professor_onyx;

#[path = "scenario/deck_coverage_pupu_ufo.rs"]
mod deck_coverage_pupu_ufo;

#[path = "scenario/deck_coverage_raging_ravine.rs"]
mod deck_coverage_raging_ravine;

#[path = "scenario/deck_coverage_sol_ring.rs"]
mod deck_coverage_sol_ring;

#[path = "scenario/deck_coverage_standstill.rs"]
mod deck_coverage_standstill;

#[path = "scenario/deck_coverage_stump_stomp.rs"]
mod deck_coverage_stump_stomp;

#[path = "scenario/deck_coverage_teferi_temporal_archmage.rs"]
mod deck_coverage_teferi_temporal_archmage;

#[path = "scenario/deck_coverage_teferi_temporal_archmage_minus_one.rs"]
mod deck_coverage_teferi_temporal_archmage_minus_one;

#[path = "scenario/deck_coverage_thickest_in_the_thicket.rs"]
mod deck_coverage_thickest_in_the_thicket;

#[path = "scenario/deck_coverage_threefold_thunderhulk.rs"]
mod deck_coverage_threefold_thunderhulk;

#[path = "scenario/deck_coverage_tolarian_winds.rs"]
mod deck_coverage_tolarian_winds;

#[path = "scenario/deck_coverage_tri_lands.rs"]
mod deck_coverage_tri_lands;

#[path = "scenario/deck_coverage_unwinding_clock.rs"]
mod deck_coverage_unwinding_clock;

#[path = "scenario/deck_coverage_valakut.rs"]
mod deck_coverage_valakut;

#[path = "scenario/deck_coverage_vorinclex_monstrous_raider.rs"]
mod deck_coverage_vorinclex_monstrous_raider;

#[path = "scenario/deck_coverage_war_room.rs"]
mod deck_coverage_war_room;

#[path = "scenario/deck_coverage_weapons_manufacturing.rs"]
mod deck_coverage_weapons_manufacturing;

#[path = "scenario/deck_coverage_wildsear.rs"]
mod deck_coverage_wildsear;

#[path = "scenario/deck_coverage_wizard_class.rs"]
mod deck_coverage_wizard_class;

#[path = "scenario/deck_coverage_zurs_weirding.rs"]
mod deck_coverage_zurs_weirding;

#[path = "scenario/dev_commands.rs"]
mod dev_commands;

#[path = "scenario/divert_payment_outcomes.rs"]
mod divert_payment_outcomes;

#[path = "scenario/enters_with_counters.rs"]
mod enters_with_counters;

#[path = "scenario/equipment_receipt_program.rs"]
mod equipment_receipt_program;

#[path = "scenario/equipment_vigilance_batch.rs"]
mod equipment_vigilance_batch;

#[path = "scenario/etb_basic_search_tapped_batch.rs"]
mod etb_basic_search_tapped_batch;

#[path = "scenario/etb_destroy_land_batch.rs"]
mod etb_destroy_land_batch;

#[path = "scenario/etb_draw_lose_life_batch.rs"]
mod etb_draw_lose_life_batch;

#[path = "scenario/etb_freeze_batch.rs"]
mod etb_freeze_batch;

#[path = "scenario/etb_lose_life_flyers_batch.rs"]
mod etb_lose_life_flyers_batch;

#[path = "scenario/etb_pump_flying_batch.rs"]
mod etb_pump_flying_batch;

#[path = "scenario/exile_artifact_enchantment_batch.rs"]
mod exile_artifact_enchantment_batch;

#[path = "scenario/flying_dies_draw_batch.rs"]
mod flying_dies_draw_batch;

#[path = "scenario/forestwalk_batch.rs"]
mod forestwalk_batch;

#[path = "scenario/gain_life_draw_batch.rs"]
mod gain_life_draw_batch;

#[path = "scenario/grant_flying_activated_batch.rs"]
mod grant_flying_activated_batch;

#[path = "scenario/graveyard_to_top_batch.rs"]
mod graveyard_to_top_batch;

#[path = "scenario/hand_size_cohort_runtime.rs"]
mod hand_size_cohort_runtime;

#[path = "scenario/high_rise_sawjack_batch.rs"]
mod high_rise_sawjack_batch;

#[path = "scenario/issue_101_zone_abilities.rs"]
mod issue_101_zone_abilities;

#[path = "scenario/issue_102_activation_limits.rs"]
mod issue_102_activation_limits;

#[path = "scenario/issue_105_harmonize.rs"]
mod issue_105_harmonize;

#[path = "scenario/issue_106_mobilize.rs"]
mod issue_106_mobilize;

#[path = "scenario/issue_142_endure.rs"]
mod issue_142_endure;

#[path = "scenario/issue_145_convoke.rs"]
mod issue_145_convoke;

#[path = "scenario/issue_147_station.rs"]
mod issue_147_station;

#[path = "scenario/issue_149_airbend.rs"]
mod issue_149_airbend;

#[path = "scenario/issue_151_firebending.rs"]
mod issue_151_firebending;

#[path = "scenario/issue_154_changeling.rs"]
mod issue_154_changeling;

#[path = "scenario/issue_156_event_observers.rs"]
mod issue_156_event_observers;

#[path = "scenario/issue_159_resolution_results.rs"]
mod issue_159_resolution_results;

#[path = "scenario/issue_180_preparation.rs"]
mod issue_180_preparation;

#[path = "scenario/issue_185_sagas.rs"]
mod issue_185_sagas;

#[path = "scenario/issue_190_restricted_mana_any_ability.rs"]
mod issue_190_restricted_mana_any_ability;

#[path = "scenario/issue_191_repartee.rs"]
mod issue_191_repartee;

#[path = "scenario/issue_199_alternative_additional_costs.rs"]
mod issue_199_alternative_additional_costs;

#[path = "scenario/issue_208_library_search.rs"]
mod issue_208_library_search;

#[path = "scenario/issue_213_esper_origins.rs"]
mod issue_213_esper_origins;

#[path = "scenario/issue_227_whole_hand_discard.rs"]
mod issue_227_whole_hand_discard;

#[path = "scenario/issue_231_spell_filters.rs"]
mod issue_231_spell_filters;

#[path = "scenario/issue_234_ghost_vacuum.rs"]
mod issue_234_ghost_vacuum;

#[path = "scenario/issue_238_ral_crackling_wit.rs"]
mod issue_238_ral_crackling_wit;

#[path = "scenario/issue_249_generated_cycling.rs"]
mod issue_249_generated_cycling;

#[path = "scenario/issue_253_generated_lands.rs"]
mod issue_253_generated_lands;

#[path = "scenario/issue_256_generated_triggers.rs"]
mod issue_256_generated_triggers;

#[path = "scenario/issue_258_generated_conditional_lands.rs"]
mod issue_258_generated_conditional_lands;

#[path = "scenario/issue_261_generated_attachments.rs"]
mod issue_261_generated_attachments;

#[path = "scenario/issue_264_generated_activated_abilities.rs"]
mod issue_264_generated_activated_abilities;

#[path = "scenario/issue_272_manifest_dread_equipment.rs"]
mod issue_272_manifest_dread_equipment;

#[path = "scenario/issue_284_generated_optional_basic_land_to_top.rs"]
mod issue_284_generated_optional_basic_land_to_top;

#[path = "scenario/issue_295_hand_land.rs"]
mod issue_295_hand_land;

#[path = "scenario/issue_297_city_pigeon.rs"]
mod issue_297_city_pigeon;

#[path = "scenario/issue_299_generated_mercenary.rs"]
mod issue_299_generated_mercenary;

#[path = "scenario/issue_308_speed.rs"]
mod issue_308_speed;

#[path = "scenario/issue_310_generated_station.rs"]
mod issue_310_generated_station;
#[path = "scenario/issue_312_aura_graveyard_return.rs"]
mod issue_312_aura_graveyard_return;

#[path = "scenario/issue_311_generated_station.rs"]
mod issue_311_generated_station;

#[path = "scenario/issue_314_generated_activated_draw_two.rs"]
mod issue_314_generated_activated_draw_two;

#[path = "scenario/issue_315_generated_creature_tappers.rs"]
mod issue_315_generated_creature_tappers;

#[path = "scenario/issue_330_graveyard_replacement.rs"]
mod issue_330_graveyard_replacement;

#[path = "scenario/issue_331_must_be_blocked.rs"]
mod issue_331_must_be_blocked;

#[path = "scenario/issue_336_generated_eight_clause_batch.rs"]
mod issue_336_generated_eight_clause_batch;

#[path = "scenario/issue_338_direct_ron_batch3.rs"]
mod issue_338_direct_ron_batch3;

#[path = "scenario/issue_346_suspect.rs"]
mod issue_346_suspect;

#[path = "scenario/issue_351_generated_eight_clause_batch.rs"]
mod issue_351_generated_eight_clause_batch;

#[path = "scenario/issue_358_generated_five_clause_batch.rs"]
mod issue_358_generated_five_clause_batch;

#[path = "scenario/issue_359_direct_ron.rs"]
mod issue_359_direct_ron;

#[path = "scenario/issue_359_direct_ron_batch2.rs"]
mod issue_359_direct_ron_batch2;

#[path = "scenario/issue_359_direct_ron_batch3.rs"]
mod issue_359_direct_ron_batch3;

#[path = "scenario/issue_361_paradigm.rs"]
mod issue_361_paradigm;

#[path = "scenario/issue_363_generated_dragonstorm_cohort.rs"]
mod issue_363_generated_dragonstorm_cohort;

#[path = "scenario/issue_373_graveyard_count_resolution.rs"]
mod issue_373_graveyard_count_resolution;

#[path = "scenario/issue_404_additional_combat_phase.rs"]
mod issue_404_additional_combat_phase;

#[path = "scenario/issue_413_cycling_reminder.rs"]
mod issue_413_cycling_reminder;

#[path = "scenario/issue_417_self_sacrifice_mana.rs"]
mod issue_417_self_sacrifice_mana;

#[path = "scenario/issue_418_pay_life_ward.rs"]
mod issue_418_pay_life_ward;

#[path = "scenario/issue_422_keyword_cost_contributions.rs"]
mod issue_422_keyword_cost_contributions;

#[path = "scenario/issue_428_choose_two.rs"]
mod issue_428_choose_two;

#[path = "scenario/issue_430_direct_ron.rs"]
mod issue_430_direct_ron;

#[path = "scenario/issue_433_multicolored_count.rs"]
mod issue_433_multicolored_count;

#[path = "scenario/issue_434_tapped_scopes.rs"]
mod issue_434_tapped_scopes;

#[path = "scenario/issue_441_turn_face_up_effects.rs"]
mod issue_441_turn_face_up_effects;

#[path = "scenario/issue_444_commands.rs"]
mod issue_444_commands;

#[path = "scenario/issue_452_fixed_damage_family.rs"]
mod issue_452_fixed_damage_family;

#[path = "scenario/issue_458_pump_and_seven_lands.rs"]
mod issue_458_pump_and_seven_lands;

#[path = "scenario/issue_479_land_comparison.rs"]
mod issue_479_land_comparison;

#[path = "scenario/issue_499_storage_counter_lands.rs"]
mod issue_499_storage_counter_lands;

#[path = "scenario/issue_530_blocking_pump.rs"]
mod issue_530_blocking_pump;

#[path = "scenario/issue_531_oracle_fragments.rs"]
mod issue_531_oracle_fragments;

#[path = "scenario/issue_535_bounty_hunter.rs"]
mod issue_535_bounty_hunter;

#[path = "scenario/issue_538_depletion_lands.rs"]
mod issue_538_depletion_lands;

#[path = "scenario/issue_540_char_rumbler.rs"]
mod issue_540_char_rumbler;

#[path = "scenario/issue_545_union_cohort.rs"]
mod issue_545_union_cohort;

#[path = "scenario/issue_555_graveyard_count_cdas.rs"]
mod issue_555_graveyard_count_cdas;

#[path = "scenario/issue_558_banding.rs"]
mod issue_558_banding;

#[path = "scenario/issue_558_protection_qualities.rs"]
mod issue_558_protection_qualities;

#[path = "scenario/issue_561_attacking_self_statics.rs"]
mod issue_561_attacking_self_statics;

#[path = "scenario/issue_57_targeting_costs.rs"]
mod issue_57_targeting_costs;

#[path = "scenario/issue_65_granted_activated_abilities.rs"]
mod issue_65_granted_activated_abilities;

#[path = "scenario/issue_92_library_choice.rs"]
mod issue_92_library_choice;

#[path = "scenario/issue_96_surveil.rs"]
mod issue_96_surveil;

#[path = "scenario/issue_97_entry_replacements.rs"]
mod issue_97_entry_replacements;

#[path = "scenario/issue_98_face_down.rs"]
mod issue_98_face_down;

#[path = "scenario/issue_99_rooms.rs"]
mod issue_99_rooms;

#[path = "scenario/issue_dies_batch.rs"]
mod issue_dies_batch;

#[path = "scenario/issue_dmg2_batch.rs"]
mod issue_dmg2_batch;

#[path = "scenario/issue_look_batch.rs"]
mod issue_look_batch;

#[path = "scenario/issue_misc12_batch.rs"]
mod issue_misc12_batch;

#[path = "scenario/issue_misc21_batch.rs"]
mod issue_misc21_batch;

#[path = "scenario/issue_misc27_batch.rs"]
mod issue_misc27_batch;

#[path = "scenario/issue_misc30_batch.rs"]
mod issue_misc30_batch;

#[path = "scenario/issue_misc36_batch.rs"]
mod issue_misc36_batch;

#[path = "scenario/issue_misc43_batch.rs"]
mod issue_misc43_batch;

#[path = "scenario/issue_misc7_batch.rs"]
mod issue_misc7_batch;

#[path = "scenario/issue_misc8_batch.rs"]
mod issue_misc8_batch;

#[path = "scenario/keyword_only_batch.rs"]
mod keyword_only_batch;

#[path = "scenario/landfall_pump_remnant_batch.rs"]
mod landfall_pump_remnant_batch;

#[path = "scenario/landfall_trample_batch.rs"]
mod landfall_trample_batch;

#[path = "scenario/legend_rule.rs"]
mod legend_rule;

#[path = "scenario/look_three_batch.rs"]
mod look_three_batch;

#[path = "scenario/max_one_blocker_batch.rs"]
mod max_one_blocker_batch;

#[path = "scenario/maximum_hand_size_twenty.rs"]
mod maximum_hand_size_twenty;

#[path = "scenario/mindstatic_batch.rs"]
mod mindstatic_batch;

#[path = "scenario/modal_spells.rs"]
mod modal_spells;

#[path = "scenario/odyssey_eggs.rs"]
mod odyssey_eggs;

#[path = "scenario/opening.rs"]
mod opening;

#[path = "scenario/pain_lands_batch.rs"]
mod pain_lands_batch;

#[path = "scenario/prevention_shield_batch.rs"]
mod prevention_shield_batch;

#[path = "scenario/priority_automation.rs"]
mod priority_automation;

#[path = "scenario/protection_cycle_batch.rs"]
mod protection_cycle_batch;

#[path = "scenario/prowess_creatures_batch.rs"]
mod prowess_creatures_batch;

#[path = "scenario/pump_aura_batch.rs"]
mod pump_aura_batch;

#[path = "scenario/puncturing_blow_batch.rs"]
mod puncturing_blow_batch;

#[path = "scenario/put_land_from_hand_batch.rs"]
mod put_land_from_hand_batch;

#[path = "scenario/q100_batch_c.rs"]
mod q100_batch_c;

#[path = "scenario/q101_batch_a.rs"]
mod q101_batch_a;

#[path = "scenario/q102_batch_a.rs"]
mod q102_batch_a;

#[path = "scenario/q103_batch_b.rs"]
mod q103_batch_b;

#[path = "scenario/q103_batch_c.rs"]
mod q103_batch_c;

#[path = "scenario/q104_batch_c.rs"]
mod q104_batch_c;

#[path = "scenario/q105_batch_b.rs"]
mod q105_batch_b;

#[path = "scenario/q108_batch_c.rs"]
mod q108_batch_c;

#[path = "scenario/q110_batch_c.rs"]
mod q110_batch_c;

#[path = "scenario/q111_batch_a.rs"]
mod q111_batch_a;

#[path = "scenario/q113_batch_a.rs"]
mod q113_batch_a;

#[path = "scenario/q123_batch_a.rs"]
mod q123_batch_a;

#[path = "scenario/q124_batch_a.rs"]
mod q124_batch_a;

#[path = "scenario/q125_batch_a.rs"]
mod q125_batch_a;

#[path = "scenario/q128_batch_a.rs"]
mod q128_batch_a;

#[path = "scenario/q129_batch_a.rs"]
mod q129_batch_a;

#[path = "scenario/q131_batch_a.rs"]
mod q131_batch_a;

#[path = "scenario/q140_batch_a.rs"]
mod q140_batch_a;

#[path = "scenario/q142_batch_a.rs"]
mod q142_batch_a;

#[path = "scenario/q143_batch_a.rs"]
mod q143_batch_a;

#[path = "scenario/q145_batch_a.rs"]
mod q145_batch_a;

#[path = "scenario/q148_batch_b.rs"]
mod q148_batch_b;

#[path = "scenario/q148_batch_c.rs"]
mod q148_batch_c;

#[path = "scenario/q149_batch_b.rs"]
mod q149_batch_b;

#[path = "scenario/q149_batch_c.rs"]
mod q149_batch_c;

#[path = "scenario/q150_batch_c.rs"]
mod q150_batch_c;

#[path = "scenario/q151_batch_a.rs"]
mod q151_batch_a;

#[path = "scenario/q152_batch_a.rs"]
mod q152_batch_a;

#[path = "scenario/q155_batch_c.rs"]
mod q155_batch_c;

#[path = "scenario/q160_batch_a.rs"]
mod q160_batch_a;

#[path = "scenario/q165_batch_a.rs"]
mod q165_batch_a;

#[path = "scenario/q176_batch_a.rs"]
mod q176_batch_a;

#[path = "scenario/q177_batch_a.rs"]
mod q177_batch_a;

#[path = "scenario/q178_batch_a.rs"]
mod q178_batch_a;

#[path = "scenario/q179_batch_a.rs"]
mod q179_batch_a;

#[path = "scenario/q180_batch_a.rs"]
mod q180_batch_a;

#[path = "scenario/q184_batch_a.rs"]
mod q184_batch_a;

#[path = "scenario/q186_batch_a.rs"]
mod q186_batch_a;

#[path = "scenario/q187_batch_a.rs"]
mod q187_batch_a;

#[path = "scenario/q189_batch_a.rs"]
mod q189_batch_a;

#[path = "scenario/q194_batch_a.rs"]
mod q194_batch_a;

#[path = "scenario/q199_batch_a.rs"]
mod q199_batch_a;

#[path = "scenario/q204_batch_a.rs"]
mod q204_batch_a;

#[path = "scenario/q29_sac_artifact_ping_batch.rs"]
mod q29_sac_artifact_ping_batch;

#[path = "scenario/q29_snow_basics_batch.rs"]
mod q29_snow_basics_batch;

#[path = "scenario/q30_etb_bounce_batch.rs"]
mod q30_etb_bounce_batch;

#[path = "scenario/q30_protection_remnants_batch.rs"]
mod q30_protection_remnants_batch;

#[path = "scenario/q31_battle_cry_batch.rs"]
mod q31_battle_cry_batch;

#[path = "scenario/q31_checklands_batch.rs"]
mod q31_checklands_batch;

#[path = "scenario/q31_metalcraft_batch.rs"]
mod q31_metalcraft_batch;

#[path = "scenario/q31_sphere_lands_batch.rs"]
mod q31_sphere_lands_batch;

#[path = "scenario/q32_flying_untap_batch.rs"]
mod q32_flying_untap_batch;

#[path = "scenario/q32_plus_minus_auras_batch.rs"]
mod q32_plus_minus_auras_batch;

#[path = "scenario/q32_ramos_artifacts_batch.rs"]
mod q32_ramos_artifacts_batch;

#[path = "scenario/q33_cost_reduction_batch.rs"]
mod q33_cost_reduction_batch;

#[path = "scenario/q33_keyword_only_remnants_batch.rs"]
mod q33_keyword_only_remnants_batch;

#[path = "scenario/q33_tapland_remnants_batch.rs"]
mod q33_tapland_remnants_batch;

#[path = "scenario/q34_blocked_pump_batch.rs"]
mod q34_blocked_pump_batch;

#[path = "scenario/q34_during_turn_pump_batch.rs"]
mod q34_during_turn_pump_batch;

#[path = "scenario/q34_self_first_strike_batch.rs"]
mod q34_self_first_strike_batch;

#[path = "scenario/q34_targeted_lifegain_batch.rs"]
mod q34_targeted_lifegain_batch;

#[path = "scenario/q35_double_pump_shrink_batch.rs"]
mod q35_double_pump_shrink_batch;

#[path = "scenario/q35_reach_pump_batch.rs"]
mod q35_reach_pump_batch;

#[path = "scenario/q36_self_deathtouch_batch.rs"]
mod q36_self_deathtouch_batch;

#[path = "scenario/q36_team_haste_batch.rs"]
mod q36_team_haste_batch;

#[path = "scenario/q37_pump_keyword_batch.rs"]
mod q37_pump_keyword_batch;

#[path = "scenario/q37_self_keyword_activated_batch.rs"]
mod q37_self_keyword_activated_batch;

#[path = "scenario/q37_tap_keyword_activated_batch.rs"]
mod q37_tap_keyword_activated_batch;

#[path = "scenario/q39_targeted_utility_lands_batch.rs"]
mod q39_targeted_utility_lands_batch;

#[path = "scenario/q40_look_choose_hand_batch.rs"]
mod q40_look_choose_hand_batch;

#[path = "scenario/q42_cast_trigger_pump_batch.rs"]
mod q42_cast_trigger_pump_batch;

#[path = "scenario/q43_aura_pump_batch.rs"]
mod q43_aura_pump_batch;

#[path = "scenario/q43_discard_spells_batch.rs"]
mod q43_discard_spells_batch;

#[path = "scenario/q43_etb_counter_target_batch.rs"]
mod q43_etb_counter_target_batch;

#[path = "scenario/q43_order_pump_batch.rs"]
mod q43_order_pump_batch;

#[path = "scenario/q44_cohorts_batch.rs"]
mod q44_cohorts_batch;

#[path = "scenario/q54_batch_b.rs"]
mod q54_batch_b;

#[path = "scenario/q59_batch_a.rs"]
mod q59_batch_a;

#[path = "scenario/q61_batch_a.rs"]
mod q61_batch_a;

#[path = "scenario/q68_batch_a.rs"]
mod q68_batch_a;

#[path = "scenario/q70_batch_a.rs"]
mod q70_batch_a;

#[path = "scenario/q72_batch_a.rs"]
mod q72_batch_a;

#[path = "scenario/q73_batch_a.rs"]
mod q73_batch_a;

#[path = "scenario/q74_cycling_control.rs"]
mod q74_cycling_control;

#[path = "scenario/q77_quality_removal.rs"]
mod q77_quality_removal;

#[path = "scenario/q78_attack_removal_rider.rs"]
mod q78_attack_removal_rider;

#[path = "scenario/q80_kicker_spells.rs"]
mod q80_kicker_spells;

#[path = "scenario/q81_etb_target_pump.rs"]
mod q81_etb_target_pump;

#[path = "scenario/q83_etb_lose_life.rs"]
mod q83_etb_lose_life;

#[path = "scenario/q86_batch_b.rs"]
mod q86_batch_b;

#[path = "scenario/q87_batch_a.rs"]
mod q87_batch_a;

#[path = "scenario/q88_batch_a.rs"]
mod q88_batch_a;

#[path = "scenario/q95_batch_a.rs"]
mod q95_batch_a;

#[path = "scenario/q98_batch_a.rs"]
mod q98_batch_a;

#[path = "scenario/q99_batch_a.rs"]
mod q99_batch_a;

#[path = "scenario/regenerate.rs"]
mod regenerate;

#[path = "scenario/replicating_ring_runtime.rs"]
mod replicating_ring_runtime;

#[path = "scenario/sac_artifact_pump_batch.rs"]
mod sac_artifact_pump_batch;

#[path = "scenario/sacrifice_draw_batch.rs"]
mod sacrifice_draw_batch;

#[path = "scenario/self_pump_red_batch.rs"]
mod self_pump_red_batch;

#[path = "scenario/skip_next_untap.rs"]
mod skip_next_untap;

#[path = "scenario/sliver_anthem_batch.rs"]
mod sliver_anthem_batch;

#[path = "scenario/soft_counter_cycling_batch.rs"]
mod soft_counter_cycling_batch;

#[path = "scenario/spell_reflexive_triggers.rs"]
mod spell_reflexive_triggers;

#[path = "scenario/spellementals.rs"]
mod spellementals;

#[path = "scenario/stack_and_counterspells.rs"]
mod stack_and_counterspells;

#[path = "scenario/tapped_dual_basic_batch.rs"]
mod tapped_dual_basic_batch;

#[path = "scenario/team_counters_batch.rs"]
mod team_counters_batch;

#[path = "scenario/vanilla_remnants_batch.rs"]
mod vanilla_remnants_batch;

#[path = "scenario/vivid_lands_batch.rs"]
mod vivid_lands_batch;

#[path = "scenario/wall_pump_batch.rs"]
mod wall_pump_batch;

#[path = "scenario/wall_regenerate_batch.rs"]
mod wall_regenerate_batch;

#[path = "scenario/x_multi_target.rs"]
mod x_multi_target;

#[path = "scenario/x_pumps_batch.rs"]
mod x_pumps_batch;

#[path = "scenario/issue_338_cast_costs.rs"]
mod issue_338_cast_costs;

#[path = "scenario/issue_380_partial_hand_reveals.rs"]
mod issue_380_partial_hand_reveals;
