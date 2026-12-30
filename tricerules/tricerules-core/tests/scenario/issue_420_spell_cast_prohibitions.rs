//! Issue #420: one spell-cast prohibition (CR 101.2 / 601.3) shared by permanents and emblems.
//!
//! Voice of Victory and Dragonlord Dromoka: "Your opponents can't cast spells during your turn."
//! Kutzil, Malamet Exemplar and both faces of Jennifer Walters say the same; their triggers are in
//! card_rows/issue_420_kutzil_and_she_hulk.ron.
//! Steel Golem and Grid Monitor: "You can't cast creature spells." Narset Transcendent's emblem
//! uses the same prohibition from the command zone; its own scenarios cover every cast route.
//!
//! Expectations come from the printed Oracle text and the Scryfall rulings fetched 2026-12-17
//! (an artifact creature spell is a creature spell; only the Golem's controller is affected; the
//! Mobilize Warriors enter attacking without being declared), never from emitted effects. The
//! prohibition is relative to the source's current controller, functions only while the source
//! is on the battlefield, and "during your turn" is reevaluated as the turn changes.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::{HandActionKind, ResolutionChoiceDecision, TargetRef};

const PROHIBITED: &str = "prohibits this player from casting this spell";

/// A new game at its first upkeep.
fn new_game(seed: u64, ids: &[i32], decks: Vec<Vec<String>>) -> GameEngine {
    GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        ids,
        20,
        Some(decks),
        true,
    )
    .expect("engine")
}

/// A new game in the first player's first main phase.
fn engine(seed: u64, ids: &[i32], decks: Vec<Vec<String>>) -> GameEngine {
    let mut e = new_game(seed, ids, decks);
    advance_to_main1_from_game_start(&mut e);
    e
}

fn id(e: &GameEngine, seat: usize) -> i32 {
    e.state.players[seat].id
}

fn blue(amount: u32) -> ManaGift {
    ManaGift {
        u: amount,
        ..Default::default()
    }
}

/// Whether the engine offers `seat` a cast of the hand card `card_id`.
fn cast_offered(e: &mut GameEngine, seat: usize, card_id: &str) -> bool {
    let player = id(e, seat);
    let hand_index = hand_index_for_card(e, seat, card_id) as u32;
    e.initial_response_batch().legal_by_player[&player]
        .hand_actions
        .iter()
        .any(|action| {
            action.kind == HandActionKind::HandActionCastSpell as i32
                && action.hand_index == hand_index
        })
}

/// Cast `card_id` from `seat`'s hand, which the engine must offer and accept. Returns its object.
fn cast(e: &mut GameEngine, seat: usize, card_id: &str, targets: Vec<TargetRef>) -> u32 {
    assert!(
        cast_offered(e, seat, card_id),
        "{card_id} is offered to seat {seat}"
    );
    let slot = hand_index_for_card(e, seat, card_id);
    let oid = e.state.players[seat].hand[slot];
    let player = id(e, seat);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("seat {seat} casts {card_id}: {error}"));
    assert_eq!(e.state.objects[&oid].zone, Zone::Stack, "{card_id} is cast");
    oid
}

/// `seat` holds a castable `card_id` and the mana for it, but no cast is offered and a submitted
/// cast is rejected before anything moves (CR 601.2e / 601.3).
fn assert_prohibited(e: &mut GameEngine, seat: usize, card_id: &str, targets: Vec<TargetRef>) {
    assert!(
        !cast_offered(e, seat, card_id),
        "{card_id} offered to seat {seat}"
    );
    let slot = hand_index_for_card(e, seat, card_id);
    let hand = e.state.players[seat].hand.clone();
    let stack = e.state.stack.len();
    let player = id(e, seat);
    let error = e
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .expect_err("the prohibited cast is rejected")
        .to_string();
    assert!(error.contains(PROHIBITED), "seat {seat} {card_id}: {error}");
    assert_eq!(e.state.players[seat].hand, hand, "the card stays in hand");
    assert_eq!(e.state.stack.len(), stack, "nothing was put on the stack");
    assert!(e.state.pending_spell_cast.is_none());
}

/// The current priority holder passes; the next player in turn order receives priority.
fn pass_from(e: &mut GameEngine, seat: usize) {
    assert_eq!(e.state.priority_player_id(), id(e, seat));
    e.apply_scenario_command(id(e, seat), &pass())
        .expect("priority pass");
}

/// End the active two-player turn and stop in the next player's first main phase.
fn next_main1(e: &mut GameEngine) {
    let active = e.state.active_player_id();
    end_active_turn(e, active);
    for _ in 0..8 {
        if e.state.turn_step == TurnStep::Main1 {
            break;
        }
        pass_priority_round(e);
    }
    assert_eq!(e.state.turn_step, TurnStep::Main1);
    assert_ne!(e.state.active_player_id(), active, "the next player's turn");
}

