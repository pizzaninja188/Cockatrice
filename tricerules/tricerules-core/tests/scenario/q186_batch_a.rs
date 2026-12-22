//! Actual-card scenarios for the queue-v186 three-family batch.
//!
//! * `q186-01-etb-modal-extensions`: Cleanup Crew, Dominion Assault Force,
//!   Rogue Artificial Intelligence, Saurian Symbiote.
//! * `q186-02-destroy-and-draw`: Annihilate, Mirrodin Avenged, You Are Already Dead.
//! * `q186-03-modal-removal`: Return to Nature, Start from Scratch, Tyrant's Scorn,
//!   Repel the Vile, Cast into the Fire.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, ActivateAbility, ChoiceKind, ChooseTriggerTarget,
    RuledCommand, SelectedSpellMode, TargetRef, TargetRefKind, TriggerNeedsTarget,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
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

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn zone_counts(e: &GameEngine, player: usize) -> (usize, usize, usize) {
    let p = &e.state.players[player];
    (p.hand.len(), p.library.len(), p.graveyard.len())
}

fn choose_trigger_mode(mode_index: u32, targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: vec![SelectedSpellMode {
                mode_index,
                targets,
            }],
            targets: Vec::new(),
        })),
    }
}

fn player_target(player_index: usize) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_index as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn graveyard_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Graveyard as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn cast_and_wait_for_etb_trigger(
    e: &mut GameEngine,
    card_id: &str,
    cost: ManaGift,
) -> (u32, TriggerNeedsTarget) {
    let slot = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, cost);
    let hand_slot = hand_index_for_card(e, 0, card_id);
    semantic::accepted(e, 0, &cast_spell(hand_slot, vec![]));
    assert_eq!(
        pool(e, 0),
        (0, 0, 0, 0, 0, 0),
        "{card_id}: exact printed cost"
    );
    let mut batch = pass_both_players_with_batch(e);
    for _ in 0..4 {
        if e.state.objects[&slot].zone == Zone::Battlefield
            && batch
                .events
                .iter()
                .any(|event| matches!(&event.ev, Some(Ev::TriggerNeedsTarget(_))))
        {
            break;
        }
        if e.state.stack.is_empty() {
            break;
        }
        batch = pass_both_players_with_batch(e);
    }
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{card_id}: resolves onto the battlefield"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{card_id}: printed entry trigger waits for its mode"
    );
    let prompt = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::TriggerNeedsTarget(prompt)) => Some(prompt.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{card_id}: entry trigger publishes its mode offer"));
    (slot, prompt)
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn move_graveyard_card_to_exile(e: &mut GameEngine, player: usize, object_id: u32) {
    e.state.players[player]
        .graveyard
        .retain(|id| *id != object_id);
    e.state.players[player].exile.push(object_id);
    e.state
        .objects
        .get_mut(&object_id)
        .expect("graveyard card")
        .zone = Zone::Exile;
    *e.state.zone_change_generation.entry(object_id).or_default() += 1;
}

fn hand_ability(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.c > 0 {
        m.c -= 1;
    } else if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else {
        m.g -= 1;
    }
    m
}

fn cast_targeted_to_stack(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, targets));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    card_oid
}

fn cast_modal_to_stack(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    modes: Vec<(u32, Vec<TargetRef>)>,
) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_modal_spell(slot, modes));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    card_oid
}

fn cast_modal_card(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    modes: Vec<(u32, Vec<TargetRef>)>,
) -> u32 {
    let card_oid = cast_modal_to_stack(e, card, payment, modes);
    resolve_entire_stack_two_player(e);
    card_oid
}

fn cast_targeted_card(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card_oid = cast_targeted_to_stack(e, card, payment, targets);
    resolve_entire_stack_two_player(e);
    card_oid
}

fn cast_spell_card(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    resolve_entire_stack_two_player(e);
    card_oid
}

fn deal_shock(e: &mut GameEngine, target: u32) {
    inject_card_into_hand(e, 0, "shock");
    give_mana(e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(e, 0, "shock");
    semantic::accepted(e, 0, &cast_spell(slot, target_object(target)));
    resolve_entire_stack_two_player(e);
}

fn revealed_card(batch: &RuledEventBatch, object_id: u32, card_name: &str) -> bool {
    batch.events.iter().any(|event| {
        matches!(
            &event.ev,
            Some(Ev::CardsRevealed(reveal))
                if reveal
                    .cards
                    .iter()
                    .any(|card| card.object_id == object_id && card.card_name == card_name)
        )
    })
}

fn shuffle_log_count(batch: &RuledEventBatch, player: i32) -> usize {
    batch
        .events
        .iter()
        .filter(|event| {
            matches!(
                &event.ev,
                Some(Ev::Log(log)) if log.text == format!("P{player} shuffles their library.")
            )
        })
        .count()
}

// ============================================================================
// Family 1: ETB modal extensions
// ============================================================================

#[test]
fn q186_canary_etb_modal_simplest_saurian_symbiote() {
    let mut e = engine(186_010_001);
    let opponent_zones = zone_counts(&e, 1);
    let (symbiote, offer) =
        cast_and_wait_for_etb_trigger(&mut e, "saurian_symbiote", mana(0, 0, 0, 0, 1, 3));
    assert_eq!(
        (e.effective_power(symbiote), e.effective_toughness(symbiote)),
        (Some(2), Some(3)),
        "printed 2/3 body"
    );
    assert!(e.effective_has_keyword(symbiote, Keyword::Reach));
    assert_eq!(offer.modes.len(), 2, "two printed modes");
    assert!(offer.modes.iter().all(|mode| mode.selectable));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&symbiote].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(symbiote), e.effective_toughness(symbiote)),
        (Some(3), Some(4))
    );
    assert!(battlefield_token_oids(&e, 0, "saproling_g_1_1").is_empty());
    assert_eq!(zone_counts(&e, 1), opponent_zones);

    let mut e = engine(186_010_002);
    let opponent_zones = zone_counts(&e, 1);
    let (symbiote, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "saurian_symbiote", mana(0, 0, 0, 0, 1, 3));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&symbiote].counter_count(CounterKind::PlusOnePlusOne),
        0
    );
    let tokens = battlefield_token_oids(&e, 0, "saproling_g_1_1");
    assert_eq!(
        tokens.len(),
        1,
        "exactly one Saproling token under the controller"
    );
    assert!(battlefield_token_oids(&e, 1, "saproling_g_1_1").is_empty());
    let characteristics = e.characteristics(tokens[0]).expect("token characteristics");
    assert_eq!(characteristics.names, vec!["Saproling".to_string()]);
    assert_eq!(
        characteristics.types,
        vec!["Creature".to_string(), "Saproling".to_string()]
    );
    assert_eq!(characteristics.colors, vec![Color::Green]);
    assert_eq!(characteristics.power, Some(1));
    assert_eq!(characteristics.toughness, Some(1));
    assert!(characteristics.keywords.is_empty());
    assert_eq!(zone_counts(&e, 1), opponent_zones);
}

