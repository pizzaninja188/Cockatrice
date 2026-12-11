//! Issue #550: additional main phases and phase-state conditions (CR 500.8, 505.1a-b, 603.4)
//! through Seize the Day, Genji Glove and Raph & Leo, Sibling Rivals.
//!
//! Each turn is driven through the authoritative command path. Expectations come from the
//! printed cards, the rulings and the rules, not from emitted effects: "after this main phase,
//! there is an additional combat phase followed by an additional main phase" puts both directly
//! after the main phase in which it resolves, the added main phase is the turn's second main
//! phase when it follows the first, and "if it's the first combat phase of the turn" holds only
//! in the turn's first combat phase, never in a combat phase an effect added after it.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, DeclareAttackers};

const SEIZE: &str = "seize_the_day";
const GLOVE: &str = "genji_glove";
const RAPH_AND_LEO: &str = "raph_&_leo,_sibling_rivals";
const CHEERLEADER: &str = "acrobatic_cheerleader";

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &[SEIZE, GLOVE, RAPH_AND_LEO, CHEERLEADER]),
        deck_with("forest", &[]),
    ]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn life(engine: &GameEngine, player: usize) -> i32 {
    engine.state.players[player].life
}

/// Pass empty-stack priority rounds until `step`, recording each step entered on the way.
/// Declares no attackers in a declare attackers step whose attackers are still undeclared.
fn advance_to(engine: &mut GameEngine, step: TurnStep) -> Vec<TurnStep> {
    let mut trace = Vec::new();
    for _ in 0..40 {
        if engine.state.turn_step == step {
            return trace;
        }
        assert!(
            engine.state.stack.is_empty(),
            "no stack item while advancing"
        );
        assert!(
            engine.state.pending_triggers.is_empty(),
            "no unanswered trigger while advancing"
        );
        let attackers_declared = engine
            .state
            .combat
            .as_ref()
            .is_some_and(|combat| combat.attackers_declared);
        if engine.state.turn_step == TurnStep::DeclareAttackers && !attackers_declared {
            engine
                .apply_scenario_command(0, &primitive_yield())
                .expect("declare no attackers");
        } else {
            pass_priority_round(engine);
        }
        trace.push(engine.state.turn_step);
    }
    panic!("did not reach {step:?}; visited {trace:?}");
}

/// The phases entered on the way to `step`: each main phase, beginning of combat and end step.
fn phases_until(engine: &mut GameEngine, step: TurnStep) -> Vec<TurnStep> {
    advance_to(engine, step)
        .into_iter()
        .filter(|step| {
            matches!(
                step,
                TurnStep::Main1 | TurnStep::BeginCombat | TurnStep::Main2 | TurnStep::EndStep
            )
        })
        .collect()
}

/// From the beginning of combat, enter the declare attackers step and declare `attackers`.
fn attack_with(engine: &mut GameEngine, attackers: &[u32]) {
    assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
    pass_priority_round(engine);
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
    let legal = engine.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .clone();
    let assignments = attackers
        .iter()
        .map(|attacker| {
            legal
                .iter()
                .find(|assignment| assignment.attacker_object_id == *attacker)
                .cloned()
                .unwrap_or_else(|| panic!("{attacker} may attack"))
        })
        .collect();
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DeclareAttackers(DeclareAttackers { assignments })),
            },
        )
        .expect("declare attackers");
}

fn choose_trigger_targets(engine: &mut GameEngine, targets: &[u32]) {
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                    targets: targets.iter().flat_map(|id| target_object(*id)).collect(),
                    ..Default::default()
                })),
            },
        )
        .expect("choose the trigger targets");
}

/// Number of triggered abilities waiting for targets or already on the stack.
fn triggered_abilities_waiting(engine: &GameEngine) -> usize {
    engine.state.pending_triggers.len() + engine.state.stack.len()
}

/// Cast Seize the Day from hand targeting `target`, leaving it on the stack.
fn cast_seize_the_day(engine: &mut GameEngine, target: u32) {
    relocate_to_hand(engine, 0, SEIZE);
    give_mana(
        engine,
        0,
        ManaGift {
            r: 1,
            c: 3,
            ..Default::default()
        },
    );
    let index = hand_index_for_card(engine, 0, SEIZE);
    engine
        .apply_scenario_command(0, &cast_spell(index, target_object(target)))
        .expect("cast Seize the Day");
    assert_eq!(engine.state.stack.len(), 1);
}

fn tapped_bears(engine: &mut GameEngine) -> u32 {
    let bears = inject_creature_on_battlefield(engine, 0, "grizzly_bears");
    engine.state.objects.get_mut(&bears).expect("bears").tapped = true;
    bears
}