/// A ready permanent from `seat`'s hand, so its statics function as printed.
fn on_battlefield(e: &mut GameEngine, seat: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, seat, card_id);
    put_creature_on_battlefield(e, seat, card_id)
}

#[test]
fn issue_420_voice_of_victory_stops_each_opponent_but_not_its_controller_during_its_turn() {
    let ids = [10, 20, 30];
    let mut e = engine(
        420_001,
        &ids,
        vec![
            deck_with("plains", &["voice_of_victory", "divination"]),
            deck_with("island", &["opt"]),
            deck_with("island", &["opt"]),
        ],
    );
    inject_card_into_hand(&mut e, 0, "voice_of_victory");
    give_mana(
        &mut e,
        ids[0],
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let voice = cast(&mut e, 0, "voice_of_victory", vec![]);
    for _ in 0..ids.len() {
        let holder = e.state.priority_idx;
        pass_from(&mut e, holder);
    }
    assert_eq!(e.state.objects[&voice].zone, Zone::Battlefield);
    assert_eq!(e.state.players[0].battlefield.last(), Some(&voice));

    // The controller is unaffected: Voice's controller casts a sorcery in its own main phase.
    inject_card_into_hand(&mut e, 0, "divination");
    give_mana(&mut e, ids[0], blue(3));
    cast(&mut e, 0, "divination", vec![]);

    // Each opponent, holding an instant and its mana, gets priority with Divination on the
    // stack during Voice's controller's turn and can neither be offered nor begin the cast.
    for seat in [1, 2] {
        inject_card_into_hand(&mut e, seat, "opt");
        give_mana(&mut e, ids[seat], blue(1));
    }
    pass_from(&mut e, 0);
    assert_prohibited(&mut e, 1, "opt", vec![]);
    pass_from(&mut e, 1);
    assert_prohibited(&mut e, 2, "opt", vec![]);
    pass_from(&mut e, 2);
    assert!(e.state.stack.is_empty(), "Divination resolved");
}

#[test]
fn issue_420_voice_of_victory_lets_opponents_cast_on_their_own_turn_and_stops_when_it_leaves() {
    let ids = [0, 1];
    let mut e = engine(
        420_002,
        &ids,
        vec![
            deck_with("mountain", &["voice_of_victory", "lightning_bolt"]),
            deck_with("mountain", &["shock", "opt"]),
        ],
    );
    let voice = on_battlefield(&mut e, 0, "voice_of_victory");

    // The next turn is the opponent's: "during your turn" no longer holds.
    next_main1(&mut e);
    assert_eq!(e.state.active_player_id(), ids[1]);
    inject_card_into_hand(&mut e, 1, "shock");
    give_mana(
        &mut e,
        ids[1],
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    cast(&mut e, 1, "shock", target_player(ids[0]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 18, "Shock resolved");

    // Back on Voice's controller's turn, the opponent is stopped again ...
    next_main1(&mut e);
    assert_eq!(e.state.active_player_id(), ids[0]);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        ids[0],
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    cast(&mut e, 0, "lightning_bolt", target_object(voice));
    inject_card_into_hand(&mut e, 1, "opt");
    give_mana(&mut e, ids[1], blue(1));
    pass_from(&mut e, 0);
    assert_prohibited(&mut e, 1, "opt", vec![]);

    // ... until the Bolt resolves and Voice leaves the battlefield in the same turn.
    pass_from(&mut e, 1);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&voice].zone, Zone::Graveyard);
    assert_eq!(e.state.active_player_id(), ids[0]);
    pass_from(&mut e, 0);
    give_mana(&mut e, ids[1], blue(1));
    cast(&mut e, 1, "opt", vec![]);
}

#[test]
fn issue_420_the_prohibition_follows_voice_of_victorys_current_controller() {
    let ids = [0, 1];
    let mut e = engine(
        420_003,
        &ids,
        vec![
            deck_with("island", &["voice_of_victory", "opt"]),
            deck_with("mountain", &["act_of_treason", "opt"]),
        ],
    );
    let voice = on_battlefield(&mut e, 0, "voice_of_victory");
    next_main1(&mut e);
    assert_eq!(e.state.active_player_id(), ids[1]);

    // On its own turn, the opponent takes Voice.
    inject_card_into_hand(&mut e, 1, "act_of_treason");
    give_mana(
        &mut e,
        ids[1],
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    cast(&mut e, 1, "act_of_treason", target_object(voice));
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[1].battlefield.contains(&voice),
        "the opponent controls Voice"
    );

    // Now it is its new controller's turn, so Voice's owner is the prohibited opponent, while
    // the new controller still casts freely.
    inject_card_into_hand(&mut e, 1, "opt");
    give_mana(&mut e, ids[1], blue(1));
    cast(&mut e, 1, "opt", vec![]);
    inject_card_into_hand(&mut e, 0, "opt");
    give_mana(&mut e, ids[0], blue(1));
    pass_from(&mut e, 1);
    assert_prohibited(&mut e, 0, "opt", vec![]);
}

#[test]
fn issue_420_dragonlord_dromoka_cant_be_countered_and_then_stops_opponents_on_its_turn() {
    let ids = [0, 1];
    let mut e = engine(
        420_004,
        &ids,
        vec![
            deck_with("forest", &["dragonlord_dromoka"]),
            deck_with("island", &["counterspell", "opt"]),
        ],
    );
    inject_card_into_hand(&mut e, 0, "dragonlord_dromoka");
    give_mana(
        &mut e,
        ids[0],
        ManaGift {
            g: 1,
            w: 1,
            c: 4,
            ..Default::default()
        },
    );
    let dromoka = cast(&mut e, 0, "dragonlord_dromoka", vec![]);

    // Dromoka's prohibition doesn't function while it is a spell (CR 604.1), so the opponent may
    // still cast Counterspell at it; the spell can't be countered (CR 113.6g).
    inject_card_into_hand(&mut e, 1, "counterspell");
    give_mana(&mut e, ids[1], blue(2));
    pass_from(&mut e, 0);
    let counterspell = cast(&mut e, 1, "counterspell", target_object(dromoka));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&dromoka].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&counterspell].zone, Zone::Graveyard);
    assert_eq!(
        (e.effective_power(dromoka), e.effective_toughness(dromoka)),
        (Some(5), Some(7))
    );

    inject_card_into_hand(&mut e, 1, "opt");
    give_mana(&mut e, ids[1], blue(1));
    pass_from(&mut e, 0);
    assert_prohibited(&mut e, 1, "opt", vec![]);
}

