//! Actual-card scenarios for the queue-v131 three-family batch.
//!
//! * `q131-01-draw-triggers`: Elemental Bond, Thunderous Snapper, Enchantress's Presence,
//!   Satyr Enchanter, Sturmgeist;
//! * `q131-02-dies-triggers`: Falkenrath Noble, Auspicious Ancestor, Star Pupil,
//!   Simulacrum Shaper, Tibalt's Rager;
//! * `q131-03-attack-triggers`: Lothlórien Lookout, Sigiled Skink, Phase Dolphin.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 107.3 (X and mana value), 121.1-2 (draw), 122.1/122.8 (counters), 508.1/508.2 (attack
//! triggers), 509.1 (blocking), 603.2/603.4/603.6a/603.6c (triggers), 700.4 (dies), 701.22
//! (scry), 702.9a-b (flying), 704.5f (zero toughness) and 611.2a (until-end-of-turn effects).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChoiceKind, ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand, RuledEventBatch,
    SubmitResolutionChoice, TargetRef, TargetRefKind,
};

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

fn enter_combat(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

fn choose_trigger_player(player_id: i32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id: player_id as u32,
                group_index: 0,
                kind: 0,
                ..Default::default()
            }],
        })),
    }
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn reach_defender_priority(e: &mut GameEngine, defender: usize) {
    for _ in 0..6 {
        if e.state.turn_step == TurnStep::DeclareBlockers
            && e.state.priority_player_id() == e.state.players[defender].id
        {
            return;
        }
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass toward the defender's block declaration");
    }
    panic!("defender never received priority to declare blockers");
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

fn plus_one_counters(e: &GameEngine, object: u32) -> u32 {
    e.state.objects[&object]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn resolve_white_branch(e: &mut GameEngine) -> RuledEventBatch {
    pass_both_players_with_batch(e)
}

#[test]
fn q131_draw_triggers_elemental_bond_uses_event_power_and_controller() {
    let mut e = engine(
        1_310_100,
        &[
            "elemental_bond",
            "grizzly_bears",
            "hillcomber_giant",
            "gaeas_anthem",
        ],
        &["hillcomber_giant"],
    );
    move_ready_to_battlefield(&mut e, 0, "elemental_bond");

    // A 2/2 does not meet the printed power-3 threshold.
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let library_before_two = e.state.players[0].library.len();
    let slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before_two,
        "a power-2 creature does not trigger Elemental Bond"
    );

    // A printed 3/3 does.
    inject_card_into_hand(&mut e, 0, "hillcomber_giant");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 2,
            c: 2,
            ..Default::default()
        },
    );
    let library_before_three = e.state.players[0].library.len();
    let slot = hand_index_for_card(&e, 0, "hillcomber_giant");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before_three - 1,
        "a power-3 creature you control draws one card from its controller's library"
    );

    // An opponent's power-3 creature is outside "you control".
    let library_before_opponent = e.state.players[0].library.len();
    move_ready_to_battlefield(&mut e, 1, "hillcomber_giant");
    let opponent_library_after_move = e.state.players[1].library.len();
    let opponent_hand_after_move = e.state.players[1].hand.len();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before_opponent,
        "an opponent's creature does not draw for Elemental Bond's controller"
    );
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library_after_move,
        "the opponent's own library gains no draw either"
    );
    assert_eq!(
        e.state.players[1].hand.len(),
        opponent_hand_after_move,
        "the opponent's hand is unchanged by the entry"
    );

    // Event-time derived power counts static bonuses.
    move_ready_to_battlefield(&mut e, 0, "gaeas_anthem");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let library_before_anthem = e.state.players[0].library.len();
    let slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before_anthem - 1,
        "a 2/2 entering as a 3/3 under Gaea's Anthem triggers the draw"
    );
}

