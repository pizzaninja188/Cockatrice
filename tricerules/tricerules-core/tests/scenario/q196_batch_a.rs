//! Actual-card scenarios for the queue-v196 three-family batch.
//!
//! * `q196-01-adventure-utility-spells`: Blessed Hippogriff // Tyr's Blessing,
//!   Young Blue Dragon // Sand Augury, Young Red Dragon // Bathe in Gold.
//! * `q196-02-shrink-pump-permanents`: Flowstone Embrace, Flowstone Hellion,
//!   Storm God's Oracle.
//! * `q196-03-cost-reduction-compositions`: Wizard's Lightning, Venom's Hunger,
//!   Revoke Demise, Gearseeker Serpent, Slag Strider.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules consequence,
//! never a value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    BlockPair, CastMethod, CastSpell, ChoiceKind, ChooseTriggerTarget, RuledCommand,
    SubmitResolutionChoice, TargetRef, TargetRefKind,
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
    let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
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

fn permanent_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn graveyard_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Graveyard as i32,
        group_index: 0,
        ..Default::default()
    }]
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

fn cast_to_battlefield(e: &mut GameEngine, player: usize, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, player, card);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card);
    e.apply_scenario_command(pid(e, player), &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("{card}: cast rejected: {error:?}"));
    assert_eq!(
        pool(e, player),
        (0, 0, 0, 0, 0, 0),
        "{card}: exact printed cast cost"
    );
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolves onto the battlefield"
    );
    card_oid
}

fn assert_adventure_exile_permission(e: &mut GameEngine, card_id: &str, face_name: &str) -> u32 {
    let card = e.state.players[0]
        .exile
        .iter()
        .copied()
        .find(|&object| e.state.objects[&object].card_id == card_id)
        .unwrap_or_else(|| panic!("{card_id}: not in exile"));
    assert!(
        e.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .any(|action| action.object_id == card && action.card_name == face_name),
        "{card_id}: missing the Adventure creature cast permission"
    );
    card
}

fn cast_creature_from_adventure_exile(e: &mut GameEngine, card_id: &str, face_name: &str) -> u32 {
    let action = e.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.card_name == face_name)
        .unwrap_or_else(|| panic!("{card_id}: Adventure exile action"))
        .clone();
    let cast = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(exile_cast_source(
                action.object_id,
                e.state.zone_change_generation[&action.object_id],
            )),
            face_index: 0,
            casting_permission_id: action.casting_permission_id,
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &cast)
        .expect("cast the creature from Adventure exile");
    resolve_entire_stack_two_player(e);
    action.object_id
}

// ============================================================================
// Family 01 canaries: Adventure utility spells
// ============================================================================

#[test]
fn q196_canary_adventure_simplest_young_red_dragon() {
    let mut e = engine(196_010_001);
    let p0 = pid(&e, 0);
    let card = inject_card_into_hand(&mut e, 0, "young_red_dragon_bathe_in_gold");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "young_red_dragon_bathe_in_gold");
    e.apply_scenario_command(p0, &cast_spell_face(slot, vec![], 1))
        .expect("cast Bathe in Gold for {1}{R}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}}{{R}}");
    assert_eq!(
        battlefield_token_oids(&e, 0, "treasure").len(),
        1,
        "exactly one Treasure token for the controller"
    );
    assert!(
        battlefield_token_oids(&e, 1, "treasure").is_empty(),
        "the opponent creates no Treasure"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert_adventure_exile_permission(&mut e, "young_red_dragon_bathe_in_gold", "Young Red Dragon");

    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 3));
    let creature = cast_creature_from_adventure_exile(
        &mut e,
        "young_red_dragon_bathe_in_gold",
        "Young Red Dragon",
    );
    assert_eq!(creature, card);
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(3), Some(2)),
        "printed 3/2 Dragon body"
    );
    assert!(e.effective_has_keyword(creature, Keyword::Flying));
}

#[test]
fn q196_canary_adventure_hardest_blessed_hippogriff() {
    let mut e = engine(196_010_002);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "blessed_hippogriff_tyrs_blessing");
    give_mana(&mut e, p0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "blessed_hippogriff_tyrs_blessing");
    e.apply_scenario_command(p0, &cast_spell_face(slot, permanent_target(target), 1))
        .expect("cast Tyr's Blessing for {W}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(
        e.effective_has_keyword(target, Keyword::Indestructible),
        "Tyr's Blessing grants indestructible until end of turn"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert_adventure_exile_permission(
        &mut e,
        "blessed_hippogriff_tyrs_blessing",
        "Blessed Hippogriff",
    );

    give_mana(&mut e, p0, mana(1, 0, 0, 0, 0, 3));
    let creature = cast_creature_from_adventure_exile(
        &mut e,
        "blessed_hippogriff_tyrs_blessing",
        "Blessed Hippogriff",
    );
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(creature), e.effective_toughness(creature)),
        (Some(2), Some(3)),
        "printed 2/3 Hippogriff body"
    );
    assert!(e.effective_has_keyword(creature, Keyword::Flying));
}

// ============================================================================
// Family 02 canaries: shrink-pump permanents
// ============================================================================

#[test]
fn q196_canary_shrink_simplest_flowstone_hellion() {
    let mut e = engine(196_020_001);
    let p0 = pid(&e, 0);
    let hellion = cast_to_battlefield(&mut e, 0, "flowstone_hellion", mana(0, 0, 0, 1, 0, 4));
    assert_eq!(
        (e.effective_power(hellion), e.effective_toughness(hellion)),
        (Some(3), Some(3)),
        "printed 3/3 body"
    );
    assert!(e.effective_has_keyword(hellion, Keyword::Haste));

    e.apply_scenario_command(p0, &activate_ability_for(&e, hellion, 0, vec![]))
        .expect("activate {0}: +1/-1");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 0),
        "{{0}} activation spends no mana"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(hellion), e.effective_toughness(hellion)),
        (Some(4), Some(2)),
        "printed +1/-1 pump"
    );
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(hellion), e.effective_toughness(hellion)),
        (Some(3), Some(3)),
        "until-end-of-turn pump expires at cleanup"
    );
}

#[test]
fn q196_canary_shrink_hardest_storm_gods_oracle() {
    let mut e = engine(196_020_002);
    let p0 = pid(&e, 0);
    let oracle = cast_to_battlefield(&mut e, 0, "storm_gods_oracle", mana(0, 1, 0, 1, 0, 1));
    assert_eq!(
        (e.effective_power(oracle), e.effective_toughness(oracle)),
        (Some(1), Some(3)),
        "printed 1/3 Enchantment Creature"
    );
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    e.apply_scenario_command(p0, &activate_ability_for(&e, oracle, 0, vec![]))
        .expect("activate {1}: +1/-1");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(oracle), e.effective_toughness(oracle)),
        (Some(2), Some(2)),
        "printed +1/-1 pump"
    );

    // Two more activations take toughness to zero; the dies trigger deals 3 damage.
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 2));
    for _ in 0..2 {
        e.apply_scenario_command(p0, &activate_ability_for(&e, oracle, 0, vec![]))
            .expect("activate {1}: +1/-1");
        resolve_entire_stack_two_player(&mut e);
    }
    assert_eq!(
        e.state.objects[&oracle].zone,
        Zone::Graveyard,
        "zero toughness sends the Oracle to the graveyard"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the dies trigger waits for its target"
    );
    e.apply_scenario_command(p0, &choose_trigger_target(player_target(pid(&e, 1))))
        .expect("choose the opposing player");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "exactly 3 damage");
    assert_eq!(e.state.players[0].life, 20, "controller untouched");
}

// ============================================================================
// Family 03 canaries: cost-reduction compositions
// ============================================================================

#[test]
fn q196_canary_cost_simplest_wizards_lightning() {
    let mut e = engine(196_030_001);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    inject_card_into_hand(&mut e, 0, "wizards_lightning");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&e, 0, "wizards_lightning");
    e.apply_scenario_command(p0, &cast_spell(slot, player_target(p1)))
        .expect("cast Wizard's Lightning for {2}{R} without a Wizard");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "exactly 3 damage");

    let mut e = engine(196_030_002);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    inject_permanent_on_battlefield(&mut e, 0, "academy_journeymage");
    inject_card_into_hand(&mut e, 0, "wizards_lightning");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "wizards_lightning");
    e.apply_scenario_command(p0, &cast_spell(slot, player_target(p1)))
        .expect("a controlled Wizard reduces the cost to {R}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "exactly 3 damage");
}

#[test]
fn q196_canary_cost_hardest_revoke_demise() {
    let mut e = engine(196_030_003);
    let p0 = pid(&e, 0);
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "revoke_demise");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "revoke_demise");
    e.apply_scenario_command(p0, &cast_spell(slot, graveyard_target(bear)))
        .expect("a mana-value-2 creature target reduces Revoke Demise to {2}{B}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "the targeted creature card returns to the battlefield"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "printed Grizzly Bears body"
    );
    assert_eq!(e.state.players[0].life, 22, "you gain exactly 2 life");
    assert_eq!(e.state.players[1].life, 20, "opponent untouched");
}

