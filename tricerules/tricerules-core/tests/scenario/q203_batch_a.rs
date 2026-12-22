//! Actual-card scenarios for the queue-v203 three-family batch.
//!
//! * `q203-01-color-anthem-paragons`: Paragon of New Dawns; Paragon of Gathering Mists;
//!   Paragon of Open Graves; Paragon of Fierce Defiance; Paragon of Eternal Wilds.
//! * `q203-02-attack-trigger-pump-riders`: Eel-Hounds; Burrenton Shield-Bearers;
//!   Seedpod Squire; Marshal of the Lost; Haunted Hellride.
//! * `q203-03-sacrifice-seals`: Seal of Doom; Seal of Cleansing; Seal of Primordium;
//!   Seal of Removal.
//!
//! Expectations are printed Oracle values or Comprehensive Rules consequences, never values
//! read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{registry, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::cost_selection::Selection;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    BlockPair, ChooseTriggerTarget, CostObjectRef, CostObjectRefs, CostSelection, RuledCommand,
    TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pid(player: usize) -> i32 {
    player as i32
}

fn pool_of(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn clear_pool(e: &mut GameEngine, player: usize) {
    e.state.players[player].mana_pool = Default::default();
}

fn fresh_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("island", &[])]);
    let mut e =
        GameEngine::new(registry::global(), seed, &[0, 1], 20, decks, true).expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn fresh_engine_with(seed: u64, specials: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", specials),
        deck_with("island", &[]),
    ]);
    let mut e =
        GameEngine::new(registry::global(), seed, &[0, 1], 20, decks, true).expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn cast_from_hand_with_targets(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(pid(player), &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    assert_eq!(
        pool_of(e, player),
        (0, 0, 0, 0, 0, 0),
        "{card_id}: exact printed mana cost is spent"
    );
    card
}

fn cast_permanent(e: &mut GameEngine, card_id: &str, payment: ManaGift) -> u32 {
    let object = cast_from_hand_with_targets(e, 0, card_id, payment, vec![]);
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&object].zone,
        Zone::Battlefield,
        "{card_id}: resolves onto the battlefield"
    );
    object
}

fn underfunded(payment: &ManaGift) -> ManaGift {
    let mut m = *payment;
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else if m.c > 0 {
        m.c -= 1;
    } else {
        panic!("underfunded requires a nonzero printed mana cost");
    }
    m
}

fn assert_cast_rejected(
    e: &mut GameEngine,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, pid(0), payment);
    let slot = hand_index_for_card(e, 0, card_id);
    let before = pool_of(e, 0);
    assert!(
        e.apply_scenario_command(pid(0), &cast_spell(slot, targets))
            .is_err(),
        "{card_id}: the illegal cast must be rejected"
    );
    assert_eq!(pool_of(e, 0), before, "{card_id}: no mana is spent");
    assert!(
        e.state.stack.is_empty(),
        "{card_id}: nothing reaches the stack"
    );
    assert!(
        e.state.players[0].hand.contains(&card),
        "{card_id}: card stays in hand"
    );
}

fn reach_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(pid(0), &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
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
        e.apply_scenario_command(priority, &pass())
            .expect("advance to the next turn's upkeep");
    }
    panic!("turn advancement stalled before the next upkeep");
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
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

fn move_to_graveyard(e: &mut GameEngine, owner: usize, object: u32) {
    e.state.players[owner]
        .battlefield
        .retain(|oid| *oid != object);
    e.state.players[owner].graveyard.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

fn move_to_hand(e: &mut GameEngine, owner: usize, object: u32) {
    e.state.players[owner]
        .battlefield
        .retain(|oid| *oid != object);
    e.state.players[owner].hand.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Hand;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

fn change_control(e: &mut GameEngine, object: u32, new_controller: i32) {
    for player in &mut e.state.players {
        player.battlefield.retain(|oid| *oid != object);
    }
    let new_index = e.state.player_idx(new_controller).expect("new controller");
    e.state.players[new_index].battlefield.push(object);
    let target = e.state.objects.get_mut(&object).expect("object");
    target.controller = new_controller;
    target.base_controller = new_controller;
    e.initial_response_batch();
}

fn generation(e: &GameEngine, object_id: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

fn crew_selection(e: &GameEngine, objects: &[u32]) -> CostSelection {
    CostSelection {
        cost_index: 0,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: objects
                .iter()
                .map(|object_id| CostObjectRef {
                    object_id: *object_id,
                    zone_change_generation: generation(e, *object_id),
                })
                .collect(),
        })),
    }
}

fn activate_crew(e: &GameEngine, source: u32, objects: &[u32]) -> RuledCommand {
    let mut command =
        activate_ability_with_costs(source, 0, vec![], vec![crew_selection(e, objects)]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation(e, source);
    command
}

// ============================================================================
// Family 01: color anthem paragons
// ============================================================================

#[derive(Clone, Copy)]
struct ParagonCase {
    id: &'static str,
    payment: ManaGift,
    activation: ManaGift,
    keyword: Keyword,
    buddy: &'static str,
    other: &'static str,
}

fn paragon_cases() -> [ParagonCase; 5] {
    [
        ParagonCase {
            id: "paragon_of_new_dawns",
            payment: mana(1, 0, 0, 0, 0, 3),
            activation: mana(1, 0, 0, 0, 0, 0),
            keyword: Keyword::Vigilance,
            buddy: "savannah_lions",
            other: "grizzly_bears",
        },
        ParagonCase {
            id: "paragon_of_gathering_mists",
            payment: mana(0, 1, 0, 0, 0, 3),
            activation: mana(0, 1, 0, 0, 0, 0),
            keyword: Keyword::Flying,
            buddy: "coral_merfolk",
            other: "grizzly_bears",
        },
        ParagonCase {
            id: "paragon_of_open_graves",
            payment: mana(0, 0, 1, 0, 0, 3),
            activation: mana(0, 0, 1, 0, 0, 2),
            keyword: Keyword::Deathtouch,
            buddy: "walking_corpse",
            other: "grizzly_bears",
        },
        ParagonCase {
            id: "paragon_of_fierce_defiance",
            payment: mana(0, 0, 0, 1, 0, 3),
            activation: mana(0, 0, 0, 1, 0, 0),
            keyword: Keyword::Haste,
            buddy: "canyon_wildcat",
            other: "grizzly_bears",
        },
        ParagonCase {
            id: "paragon_of_eternal_wilds",
            payment: mana(0, 0, 0, 0, 1, 3),
            activation: mana(0, 0, 0, 0, 1, 0),
            keyword: Keyword::Trample,
            buddy: "grizzly_bears",
            other: "coral_merfolk",
        },
    ]
}

#[test]
fn q203_canary_paragons_simplest_paragon_of_new_dawns_anthems_and_grants_vigilance() {
    let mut e = fresh_engine_with(203_010_001, &["paragon_of_new_dawns"]);
    let source = move_ready_to_battlefield(&mut e, 0, "paragon_of_new_dawns");
    let buddy = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
    let other = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "the source excludes itself from its own anthem"
    );
    assert_eq!(
        (e.effective_power(buddy), e.effective_toughness(buddy)),
        (Some(3), Some(3)),
        "another white creature you control gets +1/+1"
    );
    assert_eq!(
        (e.effective_power(other), e.effective_toughness(other)),
        (Some(2), Some(2)),
        "a nonwhite creature is unaffected"
    );

    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    apply_ability(&mut e, 0, source, 0, target_object(buddy)).expect("grant vigilance");
    assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{W}} cost");
    assert!(
        e.state.objects[&source].tapped,
        "the {{T}} cost taps the source"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(buddy, Keyword::Vigilance));
    assert!(!e.effective_has_keyword(source, Keyword::Vigilance));
    assert!(!e.effective_has_keyword(other, Keyword::Vigilance));

    end_active_turn(&mut e, pid(0));
    assert!(
        !e.effective_has_keyword(buddy, Keyword::Vigilance),
        "the keyword grant expires at cleanup"
    );
}

