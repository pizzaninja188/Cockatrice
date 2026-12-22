//! Actual-card scenarios for the queue-v146 delivered batch:
//!
//! * `q146-01-artifact-count-cda`: three artifact bodies whose power is the number of artifacts
//!   their controller controls (one Vehicle with Crew 2);
//! * `q146-03-aura-permanent-lock`: three Auras that enchant an artifact or creature and stop it
//!   from untapping (one also taps it on entry).
//!
//! The `q146-02-graveyard-spell-cda` family is blocked by the graveyard card-count CDA recursion
//! in issue #555 and is not part of this file.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.

use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{AttachmentRecipient, GameEngine};
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, ruled_command::Cmd, CostObjectRef, CostObjectRefs, CostSelection,
    RuledCommand,
};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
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

fn generation(engine: &GameEngine, object_id: u32) -> u64 {
    engine
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

fn crew_selection(engine: &GameEngine, objects: &[u32]) -> CostSelection {
    CostSelection {
        cost_index: 0,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: objects
                .iter()
                .map(|object_id| CostObjectRef {
                    object_id: *object_id,
                    zone_change_generation: generation(engine, *object_id),
                })
                .collect(),
        })),
    }
}

fn activate_crew(engine: &GameEngine, vehicle: u32, objects: &[u32]) -> RuledCommand {
    let mut command =
        activate_ability_with_costs(vehicle, 0, vec![], vec![crew_selection(engine, objects)]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation(engine, vehicle);
    command
}

fn advance_to_player_upkeep(e: &mut GameEngine, player: i32) {
    for _ in 0..120 {
        let (actor, command) = match e.state.cleanup_discard_player {
            Some(cleanup_player) => {
                let player_index = e.state.player_idx(cleanup_player).expect("cleanup player");
                let excess = e.state.players[player_index].hand.len().saturating_sub(7);
                (
                    cleanup_player,
                    discard_cleanup_batch((0..excess as u32).collect()),
                )
            }
            None => (e.state.priority_player_id(), pass()),
        };
        e.apply_scenario_command(actor, &command)
            .expect("pass through turn");
        if e.state.active_player_id() == player
            && e.state.turn_step == tricerules_core::TurnStep::Upkeep
        {
            answer_trigger_order_in_engine_order(e);
            return;
        }
    }
    panic!("game did not reach player {player}'s upkeep");
}

// ── 01 artifact-count P/T CDA ──────────────────────────────────────────────

#[test]
fn q146_artifact_count_canary_simplest_filigree_counts_each_artifact_you_control() {
    let mut e = engine(146_010_001, &["filigree_attendant"], &[]);
    let attendant = move_ready_to_battlefield(&mut e, 0, "filigree_attendant");
    assert_eq!(
        (
            e.effective_power(attendant),
            e.effective_toughness(attendant)
        ),
        (Some(1), Some(3)),
        "CR 604.3/208.2a: the CDA counts Filigree Attendant itself"
    );

    let relic = inject_permanent_on_battlefield(&mut e, 0, "darksteel_relic");
    let sword = inject_permanent_on_battlefield(&mut e, 0, "bronze_sword");
    let opposing = inject_permanent_on_battlefield(&mut e, 1, "darksteel_relic");
    assert_eq!(
        (
            e.effective_power(attendant),
            e.effective_toughness(attendant)
        ),
        (Some(3), Some(3)),
        "only artifacts you control are counted"
    );
    assert!(e.state.objects.contains_key(&opposing));

    move_permanent_to_graveyard(&mut e, 0, relic);
    move_permanent_to_graveyard(&mut e, 0, sword);
    assert_eq!(
        e.effective_power(attendant),
        Some(1),
        "the CDA is live and shrinks when an artifact leaves"
    );
}

#[test]
fn q146_artifact_count_canary_hardest_vertibird_crew_and_count() {
    let mut e = engine(146_010_002, &["brotherhood_vertibird"], &[]);
    let vertibird = move_ready_to_battlefield(&mut e, 0, "brotherhood_vertibird");
    let pilot = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        !e.characteristics(vertibird).unwrap().is_creature(),
        "an uncrewed Vehicle is not a creature"
    );
    assert_eq!(
        (
            e.characteristics(vertibird).unwrap().power,
            e.characteristics(vertibird).unwrap().toughness,
        ),
        (None, None),
        "a noncreature Vehicle has no power or toughness"
    );

    e.apply_scenario_command(0, &activate_crew(&e, vertibird, &[pilot]))
        .expect("Crew 2 is payable with one 2-power creature");
    assert!(e.state.objects[&pilot].tapped, "the payer is tapped");
    assert!(
        !e.state.objects[&vertibird].tapped,
        "the Vehicle itself is not tapped to crew"
    );
    resolve_entire_stack_two_player(&mut e);
    let crewed = e.characteristics(vertibird).unwrap();
    assert!(
        crewed.is_creature(),
        "CR 702.122: Crew adds the creature type until end of turn"
    );
    assert_eq!(
        (crewed.power, crewed.toughness),
        (Some(1), Some(4)),
        "the only artifact is the Vertibird itself"
    );

    inject_permanent_on_battlefield(&mut e, 0, "darksteel_relic");
    inject_permanent_on_battlefield(&mut e, 0, "bronze_sword");
    let grown = e.characteristics(vertibird).unwrap();
    assert_eq!(
        (grown.power, grown.toughness),
        (Some(3), Some(4)),
        "both other artifacts are counted while the printed toughness stays 4"
    );
    assert!(
        e.effective_has_keyword(vertibird, tricerules_cards::Keyword::Flying),
        "printed flying"
    );

    let mut weak = engine(146_010_003, &["brotherhood_vertibird"], &[]);
    let vertibird = move_ready_to_battlefield(&mut weak, 0, "brotherhood_vertibird");
    let one_power = inject_creature_with_stats(&mut weak, 0, "memnite", 1, 1);
    assert!(
        weak.apply_scenario_command(0, &activate_crew(&weak, vertibird, &[one_power]))
            .is_err(),
        "one 1-power creature cannot pay Crew 2"
    );
    assert!(!weak.state.objects[&one_power].tapped);

    let mut pair = engine(146_010_004, &["brotherhood_vertibird"], &[]);
    let vertibird = move_ready_to_battlefield(&mut pair, 0, "brotherhood_vertibird");
    let first = inject_creature_with_stats(&mut pair, 0, "memnite", 1, 1);
    let second = inject_creature_with_stats(&mut pair, 0, "memnite", 1, 1);
    pair.apply_scenario_command(0, &activate_crew(&pair, vertibird, &[first, second]))
        .expect("two 1-power creatures aggregate to Crew 2");
    assert!(pair.state.objects[&first].tapped && pair.state.objects[&second].tapped);
    assert!(!pair.state.objects[&vertibird].tapped);
}

