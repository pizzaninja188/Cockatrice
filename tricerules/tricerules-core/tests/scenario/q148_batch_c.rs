//! Actual-card scenarios for the queue-v148 soft-counter family.
//!
//! Scatter Ray, Clash of Wills, Condescend and Overrule print one counter-unless-the-controller-
//! pays instruction; the last two add an X rider. Expectations are printed Oracle values. CR 107.3
//! (announced X), 701.6 (counter), 118.12a (optional payment on resolution), 119.3 (life gain),
//! 701.22 (scry) and 608.2c. Pinned rulings exercised: Condescend scries even when the payment is
//! made and must target another spell; Overrule gains the life whether or not the payment is made.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ChoiceKind, ResolutionChoiceDecision, TargetRef};

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", &["lightning_bolt", "grizzly_bears"]),
        deck_with(
            "mountain",
            &["scatter_ray", "clash_of_wills", "condescend", "overrule"],
        ),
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

fn spell_target(object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        ..Default::default()
    }
}

/// Player 0 puts a Lightning Bolt aimed at player 1 on the stack and passes priority.
fn bolt_at_opponent(e: &mut GameEngine) -> u32 {
    inject_card_into_hand(e, 0, "lightning_bolt");
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Lightning Bolt");
    let bolt = e.state.stack.last().expect("bolt on stack").id;
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    bolt
}

/// Player 0 puts a creature spell on the stack and passes priority.
fn creature_spell(e: &mut GameEngine) -> u32 {
    inject_card_into_hand(e, 0, "grizzly_bears");
    give_mana(
        e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Grizzly Bears");
    let bears = e.state.stack.last().expect("bears on stack").id;
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    bears
}

fn cast_counter(
    e: &mut GameEngine,
    card: &str,
    mana: ManaGift,
    x: u32,
    target: u32,
) -> Result<u32, tricerules_core::EngineError> {
    inject_card_into_hand(e, 1, card);
    give_mana(e, 1, mana);
    let slot = hand_index_for_card(e, 1, card);
    e.apply_scenario_command(1, &cast_spell_x(slot, vec![spell_target(target)], x))?;
    Ok(e.state.stack.last().expect("counter on stack").id)
}

fn park_counter(e: &mut GameEngine) -> tricerules_proto::ruled::v1::RuledEventBatch {
    e.apply_scenario_command(1, &pass())
        .expect("counter controller passes");
    e.apply_scenario_command(0, &pass())
        .expect("target controller passes to resolve the counter")
}

#[test]
fn q148_soft_counter_canary_simplest_scatter_ray_counters_a_creature_spell() {
    let mut e = engine(148_030_001);
    let bears = creature_spell(&mut e);
    let ray = cast_counter(
        &mut e,
        "scatter_ray",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        0,
        bears,
    )
    .expect("cast Scatter Ray at the creature spell");
    assert_eq!(
        pool(&e, 1),
        (0, 0, 0, 0, 0, 0),
        "the printed {{1}}{{U}} is deducted"
    );
    let parked = park_counter(&mut e);
    let request = find_resolution_choice(&parked).expect("payment choice");
    assert_eq!(request.generic_mana_cost, 4, "the printed {{4}}");
    assert_eq!(
        request.deciding_player_id, 0,
        "the spell's controller decides"
    );
    submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::Decline)
        .expect("decline the payment");
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Graveyard,
        "the creature spell is countered"
    );
    assert_eq!(e.state.objects[&ray].zone, Zone::Graveyard);
    assert!(e.state.players[0].battlefield.is_empty());
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the creature spell's cost was paid"
    );
}

#[test]
fn q148_soft_counter_scatter_ray_paid_four_keeps_the_creature_spell() {
    let mut e = engine(148_030_003);
    let bears = creature_spell(&mut e);
    cast_counter(
        &mut e,
        "scatter_ray",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        0,
        bears,
    )
    .expect("cast Scatter Ray at the creature spell");
    let parked = park_counter(&mut e);
    assert_eq!(
        find_resolution_choice(&parked)
            .expect("payment choice")
            .generic_mana_cost,
        4
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 4,
            ..Default::default()
        },
    );
    submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana).expect("pay {4}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "the {{4}} is deducted");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Battlefield,
        "paying the printed {{4}} lets the creature spell resolve"
    );
}

#[test]
fn q148_soft_counter_scatter_ray_rejects_a_nonartifact_noncreature_spell() {
    let mut e = engine(148_030_002);
    let bolt = bolt_at_opponent(&mut e);
    let error = cast_counter(
        &mut e,
        "scatter_ray",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        0,
        bolt,
    )
    .expect_err("Scatter Ray cannot target an instant");
    assert!(
        matches!(error, tricerules_core::EngineError::Illegal(_)),
        "the rejection must be a target-filter error, not missing card data: {error:?}"
    );
    assert_eq!(
        pool(&e, 1),
        (0, 1, 0, 0, 0, 1),
        "the rejected cast keeps its mana"
    );
    assert_eq!(e.state.stack.len(), 1, "only Lightning Bolt remains");
}

