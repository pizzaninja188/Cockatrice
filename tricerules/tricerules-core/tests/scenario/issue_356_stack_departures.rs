//! Actual-card scenarios for spells that leave the stack without resolving (#356).
//!
//! CR 701.6a puts a countered card into its owner's graveyard unless the counter's own
//! "instead" text (CR 614.1a) names another zone: Remand (hand), Lapse of Certainty (top of
//! library), Dissipate and Void Shatter (exile). Take It Back returns a spell without countering
//! it, so it also moves a spell that can't be countered (2023-09-01 ruling). A copy of a spell
//! ceases to exist instead of reaching a hand (CR 707.10a, 704.5e), and flashback exiles the
//! card instead of any destination (CR 702.34a; Remand's 2021-03-19 ruling). A commander that
//! would go to a hand or library offers its owner the command zone first (CR 903.9b).
//! Expected values are printed Oracle values, independent of the emitted effects.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ruled_event::Ev, CastMethod, CastSpell, ResolutionChoiceDecision,
};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("island", &[])]);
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

/// P0 casts `card` and passes priority to P1; returns the spell's stack id.
fn p0_casts_then_passes(e: &mut GameEngine, card: &str, mana: ManaGift) -> u32 {
    let object = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {card}: {error}"));
    let spell = e.state.stack.last().expect("spell on stack").id;
    assert_eq!(
        spell, object,
        "a cast card keeps its object id on the stack"
    );
    e.apply_scenario_command(0, &pass()).expect("P0 passes");
    spell
}

/// P1 casts `card` (face `face`) targeting `target`; returns P1's hand size before the cast.
fn p1_casts_at(e: &mut GameEngine, card: &str, face: u32, target: u32, mana: ManaGift) -> usize {
    inject_card_into_hand(e, 1, card);
    give_mana(e, 1, mana);
    let before = e.state.players[1].hand.len();
    let slot = hand_index_for_card(e, 1, card);
    e.apply_scenario_command(1, &cast_spell_face(slot, target_object(target), face))
        .unwrap_or_else(|error| panic!("cast {card} at the spell: {error}"));
    before
}

const BEARS: ManaGift = ManaGift {
    w: 0,
    u: 0,
    b: 0,
    r: 0,
    g: 1,
    c: 1,
};

fn blue(u: u32, c: u32) -> ManaGift {
    ManaGift {
        u,
        c,
        ..Default::default()
    }
}

fn countered_events(batch: &tricerules_proto::ruled::v1::RuledEventBatch, oid: u32) -> usize {
    batch
        .events
        .iter()
        .filter(|event| {
            matches!(&event.ev, Some(Ev::StackObjectCountered(countered)) if countered.object_id == oid)
        })
        .count()
}

#[test]
fn remand_counters_into_its_owners_hand_and_draws() {
    let mut e = engine(35_600_001);
    let bears = p0_casts_then_passes(&mut e, "grizzly_bears", BEARS);
    let p0_hand_before = e.state.players[0].hand.len();
    let p1_hand_before = p1_casts_at(&mut e, "remand", 0, bears, blue(1, 1));
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&bears].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&bears));
    assert_eq!(e.state.players[0].hand.len(), p0_hand_before + 1);
    assert!(!e.state.players[0].graveyard.contains(&bears));
    assert!(e.state.players[0].battlefield.is_empty());
    assert_eq!(
        e.state.players[1].hand.len(),
        p1_hand_before,
        "Remand leaves the hand and its controller draws one card"
    );
    assert_eq!(count_card_id_in_graveyard(&e, 1, "remand"), 1);
    assert!(e.state.stack.is_empty());
}

#[test]
fn remand_cannot_counter_an_uncounterable_spell_but_still_draws() {
    let mut e = engine(35_600_002);
    let mongoose = p0_casts_then_passes(&mut e, "blurred_mongoose", BEARS);
    let p1_hand_before = p1_casts_at(&mut e, "remand", 0, mongoose, blue(1, 1));
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&mongoose].zone,
        Zone::Battlefield,
        "the uncounterable spell is neither countered nor returned; it resolves"
    );
    assert_eq!(e.state.players[1].hand.len(), p1_hand_before);
}

