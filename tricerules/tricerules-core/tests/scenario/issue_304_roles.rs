//! Issue #304: Role tokens, created already attached to a creature.
//!
//! Governing rules (CR 2026-11-06): 111.10j-r (the predefined Role tokens), 303.4i (an Aura token
//! that could not legally enchant its host is not created), 303.7a / 704.5z (only the newest Role
//! each player controls on a permanent stays), 613.7m (simultaneous tokens are ordered by their
//! controller), 608.2b (illegal targets) and 603.12 (reflexive triggers). Rulings 2023-09-01:
//! Roles controlled by different players coexist, and an effect that did not target its host
//! ignores hexproof and shroud but not protection. Expected values are printed Oracle values.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{
    ContinuousEffectKind, EffectDuration, ProtectionCardType, ProtectionQuality,
};
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::state::{AffectedScope, ContinuousEffect};
use tricerules_core::{AttachmentRecipient, TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ruled_event::Ev, ChoiceKind, ChooseTriggerTarget, CostObjectRef,
    CostObjectRefs, ResolutionChoiceDecision, RuledCommand, SelectedSpellMode, TargetRef,
};

const BEARS: &str = "grizzly_bears";

fn new_engine(seed: u64) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("plains", &[]), deck_with("plains", &[])]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

/// A printed 2/2 without summoning sickness.
fn bears(engine: &mut GameEngine, player: usize) -> u32 {
    inject_creature_on_battlefield(engine, player, BEARS)
}

fn in_group(object: u32, group_index: u32) -> TargetRef {
    TargetRef {
        group_index,
        ..target_object(object).remove(0)
    }
}

fn announce(engine: &mut GameEngine, card: &str, targets: Vec<TargetRef>) {
    inject_card_into_hand(engine, 0, card);
    grant_pool(engine, 0);
    let slot = hand_index_for_card(engine, 0, card);
    engine
        .apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
}

/// Cast `card` for P0 and resolve only it.
fn cast(engine: &mut GameEngine, card: &str, targets: Vec<TargetRef>) {
    announce(engine, card, targets);
    pass_priority_round(engine);
}

fn cast_adventure(engine: &mut GameEngine, card: &str, target: u32) {
    announce_adventure(engine, card, target);
    pass_priority_round(engine);
}

fn announce_adventure(engine: &mut GameEngine, card: &str, target: u32) {
    inject_card_into_hand(engine, 0, card);
    grant_pool(engine, 0);
    let slot = hand_index_for_card(engine, 0, card);
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(target), 1))
        .unwrap_or_else(|error| panic!("cast {card}'s Adventure: {error:?}"));
}

fn trigger_answer(targets: Vec<TargetRef>, modes: Vec<SelectedSpellMode>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: modes,
            targets,
        })),
    }
}

/// Put the pending trigger on the stack with `targets`, then resolve it.
fn trigger(engine: &mut GameEngine, targets: Vec<TargetRef>) {
    engine
        .apply_scenario_command(0, &trigger_answer(targets, vec![]))
        .expect("choose the trigger's targets");
    pass_priority_round(engine);
}

fn trigger_mode(engine: &mut GameEngine, mode_index: u32, targets: Vec<TargetRef>) {
    let modes = vec![SelectedSpellMode {
        mode_index,
        targets,
    }];
    engine
        .apply_scenario_command(0, &trigger_answer(vec![], modes))
        .expect("choose the trigger's mode");
    pass_priority_round(engine);
}

fn resolve_all(engine: &mut GameEngine) {
    resolve_entire_stack_two_player(engine);
}

fn roles_of(engine: &GameEngine, player: usize) -> Vec<(String, u32)> {
    engine.state.players[player]
        .battlefield
        .iter()
        .filter(|id| engine.state.objects[id].card_id.ends_with("_role"))
        .map(|id| {
            let Some(AttachmentRecipient::Object(host)) = engine.state.objects[id].attached_to
            else {
                panic!("a Role on the battlefield is attached")
            };
            (engine.state.objects[id].card_id.clone(), host)
        })
        .collect()
}

#[track_caller]
fn assert_roles(engine: &GameEngine, player: usize, expected: &[(&str, u32)]) {
    let mut found = roles_of(engine, player);
    let mut expected = expected
        .iter()
        .map(|(role, host)| (role.to_string(), *host))
        .collect::<Vec<_>>();
    found.sort();
    expected.sort();
    assert_eq!(found, expected);
}

