//! Issues #308 and #307: start your engines!, speed, max speed, and the first cards that use them.
//!
//! Governing rules (CR 2026-11-06): 702.179a-f (start your engines! and speed), 702.178a-b (max
//! speed), 704.5aa (the state-based action), 603.2h/603.3 (once each turn; placed when a player
//! would receive priority), 603.4 (intervening if), 113.8 (an ability with no source) and 611.3a.
//! Rulings 2025-02-07: losing the permanent never lowers speed, each player tracks speed
//! separately, and no speed is treated as 0.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{ContinuousEffectKind, EffectDuration};
use tricerules_cards::Keyword;
use tricerules_core::state::{AffectedScope, ContinuousEffect};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    self as rv1, ruled_command::Cmd, ruled_event::Ev, ChooseTriggerTarget, CostSelection,
    RuledCommand, TargetRef,
};

const ZOMBIE: &str = "zombie_b_2_2";
const SARCOPHAGUS: &str = "walking_sarcophagus";

fn engine_with(seed: u64, players: &[i32]) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        Some(players.iter().map(|_| deck_with("plains", &[])).collect()),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn new_engine(seed: u64) -> GameEngine {
    engine_with(seed, &[0, 1])
}

fn set_speed(engine: &mut GameEngine, player: usize, speed: u32) {
    engine.state.players[player].speed = Some(speed);
}

fn speed(engine: &GameEngine, player: usize) -> Option<u32> {
    engine.state.players[player].speed
}

/// Announce `card` from `player`'s hand with a full pool.
fn announce(engine: &mut GameEngine, player: i32, card: &str, targets: Vec<TargetRef>) {
    let index = engine.state.player_idx(player).unwrap();
    inject_card_into_hand(engine, index, card);
    grant_pool(engine, index);
    let slot = hand_index_for_card(engine, index, card);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
}

/// Cast `card` and resolve only it.
fn cast(engine: &mut GameEngine, player: i32, card: &str, targets: Vec<TargetRef>) {
    announce(engine, player, card, targets);
    pass_priority_round(engine);
}

fn bolt(engine: &mut GameEngine, caster: i32, victim: i32) {
    cast(engine, caster, "lightning_bolt", target_player(victim));
}

fn put(engine: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_card_into_hand(engine, player, card);
    engine.state.players[player].hand.retain(|id| *id != object);
    engine.state.players[player].battlefield.push(object);
    engine.state.objects.get_mut(&object).unwrap().zone = Zone::Battlefield;
    engine.initial_response_batch();
    object
}

/// Cast `card` for P0 and return the permanent, so its static abilities apply (CR 611.3b).
fn enter(engine: &mut GameEngine, card: &str) -> u32 {
    cast(engine, 0, card, vec![]);
    battlefield_object_for_card(engine, 0, card)
}

fn activate(
    engine: &mut GameEngine,
    object: u32,
    index: u32,
    targets: Vec<TargetRef>,
    costs: Vec<CostSelection>,
) -> bool {
    grant_pool(engine, 0);
    let mut command = activate_ability_for(engine, object, index, targets);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    if engine.state.objects[&object].zone == Zone::Graveyard {
        activation.source_zone = rv1::AbilitySourceZone::Graveyard as i32;
    }
    activation.cost_selections = costs;
    engine.apply_scenario_command(0, &command).is_ok()
}

fn trigger_targets(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn hand(engine: &GameEngine, player: usize) -> usize {
    engine.state.players[player].hand.len()
}

fn life(engine: &GameEngine, player: usize) -> i32 {
    engine.state.players[player].life
}

fn graveyard(engine: &GameEngine, player: usize) -> usize {
    engine.state.players[player].graveyard.len()
}

fn resolve_all(engine: &mut GameEngine) {
    resolve_entire_stack_two_player(engine);
}

/// Pass until `player`'s next `step` on a later turn, resolving whatever triggers on the way.
fn advance_to(engine: &mut GameEngine, player: i32, step: TurnStep) {
    let start = engine.state.turn_instance;
    for _ in 0..400 {
        if engine.state.turn_instance > start
            && engine.state.active_player_id() == player
            && engine.state.turn_step == step
        {
            return;
        }
        pass_once(engine);
    }
    panic!("{step:?} was never reached");
}

/// Pass until `step` of the current turn.
fn advance_within_turn(engine: &mut GameEngine, step: TurnStep) {
    for _ in 0..60 {
        if engine.state.turn_step == step {
            return;
        }
        pass_once(engine);
    }
    panic!("{step:?} was never reached");
}

fn pass_once(engine: &mut GameEngine) {
    resolve_cleanup_discards_if_any(engine);
    answer_trigger_order_in_engine_order(engine);
    let priority = engine.state.priority_player_id();
    engine
        .apply_scenario_command(priority, &pass())
        .expect("pass");
}

fn published_speeds(engine: &mut GameEngine) -> Vec<Option<u32>> {
    let batch = engine.initial_response_batch();
    let view = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(view),
            _ => None,
        })
        .expect("a zone view");
    view.per_player.iter().map(|player| player.speed).collect()
}

/// The one ability on the stack is the rules' own: controlled by `controller`, from no source.
fn assert_speed_ability_on_stack(engine: &GameEngine, controller: i32) {
    let [ability] = engine.state.stack.as_slice() else {
        panic!(
            "one ability on the stack, found {}",
            engine.state.stack.len()
        );
    };
    assert_eq!(ability.controller, controller);
    assert_eq!(ability.source_permanent_id, None, "CR 113.8: no source");
    assert_eq!(ability.card_id, "speed_rule");
}

