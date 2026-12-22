//! Actual-card scenarios for the queue-v102 "sacrifice-cost removal" cohort: Fiery Conclusion,
//! Spontaneous Combustion and Launch Party.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value read
//! back from the engine. The one deliberate exception is the stale-target tests, which also require
//! the engine's own "fizzles (no legal targets)" log so a silent no-op cannot satisfy them.
//!
//! CR 118.8 + 601.2f-h: a mandatory additional sacrifice is paid during the casting process, after
//! the spell is proposed but before it becomes a stack object other players may respond to.
//! CR 701.21: sacrificing a permanent moves it to its owner's graveyard. CR 120.3a: damage to a
//! player is that much life loss; CR 120.3: damage to a creature is marked on it and lethal damage
//! destroys it as a state-based action (CR 704.5g). CR 608.2b: a spell whose only target is gone at
//! resolution does nothing, and its paid costs are not refunded.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{CostSelection, TargetRef};

struct Case {
    id: &'static str,
    /// Printed mana value, which the additional cost never changes.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "fiery_conclusion",
            // {1}{R}
            mana_value: 2,
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        },
        Case {
            id: "spontaneous_combustion",
            // {1}{B}{R}
            mana_value: 3,
            mana: ManaGift {
                b: 1,
                r: 1,
                c: 1,
                ..Default::default()
            },
        },
        Case {
            id: "launch_party",
            // {3}{B}
            mana_value: 4,
            mana: ManaGift {
                b: 1,
                c: 3,
                ..Default::default()
            },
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

fn sacrifice(permanent: u32) -> Vec<CostSelection> {
    vec![permanent_cost_selection(0, permanent)]
}

/// Cast `case` from hand, paying the mandatory sacrifice with `fodder`, at `targets`.
fn cast_with_sacrifice(
    e: &mut GameEngine,
    case: &Case,
    fodder: u32,
    targets: Vec<TargetRef>,
) -> Result<(), tricerules_core::EngineError> {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift(&case.mana));
    let hand = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell_with_costs(hand, targets, sacrifice(fodder)))
        .map(|_| ())
}

fn printed_mana_value(id: &str) -> u32 {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .mana_cost
        .mana_value()
}

#[test]
fn q102_sac_cost_removal_canary_fiery_conclusion_sacrifices_then_damages() {
    let case = &cases()[0];
    let mut e = engine(102_030_001, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast_with_sacrifice(&mut e, case, fodder, target_object(victim))
        .expect("cast Fiery Conclusion");
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice is paid as a cast cost, before the spell resolves (CR 601.2f-h)"
    );
    assert!(
        !e.state.stack.is_empty(),
        "the spell is still on the stack, so the cost was paid before it could resolve"
    );
    assert_eq!(
        e.state.objects[&victim].damage, 0,
        "no damage is marked before the spell resolves"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&victim].damage, 5,
        "the printed five damage is marked on the target creature (CR 120.3)"
    );
    assert_eq!(
        printed_mana_value(case.id),
        case.mana_value,
        "the additional cost leaves the printed mana value unchanged (CR 202.3)"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the caster's pool is empty after the cast, so no mana was left over"
    );
}

#[test]
fn q102_sac_cost_removal_canary_hardest_launch_party_destroys_and_drains() {
    // The hardest member: two effects in one shared target group, and the drain reads the
    // controller of the destroyed creature (CR 608.2h, last known information is only needed if
    // the object leaves; here the controller is still live).
    let case = &cases()[2];
    let mut e = engine(102_030_002, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let victim_controller_life = e.state.players[1].life;
    let caster_life = e.state.players[0].life;
    cast_with_sacrifice(&mut e, case, fodder, target_object(victim)).expect("cast Launch Party");
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice is paid before the spell resolves"
    );
    assert!(
        !e.state.stack.is_empty(),
        "the spell is still on the stack, so the cost was paid before it could resolve"
    );
    assert_eq!(
        e.state.players[1].life, victim_controller_life,
        "no life is lost before the spell resolves"
    );
    pass_both_players(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&victim),
        "the target creature is destroyed (CR 701.8)"
    );
    assert_eq!(
        e.state.players[1].life,
        victim_controller_life - 2,
        "the destroyed creature's controller loses the printed two (CR 119.3)"
    );
    assert_eq!(
        e.state.players[0].life, caster_life,
        "the caster does not gain or lose life: Launch Party drains the target's controller only"
    );
}