#[track_caller]
fn assert_size(engine: &GameEngine, object: u32, power: u32, toughness: u32) {
    assert_eq!(
        (
            engine.effective_power(object),
            engine.effective_toughness(object)
        ),
        (Some(power), Some(toughness))
    );
}

fn life(engine: &GameEngine, player: usize) -> i32 {
    engine.state.players[player].life
}

fn hand(engine: &GameEngine, player: usize) -> usize {
    engine.state.players[player].hand.len()
}

fn zone(engine: &GameEngine, object: u32) -> Option<Zone> {
    engine.state.objects.get(&object).map(|object| object.zone)
}

fn counters(engine: &GameEngine, object: u32) -> u32 {
    engine.state.objects[&object]
        .counters
        .get(&CounterKind::PlusOnePlusOne)
        .copied()
        .unwrap_or(0)
}

fn protect_from_enchantments(engine: &mut GameEngine, object: u32) {
    engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(object),
        kind: ContinuousEffectKind::Layer6AddProtection(ProtectionQuality::CardType(
            ProtectionCardType::Enchantment,
        )),
        condition: None,
        duration: EffectDuration::Indefinite,
        timestamp: engine.state.command_index + 1,
    });
}

fn attack(engine: &mut GameEngine, attackers: Vec<u32>) {
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    pass_priority_round(engine);
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
    engine
        .apply_scenario_command(0, &declare_attackers(attackers))
        .expect("declare attackers");
}

/// Answer "you may pay ..." for P0.
fn pay(engine: &mut GameEngine, paid: bool) {
    if !paid {
        let decline = submit_resolution_decision(ResolutionChoiceDecision::Decline);
        engine.apply_scenario_command(0, &decline).expect("decline");
        return;
    }
    grant_pool(engine, 0);
    let before = engine.state.players[0].mana_pool.clone();
    let branch = submit_resolution_decision(ResolutionChoiceDecision::SelectBranch);
    engine
        .apply_scenario_command(0, &branch)
        .expect("choose to pay");
    if engine.state.pending_resolution.is_some() {
        submit_mana_resolution_decision(engine, 0, ResolutionChoiceDecision::PayMana)
            .expect("pay the mana");
    }
    assert_ne!(engine.state.players[0].mana_pool, before, "mana was spent");
}

// ---------------------------------------------------------------------------
// The issue's two cards and the Royal Role
// ---------------------------------------------------------------------------

#[test]
fn issue_304_royal_role_enters_attached_to_another_target_creature_you_control() {
    for card in ["charmed_clothier", "redtooth_genealogist"] {
        let mut engine = new_engine(304_001);
        let host = bears(&mut engine, 0);
        let foreign = bears(&mut engine, 1);
        cast(&mut engine, card, vec![]);
        let source = battlefield_object_for_card(&engine, 0, card);
        for illegal in [source, foreign] {
            assert!(
                engine
                    .apply_scenario_command(0, &trigger_answer(target_object(illegal), vec![]))
                    .is_err(),
                "{card}: only another creature you control is a legal target"
            );
        }
        trigger(&mut engine, target_object(host));
        assert_roles(&engine, 0, &[("royal_role", host)]);
        assert_size(&engine, host, 3, 3);
        let role = battlefield_token_oids(&engine, 0, "royal_role")[0];
        assert!(engine.state.objects[&role].is_token());
        assert_eq!(engine.effective_power(role), None);
    }
}

#[test]
fn issue_304_the_role_token_is_announced_before_its_attachment() {
    let mut engine = new_engine(304_002);
    let host = bears(&mut engine, 0);
    announce(&mut engine, "royal_treatment", target_object(host));
    engine.apply_scenario_command(0, &pass()).unwrap();
    let batch = engine.apply_scenario_command(1, &pass()).unwrap();
    let role = battlefield_token_oids(&engine, 0, "royal_role")[0];
    let created = batch
        .events
        .iter()
        .position(
            |event| matches!(&event.ev, Some(Ev::TokenCreated(token)) if token.object_id == role),
        )
        .expect("the token is announced");
    let attached = batch
        .events
        .iter()
        .position(|event| {
            matches!(&event.ev, Some(Ev::AuraAttached(aura))
                if aura.aura_object_id == role)
        })
        .expect("the attachment is announced");
    assert!(created < attached);
    assert!(engine.effective_has_keyword(host, Keyword::Hexproof));
}

