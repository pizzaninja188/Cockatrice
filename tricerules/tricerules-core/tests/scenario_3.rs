//! Scripted command sequences, split into themed submodules.
//!
//! The scenario tests are spread over `scenario.rs` and `scenario_2.rs` to `scenario_4.rs`, so an
//! edit rebuilds a quarter of them and the four crates compile in parallel. Which crate holds a
//! module has no meaning: add a new module to the crate with the fewest lines. `#[path]` keeps
//! every module under `tests/scenario/`, where Cargo does not see it as a test binary of its own.

#[path = "scenario/helpers.rs"]
mod helpers;

#[path = "scenario/abandoned_outpost_batch.rs"]
mod abandoned_outpost_batch;

#[path = "scenario/additional_spell_costs.rs"]
mod additional_spell_costs;

#[path = "scenario/ajani_counter_allocation.rs"]
mod ajani_counter_allocation;

#[path = "scenario/artifact_lands_bridge_batch.rs"]
mod artifact_lands_bridge_batch;

#[path = "scenario/attack_pump_values_batch.rs"]
mod attack_pump_values_batch;

#[path = "scenario/attacking_scopes.rs"]
mod attacking_scopes;

#[path = "scenario/aura_etb_draw_pump_batch.rs"]
mod aura_etb_draw_pump_batch;

#[path = "scenario/aura_flying_pump_batch.rs"]
mod aura_flying_pump_batch;

#[path = "scenario/aura_pump_values_batch.rs"]
mod aura_pump_values_batch;

#[path = "scenario/becomes_target_sacrifice_batch.rs"]
mod becomes_target_sacrifice_batch;

#[path = "scenario/block_event_triggers.rs"]
mod block_event_triggers;

#[path = "scenario/blocked_by_power_two_batch.rs"]
mod blocked_by_power_two_batch;

#[path = "scenario/blocks_pump_batch.rs"]
mod blocks_pump_batch;

#[path = "scenario/blue_gain_flying_batch.rs"]
mod blue_gain_flying_batch;

#[path = "scenario/botanical_plaza_batch.rs"]
mod botanical_plaza_batch;

#[path = "scenario/breath_of_life_batch.rs"]
mod breath_of_life_batch;

#[path = "scenario/cant_be_blocked_batch.rs"]
mod cant_be_blocked_batch;

#[path = "scenario/changeling_keyword_batch.rs"]
mod changeling_keyword_batch;

#[path = "scenario/combat_damage_draw_batch.rs"]
mod combat_damage_draw_batch;

#[path = "scenario/counters_and_pump.rs"]
mod counters_and_pump;

#[path = "scenario/current_standard_coverage_2026_09_10.rs"]
mod current_standard_coverage_2026_09_10;

#[path = "scenario/cycling_keyword_batch.rs"]
mod cycling_keyword_batch;

#[path = "scenario/cycling_lands_batch.rs"]
mod cycling_lands_batch;

#[path = "scenario/damage_any_target_batch.rs"]
mod damage_any_target_batch;

#[path = "scenario/damage_target_creature_batch.rs"]
mod damage_target_creature_batch;

#[path = "scenario/deck_coverage_aetheric_amplifier.rs"]
mod deck_coverage_aetheric_amplifier;

#[path = "scenario/deck_coverage_anvil.rs"]
mod deck_coverage_anvil;

#[path = "scenario/deck_coverage_as_foretold.rs"]
mod deck_coverage_as_foretold;

#[path = "scenario/deck_coverage_ascend_from_avernus.rs"]
mod deck_coverage_ascend_from_avernus;

#[path = "scenario/deck_coverage_basic_mana.rs"]
mod deck_coverage_basic_mana;

#[path = "scenario/deck_coverage_battlelands.rs"]
mod deck_coverage_battlelands;

#[path = "scenario/deck_coverage_boompile.rs"]
mod deck_coverage_boompile;

#[path = "scenario/deck_coverage_buried_ruin.rs"]
mod deck_coverage_buried_ruin;

#[path = "scenario/deck_coverage_carth_the_lion_cost_edges.rs"]
mod deck_coverage_carth_the_lion_cost_edges;

#[path = "scenario/deck_coverage_chasm_skulker.rs"]
mod deck_coverage_chasm_skulker;

#[path = "scenario/deck_coverage_checklands.rs"]
mod deck_coverage_checklands;