// ============================================================================
// Shared scenario helpers for the full queue-v196 family coverage
// ============================================================================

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

fn put_ready(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    move_ready_to_battlefield(e, player, card)
}

fn submit_pending_resolution_choice(e: &GameEngine, chosen: Vec<u32>) -> RuledCommand {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("pending resolution choice");
    let prompt = pending.resolution_prompt_id.get();
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: prompt,
            chosen_object_ids: chosen,
            ..Default::default()
        })),
    }
}

fn cast_spell_with_mana(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card_oid = inject_card_into_hand(e, player, card);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card);
    e.apply_scenario_command(pid(e, player), &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{card}: cast rejected: {error:?}"));
    assert_eq!(
        pool(e, player),
        (0, 0, 0, 0, 0, 0),
        "{card}: exact printed cast cost"
    );
    card_oid
}

fn kill_with_murder(e: &mut GameEngine, caster: usize, source: u32) {
    inject_card_into_hand(e, caster, "murder");
    give_mana(e, pid(e, caster), mana(0, 0, 2, 0, 0, 1));
    let murder = hand_index_for_card(e, caster, "murder");
    e.apply_scenario_command(
        pid(e, caster),
        &cast_spell(murder, permanent_target(source)),
    )
    .expect("cast Murder");
    resolve_entire_stack_two_player(e);
}

fn advance_to_next_own_turn(e: &mut GameEngine) {
    let p0 = pid(e, 0);
    let p1 = pid(e, 1);
    end_active_turn(e, p0);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p1, "opponent turn");
    end_active_turn(e, p1);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p0, "own next turn");
}

fn advance_to_next_turn_main1(e: &mut GameEngine) {
    let starting_turn = e.state.turn_instance;
    for _ in 0..600 {
        if e.state.turn_instance > starting_turn && e.state.turn_step == TurnStep::Main1 {
            return;
        }
        resolve_cleanup_discards_if_any(e);
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass priority through the turn");
    }
    panic!("turn did not advance to the next main phase");
}

fn advance_to_declare_attackers_without_injection(e: &mut GameEngine) {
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

fn declare_attacker(e: &mut GameEngine, active: usize, attacker: u32) {
    let ap = pid(e, active);
    let dp = pid(e, 1 - active);
    e.apply_scenario_command(ap, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(ap, &pass())
        .expect("active pass in beginning of combat");
    e.apply_scenario_command(dp, &pass())
        .expect("defender pass in beginning of combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(ap, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
}

fn reach_blockers(e: &mut GameEngine, active: usize, attacker: u32) {
    declare_attacker(e, active, attacker);
    let ap = pid(e, active);
    let dp = pid(e, 1 - active);
    e.apply_scenario_command(ap, &pass())
        .expect("active pass after attackers");
    e.apply_scenario_command(dp, &pass())
        .expect("defender pass to blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
}

fn with_costs(
    e: &GameEngine,
    source: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
    cost_selections: Vec<tricerules_proto::ruled::v1::CostSelection>,
) -> RuledCommand {
    let mut command = activate_ability_for(e, source, ability_index, targets);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!();
    };
    activation.cost_selections = cost_selections;
    command
}

fn move_graveyard_card_to_exile(e: &mut GameEngine, owner: usize, oid: u32) {
    e.state.players[owner]
        .graveyard
        .retain(|candidate| *candidate != oid);
    e.state.players[owner].exile.push(oid);
    e.state.objects.get_mut(&oid).expect("graveyard card").zone = Zone::Exile;
    *e.state.zone_change_generation.entry(oid).or_default() += 1;
}

// ============================================================================
// Family 01: Adventure utility spells (full coverage)
// ============================================================================

#[test]
fn q196_adventure_cards_cast_with_exact_characteristics() {
    struct Case {
        id: &'static str,
        mana: ManaGift,
        body: (u32, u32),
        subtype: &'static str,
        color: tricerules_cards::Color,
    }
    let cases = [
        Case {
            id: "blessed_hippogriff_tyrs_blessing",
            mana: mana(1, 0, 0, 0, 0, 3),
            body: (2, 3),
            subtype: "Hippogriff",
            color: tricerules_cards::Color::White,
        },
        Case {
            id: "young_blue_dragon_sand_augury",
            mana: mana(0, 1, 0, 0, 0, 4),
            body: (3, 3),
            subtype: "Dragon",
            color: tricerules_cards::Color::Blue,
        },
        Case {
            id: "young_red_dragon_bathe_in_gold",
            mana: mana(0, 0, 0, 1, 0, 3),
            body: (3, 2),
            subtype: "Dragon",
            color: tricerules_cards::Color::Red,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(196_011_000 + index as u64);
        let p0 = pid(&e, 0);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, p0, case.mana);
        let slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(p0, &cast_spell_face(slot, vec![], 0))
            .unwrap_or_else(|error| panic!("{}: cast front face: {error:?}", case.id));
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: exact front cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        let characteristics = e.characteristics(card).expect("front characteristics");
        assert!(characteristics.is_creature(), "{}", case.id);
        assert!(characteristics.has_type(case.subtype), "{}", case.id);
        assert_eq!(
            (characteristics.power, characteristics.toughness),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert_eq!(characteristics.colors, [case.color], "{}: color", case.id);
        assert!(
            e.effective_has_keyword(card, Keyword::Flying),
            "{}: printed Flying",
            case.id
        );
    }
}

#[test]
fn q196_young_blue_dragon_sand_augury_scries_then_draws() {
    for bottom in [false, true] {
        let mut e = engine(196_012_000 + u64::from(bottom));
        let p0 = pid(&e, 0);
        let top = seat_on_top(&mut e, 0, &["grizzly_bears", "storm_crow", "hill_giant"]);
        let opponent_hand_before = e.state.players[1].hand.len();
        let opponent_library_before = e.state.players[1].library.len();
        let card = inject_card_into_hand(&mut e, 0, "young_blue_dragon_sand_augury");
        give_mana(&mut e, p0, mana(0, 1, 0, 0, 0, 1));
        let slot = hand_index_for_card(&e, 0, "young_blue_dragon_sand_augury");
        e.apply_scenario_command(p0, &cast_spell_face(slot, vec![], 1))
            .expect("cast Sand Augury for {1}{U}");
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}}{{U}}");
        let hand_after_cast = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.clone();
        let batch = pass_both_players_with_batch(&mut e);
        let choice = find_resolution_choice(&batch).expect("Sand Augury parks its Scry choice");
        assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
        assert_eq!(choice.deciding_player_id, p0, "only the caster scries");
        assert_eq!((choice.min, choice.max), (0, 1));
        assert_eq!(choice.candidate_object_ids, vec![top[0]]);
        assert!(choice.public_reveal.is_none(), "Scry stays private");
        assert_eq!(e.state.players[0].library, library_before);
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_after_cast,
            "no draw yet"
        );
        assert!(e.state.pending_resolution.is_some());

        // The wrong player and non-offered candidate are rejected without moving cards.
        let wrong_player = submit_pending_resolution_choice(&e, vec![top[0]]);
        assert!(e.apply_scenario_command(pid(&e, 1), &wrong_player).is_err());
        let invalid = submit_pending_resolution_choice(&e, vec![top[1]]);
        assert!(e.apply_scenario_command(p0, &invalid).is_err());
        assert_eq!(e.state.players[0].library, library_before);
        assert_eq!(e.state.players[0].hand.len(), hand_after_cast);

        let selected = if bottom { vec![top[0]] } else { vec![] };
        let answer = submit_pending_resolution_choice(&e, selected);
        e.apply_scenario_command(p0, &answer)
            .expect("complete the private Scry choice");
        assert!(e.state.pending_resolution.is_none());
        assert!(e.state.stack.is_empty());
        assert_eq!(e.state.players[0].hand.len(), hand_after_cast + 1);
        if bottom {
            assert!(
                e.state.players[0].hand.contains(&top[1]),
                "bottom branch draws the next card"
            );
            assert_eq!(e.state.players[0].library.back(), Some(&top[0]));
        } else {
            assert!(
                e.state.players[0].hand.contains(&top[0]),
                "keep branch draws the scried top card"
            );
        }
        assert_eq!(e.state.players[1].hand.len(), opponent_hand_before);
        assert_eq!(e.state.players[1].library.len(), opponent_library_before);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
        assert_eq!(e.state.objects[&card].zone, Zone::Exile);
        assert_adventure_exile_permission(
            &mut e,
            "young_blue_dragon_sand_augury",
            "Young Blue Dragon",
        );
        give_mana(&mut e, p0, mana(0, 1, 0, 0, 0, 4));
        let creature = cast_creature_from_adventure_exile(
            &mut e,
            "young_blue_dragon_sand_augury",
            "Young Blue Dragon",
        );
        assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(3), Some(3)),
            "printed 3/3 body"
        );
        assert!(e.effective_has_keyword(creature, Keyword::Flying));
    }
}