#[test]
fn q186_canary_etb_modal_hardest_rogue_ai() {
    let mut e = engine(186_011_001);
    let opponent_zones = zone_counts(&e, 1);
    let (rogue, offer) = cast_and_wait_for_etb_trigger(
        &mut e,
        "rogue_artificial_intelligence",
        mana(0, 0, 2, 0, 0, 4),
    );
    assert_eq!(
        (e.effective_power(rogue), e.effective_toughness(rogue)),
        (Some(6), Some(5)),
        "printed 6/5 artifact creature body"
    );
    assert_eq!(offer.modes.len(), 2);
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 23);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(zone_counts(&e, 1), opponent_zones);

    let mut e = engine(186_011_002);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears", "island"]);
    let library_before = e.state.players[0].library.len();
    let (_rogue, _offer) = cast_and_wait_for_etb_trigger(
        &mut e,
        "rogue_artificial_intelligence",
        mana(0, 0, 2, 0, 0, 4),
    );
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("surveil 2 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 2));
    assert!(choice.ordered);
    assert_eq!(choice.candidate_object_ids, vec![top[0], top[1]]);
    assert!(choice.public_reveal.is_none(), "surveil is private");
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![top[0]]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[1]));
    assert!(e.state.pending_resolution.is_none());

    let mut e = engine(186_011_003);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears", "island"]);
    let (_rogue, _offer) = cast_and_wait_for_etb_trigger(
        &mut e,
        "rogue_artificial_intelligence",
        mana(0, 0, 2, 0, 0, 4),
    );
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("surveil 2 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![top[0], top[1]]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[2]));

    let mut e = engine(186_011_004);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears", "island"]);
    let (_rogue, _offer) = cast_and_wait_for_etb_trigger(
        &mut e,
        "rogue_artificial_intelligence",
        mana(0, 0, 2, 0, 0, 4),
    );
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("surveil 2 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    let ordering = semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![]));
    let order_choice = find_resolution_choice(&ordering).expect("top-order choice");
    assert_eq!((order_choice.min, order_choice.max), (2, 2));
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![top[0], top[1]]));
    assert_eq!(
        e.state.players[0]
            .library
            .iter()
            .take(2)
            .copied()
            .collect::<Vec<_>>(),
        vec![top[1], top[0]]
    );
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
}

#[test]
fn q186_etb_modal_extensions_cast_exact_costs_and_print_bodies() {
    let cases = [
        ("cleanup_crew", mana(0, 0, 0, 0, 2, 4), (6, 6), &[][..], 4),
        (
            "dominion_assault_force",
            mana(0, 0, 0, 0, 1, 3),
            (4, 4),
            &[Keyword::Vigilance][..],
            2,
        ),
        (
            "rogue_artificial_intelligence",
            mana(0, 0, 2, 0, 0, 4),
            (6, 5),
            &[][..],
            2,
        ),
        (
            "saurian_symbiote",
            mana(0, 0, 0, 0, 1, 3),
            (2, 3),
            &[Keyword::Reach][..],
            2,
        ),
    ];
    for (index, (id, cost, body, keywords, mode_count)) in cases.into_iter().enumerate() {
        let mut e = engine(186_020_000 + index as u64);
        let _own_bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let opponent_zones = zone_counts(&e, 1);
        let (source, offer) = cast_and_wait_for_etb_trigger(&mut e, id, cost);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(body.0), Some(body.1)),
            "{id}: printed body before mode resolution"
        );
        for keyword in keywords {
            assert!(
                e.effective_has_keyword(source, *keyword),
                "{id}: printed keyword {keyword:?}"
            );
        }
        assert_eq!(
            offer.modes.len(),
            mode_count,
            "{id}: printed bullet mode count"
        );
        if id == "cleanup_crew" {
            // No artifact, enchantment or graveyard card exists, so the three target modes are
            // unavailable while the life-gain mode remains selectable.
            assert!(offer.modes[0..3].iter().all(|mode| !mode.selectable));
            assert!(offer.modes[3].selectable);
            semantic::accepted(&mut e, 0, &choose_trigger_mode(3, vec![]));
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(e.state.players[0].life, 24);
        } else if id == "dominion_assault_force" {
            // Empty graveyard makes the target mode unavailable; surveil 1 remains selectable.
            assert!(!offer.modes[0].selectable);
            assert!(offer.modes[1].selectable);
            semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
            let resolving = pass_both_players_with_batch(&mut e);
            let choice = find_resolution_choice(&resolving).expect("surveil 1 choice");
            assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
            semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![]));
        } else if id == "rogue_artificial_intelligence" {
            semantic::accepted(&mut e, 0, &choose_trigger_mode(0, vec![]));
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(e.state.players[0].life, 23);
        } else {
            semantic::accepted(&mut e, 0, &choose_trigger_mode(0, vec![]));
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(
                e.state.objects[&source].counter_count(CounterKind::PlusOnePlusOne),
                1
            );
        }
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield, "{id}");
        assert_eq!(zone_counts(&e, 1), opponent_zones, "{id}: opponent zones");
        assert!(e.state.stack.is_empty(), "{id}");
    }
}