#[test]
fn remand_on_a_flashback_spell_exiles_it() {
    let mut e = engine(35_600_003);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "ornithopter");
    let grudge = inject_graveyard_card(&mut e, 0, "ancient_grudge");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let generation = e
        .state
        .zone_change_generation
        .get(&grudge)
        .copied()
        .unwrap_or(0);
    e.apply_scenario_command(
        0,
        &tricerules_proto::ruled::v1::RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                cast_method: CastMethod::Flashback as i32,
                source: Some(graveyard_cast_source(grudge, generation)),
                targets: target_object(artifact),
                ..Default::default()
            })),
        },
    )
    .expect("flashback Ancient Grudge");
    e.apply_scenario_command(0, &pass()).expect("P0 passes");
    p1_casts_at(&mut e, "remand", 0, grudge, blue(1, 1));
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&grudge].zone, Zone::Exile);
    assert!(!e.state.players[0].hand.contains(&grudge));
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
}

#[test]
fn lapse_of_certainty_puts_the_countered_card_on_top_of_its_owners_library() {
    let mut e = engine(35_600_004);
    let bears = p0_casts_then_passes(&mut e, "grizzly_bears", BEARS);
    let library_before = e.state.players[0].library.len();
    p1_casts_at(
        &mut e,
        "lapse_of_certainty",
        0,
        bears,
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&bears].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.front(), Some(&bears));
    assert_eq!(e.state.players[0].library.len(), library_before + 1);
    assert_eq!(count_card_id_in_graveyard(&e, 1, "lapse_of_certainty"), 1);
}

#[test]
fn dissipate_and_void_shatter_exile_the_countered_card() {
    for (index, card) in ["dissipate", "void_shatter"].into_iter().enumerate() {
        let mut e = engine(35_600_010 + index as u64);
        let bears = p0_casts_then_passes(&mut e, "grizzly_bears", BEARS);
        p1_casts_at(&mut e, card, 0, bears, blue(2, 1));
        let mut batches = Vec::new();
        while !e.state.stack.is_empty() {
            batches.push(pass_both_players_with_batch(&mut e));
        }

        assert_eq!(e.state.objects[&bears].zone, Zone::Exile, "{card}");
        assert!(e.state.players[0].exile.contains(&bears), "{card}");
        assert!(!e.state.players[0].graveyard.contains(&bears), "{card}");
        assert_eq!(
            batches
                .iter()
                .map(|batch| countered_events(batch, bears))
                .sum::<usize>(),
            1,
            "{card}: the spell is countered exactly once"
        );
        assert_eq!(count_card_id_in_graveyard(&e, 1, card), 1, "{card}");
    }
}

#[test]
fn dissipate_does_not_exile_an_uncounterable_spell() {
    let mut e = engine(35_600_012);
    let mongoose = p0_casts_then_passes(&mut e, "blurred_mongoose", BEARS);
    p1_casts_at(&mut e, "dissipate", 0, mongoose, blue(2, 1));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&mongoose].zone, Zone::Battlefield);
}

#[test]
fn void_shatter_is_colorless() {
    let registry = tricerules_cards::registry::global();
    let face = registry.get("void_shatter").unwrap().primary_face();
    assert!(
        face.colors().is_empty(),
        "devoid makes Void Shatter colorless"
    );
}

