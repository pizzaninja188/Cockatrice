//! Issue #552: +X/+Y and -X/-Y counters other than +1/+1 and -1/-1 (CR 122.1a).
//!
//! Each such counter adds X to power and Y to toughness in layer 7c (CR 613.4c), and only
//! +1/+1 and -1/-1 counters annihilate (CR 122.3). Expectations are the printed Oracle values of
//! Lightning Serpent, Wall of Resistance and Living Armor, not engine output.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::{CounterKind, PowerToughnessCounter};
use tricerules_core::{GameEngine, TurnStep, Zone};

fn plus_power() -> CounterKind {
    CounterKind::PowerToughness(PowerToughnessCounter::new(1, 0).expect("+1/+0"))
}

fn plus_toughness() -> CounterKind {
    CounterKind::PowerToughness(PowerToughnessCounter::new(0, 1).expect("+0/+1"))
}

fn engine(seed: u64, mine: &[&str], theirs: &[&str]) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("mountain", mine), deck_with("plains", theirs)]),
    )
}

fn cast_lightning_serpent(e: &mut GameEngine, x: u32) -> u32 {
    inject_card_into_hand(e, 0, "lightning_serpent");
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            c: x,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "lightning_serpent");
    e.apply_scenario_command(0, &cast_spell_x(slot, vec![], x))
        .expect("cast Lightning Serpent");
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, "lightning_serpent")
}

/// From main phase 1, pass through combat with no attackers into the end step, resolve its
/// triggers, and move on to the next turn.
fn end_turn_with_end_step_triggers(e: &mut GameEngine, player: i32) {
    e.apply_scenario_command(player, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(player, &primitive_yield())
        .expect("begin combat advance");
    if e.state.turn_step == TurnStep::DeclareAttackers {
        e.apply_scenario_command(player, &primitive_yield())
            .expect("skip attackers to end combat");
    }
    e.apply_scenario_command(player, &primitive_yield())
        .expect("end combat to main2");
    e.apply_scenario_command(player, &primitive_yield())
        .expect("main2 to end step");
    resolve_entire_stack_two_player(e);
    e.apply_scenario_command(player, &primitive_yield())
        .expect("end step to cleanup or next upkeep");
    resolve_cleanup_discards_if_any(e);
}

#[test]
fn issue_552_lightning_serpent_enters_with_x_plus_one_plus_zero_counters_that_add_only_power() {
    let mut e = engine(552_001, &[], &[]);
    let serpent = cast_lightning_serpent(&mut e, 3);

    let object = &e.state.objects[&serpent];
    assert_eq!(object.counter_count(plus_power()), 3, "exactly X counters");
    assert_eq!(object.counters.len(), 1, "no other counter kind");
    assert_eq!(object.counter_annotation(), "3 +1/+0 counter(s)");
    // Printed 2/1 plus three +1/+0 counters.
    assert_eq!(
        (e.effective_power(serpent), e.effective_toughness(serpent)),
        (Some(5), Some(1))
    );

    // Haste: it attacks the turn it enters. A 1/1 blocker deals exactly 1 damage, which is lethal
    // only because the counters added no toughness. Trample assigns the other 4 to the player.
    let blocker = inject_permanent_on_battlefield(&mut e, 1, "prickly_boggart");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![serpent]))
        .expect("hasty Lightning Serpent attacks");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass declare attackers");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass declare attackers");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: serpent,
            blocker_id: blocker,
        }]),
    )
    .expect("block with a 1/1");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass declare blockers");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass declare blockers");
    assert!(
        e.apply_scenario_command(
            0,
            &assign_combat_damage_cmd_with_player(serpent, vec![(blocker, 1)], 5),
        )
        .is_err(),
        "the attacker has 5 power, not 6"
    );
    e.apply_scenario_command(
        0,
        &assign_combat_damage_cmd_with_player(serpent, vec![(blocker, 1)], 4),
    )
    .expect("assign lethal to the blocker and trample over the rest");

    assert_eq!(e.state.players[1].life, 16, "4 trample damage");
    assert_eq!(e.state.objects[&blocker].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&serpent].zone,
        Zone::Graveyard,
        "1 damage destroys a creature whose toughness is still 1"
    );
}

