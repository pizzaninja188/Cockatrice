//! Actual-card scenarios for the queue-v199 three-family batch.
//!
//! * `q199-01-additional-cost-or-pay`: Bayou Groff, Lightning Axe, Morkrut Behemoth,
//!   Lash of the Balrog, Silence the Echo.
//! * `q199-02-typecycling-riders`: Lórien Revealed, Ice Flan, Oliphaunt,
//!   Stockman, Mad Fly-entist; Troll of Khazad-dûm.
//! * `q199-03-regenerate-auras`: Jolrael's Favor, The Brute, Blessing of Leeches,
//!   Dark Privilege, Keldon Mantle.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules consequence,
//! never a value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{EngineError, TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{
    BlockPair, CastCostGroupSelection, ChooseTriggerTarget, RuledCommand, TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn pid(e: &GameEngine, player: usize) -> i32 {
    e.state.players[player].id
}

fn engine(seed: u64) -> GameEngine {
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

fn generation(e: &GameEngine, object_id: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

fn permanent_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    choose_trigger_target_refs(permanent_target(object_id))
}

fn choose_trigger_target_refs(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn sacrifice_option(e: &GameEngine, option_index: u32, object_id: u32) -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index,
        battlefield_objects: Some(rv1::CostObjectRefs {
            objects: vec![rv1::CostObjectRef {
                object_id,
                zone_change_generation: generation(e, object_id),
            }],
        }),
        ..Default::default()
    }
}

fn mana_option(option_index: u32) -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index,
        ..Default::default()
    }
}

fn hand_option(option_index: u32, hand_index: usize) -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index,
        selected_object: Some(rv1::cast_cost_group_selection::SelectedObject::HandIndex(
            hand_index as u32,
        )),
        ..Default::default()
    }
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(pid(e, player), &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn cast_with_groups(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
    selections: Vec<CastCostGroupSelection>,
) -> Result<u32, EngineError> {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(
        pid(e, player),
        &cast_spell_with_cast_cost_groups(slot, targets, selections),
    )
    .map(|_| card)
}

fn hand_ability(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(rv1::ActivateAbility {
            source_object_id: source,
            source_zone: rv1::AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: generation(e, source),
            ability_index,
            ..Default::default()
        })),
    }
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect::<Vec<_>>();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn advance_from_main1_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    for _ in 0..e.state.players.len() {
        if e.state.turn_step == TurnStep::DeclareAttackers {
            return;
        }
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass())
            .expect("pass in beginning of combat");
    }
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn advance_to_next_upkeep(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..240 {
        if e.state.turn_instance > starting_turn && e.state.turn_step == TurnStep::Upkeep {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        let _ = e.apply_scenario_command(priority, &pass());
    }
    panic!("turn advancement stalled before the next upkeep");
}

fn cast_murder(e: &mut GameEngine, target: u32) {
    inject_card_into_hand(e, 0, "murder");
    cast_targeted_instant_and_resolve(
        e,
        0,
        "murder",
        mana(0, 0, 2, 0, 0, 1),
        target_object(target),
    );
}

fn apply_cost_ability(
    e: &mut GameEngine,
    player: i32,
    source: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
    costs: Vec<rv1::CostSelection>,
) -> Result<RuledEventBatch, EngineError> {
    let mut command = activate_ability_with_costs(source, ability_index, targets, costs);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.expected_zone_change_generation = generation(e, source);
    e.apply_scenario_command(player, &command)
}

fn pass_to_declare_blockers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes after attackers");
}

fn opponent_turn_priority_engine(seed: u64) -> GameEngine {
    let mut e = engine(seed);
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.priority_player_id(),
        pid(&e, 1),
        "the opponent has priority on their own turn after two full priority rounds"
    );
    e.apply_scenario_command(pid(&e, 1), &pass())
        .expect("opponent passes priority to the controller");
    e
}

fn give_p0_priority(e: &mut GameEngine) {
    for _ in 0..8 {
        if e.state.priority_player_id() == e.state.players[0].id {
            return;
        }
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass priority to player 0");
    }
    panic!("player 0 never received priority");
}

fn engine_with_library_card(seed: u64, card_id: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", &[card_id]),
        deck_with("forest", &[]),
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

// ============================================================================
// Family 01 canaries: additional cost or pay
// ============================================================================

#[test]
fn q199_canary_additional_simplest_bayou_groff() {
    // Sacrifice branch: {1}{G} plus one creature, paid while casting.
    let mut e = engine(199_010_001);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "bayou_groff");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "bayou_groff");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(slot, vec![], vec![sacrifice_option(&e, 0, fodder)]),
    )
    .expect("sacrifice a creature to cast Bayou Groff");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{G}} base cost"
    );
    assert_eq!(
        e.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the sacrificed creature is already in the graveyard on the stack"
    );
    assert!(e.state.players[0].graveyard.contains(&fodder));
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "sacrifice_creature"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(4)),
        "printed 5/4 Plant Dog body"
    );
    assert_eq!(
        tricerules_cards::registry::global()
            .get("bayou_groff")
            .expect("registered Bayou Groff")
            .primary_face()
            .mana_cost
            .mana_value(),
        2,
        "printed mana value stays 2 regardless of the additional cost"
    );

    // Mana branch: {1}{G} plus {3}.
    let mut e = engine(199_010_002);
    let card = inject_card_into_hand(&mut e, 0, "bayou_groff");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 4));
    let slot = hand_index_for_card(&e, 0, "bayou_groff");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(slot, vec![], vec![mana_option(1)]),
    )
    .expect("pay {3} to cast Bayou Groff");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the mana branch pays the base cost plus exactly {{3}}"
    );
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "pay_three_generic"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(4))
    );

    // Exactly one printed alternative is required and paid once.
    let mut rejected = engine(199_010_003);
    let fodder = inject_creature_on_battlefield(&mut rejected, 0, "grizzly_bears");
    let opponent_fodder = inject_creature_on_battlefield(&mut rejected, 1, "grizzly_bears");
    let card = inject_card_into_hand(&mut rejected, 0, "bayou_groff");
    give_mana(&mut rejected, 0, mana(0, 0, 0, 0, 1, 1));
    let before = pool(&rejected, 0);
    let slot = hand_index_for_card(&rejected, 0, "bayou_groff");
    assert!(
        rejected
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "neither alternative announced is rejected"
    );
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&rejected, 0), before);
    let twice = cast_spell_with_cast_cost_groups(
        slot,
        vec![],
        vec![sacrifice_option(&rejected, 0, fodder), mana_option(1)],
    );
    assert!(
        rejected.apply_scenario_command(0, &twice).is_err(),
        "paying both alternatives is rejected"
    );
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
    assert_eq!(rejected.state.objects[&fodder].zone, Zone::Battlefield);
    assert_eq!(pool(&rejected, 0), before);
    let opponent = cast_spell_with_cast_cost_groups(
        slot,
        vec![],
        vec![sacrifice_option(&rejected, 0, opponent_fodder)],
    );
    assert!(
        rejected.apply_scenario_command(0, &opponent).is_err(),
        "an opponent's creature is not a legal sacrifice"
    );
    assert_eq!(
        rejected.state.objects[&opponent_fodder].zone,
        Zone::Battlefield
    );
    let own_artifact = inject_permanent_on_battlefield(&mut rejected, 0, "short_sword");
    let artifact = cast_spell_with_cast_cost_groups(
        slot,
        vec![],
        vec![sacrifice_option(&rejected, 0, own_artifact)],
    );
    assert!(
        rejected.apply_scenario_command(0, &artifact).is_err(),
        "an artifact is not a creature and cannot pay the sacrifice"
    );
    assert_eq!(
        rejected.state.objects[&own_artifact].zone,
        Zone::Battlefield
    );
    assert_eq!(
        rejected.state.objects[&card].zone,
        Zone::Hand,
        "the rejected casts leave the card in hand"
    );
    // Base mana alone cannot pay the {3} alternative.
    let mut underfunded = engine(199_010_004);
    let card = inject_card_into_hand(&mut underfunded, 0, "bayou_groff");
    give_mana(&mut underfunded, 0, mana(0, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&underfunded, 0, "bayou_groff");
    assert!(
        underfunded
            .apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(slot, vec![], vec![mana_option(1)]),
            )
            .is_err(),
        "{{1}}{{G}} alone cannot pay the {{3}} alternative"
    );
    assert_eq!(underfunded.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&underfunded, 0), (0, 0, 0, 0, 1, 1));
}

