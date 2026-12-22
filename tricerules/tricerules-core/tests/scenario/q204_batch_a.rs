//! Actual-card scenarios for the queue-v204 three-family batch.
//!
//! * `q204-01-aura-return-restrictions`: Cessation; Sluggishness; Undying Rage.
//! * `q204-02-self-activated-modifiers`: Blighted Bat; Shriekdiver; Serpentine Kavu;
//!   Skyship Stalker; Savage Knuckleblade.
//! * `q204-03-activated-surveil-permanents`: Rummaging Wizard; House Guildmage;
//!   Lunatic Pandora; D'Vana Tendi, Optimistic Ensign; Coastal Bulwark.
//!
//! Expectations are printed Oracle values or Comprehensive Rules consequences, never values
//! read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{BlockPair, ChoiceKind, TargetRef, TargetRefKind};

type SelfActivatedCase = (&'static str, ManaGift, Option<(i32, i32)>, Option<Keyword>);
type SurveilCase = (&'static str, ManaGift, Option<(u32, u32)>);

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn fresh_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("island", &[])]);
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

fn pool_of(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn clear_pool(e: &mut GameEngine, player: usize) {
    e.state.players[player].mana_pool = Default::default();
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, player as i32, payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(player as i32, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn cast_permanent(e: &mut GameEngine, card_id: &str, payment: ManaGift) -> u32 {
    let object = cast_from_hand(e, 0, card_id, payment, vec![]);
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&object].zone,
        Zone::Battlefield,
        "{card_id}: resolves onto the battlefield"
    );
    object
}

fn underfunded(payment: &ManaGift) -> ManaGift {
    let mut m = *payment;
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else if m.c > 0 {
        m.c -= 1;
    } else {
        panic!("underfunded requires a nonzero printed mana cost");
    }
    m
}

fn assert_cast_rejected(
    e: &mut GameEngine,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card_id);
    let before = pool_of(e, 0);
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, targets))
            .is_err(),
        "{card_id}: the illegal cast must be rejected"
    );
    assert_eq!(pool_of(e, 0), before, "{card_id}: no mana is spent");
    assert!(
        e.state.stack.is_empty(),
        "{card_id}: nothing reaches the stack"
    );
    assert!(
        e.state.players[0].hand.contains(&card),
        "{card_id}: card stays in hand"
    );
}

/// Put `card_ids` on top of `player`'s library, first entry on top, and return their OIDs.
fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let oids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect();
    e.state.players[player]
        .library
        .retain(|oid| !oids.contains(oid));
    for &oid in oids.iter().rev() {
        e.state.players[player].library.push_front(oid);
    }
    oids
}

fn pass_until_choice(e: &mut GameEngine) -> ResolutionChoiceRequired {
    for _ in 0..8 {
        let player = e.state.priority_player_id();
        let batch = e
            .apply_scenario_command(player, &pass())
            .expect("pass to resolution choice");
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
    }
    panic!("resolution never parked on a choice");
}

fn change_control(e: &mut GameEngine, object: u32, new_controller: i32) {
    for player in &mut e.state.players {
        player.battlefield.retain(|oid| *oid != object);
    }
    let new_index = e.state.player_idx(new_controller).expect("new controller");
    e.state.players[new_index].battlefield.push(object);
    let target = e.state.objects.get_mut(&object).expect("object");
    target.controller = new_controller;
    target.base_controller = new_controller;
    e.initial_response_batch();
}

fn clear_summoning_sickness(e: &mut GameEngine, object: u32) {
    e.state
        .objects
        .get_mut(&object)
        .expect("object")
        .summoning_sick = false;
}

fn explicit_player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        group_index: 0,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    }]
}

fn assert_in_owner_graveyard(e: &GameEngine, object: u32) {
    let owner = e.state.objects[&object].owner;
    let owner_index = e.state.player_idx(owner).expect("owner index");
    assert_eq!(e.state.objects[&object].zone, Zone::Graveyard);
    assert!(
        e.state.players[owner_index].graveyard.contains(&object),
        "object {object} must be in its owner's graveyard"
    );
    let other_index = 1 - owner_index;
    assert!(
        !e.state.players[other_index].graveyard.contains(&object),
        "object {object} must not be in the other player's graveyard"
    );
}

fn enter_combat(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
}

fn advance_to_next_main1(e: &mut GameEngine) {
    let active = e.state.active_player_id();
    end_active_turn(e, active);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    pass_priority_round(e);
    pass_priority_round(e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
}

// ============================================================================
// Family 01: Auras with attached restrictions and self-return
// ============================================================================

#[test]
fn q204_canary_auras_simplest_sluggishness_forbids_blocking_and_returns_to_owner() {
    let mut e = fresh_engine(204_010_001);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_from_hand(
        &mut e,
        0,
        "sluggishness",
        mana(0, 0, 0, 1, 0, 1),
        target_object(creature),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        pool_of(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{R}}"
    );
    assert_eq!(e.state.objects[&aura].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(creature)),
        "the Aura is attached to the chosen creature"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, creature),
        vec!["Can't block"],
        "the enchanted creature can't block"
    );

    inject_card_into_hand(&mut e, 0, "disenchant");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "disenchant");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(aura)))
        .expect("cast Disenchant at the Aura");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Hand,
        "the destroyed Aura returns to its owner's hand"
    );
    assert!(e.state.players[0].hand.contains(&aura));
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert!(zone_view_rules_annotation_labels(&mut e, 0, creature).is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q204_canary_auras_hardest_undying_rage_modifies_and_fizzles_without_returning() {
    let mut e = fresh_engine(204_010_002);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_from_hand(
        &mut e,
        0,
        "undying_rage",
        mana(0, 0, 0, 1, 0, 2),
        target_object(own),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(4)),
        "printed +2/+2 applies to the enchanted creature"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, own),
        vec!["Can't block"],
        "printed can't block restriction"
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(own))
    );

    let victim = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let fizzling = cast_from_hand(
        &mut e,
        0,
        "undying_rage",
        mana(0, 0, 0, 1, 0, 2),
        target_object(victim),
    );
    assert_eq!(e.state.stack.len(), 1, "the Aura spell is on the stack");
    move_permanent_to_graveyard(&mut e, 0, victim);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&fizzling].zone,
        Zone::Graveyard,
        "illegal target makes the Aura spell go to the graveyard from the stack"
    );
    assert!(
        !e.state.players[0].hand.contains(&fizzling),
        "the fizzled Aura was never on the battlefield, so the return does not trigger"
    );
    assert_eq!(e.state.objects[&fizzling].attached_to, None);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&own].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(4))
    );
}