// ---------------------------------------------------------------------------
// Start your engines! and the inherent speed ability
// ---------------------------------------------------------------------------

#[test]
fn issue_308_a_permanent_with_start_your_engines_sets_no_speed_to_one_without_the_stack() {
    let mut engine = new_engine(308_001);
    assert_eq!(published_speeds(&mut engine), [None, None]);
    cast(&mut engine, 0, SARCOPHAGUS, vec![]);
    assert_eq!(speed(&engine, 0), Some(1));
    assert_eq!(
        speed(&engine, 1),
        None,
        "each player tracks speed separately"
    );
    assert!(engine.state.stack.is_empty(), "a state-based action");
    assert_eq!(published_speeds(&mut engine), [Some(1), None]);
}

#[test]
fn issue_308_later_sources_and_departures_never_change_an_existing_speed() {
    let mut engine = new_engine(308_002);
    set_speed(&mut engine, 0, 3);
    cast(&mut engine, 0, SARCOPHAGUS, vec![]);
    assert_eq!(speed(&engine, 0), Some(3), "a second source resets nothing");
    let source = battlefield_object_for_card(&engine, 0, SARCOPHAGUS);
    move_permanent_to_graveyard(&mut engine, 0, source);
    bolt(&mut engine, 0, 1);
    resolve_all(&mut engine);
    assert_eq!(
        speed(&engine, 0),
        Some(4),
        "the inherent ability needs no permanent"
    );
}

#[test]
fn issue_308_gaining_control_of_a_source_starts_the_new_controllers_engines() {
    let mut engine = new_engine(308_003);
    let source = put(&mut engine, 1, SARCOPHAGUS);
    cast(&mut engine, 0, "act_of_treason", target_object(source));
    assert_eq!(speed(&engine, 0), Some(1));
}

#[test]
fn issue_308_a_source_that_lost_its_abilities_starts_nothing() {
    let mut engine = new_engine(308_004);
    let source = put(&mut engine, 0, SARCOPHAGUS);
    engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(source),
        kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
        condition: None,
        duration: EffectDuration::Indefinite,
        timestamp: engine.state.command_index + 1,
    });
    bolt(&mut engine, 0, 1);
    assert_eq!(speed(&engine, 0), None);
    assert!(engine.state.stack.is_empty());
}

#[test]
fn issue_308_speed_increases_through_the_stack_once_in_each_of_your_turns() {
    let mut engine = new_engine(308_005);
    set_speed(&mut engine, 0, 1);
    bolt(&mut engine, 0, 1);
    assert_eq!(
        speed(&engine, 0),
        Some(1),
        "the ability still has to resolve"
    );
    assert_speed_ability_on_stack(&engine, 0);
    pass_both_players(&mut engine);
    assert_eq!(speed(&engine, 0), Some(2));

    bolt(&mut engine, 0, 1);
    assert!(engine.state.stack.is_empty(), "only once each turn");
    advance_to(&mut engine, 1, TurnStep::Main1);
    bolt(&mut engine, 1, 0);
    assert_eq!(speed(&engine, 0), Some(2));
    engine
        .apply_scenario_command(1, &pass())
        .expect("P0 receives priority");
    bolt(&mut engine, 0, 1);
    assert!(engine.state.stack.is_empty(), "only during your own turn");

    advance_to(&mut engine, 0, TurnStep::Main1);
    bolt(&mut engine, 0, 1);
    resolve_all(&mut engine);
    assert_eq!(speed(&engine, 0), Some(3));
}

#[test]
fn issue_308_an_extra_turn_can_increase_speed_again() {
    let mut engine = new_engine(308_006);
    set_speed(&mut engine, 0, 1);
    bolt(&mut engine, 0, 1);
    resolve_all(&mut engine);
    engine.state.turn_instance += 1; // the same active player: an extra turn is a new instance
    bolt(&mut engine, 0, 1);
    resolve_all(&mut engine);
    assert_eq!(speed(&engine, 0), Some(3));
}

#[test]
fn issue_308_your_own_loss_no_speed_and_max_speed_trigger_nothing() {
    for (seed, start, victim) in [
        (308_010, Some(2), 0),
        (308_011, None, 1),
        (308_012, Some(4), 1),
    ] {
        let mut engine = new_engine(seed);
        engine.state.players[0].speed = start;
        bolt(&mut engine, 0, victim);
        assert!(engine.state.stack.is_empty(), "{start:?} / P{victim}");
        assert_eq!(speed(&engine, 0), start);
    }
}

#[test]
fn issue_308_a_loss_before_you_had_speed_does_not_use_up_the_turn() {
    let mut engine = new_engine(308_013);
    bolt(&mut engine, 0, 1);
    cast(&mut engine, 0, SARCOPHAGUS, vec![]);
    bolt(&mut engine, 0, 1);
    resolve_all(&mut engine);
    assert_eq!(speed(&engine, 0), Some(2));
}

#[test]
fn issue_308_the_increase_rechecks_that_speed_is_below_four() {
    let mut engine = new_engine(308_014);
    set_speed(&mut engine, 0, 3);
    bolt(&mut engine, 0, 1);
    assert_speed_ability_on_stack(&engine, 0);
    set_speed(&mut engine, 0, 4);
    pass_both_players(&mut engine);
    assert_eq!(speed(&engine, 0), Some(4));
}

