//! Actual-card scenarios for the queue-v116 three-family batch.
//!
//! * `q116-01-dies-trigger-riders`: Junk Diver, Workshop Assistant, Byway Courier,
//!   Filigree Crawler, Runed Servitor;
//! * `q116-02-independent-pump-instances`: Bounty of Might, Seeds of Strength, Martial Glory,
//!   Wicked Reward;
//! * `q116-03-artifact-entry-draw`: Arcum's Astrolabe, Golden Egg, Spare Supplies.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 107.4h (snow mana), 111.10f/701.16a (investigate), 115.1/601.2c (targets, including
//! repeated instances), 118.8/601.2f-h (additional costs), 121.1 (draw), 400.7e (new object),
//! 603.6a (entry triggers), 603.10a (dies triggers look back in time), 605.1a/605.3b (mana
//! abilities), 608.2b (stale targets), 611.2a/613.4c/514.2 (until-end-of-turn pump),
//! 614.1d/614.12 (enters tapped) and 701.21 (sacrifice).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, CastCostGroupSelection, ChooseTriggerTarget, CostObjectRef, CostObjectRefs,
    RuledCommand, TargetRef, TargetRefKind,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn hand_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].hand.len()
}

fn cast_bolt(e: &mut GameEngine, player: usize, target: u32) {
    inject_card_into_hand(e, player, "lightning_bolt");
    give_mana(
        e,
        player as i32,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, player, "lightning_bolt");
    semantic::accepted(e, player as i32, &cast_spell(slot, target_object(target)));
}

fn put_on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let id = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != id);
    e.state.players[player].library.push_front(id);
    id
}

fn choose_graveyard_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Graveyard as i32,
                ..Default::default()
            }],
            ..Default::default()
        })),
    }
}

fn target_in_group(object_id: u32, group_index: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index,
        ..Default::default()
    }
}

fn object_ref(e: &GameEngine, object_id: u32) -> CostObjectRef {
    CostObjectRef {
        object_id,
        zone_change_generation: e
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0),
    }
}

fn sacrifice_selection(e: &GameEngine, victim: u32) -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index: 0,
        battlefield_objects: Some(CostObjectRefs {
            objects: vec![object_ref(e, victim)],
        }),
        ..Default::default()
    }
}

fn activate_with_mana_option(
    e: &mut GameEngine,
    player: i32,
    permanent: u32,
    ability_index: u32,
    mana_option_index: u32,
) {
    let mut command = activate_ability_for(e, permanent, ability_index, vec![]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!("activate_ability_for builds an ActivateAbility command")
    };
    activation.mana_option_index = mana_option_index;
    semantic::accepted(e, player, &command);
}

// ============================================================================
// Family 01: dies trigger riders
// ============================================================================

#[test]
fn q116_dies_canary_simplest_runed_servitor_draws_for_each_player() {
    let mut e = engine(116_010_001, &[], &[]);
    let servitor = inject_permanent_on_battlefield(&mut e, 0, "runed_servitor");
    let own_before = hand_size(&e, 0);
    let opposing_before = hand_size(&e, 1);
    e.state.objects.get_mut(&servitor).expect("servitor").damage = 99;
    e.apply_scenario_command(0, &pass())
        .expect("state-based action destroys the Servitor");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&servitor].zone, Zone::Graveyard);
    assert_eq!(hand_size(&e, 0), own_before + 1);
    assert_eq!(hand_size(&e, 1), opposing_before + 1);
}