#[test]
fn take_it_back_returns_a_spell_without_countering_it() {
    for (index, (card, mana)) in [("grizzly_bears", BEARS), ("blurred_mongoose", BEARS)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(35_600_020 + index as u64);
        let spell = p0_casts_then_passes(&mut e, card, mana);
        let coven = inject_card_into_hand(&mut e, 1, "spellscorn_coven_take_it_back");
        give_mana(&mut e, 1, blue(1, 2));
        let slot = hand_index_for_card(&e, 1, "spellscorn_coven_take_it_back");
        e.apply_scenario_command(1, &cast_spell_face(slot, target_object(spell), 1))
            .expect("cast Take It Back as an Adventure");
        let mut batches = Vec::new();
        while !e.state.stack.is_empty() {
            batches.push(pass_both_players_with_batch(&mut e));
        }

        assert_eq!(
            e.state.objects[&spell].zone,
            Zone::Hand,
            "{card} returns to hand, even when it can't be countered"
        );
        assert!(e.state.players[0].hand.contains(&spell), "{card}");
        assert_eq!(
            batches
                .iter()
                .map(|batch| countered_events(batch, spell))
                .sum::<usize>(),
            0,
            "{card}: returning a spell is not countering it"
        );
        assert_eq!(
            e.state.objects[&coven].zone,
            Zone::Exile,
            "the resolved Adventure goes on an adventure in exile"
        );
    }
}

#[test]
fn take_it_back_on_a_copy_removes_only_the_copy() {
    let mut e = engine(35_600_030);
    let opt = p0_casts_then_passes(&mut e, "opt", blue(1, 0));
    inject_card_into_hand(&mut e, 1, "twincast");
    give_mana(&mut e, 1, blue(2, 0));
    let slot = hand_index_for_card(&e, 1, "twincast");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(opt)))
        .expect("Twincast copies Opt");
    pass_both_players(&mut e);
    let copy = e.state.stack.last().expect("the Opt copy").clone();
    assert!(copy.is_copy && copy.card_id == "opt");
    let copy = copy.id;

    let coven = inject_card_into_hand(&mut e, 0, "spellscorn_coven_take_it_back");
    give_mana(&mut e, 0, blue(1, 2));
    let slot = hand_index_for_card(&e, 0, "spellscorn_coven_take_it_back");
    e.apply_scenario_command(0, &cast_spell_face(slot, target_object(copy), 1))
        .expect("Take It Back targets the copy");
    let batch = pass_both_players_with_batch(&mut e);

    assert!(!e.state.stack.iter().any(|item| item.id == copy));
    assert!(e.state.stack.iter().any(|item| item.id == opt));
    assert!(batch.events.iter().any(|event| matches!(
        &event.ev,
        Some(Ev::StackObjectRemoved(removed)) if removed.object_id == copy
    )));
    assert!(!e.state.players[1].hand.contains(&copy));
    assert_eq!(e.state.objects[&coven].zone, Zone::Exile);
}

#[test]
fn remand_skips_a_spell_that_already_left_the_stack_but_still_draws() {
    let mut e = engine(35_600_040);
    let bears = p0_casts_then_passes(&mut e, "grizzly_bears", BEARS);
    let p1_hand_before = p1_casts_at(&mut e, "remand", 0, bears, blue(1, 1));
    // Retire the target incarnation as another effect would (a new zone and generation), then
    // resolve Remand against the stale target.
    let remand = e.state.stack.last().unwrap().id;
    let bears_index = e
        .state
        .stack
        .iter()
        .position(|item| item.id == bears)
        .unwrap();
    e.state.stack.remove(bears_index);
    e.state.objects.get_mut(&bears).unwrap().zone = Zone::Graveyard;
    e.state.players[0].graveyard.push(bears);
    *e.state.zone_change_generation.entry(bears).or_default() += 1;
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);
    assert!(!e.state.players[0].hand.contains(&bears));
    assert_eq!(e.state.objects[&remand].zone, Zone::Graveyard);
    // Remand's only target is illegal, so the whole spell does not resolve (CR 608.2b): no draw.
    assert_eq!(e.state.players[1].hand.len(), p1_hand_before - 1);
}

