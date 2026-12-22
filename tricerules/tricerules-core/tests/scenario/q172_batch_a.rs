//! Actual-card scenarios for the queue-v172 three-family batch.
//!
//! * `q172-01-activated-sacrifice-damage`: Divebomber Griffin, Dive Bomber, Expendable Troops.
//! * `q172-02-rg-etb-return`: Horned Kavu, Sparkcaster, Shivan Wurm.
//! * `q172-03-opponent-or-planeswalker-damage`: Inferno Jet, Burning Fields, Searing Flesh.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/115.1d (targets and resolution choices), 120.3a/c (damage to players and
//! planeswalkers), 508/509 (attacking and blocking roles), 601.2c/603.3d (targets chosen as
//! spells/triggers are placed), 602.2/602.3 (activating abilities and costs), 603.3b
//! (ordering simultaneous triggers), 603.6a (enters triggers), 608.2b (targets rechecked on
//! resolution), 702.9a-b (flying), 702.19 (trample), 702.29a-b (cycling) and 701.21a
//! (sacrificing as a cost).
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::{EngineError, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, BlockPair, ChoiceKind, ChooseTriggerTarget, RuledCommand,
    TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn clear_hands(e: &mut GameEngine) {
    for player in [0usize, 1] {
        let cards: Vec<u32> = e.state.players[player].hand.drain(..).collect();
        for oid in cards {
            e.state.objects.get_mut(&oid).expect("hand card").zone = Zone::Library;
            e.state.players[player].library.push_back(oid);
        }
    }
}

fn game(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut e);
    clear_hands(&mut e);
    e
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, payment);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    card
}

fn put_ready(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    inject_card_into_hand(e, player, card_id);
    move_ready_to_battlefield(e, player, card_id)
}

fn advance_to_main1_for(e: &mut GameEngine, player: i32) {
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
            .expect("pass toward requested main phase");
    }
    panic!("game did not reach player {player}'s next main phase");
}

fn begin_combat_and_declare_attackers(e: &mut GameEngine, attackers: Vec<u32>) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(0, &declare_attackers(attackers))
        .expect("declare attackers");
}

fn choose_permanent(object_id: u32) -> RuledCommand {
    submit_resolution_choice(vec![object_id])
}

#[derive(Clone, Copy)]
enum TriggerTarget {
    Player(i32),
    Permanent(u32),
}

fn choose_trigger_target_cmd(target: TriggerTarget) -> RuledCommand {
    let target = match target {
        TriggerTarget::Player(player_id) => TargetRef {
            object_id: player_id as u32,
            group_index: 0,
            kind: TargetRefKind::Player as i32,
            ..Default::default()
        },
        TriggerTarget::Permanent(object_id) => TargetRef {
            object_id,
            group_index: 0,
            kind: TargetRefKind::Permanent as i32,
            ..Default::default()
        },
    };
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: vec![target],
        })),
    }
}

fn hand_ability(e: &GameEngine, source: u32) -> RuledCommand {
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

fn put_on_top(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let object = inject_library_card(e, player, card_id);
    e.state.players[player]
        .library
        .retain(|candidate| *candidate != object);
    e.state.players[player].library.push_front(object);
    object
}

/// Drive an ETB-resolution program to a parked permanent choice, answering any pending
/// trigger ordering and trigger target prompts through the supplied callbacks.
fn finish_etb_cast(
    e: &mut GameEngine,
    mut choose_order: impl FnMut(&[(u32, bool)]) -> u32,
    mut choose_target: impl FnMut() -> TriggerTarget,
    mut choose_return: impl FnMut(&[u32]) -> u32,
) -> Option<Vec<u32>> {
    let mut seen = None;
    for _ in 0..160 {
        if !e.state.pending_triggers.is_empty() {
            let target = choose_target();
            e.apply_scenario_command(0, &choose_trigger_target_cmd(target))
                .expect("choose pending trigger target");
            continue;
        }
        if let Some(order) = e.state.pending_trigger_order.as_ref() {
            let infos: Vec<(u32, bool)> = order
                .candidates
                .iter()
                .map(|candidate| (candidate.object_id, candidate.ability.program.is_some()))
                .collect();
            let pick = choose_order(&infos);
            e.apply_scenario_command(0, &submit_trigger_order(pick))
                .expect("choose pending trigger order");
            continue;
        }
        if let Some(pending) = e.state.pending_resolution.as_ref() {
            assert_eq!(
                pending.presentation.choice_kind,
                ChoiceKind::PermanentObjects
            );
            assert_eq!(pending.deciding_player, 0);
            let candidates = pending.presentation.candidates.clone();
            let pick = choose_return(&candidates);
            seen = Some(candidates);
            e.apply_scenario_command(0, &choose_permanent(pick))
                .expect("choose returned creature");
            continue;
        }
        if e.state.stack.is_empty() {
            break;
        }
        let player = e.state.priority_player_id();
        semantic::accepted(e, player, &pass());
    }
    assert!(e.state.stack.is_empty(), "stack resolved");
    assert!(e.state.pending_resolution.is_none(), "no parked choice");
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_trigger_order.is_none());
    seen
}

