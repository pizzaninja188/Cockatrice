use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    CastCostGroupSelection, CastMethod, CastSpell, CostObjectRefs, RuledCommand, SelectedSpellMode,
    TargetCandidateRef, TargetRefKind,
};

fn object_ref(engine: &GameEngine, object_id: u32) -> tricerules_proto::ruled::v1::CostObjectRef {
    tricerules_proto::ruled::v1::CostObjectRef {
        object_id,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0),
    }
}

fn object_cost(engine: &GameEngine, option_index: u32, objects: &[u32]) -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index,
        battlefield_objects: Some(CostObjectRefs {
            objects: objects.iter().map(|oid| object_ref(engine, *oid)).collect(),
        }),
        ..Default::default()
    }
}

#[test]
fn issue_182_cruel_alliance_requires_teamwork_for_the_expanded_target_and_gains_life() {
    let mut engine = engine_at_main1(
        182_101,
        Some([
            deck_with("swamp", &["cruel_alliance", "grizzly_bears"]),
            deck_with("forest", &["colossal_dreadmaw"]),
        ]),
    );
    ensure_card_in_hand(&mut engine, 0, "cruel_alliance");
    let teammate = relocate_to_battlefield(&mut engine, 0, "grizzly_bears", false);
    let target = relocate_to_battlefield(&mut engine, 1, "colossal_dreadmaw", false);
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "cruel_alliance");

    assert!(engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .is_err());
    assert!(!engine.state.objects[&teammate].tapped);

    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                slot,
                target_object(target),
                vec![object_cost(&engine, 0, &[teammate])],
            ),
        )
        .expect("Teamwork expands Cruel Alliance's target filter");
    assert!(engine.state.objects[&teammate].tapped);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&target].zone, Zone::Exile);
    assert_eq!(engine.state.players[0].life, 23);
}

#[test]
fn issue_182_murdocks_crusade_links_teamwork_to_choosing_both_modes() {
    let mut engine = engine_at_main1(
        182_102,
        Some([
            deck_with(
                "plains",
                &["murdocks_crusade", "grizzly_bears", "grizzly_bears"],
            ),
            deck_with(
                "forest",
                &["colossal_dreadmaw", "burn,_burn,_tree_and_fern"],
            ),
        ]),
    );
    ensure_card_in_hand(&mut engine, 0, "murdocks_crusade");
    let creature = relocate_to_battlefield(&mut engine, 1, "colossal_dreadmaw", false);
    let enchantment = relocate_to_battlefield(&mut engine, 1, "burn,_burn,_tree_and_fern", false);
    let slot = hand_index_for_card(&engine, 0, "murdocks_crusade");
    let without_candidates = engine.initial_response_batch();
    let published = without_candidates.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == slot as u32)
        .expect("Murdock's Crusade remains castable for one mode");
    assert_eq!(published.max_modes, 1);
    assert!(published.all_modes_cast_cost.is_none());
    let first = relocate_to_battlefield(&mut engine, 0, "grizzly_bears", false);
    let second = relocate_to_battlefield(&mut engine, 0, "grizzly_bears", false);
    grant_pool(&mut engine, 0);
    let with_candidates = engine.initial_response_batch();
    let published = with_candidates.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == slot as u32)
        .expect("Murdock's Crusade is castable with Teamwork");
    assert_eq!(published.max_modes, 2);
    assert!(published.all_modes_cast_cost.is_some());
    let modes = vec![
        SelectedSpellMode {
            mode_index: 0,
            targets: target_object(creature),
        },
        SelectedSpellMode {
            mode_index: 1,
            targets: target_object(enchantment),
        },
    ];
    let without_teamwork = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: Some(hand_cast_source(slot)),
            cast_method: CastMethod::Normal as i32,
            selected_modes: modes.clone(),
            ..Default::default()
        })),
    };
    assert!(engine.apply_scenario_command(0, &without_teamwork).is_err());
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(CastSpell {
                    source: Some(hand_cast_source(slot)),
                    cast_method: CastMethod::Normal as i32,
                    selected_modes: modes,
                    cast_cost_group_selections: vec![object_cost(&engine, 0, &[first, second])],
                    ..Default::default()
                })),
            },
        )
        .expect("Teamwork permits choosing both modes");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&creature].zone, Zone::Exile);
    assert_eq!(engine.state.objects[&enchantment].zone, Zone::Exile);
}

#[test]
fn issue_182_maria_triggers_only_from_the_teamwork_payment_action() {
    let mut engine = engine_at_main1(
        182_103,
        Some([
            deck_with("swamp", &["cruel_alliance", "agent_maria_hill"]),
            deck_with("forest", &["grizzly_bears"]),
        ]),
    );
    ensure_card_in_hand(&mut engine, 0, "cruel_alliance");
    let maria = relocate_to_battlefield(&mut engine, 0, "agent_maria_hill", false);
    let target = relocate_to_battlefield(&mut engine, 1, "grizzly_bears", false);
    let hand_before = engine.state.players[0].hand.len();
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "cruel_alliance");
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                slot,
                target_object(target),
                vec![object_cost(&engine, 0, &[maria])],
            ),
        )
        .unwrap();
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&maria].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(engine.state.players[0].hand.len(), hand_before);
}

