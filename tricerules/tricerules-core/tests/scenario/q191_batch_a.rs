//! Actual-card scenarios for the queue-v191 three-family batch.
//!
//! * `q191-01-spell-effect-compositions`: Common Bond, Gone Missing, Hearts on Fire,
//!   Rain of Thorns, Reverberate.
//! * `q191-02-keyword-compositions`: Dig Site Inventory, Expunge, Radstorm, Timeless Dragon.
//! * `q191-03-permanent-ability-compositions`: Kor Firewalker, Maro, Skyclave Pick-Axe,
//!   Sonic Screwdriver.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::ProtectionQuality;
use tricerules_cards::{Color, CounterKind, Keyword};
use tricerules_core::{AttachmentRecipient, GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, BlockPair, CastMethod, CastSpell, ChoiceKind,
    ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRef,
    TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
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

fn underfunded(mut m: ManaGift) -> ManaGift {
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
    } else {
        m.c -= 1;
    }
    m
}

fn permanent_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn player_target(pid: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: pid as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn stack_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Stack as i32,
        ..Default::default()
    }]
}

fn target_in_group(oid: u32, group_index: u32) -> TargetRef {
    TargetRef {
        object_id: oid,
        group_index,
        ..Default::default()
    }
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

fn hand_ability_cmd(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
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

fn graveyard_ability_cmd(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Graveyard as i32,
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

fn flashback_cast(e: &GameEngine, source: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let generation = e
        .state
        .zone_change_generation
        .get(&source)
        .copied()
        .unwrap_or(0);
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(source, generation)),
            targets,
            ..Default::default()
        })),
    }
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn resolve_top_stack(e: &mut GameEngine) -> RuledEventBatch {
    let first = e.state.priority_player_id();
    let second = if first == e.state.players[0].id {
        e.state.players[1].id
    } else {
        e.state.players[0].id
    };
    e.apply_scenario_command(first, &pass())
        .expect("first pass resolves the top stack item");
    e.apply_scenario_command(second, &pass())
        .expect("second pass resolves the top stack item")
}

fn cast_to_battlefield(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto the battlefield"
    );
    card_oid
}

fn cast_to_parked_etb(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto the battlefield"
    );
    assert_eq!(e.state.pending_triggers.len(), 1, "{card}: trigger parked");
    card_oid
}

fn clear_hand_to_exile(e: &mut GameEngine, player: usize) {
    let hand = std::mem::take(&mut e.state.players[player].hand);
    for oid in hand {
        if let Some(object) = e.state.objects.get_mut(&oid) {
            object.zone = Zone::Exile;
        }
        e.state.players[player].exile.push(oid);
    }
    e.initial_response_batch();
}

fn proliferate_answer(objects: Vec<u32>, players: Vec<i32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_object_ids: objects,
            chosen_player_ids: players,
            ..Default::default()
        })),
    }
}

fn advance_main1_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

// ============================================================================
// Family 01: spell-effect compositions
// ============================================================================

#[test]
fn q191_canary_spell_simplest_hearts_on_fire() {
    let mut e = engine(191_010_001);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let spell = inject_card_into_hand(&mut e, 0, "hearts_on_fire");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "hearts_on_fire");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![target_in_group(first, 0), target_in_group(second, 0)],
        ),
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}}{{R}} cost");
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Stack,
        "the spell is on the stack before resolution"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(4), Some(3)),
        "the first target gets exactly +2/+1"
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(4), Some(3)),
        "the second target gets exactly +2/+1"
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(2), Some(2)),
        "the pump expires at cleanup"
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(2), Some(2)),
        "the pump expires at cleanup"
    );
}

#[test]
fn q191_canary_spell_hardest_rain_of_thorns() {
    let mut e = engine(191_011_001);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "crusade");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let spell = inject_card_into_hand(&mut e, 0, "rain_of_thorns");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 4));
    let slot = hand_index_for_card(&e, 0, "rain_of_thorns");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![
                (0, target_object(artifact)),
                (1, target_object(enchantment)),
                (2, target_object(land)),
            ],
        ),
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{4}}{{G}}{{G}} cost"
    );
    assert_eq!(e.state.stack.last().expect("spell").chosen_modes.len(), 3);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enchantment].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q191_spell_effects_common_bond_two_independent_targets() {
    // Two different creatures receive one +1/+1 counter each.
    let mut e = engine(191_020_001);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "common_bond");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "common_bond");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![target_in_group(first, 0), target_in_group(second, 1)],
        ),
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{1}}{{G}}{{W}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&first].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        e.state.objects[&second].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(3), Some(3))
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(3), Some(3))
    );

    // The same creature may be chosen for both printed target instances (2012-10-01 ruling).
    let mut e = engine(191_020_002);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "common_bond");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "common_bond");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![target_in_group(bear, 0), target_in_group(bear, 1)],
        ),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "both printed instructions put a counter on the same creature"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4))
    );
}

#[test]
fn q191_spell_effects_gone_missing_top_and_investigate() {
    // Opponent's permanent goes to its owner's library top, then its controller investigates.
    let mut e = engine(191_021_001);
    let opposing = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let opponent_library = e.state.players[1].library.len();
    let spell = inject_card_into_hand(&mut e, 0, "gone_missing");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "gone_missing");
    semantic::accepted(&mut e, 0, &cast_spell(slot, permanent_target(opposing)));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{4}}{{U}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&opposing].zone, Zone::Library);
    assert_eq!(
        e.state.players[1].library.front().copied(),
        Some(opposing),
        "the permanent is placed on its owner's library top"
    );
    assert_eq!(
        e.state.players[1].library.len(),
        opponent_library + 1,
        "exactly one card moved to the library"
    );
    assert_eq!(
        battlefield_token_oids(&e, 0, "clue").len(),
        1,
        "Investigate creates exactly one Clue under the spell's controller"
    );
    assert_eq!(battlefield_token_oids(&e, 1, "clue").len(), 0);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());

    // The controller's own permanent likewise returns to its owner's library top.
    let mut e = engine(191_021_002);
    let own = inject_permanent_on_battlefield(&mut e, 0, "crusade");
    let own_library = e.state.players[0].library.len();
    inject_card_into_hand(&mut e, 0, "gone_missing");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "gone_missing");
    semantic::accepted(&mut e, 0, &cast_spell(slot, permanent_target(own)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own].zone, Zone::Library);
    assert_eq!(e.state.players[0].library.front().copied(), Some(own));
    assert_eq!(e.state.players[0].library.len(), own_library + 1);
    assert_eq!(battlefield_token_oids(&e, 0, "clue").len(), 1);
}

