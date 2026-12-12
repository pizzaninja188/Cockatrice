//! Actual-card scenarios for the queue-v141 three-family batch:
//!
//! * `q141-01-divided-damage`: Arc Lightning, Flames of the Firebrand, Magic Missile;
//! * `q141-02-graveyard-soft-counter`: Circular Logic, Countervailing Winds,
//!   Rakshasa's Disdain;
//! * `q141-03-cant-block-cantrip`: Demonic Dread, Renegade Tactics, Stun.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/115.3 (targets), 118.12/118.12a (unless-payment), 120.3 (damage), 509.1b (blocking
//! restrictions), 514.2/611.2a (until end of turn), 601.2c-d (targets and division at cast),
//! 608.2b (stale targets), 701.6a (counter), 702.29 (cycling), 702.34 (flashback), 702.35
//! (madness), 702.85 (cascade) and 113.6g (can't be countered).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::AbilitySourceZone;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ActivateAbility, CastMethod, CastSource, CastSpell, ResolutionChoiceDecision, RuledCommand,
    SubmitResolutionChoice, TargetRef,
};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("mountain", &[]), deck_with("island", &[])]);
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

fn cast_from_hand(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, mana);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    e.state.stack.last().expect("spell on stack").id
}

fn spell_target(object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        kind: 0,
        group_index: 0,
        ..Default::default()
    }
}

fn put_on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

fn resolve_declining_offers(e: &mut GameEngine) {
    for _ in 0..32 {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.pending_resolution.is_some() {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(ResolutionChoiceDecision::Decline),
            )
            .expect("decline the optional offer");
            continue;
        }
        if e.state.stack.is_empty() {
            return;
        }
        pass_both_players(e);
    }
    panic!("the stack did not resolve");
}

// ── 01 divided damage ────────────────────────────────────────────────────

#[test]
fn q141_divided_canary_arc_lightning_assigns_declared_damage() {
    let mut e = engine(141_010_001);
    let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let second = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    cast_from_hand(
        &mut e,
        0,
        "arc_lightning",
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
        targets_with_damage(vec![(first, 2), (second, 1)]),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&first].damage, 2, "first target's share");
    assert_eq!(e.state.objects[&second].damage, 1, "second target's share");
    assert_eq!(e.state.objects[&first].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&second].zone, Zone::Battlefield);
}

#[test]
fn q141_divided_members_deal_their_printed_amounts() {
    let cases = [
        (
            "arc_lightning",
            ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            3u32,
        ),
        (
            "flames_of_the_firebrand",
            ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            3u32,
        ),
        (
            "magic_missile",
            ManaGift {
                r: 2,
                c: 1,
                ..Default::default()
            },
            3u32,
        ),
    ];
    for (index, (id, mana, amount)) in cases.into_iter().enumerate() {
        let mut e = engine(141_011_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
        cast_from_hand(
            &mut e,
            0,
            id,
            gift(&mana),
            targets_with_damage(vec![(target, amount)]),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&target].damage, amount,
            "{id}: exactly its printed amount"
        );
    }
}

#[test]
fn q141_divided_one_or_three_cards_reject_four_targets_and_zero_allocation() {
    let mut e = engine(141_012_001);
    let targets: Vec<u32> = (0..4)
        .map(|_| inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9))
        .collect();
    inject_card_into_hand(&mut e, 0, "arc_lightning");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "arc_lightning");
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell(
                slot,
                targets_with_damage(targets.iter().map(|id| (*id, 1)).collect()),
            ),
        )
        .is_err(),
        "CR 601.2d: a one/two/three-target spell cannot take four targets"
    );
    assert!(e.state.stack.is_empty());

    let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let second = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(
            0,
            &cast_spell(slot, targets_with_damage(vec![(first, 0), (second, 3)])),
        )
        .is_err(),
        "CR 601.2d: every target must receive at least one damage"
    );
}

#[test]
fn q141_divided_magic_missile_cannot_be_countered() {
    let mut e = engine(141_014_001);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let spell = cast_from_hand(
        &mut e,
        0,
        "magic_missile",
        ManaGift {
            r: 2,
            c: 1,
            ..Default::default()
        },
        targets_with_damage(vec![(target, 3)]),
    );
    e.apply_scenario_command(0, &pass()).expect("caster passes");
    inject_card_into_hand(&mut e, 1, "counterspell");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let counter = hand_index_for_card(&e, 1, "counterspell");
    e.apply_scenario_command(1, &cast_spell(counter, vec![spell_target(spell)]))
        .expect("counter Magic Missile");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].damage, 3,
        "CR 113.6g: the uncounterable spell still resolves"
    );
    assert!(
        e.state.players[1]
            .graveyard
            .iter()
            .any(|object| e.state.objects[object].card_id == "counterspell"),
        "the counterspell resolved and failed to counter"
    );
}