#[test]
fn q199_canary_additional_hardest_silence_the_echo() {
    // Sacrifice a creature, destroy a creature; extra {3} alternative.
    let mut e = engine(199_011_001);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let card = inject_card_into_hand(&mut e, 0, "silence_the_echo");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "silence_the_echo");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            permanent_target(victim),
            vec![sacrifice_option(&e, 0, fodder)],
        ),
    )
    .expect("cast Silence the Echo sacrificing a creature");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{1}}{{B}}");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "sacrifice_creature_or_planeswalker"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(
        e.state.players[1].graveyard.contains(&victim),
        "the creature target is destroyed"
    );

    // Sacrifice a planeswalker, destroy a planeswalker.
    let mut e = engine(199_011_002);
    let own_walker = inject_permanent_on_battlefield(&mut e, 0, "jace_beleren");
    e.state
        .objects
        .get_mut(&own_walker)
        .expect("own planeswalker")
        .set_counter(CounterKind::Loyalty, 3);
    let victim = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&victim)
        .expect("victim planeswalker")
        .set_counter(CounterKind::Loyalty, 3);
    inject_card_into_hand(&mut e, 0, "silence_the_echo");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "silence_the_echo");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            permanent_target(victim),
            vec![sacrifice_option(&e, 0, own_walker)],
        ),
    )
    .expect("sacrifice a planeswalker for Silence the Echo");
    assert_eq!(e.state.objects[&own_walker].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.players[1].graveyard.contains(&victim),
        "the planeswalker target is destroyed"
    );

    // Pay {3} to destroy a creature; receipt and exact total cost.
    let mut e = engine(199_011_003);
    let victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let _card = cast_with_groups(
        &mut e,
        0,
        "silence_the_echo",
        mana(0, 0, 1, 0, 0, 4),
        permanent_target(victim),
        vec![mana_option(1)],
    )
    .expect("pay {3} for Silence the Echo");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the mana alternative pays {{1}}{{B}} plus {{3}}"
    );
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "pay_three_generic"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[1].graveyard.contains(&victim));
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "a bystander creature is untouched"
    );

    // Sacrifice a creature, destroy a planeswalker.
    let mut e = engine(199_011_006);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let walker_victim = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&walker_victim)
        .expect("walker victim")
        .set_counter(CounterKind::Loyalty, 3);
    inject_card_into_hand(&mut e, 0, "silence_the_echo");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "silence_the_echo");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            permanent_target(walker_victim),
            vec![sacrifice_option(&e, 0, fodder)],
        ),
    )
    .expect("sacrifice a creature to destroy a planeswalker");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[1].graveyard.contains(&walker_victim));

    // Sacrifice a planeswalker, destroy a creature.
    let mut e = engine(199_011_007);
    let own_walker = inject_permanent_on_battlefield(&mut e, 0, "jace_beleren");
    e.state
        .objects
        .get_mut(&own_walker)
        .expect("own planeswalker")
        .set_counter(CounterKind::Loyalty, 3);
    let creature_victim = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "silence_the_echo");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "silence_the_echo");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            permanent_target(creature_victim),
            vec![sacrifice_option(&e, 0, own_walker)],
        ),
    )
    .expect("sacrifice a planeswalker to destroy a creature");
    assert_eq!(e.state.objects[&own_walker].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[1].graveyard.contains(&creature_victim));

    // Pay {3}, destroy a planeswalker.
    let mut e = engine(199_011_008);
    let walker_victim = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&walker_victim)
        .expect("walker victim")
        .set_counter(CounterKind::Loyalty, 3);
    let _card = cast_with_groups(
        &mut e,
        0,
        "silence_the_echo",
        mana(0, 0, 1, 0, 0, 4),
        permanent_target(walker_victim),
        vec![mana_option(1)],
    )
    .expect("pay {3} to destroy a planeswalker");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[1].graveyard.contains(&walker_victim));

    // Target validation: land and player are rejected atomically; stale target fizzles.
    let mut invalid = engine(199_011_004);
    let land = inject_permanent_on_battlefield(&mut invalid, 1, "forest");
    let card = inject_card_into_hand(&mut invalid, 0, "silence_the_echo");
    give_mana(&mut invalid, 0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&invalid, 0, "silence_the_echo");
    let before = pool(&invalid, 0);
    for target in [permanent_target(land), target_player(1)] {
        let command = cast_spell_with_cast_cost_groups(slot, target, vec![mana_option(1)]);
        assert!(
            invalid.apply_scenario_command(0, &command).is_err(),
            "Silence the Echo targets only a creature or planeswalker"
        );
        assert_eq!(pool(&invalid, 0), before);
        assert_eq!(invalid.state.objects[&card].zone, Zone::Hand);
        assert!(invalid.state.stack.is_empty());
    }
    let legal_target = inject_creature_with_stats(&mut invalid, 1, "grizzly_bears", 2, 2);
    let own_artifact = inject_permanent_on_battlefield(&mut invalid, 0, "short_sword");
    let opponent_creature = inject_creature_with_stats(&mut invalid, 1, "grizzly_bears", 2, 2);
    let opponent_walker = inject_permanent_on_battlefield(&mut invalid, 1, "jace_beleren");
    invalid
        .state
        .objects
        .get_mut(&opponent_walker)
        .expect("opponent planeswalker")
        .set_counter(CounterKind::Loyalty, 3);
    for invalid_sacrifice in [own_artifact, opponent_creature, opponent_walker] {
        let command = cast_spell_with_cast_cost_groups(
            slot,
            permanent_target(legal_target),
            vec![sacrifice_option(&invalid, 0, invalid_sacrifice)],
        );
        assert!(
            invalid.apply_scenario_command(0, &command).is_err(),
            "only a creature or planeswalker you control can pay the sacrifice"
        );
        assert_eq!(pool(&invalid, 0), before);
        assert_eq!(invalid.state.objects[&card].zone, Zone::Hand);
        assert_eq!(
            invalid.state.objects[&invalid_sacrifice].zone,
            Zone::Battlefield
        );
        assert!(invalid.state.stack.is_empty());
    }

    let mut stale = engine(199_011_005);
    let fodder = inject_creature_on_battlefield(&mut stale, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut stale, 0, "silence_the_echo");
    give_mana(&mut stale, 0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&stale, 0, "silence_the_echo");
    stale
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                slot,
                permanent_target(victim),
                vec![sacrifice_option(&stale, 0, fodder)],
            ),
        )
        .expect("cast with a stale target");
    move_permanent_to_graveyard(&mut stale, 1, victim);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(
        stale.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the paid cost is not refunded"
    );
    assert_eq!(stale.state.objects[&victim].zone, Zone::Graveyard);
    assert!(stale.state.stack.is_empty());
}

// ============================================================================
// Family 02 canaries: typecycling riders
// ============================================================================

