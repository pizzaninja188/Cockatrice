//! Issue #384: Terror Tide through the authoritative command path.
//!
//! X is the number of permanent cards in the caster's graveyard (CR 404.2 public card data),
//! checked only once as the spell resolves (CR 608.2h; Scryfall ruling 2023-11-10). The
//! affected set is fixed at resolution (CR 611.2c), the modification is layer 7c (CR 613.4c),
//! and it ends at cleanup (CR 514.2).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("swamp", &[]), deck_with("mountain", &[])]);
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

/// Three permanent cards (creature, land, artifact) plus an instant, which is not a permanent card.
fn fill_caster_graveyard(e: &mut GameEngine) {
    inject_graveyard_card(e, 0, "grizzly_bears");
    inject_graveyard_card(e, 0, "forest");
    inject_graveyard_card(e, 0, "ornithopter");
    inject_graveyard_card(e, 0, "unsummon");
}

fn cast_terror_tide(e: &mut GameEngine) -> u32 {
    give_mana(
        e,
        0,
        ManaGift {
            b: 2,
            c: 2,
            ..Default::default()
        },
    );
    let spell = inject_card_into_hand(e, 0, "terror_tide");
    let hand_slot = hand_index_for_card(e, 0, "terror_tide");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .unwrap_or_else(|error| panic!("cast Terror Tide: {error:?}"));
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (pool.black, pool.colorless),
        (0, 0),
        "Terror Tide costs exactly {{2}}{{B}}{{B}}"
    );
    spell
}

#[test]
fn issue_384_terror_tide_shrinks_every_creature_by_permanent_cards_in_graveyard() {
    let mut e = engine(384_010);
    let mine = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 5, 5);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    fill_caster_graveyard(&mut e);

    let spell = cast_terror_tide(&mut e);
    resolve_entire_stack_two_player(&mut e);

    for creature in [mine, theirs] {
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(2), Some(2)),
            "X = 3: the instant card is not a permanent card"
        );
    }
    assert_eq!(
        e.state.objects[&small].zone,
        Zone::Graveyard,
        "3/3 dies at -3/-3"
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
}

#[test]
fn issue_384_terror_tide_reads_x_as_it_resolves() {
    let mut e = engine(384_020);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 6, 6);
    inject_graveyard_card(&mut e, 0, "grizzly_bears");

    cast_terror_tide(&mut e);
    // Two more permanent cards arrive while Terror Tide is on the stack.
    inject_graveyard_card(&mut e, 0, "forest");
    inject_graveyard_card(&mut e, 0, "ornithopter");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(3), Some(3)),
        "X counts the graveyard at resolution, not at cast"
    );

    // X is not rechecked after resolution.
    inject_graveyard_card(&mut e, 0, "swamp");
    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(3), Some(3))
    );
}

#[test]
fn issue_384_terror_tide_ignores_the_opponents_graveyard() {
    let mut e = engine(384_030);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    inject_graveyard_card(&mut e, 0, "forest");
    inject_graveyard_card(&mut e, 1, "grizzly_bears");
    inject_graveyard_card(&mut e, 1, "ornithopter");

    cast_terror_tide(&mut e);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(3), Some(3)),
        "only the caster's graveyard counts"
    );
}

#[test]
fn issue_384_terror_tide_with_no_permanent_cards_changes_nothing() {
    let mut e = engine(384_040);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_graveyard_card(&mut e, 0, "unsummon");

    cast_terror_tide(&mut e);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(2), Some(2))
    );
}

#[test]
fn issue_384_terror_tide_spares_late_creatures_and_expires_at_cleanup() {
    let mut e = engine(384_050);
    let theirs = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    fill_caster_graveyard(&mut e);

    cast_terror_tide(&mut e);
    resolve_entire_stack_two_player(&mut e);
    let late = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(2), Some(2)),
        "CR 611.2c: a creature entering after resolution is unaffected"
    );
    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(2), Some(2))
    );

    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(theirs), e.effective_toughness(theirs)),
        (Some(5), Some(5)),
        "CR 514.2 ends the effect at cleanup"
    );
}