#[test]
fn q116_dies_canary_hardest_junk_diver_returns_another_artifact_card() {
    let mut e = engine(116_010_002, &[], &[]);
    let diver = inject_permanent_on_battlefield(&mut e, 0, "junk_diver");
    let returning = inject_graveyard_card(&mut e, 0, "ornithopter");
    let own_nonartifact = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opponent_artifact = inject_graveyard_card(&mut e, 1, "chromatic_star");
    assert!(e.effective_has_keyword(diver, Keyword::Flying));

    cast_bolt(&mut e, 0, diver);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&diver].zone, Zone::Graveyard);
    assert_eq!(e.state.pending_triggers.len(), 1);

    let legal = e.initial_response_batch();
    let ability_key = u64::from(diver) << 32;
    let candidates = &legal.legal_by_player[&0].valid_targets_by_ability[&ability_key].groups[0]
        .valid_graveyard_ids;
    assert!(candidates.contains(&returning));
    assert!(!candidates.contains(&diver), "another excludes the source");
    assert!(
        !candidates.contains(&own_nonartifact),
        "the target must be an artifact card"
    );
    assert!(
        !candidates.contains(&opponent_artifact),
        "your graveyard means the trigger controller's graveyard"
    );
    e.apply_scenario_command(0, &choose_graveyard_target(returning))
        .expect("return the other artifact card");
    resolve_entire_stack_two_player(&mut e);

    assert!(e.state.players[0].hand.contains(&returning));
    assert_eq!(e.state.objects[&returning].zone, Zone::Hand);
    assert_eq!(e.state.objects[&diver].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_nonartifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opponent_artifact].zone, Zone::Graveyard);
}

#[test]
fn q116_dies_workshop_assistant_can_target_an_artifact_that_dies_at_the_same_time() {
    let mut e = engine(116_010_003, &[], &[]);
    let assistant = inject_permanent_on_battlefield(&mut e, 0, "workshop_assistant");
    let thopter = inject_permanent_on_battlefield(&mut e, 0, "ornithopter");
    inject_card_into_hand(&mut e, 0, "wrath_of_god");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 2,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "wrath_of_god");
    semantic::accepted(&mut e, 0, &cast_spell(slot, Vec::new()));
    pass_both_players(&mut e);

    assert_eq!(e.state.objects[&assistant].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&thopter].zone, Zone::Graveyard);
    assert_eq!(e.state.pending_triggers.len(), 1);
    let legal = e.initial_response_batch();
    let ability_key = u64::from(assistant) << 32;
    let candidates = &legal.legal_by_player[&0].valid_targets_by_ability[&ability_key].groups[0]
        .valid_graveyard_ids;
    assert!(candidates.contains(&thopter));
    assert!(
        !candidates.contains(&assistant),
        "another excludes the Assistant itself"
    );
    e.apply_scenario_command(0, &choose_graveyard_target(thopter))
        .expect("a simultaneously dying artifact is a legal target");
    resolve_entire_stack_two_player(&mut e);

    assert!(e.state.players[0].hand.contains(&thopter));
    assert_eq!(e.state.objects[&thopter].zone, Zone::Hand);
    assert_eq!(e.state.objects[&assistant].zone, Zone::Graveyard);
}

#[test]
fn q116_dies_junk_diver_stale_target_returns_nothing() {
    let mut e = engine(116_010_004, &[], &[]);
    let diver = inject_permanent_on_battlefield(&mut e, 0, "junk_diver");
    let returning = inject_graveyard_card(&mut e, 0, "ornithopter");
    cast_bolt(&mut e, 0, diver);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_graveyard_target(returning))
        .expect("announce the graveyard target");
    let hand_before = hand_size(&e, 0);
    e.state.players[0].graveyard.retain(|oid| *oid != returning);
    e.state.objects.get_mut(&returning).expect("target").zone = Zone::Exile;
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&returning].zone, Zone::Exile);
    assert_eq!(e.state.objects[&diver].zone, Zone::Graveyard);
    assert_eq!(
        hand_size(&e, 0),
        hand_before,
        "the stale trigger returns nothing"
    );
}

#[test]
fn q116_dies_byway_courier_investigates_under_its_controller() {
    let mut e = engine(116_010_005, &[], &[]);
    let courier = inject_permanent_on_battlefield(&mut e, 0, "byway_courier");
    let opponent_clues_before = battlefield_token_oids(&e, 1, "clue").len();
    cast_bolt(&mut e, 0, courier);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&courier].zone, Zone::Graveyard);
    assert_eq!(battlefield_token_oids(&e, 0, "clue").len(), 1);
    assert_eq!(
        battlefield_token_oids(&e, 1, "clue").len(),
        opponent_clues_before,
        "only the dies trigger's controller investigates"
    );
}

