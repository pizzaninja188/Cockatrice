//! Actual-card scenarios for "You may play [up to N] additional land[s] this turn" (#306).
//!
//! CR 305.2/305.2a: a player can play one land on their turn, plus one for each continuous
//! effect that increases that number; the play is legal only while the number they can play is
//! greater than the number already played this turn. A resolving spell or ability creates the
//! effect (CR 611.2a) and it ends in this turn's cleanup step (CR 514.2). Grants are cumulative
//! with each other and with static land-play abilities (Explore, Urban Evolution and Hearthhull
//! rulings). The spell resolves fully before any land is played; the extra play follows normal
//! land timing. Expected values are printed Oracle values, independent of the emitted effects.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::{ContinuousEffectKind, CounterKind, EffectDuration, Keyword};
use tricerules_core::{AffectedScope, GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::HandActionKind;

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", &[]), deck_with("forest", &[])]),
    )
}

fn green(g: u32, c: u32) -> ManaGift {
    ManaGift {
        g,
        c,
        ..Default::default()
    }
}

/// Whether the engine offers `pid` a land play from hand right now.
fn land_play_offered(e: &mut GameEngine, pid: i32) -> bool {
    e.initial_response_batch().legal_by_player[&pid]
        .hand_actions
        .iter()
        .any(|action| action.kind == HandActionKind::HandActionPlayLand as i32)
}

/// Play one more Forest from P0's hand, injecting it so the hand never runs out.
fn play_forest(e: &mut GameEngine) -> Result<rv1::RuledEventBatch, tricerules_core::EngineError> {
    inject_card_into_hand(e, 0, "forest");
    let slot = hand_index_for_card(e, 0, "forest");
    e.apply_scenario_command(0, &play_land(slot))
}

/// Play Forests until the engine refuses one; returns how many it accepted.
fn play_forests_until_refused(e: &mut GameEngine) -> u32 {
    let mut played = 0;
    while land_play_offered(e, 0) {
        play_forest(e).expect("an offered land play is accepted");
        played += 1;
        assert!(played < 20, "land plays never ran out");
    }
    play_forest(e).expect_err("the engine refuses the land it no longer offers");
    played
}

/// Cast a spell from P0's hand and resolve the whole stack.
fn cast_and_resolve(e: &mut GameEngine, card: &str, mana: ManaGift, targets: Vec<rv1::TargetRef>) {
    let object = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = e.state.players[0]
        .hand
        .iter()
        .position(|&candidate| candidate == object)
        .expect("injected card in hand");
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error}"));
    resolve_entire_stack_two_player(e);
}

fn this_turn_land_grants(e: &GameEngine, pid: i32) -> Vec<u32> {
    e.state
        .continuous_effects
        .iter()
        .filter(|effect| {
            effect.affected == AffectedScope::Player(pid)
                && effect.duration == EffectDuration::UntilEndOfTurn
        })
        .filter_map(|effect| match effect.kind {
            ContinuousEffectKind::ExtraLandPlays(count) => Some(count),
            _ => None,
        })
        .collect()
}

/// Pass priority until `pid`'s precombat main phase with an empty stack.
fn advance_to_main1_of(e: &mut GameEngine, pid: i32) {
    let start = e.state.turn_instance;
    for _ in 0..400 {
        resolve_cleanup_discards_if_any(e);
        if e.state.turn_instance > start
            && e.state.active_player_id() == pid
            && e.state.turn_step == TurnStep::Main1
            && e.state.stack.is_empty()
        {
            return;
        }
        let priority = e.state.priority_player_id();
        e.apply_scenario_command(priority, &pass())
            .expect("advance the turn");
    }
    panic!("never reached P{pid}'s main phase");
}

/// P0's permanent enters through the engine, so its static abilities apply.
fn enter_battlefield(e: &mut GameEngine, card: &str) -> u32 {
    inject_card_into_hand(e, 0, card);
    move_ready_to_battlefield(e, 0, card)
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let top = inject_library_card(e, player, card_id);
    e.state.players[player].library.retain(|&oid| oid != top);
    e.state.players[player].library.push_front(top);
    top
}