#[test]
fn q102_sac_cost_removal_each_member_applies_its_printed_payload() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(102_030_100 + index as u64, case.id);
        let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        // A 5/5 friendly creature survives the printed 3 so the sweep's untargeted,
        // both-players scope is observable as marked damage on it.
        let ours = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 5, 5);
        let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
        match case.id {
            "fiery_conclusion" => {
                cast_with_sacrifice(&mut e, case, fodder, target_object(theirs))
                    .expect("cast Fiery Conclusion");
            }
            "spontaneous_combustion" => {
                cast_with_sacrifice(&mut e, case, fodder, Vec::new())
                    .expect("cast Spontaneous Combustion");
            }
            "launch_party" => {
                cast_with_sacrifice(&mut e, case, fodder, target_object(theirs))
                    .expect("cast Launch Party");
            }
            other => panic!("unhandled {other}"),
        }
        pass_both_players(&mut e);
        match case.id {
            "fiery_conclusion" => {
                assert_eq!(
                    e.state.objects[&theirs].damage,
                    5,
                    "{case_id}: the printed five is marked on the chosen creature",
                    case_id = case.id
                );
                assert!(
                    e.state.players[0].battlefield.contains(&ours),
                    "{}: the untargeted friendly creature is untouched",
                    case.id
                );
            }
            "spontaneous_combustion" => {
                // The sacrificed creature is gone, so the sweep hits the remaining two creatures.
                assert_eq!(
                    e.state.objects[&theirs].damage, 3,
                    "{}: the printed three is marked on each surviving creature",
                    case.id
                );
                assert_eq!(
                    e.state.objects[&ours].damage, 3,
                    "{}: the sweep is untargeted and includes friendly creatures",
                    case.id
                );
                assert!(
                    e.state.players[0].graveyard.contains(&fodder),
                    "{}: the cost creature was already gone before the sweep",
                    case.id
                );
            }
            "launch_party" => {
                assert!(
                    e.state.players[1].graveyard.contains(&theirs),
                    "{}: the target is destroyed",
                    case.id
                );
                assert!(
                    e.state.players[0].battlefield.contains(&ours),
                    "{}: the untargeted friendly creature survives",
                    case.id
                );
            }
            other => panic!("unhandled {other}"),
        }
        assert_eq!(
            printed_mana_value(case.id),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
    }
}

#[test]
fn q102_sac_cost_removal_cards_require_exactly_one_sacrifice() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(102_030_200 + index as u64, case.id);
        let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.mana));
        let hand = hand_index_for_card(&e, 0, case.id);
        let targets = if case.id == "spontaneous_combustion" {
            Vec::new()
        } else {
            target_object(victim)
        };
        assert!(
            e.apply_scenario_command(0, &cast_spell(hand, targets.clone()))
                .is_err(),
            "{}: the spell cannot be cast without sacrificing a creature",
            case.id
        );
        let two = cast_spell_with_costs(
            hand,
            targets,
            vec![
                permanent_cost_selection(0, first),
                permanent_cost_selection(1, second),
            ],
        );
        assert!(
            e.apply_scenario_command(0, &two).is_err(),
            "{}: there is exactly one additional cost, so a second selection is rejected",
            case.id
        );
        assert!(
            e.state.players[0].battlefield.contains(&first)
                && e.state.players[0].battlefield.contains(&second),
            "{}: both rejected casts left the board untouched",
            case.id
        );
    }
}

