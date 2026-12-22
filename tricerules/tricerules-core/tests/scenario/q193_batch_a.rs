//! Actual-card scenarios for the queue-v193 three-family batch.
//!
//! * `q193-01-graveyard-return-activations`: Blessed Ghoul, Clattering Augur,
//!   Talons of Wildwood.
//! * `q193-02-artifact-etb-utility`: Meteorite, Hierophant's Chalice,
//!   Pendulum of Patterns.
//! * `q193-03-flash-artifact-utility`: Etherium Astrolabe, Supply Drop,
//!   Galvanic Key.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules consequence,
//! never a value read back from the definition under test.
//!
//! CR 115.1/601.2c (targets), 118.3 (costs), 119.3 (life loss/gain),
//! 120.3 (damage), 121.1 (draw), 303.4a (Aura attach), 400.7 (new object), 402.1 (hand),
//! 400.3/404.1 (graveyard), 509.1b (can't block), 602.1/602.2 (activated abilities),
//! 602.5a-d (graveyard/hand abilities), 603.6a (entry triggers), 605.1a/605.3b (mana abilities),
//! 608.2b (stale targets/sources), 608.2c (printed order), 611.2c/613.4c/514.2 (pumps),
//! 701.21a (sacrifice as cost), 701.26/701.26b (tap/untap), 702.8a (Flash), 702.15a-b
//! (lifelink), 702.19a-b (trample) and 704.5m (unattached Aura cleanup).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, ChooseTriggerTarget, RuledCommand, TargetRef, TargetRefKind,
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
    let decks = Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]);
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

fn choose_trigger_target(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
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

fn cast_spell_from_hand(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let oid = inject_card_into_hand(e, player, card);
    let p = pid(e, player);
    give_mana(e, p, payment);
    let slot = hand_index_for_card(e, player, card);
    semantic::accepted(e, p, &cast_spell(slot, targets));
    assert_eq!(
        pool(e, player),
        (0, 0, 0, 0, 0, 0),
        "{card}: exact printed cast cost"
    );
    assert_eq!(e.state.objects[&oid].zone, Zone::Stack, "{card}: on stack");
    oid
}

fn cast_to_battlefield(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let oid = cast_spell_from_hand(e, player, card, payment, targets);
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto battlefield"
    );
    oid
}

fn cast_to_parked_etb(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let oid = cast_spell_from_hand(e, player, card, payment, targets);
    pass_both_players(e);
    assert_eq!(
        e.state.objects[&oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto battlefield"
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{card}: entry trigger parked"
    );
    oid
}

fn generation(e: &GameEngine, oid: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&oid)
        .copied()
        .unwrap_or(0)
}

fn graveyard_return_command(e: &GameEngine, source: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Graveyard as i32,
            expected_zone_change_generation: generation(e, source),
            ability_index: 0,
            ..Default::default()
        })),
    }
}

fn move_graveyard_object_to_exile(e: &mut GameEngine, player: usize, object_id: u32) {
    e.state.players[player]
        .graveyard
        .retain(|id| *id != object_id);
    e.state.players[player].exile.push(object_id);
    e.state
        .objects
        .get_mut(&object_id)
        .expect("graveyard object")
        .zone = Zone::Exile;
    *e.state.zone_change_generation.entry(object_id).or_default() += 1;
}

fn activate_with_cost_selection(
    e: &GameEngine,
    source: u32,
    cost_index: u32,
    selected_permanent: u32,
) -> RuledCommand {
    let mut command = activate_ability_with_costs(
        source,
        0,
        vec![],
        vec![permanent_cost_selection(cost_index, selected_permanent)],
    );
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation(e, source);
    command
}