#[test]
fn explore_resolves_fully_then_allows_exactly_one_more_land_this_turn() {
    let mut e = engine(306_001);
    play_forest(&mut e).expect("the turn's normal land play");
    assert!(
        !land_play_offered(&mut e, 0),
        "one land per turn without effects"
    );
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();

    cast_and_resolve(&mut e, "explore", green(1, 1), vec![]);

    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "Explore draws a card (the cast card left the hand, the draw replaced it)"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(
        e.state.lands_played_this_turn, 1,
        "no land is played as it resolves"
    );
    assert_eq!(this_turn_land_grants(&e, 0), [1]);
    assert!(
        this_turn_land_grants(&e, 1).is_empty(),
        "only its controller"
    );
    assert_eq!(play_forests_until_refused(&mut e), 1);
    assert_eq!(e.state.lands_played_this_turn, 2);
    assert!(!land_play_offered(&mut e, 1), "the opponent gains nothing");
}

#[test]
fn grants_add_to_each_other_and_to_static_land_plays_then_end_in_cleanup() {
    let mut e = engine(306_002);
    enter_battlefield(&mut e, "exploration");
    cast_and_resolve(&mut e, "explore", green(1, 1), vec![]);
    cast_and_resolve(&mut e, "summer_bloom", green(1, 1), vec![]);
    cast_and_resolve(&mut e, "explore", green(1, 1), vec![]);
    let mut grants = this_turn_land_grants(&e, 0);
    grants.sort_unstable();
    assert_eq!(grants, [1, 1, 3]);

    assert_eq!(
        play_forests_until_refused(&mut e),
        1 + 1 + 3 + 1 + 1,
        "one normal play, Exploration, Explore, Summer Bloom's three and Explore again"
    );

    end_active_turn(&mut e, 0);
    assert!(
        this_turn_land_grants(&e, 0).is_empty(),
        "the grants end in the cleanup step of the turn they were made"
    );
    advance_to_main1_of(&mut e, 0);
    assert_eq!(e.state.lands_played_this_turn, 0);
    assert_eq!(
        play_forests_until_refused(&mut e),
        2,
        "only the normal play and Exploration's static remain"
    );
}

#[test]
fn summer_bloom_allows_up_to_three_more_lands() {
    let mut e = engine(306_003);
    cast_and_resolve(&mut e, "summer_bloom", green(1, 1), vec![]);
    play_forest(&mut e).expect("first land");
    assert!(
        land_play_offered(&mut e, 0),
        "the rest are optional, not required"
    );
    assert_eq!(play_forests_until_refused(&mut e), 3);
    assert_eq!(e.state.lands_played_this_turn, 4);
}

#[test]
fn a_land_play_grant_on_another_players_turn_lets_nobody_play_a_land() {
    let mut e = engine(306_004);
    // P1 holds a grant for P0's turn; only the active player can play lands (CR 305.3).
    e.state
        .continuous_effects
        .push(tricerules_core::ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Player(1),
            kind: ContinuousEffectKind::ExtraLandPlays(1),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: e.state.command_index,
        });
    play_forest(&mut e).expect("P0's own land play");
    assert!(!land_play_offered(&mut e, 0), "P1's grant gives P0 nothing");
    assert!(
        !land_play_offered(&mut e, 1),
        "P1 can't play a land on P0's turn"
    );
}

#[test]
fn urban_evolution_draws_three_then_allows_one_more_land() {
    let mut e = engine(306_005);
    let library_before = e.state.players[0].library.len();
    cast_and_resolve(
        &mut e,
        "urban_evolution",
        ManaGift {
            g: 1,
            u: 1,
            c: 3,
            ..Default::default()
        },
        vec![],
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 3);
    assert_eq!(play_forests_until_refused(&mut e), 2);
}