#[test]
fn q199_canary_typecycling_simplest_lorien_revealed() {
    // Cast for {3}{U}{U}: draw exactly three cards.
    let mut e = engine(199_020_001);
    let top = seat_on_top(&mut e, 0, &["island", "mountain", "forest", "swamp"]);
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.clone();
    let card = cast_from_hand(&mut e, 0, "lorien_revealed", mana(0, 2, 0, 0, 0, 3), vec![]);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{3}}{{U}}{{U}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    for drawn in &top[..3] {
        assert_eq!(e.state.objects[drawn].zone, Zone::Hand);
        assert!(e.state.players[0].hand.contains(drawn));
    }
    assert_eq!(
        e.state.objects[&top[3]].zone,
        Zone::Library,
        "only three cards are drawn"
    );
    assert_eq!(e.state.players[0].library.front(), Some(&top[3]));
    assert_eq!(e.state.players[0].library.len(), library_before - 3);
    assert_eq!(e.state.players[1].hand, opponent_hand_before);

    // Islandcycling {1}: {1}, discard this card, private search for an Island card; no draw.
    let mut e = engine(199_020_002);
    let top = seat_on_top(&mut e, 0, &["island", "forest", "tundra", "mountain"]);
    let source = inject_card_into_hand(&mut e, 0, "lorien_revealed");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand_before = e.state.players[1].hand.clone();
    let opponent_library_before = e.state.players[1].library.clone();
    e.apply_scenario_command(0, &hand_ability(&e, source, 0))
        .expect("activate Islandcycling");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "printed {{1}} paid");
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("opponent passes and opens the search");
    let choice = find_resolution_choice(&search).expect("private Island search");
    assert_eq!(choice.candidate_object_ids, vec![top[0], top[2]]);
    assert_eq!((choice.min, choice.max), (0, 1));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("choose an Island");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.objects[&top[2]].zone, Zone::Library);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "only the found Island left the library, with no draw"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "discard one then find one is net zero; a draw would be +1"
    );
    assert_eq!(e.state.players[1].hand, opponent_hand_before);
    assert_eq!(e.state.players[1].library, opponent_library_before);

    // Decline an available Island, and reject underfunded/stale activations.
    let mut decline = engine(199_020_003);
    let island = seat_on_top(&mut decline, 0, &["island"]);
    let source = inject_card_into_hand(&mut decline, 0, "lorien_revealed");
    give_mana(&mut decline, 0, mana(0, 0, 0, 0, 0, 1));
    decline
        .apply_scenario_command(0, &hand_ability(&decline, source, 0))
        .expect("activate Islandcycling");
    decline
        .apply_scenario_command(0, &pass())
        .expect("controller passes");
    let search = decline
        .apply_scenario_command(1, &pass())
        .expect("search resolves");
    assert!(find_resolution_choice(&search).is_some());
    decline
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("decline to find an Island");
    assert_eq!(decline.state.objects[&island[0]].zone, Zone::Library);
    assert_eq!(decline.state.objects[&source].zone, Zone::Graveyard);
    assert!(!decline.state.players[0].hand.contains(&island[0]));

    let mut invalid = engine(199_020_004);
    let source = inject_card_into_hand(&mut invalid, 0, "lorien_revealed");
    assert!(
        invalid
            .apply_scenario_command(0, &hand_ability(&invalid, source, 0))
            .is_err(),
        "zero mana cannot pay the printed {{1}}"
    );
    assert_eq!(invalid.state.objects[&source].zone, Zone::Hand);
    give_mana(&mut invalid, 0, mana(0, 0, 0, 0, 0, 1));
    let mut stale = hand_ability(&invalid, source, 0);
    let Some(Cmd::ActivateAbility(command)) = stale.cmd.as_mut() else {
        unreachable!()
    };
    command.expected_zone_change_generation = 99;
    assert!(
        invalid.apply_scenario_command(0, &stale).is_err(),
        "a stale hand generation is rejected"
    );
    assert_eq!(invalid.state.objects[&source].zone, Zone::Hand);
    assert_eq!(pool(&invalid, 0), (0, 0, 0, 0, 0, 1));
}

#[test]
fn q199_canary_typecycling_hardest_oliphaunt() {
    // Cast for {5}{R}: 6/4 Trample, then attack trigger pumps another controlled creature +2/+0
    // and grants Trample until end of turn.
    let mut e = engine(199_021_001);
    let card = cast_from_hand(&mut e, 0, "oliphaunt", mana(0, 0, 0, 1, 0, 5), vec![]);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{5}}{{R}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(6), Some(4))
    );
    assert!(e.effective_has_keyword(card, Keyword::Trample));

    let ally = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
    let opponent = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state
        .objects
        .get_mut(&card)
        .expect("Oliphaunt")
        .summoning_sick = false;
    advance_from_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![card]))
        .expect("declare Oliphaunt as attacker");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(card))
            .is_err(),
        "the trigger requires another creature, not the source"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opponent))
            .is_err(),
        "an opponent's creature is not a legal target"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "rejected targets leave the trigger pending"
    );
    e.apply_scenario_command(0, &choose_trigger_target(ally))
        .expect("choose another controlled creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(ally), Some(4), "gets +2/+0");
    assert_eq!(e.effective_toughness(ally), Some(1), "toughness unchanged");
    assert!(
        e.effective_has_keyword(ally, Keyword::Trample),
        "the target gains Trample until end of turn"
    );
    assert!(
        e.effective_has_keyword(card, Keyword::Trample),
        "Oliphaunt keeps its printed Trample"
    );
    advance_to_next_upkeep(&mut e);
    assert_eq!(
        (e.effective_power(ally), e.effective_toughness(ally)),
        (Some(2), Some(1)),
        "the pump expires at cleanup"
    );
    assert!(
        !e.effective_has_keyword(ally, Keyword::Trample),
        "the granted Trample expires at cleanup"
    );
    assert!(
        e.effective_has_keyword(card, Keyword::Trample),
        "printed Trample is not an until-end-of-turn effect"
    );

    // Mountaincycling {1}: {1}, discard this card, private search for a Mountain; no draw.
    let mut e = engine(199_021_002);
    let top = seat_on_top(&mut e, 0, &["mountain", "forest", "blood_crypt", "island"]);
    let source = inject_card_into_hand(&mut e, 0, "oliphaunt");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let hand_before = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &hand_ability(&e, source, 0))
        .expect("activate Mountaincycling");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    e.apply_scenario_command(0, &pass())
        .expect("controller passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("Mountaincycling resolves");
    let choice = find_resolution_choice(&search).expect("private Mountain search");
    assert!(choice.candidate_object_ids.contains(&top[0]));
    assert!(
        choice.candidate_object_ids.contains(&top[2]),
        "Blood Crypt is a Mountain"
    );
    assert!(!choice.candidate_object_ids.contains(&top[1]));
    assert!(!choice.candidate_object_ids.contains(&top[3]));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("choose a Mountain");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "no card is drawn"
    );

    // Declining an available Mountain and rejecting an underfunded activation.
    let mut decline = engine(199_021_003);
    let mountain = seat_on_top(&mut decline, 0, &["mountain"]);
    let source = inject_card_into_hand(&mut decline, 0, "oliphaunt");
    give_mana(&mut decline, 0, mana(0, 0, 0, 0, 0, 1));
    decline
        .apply_scenario_command(0, &hand_ability(&decline, source, 0))
        .expect("activate Mountaincycling");
    decline
        .apply_scenario_command(0, &pass())
        .expect("controller passes");
    let search = decline
        .apply_scenario_command(1, &pass())
        .expect("search resolves");
    assert!(find_resolution_choice(&search).is_some());
    decline
        .apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("decline to find a Mountain");
    assert_eq!(decline.state.objects[&mountain[0]].zone, Zone::Library);
    assert_eq!(decline.state.objects[&source].zone, Zone::Graveyard);

    let mut invalid = engine(199_021_004);
    let source = inject_card_into_hand(&mut invalid, 0, "oliphaunt");
    assert!(
        invalid
            .apply_scenario_command(0, &hand_ability(&invalid, source, 0))
            .is_err(),
        "zero mana cannot pay the printed {{1}}"
    );
    assert_eq!(invalid.state.objects[&source].zone, Zone::Hand);
}

// ============================================================================
// Family 03 canaries: regenerate auras
// ============================================================================

#[test]
fn q199_canary_aura_simplest_jolraels_favor() {
    let mut e = engine(199_030_001);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "jolraels_favor",
        mana(0, 0, 0, 0, 1, 1),
        target_object(bears),
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{1}}{{G}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&card].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    assert!(e.effective_has_keyword(card, Keyword::Flash));
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(2), Some(2)),
        "Jolrael's Favor grants no P/T modifier"
    );

    let error = apply_ability(&mut e, 0, card, 0, vec![])
        .expect_err("the {1}{G} regeneration activation requires mana");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&bears].regeneration_shields, 0);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));

    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    apply_ability(&mut e, 0, card, 0, vec![])
        .expect("activate {1}{G}: Regenerate enchanted creature");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.stack.len(), 1, "the ability uses the stack");
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bears].regeneration_shields, 1);
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, bears),
        vec!["Regeneration shield"]
    );
    cast_murder(&mut e, bears);
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Battlefield,
        "the shield replaces the next destruction"
    );
    assert!(e.state.objects[&bears].tapped);
    assert_eq!(e.state.objects[&bears].regeneration_shields, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    cast_murder(&mut e, bears);
    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q199_canary_aura_hardest_keldon_mantle() {
    let mut e = engine(199_031_001);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "keldon_mantle",
        mana(0, 0, 0, 1, 0, 1),
        target_object(bears),
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{1}}{{R}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&card].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(bears, Keyword::Trample));

    // Each activation requires its own exact color and pays it once.
    for ability in 0..3u32 {
        let error = apply_ability(&mut e, 0, card, ability, vec![])
            .expect_err("each {B}/{R}/{G} activation requires mana");
        assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    }
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    assert!(
        apply_ability(&mut e, 0, card, 0, vec![]).is_err(),
        "green mana cannot pay the {{B}} regeneration cost"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 0));
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&bears].regeneration_shields, 0);

    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 0));
    apply_ability(&mut e, 0, card, 0, vec![]).expect("activate {B}: Regenerate");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 0));
    assert_eq!(e.state.stack.len(), 1);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bears].regeneration_shields, 1);

    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, card, 1, vec![]).expect("activate {R}: +1/+0 until end of turn");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(3), Some(2)),
        "the {{R}} activation gives +1/+0"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);

    apply_ability(&mut e, 0, card, 2, vec![]).expect("activate {G}: Trample until end of turn");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the printed green cost was paid"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(bears, Keyword::Trample),
        "the {{G}} activation grants Trample"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(2), Some(2)),
        "the +1/+0 ends at cleanup"
    );
    assert!(
        !e.effective_has_keyword(bears, Keyword::Trample),
        "granted Trample ends at cleanup"
    );
    assert_eq!(
        e.state.objects[&bears].regeneration_shields, 0,
        "the shield expires at cleanup"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&card].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
}