#[path = "scenario/deck_coverage_combustible_gearhulk.rs"]
mod deck_coverage_combustible_gearhulk;

#[path = "scenario/deck_coverage_copperline_prismatic.rs"]
mod deck_coverage_copperline_prismatic;

#[path = "scenario/deck_coverage_crawlspace.rs"]
mod deck_coverage_crawlspace;

#[path = "scenario/deck_coverage_creature_board_wipes.rs"]
mod deck_coverage_creature_board_wipes;

#[path = "scenario/deck_coverage_cultivate.rs"]
mod deck_coverage_cultivate;

#[path = "scenario/deck_coverage_daretti.rs"]
mod deck_coverage_daretti;

#[path = "scenario/deck_coverage_devotion_gods.rs"]
mod deck_coverage_devotion_gods;

#[path = "scenario/deck_coverage_eerie_ultimatum.rs"]
mod deck_coverage_eerie_ultimatum;

#[path = "scenario/deck_coverage_entry_reveal.rs"]
mod deck_coverage_entry_reveal;

#[path = "scenario/deck_coverage_farewell.rs"]
mod deck_coverage_farewell;

#[path = "scenario/deck_coverage_forgemaster.rs"]
mod deck_coverage_forgemaster;

#[path = "scenario/deck_coverage_garruks_uprising.rs"]
mod deck_coverage_garruks_uprising;

#[path = "scenario/deck_coverage_goblin_engineer.rs"]
mod deck_coverage_goblin_engineer;

#[path = "scenario/deck_coverage_goblin_welder.rs"]
mod deck_coverage_goblin_welder;

#[path = "scenario/deck_coverage_graveyard_return.rs"]
mod deck_coverage_graveyard_return;

#[path = "scenario/deck_coverage_greater_good.rs"]
mod deck_coverage_greater_good;

#[path = "scenario/deck_coverage_gruul_war_chant.rs"]
mod deck_coverage_gruul_war_chant;

#[path = "scenario/deck_coverage_jace_unraveler_of_secrets.rs"]
mod deck_coverage_jace_unraveler_of_secrets;

#[path = "scenario/deck_coverage_kaya_intangible_slayer.rs"]
mod deck_coverage_kaya_intangible_slayer;

#[path = "scenario/deck_coverage_kenriths_transformation.rs"]
mod deck_coverage_kenriths_transformation;

#[path = "scenario/deck_coverage_kodama_of_the_east_tree.rs"]
mod deck_coverage_kodama_of_the_east_tree;

#[path = "scenario/deck_coverage_laezel.rs"]
mod deck_coverage_laezel;

#[path = "scenario/deck_coverage_land_type_pair.rs"]
mod deck_coverage_land_type_pair;

#[path = "scenario/deck_coverage_lavabrink_floodgates.rs"]
mod deck_coverage_lavabrink_floodgates;

#[path = "scenario/deck_coverage_liliana_vess.rs"]
mod deck_coverage_liliana_vess;

#[path = "scenario/deck_coverage_linked_exile_choice.rs"]
mod deck_coverage_linked_exile_choice;

#[path = "scenario/deck_coverage_metalwork_colossus.rs"]
mod deck_coverage_metalwork_colossus;

#[path = "scenario/deck_coverage_molten_echoes.rs"]
mod deck_coverage_molten_echoes;

#[path = "scenario/deck_coverage_mossfire_valley.rs"]
mod deck_coverage_mossfire_valley;

#[path = "scenario/deck_coverage_narset_rebound_capability.rs"]
mod deck_coverage_narset_rebound_capability;

#[path = "scenario/deck_coverage_narset_transcendent.rs"]
mod deck_coverage_narset_transcendent;

#[path = "scenario/deck_coverage_ohran_frostfang.rs"]
mod deck_coverage_ohran_frostfang;

#[path = "scenario/deck_coverage_ominous_seas.rs"]
mod deck_coverage_ominous_seas;

#[path = "scenario/deck_coverage_phyrexian_metamorph.rs"]
mod deck_coverage_phyrexian_metamorph;

#[path = "scenario/deck_coverage_pyreswipe_hawk.rs"]
mod deck_coverage_pyreswipe_hawk;

#[path = "scenario/deck_coverage_replicating_ring.rs"]
mod deck_coverage_replicating_ring;

