//! Actual-card scenarios for the queue-v118 three-family batch.
//!
//! * `q118-01-convoke-payloads`: Conclave Phalanx, Covenant of Blood, Endless Obedience,
//!   Transcendent Message;
//! * `q118-02-two-mode-commands`: Auntie's Sentence, Consult the Necrosages, Defend the Campus,
//!   Fortify, Go Forth, Perfected Theory;
//! * `q118-03-flying-etb-riders`: Angel of Renewal, Cadaver Imp, Griffin Dreamfinder,
//!   Plundering Predator, Soul-Guide Gryff, Toucan-Puffin, Virtuous Variant, Windgrace Acolyte.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 702.51a-c (convoke pays one generic or one mana of the creature's colour, after the total
//! cost is fixed), 601.2f (X is chosen while casting), 603.6a (entry triggers), 119.3 (life gain),
//! 120.3 (damage), 121.1 (draw), 700.2/601.2b-c (modal choice and target announcement), 115.1
//! (targets), 608.2b (recheck on resolution), 701.6a (countering a spell), 701.8 (destroy),
//! 611.2c-d (until-end-of-turn P/T and base P/T), 701.23 (search) and 702.9a-b (flying).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand, TargetRef,
};

// ============================================================================
// Family 01: convoke payloads
// ============================================================================

fn convoke_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[card]), deck_with("forest", &[])]);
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

/// Draft a cast that convokes exactly `convoked` creatures and pays `mana` from the pool.
fn draft_convoke(
    engine: &GameEngine,
    card: &str,
    convoked: &[u32],
    mana: &ManaGift,
    targets: Vec<TargetRef>,
) -> tricerules_proto::ruled::v1::CastSpell {
    let hand = hand_index_for_card(engine, 0, card);
    let hand_object = engine.state.players[0].hand[hand];
    tricerules_proto::ruled::v1::CastSpell {
        cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        targets,
        payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
            waterbend: vec![],
            source: Some(tricerules_proto::ruled::v1::CostObjectRef {
                object_id: hand_object,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&hand_object)
                    .copied()
                    .unwrap_or(0),
            }),
            expected_state_revision: engine.state.command_index,
            convoke: convoked
                .iter()
                .map(
                    |&oid| tricerules_proto::ruled::v1::ObjectPaymentContribution {
                        object: Some(tricerules_proto::ruled::v1::CostObjectRef {
                            object_id: oid,
                            zone_change_generation: engine
                                .state
                                .zone_change_generation
                                .get(&oid)
                                .copied()
                                .unwrap_or(0),
                        }),
                        kind: tricerules_proto::ruled::v1::ObjectPaymentKind::Generic as i32,
                    },
                )
                .collect(),
            mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                w: mana.w,
                u: mana.u,
                b: mana.b,
                r: mana.r,
                g: mana.g,
                c: mana.c,
            }),
        }),
        ..Default::default()
    }
}

fn apply_cast(e: &mut GameEngine, cast: tricerules_proto::ruled::v1::CastSpell, label: &str) {
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                cast,
            )),
        },
    )
    .unwrap_or_else(|error| panic!("cast {label}: {error:?}"));
}