/// Cast Sparkcaster and place both triggered abilities on the stack, returning the printed
/// first-placed order chosen by the controller.
fn cast_sparkcaster_place_triggers(
    e: &mut GameEngine,
    damage_placed_first: bool,
    target: TriggerTarget,
) -> u32 {
    let card = cast_from_hand(e, 0, "sparkcaster", mana(0, 0, 0, 1, 1, 2), vec![]);
    for _ in 0..12 {
        if e.state.pending_trigger_order.is_some() {
            break;
        }
        let player = e.state.priority_player_id();
        semantic::accepted(e, player, &pass());
    }
    let order = e
        .state
        .pending_trigger_order
        .as_ref()
        .expect("two simultaneous ETB triggers require ordering");
    assert_eq!(order.deciding_player, 0);
    assert_eq!(order.candidates.len(), 2);
    let return_id = order
        .candidates
        .iter()
        .find(|candidate| candidate.ability.program.is_some())
        .expect("return trigger program")
        .object_id;
    let damage_id = order
        .candidates
        .iter()
        .find(|candidate| candidate.ability.program.is_none())
        .expect("damage trigger")
        .object_id;
    assert_ne!(return_id, damage_id);
    let first = if damage_placed_first {
        damage_id
    } else {
        return_id
    };
    e.apply_scenario_command(0, &submit_trigger_order(first))
        .expect("choose first trigger to place");
    for _ in 0..20 {
        if !e.state.pending_triggers.is_empty() {
            e.apply_scenario_command(0, &choose_trigger_target_cmd(target))
                .expect("choose damage trigger target");
            continue;
        }
        if let Some(remaining) = e.state.pending_trigger_order.as_ref() {
            let next = remaining.candidates[0].object_id;
            e.apply_scenario_command(0, &submit_trigger_order(next))
                .expect("place remaining trigger");
            continue;
        }
        break;
    }
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_trigger_order.is_none());
    assert_eq!(e.state.stack.len(), 2, "both triggers are on the stack");
    let bottom_is_damage = e.state.stack[0]
        .triggered_ability
        .as_ref()
        .is_some_and(|ability| ability.program.is_none());
    let top_is_return = e.state.stack[1]
        .triggered_ability
        .as_ref()
        .is_some_and(|ability| ability.program.is_some());
    assert_eq!(
        bottom_is_damage, damage_placed_first,
        "the first-placed trigger is the bottom of the stack"
    );
    assert_eq!(
        top_is_return, damage_placed_first,
        "the second-placed trigger is the top of the stack"
    );
    card
}

fn finish_ordered_stack(
    e: &mut GameEngine,
    mut choose_return: impl FnMut(&[u32]) -> u32,
) -> Option<Vec<u32>> {
    let mut seen = None;
    for _ in 0..120 {
        assert!(e.state.pending_triggers.is_empty());
        assert!(e.state.pending_trigger_order.is_none());
        if let Some(pending) = e.state.pending_resolution.as_ref() {
            assert_eq!(
                pending.presentation.choice_kind,
                ChoiceKind::PermanentObjects
            );
            assert_eq!(pending.deciding_player, 0);
            let candidates = pending.presentation.candidates.clone();
            let pick = choose_return(&candidates);
            seen = Some(candidates);
            e.apply_scenario_command(0, &choose_permanent(pick))
                .expect("choose returned creature");
            continue;
        }
        if e.state.stack.is_empty() {
            break;
        }
        let player = e.state.priority_player_id();
        semantic::accepted(e, player, &pass());
    }
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());
    seen
}

// ---------------------------------------------------------------------------
// q172-01-activated-sacrifice-damage
// ---------------------------------------------------------------------------

