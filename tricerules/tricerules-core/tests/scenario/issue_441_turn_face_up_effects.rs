//! Issue #441: spell and ability effects that turn a face-down creature face up (CR 708.8).
//!
//! The effect pays no cost and needs no creature card (2004-10-04 Break Open and Ixidor rulings),
//! a "can't be turned face up" ability stops it as it stops the special action (CR 101.2;
//! 2024-02-02 Showstopping Surprise ruling), and a manifested instant or sorcery card is revealed
//! and stays face down (CR 701.40g). Expected bodies are printed Oracle values.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_core::{AttachmentRecipient, GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_event::Ev;

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("mountain", &[]), deck_with("swamp", &[])]);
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

/// Put a card from outside the game onto the battlefield without casting it.
fn place(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    put_creature_on_battlefield(e, player, card_id)
}

fn face_down_permanent(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object_id = place(e, player, card_id);
    e.state
        .objects
        .get_mut(&object_id)
        .expect("relocated permanent")
        .face_down = true;
    object_id
}

/// Cast a permanent spell for its mana and resolve it, so its static abilities apply.
fn cast_permanent(e: &mut GameEngine, card_id: &str, mana: ManaGift, targets: Vec<u32>) -> u32 {
    inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card_id);
    let target = targets
        .first()
        .map_or_else(Vec::new, |&id| target_object(id));
    e.apply_scenario_command(0, &cast_spell(slot, target))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, card_id)
}

fn cast_ixidor(e: &mut GameEngine) -> u32 {
    cast_permanent(
        e,
        "ixidor,_reality_sculptor",
        ManaGift {
            u: 2,
            c: 3,
            ..Default::default()
        },
        vec![],
    )
}

fn cast_break_open(e: &mut GameEngine, target: u32) -> Result<(), String> {
    inject_card_into_hand(e, 0, "break_open");
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "break_open");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Activate Ixidor's {2}{U} ability and resolve it, returning every resolved event.
fn ixidor_turns_face_up(e: &mut GameEngine, ixidor: u32, target: u32) -> Vec<Ev> {
    give_mana(
        e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &activate_ability_for(e, ixidor, 0, target_object(target)),
    )
    .expect("activate Ixidor");
    let first = e
        .apply_scenario_command(0, &pass())
        .expect("controller pass");
    let resolved = e.apply_scenario_command(1, &pass()).expect("resolve");
    assert!(e.state.stack.is_empty());
    first
        .events
        .into_iter()
        .chain(resolved.events)
        .filter_map(|event| event.ev)
        .collect()
}

fn faced_up(events: &[Ev], object_id: u32) -> bool {
    events.iter().any(|event| {
        matches!(event, Ev::FaceChanged(changed)
            if changed.object_id == object_id && !changed.face_down)
    })
}

#[test]
fn issue_441_break_open_turns_an_opponents_face_down_creature_face_up_for_free() {
    let mut e = engine(441_001);
    let angel = face_down_permanent(&mut e, 1, "serra_angel");
    let opponent_pool = e.state.players[1].mana_pool.unrestricted();

    cast_break_open(&mut e, angel).expect("cast Break Open");
    e.apply_scenario_command(0, &pass()).expect("caster pass");
    let resolved = e.apply_scenario_command(1, &pass()).expect("resolve");

    assert!(!e.state.objects[&angel].face_down);
    assert_eq!(e.state.objects[&angel].controller, 1);
    assert_eq!(
        (e.effective_power(angel), e.effective_toughness(angel)),
        (Some(4), Some(4)),
        "Serra Angel's printed body"
    );
    assert!(e.effective_has_keyword(angel, tricerules_cards::Keyword::Flying));
    assert_eq!(
        e.state.players[1].mana_pool.unrestricted(),
        opponent_pool,
        "its controller pays nothing"
    );
    let events: Vec<_> = resolved.events.into_iter().filter_map(|e| e.ev).collect();
    assert!(faced_up(&events, angel));
    assert!(events
        .iter()
        .any(|event| matches!(event, Ev::FaceChanged(changed)
        if changed.object_id == angel && changed.controller_player_id == 1)));
}

#[test]
fn issue_441_break_open_targets_only_face_down_creatures_an_opponent_controls() {
    let mut e = engine(441_002);
    let own = face_down_permanent(&mut e, 0, "serra_angel");
    let face_up = place(&mut e, 1, "grizzly_bears");
    assert!(cast_break_open(&mut e, own).is_err(), "you control it");
    assert!(cast_break_open(&mut e, face_up).is_err(), "it is face up");
    assert!(e.state.stack.is_empty());
    assert!(e.state.objects[&own].face_down);
}

#[test]
fn issue_441_break_open_does_nothing_if_its_target_was_turned_face_up_in_response() {
    let mut e = engine(441_003);
    let angel = face_down_permanent(&mut e, 1, "serra_angel");
    cast_break_open(&mut e, angel).expect("cast Break Open");
    // The target stops being face down before resolution, so it is an illegal target.
    e.state.objects.get_mut(&angel).expect("angel").face_down = false;
    let generation = e.state.face_change_generation.get(&angel).copied();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.face_change_generation.get(&angel).copied(),
        generation,
        "no second face change"
    );
    assert_eq!(
        e.state.objects[&e.state.players[0].graveyard[0]].card_id,
        "break_open"
    );
}