/// The simplest family canary: Conclave Phalanx convokes four summoning-sick creatures, pays the
/// white pip, keeps its printed mana value on the stack, and gains one life for every creature
/// controlled on resolution (itself included, per the printed text and CR 608.2h).
#[test]
fn q118_convoke_canary_simplest_conclave_phalanx_convokes_and_gains_life_per_creature() {
    let mut e = convoke_engine(118_010_001, "conclave_phalanx");
    ensure_in_hand(&mut e, 0, "conclave_phalanx");
    inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let mut convoked = vec![];
    for _ in 0..4 {
        let oid = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        e.state
            .objects
            .get_mut(&oid)
            .expect("outlet")
            .summoning_sick = true;
        convoked.push(oid);
    }
    let mana = ManaGift {
        w: 1,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana);
    let cast = draft_convoke(&e, "conclave_phalanx", &convoked, &mana, vec![]);
    apply_cast(&mut e, cast, "Conclave Phalanx");
    let spell = e.state.stack.last().expect("Conclave Phalanx").id;
    assert_eq!(
        e.characteristics(spell)
            .map(|characteristics| characteristics.mana_value),
        Some(5),
        "the printed {{4}}{{W}} is mana value 5 and convoke does not change it (CR 702.51b)"
    );
    let life_before = e.state.players[0].life;
    resolve_entire_stack_two_player(&mut e);
    assert!(
        convoked.iter().all(|oid| e.state.objects[oid].tapped),
        "each creature was tapped for convoke"
    );
    assert_eq!(
        e.state.players[0].life,
        life_before + 5,
        "four convoked creatures plus the entering Phalanx is five creatures"
    );
}

/// The hardest family canary: Transcendent Message chooses X while casting, convokes the generic
/// part of {X}{U}{U}{U}{U}, pays the four blue pips, and draws exactly X.
#[test]
fn q118_convoke_canary_hardest_transcendent_message_convokes_generic_x_and_draws_x() {
    let mut e = convoke_engine(118_010_002, "transcendent_message");
    ensure_in_hand(&mut e, 0, "transcendent_message");
    let mut convoked = vec![];
    for _ in 0..3 {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    let mana = ManaGift {
        u: 4,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana);
    let mut cast = draft_convoke(&e, "transcendent_message", &convoked, &mana, vec![]);
    cast.x_value = 3;
    apply_cast(&mut e, cast, "Transcendent Message for X=3");
    let stack = e.state.stack.last().expect("Transcendent Message");
    assert_eq!(stack.chosen_x, 3, "the announced X is three (CR 107.3a-b)");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().blue,
        0,
        "the four printed blue pips were paid exactly"
    );
    let hand_before = e.state.players[0].hand.len();
    resolve_entire_stack_two_player(&mut e);
    assert!(
        convoked.iter().all(|oid| e.state.objects[oid].tapped),
        "the three generic symbols were convoked"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 3,
        "the printed \"Draw X cards\" draws exactly the chosen X"
    );
}

#[test]
fn q118_convoke_covenant_of_blood_damages_player_and_gains_four() {
    let mut e = convoke_engine(118_010_003, "covenant_of_blood");
    ensure_in_hand(&mut e, 0, "covenant_of_blood");
    let mut convoked = vec![];
    for _ in 0..6 {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    let mana = ManaGift {
        b: 1,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana);
    let cast = draft_convoke(&e, "covenant_of_blood", &convoked, &mana, target_player(1));
    apply_cast(&mut e, cast, "Covenant of Blood");
    let life_before = e.state.players[0].life;
    let opposing_before = e.state.players[1].life;
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life,
        opposing_before - 4,
        "the printed four damage went to the chosen opponent"
    );
    assert_eq!(
        e.state.players[0].life,
        life_before + 4,
        "the controller gains the printed four life"
    );
}

#[test]
fn q118_convoke_covenant_of_blood_stale_target_gains_no_life() {
    let mut e = convoke_engine(118_010_004, "covenant_of_blood");
    ensure_in_hand(&mut e, 0, "covenant_of_blood");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let mut convoked = vec![];
    for _ in 0..6 {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    let mana = ManaGift {
        b: 1,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana);
    let cast = draft_convoke(
        &e,
        "covenant_of_blood",
        &convoked,
        &mana,
        target_object(target),
    );
    apply_cast(&mut e, cast, "Covenant of Blood");
    let spell = e.state.stack.last().expect("Covenant of Blood").id;
    let life_before = e.state.players[0].life;

    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "murder");
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("destroy the sole target in response");

    let mut fizzled = false;
    while !e.state.stack.is_empty() {
        let first = e.state.priority_player_id();
        let second = if first == e.state.players[0].id {
            e.state.players[1].id
        } else {
            e.state.players[0].id
        };
        e.apply_scenario_command(first, &pass())
            .expect("first pass");
        let batch = e
            .apply_scenario_command(second, &pass())
            .expect("second pass resolves one spell");
        for event in &batch.events {
            if let Some(Ev::Log(log)) = &event.ev {
                if log.text.contains("Covenant of Blood") && log.text.contains("fizzles") {
                    fizzled = true;
                }
            }
        }
    }
    assert!(
        fizzled,
        "CR 608.2b: the spell fizzles when its sole target is gone"
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].life, life_before,
        "the pinned 2014-07-18 ruling: no life is gained when the target is illegal"
    );
}

