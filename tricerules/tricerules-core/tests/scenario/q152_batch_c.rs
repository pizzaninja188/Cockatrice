//! Actual-card scenarios for the queue-v152 adventure cohort.
//!
//! Each card is one creature face plus an Adventure instant/sorcery. The canaries exercise the
//! printed Adventure cost and effect, the exile permission, and the later creature cast from exile.
//! The shared Adventure lifecycle is already covered by Bonecrusher Giant // Stomp.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, RuledCommand};

fn game(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), vec!["forest".into(); 20]]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn assert_adventure_exile_permission(
    engine: &mut GameEngine,
    card_id: &str,
    face_name: &str,
) -> u32 {
    let card = engine.state.players[0]
        .exile
        .iter()
        .copied()
        .find(|&object| engine.state.objects[&object].card_id == card_id)
        .unwrap_or_else(|| panic!("{card_id}: not in exile"));
    assert!(
        engine.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .any(|action| action.object_id == card && action.card_name == face_name),
        "{card_id}: missing the Adventure creature cast permission"
    );
    card
}
fn hand_slot(engine: &GameEngine, card: &str) -> usize {
    engine.state.players[0]
        .hand
        .iter()
        .position(|&object| engine.state.objects[&object].card_id == card)
        .expect("card in hand")
}

fn cast_creature_from_adventure_exile(engine: &mut GameEngine, card: &str) -> u32 {
    let action = engine.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.card_name == card)
        .unwrap_or_else(|| panic!("{card}: Adventure exile action"))
        .clone();
    let cast = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(exile_cast_source(
                action.object_id,
                engine.state.zone_change_generation[&action.object_id],
            )),
            face_index: 0,
            casting_permission_id: action.casting_permission_id,
            ..Default::default()
        })),
    };
    engine
        .apply_scenario_command(0, &cast)
        .expect("cast the creature from Adventure exile");
    resolve_entire_stack_two_player(engine);
    action.object_id
}

#[test]
fn q152_adventure_canary_simplest_rimrock_knight_pumps_then_returns_as_its_creature() {
    let mut engine = game(152_020_001);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "rimrock_knight_boulder_rush");
    let slot = hand_slot(&engine, "rimrock_knight_boulder_rush");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(bears), 1))
        .expect("cast Boulder Rush");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(bears), Some(4));
    assert_eq!(engine.effective_toughness(bears), Some(2));

    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let creature = cast_creature_from_adventure_exile(&mut engine, "Rimrock Knight");
    assert_eq!(
        engine.state.objects[&creature].zone,
        tricerules_core::Zone::Battlefield
    );
    assert_eq!(engine.effective_power(creature), Some(3));
    assert_eq!(engine.effective_toughness(creature), Some(1));
}

#[test]
fn q152_adventure_canary_hardest_faerie_guidemother_pumps_and_grants_flying() {
    let mut engine = game(152_021_001);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "faerie_guidemother_gift_of_the_fae");
    let slot = hand_slot(&engine, "faerie_guidemother_gift_of_the_fae");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(bears), 1))
        .expect("cast Gift of the Fae");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(bears), Some(4));
    assert_eq!(engine.effective_toughness(bears), Some(3));
    assert!(engine.effective_has_keyword(bears, tricerules_cards::primitives::Keyword::Flying));

    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let creature = cast_creature_from_adventure_exile(&mut engine, "Faerie Guidemother");
    assert_eq!(
        engine.state.objects[&creature].zone,
        tricerules_core::Zone::Battlefield
    );
    assert_eq!(engine.effective_power(creature), Some(1));
    assert_eq!(engine.effective_toughness(creature), Some(1));
    assert!(engine.effective_has_keyword(creature, tricerules_cards::primitives::Keyword::Flying));
}