#[test]
fn issue_550_seize_the_day_adds_a_combat_then_a_main_phase_after_the_precombat_main_phase() {
    let mut engine = engine(550_001);
    let bears = tapped_bears(&mut engine);
    cast_seize_the_day(&mut engine, bears);
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        !engine.state.objects[&bears].tapped,
        "untap target creature"
    );
    assert_eq!(engine.state.turn_step, TurnStep::Main1);

    assert_eq!(
        phases_until(&mut engine, TurnStep::EndStep),
        [
            TurnStep::BeginCombat,
            TurnStep::Main2,
            TurnStep::BeginCombat,
            TurnStep::Main2,
            TurnStep::EndStep,
        ],
        "the added combat and main phase occur, in that order, before the ordinary combat"
    );
}

#[test]
fn issue_550_seize_the_day_in_the_postcombat_main_phase_adds_both_before_the_end_step() {
    let mut engine = engine(550_002);
    let bears = tapped_bears(&mut engine);
    assert_eq!(
        phases_until(&mut engine, TurnStep::Main2),
        [TurnStep::BeginCombat, TurnStep::Main2]
    );
    cast_seize_the_day(&mut engine, bears);
    resolve_entire_stack_two_player(&mut engine);
    assert!(!engine.state.objects[&bears].tapped);

    assert_eq!(
        phases_until(&mut engine, TurnStep::EndStep),
        [TurnStep::BeginCombat, TurnStep::Main2, TurnStep::EndStep]
    );
}

#[test]
fn issue_550_seize_the_day_with_an_illegal_target_adds_no_phases() {
    // Ruling (2018-12-07): if the target becomes illegal, the spell doesn't resolve and there is
    // no additional combat phase or main phase (CR 608.2b).
    let mut engine = engine(550_003);
    let bears = tapped_bears(&mut engine);
    cast_seize_the_day(&mut engine, bears);
    move_permanent_to_graveyard(&mut engine, 0, bears);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(
        phases_until(&mut engine, TurnStep::EndStep),
        [TurnStep::BeginCombat, TurnStep::Main2, TurnStep::EndStep]
    );
}

#[test]
fn issue_550_an_added_main_phase_is_the_second_main_phase() {
    // Acrobatic Cheerleader: "At the beginning of your second main phase, if this creature is
    // tapped, ..." The added main phase is the turn's second (CR 505.1b).
    let mut engine = engine(550_004);
    let cheerleader = relocate_to_battlefield(&mut engine, 0, CHEERLEADER, true);
    let bears = tapped_bears(&mut engine);
    cast_seize_the_day(&mut engine, bears);
    resolve_entire_stack_two_player(&mut engine);

    advance_to(&mut engine, TurnStep::BeginCombat);
    advance_to(&mut engine, TurnStep::Main2);
    assert_eq!(
        triggered_abilities_waiting(&engine),
        1,
        "the second main phase begins: the tapped Cheerleader's Survival trigger"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&cheerleader]
            .counters
            .values()
            .sum::<u32>(),
        1,
        "a flying counter"
    );
}

#[test]
fn issue_550_the_ordinary_postcombat_main_phase_after_an_added_one_is_not_the_second() {
    // The Cheerleader is untapped as the added (second) main phase begins, so it does not
    // trigger; it then attacks in the ordinary combat. The ordinary postcombat main phase is the
    // turn's third main phase and is not "your second main phase".
    let mut engine = engine(550_005);
    let cheerleader = relocate_to_battlefield(&mut engine, 0, CHEERLEADER, false);
    let bears = tapped_bears(&mut engine);
    cast_seize_the_day(&mut engine, bears);
    resolve_entire_stack_two_player(&mut engine);

    advance_to(&mut engine, TurnStep::BeginCombat);
    advance_to(&mut engine, TurnStep::Main2);
    assert_eq!(triggered_abilities_waiting(&engine), 0, "untapped");
    advance_to(&mut engine, TurnStep::BeginCombat);
    attack_with(&mut engine, &[cheerleader]);
    assert!(engine.state.objects[&cheerleader].tapped);
    advance_to(&mut engine, TurnStep::Main2);
    assert_eq!(
        triggered_abilities_waiting(&engine),
        0,
        "tapped, but this is the turn's third main phase"
    );
    assert_eq!(
        engine.state.objects[&cheerleader]
            .counters
            .values()
            .sum::<u32>(),
        0
    );
    assert_eq!(life(&engine, 1), 18);
}

