//! Issue #382: Tersa Lightshatter's random graveyard exile and Steal the Show's targeted player.
//!
//! CR 603.4: the attack trigger checks the graveyard as it would trigger and as it resolves.
//! Ruling (Tersa Lightshatter): the exiled card keeps its costs and timing. CR 800.4a: a player who
//! leaves makes no more choices. The two-player discard counts are in `card_rows`.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_core::state::ExilePlayPermissionScope;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, Concede, TargetRef};

const SEVEN: [&str; 7] = [
    "ornithopter",
    "shock",
    "murder",
    "grizzly_bears",
    "serra_angel",
    "forest",
    "storm_crow",
];

/// Tersa has attacked with these cards in its controller's graveyard; its trigger isn't resolved.
fn tersa_attacks(seed: u64, graveyard: &[&str]) -> (GameEngine, Vec<u32>) {
    let mut e = engine_at_attack(
        seed,
        Some([deck_with("mountain", &[]), deck_with("forest", &[])]),
    );
    let tersa = inject_creature_on_battlefield(&mut e, 0, "tersa_lightshatter");
    let cards = graveyard
        .iter()
        .map(|card| inject_graveyard_card(&mut e, 0, card))
        .collect();
    // The opponent's graveyard neither counts nor supplies the card.
    inject_graveyard_card(&mut e, 1, "island");
    e.apply_scenario_command(0, &declare_attackers(vec![tersa]))
        .expect("Tersa attacks");
    (e, cards)
}

/// The one card the resolved trigger exiled.
fn exiled_by_tersa(seed: u64) -> (GameEngine, u32) {
    let (mut e, cards) = tersa_attacks(seed, &SEVEN);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    let exiled: Vec<u32> = cards
        .iter()
        .copied()
        .filter(|card| e.state.objects[card].zone == Zone::Exile)
        .collect();
    assert_eq!(exiled.len(), 1);
    assert_eq!(e.state.players[0].graveyard.len(), 6);
    assert_eq!(e.state.players[1].graveyard.len(), 1);
    (e, exiled[0])
}

#[test]
fn issue_382_tersa_exiles_one_random_card_that_only_its_controller_may_play_this_turn() {
    let (mut e, exiled) = exiled_by_tersa(382_001);
    let [permission] = e.state.active_exile_play_permissions.as_slice() else {
        panic!("one permission");
    };
    assert_eq!(permission.object_id, exiled);
    assert_eq!(permission.player_id, 0);
    assert_eq!(permission.scope, ExilePlayPermissionScope::PlayCard);
    assert_eq!(
        permission.expires,
        Some(tricerules_cards::EffectDuration::UntilEndOfTurn)
    );
    let legal = e.initial_response_batch().legal_by_player;
    assert_eq!(
        legal[&0].exile_play_permission_groups[0].object_ids,
        [exiled]
    );
    assert!(legal[&1].exile_play_permission_groups.is_empty());

    let this_turn = e.state.turn_instance;
    while e.state.turn_instance == this_turn {
        resolve_cleanup_discards_if_any(&mut e);
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass()).expect("pass");
    }
    assert!(e.state.active_exile_play_permissions.is_empty());
    assert_eq!(e.state.objects[&exiled].zone, Zone::Exile);
}

#[test]
fn issue_382_the_card_tersa_exiled_is_cast_for_its_mana_cost() {
    let (mut e, _) = tersa_attacks(382_002, &["shock"; 7]);
    resolve_entire_stack_two_player(&mut e);
    let permission = e.state.active_exile_play_permissions[0].clone();
    let cast = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: Some(exile_cast_source(
                permission.object_id,
                permission.zone_change_generation,
            )),
            cast_method: CastMethod::Normal as i32,
            casting_permission_id: Some(permission.group_id),
            targets: target_player(1),
            ..Default::default()
        })),
    };
    assert!(e.apply_scenario_command(0, &cast).is_err(), "Shock costs R");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &cast).expect("cast Shock");
    let life = e.state.players[1].life;
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, life - 2);
    assert!(e.state.active_exile_play_permissions.is_empty());
}

