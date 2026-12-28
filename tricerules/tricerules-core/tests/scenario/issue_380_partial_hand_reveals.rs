//! Issue #380: "target player reveals N cards from their hand. You choose one of them."
//! The target picks what to reveal in private; only those cards become public (CR 701.20a).
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CardRegistry;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ResolutionChoiceRequired;

fn engine_with(registry: &'static CardRegistry, players: &[i32]) -> GameEngine {
    let decks = players.iter().map(|_| deck_with("forest", &[])).collect();
    let mut engine = GameEngine::new(registry, 380, players, 20, Some(decks), true).unwrap();
    advance_to_main1_from_game_start(&mut engine);
    for player in &mut engine.state.players {
        let hand = std::mem::take(&mut player.hand);
        for id in &hand {
            engine.state.objects.get_mut(id).unwrap().zone = Zone::Library;
        }
        player.library.extend(hand);
    }
    engine
}

/// Player 0's Klaw targets `target`, whose hand becomes `hand`, with one creature card in player
/// 0's graveyard: two cards are to be revealed.
fn klaw(players: &[i32], target: i32, hand: &[&str]) -> (GameEngine, Vec<u32>, RuledEventBatch) {
    let mut engine = engine_with(tricerules_cards::registry::global(), players);
    inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "klaw,_sonic_subjugator");
    let mana = ManaGift {
        b: 1,
        c: 2,
        ..Default::default()
    };
    give_mana(&mut engine, 0, mana);
    engine
        .apply_scenario_command(0, &cast_spell(0, vec![]))
        .unwrap();
    let hand = hand
        .iter()
        .map(|card| inject_card_into_hand(&mut engine, target as usize, card))
        .collect();
    pass_priority_round(&mut engine);
    let choose_target = RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            targets: target_player(target),
            ..Default::default()
        })),
    };
    engine.apply_scenario_command(0, &choose_target).unwrap();
    let mut batch = RuledEventBatch::default();
    for _ in players {
        let player = engine.state.players[engine.state.priority_idx].id;
        batch = engine.apply_scenario_command(player, &pass()).unwrap();
    }
    (engine, hand, batch)
}

fn choose(engine: &mut GameEngine, player: i32, cards: &[u32]) -> RuledEventBatch {
    engine
        .apply_scenario_command(player, &submit_resolution_choice(cards.to_vec()))
        .unwrap()
}

fn assert_controller_choice(choice: &ResolutionChoiceRequired, target: i32, shown: &[u32]) {
    assert_eq!(choice.choice_kind(), ChoiceKind::OpponentHand);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (1, 1));
    assert_eq!(choice.candidate_object_ids, shown);
    assert_eq!(choice.candidate_names.len(), shown.len());
    let reveal = choice.public_reveal.as_ref().expect("public reveal");
    assert_eq!(reveal.zone_owner_player_id, target);
    let revealed: Vec<_> = reveal.cards.iter().map(|card| card.object_id).collect();
    assert_eq!(revealed, shown);
}

#[test]
fn the_target_picks_in_private_and_only_the_picked_cards_are_revealed() {
    let (mut engine, hand, parked) = klaw(
        &[0, 1],
        1,
        &["murder", "serra_angel", "ornithopter", "shock"],
    );
    let first = find_resolution_choice(&parked).expect("the target's own choice");
    assert_eq!(first.choice_kind(), ChoiceKind::HandCards);
    assert_eq!(first.deciding_player_id, 1);
    assert_eq!((first.min, first.max), (2, 2));
    assert_eq!(first.candidate_object_ids, hand);
    assert!(first.public_reveal.is_none(), "nothing is public yet");

    let before = engine.diagnostic_snapshot().unwrap();
    let answer = submit_resolution_choice(vec![hand[0], hand[2]]);
    assert!(engine.apply_scenario_command(0, &answer).is_err());
    assert_eq!(engine.diagnostic_snapshot().unwrap(), before);

    let revealed = choose(&mut engine, 1, &[hand[0], hand[2]]);
    let second = find_resolution_choice(&revealed).expect("the controller's choice");
    assert_controller_choice(&second, 1, &[hand[0], hand[2]]);
    // The full state view is filtered by the relay; what these events say must not name the rest.
    for event in parked.events.iter().chain(&revealed.events) {
        if let Some(Ev::Log(log)) = &event.ev {
            assert!(!log.text.contains("Serra Angel") && !log.text.contains("Shock"));
        }
    }
    choose(&mut engine, 0, &[hand[2]]);
    assert_eq!(engine.state.objects[&hand[2]].zone, Zone::Graveyard);
    assert_eq!(engine.state.players[1].hand, [hand[0], hand[1], hand[3]]);
    assert!(engine.state.pending_resolution.is_none() && engine.state.stack.is_empty());
}