#[test]
fn q196_blessed_hippogriff_indestructible_attack_trigger_and_expiry() {
    // Indestructible prevents a destroy effect until cleanup; the target then dies to a second.
    let mut e = engine(196_013_001);
    let p0 = pid(&e, 0);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "blessed_hippogriff_tyrs_blessing");
    give_mana(&mut e, p0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "blessed_hippogriff_tyrs_blessing");
    e.apply_scenario_command(p0, &cast_spell_face(slot, permanent_target(bear), 1))
        .expect("cast Tyr's Blessing for {W}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(bear, Keyword::Indestructible));
    kill_with_murder(&mut e, 0, bear);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "indestructible prevents the destroy effect"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    advance_to_next_own_turn(&mut e);
    assert!(!e.effective_has_keyword(bear, Keyword::Indestructible));
    kill_with_murder(&mut e, 0, bear);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Graveyard,
        "the keyword has expired at cleanup"
    );

    // Target scope: only a creature is legal for Tyr's Blessing.
    let mut e = engine(196_013_002);
    let p0 = pid(&e, 0);
    inject_card_into_hand(&mut e, 0, "blessed_hippogriff_tyrs_blessing");
    give_mana(&mut e, p0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "blessed_hippogriff_tyrs_blessing");
    let card = e.state.players[0].hand[slot];
    let forest = inject_permanent_on_battlefield(&mut e, 0, "forest");
    assert!(e
        .apply_scenario_command(p0, &cast_spell_face(slot, player_target(pid(&e, 1)), 1))
        .is_err());
    assert!(e
        .apply_scenario_command(p0, &cast_spell_face(slot, permanent_target(forest), 1))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());

    // A target that leaves before resolution fizzles, is not exiled, and creates no permission.
    let mut e = engine(196_013_003);
    let p0 = pid(&e, 0);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "blessed_hippogriff_tyrs_blessing");
    give_mana(&mut e, p0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "blessed_hippogriff_tyrs_blessing");
    let card = e.state.players[0].hand[slot];
    e.apply_scenario_command(p0, &cast_spell_face(slot, permanent_target(bear), 1))
        .expect("cast Tyr's Blessing");
    move_permanent_to_graveyard(&mut e, 0, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.players[0].exile.is_empty());
    assert!(e.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .all(|action| action.object_id != card));
    assert!(e.state.stack.is_empty());

    // Attack trigger: only another attacking creature without flying is a legal target.
    let mut e = engine(196_013_010);
    let hippo = put_ready(&mut e, 0, "blessed_hippogriff_tyrs_blessing");
    let ground = put_ready(&mut e, 0, "grizzly_bears");
    let flying = put_ready(&mut e, 0, "storm_crow");
    let idle = put_ready(&mut e, 0, "hill_giant");
    let opponent = put_ready(&mut e, 1, "grizzly_bears");
    advance_to_declare_attackers_without_injection(&mut e);
    let batch = e
        .apply_scenario_command(0, &declare_attackers(vec![hippo, ground, flying]))
        .expect("declare attackers");
    assert_eq!(e.state.pending_triggers.len(), 1);
    let targets = batch.legal_by_player[&0]
        .valid_targets_by_ability
        .get(&((hippo as u64) << 32))
        .expect("attack trigger target set");
    assert_eq!(targets.groups[0].valid_permanent_ids, vec![ground]);
    for invalid in [hippo, flying, idle, opponent] {
        assert!(
            e.apply_scenario_command(0, &choose_trigger_target(permanent_target(invalid)))
                .is_err(),
            "invalid attack-trigger target {invalid} must be rejected"
        );
    }
    assert!(e
        .apply_scenario_command(0, &choose_trigger_target(player_target(pid(&e, 1))))
        .is_err());
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(permanent_target(ground)))
        .expect("choose the attacking ground creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(ground, Keyword::Flying));
    assert!(!e.effective_has_keyword(idle, Keyword::Flying));
    assert!(!e.effective_has_keyword(opponent, Keyword::Flying));
    advance_to_next_turn_main1(&mut e);
    assert!(
        !e.effective_has_keyword(ground, Keyword::Flying),
        "granted Flying expires at cleanup"
    );

    // The attack trigger does not fire when Blessed Hippogriff is not attacking.
    let mut e = engine(196_013_020);
    let hippo = put_ready(&mut e, 0, "blessed_hippogriff_tyrs_blessing");
    assert_eq!(e.state.objects[&hippo].zone, Zone::Battlefield);
    let ground = put_ready(&mut e, 0, "grizzly_bears");
    advance_to_declare_attackers_without_injection(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![ground]))
        .expect("declare another attacker");
    assert!(
        e.state.pending_triggers.is_empty(),
        "no attack trigger without Blessed Hippogriff attacking"
    );
}

#[test]
fn q196_young_red_dragon_bathe_in_gold_and_cannot_block() {
    // Combat restriction: Young Red Dragon cannot be declared as a blocker; another creature can.
    let mut e = engine(196_014_001);
    let attacker = put_ready(&mut e, 0, "grizzly_bears");
    let dragon = put_ready(&mut e, 1, "young_red_dragon_bathe_in_gold");
    let other_blocker = put_ready(&mut e, 1, "grizzly_bears");
    reach_blockers(&mut e, 0, attacker);
    let legal = e.initial_response_batch().legal_by_player[&1]
        .legal_block_pairs
        .clone();
    assert!(legal
        .iter()
        .any(|pair| pair.attacker_id == attacker && pair.blocker_id == other_blocker));
    assert!(
        legal
            .iter()
            .all(|pair| !(pair.attacker_id == attacker && pair.blocker_id == dragon)),
        "the Dragon cannot block despite printed Flying"
    );
    assert!(e
        .apply_scenario_command(
            pid(&e, 1),
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: dragon,
            }]),
        )
        .is_err());

    // Bathe in Gold: exactly one Treasure token for its controller, with no opponent changes.
    let mut e = engine(196_014_002);
    let p0 = pid(&e, 0);
    let opponent_zones_before = (
        e.state.players[1].hand.len(),
        e.state.players[1].library.len(),
        e.state.players[1].graveyard.len(),
    );
    let card = inject_card_into_hand(&mut e, 0, "young_red_dragon_bathe_in_gold");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "young_red_dragon_bathe_in_gold");
    e.apply_scenario_command(p0, &cast_spell_face(slot, vec![], 1))
        .expect("cast Bathe in Gold");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    let treasures = battlefield_token_oids(&e, 0, "treasure");
    assert_eq!(treasures.len(), 1);
    assert!(battlefield_token_oids(&e, 1, "treasure").is_empty());
    let token_chars = e.characteristics(treasures[0]).expect("Treasure token");
    assert!(token_chars.has_type("Artifact"));
    assert!(token_chars.has_type("Treasure"));
    assert!(!token_chars.is_creature());
    assert_eq!(
        (
            e.state.players[1].hand.len(),
            e.state.players[1].library.len(),
            e.state.players[1].graveyard.len(),
        ),
        opponent_zones_before,
        "opponent hidden zones are untouched"
    );
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert_adventure_exile_permission(&mut e, "young_red_dragon_bathe_in_gold", "Young Red Dragon");
}

