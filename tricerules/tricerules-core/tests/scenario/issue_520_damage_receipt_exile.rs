//! Issue #520: "If a creature dealt damage this way would die this turn, exile it instead."
//!
//! The replacement (CR 614.1a) reads the exact permanents a damage instruction actually dealt
//! damage to (CR 120.3), never its target. A player, a planeswalker and a fully prevented
//! creature therefore gain nothing, while a partly prevented creature, a regenerated creature and
//! every creature a sweep damages stay watched until the turn ends.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::state::ActiveDeathReplacement;
use tricerules_core::Zone;

const BEARS: &str = "grizzly_bears";
const WALKER: &str = "jace_beleren";

/// (card id, damage dealt, exact mana cost as a gift).
fn any_target_cards() -> [(&'static str, u32, ManaGift); 4] {
    [
        (
            "annihilating_fire",
            3,
            ManaGift {
                r: 2,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "incendiary_flow",
            3,
            ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            "pillar_of_flame",
            2,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        ),
        (
            "yamabushis_flame",
            3,
            ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
        ),
    ]
}

fn mana_for(card: &str) -> ManaGift {
    match card {
        "anger_of_the_gods" => ManaGift {
            r: 2,
            c: 1,
            ..Default::default()
        },
        "yamabushis_storm" | "underworld_fires" => ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        _ => {
            any_target_cards()
                .into_iter()
                .find(|(id, _, _)| *id == card)
                .expect("known card")
                .2
        }
    }
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("mountain", &[]), deck_with("forest", &[])]);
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

fn cast(e: &mut GameEngine, card: &str, targets: Vec<TargetRef>) -> u32 {
    let spell = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana_for(card));
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error}"));
    spell
}

fn cast_and_resolve(e: &mut GameEngine, card: &str, targets: Vec<TargetRef>) -> u32 {
    let spell = cast(e, card, targets);
    resolve_entire_stack_two_player(e);
    spell
}

fn watched(e: &GameEngine, object_id: u32) -> bool {
    let zone_change_generation = e
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    e.state
        .death_replacement_effects
        .contains(&ActiveDeathReplacement {
            object_id,
            zone_change_generation,
        })
}

/// Mark lethal damage and let state-based actions run (CR 704.5g).
fn kill_with_damage(e: &mut GameEngine, object_id: u32, damage: u32) {
    e.state.objects.get_mut(&object_id).unwrap().damage = damage;
    pass_both_players(e);
}

#[test]
fn any_target_burn_exiles_the_creature_it_kills() {
    for (case, (card, amount, _)) in any_target_cards().into_iter().enumerate() {
        let mut e = engine(520_100 + case as u64);
        let creature = inject_creature_with_stats(&mut e, 1, BEARS, 2, amount);
        let spell = cast_and_resolve(&mut e, card, target_object(creature));

        assert_eq!(e.state.objects[&creature].zone, Zone::Exile, "{card}");
        assert_eq!(e.state.turn_history.current.creatures_died, 0, "{card}");
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{card}");
    }
}

#[test]
fn a_player_target_loses_life_and_gains_no_replacement() {
    for (case, (card, amount, _)) in any_target_cards().into_iter().enumerate() {
        let mut e = engine(520_200 + case as u64);
        let bystander = inject_creature_with_stats(&mut e, 1, BEARS, 2, 2);
        let life = e.state.players[1].life;
        let opponent = e.state.players[1].id;
        cast_and_resolve(&mut e, card, target_player(opponent));

        assert_eq!(e.state.players[1].life, life - amount as i32, "{card}");
        assert!(e.state.death_replacement_effects.is_empty(), "{card}");
        kill_with_damage(&mut e, bystander, 2);
        assert_eq!(e.state.objects[&bystander].zone, Zone::Graveyard, "{card}");
    }
}

#[test]
fn a_surviving_creature_is_exiled_when_it_dies_later_that_turn() {
    let mut e = engine(520_300);
    let creature = inject_creature_with_stats(&mut e, 1, BEARS, 3, 5);
    cast_and_resolve(&mut e, "incendiary_flow", target_object(creature));
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&creature].damage, 3);
    assert!(watched(&e, creature));

    kill_with_damage(&mut e, creature, 5);
    assert_eq!(e.state.objects[&creature].zone, Zone::Exile);
    assert_eq!(e.state.turn_history.current.creatures_died, 0);
}