fn mana_activate(e: &mut GameEngine, player: usize, source: u32, option: u32) {
    let p = pid(e, player);
    let mut command = activate_ability_for(e, source, 0, vec![]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.mana_option_index = option;
    semantic::accepted(e, p, &command);
}

fn cast_ready_for_opponent_flash(e: &mut GameEngine) {
    let p0 = pid(e, 0);
    let p1 = pid(e, 1);
    end_active_turn(e, p0);
    advance_to_main1_from_game_start(e);
    assert_eq!(e.state.active_player_id(), p1, "opponent is active");
    e.apply_scenario_command(p1, &pass())
        .expect("active player passes priority in main1");
    assert_eq!(
        e.state.priority_player_id(),
        p0,
        "nonactive player has priority for a flash cast"
    );
}

fn ensure_p0_priority(e: &mut GameEngine) {
    let p0 = e.state.players[0].id;
    if e.state.priority_player_id() != p0 {
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass priority to player 0");
    }
    assert_eq!(e.state.priority_player_id(), p0);
}

fn attack_unblocked(e: &mut GameEngine, attacker: u32) {
    let p0 = pid(e, 0);
    let p1 = pid(e, 1);
    e.apply_scenario_command(p0, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(p0, &pass()).expect("active pass");
    e.apply_scenario_command(p1, &pass())
        .expect("defender pass");
    e.apply_scenario_command(p0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    e.apply_scenario_command(p0, &pass()).expect("active pass");
    e.apply_scenario_command(p1, &pass())
        .expect("defender pass");
    e.apply_scenario_command(p0, &pass()).expect("active pass");
    e.apply_scenario_command(p1, &pass())
        .expect("defender pass to combat damage");
}

fn attack_and_reach_blockers(e: &mut GameEngine, attacker: u32) {
    let p0 = pid(e, 0);
    e.apply_scenario_command(p0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    e.apply_scenario_command(p0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    pass_both_players(e);
}

// ============================================================================
// Family 01: graveyard-return activations
// ============================================================================

#[test]
fn q193_canary_graveyard_simplest_blessed_ghoul() {
    let mut e = engine(193_010_001);
    let p0 = pid(&e, 0);
    let ghoul = cast_to_battlefield(&mut e, 0, "blessed_ghoul", mana(1, 0, 0, 0, 0, 0), vec![]);
    let characteristics = e.characteristics(ghoul).expect("characteristics");
    assert!(characteristics.is_creature());
    assert!(characteristics.has_type("Zombie"));
    assert!(characteristics.has_type("Cleric"));
    assert_eq!(
        characteristics.colors,
        vec![
            tricerules_cards::Color::White,
            tricerules_cards::Color::Black
        ]
    );
    assert_eq!(
        (e.effective_power(ghoul), e.effective_toughness(ghoul)),
        (Some(1), Some(1))
    );
    assert!(e.effective_has_keyword(ghoul, Keyword::Lifelink));

    move_permanent_to_graveyard(&mut e, 0, ghoul);
    assert_eq!(e.state.objects[&ghoul].zone, Zone::Graveyard);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 2));
    assert!(
        e.apply_scenario_command(p0, &graveyard_return_command(&e, ghoul))
            .is_err(),
        "missing colored half is rejected"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 2), "missing colored half");
    // The rejected activation leaves the card in the graveyard and spends no mana.
    assert_eq!(e.state.objects[&ghoul].zone, Zone::Graveyard);

    // Pay the printed {2}{W/B} with its white half.
    give_mana(&mut e, p0, mana(1, 0, 0, 0, 0, 0));
    let command = graveyard_return_command(&e, ghoul);
    semantic::accepted(&mut e, p0, &command);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.stack.len(), 1, "graveyard ability uses the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&ghoul].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&ghoul));
    assert!(!e.state.players[0].graveyard.contains(&ghoul));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q193_canary_graveyard_hardest_clattering_augur() {
    let mut e = engine(193_011_001);
    let p0 = pid(&e, 0);
    let top = seat_on_top(&mut e, 0, &["forest"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opponent_hand = e.state.players[1].hand.clone();
    let augur = cast_to_battlefield(
        &mut e,
        0,
        "clattering_augur",
        mana(0, 0, 1, 0, 0, 1),
        vec![],
    );
    assert!(e.state.pending_triggers.is_empty(), "trigger resolved");
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "the injected cast card leaves and one is drawn"
    );
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (19, 20),
        "controller loses exactly one life"
    );
    assert_eq!(e.state.players[1].hand, opponent_hand);
    let characteristics = e.characteristics(augur).expect("characteristics");
    assert_eq!(characteristics.colors, vec![tricerules_cards::Color::Black]);
    assert_eq!(
        (e.effective_power(augur), e.effective_toughness(augur)),
        (Some(1), Some(1))
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 0, augur),
        vec!["Can't block"]
    );

    move_permanent_to_graveyard(&mut e, 0, augur);
    give_mana(&mut e, p0, mana(0, 0, 2, 0, 0, 2));
    let command = graveyard_return_command(&e, augur);
    semantic::accepted(&mut e, p0, &command);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&augur].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&augur));
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (19, 20));
    assert_eq!(e.state.players[1].hand, opponent_hand);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q193_graveyard_cards_cast_with_exact_characteristics() {
    // Blessed Ghoul can be cast with either half of its hybrid mana cost.
    for (index, payment) in [mana(1, 0, 0, 0, 0, 0), mana(0, 0, 1, 0, 0, 0)]
        .into_iter()
        .enumerate()
    {
        let mut e = engine(193_012_000 + index as u64);
        let ghoul = cast_to_battlefield(&mut e, 0, "blessed_ghoul", payment, vec![]);
        let characteristics = e.characteristics(ghoul).expect("characteristics");
        assert!(characteristics.has_type("Creature"));
        assert!(characteristics.has_type("Zombie"));
        assert!(characteristics.has_type("Cleric"));
        assert_eq!(
            characteristics.colors,
            vec![
                tricerules_cards::Color::White,
                tricerules_cards::Color::Black
            ]
        );
        assert_eq!(
            (e.effective_power(ghoul), e.effective_toughness(ghoul)),
            (Some(1), Some(1))
        );
        assert!(e.effective_has_keyword(ghoul, Keyword::Lifelink));
    }

    // Clattering Augur: {1}{B} 1/1 black Skeleton Shaman with only the can't-block restriction.
    let mut e = engine(193_012_010);
    let augur = cast_to_battlefield(
        &mut e,
        0,
        "clattering_augur",
        mana(0, 0, 1, 0, 0, 1),
        vec![],
    );
    let characteristics = e.characteristics(augur).expect("characteristics");
    assert_eq!(
        characteristics
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        vec!["Creature", "Skeleton", "Shaman"]
    );
    assert_eq!(characteristics.colors, vec![tricerules_cards::Color::Black]);
    assert_eq!(
        (e.effective_power(augur), e.effective_toughness(augur)),
        (Some(1), Some(1))
    );
    assert!(!e.effective_has_keyword(augur, Keyword::Flying));

    // Talons of Wildwood: {1}{G} Aura on the chosen creature, +1/+1 and trample only there.
    let mut e = engine(193_012_020);
    let enchanted = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 0, "hill_giant", 5, 5);
    let talons = cast_to_battlefield(
        &mut e,
        0,
        "talons_of_wildwood",
        mana(0, 0, 0, 0, 1, 1),
        target_object(enchanted),
    );
    let characteristics = e.characteristics(talons).expect("characteristics");
    assert!(!characteristics.is_creature());
    assert!(characteristics.has_type("Enchantment"));
    assert!(characteristics.has_type("Aura"));
    assert_eq!(characteristics.colors, vec![tricerules_cards::Color::Green]);
    assert_eq!(
        (
            e.effective_power(enchanted),
            e.effective_toughness(enchanted)
        ),
        (Some(3), Some(3)),
        "printed +1/+1"
    );
    assert!(e.effective_has_keyword(enchanted, Keyword::Trample));
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(5), Some(5)),
        "the Aura modifies only the enchanted creature"
    );
    assert!(!e.effective_has_keyword(bystander, Keyword::Trample));
}

#[test]
fn q193_graveyard_cards_activate_printed_graveyard_returns() {
    // Each card's exact printed cost, both hybrid halves for Blessed Ghoul.
    let cases: [(&str, Vec<ManaGift>); 3] = [
        (
            "blessed_ghoul",
            vec![mana(1, 0, 0, 0, 0, 2), mana(0, 0, 1, 0, 0, 2)],
        ),
        ("clattering_augur", vec![mana(0, 0, 2, 0, 0, 2)]),
        ("talons_of_wildwood", vec![mana(0, 0, 0, 0, 1, 2)]),
    ];
    for (card, payments) in cases {
        for (payment_index, payment) in payments.into_iter().enumerate() {
            let mut e = engine(193_013_000 + payment_index as u64);
            let p0 = pid(&e, 0);
            let source = inject_graveyard_card(&mut e, 0, card);
            let bystander = inject_graveyard_card(&mut e, 0, "grizzly_bears");
            let before_generation = generation(&e, source);
            give_mana(&mut e, p0, payment);
            let command = graveyard_return_command(&e, source);
            semantic::accepted(&mut e, p0, &command);
            assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact cost");
            assert_eq!(e.state.stack.len(), 1, "{card}: uses the stack");
            assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(e.state.objects[&source].zone, Zone::Hand, "{card}");
            assert!(e.state.players[0].hand.contains(&source), "{card}");
            assert!(!e.state.players[0].graveyard.contains(&source), "{card}");
            assert_eq!(
                e.state.objects[&bystander].zone,
                Zone::Graveyard,
                "{card}: only the source returns"
            );
            assert!(
                generation(&e, source) > before_generation,
                "{card}: returned card is a new object"
            );
            assert!(e.state.stack.is_empty());
        }
    }
}