#[test]
fn q118_convoke_endless_obedience_returns_an_opponents_creature_under_your_control() {
    let mut e = convoke_engine(118_010_005, "endless_obedience");
    ensure_in_hand(&mut e, 0, "endless_obedience");
    let card = inject_graveyard_card(&mut e, 1, "hill_giant");
    let mut convoked = vec![];
    for _ in 0..4 {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    let mana = ManaGift {
        b: 2,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana);
    let cast = draft_convoke(
        &e,
        "endless_obedience",
        &convoked,
        &mana,
        target_object(card),
    );
    apply_cast(&mut e, cast, "Endless Obedience");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "the targeted creature card is on the battlefield"
    );
    assert_eq!(
        e.state.objects[&card].controller, e.state.players[0].id,
        "CR 110.2a: it enters under the caster's control, not its owner's"
    );
    assert_eq!(
        e.effective_power(card),
        Some(3),
        "Hill Giant enters with its printed body"
    );
}

#[test]
fn q118_convoke_endless_obedience_rejects_a_noncreature_graveyard_card() {
    let mut e = convoke_engine(118_010_006, "endless_obedience");
    ensure_in_hand(&mut e, 0, "endless_obedience");
    let card = inject_graveyard_card(&mut e, 1, "lightning_bolt");
    let mut convoked = vec![];
    for _ in 0..4 {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    let mana = ManaGift {
        b: 2,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana);
    let cast = draft_convoke(
        &e,
        "endless_obedience",
        &convoked,
        &mana,
        target_object(card),
    );
    let error = e
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(tricerules_proto::ruled::v1::ruled_command::Cmd::CastSpell(
                    cast,
                )),
            },
        )
        .expect_err("a sorcery card is not a legal creature-card target");
    assert!(format!("{error:?}").to_lowercase().contains("target"));
    assert!(
        convoked.iter().all(|oid| !e.state.objects[oid].tapped),
        "the rejected cast consumed no convoke outlet"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
}

#[test]
fn q118_convoke_endless_obedience_stale_target_fizzles() {
    let mut e = convoke_engine(118_010_007, "endless_obedience");
    ensure_in_hand(&mut e, 0, "endless_obedience");
    let card = inject_graveyard_card(&mut e, 1, "hill_giant");
    let lantern = inject_permanent_on_battlefield(&mut e, 0, "soul-guide_lantern");
    let mut convoked = vec![];
    for _ in 0..4 {
        convoked.push(inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"));
    }
    let mana = ManaGift {
        b: 2,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana);
    let cast = draft_convoke(
        &e,
        "endless_obedience",
        &convoked,
        &mana,
        target_object(card),
    );
    apply_cast(&mut e, cast, "Endless Obedience");
    let spell = e.state.stack.last().expect("Endless Obedience").id;
    e.apply_scenario_command(0, &activate_ability(lantern, 0, vec![]))
        .expect("exile the opponents' graveyards in response");

    let mut fizzled = false;
    while !e.state.stack.is_empty() {
        let first = e.state.priority_player_id();
        let second = if first == e.state.players[0].id {
            e.state.players[1].id
        } else {
            e.state.players[0].id
        };
        e.apply_scenario_command(first, &pass())
            .expect("first pass");
        let batch = e
            .apply_scenario_command(second, &pass())
            .expect("second pass resolves one spell");
        for event in &batch.events {
            if let Some(Ev::Log(log)) = &event.ev {
                if log.text.contains("Endless Obedience") && log.text.contains("fizzles") {
                    fizzled = true;
                }
            }
        }
    }
    assert!(
        fizzled,
        "CR 608.2b: the spell fizzles when the targeted card left the graveyard"
    );
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "Soul-Guide Lantern exiled the targeted card"
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(
        !e.state.objects.values().any(|object| {
            object.zone == Zone::Battlefield
                && object.card_id == "hill_giant"
                && object.controller == e.state.players[0].id
        }),
        "no creature entered the battlefield"
    );
}

// ============================================================================
// Family 02: two-mode commands
// ============================================================================

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
    ]);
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

