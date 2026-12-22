//! Scripted command sequences (M2), split into themed submodules.
//!
//! `tests/scenario.rs` is the crate root of the `scenario` integration-test binary, so a bare
//! `mod foo;` would resolve to `tests/foo.rs` (which Cargo would then compile as its own test
//! binary). The `#[path]` attributes keep every submodule under `tests/scenario/` while
//! preserving a single `scenario` test binary.

#[path = "scenario/vronos_delayed_phasing.rs"]
mod vronos_delayed_phasing;

#[path = "scenario/vronos_animation.rs"]
mod vronos_animation;

#[path = "scenario/deck_coverage_as_foretold.rs"]
mod deck_coverage_as_foretold;

#[path = "scenario/ajani_revealed_top.rs"]
mod ajani_revealed_top;

#[path = "scenario/ajani_counter_allocation.rs"]
mod ajani_counter_allocation;

#[path = "scenario/deck_coverage_gemstone_caverns.rs"]
mod deck_coverage_gemstone_caverns;

#[path = "scenario/deck_coverage_tamiyo_field_researcher.rs"]
mod deck_coverage_tamiyo_field_researcher;

#[path = "scenario/deck_coverage_professor_onyx.rs"]
mod deck_coverage_professor_onyx;
#[path = "scenario/deck_coverage_vraska_betrayals_sting.rs"]
mod deck_coverage_vraska_betrayals_sting;

#[path = "scenario/deck_coverage_devotion_gods.rs"]
mod deck_coverage_devotion_gods;

#[path = "scenario/deck_coverage_doubling_season.rs"]
mod deck_coverage_doubling_season;

#[path = "scenario/deck_coverage_aligned_hedron_network.rs"]
mod deck_coverage_aligned_hedron_network;

#[path = "scenario/deck_coverage_lavabrink_floodgates.rs"]
mod deck_coverage_lavabrink_floodgates;

#[path = "scenario/deck_coverage_pyreswipe_hawk.rs"]
mod deck_coverage_pyreswipe_hawk;

#[path = "scenario/deck_coverage_thickest_in_the_thicket.rs"]
mod deck_coverage_thickest_in_the_thicket;

#[path = "scenario/deck_coverage_flux_abundance.rs"]
mod deck_coverage_flux_abundance;

#[path = "scenario/deck_coverage_daretti.rs"]
mod deck_coverage_daretti;

#[path = "scenario/deck_coverage_ashiok_dream_render.rs"]
mod deck_coverage_ashiok_dream_render;

#[path = "scenario/deck_coverage_ajani_steadfast.rs"]
mod deck_coverage_ajani_steadfast;

#[path = "scenario/deck_coverage_garruk_cursed_huntsman.rs"]
mod deck_coverage_garruk_cursed_huntsman;

#[path = "scenario/deck_coverage_carth_the_lion.rs"]
mod deck_coverage_carth_the_lion;

#[path = "scenario/deck_coverage_carth_the_lion_cost_edges.rs"]
mod deck_coverage_carth_the_lion_cost_edges;

#[path = "scenario/deck_coverage_jace_cunning_castaway.rs"]
mod deck_coverage_jace_cunning_castaway;

#[path = "scenario/deck_coverage_jace_unraveler_of_secrets.rs"]
mod deck_coverage_jace_unraveler_of_secrets;

#[path = "scenario/deck_coverage_ugin_spirit_dragon.rs"]
mod deck_coverage_ugin_spirit_dragon;

#[path = "scenario/deck_coverage_onakke_oathkeeper.rs"]
mod deck_coverage_onakke_oathkeeper;

#[path = "scenario/deck_coverage_oath_of_teferi.rs"]
mod deck_coverage_oath_of_teferi;

#[path = "scenario/deck_coverage_the_chain_veil.rs"]
mod deck_coverage_the_chain_veil;

#[path = "scenario/deck_coverage_memory_jar.rs"]
mod deck_coverage_memory_jar;

#[path = "scenario/deck_coverage_mycosynth_lattice.rs"]
mod deck_coverage_mycosynth_lattice;
#[path = "scenario/deck_coverage_mycosynth_lattice_mana.rs"]
mod deck_coverage_mycosynth_lattice_mana;

#[path = "scenario/deck_coverage_ichormoon_gauntlet.rs"]
mod deck_coverage_ichormoon_gauntlet;
#[path = "scenario/deck_coverage_magistrates_scepter.rs"]
mod deck_coverage_magistrates_scepter;
#[path = "scenario/deck_coverage_rings_of_brighthearth.rs"]
mod deck_coverage_rings_of_brighthearth;

#[path = "scenario/deck_coverage_combustible_gearhulk.rs"]
mod deck_coverage_combustible_gearhulk;

#[path = "scenario/deck_coverage_flameshadow_conjuring.rs"]
mod deck_coverage_flameshadow_conjuring;
#[path = "scenario/deck_coverage_mirrorworks.rs"]
mod deck_coverage_mirrorworks;
#[path = "scenario/deck_coverage_molten_echoes.rs"]
mod deck_coverage_molten_echoes;

#[path = "scenario/deck_coverage_natures_will.rs"]
mod deck_coverage_natures_will;

#[path = "scenario/deck_coverage_graveyard_return.rs"]
mod deck_coverage_graveyard_return;

#[path = "scenario/deck_coverage_portal_to_phyrexia.rs"]
mod deck_coverage_portal_to_phyrexia;

#[path = "scenario/deck_coverage_pupu_ufo.rs"]
mod deck_coverage_pupu_ufo;

#[path = "scenario/deck_coverage_hideaway_four.rs"]
mod deck_coverage_hideaway_four;
#[path = "scenario/deck_coverage_kodama_of_the_east_tree.rs"]
mod deck_coverage_kodama_of_the_east_tree;

#[path = "scenario/deck_coverage_urban_retreat.rs"]
mod deck_coverage_urban_retreat;

#[path = "scenario/deck_coverage_sword_of_war_and_peace.rs"]
mod deck_coverage_sword_of_war_and_peace;

#[path = "scenario/deck_coverage_alhammarrets_archive.rs"]
mod deck_coverage_alhammarrets_archive;
#[path = "scenario/deck_coverage_boompile.rs"]
mod deck_coverage_boompile;
#[path = "scenario/deck_coverage_coveted_jewel.rs"]
mod deck_coverage_coveted_jewel;
#[path = "scenario/deck_coverage_gratuitous_violence.rs"]
mod deck_coverage_gratuitous_violence;
#[path = "scenario/deck_coverage_linked_exile_choice.rs"]
mod deck_coverage_linked_exile_choice;
#[path = "scenario/deck_coverage_maze_of_ith.rs"]
mod deck_coverage_maze_of_ith;
#[path = "scenario/deck_coverage_mimic_vat.rs"]
mod deck_coverage_mimic_vat;

#[path = "scenario/deck_coverage_chimil.rs"]
mod deck_coverage_chimil;

#[path = "scenario/deck_coverage_case.rs"]
mod deck_coverage_case;

#[path = "scenario/deck_coverage_millennium_calendar.rs"]
mod deck_coverage_millennium_calendar;
#[path = "scenario/deck_coverage_mutational_advantage.rs"]
mod deck_coverage_mutational_advantage;
#[path = "scenario/deck_coverage_myr_battlesphere.rs"]
mod deck_coverage_myr_battlesphere;
#[path = "scenario/deck_coverage_standstill.rs"]
mod deck_coverage_standstill;
#[path = "scenario/deck_coverage_thassa_oracle.rs"]
mod deck_coverage_thassa_oracle;

#[path = "scenario/deck_coverage_audacious_reshapers.rs"]
mod deck_coverage_audacious_reshapers;
#[path = "scenario/deck_coverage_laezel.rs"]
mod deck_coverage_laezel;
#[path = "scenario/deck_coverage_liliana_vess.rs"]
mod deck_coverage_liliana_vess;

#[path = "scenario/deck_coverage_kaya_intangible_slayer.rs"]
mod deck_coverage_kaya_intangible_slayer;
#[path = "scenario/deck_coverage_liliana_dreadhorde_general.rs"]
mod deck_coverage_liliana_dreadhorde_general;
#[path = "scenario/deck_coverage_sorin_grim_nemesis.rs"]
mod deck_coverage_sorin_grim_nemesis;
#[path = "scenario/myr_damage_prerequisites.rs"]
mod myr_damage_prerequisites;
#[path = "scenario/myriad_search_prerequisites.rs"]
mod myriad_search_prerequisites;

#[path = "scenario/deploy_the_gatewatch.rs"]
mod deploy_the_gatewatch;

#[path = "scenario/chaos_warp.rs"]
mod chaos_warp;

#[path = "scenario/authoring_actions.rs"]
mod authoring_actions;

#[path = "scenario/replicating_ring_runtime.rs"]
mod replicating_ring_runtime;

#[path = "scenario/deck_coverage_chromatic_lantern.rs"]
mod deck_coverage_chromatic_lantern;
#[path = "scenario/deck_coverage_replicating_ring.rs"]
mod deck_coverage_replicating_ring;
#[path = "scenario/deck_coverage_scrap_mastery.rs"]
mod deck_coverage_scrap_mastery;

#[path = "scenario/deck_coverage_crawlspace.rs"]
mod deck_coverage_crawlspace;
#[path = "scenario/deck_coverage_phyrexian_metamorph.rs"]
mod deck_coverage_phyrexian_metamorph;
#[path = "scenario/deck_coverage_threefold_thunderhulk.rs"]
mod deck_coverage_threefold_thunderhulk;

#[path = "scenario/deck_coverage_entry_reveal.rs"]
mod deck_coverage_entry_reveal;

#[path = "scenario/deck_coverage_boseiju.rs"]
mod deck_coverage_boseiju;

#[path = "scenario/deck_coverage_pentad_prism.rs"]
mod deck_coverage_pentad_prism;

#[path = "scenario/deck_coverage_land_type_pair.rs"]
mod deck_coverage_land_type_pair;

#[path = "scenario/deck_coverage_zenith_chronicler.rs"]
mod deck_coverage_zenith_chronicler;

#[path = "scenario/deck_coverage_blue_suns_zenith.rs"]
mod deck_coverage_blue_suns_zenith;

#[path = "scenario/deck_coverage_propaganda.rs"]
mod deck_coverage_propaganda;

#[path = "scenario/deck_coverage_spine_of_ish_sah.rs"]
mod deck_coverage_spine_of_ish_sah;

#[path = "scenario/deck_coverage_unwinding_clock.rs"]
mod deck_coverage_unwinding_clock;

#[path = "scenario/deck_coverage_pentavus.rs"]
mod deck_coverage_pentavus;
#[path = "scenario/deck_coverage_titan.rs"]
mod deck_coverage_titan;

#[path = "scenario/deck_coverage_darksteel_forge.rs"]
mod deck_coverage_darksteel_forge;
#[path = "scenario/deck_coverage_psychosis_crawler.rs"]
mod deck_coverage_psychosis_crawler;

#[path = "scenario/deck_coverage_fanatic_of_rhonas.rs"]
mod deck_coverage_fanatic_of_rhonas;

#[path = "scenario/deck_coverage_skullclamp.rs"]
mod deck_coverage_skullclamp;

#[path = "scenario/deck_coverage_tolarian_winds.rs"]
mod deck_coverage_tolarian_winds;
#[path = "scenario/deck_coverage_trading_post.rs"]
mod deck_coverage_trading_post;

#[path = "scenario/deck_coverage_trailtracker_scout.rs"]
mod deck_coverage_trailtracker_scout;

#[path = "scenario/deck_coverage_raging_ravine.rs"]
mod deck_coverage_raging_ravine;

#[path = "scenario/deck_coverage_kenriths_transformation.rs"]
mod deck_coverage_kenriths_transformation;

#[path = "scenario/deck_coverage_staff_of_compleation.rs"]
mod deck_coverage_staff_of_compleation;

#[path = "scenario/deck_coverage_beacon_chandra.rs"]
mod deck_coverage_beacon_chandra;

#[path = "scenario/deck_coverage_teferi_temporal_pilgrim.rs"]
mod deck_coverage_teferi_temporal_pilgrim;

#[path = "scenario/deck_coverage_teferi_temporal_archmage.rs"]
mod deck_coverage_teferi_temporal_archmage;

#[path = "scenario/deck_coverage_teferi_temporal_archmage_commander.rs"]
mod deck_coverage_teferi_temporal_archmage_commander;

#[path = "scenario/deck_coverage_teferi_temporal_archmage_minus_ten.rs"]
mod deck_coverage_teferi_temporal_archmage_minus_ten;

#[path = "scenario/deck_coverage_ripples_of_potential.rs"]
mod deck_coverage_ripples_of_potential;
#[path = "scenario/deck_coverage_teferi_master_of_time.rs"]
mod deck_coverage_teferi_master_of_time;

#[path = "scenario/deck_coverage_teferi_temporal_archmage_minus_one.rs"]
mod deck_coverage_teferi_temporal_archmage_minus_one;

#[path = "scenario/deck_coverage_vorinclex_monstrous_raider.rs"]
mod deck_coverage_vorinclex_monstrous_raider;

#[path = "scenario/deck_coverage_wizard_class.rs"]
mod deck_coverage_wizard_class;

#[path = "scenario/deck_coverage_innkeepers_talent.rs"]
mod deck_coverage_innkeepers_talent;

#[path = "scenario/deck_coverage_aetheric_amplifier.rs"]
mod deck_coverage_aetheric_amplifier;

#[path = "scenario/deck_coverage_minds_aglow.rs"]
mod deck_coverage_minds_aglow;

#[path = "scenario/deck_coverage_garruks_uprising.rs"]
mod deck_coverage_garruks_uprising;

#[path = "scenario/deck_coverage_basic_mana.rs"]
mod deck_coverage_basic_mana;

#[path = "scenario/semantic_fixtures.rs"]
mod semantic_fixtures;

#[path = "scenario/deck_coverage_fruition_tower.rs"]
mod deck_coverage_fruition_tower;

#[cfg(feature = "authoring")]
#[path = "scenario/authoring_drafts.rs"]
mod authoring_drafts;

#[path = "scenario/anti_venom.rs"]
mod anti_venom;

#[path = "scenario/issue_231_spell_filters.rs"]
mod issue_231_spell_filters;
#[path = "scenario/issue_236_hydro_man.rs"]
mod issue_236_hydro_man;
#[path = "scenario/issue_238_ral_crackling_wit.rs"]
mod issue_238_ral_crackling_wit;
#[path = "scenario/issue_242_heated_argument.rs"]
mod issue_242_heated_argument;
#[path = "scenario/issue_243_evils_thrall.rs"]
mod issue_243_evils_thrall;
#[path = "scenario/issue_248_prowess.rs"]
mod issue_248_prowess;
#[path = "scenario/issue_249_generated_cycling.rs"]
mod issue_249_generated_cycling;
#[path = "scenario/issue_250_etb_explore.rs"]
mod issue_250_etb_explore;
#[path = "scenario/issue_251_generated_naturalize.rs"]
mod issue_251_generated_naturalize;
#[path = "scenario/issue_252_generated_recipe_batch.rs"]
mod issue_252_generated_recipe_batch;
#[path = "scenario/issue_253_generated_lands.rs"]
mod issue_253_generated_lands;
#[path = "scenario/issue_254_generated_utility_lands.rs"]
mod issue_254_generated_utility_lands;
#[path = "scenario/issue_257_generated_recipe_batch.rs"]
mod issue_257_generated_recipe_batch;
#[path = "scenario/issue_258_generated_conditional_lands.rs"]
mod issue_258_generated_conditional_lands;