#[test]
fn issue_550_genji_glove_untaps_its_attacker_and_adds_a_combat_only_from_the_first_combat() {
    let mut engine = engine(550_006);
    // Through the engine's own battlefield entry, so the Glove's static ability applies.
    let glove = move_ready_to_battlefield(&mut engine, 0, GLOVE);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 3,
            ..Default::default()
        },
    );
    apply_ability(&mut engine, 0, glove, 0, target_object(bears)).expect("equip {3}");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&glove].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    advance_to(&mut engine, TurnStep::BeginCombat);

    attack_with(&mut engine, &[bears]);
    assert!(engine.state.objects[&bears].tapped);
    assert_eq!(
        triggered_abilities_waiting(&engine),
        1,
        "the equipped creature attacks in the first combat phase"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert!(
        !engine.state.objects[&bears].tapped,
        "untap it; it stays attacking"
    );
    assert_eq!(
        advance_to(&mut engine, TurnStep::BeginCombat),
        [
            TurnStep::DeclareBlockers,
            TurnStep::FirstStrikeDamage,
            TurnStep::CombatDamage,
            TurnStep::EndCombat,
            TurnStep::BeginCombat,
        ],
        "double strike, then the added combat with no main phase in between"
    );
    assert_eq!(life(&engine, 1), 20 - 2 * 2);

    attack_with(&mut engine, &[bears]);
    assert_eq!(
        triggered_abilities_waiting(&engine),
        0,
        "an added combat is not the first combat phase of the turn"
    );
    assert_eq!(
        phases_until(&mut engine, TurnStep::EndStep),
        [TurnStep::Main2, TurnStep::EndStep],
        "no further combat"
    );
    assert_eq!(life(&engine, 1), 20 - 4 * 2);
}

#[test]
fn issue_550_raph_and_leo_untap_one_or_two_attackers_and_add_a_combat_from_the_first_combat() {
    let mut engine = engine(550_007);
    let raph_and_leo = relocate_to_battlefield(&mut engine, 0, RAPH_AND_LEO, false);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    advance_to(&mut engine, TurnStep::BeginCombat);

    attack_with(&mut engine, &[raph_and_leo, bears]);
    assert_eq!(engine.state.pending_triggers.len(), 1);
    choose_trigger_targets(&mut engine, &[raph_and_leo, bears]);
    resolve_entire_stack_two_player(&mut engine);
    assert!(!engine.state.objects[&raph_and_leo].tapped);
    assert!(!engine.state.objects[&bears].tapped);
    assert_eq!(
        phases_until(&mut engine, TurnStep::BeginCombat),
        [TurnStep::BeginCombat],
        "the added combat follows directly"
    );
    assert_eq!(life(&engine, 1), 20 - 2 - 2);

    attack_with(&mut engine, &[raph_and_leo, bears]);
    assert_eq!(
        triggered_abilities_waiting(&engine),
        0,
        "the intervening-if fails in an added combat (CR 603.4)"
    );
    assert_eq!(
        phases_until(&mut engine, TurnStep::EndStep),
        [TurnStep::Main2, TurnStep::EndStep]
    );
    assert_eq!(life(&engine, 1), 20 - 2 * (2 + 2));
}

#[test]
fn issue_550_raph_and_leo_with_one_legal_target_left_still_add_the_combat() {
    // CR 608.2b: the ability resolves while any target is legal; only if every target is illegal
    // does it do nothing.
    let mut engine = engine(550_008);
    let raph_and_leo = relocate_to_battlefield(&mut engine, 0, RAPH_AND_LEO, false);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    advance_to(&mut engine, TurnStep::BeginCombat);
    attack_with(&mut engine, &[raph_and_leo, bears]);
    choose_trigger_targets(&mut engine, &[raph_and_leo, bears]);
    move_permanent_to_graveyard(&mut engine, 0, bears);
    resolve_entire_stack_two_player(&mut engine);
    assert!(!engine.state.objects[&raph_and_leo].tapped);
    assert_eq!(
        phases_until(&mut engine, TurnStep::BeginCombat),
        [TurnStep::BeginCombat]
    );
}

#[test]
fn issue_550_raph_and_leo_with_no_legal_target_left_add_nothing() {
    let mut engine = engine(550_009);
    let raph_and_leo = relocate_to_battlefield(&mut engine, 0, RAPH_AND_LEO, false);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    advance_to(&mut engine, TurnStep::BeginCombat);
    attack_with(&mut engine, &[raph_and_leo, bears]);
    choose_trigger_targets(&mut engine, &[bears]);
    move_permanent_to_graveyard(&mut engine, 0, bears);
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.objects[&raph_and_leo].tapped);
    assert_eq!(
        phases_until(&mut engine, TurnStep::EndStep),
        [TurnStep::Main2, TurnStep::EndStep]
    );
}