#[test]
fn q196_flowstone_embrace_pumps_only_the_enchanted_creature() {
    let mut e = engine(196_021_001);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 0, "craw_wurm", 6, 4);
    let bystander = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "flowstone_embrace");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "flowstone_embrace");
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(target)))
        .expect("cast Flowstone Embrace for {1}{R}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    let aura = battlefield_object_for_card(&e, 0, "flowstone_embrace");
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(6), Some(4))
    );
    e.apply_scenario_command(p0, &activate_ability_for(&e, aura, 0, vec![]))
        .expect("tap the Aura for +2/-2");
    assert!(
        e.state.objects[&aura].tapped,
        "the Aura's {{T}} cost is paid"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(8), Some(2)),
        "only the enchanted creature receives +2/-2"
    );
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(2), Some(2)),
        "bystander is unaffected"
    );
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, aura, 0, vec![]))
            .is_err(),
        "a tapped Aura cannot pay {{T}} again"
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(8), Some(2))
    );
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(6), Some(4)),
        "the until-end-of-turn pump expires"
    );

    // The 2007-05-01 ruling: only the Aura's controller can activate its ability.
    let mut e = engine(196_021_002);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let target = inject_creature_with_stats(&mut e, 0, "craw_wurm", 6, 4);
    inject_card_into_hand(&mut e, 0, "flowstone_embrace");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "flowstone_embrace");
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(target)))
        .expect("cast Flowstone Embrace");
    resolve_entire_stack_two_player(&mut e);
    let aura = battlefield_object_for_card(&e, 0, "flowstone_embrace");
    give_mana(&mut e, p1, mana(2, 2, 2, 2, 2, 8));
    let foreign_pool = format!("{:?}", e.state.players[1].mana_pool);
    e.apply_scenario_command(p0, &pass())
        .expect("P0 passes priority to P1");
    assert!(
        e.apply_scenario_command(p1, &activate_ability_for(&e, aura, 0, vec![]))
            .is_err(),
        "a foreign player cannot activate the Aura's ability"
    );
    assert_eq!(format!("{:?}", e.state.players[1].mana_pool), foreign_pool);
    assert!(!e.state.objects[&aura].tapped);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(6), Some(4))
    );
    assert!(e.state.stack.is_empty());

    // Cast target scope, missing colored mana and underfunding reject atomically.
    let mut e = engine(196_021_003);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let forest = inject_permanent_on_battlefield(&mut e, 0, "forest");
    inject_card_into_hand(&mut e, 0, "flowstone_embrace");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "flowstone_embrace");
    let card = e.state.players[0].hand[slot];
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, player_target(p1)))
        .is_err());
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, permanent_target(forest)))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 1));
    let mut e = engine(196_021_004);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "flowstone_embrace");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "flowstone_embrace");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(target)))
            .is_err(),
        "missing generic mana must reject"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(e.state.stack.is_empty());
    let mut e = engine(196_021_006);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "flowstone_embrace");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "flowstone_embrace");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(target)))
            .is_err(),
        "colorless mana cannot pay the red pip of {{1}}{{R}}"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());

    // Pumping a 2/2 to toughness zero kills it and the unattached Aura goes to the graveyard.
    let mut e = engine(196_021_005);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "flowstone_embrace");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "flowstone_embrace");
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(target)))
        .expect("cast Flowstone Embrace");
    resolve_entire_stack_two_player(&mut e);
    let aura = battlefield_object_for_card(&e, 0, "flowstone_embrace");
    e.apply_scenario_command(p0, &activate_ability_for(&e, aura, 0, vec![]))
        .expect("activate +2/-2");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&aura].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q196_flowstone_hellion_zero_toughness_and_haste() {
    let mut e = engine(196_022_001);
    let p0 = pid(&e, 0);
    let hellion = cast_to_battlefield(&mut e, 0, "flowstone_hellion", mana(0, 0, 0, 1, 0, 4));
    assert!(e.effective_has_keyword(hellion, Keyword::Haste));
    for (expected_power, expected_toughness) in [(4, 2), (5, 1)] {
        e.apply_scenario_command(p0, &activate_ability_for(&e, hellion, 0, vec![]))
            .expect("activate {0}: +1/-1");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(hellion), e.effective_toughness(hellion)),
            (Some(expected_power), Some(expected_toughness))
        );
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    }
    e.apply_scenario_command(p0, &activate_ability_for(&e, hellion, 0, vec![]))
        .expect("activate {0}: +1/-1 to zero toughness");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&hellion].zone,
        Zone::Graveyard,
        "the 2004-10-04 ruling makes zero toughness a state-based action"
    );
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, hellion, 0, vec![]))
            .is_err(),
        "no further activation is possible after it leaves"
    );
    assert!(e.state.stack.is_empty());
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Haste lets the creature cast this turn be declared as an attacker.
    let mut e = engine(196_022_002);
    let hellion = cast_to_battlefield(&mut e, 0, "flowstone_hellion", mana(0, 0, 0, 1, 0, 4));
    assert!(e.state.objects[&hellion].summoning_sick);
    advance_to_declare_attackers_without_injection(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![hellion]))
        .expect("haste permits attacking on the turn it entered");

    // A source that leaves after activation makes the source-bound pump fizzle cleanly.
    let mut e = engine(196_022_003);
    let p0 = pid(&e, 0);
    let hellion = cast_to_battlefield(&mut e, 0, "flowstone_hellion", mana(0, 0, 0, 1, 0, 4));
    e.apply_scenario_command(p0, &activate_ability_for(&e, hellion, 0, vec![]))
        .expect("activate {0}: +1/-1");
    move_permanent_to_graveyard(&mut e, 0, hellion);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&hellion].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q196_storm_gods_oracle_pump_dies_trigger_scope_and_stale() {
    let mut e = engine(196_023_001);
    let p0 = pid(&e, 0);
    let oracle = cast_to_battlefield(&mut e, 0, "storm_gods_oracle", mana(0, 1, 0, 1, 0, 1));
    let characteristics = e.characteristics(oracle).expect("Oracle characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Enchantment"));
    assert!(characteristics.has_type("Human"));
    assert!(characteristics.has_type("Shaman"));
    assert_eq!(characteristics.colors.len(), 2);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    e.apply_scenario_command(p0, &activate_ability_for(&e, oracle, 0, vec![]))
        .expect("activate {1}: +1/-1");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(oracle), e.effective_toughness(oracle)),
        (Some(2), Some(2))
    );
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(oracle), e.effective_toughness(oracle)),
        (Some(1), Some(3)),
        "the pump expires at cleanup"
    );

    // Creature target: 3 damage kills a 2/2 while both players keep their life totals.
    let mut e = engine(196_023_002);
    let oracle = cast_to_battlefield(&mut e, 0, "storm_gods_oracle", mana(0, 1, 0, 1, 0, 1));
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    kill_with_murder(&mut e, 0, oracle);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(permanent_target(bear)))
        .expect("target the opposing creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Planeswalker target: damage removes three loyalty counters.
    let mut e = engine(196_023_003);
    let oracle = cast_to_battlefield(&mut e, 0, "storm_gods_oracle", mana(0, 1, 0, 1, 0, 1));
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 5);
    kill_with_murder(&mut e, 0, oracle);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(0, &choose_trigger_target(permanent_target(jace)))
        .expect("target the planeswalker");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&jace].counters.get(&CounterKind::Loyalty),
        Some(&2),
        "3 damage removes 3 loyalty counters"
    );
    assert_eq!(e.state.objects[&jace].zone, Zone::Battlefield);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // A target that leaves before the trigger resolves is not damaged.
    let mut e = engine(196_023_004);
    let oracle = cast_to_battlefield(&mut e, 0, "storm_gods_oracle", mana(0, 1, 0, 1, 0, 1));
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    kill_with_murder(&mut e, 0, oracle);
    e.apply_scenario_command(0, &choose_trigger_target(permanent_target(bear)))
        .expect("choose the creature");
    inject_card_into_hand(&mut e, 0, "unsummon");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 0));
    let unsummon = hand_index_for_card(&e, 0, "unsummon");
    e.apply_scenario_command(0, &cast_spell(unsummon, permanent_target(bear)))
        .expect("bounce the trigger target in response");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Hand);
    assert_eq!(e.state.objects[&bear].damage, 0);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.stack.is_empty());

    // Exiling the Oracle is not dying and does not trigger the dies ability.
    let mut e = engine(196_023_005);
    let p0 = pid(&e, 0);
    let oracle = cast_to_battlefield(&mut e, 0, "storm_gods_oracle", mana(0, 1, 0, 1, 0, 1));
    inject_card_into_hand(&mut e, 0, "swords_to_plowshares");
    give_mana(&mut e, p0, mana(1, 0, 0, 0, 0, 0));
    let swords = hand_index_for_card(&e, 0, "swords_to_plowshares");
    e.apply_scenario_command(p0, &cast_spell(swords, permanent_target(oracle)))
        .expect("exile the Oracle with Swords to Plowshares");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&oracle].zone, Zone::Exile);
    assert!(e.state.pending_triggers.is_empty());
    assert_eq!(e.state.players[1].life, 20, "no dies damage");
    assert_eq!(
        e.state.players[0].life, 21,
        "Swords gains life equal to power 1"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q196_shrink_pump_cards_reject_underfunded_scope_and_foreign_activations() {
    // Flowstone Embrace: underfunded and missing red casts are atomic.
    let mut e = engine(196_024_001);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "flowstone_embrace");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "flowstone_embrace");
    let card = e.state.players[0].hand[slot];
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, permanent_target(target)))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 0));
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(2), Some(2))
    );
    assert!(e.state.stack.is_empty());

    // Flowstone Hellion: underfunded cast and foreign activation preserve state.
    let mut e = engine(196_024_002);
    let p0 = pid(&e, 0);
    let hellion = inject_card_into_hand(&mut e, 0, "flowstone_hellion");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 3));
    let slot = hand_index_for_card(&e, 0, "flowstone_hellion");
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, vec![]))
        .is_err());
    assert_eq!(e.state.objects[&hellion].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 3));
    assert!(e.state.stack.is_empty());
    let mut e = engine(196_024_006);
    let p0 = pid(&e, 0);
    let hellion = inject_card_into_hand(&mut e, 0, "flowstone_hellion");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 5));
    let slot = hand_index_for_card(&e, 0, "flowstone_hellion");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
            .is_err(),
        "colorless mana cannot pay the red pip of {{4}}{{R}}"
    );
    assert_eq!(e.state.objects[&hellion].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 5));
    assert!(e.state.stack.is_empty());
    let mut e = engine(196_024_003);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let hellion = put_ready(&mut e, 0, "flowstone_hellion");
    e.apply_scenario_command(p0, &pass())
        .expect("P0 passes priority to P1");
    assert!(
        e.apply_scenario_command(p1, &activate_ability_for(&e, hellion, 0, vec![]))
            .is_err(),
        "a foreign player cannot activate Flowstone Hellion"
    );
    assert_eq!(
        (e.effective_power(hellion), e.effective_toughness(hellion)),
        (Some(3), Some(3))
    );
    assert!(e.state.stack.is_empty());

    // Storm God's Oracle: missing generic/blue mana and foreign activation reject atomically.
    let mut e = engine(196_024_004);
    let oracle = inject_card_into_hand(&mut e, 0, "storm_gods_oracle");
    give_mana(&mut e, 0, mana(0, 1, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "storm_gods_oracle");
    assert!(e
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .is_err());
    assert_eq!(e.state.objects[&oracle].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 1, 0, 1, 0, 0));
    let mut e = engine(196_024_006);
    let oracle = inject_card_into_hand(&mut e, 0, "storm_gods_oracle");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&e, 0, "storm_gods_oracle");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "blue pip is required"
    );
    assert_eq!(e.state.objects[&oracle].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 2));
    let mut e = engine(196_024_007);
    let oracle = inject_card_into_hand(&mut e, 0, "storm_gods_oracle");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "storm_gods_oracle");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "red pip is required"
    );
    assert_eq!(e.state.objects[&oracle].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 1, 0, 0, 0, 2));
    let mut e = engine(196_024_005);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let oracle = put_ready(&mut e, 0, "storm_gods_oracle");
    give_mana(&mut e, p1, mana(0, 0, 0, 0, 0, 1));
    let foreign_pool = (0, 0, 0, 0, 0, 1);
    e.apply_scenario_command(p0, &pass())
        .expect("P0 passes priority to P1");
    assert!(
        e.apply_scenario_command(p1, &activate_ability_for(&e, oracle, 0, vec![]))
            .is_err(),
        "a foreign player cannot activate Storm God's Oracle"
    );
    assert_eq!(pool(&e, 1), foreign_pool);
    assert_eq!(
        (e.effective_power(oracle), e.effective_toughness(oracle)),
        (Some(1), Some(3))
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q196_shrink_pump_cards_source_left_resolution() {
    // Flowstone Embrace: leaving through a real destroy effect in response still applies its
    // pending pump to the creature it last enchanted (CR 303.4m/608.2h, Shiv's Embrace analogue).
    let mut e = engine(196_025_001);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let target = inject_creature_with_stats(&mut e, 0, "craw_wurm", 6, 4);
    inject_card_into_hand(&mut e, 0, "flowstone_embrace");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 1));
    let slot = hand_index_for_card(&e, 0, "flowstone_embrace");
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(target)))
        .expect("cast Flowstone Embrace");
    resolve_entire_stack_two_player(&mut e);
    let aura = battlefield_object_for_card(&e, 0, "flowstone_embrace");
    e.apply_scenario_command(p0, &activate_ability_for(&e, aura, 0, vec![]))
        .expect("activate +2/-2");
    inject_card_into_hand(&mut e, 0, "naturalize");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 1, 1));
    let naturalize = hand_index_for_card(&e, 0, "naturalize");
    e.apply_scenario_command(p0, &cast_spell(naturalize, permanent_target(aura)))
        .expect("destroy the Aura in response");
    e.apply_scenario_command(p0, &pass()).expect("P0 pass");
    e.apply_scenario_command(p1, &pass()).expect("P1 pass");
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Graveyard,
        "Naturalize resolves before the pump ability"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(8), Some(2)),
        "the pump applies to the creature enchanted when the Aura left the battlefield"
    );
    assert!(e.state.stack.is_empty());
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(6), Some(4)),
        "the last-known-object pump expires at cleanup"
    );

    // Storm God's Oracle: killing it in response triggers its dies ability; the pump fizzles.
    let mut e = engine(196_025_002);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let oracle = cast_to_battlefield(&mut e, 0, "storm_gods_oracle", mana(0, 1, 0, 1, 0, 1));
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    e.apply_scenario_command(p0, &activate_ability_for(&e, oracle, 0, vec![]))
        .expect("activate {1}: +1/-1");
    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(&mut e, p0, mana(0, 0, 2, 0, 0, 1));
    let murder = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(p0, &cast_spell(murder, permanent_target(oracle)))
        .expect("cast Murder on the Oracle in response");
    e.apply_scenario_command(p0, &pass()).expect("P0 pass");
    e.apply_scenario_command(p1, &pass()).expect("P1 pass");
    assert_eq!(e.state.objects[&oracle].zone, Zone::Graveyard);
    assert_eq!(e.state.pending_triggers.len(), 1);
    e.apply_scenario_command(p0, &choose_trigger_target(player_target(p1)))
        .expect("choose the opposing player for the dies trigger");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "dies trigger resolves");
    assert_eq!(e.state.players[0].life, 20);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
}

