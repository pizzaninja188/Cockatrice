//! Actual-card scenarios for the queue-v99 threshold cohort: Nimble Mongoose, Seton's Scout,
//! Werebear and Nantuko Calmer.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 611.3a/613.4c: Threshold's P/T bonus is a live continuous effect in layer 7, so it turns on
//! and off as the controller's graveyard crosses seven cards, with no trigger. CR 207.2c: Threshold
//! is an ability word with no rules meaning. CR 702.18a: shroud prohibits targeting. CR 605.1a and
//! 605.3a-b: `{T}: Add {G}` is a targetless activated mana ability that resolves immediately.
//! CR 602.2b/601.2h: an activated ability's costs are paid during activation, so the sacrifice in
//! Nantuko Calmer's ability happens before the destroy effect resolves.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

/// Move one card from a player's library to their graveyard, which is the graveyard-count control.
fn move_library_to_graveyard(e: &mut GameEngine, player: usize) -> u32 {
    let oid = e.state.players[player]
        .library
        .pop_back()
        .expect("a library card to move");
    e.state.players[player].graveyard.push(oid);
    e.state.objects.get_mut(&oid).expect("object").zone = Zone::Graveyard;
    oid
}

/// Fill a graveyard to exactly `count` cards by moving cards out of that player's library.
fn fill_graveyard(e: &mut GameEngine, player: usize, count: usize) {
    let have = e.state.players[player].graveyard.len();
    for _ in have..count {
        move_library_to_graveyard(e, player);
    }
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", &[deck_card]),
        deck_with("mountain", &["grizzly_bears"]),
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

#[test]
fn q99_threshold_canary_nimble_mongoose_turns_on_at_seven_cards() {
    let mut e = engine(99_010_001, "nimble_mongoose");
    let source = move_ready_to_battlefield(&mut e, 0, "nimble_mongoose");
    // Nimble Mongoose is a printed 1/1 with threshold +2/+2.
    fill_graveyard(&mut e, 0, 6);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "threshold is off at six cards"
    );
    move_library_to_graveyard(&mut e, 0);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(3)),
        "the printed +2/+2 turns on at exactly seven"
    );
    // The bonus is live, not a one-shot trigger: it turns back off.
    e.state.players[0].graveyard.pop();
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "the bonus turns off again below seven"
    );
}

#[test]
fn q99_threshold_nimble_mongoose_shroud_blocks_an_opponents_targeted_removal() {
    let mut e = engine(99_010_002, "nimble_mongoose");
    let mongoose = move_ready_to_battlefield(&mut e, 0, "nimble_mongoose");
    // Shock is `{R}` for 2 damage to any target; shroud must make the mongoose an illegal choice.
    inject_card_into_hand(&mut e, 1, "shock");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    // Player 0 is the active player and holds priority, so player 1 must first receive it.
    // Without this, the cast would be refused for lack of priority rather than for shroud and the
    // assertion could not distinguish the two.
    e.apply_scenario_command(0, &pass())
        .expect("active player passes priority");
    let hand = hand_index_for_card(&e, 1, "shock");
    let hand_before = e.state.players[1].hand.len();
    let error = e
        .apply_scenario_command(1, &cast_spell(hand, target_object(mongoose)))
        .expect_err("a shrouded creature is not a legal Shock target (CR 702.18a)");
    assert!(
        matches!(error, tricerules_core::EngineError::Illegal(_)),
        "the shroud restriction, not another cause, rejects the removal: {error:?}"
    );
    assert_eq!(
        e.state.players[1].hand.len(),
        hand_before,
        "the rejected Shock stays in hand"
    );
    assert!(
        e.state.players[0].battlefield.contains(&mongoose),
        "the mongoose is still on the battlefield"
    );
}

#[test]
fn q99_threshold_setons_scout_keeps_reach_and_applies_its_printed_bonus() {
    let mut e = engine(99_010_003, "setons_scout");
    let source = move_ready_to_battlefield(&mut e, 0, "setons_scout");
    // Seton's Scout is a printed 2/1 with reach and threshold +2/+2.
    fill_graveyard(&mut e, 0, 7);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(3)),
        "the threshold bonus is +2/+2 on a 2/1"
    );
    // Reach is a separate printed keyword and is unaffected by the graveyard count.
    let definition = tricerules_cards::registry::global()
        .get("setons_scout")
        .expect("setons_scout");
    assert!(
        definition
            .primary_face()
            .keywords
            .contains(&tricerules_cards::Keyword::Reach),
        "the printed reach is a Keyword on the face"
    );
}

