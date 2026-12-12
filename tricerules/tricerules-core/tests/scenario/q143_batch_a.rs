//! Actual-card scenarios for the queue-v143 three-family batch:
//!
//! * `q143-01-unblockable-cant-block`: Changeling Outcast, Inkfathom Infiltrator, Tormented Soul;
//! * `q143-02-target-player-discard`: Mind Ravel, Skull Fracture, Unhinge;
//! * `q143-03-tap-target-player-lose-life`: Blightspeaker, Cackling Imp, Onyx Goblet.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 702.73a (changeling), 107.4d (hybrid payment), 509.1b (block declaration legality),
//! 115.1 (one player target), 701.9 (discard), 603.7a-d/503.1 (next-upkeep delayed trigger),
//! 702.34a-d (flashback), 121.1 (draw), 602.1/602.2 and 107.5 ({T} activation), 118.3 (cost paid
//! on activation), 119.3 (life loss is not damage), 701.23/701.24 (filtered search and shuffle).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, RuledCommand};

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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

// ── 01 unblockable and can't block ────────────────────────────────────────

fn restriction_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("swamp", &[card, "grizzly_bears"]),
        deck_with("swamp", &[card, "grizzly_bears"]),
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

fn attack_and_reach_blockers(e: &mut GameEngine, attackers: Vec<u32>) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(attackers))
        .expect("declare attackers");
    pass_both_players(e);
}

const UNBLOCKABLE_CARDS: [&str; 3] = [
    "changeling_outcast",
    "inkfathom_infiltrator",
    "tormented_soul",
];

#[test]
fn q143_unblockable_canary_simplest_tormented_soul_is_unblockable_and_cannot_block() {
    let mut e = restriction_engine(143_010_001, "tormented_soul");
    let source = move_ready_to_battlefield(&mut e, 1, "tormented_soul");
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 1, source),
        vec!["Can't block", "Can't be blocked"],
        "both printed restrictions are published"
    );
    assert_eq!(e.effective_power(source), Some(1));
    assert_eq!(e.effective_toughness(source), Some(1));

    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let ordinary = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    attack_and_reach_blockers(&mut e, vec![attacker]);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == source),
        "a creature that can't block is never offered as a blocker"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == ordinary),
        "an ordinary creature is still offered"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: source,
            }]),
        )
        .is_err(),
        "the engine rejects the forbidden block"
    );
}

#[test]
fn q143_unblockable_canary_hardest_changeling_outcast_keeps_every_creature_type() {
    let mut e = restriction_engine(143_010_002, "changeling_outcast");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            b: 1,
            ..Default::default()
        }),
    );
    let slot = inject_card_into_hand(&mut e, 0, "changeling_outcast");
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("the injected copy is in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
        .expect("cast Changeling Outcast");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&slot].zone, Zone::Battlefield);

    let characteristics = e.characteristics(slot).expect("characteristics");
    for creature_type in [
        "Goblin",
        "Elf",
        "Dragon",
        "Soldier",
        "Zombie",
        "Merfolk",
        "Beast",
        "Shapeshifter",
    ] {
        assert!(
            characteristics.has_type(creature_type),
            "changeling grants {creature_type}"
        );
    }
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, slot),
        vec!["Can't block", "Can't be blocked"],
        "the printed restriction rides on the same card"
    );
    assert_eq!(e.effective_power(slot), Some(1));
    assert_eq!(e.effective_toughness(slot), Some(1));
}

#[test]
fn q143_unblockable_cards_are_never_offered_or_accepted_as_blockers() {
    for (index, id) in UNBLOCKABLE_CARDS.into_iter().enumerate() {
        let mut e = restriction_engine(143_011_000 + index as u64, id);
        let restricted = move_ready_to_battlefield(&mut e, 1, id);
        let ordinary = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        attack_and_reach_blockers(&mut e, vec![attacker]);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            !legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.blocker_id == restricted),
            "{id}: not offered as a blocker"
        );
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.blocker_id == ordinary),
            "{id}: an ordinary creature remains a legal blocker"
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
            "{id}: the engine rejects the forbidden block"
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: ordinary,
            }]),
        )
        .expect("the ordinary block is accepted");
    }
}