#[test]
fn q141_divided_stale_target_keeps_the_original_division() {
    let mut e = engine(141_016_001);
    let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let second = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    cast_from_hand(
        &mut e,
        0,
        "arc_lightning",
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
        targets_with_damage(vec![(first, 2), (second, 1)]),
    );
    inject_card_into_hand(&mut e, 0, "unsummon");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let unsummon = hand_index_for_card(&e, 0, "unsummon");
    e.apply_scenario_command(0, &cast_spell(unsummon, vec![spell_target(first)]))
        .expect("return the first target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&first].zone,
        Zone::Hand,
        "the first target left the battlefield"
    );
    assert_eq!(
        e.state.objects[&second].damage, 1,
        "CR 608.2b: the surviving target keeps its original share"
    );
}

// ── 02 graveyard soft counters ───────────────────────────────────────────

fn soft_counter_engine(seed: u64) -> GameEngine {
    let mut e = engine(seed);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
        .expect("cast Lightning Bolt");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e
}

fn cast_soft_counter_over_bolt(
    e: &mut GameEngine,
    id: &str,
    mana: ManaGift,
    graveyard_cards: usize,
) -> (u32, u32) {
    let bolt = e.state.stack.last().expect("Bolt on stack").id;
    for _ in 0..graveyard_cards {
        inject_graveyard_card(e, 1, "forest");
    }
    inject_card_into_hand(e, 1, id);
    give_mana(e, 1, mana);
    let slot = hand_index_for_card(e, 1, id);
    e.apply_scenario_command(1, &cast_spell(slot, vec![spell_target(bolt)]))
        .unwrap_or_else(|error| panic!("cast {id}: {error}"));
    let counter = e.state.stack.last().expect("counter on stack").id;
    (bolt, counter)
}

#[test]
fn q141_counter_canary_rakshasas_disdain_counts_the_graveyard() {
    let mut e = soft_counter_engine(141_020_001);
    let (bolt, counter) = cast_soft_counter_over_bolt(
        &mut e,
        "rakshasas_disdain",
        ManaGift {
            u: 2,
            c: 2,
            ..Default::default()
        },
        3,
    );
    e.apply_scenario_command(1, &pass())
        .expect("counter controller passes");
    let parked = e
        .apply_scenario_command(0, &pass())
        .expect("target controller passes to resolve the counter");
    let choice = find_resolution_choice(&parked).expect("payment choice");
    assert_eq!(
        choice.generic_mana_cost, 3,
        "one generic for each of the three cards in the counter controller's graveyard"
    );
    assert_eq!(
        choice.deciding_player_id, 0,
        "the targeted spell's controller decides"
    );
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the payment");
    assert!(
        e.state.players[0].graveyard.contains(&bolt),
        "the declined spell is countered"
    );
    assert!(
        e.state.players[1].graveyard.contains(&counter),
        "the soft counter resolved into its owner's graveyard"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q141_counter_paying_the_graveyard_count_keeps_the_targeted_spell() {
    for (index, id) in [
        "circular_logic",
        "countervailing_winds",
        "rakshasas_disdain",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = soft_counter_engine(141_021_000 + index as u64);
        let bolt = e.state.stack.last().expect("Bolt on stack").id;
        for _ in 0..2 {
            inject_graveyard_card(&mut e, 1, "forest");
        }
        inject_card_into_hand(&mut e, 1, id);
        give_mana(
            &mut e,
            1,
            ManaGift {
                u: 2,
                c: 2,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&e, 1, id);
        e.apply_scenario_command(1, &cast_spell(slot, vec![spell_target(bolt)]))
            .unwrap_or_else(|error| panic!("{id}: cast: {error}"));
        e.apply_scenario_command(1, &pass())
            .expect("counter controller passes");
        let parked = e
            .apply_scenario_command(0, &pass())
            .expect("target controller passes to resolve the counter");
        let choice = find_resolution_choice(&parked).expect("payment choice");
        assert_eq!(choice.generic_mana_cost, 2, "{id}: two graveyard cards");
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 2,
                ..Default::default()
            },
        );
        submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
            .expect("pay the exact generic amount");
        assert!(
            e.state.stack.iter().any(|item| item.id == bolt),
            "{id}: the targeted spell survives"
        );
        pass_both_players(&mut e);
        assert_eq!(e.state.players[1].life, 17, "{id}: the Bolt still resolves");
    }
}

#[test]
fn q141_counter_countervailing_winds_cycles_for_two() {
    let mut e = engine(141_022_001);
    let card = inject_card_into_hand(&mut e, 0, "countervailing_winds");
    let drawn = put_on_top(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ActivateAbility(ActivateAbility {
                source_object_id: card,
                source_zone: AbilitySourceZone::Hand as i32,
                expected_zone_change_generation: e
                    .state
                    .zone_change_generation
                    .get(&card)
                    .copied()
                    .unwrap_or(0),
                ability_index: 0,
                ..Default::default()
            })),
        },
    )
    .expect("cycle Countervailing Winds");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "cycling discards the card as a cost"
    );
    assert_eq!(
        e.state.objects[&drawn].zone,
        Zone::Hand,
        "cycling draws exactly one"
    );
    assert_eq!(e.state.players[0].hand.len(), hand_before);
}

