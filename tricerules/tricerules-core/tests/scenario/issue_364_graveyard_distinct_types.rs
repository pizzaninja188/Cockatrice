//! Issue #364: "the number of card types among cards in your graveyard" as a resolving quantity.
//!
//! Broodspinner's token count and Peer Past the Veil's draw count read the shared
//! `GraveyardCards(aggregate: DistinctCardTypes)` quantity as each instruction resolves
//! (CR 608.2h). The value is a count of distinct card types (CR 205.2a) over public, nontoken
//! cards in the controller's own graveyard (CR 404.2): a card with two types adds both, repeated
//! types count once, and an opponent's graveyard is ignored. Broodspinner is sacrificed as a cost
//! (CR 602.2, 118.3), so it is already in the graveyard when its ability resolves; Peer Past the
//! Veil is still on the stack while it resolves (CR 608.2n) and discards first (CR 608.2c).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

fn engine_with(seed: u64, own: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("forest", own), deck_with("forest", &[])]);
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

fn activate_from_battlefield(engine: &GameEngine, permanent: u32) -> RuledCommand {
    let mut command = activate_ability_with_costs(permanent, 0, Vec::new(), Vec::new());
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.source_zone = tricerules_proto::ruled::v1::AbilitySourceZone::Battlefield as i32;
    ability.expected_zone_change_generation = engine
        .state
        .zone_change_generation
        .get(&permanent)
        .copied()
        .unwrap_or(0);
    command
}

fn broodspinner_mana(engine: &mut GameEngine) {
    give_mana(
        engine,
        0,
        ManaGift {
            b: 1,
            g: 1,
            c: 4,
            ..Default::default()
        },
    );
}

#[test]
fn issue_364_broodspinner_counts_distinct_types_including_itself() {
    let mut engine = engine_with(364_001, &[]);
    // Artifact creature (two types), a repeated creature, a land and an instant: four types.
    inject_graveyard_card(&mut engine, 0, "ornithopter");
    inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    inject_graveyard_card(&mut engine, 0, "forest");
    inject_graveyard_card(&mut engine, 0, "lightning_bolt");
    // The opponent's sorcery is in another graveyard and never counts.
    inject_graveyard_card(&mut engine, 1, "divination");
    let spinner = inject_creature_on_battlefield(&mut engine, 0, "broodspinner");
    broodspinner_mana(&mut engine);

    engine
        .apply_scenario_command(0, &activate_from_battlefield(&engine, spinner))
        .expect("activate Broodspinner");
    assert_eq!(
        engine.state.objects[&spinner].zone,
        Zone::Graveyard,
        "the sacrifice cost is paid before the ability resolves"
    );
    // Its own creature type is already represented, so the count stays four.
    inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    resolve_entire_stack_two_player(&mut engine);

    let insects = battlefield_token_oids(&engine, 0, "insect_bg_1_1_flying");
    assert_eq!(
        insects.len(),
        4,
        "artifact, creature, land and instant; duplicates and the opponent's sorcery add nothing"
    );
    for oid in &insects {
        assert!(engine.effective_has_keyword(*oid, tricerules_cards::Keyword::Flying));
        assert_eq!(engine.effective_power(*oid), Some(1));
        assert_eq!(engine.effective_toughness(*oid), Some(1));
    }
    assert!(battlefield_token_oids(&engine, 1, "insect_bg_1_1_flying").is_empty());
}

#[test]
fn issue_364_broodspinner_alone_in_the_graveyard_counts_its_creature_type() {
    let mut engine = engine_with(364_002, &[]);
    let spinner = inject_creature_on_battlefield(&mut engine, 0, "broodspinner");
    broodspinner_mana(&mut engine);
    engine
        .apply_scenario_command(0, &activate_from_battlefield(&engine, spinner))
        .expect("activate Broodspinner with an empty graveyard");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        battlefield_token_oids(&engine, 0, "insect_bg_1_1_flying").len(),
        1,
        "the sacrificed Broodspinner is the only card: one type"
    );
}