#[test]
fn q131_draw_triggers_thunderous_snapper_uses_mana_value_five_including_x() {
    let mut e = engine(1_310_200, &["thunderous_snapper"], &[]);
    move_ready_to_battlefield(&mut e, 0, "thunderous_snapper");

    // {X}{R}{R} with X=2 has mana value 4: no trigger.
    inject_card_into_hand(&mut e, 0, "volcanic_geyser");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            c: 2,
            ..Default::default()
        },
    );
    let hand_before_four = e.state.players[0].hand.len();
    let slot = hand_index_for_card(&e, 0, "volcanic_geyser");
    semantic::accepted(&mut e, 0, &cast_spell_x(slot, target_player(1), 2));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 18,
        "X=2 deals exactly two damage to the target player"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before_four - 1,
        "a mana-value-4 spell does not trigger the draw"
    );

    // {X}{R}{R} with X=3 has mana value 5: trigger, and the trigger resolves first.
    inject_card_into_hand(&mut e, 0, "volcanic_geyser");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            c: 3,
            ..Default::default()
        },
    );
    let hand_before_five = e.state.players[0].hand.len();
    let library_before_five = e.state.players[0].library.len();
    let slot = hand_index_for_card(&e, 0, "volcanic_geyser");
    semantic::accepted(&mut e, 0, &cast_spell_x(slot, target_player(1), 3));
    assert_eq!(
        e.state.stack.len(),
        2,
        "the cast trigger and the mana-value-5 spell are both on the stack"
    );
    assert!(
        e.state
            .stack
            .last()
            .expect("top stack item")
            .ability_text
            .is_some(),
        "the cast trigger is the top stack item"
    );
    assert!(
        e.state
            .stack
            .first()
            .expect("bottom stack item")
            .ability_text
            .is_none(),
        "the spell is below its trigger"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 15,
        "the spell still deals its chosen three damage"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before_five,
        "casting the spell (-1) and the trigger's draw (+1) cancel"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before_five - 1,
        "the mana-value-5 spell's trigger draws one card"
    );
}

#[test]
fn q131_draw_triggers_enchantress_cards_require_an_enchantment_spell() {
    struct Case {
        id: &'static str,
    }
    let cases = [
        Case {
            id: "enchantresss_presence",
        },
        Case {
            id: "satyr_enchanter",
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(1_310_300 + index as u64, &[case.id], &["grizzly_bears"]);
        move_ready_to_battlefield(&mut e, 0, case.id);

        // A non-enchantment spell does not draw.
        inject_card_into_hand(&mut e, 0, "lightning_bolt");
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        let hand_before_instant = e.state.players[0].hand.len();
        let slot = hand_index_for_card(&e, 0, "lightning_bolt");
        semantic::accepted(&mut e, 0, &cast_spell(slot, target_player(1)));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before_instant - 1,
            "{}: a non-enchantment spell does not trigger the enchantment draw",
            case.id
        );

        // An enchantment spell does, and the draw resolves before the aura.
        let bear = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
        inject_card_into_hand(&mut e, 0, "pacifism");
        give_mana(
            &mut e,
            0,
            ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
        );
        let hand_before_enchantment = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let slot = hand_index_for_card(&e, 0, "pacifism");
        semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before_enchantment,
            "{}: casting the aura (-1) and the draw (+1) cancel",
            case.id
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - 1,
            "{}: the enchantment cast draws one card",
            case.id
        );
        let pacifism = battlefield_object_for_card(&e, 0, "pacifism");
        assert!(
            matches!(
                e.state.objects[&pacifism].attached_to,
                Some(tricerules_core::state::AttachmentRecipient::Object(object)) if object == bear
            ),
            "{}: the aura still resolves onto the target",
            case.id
        );
    }
}

#[test]
fn q131_draw_triggers_sturmgeist_uses_live_hand_size_and_combat_damage() {
    let mut e = engine(1_310_400, &["sturmgeist"], &[]);
    let sturmgeist = move_ready_to_battlefield(&mut e, 0, "sturmgeist");
    let hand_before = e.state.players[0].hand.len();
    assert_eq!(
        e.effective_power(sturmgeist),
        Some(hand_before as u32),
        "CR 604.3: power equals the controller's hand size"
    );
    assert_eq!(e.effective_toughness(sturmgeist), Some(hand_before as u32));

    enter_combat(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![sturmgeist]))
        .expect("declare Sturmgeist as the only attacker");
    e.apply_scenario_command(0, &pass()).expect("ap pass");
    e.apply_scenario_command(1, &pass()).expect("nap pass");
    e.apply_scenario_command(0, &pass()).expect("ap pass");
    e.apply_scenario_command(1, &pass()).expect("nap pass");
    assert_eq!(
        e.state.players[1].life,
        20 - hand_before as i32,
        "the unblocked attacker deals its hand-sized power"
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "the combat-damage draw trigger is on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "combat damage to a player draws one card"
    );
    assert_eq!(
        e.effective_power(sturmgeist),
        Some(hand_before as u32 + 1),
        "the CDA is live and grows with the drawn card"
    );
}

