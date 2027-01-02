//! Issue #550: additional main phases and phase-state conditions (CR 500.8, 505.1a-b, 603.4)
//! through Seize the Day, Genji Glove and Raph & Leo, Sibling Rivals; then phases anchored to the
//! second main phase, several combats at once, delayed triggers of an added combat or of the next
//! attack, and attack rules of one combat (World at War, Full Throttle, Moraug, All-Out Assault,
//! Illusionist's Gambit); and the ways to cast Waves of Aggression, Fury of the Horde and
//! Overpowering Attack. Simpler cards are in `card_rows/additional_combats.ron`.
//!
//! Each turn is driven through the authoritative command path. Expectations come from the
//! printed cards, the rulings and the rules, not from emitted effects: "after this main phase,
//! there is an additional combat phase followed by an additional main phase" puts both directly
//! after the main phase in which it resolves, the added main phase is the turn's second main
//! phase when it follows the first, and "if it's the first combat phase of the turn" holds only
//! in the turn's first combat phase, never in a combat phase an effect added after it.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::{EngineError, TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, CastMethod, ChooseTriggerTarget, CommitAttackDeclaration,
    CostChoiceKind, CostObjectRef, CostSelection, DeclareAttackers, PaymentMana, PaymentSelection,
    TargetRefKind,
};

const SEIZE: &str = "seize_the_day";
const GLOVE: &str = "genji_glove";
const RAPH_AND_LEO: &str = "raph_&_leo,_sibling_rivals";
const CHEERLEADER: &str = "acrobatic_cheerleader";

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([
            deck_with("mountain", &[SEIZE, GLOVE, RAPH_AND_LEO, CHEERLEADER]),
            deck_with("forest", &[]),
        ]),
    )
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

/// Cast an injected card from hand for its printed mana cost and resolve it.
fn cast_and_resolve(engine: &mut GameEngine, player: i32, card: &str) {
    let printed = tricerules_cards::registry::global()
        .get(card)
        .expect(card)
        .primary_face()
        .mana_cost
        .to_string();
    cast_named(engine, player, card, gift_for(&printed), vec![]);
    resolve_entire_stack_two_player(engine);
}

fn tapped(engine: &GameEngine, object: u32) -> bool {
    engine.state.objects[&object].tapped
}

fn power(engine: &GameEngine, object: u32) -> u32 {
    engine.effective_power(object).expect("a creature")
}

const COMBAT_THEN_MAIN_TWICE: [TurnStep; 5] = [
    TurnStep::BeginCombat,
    TurnStep::Main2,
    TurnStep::BeginCombat,
    TurnStep::Main2,
    TurnStep::EndStep,
];

#[test]
fn issue_550_world_at_war_adds_its_phases_after_the_second_main_phase_wherever_it_resolves() {
    // Cast in the first main phase, it still waits for the second to end.
    let mut game = engine(550_010);
    let bears = inject_creature_on_battlefield(&mut game, 0, "grizzly_bears");
    cast_and_resolve(&mut game, 0, "world_at_war");
    advance_to(&mut game, TurnStep::BeginCombat);
    assert_eq!(triggered_abilities_waiting(&game), 0, "not that combat");
    attack_with(&mut game, &[bears]);
    advance_to(&mut game, TurnStep::Main2);
    assert!(tapped(&game, bears), "it untaps nothing as it resolves");
    advance_to(&mut game, TurnStep::BeginCombat);
    assert_eq!(triggered_abilities_waiting(&game), 1, "that combat begins");
    resolve_entire_stack_two_player(&mut game);
    assert!(!tapped(&game, bears));
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        [TurnStep::Main2, TurnStep::EndStep]
    );

    // Cast in the second main phase, the phases follow at once.
    let mut game = engine(550_011);
    advance_to(&mut game, TurnStep::Main2);
    cast_and_resolve(&mut game, 0, "world_at_war");
    assert_eq!(
        phases_until(&mut game, TurnStep::BeginCombat),
        [TurnStep::BeginCombat]
    );
    resolve_entire_stack_two_player(&mut game);
    advance_to(&mut game, TurnStep::Main2);

    // Ruling: cast in that third main phase, it creates no phases.
    cast_and_resolve(&mut game, 0, "world_at_war");
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        [TurnStep::EndStep]
    );
}