#[test]
fn q203_canary_paragons_hardest_paragon_of_gathering_mists_grants_flying_after_block() {
    let mut e = fresh_engine_with(203_010_002, &["paragon_of_gathering_mists"]);
    let source = move_ready_to_battlefield(&mut e, 0, "paragon_of_gathering_mists");
    let attacker = inject_creature_with_stats(&mut e, 0, "coral_merfolk", 2, 2);
    let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    assert_eq!(
        (e.effective_power(attacker), e.effective_toughness(attacker)),
        (Some(3), Some(3)),
        "the blue attacker receives the printed +1/+1 anthem"
    );

    reach_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("a ground creature blocks before flying is granted");
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&attacker],
        vec![blocker]
    );

    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 0));
    apply_ability(&mut e, 0, source, 0, target_object(attacker))
        .expect("grant flying after the block is recorded");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(attacker, Keyword::Flying));
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&attacker],
        vec![blocker],
        "pinned 2014-07-18 ruling: gaining flying after being blocked does not undo the block"
    );
}

#[test]
fn q203_paragons_each_card_casts_exactly_and_anthems_only_other_matching_controlled_creatures() {
    for (index, case) in paragon_cases().iter().enumerate() {
        let mut e = fresh_engine(203_011_000 + index as u64);
        let source = cast_permanent(&mut e, case.id, case.payment);
        let buddy = inject_creature_with_stats(&mut e, 0, case.buddy, 2, 2);
        let other = inject_creature_with_stats(&mut e, 0, case.other, 2, 2);
        let opponent = inject_creature_with_stats(&mut e, 1, case.buddy, 2, 2);

        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(2), Some(2)),
            "{}: printed 2/2 and source self-exclusion",
            case.id
        );
        assert_eq!(
            (e.effective_power(buddy), e.effective_toughness(buddy)),
            (Some(3), Some(3)),
            "{}: matching controlled creature gets +1/+1",
            case.id
        );
        assert_eq!(
            (e.effective_power(other), e.effective_toughness(other)),
            (Some(2), Some(2)),
            "{}: off-color controlled creature is unaffected",
            case.id
        );
        assert_eq!(
            (e.effective_power(opponent), e.effective_toughness(opponent)),
            (Some(2), Some(2)),
            "{}: opponent's matching creature is unaffected",
            case.id
        );

        assert_cast_rejected(&mut e, case.id, underfunded(&case.payment), vec![]);
    }
}

#[test]
fn q203_paragons_activated_abilities_require_another_matching_controlled_target_and_expire() {
    for (index, case) in paragon_cases().iter().enumerate() {
        let mut e = fresh_engine_with(203_012_000 + index as u64, &[case.id]);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        let buddy = inject_creature_with_stats(&mut e, 0, case.buddy, 2, 2);
        let other = inject_creature_with_stats(&mut e, 0, case.other, 2, 2);
        let opponent = inject_creature_with_stats(&mut e, 1, case.buddy, 2, 2);

        // Underfunded activation is rejected without tapping or spending.
        give_mana(&mut e, 0, underfunded(&case.activation));
        let underfunded_before = pool_of(&e, 0);
        assert!(
            apply_ability(&mut e, 0, source, 0, target_object(buddy)).is_err(),
            "{}: underfunded activation rejected",
            case.id
        );
        assert_eq!(pool_of(&e, 0), underfunded_before, "{}", case.id);
        assert!(!e.state.objects[&source].tapped, "{}", case.id);
        clear_pool(&mut e, 0);

        // A tapped source cannot pay the tap cost again.
        e.state.objects.get_mut(&source).unwrap().tapped = true;
        give_mana(&mut e, 0, case.activation);
        let tapped_before = pool_of(&e, 0);
        assert!(
            apply_ability(&mut e, 0, source, 0, target_object(buddy)).is_err(),
            "{}: tapped source cannot activate",
            case.id
        );
        assert_eq!(pool_of(&e, 0), tapped_before, "{}", case.id);
        e.state.objects.get_mut(&source).unwrap().tapped = false;
        clear_pool(&mut e, 0);

        // No target, the source itself, an off-color creature, and an opponent's creature
        // are all illegal targets.
        give_mana(&mut e, 0, case.activation);
        let legal_pool = pool_of(&e, 0);
        assert!(
            apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
            "{}: target required",
            case.id
        );
        assert!(
            apply_ability(&mut e, 0, source, 0, target_object(source)).is_err(),
            "{}: another excludes the source",
            case.id
        );
        assert!(
            apply_ability(&mut e, 0, source, 0, target_object(other)).is_err(),
            "{}: off-color target rejected",
            case.id
        );
        assert!(
            apply_ability(&mut e, 0, source, 0, target_object(opponent)).is_err(),
            "{}: opponent's creature rejected",
            case.id
        );
        assert_eq!(
            pool_of(&e, 0),
            legal_pool,
            "{}: failed activations spend nothing",
            case.id
        );
        assert!(!e.state.objects[&source].tapped, "{}", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);

        apply_ability(&mut e, 0, source, 0, target_object(buddy))
            .unwrap_or_else(|error| panic!("{}: legal activation: {error:?}", case.id));
        assert_eq!(
            pool_of(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact cost",
            case.id
        );
        assert!(e.state.objects[&source].tapped, "{}", case.id);
        resolve_entire_stack_two_player(&mut e);
        assert!(
            e.effective_has_keyword(buddy, case.keyword),
            "{}: target gains printed keyword",
            case.id
        );
        assert!(
            !e.effective_has_keyword(source, case.keyword),
            "{}: source does not gain its own grant",
            case.id
        );
        assert!(
            !e.effective_has_keyword(other, case.keyword),
            "{}: non-target does not gain keyword",
            case.id
        );
        assert!(
            !e.effective_has_keyword(opponent, case.keyword),
            "{}: opponent target is unaffected",
            case.id
        );

        end_active_turn(&mut e, pid(0));
        assert!(
            !e.effective_has_keyword(buddy, case.keyword),
            "{}: grant expires at cleanup",
            case.id
        );
    }
}

#[test]
fn q203_paragons_anthems_stack_and_stop_when_source_leaves() {
    let mut e = fresh_engine_with(203_013_001, &["paragon_of_new_dawns"]);
    let first = cast_permanent(&mut e, "paragon_of_new_dawns", mana(1, 0, 0, 0, 0, 3));
    let second = move_ready_to_battlefield(&mut e, 0, "paragon_of_new_dawns");
    let buddy = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);

    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(3), Some(3)),
        "two other-White anthems stack on the first Paragon"
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(3), Some(3)),
        "the second Paragon receives the first's anthem"
    );
    assert_eq!(
        (e.effective_power(buddy), e.effective_toughness(buddy)),
        (Some(4), Some(4)),
        "two anthems stack on another white creature"
    );

    // A later entrant sees the static anthems immediately.
    let late = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(4), Some(4))
    );

    move_to_graveyard(&mut e, 0, first);
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(2), Some(2)),
        "the surviving Paragon loses the departed source's anthem"
    );
    assert_eq!(
        (e.effective_power(buddy), e.effective_toughness(buddy)),
        (Some(3), Some(3)),
        "one anthem remains"
    );
}