#[test]
fn q204_auras_cast_costs_underfunded_and_illegal_target_rejections() {
    let cases = [
        ("cessation", mana(1, 0, 0, 0, 0, 2)),
        ("sluggishness", mana(0, 0, 0, 1, 0, 1)),
        ("undying_rage", mana(0, 0, 0, 1, 0, 2)),
    ];
    for (index, (id, payment)) in cases.iter().enumerate() {
        let mut e = fresh_engine(204_011_000 + index as u64);
        let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let aura = cast_from_hand(&mut e, 0, id, *payment, target_object(creature));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "{id}: exact mana");
        assert_eq!(e.state.objects[&aura].zone, Zone::Battlefield, "{id}");
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(tricerules_core::AttachmentRecipient::Object(creature)),
            "{id}: attached"
        );

        let mut u = fresh_engine(204_011_100 + index as u64);
        let target = inject_creature_with_stats(&mut u, 0, "grizzly_bears", 2, 2);
        assert_cast_rejected(&mut u, id, underfunded(payment), target_object(target));

        let mut illegal = fresh_engine(204_011_200 + index as u64);
        let land = inject_permanent_on_battlefield(&mut illegal, 0, "forest");
        assert_cast_rejected(&mut illegal, id, *payment, target_object(land));
    }
}

#[test]
fn q204_auras_enforce_printed_restrictions_and_undying_rage_modifier() {
    // Cessation: the enchanted creature cannot attack; a witness creature can.
    let mut e = fresh_engine(204_012_001);
    let restricted = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let legal = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
    cast_from_hand(
        &mut e,
        0,
        "cessation",
        mana(1, 0, 0, 0, 0, 2),
        target_object(restricted),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, restricted),
        vec!["Can't attack"]
    );
    assert!(zone_view_rules_annotation_labels(&mut e, 0, legal).is_empty());
    enter_combat(&mut e);
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![restricted]))
            .is_err(),
        "Cessation forbids the enchanted creature from attacking"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![legal]))
        .expect("the unstricted creature may attack");

    // Sluggishness and Undying Rage: the enchanted opponent creature cannot block; Undying
    // Rage also gives +2/+2 to it and not to the witness.
    let cases = [
        ("sluggishness", mana(0, 0, 0, 1, 0, 1), 2, 2),
        ("undying_rage", mana(0, 0, 0, 1, 0, 2), 4, 4),
    ];
    for (index, (id, payment, power, toughness)) in cases.iter().enumerate() {
        let mut e = fresh_engine(204_012_100 + index as u64);
        let attacker = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
        let restricted = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let legal = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        cast_from_hand(&mut e, 0, id, *payment, target_object(restricted));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (
                e.effective_power(restricted),
                e.effective_toughness(restricted)
            ),
            (Some(*power), Some(*toughness)),
            "{id}: only the enchanted creature gets the printed modifier"
        );
        assert_eq!(
            (e.effective_power(legal), e.effective_toughness(legal)),
            (Some(2), Some(2)),
            "{id}: witness is unchanged"
        );
        assert_eq!(
            zone_view_rules_annotation_labels(&mut e, 1, restricted),
            vec!["Can't block"],
            "{id}: restriction applies to the opponent's enchanted creature"
        );
        assert!(zone_view_rules_annotation_labels(&mut e, 1, legal).is_empty());
        enter_combat(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the attacker");
        e.apply_scenario_command(0, &pass()).expect("ap pass");
        let blockers_batch = e
            .apply_scenario_command(1, &pass())
            .expect("nap pass to blockers");
        assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
        let legal_pairs: Vec<_> = blockers_batch
            .legal_by_player
            .get(&1)
            .expect("defending legal actions")
            .legal_block_pairs
            .iter()
            .map(|pair| (pair.blocker_id, pair.attacker_id))
            .collect();
        assert_eq!(
            legal_pairs,
            [(legal, attacker)],
            "{id}: only the unrestricted creature may block"
        );
        assert!(
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: restricted,
                }]),
            )
            .is_err(),
            "{id}: the enchanted creature is not a legal blocker"
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: legal,
            }]),
        )
        .expect("the unrestricted creature blocks");
    }
}

#[test]
fn q204_auras_return_after_destruction_or_creature_death_and_owner_hand() {
    let cases = [
        ("cessation", mana(1, 0, 0, 0, 0, 2)),
        ("sluggishness", mana(0, 0, 0, 1, 0, 1)),
        ("undying_rage", mana(0, 0, 0, 1, 0, 2)),
    ];
    for (index, (id, payment)) in cases.iter().enumerate() {
        // Destruction sends the Aura to the graveyard, then its trigger returns it to its owner's
        // hand while the enchanted creature remains.
        let mut e = fresh_engine(204_013_000 + index as u64);
        let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let aura = cast_from_hand(&mut e, 0, id, *payment, target_object(creature));
        resolve_entire_stack_two_player(&mut e);
        inject_card_into_hand(&mut e, 0, "disenchant");
        give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 1));
        let disenchant = hand_index_for_card(&e, 0, "disenchant");
        e.apply_scenario_command(0, &cast_spell(disenchant, target_object(aura)))
            .unwrap_or_else(|error| panic!("{id}: cast Disenchant: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&aura].zone, Zone::Hand, "{id}: returned");
        assert_eq!(e.state.objects[&aura].attached_to, None, "{id}: detached");
        assert!(e.state.players[0].hand.contains(&aura), "{id}");
        assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
        assert!(zone_view_rules_annotation_labels(&mut e, 0, creature).is_empty());
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(2), Some(2)),
            "{id}: static modifier ends"
        );

        // An Aura put into the graveyard following its dying enchanted creature also returns.
        let mut e = fresh_engine(204_013_100 + index as u64);
        let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let aura = cast_from_hand(&mut e, 0, id, *payment, target_object(creature));
        resolve_entire_stack_two_player(&mut e);
        inject_card_into_hand(&mut e, 0, "murder");
        give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 1));
        let murder = hand_index_for_card(&e, 0, "murder");
        e.apply_scenario_command(0, &cast_spell(murder, target_object(creature)))
            .unwrap_or_else(|error| panic!("{id}: cast Murder: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard, "{id}");
        assert_eq!(
            e.state.objects[&aura].zone,
            Zone::Hand,
            "{id}: unattached Aura returns"
        );
        assert_eq!(e.state.objects[&aura].attached_to, None);
        assert!(e.state.players[0].hand.contains(&aura), "{id}");
        assert!(e.state.pending_resolution.is_none());
    }

    // The trigger returns the Aura to its owner's hand even when another player controls it.
    let mut e = fresh_engine(204_013_200);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_from_hand(
        &mut e,
        0,
        "sluggishness",
        mana(0, 0, 0, 1, 0, 1),
        target_object(creature),
    );
    resolve_entire_stack_two_player(&mut e);
    change_control(&mut e, aura, 1);
    let p1_hand_before = e.state.players[1].hand.clone();
    inject_card_into_hand(&mut e, 0, "disenchant");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 1));
    let disenchant = hand_index_for_card(&e, 0, "disenchant");
    e.apply_scenario_command(0, &cast_spell(disenchant, target_object(aura)))
        .expect("cast Disenchant at the controlled Aura");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&aura].zone, Zone::Hand);
    assert_eq!(e.state.objects[&aura].owner, e.state.players[0].id);
    assert!(
        e.state.players[0].hand.contains(&aura),
        "returned to its owner's hand, not its controller's"
    );
    assert!(!e.state.players[1].hand.contains(&aura));
    assert_eq!(e.state.players[1].hand, p1_hand_before);
}