#[test]
fn issue_420_golems_stop_only_their_controllers_creature_spells() {
    for (index, golem) in ["steel_golem", "grid_monitor"].into_iter().enumerate() {
        let ids = [0, 1];
        let mut e = engine(
            420_010 + index as u64,
            &ids,
            vec![
                deck_with(
                    "swamp",
                    &[
                        golem,
                        "grizzly_bears",
                        "ornithopter",
                        "divination",
                        "murder",
                    ],
                ),
                deck_with("forest", &[golem, "grizzly_bears"]),
            ],
        );
        // An opponent's Golem doesn't stop this player.
        on_battlefield(&mut e, 1, golem);
        inject_card_into_hand(&mut e, 0, "grizzly_bears");
        give_mana(
            &mut e,
            ids[0],
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
        );
        cast(&mut e, 0, "grizzly_bears", vec![]);
        resolve_entire_stack_two_player(&mut e);

        // With its own Golem, the controller can't cast a creature spell, an artifact creature
        // spell included, but can cast a noncreature spell.
        let own = on_battlefield(&mut e, 0, golem);
        inject_card_into_hand(&mut e, 0, "grizzly_bears");
        inject_card_into_hand(&mut e, 0, "ornithopter");
        give_mana(
            &mut e,
            ids[0],
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
        );
        assert_prohibited(&mut e, 0, "grizzly_bears", vec![]);
        assert_prohibited(&mut e, 0, "ornithopter", vec![]);
        inject_card_into_hand(&mut e, 0, "divination");
        give_mana(&mut e, ids[0], blue(3));
        cast(&mut e, 0, "divination", vec![]);
        resolve_entire_stack_two_player(&mut e);

        // Once its Golem is gone, the controller casts creature spells again.
        inject_card_into_hand(&mut e, 0, "murder");
        give_mana(
            &mut e,
            ids[0],
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
        );
        cast(&mut e, 0, "murder", target_object(own));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&own].zone, Zone::Graveyard, "{golem}");
        cast(&mut e, 0, "ornithopter", vec![]);
        resolve_entire_stack_two_player(&mut e);
        cast(&mut e, 0, "grizzly_bears", vec![]);
    }
}