#[test]
fn q203_paragons_activated_abilities_recheck_stale_and_foreign_targets_at_resolution() {
    for (index, case) in paragon_cases().iter().enumerate() {
        // A target removed before resolution makes the whole ability fizzle.
        let mut stale = fresh_engine_with(203_014_000 + index as u64 * 2, &[case.id]);
        let stale_source = move_ready_to_battlefield(&mut stale, 0, case.id);
        let stale_target = inject_creature_with_stats(&mut stale, 0, case.buddy, 2, 2);
        let stale_witness = inject_creature_with_stats(&mut stale, 0, case.buddy, 2, 2);
        let stale_opponent = inject_creature_with_stats(&mut stale, 1, case.buddy, 2, 2);
        give_mana(&mut stale, 0, case.activation);
        apply_ability(&mut stale, 0, stale_source, 0, target_object(stale_target))
            .unwrap_or_else(|error| panic!("{}: activate stale case: {error:?}", case.id));
        move_to_graveyard(&mut stale, 0, stale_target);
        resolve_entire_stack_two_player(&mut stale);
        assert!(stale.state.stack.is_empty(), "{}", case.id);
        assert_eq!(
            stale.state.objects[&stale_target].zone,
            Zone::Graveyard,
            "{}: the departed target stays in the graveyard",
            case.id
        );
        for (label, object) in [
            ("source", stale_source),
            ("witness", stale_witness),
            ("opponent", stale_opponent),
        ] {
            assert!(
                !stale.effective_has_keyword(object, case.keyword),
                "{}: stale target fizzles; {label} gains no keyword",
                case.id
            );
        }

        // A target that changes control before resolution no longer satisfies "you control".
        let mut foreign = fresh_engine_with(203_014_001 + index as u64 * 2, &[case.id]);
        let foreign_source = move_ready_to_battlefield(&mut foreign, 0, case.id);
        let foreign_target = inject_creature_with_stats(&mut foreign, 0, case.buddy, 2, 2);
        let foreign_witness = inject_creature_with_stats(&mut foreign, 0, case.buddy, 2, 2);
        give_mana(&mut foreign, 0, case.activation);
        apply_ability(
            &mut foreign,
            0,
            foreign_source,
            0,
            target_object(foreign_target),
        )
        .unwrap_or_else(|error| panic!("{}: activate foreign case: {error:?}", case.id));
        change_control(&mut foreign, foreign_target, pid(1));
        resolve_entire_stack_two_player(&mut foreign);
        assert!(foreign.state.stack.is_empty(), "{}", case.id);
        assert_eq!(
            foreign.state.objects[&foreign_target].controller,
            pid(1),
            "{}: control changed before resolution",
            case.id
        );
        for (label, object) in [
            ("target", foreign_target),
            ("source", foreign_source),
            ("witness", foreign_witness),
        ] {
            assert!(
                !foreign.effective_has_keyword(object, case.keyword),
                "{}: foreign target fizzles; {label} gains no keyword",
                case.id
            );
        }
    }
}

// ============================================================================
// Family 02: attack-trigger pump riders
// ============================================================================

#[test]
fn q203_canary_attack_simplest_burrenton_shield_bearers_pumps_target() {
    let mut e = fresh_engine(203_020_001);
    let source = inject_creature_with_stats(&mut e, 0, "burrenton_shield-bearers", 3, 3);
    let buddy = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    reach_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("declare the attacker");
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(buddy))
        .expect("choose target creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(buddy), e.effective_toughness(buddy)),
        (Some(2), Some(5)),
        "target creature gets +0/+3"
    );
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(3)),
        "the source is not pumped"
    );
    advance_to_next_upkeep(&mut e);
    assert_eq!(
        (e.effective_power(buddy), e.effective_toughness(buddy)),
        (Some(2), Some(2)),
        "the pump expires at cleanup"
    );
}

#[test]
fn q203_canary_attack_hardest_marshal_of_the_lost_scales_with_attacking_creatures() {
    let mut e = fresh_engine(203_020_002);
    let marshal = inject_creature_with_stats(&mut e, 0, "marshal_of_the_lost", 3, 3);
    let first = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let second = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
    let target = inject_creature_with_stats(&mut e, 0, "coral_merfolk", 2, 2);
    reach_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![marshal, first, second]))
        .expect("declare three attackers");
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "Whenever you attack triggers once per attack declaration"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose target creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(5), Some(5)),
        "X is the number of attacking creatures (3), so target gets +3/+3"
    );
    assert_eq!(
        (e.effective_power(marshal), e.effective_toughness(marshal)),
        (Some(3), Some(3))
    );
    advance_to_next_upkeep(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(2), Some(2))
    );
}