#[path = "scenario/deck_coverage_sakura_tribe_elder.rs"]
mod deck_coverage_sakura_tribe_elder;

#[path = "scenario/deck_coverage_scrap_mastery.rs"]
mod deck_coverage_scrap_mastery;

#[path = "scenario/deck_coverage_scrap_trawler.rs"]
mod deck_coverage_scrap_trawler;

#[path = "scenario/deck_coverage_skarrg.rs"]
mod deck_coverage_skarrg;

#[path = "scenario/deck_coverage_skitterbeam_battalion.rs"]
mod deck_coverage_skitterbeam_battalion;

#[path = "scenario/deck_coverage_spine_of_ish_sah.rs"]
mod deck_coverage_spine_of_ish_sah;

#[path = "scenario/deck_coverage_swan_song.rs"]
mod deck_coverage_swan_song;

#[path = "scenario/deck_coverage_tamiyo_field_researcher.rs"]
mod deck_coverage_tamiyo_field_researcher;

#[path = "scenario/deck_coverage_teferi_temporal_archmage_commander.rs"]
mod deck_coverage_teferi_temporal_archmage_commander;

#[path = "scenario/deck_coverage_teferi_temporal_pilgrim.rs"]
mod deck_coverage_teferi_temporal_pilgrim;

#[path = "scenario/deck_coverage_the_chain_veil.rs"]
mod deck_coverage_the_chain_veil;

#[path = "scenario/deck_coverage_urzas_cave.rs"]
mod deck_coverage_urzas_cave;

#[path = "scenario/deck_coverage_vision_skeins_mikokoro.rs"]
mod deck_coverage_vision_skeins_mikokoro;

#[path = "scenario/deck_coverage_vivid_grove.rs"]
mod deck_coverage_vivid_grove;

#[path = "scenario/deck_coverage_vronos_masked_inquisitor.rs"]
mod deck_coverage_vronos_masked_inquisitor;

#[path = "scenario/deck_coverage_waterlogged_grove.rs"]
mod deck_coverage_waterlogged_grove;

#[path = "scenario/deck_coverage_words_of_wisdom.rs"]
mod deck_coverage_words_of_wisdom;

#[path = "scenario/destroy_all_enchantments_batch.rs"]
mod destroy_all_enchantments_batch;

#[path = "scenario/destroy_land_batch.rs"]
mod destroy_land_batch;

#[path = "scenario/dies_damage_any_target_batch.rs"]
mod dies_damage_any_target_batch;

#[path = "scenario/dies_destroy_land_batch.rs"]
mod dies_destroy_land_batch;

#[path = "scenario/dies_draw_batch.rs"]
mod dies_draw_batch;

#[path = "scenario/dueling_rapier_batch.rs"]
mod dueling_rapier_batch;

#[path = "scenario/dynamic_amounts.rs"]
mod dynamic_amounts;

#[path = "scenario/each_player_who.rs"]
mod each_player_who;

#[path = "scenario/end_step_triggers.rs"]
mod end_step_triggers;

#[path = "scenario/enters_tapped.rs"]
mod enters_tapped;

#[path = "scenario/enters_tapped_creatures_batch.rs"]
mod enters_tapped_creatures_batch;

#[path = "scenario/equipment.rs"]
mod equipment;

#[path = "scenario/equipment_haste_batch.rs"]
mod equipment_haste_batch;

#[path = "scenario/etb_edict_batch.rs"]
mod etb_edict_batch;

#[path = "scenario/etb_loot_batch.rs"]
mod etb_loot_batch;

#[path = "scenario/etb_scry_value_batch.rs"]
mod etb_scry_value_batch;

#[path = "scenario/etb_target_pump_batch.rs"]
mod etb_target_pump_batch;

#[path = "scenario/etb_vanilla_tokens_batch.rs"]
mod etb_vanilla_tokens_batch;

#[path = "scenario/explore_etb_batch.rs"]
mod explore_etb_batch;

#[path = "scenario/fast_lands_batch.rs"]
mod fast_lands_batch;

#[path = "scenario/filter_land_cycle_batch.rs"]
mod filter_land_cycle_batch;

#[path = "scenario/filter_lands_batch.rs"]
mod filter_lands_batch;

#[path = "scenario/flash_etb_pump_batch.rs"]
mod flash_etb_pump_batch;