#[test]
fn q99_threshold_werebear_canary_hardest_taps_for_green_and_grows() {
    let mut e = engine(99_010_004, "werebear");
    let source = move_ready_to_battlefield(&mut e, 0, "werebear");
    // Werebear is a printed 1/1 with `{T}: Add {G}` and threshold +3/+3.
    fill_graveyard(&mut e, 0, 7);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(4)),
        "the threshold bonus is +3/+3 on a 1/1"
    );
    apply_ability(&mut e, 0, source, 0, vec![]).expect("activate the mana ability");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().green,
        1,
        "tapping for one green produces exactly one green mana"
    );
    assert!(
        e.state.objects.get(&source).expect("object").tapped,
        "the mana ability taps the creature as its cost"
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(4)),
        "tapping for mana does not disturb the threshold bonus"
    );
}

#[test]
fn q99_threshold_werebear_needs_seven_controller_cards_before_the_bonus_applies() {
    let mut e = engine(99_010_005, "werebear");
    let source = move_ready_to_battlefield(&mut e, 0, "werebear");
    fill_graveyard(&mut e, 0, 6);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "six cards is below threshold"
    );
    // An opponent's full graveyard must not substitute for the controller's.
    fill_graveyard(&mut e, 1, 12);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(1), Some(1)),
        "only the controller's graveyard counts"
    );
    move_library_to_graveyard(&mut e, 0);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(4)),
        "the seventh card in the controller's graveyard turns it on"
    );
}

#[test]
fn q99_threshold_nantuko_calmer_sacrifices_then_destroys_an_enchantment() {
    let mut e = engine(99_010_006, "nantuko_calmer");
    let calmer = move_ready_to_battlefield(&mut e, 0, "nantuko_calmer");
    // An opponent's enchantment is the only legal target; the ability can only hit enchantments.
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "abundance");
    let creature = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    fill_graveyard(&mut e, 0, 7);
    assert_eq!(
        (e.effective_power(calmer), e.effective_toughness(calmer)),
        (Some(3), Some(4)),
        "Nantuko Calmer is a printed 2/3 with threshold +1/+1"
    );
    // {G}, {T}, Sacrifice this creature: Destroy target enchantment.
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, calmer, 0, target_object(enchantment))
        .expect("activate the sacrifice ability");
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&calmer),
        "the creature was sacrificed as a cost (CR 602.2b)"
    );
    assert!(
        e.state.players[1].graveyard.contains(&enchantment),
        "the targeted enchantment was destroyed"
    );
    assert!(
        e.state.players[1].battlefield.contains(&creature),
        "a non-enchantment creature is not a legal target and survives"
    );
}

#[test]
fn q99_threshold_nantuko_calmer_cannot_target_a_nonenchantment() {
    let mut e = engine(99_010_007, "nantuko_calmer");
    let calmer = move_ready_to_battlefield(&mut e, 0, "nantuko_calmer");
    let creature = move_ready_to_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    assert!(
        apply_ability(&mut e, 0, calmer, 0, target_object(creature)).is_err(),
        "the ability targets an enchantment, not a creature"
    );
    assert!(
        e.state.players[0].battlefield.contains(&calmer),
        "a rejected activation leaves the source untapped and unsacrificed"
    );
}

#[test]
fn q99_threshold_nantuko_calmer_cost_stays_paid_when_the_target_leaves() {
    // CR 602.2b/608.2b: the sacrifice is a cost, paid at activation, so it is not refunded when the
    // only target becomes illegal before the ability resolves.
    let mut e = engine(99_010_008, "nantuko_calmer");
    let calmer = move_ready_to_battlefield(&mut e, 0, "nantuko_calmer");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "abundance");
    // A second permanent that the destroy must NOT touch, so the "no spillover" claim has a witness.
    let bystander = inject_permanent_on_battlefield(&mut e, 1, "abundance");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, calmer, 0, target_object(enchantment))
        .expect("activate the sacrifice ability");
    // The cost is already paid while the ability is on the stack.
    assert!(
        e.state.players[0].graveyard.contains(&calmer),
        "the sacrifice is paid at activation, before resolution"
    );
    // The target leaves before the ability resolves.
    move_permanent_to_graveyard(&mut e, 1, enchantment);
    pass_both_players(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&calmer),
        "the cost is not refunded when the target is gone"
    );
    assert_eq!(
        e.state.objects.get(&enchantment).expect("object").zone,
        Zone::Graveyard,
        "the target stayed where it moved and took no second move"
    );
    // CR 608.2b makes the whole ability do nothing, not just skip the destroy. The bystander is
    // the witness that no partial resolution ran: a mutant that still executed the destroy after
    // losing its target would remove this second enchantment.
    assert!(
        e.state.players[1].battlefield.contains(&bystander),
        "the fizzled ability does not partially resolve onto a second enchantment"
    );
    assert_eq!(
        e.state.objects.get(&bystander).expect("bystander").zone,
        Zone::Battlefield,
        "the bystander never left the battlefield"
    );
    assert!(
        e.state.stack.is_empty(),
        "the fizzled ability left the stack"
    );
}