/// Pillar of Flame ruling (2017-11-17): a target dealt no damage is not exiled if it dies.
/// This is the difference from Lava Coil's target-bound replacement.
#[test]
fn fully_prevented_damage_creates_no_replacement() {
    let mut e = engine(520_400);
    let creature = inject_creature_with_stats(&mut e, 1, BEARS, 2, 2);
    e.state.add_damage_prevention_shield(creature, 2);
    cast_and_resolve(&mut e, "pillar_of_flame", target_object(creature));
    assert_eq!(e.state.objects[&creature].damage, 0);
    assert!(e.state.death_replacement_effects.is_empty());

    kill_with_damage(&mut e, creature, 2);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
    assert_eq!(e.state.turn_history.current.creatures_died, 1);
}

#[test]
fn partly_prevented_damage_still_watches_the_creature() {
    let mut e = engine(520_401);
    let creature = inject_creature_with_stats(&mut e, 1, BEARS, 2, 2);
    e.state.add_damage_prevention_shield(creature, 1);
    cast_and_resolve(&mut e, "pillar_of_flame", target_object(creature));
    assert_eq!(e.state.objects[&creature].damage, 1);
    assert!(watched(&e, creature));

    kill_with_damage(&mut e, creature, 2);
    assert_eq!(e.state.objects[&creature].zone, Zone::Exile);
}

/// A CR 616 prevention-order choice parks the damage batch inside the Program. The receipt is
/// recorded when the batch completes, so the next instruction still sees the damaged creature.
#[test]
fn a_parked_prevention_choice_resumes_with_the_damage_receipt() {
    let mut e = engine(520_500);
    let creature = inject_creature_with_stats(&mut e, 1, BEARS, 2, 2);
    e.state.add_damage_prevention_shield(creature, 1);
    e.state.add_damage_prevention_shield(creature, 1);
    cast(&mut e, "annihilating_fire", target_object(creature));
    e.apply_scenario_command(0, &pass()).expect("first pass");
    e.apply_scenario_command(1, &pass())
        .expect("resolve until the prevention choice");
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("two prevention shields need a CR 616 order");
    let first = pending.presentation.candidates[0];
    let decider = pending.deciding_player;
    assert!(e.state.death_replacement_effects.is_empty());

    e.apply_scenario_command(decider, &submit_resolution_choice(vec![first]))
        .expect("order the shields");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&creature].damage, 1);
    assert!(watched(&e, creature));

    kill_with_damage(&mut e, creature, 2);
    assert_eq!(e.state.objects[&creature].zone, Zone::Exile);
}

#[test]
fn a_parked_choice_that_prevents_everything_publishes_an_empty_receipt() {
    let mut e = engine(520_501);
    let creature = inject_creature_with_stats(&mut e, 1, BEARS, 2, 2);
    e.state.add_damage_prevention_shield(creature, 2);
    e.state.add_damage_prevention_shield(creature, 1);
    cast(&mut e, "annihilating_fire", target_object(creature));
    e.apply_scenario_command(0, &pass()).expect("first pass");
    e.apply_scenario_command(1, &pass())
        .expect("resolve until the prevention choice");
    let pending = e.state.pending_resolution.as_ref().expect("CR 616 order");
    let first = pending.presentation.candidates[0];
    let decider = pending.deciding_player;
    e.apply_scenario_command(decider, &submit_resolution_choice(vec![first]))
        .expect("order the shields");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&creature].damage, 0);
    assert!(e.state.death_replacement_effects.is_empty());
}

/// "A creature dealt damage this way": a noncreature planeswalker is not watched.
#[test]
fn a_planeswalker_dealt_damage_is_not_exiled() {
    let mut e = engine(520_600);
    let walker = inject_permanent_on_battlefield(&mut e, 1, WALKER);
    e.state
        .objects
        .get_mut(&walker)
        .unwrap()
        .set_counter(CounterKind::Loyalty, 3);
    cast_and_resolve(&mut e, "yamabushis_flame", target_object(walker));

    assert!(e.state.death_replacement_effects.is_empty());
    assert_eq!(e.state.objects[&walker].zone, Zone::Graveyard);
}