#[test]
fn q131_draw_triggers_sturmgeist_does_not_draw_from_noncombat_or_blocked_damage() {
    // Noncombat damage to the creature.
    let mut e = engine(1_310_410, &["sturmgeist"], &[]);
    let sturmgeist = move_ready_to_battlefield(&mut e, 0, "sturmgeist");
    inject_card_into_hand(&mut e, 1, "lightning_bolt");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    let hand_before = e.state.players[0].hand.len();
    let slot = hand_index_for_card(&e, 1, "lightning_bolt");
    semantic::accepted(&mut e, 1, &cast_spell(slot, target_object(sturmgeist)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&sturmgeist].zone,
        Zone::Battlefield,
        "three noncombat damage does not kill the hand-sized Spirit"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "noncombat damage does not trigger the draw"
    );

    // A blocked attacker deals no damage to the player.
    let mut blocked = engine(1_310_411, &["sturmgeist"], &["storm_crow"]);
    let sturmgeist = move_ready_to_battlefield(&mut blocked, 0, "sturmgeist");
    let blocker = inject_creature_on_battlefield(&mut blocked, 1, "storm_crow");
    enter_combat(&mut blocked);
    let hand_before = blocked.state.players[0].hand.len();
    blocked
        .apply_scenario_command(0, &declare_attackers(vec![sturmgeist]))
        .expect("declare the attacker");
    reach_defender_priority(&mut blocked, 1);
    blocked
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: sturmgeist,
                blocker_id: blocker,
            }]),
        )
        .expect("declare the blocker");
    blocked.apply_scenario_command(0, &pass()).expect("ap pass");
    blocked
        .apply_scenario_command(1, &pass())
        .expect("nap pass");
    assert_eq!(
        blocked.state.players[1].life, 20,
        "the blocked attacker does not damage the player"
    );
    assert!(
        blocked.state.stack.is_empty(),
        "no combat-damage-to-player trigger fires"
    );
    assert_eq!(
        blocked.state.players[0].hand.len(),
        hand_before,
        "the controller draws nothing"
    );
}

#[test]
fn q131_dies_triggers_falkenrath_noble_drains_for_another_and_its_own_death() {
    let mut e = engine(1_310_500, &["falkenrath_noble", "grizzly_bears"], &[]);
    let noble = move_ready_to_battlefield(&mut e, 0, "falkenrath_noble");
    let other = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");

    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(other)));
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&other].zone,
        Zone::Graveyard,
        "Murder destroys the other creature"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "another creature's death triggers Falkenrath Noble"
    );
    let target = e.state.players[1].id;
    semantic::accepted(&mut e, 0, &choose_trigger_player(target));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 21, "the controller gains 1 life");
    assert_eq!(
        e.state.players[1].life, 19,
        "the targeted player loses 1 life"
    );

    // The Noble's own death triggers its ability too (CR 603.10a).
    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(noble)));
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&noble].zone,
        Zone::Graveyard,
        "the second Murder destroys Falkenrath Noble"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "Falkenrath Noble triggers on its own death"
    );
    let target = e.state.players[1].id;
    semantic::accepted(&mut e, 0, &choose_trigger_player(target));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 22);
    assert_eq!(e.state.players[1].life, 18);
}

