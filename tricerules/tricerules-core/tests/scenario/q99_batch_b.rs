//! Actual-card scenarios for the queue-v99 sacrifice-plus-any-target-damage cohort: Collateral
//! Damage, Reckless Abandon, Shrapnel Blast, Improvised Club and Artillerize.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 118.8 + 601.2f-h: an additional sacrifice cost is paid during the casting process, after the
//! spell is proposed but before it becomes a stack object that players may respond to. CR 701.21: sacrificing a permanent
//! moves it to its owner's graveyard. CR 115.4: "any target" may be a creature, player or battle.
//! CR 120.3a: damage to a player is that much life loss. CR 608.2b: a spell whose only target is
//! gone by resolution does nothing, and the sacrifice is not refunded.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

/// One cohort member: printed id, printed damage, printed mana value, and whether its sacrifice
/// filter accepts a plain creature.
struct Case {
    id: &'static str,
    /// Printed damage, the parameter of the shared `DamageTarget` payload.
    amount: u32,
    /// Printed mana value, which the cost filter never changes.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
    /// True when the printed sacrifice filter accepts a creature. The artifact leg is exercised
    /// explicitly by the Shrapnel Blast and disjunction scenarios rather than driven from here.
    accepts_creature: bool,
}

fn cases() -> [Case; 5] {
    [
        Case {
            id: "collateral_damage",
            // {R}; sacrifice a creature; deal 3 damage to any target.
            amount: 3,
            mana_value: 1,
            mana: ManaGift {
                r: 1,
                ..Default::default()
            },
            accepts_creature: true,
        },
        Case {
            id: "reckless_abandon",
            // {R}; sacrifice a creature; deal 4 damage to any target.
            amount: 4,
            mana_value: 1,
            mana: ManaGift {
                r: 1,
                ..Default::default()
            },
            accepts_creature: true,
        },
        Case {
            id: "shrapnel_blast",
            // {1}{R}; sacrifice an artifact; deal 5 damage to any target.
            amount: 5,
            mana_value: 2,
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            accepts_creature: false,
        },
        Case {
            id: "improvised_club",
            // {1}{R}; sacrifice an artifact or creature; deal 4 damage to any target.
            amount: 4,
            mana_value: 2,
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            accepts_creature: true,
        },
        Case {
            id: "artillerize",
            // {3}{R}; sacrifice an artifact or creature; deal 5 damage to any target.
            amount: 5,
            mana_value: 4,
            mana: ManaGift {
                r: 1,
                c: 3,
                ..Default::default()
            },
            accepts_creature: true,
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

/// The cost selection that pays the mandatory sacrifice with `permanent`.
fn sacrifice(permanent: u32) -> Vec<tricerules_proto::ruled::v1::CostSelection> {
    vec![permanent_cost_selection(0, permanent)]
}

/// Cast a cohort member, paying its additional sacrifice cost with `fodder`, at `target`.
fn cast_with_sacrifice(
    e: &mut GameEngine,
    case: &Case,
    fodder: u32,
    target: tricerules_proto::ruled::v1::TargetRef,
) -> Result<(), tricerules_core::EngineError> {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let hand = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(hand, vec![target], sacrifice(fodder)),
    )
    .map(|_| ())
}

/// The player target for a spell that says "any target".
fn target_player(e: &GameEngine, player: usize) -> tricerules_proto::ruled::v1::TargetRef {
    tricerules_proto::ruled::v1::TargetRef {
        object_id: e.state.players[player].id as u32,
        ..Default::default()
    }
}

#[test]
fn q99_sacrifice_damage_canary_collateral_damage_sacrifices_then_damages() {
    let case = &cases()[0];
    let mut e = engine(99_020_001, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent_life = e.state.players[1].life;
    let target = target_player(&e, 1);
    cast_with_sacrifice(&mut e, case, fodder, target).expect("cast Collateral Damage");
    // The cost is already paid: the creature is in the graveyard while the spell is on the stack.
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice is paid as a cast cost, before the spell resolves (CR 601.2f-h)"
    );
    assert_eq!(
        e.state.players[1].life, opponent_life,
        "no damage has been dealt before the spell resolves"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life,
        opponent_life - case.amount as i32,
        "the printed 3 damage is dealt to the target player (CR 120.3a)"
    );
}

#[test]
fn q99_sacrifice_damage_each_member_deals_its_printed_amount() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(99_020_100 + index as u64, case.id);
        let fodder = if case.accepts_creature {
            inject_creature_on_battlefield(&mut e, 0, "grizzly_bears")
        } else {
            inject_permanent_on_battlefield(&mut e, 0, "bonesplitter")
        };
        let opponent_life = e.state.players[1].life;
        let target = target_player(&e, 1);
        cast_with_sacrifice(&mut e, case, fodder, target)
            .unwrap_or_else(|error| panic!("{}: cast: {error}", case.id));
        assert_eq!(
            tricerules_cards::registry::global()
                .get(case.id)
                .expect("definition")
                .primary_face()
                .mana_cost
                .mana_value(),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
        pass_both_players(&mut e);
        assert_eq!(
            e.state.players[1].life,
            opponent_life - case.amount as i32,
            "{}: printed damage is {}",
            case.id,
            case.amount
        );
    }
}

#[test]
fn q99_sacrifice_damage_damages_a_creature_target_too() {
    // CR 115.4: "any target" includes a creature, so the same payload must accept one.
    let case = &cases()[0];
    let mut e = engine(99_020_002, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    cast_with_sacrifice(
        &mut e,
        case,
        fodder,
        tricerules_proto::ruled::v1::TargetRef {
            object_id: victim,
            ..Default::default()
        },
    )
    .expect("cast at a creature");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects.get(&victim).expect("victim").damage,
        case.amount,
        "the printed damage is marked on the creature target"
    );
}

#[test]
fn q99_sacrifice_damage_cards_require_exactly_one_sacrifice() {
    // The pinned rulings for both creature-sacrifice members say the same thing: exactly one, never
    // zero, never two.
    let case = &cases()[0];
    let mut e = engine(99_020_003, case.id);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    let target = target_player(&e, 1);
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand, vec![target]))
            .is_err(),
        "the spell cannot be cast without sacrificing a creature"
    );
    let two_sacrifices = cast_spell_with_costs(
        hand,
        vec![target],
        vec![
            permanent_cost_selection(0, first),
            permanent_cost_selection(1, second),
        ],
    );
    assert!(
        e.apply_scenario_command(0, &two_sacrifices).is_err(),
        "there is exactly one additional cost, so a second selection is rejected"
    );
    assert!(
        e.state.players[0].battlefield.contains(&first)
            && e.state.players[0].battlefield.contains(&second),
        "both rejected casts left the board untouched"
    );
}