#[test]
fn q143_unblockable_cards_are_never_offered_or_accepted_as_blocked() {
    for (index, id) in UNBLOCKABLE_CARDS.into_iter().enumerate() {
        let mut e = restriction_engine(143_012_000 + index as u64, id);
        let restricted = move_ready_to_battlefield(&mut e, 0, id);
        let ordinary = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        attack_and_reach_blockers(&mut e, vec![restricted, ordinary]);
        let legal = &e.initial_response_batch().legal_by_player[&1];
        assert!(
            !legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == restricted),
            "{id}: the unblockable attacker is never offered to the blocker"
        );
        assert!(
            legal
                .legal_block_pairs
                .iter()
                .any(|pair| pair.attacker_id == ordinary),
            "{id}: an ordinary attacker is still blockable"
        );
        assert!(
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: restricted,
                    blocker_id: blocker,
                }]),
            )
            .is_err(),
            "{id}: the engine rejects a block against the unblockable attacker"
        );
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: ordinary,
                blocker_id: blocker,
            }]),
        )
        .expect("the ordinary attacker is still blocked");
    }
}

#[test]
fn q143_unblockable_inkfathom_infiltrator_casts_with_either_hybrid_color() {
    for (index, (blue, black)) in [(2, 0), (0, 2), (1, 1)].into_iter().enumerate() {
        let decks = Some(vec![
            deck_with("island", &["inkfathom_infiltrator"]),
            deck_with("forest", &[]),
        ]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            143_013_000 + index as u64,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        advance_to_main1_from_game_start(&mut e);
        give_mana(
            &mut e,
            0,
            gift(&ManaGift {
                u: blue,
                b: black,
                ..Default::default()
            }),
        );
        let slot = inject_card_into_hand(&mut e, 0, "inkfathom_infiltrator");
        let hand_slot = e.state.players[0]
            .hand
            .iter()
            .position(|oid| *oid == slot)
            .expect("the injected copy is in hand");
        e.apply_scenario_command(0, &cast_spell(hand_slot, vec![]))
            .unwrap_or_else(|error| panic!("hybrid {blue}U/{black}B: {error}"));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{blue}U/{black}B: the printed two hybrid symbols are paid"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&slot].zone, Zone::Battlefield);
        assert_eq!(e.effective_power(slot), Some(2));
        assert_eq!(e.effective_toughness(slot), Some(1));
        assert_eq!(
            zone_view_rules_annotation_labels(&mut e, 0, slot),
            vec!["Can't block", "Can't be blocked"],
            "the restriction applies whichever color paid"
        );
    }
}

// ── 02 target player discards a card ──────────────────────────────────────

fn discard_engine(seed: u64) -> GameEngine {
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
    let hand = std::mem::take(&mut e.state.players[0].hand);
    e.state.players[0].library.extend(hand);
    let hand = std::mem::take(&mut e.state.players[1].hand);
    e.state.players[1].library.extend(hand);
    e
}

fn opponent_cards(e: &mut GameEngine, count: usize) -> Vec<u32> {
    ["plains", "island", "swamp", "mountain"][..count]
        .iter()
        .map(|card| inject_card_into_hand(e, 1, card))
        .collect()
}

fn cast_discard(e: &mut GameEngine, id: &str, mana: ManaGift, target: i32) -> RuledEventBatch {
    give_mana(e, 0, gift(&mana));
    inject_card_into_hand(e, 0, id);
    let hand_slot = hand_index_for_card(e, 0, id);
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_player(target)))
        .unwrap_or_else(|error| panic!("cast {id}: {error}"));
    assert_eq!(pool(e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
    pass_both_players_with_batch(e)
}

fn choose_discard(
    e: &mut GameEngine,
    batch: &RuledEventBatch,
    chosen: u32,
) -> ResolutionChoiceRequired {
    let offer = find_resolution_choice(batch).expect("the targeted player chooses from a hand");
    assert!(
        offer.candidate_object_ids.contains(&chosen),
        "the chosen card is a legal hand card"
    );
    e.apply_scenario_command(
        offer.deciding_player_id,
        &submit_resolution_choice(vec![chosen]),
    )
    .expect("the affected player chooses the discard");
    offer
}

#[test]
fn q143_discard_canary_simplest_unhinge_discards_one_and_draws() {
    let mut e = discard_engine(143_020_001);
    let cards = opponent_cards(&mut e, 3);
    let library_before = e.state.players[0].library.len();
    let batch = cast_discard(
        &mut e,
        "unhinge",
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
        1,
    );
    let offer = choose_discard(&mut e, &batch, cards[1]);
    assert_eq!(offer.deciding_player_id, 1, "the targeted player decides");
    assert!(
        offer.public_reveal.is_none(),
        "the hand choice is private to its owner"
    );
    assert_eq!(e.state.objects[&cards[1]].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&cards[0]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&cards[2]].zone, Zone::Hand);
    assert_eq!(
        e.state.players[1].hand.len(),
        2,
        "the other two stay in hand"
    );
    assert_eq!(e.state.players[0].hand.len(), 1, "Unhinge draws one card");
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "exactly one card leaves the caster's library"
    );
    assert_eq!(e.state.players[1].life, 20, "discard is not damage");
}