#[test]
fn q204_auras_fizzle_from_stack_without_returning_for_all_three() {
    let cases = [
        ("cessation", mana(1, 0, 0, 0, 0, 2)),
        ("sluggishness", mana(0, 0, 0, 1, 0, 1)),
        ("undying_rage", mana(0, 0, 0, 1, 0, 2)),
    ];
    for (index, (id, payment)) in cases.iter().enumerate() {
        let mut e = fresh_engine(204_014_000 + index as u64);
        let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let aura = cast_from_hand(&mut e, 0, id, *payment, target_object(creature));
        assert_eq!(e.state.stack.len(), 1);
        move_permanent_to_graveyard(&mut e, 0, creature);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&aura].zone,
            Zone::Graveyard,
            "{id}: fizzled from the stack into the graveyard"
        );
        assert_eq!(e.state.objects[&aura].attached_to, None);
        assert!(
            !e.state.players[0].hand.contains(&aura),
            "{id}: never entered the battlefield, so no return"
        );
        assert!(e.state.stack.is_empty());
        assert!(e.state.pending_resolution.is_none());
    }
}

// ============================================================================
// Family 02: creatures with self-only activated modifiers
// ============================================================================

#[test]
fn q204_canary_self_activated_simplest_serpentine_kavu_grants_haste_for_red() {
    let mut e = fresh_engine(204_020_001);
    let kavu = cast_from_hand(&mut e, 0, "serpentine_kavu", mana(0, 0, 0, 0, 1, 4), vec![]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(kavu), e.effective_toughness(kavu)),
        (Some(4), Some(4)),
        "printed 4/4 body"
    );
    assert!(!e.effective_has_keyword(kavu, Keyword::Haste));
    let other = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, kavu, 0, vec![]).expect("activate {{R}} haste grant");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{R}}");
    assert!(e.effective_has_keyword(kavu, Keyword::Haste));
    assert!(!e.effective_has_keyword(other, Keyword::Haste));
    assert!(
        !e.state.objects[&kavu].tapped,
        "the ability has no tap cost"
    );

    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(kavu, Keyword::Haste),
        "the keyword grant expires at cleanup"
    );
}

#[test]
fn q204_canary_self_activated_hardest_savage_knuckleblade_limits_pump_bounces_and_haste() {
    let mut e = fresh_engine(204_020_002);
    let source = cast_from_hand(
        &mut e,
        0,
        "savage_knuckleblade",
        mana(0, 1, 0, 1, 1, 0),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(4)),
        "printed 4/4 body"
    );

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("first {{2}}{{G}} pump");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(6), Some(6)),
        "printed +2/+2 pump"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}}{{G}}");

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    assert!(
        apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
        "Activate only once each turn rejects the second pump"
    );
    assert_eq!(
        pool_of(&e, 0),
        (0, 0, 0, 0, 1, 2),
        "rejected activation pays nothing"
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(6), Some(6))
    );
    clear_pool(&mut e, 0);

    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, source, 2, vec![]).expect("{{R}} haste activation");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(source, Keyword::Haste));
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{R}}");

    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    apply_ability(&mut e, 0, source, 1, vec![]).expect("{{2}}{{U}} self-bounce activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        pool_of(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{U}}"
    );
    assert_eq!(e.state.objects[&source].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&source));
    assert!(!e.state.players[0].battlefield.contains(&source));
}

#[test]
fn q204_self_activated_cards_cast_costs_bodies_and_underfunded_rejections() {
    let cases: [SelfActivatedCase; 5] = [
        (
            "blighted_bat",
            mana(0, 0, 1, 0, 0, 2),
            Some((2, 1)),
            Some(Keyword::Flying),
        ),
        (
            "shriekdiver",
            mana(0, 0, 1, 0, 0, 2),
            Some((2, 1)),
            Some(Keyword::Flying),
        ),
        (
            "serpentine_kavu",
            mana(0, 0, 0, 0, 1, 4),
            Some((4, 4)),
            None,
        ),
        (
            "skyship_stalker",
            mana(0, 0, 0, 2, 0, 2),
            Some((3, 3)),
            Some(Keyword::Flying),
        ),
        (
            "savage_knuckleblade",
            mana(0, 1, 0, 1, 1, 0),
            Some((4, 4)),
            None,
        ),
    ];
    for (index, (id, payment, body, keyword)) in cases.iter().enumerate() {
        let mut e = fresh_engine(204_021_000 + index as u64);
        let object = cast_permanent(&mut e, id, *payment);
        assert_eq!(
            pool_of(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cost"
        );
        if let Some((power, toughness)) = body {
            assert_eq!(
                (e.effective_power(object), e.effective_toughness(object)),
                (Some(*power as u32), Some(*toughness as u32)),
                "{id}: printed body"
            );
        }
        assert_eq!(
            e.effective_has_keyword(object, Keyword::Flying),
            *keyword == Some(Keyword::Flying),
            "{id}: flying"
        );
        assert!(!e.effective_has_keyword(object, Keyword::Haste), "{id}");

        let mut u = fresh_engine(204_021_100 + index as u64);
        assert_cast_rejected(&mut u, id, underfunded(payment), vec![]);
    }
}

#[test]
fn q204_blighted_bat_and_shriekdiver_grant_haste_exactly_and_reject_underfunded() {
    for (index, id) in ["blighted_bat", "shriekdiver"].iter().enumerate() {
        let mut e = fresh_engine(204_022_000 + index as u64);
        let source = cast_permanent(&mut e, id, mana(0, 0, 1, 0, 0, 2));
        assert!(e.effective_has_keyword(source, Keyword::Flying), "{id}");
        assert!(!e.effective_has_keyword(source, Keyword::Haste), "{id}");
        let witness = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

        assert!(
            apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
            "{id}: {{1}} cannot be paid with no mana"
        );
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
        assert!(!e.effective_has_keyword(source, Keyword::Haste), "{id}");

        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
        apply_ability(&mut e, 0, source, 0, vec![]).expect("{{1}} haste activation");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "{id}: exact {{1}}");
        assert!(e.effective_has_keyword(source, Keyword::Haste), "{id}");
        assert!(!e.effective_has_keyword(witness, Keyword::Haste), "{id}");
        assert!(!e.state.objects[&source].tapped, "{id}: no tap cost");

        end_active_turn(&mut e, 0);
        assert!(
            !e.effective_has_keyword(source, Keyword::Haste),
            "{id}: expires"
        );
    }
}

#[test]
fn q204_serpentine_kavu_red_mana_requirement_haste_and_expiry() {
    let mut e = fresh_engine(204_023_001);
    let source = cast_permanent(&mut e, "serpentine_kavu", mana(0, 0, 0, 0, 1, 4));
    let witness = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(4))
    );
    assert!(!e.effective_has_keyword(source, Keyword::Haste));

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    assert!(
        apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
        "green mana cannot pay the red activation cost"
    );
    assert_eq!(
        pool_of(&e, 0),
        (0, 0, 0, 0, 1, 0),
        "no cost paid on rejection"
    );
    assert!(e.state.stack.is_empty());
    assert!(!e.effective_has_keyword(source, Keyword::Haste));

    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("red activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        pool_of(&e, 0),
        (0, 0, 0, 0, 1, 0),
        "exactly the red mana spent"
    );
    assert!(e.effective_has_keyword(source, Keyword::Haste));
    assert!(!e.effective_has_keyword(witness, Keyword::Haste));
    end_active_turn(&mut e, 0);
    assert!(!e.effective_has_keyword(source, Keyword::Haste));
}