#[test]
fn q186_cleanup_crew_four_modes_graveyard_targets_and_life() {
    // Mode 0: destroy target artifact, rejecting a creature.
    let mut e = engine(186_021_001);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let (crew, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "cleanup_crew", mana(0, 0, 0, 0, 2, 4));
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(0, target_object(creature)))
        .is_err());
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, target_object(artifact)));
    assert_eq!(
        e.state.stack.last().expect("trigger").chosen_modes[0]
            .mode_id
            .as_str(),
        "destroy_artifact"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&crew].zone, Zone::Battlefield);

    // Mode 1: destroy target enchantment; mode 3: you gain 4 life.
    let mut e = engine(186_021_002);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let (crew, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "cleanup_crew", mana(0, 0, 0, 0, 2, 4));
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(1, target_object(artifact)))
        .is_err());
    semantic::accepted(
        &mut e,
        0,
        &choose_trigger_mode(1, target_object(enchantment)),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&crew].zone, Zone::Battlefield);

    let mut e = engine(186_021_003);
    let (_crew, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "cleanup_crew", mana(0, 0, 0, 0, 2, 4));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(3, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 24);
    assert_eq!(e.state.players[1].life, 20);

    // Mode 2: exile a target card from either player's graveyard.
    let mut e = engine(186_021_004);
    let own_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let battlefield_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let (_crew, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "cleanup_crew", mana(0, 0, 0, 0, 2, 4));
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(2, target_object(battlefield_bear)))
        .is_err());
    semantic::accepted(&mut e, 0, &choose_trigger_mode(2, graveyard_target(opp_gy)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opp_gy].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&opp_gy));
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Graveyard);
    assert!(e.state.players[0].graveyard.contains(&own_gy));

    let mut e = engine(186_021_005);
    let own_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let (_crew, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "cleanup_crew", mana(0, 0, 0, 0, 2, 4));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(2, graveyard_target(own_gy)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Exile);
    assert!(e.state.players[0].exile.contains(&own_gy));
    assert_eq!(e.state.objects[&opp_gy].zone, Zone::Graveyard);

    // Empty artifact/enchantment/graveyard makes the target modes unavailable.
    let mut e = engine(186_021_006);
    let (_crew, offer) =
        cast_and_wait_for_etb_trigger(&mut e, "cleanup_crew", mana(0, 0, 0, 0, 2, 4));
    let selectable: Vec<bool> = offer.modes.iter().map(|mode| mode.selectable).collect();
    assert_eq!(selectable, vec![false, false, false, true]);
    assert!(e
        .apply_scenario_command(0, &choose_trigger_mode(4, vec![]))
        .is_err());
    semantic::accepted(&mut e, 0, &choose_trigger_mode(3, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 24);

    // Stale artifact target: the chosen mode does nothing at resolution.
    let mut e = engine(186_021_007);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let (crew, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "cleanup_crew", mana(0, 0, 0, 0, 2, 4));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, target_object(artifact)));
    move_permanent_to_graveyard(&mut e, 1, artifact);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&crew].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].life, 20);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q186_dominion_assault_force_vigilance_graveyard_exile_and_surveil() {
    let mut e = engine(186_022_001);
    let own_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let (force, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "dominion_assault_force", mana(0, 0, 0, 0, 1, 3));
    assert!(e.effective_has_keyword(force, Keyword::Vigilance));
    assert_eq!(
        (e.effective_power(force), e.effective_toughness(force)),
        (Some(4), Some(4))
    );
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, graveyard_target(own_gy)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Exile);
    assert!(e.state.players[0].exile.contains(&own_gy));
    assert_eq!(e.state.objects[&opp_gy].zone, Zone::Graveyard);

    let mut e = engine(186_022_002);
    let own_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let (_force, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "dominion_assault_force", mana(0, 0, 0, 0, 1, 3));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, graveyard_target(opp_gy)));
    assert_eq!(
        e.state.stack.last().expect("trigger").chosen_modes[0]
            .mode_id
            .as_str(),
        "exile_graveyard_card"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opp_gy].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&opp_gy));
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Graveyard);

    let mut e = engine(186_022_003);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    let library_before = e.state.players[0].library.len();
    let (_force, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "dominion_assault_force", mana(0, 0, 0, 0, 1, 3));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("surveil 1 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert!(choice.public_reveal.is_none());
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![top[0]]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[1]));
    assert!(e.state.pending_resolution.is_none());

    let mut e = engine(186_022_004);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    let (_force, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "dominion_assault_force", mana(0, 0, 0, 0, 1, 3));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(1, vec![]));
    let resolving = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&resolving).expect("surveil 1 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));

    // Stale graveyard target: the ability does nothing, leaving other graveyard cards untouched.
    let mut e = engine(186_022_005);
    let opp_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let own_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let (force, _offer) =
        cast_and_wait_for_etb_trigger(&mut e, "dominion_assault_force", mana(0, 0, 0, 0, 1, 3));
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, graveyard_target(opp_gy)));
    move_graveyard_card_to_exile(&mut e, 1, opp_gy);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opp_gy].zone, Zone::Exile);
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&force].zone, Zone::Battlefield);
}