#[test]
fn q172_canary_simplest_expendable_troops_casts_and_deals_two() {
    let mut e = game(172_010_001);
    let troops = cast_from_hand(
        &mut e,
        0,
        "expendable_troops",
        mana(1, 0, 0, 0, 0, 1),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(e.state.objects[&troops].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(troops), e.effective_toughness(troops)),
        (Some(2), Some(1)),
        "printed 2/1 body"
    );
    assert!(!e.effective_has_keyword(troops, Keyword::Flying));

    advance_to_main1_for(&mut e, 0);
    let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    begin_combat_and_declare_attackers(&mut e, vec![attacker]);
    apply_ability(&mut e, 0, troops, 0, target_object(attacker))
        .expect("activate {T}, Sacrifice Expendable Troops");
    assert_eq!(
        e.state.objects[&troops].zone,
        Zone::Graveyard,
        "sacrificing itself is an activation cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&attacker].zone,
        Zone::Graveyard,
        "two damage kills the 2/2 attacking creature"
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
}

#[test]
fn q172_canary_hardest_divebomber_griffin_casts_and_deals_three() {
    let mut e = game(172_010_002);
    let griffin = cast_from_hand(
        &mut e,
        0,
        "divebomber_griffin",
        mana(2, 0, 0, 0, 0, 3),
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(e.state.objects[&griffin].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(griffin), e.effective_toughness(griffin)),
        (Some(3), Some(2)),
        "printed 3/2 body"
    );
    assert!(e.effective_has_keyword(griffin, Keyword::Flying));

    advance_to_main1_for(&mut e, 0);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 4, 4);
    begin_combat_and_declare_attackers(&mut e, vec![target]);
    apply_ability(&mut e, 0, griffin, 0, target_object(target))
        .expect("activate {T}, Sacrifice Divebomber Griffin");
    assert_eq!(e.state.objects[&griffin].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "a 4/4 survives three damage"
    );
    assert_eq!(
        e.state.objects[&target].damage, 3,
        "the printed damage is exactly three"
    );
}

#[test]
fn q172_activated_sacrifice_damage_cards_match_printed_costs_bodies_and_keywords() {
    let cases = [
        ("divebomber_griffin", mana(2, 0, 0, 0, 0, 3), (3, 2), true),
        ("dive_bomber", mana(1, 0, 0, 0, 0, 3), (2, 2), true),
        ("expendable_troops", mana(1, 0, 0, 0, 0, 1), (2, 1), false),
    ];
    for (index, (id, payment, pt, flying)) in cases.into_iter().enumerate() {
        let mut e = game(172_011_000 + index as u64);
        let card = cast_from_hand(&mut e, 0, id, payment, vec![]);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(pt.0), Some(pt.1)),
            "{id}: printed body"
        );
        assert_eq!(
            e.effective_has_keyword(card, Keyword::Flying),
            flying,
            "{id}: printed Flying"
        );
    }
}

#[test]
fn q172_activated_sacrifice_damage_cards_deal_printed_amounts_to_attackers() {
    for (index, (id, amount)) in [
        ("divebomber_griffin", 3u32),
        ("dive_bomber", 2),
        ("expendable_troops", 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(172_012_000 + index as u64);
        let source = put_ready(&mut e, 0, id);
        let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 4, 4);
        begin_combat_and_declare_attackers(&mut e, vec![attacker]);
        apply_ability(&mut e, 0, source, 0, target_object(attacker))
            .unwrap_or_else(|error| panic!("{id}: activate: {error:?}"));
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{id}: tap and sacrifice are costs"
        );
        assert_eq!(
            e.state.objects[&attacker].zone,
            Zone::Battlefield,
            "{id}: damage resolves after paying costs"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&attacker].zone,
            Zone::Battlefield,
            "{id}: a 4/4 survives"
        );
        assert_eq!(
            e.state.objects[&attacker].damage, amount,
            "{id}: printed damage amount"
        );
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    }
}