#[test]
fn q143_discard_canary_hardest_mind_ravel_draws_at_the_next_upkeep() {
    let mut e = discard_engine(143_020_002);
    let cards = opponent_cards(&mut e, 1);
    let library_before = e.state.players[0].library.len();
    let batch = cast_discard(
        &mut e,
        "mind_ravel",
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
        1,
    );
    choose_discard(&mut e, &batch, cards[0]);
    assert_eq!(e.state.objects[&cards[0]].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].hand.len(),
        0,
        "the delayed draw has not happened yet"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "no card leaves the library during the spell's resolution"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(
        e.state.active_player_id(),
        1,
        "the next turn belongs to the opponent"
    );
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::Upkeep,
        "the delayed trigger fires at the next upkeep"
    );
    pass_priority_round(&mut e);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        1,
        "the spell's controller draws"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.players[1].hand.len(),
        0,
        "the opponent does not draw"
    );
}

#[test]
fn q143_discard_mind_ravel_still_draws_when_the_target_has_no_cards() {
    let mut e = discard_engine(143_020_003);
    let library_before = e.state.players[0].library.len();
    let batch = cast_discard(
        &mut e,
        "mind_ravel",
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
        1,
    );
    assert!(
        find_resolution_choice(&batch).is_none(),
        "the 2004-10-04 ruling: an empty hand parks no discard choice"
    );
    assert_eq!(e.state.players[0].hand.len(), 0, "no draw yet");
    end_active_turn(&mut e, 0);
    pass_priority_round(&mut e);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        1,
        "the pinned ruling still draws after an empty-hand discard"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
}

#[test]
fn q143_discard_skull_fracture_flashes_back_and_exiles() {
    let mut e = discard_engine(143_020_004);
    let cards = opponent_cards(&mut e, 4);
    let batch = cast_discard(
        &mut e,
        "skull_fracture",
        ManaGift {
            b: 1,
            ..Default::default()
        },
        1,
    );
    choose_discard(&mut e, &batch, cards[0]);
    // The spell is not in hand; find its object by the only card in the graveyard with that id.
    let spell = e.state.players[0]
        .graveyard
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == "skull_fracture")
        .expect("the resolved spell is in the graveyard");
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    let generation = e.state.zone_change_generation[&spell];

    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        }),
    );
    let command = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets: target_player(1),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command)
        .expect("flashback Skull Fracture");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed flashback cost");
    let batch = pass_both_players_with_batch(&mut e);
    choose_discard(&mut e, &batch, cards[1]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&cards[1]].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Exile,
        "CR 702.34a exiles a spell cast with flashback"
    );
    assert!(
        e.apply_scenario_command(0, &command).is_err(),
        "an exiled flashback card cannot be cast again"
    );
}