fn cast_modal(e: &mut GameEngine, id: &str, mana: ManaGift, mode: u32, targets: Vec<TargetRef>) {
    give_mana(e, 0, mana);
    inject_card_into_hand(e, 0, id);
    let slot = hand_index_for_card(e, 0, id);
    let command = cast_modal_spell(slot, vec![(mode, targets)]);
    e.apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("cast {id} mode {mode}: {error:?}"));
}

/// The simplest family canary: Fortify's +2/+0 mode pumps the controller's team only.
#[test]
fn q118_modal_canary_simplest_fortify_power_mode_pumps_your_team() {
    let mut e = engine(118_020_001, &[], &[]);
    let own = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let own_second = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_modal(
        &mut e,
        "fortify",
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
        0,
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(own),
        Some(4),
        "the printed +2/+0 resolved"
    );
    assert_eq!(
        e.effective_power(own_second),
        Some(4),
        "the mass mode pumps each creature the controller controls"
    );
    assert_eq!(
        e.effective_toughness(own),
        Some(2),
        "the unchosen +0/+2 mode never applies"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "the opponent's creature is not in the affected team"
    );
}

#[test]
fn q118_modal_fortify_toughness_mode_and_later_arrivals() {
    let mut e = engine(118_020_002, &[], &[]);
    let own = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_modal(
        &mut e,
        "fortify",
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
        1,
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(4)),
        "the printed +0/+2 resolved"
    );
    let late = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(2), Some(2)),
        "the pinned 2013-07-01 ruling: a later arrival is not affected"
    );
}

#[test]
fn q118_modal_canary_hardest_aunties_sentence_reveal_choice() {
    let mut e = engine(118_020_003, &[], &[]);
    let cleared = std::mem::take(&mut e.state.players[1].hand);
    e.state.players[1].library.extend(cleared);
    let bear = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    let second_bear = inject_card_into_hand(&mut e, 1, "grizzly_bears");
    let bolt = inject_card_into_hand(&mut e, 1, "lightning_bolt");
    let land = inject_card_into_hand(&mut e, 1, "forest");
    cast_modal(
        &mut e,
        "aunties_sentence",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
        0,
        target_player(1),
    );
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("revealed-hand choice");
    assert_eq!(choice.deciding_player_id, 0, "the controller chooses");
    assert!(
        choice.public_reveal.is_some(),
        "the printed reveal makes the hand public"
    );
    assert_eq!(
        choice.public_reveal.as_ref().unwrap().zone_owner_player_id,
        1
    );
    let index = |oid: u32| {
        choice
            .candidate_object_ids
            .iter()
            .position(|candidate| *candidate == oid)
            .expect("the full hand is published")
    };
    assert!(choice.candidate_selectable[index(bear)]);
    assert!(choice.candidate_selectable[index(second_bear)]);
    assert!(
        !choice.candidate_selectable[index(bolt)],
        "a nonpermanent card is not eligible"
    );
    assert!(
        !choice.candidate_selectable[index(land)],
        "a land card is not eligible"
    );
    assert!(
        e.apply_scenario_command(1, &submit_resolution_choice(vec![bear]))
            .is_err(),
        "the affected player may not make the controller's choice"
    );
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(vec![bolt]))
            .is_err(),
        "a nonland nonpermanent card is not eligible"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![bear]))
        .expect("choose one of two eligible nonland permanents");
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&second_bear].zone,
        Zone::Hand,
        "the unchosen eligible permanent stays in hand"
    );
    assert_eq!(e.state.objects[&bolt].zone, Zone::Hand);
    assert_eq!(e.state.objects[&land].zone, Zone::Hand);
}