#[test]
fn issue_550_world_at_war_follows_an_added_second_main_phase() {
    // Seize the Day's main phase is the turn's second, so World at War's phases come right after
    // it and before the ordinary combat (CR 505.1b).
    let mut game = engine(550_012);
    let bears = tapped_bears(&mut game);
    cast_seize_the_day(&mut game, bears);
    resolve_entire_stack_two_player(&mut game);
    cast_and_resolve(&mut game, 0, "world_at_war");
    advance_to(&mut game, TurnStep::BeginCombat);
    advance_to(&mut game, TurnStep::Main2);
    advance_to(&mut game, TurnStep::BeginCombat);
    assert_eq!(
        triggered_abilities_waiting(&game),
        1,
        "World at War's combat"
    );
    resolve_entire_stack_two_player(&mut game);
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        [
            TurnStep::Main2,
            TurnStep::BeginCombat,
            TurnStep::Main2,
            TurnStep::EndStep
        ]
    );
}

#[test]
fn issue_550_full_throttle_adds_two_combats_and_untaps_at_every_later_combat() {
    let mut game = engine(550_013);
    let bears = inject_creature_on_battlefield(&mut game, 0, "grizzly_bears");
    let elves = inject_creature_on_battlefield(&mut game, 0, "llanowar_elves");
    game.state.objects.get_mut(&elves).unwrap().tapped = true;
    cast_and_resolve(&mut game, 0, "full_throttle");
    for combat in 1..=3 {
        assert_eq!(
            phases_until(&mut game, TurnStep::BeginCombat),
            [TurnStep::BeginCombat],
            "combat {combat} has no main phase before it"
        );
        assert_eq!(triggered_abilities_waiting(&game), 1, "combat {combat}");
        resolve_entire_stack_two_player(&mut game);
        assert!(!tapped(&game, bears), "combat {combat}");
        assert!(tapped(&game, elves), "it never attacked");
        attack_with(&mut game, &[bears]);
        advance_to(&mut game, TurnStep::EndCombat);
        assert_eq!(life(&game, 1), 20 - 2 * combat);
    }
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        [TurnStep::Main2, TurnStep::EndStep]
    );

    // "This turn": the next turn's combat untaps nothing.
    advance_to_main1_for(&mut game, 1);
    advance_to_main1_for(&mut game, 0);
    advance_to(&mut game, TurnStep::BeginCombat);
    assert_eq!(triggered_abilities_waiting(&game), 0);
}

#[test]
fn issue_550_moraug_counts_attacks_and_untaps_only_at_the_combats_it_added() {
    let mut game = engine(550_014);
    let moraug = move_ready_to_battlefield_injected(&mut game, "moraug,_fury_of_akoum");
    let bears = inject_creature_on_battlefield(&mut game, 0, "grizzly_bears");
    let index = inject_card_into_hand(&mut game, 0, "mountain");
    let slot = game.state.players[0]
        .hand
        .iter()
        .position(|&card| card == index)
        .unwrap();
    game.apply_scenario_command(0, &play_land(slot))
        .expect("play a Mountain");
    resolve_entire_stack_two_player(&mut game);

    // The added combat comes first, and untaps; the ordinary one then doesn't.
    game.state.objects.get_mut(&bears).unwrap().tapped = true;
    advance_to(&mut game, TurnStep::BeginCombat);
    assert!(tapped(&game, bears));
    resolve_entire_stack_two_player(&mut game);
    assert!(
        !tapped(&game, bears),
        "it untaps creatures that never attacked"
    );
    attack_with(&mut game, &[bears]);
    assert_eq!((power(&game, bears), power(&game, moraug)), (3, 6));
    assert_eq!(
        phases_until(&mut game, TurnStep::BeginCombat),
        [TurnStep::BeginCombat],
        "no main phase between"
    );
    assert_eq!(triggered_abilities_waiting(&game), 0);
    assert!(tapped(&game, bears));
    game.state.objects.get_mut(&bears).unwrap().tapped = false;
    attack_with(&mut game, &[bears]);
    assert_eq!(power(&game, bears), 4, "it has attacked twice");
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        [TurnStep::Main2, TurnStep::EndStep]
    );
    assert_eq!(life(&game, 1), 20 - 3 - 4);
    advance_to_main1_for(&mut game, 1);
    assert_eq!(
        power(&game, bears),
        2,
        "each time it has attacked this turn"
    );
}