#[test]
fn q141_counter_circular_logic_casts_for_madness() {
    let mut e = engine(141_023_003);
    let bolt = cast_from_hand(
        &mut e,
        0,
        "lightning_bolt",
        ManaGift {
            r: 1,
            ..Default::default()
        },
        target_player(1),
    );
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    for _ in 0..2 {
        inject_graveyard_card(&mut e, 1, "forest");
    }
    let logic = inject_card_into_hand(&mut e, 1, "circular_logic");
    inject_card_into_hand(&mut e, 1, "thrill_of_possibility");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let thrill_slot = hand_index_for_card(&e, 1, "thrill_of_possibility");
    let logic_slot = hand_index_for_card(&e, 1, "circular_logic");
    e.apply_scenario_command(
        1,
        &cast_spell_with_costs(
            thrill_slot,
            vec![],
            vec![hand_cost_selection(0, logic_slot as u32)],
        ),
    )
    .expect("cast Thrill of Possibility, discarding Circular Logic");
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&logic].zone,
        Zone::Exile,
        "madness exiles the discarded card"
    );
    assert!(
        e.state.pending_resolution.is_some(),
        "the madness offer is pending"
    );
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(1, &madness_code(&e, logic, vec![spell_target(bolt)]))
        .expect("cast Circular Logic for madness");
    let parked = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&parked).expect("payment choice");
    assert_eq!(choice.generic_mana_cost, 2, "two cards in the graveyard");
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the payment");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&bolt),
        "the Bolt was countered by the madness-cast Circular Logic"
    );
    assert!(
        e.state.players[1].graveyard.contains(&logic),
        "the madness spell resolved into the graveyard"
    );
}

#[test]
fn q141_counter_stale_stack_target_fizzles_without_a_payment() {
    let mut e = engine(141_024_001);
    let bolt = cast_from_hand(
        &mut e,
        0,
        "lightning_bolt",
        ManaGift {
            r: 1,
            ..Default::default()
        },
        target_player(1),
    );
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    for _ in 0..2 {
        inject_graveyard_card(&mut e, 1, "forest");
    }
    inject_card_into_hand(&mut e, 1, "rakshasas_disdain");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 2,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 1, "rakshasas_disdain");
    e.apply_scenario_command(1, &cast_spell(slot, vec![spell_target(bolt)]))
        .expect("cast the soft counter");
    e.apply_scenario_command(1, &pass())
        .expect("soft counter controller passes");
    // Counter the Bolt first, so the soft counter's only target is gone.
    inject_card_into_hand(&mut e, 0, "counterspell");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let counter_slot = hand_index_for_card(&e, 0, "counterspell");
    e.apply_scenario_command(0, &cast_spell(counter_slot, vec![spell_target(bolt)]))
        .expect("counter the Bolt");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[0].graveyard.contains(&bolt),
        "the Bolt was countered"
    );
    assert!(
        e.state.players[1]
            .graveyard
            .iter()
            .any(|object| e.state.objects[object].card_id == "rakshasas_disdain"),
        "CR 608.2b: the soft counter fizzled without asking for payment"
    );
    assert_eq!(e.state.players[1].life, 20, "no Bolt damage was dealt");
}

// ── 03 single-target can't block ─────────────────────────────────────────

fn attack_and_reach_blockers(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    pass_both_players(e);
}

#[test]
fn q141_cant_block_canary_stun_locks_and_draws() {
    let mut e = engine(141_030_001);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    cast_from_hand(
        &mut e,
        0,
        "stun",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        vec![spell_target(bear)],
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, bear).contains(&"Can't block".to_string()),
        "the until-end-of-turn restriction is published"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "Stun draws one to replace itself"
    );
    attack_and_reach_blockers(&mut e, attacker);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == other),
        "the unrestricted creature keeps the block step open"
    );
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == bear),
        "the restricted creature is not offered as a blocker"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![tricerules_proto::ruled::v1::BlockPair {
                attacker_id: attacker,
                blocker_id: bear,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden block"
    );
}