#[test]
fn issue_308_combat_damage_increases_speed() {
    let mut engine = new_engine(308_015);
    set_speed(&mut engine, 0, 1);
    let attacker = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    advance_within_turn(&mut engine, TurnStep::DeclareAttackers);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("attack");
    advance_within_turn(&mut engine, TurnStep::EndStep);
    assert_eq!(life(&engine, 1), 18);
    assert_eq!(speed(&engine, 0), Some(2));
}

#[test]
fn issue_308_an_opponent_hurt_by_their_own_mana_ability_increases_your_speed() {
    let mut engine = new_engine(308_016);
    set_speed(&mut engine, 0, 2);
    let painland = put(&mut engine, 1, "adarkar_wastes");
    engine
        .apply_scenario_command(0, &pass())
        .expect("P1 receives priority");
    let colored = tricerules_cards::registry::global()
        .get("adarkar_wastes")
        .unwrap()
        .primary_face()
        .activated_abilities
        .len() as u32
        - 1;
    apply_ability(&mut engine, 1, painland, colored, vec![]).expect("tap for colored mana");
    assert_eq!(life(&engine, 1), 19);
    // The mana ability returns priority to P1, so the triggered ability is already waiting.
    assert_speed_ability_on_stack(&engine, 0);
    for player in [1, 0] {
        engine
            .apply_scenario_command(player, &pass())
            .expect("pass");
    }
    assert_eq!(speed(&engine, 0), Some(3));
}

#[test]
fn issue_308_several_opponents_losing_life_together_increase_speed_once() {
    let mut engine = engine_with(308_017, &[0, 1, 2]);
    set_speed(&mut engine, 0, 1);
    put(&mut engine, 0, "embalmed_ascendant");
    cast(&mut engine, 0, "blood_tithe", vec![]);
    assert!(life(&engine, 1) < 20 && life(&engine, 2) < 20);
    assert_speed_ability_on_stack(&engine, 0);
    pass_priority_round(&mut engine);
    assert_eq!(speed(&engine, 0), Some(2));
    assert_eq!(speed(&engine, 1), None);
}

#[test]
fn issue_308_the_sourceless_ability_is_ordered_with_your_other_triggers() {
    let mut engine = new_engine(308_018);
    set_speed(&mut engine, 0, 3);
    let watcher = put(&mut engine, 0, "scroll_thief");
    advance_within_turn(&mut engine, TurnStep::DeclareAttackers);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![watcher]))
        .expect("attack");
    for _ in 0..8 {
        if engine.state.pending_trigger_order.is_some() {
            break;
        }
        let priority = engine.state.priority_player_id();
        engine
            .apply_scenario_command(priority, &pass())
            .expect("pass to combat damage");
    }
    let pending = engine
        .state
        .pending_trigger_order
        .as_ref()
        .expect("two abilities triggered together");
    assert_eq!(pending.deciding_player, 0);
    let sources: Vec<_> = pending
        .candidates
        .iter()
        .map(|candidate| candidate.source_permanent_id)
        .collect();
    assert_eq!(sources.len(), 2);
    assert!(sources.contains(&None) && sources.contains(&Some(watcher)));
    let speed_ability = pending
        .candidates
        .iter()
        .find(|candidate| candidate.source_permanent_id.is_none())
        .unwrap()
        .object_id;
    engine
        .apply_scenario_command(0, &submit_trigger_order(speed_ability))
        .expect("place the speed ability first");
    let before = hand(&engine, 0);
    resolve_all(&mut engine);
    assert_eq!(speed(&engine, 0), Some(4));
    assert_eq!(hand(&engine, 0), before + 1);
}

// ---------------------------------------------------------------------------
// Max speed on static abilities
// ---------------------------------------------------------------------------

#[test]
fn issue_308_max_speed_static_abilities_apply_exactly_at_four() {
    use Keyword::*;
    type Row = (
        &'static str,
        (u32, u32),
        (u32, u32),
        &'static [Keyword],
        &'static [Keyword],
    );
    let rows: [Row; 7] = [
        (SARCOPHAGUS, (2, 1), (3, 3), &[], &[]),
        ("nesting_bot", (1, 1), (2, 1), &[], &[]),
        (
            "swiftwing_assailant",
            (3, 3),
            (3, 4),
            &[Flying],
            &[Vigilance],
        ),
        (
            "burnout_bashtronaut",
            (1, 1),
            (1, 1),
            &[Menace],
            &[DoubleStrike],
        ),
        (
            "streaking_oilgorger",
            (3, 3),
            (3, 3),
            &[Flying, Haste],
            &[Lifelink],
        ),
        (
            "gastal_thrillseeker",
            (2, 3),
            (2, 3),
            &[],
            &[Deathtouch, Haste],
        ),
        ("gastal_raider", (2, 1), (3, 2), &[], &[Menace]),
    ];
    for (offset, (card, slow, fast, printed, granted)) in rows.into_iter().enumerate() {
        let mut engine = new_engine(308_100 + offset as u64);
        let creature = enter(&mut engine, card);
        set_speed(&mut engine, 1, 4);
        for (current, pt, has) in [
            (None, slow, false),
            (Some(3), slow, false),
            (Some(4), fast, true),
        ] {
            engine.state.players[0].speed = current;
            assert_eq!(
                (
                    engine.effective_power(creature),
                    engine.effective_toughness(creature)
                ),
                (Some(pt.0), Some(pt.1)),
                "{card} at {current:?}"
            );
            for keyword in granted {
                assert_eq!(
                    engine.effective_has_keyword(creature, *keyword),
                    has,
                    "{card} {keyword:?} at {current:?}"
                );
            }
            for keyword in printed.iter().chain([&StartYourEngines]) {
                assert!(engine.effective_has_keyword(creature, *keyword), "{card}");
            }
        }
    }
}