// ============================================================================
// Family 03: cost-reduction compositions (full coverage)
// ============================================================================

#[test]
fn q196_venoms_hunger_villain_reduction_destroy_and_life() {
    // Without a Villain the spell costs the full {4}{B}.
    let mut e = engine(196_031_001);
    let p0 = pid(&e, 0);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "venoms_hunger");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "venoms_hunger");
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(bear)))
        .expect("cast Venom's Hunger for {4}{B}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 22, "controller gains 2 life");
    assert_eq!(e.state.players[1].life, 20, "opponent gains nothing");

    // A controlled Villain reduces by exactly {2}; a second Villain and an opposing one add no more.
    let mut e = engine(196_031_002);
    let p0 = pid(&e, 0);
    inject_permanent_on_battlefield(&mut e, 0, "symbiote_spawn");
    inject_permanent_on_battlefield(&mut e, 0, "agents_of_hydra");
    inject_permanent_on_battlefield(&mut e, 1, "symbiote_spawn");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "venoms_hunger");
    let slot = hand_index_for_card(&e, 0, "venoms_hunger");
    let reduction = {
        let batch = e.initial_response_batch();
        let action = batch.legal_by_player[&p0]
            .hand_actions
            .iter()
            .find(|action| action.hand_index == slot as u32)
            .expect("Venom's Hunger cast action");
        action.generic_cost_reduction
    };
    assert_eq!(reduction, 2);
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 2));
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(bear)))
        .expect("Villain-controlled cast at {2}{B}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 22);
    assert_eq!(e.state.players[1].life, 20);

    // Only an opponent's Villain does not reduce the cost.
    let mut e = engine(196_031_003);
    let p0 = pid(&e, 0);
    inject_permanent_on_battlefield(&mut e, 1, "symbiote_spawn");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "venoms_hunger");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "venoms_hunger");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(bear)))
            .is_err(),
        "opponent's Villain cannot reduce your spell"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 2));
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    // "target creature" allows your own creature and still gains you 2 life.
    let mut e = engine(196_031_004);
    let p0 = pid(&e, 0);
    inject_permanent_on_battlefield(&mut e, 0, "symbiote_spawn");
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "venoms_hunger");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "venoms_hunger");
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(own)))
        .expect("your own creature is a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 22);
    assert_eq!(e.state.players[1].life, 20);

    // A stale only target fizzles, so no life is gained.
    let mut e = engine(196_031_005);
    let p0 = pid(&e, 0);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "venoms_hunger");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "venoms_hunger");
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(bear)))
        .expect("cast Venom's Hunger");
    move_permanent_to_graveyard(&mut e, 1, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 20, "stale target gains no life");
    assert_eq!(e.state.players[1].life, 20);
    assert_stmt_clean_stack(&e);

    // Target and mana errors reject the cast atomically.
    let mut e = engine(196_031_006);
    let p0 = pid(&e, 0);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    inject_card_into_hand(&mut e, 0, "venoms_hunger");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "venoms_hunger");
    let card = e.state.players[0].hand[slot];
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, player_target(pid(&e, 1))))
        .is_err());
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, permanent_target(artifact)))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 4));
    let mut e = engine(196_031_007);
    let p0 = pid(&e, 0);
    inject_permanent_on_battlefield(&mut e, 0, "symbiote_spawn");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "venoms_hunger");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "venoms_hunger");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(bear)))
            .is_err(),
        "reduced cost still needs {{2}}{{B}}"
    );
    assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 1));
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    assert!(e.state.players[0]
        .hand
        .iter()
        .any(|oid| e.state.objects[oid].card_id == "venoms_hunger"));
    assert!(e.state.stack.is_empty());
    let mut e = engine(196_031_008);
    let p0 = pid(&e, 0);
    inject_permanent_on_battlefield(&mut e, 0, "symbiote_spawn");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = inject_card_into_hand(&mut e, 0, "venoms_hunger");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "venoms_hunger");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(bear)))
            .is_err(),
        "colorless mana cannot pay the black pip of {{2}}{{B}}"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 3));
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
}