#[test]
fn q186_rogue_ai_basic_landcycling_hand_ability() {
    let mut e = engine(186_023_001);
    let rogue = inject_card_into_hand(&mut e, 0, "rogue_artificial_intelligence");
    let plains = inject_library_card(&mut e, 0, "plains");
    let nonbasic = inject_library_card(&mut e, 0, "taiga");
    let artifact = inject_library_card(&mut e, 0, "short_sword");
    let opp_island = inject_library_card(&mut e, 1, "island");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    let command = hand_ability(&e, rogue, 0);
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    assert_eq!(
        e.state.objects[&rogue].zone,
        Zone::Graveyard,
        "discard cost"
    );
    assert!(e.state.players[0].graveyard.contains(&rogue));
    assert!(!e.state.stack.is_empty());
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("basic land search choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert!(choice.public_reveal.is_none());
    assert!(choice.candidate_object_ids.contains(&plains));
    assert!(!choice.candidate_object_ids.contains(&nonbasic));
    assert!(!choice.candidate_object_ids.contains(&artifact));
    assert!(!choice.candidate_object_ids.contains(&opp_island));
    let completion = semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![plains]));
    assert!(revealed_card(&completion, plains, "Plains"));
    assert!(!revealed_card(&completion, nonbasic, "Taiga"));
    assert_eq!(shuffle_log_count(&completion, 0), 1);
    assert_eq!(e.state.objects[&plains].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&plains));
    assert_eq!(e.state.objects[&nonbasic].zone, Zone::Library);
    assert!(e.state.players[0].library.contains(&nonbasic));
    assert_eq!(e.state.objects[&artifact].zone, Zone::Library);
    assert_eq!(e.state.objects[&opp_island].zone, Zone::Library);
    assert!(e.state.players[1].library.contains(&opp_island));
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());

    // Searching may fail to find; the hand-only ability still resolves and discards its cost.
    let mut e = engine(186_023_002);
    let rogue = inject_card_into_hand(&mut e, 0, "rogue_artificial_intelligence");
    e.state.players[0].library.clear();
    let artifact = inject_library_card(&mut e, 0, "short_sword");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    let command = hand_ability(&e, rogue, 0);
    semantic::accepted(&mut e, 0, &command);
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("empty basic search choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert!(choice.candidate_object_ids.is_empty());
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![]));
    assert_eq!(e.state.objects[&rogue].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Library);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());

    // Underfunded activation is rejected atomically; the battlefield copy offers no hand action.
    let mut e = engine(186_023_003);
    let rogue = inject_card_into_hand(&mut e, 0, "rogue_artificial_intelligence");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let before = pool(&e, 0);
    let command = hand_ability(&e, rogue, 0);
    assert!(e.apply_scenario_command(0, &command).is_err());
    assert_eq!(pool(&e, 0), before);
    assert_eq!(e.state.objects[&rogue].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());

    let mut e = engine(186_023_004);
    let (rogue, _offer) = cast_and_wait_for_etb_trigger(
        &mut e,
        "rogue_artificial_intelligence",
        mana(0, 0, 2, 0, 0, 4),
    );
    semantic::accepted(&mut e, 0, &choose_trigger_mode(0, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 23);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    let command = hand_ability(&e, rogue, 0);
    assert!(e.apply_scenario_command(0, &command).is_err());
    assert_eq!(e.state.objects[&rogue].zone, Zone::Battlefield);
}

// ============================================================================
// Family 2: destroy and draw
// ============================================================================

#[test]
fn q186_canary_destroy_and_draw_simplest_you_are_already_dead() {
    let mut e = engine(186_030_001);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let top = seat_on_top(&mut e, 0, &["storm_crow"]);
    inject_card_into_hand(&mut e, 0, "hornet_sting");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    let sting_slot = hand_index_for_card(&e, 0, "hornet_sting");
    semantic::accepted(&mut e, 0, &cast_spell(sting_slot, target_object(victim)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].damage, 1);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let spell = cast_targeted_card(
        &mut e,
        "you_are_already_dead",
        mana(0, 0, 1, 0, 0, 0),
        target_object(victim),
    );
    assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "exactly one card is drawn"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "exactly one library card leaves the library"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);

    let mut e = engine(186_030_002);
    let undamaged = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "you_are_already_dead");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 0));
    let before = pool(&e, 0);
    let slot = hand_index_for_card(&e, 0, "you_are_already_dead");
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, target_object(undamaged)))
        .is_err());
    assert_eq!(pool(&e, 0), before);
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(e.state.objects[&undamaged].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q186_canary_destroy_and_draw_hardest_annihilate() {
    let mut e = engine(186_031_001);
    let black = inject_creature_with_stats(&mut e, 1, "gavony_unhallowed", 2, 4);
    let green = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let colorless = inject_creature_with_stats(&mut e, 1, "ornithopter", 0, 2);
    e.state
        .objects
        .get_mut(&green)
        .expect("green")
        .regeneration_shields = 1;
    let top = seat_on_top(&mut e, 0, &["storm_crow"]);

    let mut rejected = engine(186_031_002);
    let rejected_black = inject_creature_with_stats(&mut rejected, 1, "gavony_unhallowed", 2, 4);
    let card = inject_card_into_hand(&mut rejected, 0, "annihilate");
    give_mana(&mut rejected, 0, mana(0, 0, 2, 0, 0, 3));
    let slot = hand_index_for_card(&rejected, 0, "annihilate");
    assert!(rejected
        .apply_scenario_command(0, &cast_spell(slot, target_object(rejected_black)))
        .is_err());
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
    assert_eq!(rejected.state.stack.len(), 0);

    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let spell = cast_targeted_card(
        &mut e,
        "annihilate",
        mana(0, 0, 2, 0, 0, 3),
        target_object(green),
    );
    assert_eq!(e.state.objects[&green].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&black].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&colorless].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "exactly one card is drawn"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "exactly one library card leaves the library"
    );

    // Colorless is nonblack: Annihilate destroys it and draws.
    let mut e = engine(186_031_003);
    let colorless = inject_creature_with_stats(&mut e, 1, "ornithopter", 0, 2);
    let top = seat_on_top(&mut e, 0, &["storm_crow"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let _spell = cast_targeted_card(
        &mut e,
        "annihilate",
        mana(0, 0, 2, 0, 0, 3),
        target_object(colorless),
    );
    assert_eq!(e.state.objects[&colorless].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);

    // Pinned 2016-06-08 ruling: an illegal sole target means the entire spell does not resolve
    // and its controller does not draw.
    let mut e = engine(186_031_004);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let top = seat_on_top(&mut e, 0, &["storm_crow"]);
    let spell_oid = inject_card_into_hand(&mut e, 0, "annihilate");
    give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "annihilate");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(target)));
    let hand_after_cast = e.state.players[0].hand.len();
    let library_after_cast = e.state.players[0].library.len();
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell_oid].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_after_cast,
        "no card is drawn when the sole target is illegal"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_after_cast,
        "the library is unchanged when the sole target is illegal"
    );
    assert!(!e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[0]));
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q186_destroy_and_draw_mirrors_apply_damage_history_and_reject_undamaged() {
    // Both mirrors: damage history survives regeneration clearing marked damage, and exactly
    // one card is drawn.
    for (offset, card) in ["mirrodin_avenged", "you_are_already_dead"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(186_032_001 + offset as u64);
        let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        e.state
            .objects
            .get_mut(&victim)
            .expect("victim")
            .regeneration_shields = 1;
        let top = seat_on_top(&mut e, 0, &["storm_crow"]);
        deal_shock(&mut e, victim);
        assert_eq!(e.state.objects[&victim].zone, Zone::Battlefield, "{card}");
        assert_eq!(e.state.objects[&victim].damage, 0, "{card}");
        assert_eq!(e.state.objects[&victim].regeneration_shields, 0, "{card}");
        assert!(
            e.state.turn_history.current.damaged_objects.contains(&(
                victim,
                *e.state.zone_change_generation.get(&victim).unwrap_or(&0)
            )),
            "{card}: turn history records the damage even after marked damage is cleared"
        );
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let spell = cast_targeted_card(&mut e, card, mana(0, 0, 1, 0, 0, 0), target_object(victim));
        assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard, "{card}");
        assert_eq!(
            e.state.objects[&bystander].zone,
            Zone::Battlefield,
            "{card}"
        );
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{card}");
        assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand, "{card}");
        assert!(e.state.players[0].hand.contains(&top[0]), "{card}");
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before + 1,
            "{card}: exactly one card is drawn"
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - 1,
            "{card}: exactly one library card leaves the library"
        );
    }

    // Both mirrors reject an undamaged creature without spending mana.
    for (offset, card) in ["mirrodin_avenged", "you_are_already_dead"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(186_032_003 + offset as u64);
        let undamaged = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 0));
        let before = pool(&e, 0);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_object(undamaged)))
                .is_err(),
            "{card}: undamaged target rejected"
        );
        assert_eq!(pool(&e, 0), before, "{card}");
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        assert_eq!(
            e.state.objects[&undamaged].zone,
            Zone::Battlefield,
            "{card}"
        );
        assert!(e.state.stack.is_empty(), "{card}");
    }

    // "Target creature" has no controller restriction: a damaged own creature is legal for
    // both mirrors, and exactly one card is drawn.
    for (offset, card) in ["mirrodin_avenged", "you_are_already_dead"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(186_032_004 + offset as u64);
        let own = inject_creature_with_stats(&mut e, 0, "hill_giant", 3, 3);
        let top = seat_on_top(&mut e, 0, &["storm_crow"]);
        deal_shock(&mut e, own);
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let spell = cast_targeted_card(&mut e, card, mana(0, 0, 1, 0, 0, 0), target_object(own));
        assert_eq!(e.state.objects[&own].zone, Zone::Graveyard, "{card}");
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{card}");
        assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand, "{card}");
        assert!(e.state.players[0].hand.contains(&top[0]), "{card}");
        assert_eq!(e.state.players[0].hand.len(), hand_before + 1, "{card}");
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - 1,
            "{card}"
        );
    }

    for (offset, card) in ["mirrodin_avenged", "you_are_already_dead"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(186_032_010 + offset as u64);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 0));
        let before = pool(&e, 0);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_object(artifact)))
                .is_err(),
            "{card}: noncreature target rejected"
        );
        assert_eq!(pool(&e, 0), before, "{card}");
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        assert!(e.state.stack.is_empty(), "{card}");
    }

    // Both mirrors: stale target means the whole spell fails and does not draw.
    for (offset, card) in ["mirrodin_avenged", "you_are_already_dead"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(186_032_020 + offset as u64);
        let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
        let top = seat_on_top(&mut e, 0, &["storm_crow"]);
        deal_shock(&mut e, victim);
        let spell = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 0));
        let slot = hand_index_for_card(&e, 0, card);
        semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(victim)));
        let hand_after_cast = e.state.players[0].hand.len();
        let library_after_cast = e.state.players[0].library.len();
        move_permanent_to_graveyard(&mut e, 1, victim);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{card}");
        assert_eq!(e.state.players[0].hand.len(), hand_after_cast, "{card}");
        assert_eq!(
            e.state.players[0].library.len(),
            library_after_cast,
            "{card}: no library card is drawn"
        );
        assert_eq!(e.state.objects[&top[0]].zone, Zone::Library, "{card}");
        assert!(!e.state.players[0].hand.contains(&top[0]), "{card}");
    }
}

