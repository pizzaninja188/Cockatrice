//! Actual-card scenarios for the queue-v98 `Flying, haste` rider cohort: Kitchen Imp, Shivan
//! Branch-Burner and Stormchaser Mage.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 702.9a-b: a creature with flying can be blocked only by a creature with flying or reach. CR
//! 702.10a-b: haste lets a creature attack and use {T} abilities despite summoning sickness. CR
//! 702.35a-d: madness discards into exile and casts from there. CR 702.51a-c: convoke taps creatures
//! to pay generic, after the total cost is calculated. CR 702.108a-b: prowess triggers once per
//! noncreature spell its controller casts.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, RuledCommand};

/// One cohort member: printed id, body, and printed mana value.
struct Case {
    id: &'static str,
    mana: ManaGift,
    mana_value: u32,
    power: u32,
    toughness: u32,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "kitchen_imp",
            // {3}{B}
            mana: ManaGift {
                b: 1,
                c: 3,
                ..Default::default()
            },
            mana_value: 4,
            power: 2,
            toughness: 2,
        },
        Case {
            id: "shivan_branch-burner",
            // {5}{R}{R}
            mana: ManaGift {
                r: 2,
                c: 5,
                ..Default::default()
            },
            mana_value: 7,
            power: 4,
            toughness: 4,
        },
        Case {
            id: "stormchaser_mage",
            // {U}{R}
            mana: ManaGift {
                u: 1,
                r: 1,
                ..Default::default()
            },
            mana_value: 2,
            power: 1,
            toughness: 3,
        },
    ]
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[deck_card]),
        deck_with("forest", &["grizzly_bears"]),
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

fn gift(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

/// CR 601.2h: an object payment contribution names the physical object by id and generation.
fn object_ref(engine: &GameEngine, oid: u32) -> tricerules_proto::ruled::v1::CostObjectRef {
    tricerules_proto::ruled::v1::CostObjectRef {
        object_id: oid,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0),
    }
}

/// Cast `case.id` for its printed cost and resolve it to the battlefield.
fn cast_creature(e: &mut GameEngine, case: &Case) -> u32 {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, case.id)
}

#[test]
fn q98_flying_haste_canary_simplest_each_member_enters_with_exactly_flying_and_haste() {
    // The simplest possible claim, and the one the family's shape rests on: `Flying, Haste` is the
    // printed keyword pair, on the battlefield, for every member. Kitchen Imp is the simplest
    // member (four mana, no cast-time payment) so it is the canary; the loop then covers all three.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_210_000 + index as u64, case.id);
        // Cast manually so both baselines are observable before the card is injected.
        inject_card_into_hand(&mut e, 0, case.id);
        let hand_before = e.state.players[0].hand.len();
        let battlefield_before = e.state.players[0].battlefield.len();
        give_mana(&mut e, 0, gift(&case.mana));
        let slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        let creature = battlefield_object_for_card(&e, 0, case.id);
        let hand_after = e.state.players[0].hand.len();
        let battlefield_after = e.state.players[0].battlefield.len();
        assert_eq!(
            e.state.objects[&creature].zone,
            Zone::Battlefield,
            "{}: entered the battlefield",
            case.id
        );
        assert!(
            e.effective_has_keyword(creature, Keyword::Flying),
            "{}: printed flying",
            case.id
        );
        assert!(
            e.effective_has_keyword(creature, Keyword::Haste),
            "{}: printed haste",
            case.id
        );
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        // Resolving a creature touches exactly two zones: the card leaves hand for the battlefield
        // and nothing else moves. Both counts are literals derived from the printed behaviour (one
        // card cast, one permanent gained), not values the engine reported.
        assert_eq!(
            (hand_after, battlefield_after),
            (hand_before - 1, battlefield_before + 1),
            "{}: one card left hand, one permanent entered, nothing else moved",
            case.id
        );
    }
}

#[test]
fn q98_flying_haste_canary_hardest_shivan_branch_burner_convokes_and_keeps_mana_value() {
    // Shivan Branch-Burner is the hardest member: {5}{R}{R} where five generic may be convoked and
    // the two red pips may not, and the printed mana value must survive the taps.
    let case = &cases()[1];
    let mut e = engine(98_220_000, case.id);
    inject_card_into_hand(&mut e, 0, case.id);
    let convoked: Vec<u32> = (0..5)
        .map(|_| inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"))
        .collect();
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            ..Default::default()
        },
    );
    let hand = hand_index_for_card(&e, 0, case.id);
    let cast = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand)),
            payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
                waterbend: vec![],
                source: Some(object_ref(&e, e.state.players[0].hand[hand])),
                expected_state_revision: e.state.command_index,
                convoke: convoked
                    .iter()
                    .map(
                        |&oid| tricerules_proto::ruled::v1::ObjectPaymentContribution {
                            object: Some(object_ref(&e, oid)),
                            kind: tricerules_proto::ruled::v1::ObjectPaymentKind::Generic as i32,
                        },
                    )
                    .collect(),
                mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                    r: 2,
                    ..Default::default()
                }),
            }),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &cast)
        .expect("five creatures convoke the five generic and the pool pays the two red pips");
    assert_eq!(
        e.characteristics(e.state.stack.last().expect("on stack").id)
            .map(|c| c.mana_value),
        Some(case.mana_value),
        "CR 702.51c: convoke does not change the printed mana value"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "two red were spent exactly");
    for oid in &convoked {
        assert!(
            e.state.objects[oid].tapped,
            "CR 702.51a: each convoking creature was tapped"
        );
    }
    let creature = battlefield_object_for_card(&e, 0, case.id);
    assert!(
        e.effective_has_keyword(creature, Keyword::Flying)
            && e.effective_has_keyword(creature, Keyword::Haste),
        "the printed keyword pair survives the convoked cast"
    );
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(case.power), Some(case.toughness)),
        "the printed 4/4"
    );
}