#[test]
fn q172_activated_sacrifice_damage_cards_target_an_opposing_blocker() {
    for (index, (id, amount)) in [
        ("divebomber_griffin", 3u32),
        ("dive_bomber", 2),
        ("expendable_troops", 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(172_013_000 + index as u64);
        let source = put_ready(&mut e, 0, id);
        let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
        begin_combat_and_declare_attackers(&mut e, vec![attacker]);
        pass_both_players(&mut e);
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("declare the blocking creature");
        if e.state.priority_player_id() != 0 {
            let other = e.state.priority_player_id();
            e.apply_scenario_command(other, &pass())
                .expect("pass priority to the active player");
        }
        apply_ability(&mut e, 0, source, 0, target_object(blocker))
            .unwrap_or_else(|error| panic!("{id}: activate at opposing blocker: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&blocker].zone,
            Zone::Battlefield,
            "{id}: a 4/4 blocker survives"
        );
        assert_eq!(
            e.state.objects[&blocker].damage, amount,
            "{id}: printed damage to the blocking creature"
        );
        assert_eq!(e.state.objects[&attacker].damage, 0);
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    }
}

#[test]
fn q172_activated_sacrifice_damage_cards_reject_illegal_and_stale_targets() {
    for (index, id) in ["divebomber_griffin", "dive_bomber", "expendable_troops"]
        .into_iter()
        .enumerate()
    {
        // An idle creature, no target, and a player are not legal targets.
        let mut e = game(172_014_000 + index as u64);
        let source = put_ready(&mut e, 0, id);
        let idle = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        for (label, targets) in [
            ("missing target", vec![]),
            ("idle creature", target_object(idle)),
            ("player", target_player(1)),
        ] {
            let error = apply_ability(&mut e, 0, source, 0, targets)
                .expect_err("illegal target selection must be rejected");
            assert!(
                matches!(error, EngineError::Illegal(_)),
                "{id} ({label}): {error:?}"
            );
            assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
            assert!(!e.state.objects[&source].tapped);
            assert!(e.state.stack.is_empty());
        }

        // A tapped source cannot pay the tap cost.
        let mut tapped = game(172_015_000 + index as u64);
        let source = put_ready(&mut tapped, 0, id);
        tapped
            .state
            .objects
            .get_mut(&source)
            .expect("source")
            .tapped = true;
        let attacker = inject_creature_with_stats(&mut tapped, 0, "grizzly_bears", 4, 4);
        begin_combat_and_declare_attackers(&mut tapped, vec![attacker]);
        let error = apply_ability(&mut tapped, 0, source, 0, target_object(attacker))
            .expect_err("a tapped source cannot activate");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(tapped.state.objects[&source].zone, Zone::Battlefield);
        assert!(tapped.state.stack.is_empty());
        assert_eq!(tapped.state.objects[&attacker].damage, 0);

        // A target removed before resolution makes the ability fizzle.
        let mut stale = game(172_016_000 + index as u64);
        let source = put_ready(&mut stale, 0, id);
        let attacker = inject_creature_with_stats(&mut stale, 0, "grizzly_bears", 4, 4);
        let bystander = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 4, 4);
        begin_combat_and_declare_attackers(&mut stale, vec![attacker]);
        apply_ability(&mut stale, 0, source, 0, target_object(attacker))
            .unwrap_or_else(|error| panic!("{id}: stale setup activation: {error:?}"));
        assert_eq!(stale.state.stack.len(), 1);
        move_permanent_to_graveyard(&mut stale, 0, attacker);
        resolve_entire_stack_two_player(&mut stale);
        assert!(stale.state.stack.is_empty());
        assert_eq!(stale.state.objects[&attacker].zone, Zone::Graveyard);
        assert_eq!(stale.state.objects[&bystander].damage, 0);
        assert_eq!(stale.state.objects[&source].zone, Zone::Graveyard);
    }
}

// ---------------------------------------------------------------------------
// q172-02-rg-etb-return
// ---------------------------------------------------------------------------

#[test]
fn q172_canary_simplest_horned_kavu_casts_and_returns_chosen_red_or_green() {
    let mut e = game(172_020_001);
    let green = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let red = inject_creature_on_battlefield(&mut e, 0, "hill_giant");
    let blue = inject_creature_on_battlefield(&mut e, 0, "storm_crow");
    let colorless = inject_creature_on_battlefield(&mut e, 0, "ornithopter");
    let enemy_red = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    let kavu = cast_from_hand(&mut e, 0, "horned_kavu", mana(0, 0, 0, 1, 1, 0), vec![]);
    let candidates = finish_etb_cast(
        &mut e,
        |infos| infos[0].0,
        || unreachable!("Horned Kavu's return trigger does not target"),
        |_| green,
    )
    .expect("return choice");
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    let mut sorted = candidates.clone();
    sorted.sort_unstable();
    let mut expected = vec![kavu, green, red];
    expected.sort_unstable();
    assert_eq!(
        sorted, expected,
        "red or green creatures you control, including Horned Kavu itself"
    );
    for excluded in [blue, colorless, enemy_red] {
        assert!(
            !candidates.contains(&excluded),
            "blue, colorless and opponent-controlled creatures are not candidates"
        );
    }
    assert_eq!(e.state.objects[&green].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&green));
    assert_eq!(e.state.objects[&kavu].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(kavu), e.effective_toughness(kavu)),
        (Some(3), Some(4)),
        "printed 3/4 body"
    );
    for stays in [red, blue, colorless] {
        assert_eq!(e.state.objects[&stays].zone, Zone::Battlefield);
    }
    assert_eq!(e.state.objects[&enemy_red].zone, Zone::Battlefield);
}