#[test]
fn q99_sacrifice_damage_shrapnel_blast_sacrifices_an_artifact_not_a_creature() {
    let case = &cases()[2];
    let mut e = engine(99_020_004, case.id);
    // A creature is not a legal sacrifice for Shrapnel Blast.
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent_life = e.state.players[1].life;
    let target = target_player(&e, 1);
    assert!(
        cast_with_sacrifice(&mut e, case, creature, target).is_err(),
        "Shrapnel Blast must sacrifice an artifact, not a creature"
    );
    assert_eq!(
        e.state.players[1].life, opponent_life,
        "the rejected cast dealt no damage"
    );
    // An artifact is.
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
    give_mana(&mut e, 0, case.mana);
    let hand = hand_index_for_card(&e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(hand, vec![target], sacrifice(artifact)),
    )
    .expect("sacrifice the artifact");
    assert!(
        e.state.players[0].graveyard.contains(&artifact),
        "the artifact is the sacrificed permanent"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life,
        opponent_life - case.amount as i32,
        "the printed 5 damage is dealt"
    );
    assert!(
        e.state.players[0].battlefield.contains(&creature),
        "the untargeted creature is untouched"
    );
}

#[test]
fn q99_sacrifice_damage_improvised_club_accepts_either_an_artifact_or_a_creature() {
    let case = &cases()[3];
    for (index, (fodder_card, is_artifact)) in [("grizzly_bears", false), ("bonesplitter", true)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(99_020_200 + index as u64, case.id);
        let fodder = if is_artifact {
            inject_permanent_on_battlefield(&mut e, 0, fodder_card)
        } else {
            inject_creature_on_battlefield(&mut e, 0, fodder_card)
        };
        let opponent_life = e.state.players[1].life;
        let target = target_player(&e, 1);
        cast_with_sacrifice(&mut e, case, fodder, target).unwrap_or_else(|error| {
            panic!(
                "{}: the printed filter accepts {fodder_card}: {error}",
                case.id
            )
        });
        assert!(
            e.state.players[0].graveyard.contains(&fodder),
            "{}: {fodder_card} was the sacrifice",
            case.id
        );
        pass_both_players(&mut e);
        assert_eq!(
            e.state.players[1].life,
            opponent_life - case.amount as i32,
            "{}: printed damage after sacrificing {fodder_card}",
            case.id
        );
    }
}