/// A permanent entering through the engine's own path, so its static abilities apply.
fn move_ready_to_battlefield_injected(engine: &mut GameEngine, card: &str) -> u32 {
    inject_card_into_hand(engine, 0, card);
    move_ready_to_battlefield(engine, 0, card)
}

#[test]
fn issue_550_all_out_assault_untaps_at_the_next_attack_even_when_the_attack_is_taxed() {
    let mut game = engine(550_015);
    let bears = inject_creature_on_battlefield(&mut game, 0, "grizzly_bears");
    let elves = inject_creature_on_battlefield(&mut game, 0, "llanowar_elves");
    inject_permanent_on_battlefield(&mut game, 1, "propaganda");
    cast_and_resolve(&mut game, 0, "all-out_assault");
    game.state.objects.get_mut(&elves).unwrap().tapped = true;
    advance_to(&mut game, TurnStep::BeginCombat);
    attack_with(&mut game, &[bears]);
    assert_eq!(triggered_abilities_waiting(&game), 0, "not yet paid");

    let pending = game.state.pending_attack_declaration.clone().expect("tax");
    game.state.players[0].mana_pool.ordinary_mut().colorless = 2;
    let commit = RuledCommand {
        cmd: Some(Cmd::CommitAttackDeclaration(CommitAttackDeclaration {
            transaction_id: pending.transaction_id,
            expected_revision: pending.revision,
            payment: Some(PaymentSelection {
                expected_state_revision: game.state.command_index,
                mana: Some(PaymentMana {
                    c: 2,
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        })),
    };
    game.apply_scenario_command(0, &commit).expect("pay {2}");
    assert_eq!(triggered_abilities_waiting(&game), 1);
    resolve_entire_stack_two_player(&mut game);
    assert!(!tapped(&game, bears) && !tapped(&game, elves));
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        COMBAT_THEN_MAIN_TWICE[1..],
        "one added combat and one added main phase"
    );
}

#[test]
fn issue_550_own_the_day_counts_only_attacked_players() {
    // CR 508.1b: a creature attacking a planeswalker isn't attacking its controller.
    let mut game = engine(550_016);
    let bears = inject_creature_on_battlefield(&mut game, 0, "grizzly_bears");
    let jace = inject_permanent_on_battlefield(&mut game, 1, "jace_beleren");
    game.state
        .objects
        .get_mut(&jace)
        .unwrap()
        .set_counter(tricerules_cards::CounterKind::Loyalty, 3);
    inject_card_into_hand(&mut game, 0, "own_the_day");
    advance_to(&mut game, TurnStep::BeginCombat);
    attack_defender(&mut game, bears, jace);
    advance_to(&mut game, TurnStep::Main2);
    give_mana(&mut game, 0, mana_gift(0, 0, 0, 2, 0, 4));
    let batch = game.initial_response_batch();
    let offer = batch.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.card_name == "Own the Day")
        .expect("castable");
    assert_eq!(offer.generic_cost_reduction, 0);
}

fn attack_defender(engine: &mut GameEngine, attacker: u32, defender: u32) {
    pass_priority_round(engine);
    let assignment = *engine.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .iter()
        .find(|edge| {
            edge.attacker_object_id == attacker
                && edge.defender.as_ref().is_some_and(|target| {
                    target.object_id == defender && target.kind == TargetRefKind::Permanent as i32
                })
        })
        .expect("a legal attack");
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
                    assignments: vec![assignment],
                })),
            },
        )
        .expect("attack the permanent");
}