// ============================================================================
// Family 01 additional actual-card scenarios: additional cost or pay
// ============================================================================

#[test]
fn q199_additional_cost_lightning_axe_discard_and_pay_five() {
    // Discard a card branch: {R} plus discarding one card from hand.
    let mut e = engine(199_012_001);
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 6, 6);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "lightning_axe");
    let fodder = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_axe");
    let fodder_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            permanent_target(victim),
            vec![hand_option(0, fodder_slot)],
        ),
    )
    .expect("discard a card to cast Lightning Axe");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{R}} base cost"
    );
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert!(e.state.players[0].graveyard.contains(&fodder));
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "discard_card"
    );
    assert_eq!(
        tricerules_cards::registry::global()
            .get("lightning_axe")
            .expect("registered Lightning Axe")
            .primary_face()
            .mana_cost
            .mana_value(),
        1,
        "the pinned 2021-03-19 ruling: mana value is 1 regardless of the additional cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].damage, 5,
        "deals exactly the printed 5 damage"
    );
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Battlefield,
        "a 6-toughness creature survives 5 damage"
    );
    assert_eq!(e.state.objects[&bystander].damage, 0);

    // Pay {5} branch: {R} plus exactly {5}.
    let mut e = engine(199_012_002);
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    inject_card_into_hand(&mut e, 0, "lightning_axe");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 5));
    let slot = hand_index_for_card(&e, 0, "lightning_axe");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(slot, permanent_target(victim), vec![mana_option(1)]),
    )
    .expect("pay {5} to cast Lightning Axe");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the mana branch pays {{R}} plus exactly {{5}}"
    );
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "pay_five_generic"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].zone, Zone::Graveyard);

    // Rejections: no option, both options, self-discard with no other card, illegal targets.
    let mut rejected = engine(199_012_003);
    let victim = inject_creature_with_stats(&mut rejected, 1, "grizzly_bears", 6, 6);
    let land = inject_permanent_on_battlefield(&mut rejected, 1, "forest");
    let card = inject_card_into_hand(&mut rejected, 0, "lightning_axe");
    give_mana(&mut rejected, 0, mana(0, 0, 0, 1, 0, 5));
    let before = pool(&rejected, 0);
    let slot = hand_index_for_card(&rejected, 0, "lightning_axe");
    assert!(
        rejected
            .apply_scenario_command(0, &cast_spell(slot, permanent_target(victim)))
            .is_err(),
        "Lightning Axe cannot be cast without announcing an additional cost"
    );
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&rejected, 0), before);
    let twice = cast_spell_with_cast_cost_groups(
        slot,
        permanent_target(victim),
        vec![hand_option(0, slot), mana_option(1)],
    );
    assert!(
        rejected.apply_scenario_command(0, &twice).is_err(),
        "paying both alternatives once each is rejected"
    );
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
    let self_discard = cast_spell_with_cast_cost_groups(
        slot,
        permanent_target(victim),
        vec![hand_option(0, slot)],
    );
    assert!(
        rejected.apply_scenario_command(0, &self_discard).is_err(),
        "the spell cannot discard itself for its own additional cost"
    );
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
    for target in [permanent_target(land), target_player(1)] {
        let command = cast_spell_with_cast_cost_groups(slot, target, vec![mana_option(1)]);
        assert!(
            rejected.apply_scenario_command(0, &command).is_err(),
            "Lightning Axe targets only a creature"
        );
        assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
        assert_eq!(pool(&rejected, 0), before);
    }
    // Base mana alone cannot pay {5}.
    let mut underfunded = engine(199_012_004);
    let victim = inject_creature_with_stats(&mut underfunded, 1, "grizzly_bears", 6, 6);
    let card = inject_card_into_hand(&mut underfunded, 0, "lightning_axe");
    give_mana(&mut underfunded, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&underfunded, 0, "lightning_axe");
    assert!(
        underfunded
            .apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(
                    slot,
                    permanent_target(victim),
                    vec![mana_option(1)],
                ),
            )
            .is_err()
    );
    assert_eq!(underfunded.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&underfunded, 0), (0, 0, 0, 1, 0, 0));

    // Discipline the discard cost and the damage when the target is stale.
    let mut stale = engine(199_012_005);
    let fodder = inject_card_into_hand(&mut stale, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let survivor = inject_creature_with_stats(&mut stale, 1, "hill_giant", 6, 6);
    inject_card_into_hand(&mut stale, 0, "lightning_axe");
    give_mana(&mut stale, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&stale, 0, "lightning_axe");
    let fodder_slot = hand_index_for_card(&stale, 0, "grizzly_bears");
    stale
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                slot,
                permanent_target(victim),
                vec![hand_option(0, fodder_slot)],
            ),
        )
        .expect("cast Lightning Axe");
    assert_eq!(stale.state.objects[&fodder].zone, Zone::Graveyard);
    move_permanent_to_graveyard(&mut stale, 1, victim);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&survivor].damage, 0);
    assert!(stale.state.stack.is_empty());
}

#[test]
fn q199_additional_cost_morkrut_behemoth_costs_and_body() {
    let mut e = engine(199_013_001);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "morkrut_behemoth");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "morkrut_behemoth");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(slot, vec![], vec![sacrifice_option(&e, 0, fodder)]),
    )
    .expect("sacrifice a creature to cast Morkrut Behemoth");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{4}}{{B}}");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "sacrifice_creature"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(7), Some(6))
    );
    assert!(e.effective_has_keyword(card, Keyword::Menace));

    // Pay {1}{B} branch: {4}{B} plus {1}{B}.
    let mut e = engine(199_013_002);
    let card = inject_card_into_hand(&mut e, 0, "morkrut_behemoth");
    give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 5));
    let slot = hand_index_for_card(&e, 0, "morkrut_behemoth");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(slot, vec![], vec![mana_option(1)]),
    )
    .expect("pay {1}{B} to cast Morkrut Behemoth");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the mana branch pays {{4}}{{B}} plus exactly {{1}}{{B}}"
    );
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "pay_one_black"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(7), Some(6))
    );

    // Rejections: none, both, underfunded black surcharge, opponent creature, artifact.
    let mut rejected = engine(199_013_003);
    let fodder = inject_creature_on_battlefield(&mut rejected, 0, "grizzly_bears");
    let opponent = inject_creature_on_battlefield(&mut rejected, 1, "grizzly_bears");
    let artifact = inject_permanent_on_battlefield(&mut rejected, 0, "short_sword");
    let card = inject_card_into_hand(&mut rejected, 0, "morkrut_behemoth");
    give_mana(&mut rejected, 0, mana(0, 0, 1, 0, 0, 4));
    let before = pool(&rejected, 0);
    let slot = hand_index_for_card(&rejected, 0, "morkrut_behemoth");
    assert!(rejected
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .is_err());
    let twice = cast_spell_with_cast_cost_groups(
        slot,
        vec![],
        vec![sacrifice_option(&rejected, 0, fodder), mana_option(1)],
    );
    assert!(rejected.apply_scenario_command(0, &twice).is_err());
    let bad_opponent = cast_spell_with_cast_cost_groups(
        slot,
        vec![],
        vec![sacrifice_option(&rejected, 0, opponent)],
    );
    assert!(rejected.apply_scenario_command(0, &bad_opponent).is_err());
    let bad_artifact = cast_spell_with_cast_cost_groups(
        slot,
        vec![],
        vec![sacrifice_option(&rejected, 0, artifact)],
    );
    assert!(rejected.apply_scenario_command(0, &bad_artifact).is_err());
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
    assert_eq!(rejected.state.objects[&fodder].zone, Zone::Battlefield);
    assert_eq!(rejected.state.objects[&opponent].zone, Zone::Battlefield);
    assert_eq!(rejected.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(pool(&rejected, 0), before);

    let mut underfunded = engine(199_013_004);
    let card = inject_card_into_hand(&mut underfunded, 0, "morkrut_behemoth");
    give_mana(&mut underfunded, 0, mana(0, 0, 1, 0, 0, 5));
    let slot = hand_index_for_card(&underfunded, 0, "morkrut_behemoth");
    assert!(
        underfunded
            .apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(slot, vec![], vec![mana_option(1)]),
            )
            .is_err(),
        "one black mana cannot pay the {{1}}{{B}} surcharge"
    );
    assert_eq!(underfunded.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&underfunded, 0), (0, 0, 1, 0, 0, 5));
}