/// Annihilating Fire ruling (2012-10-01): the creature can still regenerate.
#[test]
fn regeneration_applies_and_a_later_death_is_still_exiled() {
    let mut e = engine(520_700);
    let troll = inject_creature_with_stats(&mut e, 1, "cudgel_troll", 4, 3);
    e.state
        .objects
        .get_mut(&troll)
        .unwrap()
        .regeneration_shields = 1;
    cast_and_resolve(&mut e, "annihilating_fire", target_object(troll));

    let object = &e.state.objects[&troll];
    assert_eq!(object.zone, Zone::Battlefield);
    assert_eq!(object.damage, 0);
    assert_eq!(object.regeneration_shields, 0);
    assert!(watched(&e, troll));

    kill_with_damage(&mut e, troll, 3);
    assert_eq!(e.state.objects[&troll].zone, Zone::Exile);
}

/// CR 608.2b: a target that left the battlefield is illegal, the spell does nothing, and the
/// returned card is a new object with no replacement.
#[test]
fn a_stale_target_gains_no_replacement() {
    let decks = Some(vec![
        deck_with(
            "mountain",
            &["annihilating_fire", "unsummon", "grizzly_bears"],
        ),
        deck_with("forest", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        520_800,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    let creature = relocate_to_battlefield(&mut e, 0, BEARS, false);
    let fire = cast(&mut e, "annihilating_fire", target_object(creature));

    ensure_in_hand(&mut e, 0, "unsummon");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "unsummon");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(creature)))
        .expect("Unsummon in response");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&creature].zone, Zone::Hand);
    assert_eq!(e.state.objects[&fire].zone, Zone::Graveyard);
    assert!(e.state.death_replacement_effects.is_empty());
}

#[test]
fn anger_of_the_gods_exiles_every_creature_it_damages() {
    let mut e = engine(520_900);
    let ours = inject_creature_with_stats(&mut e, 0, BEARS, 2, 2);
    let theirs = inject_creature_with_stats(&mut e, 1, BEARS, 2, 2);
    let survivor = inject_creature_with_stats(&mut e, 1, BEARS, 4, 5);
    let shielded = inject_creature_with_stats(&mut e, 1, BEARS, 4, 5);
    e.state.add_damage_prevention_shield(shielded, 3);
    cast_and_resolve(&mut e, "anger_of_the_gods", vec![]);

    assert_eq!(e.state.objects[&ours].zone, Zone::Exile);
    assert_eq!(e.state.objects[&theirs].zone, Zone::Exile);
    assert_eq!(e.state.turn_history.current.creatures_died, 0);
    assert_eq!(e.state.objects[&survivor].damage, 3);
    assert!(watched(&e, survivor));
    assert_eq!(e.state.objects[&shielded].damage, 0);
    assert!(!watched(&e, shielded));

    e.state.objects.get_mut(&survivor).unwrap().damage = 5;
    kill_with_damage(&mut e, shielded, 5);
    assert_eq!(e.state.objects[&survivor].zone, Zone::Exile);
    assert_eq!(e.state.objects[&shielded].zone, Zone::Graveyard);
    assert_eq!(e.state.turn_history.current.creatures_died, 1);
}

#[test]
fn yamabushis_storm_watches_creatures_dealt_one_damage() {
    let mut e = engine(520_901);
    let small = inject_creature_with_stats(&mut e, 1, BEARS, 1, 1);
    let large = inject_creature_with_stats(&mut e, 1, BEARS, 3, 3);
    cast_and_resolve(&mut e, "yamabushis_storm", vec![]);

    assert_eq!(e.state.objects[&small].zone, Zone::Exile);
    assert_eq!(e.state.objects[&large].damage, 1);
    assert!(watched(&e, large));
}

/// "A permanent dealt damage this way": planeswalkers are watched as well as creatures.
#[test]
fn underworld_fires_exiles_damaged_planeswalkers_and_creatures() {
    let mut e = engine(520_902);
    let creature = inject_creature_with_stats(&mut e, 1, BEARS, 1, 1);
    let walker = inject_permanent_on_battlefield(&mut e, 1, WALKER);
    e.state
        .objects
        .get_mut(&walker)
        .unwrap()
        .set_counter(CounterKind::Loyalty, 1);
    let sturdy_walker = inject_permanent_on_battlefield(&mut e, 0, WALKER);
    e.state
        .objects
        .get_mut(&sturdy_walker)
        .unwrap()
        .set_counter(CounterKind::Loyalty, 4);
    cast_and_resolve(&mut e, "underworld_fires", vec![]);

    assert_eq!(e.state.objects[&creature].zone, Zone::Exile);
    assert_eq!(e.state.objects[&walker].zone, Zone::Exile);
    assert_eq!(
        e.state.objects[&sturdy_walker].counter_count(CounterKind::Loyalty),
        3
    );
    assert!(watched(&e, sturdy_walker));
}
