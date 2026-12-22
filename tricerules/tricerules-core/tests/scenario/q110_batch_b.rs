//! Actual-card scenarios for the queue-v110 `flashback sorceries` family:
//! Abandon the Post, Nightbird's Clutches, Scour All Possibilities and Shattered Perception.
//!
//! Expectations are printed Oracle values. CR 702.34a-d governs the graveyard alternative cost: the
//! printed flashback cost replaces only the mana cost, the mana value stays the printed one, and the
//! card is exiled instead of going anywhere else as the spell leaves the stack. CR 115.1/601.2c choose
//! targets at cast time, CR 509.1b is the blocking restriction, CR 701.22a-b is scry, CR 121.1 is draw
//! and CR 608.2b makes a stale target fizzle.
//!
//! The family's shared typed entry is `flashback_cost` plus exactly one shipped spell payload. Each
//! member's payload is asserted separately: the two combat-restriction sorceries against a real block
//! offer list, the scry-then-draw against the library order, and the hand exchange against the exact
//! discard/draw counts.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, BlockPair, CastMethod, CastSpell, RuledCommand, TargetRef,
};

struct Case {
    id: &'static str,
    mana: ManaGift,
    flashback_mana: ManaGift,
    mana_value: u32,
    card_type: &'static str,
}

fn cases() -> [Case; 4] {
    [
        Case {
            id: "abandon_the_post",
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            flashback_mana: ManaGift {
                r: 1,
                c: 3,
                ..Default::default()
            },
            mana_value: 2,
            card_type: "Sorcery",
        },
        Case {
            id: "nightbirds_clutches",
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            flashback_mana: ManaGift {
                r: 1,
                c: 3,
                ..Default::default()
            },
            mana_value: 2,
            card_type: "Sorcery",
        },
        Case {
            id: "scour_all_possibilities",
            mana: ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
            flashback_mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            mana_value: 2,
            card_type: "Sorcery",
        },
        Case {
            id: "shattered_perception",
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            flashback_mana: ManaGift {
                r: 1,
                c: 5,
                ..Default::default()
            },
            mana_value: 3,
            card_type: "Sorcery",
        },
    ]
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn gift(m: &ManaGift) -> ManaGift {
    *m
}

fn flashback_cast(spell: u32, targets: Vec<TargetRef>, generation: u64) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets,
            ..Default::default()
        })),
    }
}

/// Drive a cast spell to completion, answering a parked scry by keeping every looked-at card on top in
/// its current order. A scry-then-draw Program parks its choice while the spell is still on the stack,
/// so a plain `resolve_entire_stack_two_player` would spin on the blocked priority pass.
fn resolve_spell_answering_scry(e: &mut GameEngine, player: i32) {
    // First pass cycle: resolutions up to the scry run, and the choice parks.
    let batch = pass_both_players_with_batch(e);
    let Some(choice) = find_resolution_choice(&batch) else {
        resolve_entire_stack_two_player(e);
        return;
    };
    let candidates = choice.candidate_object_ids.clone();
    let batch = e
        .apply_scenario_command(player, &submit_resolution_choice(vec![]))
        .unwrap_or_else(|error| panic!("keep the looked-at cards on top: {error:?}"));
    if let Some(order) = find_resolution_choice(&batch) {
        assert!(order.ordered, "the top-order prompt is an ordered choice");
        assert_eq!(
            order.candidate_object_ids, candidates,
            "the order prompt offers the same kept cards"
        );
        let mut restore = candidates.clone();
        restore.reverse();
        let batch = e
            .apply_scenario_command(player, &submit_resolution_choice(restore))
            .unwrap_or_else(|error| panic!("submit the original top order: {error:?}"));
        if find_resolution_choice(&batch).is_some() {
            panic!("the scry offered more than two prompts");
        }
    }
    // The resume finishes the printed tail (the draw) and the spell leaves the stack.
    resolve_entire_stack_two_player(e);
}