#[test]
fn q199_additional_cost_lash_of_the_balrog_destroy_and_costs() {
    let mut e = engine(199_014_001);
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let card = inject_card_into_hand(&mut e, 0, "lash_of_the_balrog");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lash_of_the_balrog");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            permanent_target(victim),
            vec![sacrifice_option(&e, 0, fodder)],
        ),
    )
    .expect("sacrifice a creature to cast Lash of the Balrog");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{B}}");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "sacrifice_creature"
    );
    assert_eq!(
        tricerules_cards::registry::global()
            .get("lash_of_the_balrog")
            .expect("registered Lash of the Balrog")
            .primary_face()
            .mana_cost
            .mana_value(),
        1
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.players[1].graveyard.contains(&victim));

    let mut e = engine(199_014_002);
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    inject_card_into_hand(&mut e, 0, "lash_of_the_balrog");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "lash_of_the_balrog");
    e.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(slot, permanent_target(victim), vec![mana_option(1)]),
    )
    .expect("pay {4} to cast Lash of the Balrog");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "the mana branch pays {{B}} plus exactly {{4}}"
    );
    assert_eq!(
        e.state
            .stack
            .last()
            .expect("spell on stack")
            .cast_cost_receipts[0]
            .option_id
            .as_ref()
            .expect("receipt option")
            .as_str(),
        "pay_four_generic"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[1].graveyard.contains(&victim));

    // Rejections: no option, doubled, underfunded, land/player target.
    let mut rejected = engine(199_014_003);
    let fodder = inject_creature_on_battlefield(&mut rejected, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut rejected, 1, "grizzly_bears", 4, 4);
    let land = inject_permanent_on_battlefield(&mut rejected, 1, "forest");
    let card = inject_card_into_hand(&mut rejected, 0, "lash_of_the_balrog");
    give_mana(&mut rejected, 0, mana(0, 0, 1, 0, 0, 0));
    let before = pool(&rejected, 0);
    let slot = hand_index_for_card(&rejected, 0, "lash_of_the_balrog");
    assert!(rejected
        .apply_scenario_command(0, &cast_spell(slot, permanent_target(victim)))
        .is_err());
    let twice = cast_spell_with_cast_cost_groups(
        slot,
        permanent_target(victim),
        vec![sacrifice_option(&rejected, 0, fodder), mana_option(1)],
    );
    assert!(rejected.apply_scenario_command(0, &twice).is_err());
    for target in [permanent_target(land), target_player(1)] {
        let command = cast_spell_with_cast_cost_groups(
            slot,
            target,
            vec![sacrifice_option(&rejected, 0, fodder)],
        );
        assert!(rejected.apply_scenario_command(0, &command).is_err());
    }
    let own_artifact = inject_permanent_on_battlefield(&mut rejected, 0, "short_sword");
    for invalid_sacrifice in [own_artifact, victim] {
        let command = cast_spell_with_cast_cost_groups(
            slot,
            permanent_target(victim),
            vec![sacrifice_option(&rejected, 0, invalid_sacrifice)],
        );
        assert!(
            rejected.apply_scenario_command(0, &command).is_err(),
            "only a creature you control can be sacrificed"
        );
        assert_eq!(
            rejected.state.objects[&invalid_sacrifice].zone,
            Zone::Battlefield
        );
        assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
        assert_eq!(pool(&rejected, 0), before);
        assert!(rejected.state.stack.is_empty());
    }
    assert_eq!(rejected.state.objects[&card].zone, Zone::Hand);
    assert_eq!(rejected.state.objects[&fodder].zone, Zone::Battlefield);
    assert_eq!(rejected.state.objects[&victim].zone, Zone::Battlefield);
    assert_eq!(
        rejected.state.objects[&own_artifact].zone,
        Zone::Battlefield
    );
    assert_eq!(pool(&rejected, 0), before);

    let mut underfunded = engine(199_014_004);
    let victim = inject_creature_with_stats(&mut underfunded, 1, "grizzly_bears", 4, 4);
    let card = inject_card_into_hand(&mut underfunded, 0, "lash_of_the_balrog");
    give_mana(&mut underfunded, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&underfunded, 0, "lash_of_the_balrog");
    assert!(
        underfunded
            .apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(
                    slot,
                    permanent_target(victim),
                    vec![mana_option(1)],
                ),
            )
            .is_err()
    );
    assert_eq!(underfunded.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&underfunded, 0), (0, 0, 1, 0, 0, 0));

    // A stale sole target fizzles; the paid sacrifice is not refunded.
    let mut stale = engine(199_014_005);
    let fodder = inject_creature_on_battlefield(&mut stale, 0, "grizzly_bears");
    let victim = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let survivor = inject_creature_with_stats(&mut stale, 1, "hill_giant", 6, 6);
    inject_card_into_hand(&mut stale, 0, "lash_of_the_balrog");
    give_mana(&mut stale, 0, mana(0, 0, 1, 0, 0, 0));
    let slot = hand_index_for_card(&stale, 0, "lash_of_the_balrog");
    stale
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                slot,
                permanent_target(victim),
                vec![sacrifice_option(&stale, 0, fodder)],
            ),
        )
        .expect("cast Lash of the Balrog");
    move_permanent_to_graveyard(&mut stale, 1, victim);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&survivor].zone, Zone::Battlefield);
    assert!(stale.state.stack.is_empty());
}

// ============================================================================
// Family 02 additional actual-card scenarios: typecycling riders
// ============================================================================

#[test]
fn q199_typecycling_ice_flan_tap_stun_and_cycling() {
    let mut e = engine(199_022_001);
    let p0 = pid(&e, 0);
    let enemy_artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let own_creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let enemy_land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let card = cast_from_hand(&mut e, 0, "ice_flan", mana(0, 2, 0, 0, 0, 4), vec![]);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{4}}{{U}}{{U}}"
    );
    pass_both_players(&mut e);
    assert_eq!(e.state.pending_triggers.len(), 1);
    for rejected in [own_creature, own_artifact, enemy_land] {
        assert!(
            e.apply_scenario_command(p0, &choose_trigger_target(rejected))
                .is_err(),
            "only an opponent's artifact or creature is legal"
        );
    }
    assert!(
        e.apply_scenario_command(p0, &choose_trigger_target_refs(target_player(1)))
            .is_err(),
        "a player is not an artifact or creature"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(p0, &choose_trigger_target(enemy_artifact))
        .expect("target opponent's artifact");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&enemy_artifact].tapped);
    assert_eq!(
        e.state.objects[&enemy_artifact].counter_count(CounterKind::Stun),
        1
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(4))
    );

    // Already-tapped creature target receives a stun counter and skips its next untap.
    let mut tapped_case = engine(199_022_002);
    let tapped = inject_creature_with_stats(&mut tapped_case, 1, "hill_giant", 3, 3);
    tapped_case.state.objects.get_mut(&tapped).unwrap().tapped = true;
    let _flan = cast_from_hand(
        &mut tapped_case,
        0,
        "ice_flan",
        mana(0, 2, 0, 0, 0, 4),
        vec![],
    );
    pass_both_players(&mut tapped_case);
    tapped_case
        .apply_scenario_command(0, &choose_trigger_target(tapped))
        .expect("target opponent's creature");
    resolve_entire_stack_two_player(&mut tapped_case);
    assert!(tapped_case.state.objects[&tapped].tapped);
    assert_eq!(
        tapped_case.state.objects[&tapped].counter_count(CounterKind::Stun),
        1
    );
    advance_to_next_upkeep(&mut tapped_case);
    assert!(tapped_case.state.objects[&tapped].tapped);
    assert_eq!(
        tapped_case.state.objects[&tapped].counter_count(CounterKind::Stun),
        0
    );

    // Stale target fizzles.
    let mut stale = engine(199_022_003);
    let stale_target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let survivor = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
    let _stale_flan = cast_from_hand(&mut stale, 0, "ice_flan", mana(0, 2, 0, 0, 0, 4), vec![]);
    pass_both_players(&mut stale);
    stale
        .apply_scenario_command(0, &choose_trigger_target(stale_target))
        .expect("target");
    move_permanent_to_graveyard(&mut stale, 1, stale_target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&stale_target].zone, Zone::Graveyard);
    assert_eq!(
        stale.state.objects[&stale_target].counter_count(CounterKind::Stun),
        0
    );
    assert!(!stale.state.objects[&survivor].tapped);
    assert_eq!(
        stale.state.objects[&survivor].counter_count(CounterKind::Stun),
        0
    );
    assert!(stale.state.stack.is_empty());
}