#[test]
fn issue_308_hazoret_attacks_and_blocks_only_at_max_speed() {
    let mut engine = new_engine(308_110);
    let hazoret = enter(&mut engine, "hazoret,_godseeker");
    for keyword in [Keyword::Indestructible, Keyword::Haste] {
        assert!(engine.effective_has_keyword(hazoret, keyword));
    }
    for (current, stopped) in [(None, true), (Some(3), true), (Some(4), false)] {
        engine.state.players[0].speed = current;
        let restriction = engine.effective_combat_restriction(hazoret);
        assert_eq!(
            (restriction.cant_attack, restriction.cant_block),
            (stopped, stopped),
            "{current:?}"
        );
    }
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let big = put(&mut engine, 0, "endrider_spikespitter");
    assert!(!activate(
        &mut engine,
        hazoret,
        0,
        target_object(big),
        vec![]
    ));
    assert!(activate(
        &mut engine,
        hazoret,
        0,
        target_object(bears),
        vec![]
    ));
    resolve_all(&mut engine);
    assert!(engine.effective_combat_restriction(bears).cant_be_blocked);
}

#[test]
fn issue_308_racers_scoreboard_loots_and_discounts_spells_at_max_speed() {
    let mut engine = new_engine(308_111);
    cast(&mut engine, 0, "racers_scoreboard", vec![]);
    let before = hand(&engine, 0);
    pass_both_players(&mut engine);
    assert_eq!(hand(&engine, 0), before + 2);
    let discard = engine.state.players[0].hand[0];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![discard]))
        .expect("discard one");
    assert_eq!(hand(&engine, 0), before + 1);
    assert_eq!(engine.state.objects[&discard].zone, Zone::Graveyard);

    for (current, paid) in [(3, false), (4, true)] {
        set_speed(&mut engine, 0, current);
        *engine.state.players[0].mana_pool.ordinary_mut() = Default::default();
        inject_card_into_hand(&mut engine, 0, SARCOPHAGUS);
        give_mana(
            &mut engine,
            0,
            ManaGift {
                c: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&engine, 0, SARCOPHAGUS);
        assert_eq!(
            engine
                .apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_ok(),
            paid,
            "a {{2}} spell for {{1}} at speed {current}"
        );
    }
}

#[test]
fn issue_308_vnwxt_doubles_each_draw_only_at_max_speed_and_removes_the_hand_limit() {
    let mut engine = new_engine(308_112);
    put(&mut engine, 0, "vnwxt,_verbose_host");
    for (current, drawn) in [(3, 2), (4, 4)] {
        set_speed(&mut engine, 0, current);
        announce(&mut engine, 0, "divination", vec![]);
        let before = hand(&engine, 0);
        resolve_all(&mut engine);
        assert_eq!(hand(&engine, 0), before + drawn, "speed {current}");
    }
    let held = hand(&engine, 0);
    assert!(held > 7);
    advance_to(&mut engine, 1, TurnStep::Upkeep);
    assert_eq!(hand(&engine, 0), held, "no maximum hand size");
}

// ---------------------------------------------------------------------------
// The Surveyors (#307)
// ---------------------------------------------------------------------------

#[test]
fn issue_307_surveyors_draw_from_the_graveyard_only_at_max_speed() {
    for (offset, (card, index)) in [
        ("glitch_ghost_surveyor", 0),
        ("goblin_surveyor", 0),
        ("leonin_surveyor", 0),
        ("loxodon_surveyor", 0),
        ("mutant_surveyor", 1),
    ]
    .into_iter()
    .enumerate()
    {
        let mut engine = new_engine(307_000 + offset as u64);
        let on_battlefield = put(&mut engine, 0, card);
        set_speed(&mut engine, 0, 4);
        assert!(
            !activate(&mut engine, on_battlefield, index, vec![], vec![]),
            "{card}: only from the graveyard"
        );
        let dead = inject_graveyard_card(&mut engine, 0, card);
        engine.initial_response_batch();
        set_speed(&mut engine, 0, 3);
        assert!(
            !activate(&mut engine, dead, index, vec![], vec![]),
            "{card}"
        );
        set_speed(&mut engine, 0, 4);
        let before = hand(&engine, 0);
        assert!(activate(&mut engine, dead, index, vec![], vec![]), "{card}");
        assert_eq!(engine.state.objects[&dead].zone, Zone::Exile, "a cost");
        resolve_all(&mut engine);
        assert_eq!(hand(&engine, 0), before + 1, "{card}");
    }
}