#[test]
fn issue_304_royal_role_gives_ward_one() {
    for paid in [false, true] {
        let mut engine = new_engine(304_003);
        let host = bears(&mut engine, 0);
        cast_adventure(&mut engine, "besotted_knight_betroth_the_beast", host);
        assert_size(&engine, host, 3, 3);
        engine.apply_scenario_command(0, &pass()).unwrap();
        inject_card_into_hand(&mut engine, 1, "lightning_bolt");
        grant_pool(&mut engine, 1);
        let slot = hand_index_for_card(&engine, 1, "lightning_bolt");
        engine
            .apply_scenario_command(1, &cast_spell(slot, target_object(host)))
            .expect("P1 targets the warded creature");
        assert_eq!(engine.state.stack.len(), 2, "ward triggers");
        pass_priority_round(&mut engine);
        let decision = if paid {
            ResolutionChoiceDecision::PayMana
        } else {
            ResolutionChoiceDecision::Decline
        };
        submit_mana_resolution_decision(&mut engine, 1, decision).expect("answer ward");
        resolve_all(&mut engine);
        assert_eq!(zone(&engine, host) == Some(Zone::Battlefield), !paid);
        if paid {
            assert_roles(&engine, 0, &[]);
        } else {
            assert_roles(&engine, 0, &[("royal_role", host)]);
        }
    }
}

// ---------------------------------------------------------------------------
// CR 303.7a / 704.5z
// ---------------------------------------------------------------------------

#[test]
fn issue_304_a_newer_role_you_control_replaces_the_older_one() {
    let mut engine = new_engine(304_010);
    let host = bears(&mut engine, 0);
    let other = bears(&mut engine, 0);
    cast_adventure(&mut engine, "conceited_witch_price_of_beauty", host);
    cast_adventure(&mut engine, "conceited_witch_price_of_beauty", other);
    assert_roles(&engine, 0, &[("wicked_role", host), ("wicked_role", other)]);
    cast_adventure(&mut engine, "ferocious_werefox_guard_change", host);
    assert_roles(
        &engine,
        0,
        &[("monster_role", host), ("wicked_role", other)],
    );
    assert_eq!(life(&engine, 1), 20, "the Wicked trigger uses the stack");
    resolve_all(&mut engine);
    assert_eq!((life(&engine, 0), life(&engine, 1)), (20, 19));
    assert_size(&engine, host, 3, 3);
    assert!(engine.effective_has_keyword(host, Keyword::Trample));
}

#[test]
fn issue_304_roles_controlled_by_different_players_coexist() {
    let mut engine = new_engine(304_011);
    let host = bears(&mut engine, 0);
    cast(&mut engine, "monstrous_rage", target_object(host));
    assert_size(&engine, host, 5, 3);
    engine.apply_scenario_command(0, &pass()).unwrap();
    inject_card_into_hand(&mut engine, 1, "monstrous_rage");
    grant_pool(&mut engine, 1);
    let slot = hand_index_for_card(&engine, 1, "monstrous_rage");
    engine
        .apply_scenario_command(1, &cast_spell(slot, target_object(host)))
        .unwrap();
    pass_priority_round(&mut engine);
    assert_roles(&engine, 0, &[("monster_role", host)]);
    assert_roles(&engine, 1, &[("monster_role", host)]);
    assert_size(&engine, host, 8, 4);
}

#[test]
fn issue_304_token_doublers_let_the_controller_pick_the_role_that_stays() {
    for keep_first in [false, true] {
        let mut engine = new_engine(304_012);
        inject_permanent_on_battlefield(&mut engine, 0, "doubling_season");
        let host = bears(&mut engine, 0);
        announce_adventure(&mut engine, "conceited_witch_price_of_beauty", host);
        // Raw passes: the shared helper would answer the ordering prompt itself.
        for player in [0, 1] {
            engine.apply_scenario_command(player, &pass()).unwrap();
        }
        let pending = engine.state.pending_resolution.as_ref().expect("order");
        assert_eq!(
            pending.presentation.choice_kind,
            ChoiceKind::SimultaneousEntryOrder
        );
        let mut order = pending.presentation.candidates.clone();
        assert_eq!(order.len(), 2);
        if keep_first {
            order.reverse();
        }
        let kept = order[1];
        engine
            .apply_scenario_command(0, &submit_resolution_choice(order))
            .expect("order the two Roles");
        assert_eq!(
            battlefield_token_oids(&engine, 0, "wicked_role"),
            vec![kept]
        );
        resolve_all(&mut engine);
        assert_eq!(life(&engine, 1), 19, "the other Wicked Role was put away");
        assert_size(&engine, host, 3, 3);
    }
}