#[path = "scenario/activation_restrictions.rs"]
mod activation_restrictions;
#[path = "scenario/additional_spell_costs.rs"]
mod additional_spell_costs;
#[path = "scenario/attacking_scopes.rs"]
mod attacking_scopes;
#[path = "scenario/auras.rs"]
mod auras;
#[path = "scenario/block_event_triggers.rs"]
mod block_event_triggers;
#[path = "scenario/blocking_restrictions.rs"]
mod blocking_restrictions;
#[path = "scenario/board_state_trigger_conditions.rs"]
mod board_state_trigger_conditions;
#[path = "scenario/casting_and_lands.rs"]
mod casting_and_lands;
#[path = "scenario/combat.rs"]
mod combat;
#[path = "scenario/combat_keywords.rs"]
mod combat_keywords;
#[path = "scenario/composite_activated_costs.rs"]
mod composite_activated_costs;
#[path = "scenario/conditional_characteristics.rs"]
mod conditional_characteristics;
#[path = "scenario/graveyard_functioning_triggers.rs"]
mod graveyard_functioning_triggers;
#[path = "scenario/issue_319_saddle.rs"]
mod issue_319_saddle;
#[path = "scenario/issue_331_must_be_blocked.rs"]
mod issue_331_must_be_blocked;
#[path = "scenario/issue_349_red_herring.rs"]
mod issue_349_red_herring;
#[path = "scenario/issue_562_saddle_record.rs"]
mod issue_562_saddle_record;

#[path = "scenario/conditional_spell_costs.rs"]
mod conditional_spell_costs;
#[path = "scenario/control.rs"]
mod control;
#[path = "scenario/copy_effects.rs"]
mod copy_effects;
#[path = "scenario/deck_coverage_bello.rs"]
mod deck_coverage_bello;

#[path = "scenario/deck_coverage_wildsear.rs"]
mod deck_coverage_wildsear;

#[path = "scenario/deck_coverage_cursed_mirror.rs"]
mod deck_coverage_cursed_mirror;
#[path = "scenario/deck_coverage_guardian_project.rs"]
mod deck_coverage_guardian_project;

#[path = "scenario/counters_and_pump.rs"]
mod counters_and_pump;
#[path = "scenario/current_standard_coverage_2026_09_10.rs"]
mod current_standard_coverage_2026_09_10;
#[path = "scenario/custom_resolution.rs"]
mod custom_resolution;

#[path = "scenario/damage_prevention.rs"]
mod damage_prevention;
#[path = "scenario/deck_coverage_ancient_grudge.rs"]
mod deck_coverage_ancient_grudge;
#[path = "scenario/deck_coverage_anvil.rs"]
mod deck_coverage_anvil;
#[path = "scenario/deck_coverage_astral_cornucopia.rs"]
mod deck_coverage_astral_cornucopia;
#[path = "scenario/deck_coverage_austere_decimate.rs"]
mod deck_coverage_austere_decimate;
#[path = "scenario/deck_coverage_battlelands.rs"]
mod deck_coverage_battlelands;
#[path = "scenario/deck_coverage_beast_within.rs"]
mod deck_coverage_beast_within;
#[path = "scenario/deck_coverage_berserkers_onslaught.rs"]
mod deck_coverage_berserkers_onslaught;
#[path = "scenario/deck_coverage_brokers_ascendancy.rs"]
mod deck_coverage_brokers_ascendancy;
#[path = "scenario/deck_coverage_buried_ruin.rs"]
mod deck_coverage_buried_ruin;
#[path = "scenario/deck_coverage_checklands.rs"]
mod deck_coverage_checklands;
#[path = "scenario/deck_coverage_chromatic_star.rs"]
mod deck_coverage_chromatic_star;
#[path = "scenario/deck_coverage_clock_of_omens.rs"]
mod deck_coverage_clock_of_omens;
#[path = "scenario/deck_coverage_codex_shredder.rs"]
mod deck_coverage_codex_shredder;
#[path = "scenario/deck_coverage_commander_mana.rs"]
mod deck_coverage_commander_mana;
#[path = "scenario/deck_coverage_copperline_prismatic.rs"]
mod deck_coverage_copperline_prismatic;
#[path = "scenario/deck_coverage_creature_board_wipes.rs"]
mod deck_coverage_creature_board_wipes;
#[path = "scenario/deck_coverage_cultivate.rs"]
mod deck_coverage_cultivate;
#[path = "scenario/deck_coverage_cycling_taplands.rs"]
mod deck_coverage_cycling_taplands;
#[path = "scenario/deck_coverage_darksteel_plate.rs"]
mod deck_coverage_darksteel_plate;
#[path = "scenario/deck_coverage_devoid.rs"]
mod deck_coverage_devoid;
#[path = "scenario/deck_coverage_duplicant.rs"]
mod deck_coverage_duplicant;
#[path = "scenario/deck_coverage_everflowing_chalice.rs"]
mod deck_coverage_everflowing_chalice;
#[path = "scenario/deck_coverage_exotic_orchard.rs"]
mod deck_coverage_exotic_orchard;
#[path = "scenario/deck_coverage_fire_lit_thicket.rs"]
mod deck_coverage_fire_lit_thicket;
#[path = "scenario/deck_coverage_garruks_packleader.rs"]
mod deck_coverage_garruks_packleader;
#[path = "scenario/deck_coverage_goblin_engineer.rs"]
mod deck_coverage_goblin_engineer;
#[path = "scenario/deck_coverage_goblin_welder.rs"]
mod deck_coverage_goblin_welder;
#[path = "scenario/deck_coverage_gruul_war_chant.rs"]
mod deck_coverage_gruul_war_chant;
#[path = "scenario/deck_coverage_hand_size_mana.rs"]
mod deck_coverage_hand_size_mana;
#[path = "scenario/deck_coverage_ichor_wellspring.rs"]
mod deck_coverage_ichor_wellspring;
#[path = "scenario/deck_coverage_khalni_ambush.rs"]
mod deck_coverage_khalni_ambush;
#[path = "scenario/deck_coverage_krark_clan_ironworks.rs"]
mod deck_coverage_krark_clan_ironworks;
#[path = "scenario/deck_coverage_liquimetal_torque.rs"]
mod deck_coverage_liquimetal_torque;
#[path = "scenario/deck_coverage_looting.rs"]
mod deck_coverage_looting;
#[path = "scenario/deck_coverage_lotus_petal.rs"]
mod deck_coverage_lotus_petal;
#[path = "scenario/deck_coverage_luxior.rs"]
mod deck_coverage_luxior;
#[path = "scenario/deck_coverage_mana_reflection.rs"]
mod deck_coverage_mana_reflection;
#[path = "scenario/deck_coverage_manifold_key.rs"]
mod deck_coverage_manifold_key;
#[path = "scenario/deck_coverage_maximum_hand_size.rs"]
mod deck_coverage_maximum_hand_size;
#[path = "scenario/deck_coverage_mh3_mdfcs.rs"]
mod deck_coverage_mh3_mdfcs;
#[path = "scenario/deck_coverage_mind_stone.rs"]
mod deck_coverage_mind_stone;
#[path = "scenario/deck_coverage_mithril_coat.rs"]
mod deck_coverage_mithril_coat;
#[path = "scenario/deck_coverage_mossfire_valley.rs"]
mod deck_coverage_mossfire_valley;
#[path = "scenario/deck_coverage_myr_retriever.rs"]
mod deck_coverage_myr_retriever;
#[path = "scenario/deck_coverage_nevinyrrals_disk.rs"]
mod deck_coverage_nevinyrrals_disk;
#[path = "scenario/deck_coverage_ohran_frostfang.rs"]
mod deck_coverage_ohran_frostfang;
#[path = "scenario/deck_coverage_ominous_seas.rs"]
mod deck_coverage_ominous_seas;
#[path = "scenario/deck_coverage_opponent_draw.rs"]
mod deck_coverage_opponent_draw;
#[path = "scenario/deck_coverage_pongify.rs"]
mod deck_coverage_pongify;
#[path = "scenario/deck_coverage_prized_statue.rs"]
mod deck_coverage_prized_statue;
#[path = "scenario/deck_coverage_proft_eidetic_memory.rs"]
mod deck_coverage_proft_eidetic_memory;
#[path = "scenario/deck_coverage_prosperity.rs"]
mod deck_coverage_prosperity;
#[path = "scenario/deck_coverage_quicksmith_genius.rs"]
mod deck_coverage_quicksmith_genius;
#[path = "scenario/deck_coverage_sacrifice_artifacts.rs"]
mod deck_coverage_sacrifice_artifacts;
#[path = "scenario/deck_coverage_sakura_tribe_elder.rs"]
mod deck_coverage_sakura_tribe_elder;
#[path = "scenario/deck_coverage_scavenger_grounds.rs"]
mod deck_coverage_scavenger_grounds;
#[path = "scenario/deck_coverage_search_lands.rs"]
mod deck_coverage_search_lands;
#[path = "scenario/deck_coverage_skarrg.rs"]
mod deck_coverage_skarrg;
#[path = "scenario/deck_coverage_sol_ring.rs"]
mod deck_coverage_sol_ring;
#[path = "scenario/deck_coverage_solemn_simulacrum.rs"]
mod deck_coverage_solemn_simulacrum;
#[path = "scenario/deck_coverage_stump_stomp.rs"]
mod deck_coverage_stump_stomp;
#[path = "scenario/deck_coverage_swan_song.rs"]
mod deck_coverage_swan_song;
#[path = "scenario/deck_coverage_thran_dynamo.rs"]
mod deck_coverage_thran_dynamo;
#[path = "scenario/deck_coverage_tri_lands.rs"]
mod deck_coverage_tri_lands;
#[path = "scenario/deck_coverage_urzas_cave.rs"]
mod deck_coverage_urzas_cave;
#[path = "scenario/deck_coverage_vision_skeins_mikokoro.rs"]
mod deck_coverage_vision_skeins_mikokoro;
#[path = "scenario/deck_coverage_vivid_grove.rs"]
mod deck_coverage_vivid_grove;
#[path = "scenario/deck_coverage_voltaic_key.rs"]
mod deck_coverage_voltaic_key;
#[path = "scenario/deck_coverage_waterlogged_grove.rs"]
mod deck_coverage_waterlogged_grove;
#[path = "scenario/deck_coverage_words_of_wisdom.rs"]
mod deck_coverage_words_of_wisdom;
#[path = "scenario/deck_coverage_zurs_weirding.rs"]
mod deck_coverage_zurs_weirding;
#[path = "scenario/dev_commands.rs"]
mod dev_commands;
#[path = "scenario/divert_payment_outcomes.rs"]
mod divert_payment_outcomes;
#[path = "scenario/dynamic_amounts.rs"]
mod dynamic_amounts;
#[path = "scenario/end_step_triggers.rs"]
mod end_step_triggers;
#[path = "scenario/entering_trigger_suppression.rs"]
mod entering_trigger_suppression;
#[path = "scenario/enters_tapped.rs"]
mod enters_tapped;
#[path = "scenario/enters_with_counters.rs"]
mod enters_with_counters;
#[cfg(feature = "authoring")]
#[path = "scenario/entry_copy_auras.rs"]
mod entry_copy_auras;
#[path = "scenario/equipment.rs"]
mod equipment;
#[path = "scenario/equipment_receipt_program.rs"]
mod equipment_receipt_program;
#[path = "scenario/font_of_mythos.rs"]
mod font_of_mythos;
#[path = "scenario/generator_servant.rs"]
mod generator_servant;
#[path = "scenario/hand_size_cohort_runtime.rs"]
mod hand_size_cohort_runtime;
#[path = "scenario/hand_size_upkeep_cohort.rs"]
mod hand_size_upkeep_cohort;
#[path = "scenario/helpers.rs"]
mod helpers;
#[path = "scenario/issue_100_omen.rs"]
mod issue_100_omen;
#[path = "scenario/issue_101_zone_abilities.rs"]
mod issue_101_zone_abilities;
#[path = "scenario/issue_102_activation_limits.rs"]
mod issue_102_activation_limits;
#[path = "scenario/issue_103_ward.rs"]
mod issue_103_ward;
#[path = "scenario/issue_104_optional_cast_costs.rs"]
mod issue_104_optional_cast_costs;
#[path = "scenario/issue_105_harmonize.rs"]
mod issue_105_harmonize;
#[path = "scenario/issue_106_mobilize.rs"]
mod issue_106_mobilize;
#[path = "scenario/issue_107_graveyard_actions.rs"]
mod issue_107_graveyard_actions;
#[path = "scenario/issue_108_graveyard_aggregates.rs"]
mod issue_108_graveyard_aggregates;
#[path = "scenario/issue_109_temporary_exile.rs"]
mod issue_109_temporary_exile;
#[path = "scenario/issue_110_library_search.rs"]
mod issue_110_library_search;
#[path = "scenario/issue_111_turn_history.rs"]
mod issue_111_turn_history;
#[path = "scenario/issue_112_spell_cost_reductions.rs"]
mod issue_112_spell_cost_reductions;
#[path = "scenario/issue_113_characteristic_setting.rs"]
mod issue_113_characteristic_setting;
#[path = "scenario/issue_114_disjunctive_filters.rs"]
mod issue_114_disjunctive_filters;
#[path = "scenario/issue_115_attachment_observers.rs"]
mod issue_115_attachment_observers;
#[path = "scenario/issue_116_condition_branches.rs"]
mod issue_116_condition_branches;
#[path = "scenario/issue_117_fight.rs"]
mod issue_117_fight;
#[path = "scenario/issue_119_self_combat_restrictions.rs"]
mod issue_119_self_combat_restrictions;
#[path = "scenario/issue_121_player_set_zone_effects.rs"]
mod issue_121_player_set_zone_effects;
#[path = "scenario/issue_122_result_cohorts.rs"]
mod issue_122_result_cohorts;
#[path = "scenario/issue_123_exile_play.rs"]
mod issue_123_exile_play;
#[path = "scenario/issue_125_death_replacement.rs"]
mod issue_125_death_replacement;
#[path = "scenario/issue_126_opponent_hand_exile.rs"]
mod issue_126_opponent_hand_exile;
#[path = "scenario/issue_127_trigger_event_filters.rs"]
mod issue_127_trigger_event_filters;
#[path = "scenario/issue_128_phase_triggers.rs"]
mod issue_128_phase_triggers;
#[path = "scenario/issue_130_calibration_creatures.rs"]
mod issue_130_calibration_creatures;
#[path = "scenario/issue_139_pending_trigger_publication.rs"]
mod issue_139_pending_trigger_publication;
#[path = "scenario/issue_142_endure.rs"]
mod issue_142_endure;
#[path = "scenario/issue_144_selectable_tap_payments.rs"]
mod issue_144_selectable_tap_payments;
#[path = "scenario/issue_145_convoke.rs"]
mod issue_145_convoke;
#[path = "scenario/issue_147_station.rs"]
mod issue_147_station;
#[path = "scenario/issue_148_warp_void.rs"]
mod issue_148_warp_void;
#[path = "scenario/issue_149_airbend.rs"]
mod issue_149_airbend;
#[path = "scenario/issue_151_firebending.rs"]
mod issue_151_firebending;
#[path = "scenario/issue_152_exhaust.rs"]
mod issue_152_exhaust;
#[path = "scenario/issue_153_blight.rs"]
mod issue_153_blight;
#[path = "scenario/issue_154_changeling.rs"]
mod issue_154_changeling;
#[path = "scenario/issue_155_attachment_actions.rs"]
mod issue_155_attachment_actions;
#[path = "scenario/issue_156_event_observers.rs"]
mod issue_156_event_observers;
#[path = "scenario/issue_158_predicates.rs"]
mod issue_158_predicates;
#[path = "scenario/issue_159_resolution_results.rs"]
mod issue_159_resolution_results;
#[path = "scenario/issue_160_blocker_constraints.rs"]
mod issue_160_blocker_constraints;
#[path = "scenario/issue_161_turn_boundaries.rs"]
mod issue_161_turn_boundaries;
#[path = "scenario/issue_162_tapped_tokens.rs"]
mod issue_162_tapped_tokens;
#[path = "scenario/issue_163_calibration_cards.rs"]
mod issue_163_calibration_cards;
#[path = "scenario/issue_169_actor_aware_taps.rs"]
mod issue_169_actor_aware_taps;
#[path = "scenario/issue_177_multi_option_cast_costs.rs"]
mod issue_177_multi_option_cast_costs;
#[path = "scenario/issue_178_aggregate_object_payments.rs"]
mod issue_178_aggregate_object_payments;
#[path = "scenario/issue_179_sneak.rs"]
mod issue_179_sneak;
#[path = "scenario/issue_180_preparation.rs"]
mod issue_180_preparation;
#[path = "scenario/issue_181_spell_mana_spent.rs"]
mod issue_181_spell_mana_spent;
#[path = "scenario/issue_182_teamwork.rs"]
mod issue_182_teamwork;
#[path = "scenario/issue_183_power_up.rs"]
mod issue_183_power_up;
#[path = "scenario/issue_184_storied.rs"]
mod issue_184_storied;
#[path = "scenario/issue_185_sagas.rs"]
mod issue_185_sagas;
#[path = "scenario/issue_186_amass.rs"]
mod issue_186_amass;
#[path = "scenario/issue_187_base_pt.rs"]
mod issue_187_base_pt;
#[path = "scenario/issue_188_chosen_equipment_attachment.rs"]
mod issue_188_chosen_equipment_attachment;
#[path = "scenario/issue_189_disappear.rs"]
mod issue_189_disappear;
#[path = "scenario/issue_190_restricted_mana_any_ability.rs"]
mod issue_190_restricted_mana_any_ability;
#[path = "scenario/issue_191_repartee.rs"]
mod issue_191_repartee;
#[path = "scenario/issue_192_calibration_cards.rs"]
mod issue_192_calibration_cards;
#[path = "scenario/issue_193_selected_counter_removal.rs"]
mod issue_193_selected_counter_removal;
#[path = "scenario/issue_194_dynamic_scope_combat_restrictions.rs"]
mod issue_194_dynamic_scope_combat_restrictions;
#[path = "scenario/issue_197_discard.rs"]
mod issue_197_discard;
#[path = "scenario/issue_199_alternative_additional_costs.rs"]
mod issue_199_alternative_additional_costs;
#[path = "scenario/issue_200_enduring_curiosity.rs"]
mod issue_200_enduring_curiosity;
#[path = "scenario/issue_201_multi_object_library.rs"]
mod issue_201_multi_object_library;
#[path = "scenario/issue_202_hidden_lair.rs"]
mod issue_202_hidden_lair;
#[path = "scenario/issue_203_kaito.rs"]
mod issue_203_kaito;
#[path = "scenario/issue_204_land_animation.rs"]
mod issue_204_land_animation;
#[path = "scenario/issue_205_stack_spell_filters.rs"]
mod issue_205_stack_spell_filters;
#[path = "scenario/issue_206_explore.rs"]
mod issue_206_explore;
#[path = "scenario/issue_207_stack_abilities.rs"]
mod issue_207_stack_abilities;
#[path = "scenario/issue_208_library_search.rs"]
mod issue_208_library_search;
#[path = "scenario/issue_209_entry_life_payment.rs"]
mod issue_209_entry_life_payment;
#[path = "scenario/issue_210_demolition_field.rs"]
mod issue_210_demolition_field;
#[path = "scenario/issue_211_reflexive_counter_placement.rs"]
mod issue_211_reflexive_counter_placement;
#[path = "scenario/issue_212_passages.rs"]
mod issue_212_passages;
#[path = "scenario/issue_213_esper_origins.rs"]
mod issue_213_esper_origins;
#[path = "scenario/issue_214_graveyard_land_play.rs"]
mod issue_214_graveyard_land_play;
#[path = "scenario/issue_215_crew.rs"]
mod issue_215_crew;
#[path = "scenario/issue_216_attachment_scoped_blocking_restrictions.rs"]
mod issue_216_attachment_scoped_blocking_restrictions;
#[path = "scenario/issue_217_target_power_scale.rs"]
mod issue_217_target_power_scale;
#[path = "scenario/issue_218_battlefield_exile_cost.rs"]
mod issue_218_battlefield_exile_cost;
#[path = "scenario/issue_219_surrak.rs"]
mod issue_219_surrak;
#[path = "scenario/issue_233_multiversal_passage.rs"]
mod issue_233_multiversal_passage;
#[path = "scenario/issue_234_ghost_vacuum.rs"]
mod issue_234_ghost_vacuum;
#[path = "scenario/issue_235_soul_guide_lantern.rs"]
mod issue_235_soul_guide_lantern;
#[path = "scenario/issue_237_token_copies.rs"]
mod issue_237_token_copies;
#[path = "scenario/issue_255_generated_lands.rs"]
mod issue_255_generated_lands;
#[path = "scenario/issue_256_generated_triggers.rs"]
mod issue_256_generated_triggers;
#[path = "scenario/issue_259_generated_creature_etbs.rs"]
mod issue_259_generated_creature_etbs;
#[path = "scenario/issue_260_generated_creature_triggers.rs"]
mod issue_260_generated_creature_triggers;
#[path = "scenario/issue_261_generated_attachments.rs"]
mod issue_261_generated_attachments;
#[path = "scenario/issue_262_generated_combat_tricks.rs"]
mod issue_262_generated_combat_tricks;
#[path = "scenario/issue_263_generated_creature_triggers.rs"]
mod issue_263_generated_creature_triggers;
#[path = "scenario/issue_264_generated_activated_abilities.rs"]
mod issue_264_generated_activated_abilities;
#[path = "scenario/issue_265_generated_modal_spells.rs"]
mod issue_265_generated_modal_spells;
#[path = "scenario/issue_266_generated_permanent_triggers.rs"]
mod issue_266_generated_permanent_triggers;
#[path = "scenario/issue_267_generated_static_templates.rs"]
mod issue_267_generated_static_templates;
#[path = "scenario/issue_269_generated_modal_spells.rs"]
mod issue_269_generated_modal_spells;
#[path = "scenario/issue_270_generated_utility_permanents.rs"]
mod issue_270_generated_utility_permanents;
#[path = "scenario/issue_277_affinity_artifacts.rs"]
mod issue_277_affinity_artifacts;
#[path = "scenario/issue_278_raid_etb_draw.rs"]
mod issue_278_raid_etb_draw;
#[path = "scenario/issue_279_landfall_damage.rs"]
mod issue_279_landfall_damage;
#[path = "scenario/issue_280_increment.rs"]
mod issue_280_increment;
#[path = "scenario/issue_281_generated_etb_recursion.rs"]
mod issue_281_generated_etb_recursion;
#[path = "scenario/issue_282_self_tap_loot.rs"]
mod issue_282_self_tap_loot;
#[path = "scenario/issue_283_generated_graveyard_to_library_bottom.rs"]
mod issue_283_generated_graveyard_to_library_bottom;
#[path = "scenario/issue_284_generated_optional_basic_land_to_top.rs"]
mod issue_284_generated_optional_basic_land_to_top;
#[path = "scenario/issue_485_run_away_together.rs"]
mod issue_485_run_away_together;
#[path = "scenario/issue_507_replicating_ring_program.rs"]
mod issue_507_replicating_ring_program;
#[path = "scenario/issue_515_combat_roles.rs"]
mod issue_515_combat_roles;
#[path = "scenario/issue_518_becomes_blocked_pump.rs"]
mod issue_518_becomes_blocked_pump;
#[path = "scenario/issue_522_granted_regenerate_auras.rs"]
mod issue_522_granted_regenerate_auras;
#[path = "scenario/issue_523_regenerate_spell.rs"]
mod issue_523_regenerate_spell;
#[path = "scenario/issue_524_color_graveyard.rs"]
mod issue_524_color_graveyard;
#[path = "scenario/issue_529_counter_drain.rs"]
mod issue_529_counter_drain;
#[path = "scenario/issue_530_blocking_pump.rs"]
mod issue_530_blocking_pump;
#[path = "scenario/issue_531_oracle_fragments.rs"]
mod issue_531_oracle_fragments;
#[path = "scenario/issue_545_union_cohort.rs"]
mod issue_545_union_cohort;
#[path = "scenario/luxior_runtime.rs"]
mod luxior_runtime;