#[test]
fn a_hand_no_larger_than_the_count_is_revealed_whole() {
    for cards in [&["murder", "shock"][..], &["murder"][..]] {
        let (mut engine, hand, parked) = klaw(&[0, 1], 1, cards);
        let choice = find_resolution_choice(&parked).expect("the controller's choice");
        assert_controller_choice(&choice, 1, &hand);
        choose(&mut engine, 0, &hand[..1]);
        assert_eq!(engine.state.objects[&hand[0]].zone, Zone::Graveyard);
    }
    let (engine, _, _) = klaw(&[0, 1], 1, &[]);
    assert!(engine.state.pending_resolution.is_none() && engine.state.stack.is_empty());
}

#[test]
fn klaw_can_target_its_controller() {
    let (mut engine, hand, _) = klaw(&[0, 1], 0, &["murder", "shock", "ornithopter"]);
    let revealed = choose(&mut engine, 0, &hand[1..]);
    let choice = find_resolution_choice(&revealed).expect("the controller's choice");
    assert_controller_choice(&choice, 0, &hand[1..]);
    choose(&mut engine, 0, &hand[2..]);
    assert_eq!(engine.state.players[0].hand, hand[..2]);
}

/// CR 800.4a: the resolving ability finishes without the player who left. Library of Leng adds a
/// third choice for the target, over where the discarded card goes.
#[test]
fn the_game_goes_on_when_the_target_leaves_during_any_choice() {
    for answered in 0..3 {
        let (mut engine, hand, _) = klaw(&[0, 1, 2], 1, &["murder", "shock", "ornithopter"]);
        inject_permanent_on_battlefield(&mut engine, 1, "library_of_leng");
        if answered > 0 {
            choose(&mut engine, 1, &hand[..2]);
        }
        if answered > 1 {
            let parked = choose(&mut engine, 0, &hand[..1]);
            let destination = find_resolution_choice(&parked).expect("Library of Leng's choice");
            assert_eq!(destination.deciding_player_id, 1);
        }
        engine.apply_scenario_command(1, &concede()).unwrap();
        assert!(
            engine.state.pending_resolution.is_none(),
            "stranded after {answered} choices"
        );
        assert!(engine.state.stack.is_empty());
        engine.apply_scenario_command(0, &pass()).unwrap();
        engine.apply_scenario_command(2, &pass()).unwrap();
    }
}

#[test]
fn a_zero_count_reveals_nothing_and_a_filtered_choice_shows_only_the_picked_cards() {
    let fixture = r#"(
      id: "reveal_fixture", name: "Reveal Fixture", face_id: "reveal_fixture", mana_cost: "{0}",
      types: ["Sorcery"],
      spell_effect: [ChooseHandCards(
        action: Discard, count: 1, target: (kind: AnyPlayer), chooser: Controller,
        card_filter: Some(Nonland), visibility: PublicReveal,
        reveals: Some(Count(GraveyardCards(owners: Controller, filter: Some((card_type: Some(Land)))))),
      )],
    )"#;
    let registry: &'static CardRegistry = Box::leak(Box::new(
        CardRegistry::from_chunks_and_tokens(
            &[
                fixture,
                include_str!("../../../tricerules-cards/data/forest.ron"),
                include_str!("../../../tricerules-cards/data/shock.ron"),
            ],
            &[],
        )
        .unwrap(),
    ));
    let reveals = |batch: &RuledEventBatch| -> Vec<u32> {
        let cards = batch.events.iter().filter_map(|event| match &event.ev {
            Some(Ev::CardsRevealed(reveal)) => Some(reveal.cards.iter().map(|c| c.object_id)),
            _ => None,
        });
        cards.flatten().collect()
    };
    for lands in 0..2 {
        let mut engine = engine_with(registry, &[0, 1]);
        for _ in 0..lands {
            inject_graveyard_card(&mut engine, 0, "forest");
        }
        inject_card_into_hand(&mut engine, 0, "reveal_fixture");
        let forest = inject_card_into_hand(&mut engine, 1, "forest");
        let shock = inject_card_into_hand(&mut engine, 1, "shock");
        engine
            .apply_scenario_command(0, &cast_spell(0, target_player(1)))
            .unwrap();
        let mut batch = pass_both_players_with_batch(&mut engine);
        if lands == 1 {
            assert!(reveals(&batch).is_empty());
            batch = choose(&mut engine, 1, &[forest]);
        }
        let expected = if lands == 1 { vec![forest] } else { vec![] };
        assert_eq!(reveals(&batch), expected);
        assert!(engine.state.pending_resolution.is_none() && engine.state.stack.is_empty());
        assert_eq!(engine.state.players[1].hand, [forest, shock]);
    }
}