#[test]
fn q131_dies_triggers_auspicious_ancestor_gains_three_and_may_pay_for_white_spells() {
    // Dies trigger.
    let mut e = engine(1_310_600, &["auspicious_ancestor"], &[]);
    let ancestor = move_ready_to_battlefield(&mut e, 0, "auspicious_ancestor");
    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(ancestor)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 23,
        "the death trigger gains exactly three life"
    );

    // White spell with the optional {1} accepted.
    let mut paid = engine(1_310_601, &["auspicious_ancestor"], &["grizzly_bears"]);
    move_ready_to_battlefield(&mut paid, 0, "auspicious_ancestor");
    let bear = move_ready_to_battlefield(&mut paid, 1, "grizzly_bears");
    inject_card_into_hand(&mut paid, 0, "pacifism");
    give_mana(
        &mut paid,
        0,
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&paid, 0, "pacifism");
    semantic::accepted(&mut paid, 0, &cast_spell(slot, target_object(bear)));
    let batch = resolve_white_branch(&mut paid);
    assert!(
        find_resolution_choice(&batch).is_some() || paid.state.pending_resolution.is_some(),
        "the white-spell trigger offers the optional payment"
    );
    semantic::accepted(&mut paid, 0, &select_branch(0));
    submit_mana_resolution_decision(&mut paid, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay the branch cost");
    assert_eq!(
        paid.state.players[0].life, 21,
        "paying {{1}} gains exactly one life"
    );
    let pool = paid.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (pool.white, pool.colorless),
        (0, 0),
        "the aura cost and the optional {{1}} are both consumed"
    );
    resolve_entire_stack_two_player(&mut paid);

    // White spell with the optional {1} declined.
    let mut declined = engine(1_310_602, &["auspicious_ancestor"], &["grizzly_bears"]);
    move_ready_to_battlefield(&mut declined, 0, "auspicious_ancestor");
    let bear = move_ready_to_battlefield(&mut declined, 1, "grizzly_bears");
    inject_card_into_hand(&mut declined, 0, "pacifism");
    give_mana(
        &mut declined,
        0,
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&declined, 0, "pacifism");
    semantic::accepted(&mut declined, 0, &cast_spell(slot, target_object(bear)));
    let _ = resolve_white_branch(&mut declined);
    declined
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline the payment");
    assert_eq!(
        declined.state.players[0].life, 20,
        "declining the payment gains no life"
    );
    let pool = declined.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (pool.white, pool.colorless),
        (0, 1),
        "declining leaves the optional {{1}} unspent"
    );
    resolve_entire_stack_two_player(&mut declined);

    // A non-white spell does not trigger.
    let mut blue = engine(1_310_603, &["auspicious_ancestor"], &[]);
    move_ready_to_battlefield(&mut blue, 0, "auspicious_ancestor");
    inject_card_into_hand(&mut blue, 0, "divination");
    give_mana(
        &mut blue,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&blue, 0, "divination");
    semantic::accepted(&mut blue, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut blue);
    assert_eq!(
        blue.state.players[0].life, 20,
        "a blue spell does not offer the white-spell payment"
    );
    assert!(
        blue.state.pending_resolution.is_none(),
        "a blue spell does not create the optional white-spell trigger"
    );
    assert!(blue.state.stack.is_empty(), "the blue spell resolved");
}

#[test]
fn q131_dies_triggers_star_pupil_moves_every_counter_kind_on_death() {
    let mut e = engine(
        1_310_700,
        &["star_pupil", "grizzly_bears"],
        &["grizzly_bears"],
    );
    let pupil = move_ready_to_battlefield(&mut e, 0, "star_pupil");
    assert_eq!(
        plus_one_counters(&e, pupil),
        1,
        "Star Pupil enters with one +1/+1 counter"
    );
    assert_eq!(
        (e.effective_power(pupil), e.effective_toughness(pupil)),
        (Some(1), Some(1)),
        "the 0/0 body is a 1/1 with its entry counter"
    );

    // Model a second pre-death counter kind. A charge counter does not annihilate the
    // printed +1/+1 counter (CR 122.3), so both kinds must move.
    {
        let object = e.state.objects.get_mut(&pupil).expect("Star Pupil");
        object.counters.insert(CounterKind::PlusOnePlusOne, 2);
        object.counters.insert(CounterKind::Charge, 1);
    }
    let recipient = relocate_to_battlefield(&mut e, 0, "grizzly_bears", false);
    let opponent = relocate_to_battlefield(&mut e, 1, "grizzly_bears", false);

    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(pupil)));
    pass_both_players(&mut e);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the dies trigger awaits a target creature you control"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opponent))
            .is_err(),
        "an opponent's creature is not a legal target"
    );
    semantic::accepted(&mut e, 0, &choose_trigger_target(recipient));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        plus_one_counters(&e, recipient),
        2,
        "both +1/+1 counters are put onto the target"
    );
    assert_eq!(
        e.state.objects[&recipient]
            .counters
            .get(&CounterKind::Charge)
            .copied()
            .unwrap_or(0),
        1,
        "the charge counter is put onto the target too (2021-04-16 ruling)"
    );
    assert_eq!(
        (
            e.effective_power(recipient),
            e.effective_toughness(recipient)
        ),
        (Some(4), Some(4)),
        "the recipient's printed 2/2 plus the snapshot +1/+1 counters is 4/4"
    );
}