#[test]
fn q199_typecycling_stockman_flying_loot_and_cycling() {
    let mut e = engine(199_023_001);
    let top = seat_on_top(&mut e, 0, &["forest", "mountain"]);
    let opponent_hand_before = e.state.players[1].hand.clone();
    let opponent_library_before = e.state.players[1].library.clone();
    let card = cast_from_hand(
        &mut e,
        0,
        "stockman,_mad_fly-entist",
        mana(0, 1, 0, 0, 0, 4),
        vec![],
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{4}}{{U}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(3), Some(4))
    );
    assert!(e.effective_has_keyword(card, Keyword::Flying));
    assert_eq!(
        e.state.objects[&top[0]].zone,
        Zone::Hand,
        "the entry trigger draws the top card before the discard"
    );
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the mandatory discard is pending");
    assert_eq!(pending.deciding_player, pid(&e, 0));
    assert!(pending.presentation.candidates.contains(&top[0]));
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .is_err(),
        "the discard is mandatory"
    );
    let discarded = top[0];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![discarded]))
        .expect("discard one card");
    assert_eq!(e.state.objects[&discarded].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(e.state.players[1].hand, opponent_hand_before);
    assert_eq!(e.state.players[1].library, opponent_library_before);
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q199_typecycling_troll_of_khazad_dum_cast_body() {
    let mut e = engine(199_024_001);
    let card = cast_from_hand(
        &mut e,
        0,
        "troll_of_khazad-dum",
        mana(0, 0, 1, 0, 0, 5),
        vec![],
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{5}}{{B}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(6), Some(5))
    );
    assert!(!e.effective_has_keyword(card, Keyword::Flying));
}

fn typecycling_cases() -> [(
    &'static str,
    &'static str,
    u32,
    &'static str,
    &'static str,
    &'static str,
); 5] {
    [
        // id, printed subtype, cycling mana, matching basic, matching nonbasic, wrong land
        ("lorien_revealed", "Island", 1, "island", "tundra", "forest"),
        ("ice_flan", "Island", 2, "island", "tundra", "forest"),
        (
            "oliphaunt",
            "Mountain",
            1,
            "mountain",
            "blood_crypt",
            "island",
        ),
        (
            "stockman,_mad_fly-entist",
            "Island",
            2,
            "island",
            "tundra",
            "forest",
        ),
        (
            "troll_of_khazad-dum",
            "Swamp",
            1,
            "swamp",
            "blood_crypt",
            "island",
        ),
    ]
}

#[test]
fn q199_typecycling_shared_costs_subtypes_no_draw_and_discard_observer() {
    for (index, (id, subtype, mana_cost, basic, nonbasic, wrong)) in
        typecycling_cases().into_iter().enumerate()
    {
        let seed = 199_025_000 + index as u64 * 10;
        let mut e = engine(seed);
        let top = seat_on_top(&mut e, 0, &[basic, nonbasic, wrong]);
        let source = inject_card_into_hand(&mut e, 0, id);
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: mana_cost,
                ..Default::default()
            },
        );
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let opponent_hand_before = e.state.players[1].hand.clone();
        let opponent_library_before = e.state.players[1].library.clone();
        e.apply_scenario_command(0, &hand_ability(&e, source, 0))
            .unwrap_or_else(|error| panic!("{id}: activate {subtype}cycling: {error:?}"));
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard, "{id}");
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{id}: exact printed cycling {{mana}}"
        );
        e.apply_scenario_command(0, &pass())
            .expect("controller passes");
        let search = e
            .apply_scenario_command(1, &pass())
            .expect("cycling resolves to its search");
        let choice = find_resolution_choice(&search).expect("private library search");
        assert_eq!(choice.min, 0, "{id}: searching is optional");
        assert_eq!(choice.max, 1, "{id}: one card is chosen");
        assert!(choice.candidate_object_ids.contains(&top[0]), "{id}: basic");
        assert!(
            choice.candidate_object_ids.contains(&top[1]),
            "{id}: nonbasic {nonbasic} has the {subtype} land type"
        );
        assert!(
            !choice.candidate_object_ids.contains(&top[2]),
            "{id}: wrong land is excluded"
        );
        let completed = e
            .apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
            .expect("choose the matching land");
        assert!(
            completed.events.iter().any(|event| matches!(
                &event.ev,
                Some(Ev::CardsRevealed(reveal))
                    if reveal.cards.len() == 1 && reveal.cards[0].object_id == top[0]
            )),
            "{id}: the found card is revealed"
        );
        assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand, "{id}");
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - 1,
            "{id}: only the found card left the library"
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{id}: no card is drawn; discard one and find one is net zero"
        );
        assert_eq!(e.state.players[1].hand, opponent_hand_before, "{id}");
        assert_eq!(e.state.players[1].library, opponent_library_before, "{id}");

        // Decline an available matching land.
        let mut decline = engine(seed + 1);
        let only = seat_on_top(&mut decline, 0, &[basic]);
        let source = inject_card_into_hand(&mut decline, 0, id);
        let decline_hand_before = decline.state.players[0].hand.len();
        give_mana(
            &mut decline,
            0,
            ManaGift {
                c: mana_cost,
                ..Default::default()
            },
        );
        decline
            .apply_scenario_command(0, &hand_ability(&decline, source, 0))
            .expect("activate cycling to decline");
        decline
            .apply_scenario_command(0, &pass())
            .expect("controller passes");
        let search = decline
            .apply_scenario_command(1, &pass())
            .expect("search resolves");
        assert!(find_resolution_choice(&search).is_some(), "{id}");
        decline
            .apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .expect("decline to find a card");
        assert_eq!(decline.state.objects[&only[0]].zone, Zone::Library, "{id}");
        assert_eq!(decline.state.objects[&source].zone, Zone::Graveyard, "{id}");
        assert_eq!(
            decline.state.players[0].hand.len(),
            decline_hand_before - 1,
            "{id}: declining leaves only the discarded source gone and draws nothing"
        );

        // Underfunded and stale-generation hand activations are rejected atomically.
        let mut invalid = engine(seed + 2);
        let source = inject_card_into_hand(&mut invalid, 0, id);
        assert!(
            invalid
                .apply_scenario_command(0, &hand_ability(&invalid, source, 0))
                .is_err(),
            "{id}: underfunded activation rejected"
        );
        assert_eq!(invalid.state.objects[&source].zone, Zone::Hand, "{id}");
        give_mana(
            &mut invalid,
            0,
            ManaGift {
                c: mana_cost,
                ..Default::default()
            },
        );
        let mut stale = hand_ability(&invalid, source, 0);
        let Some(Cmd::ActivateAbility(command)) = stale.cmd.as_mut() else {
            unreachable!()
        };
        command.expected_zone_change_generation = 99;
        assert!(
            invalid.apply_scenario_command(0, &stale).is_err(),
            "{id}: stale hand generation rejected"
        );
        assert_eq!(invalid.state.objects[&source].zone, Zone::Hand, "{id}");
        assert_eq!(
            pool(&invalid, 0),
            (0, 0, 0, 0, 0, mana_cost),
            "{id}: rejected activations spend nothing"
        );

        // Hekma Sentinels observes the typecycling discard as a cycling/discard event once and
        // resolves before the search.
        let mut observer = engine(seed + 3);
        let hekma = inject_creature_with_stats(&mut observer, 0, "hekma_sentinels", 2, 3);
        assert_eq!(
            (
                observer.effective_power(hekma),
                observer.effective_toughness(hekma)
            ),
            (Some(2), Some(3)),
            "{id}: Hekma Sentinels printed 2/3 body"
        );
        let top = seat_on_top(&mut observer, 0, &[basic]);
        let source = inject_card_into_hand(&mut observer, 0, id);
        give_mana(
            &mut observer,
            0,
            ManaGift {
                c: mana_cost,
                ..Default::default()
            },
        );
        observer
            .apply_scenario_command(0, &hand_ability(&observer, source, 0))
            .expect("activate typecycling with Hekma Sentinels");
        assert_eq!(observer.state.objects[&source].zone, Zone::Graveyard);
        assert_eq!(
            observer
                .state
                .stack
                .iter()
                .filter(|item| item.is_triggered)
                .count(),
            1,
            "{id}: one discard trigger per cycled card"
        );
        let _ = pass_both_players_with_batch(&mut observer);
        assert_eq!(
            (
                observer.effective_power(hekma),
                observer.effective_toughness(hekma)
            ),
            (Some(3), Some(4)),
            "{id}: the discard trigger resolves before the search"
        );
        let batch = pass_both_players_with_batch(&mut observer);
        assert!(find_resolution_choice(&batch).is_some(), "{id}");
        observer
            .apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
            .expect("choose the matching land");
        assert_eq!(
            (
                observer.effective_power(hekma),
                observer.effective_toughness(hekma)
            ),
            (Some(3), Some(4)),
            "{id}: only one pump trigger resolved"
        );
        assert!(observer.state.stack.is_empty(), "{id}");
    }
}

