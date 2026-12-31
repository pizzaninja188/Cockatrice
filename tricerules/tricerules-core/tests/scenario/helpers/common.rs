//! Setup, commands and queries that many scenario modules share.

use super::*;
use tricerules_cards::CounterKind;
use tricerules_core::TurnStep;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::AbilitySourceZone;
use tricerules_proto::ruled::v1::ActivateAbility;
use tricerules_proto::ruled::v1::CastCostGroupSelection;
use tricerules_proto::ruled::v1::CastMethod;
use tricerules_proto::ruled::v1::CastSpell;
use tricerules_proto::ruled::v1::ChooseTriggerTarget;
use tricerules_proto::ruled::v1::ResolutionChoiceDecision;
use tricerules_proto::ruled::v1::RuledCommand;
use tricerules_proto::ruled::v1::RuledEventBatch;
use tricerules_proto::ruled::v1::SubmitResolutionChoice;
use tricerules_proto::ruled::v1::TargetRef;
use tricerules_proto::ruled::v1::TargetRefKind;

pub(crate) fn first_player_mana(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

pub(crate) fn player_mana(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

pub(crate) fn stack_library_top(
    engine: &mut GameEngine,
    player: usize,
    card_ids: &[&str],
) -> Vec<u32> {
    let object_ids = card_ids
        .iter()
        .map(|card_id| inject_library_card(engine, player, card_id))
        .collect::<Vec<_>>();
    engine.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        engine.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

pub(crate) fn put_on_library_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_library_card(e, player, card);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

pub(crate) fn activate_from_hand(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

pub(crate) fn activate_first_from_hand(e: &GameEngine, source: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index: 0,
            ..Default::default()
        })),
    }
}

pub(crate) fn select_resolution_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

pub(crate) fn choose_trigger_object(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(object_id),
        })),
    }
}

pub(crate) fn choose_trigger_permanent(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Permanent as i32,
                ..Default::default()
            }],
        })),
    }
}

pub(crate) fn choose_trigger_targets(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

pub(crate) const fn mana_gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

pub(crate) fn generation_of(e: &GameEngine, object: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object)
        .copied()
        .unwrap_or(0)
}

pub(crate) fn resolve_top_stack(engine: &mut GameEngine) -> RuledEventBatch {
    let first = engine.state.priority_player_id();
    let second = if first == engine.state.players[0].id {
        engine.state.players[1].id
    } else {
        engine.state.players[0].id
    };
    engine
        .apply_scenario_command(first, &pass())
        .expect("first pass");
    engine
        .apply_scenario_command(second, &pass())
        .expect("second pass resolves stack item")
}

pub(crate) fn advance_to_next_upkeep(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..240 {
        if e.state.turn_instance > starting_turn && e.state.turn_step == TurnStep::Upkeep {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        e.apply_scenario_command(priority, &pass())
            .expect("advance to the next upkeep");
    }
    panic!("turn advancement stalled before the next upkeep");
}

pub(crate) fn gift_for(cost: &str) -> ManaGift {
    let mut m = ManaGift::default();
    for symbol in cost.split('}') {
        let Some(inner) = symbol.split('{').nth(1) else {
            continue;
        };
        for color in inner.chars() {
            match color {
                'W' => m.w += 1,
                'U' => m.u += 1,
                'B' => m.b += 1,
                'R' => m.r += 1,
                'G' => m.g += 1,
                _ => {}
            }
        }
        if let Ok(count) = inner.parse::<u32>() {
            m.c += count;
        }
    }
    m
}

/// From the active player's main phase, in a two-player game.
pub(crate) fn advance_main1_to_declare_attackers(engine: &mut GameEngine) {
    let active = engine.state.active_player_id();
    engine
        .apply_scenario_command(active, &primitive_yield())
        .expect("main phase to beginning of combat");
    engine
        .apply_scenario_command(active, &pass())
        .expect("active player passes in beginning of combat");
    engine
        .apply_scenario_command(1 - active, &pass())
        .expect("defender passes in beginning of combat");
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
}

pub(crate) fn cast_named(
    e: &mut GameEngine,
    player: i32,
    card: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    inject_card_into_hand(e, player as usize, card);
    give_mana(e, player, mana);
    let slot = hand_index_for_card(e, player as usize, card);
    semantic::accepted(e, player, &cast_spell(slot, targets));
    e.state.stack.last().expect("cast spell on stack").id
}

/// Resolve the stack, declining every optional offer (cascade's SpecialCast included).
pub(crate) fn resolve_declining_offers(e: &mut GameEngine) {
    for _ in 0..32 {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.pending_resolution.is_some() {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(
                    tricerules_proto::ruled::v1::ResolutionChoiceDecision::Decline,
                ),
            )
            .expect("decline the optional offer");
            continue;
        }
        if e.state.stack.is_empty() {
            return;
        }
        pass_both_players(e);
    }
    panic!("the stack did not resolve");
}