#[test]
fn q193_graveyard_cards_enforce_keywords_and_entry_order() {
    // Blessed Ghoul's lifelink: an unblocked 1/1 deals 1 and gains its controller 1 life.
    let mut e = engine(193_014_001);
    let ghoul = inject_creature_with_stats(&mut e, 0, "blessed_ghoul", 1, 1);
    attack_unblocked(&mut e, ghoul);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (21, 19),
        "lifelink gains exactly the damage dealt"
    );

    // Clattering Augur cannot be offered or declared as a blocker for an attacking creature.
    let mut e = {
        let decks = Some(vec![
            deck_with("forest", &[]),
            deck_with("forest", &["clattering_augur"]),
        ]);
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            193_014_002,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        advance_to_main1_from_game_start(&mut e);
        e
    };
    let p1 = pid(&e, 1);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let augur = move_ready_to_battlefield(&mut e, 1, "clattering_augur");
    resolve_entire_stack_two_player(&mut e);
    attack_and_reach_blockers(&mut e, attacker);
    let legal = &e.initial_response_batch().legal_by_player[&p1];
    assert!(
        !legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.blocker_id == augur),
        "a forbidden blocker is never offered"
    );
    assert!(
        e.apply_scenario_command(
            p1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: augur,
            }]),
        )
        .is_err(),
        "the engine rejects a forbidden block"
    );
    assert_eq!(e.state.objects[&attacker].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&augur].zone, Zone::Battlefield);

    // Clattering Augur's ETB trigger resolves draw first, then life loss (CR 608.2c).
    let mut e = engine(193_014_003);
    let top = seat_on_top(&mut e, 0, &["forest"]);
    e.state.players[0].life = 1;
    cast_to_battlefield(
        &mut e,
        0,
        "clattering_augur",
        mana(0, 0, 1, 0, 0, 1),
        vec![],
    );
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.players[0].life, 0);
    assert!(
        e.state.players[0].has_lost,
        "losing at zero life after the draw"
    );

    // Talons of Wildwood is an Aura spell: a target that left before resolution fizzles it.
    let mut e = engine(193_014_004);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let talons = cast_spell_from_hand(
        &mut e,
        0,
        "talons_of_wildwood",
        mana(0, 0, 0, 0, 1, 1),
        target_object(target),
    );
    move_permanent_to_graveyard(&mut e, 0, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&talons].zone, Zone::Graveyard);
    assert!(!e.state.players[0].battlefield.contains(&talons));
}

#[test]
fn q193_graveyard_cards_reject_underfunded_wrong_zone_foreign_and_stale() {
    let cases = [
        ("blessed_ghoul", mana(0, 0, 0, 0, 0, 2)),
        ("clattering_augur", mana(0, 0, 2, 0, 0, 1)),
        ("talons_of_wildwood", mana(0, 0, 0, 0, 1, 1)),
    ];
    for (index, (card, payment)) in cases.into_iter().enumerate() {
        // Underfunded graveyard activation rejected atomically.
        let mut e = engine(193_015_000 + index as u64 * 10);
        let p0 = pid(&e, 0);
        let source = inject_graveyard_card(&mut e, 0, card);
        give_mana(&mut e, p0, payment);
        let before = pool(&e, 0);
        let hand_before = e.state.players[0].hand.len();
        assert!(
            e.apply_scenario_command(p0, &graveyard_return_command(&e, source))
                .is_err(),
            "{card}: underfunded activation rejected"
        );
        assert_eq!(pool(&e, 0), before, "{card}: mana preserved");
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
        assert_eq!(e.state.players[0].hand.len(), hand_before);
        assert!(e.state.stack.is_empty());

        // Missing colored half for hybrid/generic cost is also underfunded.
        let mut e = engine(193_015_001 + index as u64 * 10);
        let p0 = pid(&e, 0);
        let source = inject_graveyard_card(&mut e, 0, card);
        give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
        let before = pool(&e, 0);
        assert!(
            e.apply_scenario_command(p0, &graveyard_return_command(&e, source))
                .is_err(),
            "{card}: missing colored mana is rejected"
        );
        assert_eq!(pool(&e, 0), before);
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);

        // The ability only functions in the graveyard.
        let mut e = engine(193_015_002 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, card);

        let p0 = pid(&e, 0);
        give_mana(&mut e, p0, mana(1, 1, 2, 1, 1, 2));
        assert!(
            apply_ability(&mut e, p0, source, 0, vec![]).is_err(),
            "{card}: graveyard ability is not usable from the battlefield"
        );
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);

        // Another player cannot activate the owner's graveyard ability even with the exact cost.
        let mut e = engine(193_015_003 + index as u64 * 10);
        let p0 = pid(&e, 0);
        let p1 = pid(&e, 1);
        let source = inject_graveyard_card(&mut e, 0, card);
        let exact = match card {
            "blessed_ghoul" => mana(1, 0, 0, 0, 0, 2),
            "clattering_augur" => mana(0, 0, 2, 0, 0, 2),
            "talons_of_wildwood" => mana(0, 0, 0, 0, 1, 2),
            _ => unreachable!(),
        };
        give_mana(&mut e, p1, exact);
        e.apply_scenario_command(p0, &pass()).expect("p0 passes");
        assert_eq!(e.state.priority_player_id(), p1);
        assert!(
            e.apply_scenario_command(p1, &graveyard_return_command(&e, source))
                .is_err(),
            "{card}: foreign player cannot activate"
        );
        assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
        assert!(e.state.stack.is_empty());

        // If the source leaves the graveyard before resolution, it is not returned from exile.
        let mut e = engine(193_015_004 + index as u64 * 10);
        let p0 = pid(&e, 0);
        let source = inject_graveyard_card(&mut e, 0, card);
        let exact = match card {
            "blessed_ghoul" => mana(0, 0, 1, 0, 0, 2),
            "clattering_augur" => mana(0, 0, 2, 0, 0, 2),
            "talons_of_wildwood" => mana(0, 0, 0, 0, 1, 2),
            _ => unreachable!(),
        };
        give_mana(&mut e, p0, exact);
        let command = graveyard_return_command(&e, source);
        semantic::accepted(&mut e, p0, &command);
        assert_eq!(e.state.stack.len(), 1);
        move_graveyard_object_to_exile(&mut e, 0, source);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Exile,
            "{card}: stale graveyard source is not moved"
        );
        assert!(!e.state.players[0].hand.contains(&source));
        assert!(e.state.stack.is_empty());
    }

    // Talons of Wildwood requires a creature target to cast.
    let mut e = engine(193_015_090);
    let p0 = pid(&e, 0);
    let talons = inject_card_into_hand(&mut e, 0, "talons_of_wildwood");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "talons_of_wildwood");
    assert!(
        e.apply_scenario_command(p0, &cast_spell(slot, vec![]))
            .is_err(),
        "an Aura spell without a legal creature target cannot be cast"
    );
    assert_eq!(e.state.objects[&talons].zone, Zone::Hand);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 1));
}

// ============================================================================
// Family 02: artifact ETB utility
// ============================================================================

