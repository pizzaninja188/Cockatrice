//! Issue #338: what the card rows cannot say about announced cast costs — published offers,
//! countered spells, cards in exile, abilities on the stack and an opponent's own choices.
use super::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    cast_cost_group_selection::SelectedObject, cost_selection::Selection, CastCostGroupSelection,
    CastCostOptionKind, CostObjectRef, CostObjectRefs, CostSelection, LegalCastCostOption,
};

fn object_ref(e: &GameEngine, object_id: u32) -> CostObjectRef {
    CostObjectRef {
        object_id,
        zone_change_generation: generation_of(e, object_id),
    }
}

fn permanent(e: &GameEngine, object_id: u32) -> CastCostGroupSelection {
    CastCostGroupSelection {
        selected_object: Some(SelectedObject::PermanentId(object_id)),
        expected_zone_change_generation: generation_of(e, object_id),
        ..Default::default()
    }
}

/// Put `card` in player 0's hand with ample mana and return the offer for its first cost option.
fn offered(e: &mut GameEngine, card: &str) -> (u32, LegalCastCostOption) {
    let spell = inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, card) as u32;
    let option = e.initial_response_batch().legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == slot && action.cost_choices.is_some())
        .and_then(|action| action.cost_choices.as_ref())
        .unwrap_or_else(|| panic!("{card} is offered"))
        .cast_cost_groups[0]
        .options[0]
        .clone();
    (spell, option)
}

fn cast(
    e: &GameEngine,
    card: &str,
    costs: Vec<CastCostGroupSelection>,
    targets: Vec<TargetRef>,
) -> RuledCommand {
    cast_spell_with_cast_cost_groups(hand_index_for_card(e, 0, card), targets, costs)
}

#[test]
fn issue_338_a_countered_champion_leaves_the_beheld_card_in_exile() {
    let mut e = semantic::main_phase(338_201);
    let kithkin = put_ready(&mut e, 0, "goldmeadow_harrier");
    offered(&mut e, "champion_of_the_clachan");
    let command = cast(
        &e,
        "champion_of_the_clachan",
        vec![permanent(&e, kithkin)],
        vec![],
    );
    semantic::accepted(&mut e, 0, &command);
    let champion = e.state.stack.last().unwrap().id;
    assert_eq!(e.state.objects[&kithkin].zone, Zone::Exile);
    cast_from_hand(
        &mut e,
        0,
        "cancel",
        ManaGift {
            u: 2,
            c: 1,
            ..Default::default()
        },
        stack_target(champion),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&champion].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&kithkin].zone, Zone::Exile);
}

#[test]
fn issue_338_close_encounter_uses_only_its_casters_own_warped_exile_card() {
    let mut e = semantic::main_phase(338_202);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 1, 9);
    // A card exiled some other way and an opponent's warped card are not choices.
    let plain = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    move_graveyard_object_to_exile(&mut e, 0, plain);
    inject_card_into_hand(&mut e, 0, "knight_luminary");
    grant_pool(&mut e, 0);
    let warp = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: Some(hand_cast_source(hand_index_for_card(
                &e,
                0,
                "knight_luminary",
            ))),
            cast_method: CastMethod::Warp as i32,
            ..Default::default()
        })),
    };
    semantic::accepted(&mut e, 0, &warp);
    let knight = e.state.stack.last().unwrap().id;
    resolve_entire_stack_two_player(&mut e);
    advance_to_end_step(&mut e, 0);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&knight].zone, Zone::Exile);

    let (_, option) = offered(&mut e, "close_encounter");
    assert_eq!(option.kind(), CastCostOptionKind::ChooseObject);
    assert!(option.valid_hand_indices.is_empty());
    assert_eq!(
        option
            .valid_exile_objects
            .iter()
            .filter_map(|candidate| candidate.object)
            .collect::<Vec<_>>(),
        [object_ref(&e, knight)]
    );
    let exiled = |object| CastCostGroupSelection {
        exile_object: Some(object),
        ..Default::default()
    };
    let targets = permanent_target(target);
    let stale = CostObjectRef {
        object_id: knight,
        zone_change_generation: generation_of(&e, knight) - 1,
    };
    for illegal in [stale, object_ref(&e, plain)] {
        let command = cast(
            &e,
            "close_encounter",
            vec![exiled(illegal)],
            targets.clone(),
        );
        reject_unchanged(&mut e, 0, &command);
    }
    let command = cast(
        &e,
        "close_encounter",
        vec![exiled(object_ref(&e, knight))],
        targets,
    );
    semantic::accepted(&mut e, 0, &command);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&knight].zone,
        Zone::Exile,
        "choosing is not a move"
    );
    let power = tricerules_cards::registry::global()
        .get("knight_luminary")
        .and_then(|card| card.face(0)?.power)
        .unwrap();
    assert_eq!(e.state.objects[&target].damage, power as u32);
}