#[test]
fn q203_attack_riders_cast_costs_and_underfunded_rejections() {
    let cases = [
        ("eel-hounds", mana(0, 0, 0, 0, 1, 3)),
        ("burrenton_shield-bearers", mana(1, 0, 0, 0, 0, 4)),
        ("seedpod_squire", mana(1, 0, 0, 0, 0, 3)),
        ("marshal_of_the_lost", mana(1, 0, 1, 0, 0, 2)),
        ("haunted_hellride", mana(0, 1, 1, 0, 0, 1)),
    ];
    for (index, (id, payment)) in cases.iter().enumerate() {
        let mut e = fresh_engine(203_021_000 + index as u64);
        let object = cast_permanent(&mut e, id, *payment);
        assert_eq!(e.state.objects[&object].zone, Zone::Battlefield, "{id}");
        assert_cast_rejected(&mut e, id, underfunded(payment), vec![]);
    }

    // Seedpod Squire is {3}{W/U}: blue mana pays the hybrid symbol too.
    let mut blue = fresh_engine(203_021_100);
    cast_permanent(&mut blue, "seedpod_squire", mana(0, 1, 0, 0, 0, 3));
}

#[test]
fn q203_attack_riders_trigger_scopes_targets_and_modifiers() {
    // Eel-Hounds: another target creature you control gets +2/+2 and trample.
    let mut e = fresh_engine(203_022_001);
    let source = inject_creature_with_stats(&mut e, 0, "eel-hounds", 4, 2);
    let ally = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
    let opponent = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    assert!(e.effective_has_keyword(source, Keyword::Trample));
    reach_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("declare Eel-Hounds");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(source))
            .is_err(),
        "another target cannot be the source"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opponent))
            .is_err(),
        "another target creature you control excludes an opponent's creature"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(ally))
        .expect("choose another controlled creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(ally), e.effective_toughness(ally)),
        (Some(4), Some(4)),
        "target gets +2/+2"
    );
    assert!(e.effective_has_keyword(ally, Keyword::Trample));
    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(4), Some(2)),
        "source body is unchanged"
    );
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(2), Some(2))
    );
    assert_eq!(
        (e.effective_power(opponent), e.effective_toughness(opponent)),
        (Some(2), Some(2))
    );
    advance_to_next_upkeep(&mut e);
    assert_eq!(
        (e.effective_power(ally), e.effective_toughness(ally)),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(ally, Keyword::Trample));

    // A stale target makes the whole attack trigger do nothing.
    let mut stale = fresh_engine(203_022_002);
    let stale_source = inject_creature_with_stats(&mut stale, 0, "eel-hounds", 4, 2);
    let stale_ally = inject_creature_with_stats(&mut stale, 0, "grizzly_bears", 2, 2);
    let stale_bystander = inject_creature_with_stats(&mut stale, 0, "savannah_lions", 2, 2);
    reach_declare_attackers(&mut stale);
    stale
        .apply_scenario_command(0, &declare_attackers(vec![stale_source]))
        .expect("declare attacker");
    stale
        .apply_scenario_command(0, &choose_trigger_target(stale_ally))
        .expect("choose target");
    move_to_graveyard(&mut stale, 0, stale_ally);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(
        (
            stale.effective_power(stale_source),
            stale.effective_toughness(stale_source)
        ),
        (Some(4), Some(2))
    );
    assert_eq!(
        (
            stale.effective_power(stale_bystander),
            stale.effective_toughness(stale_bystander)
        ),
        (Some(2), Some(2))
    );

    // Burrenton Shield-Bearers: target creature gets +0/+3; any creature is legal.
    let mut burrenton = fresh_engine(203_022_003);
    let burrenton_source =
        inject_creature_with_stats(&mut burrenton, 0, "burrenton_shield-bearers", 3, 3);
    let opponent_creature = inject_creature_with_stats(&mut burrenton, 1, "grizzly_bears", 2, 2);
    let own_creature = inject_creature_with_stats(&mut burrenton, 0, "grizzly_bears", 2, 2);
    reach_declare_attackers(&mut burrenton);
    burrenton
        .apply_scenario_command(0, &declare_attackers(vec![burrenton_source]))
        .expect("declare attacker");
    burrenton
        .apply_scenario_command(0, &choose_trigger_target(opponent_creature))
        .expect("an opponent's creature is a legal target");
    resolve_entire_stack_two_player(&mut burrenton);
    assert_eq!(
        (
            burrenton.effective_power(opponent_creature),
            burrenton.effective_toughness(opponent_creature)
        ),
        (Some(2), Some(5))
    );
    assert_eq!(
        (
            burrenton.effective_power(own_creature),
            burrenton.effective_toughness(own_creature)
        ),
        (Some(2), Some(2))
    );

    let mut self_target = fresh_engine(203_022_004);
    let self_source =
        inject_creature_with_stats(&mut self_target, 0, "burrenton_shield-bearers", 3, 3);
    reach_declare_attackers(&mut self_target);
    self_target
        .apply_scenario_command(0, &declare_attackers(vec![self_source]))
        .expect("declare attacker");
    self_target
        .apply_scenario_command(0, &choose_trigger_target(self_source))
        .expect("target creature includes the source");
    resolve_entire_stack_two_player(&mut self_target);
    assert_eq!(
        (
            self_target.effective_power(self_source),
            self_target.effective_toughness(self_source)
        ),
        (Some(3), Some(6))
    );

    // Seedpod Squire: target creature you control without flying gets +1/+1.
    let mut seedpod = fresh_engine(203_022_005);
    let seedpod_source = inject_creature_with_stats(&mut seedpod, 0, "seedpod_squire", 3, 3);
    let nonflier = inject_creature_with_stats(&mut seedpod, 0, "grizzly_bears", 2, 2);
    let flyer = inject_creature_with_stats(&mut seedpod, 0, "storm_crow", 2, 2);
    let opposing_nonflier = inject_creature_with_stats(&mut seedpod, 1, "grizzly_bears", 2, 2);
    assert!(seedpod.effective_has_keyword(seedpod_source, Keyword::Flying));
    assert!(seedpod.effective_has_keyword(flyer, Keyword::Flying));
    reach_declare_attackers(&mut seedpod);
    seedpod
        .apply_scenario_command(0, &declare_attackers(vec![seedpod_source]))
        .expect("declare attacker");
    for illegal in [seedpod_source, flyer, opposing_nonflier] {
        assert!(
            seedpod
                .apply_scenario_command(0, &choose_trigger_target(illegal))
                .is_err(),
            "seedpod squire target must be a controlled creature without flying"
        );
    }
    seedpod
        .apply_scenario_command(0, &choose_trigger_target(nonflier))
        .expect("controlled nonflier is legal");
    resolve_entire_stack_two_player(&mut seedpod);
    assert_eq!(
        (
            seedpod.effective_power(nonflier),
            seedpod.effective_toughness(nonflier)
        ),
        (Some(3), Some(3))
    );
    assert_eq!(
        (
            seedpod.effective_power(flyer),
            seedpod.effective_toughness(flyer)
        ),
        (Some(2), Some(2))
    );
    assert_eq!(
        (
            seedpod.effective_power(opposing_nonflier),
            seedpod.effective_toughness(opposing_nonflier)
        ),
        (Some(2), Some(2))
    );
    advance_to_next_upkeep(&mut seedpod);
    assert_eq!(
        (
            seedpod.effective_power(nonflier),
            seedpod.effective_toughness(nonflier)
        ),
        (Some(2), Some(2))
    );
}