#[path = "scenario/issue_285_generated_attack_pump_indestructible.rs"]
mod issue_285_generated_attack_pump_indestructible;
#[path = "scenario/issue_286_generated_equipment_defending_tap.rs"]
mod issue_286_generated_equipment_defending_tap;
#[path = "scenario/issue_288_generated_opponent_hand_exile.rs"]
mod issue_288_generated_opponent_hand_exile;
#[path = "scenario/issue_289_discard_batch.rs"]
mod issue_289_discard_batch;
#[path = "scenario/issue_290_generated_library_partition.rs"]
mod issue_290_generated_library_partition;
#[path = "scenario/issue_291_generated_mutagen.rs"]
mod issue_291_generated_mutagen;
#[path = "scenario/issue_297_city_pigeon.rs"]
mod issue_297_city_pigeon;
#[path = "scenario/issue_298_generated_aura_etb_keywords.rs"]
mod issue_298_generated_aura_etb_keywords;
#[path = "scenario/issue_299_generated_mercenary.rs"]
mod issue_299_generated_mercenary;
#[path = "scenario/issue_300_generated_land_sacrifice_draw.rs"]
mod issue_300_generated_land_sacrifice_draw;
#[path = "scenario/issue_341_static_spell_cost_filters.rs"]
mod issue_341_static_spell_cost_filters;
#[path = "scenario/issue_357_counter_placement_replacements.rs"]
mod issue_357_counter_placement_replacements;
#[path = "scenario/issue_367_wicks_patrol.rs"]
mod issue_367_wicks_patrol;
#[path = "scenario/issue_384_terror_tide.rs"]
mod issue_384_terror_tide;
#[path = "scenario/issue_408_winter_misanthropic_guide.rs"]
mod issue_408_winter_misanthropic_guide;
#[path = "scenario/issue_478_targeted_spell_controller.rs"]
mod issue_478_targeted_spell_controller;
#[path = "scenario/issue_479_land_comparison.rs"]
mod issue_479_land_comparison;
#[path = "scenario/issue_480_tainted_treats.rs"]
mod issue_480_tainted_treats;
#[path = "scenario/issue_481_conditional_library_choices.rs"]
mod issue_481_conditional_library_choices;
#[path = "scenario/issue_483_feed_the_swarm.rs"]
mod issue_483_feed_the_swarm;
#[path = "scenario/issue_487_red_guardian.rs"]
mod issue_487_red_guardian;
#[path = "scenario/issue_490_beza_comparison.rs"]
mod issue_490_beza_comparison;
#[path = "scenario/issue_494_damage_mana.rs"]
mod issue_494_damage_mana;
#[path = "scenario/issue_499_storage_counter_lands.rs"]
mod issue_499_storage_counter_lands;
#[path = "scenario/issue_546_carrion_grub.rs"]
mod issue_546_carrion_grub;
#[path = "scenario/issue_57_targeting_costs.rs"]
mod issue_57_targeting_costs;
#[path = "scenario/issue_59_resolution_choices.rs"]
mod issue_59_resolution_choices;
#[path = "scenario/issue_63_attachment_event_triggers.rs"]
mod issue_63_attachment_event_triggers;
#[path = "scenario/issue_64_granted_delayed_triggers.rs"]
mod issue_64_granted_delayed_triggers;
#[path = "scenario/issue_65_granted_activated_abilities.rs"]
mod issue_65_granted_activated_abilities;
#[path = "scenario/issue_71_filters.rs"]
mod issue_71_filters;
#[path = "scenario/issue_72_planeswalkers_battles.rs"]
mod issue_72_planeswalkers_battles;
#[path = "scenario/issue_73_grouped_targets.rs"]
mod issue_73_grouped_targets;
#[path = "scenario/issue_80_protection.rs"]
mod issue_80_protection;
#[path = "scenario/issue_82_attached_untap.rs"]
mod issue_82_attached_untap;
#[path = "scenario/issue_83_destroy_attached.rs"]
mod issue_83_destroy_attached;
#[path = "scenario/issue_85_creature_damage.rs"]
mod issue_85_creature_damage;
#[path = "scenario/issue_86_related_player_recipients.rs"]
mod issue_86_related_player_recipients;
#[path = "scenario/issue_89_battlefield_to_library.rs"]
mod issue_89_battlefield_to_library;
#[path = "scenario/issue_90_evolving_wilds.rs"]
mod issue_90_evolving_wilds;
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
#[path = "scenario/legend_rule.rs"]
mod legend_rule;
#[path = "scenario/mana.rs"]
mod mana;
#[path = "scenario/maximum_hand_size_twenty.rs"]
mod maximum_hand_size_twenty;
#[path = "scenario/mill_results.rs"]
mod mill_results;
#[path = "scenario/modal_spells.rs"]
mod modal_spells;
#[path = "scenario/multi_attacker_triggers.rs"]
mod multi_attacker_triggers;
#[path = "scenario/multi_face.rs"]
mod multi_face;
#[path = "scenario/multiplayer_milestone.rs"]
mod multiplayer_milestone;
#[path = "scenario/name_counter_scopes.rs"]
mod name_counter_scopes;
#[path = "scenario/opening.rs"]
mod opening;
#[path = "scenario/opponent_life_loss.rs"]
mod opponent_life_loss;
#[path = "scenario/opponent_targets.rs"]
mod opponent_targets;
#[path = "scenario/performance.rs"]
mod performance;
#[path = "scenario/priority_and_turns.rs"]
mod priority_and_turns;
#[path = "scenario/priority_automation.rs"]
mod priority_automation;
#[path = "scenario/regenerate.rs"]
mod regenerate;
#[path = "scenario/resultless_battlefield_search.rs"]
mod resultless_battlefield_search;
#[path = "scenario/scry.rs"]
mod scry;
#[path = "scenario/skip_next_untap.rs"]
mod skip_next_untap;
#[path = "scenario/source_excluding_targets.rs"]
mod source_excluding_targets;
#[path = "scenario/spell_effects.rs"]
mod spell_effects;
#[path = "scenario/stack_and_counterspells.rs"]
mod stack_and_counterspells;
#[path = "scenario/standard_deck_mainboards.rs"]
mod standard_deck_mainboards;
#[path = "scenario/targeting.rs"]
mod targeting;
#[path = "scenario/tokens.rs"]
mod tokens;
#[path = "scenario/triggers.rs"]
mod triggers;
#[path = "scenario/turn_history.rs"]
mod turn_history;
#[path = "scenario/tutor_search.rs"]
mod tutor_search;
#[path = "scenario/type_adding_effects.rs"]
mod type_adding_effects;
#[path = "scenario/untap.rs"]
mod untap;
#[path = "scenario/x_multi_target.rs"]
mod x_multi_target;
#[path = "scenario/zone_view.rs"]
mod zone_view;

#[path = "scenario/ability_logs.rs"]
mod ability_logs;
#[path = "scenario/issue_227_whole_hand_discard.rs"]
mod issue_227_whole_hand_discard;
#[path = "scenario/spellementals.rs"]
mod spellementals;

#[path = "scenario/issue_229_sunderflock.rs"]
mod issue_229_sunderflock;

#[path = "scenario/issue_230_winternight.rs"]
mod issue_230_winternight;

#[path = "scenario/issue_240_hand_bottom_cost.rs"]
mod issue_240_hand_bottom_cost;

