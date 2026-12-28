//! Issue #391: craft (CR 702.167). The materials are one choice over permanents the player controls
//! and cards in their graveyard, and the source card its cost exiled returns transformed under its
//! owner's control. `card_rows/issue_391_waterlogged_hulk.ron` covers the card itself.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;
use tricerules_proto::cost_selection::Selection;
use tricerules_proto::ruled::v1::{
    CostChoiceKind, CostChoiceZone, CostObjectRef, CostObjectRefs, CostSelection, LegalCostChoices,
};

const HULK: &str = "waterlogged_hulk_watertight_gondola";
const CRAFT: u32 = 1;

fn reference(engine: &GameEngine, object_id: u32) -> CostObjectRef {
    let generations = &engine.state.zone_change_generation;
    CostObjectRef {
        object_id,
        zone_change_generation: generations.get(&object_id).copied().unwrap_or(0),
    }
}

fn craft_with(
    engine: &GameEngine,
    source: u32,
    ability: u32,
    selection: Selection,
) -> RuledCommand {
    let mut command = activate_ability_for(engine, source, ability, vec![]);
    let Some(Cmd::ActivateAbility(activate)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activate.cost_selections = vec![CostSelection {
        cost_index: 2,
        selection: Some(selection),
    }];
    command
}

fn materials(engine: &GameEngine, objects: &[u32]) -> Selection {
    let objects = objects.iter().map(|oid| reference(engine, *oid)).collect();
    Selection::PublicObjects(CostObjectRefs { objects })
}

fn offer(engine: &mut GameEngine, player: i32, source: u32, ability: u32) -> LegalCostChoices {
    let key = (u64::from(source) << 32) | u64::from(ability);
    engine.initial_response_batch().legal_by_player[&player].cost_choices_by_ability[&key].clone()
}

fn craft_mana(engine: &mut GameEngine) {
    let mana = ManaGift {
        u: 1,
        c: 3,
        ..Default::default()
    };
    give_mana(engine, 0, mana);
}

fn main_phase() -> GameEngine {
    engine_at_main1(391, Some([forest_only_deck(), forest_only_deck()]))
}

fn zone(engine: &GameEngine, oid: u32) -> Zone {
    engine.state.objects[&oid].zone
}

#[test]
fn issue_391_materials_are_one_choice_over_both_zones() {
    let mut engine = main_phase();
    let hulk = inject_permanent_on_battlefield(&mut engine, 0, HULK);
    let forest = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    let theirs = inject_permanent_on_battlefield(&mut engine, 1, "island");
    let their_card = inject_graveyard_card(&mut engine, 1, "island");
    let forest_card = inject_graveyard_card(&mut engine, 0, "forest");
    craft_mana(&mut engine);
    assert!(!offer(&mut engine, 0, hulk, CRAFT).non_mana_costs_payable);

    // A dual land and its card are Islands too (CR 702.167b names a subtype).
    let island = inject_permanent_on_battlefield(&mut engine, 0, "tropical_island");
    let card = inject_graveyard_card(&mut engine, 0, "tropical_island");
    let costs = offer(&mut engine, 0, hulk, CRAFT);
    assert!(costs.non_mana_costs_payable);
    let [choice] = costs.choices.as_slice() else {
        panic!("craft offers one material choice: {costs:?}");
    };
    assert_eq!(choice.zone(), CostChoiceZone::BattlefieldOrGraveyard);
    assert_eq!(choice.kind(), CostChoiceKind::Exile);
    assert_eq!((choice.min, choice.max), (1, 1));
    assert_eq!(choice.candidate_ids, [island, card]);

    let mut stale = reference(&engine, island);
    stale.zone_change_generation += 1;
    let current = vec![reference(&engine, island)];
    let illegal = [
        materials(&engine, &[]),
        materials(&engine, &[island, card]),
        materials(&engine, &[forest]),
        materials(&engine, &[forest_card]),
        materials(&engine, &[theirs]),
        materials(&engine, &[their_card]),
        materials(&engine, &[hulk]),
        Selection::PublicObjects(CostObjectRefs {
            objects: vec![stale],
        }),
        Selection::BattlefieldObjects(CostObjectRefs { objects: current }),
        Selection::PermanentId(island),
    ];
    for selection in illegal {
        let command = craft_with(&engine, hulk, CRAFT, selection.clone());
        assert!(
            engine.apply_scenario_command(0, &command).is_err(),
            "{selection:?}"
        );
        assert_eq!(zone(&engine, hulk), Zone::Battlefield);
        assert_eq!(zone(&engine, island), Zone::Battlefield);
        assert!(engine.state.stack.is_empty());
    }

    let command = craft_with(&engine, hulk, CRAFT, materials(&engine, &[card]));
    engine.apply_scenario_command(0, &command).unwrap();
    // Both are exiled as costs, before the ability resolves.
    assert_eq!(zone(&engine, hulk), Zone::Exile);
    assert_eq!(zone(&engine, card), Zone::Exile);
    assert_eq!(zone(&engine, island), Zone::Battlefield);
    pass_both_players(&mut engine);
    assert_eq!(zone(&engine, hulk), Zone::Battlefield);
    assert_eq!(engine.state.objects[&hulk].face_up_index, 1);
}

#[test]
fn issue_391_craft_needs_an_empty_stack_in_its_controllers_main_phase() {
    let mut engine = main_phase();
    let hulk = inject_permanent_on_battlefield(&mut engine, 0, HULK);
    let island = inject_permanent_on_battlefield(&mut engine, 0, "island");
    apply_ability(&mut engine, 0, hulk, 0, vec![]).unwrap();
    craft_mana(&mut engine);
    let command = craft_with(&engine, hulk, CRAFT, materials(&engine, &[island]));
    assert!(engine.apply_scenario_command(0, &command).is_err());
    pass_both_players(&mut engine);
    craft_mana(&mut engine);
    engine.apply_scenario_command(0, &command).unwrap();
}

/// CR 400.7: the ability returns the object its cost exiled, and only while that is in exile.
#[test]
fn issue_391_a_source_that_left_exile_does_not_return() {
    let mut engine = main_phase();
    let hulk = inject_permanent_on_battlefield(&mut engine, 0, HULK);
    let island = inject_permanent_on_battlefield(&mut engine, 0, "island");
    craft_mana(&mut engine);
    let command = craft_with(&engine, hulk, CRAFT, materials(&engine, &[island]));
    engine.apply_scenario_command(0, &command).unwrap();
    // It left exile and came back: the same card, but a different object.
    *engine.state.zone_change_generation.get_mut(&hulk).unwrap() += 2;
    pass_both_players(&mut engine);
    assert_eq!(zone(&engine, hulk), Zone::Exile);
    assert!(engine.state.stack.is_empty());
}

#[test]
fn issue_391_a_stolen_source_returns_under_its_owners_control() {
    let mut engine = main_phase();
    let hulk = inject_creature_under_foreign_control(&mut engine, 1, 0, HULK);
    let island = inject_permanent_on_battlefield(&mut engine, 0, "island");
    craft_mana(&mut engine);
    let command = craft_with(&engine, hulk, CRAFT, materials(&engine, &[island]));
    engine.apply_scenario_command(0, &command).unwrap();
    pass_both_players(&mut engine);
    assert!(engine.state.players[1].battlefield.contains(&hulk));
    assert_eq!(engine.state.objects[&hulk].controller, 1);
}

/// Ruling 2023-11-10: a card that isn't a transforming double-faced card stays in exile.
#[test]
fn issue_391_a_copy_of_a_craft_card_stays_in_exile() {
    let mut engine = main_phase();
    inject_permanent_on_battlefield(&mut engine, 1, HULK);
    let island = inject_permanent_on_battlefield(&mut engine, 0, "island");
    let steel = inject_card_into_hand(&mut engine, 0, "sculpting_steel");
    let mana = ManaGift {
        c: 3,
        ..Default::default()
    };
    give_mana(&mut engine, 0, mana);
    let index = hand_index_for_card(&engine, 0, "sculpting_steel");
    engine
        .apply_scenario_command(0, &cast_spell(index, vec![]))
        .unwrap();
    pass_both_players(&mut engine);
    let original = battlefield_object_for_card(&engine, 1, HULK);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![original]))
        .unwrap();
    assert_eq!(zone(&engine, steel), Zone::Battlefield);
    craft_mana(&mut engine);
    let command = craft_with(&engine, steel, CRAFT, materials(&engine, &[island]));
    engine.apply_scenario_command(0, &command).unwrap();
    pass_both_players(&mut engine);
    assert_eq!(zone(&engine, steel), Zone::Exile);
    assert_eq!(zone(&engine, island), Zone::Exile);
}