// ---------------------------------------------------------------------------
// CR 303.4i and targeting
// ---------------------------------------------------------------------------

#[test]
fn issue_304_a_role_its_host_could_not_wear_is_never_created() {
    let mut engine = new_engine(304_020);
    let protected = bears(&mut engine, 0);
    let plain = bears(&mut engine, 0);
    protect_from_enchantments(&mut engine, protected);
    cast(
        &mut engine,
        "become_brutes",
        vec![in_group(protected, 0), in_group(plain, 0)],
    );
    assert_roles(&engine, 0, &[("monster_role", plain)]);
    for creature in [protected, plain] {
        assert!(engine.effective_has_keyword(creature, Keyword::Haste));
    }
    assert_size(&engine, protected, 2, 2);
}

#[test]
fn issue_304_one_or_two_targets_each_get_their_own_role() {
    let mut engine = new_engine(304_021);
    let mine = bears(&mut engine, 0);
    let theirs = bears(&mut engine, 1);
    cast(
        &mut engine,
        "become_brutes",
        vec![in_group(mine, 0), in_group(theirs, 0)],
    );
    assert_roles(
        &engine,
        0,
        &[("monster_role", mine), ("monster_role", theirs)],
    );
    let third = bears(&mut engine, 0);
    cast(&mut engine, "become_brutes", target_object(third));
    assert_size(&engine, third, 3, 3);
}

#[test]
fn issue_304_an_optional_second_target_only_stops_its_own_role() {
    // Not chosen at all.
    let mut engine = new_engine(304_022);
    let victim = bears(&mut engine, 1);
    cast(&mut engine, "shatter_the_oath", target_object(victim));
    assert_eq!(zone(&engine, victim), Some(Zone::Graveyard));
    assert_roles(&engine, 0, &[]);

    // Chosen, then gone before resolution: the first target is still destroyed.
    let mut engine = new_engine(304_023);
    let victim = bears(&mut engine, 1);
    let host = bears(&mut engine, 0);
    announce(
        &mut engine,
        "shatter_the_oath",
        vec![in_group(victim, 0), in_group(host, 1)],
    );
    cast(&mut engine, "lightning_bolt", target_object(host));
    assert_eq!(zone(&engine, host), Some(Zone::Graveyard));
    pass_priority_round(&mut engine);
    assert_eq!(zone(&engine, victim), Some(Zone::Graveyard));
    assert_roles(&engine, 0, &[]);

    // Both legal.
    let mut engine = new_engine(304_024);
    let victim = inject_permanent_on_battlefield(&mut engine, 1, "doubling_season");
    let host = bears(&mut engine, 0);
    cast(
        &mut engine,
        "shatter_the_oath",
        vec![in_group(victim, 0), in_group(host, 1)],
    );
    assert_eq!(zone(&engine, victim), Some(Zone::Graveyard));
    assert_roles(&engine, 0, &[("wicked_role", host)]);
}

#[test]
fn issue_304_a_spell_whose_only_target_is_gone_does_nothing() {
    let mut engine = new_engine(304_025);
    let host = bears(&mut engine, 0);
    let discard = inject_card_into_hand(&mut engine, 0, BEARS);
    announce(&mut engine, "witchs_mark", target_object(host));
    cast(&mut engine, "lightning_bolt", target_object(host));
    pass_priority_round(&mut engine);
    assert!(engine.state.pending_resolution.is_none(), "CR 608.2b");
    assert_eq!(zone(&engine, discard), Some(Zone::Hand));
    assert_roles(&engine, 0, &[]);
}

// ---------------------------------------------------------------------------
// The other Roles
// ---------------------------------------------------------------------------

#[test]
fn issue_304_cursed_role_sets_base_power_and_toughness() {
    let mut engine = new_engine(304_030);
    cast(&mut engine, "cursed_courtier", vec![]);
    let courtier = battlefield_object_for_card(&engine, 0, "cursed_courtier");
    assert_size(&engine, courtier, 3, 3);
    pass_priority_round(&mut engine);
    assert_roles(&engine, 0, &[("cursed_role", courtier)]);
    assert_size(&engine, courtier, 1, 1);
    assert!(engine.effective_has_keyword(courtier, Keyword::Lifelink));
    // A later +1/+1 effect still applies on top of the set value (CR 613.4b-c).
    cast(&mut engine, "giant_growth", target_object(courtier));
    assert_size(&engine, courtier, 4, 4);
    // Replacing the Curse gives the printed size back.
    cast_adventure(&mut engine, "ferocious_werefox_guard_change", courtier);
    assert_size(&engine, courtier, 7, 7);
}