/// Who may cast Illusionist's Gambit now, by the engine's own offers.
fn gambit_offered(engine: &mut GameEngine, player: i32) -> bool {
    engine.initial_response_batch().legal_by_player[&player]
        .hand_actions
        .iter()
        .any(|action| action.card_name == "Illusionist's Gambit")
}

/// Player 0 attacks player 1 with `attackers`, and player 1 answers with Illusionist's Gambit.
fn cast_gambit_against(engine: &mut GameEngine, attackers: &[u32]) {
    let gambit = "illusionists_gambit";
    inject_card_into_hand(engine, 0, gambit);
    inject_card_into_hand(engine, 1, gambit);
    let slot = hand_index_for_card(engine, 1, gambit);
    give_mana(engine, 1, mana_gift(0, 2, 0, 0, 0, 2));
    advance_to(engine, TurnStep::BeginCombat);
    attack_with(engine, attackers);
    engine.apply_scenario_command(0, &pass()).expect("pass");
    assert!(!gambit_offered(engine, 1), "still declare attackers");
    reject_unchanged(engine, 1, &cast_spell(slot, vec![]));
    while engine.state.turn_step != TurnStep::DeclareBlockers {
        let actor = engine.state.priority_player_id();
        engine.apply_scenario_command(actor, &pass()).expect("pass");
    }
    if engine.state.priority_player_id() != 0 {
        let actor = engine.state.priority_player_id();
        engine
            .apply_scenario_command(actor, &declare_blockers(vec![]))
            .expect("no blocks");
    }
    assert!(!gambit_offered(engine, 0), "its own caster's turn");
    engine.apply_scenario_command(0, &pass()).expect("pass");
    assert!(gambit_offered(engine, 1));
    give_mana(engine, 1, mana_gift(0, 2, 0, 0, 0, 2));
    engine
        .apply_scenario_command(1, &cast_spell(slot, vec![]))
        .expect("cast in the declare blockers step");
    while !engine.state.stack.is_empty() {
        pass_priority_round(engine);
    }
}