#[test]
fn q204_skyship_stalker_three_red_abilities_and_expiry() {
    let mut e = fresh_engine(204_024_001);
    let source = cast_permanent(&mut e, "skyship_stalker", mana(0, 0, 0, 2, 0, 2));
    let witness = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(3))
    );

    for ability_index in 0..3 {
        assert!(
            apply_ability(&mut e, 0, source, ability_index, vec![]).is_err(),
            "ability {ability_index} needs red mana"
        );
    }
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(3))
    );

    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("first +1/+0 pump");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(3))
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("second +1/+0 pump");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(5), Some(3)),
        "pump activations accumulate until cleanup"
    );
    assert_eq!(
        (e.effective_power(witness), e.effective_toughness(witness)),
        (Some(2), Some(2))
    );

    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, source, 1, vec![]).expect("first strike grant");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(source, Keyword::FirstStrike));
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));

    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, source, 2, vec![]).expect("haste grant");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(source, Keyword::Haste));
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(!e.state.objects[&source].tapped, "no tap cost");

    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(3)),
        "pump expires at cleanup"
    );
    assert!(!e.effective_has_keyword(source, Keyword::FirstStrike));
    assert!(!e.effective_has_keyword(source, Keyword::Haste));
    assert!(e.effective_has_keyword(source, Keyword::Flying));
}

#[test]
fn q204_savage_knuckleblade_once_per_turn_reset_and_owner_hand_bounce() {
    // Underfunded activations are rejected atomically for each of the three abilities.
    let mut e = fresh_engine(204_025_001);
    let source = cast_permanent(&mut e, "savage_knuckleblade", mana(0, 1, 0, 1, 1, 0));
    for ability_index in 0..3 {
        assert!(
            apply_ability(&mut e, 0, source, ability_index, vec![]).is_err(),
            "ability {ability_index} needs its printed mana"
        );
    }
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(4))
    );

    // Activate only once each turn resets with the turn.
    let mut e = fresh_engine(204_025_002);
    let source = cast_permanent(&mut e, "savage_knuckleblade", mana(0, 1, 0, 1, 1, 0));
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("first pump");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(6), Some(6))
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    assert!(apply_ability(&mut e, 0, source, 0, vec![]).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 1, 2));
    advance_to_next_main1(&mut e);
    advance_to_next_main1(&mut e);
    assert_eq!(e.state.active_player_id(), e.state.players[0].id);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("pump resets on the next turn");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(6), Some(6))
    );

    // Self-bounce sends the card to its owner's hand even when an opponent controls it.
    let mut e = fresh_engine(204_025_003);
    let source = cast_permanent(&mut e, "savage_knuckleblade", mana(0, 1, 0, 1, 1, 0));
    let p1 = e.state.players[1].id;
    change_control(&mut e, source, p1);
    assert_eq!(e.state.priority_player_id(), e.state.players[0].id);
    e.apply_scenario_command(e.state.players[0].id, &pass())
        .expect("P0 passes priority");
    assert_eq!(e.state.priority_player_id(), p1);
    give_mana(&mut e, p1, mana(0, 1, 0, 0, 0, 2));
    apply_ability(&mut e, p1, source, 1, vec![]).expect("P1 activates the self-bounce");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool_of(&e, 1), (0, 0, 0, 0, 0, 0), "exact P1 {{2}}{{U}}");
    assert_eq!(e.state.objects[&source].zone, Zone::Hand);
    assert_eq!(e.state.objects[&source].owner, e.state.players[0].id);
    assert!(e.state.players[0].hand.contains(&source));
    assert!(!e.state.players[1].hand.contains(&source));
}

#[test]
fn q204_self_activated_modifiers_reject_foreign_controller_activations_atomically() {
    let cases: [(&'static str, u32, ManaGift); 9] = [
        ("blighted_bat", 0, mana(0, 0, 0, 0, 0, 1)),
        ("shriekdiver", 0, mana(0, 0, 0, 0, 0, 1)),
        ("serpentine_kavu", 0, mana(0, 0, 0, 1, 0, 0)),
        ("skyship_stalker", 0, mana(0, 0, 0, 1, 0, 0)),
        ("skyship_stalker", 1, mana(0, 0, 0, 1, 0, 0)),
        ("skyship_stalker", 2, mana(0, 0, 0, 1, 0, 0)),
        ("savage_knuckleblade", 0, mana(0, 0, 0, 0, 1, 2)),
        ("savage_knuckleblade", 1, mana(0, 1, 0, 0, 0, 2)),
        ("savage_knuckleblade", 2, mana(0, 0, 0, 1, 0, 0)),
    ];
    let cast_costs = [
        ("blighted_bat", mana(0, 0, 1, 0, 0, 2)),
        ("shriekdiver", mana(0, 0, 1, 0, 0, 2)),
        ("serpentine_kavu", mana(0, 0, 0, 0, 1, 4)),
        ("skyship_stalker", mana(0, 0, 0, 2, 0, 2)),
        ("savage_knuckleblade", mana(0, 1, 0, 1, 1, 0)),
    ];
    for (index, (id, ability_index, payment)) in cases.iter().enumerate() {
        let mut e = fresh_engine(204_026_000 + index as u64);
        let cast_cost = cast_costs
            .iter()
            .find(|(card, _)| card == id)
            .map(|(_, cost)| *cost)
            .unwrap();
        let source = cast_permanent(&mut e, id, cast_cost);
        let (base_power, base_toughness) = match *id {
            "blighted_bat" | "shriekdiver" => (2, 1),
            "serpentine_kavu" | "savage_knuckleblade" => (4, 4),
            "skyship_stalker" => (3, 3),
            other => panic!("unexpected card {other}"),
        };
        let p0 = e.state.players[0].id;
        let p1 = e.state.players[1].id;
        give_mana(&mut e, p1, *payment);
        e.apply_scenario_command(p0, &pass())
            .expect("P0 passes priority to P1");
        assert_eq!(e.state.priority_player_id(), p1);
        assert!(
            apply_ability(&mut e, p1, source, *ability_index, vec![]).is_err(),
            "{id}: noncontroller P1 cannot activate ability {ability_index}"
        );
        assert_eq!(
            pool_of(&e, 1),
            (payment.w, payment.u, payment.b, payment.r, payment.g, payment.c),
            "{id}: rejected foreign activation spends no mana"
        );
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
        assert!(!e.state.objects[&source].tapped);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert_eq!(
            e.state.objects[&source].controller, p0,
            "{id}: controller remains P0"
        );
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(base_power), Some(base_toughness)),
            "{id}: body unchanged"
        );
        assert!(
            !e.effective_has_keyword(source, Keyword::Haste),
            "{id}: rejected activation grants no haste"
        );
        assert!(
            !e.effective_has_keyword(source, Keyword::FirstStrike),
            "{id}: rejected activation grants no first strike"
        );
        assert!(e.state.stack.is_empty(), "{id}: stack remains empty");
        assert!(e.state.players[0].battlefield.contains(&source));
        assert!(!e.state.players[1].battlefield.contains(&source));
    }
}