#[test]
fn q193_canary_artifact_simplest_pendulum_of_patterns() {
    let mut e = engine(193_020_001);
    let p0 = pid(&e, 0);
    let top = seat_on_top(&mut e, 0, &["forest"]);
    let pendulum = cast_to_battlefield(
        &mut e,
        0,
        "pendulum_of_patterns",
        mana(0, 0, 0, 0, 0, 2),
        vec![],
    );
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (23, 20),
        "entry trigger gains exactly three life for its controller"
    );
    assert!(e.state.objects[&pendulum].zone == Zone::Battlefield);
    assert!(e.state.pending_triggers.is_empty());
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 5));
    let command = activate_ability_for(&e, pendulum, 0, vec![]);
    semantic::accepted(&mut e, p0, &command);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        e.state.objects[&pendulum].zone,
        Zone::Graveyard,
        "sacrifice cost paid immediately"
    );
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (23, 20));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q193_canary_artifact_hardest_meteorite() {
    let mut e = engine(193_021_001);
    let meteorite = cast_to_parked_etb(&mut e, 0, "meteorite", mana(0, 0, 0, 0, 0, 5), vec![]);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    semantic::accepted(&mut e, p0, &choose_trigger_target(player_target(p1)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (20, 18),
        "exactly two damage to the chosen opponent"
    );
    assert_eq!(e.state.objects[&meteorite].zone, Zone::Battlefield);
    assert!(!e.state.objects[&meteorite].tapped);

    // {T}: Add one mana of any color; green chosen as the hardest nonbasic option here.
    mana_activate(&mut e, 0, meteorite, 4);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 0));
    assert!(e.state.objects[&meteorite].tapped);
    assert!(
        e.state.stack.is_empty(),
        "mana ability does not use the stack"
    );
    let before = pool(&e, 0);
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, meteorite, 0, vec![]))
            .is_err(),
        "tapped source cannot pay {{T}} again"
    );
    assert_eq!(pool(&e, 0), before);
}

#[test]
fn q193_artifact_cards_cast_with_exact_characteristics_and_entry_triggers() {
    let cases = [
        ("meteorite", mana(0, 0, 0, 0, 0, 5)),
        ("hierophants_chalice", mana(0, 0, 0, 0, 0, 3)),
        ("pendulum_of_patterns", mana(0, 0, 0, 0, 0, 2)),
    ];
    for (index, (card, payment)) in cases.into_iter().enumerate() {
        let mut e = engine(193_022_000 + index as u64);
        let source = if card == "pendulum_of_patterns" {
            cast_to_battlefield(&mut e, 0, card, payment, vec![])
        } else {
            let oid = cast_to_parked_etb(&mut e, 0, card, payment, vec![]);
            let p0 = pid(&e, 0);
            let p1 = pid(&e, 1);
            let command = choose_trigger_target(player_target(p1));
            semantic::accepted(&mut e, p0, &command);
            resolve_entire_stack_two_player(&mut e);
            oid
        };
        let characteristics = e.characteristics(source).expect("characteristics");
        assert!(characteristics.has_type("Artifact"));
        assert!(!characteristics.is_creature());
        assert!(
            characteristics.colors.is_empty(),
            "{card}: colorless artifact"
        );
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (None, None)
        );
        assert!(!e.effective_has_keyword(source, Keyword::Flying));
        assert!(!e.state.objects[&source].tapped);
        assert!(
            e.state.pending_triggers.is_empty(),
            "{card}: trigger resolved"
        );
        assert!(e.state.stack.is_empty(), "{card}: entry trigger resolved");
        let expected_life = match card {
            "meteorite" => (20, 18),
            "hierophants_chalice" => (21, 19),
            "pendulum_of_patterns" => (23, 20),
            _ => unreachable!(),
        };
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            expected_life,
            "{card}: exact entry trigger effect"
        );

        // A different artifact entering later does not retrigger the printed entry ability.
        cast_to_battlefield(&mut e, 0, "sol_ring", mana(0, 0, 0, 0, 0, 1), vec![]);
        assert!(
            e.state.pending_triggers.is_empty(),
            "{card}: another artifact's entry does not trigger"
        );
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            expected_life,
            "{card}: life totals unchanged by another artifact"
        );
    }
}

#[test]
fn q193_meteorite_deals_exact_any_target_damage_and_fizzles_stale_targets() {
    // Player targets: opponent or controller.
    for (index, player_index, expected) in [(0u64, 1usize, (20, 18)), (1, 0, (18, 20))] {
        let mut e = engine(193_023_000 + index);
        let p0 = pid(&e, 0);
        cast_to_parked_etb(&mut e, 0, "meteorite", mana(0, 0, 0, 0, 0, 5), vec![]);
        let command = choose_trigger_target(player_target(pid(&e, player_index)));
        semantic::accepted(&mut e, p0, &command);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            expected,
            "meteorite any-target player damage"
        );
    }

    // Creature target: exactly two marked damage on a surviving 5/5.
    let mut e = engine(193_023_010);
    let p0 = pid(&e, 0);
    let bear = inject_creature_with_stats(&mut e, 1, "hill_giant", 5, 5);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_to_parked_etb(&mut e, 0, "meteorite", mana(0, 0, 0, 0, 0, 5), vec![]);
    semantic::accepted(&mut e, p0, &choose_trigger_target(permanent_target(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].damage, 2);
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bystander].damage, 0);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Illegal targets: no target, noncreature artifact, and land.
    let mut e = engine(193_023_020);
    let p0 = pid(&e, 0);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    cast_to_parked_etb(&mut e, 0, "meteorite", mana(0, 0, 0, 0, 0, 5), vec![]);
    for targets in [vec![], permanent_target(artifact), permanent_target(land)] {
        assert!(
            e.apply_scenario_command(p0, &choose_trigger_target(targets.clone()))
                .is_err(),
            "illegal any-target ~{targets:?}"
        );
        assert_eq!(e.state.pending_triggers.len(), 1);
        assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
    }

    // Stale target: after target selection the creature leaves before resolution.
    let mut e = engine(193_023_030);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 5, 5);
    cast_to_parked_etb(&mut e, 0, "meteorite", mana(0, 0, 0, 0, 0, 5), vec![]);
    semantic::accepted(&mut e, p0, &choose_trigger_target(permanent_target(target)));
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bystander].damage, 0);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));
    assert!(e.state.stack.is_empty());

    // Foreign controller cannot choose the trigger target; the trigger stays pending.
    let mut e = engine(193_023_040);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    cast_to_parked_etb(&mut e, 0, "meteorite", mana(0, 0, 0, 0, 0, 5), vec![]);
    assert!(
        e.apply_scenario_command(p1, &choose_trigger_target(player_target(p0)))
            .is_err(),
        "only the trigger controller chooses its target"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    semantic::accepted(&mut e, p0, &choose_trigger_target(player_target(p1)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18);
}

#[test]
fn q193_hierophants_chalice_drains_target_opponent_and_keeps_colorless_mana() {
    let mut e = engine(193_024_001);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let chalice = cast_to_parked_etb(
        &mut e,
        0,
        "hierophants_chalice",
        mana(0, 0, 0, 0, 0, 3),
        vec![],
    );
    // Illegal targets: empty, self player, own permanent; all rejected while pending.
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    for targets in [vec![], player_target(p0), permanent_target(own_bear)] {
        assert!(
            e.apply_scenario_command(p0, &choose_trigger_target(targets))
                .is_err(),
            "only a target opponent is legal"
        );
        assert_eq!(e.state.pending_triggers.len(), 1);
    }
    assert!(
        e.apply_scenario_command(p1, &choose_trigger_target(player_target(p0)))
            .is_err(),
        "foreign player cannot choose the trigger target"
    );
    assert_eq!(e.state.pending_triggers.len(), 1);
    semantic::accepted(&mut e, p0, &choose_trigger_target(player_target(p1)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.state.players[0].life, e.state.players[1].life),
        (21, 19),
        "target opponent loses 1 and controller gains 1"
    );
    assert_eq!(e.state.objects[&chalice].zone, Zone::Battlefield);

    // {T}: Add {C} only.
    mana_activate(&mut e, 0, chalice, 0);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.objects[&chalice].tapped);
    assert!(e.state.stack.is_empty());
    let before = pool(&e, 0);
    assert!(
        e.apply_scenario_command(p0, &activate_ability_for(&e, chalice, 0, vec![]))
            .is_err(),
        "tapped source cannot produce again"
    );
    assert_eq!(pool(&e, 0), before);
}

