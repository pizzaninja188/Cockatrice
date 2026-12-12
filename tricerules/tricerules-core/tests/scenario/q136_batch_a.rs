//! Actual-card scenarios for the queue-v136 three-family batch.
//!
//! * `q136-01-etb-return-permanent`: Dream Stalker, Emancipation Angel, Kor Skyfisher;
//! * `q136-02-aura-return`: Rancor, Brilliant Halo, Aspect of Mongoose, Despondency,
//!   Fiery Mantle, Launch;
//! * `q136-03-next-upkeep-draw`: Blessed Wine, Feral Instinct, Fevered Strength,
//!   Swift Maneuver, Updraft.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1d/608.2c-d (resolution choices, not targets), 603.6a (enters triggers), 603.6c/603.10a
//! (dies triggers), 613.4c (attached modifiers), 614.1a/615.1 (prevention), 603.7a-b/d (delayed
//! triggers), 611.2a/514.2 (until-end-of-turn effects), 121.1 (draw), 702.9a-b (flying),
//! 702.18 (shroud) and 702.19 (trample).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{ChoiceKind, RuledCommand};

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

fn choose_permanent(object_id: u32) -> RuledCommand {
    submit_resolution_choice(vec![object_id])
}

fn put_ready(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    move_ready_to_battlefield(e, player, card_id)
}

fn drive_to_choice(e: &mut GameEngine) -> tricerules_proto::ruled::v1::ResolutionChoiceRequired {
    for _ in 0..60 {
        answer_trigger_order_in_engine_order(e);
        let player = e.state.priority_player_id();
        let batch = semantic::accepted(e, player, &pass());
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice;
        }
    }
    panic!("resolution never parked on a choice");
}

fn resolve_single_choice_return(e: &mut GameEngine) -> Option<Vec<u32>> {
    let mut seen = None;
    for _ in 0..40 {
        answer_trigger_order_in_engine_order(e);
        if e.state.stack.is_empty() {
            break;
        }
        let player = e.state.priority_player_id();
        let batch = semantic::accepted(e, player, &pass());
        if let Some(choice) = find_resolution_choice(&batch) {
            assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
            assert_eq!(choice.deciding_player_id, 0);
            seen = Some(choice.candidate_object_ids.clone());
            let pick = choice.candidate_object_ids[0];
            e.apply_scenario_command(0, &choose_permanent(pick))
                .expect("return the only legal permanent");
        }
    }
    resolve_entire_stack_two_player(e);
    seen
}

// ── 01 enters-the-battlefield return a permanent you control ─────────────

#[test]
fn q136_etb_return_permanent_dream_stalker_returns_a_chosen_permanent() {
    let mut e = engine(136_010_001, &[], &["grizzly_bears"]);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let stalker = put_ready(&mut e, 0, "dream_stalker");
    let choice = drive_to_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
    assert_eq!(choice.deciding_player_id, 0);
    assert!(choice.candidate_object_ids.contains(&bear));
    assert!(
        choice.candidate_object_ids.contains(&stalker),
        "the source itself is a legal permanent you control"
    );
    assert!(
        !choice.candidate_object_ids.contains(&enemy),
        "an opponent's permanent is never a legal choice"
    );
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .is_err(),
        "the mandatory 1..1 choice rejects an empty selection"
    );
    e.apply_scenario_command(0, &choose_permanent(bear))
        .expect("return the chosen permanent");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&bear));
    assert_eq!(e.state.objects[&stalker].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(stalker), e.effective_toughness(stalker)),
        (Some(1), Some(5)),
        "printed 1/5 body"
    );
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q136_etb_return_permanent_emancipation_angel_returns_itself_when_alone() {
    let mut e = engine(136_011_001, &[], &[]);
    let angel = put_ready(&mut e, 0, "emancipation_angel");
    assert!(
        e.effective_has_keyword(angel, Keyword::Flying),
        "printed flying is effective"
    );
    let choices = resolve_single_choice_return(&mut e);
    if let Some(candidates) = choices {
        assert_eq!(
            candidates,
            vec![angel],
            "the source is the only legal permanent you control"
        );
    }
    assert_eq!(e.state.objects[&angel].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&angel));
}

#[test]
fn q136_etb_return_permanent_kor_skyfisher_returns_a_noncreature_permanent() {
    let mut e = engine(136_012_001, &[], &[]);
    let skyfisher = put_ready(&mut e, 0, "kor_skyfisher");
    let relic = inject_permanent_on_battlefield(&mut e, 0, "darksteel_relic");
    assert!(
        e.effective_has_keyword(skyfisher, Keyword::Flying),
        "printed flying is effective"
    );
    let choice = drive_to_choice(&mut e);
    assert_eq!(choice.choice_kind(), ChoiceKind::PermanentObjects);
    assert_eq!(
        choice.candidate_object_ids.first(),
        Some(&skyfisher),
        "the source is the first candidate, so choosing the later relic distinguishes the answer"
    );
    assert!(
        choice.candidate_object_ids.contains(&relic),
        "a noncreature permanent you control is a legal choice"
    );
    assert!(choice.candidate_object_ids.contains(&skyfisher));
    e.apply_scenario_command(0, &choose_permanent(relic))
        .expect("return the artifact");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&relic].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&relic));
    assert_eq!(e.state.objects[&skyfisher].zone, Zone::Battlefield);
}