#[test]
fn q172_canary_hardest_sparkcaster_orders_both_entry_triggers_and_damages() {
    for (index, damage_placed_first) in [true, false].into_iter().enumerate() {
        let mut e = game(172_020_010 + index as u64);
        let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let sparkcaster =
            cast_sparkcaster_place_triggers(&mut e, damage_placed_first, TriggerTarget::Player(1));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
        let candidates = finish_ordered_stack(&mut e, |candidates| {
            assert!(candidates.contains(&sparkcaster));
            assert!(candidates.contains(&bears));
            if damage_placed_first {
                sparkcaster
            } else {
                bears
            }
        })
        .expect("return choice");
        assert!(candidates.contains(&sparkcaster));
        assert!(candidates.contains(&bears));
        assert_eq!(e.state.players[1].life, 19, "printed 1 damage");
        assert_eq!(e.state.players[0].life, 20, "the controller is not damaged");
        if damage_placed_first {
            assert_eq!(
                e.state.objects[&sparkcaster].zone,
                Zone::Hand,
                "the top return trigger resolves first and can return Sparkcaster itself"
            );
            assert!(e.state.players[0].hand.contains(&sparkcaster));
            assert_eq!(e.state.objects[&bears].zone, Zone::Battlefield);
            assert!(
                e.state.stack.is_empty(),
                "the damage trigger still resolves after its source left"
            );
        } else {
            assert_eq!(
                e.state.objects[&sparkcaster].zone,
                Zone::Battlefield,
                "the bottom return trigger resolves after the damage trigger"
            );
            assert_eq!(e.state.objects[&bears].zone, Zone::Hand);
            assert!(e.state.players[0].hand.contains(&bears));
            assert_eq!(
                (
                    e.effective_power(sparkcaster),
                    e.effective_toughness(sparkcaster)
                ),
                (Some(5), Some(3)),
                "printed 5/3 body"
            );
        }
    }
}

#[test]
fn q172_rg_etb_return_cards_match_printed_costs_bodies_and_keywords() {
    let cases = [
        ("horned_kavu", mana(0, 0, 0, 1, 1, 0), (3, 4), false),
        ("sparkcaster", mana(0, 0, 0, 1, 1, 2), (5, 3), false),
        ("shivan_wurm", mana(0, 0, 0, 1, 1, 3), (7, 7), true),
    ];
    for (index, (id, payment, pt, trample)) in cases.into_iter().enumerate() {
        let mut e = game(172_021_000 + index as u64);
        let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let card = cast_from_hand(&mut e, 0, id, payment, vec![]);
        let _ = finish_etb_cast(
            &mut e,
            |infos| infos[0].0,
            || TriggerTarget::Player(1),
            |_| bears,
        )
        .expect("return choice");
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(pt.0), Some(pt.1)),
            "{id}: printed body"
        );
        assert_eq!(
            e.effective_has_keyword(card, Keyword::Trample),
            trample,
            "{id}: printed Trample"
        );
        assert_eq!(e.state.objects[&bears].zone, Zone::Hand);
        assert_eq!(
            e.state.players[1].life,
            if id == "sparkcaster" { 19 } else { 20 },
            "{id}: only Sparkcaster's second trigger damages the opponent"
        );
    }
}

#[test]
fn q172_rg_etb_return_cards_filter_red_or_green_controlled_creatures() {
    for (index, (id, payment)) in [
        ("horned_kavu", mana(0, 0, 0, 1, 1, 0)),
        ("sparkcaster", mana(0, 0, 0, 1, 1, 2)),
        ("shivan_wurm", mana(0, 0, 0, 1, 1, 3)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(172_022_000 + index as u64);
        let green = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let red = inject_creature_on_battlefield(&mut e, 0, "hill_giant");
        let blue = inject_creature_on_battlefield(&mut e, 0, "storm_crow");
        let colorless = inject_creature_on_battlefield(&mut e, 0, "ornithopter");
        let enemy_red = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
        let card = cast_from_hand(&mut e, 0, id, payment, vec![]);
        let candidates = finish_etb_cast(
            &mut e,
            |infos| infos[0].0,
            || TriggerTarget::Player(1),
            |_| red,
        )
        .expect("return choice");
        let mut sorted = candidates.clone();
        sorted.sort_unstable();
        let mut expected = vec![card, green, red];
        expected.sort_unstable();
        assert_eq!(
            sorted, expected,
            "{id}: only your red or green creatures, including the source"
        );
        for excluded in [blue, colorless, enemy_red] {
            assert!(
                !candidates.contains(&excluded),
                "{id}: excluded candidate {excluded}"
            );
        }
        assert_eq!(e.state.objects[&red].zone, Zone::Hand);
        assert!(e.state.players[0].hand.contains(&red));
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&enemy_red].zone, Zone::Battlefield);
    }

    // Choosing the source itself is legal when it is the only red or green creature you control.
    let mut solo = game(172_023_001);
    let kavu = cast_from_hand(&mut solo, 0, "horned_kavu", mana(0, 0, 0, 1, 1, 0), vec![]);
    let candidates = finish_etb_cast(
        &mut solo,
        |infos| infos[0].0,
        || unreachable!("no target"),
        |candidates| {
            assert_eq!(candidates, &[kavu]);
            kavu
        },
    );
    // A mandatory singleton choice with exactly one legal candidate is auto-selected.
    assert!(candidates.is_none() || candidates == Some(vec![kavu]));
    assert_eq!(solo.state.objects[&kavu].zone, Zone::Hand);
    assert!(solo.state.players[0].hand.contains(&kavu));
}