#[test]
fn q193_artifact_mana_and_activation_costs_reject_illegal_actions_atomically() {
    // Meteorite offers exactly the five colored one-mana options, never colorless.
    for (index, option, expected) in [
        (0u32, 0u32, (1, 0, 0, 0, 0, 0)),
        (1, 1, (0, 1, 0, 0, 0, 0)),
        (2, 2, (0, 0, 1, 0, 0, 0)),
        (3, 3, (0, 0, 0, 1, 0, 0)),
        (4, 4, (0, 0, 0, 0, 1, 0)),
    ] {
        let mut e = engine(193_025_000 + index as u64);
        let source = inject_permanent_on_battlefield(&mut e, 0, "meteorite");
        mana_activate(&mut e, 0, source, option);
        assert_eq!(pool(&e, 0), expected, "meteorite option {option}");
        assert!(e.state.objects[&source].tapped);
        assert!(e.state.stack.is_empty());
    }
    let mut e = engine(193_025_010);
    let p0 = pid(&e, 0);
    let source = inject_permanent_on_battlefield(&mut e, 0, "meteorite");
    let mut bad = activate_ability_for(&e, source, 0, vec![]);
    if let Some(Cmd::ActivateAbility(a)) = bad.cmd.as_mut() {
        a.mana_option_index = 5;
    }
    assert!(
        e.apply_scenario_command(p0, &bad).is_err(),
        "no sixth mana option"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(!e.state.objects[&source].tapped);

    // A tapped Meteorite cannot pay {T} again.
    let mut tapped_e = engine(193_025_011);
    let tapped_p0 = pid(&tapped_e, 0);
    let tapped_source = inject_permanent_on_battlefield(&mut tapped_e, 0, "meteorite");
    tapped_e
        .state
        .objects
        .get_mut(&tapped_source)
        .expect("meteorite")
        .tapped = true;
    assert!(tapped_e
        .apply_scenario_command(
            tapped_p0,
            &activate_ability_for(&tapped_e, tapped_source, 0, vec![]),
        )
        .is_err());
    assert_eq!(pool(&tapped_e, 0), (0, 0, 0, 0, 0, 0));
    assert!(tapped_e.state.stack.is_empty());

    // A foreign player with priority and ample mana cannot activate an untapped Meteorite.
    let mut foreign_e = engine(193_025_012);
    let foreign_p0 = pid(&foreign_e, 0);
    let foreign_p1 = pid(&foreign_e, 1);
    let foreign_meteorite = inject_permanent_on_battlefield(&mut foreign_e, 0, "meteorite");
    give_mana(&mut foreign_e, foreign_p1, mana(1, 1, 1, 1, 1, 5));
    foreign_e
        .apply_scenario_command(foreign_p0, &pass())
        .expect("p0 passes");
    assert_eq!(foreign_e.state.priority_player_id(), foreign_p1);
    let foreign_pool = pool(&foreign_e, 1);
    for option in 0..5 {
        let mut command = activate_ability_for(&foreign_e, foreign_meteorite, 0, vec![]);
        if let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() {
            activation.mana_option_index = option;
        }
        assert!(
            foreign_e
                .apply_scenario_command(foreign_p1, &command)
                .is_err(),
            "foreign player cannot activate Meteorite option {option}"
        );
        assert_eq!(pool(&foreign_e, 1), foreign_pool);
        assert_eq!(
            foreign_e.state.objects[&foreign_meteorite].zone,
            Zone::Battlefield
        );
        assert!(!foreign_e.state.objects[&foreign_meteorite].tapped);
        assert!(foreign_e.state.stack.is_empty());
    }

    // Hierophant's Chalice rejects a tapped source and, separately, foreign activation.
    let mut e = engine(193_025_020);
    let p0 = pid(&e, 0);
    let chalice = inject_permanent_on_battlefield(&mut e, 0, "hierophants_chalice");
    e.state.objects.get_mut(&chalice).expect("chalice").tapped = true;
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, chalice, 0, vec![]))
        .is_err());
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    let mut foreign_e = engine(193_025_021);
    let foreign_p0 = pid(&foreign_e, 0);
    let foreign_p1 = pid(&foreign_e, 1);
    let foreign_chalice = inject_permanent_on_battlefield(&mut foreign_e, 0, "hierophants_chalice");
    give_mana(&mut foreign_e, foreign_p1, mana(1, 1, 1, 1, 1, 5));
    foreign_e
        .apply_scenario_command(foreign_p0, &pass())
        .expect("p0 passes");
    assert_eq!(foreign_e.state.priority_player_id(), foreign_p1);
    let foreign_pool = pool(&foreign_e, 1);
    assert!(
        foreign_e
            .apply_scenario_command(
                foreign_p1,
                &activate_ability_for(&foreign_e, foreign_chalice, 0, vec![]),
            )
            .is_err(),
        "foreign player cannot activate the colorless mana ability"
    );
    assert_eq!(pool(&foreign_e, 1), foreign_pool);
    assert_eq!(
        foreign_e.state.objects[&foreign_chalice].zone,
        Zone::Battlefield
    );
    assert!(!foreign_e.state.objects[&foreign_chalice].tapped);
    assert!(foreign_e.state.stack.is_empty());

    // Pendulum of Patterns: reject underfunded, tapped-source and foreign activations atomically.
    let mut e = engine(193_025_030);
    let p0 = pid(&e, 0);
    let pendulum = inject_permanent_on_battlefield(&mut e, 0, "pendulum_of_patterns");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 4));
    let before = pool(&e, 0);
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, pendulum, 0, vec![]))
        .is_err());
    assert_eq!(pool(&e, 0), before);
    assert_eq!(e.state.objects[&pendulum].zone, Zone::Battlefield);
    assert!(!e.state.objects[&pendulum].tapped);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    e.state.objects.get_mut(&pendulum).expect("pendulum").tapped = true;
    let before = pool(&e, 0);
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, pendulum, 0, vec![]))
        .is_err());
    assert_eq!(pool(&e, 0), before);
    assert_eq!(e.state.objects[&pendulum].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());
    let mut foreign_e = engine(193_025_031);
    let foreign_p0 = pid(&foreign_e, 0);
    let foreign_p1 = pid(&foreign_e, 1);
    let foreign_pendulum =
        inject_permanent_on_battlefield(&mut foreign_e, 0, "pendulum_of_patterns");
    give_mana(&mut foreign_e, foreign_p1, mana(1, 1, 1, 1, 1, 5));
    let foreign_hand = foreign_e.state.players[1].hand.len();
    let foreign_library = foreign_e.state.players[1].library.len();
    let owner_hand = foreign_e.state.players[0].hand.len();
    foreign_e
        .apply_scenario_command(foreign_p0, &pass())
        .expect("p0 passes");
    assert_eq!(foreign_e.state.priority_player_id(), foreign_p1);
    let foreign_pool = pool(&foreign_e, 1);
    assert!(
        foreign_e
            .apply_scenario_command(
                foreign_p1,
                &activate_ability_for(&foreign_e, foreign_pendulum, 0, vec![]),
            )
            .is_err(),
        "foreign player cannot activate Pendulum of Patterns"
    );
    assert_eq!(pool(&foreign_e, 1), foreign_pool);
    assert_eq!(
        foreign_e.state.objects[&foreign_pendulum].zone,
        Zone::Battlefield
    );
    assert!(!foreign_e.state.objects[&foreign_pendulum].tapped);
    assert_eq!(foreign_e.state.players[1].hand.len(), foreign_hand);
    assert_eq!(foreign_e.state.players[1].library.len(), foreign_library);
    assert_eq!(foreign_e.state.players[0].hand.len(), owner_hand);
    assert!(foreign_e.state.players[0].graveyard.is_empty());
    assert!(foreign_e.state.stack.is_empty());
}