#[test]
fn issue_307_leonin_has_first_strike_on_your_turn_and_mutant_grows() {
    let mut engine = new_engine(307_010);
    let leonin = enter(&mut engine, "leonin_surveyor");
    assert!(engine.effective_has_keyword(leonin, Keyword::FirstStrike));
    let mutant = put(&mut engine, 0, "mutant_surveyor");
    let bashtronaut = put(&mut engine, 0, "burnout_bashtronaut");
    assert!(activate(&mut engine, mutant, 0, vec![], vec![]));
    assert!(activate(&mut engine, bashtronaut, 0, vec![], vec![]));
    resolve_all(&mut engine);
    assert_eq!(engine.effective_power(mutant), Some(3));
    assert_eq!(engine.effective_toughness(mutant), Some(4));
    assert_eq!(engine.effective_power(bashtronaut), Some(2));
    assert_eq!(engine.effective_toughness(bashtronaut), Some(1));
    advance_to(&mut engine, 1, TurnStep::Upkeep);
    assert!(!engine.effective_has_keyword(leonin, Keyword::FirstStrike));
}

// ---------------------------------------------------------------------------
// Enters and dies triggers
// ---------------------------------------------------------------------------

#[test]
fn issue_308_gastal_thrillseeker_starts_your_engines_then_accelerates_them() {
    let mut engine = new_engine(308_200);
    cast(&mut engine, 0, "gastal_thrillseeker", vec![]);
    assert_eq!(
        speed(&engine, 0),
        Some(1),
        "before its own trigger resolves"
    );
    if !engine.state.pending_triggers.is_empty() {
        engine
            .apply_scenario_command(0, &trigger_targets(target_player(1)))
            .expect("target the opponent");
    }
    pass_both_players(&mut engine);
    assert_eq!((life(&engine, 0), life(&engine, 1)), (21, 19));
    assert_speed_ability_on_stack(&engine, 0);
    pass_both_players(&mut engine);
    assert_eq!(speed(&engine, 0), Some(2));
}

#[test]
fn issue_308_gastal_raider_takes_an_instant_or_sorcery_from_the_revealed_hand() {
    let mut engine = new_engine(308_201);
    let cleared = std::mem::take(&mut engine.state.players[1].hand);
    for card in &cleared {
        engine.state.objects.get_mut(card).unwrap().zone = Zone::Library;
    }
    engine.state.players[1].library.extend(cleared);
    let creature = inject_card_into_hand(&mut engine, 1, "grizzly_bears");
    let instant = inject_card_into_hand(&mut engine, 1, "lightning_bolt");
    cast(&mut engine, 0, "gastal_raider", vec![]);
    if !engine.state.pending_triggers.is_empty() {
        engine
            .apply_scenario_command(0, &trigger_targets(target_player(1)))
            .expect("target the opponent");
    }
    let batch = pass_both_players_with_batch(&mut engine);
    let choice = find_resolution_choice(&batch).expect("the revealed hand");
    assert_eq!(choice.candidate_object_ids, [creature, instant]);
    assert_eq!(choice.candidate_selectable, [false, true]);
    assert!(choice.public_reveal.is_some());
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![instant]))
        .expect("take the instant");
    assert_eq!(engine.state.objects[&instant].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&creature].zone, Zone::Hand);
}

#[test]
fn issue_308_nesting_bot_leaves_a_servo_behind() {
    let mut engine = new_engine(308_202);
    let bot = put(&mut engine, 0, "nesting_bot");
    cast(&mut engine, 0, "lightning_bolt", target_object(bot));
    resolve_all(&mut engine);
    assert_eq!(engine.state.objects[&bot].zone, Zone::Graveyard);
    assert_eq!(battlefield_token_oids(&engine, 0, "servo_c_1_1").len(), 1);
}

#[test]
fn issue_308_embalmed_ascendant_makes_a_zombie_and_drains_at_max_speed() {
    let mut engine = new_engine(308_203);
    cast(&mut engine, 0, "embalmed_ascendant", vec![]);
    pass_both_players(&mut engine);
    let [zombie] = battlefield_token_oids(&engine, 0, ZOMBIE)[..] else {
        panic!("one Zombie");
    };
    cast(&mut engine, 0, "lightning_bolt", target_object(zombie));
    assert!(engine.state.stack.is_empty(), "no ability below max speed");
    set_speed(&mut engine, 0, 4);
    let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    cast(&mut engine, 0, "lightning_bolt", target_object(theirs));
    assert!(engine.state.stack.is_empty(), "only creatures you control");
    let ascendant = battlefield_object_for_card(&engine, 0, "embalmed_ascendant");
    cast(&mut engine, 0, "lightning_bolt", target_object(ascendant));
    resolve_all(&mut engine);
    assert_eq!(
        (life(&engine, 0), life(&engine, 1)),
        (21, 19),
        "its own death counts"
    );
}

#[test]
fn issue_308_zahur_surveils_once_and_replaces_nontoken_creatures_with_zombies() {
    let mut engine = new_engine(308_204);
    set_speed(&mut engine, 0, 4);
    let zahur = put(&mut engine, 0, "zahur,_glorys_past");
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let pay = |object| vec![permanent_cost_selection(0, object)];
    assert!(
        !activate(&mut engine, zahur, 0, vec![], pay(zahur)),
        "another"
    );
    assert!(activate(&mut engine, zahur, 0, vec![], pay(bears)));
    // The death trigger is above the surveil ability it paid for.
    pass_both_players(&mut engine);
    let [zombie] = battlefield_token_oids(&engine, 0, ZOMBIE)[..] else {
        panic!("one Zombie");
    };
    assert!(engine.state.objects[&zombie].tapped);
    let batch = pass_both_players_with_batch(&mut engine);
    assert!(find_resolution_choice(&batch).is_some(), "surveil 1");
    let top = engine.state.players[0].library[0];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("surveil");
    assert!(
        engine.state.players[0].library.contains(&top)
            || engine.state.players[0].graveyard.contains(&top)
    );
    assert!(
        !activate(&mut engine, zahur, 0, vec![], pay(other)),
        "only once each turn"
    );
    cast(&mut engine, 0, "lightning_bolt", target_object(zombie));
    assert!(
        engine.state.stack.is_empty(),
        "a token's death doesn't count"
    );
    set_speed(&mut engine, 0, 3);
    cast(&mut engine, 0, "lightning_bolt", target_object(other));
    assert!(engine.state.stack.is_empty(), "no ability below max speed");
}