#[test]
fn q148_soft_counter_fizzles_when_its_only_target_leaves_the_stack() {
    let mut e = engine(148_030_004);
    let bears = creature_spell(&mut e);
    let ray = cast_counter(
        &mut e,
        "scatter_ray",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        0,
        bears,
    )
    .expect("cast Scatter Ray at the creature spell");
    e.state.stack.retain(|item| item.id != bears);
    e.state.players[0].graveyard.push(bears);
    e.state.objects.get_mut(&bears).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(bears).or_default() += 1;
    let batch = park_counter(&mut e);
    assert!(
        find_resolution_choice(&batch).is_none(),
        "CR 608.2b: the fizzled counter offers no payment"
    );
    assert_eq!(
        e.state.objects[&ray].zone,
        Zone::Graveyard,
        "the counter itself still resolves to the graveyard"
    );
    assert_eq!(
        pool(&e, 1),
        (0, 0, 0, 0, 0, 0),
        "the counter's printed cost was paid"
    );
}

#[test]
fn q148_soft_counter_canary_hardest_clash_of_wills_x_zero_is_payable() {
    // X=0 is a legal announced value (CR 107.3). The controller may pay {0}, so the targeted spell
    // is not countered; declining the payment still counters it.
    let mut paid = engine(148_031_001);
    let bolt = bolt_at_opponent(&mut paid);
    let clash = cast_counter(
        &mut paid,
        "clash_of_wills",
        ManaGift {
            u: 1,
            ..Default::default()
        },
        0,
        bolt,
    )
    .expect("cast Clash of Wills with X=0");
    assert_eq!(
        pool(&paid, 1),
        (0, 0, 0, 0, 0, 0),
        "the printed {{U}} is paid"
    );
    let parked = park_counter(&mut paid);
    let request = find_resolution_choice(&parked).expect("zero payment choice");
    assert_eq!(request.generic_mana_cost, 0, "X=0 asks for {{0}}");
    submit_mana_resolution_decision(&mut paid, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay {0}");
    resolve_entire_stack_two_player(&mut paid);
    assert_eq!(
        paid.state.players[1].life, 17,
        "paying {{0}} lets Lightning Bolt resolve"
    );
    assert_eq!(paid.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(paid.state.objects[&clash].zone, Zone::Graveyard);

    let mut declined = engine(148_031_002);
    let bolt = bolt_at_opponent(&mut declined);
    cast_counter(
        &mut declined,
        "clash_of_wills",
        ManaGift {
            u: 1,
            ..Default::default()
        },
        0,
        bolt,
    )
    .expect("cast Clash of Wills with X=0");
    let parked = park_counter(&mut declined);
    assert_eq!(
        find_resolution_choice(&parked)
            .expect("zero payment choice")
            .generic_mana_cost,
        0
    );
    submit_mana_resolution_decision(&mut declined, 0, ResolutionChoiceDecision::Decline)
        .expect("decline the payment");
    assert_eq!(
        declined.state.players[1].life, 20,
        "the bolt never resolves"
    );
    assert_eq!(declined.state.objects[&bolt].zone, Zone::Graveyard);
}

#[test]
fn q148_soft_counter_clash_of_wills_x_payment_matches_the_announced_x() {
    for (index, decision, expected_life) in [
        (0_u64, ResolutionChoiceDecision::Decline, 20_i32),
        (1_u64, ResolutionChoiceDecision::PayMana, 17_i32),
    ] {
        let mut e = engine(148_032_000 + index);
        let bolt = bolt_at_opponent(&mut e);
        cast_counter(
            &mut e,
            "clash_of_wills",
            ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            2,
            bolt,
        )
        .expect("cast Clash of Wills with X=2");
        assert_eq!(
            pool(&e, 1),
            (0, 0, 0, 0, 0, 0),
            "the printed {{X}}{{U}} with X=2 is paid"
        );
        let parked = park_counter(&mut e);
        assert_eq!(
            find_resolution_choice(&parked)
                .expect("payment choice")
                .generic_mana_cost,
            2,
            "the payment equals the announced X"
        );
        if decision == ResolutionChoiceDecision::PayMana {
            give_mana(
                &mut e,
                0,
                ManaGift {
                    c: 2,
                    ..Default::default()
                },
            );
        }
        submit_mana_resolution_decision(&mut e, 0, decision).expect("submit the payment decision");
        if decision == ResolutionChoiceDecision::PayMana {
            assert_eq!(
                pool(&e, 0),
                (0, 0, 0, 0, 0, 0),
                "the announced {{2}} is deducted from the payer"
            );
        }
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.players[1].life, expected_life);
    }
}

#[test]
fn q148_soft_counter_condescend_rejects_a_cast_with_no_other_spell_to_target() {
    let mut e = engine(148_033_000);
    inject_card_into_hand(&mut e, 1, "condescend");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "condescend");
    let error = e
        .apply_scenario_command(1, &cast_spell_x(slot, vec![], 0))
        .expect_err("Condescend must target another spell");
    assert!(
        matches!(error, tricerules_core::EngineError::Illegal(_)),
        "the rejection must be a target requirement, not missing card data: {error:?}"
    );
    assert_eq!(
        pool(&e, 1),
        (0, 1, 0, 0, 0, 0),
        "the rejected cast keeps {{U}}"
    );
    assert!(
        e.state.players[1]
            .hand
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "condescend"),
        "the rejected card stays in hand"
    );
}