#[test]
fn q102_sac_cost_removal_rejects_a_land_as_the_sacrifice() {
    // CR 701.21 + the printed filter: the additional cost selects a creature you control. A land is
    // not a creature, so the cost cannot be paid even though the caster controls it.
    let case = &cases()[0];
    let mut e = engine(102_030_003, case.id);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let life_before = e.state.players[1].life;
    assert!(
        cast_with_sacrifice(&mut e, case, land, target_object(victim)).is_err(),
        "a land cannot pay a creature sacrifice cost"
    );
    assert!(
        e.state.players[0].battlefield.contains(&land),
        "the rejected cast left the land on the battlefield"
    );
    assert_eq!(
        e.state.players[1].life, life_before,
        "the rejected cast dealt no damage"
    );
}

#[test]
fn q102_sac_cost_removal_cannot_sacrifice_an_opponent_creature() {
    // The printed filter is "sacrifice a creature", which in a cost means a creature *you* control
    // (CR 701.21a). An opponent's creature is not a legal cost payment.
    let case = &cases()[0];
    let mut e = engine(102_030_004, case.id);
    let opponent_creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, case.id);
    give_mana(&mut e, 0, gift(&case.mana));
    let hand = hand_index_for_card(&e, 0, case.id);
    let cast = cast_spell_with_costs(
        hand,
        target_object(target),
        vec![permanent_cost_selection(0, opponent_creature)],
    );
    assert!(
        e.apply_scenario_command(0, &cast).is_err(),
        "an opponent's creature cannot pay your sacrifice cost"
    );
    assert_eq!(
        e.state.objects[&opponent_creature].zone,
        Zone::Battlefield,
        "the opponent's creature stayed on the battlefield"
    );
}

#[test]
fn q102_sac_cost_removal_launch_party_stale_target_costs_stay_paid_and_no_life_is_lost() {
    // The pinned 2012-10-01 Launch Party ruling: an illegal target makes the whole spell do nothing,
    // including the two-life drain. The sacrifice is not refunded (CR 608.2b).
    //
    // The target leaves through the engine's own zone-move helper, so its zone-change generation is
    // bumped and the cast's target receipt is genuinely stale. A bare splice-and-zone-write would
    // leave the receipt current; then `Destroy` finds nothing and the last-known-information drain
    // finds no controller, so both assertions would pass without the whole-spell fizzle that the
    // ruling actually requires. The fizzle log is the assertion that separates the two.
    let case = &cases()[2];
    let mut e = engine(102_030_005, case.id);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let caster_life = e.state.players[0].life;
    let caster = game_engine_cast(&mut e, case, fodder, victim);
    assert!(caster, "the cast itself succeeds and is on the stack");
    assert_eq!(
        e.state.stack.len(),
        1,
        "the cast Launch Party is the only object on the stack before the target leaves"
    );
    move_permanent_to_graveyard(&mut e, 1, victim);
    // A live bystander proves the spell does not retarget its sole slot at another creature.
    let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let life_before = e.state.players[1].life;
    let batch = pass_both_players_with_batch(&mut e);
    assert!(
        batch.events.iter().any(|event| matches!(
            &event.ev,
            Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(log))
                if log.text.contains("Launch Party")
                    && log.text.contains("fizzles (no legal targets)")
        )),
        "Launch Party must fizzle rather than resolve: {:?}",
        batch.events
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&fodder),
        "the sacrifice stays paid even though the spell did nothing (CR 608.2b)"
    );
    assert_eq!(
        e.state.players[1].life, life_before,
        "the destroyed creature's controller loses no life when the only target is gone"
    );
    assert_eq!(
        e.state.players[0].life, caster_life,
        "the caster's life is also unchanged: the drain is not redirected to the caster"
    );
    assert!(
        e.state.players[1].battlefield.contains(&bystander),
        "the fizzled sole-target spell never retargets another creature (CR 608.2b)"
    );
}

/// Cast Launch Party at `victim` with `fodder`, returning whether the command was accepted.
fn game_engine_cast(e: &mut GameEngine, case: &Case, fodder: u32, victim: u32) -> bool {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift(&case.mana));
    let hand = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(
        0,
        &cast_spell_with_costs(hand, target_object(victim), sacrifice(fodder)),
    )
    .is_ok()
}