#[test]
fn issue_304_spiteful_hexmage_may_have_to_curse_itself() {
    let mut engine = new_engine(304_031);
    cast(&mut engine, "spiteful_hexmage", vec![]);
    let hexmage = battlefield_object_for_card(&engine, 0, "spiteful_hexmage");
    trigger(&mut engine, target_object(hexmage));
    assert_roles(&engine, 0, &[("cursed_role", hexmage)]);
    assert_size(&engine, hexmage, 1, 1);
}

#[test]
fn issue_304_croaking_curse_makes_its_role_even_if_the_creature_was_tapped() {
    for tapped in [false, true] {
        let mut engine = new_engine(304_032);
        let target = bears(&mut engine, 1);
        engine.state.objects.get_mut(&target).unwrap().tapped = tapped;
        cast_adventure(&mut engine, "vantress_transmuter_croaking_curse", target);
        assert!(engine.state.objects[&target].tapped);
        assert_roles(&engine, 0, &[("cursed_role", target)]);
        assert_size(&engine, target, 1, 1);
    }
}

#[test]
fn issue_304_wicked_role_drains_when_its_host_leaves() {
    let mut engine = new_engine(304_033);
    let host = bears(&mut engine, 0);
    cast_adventure(&mut engine, "conceited_witch_price_of_beauty", host);
    cast(&mut engine, "lightning_bolt", target_object(host));
    assert_roles(&engine, 0, &[]);
    resolve_all(&mut engine);
    assert_eq!((life(&engine, 0), life(&engine, 1)), (20, 19));
}

#[test]
fn issue_304_sorcerer_role_scries_when_its_host_attacks() {
    let mut engine = new_engine(304_034);
    let host = bears(&mut engine, 0);
    cast(&mut engine, "splashy_spellcaster", vec![]);
    let spellcaster = battlefield_object_for_card(&engine, 0, "splashy_spellcaster");
    announce(&mut engine, "lightning_bolt", target_player(1));
    assert!(engine
        .apply_scenario_command(0, &trigger_answer(target_object(spellcaster), vec![]))
        .is_err());
    trigger(&mut engine, target_object(host));
    assert_roles(&engine, 0, &[("sorcerer_role", host)]);
    resolve_all(&mut engine);
    assert_size(&engine, host, 3, 3);
    attack(&mut engine, vec![host]);
    assert_eq!(engine.state.stack.len(), 1);
    pass_priority_round(&mut engine);
    let scry = engine.state.pending_resolution.as_ref().expect("scry 1");
    assert_eq!(scry.deciding_player, 0);
    assert_eq!(scry.presentation.candidates.len(), 1);
}

#[test]
fn issue_304_young_hero_role_grows_only_a_small_creature() {
    let mut engine = new_engine(304_035);
    let small = bears(&mut engine, 0);
    let large = bears(&mut engine, 0);
    for host in [small, large] {
        inject_permanent_on_battlefield(&mut engine, 0, "embereth_veteran");
        let veteran = battlefield_object_for_card(&engine, 0, "embereth_veteran");
        grant_pool(&mut engine, 0);
        assert!(apply_ability(&mut engine, 0, veteran, 0, target_object(veteran)).is_err());
        apply_ability(&mut engine, 0, veteran, 0, target_object(host)).expect("activate");
        assert_eq!(zone(&engine, veteran), Some(Zone::Graveyard));
        pass_priority_round(&mut engine);
    }
    assert_roles(
        &engine,
        0,
        &[("young_hero_role", small), ("young_hero_role", large)],
    );
    cast(&mut engine, "giant_growth", target_object(large));
    attack(&mut engine, vec![small, large]);
    assert_eq!(engine.state.stack.len(), 1, "toughness 5 does not trigger");
    resolve_all(&mut engine);
    assert_eq!((counters(&engine, small), counters(&engine, large)), (1, 0));
    assert_size(&engine, small, 3, 3);
}