fn assert_stmt_clean_stack(e: &GameEngine) {
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q196_revoke_demise_target_match_reduction_and_reanimate() {
    // Mana-value-2 and mana-value-3 creature cards reduce; larger and noncreature cards do not.
    let mut e = engine(196_033_001);
    let p0 = pid(&e, 0);
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let centaur = inject_graveyard_card(&mut e, 0, "centaur_courser");
    let giant = inject_graveyard_card(&mut e, 0, "hill_giant");
    let angel = inject_graveyard_card(&mut e, 0, "serra_angel");
    let noncreature = inject_graveyard_card(&mut e, 0, "opt");
    let opponent_card = inject_graveyard_card(&mut e, 1, "elvish_visionary");
    inject_card_into_hand(&mut e, 0, "revoke_demise");
    let slot = hand_index_for_card(&e, 0, "revoke_demise");
    let batch = e.initial_response_batch();
    let targets = &batch.legal_by_player[&p0].valid_targets_by_hand_slot[&((slot as u32) << 8)];
    assert_eq!(targets.targeted_cost_reduction_applications.len(), 1);
    let qualifying = &targets.targeted_cost_reduction_applications[0].qualifying_targets;
    assert_eq!(qualifying.len(), 2);
    let mut ids: Vec<u32> = qualifying.iter().map(|entry| entry.object_id).collect();
    ids.sort_unstable();
    let mut expected = vec![bear, centaur];
    expected.sort_unstable();
    assert_eq!(ids, expected);
    assert!(qualifying
        .iter()
        .all(|entry| entry.kind == TargetRefKind::Graveyard as i32));
    let _ = (giant, angel, noncreature, opponent_card);

    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 2));
    e.apply_scenario_command(p0, &cast_spell(slot, graveyard_target(centaur)))
        .expect("mana-value-3 target reduces Revoke Demise to {2}{B}");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    let stack_spell = e.state.stack.last().expect("Revoke Demise on stack").id;
    assert_eq!(
        e.characteristics(stack_spell)
            .expect("stack spell")
            .mana_value,
        5,
        "CR 202.3: printed mana value stays 5"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&centaur].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&centaur].controller, p0);
    assert!(e.state.objects[&centaur].summoning_sick);
    assert!(!e.state.objects[&centaur].tapped, "enters untapped");
    assert_eq!(
        (e.effective_power(centaur), e.effective_toughness(centaur)),
        (Some(3), Some(3)),
        "printed Centaur Courser body"
    );
    assert_eq!(e.state.players[0].life, 22);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&giant].zone, Zone::Graveyard);

    // A mana-value-4 creature does not qualify: the reduced cost is rejected, the full cost works.
    let mut e = engine(196_033_002);
    let p0 = pid(&e, 0);
    let giant = inject_graveyard_card(&mut e, 0, "hill_giant");
    let card = inject_card_into_hand(&mut e, 0, "revoke_demise");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "revoke_demise");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, graveyard_target(giant)))
            .is_err(),
        "mana value 4 does not receive the reduction"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 2));
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(p0, &cast_spell(slot, graveyard_target(giant)))
        .expect("full {4}{B} pays for the mana-value-4 target");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    let stack_spell = e.state.stack.last().expect("Revoke Demise on stack").id;
    assert_eq!(
        e.characteristics(stack_spell)
            .expect("stack spell")
            .mana_value,
        5
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&giant].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(giant), e.effective_toughness(giant)),
        (Some(3), Some(3)),
        "printed Hill Giant body"
    );
    assert_eq!(e.state.players[0].life, 22);

    // Illegal graveyard targets and underfunded reduced casts reject atomically.
    let mut e = engine(196_033_003);
    let p0 = pid(&e, 0);
    let noncreature = inject_graveyard_card(&mut e, 0, "opt");
    let opponent_card = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "revoke_demise");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 4));
    let slot = hand_index_for_card(&e, 0, "revoke_demise");
    let card = e.state.players[0].hand[slot];
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, graveyard_target(noncreature)))
        .is_err());
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, graveyard_target(opponent_card)))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 4));
    let mut e = engine(196_033_004);
    let p0 = pid(&e, 0);
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "revoke_demise");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "revoke_demise");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, graveyard_target(bear)))
            .is_err(),
        "reduced cost still needs 2 generic plus black"
    );
    assert_eq!(pool(&e, 0), (0, 0, 1, 0, 0, 1));
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
    let mut e = engine(196_033_006);
    let p0 = pid(&e, 0);
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "revoke_demise");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "revoke_demise");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, graveyard_target(bear)))
            .is_err(),
        "colorless mana cannot pay the black pip of {{2}}{{B}}"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 2));
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());

    // Pinned 2024-11-08 ruling: a target that left the graveyard makes the spell fizzle with no life.
    let mut e = engine(196_033_005);
    let p0 = pid(&e, 0);
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let spell = inject_card_into_hand(&mut e, 0, "revoke_demise");
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "revoke_demise");
    e.apply_scenario_command(p0, &cast_spell(slot, graveyard_target(bear)))
        .expect("cast Revoke Demise");
    move_graveyard_card_to_exile(&mut e, 0, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 20, "no life on a stale target");
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&bear].zone, Zone::Exile);
    assert_eq!(e.state.objects[&spell].zone, Zone::Graveyard);
    assert!(e
        .state
        .players
        .iter()
        .flat_map(|player| player.battlefield.iter())
        .all(|oid| e.state.objects[oid].card_id != "grizzly_bears"));
    assert_stmt_clean_stack(&e);
}