#[test]
fn q191_spell_effects_reverberate_copies_and_chooses_new_targets() {
    // P1 casts Lightning Bolt at P0; P0 copies it with Reverberate and redirects the copy.
    let mut e = engine(191_022_001);
    let copy_target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "reverberate");
    inject_card_into_hand(&mut e, 1, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 2, 0, 0));
    give_mana(&mut e, 1, mana(0, 0, 0, 1, 0, 0));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    let bolt_slot = hand_index_for_card(&e, 1, "lightning_bolt");
    semantic::accepted(&mut e, 1, &cast_spell(bolt_slot, player_target(0)));
    e.apply_scenario_command(1, &pass())
        .expect("P1 passes priority to P0");
    let bolt_id = e.state.stack.last().expect("bolt on stack").id;
    let rev_slot = hand_index_for_card(&e, 0, "reverberate");
    semantic::accepted(&mut e, 0, &cast_spell(rev_slot, stack_target(bolt_id)));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{R}}{{R}} cost");
    let spells_cast_before_copy = e.state.turn_history.current.spells_cast;
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("Reverberate asks for copy targets");
    assert_eq!(choice.deciding_player_id, 0, "the copy controller chooses");
    assert!(choice.candidate_object_ids.contains(&copy_target));
    e.apply_scenario_command(0, &submit_resolution_choice(vec![copy_target]))
        .expect("choose the copy's new target");
    assert_eq!(
        e.state.stack.iter().filter(|item| item.is_copy).count(),
        1,
        "one spell copy is on the stack"
    );
    assert_eq!(
        e.state.turn_history.current.spells_cast, spells_cast_before_copy,
        "creating the copy is not a cast"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&copy_target].zone,
        Zone::Graveyard,
        "the redirected copy deals 3 damage to the 2/2 creature"
    );
    assert_eq!(
        e.state.players[0].life, 17,
        "the original Bolt still hits its original target"
    );
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(
        e.state.turn_history.current.spells_cast, spells_cast_before_copy,
        "resolving the copy adds no cast"
    );
}

#[test]
fn q191_spell_effects_reject_illegal_targets_and_stale_targets() {
    // Common Bond requires both printed target groups and only creatures.
    let mut e = engine(191_023_001);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let spell = inject_card_into_hand(&mut e, 0, "common_bond");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "common_bond");
    for targets in [
        vec![],
        vec![target_in_group(bear, 0)],
        vec![target_in_group(land, 0), target_in_group(bear, 1)],
    ] {
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, targets))
                .is_err(),
            "Common Bond rejects missing, incomplete or noncreature targets"
        );
        assert_eq!(pool(&e, 0), (1, 0, 0, 0, 1, 1));
        assert_eq!(e.state.objects[&spell].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
    }

    // Common Bond partial stale target: the legal instance still applies.
    let mut e = engine(191_023_002);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "common_bond");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "common_bond");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![target_in_group(first, 0), target_in_group(second, 1)],
        ),
    );
    move_permanent_to_graveyard(&mut e, 0, first);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&second].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the legal target still gets its counter"
    );
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);

    // Both Common Bond targets stale: no effect applies to any bystander.
    let mut e = engine(191_023_003);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "storm_crow");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "hill_giant");
    inject_card_into_hand(&mut e, 0, "common_bond");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "common_bond");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![target_in_group(first, 0), target_in_group(second, 1)],
        ),
    );
    move_permanent_to_graveyard(&mut e, 0, first);
    move_permanent_to_graveyard(&mut e, 0, second);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bystander].counter_count(CounterKind::PlusOnePlusOne),
        0
    );

    // Gone Missing rejects a player target and fizzles without investigating on a stale target.
    let mut e = engine(191_023_004);
    let card = inject_card_into_hand(&mut e, 0, "gone_missing");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "gone_missing");
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, player_target(1)))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 1, 0, 0, 0, 4));

    let mut e = engine(191_023_005);
    let target = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let library_before = e.state.players[1].library.clone();
    inject_card_into_hand(&mut e, 0, "gone_missing");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "gone_missing");
    semantic::accepted(&mut e, 0, &cast_spell(slot, permanent_target(target)));
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        battlefield_token_oids(&e, 0, "clue").len(),
        0,
        "a stale sole target means the spell doesn't resolve and won't investigate"
    );
    assert_eq!(e.state.players[1].library, library_before);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);

    // Hearts on Fire rejects zero/too many targets and wrong kinds; partial stale keeps one.
    let mut e = engine(191_023_006);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let spell = inject_card_into_hand(&mut e, 0, "hearts_on_fire");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "hearts_on_fire");
    for targets in [
        vec![],
        vec![target_in_group(land, 0)],
        vec![
            target_in_group(bear, 0),
            target_in_group(bear, 0),
            target_in_group(bear, 0),
        ],
    ] {
        assert!(e
            .apply_scenario_command(0, &cast_spell(slot, targets))
            .is_err());
        assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 1));
        assert_eq!(e.state.objects[&spell].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
    }

    let mut e = engine(191_023_007);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "hearts_on_fire");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "hearts_on_fire");
    semantic::accepted(
        &mut e,
        0,
        &cast_spell(
            slot,
            vec![target_in_group(first, 0), target_in_group(second, 0)],
        ),
    );
    move_permanent_to_graveyard(&mut e, 0, first);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(4), Some(3)),
        "the remaining legal target still gets +2/+1"
    );
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);

    // Rain of Thorns validates modes, duplicate modes, wrong target types and zero modes.
    let mut e = engine(191_023_008);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let spell = inject_card_into_hand(&mut e, 0, "rain_of_thorns");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 4));
    let slot = hand_index_for_card(&e, 0, "rain_of_thorns");
    for modes in [
        vec![],
        vec![(0, target_object(land))],
        vec![(1, target_object(artifact))],
        vec![(2, target_object(artifact))],
        vec![(0, vec![])],
        vec![(0, target_object(artifact)), (0, target_object(artifact))],
    ] {
        assert!(
            e.apply_scenario_command(0, &cast_modal_spell(slot, modes))
                .is_err(),
            "Rain of Thorns rejects invalid modal selections"
        );
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 2, 4));
        assert_eq!(e.state.objects[&spell].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
    }

    // Single-mode and partial-stale multi-mode behavior.
    let mut e = engine(191_023_009);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let bystander_land = inject_permanent_on_battlefield(&mut e, 1, "island");
    inject_card_into_hand(&mut e, 0, "rain_of_thorns");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 4));
    let slot = hand_index_for_card(&e, 0, "rain_of_thorns");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(
            slot,
            vec![(0, target_object(artifact)), (2, target_object(land))],
        ),
    );
    move_permanent_to_graveyard(&mut e, 1, land);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Graveyard,
        "the artifact mode still destroys its legal target"
    );
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bystander_land].zone, Zone::Battlefield);

    // Reverberate rejects a non-instant/sorcery spell target.
    let mut e = engine(191_023_010);
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    let bear_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    semantic::accepted(&mut e, 0, &cast_spell(bear_slot, vec![]));
    let bear_spell = e.state.stack.last().expect("bear spell on stack").id;
    let card = inject_card_into_hand(&mut e, 0, "reverberate");
    give_mana(&mut e, 0, mana(0, 0, 0, 2, 0, 0));
    let slot = hand_index_for_card(&e, 0, "reverberate");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, stack_target(bear_spell)))
            .is_err(),
        "only an instant or sorcery spell is a legal Reverberate target"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(e.state.stack.len(), 1);
    assert_eq!(pool(&e, 0), (0, 0, 0, 2, 0, 0));

    // Hearts on Fire accepts exactly one target, not only two.
    let mut e = engine(191_023_011);
    let only = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "hearts_on_fire");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "hearts_on_fire");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(only)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(only), e.effective_toughness(only)),
        (Some(4), Some(3)),
        "one target is a legal one-or-two mode"
    );

    // Rain of Thorns accepts exactly one mode and destroys only that printed type.
    let mut e = engine(191_023_012);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    inject_card_into_hand(&mut e, 0, "rain_of_thorns");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 4));
    let slot = hand_index_for_card(&e, 0, "rain_of_thorns");
    semantic::accepted(
        &mut e,
        0,
        &cast_modal_spell(slot, vec![(2, target_object(land))]),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
}