// ---------------------------------------------------------------------------
// The other cards
// ---------------------------------------------------------------------------

#[test]
fn issue_304_living_lectern_draws_only_if_a_chosen_target_is_still_legal() {
    for (choose, remove) in [(false, false), (true, false), (true, true)] {
        let mut engine = new_engine(304_040);
        let host = bears(&mut engine, 0);
        let lectern = inject_permanent_on_battlefield(&mut engine, 0, "living_lectern");
        grant_pool(&mut engine, 0);
        let targets = if choose { target_object(host) } else { vec![] };
        apply_ability(&mut engine, 0, lectern, 0, targets).expect("activate");
        if remove {
            cast(&mut engine, "lightning_bolt", target_object(host));
        }
        let before = hand(&engine, 0);
        pass_priority_round(&mut engine);
        assert_eq!(hand(&engine, 0) - before, usize::from(!remove));
        assert_eq!(roles_of(&engine, 0).len(), usize::from(choose && !remove));
    }
}

#[test]
fn issue_304_cut_in_and_twisted_fealty_use_two_separate_targets() {
    let mut engine = new_engine(304_041);
    let victim = bears(&mut engine, 1);
    let host = bears(&mut engine, 0);
    cast(
        &mut engine,
        "cut_in",
        vec![in_group(victim, 0), in_group(host, 1)],
    );
    assert_eq!(zone(&engine, victim), Some(Zone::Graveyard));
    assert_roles(&engine, 0, &[("young_hero_role", host)]);

    let stolen = bears(&mut engine, 1);
    engine.state.objects.get_mut(&stolen).unwrap().tapped = true;
    cast(
        &mut engine,
        "twisted_fealty",
        vec![in_group(stolen, 0), in_group(stolen, 1)],
    );
    assert_eq!(engine.state.objects[&stolen].controller, 0);
    assert!(!engine.state.objects[&stolen].tapped);
    assert!(engine.effective_has_keyword(stolen, Keyword::Haste));
    assert_roles(
        &engine,
        0,
        &[("young_hero_role", host), ("wicked_role", stolen)],
    );
}

#[test]
fn issue_304_diminisher_witch_curses_only_when_bargained() {
    for bargained in [false, true] {
        let mut engine = new_engine(304_042);
        let target = bears(&mut engine, 1);
        let treasure = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
        inject_card_into_hand(&mut engine, 0, "diminisher_witch");
        grant_pool(&mut engine, 0);
        let costs = if bargained {
            vec![CastCostGroupSelection {
                group_index: 0,
                option_index: 0,
                battlefield_objects: Some(CostObjectRefs {
                    objects: vec![CostObjectRef {
                        object_id: treasure,
                        zone_change_generation: engine
                            .state
                            .zone_change_generation
                            .get(&treasure)
                            .copied()
                            .unwrap_or(0),
                    }],
                }),
                ..Default::default()
            }]
        } else {
            vec![]
        };
        let slot = hand_index_for_card(&engine, 0, "diminisher_witch");
        engine
            .apply_scenario_command(0, &cast_spell_with_cast_cost_groups(slot, vec![], costs))
            .expect("cast Diminisher Witch");
        pass_priority_round(&mut engine);
        if bargained {
            trigger(&mut engine, target_object(target));
            assert_roles(&engine, 0, &[("cursed_role", target)]);
            assert_size(&engine, target, 1, 1);
        } else {
            assert!(engine.state.stack.is_empty());
            assert_roles(&engine, 0, &[]);
        }
    }
}

#[test]
fn issue_304_eriettes_whisper_discards_and_makes_a_wicked_role() {
    let mut engine = new_engine(304_043);
    let host = bears(&mut engine, 0);
    let before = hand(&engine, 1);
    assert!(before >= 2);
    let mut opponent = target_player(1).remove(0);
    opponent.group_index = 0;
    cast(
        &mut engine,
        "eriettes_whisper",
        vec![opponent, in_group(host, 1)],
    );
    let pending = engine.state.pending_resolution.as_ref().expect("discard");
    assert_eq!(pending.deciding_player, 1);
    let chosen = pending.presentation.candidates[..2].to_vec();
    engine
        .apply_scenario_command(1, &submit_resolution_choice(chosen))
        .expect("P1 discards two cards");
    assert_eq!(hand(&engine, 1), before - 2);
    assert_roles(&engine, 0, &[("wicked_role", host)]);
}