#[test]
fn q196_affinity_cards_count_only_controlled_artifacts_and_keep_pips() {
    struct Case {
        id: &'static str,
        colored: (u32, u32, u32, u32, u32),
        reduced_payment: ManaGift,
        body: (u32, u32),
        color: tricerules_cards::Color,
    }
    let cases = [
        Case {
            id: "gearseeker_serpent",
            colored: (0, 2, 0, 0, 0),
            reduced_payment: mana(0, 2, 0, 0, 0, 3),
            body: (5, 6),
            color: tricerules_cards::Color::Blue,
        },
        Case {
            id: "slag_strider",
            colored: (0, 0, 0, 2, 0),
            reduced_payment: mana(0, 0, 0, 2, 0, 3),
            body: (3, 3),
            color: tricerules_cards::Color::Red,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(196_034_000 + index as u64);
        let p0 = pid(&e, 0);
        let counted_artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
        inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
        inject_permanent_on_battlefield(&mut e, 1, "short_sword");
        inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
        inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        inject_permanent_on_battlefield(&mut e, 0, "forest");
        let card = inject_card_into_hand(&mut e, 0, case.id);
        let slot = hand_index_for_card(&e, 0, case.id);
        let reduction = {
            let batch = e.initial_response_batch();
            let action = batch.legal_by_player[&p0]
                .hand_actions
                .iter()
                .find(|action| action.hand_index == slot as u32)
                .expect("cast action");
            action.generic_cost_reduction
        };
        assert_eq!(
            reduction, 2,
            "{}: exactly the two controlled artifacts count",
            case.id
        );
        give_mana(&mut e, p0, case.reduced_payment);
        e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("{}: reduced cast: {error:?}", case.id));
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: reduced exact cost",
            case.id
        );
        let stack_spell = e.state.stack.last().expect("spell on stack").id;
        assert_eq!(
            e.characteristics(stack_spell)
                .expect("stack spell")
                .mana_value,
            7,
            "{}: affinity does not change mana value",
            case.id
        );
        // The total cost locked when the spell was cast; changing the artifact count before
        // resolution does not stop the already-paid spell from resolving (2025-02-07 rulings).
        move_permanent_to_graveyard(&mut e, 0, counted_artifact);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert_eq!(
            (e.effective_power(card), e.effective_toughness(card)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        let colors = e.characteristics(card).expect("characteristics").colors;
        assert_eq!(colors, [case.color], "{}: color", case.id);
        let _ = case.colored;

        // Overshooting the generic cost still leaves both colored pips payable.
        let mut e = engine(196_035_000 + index as u64);
        let p0 = pid(&e, 0);
        for _ in 0..7 {
            inject_permanent_on_battlefield(&mut e, 0, "short_sword");
        }
        inject_card_into_hand(&mut e, 0, case.id);
        let slot = hand_index_for_card(&e, 0, case.id);
        let reduction = {
            let batch = e.initial_response_batch();
            let action = batch.legal_by_player[&p0]
                .hand_actions
                .iter()
                .find(|action| action.hand_index == slot as u32)
                .expect("cast action");
            action.generic_cost_reduction
        };
        assert_eq!(reduction, 7, "{}: raw count", case.id);
        let pips_only = ManaGift {
            u: case.colored.1,
            r: case.colored.3,
            ..Default::default()
        };
        give_mana(&mut e, p0, pips_only);
        e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
            .unwrap_or_else(|error| panic!("{}: colored-only cast: {error:?}", case.id));
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
        assert_eq!(e.state.stack.len(), 1);

        // The colored pips cannot be paid with generic/colorless mana.
        let mut e = engine(196_036_000 + index as u64);
        let p0 = pid(&e, 0);
        for _ in 0..7 {
            inject_permanent_on_battlefield(&mut e, 0, "short_sword");
        }
        let card = inject_card_into_hand(&mut e, 0, case.id);
        let slot = hand_index_for_card(&e, 0, case.id);
        let short = ManaGift {
            u: case.colored.1.saturating_sub(1),
            r: case.colored.3.saturating_sub(1),
            c: 2,
            ..Default::default()
        };
        give_mana(&mut e, p0, short);
        let before = pool(&e, 0);
        assert!(
            e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
                .is_err(),
            "{}: reduced colored pips still require colored mana",
            case.id
        );
        assert_eq!(pool(&e, 0), before);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q196_gearseeker_serpent_activation_and_cost_lock_rulings() {
    // Cannot be blocked after paying {5}{U}; blockers are illegal.
    let mut e = engine(196_037_001);
    let p0 = pid(&e, 0);
    let serpent = put_ready(&mut e, 0, "gearseeker_serpent");
    let blocker = put_ready(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, p0, mana(0, 1, 0, 0, 0, 5));
    e.apply_scenario_command(p0, &activate_ability_for(&e, serpent, 0, vec![]))
        .expect("activate {5}{U}: can't be blocked");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(zone_view_rules_annotation_labels(&mut e, 0, serpent)
        .contains(&"Can't be blocked".to_string()));
    reach_blockers(&mut e, 0, serpent);
    let legal = e.initial_response_batch().legal_by_player[&1]
        .legal_block_pairs
        .clone();
    assert!(
        legal.iter().all(|pair| pair.attacker_id != serpent),
        "the 2025-02-07 ruling applies the source restriction"
    );
    assert!(e
        .apply_scenario_command(
            p1_id(&e),
            &declare_blockers(vec![BlockPair {
                attacker_id: serpent,
                blocker_id: blocker,
            }]),
        )
        .is_err());

    // Activating after a block has been declared does not unblock the Serpent.
    let mut e = engine(196_037_002);
    let p0 = pid(&e, 0);
    let serpent = put_ready(&mut e, 0, "gearseeker_serpent");
    let blocker = put_ready(&mut e, 1, "grizzly_bears");
    reach_blockers(&mut e, 0, serpent);
    e.apply_scenario_command(
        pid(&e, 1),
        &declare_blockers(vec![BlockPair {
            attacker_id: serpent,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the block");
    give_mana(&mut e, p0, mana(0, 1, 0, 0, 0, 5));
    e.apply_scenario_command(p0, &activate_ability_for(&e, serpent, 0, vec![]))
        .expect("activate after blockers are declared");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&serpent],
        vec![blocker],
        "an already-declared block remains"
    );

    // The restriction expires at cleanup.
    let mut e = engine(196_037_003);
    let p0 = pid(&e, 0);
    let serpent = put_ready(&mut e, 0, "gearseeker_serpent");
    give_mana(&mut e, p0, mana(0, 1, 0, 0, 0, 5));
    e.apply_scenario_command(p0, &activate_ability_for(&e, serpent, 0, vec![]))
        .expect("activate {5}{U}");
    resolve_entire_stack_two_player(&mut e);
    assert!(zone_view_rules_annotation_labels(&mut e, 0, serpent)
        .contains(&"Can't be blocked".to_string()));
    end_active_turn(&mut e, p0);
    assert!(!zone_view_rules_annotation_labels(&mut e, 0, serpent)
        .contains(&"Can't be blocked".to_string()));

    // Underfunded/missing-blue and foreign activation reject atomically.
    let mut e = engine(196_037_004);
    let p0 = pid(&e, 0);
    let serpent = put_ready(&mut e, 0, "gearseeker_serpent");
    give_mana(&mut e, p0, mana(0, 1, 0, 0, 0, 4));
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, serpent, 0, vec![]))
        .is_err());
    assert_eq!(pool(&e, 0), (0, 1, 0, 0, 0, 4));
    assert!(e.state.stack.is_empty());
    let mut e = engine(196_037_007);
    let p0 = pid(&e, 0);
    let serpent = put_ready(&mut e, 0, "gearseeker_serpent");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 6));
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, serpent, 0, vec![]))
            .is_err(),
        "colorless mana cannot pay the blue pip of {{5}}{{U}}"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 6));
    assert!(e.state.stack.is_empty());
    let mut e = engine(196_037_005);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let serpent = put_ready(&mut e, 0, "gearseeker_serpent");
    give_mana(&mut e, p1, mana(0, 1, 0, 0, 0, 5));
    let foreign_pool = (0, 1, 0, 0, 0, 5);
    e.apply_scenario_command(p0, &pass())
        .expect("P0 passes priority to P1");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, serpent, 0, vec![]))
        .is_err());
    assert_eq!(pool(&e, 1), foreign_pool);
    assert!(e.state.stack.is_empty());

    // Source leaves before resolution: the restriction has no source object left to affect.
    let mut e = engine(196_037_006);
    let p0 = pid(&e, 0);
    let serpent = put_ready(&mut e, 0, "gearseeker_serpent");
    let bystander = put_ready(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, p0, mana(0, 1, 0, 0, 0, 5));
    e.apply_scenario_command(p0, &activate_ability_for(&e, serpent, 0, vec![]))
        .expect("activate {5}{U}");
    move_permanent_to_graveyard(&mut e, 0, serpent);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&serpent].zone, Zone::Graveyard);
    assert!(!zone_view_rules_annotation_labels(&mut e, 0, bystander)
        .contains(&"Can't be blocked".to_string()));
    assert!(e.state.stack.is_empty());
}

fn p1_id(e: &GameEngine) -> i32 {
    pid(e, 1)
}

