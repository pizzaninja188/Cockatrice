//! Actual-card scenarios for one-shot blink: "exile target ..., then return it (that card) to the
//! battlefield under its owner's (your) control." A Program `Exile` publishes the exact exiled
//! incarnation and `ReturnTriggeredCard(reference: PreviousEffectObject)` returns that card in
//! the same resolution.
//!
//! CR 400.7: the returned card is a new object, so counters are gone and enters-the-battlefield
//! abilities trigger again. CR 111.8: an exiled token can't come back. CR 608.2b: a spell whose
//! sole target is illegal doesn't resolve. CR 700.2: chosen modes resolve in printed order, so Go
//! Ninja Go reads the greatest power after its first mode's return. Every card's rulings repeat
//! the new-object and token points; Cloudshift's and Restoration Angel's add that "under your
//! control" keeps a creature you had borrowed.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, CastMethod, CastSpell, ChooseTriggerTarget, ResolutionChoiceDecision,
    RuledCommand, SubmitResolutionChoice, TargetRef,
};

fn engine(seed: u64, p0_specials: &[&str], p1_specials: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", p0_specials),
        deck_with("forest", p1_specials),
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

fn generation(e: &GameEngine, object: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object)
        .copied()
        .unwrap_or(0)
}

fn mana(w: u32, u: u32, r: u32, c: u32) -> ManaGift {
    ManaGift {
        w,
        u,
        r,
        c,
        ..Default::default()
    }
}

fn cast_from_hand(e: &mut GameEngine, card_id: &str, gift: ManaGift, targets: Vec<TargetRef>) {
    ensure_card_in_hand(e, 0, card_id);
    give_mana(e, 0, gift);
    let slot = hand_index_for_card(e, 0, card_id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
}

fn choose_trigger_targets(targets: Vec<TargetRef>, decline: bool) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

/// Assert `object` left and came back as a new battlefield incarnation under `controller`.
fn assert_blinked(e: &GameEngine, object: u32, before: u64, controller: i32, label: &str) {
    let returned = &e.state.objects[&object];
    assert_eq!(returned.zone, Zone::Battlefield, "{label}: returned");
    assert_eq!(
        generation(e, object),
        before + 2,
        "{label}: one move to exile and one back (CR 400.7)"
    );
    assert_eq!(returned.controller, controller, "{label}: controller");
    assert!(
        e.state.players[controller as usize]
            .battlefield
            .contains(&object),
        "{label}: on its new controller's battlefield"
    );
}

#[test]
fn momentary_blink_returns_a_new_object_that_enters_again_and_flashes_back() {
    let mut e = engine(9_439_001, &["momentary_blink", "elvish_visionary"], &[]);
    let visionary = relocate_to_battlefield(&mut e, 0, "elvish_visionary", false);
    e.state
        .objects
        .get_mut(&visionary)
        .unwrap()
        .set_counter(CounterKind::PlusOnePlusOne, 2);
    let before = generation(&e, visionary);
    let hand_before = e.state.players[0].hand.len();

    cast_from_hand(
        &mut e,
        "momentary_blink",
        mana(1, 0, 0, 1),
        target_object(visionary),
    );
    let blink = e
        .state
        .stack
        .last()
        .expect("Momentary Blink on the stack")
        .id;
    resolve_entire_stack_two_player(&mut e);

    assert_blinked(&e, visionary, before, 0, "hand cast");
    assert_eq!(
        e.state.objects[&visionary].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "counters on the exiled creature cease to exist"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "Momentary Blink left the hand and the returned Elvish Visionary's ETB drew a card"
    );
    assert!(e.state.stack.is_empty() && e.state.pending_triggers.is_empty());
    assert_eq!(e.state.objects[&blink].zone, Zone::Graveyard);

    // CR 702.34a: flashback {3}{U} from the graveyard, then the card is exiled.
    let before = generation(&e, visionary);
    give_mana(&mut e, 0, mana(0, 1, 0, 3));
    let flashback = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(blink, generation(&e, blink))),
            targets: target_object(visionary),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &flashback)
        .expect("flash back Momentary Blink");
    resolve_entire_stack_two_player(&mut e);
    assert_blinked(&e, visionary, before, 0, "flashback cast");
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "the second return draws again"
    );
    assert_eq!(e.state.objects[&blink].zone, Zone::Exile);
}