#[test]
fn q143_discard_cards_scope_the_choice_to_the_targeted_player() {
    let mut e = discard_engine(143_020_005);
    let opponent_hand = opponent_cards(&mut e, 2);
    let own_card = inject_card_into_hand(&mut e, 0, "plains");
    let batch = cast_discard(
        &mut e,
        "unhinge",
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
        0,
    );
    let offer = choose_discard(&mut e, &batch, own_card);
    assert_eq!(
        offer.deciding_player_id, 0,
        "targeting yourself makes you the affected chooser"
    );
    assert_eq!(e.state.objects[&own_card].zone, Zone::Graveyard);
    for card in opponent_hand {
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Hand,
            "the opponent's hand is untouched"
        );
    }
    assert_eq!(e.state.players[0].hand.len(), 1, "Unhinge draws one card");
}

#[test]
fn q143_discard_cards_reject_a_discard_without_the_printed_mana() {
    let mut e = discard_engine(143_020_006);
    let cards = opponent_cards(&mut e, 1);
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        }),
    );
    inject_card_into_hand(&mut e, 0, "unhinge");
    let hand_slot = hand_index_for_card(&e, 0, "unhinge");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand_slot, target_player(1)))
            .is_err(),
        "one generic mana short of the printed {{2}}{{B}}"
    );
    assert_eq!(e.state.objects[&cards[0]].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), 1);
    assert_eq!(
        pool(&e),
        (0, 0, 1, 0, 0, 1),
        "the failed cast spends nothing"
    );
}

// ── 03 tap for target player loses 1 life ─────────────────────────────────

fn life_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![deck_with("swamp", &[card]), deck_with("forest", &[])]);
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

fn untap(e: &mut GameEngine, source: u32) {
    e.state.objects.get_mut(&source).expect("source").tapped = false;
}

#[test]
fn q143_life_canary_simplest_onyx_goblet_targets_either_player() {
    let mut e = life_engine(143_030_001, "onyx_goblet");
    let source = move_ready_to_battlefield(&mut e, 0, "onyx_goblet");
    assert!(
        e.characteristics(source)
            .expect("characteristics")
            .has_type("Artifact"),
        "printed artifact"
    );

    apply_ability(&mut e, 0, source, 0, target_player(1)).expect("activate at the opponent");
    assert!(
        e.state.objects[&source].tapped,
        "the tap cost is paid as the ability is activated"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 19,
        "the targeted opponent loses one"
    );
    assert_eq!(e.state.players[0].life, 20, "the controller loses none");
    assert!(e.state.objects[&source].tapped, "the tap cost was paid");

    untap(&mut e, source);
    apply_ability(&mut e, 0, source, 0, target_player(0)).expect("activate at the controller");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 19,
        "the controller may target themself"
    );
    assert_eq!(e.state.players[1].life, 19, "the opponent loses no more");
}

#[test]
fn q143_life_canary_hardest_blightspeaker_tutors_a_capped_rebel() {
    let mut e = life_engine(143_030_002, "blightspeaker");
    let source = move_ready_to_battlefield(&mut e, 0, "blightspeaker");
    let legal = inject_library_card(&mut e, 0, "ramosian_sergeant");
    let at_cap = inject_library_card(&mut e, 0, "nightwind_glider");
    let above_cap = inject_library_card(&mut e, 0, "ramosian_commander");
    let non_rebel = inject_library_card(&mut e, 0, "grizzly_bears");

    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            c: 4,
            ..Default::default()
        }),
    );
    apply_ability(&mut e, 0, source, 1, vec![]).expect("activate the Rebel tutor");
    assert!(
        e.state.objects[&source].tapped,
        "the tap cost is paid as the tutor is activated"
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{4}} cost");
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("library search choice");
    assert_eq!(choice.deciding_player_id, 0);
    assert!(
        choice.public_reveal.is_none(),
        "the library search is private"
    );
    assert!(choice.candidate_object_ids.contains(&legal), "Rebel mv 1");
    assert!(
        choice.candidate_object_ids.contains(&at_cap),
        "Rebel mv 3 is at the inclusive printed cap"
    );
    assert!(
        !choice.candidate_object_ids.contains(&above_cap),
        "Rebel mv 4 is above the printed cap"
    );
    assert!(
        !choice.candidate_object_ids.contains(&non_rebel),
        "a non-Rebel is not offered"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![legal]))
        .expect("find the legal Rebel");
    assert_eq!(e.state.objects[&legal].zone, Zone::Battlefield);
    assert!(!e.state.objects[&legal].tapped, "enters untapped");
    assert!(e.state.objects[&source].tapped, "the tap cost was paid");
}