#[test]
fn issue_441_ixidor_pumps_every_face_down_creature_only_while_it_is_face_down() {
    let mut e = engine(441_004);
    let ixidor = cast_ixidor(&mut e);
    let mine = face_down_permanent(&mut e, 0, "serra_angel");
    let theirs = face_down_permanent(&mut e, 1, "grizzly_bears");
    let face_up = place(&mut e, 1, "craw_wurm");

    for face_down in [mine, theirs] {
        assert_eq!(
            (
                e.effective_power(face_down),
                e.effective_toughness(face_down)
            ),
            (Some(3), Some(3)),
            "a 2/2 face-down creature gets +1/+1 whoever controls it"
        );
    }
    assert_eq!(
        (e.effective_power(face_up), e.effective_toughness(face_up)),
        (Some(6), Some(4))
    );
    assert_eq!(
        (e.effective_power(ixidor), e.effective_toughness(ixidor)),
        (Some(3), Some(4))
    );

    let events = ixidor_turns_face_up(&mut e, ixidor, theirs);
    assert!(faced_up(&events, theirs));
    assert!(!e.state.objects[&theirs].face_down);
    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(2), Some(2)),
        "Grizzly Bears is no longer a face-down creature"
    );
    assert_eq!(e.effective_power(mine), Some(3));
}

#[test]
fn issue_441_an_effect_turns_a_manifested_land_card_face_up_as_a_land() {
    let mut e = engine(441_005);
    let ixidor = cast_ixidor(&mut e);
    let plains = face_down_permanent(&mut e, 1, "plains");
    assert!(e.characteristics(plains).expect("manifest").is_creature());

    let events = ixidor_turns_face_up(&mut e, ixidor, plains);

    assert!(faced_up(&events, plains), "no creature card is required");
    let land = e.characteristics(plains).expect("face-up land");
    assert!(land.has_type("Land"));
    assert!(!land.is_creature());
    assert_eq!(e.state.objects[&plains].zone, Zone::Battlefield);
}

#[test]
fn issue_441_a_manifested_instant_is_revealed_and_stays_face_down() {
    let mut e = engine(441_006);
    let ixidor = cast_ixidor(&mut e);
    let bolt = face_down_permanent(&mut e, 1, "lightning_bolt");
    let generation = e.state.face_change_generation.get(&bolt).copied();

    let events = ixidor_turns_face_up(&mut e, ixidor, bolt);

    assert!(e.state.objects[&bolt].face_down);
    assert!(!events
        .iter()
        .any(|event| matches!(event, Ev::FaceChanged(changed) if changed.object_id == bolt)));
    assert_eq!(
        e.state.face_change_generation.get(&bolt).copied(),
        generation
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Ev::CardsRevealed(reveal)
            if reveal.cards.iter().any(|card| card.object_id == bolt
                && card.card_id == "lightning_bolt"))),
        "CR 701.40g: its controller reveals it"
    );
    assert_eq!(
        (e.effective_power(bolt), e.effective_toughness(bolt)),
        (Some(3), Some(3)),
        "still a face-down 2/2 under Ixidor"
    );
}

#[test]
fn issue_441_cant_be_turned_face_up_stops_effects_as_well_as_the_special_action() {
    let mut e = engine(441_007);
    let ixidor = cast_ixidor(&mut e);
    let angel = face_down_permanent(&mut e, 1, "serra_angel");
    let aura = cast_permanent(
        &mut e,
        "unable_to_scream",
        ManaGift {
            u: 1,
            ..Default::default()
        },
        vec![angel],
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(angel))
    );

    let events = ixidor_turns_face_up(&mut e, ixidor, angel);
    assert!(e.state.objects[&angel].face_down);
    assert!(!faced_up(&events, angel));

    cast_break_open(&mut e, angel).expect("still a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&angel].face_down);
}

#[test]
fn issue_441_skirk_alarmist_turns_your_creature_face_up_then_sacrifices_it_at_the_end_step() {
    let mut e = engine(441_008);
    let alarmist = cast_permanent(
        &mut e,
        "skirk_alarmist",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        vec![],
    );
    assert!(e.state.objects[&alarmist].summoning_sick);
    let angel = face_down_permanent(&mut e, 0, "serra_angel");
    let theirs = face_down_permanent(&mut e, 1, "grizzly_bears");

    assert!(
        e.apply_scenario_command(
            0,
            &activate_ability_for(&e, alarmist, 0, target_object(theirs))
        )
        .is_err(),
        "only a face-down creature you control"
    );
    e.apply_scenario_command(
        0,
        &activate_ability_for(&e, alarmist, 0, target_object(angel)),
    )
    .expect("haste: tap the Alarmist the turn it arrives");
    assert!(e.state.objects[&alarmist].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert!(!e.state.objects[&angel].face_down);
    assert_eq!(e.effective_power(angel), Some(4));
    assert!(e.state.objects[&theirs].face_down);

    // Through combat and the second main phase to the end step.
    while e.state.turn_step != TurnStep::EndStep {
        e.apply_scenario_command(0, &primitive_yield())
            .expect("advance toward the end step");
    }
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&angel].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&alarmist].zone, Zone::Battlefield);
}