const TWO_CREATURES: &str = r#"(id: "two_creatures", name: "Two Creatures", layout: Transform, faces: [
    (name: "Front", face_id: "front", mana_cost: "{1}", types: ["Artifact", "Creature"], power: 1, toughness: 1,
     activated_abilities: [
       (ability_id: "token", presentation: Fallback, costs: [Tap], effect: [CreateTokens(token: "craft_token", count: 1)]),
       (ability_id: "craft", presentation: Fallback,
        costs: [Mana("{1}"), ExileSelf, CraftMaterials((card_type: Some(Creature), count: 2))],
        effect: [ReturnCraftedSource], timing: SorcerySpeed),
     ],
     triggered_abilities: [(ability_id: "left", presentation: Fallback, trigger: WhenSelfLeavesBattlefield, effect: [GainLife(amount: 5)])]),
    (name: "Back", face_id: "back", mana_cost: "", types: ["Artifact"]),
])"#;

/// Rulings 2023-11-10: several materials may be split between the zones, and tokens may be used.
/// Every permanent the cost exiles triggers its own leaves-the-battlefield ability once.
#[test]
fn issue_391_two_materials_may_mix_zones_and_include_a_token() {
    let registry = Box::leak(Box::new(
        tricerules_cards::CardRegistry::from_chunks_and_tokens(
            &[
                TWO_CREATURES,
                r#"(id: "mender", name: "Mender", face_id: "mender", mana_cost: "{1}", types: ["Creature"],
                    power: 1, toughness: 1, triggered_abilities: [(ability_id: "left", presentation: Fallback,
                    trigger: WhenSelfLeavesBattlefield, effect: [GainLife(amount: 2)])])"#,
                include_str!("../../../tricerules-cards/data/forest.ron"),
                include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
            ],
            &[r#"(id: "craft_token", name: "Craft Token", face_id: "craft_token", types: ["Creature"], power: 1, toughness: 1)"#],
        )
        .expect("craft fixture"),
    ));
    let decks = vec![vec!["forest".into(); 20]; 2];
    let mut engine = GameEngine::new(registry, 391, &[0, 1], 20, Some(decks), true).unwrap();
    advance_to_main1_from_game_start(&mut engine);
    let source = inject_creature_on_battlefield(&mut engine, 0, "two_creatures");
    let mender = inject_creature_on_battlefield(&mut engine, 0, "mender");
    let card = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    apply_ability(&mut engine, 0, source, 0, vec![]).unwrap();
    pass_both_players(&mut engine);
    let token = battlefield_token_oids(&engine, 0, "craft_token")[0];
    let offered = offer(&mut engine, 0, source, CRAFT);
    // The source is a creature too, but its own cost already exiles it.
    assert_eq!(offered.choices[0].candidate_ids, [mender, token, card]);
    let mana = ManaGift {
        c: 1,
        ..Default::default()
    };
    give_mana(&mut engine, 0, mana);
    for rejected in [&[mender][..], &[mender, mender], &[mender, token, card]] {
        let command = craft_with(&engine, source, CRAFT, materials(&engine, rejected));
        assert!(engine.apply_scenario_command(0, &command).is_err());
    }

    let mut with_token = engine.clone();
    let command = craft_with(
        &with_token,
        source,
        CRAFT,
        materials(&with_token, &[token, card]),
    );
    with_token.apply_scenario_command(0, &command).unwrap();
    resolve_all(&mut with_token);
    assert_eq!(with_token.state.objects[&source].face_up_index, 1);
    assert!(battlefield_token_oids(&with_token, 0, "craft_token").is_empty());
    assert_eq!(with_token.state.players[0].life, 25);

    let command = craft_with(&engine, source, CRAFT, materials(&engine, &[mender, card]));
    engine.apply_scenario_command(0, &command).unwrap();
    resolve_all(&mut engine);
    assert_eq!(zone(&engine, source), Zone::Battlefield);
    assert_eq!(engine.state.objects[&source].face_up_index, 1);
    assert_eq!(zone(&engine, mender), Zone::Exile);
    assert_eq!(zone(&engine, card), Zone::Exile);
    assert_eq!(engine.state.players[0].life, 27);
}

fn resolve_all(engine: &mut GameEngine) {
    let ordered = answer_trigger_order_in_engine_order(engine);
    assert!(
        ordered || !engine.state.stack.is_empty(),
        "craft left nothing to resolve"
    );
    while !engine.state.stack.is_empty() {
        pass_both_players(engine);
        answer_trigger_order_in_engine_order(engine);
    }
}