// ============================================================================
// Family 03: flash artifact utility
// ============================================================================

#[test]
fn q193_canary_flash_simplest_galvanic_key() {
    let mut e = engine(193_030_001);
    let p0 = pid(&e, 0);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    e.state.objects.get_mut(&artifact).expect("artifact").tapped = true;
    cast_ready_for_opponent_flash(&mut e);
    let key = cast_to_battlefield(&mut e, 0, "galvanic_key", mana(0, 0, 0, 0, 0, 2), vec![]);
    assert!(!e.state.objects[&key].tapped);
    assert!(e.effective_has_keyword(key, Keyword::Flash));
    ensure_p0_priority(&mut e);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
    let command = activate_ability_for(&e, key, 0, target_object(artifact));
    semantic::accepted(&mut e, p0, &command);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&key].tapped, "{{T}} is a cost");
    assert_eq!(e.state.stack.len(), 1, "non-mana ability uses the stack");
    assert!(
        e.state.objects[&artifact].tapped,
        "target untaps on resolution"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        !e.state.objects[&artifact].tapped,
        "target artifact is untapped"
    );
    assert!(e.state.objects[&key].tapped);
    assert!(e.state.stack.is_empty());
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
    let before = pool(&e, 0);
    assert!(
        e.apply_scenario_command(
            p0,
            &activate_ability_for(&e, key, 0, target_object(artifact))
        )
        .is_err(),
        "a tapped Galvanic Key cannot activate again"
    );
    assert_eq!(pool(&e, 0), before);
}

#[test]
fn q193_canary_flash_hardest_supply_drop() {
    let mut e = engine(193_031_001);
    let p0 = pid(&e, 0);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_ready_for_opponent_flash(&mut e);
    let drop = cast_to_parked_etb(&mut e, 0, "supply_drop", mana(0, 0, 0, 0, 0, 3), vec![]);
    assert!(e.effective_has_keyword(drop, Keyword::Flash));
    semantic::accepted(&mut e, p0, &choose_trigger_target(permanent_target(own)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(4)),
        "printed +2/+2 until end of turn"
    );
    assert_eq!(e.state.objects[&drop].zone, Zone::Battlefield);
    ensure_p0_priority(&mut e);

    // {4}, {T}, Sacrifice this artifact: Draw a card.
    let top = seat_on_top(&mut e, 0, &["forest"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 4));
    let command = activate_ability_for(&e, drop, 0, vec![]);
    semantic::accepted(&mut e, p0, &command);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.objects[&drop].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q193_flash_cards_cast_at_instant_speed_with_exact_characteristics() {
    for (index, (card, payment, is_blue, flash)) in [
        ("etherium_astrolabe", mana(0, 1, 0, 0, 0, 2), true, true),
        ("supply_drop", mana(0, 0, 0, 0, 0, 3), false, true),
        ("galvanic_key", mana(0, 0, 0, 0, 0, 2), false, true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(193_032_000 + index as u64);
        let p0 = pid(&e, 0);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        cast_ready_for_opponent_flash(&mut e);
        let source = if card == "supply_drop" {
            let oid = cast_to_parked_etb(&mut e, 0, card, payment, vec![]);
            semantic::accepted(&mut e, p0, &choose_trigger_target(permanent_target(own)));
            resolve_entire_stack_two_player(&mut e);
            oid
        } else {
            cast_to_battlefield(&mut e, 0, card, payment, vec![])
        };
        let characteristics = e.characteristics(source).expect("characteristics");
        assert!(characteristics.has_type("Artifact"), "{card}");
        assert!(!characteristics.is_creature(), "{card}");
        assert_eq!(
            characteristics.colors,
            if is_blue {
                vec![tricerules_cards::Color::Blue]
            } else {
                vec![]
            },
            "{card}: printed colors"
        );
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Flash),
            flash,
            "{card}: Flash"
        );
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Battlefield,
            "{card}: resolved on the opponent's turn"
        );
        assert!(!e.state.objects[&source].tapped, "{card}: enters untapped");
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact cost");
    }

    // Etherium Astrolabe is a colored artifact; the pinned 2008-10-01 ruling keeps its color in
    // every zone and leaves its artifact behavior intact. Confirm blue in hand as well.
    let mut e = engine(193_032_040);
    let astrolabe = inject_card_into_hand(&mut e, 0, "etherium_astrolabe");
    let face_colors = tricerules_cards::registry::global()
        .get("etherium_astrolabe")
        .expect("registry")
        .primary_face()
        .colors();
    assert_eq!(face_colors, vec![tricerules_cards::Color::Blue]);
    assert_eq!(e.state.objects[&astrolabe].zone, Zone::Hand);
}