#[test]
fn q99_sacrifice_damage_canary_hardest_artillerize_disjunction_and_printed_five() {
    // The hardest member: the highest cost, the disjunctive filter, and the largest printed amount.
    // Both filter branches are exercised, because a disjunction that silently collapses to one
    // branch would still pass a single-leg test.
    let case = &cases()[4];
    for (index, (fodder_card, is_artifact)) in [("grizzly_bears", false), ("bonesplitter", true)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(99_020_300 + index as u64, case.id);
        let fodder = if is_artifact {
            inject_permanent_on_battlefield(&mut e, 0, fodder_card)
        } else {
            inject_creature_on_battlefield(&mut e, 0, fodder_card)
        };
        // {3}{R} must be paid exactly: four generic would be a different card.
        give_mana(&mut e, 0, case.mana);
        let opponent_life = e.state.players[1].life;
        inject_card_into_hand(&mut e, 0, case.id);
        let hand = hand_index_for_card(&e, 0, case.id);
        let target = target_player(&e, 1);
        e.apply_scenario_command(
            0,
            &cast_spell_with_costs(hand, vec![target], sacrifice(fodder)),
        )
        .unwrap_or_else(|error| {
            panic!(
                "{}: the printed filter accepts {fodder_card}: {error}",
                case.id
            )
        });
        // The pinned 2011-06-01 ruling: "The artifact or creature is sacrificed as costs are paid.
        // Players can't respond to the paying of costs by trying to destroy that artifact or
        // creature." Assert the zone change now, while the spell is still on the stack, so a
        // mutation that deferred the sacrifice to resolution would fail here.
        assert!(
            e.state.players[0].graveyard.contains(&fodder),
            "{}: {fodder_card} was sacrificed as a cost, before the spell resolves",
            case.id
        );
        assert!(
            !e.state.players[0].battlefield.contains(&fodder),
            "{}: the sacrificed permanent left the battlefield",
            case.id
        );
        assert_eq!(
            e.state.players[1].life, 20,
            "{}: the damage has not been dealt while the spell is on the stack",
            case.id
        );
        pass_both_players(&mut e);
        assert_eq!(
            e.state.players[1].life,
            opponent_life - case.amount as i32,
            "{}: the printed 5 damage is dealt after sacrificing {fodder_card}",
            case.id
        );
    }
}

#[test]
fn q99_sacrifice_damage_stale_target_costs_stay_paid_and_no_damage_is_dealt() {
    // CR 608.2b: if every target is illegal at resolution the spell does nothing, and the additional
    // cost is not refunded.
    let case = &cases()[0];
    let mut e = engine(99_020_005, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_with_sacrifice(
        &mut e,
        case,
        fodder,
        tricerules_proto::ruled::v1::TargetRef {
            object_id: victim,
            ..Default::default()
        },
    )
    .expect("cast at a creature");
    // Remove the target before the spell resolves.
    e.state.players[1].battlefield.retain(|oid| *oid != victim);
    e.state.objects.get_mut(&victim).expect("object").zone = Zone::Graveyard;
    e.state.players[1].graveyard.push(victim);
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice was paid and is not refunded"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "no damage is dealt when the only target is gone"
    );
}