#[test]
fn q172_rg_etb_return_resolves_without_targeting_after_source_leaves() {
    for (index, (id, payment)) in [
        ("horned_kavu", mana(0, 0, 0, 1, 1, 0)),
        ("sparkcaster", mana(0, 0, 0, 1, 1, 2)),
        ("shivan_wurm", mana(0, 0, 0, 1, 1, 3)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(172_024_000 + index as u64);
        let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let card = cast_from_hand(&mut e, 0, id, payment, vec![]);
        for _ in 0..16 {
            if e.state.objects[&card].zone == Zone::Battlefield
                && (!e.state.stack.is_empty() || e.state.pending_trigger_order.is_some())
            {
                break;
            }
            let player = e.state.priority_player_id();
            semantic::accepted(&mut e, player, &pass());
        }
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield, "{id}");
        assert!(
            e.state.pending_triggers.is_empty(),
            "{id}: the return ability does not target"
        );
        assert!(
            !e.state.stack.is_empty() || e.state.pending_trigger_order.is_some(),
            "{id}: entry triggers are pending or on the stack"
        );
        move_permanent_to_graveyard(&mut e, 0, card);
        let candidates = finish_etb_cast(
            &mut e,
            |infos| infos[0].0,
            || TriggerTarget::Player(1),
            |candidates| {
                assert_eq!(
                    candidates,
                    &[bears],
                    "{id}: only the surviving bear remains"
                );
                bears
            },
        );
        // Only one legal candidate remains, so the mandatory singleton choice may be auto-selected.
        assert!(candidates.is_none() || candidates == Some(vec![bears]));
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&bears].zone, Zone::Hand);
        assert!(e.state.players[0].hand.contains(&bears));
        assert_eq!(
            e.state.players[1].life,
            if id == "sparkcaster" { 19 } else { 20 },
            "{id}: the independent damage trigger still resolves"
        );
    }
}

#[test]
fn q172_sparkcaster_damage_trigger_targets_player_or_planeswalker_and_rejects_creatures() {
    // Opposing planeswalker.
    let mut opposing = game(172_025_001);
    let bears = inject_creature_on_battlefield(&mut opposing, 0, "grizzly_bears");
    let walker = inject_permanent_on_battlefield(&mut opposing, 1, "jace_beleren");
    opposing
        .state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(CounterKind::Loyalty, 6);
    cast_sparkcaster_place_triggers(&mut opposing, true, TriggerTarget::Permanent(walker));
    finish_ordered_stack(&mut opposing, |_| bears).expect("return choice");
    assert_eq!(
        opposing.state.objects[&walker].counter_count(CounterKind::Loyalty),
        5,
        "one damage removes one loyalty counter"
    );
    assert_eq!(opposing.state.players[1].life, 20);
    assert_eq!(opposing.state.players[0].life, 20);

    // A controlled planeswalker is also a legal target.
    let mut own_walker = game(172_025_002);
    let bears = inject_creature_on_battlefield(&mut own_walker, 0, "grizzly_bears");
    let walker = inject_permanent_on_battlefield(&mut own_walker, 0, "jace_beleren");
    own_walker
        .state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(CounterKind::Loyalty, 6);
    cast_sparkcaster_place_triggers(&mut own_walker, false, TriggerTarget::Permanent(walker));
    finish_ordered_stack(&mut own_walker, |_| bears).expect("return choice");
    assert_eq!(
        own_walker.state.objects[&walker].counter_count(CounterKind::Loyalty),
        5,
        "the planeswalker branch includes planeswalkers you control"
    );
    assert_eq!(own_walker.state.players[0].life, 20);
    assert_eq!(own_walker.state.players[1].life, 20);

    // The printed "target player" includes the controller.
    let mut self_player = game(172_025_003);
    let bears = inject_creature_on_battlefield(&mut self_player, 0, "grizzly_bears");
    cast_sparkcaster_place_triggers(&mut self_player, true, TriggerTarget::Player(0));
    finish_ordered_stack(&mut self_player, |_| bears).expect("return choice");
    assert_eq!(self_player.state.players[0].life, 19);
    assert_eq!(self_player.state.players[1].life, 20);

    // A creature is not a legal target; the rejected target preserves the pending trigger.
    let mut reject = game(172_025_004);
    let bears = inject_creature_on_battlefield(&mut reject, 0, "grizzly_bears");
    let enemy_bear = inject_creature_on_battlefield(&mut reject, 1, "grizzly_bears");
    let card = cast_from_hand(
        &mut reject,
        0,
        "sparkcaster",
        mana(0, 0, 0, 1, 1, 2),
        vec![],
    );
    for _ in 0..12 {
        if reject.state.pending_trigger_order.is_some() {
            break;
        }
        let player = reject.state.priority_player_id();
        semantic::accepted(&mut reject, player, &pass());
    }
    let order = reject
        .state
        .pending_trigger_order
        .as_ref()
        .expect("two triggers await order");
    let damage_id = order
        .candidates
        .iter()
        .find(|candidate| candidate.ability.program.is_none())
        .expect("damage trigger")
        .object_id;
    reject
        .apply_scenario_command(0, &submit_trigger_order(damage_id))
        .expect("place damage trigger first");
    assert_eq!(reject.state.pending_triggers.len(), 1);
    let error = reject
        .apply_scenario_command(
            0,
            &choose_trigger_target_cmd(TriggerTarget::Permanent(enemy_bear)),
        )
        .expect_err("creature is not a player or planeswalker target");
    assert!(matches!(error, EngineError::Illegal(_)), "{error:?}");
    assert_eq!(
        reject.state.pending_triggers.len(),
        1,
        "a rejected target leaves the pending trigger queued"
    );
    reject
        .apply_scenario_command(0, &choose_trigger_target_cmd(TriggerTarget::Player(1)))
        .expect("target the opponent");
    for _ in 0..10 {
        if let Some(remaining) = reject.state.pending_trigger_order.as_ref() {
            let next = remaining.candidates[0].object_id;
            reject
                .apply_scenario_command(0, &submit_trigger_order(next))
                .expect("place remaining trigger");
            continue;
        }
        break;
    }
    assert_eq!(reject.state.stack.len(), 2);
    finish_ordered_stack(&mut reject, |candidates| {
        assert!(candidates.contains(&card));
        assert!(candidates.contains(&bears));
        bears
    })
    .expect("return choice");
    assert_eq!(reject.state.players[1].life, 19);
    assert_eq!(reject.state.objects[&enemy_bear].zone, Zone::Battlefield);
}