// ============================================================================
// Family 02: keyword compositions
// ============================================================================

#[test]
fn q191_canary_keyword_simplest_dig_site_inventory() {
    let mut e = engine(191_030_001);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "dig_site_inventory");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "dig_site_inventory");
    semantic::accepted(&mut e, 0, &cast_spell(slot, permanent_target(bear)));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{W}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3))
    );
    assert!(e.effective_has_keyword(bear, Keyword::Vigilance));
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let back_cmd = flashback_cast(&e, card, permanent_target(bear));
    semantic::accepted(&mut e, 0, &back_cmd);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{W}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4))
    );
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "flashback exiles the spell after leaving the stack"
    );
    end_active_turn(&mut e, 0);
    assert!(!e.effective_has_keyword(bear, Keyword::Vigilance));
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
}

#[test]
fn q191_canary_keyword_hardest_timeless_dragon() {
    let mut e = engine(191_031_001);
    let cycled = inject_card_into_hand(&mut e, 0, "timeless_dragon");
    let plains = inject_library_card(&mut e, 0, "plains");
    let forest = inject_library_card(&mut e, 0, "forest");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability_cmd(&e, cycled, 0))
        .expect("activate Plainscycling {2}");
    assert_eq!(
        e.state.objects[&cycled].zone,
        Zone::Graveyard,
        "discarding is the cycling cost"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    e.apply_scenario_command(0, &pass()).expect("caster passes");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("Plainscycling resolves to a private search");
    let choice = find_resolution_choice(&search).expect("private library search");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.candidate_object_ids, vec![plains]);
    assert!(!choice.candidate_object_ids.contains(&forest));
    let completed = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![plains]))
        .expect("choose the Plains");
    assert_eq!(e.state.objects[&plains].zone, Zone::Hand);
    assert_eq!(e.state.objects[&forest].zone, Zone::Library);
    assert!(completed.events.iter().any(|event| matches!(
        &event.ev,
        Some(Ev::CardsRevealed(reveal))
            if reveal.cards.len() == 1 && reveal.cards[0].object_id == plains
    )));
    assert!(completed.events.iter().any(|event| matches!(
        &event.ev,
        Some(Ev::Log(log)) if log.text == "P0 shuffles their library."
    )));

    // Cast a second copy for its printed {3}{W}{W} 5/5 flying body.
    let mut e = engine(191_031_002);
    let dragon = inject_card_into_hand(&mut e, 0, "timeless_dragon");
    give_mana(&mut e, 0, mana(2, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "timeless_dragon");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}}{{W}}{{W}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&dragon].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(dragon), e.effective_toughness(dragon)),
        (Some(5), Some(5))
    );
    let characteristics = e.characteristics(dragon).expect("dragon characteristics");
    assert_eq!(characteristics.colors, vec![Color::White]);
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Dragon"));
    assert!(e.effective_has_keyword(dragon, Keyword::Flying));

    // Eternalize from the graveyard exiles the card as a cost and creates the exact token.
    let graveyard_dragon = inject_graveyard_card(&mut e, 0, "timeless_dragon");
    give_mana(&mut e, 0, mana(2, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &graveyard_ability_cmd(&e, graveyard_dragon, 1))
        .expect("activate Eternalize {2}{W}{W}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        e.state.objects[&graveyard_dragon].zone,
        Zone::Exile,
        "exiling the card is the activation cost"
    );
    assert_eq!(e.state.stack.len(), 1);
    assert!(battlefield_token_oids(&e, 0, "timeless_dragon_b_4_4_zombie_eternalized").is_empty());
    resolve_entire_stack_two_player(&mut e);
    let tokens = battlefield_token_oids(&e, 0, "timeless_dragon_b_4_4_zombie_eternalized");
    assert_eq!(tokens.len(), 1);
    let token = tokens[0];
    let token_characteristics = e.characteristics(token).expect("token characteristics");
    assert_eq!(token_characteristics.names, ["Timeless Dragon"]);
    assert_eq!(token_characteristics.colors, [Color::Black]);
    let types: Vec<&str> = token_characteristics
        .types
        .iter()
        .map(String::as_str)
        .collect();
    assert_eq!(types, ["Creature", "Dragon", "Zombie"]);
    assert_eq!(token_characteristics.mana_value, 0);
    assert_eq!(token_characteristics.power, Some(4));
    assert_eq!(token_characteristics.toughness, Some(4));
    assert!(token_characteristics.has_keyword(Keyword::Flying));
    assert!(e.state.objects[&token].summoning_sick);
    assert!(e.state.objects[&token].counters.is_empty());
    assert!(!e.state.objects[&token].tapped);
    assert_eq!(
        e.state.objects[&token].zone,
        Zone::Battlefield,
        "the token enters the battlefield"
    );
}