// ============================================================================
// Family 03 additional actual-card scenarios: regenerate auras
// ============================================================================

#[test]
fn q199_aura_regenerate_brute_and_blessing_costs_flash_upkeep() {
    // The Brute: +1/+0 and {R}{R}{R} regeneration.
    let mut e = engine(199_032_001);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "the_brute",
        mana(0, 0, 0, 1, 0, 1),
        target_object(bears),
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{1}}{{R}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(3), Some(2)),
        "The Brute gives +1/+0"
    );
    assert!(!e.effective_has_keyword(card, Keyword::Flash));
    give_mana(&mut e, 0, mana(0, 0, 0, 2, 0, 0));
    assert!(
        apply_ability(&mut e, 0, card, 0, vec![]).is_err(),
        "two red mana cannot pay {{R}}{{R}}{{R}}"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 2, 0, 0));
    assert!(e.state.stack.is_empty());
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    apply_ability(&mut e, 0, card, 0, vec![]).expect("pay {R}{R}{R}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bears].regeneration_shields, 1);
    end_active_turn(&mut e, 0);
    assert_eq!(
        e.state.objects[&bears].regeneration_shields, 0,
        "the shield expires at cleanup"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&card].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );

    // Blessing of Leeches: Flash lets it be cast on the opponent's turn; {0} regeneration.
    let mut e = opponent_turn_priority_engine(199_032_002);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let brute = inject_card_into_hand(&mut e, 0, "the_brute");
    inject_card_into_hand(&mut e, 0, "blessing_of_leeches");
    give_mana(&mut e, 0, mana(0, 0, 1, 1, 0, 2));
    let before = pool(&e, 0);
    let brute_slot = hand_index_for_card(&e, 0, "the_brute");
    let error = e
        .apply_scenario_command(0, &cast_spell(brute_slot, target_object(bears)))
        .expect_err("a non-Flash Aura cannot be cast on the opponent's turn");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(pool(&e, 0), before);
    assert_eq!(e.state.objects[&brute].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    let blessing_slot = hand_index_for_card(&e, 0, "blessing_of_leeches");
    e.apply_scenario_command(0, &cast_spell(blessing_slot, target_object(bears)))
        .expect("Flash allows Blessing of Leeches on the opponent's turn");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 1, 0, 0),
        "Blessing paid {{2}}{{B}}, leaving the rejected Brute red mana"
    );
    let aura = battlefield_object_for_card(&e, 0, "blessing_of_leeches");
    assert!(e.effective_has_keyword(aura, Keyword::Flash));
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(2), Some(2))
    );
    let pool_before = pool(&e, 0);
    give_p0_priority(&mut e);
    apply_ability(&mut e, 0, aura, 0, vec![]).expect("the printed {0} activation needs no mana");
    assert_eq!(pool(&e, 0), pool_before, "the {{0}} cost changes no mana");
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bears].regeneration_shields, 1);

    // "At the beginning of your upkeep, you lose 1 life" triggers on the controller's upkeep only.
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    advance_to_next_upkeep(&mut e);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 19,
        "the Aura's controller loses 1 life on their own upkeep"
    );
    assert_eq!(e.state.players[1].life, 20);
    advance_to_next_upkeep(&mut e);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].life, 19,
        "no life is lost on the opponent's upkeep"
    );
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q199_aura_regenerate_dark_privilege_sacrifice_and_stale_attachment() {
    let mut e = engine(199_033_001);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "dark_privilege",
        mana(0, 0, 1, 0, 0, 1),
        target_object(bears),
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{1}}{{B}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bears), e.effective_toughness(bears)),
        (Some(3), Some(3)),
        "Dark Privilege gives +1/+1"
    );
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let stale_fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    for invalid in [opponent, artifact] {
        assert!(
            apply_cost_ability(
                &mut e,
                0,
                card,
                0,
                vec![],
                vec![permanent_cost_selection(0, invalid)],
            )
            .is_err(),
            "only a creature you control can be sacrificed"
        );
    }
    move_permanent_to_graveyard(&mut e, 0, stale_fodder);
    assert!(
        apply_cost_ability(
            &mut e,
            0,
            card,
            0,
            vec![],
            vec![permanent_cost_selection(0, stale_fodder)],
        )
        .is_err(),
        "a departed creature cannot pay the sacrifice cost"
    );
    assert_eq!(e.state.objects[&fodder].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opponent].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&stale_fodder].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());

    apply_cost_ability(
        &mut e,
        0,
        card,
        0,
        vec![],
        vec![permanent_cost_selection(0, fodder)],
    )
    .expect("sacrifice a creature to regenerate the enchanted creature");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bears].regeneration_shields, 1);
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.objects[&bears].regeneration_shields, 0);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&card].attached_to,
        Some(AttachmentRecipient::Object(bears))
    );

    // Sacrificing the enchanted creature itself leaves the Aura behind; the ability resolves
    // with no attached creature and creates no shield.
    let mut self_sac = engine(199_033_002);
    let bears = inject_creature_on_battlefield(&mut self_sac, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut self_sac,
        0,
        "dark_privilege",
        mana(0, 0, 1, 0, 0, 1),
        target_object(bears),
    );
    resolve_entire_stack_two_player(&mut self_sac);
    apply_cost_ability(
        &mut self_sac,
        0,
        card,
        0,
        vec![],
        vec![permanent_cost_selection(0, bears)],
    )
    .expect("the enchanted creature may pay the sacrifice cost");
    assert_eq!(self_sac.state.objects[&bears].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut self_sac);
    assert_eq!(self_sac.state.objects[&card].zone, Zone::Graveyard);
    assert!(self_sac.state.stack.is_empty());
    assert_eq!(self_sac.state.objects[&bears].regeneration_shields, 0);
}

#[test]
fn q199_aura_regenerate_land_stale_target_and_flash_timing() {
    let cases = [
        ("jolraels_favor", mana(0, 0, 0, 0, 1, 1), true),
        ("the_brute", mana(0, 0, 0, 1, 0, 1), false),
        ("blessing_of_leeches", mana(0, 0, 1, 0, 0, 2), true),
        ("dark_privilege", mana(0, 0, 1, 0, 0, 1), false),
        ("keldon_mantle", mana(0, 0, 0, 1, 0, 1), false),
    ];
    for (index, (id, gift, has_flash)) in cases.into_iter().enumerate() {
        let seed = 199_034_000 + index as u64 * 10;
        let mut land_engine = engine(seed);
        let land = inject_permanent_on_battlefield(&mut land_engine, 0, "forest");
        let card = inject_card_into_hand(&mut land_engine, 0, id);
        give_mana(&mut land_engine, 0, gift);
        let before = pool(&land_engine, 0);
        let slot = hand_index_for_card(&land_engine, 0, id);
        let error = land_engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .expect_err("Enchant creature cannot target a land");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(pool(&land_engine, 0), before, "{id}");
        assert_eq!(land_engine.state.objects[&card].zone, Zone::Hand, "{id}");
        assert!(land_engine.state.stack.is_empty(), "{id}");

        let mut stale = engine(seed + 1);
        let bears = inject_creature_on_battlefield(&mut stale, 0, "grizzly_bears");
        inject_card_into_hand(&mut stale, 0, id);
        give_mana(&mut stale, 0, gift);
        let slot = hand_index_for_card(&stale, 0, id);
        stale
            .apply_scenario_command(0, &cast_spell(slot, target_object(bears)))
            .unwrap_or_else(|error| panic!("{id}: cast Aura: {error:?}"));
        move_permanent_to_graveyard(&mut stale, 0, bears);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            count_card_id_in_graveyard(&stale, 0, id),
            1,
            "{id}: the fizzled Aura spell goes to the graveyard"
        );
        assert!(
            stale.state.players[0]
                .battlefield
                .iter()
                .all(|oid| stale.state.objects[oid].card_id != id),
            "{id}: no Aura entered the battlefield"
        );
        assert!(stale.state.stack.is_empty(), "{id}");
        assert!(stale.state.pending_resolution.is_none(), "{id}");

        let mut flash = opponent_turn_priority_engine(seed + 2);
        let bears = inject_creature_on_battlefield(&mut flash, 0, "grizzly_bears");
        let card = inject_card_into_hand(&mut flash, 0, id);
        give_mana(&mut flash, 0, gift);
        let before = pool(&flash, 0);
        let slot = hand_index_for_card(&flash, 0, id);
        let result = flash.apply_scenario_command(0, &cast_spell(slot, target_object(bears)));
        if has_flash {
            result.unwrap_or_else(|error| panic!("{id}: Flash cast rejected: {error:?}"));
            resolve_entire_stack_two_player(&mut flash);
            assert_eq!(flash.state.objects[&card].zone, Zone::Battlefield, "{id}");
        } else {
            let error = result.expect_err("a non-Flash Aura cannot be cast on the opponent's turn");
            assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
            assert_eq!(
                pool(&flash, 0),
                before,
                "{id}: rejected cast spends no mana"
            );
            assert_eq!(flash.state.objects[&card].zone, Zone::Hand, "{id}");
            assert!(flash.state.stack.is_empty(), "{id}");
        }
    }
}

