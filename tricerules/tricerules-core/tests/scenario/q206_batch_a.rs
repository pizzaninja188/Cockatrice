//! Actual-card scenarios for the queue-v206 three-family batch.
//!
//! * `q206-01-staff-magus-cycle`: five Staff artifacts that gain 1 life when their controller
//!   casts a spell of the paired color or when a controlled land with the paired basic land type
//!   enters.
//! * `q206-02-talisman-cycle`: five Talisman artifacts that trigger on any player's spell of the
//!   paired color, optionally pay {3}, and untap a target permanent.
//! * `q206-03-land-count-auras`: three Auras whose attached P/T bonus or penalty scales with the
//!   Aura controller's controlled lands of a basic land type.
//!
//! Expectations are printed Oracle values and pinned rulings, never values read back from the
//! definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Color;
use tricerules_core::{AttachmentRecipient, GameEngine, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChoiceKind, ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand,
    SubmitResolutionChoice, TargetRef,
};

type ManaPool = (u32, u32, u32, u32, u32, u32);

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool_of(e: &GameEngine, player: usize) -> ManaPool {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn fresh_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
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

fn choose_trigger_target(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn cast_named(
    e: &mut GameEngine,
    player: i32,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) {
    inject_card_into_hand(e, player as usize, card);
    give_mana(e, player, payment);
    let slot = hand_index_for_card(e, player as usize, card);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
}

fn enter_from_hand(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    move_ready_to_battlefield(e, player, card_id)
}

fn cast_aura(e: &mut GameEngine, id: &str, target: u32, payment: ManaGift) -> u32 {
    cast_named(e, 0, id, payment, target_object(target));
    resolve_entire_stack_two_player(e);
    let aura = battlefield_object_for_card(e, 0, id);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(target)),
        "{id}: attached to the chosen creature"
    );
    aura
}

fn pass_to_trigger_choice(e: &mut GameEngine) -> tricerules_proto::ruled::v1::RuledEventBatch {
    pass_both_players_with_batch(e)
}