// ============================================================================
// Family 03: activated surveil permanents
// ============================================================================

#[test]
fn q204_canary_surveil_simplest_rummaging_wizard_surveils_one_privately() {
    let mut e = fresh_engine(204_030_001);
    let source = cast_from_hand(
        &mut e,
        0,
        "rummaging_wizard",
        mana(0, 1, 0, 0, 0, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{3}}{{U}}");

    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    let opposing_top = seat_on_top(&mut e, 1, &["forest"]);
    let hand_before = e.state.players[0].hand.clone();
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("activate surveil");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}}{{U}}");
    assert!(
        !e.state.objects[&source].tapped,
        "the ability has no tap cost"
    );

    let choice = pass_until_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert!(choice.public_reveal.is_none(), "surveil is private");

    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the surveilled card into the graveyard");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(e.state.players[0].hand, hand_before);
    assert_eq!(e.state.players[1].library.front(), Some(&opposing_top[0]));
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q204_canary_surveil_hardest_house_guildmage_skips_untap_and_surveils_two() {
    let mut e = fresh_engine(204_030_002);
    let mage = cast_from_hand(&mut e, 0, "house_guildmage", mana(0, 1, 1, 0, 0, 0), vec![]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(mage), e.effective_toughness(mage)),
        (Some(2), Some(2)),
        "printed 2/2 body"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{U}}{{B}}");
    // The source was cast this turn; clear summoning sickness as though the next turn began.
    clear_summoning_sickness(&mut e, mage);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state.objects.get_mut(&bear).expect("bear").tapped = true;
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 1));
    apply_ability(&mut e, 0, mage, 0, target_object(bear)).expect("activate skip-untap");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}}{{U}}");
    assert!(e.state.objects[&mage].tapped, "the {{T}} cost is paid");
    assert!(
        e.state.objects[&bear].tapped,
        "the ability does not tap or untap its target"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 1, bear),
        vec!["Doesn't untap during its controller's next untap step"]
    );
    end_active_turn(&mut e, 0);
    assert!(
        e.state.objects[&bear].tapped,
        "the target skips its controller's next untap step"
    );
    assert!(e.state.skip_next_untap.is_empty(), "the skip is consumed");

    let mut e2 = fresh_engine(204_030_003);
    let mage2 = cast_from_hand(
        &mut e2,
        0,
        "house_guildmage",
        mana(0, 1, 1, 0, 0, 0),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e2);
    clear_summoning_sickness(&mut e2, mage2);
    let top = seat_on_top(&mut e2, 0, &["storm_crow", "grizzly_bears", "island"]);
    give_mana(&mut e2, 0, mana(0, 0, 1, 0, 0, 2));
    apply_ability(&mut e2, 0, mage2, 1, vec![]).expect("activate surveil 2");
    assert_eq!(pool_of(&e2, 0), (0, 0, 0, 0, 0, 0), "exact {{2}}{{B}}");
    assert!(e2.state.objects[&mage2].tapped);

    let choice = pass_until_choice(&mut e2);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 2));
    assert_eq!(choice.candidate_object_ids, vec![top[0], top[1]]);
    assert!(choice.ordered);
    assert!(choice.public_reveal.is_none(), "surveil is private");
    e2.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the top card into the graveyard and keep the second");
    assert_eq!(e2.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e2.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(e2.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(e2.state.objects[&top[2]].zone, Zone::Library);
    assert!(e2.state.pending_resolution.is_none());
    assert!(e2.state.stack.is_empty());
}

#[test]
fn q204_surveil_cards_cast_costs_bodies_and_underfunded_rejections() {
    let cases: [SurveilCase; 5] = [
        ("rummaging_wizard", mana(0, 1, 0, 0, 0, 3), Some((2, 2))),
        ("house_guildmage", mana(0, 1, 1, 0, 0, 0), Some((2, 2))),
        ("lunatic_pandora", mana(0, 0, 0, 0, 0, 1), None),
        (
            "dvana_tendi,_optimistic_ensign",
            mana(0, 0, 0, 0, 2, 1),
            Some((2, 4)),
        ),
        ("coastal_bulwark", mana(0, 0, 0, 0, 0, 2), Some((1, 3))),
    ];
    for (index, (id, payment, body)) in cases.iter().enumerate() {
        let mut e = fresh_engine(204_031_000 + index as u64);
        let object = cast_permanent(&mut e, id, *payment);
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "{id}: exact cost");
        if let Some((power, toughness)) = body {
            assert_eq!(
                (e.effective_power(object), e.effective_toughness(object)),
                (Some(*power), Some(*toughness)),
                "{id}: printed body"
            );
        } else {
            assert_eq!(
                (e.effective_power(object), e.effective_toughness(object)),
                (None, None),
                "{id}: artifact has no P/T"
            );
        }
        let mut u = fresh_engine(204_031_100 + index as u64);
        assert_cast_rejected(&mut u, id, underfunded(payment), vec![]);
    }
}

#[test]
fn q204_dvana_tendi_hybrid_mana_cast_and_rejection() {
    for (index, payment) in [mana(0, 0, 0, 0, 2, 1), mana(0, 2, 0, 0, 0, 1)]
        .into_iter()
        .enumerate()
    {
        let mut e = fresh_engine(204_032_000 + index as u64);
        let object = cast_permanent(&mut e, "dvana_tendi,_optimistic_ensign", payment);
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
        assert_eq!(
            (e.effective_power(object), e.effective_toughness(object)),
            (Some(2), Some(4))
        );
        assert!(e.state.objects[&object].card_id.starts_with("dvana_tendi"));
    }
    let mut colorless = fresh_engine(204_032_100);
    assert_cast_rejected(
        &mut colorless,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 0, 3),
        vec![],
    );
    let mut one_green = fresh_engine(204_032_101);
    assert_cast_rejected(
        &mut one_green,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 1, 1),
        vec![],
    );
}

#[test]
fn q204_rummaging_wizard_keep_put_repeat_and_underfunded() {
    let mut e = fresh_engine(204_033_001);
    let source = cast_permanent(&mut e, "rummaging_wizard", mana(0, 1, 0, 0, 0, 3));
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    let opponent_top = seat_on_top(&mut e, 1, &["forest"]);
    let hand_before = e.state.players[0].hand.clone();

    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("first surveil");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    let choice = pass_until_choice(&mut e);
    assert!(choice.public_reveal.is_none());
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep the looked-at card on top");
    assert_eq!(e.state.players[0].library.front(), Some(&top[0]));
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert_eq!(e.state.players[0].hand, hand_before);
    assert!(!e.state.objects[&source].tapped);

    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("second surveil in the same turn");
    let choice = pass_until_choice(&mut e);
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the looked-at card into the graveyard");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(e.state.players[0].hand, hand_before);
    assert_eq!(e.state.players[1].library.front(), Some(&opponent_top[0]));

    let mut u = fresh_engine(204_033_002);
    let source = cast_permanent(&mut u, "rummaging_wizard", mana(0, 1, 0, 0, 0, 3));
    give_mana(&mut u, 0, mana(0, 0, 0, 0, 0, 2));
    assert!(
        apply_ability(&mut u, 0, source, 0, vec![]).is_err(),
        "the {{2}}{{U}} cost requires blue mana"
    );
    assert_eq!(pool_of(&u, 0), (0, 0, 0, 0, 0, 2));
    assert!(u.state.stack.is_empty());
    assert!(!u.state.objects[&source].tapped);
}