#[test]
fn q146_artifact_count_cards_share_the_printed_cda() {
    let cases: [(&str, u32); 3] = [
        ("brotherhood_vertibird", 4),
        ("cephalopod_sentry", 5),
        ("filigree_attendant", 3),
    ];
    for (index, (id, toughness)) in cases.into_iter().enumerate() {
        let mut e = engine(146_010_100 + index as u64, &[id], &[]);
        let outside = e
            .state
            .objects
            .values()
            .find(|object| object.card_id == id)
            .expect("card in deck")
            .id;
        assert_eq!(
            e.characteristics(outside)
                .expect("outside characteristics")
                .power,
            Some(0),
            "{id}: CR 604.3 the CDA works outside the battlefield too"
        );
        let card = relocate_to_battlefield(&mut e, 0, id, false);
        inject_permanent_on_battlefield(&mut e, 0, "darksteel_relic");
        inject_permanent_on_battlefield(&mut e, 0, "bronze_sword");
        inject_permanent_on_battlefield(&mut e, 1, "darksteel_relic");
        if id == "brotherhood_vertibird" {
            let pilot = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
            e.apply_scenario_command(0, &activate_crew(&e, card, &[pilot]))
                .expect("Crew 2");
            resolve_entire_stack_two_player(&mut e);
        }
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(3), Some(toughness)),
            "{id}: printed artifact-count CDA with two other artifacts you control"
        );
        assert!(
            e.effective_has_keyword(card, tricerules_cards::Keyword::Flying),
            "{id}: printed flying"
        );
    }
}

// ── 03 Aura permanent lock ────────────────────────────────────────────────

fn aura_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", &[card]),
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

fn cast_aura(e: &mut GameEngine, card_id: &str, mana: ManaGift, target: u32) -> u32 {
    ensure_in_hand(e, 0, card_id);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card_id);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, card_id)
}