fn pay_branch(e: &mut GameEngine, branch_index: u32) {
    e.apply_scenario_command(0, &select_branch(branch_index))
        .expect("select the paid branch");
    assert_eq!(
        e.state
            .pending_resolution
            .as_ref()
            .expect("mana payment offer")
            .presentation
            .choice_kind,
        ChoiceKind::ManaPayment
    );
    submit_mana_resolution_decision(e, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay the branch cost and resume the branch");
}

// ============================================================================
// q206-01-staff-magus-cycle
// ============================================================================

#[test]
fn q206_canary_staff_simplest_flame_magus_gains_on_red_cast_and_mountain() {
    let mut e = fresh_engine(206_010_001);
    inject_permanent_on_battlefield(&mut e, 0, "staff_of_the_flame_magus");
    assert_eq!(e.state.players[0].life, 20);

    cast_named(
        &mut e,
        0,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        target_player(1),
    );
    pass_both_players_with_batch(&mut e);
    assert_eq!(
        e.state.players[0].life, 21,
        "casting a red spell gains 1 life"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "the red spell resolves");

    enter_from_hand(&mut e, 0, "mountain");
    pass_both_players_with_batch(&mut e);
    assert_eq!(
        e.state.players[0].life, 22,
        "a Mountain entering under your control gains 1 life"
    );
}

#[test]
fn q206_canary_staff_hardest_sun_magus_basic_subtype_and_nonbasic_land_rulings() {
    let mut e = fresh_engine(206_010_002);
    inject_permanent_on_battlefield(&mut e, 0, "staff_of_the_sun_magus");

    cast_named(&mut e, 0, "white_knight", mana(2, 0, 0, 0, 0, 0), vec![]);
    pass_both_players_with_batch(&mut e);
    assert_eq!(
        e.state.players[0].life, 21,
        "casting a white spell gains 1 life"
    );
    resolve_entire_stack_two_player(&mut e);

    enter_from_hand(&mut e, 0, "plains");
    pass_both_players_with_batch(&mut e);
    assert_eq!(e.state.players[0].life, 22, "a Plains enters");

    // A nonbasic land with the Plains subtype still counts.
    enter_from_hand(&mut e, 0, "savai_triome");
    pass_both_players_with_batch(&mut e);
    assert_eq!(
        e.state.players[0].life, 23,
        "a nonbasic land with the Plains subtype counts"
    );

    // A nonbasic land without a basic land type does not count.
    enter_from_hand(&mut e, 0, "reliquary_tower");
    let _ = pass_both_players_with_batch(&mut e);
    assert_eq!(
        e.state.players[0].life, 23,
        "a land without a basic land type does not trigger"
    );
}

// ============================================================================
// q206-02-talisman-cycle
// ============================================================================

#[test]
fn q206_canary_talisman_simplest_nacre_talisman_pays_three_to_untap_target() {
    let mut e = fresh_engine(206_020_001);
    inject_permanent_on_battlefield(&mut e, 0, "nacre_talisman");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    e.state.objects.get_mut(&land).expect("land").tapped = true;

    cast_named(&mut e, 0, "white_knight", mana(2, 0, 0, 0, 0, 3), vec![]);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the white-spell trigger asks for its permanent target"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(land)))
        .expect("target the tapped land");
    let batch = pass_to_trigger_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("pay-or-pass branch is offered");
    assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
    assert_eq!(
        choice.deciding_player_id, 0,
        "the Talisman controller chooses"
    );

    pay_branch(&mut e, 0);
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exactly {{3}} was paid");
    assert!(
        !e.state.objects[&land].tapped,
        "the target permanent is untapped"
    );
    assert_eq!(
        e.state.objects[&battlefield_object_for_card(&e, 0, "nacre_talisman")].zone,
        Zone::Battlefield
    );
}

#[test]
fn q206_canary_talisman_hardest_malachite_talisman_any_player_cast_and_untap_creature() {
    let mut e = fresh_engine(206_020_002);
    inject_permanent_on_battlefield(&mut e, 0, "malachite_talisman");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    e.state.objects.get_mut(&land).expect("land").tapped = true;
    let target = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");

    cast_named(
        &mut e,
        0,
        "giant_growth",
        mana(0, 0, 0, 0, 1, 3),
        target_object(target),
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the green-spell trigger asks for its permanent target"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(land)))
        .expect("target the tapped land");
    let batch = pass_to_trigger_choice(&mut e);
    assert!(find_resolution_choice(&batch).is_some());
    pay_branch(&mut e, 0);
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(!e.state.objects[&land].tapped);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "the green spell remains on the stack while its trigger resolves"
    );
    resolve_entire_stack_two_player(&mut e);
    let c = e.characteristics(target).expect("characteristics");
    assert_eq!(
        (c.power, c.toughness),
        (Some(5), Some(5)),
        "the green spell itself resolves after the trigger"
    );
}

// ============================================================================
// q206-03-land-count-auras
// ============================================================================

#[test]
fn q206_canary_aura_simplest_blanchwood_armor_counts_live_forests() {
    let mut e = fresh_engine(206_030_001);
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_aura(&mut e, "blanchwood_armor", creature, mana(0, 0, 0, 0, 1, 2));
    let c = e.characteristics(creature).expect("characteristics");
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)), "no Forests yet");

    enter_from_hand(&mut e, 0, "forest");
    let c = e.characteristics(creature).expect("characteristics");
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));

    enter_from_hand(&mut e, 0, "forest");
    let c = e.characteristics(creature).expect("characteristics");
    assert_eq!((c.power, c.toughness), (Some(4), Some(4)));

    enter_from_hand(&mut e, 0, "island");
    let c = e.characteristics(creature).expect("characteristics");
    assert_eq!(
        (c.power, c.toughness),
        (Some(4), Some(4)),
        "an Island is not a Forest"
    );

    // A nonbasic land with the Forest subtype counts, per the basic-land-type ruling family.
    enter_from_hand(&mut e, 0, "taiga");
    let c = e.characteristics(creature).expect("characteristics");
    assert_eq!((c.power, c.toughness), (Some(5), Some(5)));
}

#[test]
fn q206_canary_aura_hardest_quag_sickness_counts_aura_controller_swamps_live() {
    let mut e = fresh_engine(206_030_002);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    // The enchanted creature's controller's Swamp does not count.
    inject_permanent_on_battlefield(&mut e, 1, "swamp");
    cast_aura(&mut e, "quag_sickness", target, mana(0, 0, 1, 0, 0, 2));
    let c = e.characteristics(target).expect("characteristics");
    assert_eq!(
        (c.power, c.toughness),
        (Some(4), Some(4)),
        "the Aura controller controls no Swamps"
    );

    // A nonbasic land with the Swamp subtype counts.
    enter_from_hand(&mut e, 0, "badlands");
    let c = e.characteristics(target).expect("characteristics");
    assert_eq!((c.power, c.toughness), (Some(3), Some(3)));

    enter_from_hand(&mut e, 0, "swamp");
    let c = e.characteristics(target).expect("characteristics");
    assert_eq!((c.power, c.toughness), (Some(2), Some(2)));

    enter_from_hand(&mut e, 0, "island");
    let c = e.characteristics(target).expect("characteristics");
    assert_eq!(
        (c.power, c.toughness),
        (Some(2), Some(2)),
        "an Island is not a Swamp"
    );
}