#[test]
fn q191_keyword_cards_expunge_destroys_and_cycles() {
    // Expunge {2}{B} destroys a nonartifact, nonblack creature and prevents regeneration.
    let mut e = engine(191_032_001);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state
        .objects
        .get_mut(&target)
        .unwrap()
        .regeneration_shields = 1;
    let spell = inject_card_into_hand(&mut e, 0, "expunge");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "expunge");
    semantic::accepted(&mut e, 0, &cast_spell(slot, permanent_target(target)));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}}{{B}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Graveyard,
        "destruction can't be replaced by regeneration"
    );
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);

    // Cycling {2}: discard as a cost, pay two mana, draw exactly one card.
    let mut e = engine(191_032_002);
    let card = inject_card_into_hand(&mut e, 0, "expunge");
    let drawn = seat_on_top(&mut e, 0, &["grizzly_bears"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand = e.state.players[1].hand.clone();
    let opponent_library = e.state.players[1].library.clone();
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability_cmd(&e, card, 0))
        .expect("activate Cycling {2}");
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "cycling discards itself as a cost"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    assert_eq!(e.state.stack.len(), 1, "cycling is an activated ability");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&drawn[0]].zone, Zone::Hand);
    assert_eq!(e.state.players[0].hand.len(), hand_before);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[1].hand, opponent_hand);
    assert_eq!(e.state.players[1].library, opponent_library);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q191_keyword_cards_radstorm_storm_copies_and_proliferates() {
    let mut e = engine(191_033_001);
    // One earlier spell this turn: Storm creates one copy in addition to the original.
    inject_card_into_hand(&mut e, 0, "divination");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let div_slot = hand_index_for_card(&e, 0, "divination");
    semantic::accepted(&mut e, 0, &cast_spell(div_slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.turn_history.current.spells_cast, 1);

    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "storm_crow");
    for object in [own, opposing] {
        let cell = e.state.objects.get_mut(&object).expect("creature");
        cell.set_counter(CounterKind::PlusOnePlusOne, 1);
        cell.set_counter(CounterKind::Charge, 1);
    }
    let opponent_index = e.state.player_idx(1).expect("opponent");
    e.state.players[opponent_index]
        .counters
        .insert(CounterKind::Poison, 1);

    inject_card_into_hand(&mut e, 0, "radstorm");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "radstorm");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{3}}{{U}} cost");
    assert_eq!(
        e.state.turn_history.current.spells_cast, 2,
        "only the actual cast and earlier spell are counted"
    );
    let mut answers = vec![(vec![own, opposing], vec![1]), (vec![own], vec![])];
    let mut answered = 0;
    for _ in 0..40 {
        if e.state.stack.is_empty() && e.state.pending_resolution.is_none() {
            break;
        }
        if e.state.pending_resolution.is_some() {
            let (objects, players) = answers.remove(0);
            let pending = e.state.pending_resolution.as_ref().expect("pending");
            assert_eq!(
                pending.presentation.choice_kind,
                ChoiceKind::Proliferate,
                "each Radstorm resolution asks to proliferate"
            );
            e.apply_scenario_command(0, &proliferate_answer(objects, players))
                .expect("choose Proliferate recipients");
            answered += 1;
            continue;
        }
        pass_both_players(&mut e);
    }
    assert_eq!(answered, 2, "original and one Storm copy each proliferate");
    assert_eq!(
        e.state.objects[&own].counter_count(CounterKind::PlusOnePlusOne),
        3
    );
    assert_eq!(
        e.state.objects[&own].counter_count(CounterKind::Charge),
        3,
        "each proliferate adds one of every counter kind already present"
    );
    assert_eq!(
        e.state.objects[&opposing].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        e.state.objects[&opposing].counter_count(CounterKind::Charge),
        2
    );
    assert_eq!(
        e.state.players[opponent_index].counters[&CounterKind::Poison],
        2
    );
    assert_eq!(e.state.turn_history.current.spells_cast, 2);
    assert!(e.state.stack.is_empty());

    // Proliferate may choose zero permanents and zero players.
    let mut e = engine(191_033_002);
    let candidate = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&candidate)
        .expect("candidate")
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    inject_card_into_hand(&mut e, 0, "radstorm");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "radstorm");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    for _ in 0..8 {
        if e.state.pending_resolution.is_some() {
            break;
        }
        pass_both_players(&mut e);
    }
    let pending = e.state.pending_resolution.as_ref().expect("proliferate");
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::Proliferate);
    assert!(pending.presentation.candidates.contains(&candidate));
    e.apply_scenario_command(0, &proliferate_answer(vec![], vec![]))
        .expect("decline all proliferate choices");
    assert!(e.state.stack.is_empty());
    assert_eq!(
        e.state.objects[&candidate].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "declining every proliferate recipient leaves counters unchanged"
    );
    assert_eq!(e.state.turn_history.current.spells_cast, 1);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
}