#[path = "scenario/flash_hexproof_aura_batch.rs"]
mod flash_hexproof_aura_batch;

#[path = "scenario/flier_blocker_batch.rs"]
mod flier_blocker_batch;

#[path = "scenario/flier_regenerate_batch.rs"]
mod flier_regenerate_batch;

#[path = "scenario/flying_blocks_only_flying_batch.rs"]
mod flying_blocks_only_flying_batch;

#[path = "scenario/flying_etb_loot_batch.rs"]
mod flying_etb_loot_batch;

#[path = "scenario/flying_self_pump_batch.rs"]
mod flying_self_pump_batch;

#[path = "scenario/gaeas_anthem_batch.rs"]
mod gaeas_anthem_batch;

#[path = "scenario/glint_batch.rs"]
mod glint_batch;

#[path = "scenario/graveyard_two_to_hand_batch.rs"]
mod graveyard_two_to_hand_batch;

#[path = "scenario/haste_self_pump_batch.rs"]
mod haste_self_pump_batch;

#[path = "scenario/into_the_wilds.rs"]
mod into_the_wilds;

#[path = "scenario/islandwalk_batch.rs"]
mod islandwalk_batch;

#[path = "scenario/issue_110_library_search.rs"]
mod issue_110_library_search;

#[path = "scenario/issue_111_turn_history.rs"]
mod issue_111_turn_history;

#[path = "scenario/issue_112_spell_cost_reductions.rs"]
mod issue_112_spell_cost_reductions;

#[path = "scenario/issue_114_disjunctive_filters.rs"]
mod issue_114_disjunctive_filters;

#[path = "scenario/issue_117_fight.rs"]
mod issue_117_fight;

#[path = "scenario/issue_122_result_cohorts.rs"]
mod issue_122_result_cohorts;

#[path = "scenario/issue_123_exile_play.rs"]
mod issue_123_exile_play;

#[path = "scenario/issue_128_phase_triggers.rs"]
mod issue_128_phase_triggers;

#[path = "scenario/issue_144_selectable_tap_payments.rs"]
mod issue_144_selectable_tap_payments;

#[path = "scenario/issue_153_blight.rs"]
mod issue_153_blight;

#[path = "scenario/issue_183_power_up.rs"]
mod issue_183_power_up;

#[path = "scenario/issue_184_storied.rs"]
mod issue_184_storied;

#[path = "scenario/issue_186_amass.rs"]
mod issue_186_amass;

#[path = "scenario/issue_189_disappear.rs"]
mod issue_189_disappear;

#[path = "scenario/issue_203_kaito.rs"]
mod issue_203_kaito;

#[path = "scenario/issue_205_stack_spell_filters.rs"]
mod issue_205_stack_spell_filters;

#[path = "scenario/issue_206_explore.rs"]
mod issue_206_explore;

#[path = "scenario/issue_214_graveyard_land_play.rs"]
mod issue_214_graveyard_land_play;

#[path = "scenario/issue_215_crew.rs"]
mod issue_215_crew;

#[path = "scenario/issue_216_attachment_scoped_blocking_restrictions.rs"]
mod issue_216_attachment_scoped_blocking_restrictions;

#[path = "scenario/issue_217_target_power_scale.rs"]
mod issue_217_target_power_scale;

#[path = "scenario/issue_243_evils_thrall.rs"]
mod issue_243_evils_thrall;

#[path = "scenario/issue_259_generated_creature_etbs.rs"]
mod issue_259_generated_creature_etbs;

#[path = "scenario/issue_262_generated_combat_tricks.rs"]
mod issue_262_generated_combat_tricks;

#[path = "scenario/issue_268_generated_one_shot_spells.rs"]
mod issue_268_generated_one_shot_spells;

#[path = "scenario/issue_270_generated_utility_permanents.rs"]
mod issue_270_generated_utility_permanents;

#[path = "scenario/issue_278_raid_etb_draw.rs"]
mod issue_278_raid_etb_draw;

#[path = "scenario/issue_282_self_tap_loot.rs"]
mod issue_282_self_tap_loot;

#[path = "scenario/issue_294_direct_ron.rs"]
mod issue_294_direct_ron;

#[path = "scenario/issue_304_roles.rs"]
mod issue_304_roles;

#[path = "scenario/issue_305_mayhem.rs"]
mod issue_305_mayhem;