// ============================================================================
// Full shared scenarios for the remaining cards and interactions
// ============================================================================

fn add_mana(a: ManaGift, b: ManaGift) -> ManaGift {
    ManaGift {
        w: a.w + b.w,
        u: a.u + b.u,
        b: a.b + b.b,
        r: a.r + b.r,
        g: a.g + b.g,
        c: a.c + b.c,
    }
}

fn advance_to_player_main1(e: &mut GameEngine, player: i32) {
    for _ in 0..80 {
        answer_trigger_order_in_engine_order(e);
        if e.state.active_player_id() == player
            && e.state.turn_step == tricerules_core::TurnStep::Main1
        {
            return;
        }
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass toward the requested main phase");
    }
    panic!("game did not reach player {player}'s first main phase");
}

fn cast_color_spell(e: &mut GameEngine, player: i32, color: Color, extra: ManaGift) {
    let (card, base, needs_creature) = match color {
        Color::White => ("holy_day", mana(1, 0, 0, 0, 0, 0), false),
        Color::Blue => ("unsummon", mana(0, 1, 0, 0, 0, 0), true),
        Color::Black => ("dark_ritual", mana(0, 0, 1, 0, 0, 0), false),
        Color::Red => ("seething_song", mana(0, 0, 0, 1, 0, 2), false),
        Color::Green => ("fog", mana(0, 0, 0, 0, 1, 0), false),
    };
    let targets = if needs_creature {
        let dummy = inject_creature_with_stats(e, player as usize, "grizzly_bears", 1, 1);
        target_object(dummy)
    } else {
        vec![]
    };
    cast_named(e, player, card, add_mana(base, extra), targets);
}

fn copy_source_spell(color: Color) -> (&'static str, ManaGift) {
    match color {
        Color::White => ("holy_day", mana(1, 0, 0, 0, 0, 0)),
        Color::Blue => ("opt", mana(0, 1, 0, 0, 0, 0)),
        Color::Black => ("dark_ritual", mana(0, 0, 1, 0, 0, 0)),
        Color::Red => ("seething_song", mana(0, 0, 0, 1, 0, 2)),
        Color::Green => ("fog", mana(0, 0, 0, 0, 1, 0)),
    }
}

struct StaffCase {
    id: &'static str,
    color: Color,
    basic_land: &'static str,
    dual_land: &'static str,
    nonmatching_land: &'static str,
}

const STAFF_CASES: [StaffCase; 5] = [
    StaffCase {
        id: "staff_of_the_mind_magus",
        color: Color::Blue,
        basic_land: "island",
        dual_land: "tundra",
        nonmatching_land: "mountain",
    },
    StaffCase {
        id: "staff_of_the_wild_magus",
        color: Color::Green,
        basic_land: "forest",
        dual_land: "taiga",
        nonmatching_land: "island",
    },
    StaffCase {
        id: "staff_of_the_sun_magus",
        color: Color::White,
        basic_land: "plains",
        dual_land: "savai_triome",
        nonmatching_land: "island",
    },
    StaffCase {
        id: "staff_of_the_death_magus",
        color: Color::Black,
        basic_land: "swamp",
        dual_land: "badlands",
        nonmatching_land: "island",
    },
    StaffCase {
        id: "staff_of_the_flame_magus",
        color: Color::Red,
        basic_land: "mountain",
        dual_land: "savai_triome",
        nonmatching_land: "island",
    },
];