#[test]
fn issue_364_broodspinner_rejects_activation_without_its_full_cost() {
    let mut engine = engine_with(364_003, &[]);
    let spinner = inject_creature_on_battlefield(&mut engine, 0, "broodspinner");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 1,
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &activate_from_battlefield(&engine, spinner))
        .expect_err("{4}{B}{G} is unpaid with five mana");
    assert_eq!(engine.state.objects[&spinner].zone, Zone::Battlefield);
}

#[test]
fn issue_364_broodspinner_entry_surveils_two() {
    let mut engine = engine_with(364_004, &["broodspinner"]);
    let top: Vec<u32> = ["grizzly_bears", "forest", "island"]
        .iter()
        .map(|card| inject_library_card(&mut engine, 0, card))
        .collect();
    engine.state.players[0]
        .library
        .retain(|oid| !top.contains(oid));
    for &oid in top.iter().rev() {
        engine.state.players[0].library.push_front(oid);
    }
    move_ready_to_battlefield(&mut engine, 0, "broodspinner");
    answer_trigger_order_in_engine_order(&mut engine);
    engine.apply_scenario_command(0, &pass()).expect("p0 pass");
    let batch = engine
        .apply_scenario_command(1, &pass())
        .expect("the entry trigger resolves");
    let choice = find_resolution_choice(&batch).expect("surveil choice");
    assert_eq!(choice.candidate_object_ids, top[..2]);
    assert_eq!((choice.min, choice.max), (0, 2));
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("bin the first looked card");
    assert_eq!(engine.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&top[1]].zone, Zone::Library);
}

#[test]
fn issue_364_peer_past_the_veil_discards_then_draws_card_types() {
    let mut engine = engine_with(364_010, &[]);
    // Graveyard before casting: a land. The discarded hand adds a creature, an artifact creature
    // and a second land; Peer itself (an instant) is on the stack and does not count.
    inject_graveyard_card(&mut engine, 0, "forest");
    inject_graveyard_card(&mut engine, 1, "lightning_bolt");
    let peer = inject_card_into_hand(&mut engine, 0, "peer_past_the_veil");
    let discarded: Vec<u32> = ["grizzly_bears", "ornithopter", "mountain"]
        .iter()
        .map(|card| inject_card_into_hand(&mut engine, 0, card))
        .collect();
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let library_before = engine.state.players[0].library.len();
    let index = hand_index_for_card(&engine, 0, "peer_past_the_veil");
    engine
        .apply_scenario_command(0, &cast_spell(index, Vec::new()))
        .expect("cast Peer Past the Veil");
    resolve_entire_stack_two_player(&mut engine);

    for oid in &discarded {
        assert_eq!(engine.state.objects[oid].zone, Zone::Graveyard, "discarded");
    }
    assert_eq!(engine.state.objects[&peer].zone, Zone::Graveyard);
    assert_eq!(
        engine.state.players[0].hand.len(),
        3,
        "land, creature and artifact: three cards; Peer and the opponent's instant are excluded"
    );
    assert_eq!(engine.state.players[0].library.len(), library_before - 3);
}

#[test]
fn issue_364_peer_past_the_veil_with_an_empty_hand_and_graveyard_draws_nothing() {
    let mut engine = engine_with(364_011, &[]);
    let peer = inject_card_into_hand(&mut engine, 0, "peer_past_the_veil");
    engine.state.players[0].hand.retain(|oid| *oid == peer);
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    let library_before = engine.state.players[0].library.len();
    engine
        .apply_scenario_command(0, &cast_spell(0, Vec::new()))
        .expect("cast Peer Past the Veil");
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.players[0].hand.is_empty());
    assert_eq!(
        engine.state.players[0].library.len(),
        library_before,
        "an empty graveyard has no card types while Peer is still resolving"
    );
}