#[path = "scenario/issue_309_generated_station.rs"]
mod issue_309_generated_station;

#[path = "scenario/issue_318_generated_placement_cost_trigger_batch.rs"]
mod issue_318_generated_placement_cost_trigger_batch;

#[path = "scenario/issue_322_bargain.rs"]
mod issue_322_bargain;

#[path = "scenario/issue_324_gift.rs"]
mod issue_324_gift;
#[path = "scenario/issue_324_gift_targets.rs"]
mod issue_324_gift_targets;

#[path = "scenario/issue_325_equipment_entry_tokens.rs"]
mod issue_325_equipment_entry_tokens;

#[path = "scenario/issue_327_generated_eight_clause_batch.rs"]
mod issue_327_generated_eight_clause_batch;

#[path = "scenario/issue_330_leyline_abilities.rs"]
mod issue_330_leyline_abilities;

#[path = "scenario/issue_330_leylines.rs"]
mod issue_330_leylines;

#[path = "scenario/issue_338_additional_costs.rs"]
mod issue_338_additional_costs;

#[path = "scenario/issue_339_investigate_cohort.rs"]
mod issue_339_investigate_cohort;

#[path = "scenario/issue_341_static_spell_cost_filters.rs"]
mod issue_341_static_spell_cost_filters;

#[path = "scenario/issue_349_red_herring.rs"]
mod issue_349_red_herring;

#[path = "scenario/issue_350_generated_harmonize.rs"]
mod issue_350_generated_harmonize;

#[path = "scenario/issue_356_stack_departures.rs"]
mod issue_356_stack_departures;

#[path = "scenario/issue_357_counter_placement_replacements.rs"]
mod issue_357_counter_placement_replacements;

#[path = "scenario/issue_375_graveyard_return.rs"]
mod issue_375_graveyard_return;

#[path = "scenario/issue_365_graveyard_card_abilities.rs"]
mod issue_365_graveyard_card_abilities;

#[path = "scenario/issue_377_graveyard_static_conditions.rs"]
mod issue_377_graveyard_static_conditions;

#[path = "scenario/issue_402_avatar_destiny.rs"]
mod issue_402_avatar_destiny;

#[path = "scenario/issue_415_clue_equipment.rs"]
mod issue_415_clue_equipment;

#[path = "scenario/issue_416_roads_entry.rs"]
mod issue_416_roads_entry;

#[path = "scenario/issue_425_choose_one_or_both.rs"]
mod issue_425_choose_one_or_both;

#[path = "scenario/issue_427_firebending.rs"]
mod issue_427_firebending;

#[path = "scenario/issue_431_earthbend_cohort.rs"]
mod issue_431_earthbend_cohort;

#[path = "scenario/issue_453_newly_eligible_standard.rs"]
mod issue_453_newly_eligible_standard;

#[path = "scenario/issue_454_activated_surveil.rs"]
mod issue_454_activated_surveil;

#[path = "scenario/issue_456_conditional_dual_lands.rs"]
mod issue_456_conditional_dual_lands;

#[path = "scenario/issue_459_devotee_endure_mobilize.rs"]
mod issue_459_devotee_endure_mobilize;

#[path = "scenario/issue_480_tainted_treats.rs"]
mod issue_480_tainted_treats;

#[path = "scenario/issue_490_beza_comparison.rs"]
mod issue_490_beza_comparison;

#[path = "scenario/issue_500_proliferate_cohort.rs"]
mod issue_500_proliferate_cohort;

#[path = "scenario/issue_516_snow_mana.rs"]
mod issue_516_snow_mana;

#[path = "scenario/issue_520_damage_receipt_exile.rs"]
mod issue_520_damage_receipt_exile;

#[path = "scenario/issue_523_regenerate_spell.rs"]
mod issue_523_regenerate_spell;

#[path = "scenario/issue_539_mana_rider_replacement_order.rs"]
mod issue_539_mana_rider_replacement_order;

#[path = "scenario/issue_550_additional_main_phase.rs"]
mod issue_550_additional_main_phase;

#[path = "scenario/issue_552_power_toughness_counters.rs"]
mod issue_552_power_toughness_counters;

#[path = "scenario/issue_559_ability_source_library_top.rs"]
mod issue_559_ability_source_library_top;