#[test]
fn q206_staff_magus_cards_cast_trigger_color_scope_and_uncast_copy() {
    for (index, case) in STAFF_CASES.iter().enumerate() {
        let seed = 206_011_000 + index as u64 * 10;
        let mut e = fresh_engine(seed);
        inject_permanent_on_battlefield(&mut e, 0, case.id);

        // The controller's matching-color spell triggers exactly one life gain.
        cast_color_spell(&mut e, 0, case.color, ManaGift::default());
        pass_both_players_with_batch(&mut e);
        assert_eq!(
            e.state.players[0].life, 21,
            "{}: matching cast gains 1 life",
            case.id
        );
        assert_eq!(e.state.players[1].life, 20, "{}", case.id);
        resolve_entire_stack_two_player(&mut e);

        // A different color does not trigger.
        let wrong = if case.color == Color::White {
            Color::Green
        } else {
            Color::White
        };
        cast_color_spell(&mut e, 0, wrong, ManaGift::default());
        assert!(
            e.state.pending_triggers.is_empty(),
            "{}: wrong color does not trigger",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].life, 21,
            "{}: wrong color gains no life",
            case.id
        );

        // Another player's matching-color spell does not satisfy "you cast".
        let mut opp = fresh_engine(seed + 1);
        inject_permanent_on_battlefield(&mut opp, 0, case.id);
        advance_to_player_main1(&mut opp, 1);
        cast_color_spell(&mut opp, 1, case.color, ManaGift::default());
        assert!(
            opp.state.pending_triggers.is_empty(),
            "{}: opponent's cast does not trigger",
            case.id
        );
        resolve_entire_stack_two_player(&mut opp);
        assert_eq!(
            opp.state.players[0].life, 20,
            "{}: opponent's cast gains no life",
            case.id
        );

        // A copy put on the stack without casting does not trigger the staff; the original cast
        // still triggers exactly once. Twincast (blue) and Reverberate (red) keep the copy spell
        // off the paired color.
        let mut copy = fresh_engine(seed + 2);
        inject_permanent_on_battlefield(&mut copy, 0, case.id);
        let (source_spell, source_mana) = copy_source_spell(case.color);
        cast_named(&mut copy, 0, source_spell, source_mana, vec![]);
        let original = copy
            .state
            .stack
            .iter()
            .find(|item| item.card_id == source_spell && !item.is_copy)
            .expect("original spell on stack")
            .id;
        let (copy_spell, copy_mana) = if case.color == Color::Blue {
            ("reverberate", mana(0, 0, 0, 2, 0, 0))
        } else {
            ("twincast", mana(0, 2, 0, 0, 0, 0))
        };
        inject_card_into_hand(&mut copy, 0, copy_spell);
        give_mana(&mut copy, 0, copy_mana);
        let copy_slot = hand_index_for_card(&copy, 0, copy_spell);
        copy.apply_scenario_command(0, &cast_spell(copy_slot, target_object(original)))
            .unwrap_or_else(|error| panic!("{}: cast copy spell: {error:?}", case.id));
        // Resolve the copy spell, which puts the uncast copy on the stack above the waiting
        // staff trigger. The copy is not cast, so it creates no second trigger. Drain the whole
        // stack so an erroneous second trigger resolving above the original is observed.
        pass_both_players_with_batch(&mut copy);
        assert_eq!(
            copy.state.stack.iter().filter(|item| item.is_copy).count(),
            1,
            "{}: the copy spell produced one uncast spell copy",
            case.id
        );
        for _ in 0..64 {
            if copy.state.pending_resolution.is_some() {
                copy.apply_scenario_command(0, &submit_resolution_choice(vec![]))
                    .expect("resolve any copied library-look choice without moving cards");
                continue;
            }
            answer_trigger_order_in_engine_order(&mut copy);
            if copy.state.stack.is_empty() && copy.state.pending_triggers.is_empty() {
                break;
            }
            pass_both_players_with_batch(&mut copy);
        }
        assert!(
            copy.state.stack.is_empty(),
            "{}: the whole spell and trigger stack resolves",
            case.id
        );
        assert!(
            copy.state.pending_resolution.is_none(),
            "{}: no copied-spell choice remains pending",
            case.id
        );
        assert_eq!(
            copy.state.players[0].life, 21,
            "{}: only the original cast triggers the staff, not the uncast copy",
            case.id
        );
        assert!(
            copy.state.pending_triggers.is_empty(),
            "{}: uncast copy creates no trigger",
            case.id
        );
    }
}

#[test]
fn q206_staff_magus_cards_land_trigger_scope_and_rulings() {
    for (index, case) in STAFF_CASES.iter().enumerate() {
        let seed = 206_012_000 + index as u64 * 10;
        let mut e = fresh_engine(seed);
        inject_permanent_on_battlefield(&mut e, 0, case.id);

        enter_from_hand(&mut e, 0, case.basic_land);
        pass_both_players_with_batch(&mut e);
        assert_eq!(
            e.state.players[0].life, 21,
            "{}: matching basic land enters",
            case.id
        );

        enter_from_hand(&mut e, 0, case.dual_land);
        pass_both_players_with_batch(&mut e);
        assert_eq!(
            e.state.players[0].life, 22,
            "{}: nonbasic land with the matching basic subtype counts",
            case.id
        );

        enter_from_hand(&mut e, 0, case.nonmatching_land);
        let _ = pass_both_players_with_batch(&mut e);
        assert_eq!(
            e.state.players[0].life, 22,
            "{}: nonmatching basic land does not count",
            case.id
        );

        enter_from_hand(&mut e, 0, "reliquary_tower");
        let _ = pass_both_players_with_batch(&mut e);
        assert_eq!(
            e.state.players[0].life, 22,
            "{}: land without basic subtype does not count",
            case.id
        );

        // An opponent's matching-type land does not satisfy "you control".
        enter_from_hand(&mut e, 1, case.basic_land);
        let _ = pass_both_players_with_batch(&mut e);
        assert_eq!(
            e.state.players[0].life, 22,
            "{}: opponent's matching land does not trigger",
            case.id
        );
    }
}

