//! Issue #482: "each opponent and each creature they control" and "each creature and each
//! player" are one damage event (CR 120.2b, 120.4), so a lifelink source gains life once for
//! the whole event (CR 120.3f, 702.15b) and a "whenever you gain life" observer triggers once
//! (CR 603.2c; Bloodbond Vampire 2015-08-25 ruling). Expected values are printed Oracle numbers.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::{AttachmentRecipient, Zone};

fn engine(seed: u64, players: i32) -> GameEngine {
    let ids = (0..players).collect::<Vec<_>>();
    let decks = Some(vec![deck_with("forest", &[]); ids.len()]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &ids,
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn resolve_stack(e: &mut GameEngine) {
    loop {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        pass_priority_round(e);
    }
}

fn cast(e: &mut GameEngine, card: &str, mana: ManaGift) {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            pool.white,
            pool.blue,
            pool.black,
            pool.red,
            pool.green,
            pool.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "{card}: exact printed cost"
    );
    resolve_stack(e);
}

fn printed_creature(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    put_creature_on_battlefield(e, player, card)
}

fn planeswalker(e: &mut GameEngine, player: usize, loyalty: u32) -> u32 {
    let walker = inject_permanent_on_battlefield(e, player, "ajani_steadfast");
    e.state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(CounterKind::Loyalty, loyalty);
    walker
}

fn activate(e: &mut GameEngine, source: u32) {
    give_mana(
        e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    apply_ability(e, 0, source, 0, vec![]).expect("{B} activation");
    resolve_stack(e);
}

#[test]
fn tectonic_hazard_damages_each_opponent_and_only_their_creatures() {
    let mut e = engine(482_001, 3);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let fragile = inject_creature_with_stats(&mut e, 1, "savannah_lions", 2, 1);
    let second = inject_creature_with_stats(&mut e, 2, "grizzly_bears", 2, 2);
    cast(
        &mut e,
        "tectonic_hazard",
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    assert_eq!(e.state.objects[&own].damage, 0, "the caster's creature");
    assert_eq!(
        e.state.objects[&first].damage, 1,
        "first opponent's creature"
    );
    assert_eq!(
        e.state.objects[&second].damage, 1,
        "second opponent's creature"
    );
    assert_eq!(
        e.state.objects[&fragile].zone,
        Zone::Graveyard,
        "lethal damage"
    );
    let lives = e.state.players.iter().map(|p| p.life).collect::<Vec<_>>();
    assert_eq!(lives, [20, 19, 19], "each opponent, not the caster");
}

#[test]
fn end_the_festivities_also_damages_opponent_planeswalkers() {
    let mut e = engine(482_002, 2);
    let own_creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let own_walker = planeswalker(&mut e, 0, 4);
    let their_creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let their_walker = planeswalker(&mut e, 1, 4);
    cast(
        &mut e,
        "end_the_festivities",
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    assert_eq!(e.state.objects[&own_creature].damage, 0);
    assert_eq!(
        e.state.objects[&own_walker].counter_count(CounterKind::Loyalty),
        4
    );
    assert_eq!(e.state.objects[&their_creature].damage, 1);
    assert_eq!(
        e.state.objects[&their_walker].counter_count(CounterKind::Loyalty),
        3,
        "damage to a planeswalker removes loyalty (CR 120.3c)"
    );
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 19));
}

#[test]
fn goblin_chainwhirler_enters_and_damages_each_opponent_and_their_permanents() {
    let mut e = engine(482_003, 3);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let walker = planeswalker(&mut e, 2, 2);
    cast(
        &mut e,
        "goblin_chainwhirler",
        ManaGift {
            r: 3,
            ..Default::default()
        },
    );
    let whirler = battlefield_object_for_card(&e, 0, "goblin_chainwhirler");
    assert_eq!(
        e.state.objects[&whirler].damage, 0,
        "its controller's creature"
    );
    assert_eq!(e.state.objects[&own].damage, 0);
    assert_eq!(e.state.objects[&theirs].damage, 1);
    assert_eq!(
        e.state.objects[&walker].counter_count(CounterKind::Loyalty),
        1
    );
    let lives = e.state.players.iter().map(|p| p.life).collect::<Vec<_>>();
    assert_eq!(lives, [20, 19, 19]);
}

#[test]
fn khan_enters_and_damages_each_opponent_and_each_creature_they_control() {
    let mut e = engine(482_004, 2);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let theirs = inject_creature_with_stats(&mut e, 1, "savannah_lions", 2, 1);
    cast(
        &mut e,
        "khan,_despot_by_design",
        ManaGift {
            r: 1,
            c: 4,
            ..Default::default()
        },
    );
    let khan = battlefield_object_for_card(&e, 0, "khan,_despot_by_design");
    assert_eq!(e.state.objects[&khan].damage, 0);
    assert_eq!(e.state.objects[&own].damage, 0);
    assert_eq!(e.state.objects[&theirs].zone, Zone::Graveyard);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 19));
}