#[test]
fn q118_modal_aunties_sentence_shrink_mode_kills_a_two_toughness_creature() {
    let mut e = engine(118_020_004, &[], &[]);
    let target = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_modal(
        &mut e,
        "aunties_sentence",
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
        1,
        target_object(target),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "a printed 2/2 shrunk by -2/-2 has lethal zero toughness"
    );
}

#[test]
fn q118_modal_consult_the_necrosages_draw_mode_draws_two() {
    let mut e = engine(118_020_005, &[], &[]);
    let hand_before = e.state.players[0].hand.len();
    cast_modal(
        &mut e,
        "consult_the_necrosages",
        ManaGift {
            u: 1,
            b: 1,
            c: 1,
            ..Default::default()
        },
        0,
        target_player(0),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 2,
        "the chosen player draws exactly two"
    );
}

#[test]
fn q118_modal_consult_the_necrosages_discard_mode_discards_two() {
    let mut e = engine(118_020_006, &[], &[]);
    let cleared = std::mem::take(&mut e.state.players[1].hand);
    e.state.players[1].library.extend(cleared);
    let first = inject_card_into_hand(&mut e, 1, "forest");
    let second = inject_card_into_hand(&mut e, 1, "island");
    let kept = inject_card_into_hand(&mut e, 1, "mountain");
    cast_modal(
        &mut e,
        "consult_the_necrosages",
        ManaGift {
            u: 1,
            b: 1,
            c: 1,
            ..Default::default()
        },
        1,
        target_player(1),
    );
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the discard mode parks for the affected player");
    assert_eq!(
        pending.deciding_player, 1,
        "the target player chooses their own discards"
    );
    e.apply_scenario_command(1, &submit_resolution_choice(vec![first, second]))
        .expect("discard two chosen cards");
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&kept].zone, Zone::Hand);
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q118_modal_defend_the_campus_pump_mode_pumps_only_your_team() {
    let mut e = engine(118_020_007, &[], &[]);
    let own = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_modal(
        &mut e,
        "defend_the_campus",
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
        0,
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(3)),
        "the printed +1/+1 resolved for the controller's creature"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "the opponent's creature is not in the affected team"
    );
}

#[test]
fn q118_modal_defend_the_campus_destroy_mode_rejects_power_three() {
    let mut e = engine(118_020_008, &[], &[]);
    let large = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    cast_modal(
        &mut e,
        "defend_the_campus",
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
        1,
        target_object(large),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&large].zone,
        Zone::Graveyard,
        "the printed power-4 destroy resolved"
    );
    assert_eq!(e.state.objects[&small].zone, Zone::Battlefield);

    let error = {
        give_mana(
            &mut e,
            0,
            ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
        );
        inject_card_into_hand(&mut e, 0, "defend_the_campus");
        let slot = hand_index_for_card(&e, 0, "defend_the_campus");
        e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(small))]))
            .expect_err("power 3 is outside the printed filter")
    };
    assert!(format!("{error:?}").to_lowercase().contains("target"));
    assert_eq!(e.state.objects[&small].zone, Zone::Battlefield);
}