// ============================================================================
// Family 3: modal removal spells
// ============================================================================

#[test]
fn q186_canary_modal_removal_simplest_repel_the_vile() {
    let mut e = engine(186_040_001);
    let big = inject_creature_with_stats(&mut e, 1, "serra_angel", 4, 4);
    let small = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let spell = cast_modal_card(
        &mut e,
        "repel_the_vile",
        mana(1, 0, 0, 0, 0, 3),
        vec![(0, target_object(big))],
    );
    assert_eq!(e.state.objects[&big].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&big));
    assert_eq!(e.state.objects[&small].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let mut e = engine(186_040_002);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let creature = inject_creature_with_stats(&mut e, 1, "serra_angel", 4, 4);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let _spell = cast_modal_card(
        &mut e,
        "repel_the_vile",
        mana(1, 0, 0, 0, 0, 3),
        vec![(1, target_object(enchantment))],
    );
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&enchantment));
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);

    let mut e = engine(186_040_003);
    let small = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let card = inject_card_into_hand(&mut e, 0, "repel_the_vile");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "repel_the_vile");
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(small))]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, vec![])]))
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(1, target_object(artifact))])
        )
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, vec![])]))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 3));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q186_canary_modal_removal_hardest_start_from_scratch() {
    // Mode 0: damage 1 to any target (player).
    let mut e = engine(186_041_001);
    let _spell = cast_modal_card(
        &mut e,
        "start_from_scratch",
        mana(0, 0, 0, 1, 0, 2),
        vec![(0, player_target(1))],
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 19);

    // Mode 0: damage 1 to any target (creature).
    let mut e = engine(186_041_002);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let _spell = cast_modal_card(
        &mut e,
        "start_from_scratch",
        mana(0, 0, 0, 1, 0, 2),
        vec![(0, target_object(creature))],
    );
    assert_eq!(e.state.objects[&creature].damage, 1);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);

    // Mode 0: damage 1 to any target (planeswalker): loyalty drops from 4 to 3.
    let mut e = engine(186_041_003);
    let ajani = inject_card_into_hand(&mut e, 0, "ajani_steadfast");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 3));
    let ajani_slot = hand_index_for_card(&e, 0, "ajani_steadfast");
    semantic::accepted(&mut e, 0, &cast_spell(ajani_slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&ajani].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&ajani].counter_count(CounterKind::Loyalty),
        4
    );
    let _spell = cast_modal_card(
        &mut e,
        "start_from_scratch",
        mana(0, 0, 0, 1, 0, 2),
        vec![(0, target_object(ajani))],
    );
    assert_eq!(e.state.objects[&ajani].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&ajani].counter_count(CounterKind::Loyalty),
        3,
        "1 damage to a planeswalker removes one loyalty counter"
    );

    // Mode 1: destroy target artifact.
    let mut e = engine(186_041_004);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let _spell = cast_modal_card(
        &mut e,
        "start_from_scratch",
        mana(0, 0, 0, 1, 0, 2),
        vec![(1, target_object(artifact))],
    );
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);

    // Mode/target rejections: land is not any target, creature is not an artifact.
    let mut e = engine(186_041_005);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let card = inject_card_into_hand(&mut e, 0, "start_from_scratch");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&e, 0, "start_from_scratch");
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, vec![])]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, vec![])]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(land))]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(land))]))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(1, target_object(artifact))])
        )
        .is_ok());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);

    // Stale sole target: the spell does not resolve and deals no damage.
    let mut e = engine(186_041_006);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let spell = cast_modal_to_stack(
        &mut e,
        "start_from_scratch",
        mana(0, 0, 0, 1, 0, 2),
        vec![(0, target_object(target))],
    );
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bystander].damage, 0);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q186_return_to_nature_modes_and_graveyard_card() {
    let mut e = engine(186_050_001);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let spell = cast_modal_card(
        &mut e,
        "return_to_nature",
        mana(0, 0, 0, 0, 1, 1),
        vec![(0, target_object(artifact))],
    );
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let mut e = engine(186_050_002);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let _spell = cast_modal_card(
        &mut e,
        "return_to_nature",
        mana(0, 0, 0, 0, 1, 1),
        vec![(1, target_object(enchantment))],
    );
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);

    let mut e = engine(186_050_003);
    let own_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let spell = cast_modal_to_stack(
        &mut e,
        "return_to_nature",
        mana(0, 0, 0, 0, 1, 1),
        vec![(2, graveyard_target(own_gy))],
    );
    assert_eq!(
        e.state.stack.last().expect("spell").chosen_modes[0]
            .mode_id
            .as_str(),
        "exile_graveyard_card"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Exile);
    assert!(e.state.players[0].exile.contains(&own_gy));
    assert_eq!(e.state.objects[&opp_gy].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let mut e = engine(186_050_004);
    let own_gy = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opp_gy = inject_graveyard_card(&mut e, 1, "short_sword");
    let _spell = cast_modal_card(
        &mut e,
        "return_to_nature",
        mana(0, 0, 0, 0, 1, 1),
        vec![(2, graveyard_target(opp_gy))],
    );
    assert_eq!(e.state.objects[&opp_gy].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&opp_gy));
    assert_eq!(e.state.objects[&own_gy].zone, Zone::Graveyard);

    let mut e = engine(186_050_005);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "return_to_nature");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "return_to_nature");
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, target_object(creature))])
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, target_object(enchantment))])
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(1, target_object(artifact))])
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(2, target_object(creature))])
        )
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 1));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q186_tyrants_scorn_mana_value_bounce_and_token_copy_rulings() {
    // Mode 0 destroys a creature with mana value 3 or less and rejects mana value 4.
    let mut e = engine(186_051_001);
    let legal = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let too_large = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let _spell = cast_modal_card(
        &mut e,
        "tyrants_scorn",
        mana(0, 1, 1, 0, 0, 0),
        vec![(0, target_object(legal))],
    );
    assert_eq!(e.state.objects[&legal].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&too_large].zone, Zone::Battlefield);

    // The inclusive mana-value-3 boundary is a legal target.
    let mut e = engine(186_051_008);
    let mv3 = inject_creature_with_stats(&mut e, 1, "centaur_courser", 3, 3);
    assert_eq!(
        e.characteristics(mv3).expect("characteristics").mana_value,
        3
    );
    let _spell = cast_modal_card(
        &mut e,
        "tyrants_scorn",
        mana(0, 1, 1, 0, 0, 0),
        vec![(0, target_object(mv3))],
    );
    assert_eq!(
        e.state.objects[&mv3].zone,
        Zone::Graveyard,
        "mana value 3 is destroyed by the 3-or-less mode"
    );

    let mut e = engine(186_051_002);
    let too_large = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let card = inject_card_into_hand(&mut e, 0, "tyrants_scorn");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "tyrants_scorn");
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, target_object(too_large))])
        )
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());

    // Mode 1 returns a target creature to its owner's hand.
    let mut e = engine(186_051_003);
    let creature = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let _spell = cast_modal_card(
        &mut e,
        "tyrants_scorn",
        mana(0, 1, 1, 0, 0, 0),
        vec![(1, target_object(creature))],
    );
    assert_eq!(e.state.objects[&creature].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&creature));
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);

    let mut e = engine(186_051_004);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let card = inject_card_into_hand(&mut e, 0, "tyrants_scorn");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "tyrants_scorn");
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, target_object(artifact))])
        )
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, vec![])]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(land))]))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);

    // Pinned 2019-05-03 ruling: X in a battlefield permanent's mana cost is 0, so an X=4
    // Endless One is a legal target for the mana-value-3-or-less mode.
    let mut e = engine(186_051_005);
    let endless = inject_card_into_hand(&mut e, 0, "endless_one");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 4));
    let endless_slot = hand_index_for_card(&e, 0, "endless_one");
    semantic::accepted(&mut e, 0, &cast_spell_x(endless_slot, vec![], 4));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&endless].zone, Zone::Battlefield);
    assert_eq!(
        e.characteristics(endless)
            .expect("characteristics")
            .mana_value,
        0,
        "X is 0 on the battlefield"
    );
    let _spell = cast_modal_card(
        &mut e,
        "tyrants_scorn",
        mana(0, 1, 1, 0, 0, 0),
        vec![(0, target_object(endless))],
    );
    assert_eq!(e.state.objects[&endless].zone, Zone::Graveyard);

    // Pinned 2024-04-12 ruling: a non-copy token has mana value 0 and can be destroyed.
    let mut e = engine(186_051_006);
    cast_spell_card(&mut e, "dragon_fodder", mana(0, 0, 0, 1, 0, 1));
    let tokens = battlefield_token_oids(&e, 0, "goblin_r_1_1");
    assert_eq!(tokens.len(), 2);
    let _spell = cast_modal_card(
        &mut e,
        "tyrants_scorn",
        mana(0, 1, 1, 0, 0, 0),
        vec![(0, target_object(tokens[0]))],
    );
    assert!(!e.state.players[0].battlefield.contains(&tokens[0]));
    assert!(e.state.players[0].battlefield.contains(&tokens[1]));

    // Pinned 2024-04-12 ruling: a token copy keeps the copied object's mana cost. A copy of
    // Hill Giant ({3}{R}, mana value 4) is not a legal target for "mana value 3 or less".
    let mut e = engine(186_051_007);
    let source = inject_creature_with_stats(&mut e, 0, "hill_giant", 3, 3);
    let before_battlefield = e.state.players[0].battlefield.clone();
    cast_targeted_card(
        &mut e,
        "cackling_counterpart",
        mana(0, 2, 0, 0, 0, 1),
        target_object(source),
    );
    let copy_token = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| !before_battlefield.contains(oid))
        .expect("Cackling Counterpart token copy");
    assert_eq!(
        e.characteristics(copy_token)
            .expect("copy characteristics")
            .mana_value,
        4,
        "the token copy keeps Hill Giant's printed mana cost"
    );
    let card = inject_card_into_hand(&mut e, 0, "tyrants_scorn");
    give_mana(&mut e, 0, mana(0, 1, 1, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "tyrants_scorn");
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, target_object(copy_token))])
        )
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(e.state.objects[&copy_token].zone, Zone::Battlefield);
}