#[test]
fn issue_308_kickoff_celebrations_rummages_and_grants_haste() {
    let mut engine = new_engine(308_205);
    cast(&mut engine, 0, "kickoff_celebrations", vec![]);
    let before = hand(&engine, 0);
    pass_both_players(&mut engine);
    let discard = engine.state.players[0].hand[0];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![discard]))
        .expect("discard a card");
    assert_eq!(hand(&engine, 0), before + 1);

    cast(&mut engine, 0, "kickoff_celebrations", vec![]);
    let before = hand(&engine, 0);
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("decline");
    assert_eq!(hand(&engine, 0), before, "no discard, no draw");

    let enchantment = battlefield_object_for_card(&engine, 0, "kickoff_celebrations");
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let vehicle = put(&mut engine, 0, "irontread_crusher");
    set_speed(&mut engine, 0, 3);
    assert!(!activate(&mut engine, enchantment, 0, vec![], vec![]));
    set_speed(&mut engine, 0, 4);
    assert!(activate(&mut engine, enchantment, 0, vec![], vec![]));
    assert_eq!(engine.state.objects[&enchantment].zone, Zone::Graveyard);
    resolve_all(&mut engine);
    for (object, hasty) in [(bears, true), (vehicle, true), (theirs, false)] {
        assert_eq!(engine.effective_has_keyword(object, Keyword::Haste), hasty);
    }
}

#[test]
fn issue_308_hour_of_victory_makes_a_zombie_and_tutors_at_sorcery_speed() {
    let mut engine = new_engine(308_206);
    cast(&mut engine, 0, "hour_of_victory", vec![]);
    pass_both_players(&mut engine);
    assert_eq!(battlefield_token_oids(&engine, 0, ZOMBIE).len(), 1);
    let hour = battlefield_object_for_card(&engine, 0, "hour_of_victory");
    assert!(!activate(&mut engine, hour, 0, vec![], vec![]), "speed 1");
    set_speed(&mut engine, 0, 4);
    announce(&mut engine, 0, "lightning_bolt", target_player(0));
    assert!(!activate(&mut engine, hour, 0, vec![], vec![]), "sorcery");
    resolve_all(&mut engine);
    let wanted = inject_library_card(&mut engine, 0, "grizzly_bears");
    assert!(activate(&mut engine, hour, 0, vec![], vec![]));
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![wanted]))
        .expect("find any card");
    assert_eq!(engine.state.objects[&wanted].zone, Zone::Hand);
}

#[test]
fn issue_308_perilous_snare_exiles_until_it_leaves_and_grows_a_vehicle() {
    let mut engine = new_engine(308_207);
    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    cast(&mut engine, 0, "perilous_snare", vec![]);
    if !engine.state.pending_triggers.is_empty() {
        engine
            .apply_scenario_command(0, &trigger_targets(target_object(victim)))
            .expect("target the creature");
    }
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&victim].zone, Zone::Exile);
    let snare = battlefield_object_for_card(&engine, 0, "perilous_snare");
    let vehicle = put(&mut engine, 0, "irontread_crusher");
    let theirs = put(&mut engine, 1, "irontread_crusher");
    assert!(!activate(
        &mut engine,
        snare,
        0,
        target_object(vehicle),
        vec![]
    ));
    set_speed(&mut engine, 0, 4);
    assert!(!activate(
        &mut engine,
        snare,
        0,
        target_object(theirs),
        vec![]
    ));
    assert!(activate(
        &mut engine,
        snare,
        0,
        target_object(vehicle),
        vec![]
    ));
    resolve_all(&mut engine);
    assert_eq!(
        engine.state.objects[&vehicle]
            .counters
            .get(&tricerules_cards::CounterKind::PlusOnePlusOne),
        Some(&1)
    );
    cast(&mut engine, 0, "shatter", target_object(snare));
    resolve_all(&mut engine);
    assert_eq!(engine.state.objects[&victim].zone, Zone::Battlefield);
}

#[test]
fn issue_308_outpace_oblivion_burns_only_players_without_max_speed() {
    let mut engine = new_engine(308_208);
    let victim = put(&mut engine, 1, "endrider_spikespitter");
    cast(&mut engine, 0, "outpace_oblivion", vec![]);
    engine
        .apply_scenario_command(0, &trigger_targets(target_object(victim)))
        .expect("up to one target");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&victim].zone, Zone::Graveyard);
    let oblivion = battlefield_object_for_card(&engine, 0, "outpace_oblivion");
    set_speed(&mut engine, 0, 4);
    engine.state.players[1].speed = None;
    assert!(activate(&mut engine, oblivion, 0, vec![], vec![]));
    resolve_all(&mut engine);
    assert_eq!((life(&engine, 0), life(&engine, 1)), (20, 18));

    cast(&mut engine, 0, "outpace_oblivion", vec![]);
    if !engine.state.pending_triggers.is_empty() {
        engine
            .apply_scenario_command(0, &trigger_targets(vec![]))
            .expect("choose no target");
    }
    resolve_all(&mut engine);
    let oblivion = battlefield_object_for_card(&engine, 0, "outpace_oblivion");
    set_speed(&mut engine, 0, 3);
    set_speed(&mut engine, 1, 4);
    assert!(activate(&mut engine, oblivion, 0, vec![], vec![]));
    resolve_all(&mut engine);
    assert_eq!((life(&engine, 0), life(&engine, 1)), (18, 18));
}