#[test]
fn issue_304_witchs_mark_makes_its_role_whether_or_not_a_card_is_discarded() {
    for discard in [false, true] {
        let mut engine = new_engine(304_044);
        let host = bears(&mut engine, 0);
        let fodder = inject_card_into_hand(&mut engine, 0, BEARS);
        cast(&mut engine, "witchs_mark", target_object(host));
        let before = hand(&engine, 0);
        let answer = if discard { vec![fodder] } else { vec![] };
        engine
            .apply_scenario_command(0, &submit_resolution_choice(answer))
            .expect("answer the optional discard");
        assert_eq!(hand(&engine, 0), before + usize::from(discard));
        assert_roles(&engine, 0, &[("wicked_role", host)]);
    }
}

#[test]
fn issue_304_protective_parents_may_choose_no_creature() {
    for choose in [false, true] {
        let mut engine = new_engine(304_045);
        let host = bears(&mut engine, 0);
        let parents = inject_permanent_on_battlefield(&mut engine, 0, "protective_parents");
        cast(&mut engine, "lightning_bolt", target_object(parents));
        trigger(
            &mut engine,
            if choose { target_object(host) } else { vec![] },
        );
        assert_eq!(roles_of(&engine, 0).len(), usize::from(choose));
    }
}

#[test]
fn issue_304_reflexive_roles_target_only_after_the_payment() {
    for paid in [false, true] {
        let mut engine = new_engine(304_046);
        let host = bears(&mut engine, 0);
        cast(&mut engine, "merry_bards", vec![]);
        pass_priority_round(&mut engine);
        if !paid {
            pay(&mut engine, false);
            assert!(engine.state.stack.is_empty());
            assert_roles(&engine, 0, &[]);
            continue;
        }
        pay(&mut engine, true);
        trigger(&mut engine, target_object(host));
        assert_roles(&engine, 0, &[("young_hero_role", host)]);
    }
}

#[test]
fn issue_304_spellbook_vendor_offers_its_role_at_each_of_your_combats() {
    let mut engine = new_engine(304_047);
    let vendor = inject_permanent_on_battlefield(&mut engine, 0, "spellbook_vendor");
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("to combat");
    assert_eq!(engine.state.turn_step, TurnStep::BeginCombat);
    assert_eq!(engine.state.stack.len(), 1);
    pass_priority_round(&mut engine);
    pay(&mut engine, true);
    trigger(&mut engine, target_object(vendor));
    assert_roles(&engine, 0, &[("sorcerer_role", vendor)]);
}

#[test]
fn issue_304_unassuming_sage_pays_for_its_own_role() {
    for paid in [false, true] {
        let mut engine = new_engine(304_048);
        cast(&mut engine, "unassuming_sage", vec![]);
        let sage = battlefield_object_for_card(&engine, 0, "unassuming_sage");
        pass_priority_round(&mut engine);
        if paid {
            pay(&mut engine, true);
            assert_roles(&engine, 0, &[("sorcerer_role", sage)]);
        } else {
            pay(&mut engine, false);
            assert_roles(&engine, 0, &[]);
        }
    }
}

#[test]
fn issue_304_the_role_is_not_created_when_its_creature_is_already_gone() {
    let mut engine = new_engine(304_049);
    cast(&mut engine, "cursed_courtier", vec![]);
    let courtier = battlefield_object_for_card(&engine, 0, "cursed_courtier");
    cast(&mut engine, "lightning_bolt", target_object(courtier));
    assert_eq!(zone(&engine, courtier), Some(Zone::Graveyard));
    resolve_all(&mut engine);
    assert_roles(&engine, 0, &[]);
}

#[test]
fn issue_304_twisted_sewer_witch_gives_every_rat_a_role() {
    let mut engine = new_engine(304_050);
    let rat = inject_creature_on_battlefield(&mut engine, 0, "burglar_rat");
    let foreign_rat = inject_creature_on_battlefield(&mut engine, 1, "burglar_rat");
    let other = bears(&mut engine, 0);
    cast(&mut engine, "twisted_sewer-witch", vec![]);
    resolve_all(&mut engine);
    answer_simultaneous_entry_order_in_engine_order(&mut engine);
    let token = battlefield_token_oids(&engine, 0, "rat_b_1_1_cant_block")[0];
    assert_roles(&engine, 0, &[("wicked_role", rat), ("wicked_role", token)]);
    assert_size(&engine, token, 2, 2);
    assert_size(&engine, foreign_rat, 2, 2);
    assert_size(&engine, other, 2, 2);
}