#[test]
fn q193_etherium_astrolabe_sacrifices_controlled_artifact_to_draw() {
    // Sacrifice another controlled artifact; source remains tapped on the battlefield.
    let mut e = engine(193_033_001);
    let p0 = pid(&e, 0);
    let astrolabe = inject_permanent_on_battlefield(&mut e, 0, "etherium_astrolabe");
    let fodder = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let top = seat_on_top(&mut e, 0, &["forest"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 0));
    let command = activate_with_cost_selection(&e, astrolabe, 2, fodder);
    semantic::accepted(&mut e, p0, &command);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.objects[&astrolabe].tapped);
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert!(
        e.effective_has_keyword(astrolabe, Keyword::Flash),
        "printed Flash"
    );
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.objects[&astrolabe].zone, Zone::Battlefield);
    assert!(e.state.objects[&astrolabe].tapped);
    assert!(e.state.stack.is_empty());

    // The source may sacrifice itself (it is an artifact you control) and still draws.
    let mut e = engine(193_033_002);
    let p0 = pid(&e, 0);
    let astrolabe = inject_permanent_on_battlefield(&mut e, 0, "etherium_astrolabe");
    let top = seat_on_top(&mut e, 0, &["forest"]);
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 0));
    let command = activate_with_cost_selection(&e, astrolabe, 2, astrolabe);
    semantic::accepted(&mut e, p0, &command);
    assert_eq!(e.state.objects[&astrolabe].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.objects[&astrolabe].zone, Zone::Graveyard);

    // Opponents' artifacts and nonartifact permanents are not legal sacrifice costs.
    for (index, make_bad) in [0u32, 1u32].into_iter().enumerate() {
        let mut e = engine(193_033_010 + index as u64);
        let p0 = pid(&e, 0);
        let astrolabe = inject_permanent_on_battlefield(&mut e, 0, "etherium_astrolabe");
        let bad = if make_bad == 0 {
            inject_permanent_on_battlefield(&mut e, 1, "short_sword")
        } else {
            inject_creature_on_battlefield(&mut e, 0, "grizzly_bears")
        };
        give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 0));
        let before = pool(&e, 0);
        let hand_before = e.state.players[0].hand.len();
        assert!(
            e.apply_scenario_command(p0, &activate_with_cost_selection(&e, astrolabe, 2, bad))
                .is_err(),
            "illegal sacrifice selection is rejected"
        );
        assert_eq!(pool(&e, 0), before);
        assert!(!e.state.objects[&astrolabe].tapped);
        assert_eq!(e.state.objects[&bad].zone, Zone::Battlefield);
        assert_eq!(e.state.players[0].hand.len(), hand_before);
        assert!(e.state.stack.is_empty());
    }

    // Underfunded, tapped source, foreign activation, and source-departed-before-resolution.
    let mut e = engine(193_033_020);
    let p0 = pid(&e, 0);
    let astrolabe = inject_permanent_on_battlefield(&mut e, 0, "etherium_astrolabe");
    let fodder = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    assert!(
        e.apply_scenario_command(p0, &activate_with_cost_selection(&e, astrolabe, 2, fodder))
            .is_err(),
        "{{B}} is required, not generic mana"
    );
    assert_eq!(e.state.objects[&fodder].zone, Zone::Battlefield);
    assert!(!e.state.objects[&astrolabe].tapped);
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 0));
    e.state
        .objects
        .get_mut(&astrolabe)
        .expect("astrolabe")
        .tapped = true;
    assert!(
        e.apply_scenario_command(p0, &activate_with_cost_selection(&e, astrolabe, 2, fodder))
            .is_err(),
        "tapped source cannot pay the tap cost"
    );
    assert_eq!(e.state.objects[&fodder].zone, Zone::Battlefield);

    let mut e = engine(193_033_021);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let astrolabe = inject_permanent_on_battlefield(&mut e, 0, "etherium_astrolabe");
    let fodder = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    give_mana(&mut e, p1, mana(0, 0, 1, 0, 0, 0));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(
        e.apply_scenario_command(p1, &activate_with_cost_selection(&e, astrolabe, 2, fodder))
            .is_err(),
        "foreign player cannot activate the artifact"
    );
    assert_eq!(e.state.objects[&fodder].zone, Zone::Battlefield);

    // A source destroyed after activation still resolves the draw (no target to fizzle).
    let mut e = engine(193_033_022);
    let p0 = pid(&e, 0);
    let astrolabe = inject_permanent_on_battlefield(&mut e, 0, "etherium_astrolabe");
    let fodder = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let top = seat_on_top(&mut e, 0, &["forest"]);
    give_mana(&mut e, p0, mana(0, 0, 1, 0, 0, 0));
    let command = activate_with_cost_selection(&e, astrolabe, 2, fodder);
    semantic::accepted(&mut e, p0, &command);
    move_permanent_to_graveyard(&mut e, 0, astrolabe);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.objects[&astrolabe].zone, Zone::Graveyard);
}

#[test]
fn q193_supply_drop_pumps_only_owned_creature_target_and_fizzles_stale_target() {
    // Legal friendly target pumps +2/+2 and expires at cleanup; opponent untargetable.
    let mut e = engine(193_034_001);
    let p0 = pid(&e, 0);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opponent = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    cast_to_parked_etb(&mut e, 0, "supply_drop", mana(0, 0, 0, 0, 0, 3), vec![]);
    for illegal in [
        permanent_target(opponent),
        permanent_target(artifact),
        player_target(p0),
        vec![],
    ] {
        assert!(
            e.apply_scenario_command(p0, &choose_trigger_target(illegal))
                .is_err(),
            "Supply Drop targets only a creature you control"
        );
        assert_eq!(e.state.pending_triggers.len(), 1);
    }
    semantic::accepted(&mut e, p0, &choose_trigger_target(permanent_target(own)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(4), Some(4))
    );
    assert_eq!(
        (e.effective_power(opponent), e.effective_toughness(opponent)),
        (Some(2), Some(2))
    );
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    end_active_turn(&mut e, p0);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "pump expires during cleanup"
    );

    // Stale target: chosen creature leaves before the trigger resolves.
    let mut e = engine(193_034_002);
    let p0 = pid(&e, 0);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 0, "hill_giant", 5, 5);
    let drop = cast_to_parked_etb(&mut e, 0, "supply_drop", mana(0, 0, 0, 0, 0, 3), vec![]);
    semantic::accepted(&mut e, p0, &choose_trigger_target(permanent_target(target)));
    move_permanent_to_graveyard(&mut e, 0, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(5), Some(5)),
        "a fizzled trigger pumps no bystander"
    );
    assert_eq!(
        e.state.objects[&drop].zone,
        Zone::Battlefield,
        "the source remains after its fizzled entry trigger"
    );

    // No creature you control: the trigger never gets a legal target and is not staged.
    let mut e = engine(193_034_003);
    let _opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_to_battlefield(&mut e, 0, "supply_drop", mana(0, 0, 0, 0, 0, 3), vec![]);
    assert!(
        e.state.pending_triggers.is_empty(),
        "no legal target -> entry trigger not staged"
    );

    // Foreign player cannot choose the trigger target.
    let mut e = engine(193_034_004);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_to_parked_etb(&mut e, 0, "supply_drop", mana(0, 0, 0, 0, 0, 3), vec![]);
    assert!(e
        .apply_scenario_command(p1, &choose_trigger_target(permanent_target(own)))
        .is_err());
    assert_eq!(e.state.pending_triggers.len(), 1);
    semantic::accepted(&mut e, p0, &choose_trigger_target(permanent_target(own)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(own), Some(4));
}