#[test]
fn q186_cast_into_the_fire_two_targets_artifact_exile_and_stale() {
    // Mode 0 allows zero targets.
    let mut e = engine(186_052_001);
    let a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let b = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let spell = cast_modal_card(
        &mut e,
        "cast_into_the_fire",
        mana(0, 0, 0, 1, 0, 1),
        vec![(0, vec![])],
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&a].damage, 0);
    assert_eq!(e.state.objects[&b].damage, 0);

    // One target takes 1; two targets each take 1 independently.
    let mut e = engine(186_052_002);
    let a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let b = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let _spell = cast_modal_card(
        &mut e,
        "cast_into_the_fire",
        mana(0, 0, 0, 1, 0, 1),
        vec![(0, target_object(a))],
    );
    assert_eq!(e.state.objects[&a].damage, 1);
    assert_eq!(e.state.objects[&b].damage, 0);

    let mut e = engine(186_052_003);
    let a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let b = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let c = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let _spell = cast_modal_card(
        &mut e,
        "cast_into_the_fire",
        mana(0, 0, 0, 1, 0, 1),
        vec![(0, targets_with_damage(vec![(a, 0), (b, 0)]))],
    );
    assert_eq!(e.state.objects[&a].damage, 1);
    assert_eq!(e.state.objects[&b].damage, 1);
    assert_eq!(e.state.objects[&c].damage, 0);

    // Duplicate target, three targets, noncreature target and empty required target reject.
    let mut e = engine(186_052_004);
    let a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let b = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let c = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let card = inject_card_into_hand(&mut e, 0, "cast_into_the_fire");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "cast_into_the_fire");
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(slot, vec![(0, targets_with_damage(vec![(a, 0), (a, 0)]))])
        )
        .is_err());
    assert!(e
        .apply_scenario_command(
            0,
            &cast_modal_spell(
                slot,
                vec![(0, targets_with_damage(vec![(a, 0), (b, 0), (c, 0)]))]
            )
        )
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(land))]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, vec![])]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(a))]))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 1));
    assert!(e.state.stack.is_empty());
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(slot, vec![(1, target_object(artifact))]),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&artifact));
    assert_eq!(e.state.objects[&a].damage, 0);

    // One stale target: the remaining legal target still takes 1.
    let mut e = engine(186_052_005);
    let a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let b = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_modal_to_stack(
        &mut e,
        "cast_into_the_fire",
        mana(0, 0, 0, 1, 0, 1),
        vec![(0, targets_with_damage(vec![(a, 0), (b, 0)]))],
    );
    move_permanent_to_graveyard(&mut e, 1, a);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&a].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&b].damage, 1);
    assert_eq!(e.state.objects[&bystander].damage, 0);

    // Both targets stale: the spell resolves with no damage anywhere.
    let mut e = engine(186_052_006);
    let a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let b = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_modal_to_stack(
        &mut e,
        "cast_into_the_fire",
        mana(0, 0, 0, 1, 0, 1),
        vec![(0, targets_with_damage(vec![(a, 0), (b, 0)]))],
    );
    move_permanent_to_graveyard(&mut e, 1, a);
    move_permanent_to_graveyard(&mut e, 1, b);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bystander].damage, 0);
}