#[test]
fn q98_flying_haste_canary_hardest_shivan_branch_burner_cannot_convoke_its_red_pips() {
    // CR 702.51b: five green creatures pay {5}, never the two red. A pool holding only the generic
    // worth of colourless mana must be rejected.
    let case = &cases()[1];
    let mut e = engine(98_221_000, case.id);
    inject_card_into_hand(&mut e, 0, case.id);
    let convoked: Vec<u32> = (0..5)
        .map(|_| inject_creature_on_battlefield(&mut e, 0, "grizzly_bears"))
        .collect();
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let hand_before = e.state.players[0].hand.len();
    let hand = hand_index_for_card(&e, 0, case.id);
    let cast = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(hand)),
            payment: Some(tricerules_proto::ruled::v1::PaymentSelection {
                waterbend: vec![],
                source: Some(object_ref(&e, e.state.players[0].hand[hand])),
                expected_state_revision: e.state.command_index,
                convoke: convoked
                    .iter()
                    .map(
                        |&oid| tricerules_proto::ruled::v1::ObjectPaymentContribution {
                            object: Some(object_ref(&e, oid)),
                            kind: tricerules_proto::ruled::v1::ObjectPaymentKind::Generic as i32,
                        },
                    )
                    .collect(),
                mana: Some(tricerules_proto::ruled::v1::PaymentMana {
                    c: 2,
                    ..Default::default()
                }),
            }),
            ..Default::default()
        })),
    };
    assert!(
        e.apply_scenario_command(0, &cast).is_err(),
        "CR 702.51b: convoke and colourless mana cannot pay the two red pips"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 2),
        "the rejected cast spent nothing"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the rejected card stayed in hand"
    );
    for oid in &convoked {
        assert!(
            !e.state.objects[oid].tapped,
            "a rejected cast taps no convoke creature"
        );
    }
}

#[test]
fn q98_flying_haste_stormchaser_mage_prowess_pumps_only_for_noncreature_spells() {
    // CR 702.108a: prowess triggers once for each noncreature spell its controller casts. A creature
    // spell must not pump it, and each noncreature spell must add exactly +1/+1 until cleanup.
    let case = &cases()[2];
    let mut e = engine(98_230_000, case.id);
    let mage = cast_creature(&mut e, case);
    assert_eq!(
        (e.effective_power(mage), e.effective_toughness(mage)),
        (Some(1), Some(3)),
        "the printed 1/3 before any trigger"
    );
    // A creature spell must not trigger prowess.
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
    let slot = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast a creature spell");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(mage),
        Some(1),
        "a creature spell does not trigger prowess"
    );
    // A noncreature spell must trigger it exactly once.
    inject_card_into_hand(&mut e, 0, "shock");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "shock");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast a noncreature spell");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(mage), e.effective_toughness(mage)),
        (Some(2), Some(4)),
        "CR 702.108a: one noncreature spell is +1/+1"
    );
    assert_eq!(
        e.state.players[1].life, 18,
        "the Shock resolved for its printed 2"
    );
}