#[test]
fn q148_soft_counter_condescend_scries_two_even_when_the_payment_is_made() {
    let mut e = engine(148_033_001);
    let bolt = bolt_at_opponent(&mut e);
    cast_counter(
        &mut e,
        "condescend",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        1,
        bolt,
    )
    .expect("cast Condescend with X=1");
    assert_eq!(
        pool(&e, 1),
        (0, 0, 0, 0, 0, 0),
        "the printed {{X}}{{U}} with X=1 is paid"
    );
    let parked = park_counter(&mut e);
    assert_eq!(
        find_resolution_choice(&parked)
            .expect("payment choice")
            .generic_mana_cost,
        1
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let batch = submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay {1}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "the {{1}} is deducted");
    let scry = find_resolution_choice(&batch).expect("the scry still parks the payment");
    assert_eq!(scry.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!(
        scry.deciding_player_id, 1,
        "the counter's controller scries"
    );
    assert_eq!(
        e.state.objects[&bolt].zone,
        Zone::Stack,
        "the bolt is not countered"
    );
}

#[test]
fn q148_soft_counter_overrule_gains_x_whether_or_not_the_payment_is_made() {
    // Declined: the bolt is countered and player 1 still gains 3.
    let mut declined = engine(148_034_001);
    let bolt = bolt_at_opponent(&mut declined);
    cast_counter(
        &mut declined,
        "overrule",
        ManaGift {
            w: 1,
            u: 1,
            c: 3,
            ..Default::default()
        },
        3,
        bolt,
    )
    .expect("cast Overrule with X=3");
    assert_eq!(
        pool(&declined, 1),
        (0, 0, 0, 0, 0, 0),
        "the printed {{X}}{{W}}{{U}} with X=3 is paid"
    );
    let parked = park_counter(&mut declined);
    assert_eq!(
        find_resolution_choice(&parked)
            .expect("payment choice")
            .generic_mana_cost,
        3
    );
    submit_mana_resolution_decision(&mut declined, 0, ResolutionChoiceDecision::Decline)
        .expect("decline the payment");
    assert_eq!(declined.state.players[1].life, 23, "X life is gained");
    assert_eq!(declined.state.objects[&bolt].zone, Zone::Graveyard);
    assert_eq!(declined.state.players[0].life, 20);

    // Paid with X=2: Lightning Bolt resolves for 3 and Overrule still gains 2, which is
    // distinguishable from "countered and no gain" (both would leave player 1 at 20).
    let mut paid = engine(148_034_002);
    let bolt = bolt_at_opponent(&mut paid);
    cast_counter(
        &mut paid,
        "overrule",
        ManaGift {
            w: 1,
            u: 1,
            c: 2,
            ..Default::default()
        },
        2,
        bolt,
    )
    .expect("cast Overrule with X=2");
    assert_eq!(
        pool(&paid, 1),
        (0, 0, 0, 0, 0, 0),
        "the printed {{X}}{{W}}{{U}} with X=2 is paid"
    );
    let parked = park_counter(&mut paid);
    assert_eq!(
        find_resolution_choice(&parked)
            .expect("payment choice")
            .generic_mana_cost,
        2
    );
    give_mana(
        &mut paid,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    submit_mana_resolution_decision(&mut paid, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay {2}");
    assert_eq!(pool(&paid, 0), (0, 0, 0, 0, 0, 0), "the {{2}} is deducted");
    resolve_entire_stack_two_player(&mut paid);
    assert_eq!(
        paid.state.players[1].life, 19,
        "the printed 2 life, then Lightning Bolt deals 3"
    );
    assert_eq!(paid.state.objects[&bolt].zone, Zone::Graveyard);
}