#[test]
fn issue_550_illusionists_gambit_removes_untaps_and_redirects_the_attackers() {
    let mut game = three_player_main1(550_017);
    let bears = inject_creature_on_battlefield(&mut game, 0, "grizzly_bears");
    let elves = inject_creature_on_battlefield(&mut game, 0, "llanowar_elves");
    let jace = inject_permanent_on_battlefield(&mut game, 1, "jace_beleren");
    let siege = inject_permanent_on_battlefield(
        &mut game,
        0,
        "invasion_of_ulgrotha_grandmother_ravi_sengir",
    );
    game.state.battle_protectors.insert(siege, 1);
    for (object, counter, count) in [
        (jace, tricerules_cards::CounterKind::Loyalty, 3),
        (siege, tricerules_cards::CounterKind::Defense, 5),
    ] {
        let object = game.state.objects.get_mut(&object).unwrap();
        object.set_counter(counter, count);
    }
    cast_gambit_against(&mut game, &[bears]);
    assert!(!tapped(&game, bears));
    assert!(game
        .state
        .combat
        .as_ref()
        .is_none_or(|combat| combat.attacking.is_empty()));

    while game.state.turn_step != TurnStep::BeginCombat {
        pass_priority_round(&mut game);
    }
    assert_eq!(life(&game, 1), 20, "removed before damage");
    pass_priority_round(&mut game);
    let legal = game.initial_response_batch().legal_by_player[&0].clone();
    let defenders = |attacker: u32| {
        let mut out: Vec<_> = legal
            .legal_attack_assignments
            .iter()
            .filter(|edge| edge.attacker_object_id == attacker)
            .map(|edge| {
                let target = edge.defender.as_ref().unwrap();
                (target.kind, target.object_id)
            })
            .collect();
        out.sort_unstable();
        out
    };
    let (player, permanent) = (
        TargetRefKind::Player as i32,
        TargetRefKind::Permanent as i32,
    );
    let sorted = |mut edges: Vec<(i32, u32)>| {
        edges.sort_unstable();
        edges
    };
    assert_eq!(
        defenders(bears),
        sorted(vec![(player, 2), (permanent, siege)]),
        "not the caster or their planeswalker; a battle they protect is neither"
    );
    assert_eq!(
        defenders(elves),
        sorted(vec![
            (player, 1),
            (player, 2),
            (permanent, jace),
            (permanent, siege)
        ]),
        "it wasn't attacking, so it is free"
    );
    assert_eq!(legal.attack_requirement_ids, [bears]);
    assert_eq!(legal.minimum_attack_requirement_count, 1);
    reject_unchanged(&mut game, 0, &declare_no_attackers());

    let edge = *legal
        .legal_attack_assignments
        .iter()
        .find(|edge| {
            edge.attacker_object_id == bears
                && edge.defender.as_ref().unwrap().kind == TargetRefKind::Player as i32
        })
        .unwrap();
    let mut at_caster = edge;
    at_caster.defender.as_mut().unwrap().object_id = 1;
    at_caster.defending_player_id = 1;
    let declare = |assignment| RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
            assignments: vec![assignment],
        })),
    };
    reject_unchanged(&mut game, 0, &declare(at_caster));
    game.apply_scenario_command(0, &declare(edge))
        .expect("attack player 2");
}

fn declare_no_attackers() -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
            assignments: vec![],
        })),
    }
}

#[test]
fn issue_550_illusionists_gambit_requires_nothing_when_only_its_caster_could_be_attacked() {
    let mut game = engine(550_018);
    let bears = inject_creature_on_battlefield(&mut game, 0, "grizzly_bears");
    let elves = inject_creature_on_battlefield(&mut game, 0, "llanowar_elves");
    cast_gambit_against(&mut game, &[bears]);
    advance_to(&mut game, TurnStep::BeginCombat);
    pass_priority_round(&mut game);
    let legal = game.initial_response_batch().legal_by_player[&0].clone();
    assert_eq!(legal.selectable_attacker_ids, [elves]);
    assert!(legal.attack_requirement_ids.is_empty());
    game.apply_scenario_command(0, &declare_no_attackers())
        .expect("the bears can't attack");
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        [TurnStep::Main2, TurnStep::EndStep],
        "one added combat, and no added main phase"
    );

    // The rule covers that combat alone.
    advance_to_main1_for(&mut game, 1);
    advance_to_main1_for(&mut game, 0);
    advance_to(&mut game, TurnStep::BeginCombat);
    attack_with(&mut game, &[bears]);
}

/// Cast player 0's `card` by `method`, answering its nonmana costs in order with hand cards.
fn cast_paying_with_hand_cards(
    engine: &mut GameEngine,
    source: CastSource,
    method: CastMethod,
    paid: &[u32],
) -> Result<RuledEventBatch, EngineError> {
    let hand = engine.state.players[0].hand.clone();
    let cost_selections = paid
        .iter()
        .enumerate()
        .map(|(index, card)| CostSelection {
            cost_index: index as u32,
            selection: Some(Selection::HandIndex(
                hand.iter().position(|held| held == card).expect("in hand") as u32,
            )),
        })
        .collect();
    engine.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                source: Some(source),
                cast_method: method as i32,
                cost_selections,
                ..Default::default()
            })),
        },
    )
}