#[test]
fn q141_cant_block_cards_apply_the_restriction_and_print_their_riders() {
    let cases = [
        (
            "demonic_dread",
            ManaGift {
                b: 1,
                r: 1,
                c: 1,
                ..Default::default()
            },
            false,
        ),
        (
            "renegade_tactics",
            ManaGift {
                r: 1,
                ..Default::default()
            },
            true,
        ),
        (
            "stun",
            ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            true,
        ),
    ];
    for (index, (id, mana, draws)) in cases.into_iter().enumerate() {
        let mut e = engine(141_031_000 + index as u64);
        let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let hand_before = e.state.players[0].hand.len();
        cast_from_hand(&mut e, 0, id, gift(&mana), vec![spell_target(bear)]);
        resolve_declining_offers(&mut e);
        assert!(
            zone_view_rules_annotation_labels(&mut e, 1, bear).contains(&"Can't block".to_string()),
            "{id}: the restriction is published"
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before + usize::from(draws),
            "{id}: printed draw rider"
        );
    }
}

#[test]
fn q141_cant_block_hardest_demonic_dread_cascades_and_still_restricts() {
    let mut e = engine(141_032_001);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let cheaper = put_on_top(&mut e, 0, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "demonic_dread",
        ManaGift {
            b: 1,
            r: 1,
            c: 1,
            ..Default::default()
        },
        vec![spell_target(bear)],
    );
    // The cascade trigger resolves above Demonic Dread and offers the cheaper nonland.
    pass_both_players(&mut e);
    let offer = e
        .state
        .pending_resolution
        .as_ref()
        .expect("cascade offers the cheaper nonland");
    assert_eq!(offer.deciding_player, 0, "the caster is offered the cast");
    assert_eq!(
        offer.presentation.choice_kind,
        tricerules_proto::ruled::v1::ChoiceKind::SpecialCast,
        "cascade's special cast is the offer kind"
    );
    assert_eq!(
        offer.presentation.candidates,
        vec![cheaper],
        "the prepared cheaper nonland is the only offer"
    );
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the cascade cast");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, bear).contains(&"Can't block".to_string()),
        "the spell still applies its printed restriction after cascade"
    );
}

#[test]
fn q141_cant_block_stale_target_fizzles_and_skips_the_draw() {
    let mut e = engine(141_033_001);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    cast_from_hand(
        &mut e,
        0,
        "renegade_tactics",
        ManaGift {
            r: 1,
            ..Default::default()
        },
        vec![spell_target(bear)],
    );
    // The target leaves before Renegade Tactics resolves.
    inject_card_into_hand(&mut e, 0, "unsummon");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let unsummon = hand_index_for_card(&e, 0, "unsummon");
    e.apply_scenario_command(0, &cast_spell(unsummon, vec![spell_target(bear)]))
        .expect("return the target in response");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "CR 608.2b: the fizzled spell does not draw"
    );
    assert!(
        e.state.players[0]
            .graveyard
            .iter()
            .any(|object| { e.state.objects[object].card_id == "renegade_tactics" }),
        "the fizzled spell went to the graveyard"
    );
}

#[test]
fn q141_cant_block_restriction_expires_at_cleanup() {
    let mut e = engine(141_034_001);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "stun",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        vec![spell_target(bear)],
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(zone_view_rules_annotation_labels(&mut e, 1, bear).contains(&"Can't block".to_string()));
    end_active_turn(&mut e, 0);
    assert!(
        !zone_view_rules_annotation_labels(&mut e, 1, bear).contains(&"Can't block".to_string()),
        "CR 514.2: the until-end-of-turn restriction expired"
    );
}

// ── madness helpers (copied from the reviewed q73/q125 fixtures) ─────────

fn madness_code(e: &GameEngine, oid: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let offer_id = e
        .state
        .pending_resolution
        .as_ref()
        .expect("madness offer")
        .continuation
        .stack()
        .unwrap()
        .item
        .id as u64;
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: ResolutionChoiceDecision::CastSpell as i32,
            cast_spell: Some(CastSpell {
                source: Some(CastSource {
                    location: Some(
                        tricerules_proto::ruled::v1::cast_source::Location::ExileObjectId(oid),
                    ),
                    expected_zone_change_generation: Some(e.state.zone_change_generation[&oid]),
                }),
                cast_method: CastMethod::Madness as i32,
                casting_permission_id: Some(offer_id),
                targets,
                ..Default::default()
            }),
            ..Default::default()
        })),
    }
}