#[test]
fn q118_modal_go_forth_search_mode_finds_a_basic_land() {
    let mut e = engine(118_020_009, &[], &[]);
    let nonland = inject_library_card(&mut e, 0, "grizzly_bears");
    let nonbasic_land = inject_library_card(&mut e, 0, "taiga");
    let basic = inject_library_card(&mut e, 0, "forest");
    let opposing = inject_library_card(&mut e, 1, "island");
    cast_modal(
        &mut e,
        "go_forth",
        ManaGift {
            g: 1,
            ..Default::default()
        },
        0,
        vec![],
    );
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the basic-land search parks for the caster");
    assert_eq!(pending.deciding_player, 0, "the caster chooses");
    let candidates = pending.presentation.candidates.clone();
    assert!(candidates.contains(&basic), "the basic land is offered");
    assert!(
        !candidates.contains(&nonbasic_land),
        "a nonbasic land does not satisfy the printed basic-land filter"
    );
    assert!(!candidates.contains(&nonland), "a nonland is not offered");
    assert!(
        !candidates.contains(&opposing),
        "another player's library is not searched"
    );
    let completion = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![basic]))
        .expect("choose the basic land");
    assert_eq!(e.state.objects[&basic].zone, Zone::Hand);
    assert_eq!(e.state.objects[&nonbasic_land].zone, Zone::Library);
    assert_eq!(e.state.objects[&nonland].zone, Zone::Library);
    assert_eq!(
        completion
            .events
            .iter()
            .filter(|event| matches!(
                &event.ev,
                Some(Ev::Log(log)) if log.text == "P0 shuffles their library."
            ))
            .count(),
        1,
        "the printed then-shuffle resolves once"
    );
}

#[test]
fn q118_modal_go_forth_pump_mode_grants_two_two() {
    let mut e = engine(118_020_010, &[], &[]);
    let target = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_modal(
        &mut e,
        "go_forth",
        ManaGift {
            g: 1,
            ..Default::default()
        },
        1,
        target_object(target),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(4), Some(4)),
        "the printed +2/+2 resolved"
    );
}

#[test]
fn q118_modal_perfected_theory_base_one_keeps_counters() {
    let mut e = engine(118_020_011, &[], &[]);
    let target = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&target)
        .expect("target")
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    cast_modal(
        &mut e,
        "perfected_theory",
        ManaGift {
            u: 1,
            ..Default::default()
        },
        0,
        target_object(target),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(2), Some(2)),
        "base 1/1 in layer 7b plus the existing +1/+1 counter in layer 7c"
    );
}

#[test]
fn q118_modal_perfected_theory_base_four_five() {
    let mut e = engine(118_020_012, &[], &[]);
    let target = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_modal(
        &mut e,
        "perfected_theory",
        ManaGift {
            u: 1,
            ..Default::default()
        },
        1,
        target_object(target),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(4), Some(5)),
        "the printed base 4/5 overwrote the 2/2"
    );
}

#[test]
fn q118_modal_stale_sole_target_does_not_resolve_the_unchosen_mode() {
    let mut e = engine(118_020_013, &[], &[]);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    let own = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_modal(
        &mut e,
        "defend_the_campus",
        ManaGift {
            w: 1,
            c: 3,
            ..Default::default()
        },
        1,
        target_object(target),
    );
    let spell = e.state.stack.last().expect("Defend the Campus").id;
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "murder");
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("destroy the sole target in response");

    let mut fizzled = false;
    while !e.state.stack.is_empty() {
        let first = e.state.priority_player_id();
        let second = if first == e.state.players[0].id {
            e.state.players[1].id
        } else {
            e.state.players[0].id
        };
        e.apply_scenario_command(first, &pass())
            .expect("first pass");
        let batch = e
            .apply_scenario_command(second, &pass())
            .expect("second pass resolves one spell");
        for event in &batch.events {
            if let Some(Ev::Log(log)) = &event.ev {
                if log.text.contains("Defend the Campus") && log.text.contains("fizzles") {
                    fizzled = true;
                }
            }
        }
    }
    assert!(
        fizzled,
        "CR 608.2b: the spell fizzles when its sole target is gone"
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "the unchosen pump mode never resolves"
    );
}