#[test]
fn q146_aura_lock_canary_simplest_ice_over_locks_an_artifact_or_creature() {
    let mut e = aura_engine(146_030_001, "ice_over");
    let target = relocate_to_battlefield(&mut e, 1, "grizzly_bears", false);
    let aura = cast_aura(
        &mut e,
        "ice_over",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target,
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(target)),
        "the Aura is attached to the creature"
    );
    assert!(
        !e.state.objects[&target].tapped,
        "Ice Over does not tap the creature on entry"
    );

    e.state.objects.get_mut(&target).unwrap().tapped = true;
    end_active_turn(&mut e, 0);
    assert!(
        e.state.objects[&target].tapped,
        "CR 502.3/611.3: the enchanted creature does not untap"
    );

    let mut second = aura_engine(146_030_002, "ice_over");
    let artifact = inject_permanent_on_battlefield(&mut second, 1, "darksteel_relic");
    let aura = cast_aura(
        &mut second,
        "ice_over",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        artifact,
    );
    assert_eq!(
        second.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(artifact)),
        "Enchant artifact or creature accepts an artifact"
    );
}

#[test]
fn q146_aura_lock_canary_hardest_malfunction_taps_then_locks() {
    let mut e = aura_engine(146_030_003, "malfunction");
    let target = relocate_to_battlefield(&mut e, 1, "grizzly_bears", false);
    let aura = cast_aura(
        &mut e,
        "malfunction",
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
        target,
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(target)),
        "the Aura is attached to the creature"
    );
    assert!(
        e.state.objects[&target].tapped,
        "CR 603.6a: the enters trigger taps the enchanted permanent"
    );
    end_active_turn(&mut e, 0);
    assert!(
        e.state.objects[&target].tapped,
        "CR 502.3/611.3: it stays tapped through its controller's untap step"
    );
}

#[test]
fn q146_aura_lock_cards_share_the_printed_restriction() {
    let cases: [(&str, ManaGift, bool); 3] = [
        (
            "coma_veil",
            ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            false,
        ),
        (
            "ice_over",
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
            false,
        ),
        (
            "malfunction",
            ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
            true,
        ),
    ];
    for (index, (id, mana, _taps_on_entry)) in cases.into_iter().enumerate() {
        let mut e = aura_engine(146_030_100 + index as u64, id);
        let target = inject_permanent_on_battlefield(&mut e, 0, "darksteel_relic");
        e.state.objects.get_mut(&target).unwrap().tapped = true;
        let aura = cast_aura(&mut e, id, mana, target);
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(target)),
            "{id}: an already-tapped artifact stays a legal target"
        );
        assert!(
            e.state.objects[&target].tapped,
            "{id}: the permanent remains tapped after the Aura enters"
        );
        advance_to_player_upkeep(&mut e, 0);
        assert!(
            e.state.objects[&target].tapped,
            "{id}: the enchanted permanent does not untap in its controller's untap step"
        );
    }
}

#[test]
fn q146_aura_lock_rejects_a_land_target() {
    let mut e = aura_engine(146_030_200, "ice_over");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    ensure_in_hand(&mut e, 0, "ice_over");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "ice_over");
    let before = format!("{:?}", e.state);
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .is_err(),
        "a land is neither an artifact nor a creature"
    );
    assert_eq!(
        format!("{:?}", e.state),
        before,
        "the illegal target is rejected atomically"
    );
}

#[test]
fn q146_aura_lock_other_untap_effects_still_untap() {
    let mut e = aura_engine(146_030_201, "ice_over");
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let aura = cast_aura(
        &mut e,
        "ice_over",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target,
    );
    e.state.objects.get_mut(&target).unwrap().tapped = true;
    inject_card_into_hand(&mut e, 0, "aim_high");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "aim_high");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(target)));
    resolve_entire_stack_two_player(&mut e);
    assert!(
        !e.state.objects[&target].tapped,
        "CR 502.3: the lock prohibits only the untap step, so Aim High still untaps"
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(target)),
        "the Aura remains attached through the other untap effect"
    );
}

#[test]
fn q146_aura_lock_stale_artifact_target_does_not_enter() {
    let mut e = aura_engine(146_030_202, "ice_over");
    let target = inject_permanent_on_battlefield(&mut e, 1, "darksteel_relic");
    ensure_in_hand(&mut e, 0, "ice_over");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "ice_over");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(target)));
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        count_card_id_in_graveyard(&e, 0, "ice_over"),
        1,
        "an illegal target at resolution leaves the Aura in its owner's graveyard"
    );
}