fn advance_main1_to_declare_attackers(e: &mut GameEngine) {
    // Use the real active/other players: this helper also runs after a turn has been handed over.
    let active = e.state.active_player_id();
    let other = e
        .state
        .players
        .iter()
        .map(|player| player.id)
        .find(|id| *id != active)
        .expect("two players");
    e.apply_scenario_command(active, &primitive_yield())
        .expect("advance to beginning of combat");
    e.apply_scenario_command(active, &pass())
        .expect("active player passes");
    e.apply_scenario_command(other, &pass())
        .expect("defending player passes");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

#[test]
fn q110_flashback_sorceries_cast_from_hand_at_the_exact_printed_cost() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(110_020_000 + index as u64);
        give_mana(&mut e, 0, gift(&case.mana));
        let spell = inject_card_into_hand(&mut e, 0, case.id);
        let hand_slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: the printed mana cost is debited exactly",
            case.id
        );
        resolve_spell_answering_scry(&mut e, 0);
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Graveyard,
            "{}: a hand cast goes to the graveyard",
            case.id
        );
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("{}: registered", case.id));
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost.mana_value(),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
        assert_eq!(face.types, [case.card_type], "{}: printed type", case.id);
    }
}

#[test]
fn q110_flashback_sorceries_flash_back_pay_the_alternative_cost_and_exile() {
    // CR 702.34a-d and the pinned 2021-03-19 rulings: the card is cast from the graveyard by paying
    // the alternative cost, the stack spell's mana value is the printed one, and the card is exiled
    // when it leaves the stack. The card is placed in the graveyard without ever being cast, which is
    // the pinned "even if it was somehow put into your graveyard without having been cast" case.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(110_021_000 + index as u64);
        let spell = inject_graveyard_card(&mut e, 0, case.id);
        let generation = e
            .state
            .zone_change_generation
            .get(&spell)
            .copied()
            .unwrap_or(0);
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Graveyard,
            "{}: the card starts in the graveyard without a cast",
            case.id
        );

        give_mana(&mut e, 0, gift(&case.flashback_mana));
        let command = flashback_cast(spell, vec![], generation);
        e.apply_scenario_command(0, &command)
            .unwrap_or_else(|error| panic!("{}: flashback: {error:?}", case.id));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: the printed flashback cost replaces the mana cost exactly",
            case.id
        );
        // The mana value of the stack spell is the printed mana cost, not the alternative cost.
        let [item] = e.state.stack.as_slice() else {
            panic!("{}: the flashback cast is the only stack item", case.id);
        };
        assert_eq!(
            e.characteristics(item.id)
                .map(|characteristics| characteristics.mana_value),
            Some(case.mana_value),
            "{}: the stack spell's mana value is the printed one",
            case.id
        );
        resolve_spell_answering_scry(&mut e, 0);
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Exile,
            "{}: CR 702.34a exiles a spell cast with flashback",
            case.id
        );
        assert!(
            !e.state.players[0].has_lost,
            "{}: the printed resolution completed without a library loss",
            case.id
        );
        assert!(
            e.apply_scenario_command(0, &command).is_err(),
            "{}: an exiled flashback card cannot be cast again",
            case.id
        );
    }

    // The hand-cast leg still goes to the graveyard, so the exile is specific to flashback.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(110_021_500 + index as u64);
        give_mana(&mut e, 0, gift(&case.mana));
        let spell = inject_card_into_hand(&mut e, 0, case.id);
        let hand_slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
            .unwrap_or_else(|error| panic!("{}: hand cast: {error:?}", case.id));
        resolve_spell_answering_scry(&mut e, 0);
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Graveyard,
            "{}: a hand cast is not exiled",
            case.id
        );
    }
}