#[test]
fn q191_keyword_cards_reject_wrong_costs_illegal_targets_and_foreign_control() {
    // Dig Site Inventory targets only a creature you control.
    let mut e = engine(191_034_001);
    let _own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let card = inject_card_into_hand(&mut e, 0, "dig_site_inventory");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "dig_site_inventory");
    for targets in [vec![], permanent_target(opponent), permanent_target(land)] {
        assert!(e
            .apply_scenario_command(0, &cast_spell(slot, targets))
            .is_err());
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 0));
        assert!(e.state.stack.is_empty());
    }

    // Dig Site Inventory underfunded normal and flashback casts reject atomically.
    let mut e = engine(191_034_002);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "dig_site_inventory");
    let slot = hand_index_for_card(&e, 0, "dig_site_inventory");
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, permanent_target(own)))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert!(e.state.stack.is_empty());
    let mut e = engine(191_034_003);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_graveyard_card(&mut e, 0, "dig_site_inventory");
    assert!(e
        .apply_scenario_command(0, &flashback_cast(&e, card, permanent_target(own)))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());

    // Stale target fizzles, and a stale flashback spell is still exiled.
    let mut e = engine(191_034_004);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "hill_giant");
    inject_card_into_hand(&mut e, 0, "dig_site_inventory");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "dig_site_inventory");
    semantic::accepted(&mut e, 0, &cast_spell(slot, permanent_target(own)));
    move_permanent_to_graveyard(&mut e, 0, own);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bystander].counter_count(CounterKind::PlusOnePlusOne),
        0
    );
    assert!(!e.effective_has_keyword(bystander, Keyword::Vigilance));

    let mut e = engine(191_034_005);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_graveyard_card(&mut e, 0, "dig_site_inventory");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let back_cmd = flashback_cast(&e, card, permanent_target(own));
    semantic::accepted(&mut e, 0, &back_cmd);
    move_permanent_to_graveyard(&mut e, 0, own);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "a flashback spell is exiled even when its sole target is stale"
    );

    // Expunge's printed target filter and stale target.
    let mut e = engine(191_034_006);
    let black = inject_creature_on_battlefield(&mut e, 1, "scathe_zombies");
    let artifact_creature = inject_creature_on_battlefield(&mut e, 1, "ornithopter");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    let card = inject_card_into_hand(&mut e, 0, "expunge");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "expunge");
    for targets in [
        permanent_target(black),
        permanent_target(artifact_creature),
        permanent_target(land),
        player_target(1),
        vec![],
    ] {
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, targets))
                .is_err(),
            "Expunge requires a nonartifact, nonblack creature target"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 2));
        assert!(e.state.stack.is_empty());
    }

    let mut e = engine(191_034_007);
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "expunge");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "expunge");
    semantic::accepted(&mut e, 0, &cast_spell(slot, permanent_target(target)));
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());

    // Expunge cycling cost, reuse and foreign-player restriction.
    let mut e = engine(191_034_008);
    let card = inject_card_into_hand(&mut e, 0, "expunge");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(
        e.apply_scenario_command(0, &hand_ability_cmd(&e, card, 0))
            .is_err(),
        "Cycling {{2}} cannot be paid with one mana"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));

    let mut e = engine(191_034_009);
    let card = inject_card_into_hand(&mut e, 0, "expunge");
    give_mana(&mut e, 1, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    assert!(
        e.apply_scenario_command(1, &hand_ability_cmd(&e, card, 0))
            .is_err(),
        "another player cannot cycle the card in P0's hand"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 1), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());
    seat_on_top(&mut e, 0, &["grizzly_bears"]);
    e.apply_scenario_command(1, &pass())
        .expect("P1 passes priority back to P0");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability_cmd(&e, card, 0))
        .expect("P0 cycles Expunge");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    assert!(
        e.apply_scenario_command(0, &hand_ability_cmd(&e, card, 0))
            .is_err(),
        "a discarded card cannot cycle again from hand"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 2));
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Timeless Dragon: underfunded/foreign Plainscycling and Eternalize, and timing.
    let mut e = engine(191_034_010);
    let card = inject_card_into_hand(&mut e, 0, "timeless_dragon");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(
        e.apply_scenario_command(0, &hand_ability_cmd(&e, card, 0))
            .is_err(),
        "Plainscycling {{2}} cannot be paid with one mana"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));

    let mut e = engine(191_034_011);
    let card = inject_card_into_hand(&mut e, 0, "timeless_dragon");
    give_mana(&mut e, 1, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    assert!(
        e.apply_scenario_command(1, &hand_ability_cmd(&e, card, 0))
            .is_err(),
        "another player cannot cycle Timeless Dragon out of P0's hand"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 1), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());

    let mut e = engine(191_034_012);
    let card = inject_graveyard_card(&mut e, 0, "timeless_dragon");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 2));
    assert!(
        e.apply_scenario_command(0, &graveyard_ability_cmd(&e, card, 1))
            .is_err(),
        "Eternalize {{2}}{{W}}{{W}} cannot be paid with one white and two colorless"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 2));

    let mut e = engine(191_034_013);
    let card = inject_graveyard_card(&mut e, 0, "timeless_dragon");
    give_mana(&mut e, 1, mana(2, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    assert!(
        e.apply_scenario_command(1, &graveyard_ability_cmd(&e, card, 1))
            .is_err(),
        "another player cannot activate Eternalize on P0's graveyard card"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());

    // Eternalize only as a sorcery: rejected with a nonempty stack and outside own main.
    let mut e = engine(191_034_014);
    let card = inject_graveyard_card(&mut e, 0, "timeless_dragon");
    inject_card_into_hand(&mut e, 0, "divination");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "divination");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    give_mana(&mut e, 0, mana(2, 0, 0, 0, 0, 2));
    assert!(
        e.apply_scenario_command(0, &graveyard_ability_cmd(&e, card, 1))
            .is_err(),
        "Eternalize only as a sorcery cannot be activated with a spell on the stack"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.stack.len() == 1);

    let mut e = engine(191_034_015);
    let card = inject_graveyard_card(&mut e, 0, "timeless_dragon");
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    give_mana(&mut e, 0, mana(2, 0, 0, 0, 0, 2));
    assert!(
        e.apply_scenario_command(0, &graveyard_ability_cmd(&e, card, 1))
            .is_err(),
        "Eternalize only as a sorcery cannot be activated during the opponent's main phase"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
}

// ============================================================================
// Family 03: permanent ability compositions
// ============================================================================

#[test]
fn q191_canary_permanent_simplest_maro() {
    let mut e = engine(191_040_001);
    clear_hand_to_exile(&mut e, 0);
    for _ in 0..3 {
        inject_card_into_hand(&mut e, 0, "lightning_bolt");
    }
    let opponent_hand_before = e.state.players[1].hand.len();
    for _ in 0..5 {
        inject_card_into_hand(&mut e, 1, "forest");
    }
    let maro = inject_card_into_hand(&mut e, 0, "maro");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 2));
    let slot = hand_index_for_card(&e, 0, "maro");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{G}}{{G}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&maro].zone, Zone::Battlefield);
    let characteristics = e.characteristics(maro).expect("maro characteristics");
    assert_eq!(characteristics.colors, vec![Color::Green]);
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Elemental"));
    assert_eq!(
        (e.effective_power(maro), e.effective_toughness(maro)),
        (Some(3), Some(3)),
        "three cards in the controller's hand"
    );

    // The opponent's large hand does not affect the CDA.
    assert_eq!(e.state.players[1].hand.len(), opponent_hand_before + 5);
    assert_eq!(
        (e.effective_power(maro), e.effective_toughness(maro)),
        (Some(3), Some(3))
    );

    // Casting a card from hand shrinks Maro live; the third cast empties the hand and kills it.
    for expected_hand in [2_u32, 1] {
        give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
        let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
        semantic::accepted(&mut e, 0, &cast_spell(bolt_slot, player_target(1)));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(maro), e.effective_toughness(maro)),
            (Some(expected_hand), Some(expected_hand)),
            "the CDA reads the live hand size"
        );
    }
    assert_eq!(e.state.players[1].life, 14);
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(&mut e, 0, &cast_spell(bolt_slot, player_target(1)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&maro].zone,
        Zone::Graveyard,
        "with an empty hand Maro has 0 toughness and dies to state-based actions"
    );
    assert_eq!(e.state.players[1].life, 11);

    // Entering with an empty hand immediately fails the toughness check (2004-10-04 ruling).
    let mut e = engine(191_040_002);
    clear_hand_to_exile(&mut e, 0);
    let maro = inject_card_into_hand(&mut e, 0, "maro");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 2, 2));
    let slot = hand_index_for_card(&e, 0, "maro");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&maro].zone, Zone::Graveyard);
}