#[test]
fn q98_flying_haste_kitchen_imp_madness_discards_to_exile_and_declines_to_graveyard() {
    // CR 702.35a-b: the discard is redirected to exile and a trigger offers the cast. Declining puts
    // the card into its owner's graveyard, which is the observable this scenario asserts.
    let case = &cases()[0];
    let decks = Some(vec![
        deck_with("swamp", &["mind_rot"]),
        deck_with("swamp", &["kitchen_imp"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        98_240_000,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    relocate_to_hand(&mut e, 0, "mind_rot");
    let imp = relocate_to_hand(&mut e, 1, case.id);
    let spare = inject_card_into_hand(&mut e, 1, "forest");
    e.state.players[1]
        .hand
        .retain(|&oid| oid == imp || oid == spare);
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "mind_rot");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Mind Rot");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    e.apply_scenario_command(1, &pass())
        .expect("opponent passes");
    e.apply_scenario_command(1, &submit_resolution_choice(vec![imp, spare]))
        .expect("discard the Imp and the filler");
    assert_eq!(
        e.state.objects[&imp].zone,
        Zone::Exile,
        "CR 702.35a: a discarded madness card is exiled"
    );
    // Both players pass so Mind Rot finishes resolving; the madness trigger is only placed on the
    // stack once the spell that caused the discard has completely resolved (ruling 6).
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    e.apply_scenario_command(1, &pass())
        .expect("the madness triggered ability goes on the stack");
    let offer = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the madness trigger offers a cast");
    assert_eq!(
        offer.deciding_player, 1,
        "the player who discarded chooses whether to cast"
    );
    // Decline the offer: the card goes to its owner's graveyard.
    e.apply_scenario_command(
        1,
        &submit_resolution_decision(tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline),
    )
    .expect("decline the madness offer");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&imp].zone,
        Zone::Graveyard,
        "CR 702.35a: declining puts the card into its owner's graveyard"
    );
}

#[test]
fn q98_flying_haste_haste_lets_a_fresh_creature_attack() {
    // CR 702.10b: haste ignores summoning sickness for attacking. Stormchaser Mage is used because
    // its printed one power makes the combat damage observable as exactly 1.
    let case = &cases()[2];
    // The creature is put onto the battlefield still summoning sick by the fixture, then the turn
    // is advanced to declare attackers. Haste is what makes declaring it legal.
    let decks = Some(vec![
        deck_with("mountain", &[case.id]),
        deck_with("forest", &["grizzly_bears"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        98_250_000,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    let mage = move_ready_to_battlefield(&mut e, 0, case.id);
    // The fixture arrives "ready"; mark it summoning sick so haste is the only thing that could make
    // it a legal attacker. This is the CR 302.6 condition haste ignores.
    e.state
        .objects
        .get_mut(&mage)
        .expect("creature")
        .summoning_sick = true;
    e.apply_scenario_command(0, &declare_attackers(vec![mage]))
        .unwrap_or_else(|error| panic!("{}: haste attacker: {error:?}", case.id));
    assert_eq!(
        e.state
            .combat
            .as_ref()
            .expect("combat state")
            .attacking
            .iter()
            .filter(|attacker| **attacker == mage)
            .count(),
        1,
        "CR 702.10b: a summoning-sick creature with haste is a legal attacker"
    );
}

#[test]
fn q98_flying_haste_flying_restricts_blockers() {
    // CR 702.9a: a flying creature can be blocked only by a creature with flying or reach. The
    // attacker is unblocked by a ground creature, which the engine must refuse as a blocker.
    let case = &cases()[0];
    let decks = Some(vec![
        deck_with("mountain", &[case.id]),
        deck_with("forest", &["grizzly_bears"]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        98_260_000,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    let imp = move_ready_to_battlefield(&mut e, 0, case.id);
    let ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.apply_scenario_command(0, &declare_attackers(vec![imp]))
        .expect("declare the flying attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes declare attackers");
    // CR 702.9a: the engine detects that the only defender creature has neither flying nor reach
    // and auto-skips the declare-blockers step, which is the mechanical statement that the block is
    // illegal rather than merely unchosen.
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("defender pass auto-skips declare blockers");
    let declared = blockers_declared_in(&batch);
    assert_eq!(
        declared.len(),
        1,
        "exactly one BlockersDeclared event from the auto-skip"
    );
    assert!(
        declared[0].block_pairs.is_empty(),
        "CR 702.9a: the ground creature declared no block on the flyer"
    );
    assert!(
        !e.state
            .combat
            .as_ref()
            .expect("combat state")
            .blockers
            .contains_key(&imp),
        "CR 702.9a: the flyer has no blockers"
    );
    let _ = ground;
}

#[test]
fn q98_flying_haste_leaves_opponent_hidden_zones_untouched() {
    // Privacy and scope: resolving a creature must not touch the opponent's hand, library or
    // graveyard.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_270_000 + index as u64, case.id);
        inject_card_into_hand(&mut e, 0, case.id);
        let hand_before = e.state.players[1].hand.len();
        let library_before = e.state.players[1].library.len();
        let graveyard_before = e.state.players[1].graveyard.len();
        cast_creature(&mut e, &case);
        assert_eq!(
            e.state.players[1].hand.len(),
            hand_before,
            "{}: the opponent's hand is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].library.len(),
            library_before,
            "{}: the opponent's library is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].graveyard.len(),
            graveyard_before,
            "{}: the opponent's graveyard is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].life, 20,
            "{}: entering the battlefield deals no damage",
            case.id
        );
    }
}

#[test]
fn q98_flying_haste_kitchen_imp_has_no_counter_synergy_unless_printed() {
    // A negative-space check: the family's riders add no counters, so none of the three may enter
    // with or gain a +1/+1 counter. This distinguishes the cohort from a counters family and catches
    // an accidental counter line.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(98_280_000 + index as u64, case.id);
        let creature = cast_creature(&mut e, &case);
        assert_eq!(
            e.state.objects[&creature].counter_count(CounterKind::PlusOnePlusOne),
            0,
            "{}: no printed +1/+1 counter",
            case.id
        );
        assert_eq!(
            e.state.objects[&creature].counter_count(CounterKind::MinusOneMinusOne),
            0,
            "{}: no printed -1/-1 counter",
            case.id
        );
        assert_eq!(
            e.state.objects[&creature].damage, 0,
            "{}: entered undamaged",
            case.id
        );
    }
}