#[test]
fn q186_modal_removal_stale_targets_fizzle() {
    // Return to Nature: stale artifact target.
    let mut e = engine(186_053_001);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let spell = cast_modal_to_stack(
        &mut e,
        "return_to_nature",
        mana(0, 0, 0, 0, 1, 1),
        vec![(0, target_object(artifact))],
    );
    move_permanent_to_graveyard(&mut e, 1, artifact);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);

    // Tyrant's Scorn: stale bounce target stays in the graveyard.
    let mut e = engine(186_053_002);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let spell = cast_modal_to_stack(
        &mut e,
        "tyrants_scorn",
        mana(0, 1, 1, 0, 0, 0),
        vec![(1, target_object(creature))],
    );
    move_permanent_to_graveyard(&mut e, 1, creature);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
    assert!(!e.state.players[1].hand.contains(&creature));

    // Repel the Vile: stale power-4 creature target is not exiled.
    let mut e = engine(186_053_003);
    let creature = inject_creature_with_stats(&mut e, 1, "serra_angel", 4, 4);
    let spell = cast_modal_to_stack(
        &mut e,
        "repel_the_vile",
        mana(1, 0, 0, 0, 0, 3),
        vec![(0, target_object(creature))],
    );
    move_permanent_to_graveyard(&mut e, 1, creature);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
    assert!(!e.state.players[1].exile.contains(&creature));

    // Cast into the Fire: stale artifact target is not exiled.
    let mut e = engine(186_053_004);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let spell = cast_modal_to_stack(
        &mut e,
        "cast_into_the_fire",
        mana(0, 0, 0, 1, 0, 1),
        vec![(1, target_object(artifact))],
    );
    move_permanent_to_graveyard(&mut e, 1, artifact);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert!(!e.state.players[1].exile.contains(&artifact));

    // Start from Scratch: stale artifact target is not destroyed.
    let mut e = engine(186_053_005);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let spell = cast_modal_to_stack(
        &mut e,
        "start_from_scratch",
        mana(0, 0, 0, 1, 0, 2),
        vec![(1, target_object(artifact))],
    );
    move_permanent_to_graveyard(&mut e, 1, artifact);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);

    // Return to Nature: stale enchantment target and stale graveyard card target.
    let mut e = engine(186_053_006);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let spell = cast_modal_to_stack(
        &mut e,
        "return_to_nature",
        mana(0, 0, 0, 0, 1, 1),
        vec![(1, target_object(enchantment))],
    );
    move_permanent_to_graveyard(&mut e, 1, enchantment);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);

    let mut e = engine(186_053_007);
    let graveyard_card = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let spell = cast_modal_to_stack(
        &mut e,
        "return_to_nature",
        mana(0, 0, 0, 0, 1, 1),
        vec![(2, graveyard_target(graveyard_card))],
    );
    move_graveyard_card_to_exile(&mut e, 1, graveyard_card);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&graveyard_card].zone, Zone::Exile);
    assert!(e.state.players[1].exile.contains(&graveyard_card));

    // Tyrant's Scorn: stale destruction target stays in the graveyard.
    let mut e = engine(186_053_008);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let spell = cast_modal_to_stack(
        &mut e,
        "tyrants_scorn",
        mana(0, 1, 1, 0, 0, 0),
        vec![(0, target_object(creature))],
    );
    move_permanent_to_graveyard(&mut e, 1, creature);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);

    // Repel the Vile: stale enchantment target stays in the graveyard.
    let mut e = engine(186_053_009);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "fervor");
    let spell = cast_modal_to_stack(
        &mut e,
        "repel_the_vile",
        mana(1, 0, 0, 0, 0, 3),
        vec![(1, target_object(enchantment))],
    );
    move_permanent_to_graveyard(&mut e, 1, enchantment);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);
    assert!(!e.state.players[1].exile.contains(&enchantment));
}