fn offers_alternative_cost(engine: &mut GameEngine, card_name: &str) -> bool {
    engine.initial_response_batch().legal_by_player[&0]
        .hand_actions
        .iter()
        .any(|action| {
            action.card_name == card_name
                && action.cast_method == CastMethod::AlternativeCost as i32
        })
}

#[test]
fn issue_550_retrace_spells_are_offered_from_the_graveyard() {
    // CR 702.81a: each of these spells can be cast from the graveyard with a land card discarded.
    let mut game = engine(550_021);
    inject_creature_on_battlefield(&mut game, 0, "grizzly_bears");
    let spells = [
        "flame_jab",
        "monstrify",
        "ravens_crime",
        "syphon_life",
        "savage_conception",
        "decaying_time_loop",
    ]
    .map(|card| (card, inject_graveyard_card(&mut game, 0, card)));
    inject_card_into_hand(&mut game, 0, "mountain");
    give_mana(&mut game, 0, gift_for("{B}{B}{B}{R}{R}{G}{G}{G}{G}{G}"));
    let offers = game.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .clone();
    for (card, object) in spells {
        assert!(
            offers.iter().any(|action| action.object_id == object
                && action.cast_method == CastMethod::Retrace as i32),
            "{card} offers retrace"
        );
    }
}

#[test]
fn issue_550_retrace_casts_from_the_graveyard_for_a_discarded_land_every_time() {
    // CR 702.81a: the land card is an additional cost beside the mana cost, and unlike flashback
    // the card goes back to the graveyard.
    let mut game = engine(550_020);
    let waves = inject_graveyard_card(&mut game, 0, "waves_of_aggression");
    let bolt = inject_card_into_hand(&mut game, 0, "lightning_bolt");
    let source = |game: &GameEngine| graveyard_cast_source(waves, generation_of(game, waves));
    for _ in 0..2 {
        let land = inject_card_into_hand(&mut game, 0, "mountain");
        give_mana(&mut game, 0, gift_for("{3}{R}{R}"));
        let offer = game.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .find(|action| action.object_id == waves)
            .cloned()
            .expect("retrace is offered");
        assert_eq!(offer.cast_method, CastMethod::Retrace as i32);

        let from = source(&game);
        cast_paying_with_hand_cards(&mut game, from, CastMethod::Retrace, &[bolt])
            .expect_err("Lightning Bolt is not a land card");
        cast_paying_with_hand_cards(&mut game, from, CastMethod::Normal, &[])
            .expect_err("no ordinary cast from the graveyard");
        assert_eq!(game.state.objects[&waves].zone, Zone::Graveyard);

        cast_paying_with_hand_cards(&mut game, from, CastMethod::Retrace, &[land])
            .expect("retrace for a land card");
        assert_eq!(game.state.objects[&land].zone, Zone::Graveyard);
        resolve_entire_stack_two_player(&mut game);
        assert_eq!(game.state.objects[&waves].zone, Zone::Graveyard);
    }
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        [
            TurnStep::BeginCombat,
            TurnStep::Main2,
            TurnStep::BeginCombat,
            TurnStep::Main2,
            TurnStep::BeginCombat,
            TurnStep::Main2,
            TurnStep::EndStep
        ]
    );
}