#[test]
fn q193_galvanic_key_untaps_any_artifact_and_fizzles_stale_target() {
    // Own or opponent artifact, tapped or already untapped (legal no-op), exact {3},{T}.
    for (index, controller, initial_tapped, expected) in [
        (0u64, 0usize, true, false),
        (1, 1, true, false),
        (2, 0, false, false),
    ] {
        let mut e = engine(193_035_000 + index);
        let p0 = pid(&e, 0);
        let key = inject_permanent_on_battlefield(&mut e, 0, "galvanic_key");
        let artifact = inject_permanent_on_battlefield(&mut e, controller, "short_sword");
        e.state.objects.get_mut(&artifact).expect("artifact").tapped = initial_tapped;
        give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
        let command = activate_ability_for(&e, key, 0, target_object(artifact));
        semantic::accepted(&mut e, p0, &command);
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
        assert!(e.state.objects[&key].tapped);
        assert_eq!(e.state.stack.len(), 1);
        assert_eq!(e.state.objects[&artifact].tapped, initial_tapped);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&artifact].tapped, expected);
        assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    }

    // Illegal target types and underfunded/tapped/foreign activations are atomic.
    let mut e = engine(193_035_010);
    let p0 = pid(&e, 0);
    let key = inject_permanent_on_battlefield(&mut e, 0, "galvanic_key");
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
    let before = pool(&e, 0);
    for target in [bear, land] {
        assert!(
            e.apply_scenario_command(p0, &activate_ability_for(&e, key, 0, target_object(target)))
                .is_err(),
            "target must be an artifact"
        );
        assert_eq!(pool(&e, 0), before);
        assert!(!e.state.objects[&key].tapped);
        assert!(e.state.stack.is_empty());
    }
    let mut e = engine(193_035_011);
    let p0 = pid(&e, 0);
    let key = inject_permanent_on_battlefield(&mut e, 0, "galvanic_key");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    e.state.objects.get_mut(&artifact).expect("artifact").tapped = true;
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 2));
    assert!(e
        .apply_scenario_command(
            p0,
            &activate_ability_for(&e, key, 0, target_object(artifact))
        )
        .is_err());
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 2));
    assert!(e.state.objects[&artifact].tapped);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    e.state.objects.get_mut(&key).expect("key").tapped = true;
    assert!(e
        .apply_scenario_command(
            p0,
            &activate_ability_for(&e, key, 0, target_object(artifact))
        )
        .is_err());
    let mut e = engine(193_035_012);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let key = inject_permanent_on_battlefield(&mut e, 0, "galvanic_key");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    e.state.objects.get_mut(&artifact).expect("artifact").tapped = true;
    give_mana(&mut e, p1, mana(0, 0, 0, 0, 0, 3));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(
            p1,
            &activate_ability_for(&e, key, 0, target_object(artifact))
        )
        .is_err());
    assert!(e.state.objects[&artifact].tapped);

    // Stale target: target leaves before resolution; costs remain paid and bystander unchanged.
    let mut e = engine(193_035_020);
    let p0 = pid(&e, 0);
    let key = inject_permanent_on_battlefield(&mut e, 0, "galvanic_key");
    let target = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    let bystander = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    e.state.objects.get_mut(&target).expect("target").tapped = true;
    e.state
        .objects
        .get_mut(&bystander)
        .expect("bystander")
        .tapped = true;
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
    let command = activate_ability_for(&e, key, 0, target_object(target));
    semantic::accepted(&mut e, p0, &command);
    move_permanent_to_graveyard(&mut e, 0, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert!(e.state.objects[&bystander].tapped);
    assert!(e.state.objects[&key].tapped);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q193_supply_drop_cost_rejections_and_underfunded_casts() {
    // Supply Drop activation rejects underfunded {3}, tapped source, foreign player atomically.
    let mut e = engine(193_036_001);
    let p0 = pid(&e, 0);
    let drop = inject_permanent_on_battlefield(&mut e, 0, "supply_drop");
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 3));
    let before = pool(&e, 0);
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, drop, 0, vec![]))
        .is_err());
    assert_eq!(pool(&e, 0), before);
    assert_eq!(e.state.objects[&drop].zone, Zone::Battlefield);
    assert!(!e.state.objects[&drop].tapped);
    give_mana(&mut e, p0, mana(0, 0, 0, 0, 0, 1));
    e.state.objects.get_mut(&drop).expect("drop").tapped = true;
    let before = pool(&e, 0);
    assert!(e
        .apply_scenario_command(p0, &activate_ability_for(&e, drop, 0, vec![]))
        .is_err());
    assert_eq!(pool(&e, 0), before);
    assert_eq!(e.state.objects[&drop].zone, Zone::Battlefield);

    let mut e = engine(193_036_002);
    let p0 = pid(&e, 0);
    let p1 = pid(&e, 1);
    let drop = inject_permanent_on_battlefield(&mut e, 0, "supply_drop");
    give_mana(&mut e, p1, mana(0, 0, 0, 0, 0, 4));
    e.apply_scenario_command(p0, &pass()).expect("p0 passes");
    assert!(e
        .apply_scenario_command(p1, &activate_ability_for(&e, drop, 0, vec![]))
        .is_err());
    assert_eq!(e.state.objects[&drop].zone, Zone::Battlefield);

    // All nine cards reject underfunded casts atomically.
    let casts: [(&str, ManaGift); 9] = [
        ("blessed_ghoul", mana(1, 0, 0, 0, 0, 0)),
        ("clattering_augur", mana(0, 0, 1, 0, 0, 1)),
        ("talons_of_wildwood", mana(0, 0, 0, 0, 1, 1)),
        ("meteorite", mana(0, 0, 0, 0, 0, 5)),
        ("hierophants_chalice", mana(0, 0, 0, 0, 0, 3)),
        ("pendulum_of_patterns", mana(0, 0, 0, 0, 0, 2)),
        ("etherium_astrolabe", mana(0, 1, 0, 0, 0, 2)),
        ("supply_drop", mana(0, 0, 0, 0, 0, 3)),
        ("galvanic_key", mana(0, 0, 0, 0, 0, 2)),
    ];
    for (index, (card, cost)) in casts.into_iter().enumerate() {
        let mut e = engine(193_036_100 + index as u64);
        let p0 = pid(&e, 0);
        let oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, p0, underfunded(cost));
        let before = pool(&e, 0);
        let hand_before = e.state.players[0].hand.len();
        let targets = if card == "talons_of_wildwood" {
            let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
            target_object(bear)
        } else {
            vec![]
        };
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(p0, &cast_spell(slot, targets))
                .is_err(),
            "{card}: underfunded cast rejected atomically"
        );
        assert_eq!(pool(&e, 0), before, "{card}: mana preserved");
        assert_eq!(e.state.objects[&oid].zone, Zone::Hand, "{card}");
        assert_eq!(e.state.players[0].hand.len(), hand_before, "{card}");
        assert_eq!(
            (e.state.players[0].life, e.state.players[1].life),
            (20, 20),
            "{card}"
        );
        assert!(e.state.stack.is_empty());
    }
}