// ============================================================================
// Family 03: flying entry riders
// ============================================================================

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(object_id),
        })),
    }
}

fn choose_no_trigger_target() -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: Vec::new(),
        })),
    }
}

fn enter(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    move_ready_to_battlefield(e, player, card)
}

/// The simplest family canary: Toucan-Puffin enters with flying and its printed +2/+0 entry pump
/// accepts only a creature its controller controls.
#[test]
fn q118_flying_canary_simplest_toucan_puffin_pumps_a_creature_you_control() {
    let mut e = engine(118_030_001, &[], &[]);
    let own = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let source = enter(&mut e, 0, "toucan-puffin");
    assert!(
        e.effective_has_keyword(source, Keyword::Flying),
        "Toucan-Puffin's printed Flying is active"
    );
    e.apply_scenario_command(0, &choose_trigger_target(own))
        .expect("choose your creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(2)),
        "the printed +2/+0 resolved"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "the opponent's creature is not a legal or chosen target"
    );

    let first = enter(&mut e, 0, "toucan-puffin");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opposing))
            .is_err(),
        "the printed controller scope rejects an opponent's creature"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the rejected target leaves the trigger pending"
    );
    e.apply_scenario_command(0, &choose_trigger_target(first))
        .expect("target the second Toucan-Puffin itself");
    resolve_entire_stack_two_player(&mut e);
}

/// The hardest family canary: Plundering Predator's entry program offers an optional one-card
/// discard; declining draws nothing, while discarding draws exactly one. The flier's printed
/// Flying is active on both entries.
#[test]
fn q118_flying_canary_hardest_plundering_predator_optional_discard_then_draw() {
    let mut e = engine(118_030_002, &[], &[]);
    let source = enter(&mut e, 0, "plundering_predator");
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    let mut batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("optional discard choice");
    assert_eq!((choice.min, choice.max), (0, 1), "at most one card");
    assert_eq!(choice.deciding_player_id, 0, "the controller decides");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("decline the optional discard");
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before);
    assert!(e.state.pending_resolution.is_none());

    let second = enter(&mut e, 0, "plundering_predator");
    assert!(e.effective_has_keyword(second, Keyword::Flying));
    batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("optional discard choice");
    let discarded = choice.candidate_object_ids[0];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![discarded]))
        .expect("discard one then draw one");
    assert!(
        e.state.players[0].graveyard.contains(&discarded),
        "the chosen card was discarded"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "the printed draw came from the library"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 1 + 1,
        "discard one then draw one leaves the hand size unchanged"
    );
}

#[test]
fn q118_flying_angel_of_renewal_counts_each_controlled_creature() {
    let mut e = engine(118_030_003, &[], &[]);
    let first = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    enter(&mut e, 0, "angel_of_renewal");
    let life_before = e.state.players[0].life;
    // The count is read when the trigger resolves: remove one controlled creature in response.
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(first)))
        .expect("bolt one controlled creature in response");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&first].zone,
        Zone::Graveyard,
        "the response removal resolved before the entry trigger"
    );
    assert_eq!(
        e.state.players[0].life,
        life_before + 2,
        "the resolving count is the remaining creature plus the Angel, not the opponent's creature"
    );
}

#[test]
fn q118_flying_cadaver_imp_may_return_a_creature_card() {
    let mut e = engine(118_030_004, &[], &[]);
    let card = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opposing = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let noncreature = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let imp = enter(&mut e, 0, "cadaver_imp");
    assert!(e.effective_has_keyword(imp, Keyword::Flying));
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opposing))
            .is_err(),
        "the printed return is limited to its controller's graveyard"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(noncreature))
            .is_err(),
        "the printed filter is a creature card"
    );
    e.apply_scenario_command(0, &choose_trigger_target(card))
        .expect("choose the creature card");
    resolve_entire_stack_two_player(&mut e);
    if e.state.pending_resolution.is_some() {
        answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
    }
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Hand,
        "the optional return was accepted"
    );
}