#[path = "scenario/issue_241_koya.rs"]
mod issue_241_koya;
#[path = "scenario/issue_268_generated_one_shot_spells.rs"]
mod issue_268_generated_one_shot_spells;
#[path = "scenario/issue_271_generated_targeted_ordered.rs"]
mod issue_271_generated_targeted_ordered;
#[path = "scenario/issue_272_manifest_dread_equipment.rs"]
mod issue_272_manifest_dread_equipment;
#[path = "scenario/issue_276_generated_power_damage.rs"]
mod issue_276_generated_power_damage;
#[path = "scenario/issue_287_generated_recruit_etb.rs"]
mod issue_287_generated_recruit_etb;
#[path = "scenario/issue_294_direct_ron.rs"]
mod issue_294_direct_ron;
#[path = "scenario/issue_296_every_draw.rs"]
mod issue_296_every_draw;
#[path = "scenario/issue_301_generated_beginning_of_combat.rs"]
mod issue_301_generated_beginning_of_combat;
#[path = "scenario/issue_309_generated_station.rs"]
mod issue_309_generated_station;
#[path = "scenario/issue_310_generated_station.rs"]
mod issue_310_generated_station;
#[path = "scenario/issue_311_generated_station.rs"]
mod issue_311_generated_station;
#[path = "scenario/issue_313_generated_station.rs"]
mod issue_313_generated_station;
#[path = "scenario/issue_314_generated_activated_draw_two.rs"]
mod issue_314_generated_activated_draw_two;
#[path = "scenario/issue_315_generated_creature_tappers.rs"]
mod issue_315_generated_creature_tappers;
#[path = "scenario/issue_316_generated_single_clause_cohort.rs"]
mod issue_316_generated_single_clause_cohort;
#[path = "scenario/issue_317_generated_six_clause_batch.rs"]
mod issue_317_generated_six_clause_batch;
#[path = "scenario/issue_318_generated_placement_cost_trigger_batch.rs"]
mod issue_318_generated_placement_cost_trigger_batch;
#[path = "scenario/issue_323_generated_eight_clause_batch.rs"]
mod issue_323_generated_eight_clause_batch;
#[path = "scenario/issue_327_generated_eight_clause_batch.rs"]
mod issue_327_generated_eight_clause_batch;
#[path = "scenario/issue_328_generated_eight_clause_batch.rs"]
mod issue_328_generated_eight_clause_batch;
#[path = "scenario/issue_329_generated_warp_flashback.rs"]
mod issue_329_generated_warp_flashback;
#[path = "scenario/issue_333_generated_hand_landfall_mana_batch.rs"]
mod issue_333_generated_hand_landfall_mana_batch;
#[path = "scenario/issue_335_generated_eight_clause_batch.rs"]
mod issue_335_generated_eight_clause_batch;
#[path = "scenario/issue_336_generated_eight_clause_batch.rs"]
mod issue_336_generated_eight_clause_batch;
#[path = "scenario/issue_337_generated_eight_clause_batch.rs"]
mod issue_337_generated_eight_clause_batch;
#[path = "scenario/issue_338_additional_costs.rs"]
mod issue_338_additional_costs;
#[path = "scenario/issue_339_investigate.rs"]
mod issue_339_investigate;
#[path = "scenario/issue_339_investigate_cohort.rs"]
mod issue_339_investigate_cohort;
#[path = "scenario/issue_431_earthbend_cohort.rs"]
mod issue_431_earthbend_cohort;
#[path = "scenario/issue_440_remove_all_counters.rs"]
mod issue_440_remove_all_counters;

#[path = "scenario/issue_303_connive.rs"]
mod issue_303_connive;
#[path = "scenario/issue_320_plot.rs"]
mod issue_320_plot;
#[path = "scenario/issue_321_offspring.rs"]
mod issue_321_offspring;
#[path = "scenario/issue_322_bargain.rs"]
mod issue_322_bargain;
#[path = "scenario/issue_324_gift.rs"]
mod issue_324_gift;
#[path = "scenario/issue_326_converge.rs"]
mod issue_326_converge;
#[path = "scenario/issue_338_direct_ron.rs"]
mod issue_338_direct_ron;
#[path = "scenario/issue_338_direct_ron_batch2.rs"]
mod issue_338_direct_ron_batch2;
#[path = "scenario/issue_338_direct_ron_batch3.rs"]
mod issue_338_direct_ron_batch3;
#[path = "scenario/issue_343_generated_eight_clause_batch.rs"]
mod issue_343_generated_eight_clause_batch;
#[path = "scenario/issue_344_generated_eight_clause_batch.rs"]
mod issue_344_generated_eight_clause_batch;
#[path = "scenario/issue_345_disguise.rs"]
mod issue_345_disguise;
#[path = "scenario/issue_346_suspect.rs"]
mod issue_346_suspect;
#[path = "scenario/issue_347_endure_cohort.rs"]
mod issue_347_endure_cohort;
#[path = "scenario/issue_350_generated_harmonize.rs"]
mod issue_350_generated_harmonize;
#[path = "scenario/issue_351_generated_eight_clause_batch.rs"]
mod issue_351_generated_eight_clause_batch;
#[path = "scenario/issue_352_generated_eight_clause_batch.rs"]
mod issue_352_generated_eight_clause_batch;
#[path = "scenario/issue_355_end_the_turn.rs"]
mod issue_355_end_the_turn;
#[path = "scenario/issue_358_generated_five_clause_batch.rs"]
mod issue_358_generated_five_clause_batch;
#[path = "scenario/issue_359_direct_ron.rs"]
mod issue_359_direct_ron;
#[path = "scenario/issue_359_direct_ron_batch2.rs"]
mod issue_359_direct_ron_batch2;
#[path = "scenario/issue_359_direct_ron_batch3.rs"]
mod issue_359_direct_ron_batch3;
#[path = "scenario/issue_360_tiered_cards.rs"]
mod issue_360_tiered_cards;
#[path = "scenario/issue_363_generated_dragonstorm_cohort.rs"]
mod issue_363_generated_dragonstorm_cohort;
#[path = "scenario/issue_364_graveyard_distinct_types.rs"]
mod issue_364_graveyard_distinct_types;
#[path = "scenario/issue_370_graveyard_count_cost_reduction.rs"]
mod issue_370_graveyard_count_cost_reduction;
#[path = "scenario/issue_371_graveyard_count_tokens.rs"]
mod issue_371_graveyard_count_tokens;
#[path = "scenario/issue_372_static_count_scaled_pt.rs"]
mod issue_372_static_count_scaled_pt;
#[path = "scenario/issue_373_graveyard_count_resolution.rs"]
mod issue_373_graveyard_count_resolution;
#[path = "scenario/issue_374_graveyard_condition_triggers.rs"]
mod issue_374_graveyard_condition_triggers;
#[path = "scenario/issue_375_graveyard_return.rs"]
mod issue_375_graveyard_return;
#[path = "scenario/issue_377_graveyard_static_conditions.rs"]
mod issue_377_graveyard_static_conditions;
#[path = "scenario/issue_402_avatar_destiny.rs"]
mod issue_402_avatar_destiny;
#[path = "scenario/issue_404_additional_combat_phase.rs"]
mod issue_404_additional_combat_phase;
#[path = "scenario/issue_412_modal_modes.rs"]
mod issue_412_modal_modes;
#[path = "scenario/issue_413_cycling_reminder.rs"]
mod issue_413_cycling_reminder;
#[path = "scenario/issue_414_enters_with_minus_counters.rs"]
mod issue_414_enters_with_minus_counters;
#[path = "scenario/issue_415_clue_equipment.rs"]
mod issue_415_clue_equipment;
#[path = "scenario/issue_416_roads_entry.rs"]
mod issue_416_roads_entry;
#[path = "scenario/issue_417_self_sacrifice_mana.rs"]
mod issue_417_self_sacrifice_mana;
#[path = "scenario/issue_418_pay_life_ward.rs"]
mod issue_418_pay_life_ward;
#[path = "scenario/issue_423_station_thresholds.rs"]
mod issue_423_station_thresholds;
#[path = "scenario/issue_424_triggered_modal_etb.rs"]
mod issue_424_triggered_modal_etb;
#[path = "scenario/issue_425_choose_one_or_both.rs"]
mod issue_425_choose_one_or_both;
#[path = "scenario/issue_426_one_mode_modal.rs"]
mod issue_426_one_mode_modal;
#[path = "scenario/issue_427_firebending.rs"]
mod issue_427_firebending;
#[path = "scenario/issue_428_choose_two.rs"]
mod issue_428_choose_two;
#[path = "scenario/issue_429_aura_restriction.rs"]
mod issue_429_aura_restriction;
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
#[path = "scenario/issue_445_target_player_tokens.rs"]
mod issue_445_target_player_tokens;
#[path = "scenario/issue_452_direct_ron.rs"]
mod issue_452_direct_ron;
#[path = "scenario/issue_452_fixed_damage_family.rs"]
mod issue_452_fixed_damage_family;
#[path = "scenario/issue_453_newly_eligible_standard.rs"]
mod issue_453_newly_eligible_standard;
#[path = "scenario/issue_454_activated_surveil.rs"]
mod issue_454_activated_surveil;
#[path = "scenario/issue_455_etb_opponent_pump.rs"]
mod issue_455_etb_opponent_pump;
#[path = "scenario/issue_456_conditional_dual_lands.rs"]
mod issue_456_conditional_dual_lands;
#[path = "scenario/issue_457_power_up_exhaust.rs"]
mod issue_457_power_up_exhaust;
#[path = "scenario/issue_458_pump_and_seven_lands.rs"]
mod issue_458_pump_and_seven_lands;
#[path = "scenario/issue_459_devotee_endure_mobilize.rs"]
mod issue_459_devotee_endure_mobilize;
#[path = "scenario/issue_460_reviewed_instances.rs"]
mod issue_460_reviewed_instances;
#[path = "scenario/issue_465_token_blockers.rs"]
mod issue_465_token_blockers;
#[path = "scenario/issue_500_proliferate_cohort.rs"]
mod issue_500_proliferate_cohort;
#[path = "scenario/issue_520_damage_receipt_exile.rs"]
mod issue_520_damage_receipt_exile;
#[path = "scenario/issue_550_additional_main_phase.rs"]
mod issue_550_additional_main_phase;
#[path = "scenario/issue_551_fear.rs"]
mod issue_551_fear;

#[path = "scenario/issue_325_equipment_entry_tokens.rs"]
mod issue_325_equipment_entry_tokens;
#[path = "scenario/issue_482_mass_damage_players.rs"]
mod issue_482_mass_damage_players;
#[path = "scenario/issue_552_power_toughness_counters.rs"]
mod issue_552_power_toughness_counters;
#[path = "scenario/issue_553_library_arrangement.rs"]
mod issue_553_library_arrangement;
#[path = "scenario/issue_554_any_number_divided_damage.rs"]
mod issue_554_any_number_divided_damage;
#[path = "scenario/issue_555_graveyard_count_cdas.rs"]
mod issue_555_graveyard_count_cdas;
#[path = "scenario/issue_557_preparation_cards.rs"]
mod issue_557_preparation_cards;
#[path = "scenario/issue_558_protection_qualities.rs"]
mod issue_558_protection_qualities;
#[path = "scenario/issue_564_untap_symbol.rs"]
mod issue_564_untap_symbol;
#[path = "scenario/spell_reflexive_triggers.rs"]
mod spell_reflexive_triggers;

#[path = "scenario/issue_combat_tricks_batch.rs"]
mod issue_combat_tricks_batch;
#[path = "scenario/issue_dies_batch.rs"]
mod issue_dies_batch;
#[path = "scenario/issue_dmg2_batch.rs"]
mod issue_dmg2_batch;
#[path = "scenario/issue_etb_batch.rs"]
mod issue_etb_batch;
#[path = "scenario/issue_look_batch.rs"]
mod issue_look_batch;
#[path = "scenario/issue_misc10_batch.rs"]
mod issue_misc10_batch;
#[path = "scenario/issue_misc11_batch.rs"]
mod issue_misc11_batch;
#[path = "scenario/issue_misc12_batch.rs"]
mod issue_misc12_batch;
#[path = "scenario/issue_misc13_batch.rs"]
mod issue_misc13_batch;
#[path = "scenario/issue_misc14_batch.rs"]
mod issue_misc14_batch;
#[path = "scenario/issue_misc15_batch.rs"]
mod issue_misc15_batch;
#[path = "scenario/issue_misc16_batch.rs"]
mod issue_misc16_batch;
#[path = "scenario/issue_misc17_batch.rs"]
mod issue_misc17_batch;
#[path = "scenario/issue_misc18_batch.rs"]
mod issue_misc18_batch;
#[path = "scenario/issue_misc19_batch.rs"]
mod issue_misc19_batch;
#[path = "scenario/issue_misc1_batch.rs"]
mod issue_misc1_batch;
#[path = "scenario/issue_misc20_batch.rs"]
mod issue_misc20_batch;
#[path = "scenario/issue_misc21_batch.rs"]
mod issue_misc21_batch;
#[path = "scenario/issue_misc22_batch.rs"]
mod issue_misc22_batch;
#[path = "scenario/issue_misc23_batch.rs"]
mod issue_misc23_batch;
#[path = "scenario/issue_misc24_batch.rs"]
mod issue_misc24_batch;
#[path = "scenario/issue_misc25_batch.rs"]
mod issue_misc25_batch;
#[path = "scenario/issue_misc26_batch.rs"]
mod issue_misc26_batch;
#[path = "scenario/issue_misc27_batch.rs"]
mod issue_misc27_batch;
#[path = "scenario/issue_misc28_batch.rs"]
mod issue_misc28_batch;
#[path = "scenario/issue_misc29_batch.rs"]
mod issue_misc29_batch;
#[path = "scenario/issue_misc2_batch.rs"]
mod issue_misc2_batch;
#[path = "scenario/issue_misc30_batch.rs"]
mod issue_misc30_batch;
#[path = "scenario/issue_misc31_batch.rs"]
mod issue_misc31_batch;
#[path = "scenario/issue_misc32_batch.rs"]
mod issue_misc32_batch;
#[path = "scenario/issue_misc33_batch.rs"]
mod issue_misc33_batch;
#[path = "scenario/issue_misc34_batch.rs"]
mod issue_misc34_batch;
#[path = "scenario/issue_misc35_batch.rs"]
mod issue_misc35_batch;
#[path = "scenario/issue_misc36_batch.rs"]
mod issue_misc36_batch;
#[path = "scenario/issue_misc37_batch.rs"]
mod issue_misc37_batch;
#[path = "scenario/issue_misc38_batch.rs"]
mod issue_misc38_batch;
#[path = "scenario/issue_misc39_batch.rs"]
mod issue_misc39_batch;
#[path = "scenario/issue_misc3_batch.rs"]
mod issue_misc3_batch;
#[path = "scenario/issue_misc40_batch.rs"]
mod issue_misc40_batch;
#[path = "scenario/issue_misc41_batch.rs"]
mod issue_misc41_batch;
#[path = "scenario/issue_misc42_batch.rs"]
mod issue_misc42_batch;
#[path = "scenario/issue_misc43_batch.rs"]
mod issue_misc43_batch;
#[path = "scenario/issue_misc44_batch.rs"]
mod issue_misc44_batch;
#[path = "scenario/issue_misc45_batch.rs"]
mod issue_misc45_batch;
#[path = "scenario/tekuthal_runtime.rs"]
mod tekuthal_runtime;

#[path = "scenario/deck_coverage_tekuthal.rs"]
mod deck_coverage_tekuthal;
#[path = "scenario/tend_the_sprigs.rs"]
mod tend_the_sprigs;

#[path = "scenario/issue_misc46_batch.rs"]
mod issue_misc46_batch;

#[path = "scenario/issue_misc47_batch.rs"]
mod issue_misc47_batch;
#[path = "scenario/issue_misc48_batch.rs"]
mod issue_misc48_batch;
#[path = "scenario/issue_misc4_batch.rs"]
mod issue_misc4_batch;
#[path = "scenario/issue_misc5_batch.rs"]
mod issue_misc5_batch;
#[path = "scenario/issue_misc6_batch.rs"]
mod issue_misc6_batch;
#[path = "scenario/issue_misc7_batch.rs"]
mod issue_misc7_batch;
#[path = "scenario/issue_misc8_batch.rs"]
mod issue_misc8_batch;
#[path = "scenario/issue_misc9_batch.rs"]
mod issue_misc9_batch;
#[path = "scenario/issue_removal_batch.rs"]
mod issue_removal_batch;