#[test]
fn q110_flashback_sorceries_sorcery_timing_still_applies_to_flashback() {
    // The pinned 2021-03-19 ruling: "You must still follow any timing restrictions and permissions
    // ... you can cast a sorcery using flashback only when you could normally cast a sorcery."
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(110_022_000 + index as u64);
        give_mana(&mut e, 0, gift(&case.mana));
        let spell = inject_card_into_hand(&mut e, 0, case.id);
        let hand_slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
            .expect("first cast on the controller's own turn");
        resolve_spell_answering_scry(&mut e, 0);
        let generation = e.state.zone_change_generation[&spell];

        // Hand the turn over, then attempt the flashback cast during the opponent's main phase.
        end_active_turn(&mut e, 0);
        pass_both_players(&mut e);
        pass_both_players(&mut e);
        e.apply_scenario_command(e.state.players[1].id, &pass())
            .expect("opponent passes priority");
        assert_eq!(
            e.state.turn_step,
            TurnStep::Main1,
            "{}: the off-turn observation happens in the opponent's main phase",
            case.id
        );
        give_mana(&mut e, 0, gift(&case.flashback_mana));
        let command = flashback_cast(spell, vec![], generation);
        assert!(
            e.apply_scenario_command(0, &command).is_err(),
            "{}: a sorcery cannot be flashback-cast on the opponent's turn",
            case.id
        );
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Graveyard,
            "{}: the rejected flashback cast leaves the card in the graveyard",
            case.id
        );
    }
}

const RESTRICTION_CARDS: [&str; 2] = ["abandon_the_post", "nightbirds_clutches"];

/// Cast `case_id` at `targets`, then drive the spell to completion. Returns the spell object.
fn cast_restriction(e: &mut GameEngine, case_id: &str, targets: Vec<TargetRef>) -> u32 {
    let spell = inject_card_into_hand(e, 0, case_id);
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    let hand_slot = hand_index_for_card(e, 0, case_id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, targets))
        .unwrap_or_else(|error| panic!("{case_id}: cast: {error:?}"));
    resolve_entire_stack_two_player(e);
    spell
}

/// Advance to the defender's block declaration with `attackers` declared.
fn attack_and_reach_blockers(e: &mut GameEngine, attackers: &[u32]) {
    for attacker in attackers {
        e.state
            .objects
            .get_mut(attacker)
            .expect("attacker")
            .summoning_sick = false;
    }
    advance_main1_to_declare_attackers(e);
    e.apply_scenario_command(0, &declare_attackers(attackers.to_vec()))
        .expect("declare attackers");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
}

#[test]
fn q110_flashback_sorceries_restriction_payloads_apply_to_each_chosen_creature() {
    // Both cards print "Up to two target creatures can't block this turn." The chosen creatures are
    // the would-be BLOCKERS, so the observable is the defender's block offer list.
    for (index, case_id) in RESTRICTION_CARDS.into_iter().enumerate() {
        // Zero targets: legal, and no creature is restricted.
        let mut e = engine(110_023_000 + index as u64);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let unmodified = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let spell = cast_restriction(&mut e, case_id, vec![]);
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Graveyard,
            "{case_id}: a zero-target cast still resolves"
        );
        attack_and_reach_blockers(&mut e, &[attacker]);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == attacker && pair.blocker_id == unmodified),
            "{case_id}: a zero-target cast installs no restriction"
        );

        // Two targets: both chosen creatures are removed from the offer list while an unmodified
        // creature on the same side stays offered.
        let mut e = engine(110_023_100 + index as u64);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let chosen_one = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let chosen_two = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
        let unmodified = inject_creature_on_battlefield(&mut e, 1, "craw_wurm");
        cast_restriction(
            &mut e,
            case_id,
            [target_object(chosen_one), target_object(chosen_two)].concat(),
        );
        attack_and_reach_blockers(&mut e, &[attacker]);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == attacker && pair.blocker_id == unmodified),
            "{case_id}: positive control, the unchosen creature can block"
        );
        for chosen in [chosen_one, chosen_two] {
            assert!(
                !legal
                    .legal_block_pairs
                    .iter()
                    .any(|pair| pair.attacker_id == attacker && pair.blocker_id == chosen),
                "{case_id}: both chosen creatures cannot block"
            );
            assert!(
                e.apply_scenario_command(
                    1,
                    &declare_blockers(vec![BlockPair {
                        attacker_id: attacker,
                        blocker_id: chosen,
                    }]),
                )
                .is_err(),
                "{case_id}: the engine rejects the chosen blocker"
            );
        }
    }
}