#[test]
fn q196_slag_strider_sacrifice_artifact_damage_paths() {
    let mut e = engine(196_038_001);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let slug = cast_spell_with_mana(&mut e, 0, "slag_strider", mana(0, 0, 0, 2, 0, 5), vec![]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(slug), e.effective_toughness(slug)),
        (Some(3), Some(3))
    );
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let opponent_artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    let command = with_costs(
        &e,
        slug,
        0,
        player_target(p1),
        vec![permanent_cost_selection(1, artifact)],
    );
    e.apply_scenario_command(p0, &command)
        .expect("pay {1} and sacrifice an artifact");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 19,
        "exactly 1 damage to the chosen player"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.objects[&slug].zone, Zone::Battlefield);
    let _ = (p1, opponent_artifact);

    // A creature target takes exactly 1 damage; bystanders and players are untouched.
    let mut e = engine(196_038_002);
    let p0 = pid(&e, 0);
    let slug = cast_spell_with_mana(&mut e, 0, "slag_strider", mana(0, 0, 0, 2, 0, 5), vec![]);
    resolve_entire_stack_two_player(&mut e);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    let command = with_costs(
        &e,
        slug,
        0,
        permanent_target(bear),
        vec![permanent_cost_selection(1, artifact)],
    );
    e.apply_scenario_command(p0, &command)
        .expect("sacrifice for 1 damage to a creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].damage, 1);
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bystander].damage, 0);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Sacrifice and target legality, plus underfunded activation, reject atomically.
    let mut e = engine(196_038_003);
    let p0 = pid(&e, 0);
    let slug = put_ready(&mut e, 0, "slag_strider");
    let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let opponent_artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    for invalid in [opponent_artifact, land, slug] {
        let command = with_costs(
            &e,
            slug,
            0,
            permanent_target(bear),
            vec![permanent_cost_selection(1, invalid)],
        );
        assert!(
            e.apply_scenario_command(p0, &command).is_err(),
            "invalid sacrifice choice {invalid} must be rejected"
        );
    }
    let illegal_target = with_costs(
        &e,
        slug,
        0,
        permanent_target(opponent_artifact),
        vec![permanent_cost_selection(1, own_artifact)],
    );
    assert!(e.apply_scenario_command(p0, &illegal_target).is_err());
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    assert_eq!(e.state.objects[&own_artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opponent_artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&slug].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    let mut e = engine(196_038_004);
    let p0 = pid(&e, 0);
    let slug = put_ready(&mut e, 0, "slag_strider");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let underfunded = with_costs(
        &e,
        slug,
        0,
        permanent_target(bear),
        vec![permanent_cost_selection(1, artifact)],
    );
    assert!(e.apply_scenario_command(p0, &underfunded).is_err());
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    // Foreign control and stale target resolution pay costs but deal no damage to players.
    let mut e = engine(196_038_005);
    let p0 = pid(&e, 0);
    let slug = put_ready(&mut e, 0, "slag_strider");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    let command = with_costs(
        &e,
        slug,
        0,
        permanent_target(bear),
        vec![permanent_cost_selection(1, artifact)],
    );
    e.apply_scenario_command(p0, &command)
        .expect("activate Slag Strider");
    move_permanent_to_graveyard(&mut e, 1, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bystander].damage, 0);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.stack.is_empty());

    let mut e = engine(196_038_006);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let slug = put_ready(&mut e, 0, "slag_strider");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    give_mana(&mut e, p1, mana(0, 0, 0, 0, 0, 1));
    e.apply_scenario_command(p0, &pass())
        .expect("P0 passes priority to P1");
    let foreign = with_costs(
        &e,
        slug,
        0,
        player_target(p1),
        vec![permanent_cost_selection(1, artifact)],
    );
    assert!(e.apply_scenario_command(p1, &foreign).is_err());
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(pool(&e, 1), (0, 0, 0, 0, 0, 1));
    assert!(e.state.stack.is_empty());

    // The ability is independent of its source; damage still resolves after Slag Strider leaves.
    let mut e = engine(196_038_007);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let slug = put_ready(&mut e, 0, "slag_strider");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    let command = with_costs(
        &e,
        slug,
        0,
        player_target(p1),
        vec![permanent_cost_selection(1, artifact)],
    );
    e.apply_scenario_command(p0, &command)
        .expect("activate Slag Strider");
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    move_permanent_to_graveyard(&mut e, 0, slug);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&slug].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[1].life, 19,
        "activated ability still resolves after its source leaves"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q196_all_cards_reject_underfunded_casts_atomically() {
    struct Case {
        card: &'static str,
        face: u32,
        payment: ManaGift,
        target: &'static str,
        expect_zone: Zone,
    }
    let cases = [
        Case {
            card: "blessed_hippogriff_tyrs_blessing",
            face: 0,
            payment: mana(1, 0, 0, 0, 0, 2),
            target: "",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "blessed_hippogriff_tyrs_blessing",
            face: 1,
            payment: mana(0, 0, 0, 0, 0, 0),
            target: "creature",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "young_blue_dragon_sand_augury",
            face: 0,
            payment: mana(0, 1, 0, 0, 0, 3),
            target: "",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "young_blue_dragon_sand_augury",
            face: 1,
            payment: mana(0, 1, 0, 0, 0, 0),
            target: "",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "young_red_dragon_bathe_in_gold",
            face: 0,
            payment: mana(0, 0, 0, 1, 0, 2),
            target: "",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "young_red_dragon_bathe_in_gold",
            face: 1,
            payment: mana(0, 0, 0, 1, 0, 0),
            target: "",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "flowstone_embrace",
            face: 0,
            payment: mana(0, 0, 0, 1, 0, 0),
            target: "creature",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "flowstone_hellion",
            face: 0,
            payment: mana(0, 0, 0, 1, 0, 3),
            target: "",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "storm_gods_oracle",
            face: 0,
            payment: mana(0, 1, 0, 1, 0, 0),
            target: "",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "wizards_lightning",
            face: 0,
            payment: mana(0, 0, 0, 1, 0, 1),
            target: "player",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "venoms_hunger",
            face: 0,
            payment: mana(0, 0, 1, 0, 0, 3),
            target: "creature",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "revoke_demise",
            face: 0,
            payment: mana(0, 0, 1, 0, 0, 1),
            target: "graveyard",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "gearseeker_serpent",
            face: 0,
            payment: mana(0, 2, 0, 0, 0, 4),
            target: "",
            expect_zone: Zone::Hand,
        },
        Case {
            card: "slag_strider",
            face: 0,
            payment: mana(0, 0, 0, 2, 0, 4),
            target: "",
            expect_zone: Zone::Hand,
        },
    ];
    for (index, case) in cases.into_iter().enumerate() {
        let mut e = engine(196_039_000 + index as u64);
        let p0 = pid(&e, 0);
        let card = inject_card_into_hand(&mut e, 0, case.card);
        let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let graveyard_card = inject_graveyard_card(&mut e, 0, "grizzly_bears");
        give_mana(&mut e, p0, case.payment);
        let targets = match case.target {
            "creature" => permanent_target(creature),
            "player" => player_target(pid(&e, 1)),
            "graveyard" => graveyard_target(graveyard_card),
            _ => vec![],
        };
        let slot = hand_index_for_card(&e, 0, case.card);
        let before_pool = pool(&e, 0);
        let before_hand = (e.state.players[0].hand.len(), e.state.players[1].hand.len());
        let before_library = (
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
        );
        let before_grave = (
            e.state.players[0].graveyard.len(),
            e.state.players[1].graveyard.len(),
        );
        assert!(
            e.apply_scenario_command(p0, &cast_spell_face(slot, targets, case.face))
                .is_err(),
            "{} face {}: underfunded cast must be rejected",
            case.card,
            case.face
        );
        assert_eq!(e.state.objects[&card].zone, case.expect_zone);
        assert_eq!(pool(&e, 0), before_pool);
        assert_eq!(e.state.stack.len(), 0);
        assert_eq!(
            (e.state.players[0].hand.len(), e.state.players[1].hand.len()),
            before_hand
        );
        assert_eq!(
            (
                e.state.players[0].library.len(),
                e.state.players[1].library.len()
            ),
            before_library
        );
        assert_eq!(
            (
                e.state.players[0].graveyard.len(),
                e.state.players[1].graveyard.len()
            ),
            before_grave
        );
        assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
        assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&graveyard_card].zone, Zone::Graveyard);
    }
}

#[test]
fn q196_wizards_lightning_target_scope_cost_lock_and_rejections() {
    // An opponent's Wizard does not reduce the cost.
    let mut e = engine(196_039_100);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    inject_permanent_on_battlefield(&mut e, 1, "academy_journeymage");
    let card = inject_card_into_hand(&mut e, 0, "wizards_lightning");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "wizards_lightning");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, player_target(p1)))
            .is_err(),
        "opponent's Wizard cannot reduce your spell"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 0));
    assert!(e.state.stack.is_empty());

    // Three controlled Wizards still reduce the cost by exactly {2}, not more.
    let mut e = engine(196_039_101);
    let p0 = pid(&e, 0);
    for _ in 0..3 {
        inject_permanent_on_battlefield(&mut e, 0, "academy_journeymage");
    }
    inject_card_into_hand(&mut e, 0, "wizards_lightning");
    let slot = hand_index_for_card(&e, 0, "wizards_lightning");
    let reduction = {
        let batch = e.initial_response_batch();
        let action = batch.legal_by_player[&p0]
            .hand_actions
            .iter()
            .find(|action| action.hand_index == slot as u32)
            .expect("cast action");
        action.generic_cost_reduction
    };
    assert_eq!(reduction, 2);

    // The cost is locked at announcement: removing the Wizard in response does not stop the
    // already-paid spell from resolving (pinned 2018-04-27 ruling).
    let mut e = engine(196_039_102);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let wizard = inject_permanent_on_battlefield(&mut e, 0, "academy_journeymage");
    inject_card_into_hand(&mut e, 0, "wizards_lightning");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "wizards_lightning");
    e.apply_scenario_command(p0, &cast_spell(slot, player_target(p1)))
        .expect("cast the reduced Wizard's Lightning");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    // Announcing the spell left priority with P0; destroy the Wizard before Lightning resolves.
    inject_card_into_hand(&mut e, 0, "murder");
    give_mana(&mut e, p0, mana(0, 0, 2, 0, 0, 1));
    let murder = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(p0, &cast_spell(murder, permanent_target(wizard)))
        .expect("destroy the Wizard in response");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&wizard].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[1].life, 17,
        "the locked and paid spell still resolves for 3 damage"
    );
    assert_eq!(e.state.players[0].life, 20);

    // A non-target permanent is rejected and a stale target fizzles without damage.
    let mut e = engine(196_039_103);
    let p0 = pid(&e, 0);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let card = inject_card_into_hand(&mut e, 0, "wizards_lightning");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&e, 0, "wizards_lightning");
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, permanent_target(artifact)))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 2));
    let mut e = engine(196_039_104);
    let p0 = pid(&e, 0);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut e, 0, "wizards_lightning");
    give_mana(&mut e, p0, mana(0, 0, 0, 1, 0, 2));
    let slot = hand_index_for_card(&e, 0, "wizards_lightning");
    e.apply_scenario_command(p0, &cast_spell(slot, permanent_target(bear)))
        .expect("cast at the creature");
    move_permanent_to_graveyard(&mut e, 1, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 20, "stale target fizzles");
    assert_eq!(e.state.players[0].life, 20);
    assert!(e.state.stack.is_empty());

    // The red pip cannot be paid by colorless/generic mana even at full total cost.
    let mut e = engine(196_039_105);
    let p0 = pid(&e, 0);
    let card = inject_card_into_hand(&mut e, 0, "wizards_lightning");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
    let slot = hand_index_for_card(&e, 0, "wizards_lightning");
    assert!(e
        .apply_scenario_command(p0, &cast_spell(slot, player_target(pid(&e, 1))))
        .is_err());
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 3));
    assert!(e.state.stack.is_empty());
}