#[path = "scenario/damage_any_target_batch.rs"]
mod damage_any_target_batch;

#[path = "scenario/pump_team_batch.rs"]
mod pump_team_batch;

#[path = "scenario/equipment_batch.rs"]
mod equipment_batch;

#[path = "scenario/forestwalk_batch.rs"]
mod forestwalk_batch;

#[path = "scenario/regenerate_batch.rs"]
mod regenerate_batch;

#[path = "scenario/shrink_batch.rs"]
mod shrink_batch;

#[path = "scenario/pump_self_batch.rs"]
mod pump_self_batch;

#[path = "scenario/pump_self_cohort.rs"]
mod pump_self_cohort;

#[path = "scenario/pump_trample_batch.rs"]
mod pump_trample_batch;

#[path = "scenario/pump_aura_batch.rs"]
mod pump_aura_batch;

#[path = "scenario/deck_coverage_anarchomancer_mastermind.rs"]
mod deck_coverage_anarchomancer_mastermind;

#[path = "scenario/deck_coverage_fair_steel.rs"]
mod deck_coverage_fair_steel;

#[path = "scenario/deck_coverage_artifact_tutors.rs"]
mod deck_coverage_artifact_tutors;

#[path = "scenario/deck_coverage_greater_good.rs"]
mod deck_coverage_greater_good;

#[path = "scenario/deck_coverage_flusterstorm.rs"]
mod deck_coverage_flusterstorm;

#[path = "scenario/deck_coverage_copy_aura_cards.rs"]
mod deck_coverage_copy_aura_cards;

#[path = "scenario/deck_coverage_forgemaster.rs"]
mod deck_coverage_forgemaster;

#[path = "scenario/deck_coverage_glorious_sunrise.rs"]
mod deck_coverage_glorious_sunrise;

#[path = "scenario/deck_coverage_summoning_station.rs"]
mod deck_coverage_summoning_station;

#[path = "scenario/deck_coverage_frantic_search.rs"]
mod deck_coverage_frantic_search;

#[path = "scenario/deck_coverage_wash_out.rs"]
mod deck_coverage_wash_out;

#[path = "scenario/deck_coverage_anger.rs"]
mod deck_coverage_anger;

#[path = "scenario/deck_coverage_ghalta.rs"]
mod deck_coverage_ghalta;

#[path = "scenario/deck_coverage_all_is_dust.rs"]
mod deck_coverage_all_is_dust;

#[path = "scenario/deck_coverage_deepglow_skate.rs"]
mod deck_coverage_deepglow_skate;

#[path = "scenario/deck_coverage_farewell.rs"]
mod deck_coverage_farewell;

#[path = "scenario/deck_coverage_draw_replacements.rs"]
mod deck_coverage_draw_replacements;

#[path = "scenario/deck_coverage_empty_draw_win.rs"]
mod deck_coverage_empty_draw_win;

#[path = "scenario/deck_coverage_windfall.rs"]
mod deck_coverage_windfall;

#[path = "scenario/deck_coverage_black_vise.rs"]
mod deck_coverage_black_vise;

#[path = "scenario/deck_coverage_war_room.rs"]
mod deck_coverage_war_room;

#[path = "scenario/into_the_wilds.rs"]
mod into_the_wilds;

#[path = "scenario/deck_coverage_arena.rs"]
mod deck_coverage_arena;

#[path = "scenario/deck_coverage_unnatural_growth.rs"]
mod deck_coverage_unnatural_growth;

#[path = "scenario/deck_coverage_chasm_skulker.rs"]
mod deck_coverage_chasm_skulker;
#[path = "scenario/deck_coverage_metalwork_colossus.rs"]
mod deck_coverage_metalwork_colossus;

#[path = "scenario/deck_coverage_arcane_denial.rs"]
mod deck_coverage_arcane_denial;

#[path = "scenario/deck_coverage_ascend_from_avernus.rs"]
mod deck_coverage_ascend_from_avernus;

#[path = "scenario/deck_coverage_eerie_ultimatum.rs"]
mod deck_coverage_eerie_ultimatum;

#[path = "scenario/deck_coverage_weapons_manufacturing.rs"]
mod deck_coverage_weapons_manufacturing;

#[path = "scenario/deck_coverage_esikas_chariot.rs"]
mod deck_coverage_esikas_chariot;

#[path = "scenario/deck_coverage_valakut.rs"]
mod deck_coverage_valakut;

#[path = "scenario/deck_coverage_monument_to_endurance.rs"]
mod deck_coverage_monument_to_endurance;

#[path = "scenario/deck_coverage_nesting_grounds.rs"]
mod deck_coverage_nesting_grounds;

#[path = "scenario/deck_coverage_mycosynth_gardens.rs"]
mod deck_coverage_mycosynth_gardens;

#[path = "scenario/deck_coverage_scrap_trawler.rs"]
mod deck_coverage_scrap_trawler;

#[path = "scenario/deck_coverage_skitterbeam_battalion.rs"]
mod deck_coverage_skitterbeam_battalion;

#[path = "scenario/draw_discard_tail.rs"]
mod draw_discard_tail;

#[path = "scenario/deck_coverage_narset_transcendent.rs"]
mod deck_coverage_narset_transcendent;

#[path = "scenario/deck_coverage_narset_rebound_capability.rs"]
mod deck_coverage_narset_rebound_capability;

#[path = "scenario/deck_coverage_kaya_the_inexorable.rs"]
mod deck_coverage_kaya_the_inexorable;
#[path = "scenario/deck_coverage_narset_emblem_capability.rs"]
mod deck_coverage_narset_emblem_capability;

#[path = "scenario/deck_coverage_ajani_sleeper_agent.rs"]
mod deck_coverage_ajani_sleeper_agent;

#[path = "scenario/vronos_per_opponent.rs"]
mod vronos_per_opponent;

#[path = "scenario/deck_coverage_vronos_masked_inquisitor.rs"]
mod deck_coverage_vronos_masked_inquisitor;

#[path = "scenario/warped_landscape_batch.rs"]
mod warped_landscape_batch;

#[path = "scenario/arachnoid_adaptation_batch.rs"]
mod arachnoid_adaptation_batch;

#[path = "scenario/hieromancers_cage_batch.rs"]
mod hieromancers_cage_batch;

#[path = "scenario/captains_tutelage_batch.rs"]
mod captains_tutelage_batch;

#[path = "scenario/viashino_racketeer_batch.rs"]
mod viashino_racketeer_batch;

#[path = "scenario/agonizing_syphon_batch.rs"]
mod agonizing_syphon_batch;

#[path = "scenario/glint_batch.rs"]
mod glint_batch;

#[path = "scenario/high_rise_sawjack_batch.rs"]
mod high_rise_sawjack_batch;

#[path = "scenario/puncturing_blow_batch.rs"]
mod puncturing_blow_batch;

#[path = "scenario/soothsayer_adept_batch.rs"]
mod soothsayer_adept_batch;

#[path = "scenario/darkness_batch.rs"]
mod darkness_batch;

#[path = "scenario/izzet_chronarch_batch.rs"]
mod izzet_chronarch_batch;

#[path = "scenario/urborg_volcano_batch.rs"]
mod urborg_volcano_batch;

#[path = "scenario/dueling_rapier_batch.rs"]
mod dueling_rapier_batch;

#[path = "scenario/recollect_batch.rs"]
mod recollect_batch;

#[path = "scenario/aggressive_urge_batch.rs"]
mod aggressive_urge_batch;

#[path = "scenario/quirion_explorer_batch.rs"]
mod quirion_explorer_batch;

#[path = "scenario/mindstatic_batch.rs"]
mod mindstatic_batch;

#[path = "scenario/colorless_two_mana_batch.rs"]
mod colorless_two_mana_batch;

#[path = "scenario/timber_gorge_batch.rs"]
mod timber_gorge_batch;

#[path = "scenario/ronom_unicorn_batch.rs"]
mod ronom_unicorn_batch;

#[path = "scenario/brazen_freebooter_batch.rs"]
mod brazen_freebooter_batch;

#[path = "scenario/gaeas_anthem_batch.rs"]
mod gaeas_anthem_batch;

#[path = "scenario/sylvan_ranger_batch.rs"]
mod sylvan_ranger_batch;

#[path = "scenario/breath_of_life_batch.rs"]
mod breath_of_life_batch;

#[path = "scenario/tap_dual_remnants_batch.rs"]
mod tap_dual_remnants_batch;

#[path = "scenario/any_color_mana_batch.rs"]
mod any_color_mana_batch;

#[path = "scenario/graveyard_two_to_hand_batch.rs"]
mod graveyard_two_to_hand_batch;

#[path = "scenario/enters_tapped_creatures_batch.rs"]
mod enters_tapped_creatures_batch;

#[path = "scenario/prowess_creatures_batch.rs"]
mod prowess_creatures_batch;

#[path = "scenario/flying_etb_scry_batch.rs"]
mod flying_etb_scry_batch;

#[path = "scenario/flying_creatures_batch.rs"]
mod flying_creatures_batch;

#[path = "scenario/colorless_double_mana_batch.rs"]
mod colorless_double_mana_batch;

#[path = "scenario/destroy_artifact_batch.rs"]
mod destroy_artifact_batch;

#[path = "scenario/tap_target_activated_batch.rs"]
mod tap_target_activated_batch;

#[path = "scenario/destroy_land_batch.rs"]
mod destroy_land_batch;

#[path = "scenario/attack_pump_batch.rs"]
mod attack_pump_batch;

#[path = "scenario/etb_counter_target_batch.rs"]
mod etb_counter_target_batch;

#[path = "scenario/exile_artifact_enchantment_batch.rs"]
mod exile_artifact_enchantment_batch;

#[path = "scenario/destroy_tapped_batch.rs"]
mod destroy_tapped_batch;

#[path = "scenario/landfall_pump_batch.rs"]
mod landfall_pump_batch;

#[path = "scenario/attack_each_combat_batch.rs"]
mod attack_each_combat_batch;

#[path = "scenario/counter_creature_spell_batch.rs"]
mod counter_creature_spell_batch;

#[path = "scenario/flying_cant_block_batch.rs"]
mod flying_cant_block_batch;

#[path = "scenario/flying_prowess_batch.rs"]
mod flying_prowess_batch;

#[path = "scenario/etb_team_pump_batch.rs"]
mod etb_team_pump_batch;

#[path = "scenario/dies_draw_batch.rs"]
mod dies_draw_batch;

#[path = "scenario/etb_gain_four_life_batch.rs"]
mod etb_gain_four_life_batch;

#[path = "scenario/aura_tap_lock_batch.rs"]
mod aura_tap_lock_batch;

#[path = "scenario/destroy_all_enchantments_batch.rs"]
mod destroy_all_enchantments_batch;

#[path = "scenario/draw_three_discard_batch.rs"]
mod draw_three_discard_batch;

#[path = "scenario/pinger_batch.rs"]
mod pinger_batch;

#[path = "scenario/exile_target_creature_batch.rs"]
mod exile_target_creature_batch;

#[path = "scenario/etb_damage_any_target_batch.rs"]
mod etb_damage_any_target_batch;

#[path = "scenario/combat_damage_draw_batch.rs"]
mod combat_damage_draw_batch;

#[path = "scenario/dies_shrink_opponent_batch.rs"]
mod dies_shrink_opponent_batch;

#[path = "scenario/aura_cant_attack_block_batch.rs"]
mod aura_cant_attack_block_batch;

#[path = "scenario/put_creature_on_top_batch.rs"]
mod put_creature_on_top_batch;

#[path = "scenario/etb_loot_batch.rs"]
mod etb_loot_batch;

#[path = "scenario/flying_etb_loot_batch.rs"]
mod flying_etb_loot_batch;

#[path = "scenario/mana_any_color_batch.rs"]
mod mana_any_color_batch;

#[path = "scenario/filter_lands_batch.rs"]
mod filter_lands_batch;

#[path = "scenario/pain_lands_batch.rs"]
mod pain_lands_batch;

#[path = "scenario/cycling_lands_batch.rs"]
mod cycling_lands_batch;

#[path = "scenario/cycling_color_lands_batch.rs"]
mod cycling_color_lands_batch;

#[path = "scenario/vivid_lands_batch.rs"]
mod vivid_lands_batch;

#[path = "scenario/explore_etb_batch.rs"]
mod explore_etb_batch;

#[path = "scenario/dies_damage_any_target_batch.rs"]
mod dies_damage_any_target_batch;

#[path = "scenario/dies_gain_life_batch.rs"]
mod dies_gain_life_batch;

#[path = "scenario/team_pump_activated_batch.rs"]
mod team_pump_activated_batch;

#[path = "scenario/refuge_lands_batch.rs"]
mod refuge_lands_batch;

#[path = "scenario/talisman_cycle_batch.rs"]
mod talisman_cycle_batch;

#[path = "scenario/islandwalk_batch.rs"]
mod islandwalk_batch;

#[path = "scenario/mountainwalk_batch.rs"]
mod mountainwalk_batch;

#[path = "scenario/etb_target_pump_batch.rs"]
mod etb_target_pump_batch;

#[path = "scenario/aura_pump_values_batch.rs"]
mod aura_pump_values_batch;

#[path = "scenario/sliver_anthem_batch.rs"]
mod sliver_anthem_batch;

#[path = "scenario/attack_pump_values_batch.rs"]
mod attack_pump_values_batch;

#[path = "scenario/self_pump_once_batch.rs"]
mod self_pump_once_batch;

#[path = "scenario/swampwalk_batch.rs"]
mod swampwalk_batch;

#[path = "scenario/protection_red_flying_batch.rs"]
mod protection_red_flying_batch;

#[path = "scenario/signet_cycle_batch.rs"]
mod signet_cycle_batch;

#[path = "scenario/filter_land_cycle_batch.rs"]
mod filter_land_cycle_batch;

#[path = "scenario/damage_target_creature_batch.rs"]
mod damage_target_creature_batch;

#[path = "scenario/pump_first_strike_batch.rs"]
mod pump_first_strike_batch;

#[path = "scenario/tap_target_two_batch.rs"]
mod tap_target_two_batch;

#[path = "scenario/landfall_pump_remnant_batch.rs"]
mod landfall_pump_remnant_batch;

#[path = "scenario/battle_land_cycle_batch.rs"]
mod battle_land_cycle_batch;

#[path = "scenario/tapped_dual_basic_batch.rs"]
mod tapped_dual_basic_batch;

#[path = "scenario/snow_tapped_dual_basic_batch.rs"]
mod snow_tapped_dual_basic_batch;

#[path = "scenario/all_creature_shrink_batch.rs"]
mod all_creature_shrink_batch;

#[path = "scenario/targeted_evasion_batch.rs"]
mod targeted_evasion_batch;

#[path = "scenario/loot_activated_batch.rs"]
mod loot_activated_batch;

#[path = "scenario/put_land_from_hand_batch.rs"]
mod put_land_from_hand_batch;

#[path = "scenario/pay_life_any_color_batch.rs"]
mod pay_life_any_color_batch;

#[path = "scenario/any_color_mana_activation_batch.rs"]
mod any_color_mana_activation_batch;

#[path = "scenario/self_pump_negative_batch.rs"]
mod self_pump_negative_batch;

#[path = "scenario/cant_block_batch.rs"]
mod cant_block_batch;

#[path = "scenario/cant_be_blocked_batch.rs"]
mod cant_be_blocked_batch;

#[path = "scenario/protection_cycle_batch.rs"]
mod protection_cycle_batch;

#[path = "scenario/flying_blocks_only_flying_batch.rs"]
mod flying_blocks_only_flying_batch;

#[path = "scenario/cycling_two_batch.rs"]
mod cycling_two_batch;

#[path = "scenario/flying_cycling_two_batch.rs"]
mod flying_cycling_two_batch;

#[path = "scenario/etb_scry_two_batch.rs"]
mod etb_scry_two_batch;