#[test]
fn q206_staff_magus_wild_magus_triggers_on_cast_prepared_copy() {
    use tricerules_proto::ruled::v1 as rv1;

    // Infirmary Healer // Stream of Life is a green Preparation card: casting the prepared
    // Stream of Life copy from exile is a real cast event (CR 722.3c / 707.12) of a green spell.
    let mut e = fresh_engine(206_013_001);
    inject_permanent_on_battlefield(&mut e, 0, "staff_of_the_wild_magus");
    inject_card_into_hand(&mut e, 0, "infirmary_healer_stream_of_life");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "infirmary_healer_stream_of_life");
    e.apply_scenario_command(0, &cast_spell_face(slot, vec![], 0))
        .expect("cast Infirmary Healer");
    let healer = e
        .state
        .stack
        .iter()
        .find(|item| !item.is_triggered && !item.is_copy)
        .expect("healer spell")
        .id;
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&healer].zone, Zone::Battlefield);
    assert_eq!(
        e.state.players[0].life, 21,
        "casting the green healer triggers Staff of the Wild Magus once"
    );

    let prepared = e.state.prepared_permanents[&healer]
        .active_exile_copy
        .expect("Infirmary Healer enters prepared")
        .object_id;
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    let batch = e.initial_response_batch();
    let player = e.state.players[0].id;
    let action = batch.legal_by_player[&player]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == prepared)
        .expect("prepared Stream of Life copy is castable");
    let command = rv1::RuledCommand {
        cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
            source: Some(rv1::CastSource {
                location: Some(rv1::cast_source::Location::ExileObjectId(prepared)),
                expected_zone_change_generation: Some(action.zone_change_generation),
            }),
            face_index: action.face_index,
            casting_permission_id: action.casting_permission_id,
            cast_method: action.cast_method,
            targets: target_player(0),
            x_value: 0,
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command)
        .expect("cast the prepared copy");
    let spell = e
        .state
        .stack
        .iter()
        .find(|item| item.is_copy && !item.is_triggered)
        .expect("prepared copy spell is on the stack");
    assert!(
        spell.cast_occurrence.is_some(),
        "the prepared copy is actually cast"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 22,
        "casting the green prepared copy triggers Staff of the Wild Magus one more time"
    );
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.pending_triggers.is_empty());
}

struct TalismanCase {
    id: &'static str,
    color: Color,
}

const TALISMAN_CASES: [TalismanCase; 5] = [
    TalismanCase {
        id: "malachite_talisman",
        color: Color::Green,
    },
    TalismanCase {
        id: "hematite_talisman",
        color: Color::Red,
    },
    TalismanCase {
        id: "lapis_lazuli_talisman",
        color: Color::Blue,
    },
    TalismanCase {
        id: "onyx_talisman",
        color: Color::Black,
    },
    TalismanCase {
        id: "nacre_talisman",
        color: Color::White,
    },
];

fn tap_object(e: &mut GameEngine, object: u32) {
    e.state.objects.get_mut(&object).expect("object").tapped = true;
}

fn cast_talisman_trigger(
    e: &mut GameEngine,
    player: i32,
    color: Color,
    extra: ManaGift,
    target_land: u32,
) {
    cast_color_spell(e, player, color, extra);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the matching spell triggers the Talisman target choice"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(target_land)))
        .expect("the Talisman controller chooses the target permanent");
}