#[test]
fn q131_dies_triggers_simulacrum_shaper_searches_tapped_and_draws_on_death() {
    let mut e = engine(1_310_800, &["simulacrum_shaper"], &[]);
    inject_card_into_hand(&mut e, 0, "simulacrum_shaper");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "simulacrum_shaper");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    let nonbasic = inject_library_card(&mut e, 0, "grizzly_bears");
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert!(
        e.state.pending_resolution.is_some(),
        "the optional entry search is offered"
    );
    e.apply_scenario_command(0, &select_branch(0))
        .expect("choose to search");
    let choice = e
        .state
        .pending_resolution
        .as_ref()
        .expect("private library choice");
    assert_eq!(choice.deciding_player, 0);
    assert!(
        !choice.presentation.candidates.is_empty(),
        "the library contains basic lands"
    );
    assert!(
        choice
            .presentation
            .candidates
            .iter()
            .all(|oid| e.state.objects[oid].card_id == "forest"),
        "only basic lands are offered"
    );
    assert!(
        !choice.presentation.candidates.contains(&nonbasic),
        "a nonbasic card is not offered"
    );
    let land = choice.presentation.candidates[0];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![land]))
        .expect("choose the basic land");
    assert_eq!(
        e.state.objects[&land].zone,
        Zone::Battlefield,
        "the found land enters the battlefield"
    );
    assert!(
        e.state.objects[&land].tapped,
        "CR 614.1c: the found land enters tapped"
    );

    let shaper = battlefield_object_for_card(&e, 0, "simulacrum_shaper");
    inject_card_into_hand(&mut e, 0, "murder");
    let hand_before = e.state.players[0].hand.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(shaper)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "Murder (-1) then the dies draw (+1) leaves the hand unchanged"
    );

    // Declining the entry search leaves the library untouched and draws nothing.
    let mut declined = engine(1_310_801, &["simulacrum_shaper"], &[]);
    inject_card_into_hand(&mut declined, 0, "simulacrum_shaper");
    give_mana(
        &mut declined,
        0,
        ManaGift {
            g: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&declined, 0, "simulacrum_shaper");
    semantic::accepted(&mut declined, 0, &cast_spell(slot, vec![]));
    pass_both_players(&mut declined);
    pass_both_players(&mut declined);
    let library_before = declined.state.players[0].library.len();
    declined
        .apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline the search");
    assert!(
        declined.state.pending_resolution.is_none(),
        "declining ends the entry trigger"
    );
    assert_eq!(
        declined.state.players[0].library.len(),
        library_before,
        "declining searches nothing"
    );
}

#[test]
fn q131_dies_triggers_tibalts_rager_pumps_then_deals_one_on_death() {
    let mut e = engine(1_310_900, &["tibalts_rager"], &[]);
    let rager = move_ready_to_battlefield(&mut e, 0, "tibalts_rager");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, rager, 0, vec![]).expect("first printed activation");
    resolve_entire_stack_two_player(&mut e);
    apply_ability(&mut e, 0, rager, 0, vec![]).expect("second printed activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(rager), e.effective_toughness(rager)),
        (Some(5), Some(2)),
        "two printed {{1}}{{R}} activations add +4/+0"
    );
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (pool.red, pool.colorless),
        (0, 0),
        "each activation consumes one red and one generic"
    );

    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "murder");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(rager)));
    pass_both_players(&mut e);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the dies trigger awaits its any-target choice"
    );
    let target = e.state.players[1].id;
    semantic::accepted(&mut e, 0, &choose_trigger_player(target));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 19,
        "the death trigger deals exactly one damage to the chosen player"
    );

    // The until-end-of-turn pump expires at cleanup.
    let mut expiry = engine(1_310_901, &["tibalts_rager"], &[]);
    let rager = move_ready_to_battlefield(&mut expiry, 0, "tibalts_rager");
    give_mana(
        &mut expiry,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut expiry, 0, rager, 0, vec![]).expect("printed activation");
    resolve_entire_stack_two_player(&mut expiry);
    assert_eq!(expiry.effective_power(rager), Some(3));
    end_active_turn(&mut expiry, 0);
    assert_eq!(
        (
            expiry.effective_power(rager),
            expiry.effective_toughness(rager)
        ),
        (Some(1), Some(2)),
        "CR 514.2: the pump expires at cleanup"
    );
}