#[test]
fn q172_sparkcaster_damage_trigger_fizzles_on_stale_planeswalker_target() {
    let mut e = game(172_025_005);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let walker = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&walker)
        .expect("planeswalker")
        .set_counter(CounterKind::Loyalty, 6);
    let sparkcaster =
        cast_sparkcaster_place_triggers(&mut e, true, TriggerTarget::Permanent(walker));
    move_permanent_to_graveyard(&mut e, 1, walker);
    finish_ordered_stack(&mut e, |candidates| {
        assert!(candidates.contains(&sparkcaster));
        assert!(candidates.contains(&bears));
        bears
    })
    .expect("return choice");
    assert_eq!(e.state.players[0].life, 20, "the caster is not damaged");
    assert_eq!(e.state.players[1].life, 20, "the stale target fizzles");
    assert_eq!(e.state.objects[&walker].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&sparkcaster].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bears].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
}

// ---------------------------------------------------------------------------
// q172-03-opponent-or-planeswalker-damage
// ---------------------------------------------------------------------------

#[test]
fn q172_canary_simplest_burning_fields_casts_and_damages_opponent() {
    let mut e = game(172_030_001);
    let spell = cast_from_hand(
        &mut e,
        0,
        "burning_fields",
        mana(0, 0, 0, 1, 0, 4),
        target_player(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(e.state.players[1].life, 15, "printed 5 damage");
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q172_canary_hardest_inferno_jet_deals_six_and_cycles() {
    let mut e = game(172_030_002);
    let spell = cast_from_hand(
        &mut e,
        0,
        "inferno_jet",
        mana(0, 0, 0, 1, 0, 5),
        target_player(1),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cast cost");
    assert_eq!(e.state.players[1].life, 14, "printed 6 damage");
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    let cycler = inject_card_into_hand(&mut e, 0, "inferno_jet");
    let drawn = put_on_top(&mut e, 0, "grizzly_bears");
    let hand_before = e.state.players[0].hand.len();
    let opponent_hand = e.state.players[1].hand.clone();
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability(&e, cycler))
        .expect("activate Cycling {2} from hand");
    assert_eq!(e.state.objects[&cycler].zone, Zone::Graveyard);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact Cycling {{2}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&drawn].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[1].hand, opponent_hand);
}

#[test]
fn q172_opponent_or_planeswalker_damage_cards_match_printed_costs_and_amounts() {
    for (index, (id, payment, amount)) in [
        ("burning_fields", mana(0, 0, 0, 1, 0, 4), 5u32),
        ("inferno_jet", mana(0, 0, 0, 1, 0, 5), 6),
        ("searing_flesh", mana(0, 0, 0, 1, 0, 6), 7),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(172_031_000 + index as u64);
        let spell = cast_from_hand(&mut e, 0, id, payment, target_player(1));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{id}: exact printed cost");
        assert_eq!(
            e.state.players[1].life,
            20 - amount as i32,
            "{id}: printed damage to the opponent"
        );
        assert_eq!(e.state.players[0].life, 20, "{id}: caster unaffected");
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
    }
}

#[test]
fn q172_opponent_or_planeswalker_damage_cards_scope_planeswalkers_and_reject_self_or_creatures() {
    for (index, (id, payment, amount)) in [
        ("burning_fields", mana(0, 0, 0, 1, 0, 4), 5u32),
        ("inferno_jet", mana(0, 0, 0, 1, 0, 5), 6),
        ("searing_flesh", mana(0, 0, 0, 1, 0, 6), 7),
    ]
    .into_iter()
    .enumerate()
    {
        // Any planeswalker, including one an opponent controls.
        let mut e = game(172_032_000 + index as u64);
        let walker = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
        e.state
            .objects
            .get_mut(&walker)
            .expect("planeswalker")
            .set_counter(CounterKind::Loyalty, 12);
        let spell = cast_from_hand(&mut e, 0, id, payment, target_object(walker));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{id}");
        assert_eq!(
            e.state.objects[&walker].counter_count(CounterKind::Loyalty),
            12 - amount,
            "{id}: printed damage removes loyalty counters"
        );
        assert_eq!(e.state.players[1].life, 20, "{id}: player not damaged");
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

        // A controlled planeswalker is also legal.
        let mut own = game(172_033_000 + index as u64);
        let walker = inject_permanent_on_battlefield(&mut own, 0, "jace_beleren");
        own.state
            .objects
            .get_mut(&walker)
            .expect("planeswalker")
            .set_counter(CounterKind::Loyalty, 12);
        let spell = cast_from_hand(&mut own, 0, id, payment, target_object(walker));
        resolve_entire_stack_two_player(&mut own);
        assert_eq!(
            own.state.objects[&walker].counter_count(CounterKind::Loyalty),
            12 - amount,
            "{id}: own planeswalker is a legal target"
        );
        assert_eq!(own.state.players[0].life, 20);
        assert_eq!(own.state.players[1].life, 20);
        assert_eq!(own.state.objects[&spell].zone, Zone::Graveyard);

        // The controller is not an opponent and cannot be targeted.
        let mut self_target = game(172_034_000 + index as u64);
        let spell = inject_card_into_hand(&mut self_target, 0, id);
        give_mana(&mut self_target, 0, payment);
        let before = pool(&self_target);
        let slot = hand_index_for_card(&self_target, 0, id);
        let error = self_target
            .apply_scenario_command(0, &cast_spell(slot, target_player(0)))
            .expect_err("the controller is not an opponent");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(pool(&self_target), before);
        assert_eq!(self_target.state.objects[&spell].zone, Zone::Hand);
        assert!(self_target.state.stack.is_empty());

        // A creature is not an opponent or planeswalker.
        let mut creature_target = game(172_035_000 + index as u64);
        let bear = inject_creature_with_stats(&mut creature_target, 1, "grizzly_bears", 2, 2);
        let spell = inject_card_into_hand(&mut creature_target, 0, id);
        give_mana(&mut creature_target, 0, payment);
        let before = pool(&creature_target);
        let slot = hand_index_for_card(&creature_target, 0, id);
        let error = creature_target
            .apply_scenario_command(0, &cast_spell(slot, target_object(bear)))
            .expect_err("a creature is not an opponent or planeswalker");
        assert!(matches!(error, EngineError::Illegal(_)), "{id}: {error:?}");
        assert_eq!(pool(&creature_target), before);
        assert_eq!(creature_target.state.objects[&spell].zone, Zone::Hand);
        assert!(creature_target.state.stack.is_empty());
    }
}

#[test]
fn q172_opponent_or_planeswalker_damage_cards_fizzle_on_stale_planeswalker_targets() {
    for (index, (id, name, payment)) in [
        ("burning_fields", "Burning Fields", mana(0, 0, 0, 1, 0, 4)),
        ("inferno_jet", "Inferno Jet", mana(0, 0, 0, 1, 0, 5)),
        ("searing_flesh", "Searing Flesh", mana(0, 0, 0, 1, 0, 6)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = game(172_036_000 + index as u64);
        let walker = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
        e.state
            .objects
            .get_mut(&walker)
            .expect("planeswalker")
            .set_counter(CounterKind::Loyalty, 12);
        let spell = inject_card_into_hand(&mut e, 0, id);
        give_mana(&mut e, 0, payment);
        let slot = hand_index_for_card(&e, 0, id);
        e.apply_scenario_command(0, &cast_spell(slot, target_object(walker)))
            .expect("cast at the planeswalker");
        move_permanent_to_graveyard(&mut e, 1, walker);
        let batch = pass_both_players_with_batch(&mut e);
        assert!(
            batch.events.iter().any(|event| matches!(
                &event.ev,
                Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(log))
                    if log.text.contains(name) && log.text.contains("fizzles")
            )),
            "{id}: the stale-target spell fizzles"
        );
        assert_eq!(e.state.players[0].life, 20, "{id}");
        assert_eq!(e.state.players[1].life, 20, "{id}");
        assert_eq!(e.state.objects[&walker].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
        assert!(e.state.stack.is_empty());
    }
}