// ── 02 Auras that return themselves from the graveyard ───────────────────

struct AuraCase {
    id: &'static str,
    mana: ManaGift,
    power: i32,
    toughness: i32,
    keyword: Option<Keyword>,
}

fn aura_cases() -> [AuraCase; 5] {
    [
        AuraCase {
            id: "rancor",
            mana: ManaGift {
                g: 1,
                ..Default::default()
            },
            power: 4,
            toughness: 2,
            keyword: Some(Keyword::Trample),
        },
        AuraCase {
            id: "brilliant_halo",
            mana: ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
            power: 3,
            toughness: 4,
            keyword: None,
        },
        AuraCase {
            id: "aspect_of_mongoose",
            mana: ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            keyword: Some(Keyword::Shroud),
        },
        AuraCase {
            id: "despondency",
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            power: 0,
            toughness: 2,
            keyword: None,
        },
        AuraCase {
            id: "launch",
            mana: ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            keyword: Some(Keyword::Flying),
        },
    ]
}

fn copy_mana(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn cast_aura(e: &mut GameEngine, card_id: &str, mana: ManaGift, target: u32) -> u32 {
    give_mana(e, 0, copy_mana(&mana));
    let slot = inject_card_into_hand(e, 0, card_id);
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("the injected Aura is in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, card_id)
}

#[test]
fn q136_aura_return_statics_apply_the_printed_modifier_to_the_enchanted_creature() {
    for (index, case) in aura_cases().into_iter().enumerate() {
        let mut e = engine(136_020_000 + index as u64, &[], &[]);
        let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let aura = cast_aura(&mut e, case.id, case.mana, creature);
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(tricerules_core::AttachmentRecipient::Object(creature)),
            "{}: the Aura is attached",
            case.id
        );
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(case.power as u32), Some(case.toughness as u32)),
            "{}: exact printed modifier",
            case.id
        );
        if let Some(keyword) = case.keyword {
            assert!(
                e.effective_has_keyword(creature, keyword),
                "{}: printed keyword grant is effective",
                case.id
            );
        }
        assert_eq!(
            (e.effective_power(aura), e.effective_toughness(aura)),
            (None, None),
            "{}: the Aura itself is not a creature",
            case.id
        );
    }
}

#[test]
fn q136_aura_return_fiery_mantle_activated_pump_applies_to_the_enchanted_creature() {
    let mut e = engine(136_021_001, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let aura = cast_aura(
        &mut e,
        "fiery_mantle",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        creature,
    );
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(2), Some(2)),
        "the Aura has no static pump"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, aura, 0, vec![]).expect("activate the printed {R} pump");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(3), Some(2)),
        "the printed +1/+0 pump applies to the enchanted creature"
    );
}

#[test]
fn q136_aura_return_returns_itself_after_destruction_or_creature_death() {
    let mut e = engine(136_022_001, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let rancor = cast_aura(
        &mut e,
        "rancor",
        ManaGift {
            g: 1,
            ..Default::default()
        },
        creature,
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "disenchant");
    let disenchant = hand_index_for_card(&e, 0, "disenchant");
    e.apply_scenario_command(0, &cast_spell(disenchant, target_object(rancor)))
        .expect("destroy Rancor");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&rancor].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&rancor));
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);

    let mut e = engine(136_022_002, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let halo = cast_aura(
        &mut e,
        "brilliant_halo",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        creature,
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "murder");
    let murder = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(murder, target_object(creature)))
        .expect("kill the enchanted creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&halo].zone,
        Zone::Hand,
        "the Aura is put into the graveyard by state-based actions and returns"
    );
    assert!(e.state.players[0].hand.contains(&halo));

    let mut e = engine(136_022_003, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let mantle = cast_aura(
        &mut e,
        "fiery_mantle",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        creature,
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(&mut e, 0, "disenchant");
    let disenchant = hand_index_for_card(&e, 0, "disenchant");
    e.apply_scenario_command(0, &cast_spell(disenchant, target_object(mantle)))
        .expect("destroy Fiery Mantle");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&mantle].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&mantle));
}