#[test]
fn q118_flying_cadaver_imp_may_decline() {
    let mut e = engine(118_030_005, &[], &[]);
    let card = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    enter(&mut e, 0, "cadaver_imp");
    e.apply_scenario_command(0, &choose_trigger_target(card))
        .expect("choose the creature card before declining");
    resolve_entire_stack_two_player(&mut e);
    if e.state.pending_resolution.is_some() {
        answer_optional_triggered_ability_choice(&mut e, ResolutionChoiceDecision::Decline);
    }
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "the optional return was declined"
    );
}

#[test]
fn q118_flying_griffin_dreamfinder_returns_an_enchantment_card() {
    let mut e = engine(118_030_006, &[], &[]);
    let enchantment = inject_graveyard_card(&mut e, 0, "pacifism");
    let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let opposing_enchantment = inject_graveyard_card(&mut e, 1, "pacifism");
    let griffin = enter(&mut e, 0, "griffin_dreamfinder");
    assert!(e.effective_has_keyword(griffin, Keyword::Flying));
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(creature))
            .is_err(),
        "the printed enchantment-card filter rejects a creature card"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opposing_enchantment))
            .is_err(),
        "the printed return is limited to its controller's graveyard"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(enchantment))
        .expect("choose the enchantment card");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Hand);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
}

#[test]
fn q118_flying_soul_guide_gryff_exiles_up_to_one_graveyard_card() {
    let mut e = engine(118_030_007, &[], &[]);
    let opposing_card = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let gryff = enter(&mut e, 0, "soul-guide_gryff");
    assert!(e.effective_has_keyword(gryff, Keyword::Flying));
    e.apply_scenario_command(0, &choose_trigger_target(opposing_card))
        .expect("choose a card from the opponent's graveyard");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&opposing_card].zone,
        Zone::Exile,
        "the chosen card is exiled from any graveyard"
    );
    let own_card = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    enter(&mut e, 0, "soul-guide_gryff");
    e.apply_scenario_command(0, &choose_trigger_target(own_card))
        .expect("the controller's own graveyard is also an any-graveyard choice");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&own_card].zone,
        Zone::Exile,
        "any player's graveyard is legal"
    );
}

#[test]
fn q118_flying_soul_guide_gryff_may_decline_the_up_to_one_target() {
    let mut e = engine(118_030_008, &[], &[]);
    let card = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    enter(&mut e, 0, "soul-guide_gryff");
    e.apply_scenario_command(0, &choose_no_trigger_target())
        .expect("up to one target may be declined");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "the declined target stays in the graveyard"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q118_flying_virtuous_variant_places_one_counter_on_your_creature() {
    let mut e = engine(118_030_009, &[], &[]);
    let own = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let variant = enter(&mut e, 0, "virtuous_variant");
    assert!(e.effective_has_keyword(variant, Keyword::Flying));
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opposing))
            .is_err(),
        "the printed controller scope rejects an opponent's creature"
    );
    e.apply_scenario_command(0, &choose_trigger_target(own))
        .expect("choose your creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&own]
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied(),
        Some(1),
        "exactly one printed +1/+1 counter"
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(3), Some(3))
    );
}

#[test]
fn q118_flying_windgrace_acolyte_mills_three_and_gains_three() {
    let mut e = engine(118_030_010, &[], &[]);
    let library_before = e.state.players[0].library.len();
    let graveyard_before = e.state.players[0].graveyard.len();
    let life_before = e.state.players[0].life;
    let acolyte = enter(&mut e, 0, "windgrace_acolyte");
    assert!(e.effective_has_keyword(acolyte, Keyword::Flying));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 3,
        "the printed mill is exactly three cards"
    );
    assert_eq!(
        e.state.players[0].graveyard.len(),
        graveyard_before + 3,
        "the milled cards reach the graveyard"
    );
    assert_eq!(
        e.state.players[0].life,
        life_before + 3,
        "the printed life gain is exactly three"
    );
}
