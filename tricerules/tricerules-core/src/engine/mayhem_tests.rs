//! Mayhem (CR 702.187) shapes no shipped card has yet: an instant, a card that also has
//! flashback, and a card that also has madness.
use super::*;
use crate::state::DiscardCause;

fn card(id: &str, extra: &str) -> String {
    format!(
        r#"(id: "{id}", name: "{id}", face_id: "{id}", mana_cost: "{{3}}", types: ["Instant"],
            mayhem_cost: Some("{{1}}"), {extra} spell_effect: [GainLife(amount: 1)])"#
    )
}

fn engine() -> GameEngine {
    let cards = [
        include_str!("../../../tricerules-cards/data/island.ron").to_owned(),
        include_str!("../../../tricerules-cards/data/megrim.ron").to_owned(),
        card("instant", ""),
        card("costly", "additional_costs: [DiscardCard],"),
        card("flashback", r#"flashback_cost: Some("{2}"),"#),
        card(
            "madness",
            r#"static_abilities: [(ability_id: "static_01", presentation: Fallback,
                definition: Madness(cost: "{2}"))],"#,
        ),
    ];
    let cards: Vec<&str> = cards.iter().map(String::as_str).collect();
    let registry = CardRegistry::from_chunks_and_tokens(&cards, &[]).unwrap();
    let mut engine = GameEngine::new(
        Box::leak(Box::new(registry)),
        305,
        &[0, 1],
        20,
        Some(vec![vec!["island".into(); 30]; 2]),
        true,
    )
    .unwrap();
    engine.state.opening = None;
    engine.state.turn_step = TurnStep::Main1;
    engine.state.priority_idx = 0;
    engine
}

/// Make a card in player 0's hand `card_id`.
fn in_hand(engine: &mut GameEngine, card_id: &str) -> ObjectId {
    let oid = *engine.state.players[0]
        .hand
        .iter()
        .find(|oid| engine.state.objects[oid].card_id == "island")
        .unwrap();
    engine.state.objects.get_mut(&oid).unwrap().card_id = card_id.into();
    oid
}

fn discard(engine: &mut GameEngine, oid: ObjectId) {
    resolution::perform_discard(engine, 0, oid, DiscardCause::Effect, &mut Vec::new()).unwrap();
}

fn offers(engine: &GameEngine, oid: ObjectId) -> Vec<rv1::LegalZoneCastAction> {
    let mut batch = RuledEventBatch::default();
    super::legal_actions::fill_legal(&mut batch, engine);
    batch.legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .filter(|action| action.object_id == oid)
        .cloned()
        .collect()
}

fn cast(engine: &mut GameEngine, oid: ObjectId, method: rv1::CastMethod) -> bool {
    let generation = engine.state.zone_change_generation[&oid];
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
                    source: Some(rv1::CastSource {
                        expected_zone_change_generation: Some(generation),
                        location: Some(rv1::cast_source::Location::GraveyardObjectId(oid)),
                    }),
                    cast_method: method as i32,
                    ..Default::default()
                })),
            },
        )
        .is_ok()
}

fn pass(engine: &mut GameEngine) {
    let player = engine.state.priority_player_id();
    engine
        .apply_scenario_command(
            player,
            &RuledCommand {
                cmd: Some(rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {})),
            },
        )
        .unwrap();
}

fn float(engine: &mut GameEngine, amount: u32) {
    engine.state.players[0].mana_pool.ordinary_mut().colorless = amount;
}

#[test]
fn an_instant_can_be_cast_with_mayhem_during_another_players_turn() {
    let mut e = engine();
    e.state.active_player_idx = 1;
    let oid = in_hand(&mut e, "instant");
    discard(&mut e, oid);
    assert_eq!(offers(&e, oid).len(), 1);
    float(&mut e, 1);
    assert!(cast(&mut e, oid, rv1::CastMethod::Mayhem));
}

/// CR 118.9d: a spell cast for its mayhem cost still owes its additional costs.
#[test]
fn a_mayhem_cast_still_pays_additional_costs() {
    let mut e = engine();
    let oid = in_hand(&mut e, "costly");
    discard(&mut e, oid);
    assert_eq!(
        offers(&e, oid)[0]
            .cost_choices
            .as_ref()
            .unwrap()
            .choices
            .len(),
        1
    );
    float(&mut e, 1);
    assert!(!cast(&mut e, oid, rv1::CastMethod::Mayhem));
    assert_eq!(e.state.objects[&oid].zone, Zone::Graveyard);
    let paid = e.state.players[0].hand[0];
    let command = RuledCommand {
        cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
            source: Some(rv1::CastSource {
                expected_zone_change_generation: Some(e.state.zone_change_generation[&oid]),
                location: Some(rv1::cast_source::Location::GraveyardObjectId(oid)),
            }),
            cast_method: rv1::CastMethod::Mayhem as i32,
            cost_selections: vec![rv1::CostSelection {
                cost_index: 0,
                selection: Some(rv1::cost_selection::Selection::HandIndex(0)),
            }],
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command).unwrap();
    assert_eq!(e.state.objects[&paid].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&oid].zone, Zone::Stack);
}