#[test]
fn q206_talisman_cards_trigger_any_caster_color_pay_untap_and_decline() {
    for (index, case) in TALISMAN_CASES.iter().enumerate() {
        let seed = 206_021_000 + index as u64 * 10;

        // Pay {3} and untap the chosen target.
        let mut pay = fresh_engine(seed);
        inject_permanent_on_battlefield(&mut pay, 0, case.id);
        let land = inject_permanent_on_battlefield(&mut pay, 0, "forest");
        tap_object(&mut pay, land);
        cast_talisman_trigger(&mut pay, 0, case.color, mana(0, 0, 0, 0, 0, 3), land);
        let batch = pass_to_trigger_choice(&mut pay);
        let choice = find_resolution_choice(&batch).expect("payment branch is offered");
        assert_eq!(
            choice.choice_kind(),
            ChoiceKind::ResolutionBranch,
            "{}: branch choice",
            case.id
        );
        assert_eq!(
            choice.deciding_player_id, 0,
            "{}: controller chooses",
            case.id
        );
        pay_branch(&mut pay, 0);
        assert_eq!(
            pool_of(&pay, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exactly {{3}} is paid",
            case.id
        );
        assert!(
            !pay.state.objects[&land].tapped,
            "{}: target untapped",
            case.id
        );
        assert_eq!(
            pay.state.objects[&battlefield_object_for_card(&pay, 0, case.id)].zone,
            Zone::Battlefield,
            "{}: Talisman remains",
            case.id
        );
        resolve_entire_stack_two_player(&mut pay);
        assert_eq!(pay.state.players[0].life, 20, "{}", case.id);

        // Decline pays nothing and leaves the target tapped.
        let mut decline = fresh_engine(seed + 1);
        inject_permanent_on_battlefield(&mut decline, 0, case.id);
        let land = inject_permanent_on_battlefield(&mut decline, 0, "forest");
        tap_object(&mut decline, land);
        cast_talisman_trigger(&mut decline, 0, case.color, mana(0, 0, 0, 0, 0, 3), land);
        let batch = pass_to_trigger_choice(&mut decline);
        let choice = find_resolution_choice(&batch).expect("decline branch is offered");
        assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
        decline
            .apply_scenario_command(
                0,
                &submit_resolution_decision(ResolutionChoiceDecision::Decline),
            )
            .expect("decline the optional payment");
        assert_eq!(
            pool_of(&decline, 0),
            (0, 0, 0, 0, 0, 3),
            "{}: declining spends no {{{{3}}}}",
            case.id
        );
        assert!(
            decline.state.objects[&land].tapped,
            "{}: declining does not untap",
            case.id
        );
        resolve_entire_stack_two_player(&mut decline);

        // An opponent's matching spell still triggers; only the Talisman controller pays.
        let mut opp = fresh_engine(seed + 2);
        inject_permanent_on_battlefield(&mut opp, 0, case.id);
        let land = inject_permanent_on_battlefield(&mut opp, 0, "forest");
        tap_object(&mut opp, land);
        advance_to_player_main1(&mut opp, 1);
        give_mana(&mut opp, 0, mana(0, 0, 0, 0, 0, 3));
        cast_talisman_trigger(&mut opp, 1, case.color, ManaGift::default(), land);
        let batch = pass_to_trigger_choice(&mut opp);
        let choice = find_resolution_choice(&batch).expect("opponent cast offers branch");
        assert_eq!(
            choice.deciding_player_id, 0,
            "{}: Talisman controller chooses",
            case.id
        );
        pay_branch(&mut opp, 0);
        assert_eq!(
            pool_of(&opp, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: controller paid {{3}}",
            case.id
        );
        assert!(
            !opp.state.objects[&land].tapped,
            "{}: opponent's spell still untaps the target",
            case.id
        );
        resolve_entire_stack_two_player(&mut opp);

        // A different color does not trigger and does not spend the held mana.
        let mut wrong = fresh_engine(seed + 3);
        inject_permanent_on_battlefield(&mut wrong, 0, case.id);
        let land = inject_permanent_on_battlefield(&mut wrong, 0, "forest");
        tap_object(&mut wrong, land);
        let wrong_color = if case.color == Color::White {
            Color::Green
        } else {
            Color::White
        };
        cast_color_spell(&mut wrong, 0, wrong_color, mana(0, 0, 0, 0, 0, 3));
        assert!(
            wrong.state.pending_triggers.is_empty(),
            "{}: wrong color does not trigger",
            case.id
        );
        resolve_entire_stack_two_player(&mut wrong);
        assert_eq!(
            pool_of(&wrong, 0),
            (0, 0, 0, 0, 0, 3),
            "{}: wrong color spends no extra mana",
            case.id
        );
        assert!(wrong.state.objects[&land].tapped, "{}", case.id);
    }
}

#[test]
fn q206_talisman_cards_stale_target_fizzles_and_underfunded_payment_is_atomic() {
    for (index, case) in TALISMAN_CASES.iter().enumerate() {
        let seed = 206_022_000 + index as u64 * 10;

        // Target leaves before the trigger resolves: the trigger fizzles before any payment.
        let mut stale = fresh_engine(seed);
        inject_permanent_on_battlefield(&mut stale, 0, case.id);
        let creature = inject_creature_with_stats(&mut stale, 0, "grizzly_bears", 2, 2);
        tap_object(&mut stale, creature);
        cast_color_spell(&mut stale, 0, case.color, mana(0, 0, 0, 0, 0, 3));
        stale
            .apply_scenario_command(0, &choose_trigger_target(target_object(creature)))
            .expect("target the tapped creature");
        move_permanent_to_graveyard(&mut stale, 0, creature);
        let batch = pass_both_players_with_batch(&mut stale);
        assert!(
            find_resolution_choice(&batch).is_none(),
            "{}: a trigger with only an illegal target fizzles without an offer",
            case.id
        );
        assert_eq!(
            pool_of(&stale, 0),
            (0, 0, 0, 0, 0, 3),
            "{}: fizzling charges no payment",
            case.id
        );
        assert_eq!(
            stale.state.objects[&battlefield_object_for_card(&stale, 0, case.id)].zone,
            Zone::Battlefield
        );

        // Selecting the payment branch without {3} is rejected atomically.
        let mut poor = fresh_engine(seed + 1);
        inject_permanent_on_battlefield(&mut poor, 0, case.id);
        let land = inject_permanent_on_battlefield(&mut poor, 0, "forest");
        tap_object(&mut poor, land);
        cast_talisman_trigger(&mut poor, 0, case.color, ManaGift::default(), land);
        let batch = pass_to_trigger_choice(&mut poor);
        assert!(find_resolution_choice(&batch).is_some());
        poor.apply_scenario_command(0, &select_branch(0))
            .expect("select the pay branch");
        assert!(
            submit_mana_resolution_decision(&mut poor, 0, ResolutionChoiceDecision::PayMana)
                .is_err(),
            "{}: underfunded {{3}} payment is rejected",
            case.id
        );
        assert_eq!(
            pool_of(&poor, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: rejected payment spends no mana",
            case.id
        );
        assert!(
            poor.state.objects[&land].tapped,
            "{}: rejected payment does not untap",
            case.id
        );
    }
}

#[test]
fn q206_talisman_targets_any_permanent_including_opponents_and_untapped_targets() {
    let mut e = fresh_engine(206_023_001);
    inject_permanent_on_battlefield(&mut e, 0, "nacre_talisman");
    let opp_land = inject_permanent_on_battlefield(&mut e, 1, "island");
    tap_object(&mut e, opp_land);
    cast_talisman_trigger(&mut e, 0, Color::White, mana(0, 0, 0, 0, 0, 3), opp_land);
    let batch = pass_to_trigger_choice(&mut e);
    assert!(find_resolution_choice(&batch).is_some());
    pay_branch(&mut e, 0);
    assert_eq!(
        e.state.objects[&opp_land].controller, e.state.players[1].id,
        "the opponent still controls the untapped land"
    );
    assert!(!e.state.objects[&opp_land].tapped);
    resolve_entire_stack_two_player(&mut e);

    let mut untapped = fresh_engine(206_023_002);
    inject_permanent_on_battlefield(&mut untapped, 0, "nacre_talisman");
    let land = inject_permanent_on_battlefield(&mut untapped, 0, "forest");
    cast_talisman_trigger(&mut untapped, 0, Color::White, mana(0, 0, 0, 0, 0, 3), land);
    let batch = pass_to_trigger_choice(&mut untapped);
    assert!(find_resolution_choice(&batch).is_some());
    pay_branch(&mut untapped, 0);
    assert_eq!(pool_of(&untapped, 0), (0, 0, 0, 0, 0, 0));
    assert!(!untapped.state.objects[&land].tapped);
}

struct AuraCase {
    id: &'static str,
    basic_land: &'static str,
    dual_land: &'static str,
    delta_power: i32,
    delta_toughness: i32,
    base_power: i32,
    base_toughness: i32,
    payment: fn() -> ManaGift,
}

fn pay_green_two_g() -> ManaGift {
    mana(0, 0, 0, 0, 1, 2)
}

fn pay_red_two_r() -> ManaGift {
    mana(0, 0, 0, 1, 0, 2)
}

fn pay_black_two_b() -> ManaGift {
    mana(0, 0, 1, 0, 0, 2)
}

const AURA_CASES: [AuraCase; 3] = [
    AuraCase {
        id: "blanchwood_armor",
        basic_land: "forest",
        dual_land: "taiga",
        delta_power: 1,
        delta_toughness: 1,
        base_power: 2,
        base_toughness: 2,
        payment: pay_green_two_g,
    },
    AuraCase {
        id: "granite_grip",
        basic_land: "mountain",
        dual_land: "taiga",
        delta_power: 1,
        delta_toughness: 0,
        base_power: 2,
        base_toughness: 2,
        payment: pay_red_two_r,
    },
    AuraCase {
        id: "quag_sickness",
        basic_land: "swamp",
        dual_land: "badlands",
        delta_power: -1,
        delta_toughness: -1,
        base_power: 4,
        base_toughness: 4,
        payment: pay_black_two_b,
    },
];

fn aura_stats(e: &GameEngine, object: u32) -> (i32, i32) {
    let c = e.characteristics(object).expect("characteristics");
    (
        c.power.expect("power") as i32,
        c.toughness.expect("toughness") as i32,
    )
}

#[test]
fn q206_land_count_auras_scale_live_with_aura_controller_basic_subtype_lands() {
    for (index, case) in AURA_CASES.iter().enumerate() {
        let seed = 206_031_000 + index as u64 * 10;
        let mut e = fresh_engine(seed);
        let target = inject_creature_with_stats(
            &mut e,
            1,
            "grizzly_bears",
            case.base_power as u32,
            case.base_toughness as u32,
        );
        // The enchanted creature's controller owns a matching land; it must not count.
        inject_permanent_on_battlefield(&mut e, 1, case.basic_land);
        let aura = cast_aura(&mut e, case.id, target, (case.payment)());
        assert_eq!(
            aura_stats(&e, target),
            (case.base_power, case.base_toughness),
            "{}: opponent's land does not count",
            case.id
        );

        enter_from_hand(&mut e, 1, case.basic_land);
        assert_eq!(
            aura_stats(&e, target),
            (case.base_power, case.base_toughness),
            "{}: another opponent land still does not count",
            case.id
        );

        let first = enter_from_hand(&mut e, 0, case.basic_land);
        assert_eq!(
            aura_stats(&e, target),
            (
                case.base_power + case.delta_power,
                case.base_toughness + case.delta_toughness
            ),
            "{}: one controlled matching basic land",
            case.id
        );

        let second = enter_from_hand(&mut e, 0, case.dual_land);
        assert_eq!(
            aura_stats(&e, target),
            (
                case.base_power + 2 * case.delta_power,
                case.base_toughness + 2 * case.delta_toughness
            ),
            "{}: nonbasic land with matching subtype counts",
            case.id
        );

        enter_from_hand(&mut e, 0, "island");
        assert_eq!(
            aura_stats(&e, target),
            (
                case.base_power + 2 * case.delta_power,
                case.base_toughness + 2 * case.delta_toughness
            ),
            "{}: nonmatching land does not count",
            case.id
        );

        enter_from_hand(&mut e, 0, "reliquary_tower");
        assert_eq!(
            aura_stats(&e, target),
            (
                case.base_power + 2 * case.delta_power,
                case.base_toughness + 2 * case.delta_toughness
            ),
            "{}: land without basic subtype does not count",
            case.id
        );

        move_permanent_to_graveyard(&mut e, 0, second);
        assert_eq!(
            aura_stats(&e, target),
            (
                case.base_power + case.delta_power,
                case.base_toughness + case.delta_toughness
            ),
            "{}: removing a matching land updates the bonus live",
            case.id
        );
        move_permanent_to_graveyard(&mut e, 0, first);
        assert_eq!(
            aura_stats(&e, target),
            (case.base_power, case.base_toughness),
            "{}: bonus returns to zero with no matching lands",
            case.id
        );

        // The attached Aura falls off when its enchanted creature leaves.
        move_permanent_to_graveyard(&mut e, 1, target);
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&aura].zone,
            Zone::Graveyard,
            "{}: Aura is put into its owner's graveyard after its creature leaves",
            case.id
        );
    }
}

#[test]
fn q206_land_count_auras_fizzle_stale_targets_and_reject_noncreatures() {
    for (index, case) in AURA_CASES.iter().enumerate() {
        let seed = 206_032_000 + index as u64 * 10;

        // Aura spell's target leaves before resolution: the Aura spell fizzles to the graveyard.
        let mut stale = fresh_engine(seed);
        let target = inject_creature_with_stats(&mut stale, 0, "grizzly_bears", 2, 2);
        let aura_card = inject_card_into_hand(&mut stale, 0, case.id);
        give_mana(&mut stale, 0, (case.payment)());
        let slot = hand_index_for_card(&stale, 0, case.id);
        stale
            .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
            .expect("cast the Aura spell");
        move_permanent_to_graveyard(&mut stale, 0, target);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            stale.state.objects[&aura_card].zone,
            Zone::Graveyard,
            "{}: stale Aura spell fizzles",
            case.id
        );
        assert_eq!(
            pool_of(&stale, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: the rejected target still spent the cast mana",
            case.id
        );

        // Enchant creature rejects a land target atomically.
        let mut illegal = fresh_engine(seed + 1);
        let land = inject_permanent_on_battlefield(&mut illegal, 0, "forest");
        inject_card_into_hand(&mut illegal, 0, case.id);
        give_mana(&mut illegal, 0, (case.payment)());
        let slot = hand_index_for_card(&illegal, 0, case.id);
        let before = pool_of(&illegal, 0);
        assert!(
            illegal
                .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
                .is_err(),
            "{}: Enchant creature cannot target a land",
            case.id
        );
        assert_eq!(pool_of(&illegal, 0), before, "{}: no mana spent", case.id);
        assert!(illegal.state.stack.is_empty());
    }
}