#[test]
fn q143_life_blightspeaker_fails_to_find_and_still_shuffles() {
    let mut e = life_engine(143_030_003, "blightspeaker");
    let source = move_ready_to_battlefield(&mut e, 0, "blightspeaker");
    let non_rebel = inject_library_card(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            c: 4,
            ..Default::default()
        }),
    );
    apply_ability(&mut e, 0, source, 1, vec![]).expect("activate the Rebel tutor");
    assert!(
        e.state.objects[&source].tapped,
        "the tap cost is paid even when the search finds nothing"
    );
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("library search choice");
    assert!(
        choice.candidate_object_ids.is_empty(),
        "no registered Rebel is present"
    );
    let batch = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("fail to find");
    assert_eq!(
        e.state.objects[&non_rebel].zone,
        Zone::Library,
        "the non-Rebel stays in the library"
    );
    let logs: Vec<&str> = batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(message)) => {
                Some(message.text.as_str())
            }
            _ => None,
        })
        .collect();
    assert!(
        logs.iter().any(|message| message.contains("finds no card")),
        "CR 701.23b: a filtered search may find nothing"
    );
    assert!(
        logs.iter()
            .any(|message| message.contains("shuffles their library")),
        "CR 701.24: the failed search still shuffles, got {logs:?}"
    );
}

#[test]
fn q143_life_cards_tap_for_the_printed_life_loss_and_keywords() {
    for (index, id) in ["blightspeaker", "cackling_imp", "onyx_goblet"]
        .into_iter()
        .enumerate()
    {
        let mut e = life_engine(143_031_000 + index as u64, id);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        apply_ability(&mut e, 0, source, 0, target_player(1))
            .unwrap_or_else(|error| panic!("{id}: activate: {error}"));
        assert!(
            e.state.objects[&source].tapped,
            "{id}: the tap cost is paid as the ability is activated"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.players[1].life, 19, "{id}: printed one life");
        assert_eq!(e.state.players[0].life, 20, "{id}: controller unchanged");
        assert!(e.state.objects[&source].tapped, "{id}: tap cost");
        if id == "cackling_imp" {
            assert!(
                e.effective_has_keyword(source, Keyword::Flying),
                "printed flying"
            );
        }
    }
}

#[test]
fn q143_life_cards_reject_activation_while_tapped() {
    for (index, id) in ["blightspeaker", "cackling_imp", "onyx_goblet"]
        .into_iter()
        .enumerate()
    {
        let mut e = life_engine(143_032_000 + index as u64, id);
        let source = move_ready_to_battlefield(&mut e, 0, id);
        apply_ability(&mut e, 0, source, 0, target_player(1)).expect("first activation");
        assert!(
            e.state.objects[&source].tapped,
            "{id}: tap cost paid at activation"
        );
        assert!(
            apply_ability(&mut e, 0, source, 0, target_player(1)).is_err(),
            "{id}: a tapped permanent cannot pay the tap cost while the first ability is on the stack"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.players[1].life, 19, "{id}");
        assert!(
            apply_ability(&mut e, 0, source, 0, target_player(1)).is_err(),
            "{id}: the permanent remains tapped after resolution"
        );
        assert_eq!(e.state.players[1].life, 19, "{id}: no second loss");
    }
}

#[test]
fn q143_life_blightspeaker_rejects_activation_without_the_printed_mana() {
    let mut e = life_engine(143_033_001, "blightspeaker");
    let source = move_ready_to_battlefield(&mut e, 0, "blightspeaker");
    let legal = inject_library_card(&mut e, 0, "ramosian_sergeant");
    give_mana(
        &mut e,
        0,
        gift(&ManaGift {
            c: 3,
            ..Default::default()
        }),
    );
    assert!(
        apply_ability(&mut e, 0, source, 1, vec![]).is_err(),
        "one generic mana short of the printed {{4}}"
    );
    assert!(
        !e.state.objects[&source].tapped,
        "a failed activation pays nothing"
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 3), "the pool is unchanged");
    assert_eq!(e.state.objects[&legal].zone, Zone::Library);
}