// ============================================================================
// Shared exact-cost rejection across all 12 admitted cards
// ============================================================================

#[test]
fn q186_all_cards_reject_underfunded_casts_atomically() {
    let non_modal_cards = [
        ("cleanup_crew", mana(0, 0, 0, 0, 2, 4)),
        ("dominion_assault_force", mana(0, 0, 0, 0, 1, 3)),
        ("rogue_artificial_intelligence", mana(0, 0, 2, 0, 0, 4)),
        ("saurian_symbiote", mana(0, 0, 0, 0, 1, 3)),
        ("annihilate", mana(0, 0, 2, 0, 0, 3)),
        ("mirrodin_avenged", mana(0, 0, 1, 0, 0, 0)),
        ("you_are_already_dead", mana(0, 0, 1, 0, 0, 0)),
    ];
    for (index, (card, payment)) in non_modal_cards.into_iter().enumerate() {
        let mut e = engine(186_060_000 + index as u64);
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        let (targets, legal_target) = if card == "annihilate" {
            let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
            (target_object(target), Some(target))
        } else if card == "you_are_already_dead" || card == "mirrodin_avenged" {
            let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
            deal_shock(&mut e, victim);
            (target_object(victim), Some(victim))
        } else {
            (vec![], None)
        };
        give_mana(&mut e, 0, underfunded(payment));
        let before = pool(&e, 0);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, targets))
                .is_err(),
            "{card}: underfunded cast rejected"
        );
        assert_eq!(pool(&e, 0), before, "{card}: no mana spent");
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        if let Some(target) = legal_target {
            assert_eq!(
                e.state.objects[&target].zone,
                Zone::Battlefield,
                "{card}: legal target is untouched"
            );
        }
        assert!(e.state.stack.is_empty(), "{card}");
        assert!(e.state.pending_triggers.is_empty(), "{card}");
        assert_eq!(e.state.players[0].life, 20, "{card}");
        assert_eq!(e.state.players[1].life, 20, "{card}");
    }

    let modal_cards = [
        ("return_to_nature", mana(0, 0, 0, 0, 1, 1)),
        ("start_from_scratch", mana(0, 0, 0, 1, 0, 2)),
        ("tyrants_scorn", mana(0, 1, 1, 0, 0, 0)),
        ("repel_the_vile", mana(1, 0, 0, 0, 0, 3)),
        ("cast_into_the_fire", mana(0, 0, 0, 1, 0, 1)),
    ];
    for (index, (card, payment)) in modal_cards.into_iter().enumerate() {
        let mut e = engine(186_061_000 + index as u64);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
        let graveyard_card = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let big = inject_creature_with_stats(&mut e, 1, "serra_angel", 4, 4);
        let modes = match card {
            "return_to_nature" => vec![(0, target_object(artifact))],
            "start_from_scratch" => vec![(1, target_object(artifact))],
            "tyrants_scorn" => vec![(0, target_object(small))],
            "repel_the_vile" => vec![(0, target_object(big))],
            "cast_into_the_fire" => vec![(0, target_object(big))],
            _ => unreachable!(),
        };
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, underfunded(payment));
        let before = pool(&e, 0);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_modal_spell(slot, modes))
                .is_err(),
            "{card}: underfunded modal cast rejected"
        );
        assert_eq!(pool(&e, 0), before, "{card}: no mana spent");
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        assert!(e.state.stack.is_empty(), "{card}");
        assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield, "{card}");
        assert_eq!(e.state.objects[&small].zone, Zone::Battlefield, "{card}");
        assert_eq!(e.state.objects[&big].zone, Zone::Battlefield, "{card}");
        assert_eq!(
            e.state.objects[&graveyard_card].zone,
            Zone::Graveyard,
            "{card}"
        );
        assert_eq!(e.state.players[0].life, 20, "{card}");
        assert_eq!(e.state.players[1].life, 20, "{card}");
    }
}