#[test]
fn issue_552_lightning_serpent_with_x_zero_has_no_counters_and_is_sacrificed_at_the_end_step() {
    let mut e = engine(552_002, &[], &[]);
    let serpent = cast_lightning_serpent(&mut e, 0);
    assert!(e.state.objects[&serpent].counters.is_empty());
    assert_eq!(e.state.objects[&serpent].counter_annotation(), "");
    assert_eq!(
        (e.effective_power(serpent), e.effective_toughness(serpent)),
        (Some(2), Some(1))
    );

    end_turn_with_end_step_triggers(&mut e, 0);
    assert_eq!(
        e.state.objects[&serpent].zone,
        Zone::Graveyard,
        "sacrificed at the beginning of the end step"
    );
}

#[test]
fn issue_552_wall_of_resistance_gets_a_plus_zero_plus_one_counter_only_after_damage() {
    let mut e = engine(552_003, &[], &[]);
    inject_card_into_hand(&mut e, 0, "wall_of_resistance");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "wall_of_resistance");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Wall of Resistance");
    resolve_entire_stack_two_player(&mut e);
    let wall = battlefield_object_for_card(&e, 0, "wall_of_resistance");

    // An undamaged wall gets nothing at the end step (CR 603.4 intervening-if).
    end_turn_with_end_step_triggers(&mut e, 0);
    assert!(e.state.objects[&wall].counters.is_empty());
    assert_eq!(
        (e.effective_power(wall), e.effective_toughness(wall)),
        (Some(0), Some(3))
    );

    // Opponent's turn: Shock the wall. It survives, and "each end step" includes this one.
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    inject_card_into_hand(&mut e, 1, "shock");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "shock");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(wall)))
        .expect("Shock the wall");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&wall].zone, Zone::Battlefield);

    end_turn_with_end_step_triggers(&mut e, 1);
    let object = &e.state.objects[&wall];
    assert_eq!(object.counter_count(plus_toughness()), 1);
    assert_eq!(object.counters.len(), 1);
    assert_eq!(object.counter_annotation(), "1 +0/+1 counter(s)");
    assert_eq!(
        (e.effective_power(wall), e.effective_toughness(wall)),
        (Some(0), Some(4)),
        "a +0/+1 counter changes only toughness"
    );
}

#[test]
fn issue_552_living_armor_puts_target_mana_value_plus_zero_plus_one_counters() {
    let mut e = engine(552_004, &[], &[]);
    let armor = inject_permanent_on_battlefield(&mut e, 0, "living_armor");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");

    e.apply_scenario_command(0, &activate_ability(armor, 0, target_object(bears)))
        .expect("tap and sacrifice Living Armor targeting an opponent's creature");
    assert_eq!(
        e.state.objects[&armor].zone,
        Zone::Graveyard,
        "sacrificed as a cost"
    );
    resolve_entire_stack_two_player(&mut e);

    let object = &e.state.objects[&bears];
    assert_eq!(object.counter_count(plus_toughness()), 2, "mana value 2");
    assert_eq!(object.counters.len(), 1);
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(2), Some(4))
    );
}

#[test]
fn issue_552_living_armor_on_a_zero_mana_value_creature_puts_no_counters() {
    let mut e = engine(552_005, &[], &[]);
    let armor = inject_permanent_on_battlefield(&mut e, 0, "living_armor");
    let thopter = inject_permanent_on_battlefield(&mut e, 0, "ornithopter");

    e.apply_scenario_command(0, &activate_ability(armor, 0, target_object(thopter)))
        .expect("activate Living Armor");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&thopter].counters.is_empty());
    assert_eq!(
        (e.effective_power(thopter), e.effective_toughness(thopter)),
        (Some(0), Some(2))
    );
}

/// CR 508.4: a creature that is attacking without having been declared never "attacked".
#[test]
fn issue_552_a_clockwork_creature_put_into_combat_attacking_keeps_its_counters() {
    let mut e = engine(552_006, &[], &[]);
    let bears = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let steed = inject_permanent_on_battlefield(&mut e, 0, "clockwork_steed");
    e.state
        .objects
        .get_mut(&steed)
        .expect("steed")
        .set_counter(plus_power(), 4);
    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![bears]))
        .expect("only the Bears are declared");
    let combat = e.state.combat.as_mut().expect("combat");
    let assignment = combat.attack_assignments[&bears];
    combat.attacking.push(steed);
    combat.attack_assignments.insert(steed, assignment);

    while e.state.turn_step != TurnStep::EndCombat {
        pass_priority_round(&mut e);
    }
    assert_eq!(e.state.players[1].life, 14, "both creatures dealt damage");
    assert!(e.state.stack.is_empty(), "the ability did not trigger");
    assert_eq!(e.state.objects[&steed].counter_count(plus_power()), 4);
}