#[test]
fn q203_marshal_of_the_lost_counts_attackers_at_resolution_and_keeps_x_fixed() {
    // One of two attackers leaves before resolution: X is calculated as it resolves.
    let mut leaves = fresh_engine(203_023_001);
    let marshal = inject_creature_with_stats(&mut leaves, 0, "marshal_of_the_lost", 3, 3);
    let other_attacker = inject_creature_with_stats(&mut leaves, 0, "grizzly_bears", 2, 2);
    let target = inject_creature_with_stats(&mut leaves, 0, "savannah_lions", 2, 2);
    reach_declare_attackers(&mut leaves);
    leaves
        .apply_scenario_command(0, &declare_attackers(vec![marshal, other_attacker]))
        .expect("declare two attackers");
    assert_eq!(leaves.state.pending_triggers.len(), 1);
    leaves
        .apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose target");
    move_to_graveyard(&mut leaves, 0, other_attacker);
    resolve_entire_stack_two_player(&mut leaves);
    assert_eq!(
        (
            leaves.effective_power(target),
            leaves.effective_toughness(target)
        ),
        (Some(3), Some(3)),
        "pinned 2025-04-04 ruling: X is calculated as the trigger resolves"
    );

    // Removing an attacker after resolution does not change the fixed pump.
    let mut fixed = fresh_engine(203_023_002);
    let fixed_marshal = inject_creature_with_stats(&mut fixed, 0, "marshal_of_the_lost", 3, 3);
    let fixed_other = inject_creature_with_stats(&mut fixed, 0, "grizzly_bears", 2, 2);
    let fixed_target = inject_creature_with_stats(&mut fixed, 0, "savannah_lions", 2, 2);
    reach_declare_attackers(&mut fixed);
    fixed
        .apply_scenario_command(0, &declare_attackers(vec![fixed_marshal, fixed_other]))
        .expect("declare two attackers");
    fixed
        .apply_scenario_command(0, &choose_trigger_target(fixed_target))
        .expect("choose target");
    resolve_entire_stack_two_player(&mut fixed);
    assert_eq!(
        (
            fixed.effective_power(fixed_target),
            fixed.effective_toughness(fixed_target)
        ),
        (Some(4), Some(4)),
        "two attacking creatures give +2/+2"
    );
    move_to_graveyard(&mut fixed, 0, fixed_other);
    assert_eq!(
        (
            fixed.effective_power(fixed_target),
            fixed.effective_toughness(fixed_target)
        ),
        (Some(4), Some(4)),
        "X is calculated only once as the ability resolves"
    );
    advance_to_next_upkeep(&mut fixed);
    assert_eq!(
        (
            fixed.effective_power(fixed_target),
            fixed.effective_toughness(fixed_target)
        ),
        (Some(2), Some(2))
    );
}

#[test]
fn q203_haunted_hellride_crews_and_untaps_target_of_attack_trigger() {
    // Crew 1: tapping one creature with power >= 1 makes this Vehicle a 3/3 creature until cleanup.
    let mut crew = fresh_engine(203_024_001);
    let vehicle = inject_permanent_on_battlefield(&mut crew, 0, "haunted_hellride");
    let pilot = inject_creature_with_stats(&mut crew, 0, "savannah_lions", 2, 1);
    assert!(!crew
        .characteristics(vehicle)
        .expect("characteristics")
        .is_creature());
    crew.apply_scenario_command(0, &activate_crew(&crew, vehicle, &[pilot]))
        .expect("pay Crew 1");
    assert!(
        crew.state.objects[&pilot].tapped,
        "the pilot is tapped as cost"
    );
    assert!(!crew
        .characteristics(vehicle)
        .expect("characteristics")
        .is_creature());
    resolve_entire_stack_two_player(&mut crew);
    let crewed = crew.characteristics(vehicle).expect("characteristics");
    assert!(crewed.is_creature());
    assert!(crewed.has_type("Artifact") && crewed.has_type("Vehicle"));
    assert_eq!((crewed.power, crewed.toughness), (Some(3), Some(3)));
    advance_to_next_upkeep(&mut crew);
    assert!(!crew
        .characteristics(vehicle)
        .expect("characteristics")
        .is_creature());

    // Attack trigger: target creature you control gets +1/+0 and deathtouch, then is untapped.
    let mut e = fresh_engine(203_024_002);
    let source = inject_permanent_on_battlefield(&mut e, 0, "haunted_hellride");
    let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let target = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
    let opponent = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state.objects.get_mut(&target).unwrap().tapped = true;
    reach_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    assert_eq!(e.state.pending_triggers.len(), 1);
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(opponent))
            .is_err(),
        "opponent's creature is not a legal target"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(source))
            .is_err(),
        "uncrewed Vehicle is not a creature target"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target))
        .expect("choose controlled creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(!e.state.objects[&target].tapped, "target is untapped");
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(3), Some(2)),
        "target gets +1/+0"
    );
    assert!(e.effective_has_keyword(target, Keyword::Deathtouch));
    assert_eq!(
        (e.effective_power(opponent), e.effective_toughness(opponent)),
        (Some(2), Some(2))
    );
    advance_to_next_upkeep(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(target, Keyword::Deathtouch));
}

// ============================================================================
// Family 03: sacrifice seals
// ============================================================================

#[test]
fn q203_canary_seals_simplest_seal_of_removal_bounces_target() {
    let mut e = fresh_engine(203_030_001);
    let source = cast_permanent(&mut e, "seal_of_removal", mana(0, 1, 0, 0, 0, 0));
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    apply_ability(&mut e, 0, source, 0, target_object(bear)).expect("activate Seal of Removal");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&bear));
    assert!(!e.state.players[1].battlefield.contains(&bear));
}