#[path = "scenario/flying_dies_draw_batch.rs"]
mod flying_dies_draw_batch;

#[path = "scenario/etb_destroy_artifact_batch.rs"]
mod etb_destroy_artifact_batch;

#[path = "scenario/tap_gain_life_batch.rs"]
mod tap_gain_life_batch;

#[path = "scenario/tap_untap_land_batch.rs"]
mod tap_untap_land_batch;

#[path = "scenario/destroy_attacking_batch.rs"]
mod destroy_attacking_batch;

#[path = "scenario/etb_destroy_land_batch.rs"]
mod etb_destroy_land_batch;

#[path = "scenario/wither_batch.rs"]
mod wither_batch;

#[path = "scenario/flying_protection_batch.rs"]
mod flying_protection_batch;

#[path = "scenario/vanilla_colorless_batch.rs"]
mod vanilla_colorless_batch;

#[path = "scenario/vanilla_green_batch.rs"]
mod vanilla_green_batch;

#[path = "scenario/vanilla_gold_batch.rs"]
mod vanilla_gold_batch;

#[path = "scenario/attack_haste_batch.rs"]
mod attack_haste_batch;

#[path = "scenario/bounce_draw_batch.rs"]
mod bounce_draw_batch;

#[path = "scenario/tap_ping_self_batch.rs"]
mod tap_ping_self_batch;

#[path = "scenario/regenerate_green_batch.rs"]
mod regenerate_green_batch;

#[path = "scenario/red_pump_one_batch.rs"]
mod red_pump_one_batch;

#[path = "scenario/red_pump_two_batch.rs"]
mod red_pump_two_batch;

#[path = "scenario/vanilla_remnants_batch.rs"]
mod vanilla_remnants_batch;

#[path = "scenario/blue_gain_flying_batch.rs"]
mod blue_gain_flying_batch;

#[path = "scenario/white_gain_vigilance_batch.rs"]
mod white_gain_vigilance_batch;

#[path = "scenario/vanilla_red_batch.rs"]
mod vanilla_red_batch;

#[path = "scenario/first_strike_batch.rs"]
mod first_strike_batch;

#[path = "scenario/trample_batch.rs"]
mod trample_batch;

#[path = "scenario/self_pump_black_batch.rs"]
mod self_pump_black_batch;

#[path = "scenario/self_pump_red_batch.rs"]
mod self_pump_red_batch;

#[path = "scenario/self_pump_green_batch.rs"]
mod self_pump_green_batch;

#[path = "scenario/convoke_batch.rs"]
mod convoke_batch;

#[path = "scenario/prowess_batch.rs"]
mod prowess_batch;

#[path = "scenario/protection_red_batch.rs"]
mod protection_red_batch;

#[path = "scenario/flier_blocker_batch.rs"]
mod flier_blocker_batch;

#[path = "scenario/flash_hexproof_aura_batch.rs"]
mod flash_hexproof_aura_batch;

#[path = "scenario/etb_scry_value_batch.rs"]
mod etb_scry_value_batch;

#[path = "scenario/aura_menace_batch.rs"]
mod aura_menace_batch;

#[path = "scenario/first_strike_scry_batch.rs"]
mod first_strike_scry_batch;

#[path = "scenario/shrink_draw_batch.rs"]
mod shrink_draw_batch;

#[path = "scenario/landfall_trample_batch.rs"]
mod landfall_trample_batch;

#[path = "scenario/etb_damage_creature_batch.rs"]
mod etb_damage_creature_batch;

#[path = "scenario/team_pump_on_enter_batch.rs"]
mod team_pump_on_enter_batch;

#[path = "scenario/flying_self_pump_batch.rs"]
mod flying_self_pump_batch;

#[path = "scenario/aura_flying_pump_batch.rs"]
mod aura_flying_pump_batch;

#[path = "scenario/flash_aura_pump_batch.rs"]
mod flash_aura_pump_batch;

#[path = "scenario/aura_etb_draw_pump_batch.rs"]
mod aura_etb_draw_pump_batch;

#[path = "scenario/flash_aura_shrink_batch.rs"]
mod flash_aura_shrink_batch;

#[path = "scenario/damage_flashback_batch.rs"]
mod damage_flashback_batch;

#[path = "scenario/mass_shrink_batch.rs"]
mod mass_shrink_batch;

#[path = "scenario/lifelink_pump_batch.rs"]
mod lifelink_pump_batch;

#[path = "scenario/affinity_flying_batch.rs"]
mod affinity_flying_batch;

#[path = "scenario/wall_regenerate_batch.rs"]
mod wall_regenerate_batch;

#[path = "scenario/flier_regenerate_batch.rs"]
mod flier_regenerate_batch;

#[path = "scenario/wall_pump_batch.rs"]
mod wall_pump_batch;

#[path = "scenario/flash_etb_pump_batch.rs"]
mod flash_etb_pump_batch;

#[path = "scenario/equipment_vigilance_batch.rs"]
mod equipment_vigilance_batch;

#[path = "scenario/vanilla_vehicles_batch.rs"]
mod vanilla_vehicles_batch;

#[path = "scenario/soft_counter_cycling_batch.rs"]
mod soft_counter_cycling_batch;

#[path = "scenario/fog_cycling_batch.rs"]
mod fog_cycling_batch;

#[path = "scenario/artifact_sac_ping_batch.rs"]
mod artifact_sac_ping_batch;

#[path = "scenario/regenerate_activated_batch.rs"]
mod regenerate_activated_batch;

#[path = "scenario/self_pump_activated_batch.rs"]
mod self_pump_activated_batch;

#[path = "scenario/tap_target_mana_batch.rs"]
mod tap_target_mana_batch;

#[path = "scenario/grant_flying_activated_batch.rs"]
mod grant_flying_activated_batch;

#[path = "scenario/gain_life_draw_batch.rs"]
mod gain_life_draw_batch;

#[path = "scenario/vigilance_crew_batch.rs"]
mod vigilance_crew_batch;

#[path = "scenario/cycling_keyword_batch.rs"]
mod cycling_keyword_batch;

#[path = "scenario/tap_grant_haste_batch.rs"]
mod tap_grant_haste_batch;

#[path = "scenario/changeling_keyword_batch.rs"]
mod changeling_keyword_batch;

#[path = "scenario/dies_counter_target_batch.rs"]
mod dies_counter_target_batch;

#[path = "scenario/dies_drain_batch.rs"]
mod dies_drain_batch;

#[path = "scenario/sacrifice_draw_batch.rs"]
mod sacrifice_draw_batch;

#[path = "scenario/sac_lands_cc_batch.rs"]
mod sac_lands_cc_batch;

#[path = "scenario/investigate_lands_batch.rs"]
mod investigate_lands_batch;

#[path = "scenario/artifact_lands_bridge_batch.rs"]
mod artifact_lands_bridge_batch;

#[path = "scenario/etb_edict_batch.rs"]
mod etb_edict_batch;

#[path = "scenario/etb_cant_block_batch.rs"]
mod etb_cant_block_batch;

#[path = "scenario/etb_draw_lose_life_batch.rs"]
mod etb_draw_lose_life_batch;

#[path = "scenario/etb_basic_search_tapped_batch.rs"]
mod etb_basic_search_tapped_batch;

#[path = "scenario/flying_neg_pump_batch.rs"]
mod flying_neg_pump_batch;

#[path = "scenario/aura_pump_haste_batch.rs"]
mod aura_pump_haste_batch;

#[path = "scenario/flying_any_mana_batch.rs"]
mod flying_any_mana_batch;

#[path = "scenario/equipment_haste_batch.rs"]
mod equipment_haste_batch;

#[path = "scenario/mana_target_pump_batch.rs"]
mod mana_target_pump_batch;

#[path = "scenario/haste_self_pump_batch.rs"]
mod haste_self_pump_batch;

#[path = "scenario/trample_self_pump_batch.rs"]
mod trample_self_pump_batch;

#[path = "scenario/naturalize_lifegain_batch.rs"]
mod naturalize_lifegain_batch;

#[path = "scenario/damage_creature_lifegain_batch.rs"]
mod damage_creature_lifegain_batch;

#[path = "scenario/prevention_shield_batch.rs"]
mod prevention_shield_batch;

#[path = "scenario/etb_vanilla_tokens_batch.rs"]
mod etb_vanilla_tokens_batch;

#[path = "scenario/tri_mana_obelisks_batch.rs"]
mod tri_mana_obelisks_batch;

#[path = "scenario/sac_creature_three_batch.rs"]
mod sac_creature_three_batch;

#[path = "scenario/blocks_pump_batch.rs"]
mod blocks_pump_batch;

#[path = "scenario/becomes_target_sacrifice_batch.rs"]
mod becomes_target_sacrifice_batch;

#[path = "scenario/flying_grant_activated_batch.rs"]
mod flying_grant_activated_batch;

#[path = "scenario/unblockable_power_two_batch.rs"]
mod unblockable_power_two_batch;

#[path = "scenario/horizon_canopy_cycle_batch.rs"]
mod horizon_canopy_cycle_batch;

#[path = "scenario/slow_lands_batch.rs"]
mod slow_lands_batch;

#[path = "scenario/fast_lands_batch.rs"]
mod fast_lands_batch;

#[path = "scenario/desert_cycling_batch.rs"]
mod desert_cycling_batch;

#[path = "scenario/botanical_plaza_batch.rs"]
mod botanical_plaza_batch;

#[path = "scenario/sac_creature_self_pump_batch.rs"]
mod sac_creature_self_pump_batch;

#[path = "scenario/cameo_artifacts_batch.rs"]
mod cameo_artifacts_batch;

#[path = "scenario/sliver_anthem_controlled_batch.rs"]
mod sliver_anthem_controlled_batch;

#[path = "scenario/abandoned_outpost_batch.rs"]
mod abandoned_outpost_batch;

#[path = "scenario/pain_taplands_batch.rs"]
mod pain_taplands_batch;

#[path = "scenario/cluestones_batch.rs"]
mod cluestones_batch;

#[path = "scenario/lockets_batch.rs"]
mod lockets_batch;

#[path = "scenario/banners_batch.rs"]
mod banners_batch;

#[path = "scenario/other_anthems_batch.rs"]
mod other_anthems_batch;

#[path = "scenario/flying_once_pump_batch.rs"]
mod flying_once_pump_batch;

#[path = "scenario/etb_lose_life_flyers_batch.rs"]
mod etb_lose_life_flyers_batch;

#[path = "scenario/etb_pump_flying_batch.rs"]
mod etb_pump_flying_batch;

#[path = "scenario/mill_two_batch.rs"]
mod mill_two_batch;

#[path = "scenario/blocked_by_power_two_batch.rs"]
mod blocked_by_power_two_batch;

#[path = "scenario/max_one_blocker_batch.rs"]
mod max_one_blocker_batch;

#[path = "scenario/counter_typed_spells_batch.rs"]
mod counter_typed_spells_batch;

#[path = "scenario/graveyard_type_recursion_batch.rs"]
mod graveyard_type_recursion_batch;

#[path = "scenario/bounce_spells_batch.rs"]
mod bounce_spells_batch;

#[path = "scenario/etb_freeze_batch.rs"]
mod etb_freeze_batch;

#[path = "scenario/dies_destroy_land_batch.rs"]
mod dies_destroy_land_batch;

#[path = "scenario/graveyard_to_top_batch.rs"]
mod graveyard_to_top_batch;

#[path = "scenario/look_three_batch.rs"]
mod look_three_batch;

#[path = "scenario/team_counters_batch.rs"]
mod team_counters_batch;

#[path = "scenario/keyword_only_batch.rs"]
mod keyword_only_batch;

#[path = "scenario/multi_mana_producers_batch.rs"]
mod multi_mana_producers_batch;

#[path = "scenario/double_strike_grants_batch.rs"]
mod double_strike_grants_batch;

#[path = "scenario/x_pumps_batch.rs"]
mod x_pumps_batch;

#[path = "scenario/draw_two_lose_two_batch.rs"]
mod draw_two_lose_two_batch;

#[path = "scenario/attack_tap_batch.rs"]
mod attack_tap_batch;

#[path = "scenario/untap_self_batch.rs"]
mod untap_self_batch;

#[path = "scenario/sac_artifact_pump_batch.rs"]
mod sac_artifact_pump_batch;

#[path = "scenario/q29_sac_artifact_ping_batch.rs"]
mod q29_sac_artifact_ping_batch;

#[path = "scenario/q29_dies_another_counter_batch.rs"]
mod q29_dies_another_counter_batch;

#[path = "scenario/q29_attack_may_tap_batch.rs"]
mod q29_attack_may_tap_batch;

#[path = "scenario/q29_target_sacrifice_batch.rs"]
mod q29_target_sacrifice_batch;

#[path = "scenario/q29_snow_basics_batch.rs"]
mod q29_snow_basics_batch;

#[path = "scenario/q29_ally_counter_batch.rs"]
mod q29_ally_counter_batch;

#[path = "scenario/q29_opponent_shrink_batch.rs"]
mod q29_opponent_shrink_batch;

#[path = "scenario/q29_destroy_islands_batch.rs"]
mod q29_destroy_islands_batch;

#[path = "scenario/q29_search_top_lose_two_batch.rs"]
mod q29_search_top_lose_two_batch;

#[path = "scenario/q30_counter_draw_batch.rs"]
mod q30_counter_draw_batch;

#[path = "scenario/q30_destroy_creature_filtered_batch.rs"]
mod q30_destroy_creature_filtered_batch;

#[path = "scenario/q30_free_sac_outlets_batch.rs"]
mod q30_free_sac_outlets_batch;

#[path = "scenario/q30_tap_looters_batch.rs"]
mod q30_tap_looters_batch;

#[path = "scenario/q30_protection_remnants_batch.rs"]
mod q30_protection_remnants_batch;

#[path = "scenario/q30_no_flying_block_batch.rs"]
mod q30_no_flying_block_batch;

#[path = "scenario/q30_etb_naturalize_batch.rs"]
mod q30_etb_naturalize_batch;

#[path = "scenario/q30_etb_bounce_batch.rs"]
mod q30_etb_bounce_batch;

#[path = "scenario/q30_exile_creature_filtered_batch.rs"]
mod q30_exile_creature_filtered_batch;

#[path = "scenario/q31_checklands_batch.rs"]
mod q31_checklands_batch;

#[path = "scenario/q31_bounce_lands_batch.rs"]
mod q31_bounce_lands_batch;

#[path = "scenario/q31_turbulent_lands_batch.rs"]
mod q31_turbulent_lands_batch;

#[path = "scenario/q31_sphere_lands_batch.rs"]
mod q31_sphere_lands_batch;

#[path = "scenario/q31_metalcraft_batch.rs"]
mod q31_metalcraft_batch;

#[path = "scenario/q31_heroic_counters_batch.rs"]
mod q31_heroic_counters_batch;

#[path = "scenario/q31_battle_cry_batch.rs"]
mod q31_battle_cry_batch;

#[path = "scenario/q31_treasure_loot_batch.rs"]
mod q31_treasure_loot_batch;

#[path = "scenario/q31_graveyard_top_draw_batch.rs"]
mod q31_graveyard_top_draw_batch;

#[path = "scenario/q32_diamond_artifacts_batch.rs"]
mod q32_diamond_artifacts_batch;

#[path = "scenario/q32_ramos_artifacts_batch.rs"]
mod q32_ramos_artifacts_batch;

#[path = "scenario/q32_elder_lands_batch.rs"]
mod q32_elder_lands_batch;

#[path = "scenario/q32_crystal_cycle_batch.rs"]
mod q32_crystal_cycle_batch;

#[path = "scenario/q32_plus_minus_auras_batch.rs"]
mod q32_plus_minus_auras_batch;

#[path = "scenario/q32_self_sac_ping_batch.rs"]
mod q32_self_sac_ping_batch;

#[path = "scenario/q32_activated_lifegain_batch.rs"]
mod q32_activated_lifegain_batch;

