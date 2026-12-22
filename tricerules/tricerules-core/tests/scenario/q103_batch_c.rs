//! Actual-card scenarios for the queue-v103 "end-step elementals" cohort: Arc Runner,
//! Groundbreaker and Spark Trooper.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 513.1/603.2b: the beginning-of-end-step trigger is put on the stack at the start of the
//! end step and resolves before the step ends. CR 701.21a: its controller sacrifices the source. The
//! trigger is not optional and offers no choice, so the source leaves the battlefield at the end
//! of the turn it arrived, including the turn it was cast (pinned Groundbreaker 2007-02-01).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

struct Case {
    id: &'static str,
    /// Printed mana value, which no rider changes.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
    body: (i32, i32),
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "arc_runner",
            // {2}{R}
            mana_value: 3,
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            body: (5, 1),
        },
        Case {
            id: "groundbreaker",
            // {G}{G}{G}
            mana_value: 3,
            mana: ManaGift {
                g: 3,
                ..Default::default()
            },
            body: (6, 1),
        },
        Case {
            id: "spark_trooper",
            // {1}{R}{R}{W}
            mana_value: 4,
            mana: ManaGift {
                w: 1,
                r: 2,
                c: 1,
                ..Default::default()
            },
            body: (6, 1),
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

/// Advance the active player's turn to the beginning of its end step without resolving the
/// end-step triggers, so the assertions can observe the trigger being put on the stack.
fn advance_to_end_step(e: &mut GameEngine, active: i32) {
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main 1 to beginning of combat");
    e.apply_scenario_command(active, &primitive_yield())
        .expect("beginning of combat advance");
    if e.state.turn_step == tricerules_core::TurnStep::DeclareAttackers {
        e.apply_scenario_command(active, &primitive_yield())
            .expect("declare no attackers");
    }
    e.apply_scenario_command(active, &primitive_yield())
        .expect("end combat to main 2");
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main 2 to end step");
    assert_eq!(e.state.turn_step, tricerules_core::TurnStep::EndStep);
}

fn registry_mana_value(id: &str) -> u32 {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .mana_cost
        .mana_value()
}

fn cast_and_resolve(e: &mut GameEngine, case: &Case) -> u32 {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, case.id)
}

#[test]
fn q103_end_step_elementals_canary_arc_runner_is_sacrificed_at_the_end_step() {
    // The simplest member: one printed keyword and the shared end-step sacrifice.
    let case = &cases()[0];
    let mut e = engine(103_030_001, case.id);
    let runner = cast_and_resolve(&mut e, case);
    assert_eq!(
        registry_mana_value(case.id),
        case.mana_value,
        "the printed mana value is unchanged by any rider"
    );
    assert_eq!(
        e.state.objects[&runner].zone,
        Zone::Battlefield,
        "the creature is on the battlefield before the end step"
    );
    assert!(!e.state.objects[&runner].tapped, "it entered untapped");

    advance_to_end_step(&mut e, 0);
    assert_eq!(
        e.state.objects[&runner].zone,
        Zone::Battlefield,
        "the trigger is on the stack, not resolved, when the end step begins"
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "the mandatory end-step trigger is put on the stack (CR 513.1)"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&runner].zone,
        Zone::Graveyard,
        "the printed end-step trigger sacrifices it (CR 513.2, 701.21a)"
    );
    assert!(
        e.state.players[0].graveyard.contains(&runner),
        "the sacrificed permanent belongs to its controller's graveyard"
    );
}

#[test]
fn q103_end_step_elementals_each_member_is_sacrificed_at_the_end_step() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(103_030_100 + index as u64, case.id);
        let creature = cast_and_resolve(&mut e, case);
        // The printed body is read from the live object, not the registry, so a wrong card
        // definition is observable here as well as in the registry test. The mana value is read
        // from the registry in the Arc Runner canary.
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(case.body.0 as u32), Some(case.body.1 as u32)),
            "{}: printed body on the battlefield",
            case.id
        );
        assert_eq!(
            e.state.objects[&creature].card_id, case.id,
            "{}: the cast resolved to this card",
            case.id
        );
        advance_to_end_step(&mut e, 0);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&creature].zone,
            Zone::Graveyard,
            "{}: sacrificed at the beginning of the end step",
            case.id
        );
    }
}