#[test]
fn inferno_deals_six_to_each_creature_and_each_player() {
    let mut e = engine(482_005, 2);
    let survivor = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 7, 7);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    cast(
        &mut e,
        "inferno",
        ManaGift {
            r: 2,
            c: 5,
            ..Default::default()
        },
    );
    assert_eq!(e.state.objects[&survivor].damage, 6);
    assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (14, 14));
}

#[test]
fn magma_giant_enters_and_damages_itself_each_other_creature_and_each_player() {
    let mut e = engine(482_006, 2);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast(
        &mut e,
        "magma_giant",
        ManaGift {
            r: 2,
            c: 5,
            ..Default::default()
        },
    );
    let giant = battlefield_object_for_card(&e, 0, "magma_giant");
    assert_eq!(
        e.state.objects[&giant].damage, 2,
        "the Giant is a creature too"
    );
    assert_eq!(e.state.objects[&theirs].zone, Zone::Graveyard);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (18, 18));
}

#[test]
fn thrashing_wumpus_damages_itself_each_creature_and_each_player_per_activation() {
    let mut e = engine(482_007, 2);
    let wumpus = printed_creature(&mut e, 0, "thrashing_wumpus");
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    activate(&mut e, wumpus);
    assert_eq!(e.state.objects[&wumpus].damage, 1);
    assert_eq!(e.state.objects[&theirs].damage, 1);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (19, 19));
    activate(&mut e, wumpus);
    activate(&mut e, wumpus);
    assert_eq!(
        e.state.objects[&wumpus].zone,
        Zone::Graveyard,
        "three activations are lethal to the 3/3 Wumpus"
    );
    assert_eq!(e.state.objects[&theirs].damage, 3);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (17, 17));
}

#[test]
fn lifelink_pestilence_demon_gains_life_once_for_the_whole_damage_event() {
    let mut e = engine(482_008, 2);
    let demon = printed_creature(&mut e, 0, "pestilence_demon");
    inject_card_into_hand(&mut e, 0, "lifelink");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "lifelink");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(demon)))
        .expect("enchant the Demon with Lifelink");
    resolve_stack(&mut e);
    let aura = battlefield_object_for_card(&e, 0, "lifelink");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(demon))
    );
    let vampire = printed_creature(&mut e, 0, "bloodbond_vampire");
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    activate(&mut e, demon);
    // Five recipients (Demon, Vampire, Bears, both players) are dealt 1 damage each in one
    // event: the Demon's controller loses 1 and gains 5 as a single life-gain event.
    for creature in [demon, vampire, theirs] {
        assert_eq!(e.state.objects[&creature].damage, 1, "object {creature}");
    }
    assert_eq!(e.state.players[0].life, 24, "20 - 1 + 5 lifelink");
    assert_eq!(e.state.players[1].life, 19);
    assert_eq!(
        e.state.objects[&vampire].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "one life-gain event triggers Bloodbond Vampire once"
    );
}

#[test]
fn lifelink_rockcaster_platoon_gains_life_once_for_flyers_and_players() {
    let mut e = engine(482_009, 2);
    let platoon = printed_creature(&mut e, 0, "rockcaster_platoon");
    inject_card_into_hand(&mut e, 0, "lifelink");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "lifelink");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(platoon)))
        .expect("enchant the Platoon with Lifelink");
    resolve_stack(&mut e);
    let vampire = printed_creature(&mut e, 0, "bloodbond_vampire");
    let flyer = printed_creature(&mut e, 1, "serra_angel");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 4,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, platoon, 0, vec![]).expect("{4}{G} activation");
    resolve_stack(&mut e);
    // Three recipients (the flyer and both players) are dealt 2 damage each in one event.
    assert_eq!(e.state.objects[&flyer].damage, 2);
    assert_eq!(e.state.objects[&platoon].damage, 0, "no flying");
    assert_eq!(e.state.objects[&vampire].damage, 0, "no flying");
    assert_eq!(e.state.players[0].life, 24, "20 - 2 + 6 lifelink");
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(
        e.state.objects[&vampire].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "one life-gain event triggers Bloodbond Vampire once"
    );
}