pub(crate) fn three_player_main1(seed: u64) -> GameEngine {
    // The constructor remains two-player for the production harness.  This fixture extends the
    // state only to exercise EachOpponent's seat-generic recipient expansion.
    let mut engine = engine_at_start(seed, None);
    engine
        .state
        .players
        .push(tricerules_core::state::PlayerState::new(2, 20));
    while engine.state.turn_step != TurnStep::Main1 {
        let player = engine.state.priority_player_id();
        engine
            .apply_scenario_command(player, &pass())
            .expect("advance three-player turn");
    }
    engine
}

pub(crate) fn underfunded_generic_first(mut m: ManaGift) -> ManaGift {
    if m.c > 0 {
        m.c -= 1;
    } else if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else {
        m.g -= 1;
    }
    m
}

pub(crate) fn move_battlefield_to_hand(engine: &mut GameEngine, player: usize, object_id: u32) {
    engine.state.players[player]
        .battlefield
        .retain(|candidate| *candidate != object_id);
    engine.state.players[player].hand.push(object_id);
    engine.state.objects.get_mut(&object_id).unwrap().zone = Zone::Hand;
    *engine
        .state
        .zone_change_generation
        .entry(object_id)
        .or_default() += 1;
}

pub(crate) fn resolve_stack_all_pass(engine: &mut GameEngine) {
    loop {
        answer_simultaneous_entry_order_in_engine_order(engine);
        answer_trigger_order_in_engine_order(engine);
        if engine.state.stack.is_empty() {
            break;
        }
        pass_priority_round(engine);
    }
}

pub(crate) fn enter_combat(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
}

pub(crate) fn flashback_cast(spell: u32, target: u32, generation: u64) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets: target_object(target),
            ..Default::default()
        })),
    }
}

pub(crate) fn shuffle_log_count(batch: &RuledEventBatch, player: i32) -> usize {
    batch
        .events
        .iter()
        .filter(|event| {
            matches!(
                &event.ev,
                Some(Ev::Log(log)) if log.text == format!("P{player} shuffles their library.")
            )
        })
        .count()
}

pub(crate) fn append_third_player(engine: &mut GameEngine) {
    // GameEngine::new intentionally remains a two-seat constructor. This test extends the state
    // after setup, as the engine's targeting and combat snapshots are seat-generic.
    let mut third = engine.state.players[1].clone();
    third.id = 2;
    third.battlefield.clear();
    third.hand.clear();
    third.library.clear();
    third.graveyard.clear();
    third.exile.clear();
    engine.state.players.push(third);
}

pub(crate) fn permanent_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

/// Pass through the rest of the active turn and the opponent's turn until `player` is back in
/// their first main phase on a later turn instance. Used to prove until-end-of-turn effects have
/// expired.
pub(crate) fn advance_to_main1_for(e: &mut GameEngine, player: i32) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..200 {
        if e.state.turn_instance > starting_turn
            && e.state.turn_step == TurnStep::Main1
            && e.state.active_player_id() == player
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority_player = e.state.priority_player_id();
        e.apply_scenario_command(priority_player, &pass())
            .expect("pass toward the requested main phase");
    }
    panic!("game did not reach player {player}'s next main phase");
}

pub(crate) fn choose_graveyard_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            targets: vec![TargetRef {
                object_id,
                group_index: 0,
                kind: TargetRefKind::Graveyard as i32,
                ..Default::default()
            }],
            ..Default::default()
        })),
    }
}

pub(crate) fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let id = inject_card_into_hand(e, player, card);
    give_mana(e, player as i32, mana);
    let slot = hand_index_for_card(e, player, card);
    semantic::accepted(e, player as i32, &cast_spell(slot, targets));
    id
}

pub(crate) fn attack_all_and_reach_blockers(e: &mut GameEngine, attackers: &[u32]) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(attackers.to_vec()))
        .expect("declare attackers");
    pass_both_players(e);
}

pub(crate) fn attack_and_reach_blockers(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    pass_both_players(e);
}