#[test]
fn q116_dies_filigree_crawler_creates_one_flying_thopter() {
    let mut e = engine(116_010_006, &[], &[]);
    let crawler = inject_permanent_on_battlefield(&mut e, 0, "filigree_crawler");
    cast_bolt(&mut e, 0, crawler);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&crawler].zone, Zone::Graveyard);
    let tokens = battlefield_token_oids(&e, 0, "thopter_c_1_1_flying");
    assert_eq!(tokens.len(), 1, "exactly one Thopter");
    assert!(e.effective_has_keyword(tokens[0], Keyword::Flying));
    assert!(battlefield_token_oids(&e, 1, "thopter_c_1_1_flying").is_empty());
}

// ============================================================================
// Family 02: independent pump instances
// ============================================================================

#[test]
fn q116_pump_canary_simplest_martial_glory_uses_two_independent_targets() {
    let mut e = engine(116_020_001, &[], &[]);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "martial_glory");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            w: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "martial_glory");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![target_in_group(first, 0), target_in_group(second, 1)],
        ),
    );
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.effective_power(first), Some(5));
    assert_eq!(e.effective_toughness(first), Some(2));
    assert_eq!(e.effective_power(second), Some(2));
    assert_eq!(e.effective_toughness(second), Some(5));
}

#[test]
fn q116_pump_canary_hardest_bounty_of_might_stacks_three_instances_on_one_creature() {
    let mut e = engine(116_020_002, &[], &[]);
    let stacked = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "bounty_of_might");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 2,
            c: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "bounty_of_might");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![
                target_in_group(stacked, 0),
                target_in_group(stacked, 1),
                target_in_group(stacked, 2),
            ],
        ),
    );
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        (e.effective_power(stacked), e.effective_toughness(stacked)),
        (Some(11), Some(11)),
        "CR 601.2c: the same creature may be chosen for different instances"
    );
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(2), Some(2))
    );
}

#[test]
fn q116_pump_seeds_of_strength_splits_three_instances() {
    let mut e = engine(116_020_003, &[], &[]);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let third = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "seeds_of_strength");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            w: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "seeds_of_strength");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![
                target_in_group(first, 0),
                target_in_group(second, 1),
                target_in_group(third, 2),
            ],
        ),
    );
    resolve_entire_stack_two_player(&mut e);

    for creature in [first, second, third] {
        assert_eq!(e.effective_power(creature), Some(3));
        assert_eq!(e.effective_toughness(creature), Some(3));
    }
}

#[test]
fn q116_pump_bounty_partial_stale_target_still_applies_to_legal_instances() {
    let mut e = engine(116_020_004, &[], &[]);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let doomed = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let third = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "bounty_of_might");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 2,
            c: 4,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "bounty_of_might");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![
                target_in_group(first, 0),
                target_in_group(doomed, 1),
                target_in_group(third, 2),
            ],
        ),
    );
    e.apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    cast_bolt(&mut e, 1, doomed);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&doomed].zone, Zone::Graveyard);
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(5), Some(5)),
        "legal instances still resolve"
    );
    assert_eq!(
        (e.effective_power(third), e.effective_toughness(third)),
        (Some(5), Some(5))
    );
}

#[test]
fn q116_pump_wicked_reward_requires_and_sacrifices_exactly_one_creature() {
    let mut e = engine(116_020_005, &[], &[]);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let spare = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "wicked_reward");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "wicked_reward");
    let selection = sacrifice_selection(&e, victim);
    semantic::accepted(
        &mut e,
        0,
        &cast_spell_with_cast_cost_groups(slot, target_object(target), vec![selection]),
    );
    assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.effective_power(target), Some(6));
    assert_eq!(e.effective_toughness(target), Some(4));
    assert_eq!(
        e.state.objects[&spare].zone,
        Zone::Battlefield,
        "exactly one creature is sacrificed"
    );
}

#[test]
fn q116_pump_wicked_reward_cannot_cast_without_a_creature() {
    let mut e = engine(116_020_006, &[], &[]);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "wicked_reward");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "wicked_reward");
    let command = cast_spell(slot, target_object(target));
    let hand_before = hand_size(&e, 0);
    let error = e
        .apply_scenario_command(0, &command)
        .expect_err("the mandatory additional cost has no legal creature");
    assert!(format!("{error:?}").to_lowercase().contains("cost"));
    assert!(e.state.stack.is_empty());
    assert_eq!(hand_size(&e, 0), hand_before);
    assert_eq!(e.effective_power(target), Some(2));
}