#[test]
fn q203_canary_seals_hardest_seal_of_primordium_self_target_fizzles() {
    let mut e = fresh_engine(203_030_002);
    let source = cast_permanent(&mut e, "seal_of_primordium", mana(0, 0, 0, 0, 1, 1));
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
    let enchantment = inject_permanent_on_battlefield(&mut e, 0, "honor_of_the_pure");
    apply_ability(&mut e, 0, source, 0, target_object(source))
        .expect("targets are chosen before the sacrifice cost is paid");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q203_seals_cast_costs_and_underfunded_rejections() {
    let cases = [
        ("seal_of_doom", mana(0, 0, 1, 0, 0, 2)),
        ("seal_of_cleansing", mana(1, 0, 0, 0, 0, 1)),
        ("seal_of_primordium", mana(0, 0, 0, 0, 1, 1)),
        ("seal_of_removal", mana(0, 1, 0, 0, 0, 0)),
    ];
    for (index, (id, payment)) in cases.iter().enumerate() {
        let mut e = fresh_engine(203_031_000 + index as u64);
        let object = cast_permanent(&mut e, id, *payment);
        let characteristics = e.characteristics(object).expect("characteristics");
        assert_eq!(
            characteristics.types,
            vec!["Enchantment".to_string()],
            "{id}"
        );
        assert_eq!(
            (characteristics.power, characteristics.toughness),
            (None, None),
            "{id}: enchantment has no printed P/T"
        );
        assert!(characteristics.keywords.is_empty(), "{id}");
        assert_cast_rejected(&mut e, id, underfunded(payment), vec![]);
    }
}

#[test]
fn q203_seals_apply_effects_reject_illegal_targets_and_fizzle_stale() {
    // Seal of Doom: target nonblack creature; destroy cannot be regenerated.
    let mut doom = fresh_engine(203_032_001);
    let doom_source = cast_permanent(&mut doom, "seal_of_doom", mana(0, 0, 1, 0, 0, 2));
    let black = inject_creature_with_stats(&mut doom, 1, "walking_corpse", 2, 2);
    let green = inject_creature_with_stats(&mut doom, 1, "grizzly_bears", 2, 2);
    let artifact_creature = inject_permanent_on_battlefield(&mut doom, 1, "juggernaut");
    let bystander = inject_creature_with_stats(&mut doom, 1, "savannah_lions", 2, 2);
    let land = inject_permanent_on_battlefield(&mut doom, 1, "forest");
    assert!(
        apply_ability(&mut doom, 0, doom_source, 0, target_object(black)).is_err(),
        "black creature is not a legal target"
    );
    assert_eq!(doom.state.objects[&doom_source].zone, Zone::Battlefield);
    assert!(
        apply_ability(&mut doom, 0, doom_source, 0, target_object(land)).is_err(),
        "land is not a creature"
    );
    assert_eq!(doom.state.objects[&doom_source].zone, Zone::Battlefield);
    doom.state
        .objects
        .get_mut(&green)
        .unwrap()
        .regeneration_shields = 1;
    apply_ability(&mut doom, 0, doom_source, 0, target_object(green))
        .expect("destroy nonblack creature");
    assert_eq!(doom.state.objects[&doom_source].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut doom);
    assert_eq!(
        doom.state.objects[&green].zone,
        Zone::Graveyard,
        "'can't be regenerated' bypasses the regeneration shield"
    );
    assert_eq!(
        doom.state.objects[&artifact_creature].zone,
        Zone::Battlefield
    );
    assert_eq!(doom.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(doom.state.objects[&black].zone, Zone::Battlefield);

    let second_doom_source = inject_permanent_on_battlefield(&mut doom, 0, "seal_of_doom");
    apply_ability(
        &mut doom,
        0,
        second_doom_source,
        0,
        target_object(artifact_creature),
    )
    .expect("colorless creature is nonblack and therefore a legal target");
    assert_eq!(
        doom.state.objects[&second_doom_source].zone,
        Zone::Graveyard
    );
    resolve_entire_stack_two_player(&mut doom);
    assert_eq!(
        doom.state.objects[&artifact_creature].zone,
        Zone::Graveyard,
        "colorless is nonblack"
    );
    assert_eq!(doom.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(doom.state.objects[&black].zone, Zone::Battlefield);

    let mut doom_stale = fresh_engine(203_032_002);
    let doom_stale_source = cast_permanent(&mut doom_stale, "seal_of_doom", mana(0, 0, 1, 0, 0, 2));
    let doom_target = inject_creature_with_stats(&mut doom_stale, 1, "grizzly_bears", 2, 2);
    let doom_survivor = inject_creature_with_stats(&mut doom_stale, 1, "savannah_lions", 2, 2);
    apply_ability(
        &mut doom_stale,
        0,
        doom_stale_source,
        0,
        target_object(doom_target),
    )
    .expect("activate at a legal target");
    move_to_hand(&mut doom_stale, 1, doom_target);
    resolve_entire_stack_two_player(&mut doom_stale);
    assert_eq!(doom_stale.state.objects[&doom_target].zone, Zone::Hand);
    assert_eq!(
        doom_stale.state.objects[&doom_survivor].zone,
        Zone::Battlefield
    );
    assert_eq!(
        doom_stale.state.objects[&doom_stale_source].zone,
        Zone::Graveyard
    );

    // Seal of Cleansing: destroy target artifact or enchantment.
    let mut cleansing = fresh_engine(203_032_003);
    let cleansing_source =
        cast_permanent(&mut cleansing, "seal_of_cleansing", mana(1, 0, 0, 0, 0, 1));
    let artifact = inject_permanent_on_battlefield(&mut cleansing, 1, "bonesplitter");
    let enchantment = inject_permanent_on_battlefield(&mut cleansing, 1, "honor_of_the_pure");
    let creature = inject_creature_with_stats(&mut cleansing, 1, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut cleansing, 1, "forest");
    assert!(
        apply_ability(
            &mut cleansing,
            0,
            cleansing_source,
            0,
            target_object(creature)
        )
        .is_err(),
        "creature is not an artifact or enchantment"
    );
    assert!(
        apply_ability(&mut cleansing, 0, cleansing_source, 0, target_object(land)).is_err(),
        "land is not an artifact or enchantment"
    );
    assert_eq!(
        cleansing.state.objects[&cleansing_source].zone,
        Zone::Battlefield
    );
    apply_ability(
        &mut cleansing,
        0,
        cleansing_source,
        0,
        target_object(artifact),
    )
    .expect("destroy target artifact");
    assert_eq!(
        cleansing.state.objects[&cleansing_source].zone,
        Zone::Graveyard
    );
    resolve_entire_stack_two_player(&mut cleansing);
    assert_eq!(cleansing.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(
        cleansing.state.objects[&enchantment].zone,
        Zone::Battlefield
    );

    let mut cleansing_enchantment = fresh_engine(203_032_004);
    let cleansing_enchantment_source = cast_permanent(
        &mut cleansing_enchantment,
        "seal_of_cleansing",
        mana(1, 0, 0, 0, 0, 1),
    );
    let target_enchantment =
        inject_permanent_on_battlefield(&mut cleansing_enchantment, 1, "honor_of_the_pure");
    apply_ability(
        &mut cleansing_enchantment,
        0,
        cleansing_enchantment_source,
        0,
        target_object(target_enchantment),
    )
    .expect("destroy target enchantment");
    resolve_entire_stack_two_player(&mut cleansing_enchantment);
    assert_eq!(
        cleansing_enchantment.state.objects[&target_enchantment].zone,
        Zone::Graveyard
    );

    let mut cleansing_stale = fresh_engine(203_032_005);
    let cleansing_stale_source = cast_permanent(
        &mut cleansing_stale,
        "seal_of_cleansing",
        mana(1, 0, 0, 0, 0, 1),
    );
    let stale_artifact = inject_permanent_on_battlefield(&mut cleansing_stale, 1, "bonesplitter");
    let stale_survivor = inject_creature_with_stats(&mut cleansing_stale, 1, "grizzly_bears", 2, 2);
    apply_ability(
        &mut cleansing_stale,
        0,
        cleansing_stale_source,
        0,
        target_object(stale_artifact),
    )
    .expect("activate");
    move_to_hand(&mut cleansing_stale, 1, stale_artifact);
    resolve_entire_stack_two_player(&mut cleansing_stale);
    assert_eq!(
        cleansing_stale.state.objects[&stale_artifact].zone,
        Zone::Hand
    );
    assert_eq!(
        cleansing_stale.state.objects[&stale_survivor].zone,
        Zone::Battlefield
    );

    // Seal of Primordium: same union destroy effect; target artifact or enchantment.
    let mut primordium = fresh_engine(203_032_006);
    let primordium_source = cast_permanent(
        &mut primordium,
        "seal_of_primordium",
        mana(0, 0, 0, 0, 1, 1),
    );
    let primordium_artifact = inject_permanent_on_battlefield(&mut primordium, 1, "bonesplitter");
    let primordium_land = inject_permanent_on_battlefield(&mut primordium, 1, "forest");
    let primordium_creature = inject_creature_with_stats(&mut primordium, 1, "grizzly_bears", 2, 2);
    assert!(
        apply_ability(
            &mut primordium,
            0,
            primordium_source,
            0,
            target_object(primordium_land)
        )
        .is_err(),
        "land is not an artifact or enchantment"
    );
    assert!(
        apply_ability(
            &mut primordium,
            0,
            primordium_source,
            0,
            target_object(primordium_creature)
        )
        .is_err(),
        "plain creature is not an artifact or enchantment"
    );
    assert_eq!(
        primordium.state.objects[&primordium_source].zone,
        Zone::Battlefield
    );
    apply_ability(
        &mut primordium,
        0,
        primordium_source,
        0,
        target_object(primordium_artifact),
    )
    .expect("destroy target artifact");
    assert_eq!(
        primordium.state.objects[&primordium_source].zone,
        Zone::Graveyard
    );
    resolve_entire_stack_two_player(&mut primordium);
    assert_eq!(
        primordium.state.objects[&primordium_artifact].zone,
        Zone::Graveyard
    );

    let mut primordium_enchantment = fresh_engine(203_032_009);
    let pe_source =
        inject_permanent_on_battlefield(&mut primordium_enchantment, 0, "seal_of_primordium");
    let pe_target =
        inject_permanent_on_battlefield(&mut primordium_enchantment, 1, "honor_of_the_pure");
    apply_ability(
        &mut primordium_enchantment,
        0,
        pe_source,
        0,
        target_object(pe_target),
    )
    .expect("enchantment is a legal target");
    resolve_entire_stack_two_player(&mut primordium_enchantment);
    assert_eq!(
        primordium_enchantment.state.objects[&pe_target].zone,
        Zone::Graveyard,
        "Seal of Primordium destroys a target enchantment"
    );

    // Pinned 2004-10-04 ruling: not modal; a target that changes from artifact to enchantment
    // or enchantment to artifact remains a legal target for the same resolving ability.
    let mut artifact_to_enchantment = fresh_engine(203_032_010);
    let ae_source =
        inject_permanent_on_battlefield(&mut artifact_to_enchantment, 0, "seal_of_primordium");
    let ae_target =
        inject_permanent_on_battlefield(&mut artifact_to_enchantment, 1, "bonesplitter");
    let ae_bystander =
        inject_creature_with_stats(&mut artifact_to_enchantment, 1, "grizzly_bears", 2, 2);
    apply_ability(
        &mut artifact_to_enchantment,
        0,
        ae_source,
        0,
        target_object(ae_target),
    )
    .expect("artifact target");
    artifact_to_enchantment
        .state
        .objects
        .get_mut(&ae_target)
        .expect("target")
        .card_id = "honor_of_the_pure".to_string();
    resolve_entire_stack_two_player(&mut artifact_to_enchantment);
    assert_eq!(
        artifact_to_enchantment.state.objects[&ae_target].zone,
        Zone::Graveyard,
        "artifact changing to enchantment is still destroyed"
    );
    assert_eq!(
        artifact_to_enchantment.state.objects[&ae_bystander].zone,
        Zone::Battlefield
    );
    assert_eq!(
        artifact_to_enchantment.state.objects[&ae_source].zone,
        Zone::Graveyard
    );

    let mut enchantment_to_artifact = fresh_engine(203_032_011);
    let ea_source =
        inject_permanent_on_battlefield(&mut enchantment_to_artifact, 0, "seal_of_primordium");
    let ea_target =
        inject_permanent_on_battlefield(&mut enchantment_to_artifact, 1, "honor_of_the_pure");
    let ea_bystander =
        inject_permanent_on_battlefield(&mut enchantment_to_artifact, 1, "bonesplitter");
    apply_ability(
        &mut enchantment_to_artifact,
        0,
        ea_source,
        0,
        target_object(ea_target),
    )
    .expect("enchantment target");
    enchantment_to_artifact
        .state
        .objects
        .get_mut(&ea_target)
        .expect("target")
        .card_id = "bonesplitter".to_string();
    resolve_entire_stack_two_player(&mut enchantment_to_artifact);
    assert_eq!(
        enchantment_to_artifact.state.objects[&ea_target].zone,
        Zone::Graveyard,
        "enchantment changing to artifact is still destroyed"
    );
    assert_eq!(
        enchantment_to_artifact.state.objects[&ea_bystander].zone,
        Zone::Battlefield
    );

    // Seal of Removal: target creature only; stale target is not returned from graveyard.
    let mut removal = fresh_engine(203_032_007);
    let removal_source = cast_permanent(&mut removal, "seal_of_removal", mana(0, 1, 0, 0, 0, 0));
    let removal_creature = inject_creature_with_stats(&mut removal, 1, "grizzly_bears", 2, 2);
    let removal_land = inject_permanent_on_battlefield(&mut removal, 1, "forest");
    assert!(
        apply_ability(
            &mut removal,
            0,
            removal_source,
            0,
            target_object(removal_land)
        )
        .is_err(),
        "land is not a creature"
    );
    assert_eq!(
        removal.state.objects[&removal_source].zone,
        Zone::Battlefield
    );
    apply_ability(
        &mut removal,
        0,
        removal_source,
        0,
        target_object(removal_creature),
    )
    .expect("return target creature");
    assert_eq!(removal.state.objects[&removal_source].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut removal);
    assert_eq!(removal.state.objects[&removal_creature].zone, Zone::Hand);
    assert!(removal.state.players[1].hand.contains(&removal_creature));

    let mut removal_stale = fresh_engine(203_032_008);
    let removal_stale_source = cast_permanent(
        &mut removal_stale,
        "seal_of_removal",
        mana(0, 1, 0, 0, 0, 0),
    );
    let removal_stale_target =
        inject_creature_with_stats(&mut removal_stale, 1, "grizzly_bears", 2, 2);
    apply_ability(
        &mut removal_stale,
        0,
        removal_stale_source,
        0,
        target_object(removal_stale_target),
    )
    .expect("activate");
    move_to_graveyard(&mut removal_stale, 1, removal_stale_target);
    resolve_entire_stack_two_player(&mut removal_stale);
    assert_eq!(
        removal_stale.state.objects[&removal_stale_target].zone,
        Zone::Graveyard,
        "a stale target is not returned from the graveyard"
    );
    assert!(!removal_stale.state.players[1]
        .hand
        .contains(&removal_stale_target));
    assert_eq!(
        removal_stale.state.objects[&removal_stale_source].zone,
        Zone::Graveyard,
        "the sacrificed source remains in the graveyard after the stale return fizzles"
    );
    assert!(!removal_stale.state.players[0]
        .battlefield
        .contains(&removal_stale_source));
    assert!(removal_stale.state.stack.is_empty());

    // Owner vs controller destination: a creature owned by P1 but controlled by P0 is returned
    // to its owner's hand (P1), not its controller's hand.
    let mut owner_return = fresh_engine(203_032_012);
    let owner_source = cast_permanent(&mut owner_return, "seal_of_removal", mana(0, 1, 0, 0, 0, 0));
    let owner_target = inject_creature_with_stats(&mut owner_return, 1, "grizzly_bears", 2, 2);
    change_control(&mut owner_return, owner_target, pid(0));
    assert_eq!(owner_return.state.objects[&owner_target].owner, pid(1));
    assert_eq!(owner_return.state.objects[&owner_target].controller, pid(0));
    apply_ability(
        &mut owner_return,
        0,
        owner_source,
        0,
        target_object(owner_target),
    )
    .expect("controlled creature is a legal target");
    resolve_entire_stack_two_player(&mut owner_return);
    assert_eq!(owner_return.state.objects[&owner_target].zone, Zone::Hand);
    assert!(owner_return.state.players[1].hand.contains(&owner_target));
    assert!(!owner_return.state.players[0].hand.contains(&owner_target));
    assert_eq!(
        owner_return.state.objects[&owner_source].zone,
        Zone::Graveyard
    );
}

#[test]
fn q203_seals_reject_player_and_empty_targets_without_sacrificing() {
    let cases = [
        ("seal_of_doom", mana(0, 0, 1, 0, 0, 2)),
        ("seal_of_cleansing", mana(1, 0, 0, 0, 0, 1)),
        ("seal_of_primordium", mana(0, 0, 0, 0, 1, 1)),
        ("seal_of_removal", mana(0, 1, 0, 0, 0, 0)),
    ];
    let explicit_player_target = vec![TargetRef {
        object_id: pid(1) as u32,
        group_index: 0,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    }];
    for (index, (id, payment)) in cases.iter().enumerate() {
        let mut e = fresh_engine(203_034_000 + index as u64);
        let source = cast_permanent(&mut e, id, *payment);
        for (label, targets) in [
            ("empty", Vec::new()),
            ("player", explicit_player_target.clone()),
        ] {
            assert!(
                apply_ability(&mut e, 0, source, 0, targets).is_err(),
                "{id}: {label} target domain is rejected"
            );
            assert_eq!(
                e.state.objects[&source].zone,
                Zone::Battlefield,
                "{id}: {label} rejection pays no sacrifice cost"
            );
            assert!(
                e.state.stack.is_empty(),
                "{id}: {label} rejection leaves stack empty"
            );
        }
    }
    let mut primordium = fresh_engine(203_034_100);
    let source = cast_permanent(
        &mut primordium,
        "seal_of_primordium",
        mana(0, 0, 0, 0, 1, 1),
    );
    let creature = inject_creature_with_stats(&mut primordium, 1, "grizzly_bears", 2, 2);
    assert!(
        apply_ability(&mut primordium, 0, source, 0, target_object(creature)).is_err(),
        "plain creature is rejected by Seal of Primordium"
    );
    assert_eq!(primordium.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(primordium.state.objects[&creature].zone, Zone::Battlefield);
    assert!(primordium.state.stack.is_empty());
}

#[test]
fn q203_seals_sacrifice_is_paid_immediately_and_activation_cannot_be_stopped() {
    // Each Seal sacrifices itself as the activation cost, before any player can respond.
    for (index, (id, payment)) in [
        ("seal_of_doom", mana(0, 0, 1, 0, 0, 2)),
        ("seal_of_cleansing", mana(1, 0, 0, 0, 0, 1)),
        ("seal_of_primordium", mana(0, 0, 0, 0, 1, 1)),
        ("seal_of_removal", mana(0, 1, 0, 0, 0, 0)),
    ]
    .iter()
    .enumerate()
    {
        let mut e = fresh_engine(203_033_000 + index as u64);
        let source = cast_permanent(&mut e, id, *payment);
        let target = match *id {
            "seal_of_doom" => inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2),
            "seal_of_removal" => inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2),
            _ => inject_permanent_on_battlefield(&mut e, 1, "bonesplitter"),
        };
        apply_ability(&mut e, 0, source, 0, target_object(target))
            .unwrap_or_else(|error| panic!("{id}: {error:?}"));
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{id}: sacrifice is paid as the activation cost"
        );
        assert_eq!(e.state.stack.len(), 1, "{id}: ability remains on the stack");
        resolve_entire_stack_two_player(&mut e);
        match *id {
            "seal_of_removal" => {
                assert_eq!(e.state.objects[&target].zone, Zone::Hand, "{id}");
            }
            _ => {
                assert_eq!(e.state.objects[&target].zone, Zone::Graveyard, "{id}");
            }
        }
    }
}