#[test]
fn adventures_grant_one_more_land_then_cast_the_creature_from_exile() {
    let simic = |c| ManaGift {
        g: 1,
        u: 1,
        c,
        ..Default::default()
    };
    for (index, (card, creature, [adventure_mana, creature_mana], keywords, size, clues)) in [
        (
            "beanstalk_wurm_plant_beans",
            "Beanstalk Wurm",
            [green(1, 1), green(1, 4)],
            &[Keyword::Reach][..],
            (5, 4),
            0,
        ),
        (
            "beorn,_reluctant_host_till_and_tend",
            "Beorn, Reluctant Host",
            [green(1, 1), green(1, 4)],
            &[Keyword::Trample],
            (5, 5),
            0,
        ),
        // Tail the Suspect investigates first.
        (
            "kellan,_inquisitive_prodigy_tail_the_suspect",
            "Kellan, Inquisitive Prodigy",
            [simic(0), simic(2)],
            &[Keyword::Flying, Keyword::Vigilance],
            (3, 4),
            1,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(306_010 + index as u64);
        let object = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, adventure_mana);
        let slot = hand_index_for_card(&e, 0, card);
        e.apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
            .unwrap_or_else(|error| panic!("cast the Adventure of {card}: {error}"));
        resolve_entire_stack_two_player(&mut e);

        assert_eq!(
            e.state.objects[&object].zone,
            Zone::Exile,
            "{card} goes on an adventure"
        );
        let clue_count = e.state.players[0]
            .battlefield
            .iter()
            .filter(|oid| e.state.objects[*oid].card_id == "clue")
            .count();
        assert_eq!(clue_count, clues, "{card}");
        assert_eq!(this_turn_land_grants(&e, 0), [1], "{card}");
        assert_eq!(play_forests_until_refused(&mut e), 2, "{card}");

        give_mana(&mut e, 0, creature_mana);
        let action = e.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .find(|action| action.object_id == object)
            .cloned()
            .unwrap_or_else(|| panic!("{creature} castable from exile"));
        assert_eq!(action.card_name, creature);
        let cast = rv1::RuledCommand {
            cmd: Some(Cmd::CastSpell(rv1::CastSpell {
                cast_method: rv1::CastMethod::Normal as i32,
                source: Some(exile_cast_source(
                    object,
                    e.state.zone_change_generation[&object],
                )),
                face_index: 0,
                casting_permission_id: action.casting_permission_id,
                ..Default::default()
            })),
        };
        e.apply_scenario_command(0, &cast)
            .unwrap_or_else(|error| panic!("cast {creature} from exile: {error}"));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&object].zone, Zone::Battlefield);
        let characteristics = e.characteristics(object).unwrap();
        assert_eq!(
            (characteristics.power, characteristics.toughness),
            (Some(size.0), Some(size.1)),
            "{creature}"
        );
        for keyword in keywords {
            assert!(characteristics.keywords.contains(keyword), "{creature}");
        }
    }
}

#[test]
fn scale_the_heights_with_and_without_its_optional_target() {
    // With a target: counter, 2 life, an extra land play and a draw.
    let mut e = engine(306_020);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let library_before = e.state.players[0].library.len();
    cast_and_resolve(
        &mut e,
        "scale_the_heights",
        green(1, 2),
        target_object(bears),
    );
    assert_eq!(
        e.state.objects[&bears].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "any creature may be the target"
    );
    assert_eq!(e.state.players[0].life, 22);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(play_forests_until_refused(&mut e), 2);

    // With no target chosen: everything else still happens.
    let mut e = engine(306_021);
    let library_before = e.state.players[0].library.len();
    cast_and_resolve(&mut e, "scale_the_heights", green(1, 2), vec![]);
    assert_eq!(e.state.players[0].life, 22);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(play_forests_until_refused(&mut e), 2);
}

#[test]
fn scale_the_heights_with_an_illegal_target_does_not_resolve() {
    let mut e = engine(306_022);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let library_before = e.state.players[0].library.len();
    let object = inject_card_into_hand(&mut e, 0, "scale_the_heights");
    give_mana(&mut e, 0, green(1, 2));
    let slot = hand_index_for_card(&e, 0, "scale_the_heights");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(bears)))
        .expect("cast Scale the Heights");
    move_permanent_to_graveyard(&mut e, 0, bears);
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&object].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].life, 20,
        "no life gained (2020-09-25 ruling)"
    );
    assert_eq!(e.state.players[0].library.len(), library_before, "no draw");
    assert!(
        this_turn_land_grants(&e, 0).is_empty(),
        "no extra land play"
    );
    assert_eq!(play_forests_until_refused(&mut e), 1);
}