#[test]
fn q191_canary_permanent_hardest_skyclave_pick_axe() {
    let mut e = engine(191_041_001);
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let axe = cast_to_parked_etb(&mut e, "skyclave_pick-axe", mana(0, 0, 0, 0, 1, 0));
    let characteristics = e.characteristics(axe).expect("axe characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.has_type("Equipment"));
    assert_eq!(characteristics.colors, vec![Color::Green]);
    semantic::accepted(&mut e, 0, &choose_trigger_target(permanent_target(first)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&axe].attached_to,
        Some(AttachmentRecipient::Object(first)),
        "the entry trigger attaches without paying an equip cost"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));

    // Landfall: a land you control entering pumps the equipped creature +2/+2 until cleanup.
    ensure_in_hand(&mut e, 0, "forest");
    let land_slot = hand_index_for_card(&e, 0, "forest");
    semantic::accepted(&mut e, 0, &play_land(land_slot));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(4), Some(4)),
        "the equipped creature gets +2/+2"
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(2), Some(2)),
        "an unequipped creature is untouched"
    );

    // {2}{G}: move the Equipment; the bonus remains on the creature pumped at resolution.
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    apply_ability(&mut e, 0, axe, 0, permanent_target(second)).expect("activate Equip {2}{G}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}}{{G}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&axe].attached_to,
        Some(AttachmentRecipient::Object(second))
    );
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(4), Some(4)),
        "the prior landfall bonus stays on the creature it applied to"
    );
    assert_eq!(
        (e.effective_power(second), e.effective_toughness(second)),
        (Some(2), Some(2)),
        "re-equipping does not move the old pump to the new creature"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(first), e.effective_toughness(first)),
        (Some(2), Some(2)),
        "the pump expires at cleanup"
    );
}

#[test]
fn q191_permanent_abilities_kor_firewalker_protection_and_red_cast_trigger() {
    // Exact cast and printed protection quality.
    let mut e = engine(191_050_001);
    let walker = cast_to_battlefield(&mut e, "kor_firewalker", mana(2, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(walker), e.effective_toughness(walker)),
        (Some(2), Some(2))
    );
    let characteristics = e
        .characteristics(walker)
        .expect("firewalker characteristics");
    assert_eq!(characteristics.colors, vec![Color::White]);
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Kor"));
    assert!(characteristics.has_type("Soldier"));
    assert_eq!(
        characteristics.protections,
        [ProtectionQuality::Color(Color::Red)]
    );

    // A red source cannot target it.
    let walker = inject_creature_on_battlefield(&mut e, 0, "kor_firewalker");
    let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, permanent_target(walker)))
            .is_err(),
        "a red source cannot target a creature with protection from red"
    );
    assert_eq!(e.state.objects[&bolt].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(e.state.stack.is_empty());

    // Red damage is prevented; a nonprotected creature still takes the damage.
    let mut e = engine(191_050_002);
    let walker = inject_creature_on_battlefield(&mut e, 0, "kor_firewalker");
    let bystander = inject_creature_with_stats(&mut e, 0, "hill_giant", 3, 3);
    inject_card_into_hand(&mut e, 0, "pyroclasm");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "pyroclasm");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("red Pyroclasm triggers Kor Firewalker");
    assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the optional life gain");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&walker].damage, 0);
    assert_eq!(e.state.objects[&bystander].damage, 2);
    assert_eq!(e.state.objects[&walker].zone, Zone::Battlefield);

    // Own red spell triggers the optional gain, which resolves before that spell.
    let mut e = engine(191_050_003);
    inject_permanent_on_battlefield(&mut e, 0, "kor_firewalker");
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(&mut e, 0, &cast_spell(slot, player_target(1)));
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("optional gain choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
    assert_eq!(choice.deciding_player_id, 0);
    e.apply_scenario_command(0, &select_branch(0))
        .expect("choose to gain 1 life");
    assert_eq!(
        e.state.players[0].life, 21,
        "the trigger resolves before the red spell that caused it"
    );
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(
        e.state.stack.len(),
        1,
        "the red spell is still on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (21, 17));

    // Opponent's red spell triggers for the controller, and the gain may be declined.
    let mut e = engine(191_050_004);
    inject_permanent_on_battlefield(&mut e, 0, "kor_firewalker");
    inject_card_into_hand(&mut e, 1, "lightning_bolt");
    give_mana(&mut e, 1, mana(0, 0, 0, 1, 0, 0));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    let slot = hand_index_for_card(&e, 1, "lightning_bolt");
    semantic::accepted(&mut e, 1, &cast_spell(slot, player_target(0)));
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("opponent red spell creates the choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
    e.apply_scenario_command(0, &select_branch(0))
        .expect("P0 chooses to gain 1 life");
    assert_eq!(e.state.players[0].life, 21);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (18, 20));

    let mut e = engine(191_050_005);
    inject_permanent_on_battlefield(&mut e, 0, "kor_firewalker");
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(&mut e, 0, &cast_spell(slot, player_target(1)));
    pass_both_players_with_batch(&mut e);
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the optional life gain");
    assert_eq!(e.state.players[0].life, 20);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 17));

    // Non-red spells do not trigger the ability.
    let mut e = engine(191_050_006);
    inject_permanent_on_battlefield(&mut e, 0, "kor_firewalker");
    inject_card_into_hand(&mut e, 0, "divination");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "divination");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    pass_both_players_with_batch(&mut e);
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.players[0].life, 20);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
}