#[test]
fn issue_382_tersas_pick_varies_by_game_and_repeats_on_replay() {
    let pick = |seed| {
        let (e, exiled) = exiled_by_tersa(seed);
        e.state.objects[&exiled].card_id.clone()
    };
    let picks: Vec<_> = (382_100..382_112).map(pick).collect();
    assert!(picks.iter().any(|card| *card != picks[0]), "{picks:?}");
    assert_eq!(pick(382_100), picks[0]);
}

#[test]
fn issue_382_tersa_needs_seven_cards_to_trigger_and_again_to_resolve() {
    let (e, _) = tersa_attacks(382_003, &SEVEN[..6]);
    assert!(e.state.stack.is_empty());

    let (mut e, cards) = tersa_attacks(382_004, &SEVEN);
    move_graveyard_object_to_exile(&mut e, 0, cards[0]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].graveyard.len(), 6);
    assert!(e.state.active_exile_play_permissions.is_empty());
}

fn three_player_game(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[4, 9, 15],
        20,
        Some(vec![deck_with("mountain", &[]); 3]),
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn cast_steal_the_show(e: &mut GameEngine, modes: Vec<(u32, Vec<TargetRef>)>) {
    inject_card_into_hand(e, 0, "steal_the_show");
    give_mana(
        e,
        4,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "steal_the_show");
    e.apply_scenario_command(4, &cast_modal_spell(slot, modes))
        .expect("cast Steal the Show");
}

/// Steal the Show from player 4 waits for player 15 to choose what to discard.
fn steal_the_show_on_the_third_player() -> (GameEngine, Vec<u32>) {
    let mut e = three_player_game(382_005);
    cast_steal_the_show(&mut e, vec![(0, target_player(15))]);
    let mut batch = Default::default();
    for _ in 0..3 {
        let actor = e.state.priority_player_id();
        batch = e.apply_scenario_command(actor, &pass()).expect("pass");
    }
    let choice = find_resolution_choice(&batch).expect("the target chooses");
    assert_eq!(choice.deciding_player_id, 15);
    let hand = e.state.players[2].hand.to_vec();
    assert_eq!(choice.candidate_object_ids, hand);
    (e, hand)
}

#[test]
fn issue_382_only_steal_the_shows_target_discards_and_draws() {
    let (mut e, hand) = steal_the_show_on_the_third_player();
    let libraries = [0, 1, 2].map(|player| e.state.players[player].library.len());
    let answer = submit_resolution_choice(hand[..2].to_vec());
    assert!(e.apply_scenario_command(4, &answer).is_err());
    e.apply_scenario_command(15, &answer).expect("discard two");
    assert_eq!(e.state.players[2].graveyard, hand[..2]);
    assert_eq!(e.state.players[2].hand.len(), hand.len());
    assert_eq!(
        [0, 1, 2].map(|player| e.state.players[player].library.len()),
        [libraries[0], libraries[1], libraries[2] - 2]
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn issue_382_steal_the_show_finishes_when_its_target_leaves_during_the_choice() {
    let (mut e, _) = steal_the_show_on_the_third_player();
    let libraries = [0, 1].map(|player| e.state.players[player].library.len());
    let concede = RuledCommand {
        cmd: Some(Cmd::Concede(Concede {})),
    };
    e.apply_scenario_command(15, &concede).expect("concede");
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
    assert_eq!(
        [0, 1].map(|player| e.state.players[player].library.len()),
        libraries
    );
}

/// CR 608.2b: the illegal player target is skipped and the other mode still resolves.
#[test]
fn issue_382_steal_the_show_still_deals_damage_when_its_player_target_left() {
    let mut e = three_player_game(382_006);
    inject_graveyard_card(&mut e, 0, "shock");
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let modes = vec![(0, target_player(15)), (1, target_object(bears))];
    cast_steal_the_show(&mut e, modes);
    let concede = RuledCommand {
        cmd: Some(Cmd::Concede(Concede {})),
    };
    e.apply_scenario_command(15, &concede).expect("concede");
    let libraries = [0, 1].map(|player| e.state.players[player].library.len());
    while !e.state.stack.is_empty() {
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass()).expect("pass");
    }
    assert_eq!(e.state.objects[&bears].damage, 1);
    assert_eq!(
        [0, 1].map(|player| e.state.players[player].library.len()),
        libraries
    );
}