#[test]
fn q136_aura_return_rancor_fizzles_without_triggering_the_return() {
    let mut e = engine(136_022_004, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "rancor");
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("Rancor in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(creature)))
        .expect("cast Rancor");
    assert_eq!(e.state.stack.len(), 1, "Rancor is on the stack");
    move_permanent_to_graveyard(&mut e, 0, creature);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Graveyard,
        "the Aura spell fizzles because its target left"
    );
    assert!(
        !e.state.players[0].hand.contains(&slot),
        "the fizzled spell was never on the battlefield, so the return does not trigger"
    );
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q136_aura_return_rejects_a_noncreature_enchant_target() {
    assert!(
        tricerules_cards::registry::global().get("rancor").is_some(),
        "Rancor is registered"
    );
    let mut e = engine(136_023_001, &[], &[]);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "rancor");
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("Rancor in hand");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(land)))
            .is_err(),
        "enchant creature cannot target a land"
    );
    assert_eq!(e.state.objects[&slot].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

// ── 03 spells that draw at the next turn's upkeep ────────────────────────

fn cast_from_hand(
    e: &mut GameEngine,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) {
    give_mana(e, 0, mana);
    let slot = inject_card_into_hand(e, 0, card_id);
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("the injected spell is in hand");
    e.apply_scenario_command(0, &cast_spell(hand_slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error}"));
    resolve_entire_stack_two_player(e);
}

fn advance_to_opponent_upkeep(e: &mut GameEngine) {
    end_active_turn(e, 0);
    assert_eq!(e.state.active_player_id(), 1);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    pass_priority_round(e);
    resolve_entire_stack_two_player(e);
}

fn assert_drawn_at_next_upkeep(
    e: &mut GameEngine,
    hand_before: usize,
    library_before: usize,
    opponent_hand_before: usize,
    opponent_library_before: usize,
) {
    advance_to_opponent_upkeep(e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "the spell's controller draws exactly one card"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "exactly one card leaves the controller's library"
    );
    assert_eq!(
        e.state.players[1].hand.len(),
        opponent_hand_before,
        "the opponent does not draw"
    );
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library_before,
        "the opponent's library is untouched"
    );
}

#[test]
fn q136_next_upkeep_draw_blessed_wine_gains_life_then_draws() {
    let mut e = engine(136_030_001, &[], &["grizzly_bears"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        "blessed_wine",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        vec![],
    );
    assert_eq!(e.state.players[0].life, 21, "printed one life");
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "the spell itself leaves the hand and no card is drawn yet"
    );
    assert_drawn_at_next_upkeep(
        &mut e,
        hand_before,
        library_before,
        opponent_hand_before,
        opponent_library_before,
    );
}

#[test]
fn q136_next_upkeep_draw_feral_instinct_pumps_then_draws() {
    let mut e = engine(136_031_001, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        "feral_instinct",
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
        target_object(creature),
    );
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(3), Some(3)),
        "printed +1/+1"
    );
    advance_to_opponent_upkeep(&mut e);
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(2), Some(2)),
        "the pump expired at cleanup"
    );
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[1].hand.len(), opponent_hand_before);
    assert_eq!(e.state.players[1].library.len(), opponent_library_before);
}

#[test]
fn q136_next_upkeep_draw_fevered_strength_pumps_then_draws() {
    let mut e = engine(136_032_001, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        "fevered_strength",
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
        target_object(creature),
    );
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(4), Some(2)),
        "printed +2/+0"
    );
    assert_drawn_at_next_upkeep(
        &mut e,
        hand_before,
        library_before,
        opponent_hand_before,
        opponent_library_before,
    );
}

#[test]
fn q136_next_upkeep_draw_swift_maneuver_prevents_two_then_draws() {
    let mut e = engine(136_033_001, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        "swift_maneuver",
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
        target_object(creature),
    );
    cast_from_hand(
        &mut e,
        "lightning_bolt",
        ManaGift {
            r: 1,
            ..Default::default()
        },
        target_object(creature),
    );
    assert_eq!(
        e.state.objects[&creature].damage, 1,
        "the two-point shield absorbs two of the three damage"
    );
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Battlefield,
        "the 2/2 creature survives one damage"
    );
    assert_drawn_at_next_upkeep(
        &mut e,
        hand_before,
        library_before,
        opponent_hand_before,
        opponent_library_before,
    );
}

#[test]
fn q136_next_upkeep_draw_updraft_grants_flying_then_draws() {
    let mut e = engine(136_034_001, &[], &["grizzly_bears"]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.len();
    let opponent_library_before = e.state.players[1].library.len();
    cast_from_hand(
        &mut e,
        "updraft",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        target_object(creature),
    );
    assert!(
        e.effective_has_keyword(creature, Keyword::Flying),
        "the printed flying grant applies until cleanup"
    );
    advance_to_opponent_upkeep(&mut e);
    assert!(
        !e.effective_has_keyword(creature, Keyword::Flying),
        "the flying grant expires at cleanup"
    );
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[1].hand.len(), opponent_hand_before);
    assert_eq!(e.state.players[1].library.len(), opponent_library_before);
}

#[test]
fn q136_next_upkeep_draw_rejects_a_noncreature_target() {
    assert!(
        tricerules_cards::registry::global()
            .get("feral_instinct")
            .is_some(),
        "Feral Instinct is registered"
    );
    let mut e = engine(136_035_001, &[], &[]);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = inject_card_into_hand(&mut e, 0, "feral_instinct");
    let hand_slot = e.state.players[0]
        .hand
        .iter()
        .position(|oid| *oid == slot)
        .expect("Feral Instinct in hand");
    assert!(
        e.apply_scenario_command(0, &cast_spell(hand_slot, target_object(land)))
            .is_err(),
        "target creature cannot target a land"
    );
    assert_eq!(e.state.objects[&slot].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    let library_before = e.state.players[0].library.len();
    advance_to_opponent_upkeep(&mut e);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "a rejected cast creates no delayed draw trigger"
    );
}