#[test]
fn enter_the_unknown_explores_with_your_creature_and_allows_one_more_land() {
    let mut e = engine(306_030);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let top = seat_on_top(&mut e, 0, "forest");
    cast_and_resolve(
        &mut e,
        "enter_the_unknown",
        green(1, 0),
        target_object(bears),
    );
    assert_eq!(
        e.state.objects[&top].zone,
        Zone::Hand,
        "a revealed land goes to hand"
    );
    assert_eq!(
        e.state.objects[&bears].counter_count(CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(play_forests_until_refused(&mut e), 2);

    // Only a creature you control is a legal target.
    let mut e = engine(306_031);
    let theirs = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "enter_the_unknown");
    give_mana(&mut e, 0, green(1, 0));
    let slot = hand_index_for_card(&e, 0, "enter_the_unknown");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(theirs)))
        .expect_err("an opponent's creature is not a legal target");
}

#[test]
fn escape_to_the_wilds_exiles_five_with_play_permission_and_allows_one_more_land() {
    let mut e = engine(306_040);
    let exiled_land = seat_on_top(&mut e, 0, "forest");
    cast_and_resolve(
        &mut e,
        "escape_to_the_wilds",
        ManaGift {
            r: 1,
            g: 1,
            c: 3,
            ..Default::default()
        },
        vec![],
    );
    let permitted: Vec<u32> = e
        .state
        .active_exile_play_permissions
        .iter()
        .filter(|permission| permission.player_id == 0)
        .map(|permission| permission.object_id)
        .collect();
    assert_eq!(
        permitted.len(),
        5,
        "the top five cards are exiled with permission"
    );
    assert!(permitted.contains(&exiled_land));
    assert_eq!(e.state.objects[&exiled_land].zone, Zone::Exile);

    // The additional land play need not come from among the exiled cards (2019-10-04 ruling),
    // and an exiled land uses one of the turn's land plays.
    play_forest(&mut e).expect("a land from hand");
    let generation = e.state.zone_change_generation[&exiled_land];
    e.apply_scenario_command(
        0,
        &rv1::RuledCommand {
            cmd: Some(Cmd::PlayLand(rv1::PlayLand {
                resolution_prompt_id: 0,
                source: Some(rv1::LandSource {
                    location: Some(rv1::land_source::Location::ExileObjectId(exiled_land)),
                    expected_zone_change_generation: Some(generation),
                }),
                face_index: 0,
            })),
        },
    )
    .expect("the exiled land uses the additional land play");
    assert_eq!(e.state.objects[&exiled_land].zone, Zone::Battlefield);
    assert_eq!(e.state.lands_played_this_turn, 2);
    assert!(!land_play_offered(&mut e, 0));
}

fn equip_sword(e: &mut GameEngine, sword: u32, host: u32) {
    give_mana(e, 0, green(0, 2));
    apply_ability(e, 0, sword, 0, target_object(host)).expect("equip");
    resolve_entire_stack_two_player(e);
}

fn hit_player_one(e: &mut GameEngine, host: u32) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("leave main 1");
    pass_priority_round(e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    let assignment = e.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .iter()
        .find(|a| a.attacker_object_id == host && a.defending_player_id == 1)
        .cloned()
        .expect("legal attack");
    e.apply_scenario_command(
        0,
        &rv1::RuledCommand {
            cmd: Some(Cmd::DeclareAttackers(rv1::DeclareAttackers {
                assignments: vec![assignment],
            })),
        },
    )
    .expect("declare the attacker");
    pass_priority_round(e);
    if !e.state.combat.as_ref().unwrap().blockers_declared {
        e.apply_scenario_command(1, &declare_blockers(vec![]))
            .expect("no blocks");
    }
    pass_priority_round(e);
}

#[test]
fn sword_of_forge_and_frontier_grants_a_land_play_per_combat_damage_trigger() {
    let mut e = engine(306_050);
    let sword = enter_battlefield(&mut e, "sword_of_forge_and_frontier");
    let host = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    equip_sword(&mut e, sword, host);
    let characteristics = e.characteristics(host).unwrap();
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(4), Some(4))
    );
    assert_eq!(
        characteristics.protections,
        [
            tricerules_cards::primitives::ProtectionQuality::Color(tricerules_cards::Color::Red),
            tricerules_cards::primitives::ProtectionQuality::Color(tricerules_cards::Color::Green),
        ]
    );
    play_forest(&mut e).expect("the normal land play, before combat");
    let top_two = [e.state.players[0].library[0], e.state.players[0].library[1]];

    hit_player_one(&mut e, host);
    assert_eq!(e.state.players[1].life, 16);
    assert_eq!(e.state.stack.len(), 1, "one Sword trigger");
    resolve_entire_stack_two_player(&mut e);

    for card in top_two {
        assert_eq!(e.state.objects[&card].zone, Zone::Exile);
        let permission = e
            .state
            .active_exile_play_permissions
            .iter()
            .find(|permission| permission.object_id == card)
            .expect("play permission for each exiled card");
        assert_eq!(
            permission.expires_at_cleanup_turn_instance,
            Some(e.state.turn_instance),
            "you may play those cards this turn"
        );
    }
    assert_eq!(this_turn_land_grants(&e, 0), [1]);
    while e.state.turn_step != TurnStep::Main2 {
        pass_priority_round(&mut e);
    }
    assert_eq!(
        play_forests_until_refused(&mut e),
        1,
        "one more land after combat"
    );
}