/// CR 514.3a: a trigger from the cleanup discard gives players priority in the same turn, so the
/// card just discarded to hand size can still be cast.
#[test]
fn a_card_discarded_to_hand_size_can_be_cast_if_cleanup_gives_priority() {
    let mut e = engine();
    let megrim = e.state.players[1].hand[0];
    e.state.objects.get_mut(&megrim).unwrap().card_id = "megrim".into();
    resolution::move_object_to_zone(&mut e.state, e.registry, megrim, Zone::Battlefield, Some(1))
        .unwrap();
    let oid = in_hand(&mut e, "instant");
    while e.state.players[0].hand.len() < 8 {
        let drawn = *e.state.players[0].library.front().unwrap();
        resolution::move_object_to_zone(&mut e.state, e.registry, drawn, Zone::Hand, None).unwrap();
    }
    for _ in 0..40 {
        if e.state.cleanup_discard_player.is_some() {
            break;
        }
        pass(&mut e);
    }
    let slot = e.state.players[0].hand.iter().position(|&id| id == oid);
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(rv1::ruled_command::Cmd::DiscardToHandSize(
                rv1::DiscardToHandSize {
                    hand_card_indices: vec![slot.unwrap() as u32],
                },
            )),
        },
    )
    .unwrap();
    assert_eq!(e.state.turn_step, TurnStep::Cleanup);
    assert_eq!(e.state.priority_player_id(), 0);
    assert_eq!(offers(&e, oid).len(), 1);
    float(&mut e, 1);
    assert!(cast(&mut e, oid, rv1::CastMethod::Mayhem));
}

#[test]
fn mayhem_and_flashback_are_separate_offers_with_their_own_costs_and_exits() {
    for (method, cost, exit) in [
        (rv1::CastMethod::Mayhem, 1, Zone::Graveyard),
        (rv1::CastMethod::Flashback, 2, Zone::Exile),
    ] {
        let mut e = engine();
        let oid = in_hand(&mut e, "flashback");
        discard(&mut e, oid);
        let published: Vec<_> = offers(&e, oid)
            .iter()
            .map(|offer| (offer.cast_method, offer.cost.clone()))
            .collect();
        assert_eq!(
            published,
            [
                (rv1::CastMethod::Flashback as i32, "{2}".to_owned()),
                (rv1::CastMethod::Mayhem as i32, "{1}".to_owned()),
            ]
        );
        float(&mut e, cost);
        assert!(cast(&mut e, oid, method));
        assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
        pass(&mut e);
        pass(&mut e);
        assert_eq!(e.state.objects[&oid].zone, exit);
    }
    // Without a discard only flashback remains.
    let mut e = engine();
    let oid = in_hand(&mut e, "flashback");
    resolution::move_object_to_zone(&mut e.state, e.registry, oid, Zone::Graveyard, None).unwrap();
    assert_eq!(offers(&e, oid).len(), 1);
    float(&mut e, 1);
    assert!(!cast(&mut e, oid, rv1::CastMethod::Mayhem));
}

/// CR 400.7k: a reference to the discarded card finds it in the graveyard after its madness cast
/// is declined, and mayhem refers to the discarded card.
#[test]
fn a_card_whose_madness_cast_was_declined_still_has_mayhem() {
    let mut e = engine();
    let oid = in_hand(&mut e, "madness");
    discard(&mut e, oid);
    assert_eq!(e.state.objects[&oid].zone, Zone::Exile);
    assert_eq!(offers(&e, oid), []);
    e.flush_staged_triggers(&mut Vec::new());
    pass(&mut e);
    pass(&mut e);
    e.submit_resolution_choice(
        0,
        &rv1::SubmitResolutionChoice {
            decision: rv1::ResolutionChoiceDecision::Decline as i32,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(e.state.objects[&oid].zone, Zone::Graveyard);
    assert_eq!(offers(&e, oid).len(), 1);
    // Any later move makes it a new object.
    for zone in [Zone::Exile, Zone::Graveyard] {
        resolution::move_object_to_zone(&mut e.state, e.registry, oid, zone, None).unwrap();
    }
    assert_eq!(offers(&e, oid), []);
}

#[test]
fn a_mayhem_cost_on_a_land_is_rejected() {
    let land = r#"(id: "land", name: "land", face_id: "land", types: ["Land"],
        mayhem_cost: Some("{1}"))"#;
    let error =
        CardRegistry::from_chunks_and_tokens(&[land], &[]).expect_err("lands are never cast");
    assert!(error.to_string().contains("Mayhem"), "{error}");
}