#[test]
fn q110_flashback_sorceries_restriction_rejects_a_noncreature_target() {
    // CR 115.1: the printed target is a creature, so a noncreature permanent is illegal at cast.
    for (index, case_id) in RESTRICTION_CARDS.into_iter().enumerate() {
        let definition = tricerules_cards::registry::global()
            .get(case_id)
            .unwrap_or_else(|| {
                panic!("{case_id}: registered, so the rejection is about the target")
            });
        assert!(
            !definition.primary_face().spell_effect.is_empty(),
            "{case_id}: the restriction instruction the target legality belongs to exists"
        );
        let mut e = engine(110_023_500 + index as u64);
        let artifact = inject_permanent_on_battlefield(&mut e, 0, "manalith");
        inject_card_into_hand(&mut e, 0, case_id);
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        );
        let hand_slot = hand_index_for_card(&e, 0, case_id);
        e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(artifact)))
            .expect_err("a noncreature permanent is not a legal target");
        assert_eq!(
            e.state.objects[&artifact].zone,
            Zone::Battlefield,
            "{case_id}: the rejected cast leaves the permanent alone"
        );
    }
}

#[test]
fn q110_flashback_sorceries_restriction_keeps_the_remaining_target_when_one_leaves() {
    // CR 608.2b: only the departed target becomes illegal; the surviving chosen creature is still
    // restricted and the spell still resolves.
    for (index, case_id) in RESTRICTION_CARDS.into_iter().enumerate() {
        let mut e = engine(110_023_700 + index as u64);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let kept = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let departed = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
        let unmodified = inject_creature_on_battlefield(&mut e, 1, "craw_wurm");
        let spell = inject_card_into_hand(&mut e, 0, case_id);
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        );
        let hand_slot = hand_index_for_card(&e, 0, case_id);
        e.apply_scenario_command(
            0,
            &cast_spell(
                hand_slot,
                [target_object(kept), target_object(departed)].concat(),
            ),
        )
        .expect("cast at both creatures");
        move_permanent_to_graveyard(&mut e, 1, departed);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Graveyard,
            "{case_id}: the spell still resolves with one legal target"
        );
        attack_and_reach_blockers(&mut e, &[attacker]);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            !legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == attacker && pair.blocker_id == kept),
            "{case_id}: the surviving chosen creature stays restricted"
        );
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == attacker && pair.blocker_id == unmodified),
            "{case_id}: positive control, the unchosen creature can block"
        );
    }
}

#[test]
fn q110_flashback_sorceries_restriction_expires_at_cleanup() {
    // CR 611.2a/514.2: the restriction lasts only until end of turn. Assert it through the engine's
    // published rules annotation, which drops the "Can't block" label once the cleanup has passed.
    for (index, case_id) in RESTRICTION_CARDS.into_iter().enumerate() {
        let mut e = engine(110_023_900 + index as u64);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        cast_restriction(&mut e, case_id, target_object(own));
        assert!(
            zone_view_rules_annotation_labels(&mut e, 0, own)
                .iter()
                .any(|label| label == "Can't block"),
            "{case_id}: the restriction is live on the cast turn"
        );

        // End player 0's turn; the opponent's fresh main phase is after the cleanup, so the label is
        // gone. Two cleanups are not needed: the effect has a until-end-of-turn duration.
        end_active_turn(&mut e, 0);
        pass_both_players(&mut e);
        pass_both_players(&mut e);
        e.apply_scenario_command(e.state.players[1].id, &pass())
            .expect("opponent passes priority");
        assert_eq!(
            e.state.turn_step,
            TurnStep::Main1,
            "{case_id}: the observation is on the next turn's main phase"
        );
        assert!(
            !zone_view_rules_annotation_labels(&mut e, 0, own)
                .iter()
                .any(|label| label == "Can't block"),
            "{case_id}: the restriction expired at cleanup"
        );
    }
}