#[test]
fn issue_338_a_revealed_card_that_leaves_the_hand_keeps_its_last_known_power() {
    let mut e = semantic::main_phase(338_207);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 1, 9);
    let revealed = inject_card_into_hand(&mut e, 0, "colossal_dreadmaw");
    offered(&mut e, "monstrous_emergence");
    let command = cast(
        &e,
        "monstrous_emergence",
        vec![CastCostGroupSelection {
            selected_object: Some(SelectedObject::HandIndex(hand_index_for_card(
                &e,
                0,
                "colossal_dreadmaw",
            ) as u32)),
            ..Default::default()
        }],
        permanent_target(target),
    );
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(
        move_ready_to_battlefield(&mut e, 0, "colossal_dreadmaw"),
        revealed
    );
    e.state.objects.get_mut(&revealed).unwrap().power = Some(1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].damage, 6);
}

#[test]
fn issue_338_soul_immolation_publishes_the_bound_of_its_announced_x() {
    let mut e = semantic::main_phase(338_203);
    let (_, option) = offered(&mut e, "soul_immolation");
    assert_eq!(option.maximum_x, Some(0), "no creature leaves only X = 0");
    let small = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let large = inject_creature_with_stats(&mut e, 0, "hill_giant", 1, 5);
    inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let (_, option) = offered(&mut e, "soul_immolation");
    assert_eq!(option.kind(), CastCostOptionKind::Blight);
    assert_eq!(option.maximum_x, Some(5));
    assert_eq!(option.valid_permanent_ids, [small, large]);
    assert!(option.selectable);
}

#[test]
fn issue_338_champion_of_the_weird_makes_the_opponent_choose_their_own_creature() {
    let mut e = semantic::main_phase(338_204);
    let champion = put_ready(&mut e, 0, "champion_of_the_weird");
    let theirs = inject_creature_with_stats(&mut e, 1, "hill_giant", 6, 6);
    let other = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let command = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: champion,
            targets: target_player(1),
            source_zone: tricerules_proto::ruled::v1::AbilitySourceZone::Battlefield as i32,
            expected_zone_change_generation: generation_of(&e, champion),
            cost_selections: vec![CostSelection {
                cost_index: 1,
                selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
                    objects: vec![object_ref(&e, champion)],
                })),
            }],
            ..Default::default()
        })),
    };
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(e.state.players[0].life, 19);
    let minus =
        |e: &GameEngine, id| e.state.objects[&id].counter_count(CounterKind::MinusOneMinusOne);
    assert_eq!(minus(&e, champion), 2);
    pass_priority_round(&mut e);
    let blight = |id| submit_resolution_choice(vec![id]);
    reject_unchanged(&mut e, 0, &blight(theirs));
    reject_unchanged(&mut e, 1, &blight(champion));
    semantic::accepted(&mut e, 1, &blight(other));
    assert_eq!(
        (minus(&e, champion), minus(&e, theirs), minus(&e, other)),
        (2, 0, 2)
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn issue_338_louisoixs_sacrifice_counters_abilities_as_well_as_spells() {
    let mut e = semantic::main_phase(338_205);
    let ours = put_ready(&mut e, 0, "prodigal_pyromancer");
    let ping = activate_ability_for(&e, ours, 0, target_player(1));
    semantic::accepted(&mut e, 0, &ping);
    let ability = e.state.stack.last().unwrap().id;
    let (_, option) = offered(&mut e, "louisoixs_sacrifice");
    assert!(!option.selectable, "no legendary creature to sacrifice");
    let command = cast(
        &e,
        "louisoixs_sacrifice",
        vec![CastCostGroupSelection {
            option_index: 1,
            ..Default::default()
        }],
        stack_target(ability),
    );
    semantic::accepted(&mut e, 0, &command);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&ours].zone, Zone::Battlefield);

    // A triggered ability is a target too.
    cast_from_hand(
        &mut e,
        0,
        "elvish_visionary",
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
        vec![],
    );
    pass_priority_round(&mut e);
    let trigger = e.state.stack.last().unwrap().id;
    offered(&mut e, "louisoixs_sacrifice");
    let hand = hand_size(&e, 0);
    let command = cast(
        &e,
        "louisoixs_sacrifice",
        vec![CastCostGroupSelection {
            option_index: 1,
            ..Default::default()
        }],
        stack_target(trigger),
    );
    semantic::accepted(&mut e, 0, &command);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(hand_size(&e, 0), hand - 1, "the visionary draws nothing");
}

#[test]
fn issue_338_urgent_necropsy_offers_evidence_before_its_targets_fix_the_amount() {
    let mut e = semantic::main_phase(338_206);
    let evidence = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let (_, option) = offered(&mut e, "urgent_necropsy");
    assert_eq!(option.kind(), CastCostOptionKind::ExileGraveyardCards);
    let minimum = option.aggregate_minimum.expect("a mana-value total");
    assert_eq!(minimum.minimum, 0, "no target means evidence 0");
    assert_eq!(option.candidate_objects.len(), 1);
    assert_eq!(option.candidate_objects[0].contribution, 2);
    // CR 601.2b/701.59: with no targets the cost is met without exiling a card.
    let command = cast(
        &e,
        "urgent_necropsy",
        vec![CastCostGroupSelection {
            graveyard_objects: Some(Default::default()),
            ..Default::default()
        }],
        vec![],
    );
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(e.state.objects[&evidence].zone, Zone::Graveyard);
}