// ============================================================================
// Family 03: artifact entry draw
// ============================================================================

#[test]
fn q116_artifact_canary_simplest_spare_supplies_enters_tapped_and_draws() {
    let mut e = engine(116_030_001, &[], &[]);
    let top = put_on_top(&mut e, 0, "grizzly_bears");
    let hand_before = hand_size(&e, 0);
    inject_card_into_hand(&mut e, 0, "spare_supplies");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "spare_supplies");
    semantic::accepted(&mut e, 0, &cast_spell(slot, Vec::new()));
    resolve_entire_stack_two_player(&mut e);

    let supplies = battlefield_object_for_card(&e, 0, "spare_supplies");
    assert!(e.state.objects[&supplies].tapped, "enters tapped");
    assert_eq!(hand_size(&e, 0), hand_before + 1);
    assert!(
        e.state.players[0].hand.contains(&top),
        "the entry trigger draws the top card"
    );
}

#[test]
fn q116_artifact_spare_supplies_sacrifices_to_draw() {
    let mut e = engine(116_030_002, &[], &[]);
    let supplies = inject_permanent_on_battlefield(&mut e, 0, "spare_supplies");
    e.state.objects.get_mut(&supplies).expect("supplies").tapped = false;
    let top = put_on_top(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let hand_before = hand_size(&e, 0);
    semantic::accepted(&mut e, 0, &activate_ability(supplies, 0, Vec::new()));
    assert_eq!(e.state.objects[&supplies].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(hand_size(&e, 0), hand_before + 1);
    assert!(e.state.players[0].hand.contains(&top));
}

#[test]
fn q116_artifact_canary_hardest_arcums_astrolabe_is_paid_with_snow_mana() {
    let mut e = engine(116_030_003, &[], &[]);
    let snow_island = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_island");
    apply_ability(&mut e, 0, snow_island, 0, Vec::new()).expect("tap the snow island for blue");
    let top = put_on_top(&mut e, 0, "grizzly_bears");
    let hand_before = hand_size(&e, 0);
    inject_card_into_hand(&mut e, 0, "arcums_astrolabe");
    let slot = hand_index_for_card(&e, 0, "arcums_astrolabe");
    semantic::accepted(&mut e, 0, &cast_spell(slot, Vec::new()));
    resolve_entire_stack_two_player(&mut e);

    let astrolabe = battlefield_object_for_card(&e, 0, "arcums_astrolabe");
    assert_eq!(
        e.state.objects[&astrolabe].zone,
        Zone::Battlefield,
        "{{S}} was paid with the snow-source blue mana"
    );
    assert_eq!(e.state.players[0].mana_pool.unrestricted().blue, 0);
    assert_eq!(hand_size(&e, 0), hand_before + 1);
    assert!(e.state.players[0].hand.contains(&top));

    assert!(
        !e.effective_has_keyword(astrolabe, Keyword::Flying),
        "the Astrolabe has no printed keyword"
    );
    let supertypes = &tricerules_cards::registry::global()
        .get("arcums_astrolabe")
        .expect("registered")
        .primary_face()
        .supertypes;
    assert_eq!(supertypes, &["Snow"]);
}

#[test]
fn q116_artifact_arcums_astrolabe_adds_one_mana_of_any_color() {
    let mut e = engine(116_030_004, &[], &[]);
    let astrolabe = inject_permanent_on_battlefield(&mut e, 0, "arcums_astrolabe");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    activate_with_mana_option(&mut e, 0, astrolabe, 0, 4);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().green, 1);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
    assert!(e.state.objects[&astrolabe].tapped);
}

#[test]
fn q116_artifact_golden_egg_offers_its_two_printed_sacrifice_abilities() {
    let mut e = engine(116_030_005, &[], &[]);
    let first = inject_permanent_on_battlefield(&mut e, 0, "golden_egg");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    activate_with_mana_option(&mut e, 0, first, 0, 2);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().black, 1);
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);

    let second = inject_permanent_on_battlefield(&mut e, 0, "golden_egg");
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let life_before = e.state.players[0].life;
    semantic::accepted(&mut e, 0, &activate_ability(second, 1, Vec::new()));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, life_before + 3);
    assert_eq!(e.state.objects[&second].zone, Zone::Graveyard);
}