#[test]
fn owners_control_and_your_control_returns_differ_for_a_borrowed_creature() {
    let mut e = engine(9_439_002, &["momentary_blink", "cloudshift"], &[]);
    let owner_return = inject_creature_under_foreign_control(&mut e, 1, 0, "grizzly_bears");
    let your_return = inject_creature_under_foreign_control(&mut e, 1, 0, "hill_giant");

    let before = generation(&e, owner_return);
    cast_from_hand(
        &mut e,
        "momentary_blink",
        mana(1, 0, 0, 1),
        target_object(owner_return),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_blinked(
        &e,
        owner_return,
        before,
        1,
        "Momentary Blink: owner's control",
    );
    assert!(!e.state.players[0].battlefield.contains(&owner_return));

    let before = generation(&e, your_return);
    cast_from_hand(
        &mut e,
        "cloudshift",
        mana(1, 0, 0, 0),
        target_object(your_return),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_blinked(&e, your_return, before, 0, "Cloudshift: your control");
    assert_eq!(e.state.objects[&your_return].owner, 1);
    assert_eq!(
        e.state.objects[&your_return].base_controller, 0,
        "the return itself grants indefinite control, not a layer-2 effect"
    );
}

#[test]
fn an_exiled_token_does_not_return() {
    let mut e = engine(9_439_003, &["cloudshift"], &[]);
    let token = inject_creature_on_battlefield(&mut e, 0, "soldier_w_1_1");
    cast_from_hand(&mut e, "cloudshift", mana(1, 0, 0, 0), target_object(token));
    resolve_entire_stack_two_player(&mut e);
    assert!(
        !e.state.players[0].battlefield.contains(&token),
        "CR 111.8: the token stays out of play"
    );
    assert!(e
        .state
        .objects
        .get(&token)
        .is_none_or(|object| object.zone != Zone::Battlefield));
}

#[test]
fn ephemerate_blinks_then_exiles_itself_with_rebound() {
    let mut e = engine(9_439_004, &["ephemerate", "elvish_visionary"], &[]);
    let visionary = relocate_to_battlefield(&mut e, 0, "elvish_visionary", false);
    let before = generation(&e, visionary);
    cast_from_hand(
        &mut e,
        "ephemerate",
        mana(1, 0, 0, 0),
        target_object(visionary),
    );
    let ephemerate = e.state.stack.last().unwrap().id;
    resolve_entire_stack_two_player(&mut e);
    assert_blinked(&e, visionary, before, 0, "Ephemerate");
    assert_eq!(
        e.state.objects[&ephemerate].zone,
        Zone::Exile,
        "CR 702.88a: a hand-cast rebound spell is exiled as it resolves"
    );
    let snapshot = e.diagnostic_snapshot().expect("snapshot");
    let scheduled = snapshot["state"]["scheduled_rebounds"]
        .as_array()
        .expect("scheduled rebounds");
    assert_eq!(scheduled.len(), 1);
    assert_eq!(
        scheduled[0]["exiled"]["object_id"],
        serde_json::json!(ephemerate)
    );
}

#[test]
fn ephemerate_with_an_illegal_sole_target_does_not_resolve_or_rebound() {
    let mut e = engine(9_439_005, &["ephemerate", "grizzly_bears"], &[]);
    let bears = relocate_to_battlefield(&mut e, 0, "grizzly_bears", false);
    cast_from_hand(&mut e, "ephemerate", mana(1, 0, 0, 0), target_object(bears));
    let ephemerate = e.state.stack.last().unwrap().id;
    move_permanent_to_graveyard(&mut e, 0, bears);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&ephemerate].zone,
        Zone::Graveyard,
        "2019-06-14 ruling: no rebound when the spell doesn't resolve"
    );
    let snapshot = e.diagnostic_snapshot().expect("snapshot");
    assert!(snapshot["state"]["scheduled_rebounds"]
        .as_array()
        .is_none_or(Vec::is_empty));
}

