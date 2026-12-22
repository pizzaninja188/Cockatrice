//! Actual-card scenarios for the queue-v148 X-target damage family.
//!
//! Heat Ray, Death Grasp and Swallowing Plague print one announced X, one damage instruction and,
//! for the last two, a matching X life gain. Expectations are printed Oracle values. CR 107.3
//! (announced X, including X=0), 115.1a (declared target), 119.3 (life gain), 120.2b (the
//! resolving spell is the damage source), 608.2b (an illegal sole target fizzles the spell) and
//! 704.5g (lethal damage).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ruled_event::Ev, RuledEventBatch};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with(
            "mountain",
            &[
                "heat_ray",
                "death_grasp",
                "swallowing_plague",
                "grizzly_bears",
            ],
        ),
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

fn cast_x(
    e: &mut GameEngine,
    card: &str,
    mana: ManaGift,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
    x: u32,
) -> (u32, RuledEventBatch) {
    ensure_in_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    let batch = e
        .apply_scenario_command(0, &cast_spell_x(slot, targets, x))
        .unwrap_or_else(|error| panic!("cast {card} with X={x}: {error}"));
    let id = e.state.stack.last().expect("spell on stack").id;
    resolve_entire_stack_two_player(e);
    (id, batch)
}

fn graveyard_dump(e: &GameEngine, id: u32) -> Zone {
    e.state.objects[&id].zone
}

#[test]
fn q148_x_damage_canary_simplest_heat_ray_deals_the_chosen_x() {
    let mut e = engine(148_020_001);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let (ray, batch) = cast_x(
        &mut e,
        "heat_ray",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        target_object(bears),
        1,
    );

    let pushed = batch
        .events
        .iter()
        .find_map(|ev| match &ev.ev {
            Some(Ev::StackPushed(s)) => Some(s),
            _ => None,
        })
        .expect("Heat Ray stack push");
    assert_eq!(pushed.ability_annotation, "X = 1");
    assert_eq!(
        e.state.objects[&bears].damage, 1,
        "X=1 damage, so the 2/2 survives"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        0,
        "the {{R}} and one generic were paid"
    );
    assert_eq!(graveyard_dump(&e, ray), Zone::Graveyard);
}

#[test]
fn q148_x_damage_canary_hardest_death_grasp_hits_any_target_and_gains_x() {
    // A player is a legal "any target". X=4 deals 4 to the opponent and gains the caster 4
    // life, so the caster rises to 24 while the opponent drops to 16.
    let mut e = engine(148_020_002);
    let (_id, _batch) = cast_x(
        &mut e,
        "death_grasp",
        ManaGift {
            w: 1,
            b: 1,
            c: 4,
            ..Default::default()
        },
        target_player(1),
        4,
    );
    assert_eq!(
        e.state.players[1].life, 16,
        "X=4 damage to the chosen player"
    );
    assert_eq!(
        e.state.players[0].life, 24,
        "the controller gains X life even though the damage went elsewhere"
    );

    // A creature is also a legal any-target choice.
    let mut creature_case = engine(148_020_003);
    let bears = inject_creature_on_battlefield(&mut creature_case, 1, "grizzly_bears");
    let (_id, _batch) = cast_x(
        &mut creature_case,
        "death_grasp",
        ManaGift {
            w: 1,
            b: 1,
            c: 3,
            ..Default::default()
        },
        target_object(bears),
        3,
    );
    assert_eq!(
        creature_case.state.objects[&bears].zone,
        Zone::Graveyard,
        "X=3 is lethal to a 2/2"
    );
    assert_eq!(creature_case.state.players[0].life, 23);
}

#[test]
fn q148_x_damage_swallowing_plague_gains_x_when_the_creature_dies() {
    let mut e = engine(148_021_001);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let (plague, _batch) = cast_x(
        &mut e,
        "swallowing_plague",
        ManaGift {
            b: 2,
            c: 2,
            ..Default::default()
        },
        target_object(bears),
        2,
    );
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Graveyard,
        "CR 704.5g: two damage is lethal to a 2/2"
    );
    assert_eq!(
        e.state.players[0].life, 22,
        "the controller still gains X life"
    );
    assert_eq!(graveyard_dump(&e, plague), Zone::Graveyard);
}

#[test]
fn q148_x_damage_heat_ray_rejects_noncreature_targets() {
    let mut e = engine(148_021_002);
    ensure_in_hand(&mut e, 0, "heat_ray");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "heat_ray");
    let error = e
        .apply_scenario_command(0, &cast_spell_x(slot, target_player(1), 1))
        .expect_err("Heat Ray can only target a creature");
    assert!(
        matches!(error, tricerules_core::EngineError::Illegal(_)),
        "the rejection must be a target-filter error: {error:?}"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        1,
        "a rejected cast keeps its mana"
    );
    assert!(
        e.state.players[0]
            .hand
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "heat_ray"),
        "a rejected cast leaves the card in hand"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q148_x_damage_heat_ray_with_x_zero_deals_no_damage_but_resolves() {
    let mut e = engine(148_022_001);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let (ray, _batch) = cast_x(
        &mut e,
        "heat_ray",
        ManaGift {
            r: 1,
            ..Default::default()
        },
        target_object(bears),
        0,
    );
    assert_eq!(e.state.objects[&bears].damage, 0, "CR 107.3: X=0 deals 0");
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Battlefield,
        "zero damage leaves the 2/2 alive"
    );
    assert_eq!(graveyard_dump(&e, ray), Zone::Graveyard);
}

#[test]
fn q148_x_damage_heat_ray_fizzles_when_its_only_target_leaves() {
    let mut e = engine(148_022_002);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    ensure_in_hand(&mut e, 0, "heat_ray");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "heat_ray");
    e.apply_scenario_command(0, &cast_spell_x(slot, target_object(bears), 2))
        .expect("cast Heat Ray");
    let ray = e.state.stack.last().expect("Heat Ray on stack").id;
    assert_eq!(e.state.stack.len(), 1);

    // The target leaves before resolution; the spell's only target is illegal, so it fizzles.
    e.state.players[1].battlefield.retain(|oid| *oid != bears);
    e.state.players[1].graveyard.push(bears);
    e.state.objects.get_mut(&bears).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(bears).or_default() += 1;
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&bears].damage, 0,
        "the stale target object takes no damage"
    );
    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(
        graveyard_dump(&e, ray),
        Zone::Graveyard,
        "the fizzled spell still goes to the graveyard"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q148_x_damage_swallowing_plague_fizzles_without_gaining_life() {
    let mut e = engine(148_022_003);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    ensure_in_hand(&mut e, 0, "swallowing_plague");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "swallowing_plague");
    e.apply_scenario_command(0, &cast_spell_x(slot, target_object(bears), 2))
        .expect("cast Swallowing Plague");
    let plague = e.state.stack.last().expect("Swallowing Plague").id;
    e.state.players[1].battlefield.retain(|oid| *oid != bears);
    e.state.players[1].graveyard.push(bears);
    e.state.objects.get_mut(&bears).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(bears).or_default() += 1;
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.players[0].life, 20,
        "CR 608.2b: no instruction runs, including the separate X life gain"
    );
    assert_eq!(e.state.objects[&bears].damage, 0);
    assert_eq!(graveyard_dump(&e, plague), Zone::Graveyard);
}