#[test]
fn q103_end_step_elementals_the_sacrifice_is_not_optional() {
    // CR 513.1: the trigger is mandatory, so a player with no legal choice cannot decline it.
    // The engine must move the source without asking for a sacrifice selection.
    let case = &cases()[1];
    let mut e = engine(103_030_002, case.id);
    let breaker = cast_and_resolve(&mut e, case);
    // A second creature proves the trigger names its own source and not a chosen permanent.
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    advance_to_end_step(&mut e, 0);
    // An untargeted trigger that names its own source resolves without a choice prompt, so the
    // only way to reach an empty stack is to sacrifice the source.
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.pending_resolution.is_none(),
        "the mandatory sacrifice never asks the controller to choose"
    );
    assert_eq!(
        e.state.objects[&breaker].zone,
        Zone::Graveyard,
        "only the source is sacrificed"
    );
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "the trigger does not choose among the controller's creatures"
    );
}

#[test]
fn q103_end_step_elementals_hardest_spark_trooper_attacks_with_lifelink_trample_and_haste() {
    // The hardest member prints three keywords. Haste lets it attack the turn it arrives
    // (CR 702.10a), trample passes excess combat damage through a lethal assignment
    // (CR 702.19b), and lifelink gains its controller that much life (CR 702.15a-b).
    let case = &cases()[2];
    let mut e = engine(103_030_003, case.id);
    // It must arrive on the battlefield this turn to prove haste is doing the work, so cast it
    // now and attack in the same turn instead of advancing a turn to clear summoning sickness.
    let trooper = cast_and_resolve(&mut e, case);
    assert!(
        e.state.objects[&trooper].summoning_sick,
        "a freshly cast creature is still summoning sick"
    );
    assert_eq!(
        e.state.objects[&trooper].zone,
        Zone::Battlefield,
        "the source is present"
    );

    let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let life_before = e.state.players[0].life;

    e.apply_scenario_command(0, &primitive_yield())
        .expect("main 1 to beginning of combat");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("beginning of combat advance");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers,
        "the combat step accepts attackers"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![trooper]))
        .expect("CR 702.10a: haste lets it attack the turn it arrived");
    pass_both_players(&mut e);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: trooper,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the single blocker");
    pass_both_players(&mut e);

    // Six power, two assigned as lethal to the 2/2 and four trampling over to the player.
    let batch = e
        .apply_scenario_command(
            0,
            &assign_combat_damage_cmd_with_player(trooper, vec![(blocker, 2)], 4),
        )
        .expect("assign 2 lethal to the blocker and 4 to the player");
    assert!(
        permanents_moved_in(&batch)
            .iter()
            .any(|moved| moved.object_id == blocker),
        "the 2/2 blocker dies to exactly lethal trample damage"
    );
    assert_eq!(
        e.state.players[1].life, 16,
        "the four excess damage is dealt to the defending player"
    );
    assert_eq!(
        e.state.players[0].life,
        life_before + 6,
        "CR 702.15a-b: lifelink gains life equal to all six damage dealt"
    );
}

#[test]
fn q103_end_step_elementals_the_sacrifice_triggers_at_an_opponents_end_step() {
    // The printed trigger has no "your end step" qualifier, so it fires at every player's end
    // step (CR 513.1, pinned Groundbreaker 2007-02-01: "at the end of every turn in which it is on
    // the battlefield"). A creature put onto the battlefield during an opponent's turn must still
    // be sacrificed at that turn's end step, which a controller-scoped trigger would miss.
    let case = &cases()[1];
    let mut e = engine(103_030_004, case.id);
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 1, "player one's turn");
    // Player one's end step, but the creature is controlled by player zero.
    let breaker = inject_permanent_on_battlefield(&mut e, 0, case.id);
    assert_eq!(
        e.state.objects[&breaker].controller, 0,
        "the source is controlled by the nonactive player"
    );
    advance_to_end_step(&mut e, 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&breaker].zone,
        Zone::Graveyard,
        "the trigger fires at the opponent's end step too"
    );
}