#[path = "scenario/issue_559_shadow.rs"]
mod issue_559_shadow;

#[path = "scenario/issue_562_saddle_record.rs"]
mod issue_562_saddle_record;

#[path = "scenario/issue_385_counter_distribution_triggers.rs"]
mod issue_385_counter_distribution_triggers;

#[path = "scenario/issue_573_spell_counter_distribution.rs"]
mod issue_573_spell_counter_distribution;

#[path = "scenario/issue_562_saddled_mounts.rs"]
mod issue_562_saddled_mounts;

#[path = "scenario/issue_564_untap_symbol_effects.rs"]
mod issue_564_untap_symbol_effects;

#[path = "scenario/issue_565_announced_x.rs"]
mod issue_565_announced_x;

#[path = "scenario/issue_71_filters.rs"]
mod issue_71_filters;

#[path = "scenario/issue_83_destroy_attached.rs"]
mod issue_83_destroy_attached;

#[path = "scenario/issue_combat_tricks_batch.rs"]
mod issue_combat_tricks_batch;

#[path = "scenario/issue_misc10_batch.rs"]
mod issue_misc10_batch;

#[path = "scenario/issue_misc11_batch.rs"]
mod issue_misc11_batch;

#[path = "scenario/issue_misc14_batch.rs"]
mod issue_misc14_batch;

#[path = "scenario/issue_misc17_batch.rs"]
mod issue_misc17_batch;

#[path = "scenario/issue_misc1_batch.rs"]
mod issue_misc1_batch;

#[path = "scenario/issue_misc22_batch.rs"]
mod issue_misc22_batch;

#[path = "scenario/issue_misc35_batch.rs"]
mod issue_misc35_batch;

#[path = "scenario/issue_misc38_batch.rs"]
mod issue_misc38_batch;

#[path = "scenario/issue_misc41_batch.rs"]
mod issue_misc41_batch;

#[path = "scenario/issue_misc44_batch.rs"]
mod issue_misc44_batch;

#[path = "scenario/issue_misc4_batch.rs"]
mod issue_misc4_batch;

#[path = "scenario/issue_misc6_batch.rs"]
mod issue_misc6_batch;

#[path = "scenario/issue_removal_batch.rs"]
mod issue_removal_batch;

#[path = "scenario/izzet_chronarch_batch.rs"]
mod izzet_chronarch_batch;

#[path = "scenario/lockets_batch.rs"]
mod lockets_batch;

#[path = "scenario/luxior_runtime.rs"]
mod luxior_runtime;

#[path = "scenario/mana.rs"]
mod mana;

#[path = "scenario/mana_target_pump_batch.rs"]
mod mana_target_pump_batch;

#[path = "scenario/mass_shrink_batch.rs"]
mod mass_shrink_batch;

#[path = "scenario/multi_attacker_triggers.rs"]
mod multi_attacker_triggers;

#[path = "scenario/multi_face.rs"]
mod multi_face;

#[path = "scenario/multiplayer_milestone.rs"]
mod multiplayer_milestone;

#[path = "scenario/myr_damage_prerequisites.rs"]
mod myr_damage_prerequisites;

#[path = "scenario/name_counter_scopes.rs"]
mod name_counter_scopes;

#[path = "scenario/naturalize_lifegain_batch.rs"]
mod naturalize_lifegain_batch;

#[path = "scenario/opponent_targets.rs"]
mod opponent_targets;

#[path = "scenario/pinger_batch.rs"]
mod pinger_batch;

#[path = "scenario/pump_first_strike_batch.rs"]
mod pump_first_strike_batch;

#[path = "scenario/pump_self_cohort.rs"]
mod pump_self_cohort;

#[path = "scenario/q100_batch_b.rs"]
mod q100_batch_b;

#[path = "scenario/q101_batch_b.rs"]
mod q101_batch_b;

#[path = "scenario/q101_batch_c.rs"]
mod q101_batch_c;

#[path = "scenario/q104_batch_a.rs"]
mod q104_batch_a;

#[path = "scenario/q104_batch_b.rs"]
mod q104_batch_b;

#[path = "scenario/q109_batch_c.rs"]
mod q109_batch_c;

#[path = "scenario/q110_batch_b.rs"]
mod q110_batch_b;

#[path = "scenario/q112_batch_a.rs"]
mod q112_batch_a;