#[test]
fn q131_attack_triggers_scry_one_on_attack_and_never_otherwise() {
    for (index, id) in ["lothlorien_lookout", "sigiled_skink"]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(1_311_000 + index as u64, &[id], &[]);
        let attacker = move_ready_to_battlefield(&mut e, 0, id);
        let top = seat_on_top(
            &mut e,
            0,
            &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
        );
        enter_combat(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the attacker");
        let batch = pass_both_players_with_batch(&mut e);
        let choice =
            find_resolution_choice(&batch).expect("the attack trigger parks a scry choice");
        assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop, "{id}");
        assert_eq!(choice.deciding_player_id, e.state.players[0].id, "{id}");
        assert_eq!((choice.min, choice.max), (0, 1), "{id}: printed scry 1");
        assert_eq!(
            choice.candidate_object_ids,
            top[..1],
            "{id}: only the top card is offered"
        );
        let library_before = e.state.players[0].library.clone();
        e.apply_scenario_command(0, &submit_resolution_choice(top[..1].to_vec()))
            .expect("complete the scry choice");
        assert_eq!(
            e.state.players[0].library.len(),
            library_before.len(),
            "{id}: scry moves no card out of the library"
        );
        assert_eq!(
            e.state.players[0].library.back(),
            Some(&top[0]),
            "{id}: the chosen card moves to the bottom"
        );

        // A nonattacking source does not trigger.
        let mut idle = engine(1_311_100 + index as u64, &[id], &[]);
        let source = move_ready_to_battlefield(&mut idle, 0, id);
        let other = inject_creature_on_battlefield(&mut idle, 0, "grizzly_bears");
        enter_combat(&mut idle);
        idle.apply_scenario_command(0, &declare_attackers(vec![other]))
            .expect("declare another attacker");
        let batch = pass_both_players_with_batch(&mut idle);
        assert!(
            find_resolution_choice(&batch).is_none(),
            "{id}: the nonattacking source does not scry"
        );
        assert_eq!(
            idle.state.objects[&source].zone,
            Zone::Battlefield,
            "{id}: the source stays on the battlefield"
        );
    }
}

#[test]
fn q131_attack_triggers_phase_dolphin_makes_another_attacker_unblockable() {
    let mut e = engine(1_311_200, &["phase_dolphin"], &[]);
    let dolphin = inject_creature_on_battlefield(&mut e, 0, "phase_dolphin");
    let fellow = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bench = inject_creature_on_battlefield(&mut e, 0, "storm_crow");
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    enter_combat(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![dolphin, fellow]))
        .expect("declare two attackers");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(dolphin))
            .is_err(),
        "the source is not 'another' creature"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(bench))
            .is_err(),
        "a nonattacking creature is not a legal target"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opponent))
            .is_err(),
        "a nonattacking opponent creature is not a legal target"
    );
    semantic::accepted(&mut e, 0, &choose_trigger_target(fellow));
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 0, fellow)
            .iter()
            .any(|label| label == "Can't be blocked"),
        "the resolved restriction is published on the chosen attacker"
    );
    assert!(
        zone_view_rules_annotation_labels(&mut e, 0, dolphin).is_empty(),
        "the source itself is not restricted"
    );

    reach_defender_priority(&mut e, 1);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == fellow),
        "the restricted attacker is not offered as blockable"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == dolphin && pair.blocker_id == opponent),
        "the unrestricted source is still blockable"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: fellow,
                blocker_id: opponent,
            }]),
        )
        .is_err(),
        "the engine rejects a block against the chosen attacker"
    );
}