#[test]
fn issue_420_voice_of_victory_mobilizes_two_warriors_and_opponents_cant_cast_in_combat() {
    let ids = [0, 1];
    let mut e = new_game(
        420_020,
        &ids,
        vec![
            deck_with("plains", &["voice_of_victory"]),
            deck_with("island", &["opt"]),
        ],
    );
    advance_to_declare_attackers(&mut e);
    let voice = relocate_to_battlefield(&mut e, 0, "voice_of_victory", false);
    semantic::accepted(&mut e, ids[0], &declare_attackers(vec![voice]));
    resolve_entire_stack_two_player(&mut e);

    let warriors = battlefield_token_oids(&e, 0, "warrior_r_1_1");
    assert_eq!(warriors.len(), 2, "Mobilize 2");
    let combat = e.state.combat.as_ref().expect("combat");
    for warrior in &warriors {
        assert!(e.state.objects[warrior].tapped, "enters tapped");
        assert!(combat.attacking.contains(warrior), "enters attacking");
    }

    // Combat is still its controller's turn.
    inject_card_into_hand(&mut e, 1, "opt");
    give_mana(&mut e, ids[1], blue(1));
    pass_from(&mut e, 0);
    assert_prohibited(&mut e, 1, "opt", vec![]);
    pass_from(&mut e, 1);

    for _ in 0..12 {
        if e.state.turn_step == TurnStep::EndStep {
            break;
        }
        pass_priority_round(&mut e);
    }
    assert_eq!(e.state.turn_step, TurnStep::EndStep);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        battlefield_token_oids(&e, 0, "warrior_r_1_1").is_empty(),
        "the Warriors are sacrificed at the next end step"
    );
}

#[test]
fn issue_420_kutzil_and_both_faces_of_jennifer_walters_stop_opponents_on_their_controllers_turn() {
    const JENNIFER: &str = "jennifer_walters_the_sensational_she-hulk";
    for (index, (card, face)) in [
        ("kutzil,_malamet_exemplar", 0),
        (JENNIFER, 0),
        (JENNIFER, 1),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(
            420_100 + index as u64,
            &[0, 1],
            vec![deck_with("forest", &[card]), deck_with("island", &["opt"])],
        );
        inject_card_into_hand(&mut e, 0, card);
        inject_card_into_hand(&mut e, 1, "opt");
        give_mana(
            &mut e,
            0,
            ManaGift {
                g: 1,
                w: 2,
                c: 3,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&e, 0, card);
        e.apply_scenario_command(0, &cast_spell_face(slot, vec![], face))
            .expect("cast the creature");
        resolve_entire_stack_two_player(&mut e);
        give_mana(&mut e, 1, blue(1));
        pass_from(&mut e, 0);
        assert_prohibited(&mut e, 1, "opt", vec![]);

        next_main1(&mut e);
        assert_eq!(e.state.active_player_id(), 1);
        give_mana(&mut e, 1, blue(1));
        cast(&mut e, 1, "opt", vec![]);
    }
}

/// She-Hulk and Grizzly Bears are dealt 2 damage each, and both triggers target player 1.
fn two_she_hulk_triggers(seed: u64) -> GameEngine {
    const JENNIFER: &str = "jennifer_walters_the_sensational_she-hulk";
    let mut e = engine(
        seed,
        &[0, 1],
        vec![
            deck_with("forest", &[JENNIFER, "pyroclasm"]),
            deck_with("forest", &[]),
        ],
    );
    inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    for card in [JENNIFER, "pyroclasm"] {
        inject_card_into_hand(&mut e, 0, card);
    }
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            w: 2,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, JENNIFER);
    e.apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
        .expect("cast She-Hulk");
    resolve_entire_stack_two_player(&mut e);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    cast(&mut e, 0, "pyroclasm", vec![]);
    pass_from(&mut e, 0);
    pass_from(&mut e, 1);
    answer_trigger_order_in_engine_order(&mut e);
    for _ in 0..2 {
        e.apply_scenario_command(0, &choose_trigger_targets(target_player(1)))
            .expect("target the opponent");
    }
    assert_eq!(e.state.stack.len(), 2);
    pass_from(&mut e, 0);
    pass_from(&mut e, 1);
    e
}

/// CR 603.2h: two triggers wait, but the action is taken once. The second is not even offered.
#[test]
fn issue_420_she_hulk_deals_damage_once_although_two_triggers_wait() {
    let mut e = two_she_hulk_triggers(420_200);
    answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(e.state.players[1].life, 18);
    pass_from(&mut e, 0);
    pass_from(&mut e, 1);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(e.state.players[1].life, 18);

    // Declining the first leaves the second available.
    let mut e = two_she_hulk_triggers(420_201);
    answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::Decline);
    assert_eq!(e.state.players[1].life, 20);
    pass_from(&mut e, 0);
    pass_from(&mut e, 1);
    answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(e.state.players[1].life, 18);
}