#[test]
fn q110_flashback_sorceries_scry_payload_looks_at_two_and_draws_the_next() {
    // Scour All Possibilities: scry 2, then draw a card. The printed order is observable: with both
    // looked-at cards kept in their current order, the draw takes the card that was already on top.
    let mut e = engine(110_025_000);
    let top = inject_library_card(&mut e, 0, "forest");
    let second = inject_library_card(&mut e, 0, "forest");
    let third = inject_library_card(&mut e, 0, "mountain");
    // Put the three on top in a known order: third, second, top.
    for object in [top, second, third] {
        e.state.players[0]
            .library
            .retain(|candidate| *candidate != object);
    }
    e.state.players[0].library.push_front(top);
    e.state.players[0].library.push_front(second);
    e.state.players[0].library.push_front(third);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let spell = inject_card_into_hand(&mut e, 0, "scour_all_possibilities");
    let hand_slot = hand_index_for_card(&e, 0, "scour_all_possibilities");
    let hand_before = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .expect("cast the scry cantrip");
    // The scry parks while the spell is still on the stack, so the published batch comes from the
    // pass cycle itself rather than the last accepted activation batch.
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("the scry choice is published");
    assert_eq!(
        choice.candidate_object_ids,
        vec![third, second],
        "scry 2 looks at exactly the top two cards"
    );
    // The looked-at cards are private to the deciding player: the opponent sees no reveal.
    assert!(
        e.state.pending_resolution.is_some(),
        "the scry parks before the draw"
    );
    assert_eq!(
        e.state
            .pending_resolution
            .as_ref()
            .expect("pending scry")
            .deciding_player,
        e.state.players[0].id,
        "the controller makes the private choice"
    );
    assert!(
        choice.public_reveal.is_none(),
        "scry publishes no public reveal receipt"
    );
    assert_eq!(
        choice.candidate_object_ids.len(),
        2,
        "scry 2 looks at exactly two cards"
    );
    // Bottom both: nothing stays on top, so no ordering prompt follows and the draw takes the third.
    let batch = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![third, second]))
        .expect("put both looked-at cards on the bottom");
    assert!(
        find_resolution_choice(&batch).is_none(),
        "nothing was kept, so no order is owed"
    );
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Graveyard,
        "the resolved scry cantrip goes to the graveyard"
    );
    assert!(
        e.state.players[0].hand.contains(&top),
        "the draw comes from the card beneath the looked-at pair"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the spell left the hand and exactly one card was drawn"
    );
}

#[test]
fn q110_flashback_sorceries_hand_exchange_discards_every_card_then_draws_that_many() {
    // Shattered Perception: discard the whole hand, then draw that many. Two different hand sizes,
    // including a hand of exactly the spell, prove the draw count follows the discard rather than a
    // hardcoded number.
    for (index, seeded) in [4usize, 0].into_iter().enumerate() {
        let mut e = engine(110_026_000 + index as u64);
        // Empty the random opening hand into the library so the hand size under test is exact.
        let opening: Vec<u32> = e.state.players[0].hand.drain(..).collect();
        for id in opening {
            e.state.objects.get_mut(&id).expect("opening card").zone = Zone::Library;
            e.state.players[0].library.push_back(id);
        }
        for card in ["forest", "island", "mountain", "plains"]
            .into_iter()
            .take(seeded)
        {
            inject_card_into_hand(&mut e, 0, card);
        }
        inject_card_into_hand(&mut e, 0, "shattered_perception");
        let hand_at_resolution = e.state.players[0].hand.len() - 1;
        assert_eq!(
            hand_at_resolution, seeded,
            "leg {index}: exactly the seeded hand plus the spell"
        );
        let library_before = e.state.players[0].library.len();
        let graveyard_before = e.state.players[0].graveyard.len();
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
        );
        let spell = e.state.players[0]
            .hand
            .iter()
            .copied()
            .find(|id| e.state.objects[id].card_id == "shattered_perception")
            .expect("the injected sorcery is in hand");
        let hand_slot = hand_index_for_card(&e, 0, "shattered_perception");
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
            .expect("cast the hand exchange");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Graveyard,
            "leg {index}: the resolved sorcery goes to the graveyard"
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_at_resolution,
            "leg {index}: the whole hand was discarded and exactly that many cards were drawn"
        );
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - hand_at_resolution,
            "leg {index}: exactly the discarded count was drawn"
        );
        assert_eq!(
            e.state.players[0].graveyard.len(),
            graveyard_before + hand_at_resolution + 1,
            "leg {index}: the discarded cards plus the resolved spell are in the graveyard"
        );
    }
}