fn go_ninja_go_setup(seed: u64) -> (GameEngine, u32, u32) {
    let mut e = engine(seed, &["go_ninja_go", "hill_giant"], &["serra_angel"]);
    let giant = relocate_to_battlefield(&mut e, 0, "hill_giant", false);
    e.state
        .objects
        .get_mut(&giant)
        .unwrap()
        .set_counter(CounterKind::PlusOnePlusOne, 2);
    let angel = relocate_to_battlefield(&mut e, 1, "serra_angel", false);
    ensure_card_in_hand(&mut e, 0, "go_ninja_go");
    give_mana(&mut e, 0, mana(1, 0, 1, 0));
    (e, giant, angel)
}

#[test]
fn go_ninja_go_damage_mode_alone_uses_the_current_greatest_power() {
    let (mut e, giant, angel) = go_ninja_go_setup(9_439_006);
    assert_eq!(e.effective_power(giant), Some(5));
    let slot = hand_index_for_card(&e, 0, "go_ninja_go");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(angel))]))
        .expect("cast Go Ninja Go, damage mode");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&angel].zone,
        Zone::Graveyard,
        "5 damage kills a 4/4"
    );
    assert_eq!(
        e.state.objects[&giant].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
}

#[test]
fn go_ninja_go_both_modes_read_power_after_the_blink() {
    let (mut e, giant, angel) = go_ninja_go_setup(9_439_007);
    let before = generation(&e, giant);
    let slot = hand_index_for_card(&e, 0, "go_ninja_go");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(giant)), (1, target_object(angel))],
        ),
    )
    .expect("cast Go Ninja Go, both modes");
    resolve_entire_stack_two_player(&mut e);
    assert_blinked(&e, giant, before, 0, "Go Ninja Go mode 1");
    assert_eq!(e.effective_power(giant), Some(3), "the counters are gone");
    assert_eq!(
        e.state.objects[&angel].zone,
        Zone::Battlefield,
        "mode 2 runs after mode 1, so it deals 3, not 5"
    );
    assert_eq!(e.state.objects[&angel].damage, 3);
}

#[test]
fn settle_beyond_reality_exiles_theirs_and_blinks_yours() {
    let mut e = engine(
        9_439_008,
        &["settle_beyond_reality", "grizzly_bears"],
        &["hill_giant"],
    );
    let bears = relocate_to_battlefield(&mut e, 0, "grizzly_bears", false);
    let giant = relocate_to_battlefield(&mut e, 1, "hill_giant", false);
    let before = generation(&e, bears);
    ensure_card_in_hand(&mut e, 0, "settle_beyond_reality");
    give_mana(&mut e, 0, mana(1, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "settle_beyond_reality");
    // Mode 1 can't target a creature you control; mode 2 can't target one you don't.
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(0, target_object(bears))]))
        .is_err());
    assert!(e
        .apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, target_object(giant))]))
        .is_err());
    e.apply_scenario_command(
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(giant)), (1, target_object(bears))],
        ),
    )
    .expect("cast Settle Beyond Reality, both modes");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&giant].zone,
        Zone::Exile,
        "mode 1 has no return"
    );
    assert_blinked(&e, bears, before, 0, "Settle Beyond Reality mode 2");
}

fn advance_to_own_end_step_trigger(e: &mut GameEngine) {
    for _ in 0..12 {
        if e.state.turn_step == TurnStep::EndStep {
            break;
        }
        let active = e.state.active_player_id();
        e.apply_scenario_command(active, &primitive_yield())
            .expect("advance to the end step");
    }
    assert_eq!(e.state.turn_step, TurnStep::EndStep);
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "Teleportation Circle triggers"
    );
}