#[test]
fn issue_550_fury_of_the_horde_exiles_two_other_red_cards_instead_of_paying_mana() {
    let mut game = engine(550_021);
    game.state.players[0].hand.clear();
    let fury = inject_card_into_hand(&mut game, 0, "fury_of_the_horde");
    let bolt = inject_card_into_hand(&mut game, 0, "lightning_bolt");
    let green = inject_card_into_hand(&mut game, 0, "grizzly_bears");
    let source = hand_cast_source(0);
    assert!(
        !offers_alternative_cost(&mut game, "Fury of the Horde"),
        "Fury itself, on the stack, can't be the second red card"
    );
    let shock = inject_card_into_hand(&mut game, 0, "shock");
    let batch = game.initial_response_batch();
    let offer = batch.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| {
            action.card_name == "Fury of the Horde"
                && action.cast_method == CastMethod::AlternativeCost as i32
        })
        .expect("two red cards can pay");
    let choices = &offer.cost_choices.as_ref().expect("choices").choices;
    assert_eq!(choices.len(), 2);
    assert!(choices
        .iter()
        .all(|choice| choice.kind == CostChoiceKind::Exile as i32));

    for (paid, why) in [
        (vec![bolt, green], "a green card"),
        (vec![bolt, bolt], "one card twice"),
        (vec![bolt, fury], "the spell itself"),
        (vec![bolt], "only one card"),
    ] {
        cast_paying_with_hand_cards(&mut game, source, CastMethod::AlternativeCost, &paid)
            .expect_err(why);
        assert_eq!(game.state.players[0].hand.len(), 4, "{why}: nothing paid");
    }
    cast_paying_with_hand_cards(
        &mut game,
        source,
        CastMethod::AlternativeCost,
        &[bolt, shock],
    )
    .expect("exile two red cards");
    for paid in [bolt, shock] {
        assert_eq!(game.state.objects[&paid].zone, Zone::Exile);
    }
    assert_eq!(game.state.players[0].hand, [green]);
    resolve_entire_stack_two_player(&mut game);
    assert_eq!(
        phases_until(&mut game, TurnStep::EndStep),
        COMBAT_THEN_MAIN_TWICE
    );
}

#[test]
fn issue_550_freerunning_needs_combat_damage_to_a_player_from_your_assassin() {
    // CR 702.173a. Hookblade Veteran is an Assassin; Grizzly Bears is not, nor a commander.
    for (attacker, enabled) in [("grizzly_bears", false), ("hookblade_veteran", true)] {
        let mut game = engine(550_022);
        let creature = inject_creature_on_battlefield(&mut game, 0, attacker);
        let theirs = inject_creature_on_battlefield(&mut game, 1, "grizzly_bears");
        game.state.objects.get_mut(&theirs).unwrap().tapped = true;
        game.state.players[0].hand.clear();
        inject_card_into_hand(&mut game, 0, "overpowering_attack");
        assert!(!offers_alternative_cost(&mut game, "Overpowering Attack"));

        advance_to(&mut game, TurnStep::BeginCombat);
        attack_with(&mut game, &[creature]);
        advance_to(&mut game, TurnStep::Main2);
        assert!(life(&game, 1) < 20, "{attacker} dealt combat damage");
        assert_eq!(
            offers_alternative_cost(&mut game, "Overpowering Attack"),
            enabled,
            "{attacker}"
        );
        give_mana(&mut game, 0, gift_for("{2}{R}"));
        let cast = cast_paying_with_hand_cards(
            &mut game,
            hand_cast_source(0),
            CastMethod::AlternativeCost,
            &[],
        );
        assert_eq!(cast.is_ok(), enabled, "{attacker}");
        if enabled {
            assert!(tapped(&game, creature));
            resolve_entire_stack_two_player(&mut game);
            assert!(!tapped(&game, creature), "it attacked this turn");
            assert_eq!(
                phases_until(&mut game, TurnStep::EndStep),
                COMBAT_THEN_MAIN_TWICE[2..]
            );
        }
    }
}