#[test]
fn q152_adventure_cards_apply_their_printed_adventure_half() {
    // Ettercap // Web Shot: destroy only the chosen flying creature.
    let mut engine = game(152_022_001);
    let flyer = inject_creature_on_battlefield(&mut engine, 1, "ornithopter");
    let nonflyer = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "ettercap_web_shot");
    let slot = hand_slot(&engine, "ettercap_web_shot");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(flyer), 1))
        .expect("cast Web Shot");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&flyer].zone,
        tricerules_core::Zone::Graveyard
    );
    assert_eq!(
        engine.state.objects[&nonflyer].zone,
        tricerules_core::Zone::Battlefield
    );
    assert_adventure_exile_permission(&mut engine, "ettercap_web_shot", "Ettercap");

    // Order of Midnight // Alter Fate: return exactly one creature card from the graveyard.
    let mut engine = game(152_022_002);
    let fallen = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    move_permanent_to_graveyard(&mut engine, 0, fallen);
    inject_card_into_hand(&mut engine, 0, "order_of_midnight_alter_fate");
    let slot = hand_slot(&engine, "order_of_midnight_alter_fate");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(fallen), 1))
        .expect("cast Alter Fate");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&fallen].zone,
        tricerules_core::Zone::Hand
    );
    assert_adventure_exile_permission(
        &mut engine,
        "order_of_midnight_alter_fate",
        "Order of Midnight",
    );

    // Ardenvale Tactician // Dizzying Swoop: tap up to two chosen creatures.
    let mut engine = game(152_022_003);
    let first = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut engine, 1, "savannah_lions");
    inject_card_into_hand(&mut engine, 0, "ardenvale_tactician_dizzying_swoop");
    let slot = hand_slot(&engine, "ardenvale_tactician_dizzying_swoop");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let mut targets = target_object(first);
    targets.extend(target_object(second));
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, targets, 1))
        .expect("cast Dizzying Swoop");
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.objects[&first].tapped);
    assert!(engine.state.objects[&second].tapped);
    assert_adventure_exile_permission(
        &mut engine,
        "ardenvale_tactician_dizzying_swoop",
        "Ardenvale Tactician",
    );
}

#[test]
fn q152_adventure_dizzying_swoop_optional_and_stale_targets() {
    // Zero targets: the "up to two" spell still resolves and exiles the card.
    let mut engine = game(152_023_001);
    inject_card_into_hand(&mut engine, 0, "ardenvale_tactician_dizzying_swoop");
    let slot = hand_slot(&engine, "ardenvale_tactician_dizzying_swoop");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
        .expect("cast Dizzying Swoop with no targets");
    resolve_entire_stack_two_player(&mut engine);
    assert_adventure_exile_permission(
        &mut engine,
        "ardenvale_tactician_dizzying_swoop",
        "Ardenvale Tactician",
    );

    // One of two targets becomes illegal: the legal target is still tapped and the card exiled.
    let mut engine = game(152_023_002);
    let first = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut engine, 1, "savannah_lions");
    inject_card_into_hand(&mut engine, 0, "ardenvale_tactician_dizzying_swoop");
    let slot = hand_slot(&engine, "ardenvale_tactician_dizzying_swoop");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let mut targets = target_object(first);
    targets.extend(target_object(second));
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, targets, 1))
        .expect("cast Dizzying Swoop with two targets");
    move_permanent_to_graveyard(&mut engine, 1, second);
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.objects[&first].tapped);
    assert_eq!(
        engine.state.objects[&second].zone,
        tricerules_core::Zone::Graveyard
    );
    assert_adventure_exile_permission(
        &mut engine,
        "ardenvale_tactician_dizzying_swoop",
        "Ardenvale Tactician",
    );

    // Both targets become illegal: the spell does not resolve and the card goes to the graveyard.
    let mut engine = game(152_023_003);
    let first = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut engine, 1, "savannah_lions");
    inject_card_into_hand(&mut engine, 0, "ardenvale_tactician_dizzying_swoop");
    let card = engine.state.players[0]
        .hand
        .iter()
        .copied()
        .find(|&object| {
            engine.state.objects[&object].card_id == "ardenvale_tactician_dizzying_swoop"
        })
        .unwrap();
    let slot = hand_slot(&engine, "ardenvale_tactician_dizzying_swoop");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let mut targets = target_object(first);
    targets.extend(target_object(second));
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, targets, 1))
        .expect("cast Dizzying Swoop with two targets");
    move_permanent_to_graveyard(&mut engine, 0, first);
    move_permanent_to_graveyard(&mut engine, 1, second);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&card].zone,
        tricerules_core::Zone::Graveyard
    );
    assert!(!engine.state.players[0].exile.contains(&card));
}