// ---------------------------------------------------------------------------
// Max speed on triggered abilities
// ---------------------------------------------------------------------------

#[test]
fn issue_308_step_triggers_exist_only_at_max_speed() {
    for (seed, current, zombies) in [(308_300, 3, 0), (308_301, 4, 1)] {
        let mut engine = new_engine(seed);
        set_speed(&mut engine, 0, current);
        put(&mut engine, 0, "risen_necroregent");
        advance_within_turn(&mut engine, TurnStep::EndStep);
        resolve_all(&mut engine);
        assert_eq!(battlefield_token_oids(&engine, 0, ZOMBIE).len(), zombies);
    }
}

#[test]
fn issue_308_pride_of_the_road_grants_double_strike_at_combat() {
    let mut engine = new_engine(308_302);
    let pride = put(&mut engine, 0, "pride_of_the_road");
    let vehicle = put(&mut engine, 0, "irontread_crusher");
    let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    set_speed(&mut engine, 0, 4);
    assert!(engine.effective_has_keyword(pride, Keyword::Vigilance));
    advance_within_turn(&mut engine, TurnStep::BeginCombat);
    assert!(engine
        .apply_scenario_command(0, &trigger_targets(target_object(theirs)))
        .is_err());
    engine
        .apply_scenario_command(0, &trigger_targets(target_object(vehicle)))
        .expect("a noncreature Vehicle is legal");
    resolve_all(&mut engine);
    assert!(engine.effective_has_keyword(vehicle, Keyword::DoubleStrike));
    assert!(!engine.effective_has_keyword(pride, Keyword::DoubleStrike));

    let mut engine = new_engine(308_303);
    put(&mut engine, 0, "pride_of_the_road");
    set_speed(&mut engine, 0, 3);
    advance_within_turn(&mut engine, TurnStep::BeginCombat);
    assert!(engine.state.pending_triggers.is_empty() && engine.state.stack.is_empty());
}

#[test]
fn issue_308_endrider_spikespitter_exiles_a_card_to_play_this_turn() {
    for (seed, current, exiled) in [(308_304, 3, 0), (308_305, 4, 1)] {
        let mut engine = new_engine(seed);
        let spikespitter = put(&mut engine, 0, "endrider_spikespitter");
        assert!(engine.effective_has_keyword(spikespitter, Keyword::Reach));
        set_speed(&mut engine, 0, current);
        advance_to(&mut engine, 0, TurnStep::Upkeep);
        resolve_all(&mut engine);
        assert_eq!(engine.state.players[0].exile.len(), exiled, "{current}");
        if exiled == 0 {
            continue;
        }
        let card = engine.state.players[0].exile[0];
        advance_within_turn(&mut engine, TurnStep::Main1);
        let generation = engine.state.zone_change_generation[&card];
        engine
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::PlayLand(rv1::PlayLand {
                        resolution_prompt_id: 0,
                        source: Some(rv1::LandSource {
                            location: Some(rv1::land_source::Location::ExileObjectId(card)),
                            expected_zone_change_generation: Some(generation),
                        }),
                        face_index: 0,
                    })),
                },
            )
            .expect("play the exiled Plains");
        assert_eq!(engine.state.objects[&card].zone, Zone::Battlefield);
    }
}

#[test]
fn issue_308_aether_syphon_draws_and_mills_each_opponent_at_max_speed() {
    for (seed, current, milled) in [(308_306, 3, 0), (308_307, 4, 2)] {
        let mut engine = new_engine(seed);
        let syphon = put(&mut engine, 0, "aether_syphon");
        set_speed(&mut engine, 0, current);
        let before = hand(&engine, 0);
        assert!(activate(&mut engine, syphon, 0, vec![], vec![]));
        resolve_all(&mut engine);
        assert_eq!(hand(&engine, 0), before + 1);
        assert_eq!(graveyard(&engine, 1), milled, "speed {current}");
        assert_eq!(graveyard(&engine, 0), 0);
    }
}

#[test]
fn issue_308_the_speed_demon_draws_and_loses_life_equal_to_speed() {
    for (seed, current) in [(308_308, 1), (308_309, 3)] {
        let mut engine = new_engine(seed);
        put(&mut engine, 0, "the_speed_demon");
        set_speed(&mut engine, 0, current);
        advance_within_turn(&mut engine, TurnStep::EndStep);
        let before = hand(&engine, 0);
        resolve_all(&mut engine);
        assert_eq!(hand(&engine, 0), before + current as usize);
        assert_eq!(life(&engine, 0), 20 - current as i32);
    }
}

// ---------------------------------------------------------------------------
// Max speed on activated abilities
// ---------------------------------------------------------------------------