#[test]
fn issue_182_object_kicker_and_required_sacrifice_or_mana_group_are_atomic() {
    let mut engine = engine_at_main1(
        182_104,
        Some([
            deck_with(
                "swamp",
                &["stomped_by_the_foot", "stir_up_trouble", "grizzly_bears"],
            ),
            deck_with("forest", &["hill_giant", "grizzly_bears"]),
        ]),
    );
    ensure_card_in_hand(&mut engine, 0, "stomped_by_the_foot");
    ensure_card_in_hand(&mut engine, 0, "stir_up_trouble");
    let sacrifice = relocate_to_battlefield(&mut engine, 0, "grizzly_bears", false);
    let giant = relocate_to_battlefield(&mut engine, 1, "hill_giant", false);
    grant_pool(&mut engine, 0);
    let stomped = hand_index_for_card(&engine, 0, "stomped_by_the_foot");
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                stomped,
                target_object(giant),
                vec![object_cost(&engine, 0, &[sacrifice])],
            ),
        )
        .unwrap();
    assert_eq!(engine.state.objects[&sacrifice].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&giant].zone, Zone::Graveyard);

    let target = relocate_to_battlefield(&mut engine, 1, "grizzly_bears", false);
    let stir = hand_index_for_card(&engine, 0, "stir_up_trouble");
    assert!(engine
        .apply_scenario_command(0, &cast_spell(stir, target_object(target)))
        .is_err());
    engine.state.priority_idx = 0;
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                stir,
                target_object(target),
                vec![CastCostGroupSelection {
                    group_index: 0,
                    option_index: 1,
                    ..Default::default()
                }],
            ),
        )
        .expect("required group accepts the pay-four option");
}

/// CR 601.2c: teamwork decides which graveyard cards are legal targets, and the offer says so.
#[test]
fn issue_401_teamwork_links_the_graveyard_cards_that_need_it() {
    let mut engine = engine_at_main1(401_101, None);
    let costly = inject_graveyard_card(&mut engine, 0, "colossal_dreadmaw");
    inject_card_into_hand(&mut engine, 0, "too_evil_to_stay_dead");
    give_mana(&mut engine, 0, gift_for("{2}{B}"));
    let slot = hand_index_for_card(&engine, 0, "too_evil_to_stay_dead");
    let offer = |engine: &mut GameEngine| {
        let legal = engine.initial_response_batch().legal_by_player[&0].clone();
        legal
            .valid_targets_by_hand_slot
            .get(&((slot as u32) << 8))
            .cloned()
            .unwrap_or_default()
    };
    let candidates = |engine: &mut GameEngine| {
        offer(engine)
            .groups
            .first()
            .map(|group| group.valid_graveyard_ids.clone())
            .unwrap_or_default()
    };
    assert!(candidates(&mut engine).is_empty());

    let cheap = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    assert_eq!(candidates(&mut engine), [cheap]);
    assert!(offer(&mut engine).cast_cost_requirements.is_empty());

    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    assert_eq!(candidates(&mut engine), [cheap], "power 2 is not enough");
    inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let mut offered = candidates(&mut engine);
    offered.sort_unstable();
    assert_eq!(offered, [costly, cheap]);
    let targets = offer(&mut engine);
    let [linked] = targets.cast_cost_requirements.as_slice() else {
        panic!("{targets:?}");
    };
    assert_eq!(
        linked.affected_targets,
        [TargetCandidateRef {
            kind: TargetRefKind::Graveyard as i32,
            object_id: costly,
        }]
    );
    assert!(linked.excluded_targets.is_empty());
}

/// CR 707.10c: a copy of a spell cast without teamwork keeps the mana value limit.
#[test]
fn issue_401_a_copy_keeps_the_graveyard_limit() {
    let mut engine = engine_at_main1(401_102, None);
    let costly = inject_graveyard_card(&mut engine, 0, "colossal_dreadmaw");
    let first = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    let other = inject_graveyard_card(&mut engine, 0, "hill_giant");
    for (card, cost) in [("too_evil_to_stay_dead", "{2}{B}"), ("twincast", "{U}{U}")] {
        inject_card_into_hand(&mut engine, 0, card);
        give_mana(&mut engine, 0, gift_for(cost));
    }
    let slot = hand_index_for_card(&engine, 0, "too_evil_to_stay_dead");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(first)))
        .expect("a cheap creature card needs no teamwork");
    let original = engine.state.stack.last().unwrap().id;
    let slot = hand_index_for_card(&engine, 0, "twincast");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(original)))
        .expect("Twincast");
    pass_both_players(&mut engine);
    reject_unchanged(&mut engine, 0, &submit_resolution_choice(vec![costly]));
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![other]))
        .expect("another cheap creature card");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&other].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&first].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&costly].zone, Zone::Graveyard);
}
