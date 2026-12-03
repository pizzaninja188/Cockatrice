//! Issue #546: Carrion Grub through the authoritative command path.
//!
//! "This creature gets +X/+0, where X is the greatest power among creature cards in your
//! graveyard. When this creature enters, mill four cards." X reads each creature card's derived
//! power in the graveyard, so a characteristic-defining power counts (CR 604.3), and is
//! reevaluated continuously as a layer-7c modifier (CR 611.3a, 613.4c). Rulings 2020-06-23: the
//! bonus applies only on the battlefield, so Carrion Grub's own power is 0 elsewhere.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("swamp", &[]), deck_with("forest", &[])]);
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

fn stats(e: &GameEngine, oid: u32) -> (Option<u32>, Option<u32>) {
    (e.effective_power(oid), e.effective_toughness(oid))
}

/// Move a graveyard card to exile directly, without game events.
fn exile_from_graveyard(e: &mut GameEngine, player: usize, oid: u32) {
    e.state.players[player]
        .graveyard
        .retain(|candidate| *candidate != oid);
    e.state.players[player].exile.push(oid);
    e.state.objects.get_mut(&oid).expect("object").zone = Zone::Exile;
}

/// Cast Carrion Grub from hand and resolve it, leaving its enters trigger on the stack.
fn cast_grub(e: &mut GameEngine) -> u32 {
    give_mana(
        e,
        0,
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
    );
    let grub = inject_card_into_hand(e, 0, "carrion_grub");
    let hand_slot = hand_index_for_card(e, 0, "carrion_grub");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast Carrion Grub: {error:?}"));
    pass_both_players(e);
    assert_eq!(e.state.objects[&grub].zone, Zone::Battlefield);
    grub
}

/// Cast Carrion Grub and resolve its enters trigger; the swamp library mills only lands.
fn cast_grub_and_mill(e: &mut GameEngine) -> u32 {
    let grub = cast_grub(e);
    pass_both_players(e);
    grub
}

#[test]
fn issue_546_carrion_grub_enters_mills_four_and_gets_the_greatest_creature_power() {
    let mut e = engine(546_010);
    let milled: Vec<u32> = [
        "forest",
        "grizzly_bears",
        "colossal_dreadmaw",
        "lightning_bolt",
    ]
    .iter()
    .map(|card| inject_library_card(&mut e, 0, card))
    .collect();
    let library = &mut e.state.players[0].library;
    library.retain(|oid| !milled.contains(oid));
    for &oid in milled.iter().rev() {
        library.push_front(oid);
    }

    let grub = cast_grub(&mut e);
    assert_eq!(
        stats(&e, grub),
        (Some(0), Some(5)),
        "no creature card is in the graveyard before the enters trigger resolves"
    );

    pass_both_players(&mut e);
    for oid in &milled {
        assert_eq!(e.state.objects[oid].zone, Zone::Graveyard, "mill four");
    }
    assert_eq!(
        stats(&e, grub),
        (Some(6), Some(5)),
        "X is the milled Colossal Dreadmaw's power; the land and the instant add nothing"
    );
}

#[test]
fn issue_546_carrion_grub_reads_a_cda_creature_in_the_graveyard_and_ignores_the_opponents_graveyard(
) {
    let mut e = engine(546_020);
    inject_graveyard_card(&mut e, 0, "grizzly_bears");
    inject_graveyard_card(&mut e, 0, "psychosis_crawler");
    inject_graveyard_card(&mut e, 1, "colossal_dreadmaw");
    let grub = cast_grub_and_mill(&mut e);

    // Psychosis Crawler's CDA counts its owner's hand in the graveyard too (CR 109.5, 604.3).
    let hand: Vec<u32> = e.state.players[0].hand.drain(..).collect();
    for oid in hand {
        e.state.objects.remove(&oid);
    }
    assert_eq!(
        stats(&e, grub),
        (Some(2), Some(5)),
        "with an empty hand the Crawler is 0/0 in the graveyard, so the Bears' 2 is greatest"
    );
    for _ in 0..4 {
        inject_card_into_hand(&mut e, 0, "swamp");
    }
    assert_eq!(
        stats(&e, grub),
        (Some(4), Some(5)),
        "four cards in hand make the graveyard Crawler 4/4, and X follows it"
    );
}

#[test]
fn issue_546_carrion_grub_power_follows_the_graveyard_and_is_zero_outside_the_battlefield() {
    let mut e = engine(546_030);
    inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let dreadmaw = inject_graveyard_card(&mut e, 0, "colossal_dreadmaw");
    let resting_grub = inject_graveyard_card(&mut e, 0, "carrion_grub");
    let grub = cast_grub_and_mill(&mut e);
    assert_eq!(stats(&e, grub), (Some(6), Some(5)));
    assert_eq!(
        stats(&e, resting_grub),
        (Some(0), Some(5)),
        "the bonus applies only on the battlefield; in the graveyard its power is 0"
    );

    exile_from_graveyard(&mut e, 0, dreadmaw);
    assert_eq!(
        stats(&e, grub),
        (Some(2), Some(5)),
        "X is reevaluated once the Dreadmaw leaves the graveyard"
    );
}