#[test]
fn issue_308_gas_guzzler_enters_tapped_and_trades_creatures_or_vehicles_for_cards() {
    let mut engine = new_engine(308_400);
    cast(&mut engine, 0, "gas_guzzler", vec![]);
    let guzzler = battlefield_object_for_card(&engine, 0, "gas_guzzler");
    assert!(engine.state.objects[&guzzler].tapped);
    let vehicle = put(&mut engine, 0, "irontread_crusher");
    let pay = |object| vec![permanent_cost_selection(1, object)];
    assert!(!activate(&mut engine, guzzler, 0, vec![], pay(vehicle)));
    set_speed(&mut engine, 0, 4);
    assert!(!activate(&mut engine, guzzler, 0, vec![], pay(guzzler)));
    let before = hand(&engine, 0);
    assert!(activate(&mut engine, guzzler, 0, vec![], pay(vehicle)));
    assert_eq!(engine.state.objects[&vehicle].zone, Zone::Graveyard);
    resolve_all(&mut engine);
    assert_eq!(hand(&engine, 0), before + 1);
}

#[test]
fn issue_308_max_speed_mana_abilities_are_offered_only_at_four() {
    for (seed, card, index, red, colorless) in [
        (308_401, "endrider_catalyzer", 0, 2, 0),
        (308_402, "muraganda_raceway", 1, 0, 2),
    ] {
        let mut engine = new_engine(seed);
        let source = put(&mut engine, 0, card);
        set_speed(&mut engine, 0, 3);
        assert!(!zone_view_ability_flags(&mut engine, 0, source)[index as usize]);
        assert!(apply_ability(&mut engine, 0, source, index, vec![]).is_err());
        set_speed(&mut engine, 0, 4);
        assert!(zone_view_ability_flags(&mut engine, 0, source)[index as usize]);
        apply_ability(&mut engine, 0, source, index, vec![]).expect("tap for mana");
        let pool = engine.state.players[0].mana_pool.ordinary_mut();
        assert_eq!((pool.red, pool.colorless), (red, colorless), "{card}");
        assert!(engine.state.stack.is_empty());
    }
}

#[test]
fn issue_308_raceways_tap_for_colorless_and_use_their_max_speed_abilities() {
    for (offset, card) in ["muraganda_raceway", "avishkar_raceway", "amonkhet_raceway"]
        .into_iter()
        .enumerate()
    {
        let mut engine = new_engine(308_410 + offset as u64);
        cast_land(&mut engine, card);
        assert_eq!(speed(&engine, 0), Some(1), "{card} starts your engines");
        let land = battlefield_object_for_card(&engine, 0, card);
        apply_ability(&mut engine, 0, land, 0, vec![]).expect("tap for {C}");
        assert_eq!(
            engine.state.players[0].mana_pool.ordinary_mut().colorless,
            1
        );
    }

    let mut engine = new_engine(308_413);
    let avishkar = put(&mut engine, 0, "avishkar_raceway");
    let amonkhet = put(&mut engine, 0, "amonkhet_raceway");
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let discard = vec![hand_cost_selection(2, 0)];
    set_speed(&mut engine, 0, 3);
    assert!(!activate(&mut engine, avishkar, 1, vec![], discard.clone()));
    assert!(!activate(
        &mut engine,
        amonkhet,
        1,
        target_object(bears),
        vec![]
    ));
    set_speed(&mut engine, 0, 4);
    let before = hand(&engine, 0);
    assert!(activate(&mut engine, avishkar, 1, vec![], discard));
    assert_eq!(graveyard(&engine, 0), 1);
    assert!(activate(
        &mut engine,
        amonkhet,
        1,
        target_object(bears),
        vec![]
    ));
    resolve_all(&mut engine);
    assert_eq!(hand(&engine, 0), before);
    assert!(engine.effective_has_keyword(bears, Keyword::Haste));
}

fn cast_land(engine: &mut GameEngine, card: &str) {
    inject_card_into_hand(engine, 0, card);
    let slot = hand_index_for_card(engine, 0, card);
    engine
        .apply_scenario_command(0, &play_land(slot))
        .expect("play the land");
}

#[test]
fn issue_308_starting_column_makes_any_color_then_loots_at_max_speed() {
    let mut engine = new_engine(308_420);
    let column = put(&mut engine, 0, "starting_column");
    set_speed(&mut engine, 0, 3);
    assert!(!activate(&mut engine, column, 1, vec![], vec![]));
    set_speed(&mut engine, 0, 4);
    let before = hand(&engine, 0);
    assert!(activate(&mut engine, column, 1, vec![], vec![]));
    assert_eq!(engine.state.objects[&column].zone, Zone::Graveyard);
    pass_both_players(&mut engine);
    assert_eq!(hand(&engine, 0), before + 2);
    let discard = engine.state.players[0].hand[0];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![discard]))
        .expect("discard one");
    assert_eq!(hand(&engine, 0), before + 1);

    let column = put(&mut engine, 0, "starting_column");
    let options = tricerules_cards::registry::global()
        .get("starting_column")
        .unwrap()
        .primary_face()
        .activated_abilities[0]
        .effect
        .clone();
    let [tricerules_cards::primitives::SpellEffectKind::ProduceMana { options, .. }] =
        options.as_slice()
    else {
        panic!("a mana ability");
    };
    assert_eq!(options.len(), 5);
    assert!(zone_view_ability_flags(&mut engine, 0, column)[0]);
}