#[path = "scenario/q114_batch_a.rs"]
mod q114_batch_a;

#[path = "scenario/q115_batch_a.rs"]
mod q115_batch_a;

#[path = "scenario/q116_batch_a.rs"]
mod q116_batch_a;

#[path = "scenario/q119_batch_a.rs"]
mod q119_batch_a;

#[path = "scenario/q122_batch_a.rs"]
mod q122_batch_a;

#[path = "scenario/q127_batch_a.rs"]
mod q127_batch_a;

#[path = "scenario/q134_batch_a.rs"]
mod q134_batch_a;

#[path = "scenario/q136_batch_a.rs"]
mod q136_batch_a;

#[path = "scenario/q139_batch_a.rs"]
mod q139_batch_a;

#[path = "scenario/q144_batch_a.rs"]
mod q144_batch_a;

#[path = "scenario/q147_batch_a.rs"]
mod q147_batch_a;

#[path = "scenario/q149_batch_a.rs"]
mod q149_batch_a;

#[path = "scenario/q151_batch_c.rs"]
mod q151_batch_c;

#[path = "scenario/q152_batch_b.rs"]
mod q152_batch_b;

#[path = "scenario/q168_batch_a.rs"]
mod q168_batch_a;

#[path = "scenario/q171_batch_a.rs"]
mod q171_batch_a;

#[path = "scenario/q185_batch_a.rs"]
mod q185_batch_a;

#[path = "scenario/q188_batch_a.rs"]
mod q188_batch_a;

#[path = "scenario/q190_batch_a.rs"]
mod q190_batch_a;

#[path = "scenario/q191_batch_a.rs"]
mod q191_batch_a;

#[path = "scenario/q192_batch_a.rs"]
mod q192_batch_a;

#[path = "scenario/q196_batch_a.rs"]
mod q196_batch_a;

#[path = "scenario/q197_batch_a.rs"]
mod q197_batch_a;

#[path = "scenario/q198_batch_a.rs"]
mod q198_batch_a;

#[path = "scenario/q200_batch_a.rs"]
mod q200_batch_a;

#[path = "scenario/q203_batch_a.rs"]
mod q203_batch_a;

#[path = "scenario/q29_attack_may_tap_batch.rs"]
mod q29_attack_may_tap_batch;

#[path = "scenario/q29_search_top_lose_two_batch.rs"]
mod q29_search_top_lose_two_batch;

#[path = "scenario/q30_etb_naturalize_batch.rs"]
mod q30_etb_naturalize_batch;

#[path = "scenario/q30_free_sac_outlets_batch.rs"]
mod q30_free_sac_outlets_batch;

#[path = "scenario/q31_heroic_counters_batch.rs"]
mod q31_heroic_counters_batch;

#[path = "scenario/q31_turbulent_lands_batch.rs"]
mod q31_turbulent_lands_batch;

#[path = "scenario/q32_activated_lifegain_batch.rs"]
mod q32_activated_lifegain_batch;

#[path = "scenario/q32_crystal_cycle_batch.rs"]
mod q32_crystal_cycle_batch;

#[path = "scenario/q32_diamond_artifacts_batch.rs"]
mod q32_diamond_artifacts_batch;

#[path = "scenario/q33_upkeep_damage_batch.rs"]
mod q33_upkeep_damage_batch;

#[path = "scenario/q34_death_shrink_batch.rs"]
mod q34_death_shrink_batch;

#[path = "scenario/q34_power_evasion_batch.rs"]
mod q34_power_evasion_batch;

#[path = "scenario/q35_target_first_strike_batch.rs"]
mod q35_target_first_strike_batch;

#[path = "scenario/q35_two_target_pump_batch.rs"]
mod q35_two_target_pump_batch;

#[path = "scenario/q36_pump_fight_batch.rs"]
mod q36_pump_fight_batch;

#[path = "scenario/q37_panorama_lands_batch.rs"]
mod q37_panorama_lands_batch;

#[path = "scenario/q38_aura_pump_batch.rs"]
mod q38_aura_pump_batch;

#[path = "scenario/q39_destroy_gain_life_batch.rs"]
mod q39_destroy_gain_life_batch;

#[path = "scenario/q39_equipment_static_keyword_batch.rs"]
mod q39_equipment_static_keyword_batch;