pub(crate) fn advance_to_next_own_main1(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..320 {
        if e.state.turn_instance > starting_turn
            && e.state.active_player_id() == 0
            && e.state.turn_step == TurnStep::Main1
            && e.state.priority_player_id() == 0
        {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        e.apply_scenario_command(priority, &pass())
            .expect("advance to the next own main phase");
    }
    panic!("turn advancement stalled before the next own main phase");
}

pub(crate) fn move_graveyard_object_to_exile(
    engine: &mut GameEngine,
    player: usize,
    object_id: u32,
) {
    engine.state.players[player]
        .graveyard
        .retain(|id| *id != object_id);
    engine.state.players[player].exile.push(object_id);
    engine
        .state
        .objects
        .get_mut(&object_id)
        .expect("graveyard object")
        .zone = Zone::Exile;
    *engine
        .state
        .zone_change_generation
        .entry(object_id)
        .or_default() += 1;
}

pub(crate) fn inject_exiled_card(engine: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object = inject_graveyard_card(engine, player, card_id);
    move_graveyard_object_to_exile(engine, player, object);
    object
}

pub(crate) fn resolve_entire_stack_three_player(engine: &mut GameEngine) {
    loop {
        answer_trigger_order_in_engine_order(engine);
        if engine.state.stack.is_empty() {
            break;
        }
        for _ in 0..engine.state.players.len() {
            if engine.state.stack.is_empty() {
                break;
            }
            let player = engine.state.priority_player_id();
            engine
                .apply_scenario_command(player, &pass())
                .expect("three-player priority pass");
        }
    }
}

pub(crate) fn advance_landwalk_attack_to_manual_blocks(
    e: &mut GameEngine,
    landwalker_id: &str,
) -> (u32, u32) {
    advance_to_declare_attackers(e);
    let landwalker = inject_creature_on_battlefield(e, 0, landwalker_id);
    let vanilla_attacker = inject_creature_on_battlefield(e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &declare_attackers(vec![landwalker, vanilla_attacker]))
        .expect("declare landwalker and vanilla attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active pass declare attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass reaches manual blockers");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareBlockers
    );
    (landwalker, vanilla_attacker)
}

pub(crate) fn plus_one_counters(engine: &GameEngine, object_id: u32) -> u32 {
    engine.state.objects[&object_id].counter_count(CounterKind::PlusOnePlusOne)
}

pub(crate) fn reject_unchanged(engine: &mut GameEngine, actor: i32, command: &RuledCommand) {
    let before = engine.diagnostic_snapshot().unwrap();
    assert!(engine.apply_scenario_command(actor, command).is_err());
    assert_eq!(engine.diagnostic_snapshot().unwrap(), before);
}

pub(crate) fn spree_option(option_index: u32) -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index,
        ..Default::default()
    }
}

pub(crate) fn pass_to_declare_blockers(engine: &mut GameEngine) -> RuledEventBatch {
    engine
        .apply_scenario_command(0, &pass())
        .expect("active player passes after declaring attackers");
    engine
        .apply_scenario_command(1, &pass())
        .expect("defender passes after attackers are declared")
}

pub(crate) fn printed_mana_value(id: &str) -> u32 {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .mana_cost
        .mana_value()
}

pub(crate) fn hand_size(engine: &GameEngine, player: usize) -> usize {
    engine.state.players[player].hand.len()
}

pub(crate) fn advance_to_end_step(engine: &mut GameEngine, active: i32) {
    engine
        .apply_scenario_command(active, &primitive_yield())
        .expect("main 1 to beginning of combat");
    engine
        .apply_scenario_command(active, &primitive_yield())
        .expect("beginning of combat advance");
    if engine.state.turn_step == TurnStep::DeclareAttackers {
        engine
            .apply_scenario_command(active, &primitive_yield())
            .expect("declare no attackers");
    }
    engine
        .apply_scenario_command(active, &primitive_yield())
        .expect("end combat to main 2");
    engine
        .apply_scenario_command(active, &primitive_yield())
        .expect("main 2 to end step");
    assert_eq!(engine.state.turn_step, TurnStep::EndStep);
}

pub(crate) fn target_in_group(group_index: u32, object_id: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index,
        ..Default::default()
    }
}

pub(crate) fn stack_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Stack as i32,
        ..Default::default()
    }]
}

/// Kill `source` with Murder so the committed battlefield-to-graveyard move emits the dies event.
pub(crate) fn kill_with_murder(e: &mut GameEngine, source: u32) {
    inject_card_into_hand(e, 0, "murder");
    let slot = hand_index_for_card(e, 0, "murder");
    semantic::accepted(e, 0, &cast_spell(slot, target_object(source)));
    e.apply_scenario_command(0, &pass()).expect("p0 pass");
    e.apply_scenario_command(1, &pass())
        .expect("murder resolves");
}

pub(crate) fn put_ready(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    move_ready_to_battlefield(e, player, card)
}