#[test]
fn q191_permanent_abilities_sonic_screwdriver_activated_abilities() {
    let mut e = engine(191_052_001);
    let screwdriver = cast_to_battlefield(&mut e, "sonic_screwdriver", mana(0, 0, 0, 0, 0, 3));
    let characteristics = e
        .characteristics(screwdriver)
        .expect("screwdriver characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert!(characteristics.colors.is_empty());
    assert_eq!(
        (
            e.effective_power(screwdriver),
            e.effective_toughness(screwdriver)
        ),
        (None, None)
    );

    // {T}: Add one mana of any color, resolving immediately without the stack.
    for option in 0u32..5 {
        let mut command = activate_ability_for(&e, screwdriver, 0, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
            unreachable!()
        };
        ability.mana_option_index = option;
        e.apply_scenario_command(0, &command)
            .expect("activate the chosen mana option");
        let mut expected = [0u32; 6];
        expected[option as usize] = 1;
        assert_eq!(
            pool(&e, 0),
            (
                expected[0],
                expected[1],
                expected[2],
                expected[3],
                expected[4],
                expected[5]
            )
        );
        assert!(e.state.objects[&screwdriver].tapped);
        assert!(e.state.stack.is_empty());
        e.state.players[0].mana_pool = Default::default();
        e.state.objects.get_mut(&screwdriver).unwrap().tapped = false;
        e.initial_response_batch();
    }

    // {1}, {T}: Untap another target artifact.
    let mut e = engine(191_052_002);
    let screwdriver = inject_permanent_on_battlefield(&mut e, 0, "sonic_screwdriver");
    let other_artifact = inject_permanent_on_battlefield(&mut e, 1, "voltaic_key");
    let nonartifact = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state.objects.get_mut(&other_artifact).unwrap().tapped = true;
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    for illegal in [screwdriver, nonartifact] {
        assert!(
            apply_ability(&mut e, 0, screwdriver, 1, permanent_target(illegal)).is_err(),
            "the untap target must be another artifact"
        );
        assert!(!e.state.objects[&screwdriver].tapped);
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    }
    apply_ability(&mut e, 0, screwdriver, 1, permanent_target(other_artifact))
        .expect("untap another artifact");
    assert!(e.state.objects[&screwdriver].tapped);
    assert!(
        e.state.objects[&other_artifact].tapped,
        "untap waits for resolution"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(!e.state.objects[&other_artifact].tapped);

    // A stale untap target fizzles while the activation costs stay paid.
    let mut e = engine(191_052_007);
    let screwdriver = inject_permanent_on_battlefield(&mut e, 0, "sonic_screwdriver");
    let doomed = inject_permanent_on_battlefield(&mut e, 1, "voltaic_key");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, screwdriver, 1, permanent_target(doomed))
        .expect("activate untap on a legal artifact");
    move_permanent_to_graveyard(&mut e, 1, doomed);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&doomed].zone, Zone::Graveyard);
    assert!(e.state.objects[&screwdriver].tapped);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // Tapped source cannot also pay the scry or evasion tap cost.
    let mut e = engine(191_052_002);
    let screwdriver = inject_permanent_on_battlefield(&mut e, 0, "sonic_screwdriver");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    e.state.objects.get_mut(&screwdriver).unwrap().tapped = true;
    e.initial_response_batch();
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, screwdriver, 2, vec![]).is_err(),
        "a tapped source cannot activate the scry ability"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());

    // {2}, {T}: Scry 1 is private and moves the chosen top card to the bottom.
    let mut e = engine(191_052_003);
    let screwdriver = inject_permanent_on_battlefield(&mut e, 0, "sonic_screwdriver");
    let top = seat_on_top(
        &mut e,
        0,
        &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, screwdriver, 2, vec![]).expect("activate Scry 1");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    assert!(e.state.objects[&screwdriver].tapped);
    let batch = resolve_top_stack(&mut e);
    let choice = find_resolution_choice(&batch).expect("Scry 1 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, top[..1]);
    assert!(choice.public_reveal.is_none());
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the looked-at card on the bottom");
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(e.state.players[0].library.back(), Some(&top[0]));

    // {3}, {T}: Target creature can't be blocked this turn.
    let mut e = engine(191_052_004);
    let screwdriver = inject_permanent_on_battlefield(&mut e, 0, "sonic_screwdriver");
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    apply_ability(&mut e, 0, screwdriver, 3, permanent_target(attacker))
        .expect("activate the evasion ability");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{3}} cost");
    resolve_entire_stack_two_player(&mut e);
    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("attack with the target creature");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
    let legal_pairs = e.initial_response_batch().legal_by_player[&1]
        .legal_block_pairs
        .clone();
    assert!(legal_pairs.iter().all(|pair| pair.attacker_id != attacker));
    assert!(e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .is_err());

    // Foreign controller cannot activate any ability; underfunded activations reject atomically.
    let mut e = engine(191_052_005);
    let screwdriver = inject_permanent_on_battlefield(&mut e, 0, "sonic_screwdriver");
    let other_artifact = inject_permanent_on_battlefield(&mut e, 1, "voltaic_key");
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 1, mana(0, 0, 0, 0, 0, 6));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    for (ability, targets) in [
        (0u32, vec![]),
        (1, permanent_target(other_artifact)),
        (2, vec![]),
        (3, permanent_target(creature)),
    ] {
        assert!(
            apply_ability(&mut e, 1, screwdriver, ability, targets).is_err(),
            "P1 cannot activate P0's Sonic Screwdriver ability {ability}"
        );
        assert_eq!(pool(&e, 1), (0, 0, 0, 0, 0, 6));
        assert!(!e.state.objects[&screwdriver].tapped);
        assert!(e.state.stack.is_empty());
    }

    let mut e = engine(191_052_006);
    let screwdriver = inject_permanent_on_battlefield(&mut e, 0, "sonic_screwdriver");
    let other_artifact = inject_permanent_on_battlefield(&mut e, 1, "voltaic_key");
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    for (ability, targets, insufficient) in [
        (1u32, permanent_target(other_artifact), 0u32),
        (2, vec![], 1),
        (3, permanent_target(creature), 2),
    ] {
        e.state.players[0].mana_pool = Default::default();
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, insufficient));
        let before = pool(&e, 0);
        assert!(
            apply_ability(&mut e, 0, screwdriver, ability, targets).is_err(),
            "ability {ability} rejects insufficient mana"
        );
        assert_eq!(pool(&e, 0), before);
        assert!(!e.state.objects[&screwdriver].tapped);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q191_permanent_abilities_skyclave_pick_axe_rulings_and_rejections() {
    // Entry trigger rejects an opponent's creature and a stale target leaves the Equipment unattached.
    let mut e = engine(191_053_001);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let axe = cast_to_parked_etb(&mut e, "skyclave_pick-axe", mana(0, 0, 0, 0, 1, 0));
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(permanent_target(opposing)))
            .is_err(),
        "the entry trigger targets only a creature you control"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    semantic::accepted(&mut e, 0, &choose_trigger_target(permanent_target(own)));
    move_permanent_to_graveyard(&mut e, 0, own);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&axe].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&axe].attached_to, None,
        "a stale entry target leaves the Equipment unattached"
    );

    // No equipped creature at landfall resolution: no creature receives a bonus.
    let mut e = engine(191_053_002);
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_permanent_on_battlefield(&mut e, 0, "skyclave_pick-axe");
    ensure_in_hand(&mut e, 0, "forest");
    let land_slot = hand_index_for_card(&e, 0, "forest");
    semantic::accepted(&mut e, 0, &play_land(land_slot));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(2), Some(2)),
        "an unattached Equipment pumps no creature"
    );

    // An opponent's land entering does not trigger your landfall.
    let mut e = engine(191_053_003);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let axe = cast_to_parked_etb(&mut e, "skyclave_pick-axe", mana(0, 0, 0, 0, 1, 0));
    semantic::accepted(&mut e, 0, &choose_trigger_target(permanent_target(own)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&axe].attached_to,
        Some(AttachmentRecipient::Object(own))
    );
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    assert_eq!(e.state.active_player_id(), 1);
    ensure_in_hand(&mut e, 1, "island");
    let land_slot = hand_index_for_card(&e, 1, "island");
    semantic::accepted(&mut e, 1, &play_land(land_slot));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "an opponent's land does not trigger Skyclave Pick-Axe's landfall"
    );

    // Equip only as a sorcery: rejected with a nonempty stack and by a foreign player;
    // wrong target types and underfunded cost reject atomically.
    let mut e = engine(191_053_004);
    let axe = inject_permanent_on_battlefield(&mut e, 0, "skyclave_pick-axe");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(&mut e, 0, &cast_spell(bolt_slot, player_target(1)));
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    assert!(
        apply_ability(&mut e, 0, axe, 0, permanent_target(own)).is_err(),
        "Equip only as a sorcery cannot be activated with a nonempty stack"
    );
    assert_eq!(e.state.objects[&axe].attached_to, None);
    resolve_entire_stack_two_player(&mut e);

    for targets in [vec![], permanent_target(opposing), permanent_target(land)] {
        assert!(
            apply_ability(&mut e, 0, axe, 0, targets).is_err(),
            "Equip requires a creature you control"
        );
        assert_eq!(e.state.objects[&axe].attached_to, None);
    }
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 2));
    assert!(e.state.stack.is_empty());

    let mut e = engine(191_053_005);
    let axe = inject_permanent_on_battlefield(&mut e, 0, "skyclave_pick-axe");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    assert!(
        apply_ability(&mut e, 0, axe, 0, permanent_target(own)).is_err(),
        "one colorless short of the {{2}}{{G}} equip cost"
    );
    assert_eq!(e.state.objects[&axe].attached_to, None);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 1));
    assert!(e.state.stack.is_empty());

    let mut e = engine(191_053_006);
    let axe = inject_permanent_on_battlefield(&mut e, 0, "skyclave_pick-axe");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 1, mana(0, 0, 0, 0, 1, 2));
    e.apply_scenario_command(0, &pass())
        .expect("P0 passes priority to P1");
    assert!(
        apply_ability(&mut e, 1, axe, 0, permanent_target(own)).is_err(),
        "only the controller may activate Equip"
    );
    assert_eq!(e.state.objects[&axe].attached_to, None);
    assert_eq!(pool(&e, 1), (0, 0, 0, 0, 1, 2));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q191_all_cards_reject_underfunded_casts_atomically() {
    let cases = [
        ("common_bond", mana(1, 0, 0, 0, 1, 1)),
        ("gone_missing", mana(0, 1, 0, 0, 0, 4)),
        ("hearts_on_fire", mana(0, 0, 0, 1, 0, 1)),
        ("rain_of_thorns", mana(0, 0, 0, 0, 2, 4)),
        ("reverberate", mana(0, 0, 0, 2, 0, 0)),
        ("dig_site_inventory", mana(1, 0, 0, 0, 0, 0)),
        ("expunge", mana(0, 0, 1, 0, 0, 2)),
        ("radstorm", mana(0, 1, 0, 0, 0, 3)),
        ("timeless_dragon", mana(2, 0, 0, 0, 0, 3)),
        ("kor_firewalker", mana(2, 0, 0, 0, 0, 0)),
        ("maro", mana(0, 0, 0, 0, 2, 2)),
        ("skyclave_pick-axe", mana(0, 0, 0, 0, 1, 0)),
        ("sonic_screwdriver", mana(0, 0, 0, 0, 0, 3)),
    ];
    for (index, (card, payment)) in cases.into_iter().enumerate() {
        let mut e = engine(191_110_000 + index as u64);
        let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let opposing_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let opposing_artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
        let mut stack_before = 0usize;
        if card == "reverberate" {
            inject_card_into_hand(&mut e, 0, "lightning_bolt");
            give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
            let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
            semantic::accepted(&mut e, 0, &cast_spell(bolt_slot, player_target(1)));
            stack_before = e.state.stack.len();
            assert_eq!(stack_before, 1);
        }
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, underfunded(payment));
        let before_pool = pool(&e, 0);
        let before_life = (e.state.players[0].life, e.state.players[1].life);
        let before_graveyard = (
            e.state.players[0].graveyard.len(),
            e.state.players[1].graveyard.len(),
        );
        let slot = hand_index_for_card(&e, 0, card);
        let command = match card {
            "common_bond" => cast_spell(
                slot,
                vec![target_in_group(own_bear, 0), target_in_group(own_bear, 1)],
            ),
            "gone_missing" => cast_spell(slot, permanent_target(opposing_artifact)),
            "hearts_on_fire" => cast_spell(slot, permanent_target(own_bear)),
            "rain_of_thorns" => {
                cast_modal_spell(slot, vec![(0, permanent_target(opposing_artifact))])
            }
            "reverberate" => {
                let spell_id = e.state.stack.last().expect("bolt on stack").id;
                cast_spell(slot, stack_target(spell_id))
            }
            "dig_site_inventory" => cast_spell(slot, permanent_target(own_bear)),
            "expunge" => cast_spell(slot, permanent_target(opposing_bear)),
            _ => cast_spell(slot, vec![]),
        };
        assert!(
            e.apply_scenario_command(0, &command).is_err(),
            "{card}: underfunded cast must be rejected atomically"
        );
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        assert_eq!(pool(&e, 0), before_pool, "{card}: no mana spent");
        assert_eq!(
            e.state.stack.len(),
            stack_before,
            "{card}: no stack item added"
        );
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            before_life,
            "{card}: life totals preserved"
        );
        assert_eq!(
            (
                e.state.players[0].graveyard.len(),
                e.state.players[1].graveyard.len()
            ),
            before_graveyard,
            "{card}: graveyards preserved"
        );
        assert_eq!(e.state.objects[&own_bear].zone, Zone::Battlefield, "{card}");
        assert_eq!(
            e.state.objects[&opposing_bear].zone,
            Zone::Battlefield,
            "{card}"
        );
        assert_eq!(
            e.state.objects[&opposing_artifact].zone,
            Zone::Battlefield,
            "{card}"
        );
    }
}