#[path = "scenario/q32_flying_untap_batch.rs"]
mod q32_flying_untap_batch;

#[path = "scenario/q32_untap_pump_batch.rs"]
mod q32_untap_pump_batch;

#[path = "scenario/q33_upkeep_damage_batch.rs"]
mod q33_upkeep_damage_batch;

#[path = "scenario/q33_lifegain_counter_batch.rs"]
mod q33_lifegain_counter_batch;

#[path = "scenario/q33_soul_warden_batch.rs"]
mod q33_soul_warden_batch;

#[path = "scenario/q33_etb_team_counter_batch.rs"]
mod q33_etb_team_counter_batch;

#[path = "scenario/q33_graveyard_self_return_batch.rs"]
mod q33_graveyard_self_return_batch;

#[path = "scenario/q33_cost_reduction_batch.rs"]
mod q33_cost_reduction_batch;

#[path = "scenario/q33_creature_mana_abilities_batch.rs"]
mod q33_creature_mana_abilities_batch;

#[path = "scenario/q33_tapland_remnants_batch.rs"]
mod q33_tapland_remnants_batch;

#[path = "scenario/q33_keyword_only_remnants_batch.rs"]
mod q33_keyword_only_remnants_batch;

#[path = "scenario/q34_shrink_spells_batch.rs"]
mod q34_shrink_spells_batch;

#[path = "scenario/q34_prevention_shields_batch.rs"]
mod q34_prevention_shields_batch;

#[path = "scenario/q34_targeted_lifegain_batch.rs"]
mod q34_targeted_lifegain_batch;

#[path = "scenario/q34_death_shrink_batch.rs"]
mod q34_death_shrink_batch;

#[path = "scenario/q34_death_life_loss_batch.rs"]
mod q34_death_life_loss_batch;

#[path = "scenario/q34_blocked_pump_batch.rs"]
mod q34_blocked_pump_batch;

#[path = "scenario/q34_power_evasion_batch.rs"]
mod q34_power_evasion_batch;

#[path = "scenario/q34_during_turn_pump_batch.rs"]
mod q34_during_turn_pump_batch;

#[path = "scenario/q34_self_first_strike_batch.rs"]
mod q34_self_first_strike_batch;

#[path = "scenario/q35_prevent_creature_batch.rs"]
mod q35_prevent_creature_batch;

#[path = "scenario/q35_trample_pump_batch.rs"]
mod q35_trample_pump_batch;

#[path = "scenario/q35_self_first_strike_batch.rs"]
mod q35_self_first_strike_batch;

#[path = "scenario/q35_target_first_strike_batch.rs"]
mod q35_target_first_strike_batch;

#[path = "scenario/q35_cant_block_batch.rs"]
mod q35_cant_block_batch;

#[path = "scenario/q35_campus_lands_batch.rs"]
mod q35_campus_lands_batch;

#[path = "scenario/q35_reach_pump_batch.rs"]
mod q35_reach_pump_batch;

#[path = "scenario/q35_two_target_pump_batch.rs"]
mod q35_two_target_pump_batch;

#[path = "scenario/q35_double_pump_shrink_batch.rs"]
mod q35_double_pump_shrink_batch;

#[path = "scenario/q36_pump_scry_batch.rs"]
mod q36_pump_scry_batch;

#[path = "scenario/q36_shrink_scry_batch.rs"]
mod q36_shrink_scry_batch;

#[path = "scenario/q36_damage_scry_batch.rs"]
mod q36_damage_scry_batch;

#[path = "scenario/q36_etb_mill_batch.rs"]
mod q36_etb_mill_batch;

#[path = "scenario/q36_team_haste_batch.rs"]
mod q36_team_haste_batch;

#[path = "scenario/q36_self_deathtouch_batch.rs"]
mod q36_self_deathtouch_batch;

#[path = "scenario/q36_pump_fight_batch.rs"]
mod q36_pump_fight_batch;

#[path = "scenario/q36_untap_reach_pump_batch.rs"]
mod q36_untap_reach_pump_batch;

#[path = "scenario/q36_self_unblockable_batch.rs"]
mod q36_self_unblockable_batch;

#[path = "scenario/q37_panorama_lands_batch.rs"]
mod q37_panorama_lands_batch;

#[path = "scenario/q37_cycling_fetch_lands_batch.rs"]
mod q37_cycling_fetch_lands_batch;

#[path = "scenario/q37_prevention_activated_batch.rs"]
mod q37_prevention_activated_batch;

#[path = "scenario/q37_self_keyword_activated_batch.rs"]
mod q37_self_keyword_activated_batch;

#[path = "scenario/q37_target_keyword_activated_batch.rs"]
mod q37_target_keyword_activated_batch;

#[path = "scenario/q37_pump_keyword_batch.rs"]
mod q37_pump_keyword_batch;

#[path = "scenario/q37_grant_keyword_batch.rs"]
mod q37_grant_keyword_batch;

#[path = "scenario/q37_landfall_keyword_batch.rs"]
mod q37_landfall_keyword_batch;

#[path = "scenario/q37_tap_keyword_activated_batch.rs"]
mod q37_tap_keyword_activated_batch;

#[path = "scenario/q38_creature_player_sweep_batch.rs"]
mod q38_creature_player_sweep_batch;

#[path = "scenario/q38_hand_damage_batch.rs"]
mod q38_hand_damage_batch;

#[path = "scenario/q38_flyer_damage_batch.rs"]
mod q38_flyer_damage_batch;

#[path = "scenario/q38_flyer_sweep_batch.rs"]
mod q38_flyer_sweep_batch;

#[path = "scenario/q38_attacking_sweep_batch.rs"]
mod q38_attacking_sweep_batch;

#[path = "scenario/q38_spiketail_counters_batch.rs"]
mod q38_spiketail_counters_batch;

#[path = "scenario/q38_tap_power_batch.rs"]
mod q38_tap_power_batch;

#[path = "scenario/q38_mountain_damage_batch.rs"]
mod q38_mountain_damage_batch;

#[path = "scenario/q38_aura_pump_batch.rs"]
mod q38_aura_pump_batch;

#[path = "scenario/q39_aura_static_keyword_batch.rs"]
mod q39_aura_static_keyword_batch;

#[path = "scenario/q39_equipment_static_keyword_batch.rs"]
mod q39_equipment_static_keyword_batch;

#[path = "scenario/q39_land_etb_target_batch.rs"]
mod q39_land_etb_target_batch;

#[path = "scenario/q39_draw_discard_batch.rs"]
mod q39_draw_discard_batch;

#[path = "scenario/q39_destroy_gain_life_batch.rs"]
mod q39_destroy_gain_life_batch;

#[path = "scenario/q39_exile_simple_batch.rs"]
mod q39_exile_simple_batch;

#[path = "scenario/q39_counter_rider_batch.rs"]
mod q39_counter_rider_batch;

#[path = "scenario/q39_tap_ping_batch.rs"]
mod q39_tap_ping_batch;

#[path = "scenario/q39_targeted_utility_lands_batch.rs"]
mod q39_targeted_utility_lands_batch;

#[path = "scenario/q40_look_choose_hand_batch.rs"]
mod q40_look_choose_hand_batch;

#[path = "scenario/q40_etb_look_choose_batch.rs"]
mod q40_etb_look_choose_batch;

#[path = "scenario/q40_etb_surveil_batch.rs"]
mod q40_etb_surveil_batch;

#[path = "scenario/q40_remaining_cohorts_batch.rs"]
mod q40_remaining_cohorts_batch;

#[path = "scenario/q41_tutor_batch.rs"]
mod q41_tutor_batch;

#[path = "scenario/q41_static_keyword_batch.rs"]
mod q41_static_keyword_batch;

#[path = "scenario/q41_etb_spell_batch.rs"]
mod q41_etb_spell_batch;

#[path = "scenario/q41_activated_batch.rs"]
mod q41_activated_batch;

#[path = "scenario/q42_cycling_keyword_batch.rs"]
mod q42_cycling_keyword_batch;

#[path = "scenario/q42_regenerate_self_batch.rs"]
mod q42_regenerate_self_batch;

#[path = "scenario/q42_landfall_pump_batch.rs"]
mod q42_landfall_pump_batch;

#[path = "scenario/q42_cast_trigger_pump_batch.rs"]
mod q42_cast_trigger_pump_batch;

#[path = "scenario/q42_explore_etb_batch.rs"]
mod q42_explore_etb_batch;

#[path = "scenario/q42_combat_damage_counter_batch.rs"]
mod q42_combat_damage_counter_batch;

#[path = "scenario/q42_activated_self_pump_batch.rs"]
mod q42_activated_self_pump_batch;

#[path = "scenario/q42_attacking_pump_batch.rs"]
mod q42_attacking_pump_batch;

#[path = "scenario/q42_pump_keyword_batch.rs"]
mod q42_pump_keyword_batch;

#[path = "scenario/q43_aura_pump_batch.rs"]
mod q43_aura_pump_batch;

#[path = "scenario/q43_goblin_tokens_batch.rs"]
mod q43_goblin_tokens_batch;

#[path = "scenario/q43_activated_target_pump_batch.rs"]
mod q43_activated_target_pump_batch;

#[path = "scenario/q43_convoke_pump_batch.rs"]
mod q43_convoke_pump_batch;

#[path = "scenario/q43_power_unblockable_batch.rs"]
mod q43_power_unblockable_batch;

#[path = "scenario/q43_activated_self_pump_batch.rs"]
mod q43_activated_self_pump_batch;

#[path = "scenario/q43_discard_spells_batch.rs"]
mod q43_discard_spells_batch;

#[path = "scenario/q43_etb_counter_target_batch.rs"]
mod q43_etb_counter_target_batch;

#[path = "scenario/q43_order_pump_batch.rs"]
mod q43_order_pump_batch;

#[path = "scenario/q44_cohorts_batch.rs"]
mod q44_cohorts_batch;

#[path = "scenario/q45_cohorts_batch.rs"]
mod q45_cohorts_batch;

#[path = "scenario/q46_cohorts_batch.rs"]
mod q46_cohorts_batch;

#[path = "scenario/q47_cohorts_batch.rs"]
mod q47_cohorts_batch;

#[path = "scenario/q48_cohorts_batch.rs"]
mod q48_cohorts_batch;

#[path = "scenario/q49_cohorts_batch.rs"]
mod q49_cohorts_batch;

#[path = "scenario/q49_batch_b.rs"]
mod q49_batch_b;

#[path = "scenario/q49_batch_c.rs"]
mod q49_batch_c;

#[path = "scenario/q50_cohorts_batch.rs"]
mod q50_cohorts_batch;

#[path = "scenario/q51_cohorts_batch.rs"]
mod q51_cohorts_batch;

#[path = "scenario/q52_cohorts_batch.rs"]
mod q52_cohorts_batch;
#[path = "scenario/q53_batch_a.rs"]
mod q53_batch_a;
#[path = "scenario/q53_batch_b.rs"]
mod q53_batch_b;
#[path = "scenario/q53_batch_c.rs"]
mod q53_batch_c;

#[path = "scenario/q54_batch_a.rs"]
mod q54_batch_a;

#[path = "scenario/q54_batch_b.rs"]
mod q54_batch_b;

#[path = "scenario/q54_batch_c.rs"]
mod q54_batch_c;

#[path = "scenario/q55_batch_a.rs"]
mod q55_batch_a;

#[path = "scenario/q55_batch_b.rs"]
mod q55_batch_b;

#[path = "scenario/q55_batch_c.rs"]
mod q55_batch_c;

#[path = "scenario/q56_batch_a.rs"]
mod q56_batch_a;

#[path = "scenario/q56_batch_b.rs"]
mod q56_batch_b;

#[path = "scenario/q56_batch_c.rs"]
mod q56_batch_c;

#[path = "scenario/battlebond_lands_batch.rs"]
mod battlebond_lands_batch;

#[path = "scenario/q57_batch_a.rs"]
mod q57_batch_a;

#[path = "scenario/q58_batch_a.rs"]
mod q58_batch_a;

#[path = "scenario/q59_batch_a.rs"]
mod q59_batch_a;

#[path = "scenario/q60_batch_a.rs"]
mod q60_batch_a;

#[path = "scenario/q61_batch_a.rs"]
mod q61_batch_a;

#[path = "scenario/q62_batch_a.rs"]
mod q62_batch_a;

#[path = "scenario/q63_batch_a.rs"]
mod q63_batch_a;

#[path = "scenario/q64_batch_a.rs"]
mod q64_batch_a;

#[path = "scenario/q65_batch_a.rs"]
mod q65_batch_a;

#[path = "scenario/q66_batch_a.rs"]
mod q66_batch_a;

#[path = "scenario/q67_batch_a.rs"]
mod q67_batch_a;

#[path = "scenario/q68_batch_a.rs"]
mod q68_batch_a;

#[path = "scenario/q69_batch_a.rs"]
mod q69_batch_a;

#[path = "scenario/q70_batch_a.rs"]
mod q70_batch_a;

#[path = "scenario/q71_batch_a.rs"]
mod q71_batch_a;

#[path = "scenario/q72_batch_a.rs"]
mod q72_batch_a;

#[path = "scenario/q73_batch_a.rs"]
mod q73_batch_a;

#[path = "scenario/q74_cycling_control.rs"]
mod q74_cycling_control;

#[path = "scenario/q74_flashback_utility.rs"]
mod q74_flashback_utility;

#[path = "scenario/q74_scry_riders.rs"]
mod q74_scry_riders;

#[path = "scenario/q75_treasure_riders.rs"]
mod q75_treasure_riders;

#[path = "scenario/q75_proliferate_riders.rs"]
mod q75_proliferate_riders;

#[path = "scenario/q75_surveil_cantrips.rs"]
mod q75_surveil_cantrips;

#[path = "scenario/q76_sliver_keywords.rs"]
mod q76_sliver_keywords;

#[path = "scenario/q76_subtype_lords.rs"]
mod q76_subtype_lords;

#[path = "scenario/q76_activated_draw.rs"]
mod q76_activated_draw;

#[path = "scenario/q77_quality_removal.rs"]
mod q77_quality_removal;

#[path = "scenario/q77_land_sac_life.rs"]
mod q77_land_sac_life;

#[path = "scenario/q77_sac_artifact_destroy.rs"]
mod q77_sac_artifact_destroy;

#[path = "scenario/q78_ritual_mana.rs"]
mod q78_ritual_mana;

#[path = "scenario/q78_attack_removal_rider.rs"]
mod q78_attack_removal_rider;

#[path = "scenario/q78_team_untap.rs"]
mod q78_team_untap;

#[path = "scenario/q79_gain_life_drain.rs"]
mod q79_gain_life_drain;

#[path = "scenario/q79_cast_damage.rs"]
mod q79_cast_damage;

#[path = "scenario/q79_counter_riders.rs"]
mod q79_counter_riders;

#[path = "scenario/q80_sliver_pump.rs"]
mod q80_sliver_pump;

#[path = "scenario/q80_protection_keywords.rs"]
mod q80_protection_keywords;

#[path = "scenario/q80_kicker_spells.rs"]
mod q80_kicker_spells;

#[path = "scenario/q81_etb_target_pump.rs"]
mod q81_etb_target_pump;

#[path = "scenario/q81_exile_nonland_rider.rs"]
mod q81_exile_nonland_rider;

#[path = "scenario/q81_untap_team_rider.rs"]
mod q81_untap_team_rider;

#[path = "scenario/q82_etb_tap_riders.rs"]
mod q82_etb_tap_riders;

#[path = "scenario/q82_etb_stun_riders.rs"]
mod q82_etb_stun_riders;

#[path = "scenario/q82_etb_food_riders.rs"]
mod q82_etb_food_riders;

#[path = "scenario/q83_artifact_death_draw.rs"]
mod q83_artifact_death_draw;

#[path = "scenario/q83_heroic_counter.rs"]
mod q83_heroic_counter;

#[path = "scenario/q83_etb_lose_life.rs"]
mod q83_etb_lose_life;