#[path = "scenario/q39_land_etb_target_batch.rs"]
mod q39_land_etb_target_batch;

#[path = "scenario/q41_activated_batch.rs"]
mod q41_activated_batch;

#[path = "scenario/q41_tutor_batch.rs"]
mod q41_tutor_batch;

#[path = "scenario/q42_cycling_keyword_batch.rs"]
mod q42_cycling_keyword_batch;

#[path = "scenario/q43_activated_self_pump_batch.rs"]
mod q43_activated_self_pump_batch;

#[path = "scenario/q43_activated_target_pump_batch.rs"]
mod q43_activated_target_pump_batch;

#[path = "scenario/q43_convoke_pump_batch.rs"]
mod q43_convoke_pump_batch;

#[path = "scenario/q45_cohorts_batch.rs"]
mod q45_cohorts_batch;

#[path = "scenario/q46_cohorts_batch.rs"]
mod q46_cohorts_batch;

#[path = "scenario/q47_cohorts_batch.rs"]
mod q47_cohorts_batch;

#[path = "scenario/q48_cohorts_batch.rs"]
mod q48_cohorts_batch;

#[path = "scenario/q50_cohorts_batch.rs"]
mod q50_cohorts_batch;

#[path = "scenario/q55_batch_c.rs"]
mod q55_batch_c;

#[path = "scenario/q60_batch_a.rs"]
mod q60_batch_a;

#[path = "scenario/q75_proliferate_riders.rs"]
mod q75_proliferate_riders;

#[path = "scenario/q77_land_sac_life.rs"]
mod q77_land_sac_life;

#[path = "scenario/q78_team_untap.rs"]
mod q78_team_untap;

#[path = "scenario/q82_etb_food_riders.rs"]
mod q82_etb_food_riders;

#[path = "scenario/q82_etb_tap_riders.rs"]
mod q82_etb_tap_riders;

#[path = "scenario/q89_batch_a.rs"]
mod q89_batch_a;

#[path = "scenario/q94_batch_a.rs"]
mod q94_batch_a;

#[path = "scenario/q99_batch_b.rs"]
mod q99_batch_b;

#[path = "scenario/q99_batch_c.rs"]
mod q99_batch_c;

#[path = "scenario/quirion_explorer_batch.rs"]
mod quirion_explorer_batch;

#[path = "scenario/sac_creature_three_batch.rs"]
mod sac_creature_three_batch;

#[path = "scenario/self_pump_green_batch.rs"]
mod self_pump_green_batch;

#[path = "scenario/snow_tapped_dual_basic_batch.rs"]
mod snow_tapped_dual_basic_batch;

#[path = "scenario/tap_gain_life_batch.rs"]
mod tap_gain_life_batch;

#[path = "scenario/tap_ping_self_batch.rs"]
mod tap_ping_self_batch;

#[path = "scenario/tap_target_activated_batch.rs"]
mod tap_target_activated_batch;

#[path = "scenario/tap_target_mana_batch.rs"]
mod tap_target_mana_batch;

#[path = "scenario/tap_target_two_batch.rs"]
mod tap_target_two_batch;

#[path = "scenario/tend_the_sprigs.rs"]
mod tend_the_sprigs;

#[path = "scenario/timber_gorge_batch.rs"]
mod timber_gorge_batch;

#[path = "scenario/tokens.rs"]
mod tokens;

#[path = "scenario/triggers.rs"]
mod triggers;

#[path = "scenario/vanilla_gold_batch.rs"]
mod vanilla_gold_batch;

#[path = "scenario/vanilla_green_batch.rs"]
mod vanilla_green_batch;

#[path = "scenario/vronos_per_opponent.rs"]
mod vronos_per_opponent;

#[path = "scenario/warped_landscape_batch.rs"]
mod warped_landscape_batch;

#[path = "scenario/issue_405_sacrifice_or_discard.rs"]
mod issue_405_sacrifice_or_discard;

#[path = "scenario/issue_432_unchosen_modes.rs"]
mod issue_432_unchosen_modes;

#[path = "scenario/issue_436_exiled_card_targets.rs"]
mod issue_436_exiled_card_targets;

#[path = "scenario/issue_437_battlefield_departures.rs"]
mod issue_437_battlefield_departures;

#[path = "scenario/issue_438_changed_spell_copies.rs"]
mod issue_438_changed_spell_copies;