// ============================================================================
// Shared combat and cost rejections
// ============================================================================

#[test]
fn q199_combat_restrictions_menace_and_three_or_more_blockers() {
    // Morkrut Behemoth's Menace requires two or more blockers.
    let mut menace = engine_with_library_card(199_040_001, "morkrut_behemoth");
    let behemoth = move_ready_to_battlefield(&mut menace, 0, "morkrut_behemoth");
    let blocker_a = inject_creature_with_stats(&mut menace, 1, "grizzly_bears", 2, 2);
    let blocker_b = inject_creature_with_stats(&mut menace, 1, "grizzly_bears", 2, 2);
    advance_from_main1_to_declare_attackers(&mut menace);
    menace
        .apply_scenario_command(0, &declare_attackers(vec![behemoth]))
        .expect("declare Morkrut Behemoth");
    pass_to_declare_blockers(&mut menace);
    let command_index = menace.state.command_index;
    assert!(
        menace
            .apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: behemoth,
                    blocker_id: blocker_a,
                }]),
            )
            .is_err(),
        "Menace cannot be blocked by exactly one creature"
    );
    assert_eq!(menace.state.command_index, command_index);
    menace
        .apply_scenario_command(
            1,
            &declare_blockers(vec![
                BlockPair {
                    attacker_id: behemoth,
                    blocker_id: blocker_a,
                },
                BlockPair {
                    attacker_id: behemoth,
                    blocker_id: blocker_b,
                },
            ]),
        )
        .expect("two blockers satisfy Menace");

    // Troll of Khazad-dûm requires three or more blockers.
    let mut troll_engine = engine_with_library_card(199_040_002, "troll_of_khazad-dum");
    let troll = move_ready_to_battlefield(&mut troll_engine, 0, "troll_of_khazad-dum");
    let blockers: Vec<u32> = (0..3)
        .map(|_| inject_creature_with_stats(&mut troll_engine, 1, "grizzly_bears", 2, 2))
        .collect();
    advance_from_main1_to_declare_attackers(&mut troll_engine);
    troll_engine
        .apply_scenario_command(0, &declare_attackers(vec![troll]))
        .expect("declare Troll of Khazad-dûm");
    pass_to_declare_blockers(&mut troll_engine);
    for count in [1usize, 2usize] {
        let command_index = troll_engine.state.command_index;
        assert!(
            troll_engine
                .apply_scenario_command(
                    1,
                    &declare_blockers(
                        blockers[..count]
                            .iter()
                            .map(|blocker| BlockPair {
                                attacker_id: troll,
                                blocker_id: *blocker,
                            })
                            .collect(),
                    ),
                )
                .is_err(),
            "Troll cannot be blocked by {count} creature(s)"
        );
        assert_eq!(troll_engine.state.command_index, command_index);
    }
    troll_engine
        .apply_scenario_command(
            1,
            &declare_blockers(
                blockers
                    .iter()
                    .map(|blocker| BlockPair {
                        attacker_id: troll,
                        blocker_id: *blocker,
                    })
                    .collect(),
            ),
        )
        .expect("three blockers satisfy the Troll restriction");
}

struct UnderfundedCast {
    id: &'static str,
    short: ManaGift,
    selection: Option<u32>,
    target_own_creature: bool,
    target_opponent_creature: bool,
}

#[test]
fn q199_all_cards_reject_underfunded_casts_atomically() {
    let cases = [
        UnderfundedCast {
            id: "bayou_groff",
            short: mana(0, 0, 0, 0, 1, 3),
            selection: Some(1),
            target_own_creature: false,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "lightning_axe",
            short: mana(0, 0, 0, 1, 0, 4),
            selection: Some(1),
            target_own_creature: false,
            target_opponent_creature: true,
        },
        UnderfundedCast {
            id: "morkrut_behemoth",
            short: mana(0, 0, 1, 0, 0, 5),
            selection: Some(1),
            target_own_creature: false,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "lash_of_the_balrog",
            short: mana(0, 0, 1, 0, 0, 3),
            selection: Some(1),
            target_own_creature: false,
            target_opponent_creature: true,
        },
        UnderfundedCast {
            id: "silence_the_echo",
            short: mana(0, 0, 1, 0, 0, 3),
            selection: Some(1),
            target_own_creature: false,
            target_opponent_creature: true,
        },
        UnderfundedCast {
            id: "lorien_revealed",
            short: mana(0, 1, 0, 0, 0, 3),
            selection: None,
            target_own_creature: false,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "ice_flan",
            short: mana(0, 2, 0, 0, 0, 3),
            selection: None,
            target_own_creature: false,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "oliphaunt",
            short: mana(0, 0, 0, 1, 0, 4),
            selection: None,
            target_own_creature: false,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "stockman,_mad_fly-entist",
            short: mana(0, 1, 0, 0, 0, 3),
            selection: None,
            target_own_creature: false,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "troll_of_khazad-dum",
            short: mana(0, 0, 1, 0, 0, 4),
            selection: None,
            target_own_creature: false,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "jolraels_favor",
            short: mana(0, 0, 0, 0, 1, 0),
            selection: None,
            target_own_creature: true,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "the_brute",
            short: mana(0, 0, 0, 0, 0, 1),
            selection: None,
            target_own_creature: true,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "blessing_of_leeches",
            short: mana(0, 0, 1, 0, 0, 1),
            selection: None,
            target_own_creature: true,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "dark_privilege",
            short: mana(0, 0, 0, 0, 0, 1),
            selection: None,
            target_own_creature: true,
            target_opponent_creature: false,
        },
        UnderfundedCast {
            id: "keldon_mantle",
            short: mana(0, 0, 0, 0, 0, 1),
            selection: None,
            target_own_creature: true,
            target_opponent_creature: false,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(199_050_000 + index as u64);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let card = inject_card_into_hand(&mut e, 0, case.id);
        let p0_id = pid(&e, 0);
        give_mana(&mut e, p0_id, case.short);
        let before = pool(&e, 0);
        let slot = hand_index_for_card(&e, 0, case.id);
        let targets = if case.target_own_creature {
            target_object(own)
        } else if case.target_opponent_creature {
            target_object(opponent)
        } else {
            vec![]
        };
        let selections = case
            .selection
            .map(|option| vec![mana_option(option)])
            .unwrap_or_default();
        let result = e.apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(slot, targets, selections),
        );
        assert!(
            result.is_err(),
            "{}: underfunded cast must be rejected",
            case.id
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand, "{}", case.id);
        assert_eq!(
            pool(&e, 0),
            before,
            "{}: rejected cast spends nothing",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(
            e.state.players[0]
                .battlefield
                .iter()
                .all(|oid| e.state.objects[oid].card_id != case.id),
            "{}",
            case.id
        );
        assert_eq!(
            e.state.objects[&own].zone,
            Zone::Battlefield,
            "{}: no cost was paid",
            case.id
        );
        assert_eq!(
            e.state.objects[&opponent].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
    }
}