#[path = "scenario/q84_etb_scry_riders.rs"]
mod q84_etb_scry_riders;

#[path = "scenario/q84_dies_draw_riders.rs"]
mod q84_dies_draw_riders;

#[path = "scenario/q84_etb_gain_life_riders.rs"]
mod q84_etb_gain_life_riders;

#[path = "scenario/q85_batch_a.rs"]
mod q85_batch_a;

#[path = "scenario/q86_batch_a.rs"]
mod q86_batch_a;

#[path = "scenario/q86_batch_b.rs"]
mod q86_batch_b;

#[path = "scenario/q86_batch_c.rs"]
mod q86_batch_c;

#[path = "scenario/issue_535_bounty_hunter.rs"]
mod issue_535_bounty_hunter;
#[path = "scenario/issue_536_heroes_for_hire.rs"]
mod issue_536_heroes_for_hire;

#[path = "scenario/issue_409_combat_damage_immunity.rs"]
mod issue_409_combat_damage_immunity;
#[path = "scenario/issue_516_snow_mana.rs"]
mod issue_516_snow_mana;
#[path = "scenario/issue_538_depletion_lands.rs"]
mod issue_538_depletion_lands;
#[path = "scenario/issue_539_mana_rider_replacement_order.rs"]
mod issue_539_mana_rider_replacement_order;
#[path = "scenario/issue_540_char_rumbler.rs"]
mod issue_540_char_rumbler;
#[path = "scenario/issue_542_static_combat_prevention.rs"]
mod issue_542_static_combat_prevention;

#[path = "scenario/q87_batch_a.rs"]
mod q87_batch_a;

#[path = "scenario/q88_batch_a.rs"]
mod q88_batch_a;

#[path = "scenario/q89_batch_a.rs"]
mod q89_batch_a;

#[path = "scenario/q90_batch_a.rs"]
mod q90_batch_a;

#[path = "scenario/q91_batch_a.rs"]
mod q91_batch_a;

#[path = "scenario/q92_batch_a.rs"]
mod q92_batch_a;

#[path = "scenario/q93_batch_a.rs"]
mod q93_batch_a;

#[path = "scenario/q94_batch_a.rs"]
mod q94_batch_a;

#[path = "scenario/q95_batch_a.rs"]
mod q95_batch_a;

#[path = "scenario/q96_batch_a.rs"]
mod q96_batch_a;

#[path = "scenario/q97_batch_a.rs"]
mod q97_batch_a;

#[path = "scenario/q97_batch_b.rs"]
mod q97_batch_b;

#[path = "scenario/q97_batch_c.rs"]
mod q97_batch_c;

#[path = "scenario/q98_batch_a.rs"]
mod q98_batch_a;

#[path = "scenario/q98_batch_b.rs"]
mod q98_batch_b;

#[path = "scenario/q98_batch_c.rs"]
mod q98_batch_c;

#[path = "scenario/q99_batch_a.rs"]
mod q99_batch_a;

#[path = "scenario/q99_batch_b.rs"]
mod q99_batch_b;

#[path = "scenario/q99_batch_c.rs"]
mod q99_batch_c;

#[path = "scenario/q100_batch_a.rs"]
mod q100_batch_a;

#[path = "scenario/q100_batch_b.rs"]
mod q100_batch_b;

#[path = "scenario/q100_batch_c.rs"]
mod q100_batch_c;

#[path = "scenario/q101_batch_a.rs"]
mod q101_batch_a;

#[path = "scenario/q101_batch_b.rs"]
mod q101_batch_b;

#[path = "scenario/q101_batch_c.rs"]
mod q101_batch_c;

#[path = "scenario/issue_306_extra_land_plays_this_turn.rs"]
mod issue_306_extra_land_plays_this_turn;
#[path = "scenario/issue_356_stack_departures.rs"]
mod issue_356_stack_departures;

#[path = "scenario/odyssey_eggs.rs"]
mod odyssey_eggs;

#[path = "scenario/chosen_mana.rs"]
mod chosen_mana;

#[path = "scenario/blink.rs"]
mod blink;

#[path = "scenario/players_matching_count.rs"]
mod players_matching_count;

#[path = "scenario/each_player_who.rs"]
mod each_player_who;

#[path = "scenario/multikicker_colored_fee.rs"]
mod multikicker_colored_fee;

#[path = "scenario/issue_559_ability_source_library_top.rs"]
mod issue_559_ability_source_library_top;

#[path = "scenario/issue_559_shadow.rs"]
mod issue_559_shadow;

#[path = "scenario/issue_420_spell_cast_prohibitions.rs"]
mod issue_420_spell_cast_prohibitions;

#[path = "scenario/issue_561_attacking_self_statics.rs"]
mod issue_561_attacking_self_statics;

#[path = "scenario/issue_330_graveyard_replacement.rs"]
mod issue_330_graveyard_replacement;
#[path = "scenario/issue_330_leylines.rs"]
mod issue_330_leylines;
#[path = "scenario/issue_422_keyword_cost_contributions.rs"]
mod issue_422_keyword_cost_contributions;

#[path = "scenario/issue_308_speed.rs"]
mod issue_308_speed;
#[path = "scenario/issue_366_graveyard_keywords.rs"]
mod issue_366_graveyard_keywords;

#[path = "scenario/issue_304_roles.rs"]
mod issue_304_roles;
#[path = "scenario/q102_batch_a.rs"]
mod q102_batch_a;

#[path = "scenario/q102_batch_b.rs"]
mod q102_batch_b;

#[path = "scenario/q102_batch_c.rs"]
mod q102_batch_c;

#[path = "scenario/q103_batch_a.rs"]
mod q103_batch_a;

#[path = "scenario/q104_batch_a.rs"]
mod q104_batch_a;

#[path = "scenario/q105_batch_a.rs"]
mod q105_batch_a;

#[path = "scenario/q105_batch_b.rs"]
mod q105_batch_b;

#[path = "scenario/q105_batch_c.rs"]
mod q105_batch_c;

#[path = "scenario/q106_batch_a.rs"]
mod q106_batch_a;

#[path = "scenario/q107_batch_a.rs"]
mod q107_batch_a;

#[path = "scenario/q108_batch_a.rs"]
mod q108_batch_a;

#[path = "scenario/q108_batch_b.rs"]
mod q108_batch_b;

#[path = "scenario/q108_batch_c.rs"]
mod q108_batch_c;

#[path = "scenario/q109_batch_a.rs"]
mod q109_batch_a;

#[path = "scenario/q109_batch_b.rs"]
mod q109_batch_b;

#[path = "scenario/q109_batch_c.rs"]
mod q109_batch_c;

#[path = "scenario/q110_batch_a.rs"]
mod q110_batch_a;

#[path = "scenario/q110_batch_b.rs"]
mod q110_batch_b;

#[path = "scenario/q110_batch_c.rs"]
mod q110_batch_c;

#[path = "scenario/q111_batch_a.rs"]
mod q111_batch_a;

#[path = "scenario/q112_batch_a.rs"]
mod q112_batch_a;

#[path = "scenario/q113_batch_a.rs"]
mod q113_batch_a;

#[path = "scenario/q104_batch_b.rs"]
mod q104_batch_b;

#[path = "scenario/q104_batch_c.rs"]
mod q104_batch_c;

#[path = "scenario/q103_batch_b.rs"]
mod q103_batch_b;

#[path = "scenario/q103_batch_c.rs"]
mod q103_batch_c;

#[path = "scenario/q114_batch_a.rs"]
mod q114_batch_a;

#[path = "scenario/q115_batch_a.rs"]
mod q115_batch_a;

#[path = "scenario/q116_batch_a.rs"]
mod q116_batch_a;

#[path = "scenario/q117_batch_a.rs"]
mod q117_batch_a;

#[path = "scenario/q118_batch_a.rs"]
mod q118_batch_a;

#[path = "scenario/q119_batch_a.rs"]
mod q119_batch_a;

#[path = "scenario/q120_batch_a.rs"]
mod q120_batch_a;

#[path = "scenario/q121_batch_a.rs"]
mod q121_batch_a;

#[path = "scenario/q122_batch_a.rs"]
mod q122_batch_a;

#[path = "scenario/q123_batch_a.rs"]
mod q123_batch_a;

#[path = "scenario/q124_batch_a.rs"]
mod q124_batch_a;

#[path = "scenario/q125_batch_a.rs"]
mod q125_batch_a;

#[path = "scenario/q126_batch_a.rs"]
mod q126_batch_a;

#[path = "scenario/q127_batch_a.rs"]
mod q127_batch_a;

#[path = "scenario/q128_batch_a.rs"]
mod q128_batch_a;

#[path = "scenario/q129_batch_a.rs"]
mod q129_batch_a;
#[path = "scenario/q130_batch_a.rs"]
mod q130_batch_a;

#[path = "scenario/q131_batch_a.rs"]
mod q131_batch_a;

#[path = "scenario/q132_batch_a.rs"]
mod q132_batch_a;

#[path = "scenario/q133_batch_a.rs"]
mod q133_batch_a;

#[path = "scenario/q134_batch_a.rs"]
mod q134_batch_a;

#[path = "scenario/q135_batch_a.rs"]
mod q135_batch_a;

#[path = "scenario/q136_batch_a.rs"]
mod q136_batch_a;

#[path = "scenario/q137_batch_a.rs"]
mod q137_batch_a;

#[path = "scenario/q138_batch_a.rs"]
mod q138_batch_a;

#[path = "scenario/q139_batch_a.rs"]
mod q139_batch_a;

#[path = "scenario/q140_batch_a.rs"]
mod q140_batch_a;

#[path = "scenario/q141_batch_a.rs"]
mod q141_batch_a;

#[path = "scenario/q142_batch_a.rs"]
mod q142_batch_a;

#[path = "scenario/q143_batch_a.rs"]
mod q143_batch_a;

#[path = "scenario/q144_batch_a.rs"]
mod q144_batch_a;

#[path = "scenario/q145_batch_a.rs"]
mod q145_batch_a;

#[path = "scenario/q146_batch_a.rs"]
mod q146_batch_a;

#[path = "scenario/q147_batch_a.rs"]
mod q147_batch_a;

#[path = "scenario/q148_batch_a.rs"]
mod q148_batch_a;

#[path = "scenario/q148_batch_b.rs"]
mod q148_batch_b;

#[path = "scenario/q148_batch_c.rs"]
mod q148_batch_c;

#[path = "scenario/q149_batch_a.rs"]
mod q149_batch_a;

#[path = "scenario/q149_batch_b.rs"]
mod q149_batch_b;

#[path = "scenario/q149_batch_c.rs"]
mod q149_batch_c;

#[path = "scenario/q150_batch_a.rs"]
mod q150_batch_a;

#[path = "scenario/q150_batch_b.rs"]
mod q150_batch_b;

#[path = "scenario/q150_batch_c.rs"]
mod q150_batch_c;

#[path = "scenario/q151_batch_a.rs"]
mod q151_batch_a;

#[path = "scenario/q151_batch_b.rs"]
mod q151_batch_b;

#[path = "scenario/q151_batch_c.rs"]
mod q151_batch_c;

#[path = "scenario/q152_batch_a.rs"]
mod q152_batch_a;

#[path = "scenario/q152_batch_b.rs"]
mod q152_batch_b;

#[path = "scenario/q152_batch_c.rs"]
mod q152_batch_c;

#[path = "scenario/q153_batch_a.rs"]
mod q153_batch_a;

#[path = "scenario/q153_batch_b.rs"]
mod q153_batch_b;

#[path = "scenario/q155_batch_a.rs"]
mod q155_batch_a;

#[path = "scenario/q155_batch_b.rs"]
mod q155_batch_b;

#[path = "scenario/q155_batch_c.rs"]
mod q155_batch_c;

#[path = "scenario/q156_batch_a.rs"]
mod q156_batch_a;

#[path = "scenario/q157_batch_a.rs"]
mod q157_batch_a;

#[path = "scenario/q158_batch_a.rs"]
mod q158_batch_a;

#[path = "scenario/q159_batch_a.rs"]
mod q159_batch_a;

#[path = "scenario/q160_batch_a.rs"]
mod q160_batch_a;

#[path = "scenario/q161_batch_a.rs"]
mod q161_batch_a;

#[path = "scenario/q162_batch_a.rs"]
mod q162_batch_a;

#[path = "scenario/q163_batch_a.rs"]
mod q163_batch_a;

#[path = "scenario/q164_batch_a.rs"]
mod q164_batch_a;

#[path = "scenario/q165_batch_a.rs"]
mod q165_batch_a;

#[path = "scenario/q166_batch_a.rs"]
mod q166_batch_a;

#[path = "scenario/q167_batch_a.rs"]
mod q167_batch_a;

#[path = "scenario/q168_batch_a.rs"]
mod q168_batch_a;

#[path = "scenario/q169_batch_a.rs"]
mod q169_batch_a;

#[path = "scenario/q170_batch_a.rs"]
mod q170_batch_a;

#[path = "scenario/q171_batch_a.rs"]
mod q171_batch_a;

#[path = "scenario/q172_batch_a.rs"]
mod q172_batch_a;

#[path = "scenario/q173_batch_a.rs"]
mod q173_batch_a;

#[path = "scenario/q174_batch_a.rs"]
mod q174_batch_a;

#[path = "scenario/q175_batch_a.rs"]
mod q175_batch_a;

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

#[path = "scenario/q181_batch_a.rs"]
mod q181_batch_a;

#[path = "scenario/q182_batch_a.rs"]
mod q182_batch_a;

#[path = "scenario/q183_batch_a.rs"]
mod q183_batch_a;

#[path = "scenario/q184_batch_a.rs"]
mod q184_batch_a;

#[path = "scenario/q185_batch_a.rs"]
mod q185_batch_a;

#[path = "scenario/q186_batch_a.rs"]
mod q186_batch_a;

#[path = "scenario/q187_batch_a.rs"]
mod q187_batch_a;

#[path = "scenario/q188_batch_a.rs"]
mod q188_batch_a;

#[path = "scenario/q189_batch_a.rs"]
mod q189_batch_a;

#[path = "scenario/q190_batch_a.rs"]
mod q190_batch_a;

#[path = "scenario/q191_batch_a.rs"]
mod q191_batch_a;

#[path = "scenario/q192_batch_a.rs"]
mod q192_batch_a;

#[path = "scenario/q193_batch_a.rs"]
mod q193_batch_a;

#[path = "scenario/q194_batch_a.rs"]
mod q194_batch_a;

#[path = "scenario/q195_batch_a.rs"]
mod q195_batch_a;

#[path = "scenario/q196_batch_a.rs"]
mod q196_batch_a;

#[path = "scenario/q197_batch_a.rs"]
mod q197_batch_a;

#[path = "scenario/q198_batch_a.rs"]
mod q198_batch_a;

#[path = "scenario/q199_batch_a.rs"]
mod q199_batch_a;

#[path = "scenario/q200_batch_a.rs"]
mod q200_batch_a;

#[path = "scenario/q201_batch_a.rs"]
mod q201_batch_a;

#[path = "scenario/q202_batch_a.rs"]
mod q202_batch_a;

#[path = "scenario/q203_batch_a.rs"]
mod q203_batch_a;

#[path = "scenario/q204_batch_a.rs"]
mod q204_batch_a;

#[path = "scenario/q205_batch_a.rs"]
mod q205_batch_a;

#[path = "scenario/q206_batch_a.rs"]
mod q206_batch_a;

#[path = "scenario/issue_292_chosen_color.rs"]
mod issue_292_chosen_color;

#[path = "scenario/issue_293_mill_choice.rs"]
mod issue_293_mill_choice;

#[path = "scenario/issue_295_hand_land.rs"]
mod issue_295_hand_land;

#[path = "scenario/issue_566_linked_choices.rs"]
mod issue_566_linked_choices;

#[path = "scenario/issue_305_mayhem.rs"]
mod issue_305_mayhem;