#[test]
fn issue_304_gylwain_gives_the_entering_creature_the_chosen_role() {
    let mut engine = new_engine(304_051);
    cast(&mut engine, "gylwain,_casting_director", vec![]);
    let gylwain = battlefield_object_for_card(&engine, 0, "gylwain,_casting_director");
    trigger_mode(&mut engine, 0, vec![]);
    assert_roles(&engine, 0, &[("royal_role", gylwain)]);
    cast(&mut engine, BEARS, vec![]);
    let entered = battlefield_object_for_card(&engine, 0, BEARS);
    trigger_mode(&mut engine, 2, vec![]);
    assert_roles(
        &engine,
        0,
        &[("royal_role", gylwain), ("monster_role", entered)],
    );
    cast(&mut engine, "raise_the_alarm", vec![]);
    answer_simultaneous_entry_order_in_engine_order(&mut engine);
    assert!(engine.state.stack.is_empty(), "tokens do not trigger it");
    assert!(engine.state.pending_triggers.is_empty());
}

#[test]
fn issue_304_charming_scoundrel_offers_three_modes() {
    let mut engine = new_engine(304_052);
    cast(&mut engine, "charming_scoundrel", vec![]);
    let scoundrel = battlefield_object_for_card(&engine, 0, "charming_scoundrel");
    trigger_mode(&mut engine, 2, target_object(scoundrel));
    assert_roles(&engine, 0, &[("wicked_role", scoundrel)]);

    let mut engine = new_engine(304_053);
    cast(&mut engine, "charming_scoundrel", vec![]);
    trigger_mode(&mut engine, 1, vec![]);
    assert_eq!(battlefield_token_oids(&engine, 0, "treasure").len(), 1);

    let mut engine = new_engine(304_054);
    cast(&mut engine, "charming_scoundrel", vec![]);
    trigger_mode(&mut engine, 0, vec![]);
    let before = hand(&engine, 0);
    let card = engine.state.players[0].hand[0];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![card]))
        .expect("discard a card");
    assert_eq!(zone(&engine, card), Some(Zone::Graveyard));
    assert_eq!(hand(&engine, 0), before, "discarded one, drew one");
}

#[test]
fn issue_304_the_witchs_vanity_chapters() {
    let mut engine = new_engine(304_055);
    let small = bears(&mut engine, 1);
    let host = bears(&mut engine, 0);
    cast(&mut engine, "the_witchs_vanity", vec![]);
    trigger(&mut engine, target_object(small));
    assert_eq!(zone(&engine, small), Some(Zone::Graveyard));
    let saga = battlefield_object_for_card(&engine, 0, "the_witchs_vanity");
    for _ in 0..400 {
        if engine.state.objects[&saga].zone != Zone::Battlefield {
            break;
        }
        if !engine.state.pending_triggers.is_empty()
            && engine
                .apply_scenario_command(0, &trigger_answer(target_object(host), vec![]))
                .is_ok()
        {
            continue;
        }
        resolve_cleanup_discards_if_any(&mut engine);
        let player = engine.state.priority_player_id();
        engine
            .apply_scenario_command(player, &pass())
            .expect("pass");
    }
    assert_eq!(zone(&engine, saga), Some(Zone::Graveyard));
    assert_eq!(battlefield_token_oids(&engine, 0, "food").len(), 1);
    assert_roles(&engine, 0, &[("wicked_role", host)]);
}

#[test]
fn issue_304_giant_inheritance_makes_monsters_and_returns_to_hand() {
    let mut engine = new_engine(304_056);
    let host = bears(&mut engine, 0);
    let ally = bears(&mut engine, 0);
    cast(&mut engine, "giant_inheritance", target_object(host));
    assert_size(&engine, host, 7, 7);
    let aura = battlefield_object_for_card(&engine, 0, "giant_inheritance");
    attack(&mut engine, vec![host, ally]);
    trigger(&mut engine, target_object(ally));
    assert_roles(&engine, 0, &[("monster_role", ally)]);
    assert!(engine.effective_has_keyword(ally, Keyword::Trample));
    move_permanent_to_graveyard(&mut engine, 0, host);
    engine.apply_scenario_command(0, &pass()).ok();
    resolve_all(&mut engine);
    assert_eq!(zone(&engine, aura), Some(Zone::Hand));
}