#[test]
fn q204_house_guildmage_skip_untap_untapped_stale_and_target_rejections() {
    // An already-untapped legal target is not tapped by the ability; the skip marker is still
    // created and consumed at its controller's next untap step.
    let mut e = fresh_engine(204_034_001);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 1));
    apply_ability(&mut e, 0, mage, 0, target_object(creature)).expect("target untapped creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        !e.state.objects[&creature].tapped,
        "the target is not tapped"
    );
    assert!(e.state.objects[&mage].tapped);
    assert_eq!(e.state.skip_next_untap.len(), 1);
    end_active_turn(&mut e, 0);
    assert!(!e.state.objects[&creature].tapped);
    assert!(e.state.skip_next_untap.is_empty(), "the marker is consumed");

    // A stale target makes the skip effect do nothing.
    let mut e = fresh_engine(204_034_002);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state.objects.get_mut(&target).expect("target").tapped = true;
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 1));
    apply_ability(&mut e, 0, mage, 0, target_object(target)).expect("activate skip-untap");
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.skip_next_untap.is_empty(), "stale target fizzles");
    assert!(
        e.state.objects[&mage].tapped,
        "the activation cost stays paid"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // A noncreature permanent is not a legal target and pays no cost.
    let mut e = fresh_engine(204_034_003);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 1));
    assert!(
        apply_ability(&mut e, 0, mage, 0, target_object(land)).is_err(),
        "the first ability targets only creatures"
    );
    assert_eq!(pool_of(&e, 0), (0, 1, 0, 0, 0, 1));
    assert!(!e.state.objects[&mage].tapped);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q204_house_guildmage_surveil_two_keep_order_and_put_both() {
    let mut e = fresh_engine(204_035_001);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears", "island"]);
    let hand_before = e.state.players[0].hand.clone();
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    apply_ability(&mut e, 0, mage, 1, vec![]).expect("activate surveil 2");
    let choice = pass_until_choice(&mut e);
    assert_eq!(choice.candidate_object_ids, vec![top[0], top[1]]);
    assert!((choice.min, choice.max) == (0, 2));
    assert!(choice.ordered && choice.public_reveal.is_none());
    let ordering_batch = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep both cards");
    let ordering = find_resolution_choice(&ordering_batch).expect("top-order choice");
    assert_eq!((ordering.min, ordering.max), (2, 2));
    assert_eq!(ordering.candidate_object_ids, vec![top[0], top[1]]);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0], top[1]]))
        .expect("order the kept cards so top[1] is above top[0]");
    let library_top: Vec<_> = e.state.players[0].library.iter().take(3).copied().collect();
    assert_eq!(library_top, vec![top[1], top[0], top[2]]);
    assert_eq!(e.state.players[0].hand, hand_before);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());

    let mut e2 = fresh_engine(204_035_002);
    let mage2 = cast_permanent(&mut e2, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e2, mage2);
    let top = seat_on_top(&mut e2, 0, &["storm_crow", "grizzly_bears", "island"]);
    give_mana(&mut e2, 0, mana(0, 0, 1, 0, 0, 2));
    apply_ability(&mut e2, 0, mage2, 1, vec![]).expect("activate surveil 2");
    let choice = pass_until_choice(&mut e2);
    assert_eq!(choice.candidate_object_ids, vec![top[0], top[1]]);
    e2.apply_scenario_command(0, &submit_resolution_choice(vec![top[0], top[1]]))
        .expect("put both looked-at cards into the graveyard");
    assert_eq!(e2.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e2.state.objects[&top[1]].zone, Zone::Graveyard);
    assert!(!e2.state.players[0].library.contains(&top[0]));
    assert!(!e2.state.players[0].library.contains(&top[1]));
    assert_eq!(e2.state.objects[&top[2]].zone, Zone::Library);
    assert!(e2.state.pending_resolution.is_none());
}