#[test]
fn issue_550_another_alternative_cost_replaces_only_the_mana_of_a_real_retrace_cast() {
    // CR 118.9d: Leyline of Mutation replaces the mana cost and the land card is still discarded.
    // It never gives retrace to a card without it.
    for (card, legal) in [
        ("lightning_bolt", false),
        ("relentless_assault", false),
        ("waves_of_aggression", true),
    ] {
        let mut game = engine(550_023);
        let leyline = inject_permanent_on_battlefield(&mut game, 0, "leyline_of_mutation");
        let spell = inject_graveyard_card(&mut game, 0, card);
        let land = inject_card_into_hand(&mut game, 0, "mountain");
        give_mana(&mut game, 0, gift_for("{W}{U}{B}{R}{G}"));
        let slot = game.state.players[0]
            .hand
            .iter()
            .position(|held| *held == land)
            .unwrap();
        let command = RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                source: Some(graveyard_cast_source(spell, generation_of(&game, spell))),
                cast_method: CastMethod::Retrace as i32,
                alternative_cost_source: Some(CostObjectRef {
                    object_id: leyline,
                    zone_change_generation: generation_of(&game, leyline),
                }),
                targets: if card == "lightning_bolt" {
                    target_player(1)
                } else {
                    vec![]
                },
                cost_selections: vec![CostSelection {
                    cost_index: 0,
                    selection: Some(Selection::HandIndex(slot as u32)),
                }],
                ..Default::default()
            })),
        };
        assert_eq!(
            game.apply_scenario_command(0, &command).is_ok(),
            legal,
            "{card}"
        );
        let zone = if legal { Zone::Graveyard } else { Zone::Hand };
        assert_eq!(game.state.objects[&land].zone, zone, "{card}");
    }
}

#[test]
fn printed_freerunning_cards_cast_for_their_own_cost_after_assassin_damage() {
    // CR 702.173a. Each is offered only after an Assassin's combat damage, for exactly its cost.
    for (card, name, cost) in [
        ("merciless_harlequin", "Merciless Harlequin", "{1}{B}"),
        ("brotherhood_ambushers", "Brotherhood Ambushers", "{3}{B}"),
        ("restart_sequence", "Restart Sequence", "{1}{B}"),
        ("eagle_vision", "Eagle Vision", "{1}{U}"),
    ] {
        let mut game = engine(702_173);
        let assassin = inject_creature_on_battlefield(&mut game, 0, "hookblade_veteran");
        let bears = inject_graveyard_card(&mut game, 0, "grizzly_bears");
        game.state.players[0].hand.clear();
        let oid = inject_card_into_hand(&mut game, 0, card);
        assert!(!offers_alternative_cost(&mut game, name), "{card}");

        advance_to(&mut game, TurnStep::BeginCombat);
        attack_with(&mut game, &[assassin]);
        advance_to(&mut game, TurnStep::Main2);
        assert!(offers_alternative_cost(&mut game, name), "{card}");
        game.state.players[0].mana_pool = Default::default();
        give_mana(&mut game, 0, gift_for(cost));
        let life_before = life(&game, 0);
        let targets = if card == "restart_sequence" {
            target_object(bears)
        } else {
            vec![]
        };
        game.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(CastSpell {
                    source: Some(hand_cast_source(0)),
                    cast_method: CastMethod::AlternativeCost as i32,
                    targets,
                    ..Default::default()
                })),
            },
        )
        .unwrap_or_else(|error| panic!("{card}: {error:?}"));
        let pool = game.state.players[0].mana_pool.unrestricted();
        assert_eq!((pool.black, pool.blue, pool.colorless), (0, 0, 0), "{card}");
        resolve_entire_stack_two_player(&mut game);
        match card {
            "merciless_harlequin" => {
                // Its enters trigger: draw a card and lose 1 life.
                resolve_entire_stack_two_player(&mut game);
                assert_eq!(life(&game, 0), life_before - 1);
                assert_eq!(game.state.players[0].hand.len(), 1);
            }
            "brotherhood_ambushers" => {
                assert_eq!(game.state.objects[&oid].zone, Zone::Battlefield);
            }
            "restart_sequence" => {
                assert_eq!(game.state.objects[&bears].zone, Zone::Battlefield);
            }
            _ => assert_eq!(game.state.players[0].hand.len(), 3),
        }
    }
}