fn hearthhull(e: &mut GameEngine, charge: u32) -> u32 {
    let ship = enter_battlefield(e, "hearthhull,_the_worldseed");
    e.state
        .objects
        .get_mut(&ship)
        .unwrap()
        .set_counter(CounterKind::Charge, charge);
    ship
}

/// The engine-published slot of Hearthhull's ability that may sacrifice `land`, if it has one.
fn land_sacrifice_slot(e: &mut GameEngine, ship: u32, land: u32) -> Option<u32> {
    e.initial_response_batch().legal_by_player[&0]
        .cost_choices_by_ability
        .iter()
        .filter(|(key, _)| (**key >> 32) as u32 == ship)
        .find(|(_, choices)| {
            choices
                .choices
                .iter()
                .any(|choice| choice.candidate_ids.contains(&land))
        })
        .map(|(key, _)| (*key & u64::from(u32::MAX)) as u32)
}

fn sacrifice_land_for_cards(
    e: &mut GameEngine,
    ship: u32,
    slot: u32,
    land: u32,
) -> Result<rv1::RuledEventBatch, tricerules_core::EngineError> {
    give_mana(e, 0, green(0, 1));
    let mut command =
        activate_ability_with_costs(ship, slot, vec![], vec![permanent_cost_selection(2, land)]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.expected_zone_change_generation = e
        .state
        .zone_change_generation
        .get(&ship)
        .copied()
        .unwrap_or(0);
    e.apply_scenario_command(0, &command)
}

#[test]
fn hearthhull_at_two_charge_draws_two_drains_and_allows_one_more_land() {
    let mut e = engine(306_060);
    let ship = hearthhull(&mut e, 2);
    play_forest(&mut e).expect("the normal land play");
    let land = battlefield_object_for_card(&e, 0, "forest");
    let library_before = e.state.players[0].library.len();
    let slot = land_sacrifice_slot(&mut e, ship, land).expect("the 2+ ability is offered");

    sacrifice_land_for_cards(&mut e, ship, slot, land).expect("activate the 2+ ability");
    assert!(e.state.objects[&ship].tapped, "{{T}} is part of the cost");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&land].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.len(), library_before - 2);
    assert_eq!(
        e.state.players[1].life, 18,
        "sacrificing a land drains each opponent"
    );
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(play_forests_until_refused(&mut e), 1);
    assert!(
        !e.characteristics(ship).unwrap().is_creature(),
        "below 8 it isn't a creature"
    );
}

#[test]
fn hearthhull_below_two_charge_has_no_draw_ability_and_at_eight_is_a_hasty_flier() {
    let mut e = engine(306_061);
    let ship = hearthhull(&mut e, 1);
    play_forest(&mut e).expect("a land to sacrifice");
    let land = battlefield_object_for_card(&e, 0, "forest");
    assert_eq!(
        land_sacrifice_slot(&mut e, ship, land),
        None,
        "the 2+ ability needs two charge counters"
    );
    for slot in 0..4 {
        sacrifice_land_for_cards(&mut e, ship, slot, land)
            .expect_err("no ability can sacrifice the land");
    }
    assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);

    let mut e = engine(306_062);
    let ship = hearthhull(&mut e, 8);
    let characteristics = e.characteristics(ship).unwrap();
    assert!(characteristics.is_creature());
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(6), Some(7))
    );
    for keyword in [Keyword::Flying, Keyword::Vigilance, Keyword::Haste] {
        assert!(characteristics.keywords.contains(&keyword), "{keyword:?}");
    }
}