#[test]
fn remanding_a_commander_offers_the_command_zone_first() {
    for to_command_zone in [true, false] {
        let mut e = engine(35_600_050 + to_command_zone as u64);
        let commander = p0_casts_then_passes(&mut e, "grizzly_bears", BEARS);
        e.state.players[0]
            .declared_commander_object_ids
            .push(commander);
        p1_casts_at(&mut e, "remand", 0, commander, blue(1, 1));
        e.apply_scenario_command(1, &pass()).expect("P1 passes");
        let batch = e.apply_scenario_command(0, &pass()).expect("P0 passes");
        let choice =
            find_resolution_choice(&batch).expect("the commander owner chooses under CR 903.9b");
        assert_eq!(choice.deciding_player_id, 0);
        assert!(choice.prompt_text.contains("903.9b"));
        assert!(
            e.state.stack.iter().any(|item| item.id == commander),
            "the spell stays on the stack until its replacement choice is answered"
        );
        assert_eq!(countered_events(&batch, commander), 0);

        let mut branch = submit_resolution_choice(Vec::new());
        let Some(Cmd::SubmitResolutionChoice(answer)) = branch.cmd.as_mut() else {
            unreachable!()
        };
        answer.decision = ResolutionChoiceDecision::SelectBranch as i32;
        answer.selected_branch_index = if to_command_zone { 0 } else { 1 };
        let committed = e
            .apply_scenario_command(0, &branch)
            .expect("the owner picks a destination");
        assert_eq!(countered_events(&committed, commander), 1);
        resolve_entire_stack_two_player(&mut e);

        assert!(!e.state.stack.iter().any(|item| item.id == commander));
        assert_eq!(
            e.state.objects[&commander].zone,
            if to_command_zone {
                Zone::Command
            } else {
                Zone::Hand
            }
        );
    }
}

#[test]
fn spellscorn_coven_makes_each_opponent_discard_on_entry() {
    let mut e = engine(35_600_060);
    let coven = inject_card_into_hand(&mut e, 0, "spellscorn_coven_take_it_back");
    let opponent_card = inject_card_into_hand(&mut e, 1, "forest");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "spellscorn_coven_take_it_back");
    e.apply_scenario_command(0, &cast_spell_face(slot, vec![], 0))
        .expect("cast Spellscorn Coven");
    let opponent_hand = e.state.players[1].hand.len();
    let mut choice = None;
    for _ in 0..4 {
        let batch = pass_both_players_with_batch(&mut e);
        if let Some(found) = find_resolution_choice(&batch) {
            choice = Some(found);
            break;
        }
    }
    let choice = choice.expect("the opponent chooses a card to discard");
    assert_eq!(choice.deciding_player_id, 1);
    e.apply_scenario_command(1, &submit_resolution_choice(vec![opponent_card]))
        .expect("P1 discards");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&coven].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opponent_card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), opponent_hand - 1);
}

#[test]
fn a_commander_owner_conceding_during_the_remand_choice_lets_remand_finish() {
    let decks = Some(vec![
        deck_with("island", &[]),
        deck_with("island", &[]),
        deck_with("island", &[]),
    ]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        35_600_070,
        &[0, 1, 2],
        20,
        decks,
        true,
    )
    .expect("three-player engine");
    advance_to_main1_from_game_start(&mut e);
    let active = e.state.players[e.state.active_player_idx].id;
    assert_eq!(active, 0, "fixture starts on P0's turn");
    let commander = p0_casts_then_passes(&mut e, "grizzly_bears", BEARS);
    e.state.players[0]
        .declared_commander_object_ids
        .push(commander);
    let p1_hand_before = p1_casts_at(&mut e, "remand", 0, commander, blue(1, 1));
    let mut choice = None;
    for player in [1, 2, 0] {
        let batch = e.apply_scenario_command(player, &pass()).expect("pass");
        choice = find_resolution_choice(&batch);
    }
    let choice = choice.expect("the commander owner chooses under CR 903.9b");
    assert_eq!(choice.deciding_player_id, 0);

    e.apply_scenario_command(0, &concede())
        .expect("the commander owner concedes during the choice");
    assert!(e.state.pending_resolution.is_none());
    assert!(!e.state.objects.contains_key(&commander));
    assert!(!e.state.stack.iter().any(|item| item.id == commander));
    while !e.state.stack.is_empty() {
        for player in [1, 2] {
            e.apply_scenario_command(player, &pass()).expect("pass");
        }
    }
    assert_eq!(
        e.state.players[1].hand.len(),
        p1_hand_before,
        "Remand finishes and draws after its target's owner leaves"
    );
}