#[test]
fn q204_lunatic_pandora_surveil_destroy_nonland_rejections_and_self_target() {
    // Ability 0: {2}, {T}: Surveil 1.
    let mut e = fresh_engine(204_036_001);
    let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
    clear_summoning_sickness(&mut e, source);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, source, 0, vec![]).expect("activate surveil");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&source].tapped);
    let choice = pass_until_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert!(choice.public_reveal.is_none());
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put top card into the graveyard");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);

    // Ability 1: {6}, {T}, Sacrifice: Destroy target nonland permanent. Test artifact and
    // creature targets, exact cost, and immediate sacrifice.
    for (index, target_card) in ["manalith", "grizzly_bears"].iter().enumerate() {
        let mut e = fresh_engine(204_036_100 + index as u64);
        let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
        clear_summoning_sickness(&mut e, source);
        let target = if *target_card == "manalith" {
            inject_permanent_on_battlefield(&mut e, 0, target_card)
        } else {
            inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2)
        };
        let bystander = inject_permanent_on_battlefield(&mut e, 1, "manalith");
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 6));
        apply_ability(&mut e, 0, source, 1, target_object(target)).expect("activate destroy");
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "sacrifice is paid as the activation cost"
        );
        assert!(!e.state.players[0].battlefield.contains(&source));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
        assert_in_owner_graveyard(&e, target);
        assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
        assert_in_owner_graveyard(&e, source);
        assert!(e.state.stack.is_empty());
    }

    // A P1-owned permanent controlled by P0 is destroyed into its owner's graveyard (P1), while
    // the sacrificed source goes to its owner's graveyard (P0).
    let mut e = fresh_engine(204_036_110);
    let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
    clear_summoning_sickness(&mut e, source);
    let p0 = e.state.players[0].id;
    let p1 = e.state.players[1].id;
    let foreign_owned = inject_permanent_on_battlefield(&mut e, 1, "manalith");
    change_control(&mut e, foreign_owned, p0);
    assert_eq!(e.state.objects[&foreign_owned].owner, p1);
    assert_eq!(e.state.objects[&foreign_owned].controller, p0);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 6));
    apply_ability(&mut e, 0, source, 1, target_object(foreign_owned))
        .expect("destroy P1-owned P0-controlled artifact");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&foreign_owned].zone, Zone::Graveyard);
    assert_in_owner_graveyard(&e, foreign_owned);
    assert_in_owner_graveyard(&e, source);
    assert!(!e.state.players[0].graveyard.contains(&foreign_owned));
    assert!(e.state.players[0].graveyard.contains(&source));

    // A land is not a legal target and pays no tap/sacrifice/mana.
    let mut e = fresh_engine(204_036_200);
    let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
    clear_summoning_sickness(&mut e, source);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 6));
    assert!(apply_ability(&mut e, 0, source, 1, target_object(land)).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 6));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(!e.state.objects[&source].tapped);
    assert!(e.state.stack.is_empty());

    // Targeting itself is legal at activation, but the source is sacrificed as a cost, so the
    // destroy ability fizzles on resolution.
    let mut e = fresh_engine(204_036_300);
    let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
    clear_summoning_sickness(&mut e, source);
    let bystander = inject_permanent_on_battlefield(&mut e, 0, "manalith");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 6));
    apply_ability(&mut e, 0, source, 1, target_object(source))
        .expect("source is a nonland permanent target at activation");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_in_owner_graveyard(&e, source);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q204_dvana_tendi_untap_permanent_surveil_and_rejections() {
    let mut e = fresh_engine(204_037_001);
    let source = cast_permanent(
        &mut e,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 2, 1),
    );
    clear_summoning_sickness(&mut e, source);
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(4))
    );
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state.objects.get_mut(&bear).expect("bear").tapped = true;
    let witness = inject_permanent_on_battlefield(&mut e, 0, "forest");
    e.state.objects.get_mut(&witness).expect("forest").tapped = true;

    assert!(
        apply_ability(&mut e, 0, source, 0, target_object(source)).is_err(),
        "another target permanent excludes the source"
    );
    assert!(!e.state.objects[&source].tapped);
    assert!(e.state.stack.is_empty());

    apply_ability(&mut e, 0, source, 0, target_object(bear)).expect("untap opponent's permanent");
    resolve_entire_stack_two_player(&mut e);
    assert!(!e.state.objects[&bear].tapped, "target permanent untaps");
    assert!(
        e.state.objects[&witness].tapped,
        "other permanents are untouched"
    );
    assert!(e.state.objects[&source].tapped, "tap cost is paid");

    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    apply_ability(&mut e, 0, source, 1, vec![]).expect("surveil while source is tapped");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&source].tapped);
    let choice = pass_until_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert!(choice.public_reveal.is_none());
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep the looked-at card on top");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);
    assert!(e.state.objects[&source].tapped, "surveil has no tap cost");
    assert!(e.state.pending_resolution.is_none());

    // An untapped target is legal and untap is a no-op; a land is also another permanent.
    let mut e2 = fresh_engine(204_037_002);
    let source2 = cast_permanent(
        &mut e2,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 2, 1),
    );
    clear_summoning_sickness(&mut e2, source2);
    let untapped = inject_creature_with_stats(&mut e2, 0, "grizzly_bears", 2, 2);
    apply_ability(&mut e2, 0, source2, 0, target_object(untapped)).expect("untapped target legal");
    resolve_entire_stack_two_player(&mut e2);
    assert!(!e2.state.objects[&untapped].tapped);
    assert!(e2.state.objects[&source2].tapped);

    let mut e3 = fresh_engine(204_037_003);
    let source3 = cast_permanent(
        &mut e3,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 2, 1),
    );
    clear_summoning_sickness(&mut e3, source3);
    let land = inject_permanent_on_battlefield(&mut e3, 0, "island");
    e3.state.objects.get_mut(&land).expect("island").tapped = true;
    apply_ability(&mut e3, 0, source3, 0, target_object(land)).expect("untap a land");
    resolve_entire_stack_two_player(&mut e3);
    assert!(!e3.state.objects[&land].tapped);

    // Stale target fizzles; underfunded surveil is rejected atomically.
    let mut e4 = fresh_engine(204_037_004);
    let source4 = cast_permanent(
        &mut e4,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 2, 1),
    );
    clear_summoning_sickness(&mut e4, source4);
    let stale = inject_creature_with_stats(&mut e4, 1, "grizzly_bears", 2, 2);
    e4.state.objects.get_mut(&stale).expect("stale").tapped = true;
    apply_ability(&mut e4, 0, source4, 0, target_object(stale)).expect("activate untap");
    move_permanent_to_graveyard(&mut e4, 1, stale);
    resolve_entire_stack_two_player(&mut e4);
    assert!(e4.state.stack.is_empty());
    assert!(e4.state.objects[&source4].tapped);

    let mut underfunded = fresh_engine(204_037_005);
    let source5 = cast_permanent(
        &mut underfunded,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 2, 1),
    );
    give_mana(&mut underfunded, 0, mana(0, 0, 0, 0, 0, 2));
    assert!(apply_ability(&mut underfunded, 0, source5, 1, vec![]).is_err());
    assert_eq!(pool_of(&underfunded, 0), (0, 0, 0, 0, 0, 2));
    assert!(underfunded.state.stack.is_empty());
    assert!(!underfunded.state.objects[&source5].tapped);
}

#[test]
fn q204_coastal_bulwark_defender_island_condition_and_surveil() {
    // Defender forbids attacking.
    let mut e = fresh_engine(204_038_001);
    let bulwark = cast_permanent(&mut e, "coastal_bulwark", mana(0, 0, 0, 0, 0, 2));
    clear_summoning_sickness(&mut e, bulwark);
    assert!(e.effective_has_keyword(bulwark, Keyword::Defender));
    enter_combat(&mut e);
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![bulwark]))
            .is_err(),
        "Defender prohibits attacking"
    );

    // Conditional self modifier: +2/+0 only while its controller controls an Island, binary.
    let mut e = fresh_engine(204_038_002);
    let bulwark = cast_permanent(&mut e, "coastal_bulwark", mana(0, 0, 0, 0, 0, 2));
    let witness = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    assert_eq!(
        (e.effective_power(bulwark), e.effective_toughness(bulwark)),
        (Some(1), Some(3)),
        "no Island: printed 1/3"
    );
    let opponent_island = inject_permanent_on_battlefield(&mut e, 1, "island");
    assert_eq!(
        (e.effective_power(bulwark), e.effective_toughness(bulwark)),
        (Some(1), Some(3)),
        "an opponent's Island does not count"
    );
    let own_island_one = inject_permanent_on_battlefield(&mut e, 0, "island");
    assert_eq!(
        (e.effective_power(bulwark), e.effective_toughness(bulwark)),
        (Some(3), Some(3)),
        "one controlled Island gives +2/+0"
    );
    let own_island_two = inject_permanent_on_battlefield(&mut e, 0, "island");
    assert_eq!(
        (e.effective_power(bulwark), e.effective_toughness(bulwark)),
        (Some(3), Some(3)),
        "the bonus is not per Island"
    );
    assert_eq!(
        (e.effective_power(witness), e.effective_toughness(witness)),
        (Some(2), Some(2)),
        "other creatures are unaffected"
    );
    assert_eq!(e.state.objects[&opponent_island].zone, Zone::Battlefield);
    move_permanent_to_graveyard(&mut e, 0, own_island_one);
    assert_eq!(
        (e.effective_power(bulwark), e.effective_toughness(bulwark)),
        (Some(3), Some(3)),
        "still controls an Island"
    );
    move_permanent_to_graveyard(&mut e, 0, own_island_two);
    assert_eq!(
        (e.effective_power(bulwark), e.effective_toughness(bulwark)),
        (Some(1), Some(3)),
        "losing all Islands removes the bonus"
    );

    // {2}, {T}: Surveil 1 exact cost, private choice, and tap/underfunded rejections.
    let mut e = fresh_engine(204_038_003);
    let bulwark = cast_permanent(&mut e, "coastal_bulwark", mana(0, 0, 0, 0, 0, 2));
    clear_summoning_sickness(&mut e, bulwark);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears"]);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, bulwark, 0, vec![]).expect("activate surveil");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&bulwark].tapped);
    let choice = pass_until_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryLook);
    assert_eq!(choice.candidate_object_ids, vec![top[0]]);
    assert!(choice.public_reveal.is_none());
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put surveilled card into the graveyard");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    assert!(
        apply_ability(&mut e, 0, bulwark, 0, vec![]).is_err(),
        "a tapped source cannot pay the tap cost"
    );
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());

    let mut u = fresh_engine(204_038_004);
    let bulwark = cast_permanent(&mut u, "coastal_bulwark", mana(0, 0, 0, 0, 0, 2));
    clear_summoning_sickness(&mut u, bulwark);
    give_mana(&mut u, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(apply_ability(&mut u, 0, bulwark, 0, vec![]).is_err());
    assert_eq!(pool_of(&u, 0), (0, 0, 0, 0, 0, 1));
    assert!(!u.state.objects[&bulwark].tapped);
    assert!(u.state.stack.is_empty());
}