#[test]
fn teleportation_circle_blinks_up_to_one_artifact_or_creature_at_your_end_step() {
    let mut e = engine(
        9_439_009,
        &["teleportation_circle", "ornithopter", "grizzly_bears"],
        &[],
    );
    relocate_to_battlefield(&mut e, 0, "teleportation_circle", false);
    let thopter = relocate_to_battlefield(&mut e, 0, "ornithopter", false);
    let bears = relocate_to_battlefield(&mut e, 0, "grizzly_bears", false);
    let thopter_before = generation(&e, thopter);
    let bears_before = generation(&e, bears);

    advance_to_own_end_step_trigger(&mut e);
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(thopter), false))
        .expect("target the artifact creature");
    pass_both_players(&mut e);
    assert!(e.state.stack.is_empty());
    assert_blinked(&e, thopter, thopter_before, 0, "Teleportation Circle");
    assert_eq!(generation(&e, bears), bears_before);
}

#[test]
fn teleportation_circle_with_no_target_does_nothing() {
    let mut e = engine(9_439_011, &["teleportation_circle", "ornithopter"], &[]);
    relocate_to_battlefield(&mut e, 0, "teleportation_circle", false);
    let thopter = relocate_to_battlefield(&mut e, 0, "ornithopter", false);
    let before = generation(&e, thopter);
    advance_to_own_end_step_trigger(&mut e);
    e.apply_scenario_command(0, &choose_trigger_targets(Vec::new(), false))
        .expect("choose zero targets");
    pass_both_players(&mut e);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(generation(&e, thopter), before);
}

fn answer_blink_choice(e: &mut GameEngine, decision: ResolutionChoiceDecision) {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Restoration Angel asks \"you may\" on resolution");
    assert_eq!(pending.deciding_player, 0);
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                resolution_prompt_id: 0,
                decision: decision as i32,
                selected_branch_index: 0,
                ..Default::default()
            })),
        },
    )
    .expect("answer the optional blink");
}

fn cast_restoration_angel_and_target(e: &mut GameEngine, target: u32) {
    cast_from_hand(e, "restoration_angel", mana(1, 0, 0, 3), Vec::new());
    pass_both_players(e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(target), false))
        .expect("target a non-Angel creature you control");
    pass_both_players(e);
}

#[test]
fn restoration_angel_may_blink_a_non_angel_creature_under_your_control() {
    let mut e = engine(
        9_439_010,
        &["restoration_angel", "restoration_angel", "serra_angel"],
        &[],
    );
    let other_angel = relocate_to_battlefield(&mut e, 0, "serra_angel", false);
    let borrowed = inject_creature_under_foreign_control(&mut e, 1, 0, "grizzly_bears");

    // The trigger is targeted, so its target is chosen as it goes on the stack; an Angel is not
    // a legal choice.
    cast_from_hand(&mut e, "restoration_angel", mana(1, 0, 0, 3), Vec::new());
    pass_both_players(&mut e);
    assert!(
        e.apply_scenario_command(
            0,
            &choose_trigger_targets(target_object(other_angel), false)
        )
        .is_err(),
        "an Angel is not a legal target"
    );
    let before = generation(&e, borrowed);
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(borrowed), false))
        .expect("target the borrowed non-Angel creature");
    pass_both_players(&mut e);
    answer_blink_choice(&mut e, ResolutionChoiceDecision::SelectBranch);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_blinked(&e, borrowed, before, 0, "Restoration Angel");
    assert_eq!(e.state.objects[&borrowed].owner, 1);

    // Declining on resolution leaves the target alone.
    let before = generation(&e, borrowed);
    cast_restoration_angel_and_target(&mut e, borrowed);
    answer_blink_choice(&mut e, ResolutionChoiceDecision::Decline);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(generation(&e, borrowed), before);
    assert_eq!(e.state.objects[&borrowed].zone, Zone::Battlefield);
}