#[test]
fn q204_activated_abilities_reject_underfunded_and_tapped_sources_atomically() {
    // House Guildmage: both abilities require {T} and their exact blue/black mana.
    let mut e = fresh_engine(204_039_001);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(apply_ability(&mut e, 0, mage, 0, target_object(creature)).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(!e.state.objects[&mage].tapped);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&mage].zone, Zone::Battlefield);
    let mut e = fresh_engine(204_039_002);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    e.state.objects.get_mut(&mage).expect("mage").tapped = true;
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 1));
    assert!(apply_ability(&mut e, 0, mage, 0, target_object(creature)).is_err());
    assert_eq!(pool_of(&e, 0), (0, 1, 0, 0, 0, 1));
    assert!(e.state.objects[&mage].tapped);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&mage].zone, Zone::Battlefield);
    let mut e = fresh_engine(204_039_003);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 1));
    assert!(apply_ability(&mut e, 0, mage, 1, vec![]).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 1, 0, 0, 1));
    assert!(!e.state.objects[&mage].tapped);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&mage].zone, Zone::Battlefield);
    let mut e = fresh_engine(204_039_004);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    e.state.objects.get_mut(&mage).expect("mage").tapped = true;
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    assert!(apply_ability(&mut e, 0, mage, 1, vec![]).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 1, 0, 0, 2));
    assert!(e.state.objects[&mage].tapped);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&mage].zone, Zone::Battlefield);

    // Lunatic Pandora: both abilities pay tap; the second also pays sacrifice.
    let mut e = fresh_engine(204_039_010);
    let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
    clear_summoning_sickness(&mut e, source);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(apply_ability(&mut e, 0, source, 0, vec![]).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(!e.state.objects[&source].tapped);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    let mut e = fresh_engine(204_039_011);
    let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
    clear_summoning_sickness(&mut e, source);
    let artifact2 = inject_permanent_on_battlefield(&mut e, 0, "manalith");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 5));
    assert!(apply_ability(&mut e, 0, source, 1, target_object(artifact2)).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 5));
    assert!(!e.state.objects[&source].tapped);
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&artifact2].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    let mut e = fresh_engine(204_039_012);
    let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
    clear_summoning_sickness(&mut e, source);
    e.state.objects.get_mut(&source).expect("source").tapped = true;
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "manalith");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 6));
    assert!(apply_ability(&mut e, 0, source, 0, vec![]).is_err());
    assert!(apply_ability(&mut e, 0, source, 1, target_object(artifact)).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 6));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    // D'Vana Tendi: tapped source cannot pay the untap ability's {T} cost.
    let mut e = fresh_engine(204_039_020);
    let source = cast_permanent(
        &mut e,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 2, 1),
    );
    clear_summoning_sickness(&mut e, source);
    e.state.objects.get_mut(&source).expect("source").tapped = true;
    let other = inject_permanent_on_battlefield(&mut e, 0, "forest");
    assert!(apply_ability(&mut e, 0, source, 0, target_object(other)).is_err());
    assert!(e.state.objects[&source].tapped);
    assert!(e.state.stack.is_empty());

    // Coastal Bulwark: {2}, {T} and House Guildmage underfunded checks already covered; confirm
    // the Bulwark's source stays untapped after its underfunded rejection (checked in its own
    // scenario) and that a tapped source rejects without paying any mana here as well.
    let mut e = fresh_engine(204_039_030);
    let source = cast_permanent(&mut e, "coastal_bulwark", mana(0, 0, 0, 0, 0, 2));
    clear_summoning_sickness(&mut e, source);
    e.state.objects.get_mut(&source).expect("source").tapped = true;
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    assert!(apply_ability(&mut e, 0, source, 0, vec![]).is_err());
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q204_targeted_activated_abilities_reject_empty_and_player_targets_atomically() {
    // House Guildmage: {1}{U}, {T}: target creature skips its controller's next untap step.
    let mut e = fresh_engine(204_040_001);
    let mage = cast_permanent(&mut e, "house_guildmage", mana(0, 1, 1, 0, 0, 0));
    clear_summoning_sickness(&mut e, mage);
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 1));
    let player_target = explicit_player_target(e.state.players[1].id);
    for targets in [vec![], player_target] {
        assert!(
            apply_ability(&mut e, 0, mage, 0, targets).is_err(),
            "House Guildmage requires a creature target"
        );
        assert_eq!(pool_of(&e, 0), (0, 1, 0, 0, 0, 1));
        assert!(!e.state.objects[&mage].tapped);
        assert_eq!(e.state.objects[&mage].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }

    // Lunatic Pandora: {6}, {T}, Sacrifice: destroy target nonland permanent.
    let mut e = fresh_engine(204_040_002);
    let source = cast_permanent(&mut e, "lunatic_pandora", mana(0, 0, 0, 0, 0, 1));
    clear_summoning_sickness(&mut e, source);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 6));
    let player_target = explicit_player_target(e.state.players[1].id);
    for targets in [vec![], player_target] {
        assert!(
            apply_ability(&mut e, 0, source, 1, targets).is_err(),
            "Lunatic Pandora requires a nonland permanent target"
        );
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 6));
        assert!(!e.state.objects[&source].tapped);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(!e.state.players[0].graveyard.contains(&source));
        assert!(e.state.stack.is_empty());
    }

    // D'Vana Tendi: {T}: untap another target permanent.
    let mut e = fresh_engine(204_040_003);
    let source = cast_permanent(
        &mut e,
        "dvana_tendi,_optimistic_ensign",
        mana(0, 0, 0, 0, 2, 1),
    );
    clear_summoning_sickness(&mut e, source);
    let player_target = explicit_player_target(e.state.players[1].id);
    for targets in [vec![], player_target] {
        assert!(
            apply_ability(&mut e, 0, source, 0, targets).is_err(),
            "D'Vana Tendi requires another target permanent"
        );
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
        assert!(!e.state.objects[&source].tapped);
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty());
    }
}
