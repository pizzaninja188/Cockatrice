//! CR 115.10 / 608.2h / 613 / 701.26: shared untargeted selection, separate tap/untap actions.
use super::*;
use tricerules_card_model::primitives::{
    Color, ControllerReference, CounterKind, CreatureScopeController, CreatureScopeFilter,
    PermanentTypeFilter, TypeLineAddition,
};

fn setup() -> GameEngine {
    let deck = ["grizzly_bears", "ornithopter", "forest", "short_sword"]
        .into_iter()
        .cycle()
        .take(20)
        .map(str::to_string)
        .collect::<Vec<_>>();
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        225_001,
        &[3, 11],
        20,
        Some(vec![deck.clone(), deck]),
        true,
    )
    .expect("engine");
    // Session admission is still two-player; exercise the generic resolver below that boundary.
    // Keep the extra player ID above the fixture's existing object IDs.
    engine.state.players.push(PlayerState::new(299, 20));
    engine
}

fn deploy(engine: &mut GameEngine, seat: usize, card: &str) -> ObjectId {
    let player = &mut engine.state.players[if seat == 2 { 0 } else { seat }];
    let oid = player
        .library
        .iter()
        .chain(&player.hand)
        .copied()
        .find(|oid| engine.state.objects[oid].card_id == card)
        .expect("fixture card");
    player.library.retain(|id| *id != oid);
    player.hand.retain(|id| *id != oid);
    engine.state.players[seat].battlefield.push(oid);
    let owner = engine.state.players[seat].id;
    let object = engine.state.objects.get_mut(&oid).unwrap();
    object.zone = Zone::Battlefield;
    object.owner = owner;
    object.base_controller = owner;
    object.controller = owner;
    oid
}

fn modify(engine: &mut GameEngine, oid: ObjectId, kind: ContinuousEffectKind) {
    engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(oid),
        kind,
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: 1,
    });
}

fn resolve(engine: &mut GameEngine, effect: SpellEffectKind) {
    resolve_with_target(engine, effect, &[], &[]);
}

fn resolve_with_target(
    engine: &mut GameEngine,
    effect: SpellEffectKind,
    targets: &[ObjectId],
    groups: &[u32],
) {
    resolve_with_source_and_target(engine, effect, targets, groups, None);
}

fn resolve_with_source(engine: &mut GameEngine, effect: SpellEffectKind, source: ObjectId) {
    resolve_with_source_and_target(engine, effect, &[], &[], Some(source));
}

fn resolve_with_source_and_target(
    engine: &mut GameEngine,
    effect: SpellEffectKind,
    targets: &[ObjectId],
    groups: &[u32],
    source: Option<ObjectId>,
) {
    let target_receipts = targets
        .iter()
        .zip(groups)
        .map(|(&object_id, &group_index)| StackTarget {
            counter_amount: 0,
            object_id,
            group_index,
            damage_amount: 0,
            kind: rv1::TargetRefKind::Player as i32,
            zone_change_generation: None,
            required_controller: None,
        })
        .collect::<Vec<_>>();
    let top = StackItem {
        phyrexian_symbols_paid_with_life: 0,
        prototyped: false,
        mana_spent_to_cast: Default::default(),
        id: u32::MAX,
        controller: 3,
        card_id: "cryptic_command".into(),
        targets: vec![],
        ability_text: None,
        source_permanent_id: source,
        source_owner: None,
        source_zone_change: 0,
        trigger_use_key: None,
        source_face_change: 0,
        ability_index: None,
        activated_ability: None,
        activated_ability_occurrence: None,
        triggered_ability: None,
        is_triggered: false,
        is_copy: false,
        face_index: 0,
        cast_method: SpellCastMethod::Normal,
        returned_attacker_assignment: None,
        chosen_x: 0,
        chosen_modes: vec![],
        cast_condition_results: vec![],
        cast_occurrence: None,
        cast_by: None,
        cast_cost_receipts: vec![],
        payment_result: CardResultCohort::default(),
        exiled_cohorts: Default::default(),
        copy_exceptions: Vec::new(),
        chaos_warp_owner_instructions: Default::default(),
        resolution_branch_choices: Default::default(),
        blight_receipts: vec![],
        trigger_context: TriggerContext::default(),
    };
    let mut events = vec![];
    let mut result = OperationResults::default();
    let mut cx = EffectCx {
        engine,
        events: &mut events,
        targets,
        targets_by_role: &[],
        target_receipts: &target_receipts,
        target_role_group_indices: &[],
        top: &top,
        controller: 3,
        affected_player: 3,
        spell_label: "mass-effect fixture",
        previous_effect_result: &OperationResults::default(),
        effect_result: &mut result,
        effect_index: 0,
        resume_previous_result: None,
        program_state: None,
    };
    let outcome = match effect {
        SpellEffectKind::TapAll { .. } => tap_all(&mut cx, effect),
        SpellEffectKind::UntapAll { .. } => untap_all(&mut cx, effect),
        SpellEffectKind::DamageAll { .. } => damage_all(&mut cx, effect),
        SpellEffectKind::PutCountersAll { .. } => {
            super::super::pump_counters::put_counters_all(&mut cx, effect)
        }
        SpellEffectKind::PutCountersAllPlaneswalkers { .. } => {
            super::super::pump_counters::put_counters_all_planeswalkers(&mut cx, effect)
        }
        _ => panic!("mass-effect fixture only"),
    };
    assert_eq!(outcome.expect("resolution"), EffectOutcome::Continue);
}

#[test]
fn issue_444_targeted_mass_damage_marks_only_chosen_players_creatures() {
    let mut engine = setup();
    let ours = deploy(&mut engine, 0, "grizzly_bears");
    let chosen = deploy(&mut engine, 1, "grizzly_bears");
    let other = deploy(&mut engine, 2, "grizzly_bears");
    resolve_with_target(
        &mut engine,
        SpellEffectKind::DamageAll {
            amount: 1.into(),
            players: MassPlayerSet::TargetedPlayer {
                group_index: 0,
                kind: TargetKind::AnyPlayer,
            },
            kind: ObjectFilter::default_creature(),
            and_players: None,
            and_target: None,
        },
        &[11],
        &[0],
    );
    assert_eq!(engine.state.objects[&chosen].damage, 1);
    assert_eq!(engine.state.objects[&ours].damage, 0);
    assert_eq!(engine.state.objects[&other].damage, 0);
}

#[test]
fn issue_444_targeted_mass_counters_use_chosen_player_at_resolution() {
    let mut engine = setup();
    let ours = deploy(&mut engine, 0, "grizzly_bears");
    let chosen = deploy(&mut engine, 1, "grizzly_bears");
    let other = deploy(&mut engine, 2, "grizzly_bears");
    modify(
        &mut engine,
        other,
        ContinuousEffectKind::Layer2Control {
            controller: ControllerReference::Fixed(11),
        },
    );
    resolve_with_target(
        &mut engine,
        SpellEffectKind::PutCountersAll {
            counter: CounterKind::PlusOnePlusOne,
            count: 1.into(),
            filter: CreatureScopeFilter {
                controller: Some(CreatureScopeController::TargetedPlayer {
                    group_index: 0,
                    kind: TargetKind::AnyPlayer,
                }),
                ..CreatureScopeFilter::default()
            },
        },
        &[11],
        &[0],
    );
    assert_eq!(
        engine.state.objects[&ours].counter_count(CounterKind::PlusOnePlusOne),
        0
    );
    assert_eq!(
        engine.state.objects[&chosen].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        engine.state.objects[&other].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
}

#[test]
fn ajani_steadfast_loyalty_clause_excludes_its_source_planeswalker() {
    let mut engine = setup();
    let source = deploy(&mut engine, 0, "grizzly_bears");
    let other = deploy(&mut engine, 0, "grizzly_bears");
    let opponent = deploy(&mut engine, 1, "grizzly_bears");
    for object_id in [source, other, opponent] {
        let object = engine
            .state
            .objects
            .get_mut(&object_id)
            .expect("planeswalker");
        object.card_id = "jace_beleren".into();
        object.counters.insert(CounterKind::Loyalty, 3);
    }

    resolve_with_source(
        &mut engine,
        SpellEffectKind::PutCountersAllPlaneswalkers {
            counter: CounterKind::Loyalty,
            count: 1.into(),
            exclude_self: true,
            subtype: None,
        },
        source,
    );

    assert_eq!(
        engine.state.objects[&source].counter_count(CounterKind::Loyalty),
        3,
        "Ajani's -2 clause says each other planeswalker"
    );
    assert_eq!(
        engine.state.objects[&other].counter_count(CounterKind::Loyalty),
        4
    );
    assert_eq!(
        engine.state.objects[&opponent].counter_count(CounterKind::Loyalty),
        3,
        "only planeswalkers controlled by the ability's controller are included"
    );

    for object_id in [source, other, opponent] {
        engine
            .state
            .objects
            .get_mut(&object_id)
            .expect("planeswalker")
            .counters
            .insert(CounterKind::Loyalty, 3);
    }
    engine.state.zone_change_generation.insert(source, 1);
    resolve_with_source(
        &mut engine,
        SpellEffectKind::PutCountersAllPlaneswalkers {
            counter: CounterKind::Loyalty,
            count: 1.into(),
            exclude_self: true,
            subtype: None,
        },
        source,
    );
    assert_eq!(
        engine.state.objects[&source].counter_count(CounterKind::Loyalty),
        4,
        "the returned object has a new generation and is not Ajani's source"
    );
    assert_eq!(
        engine.state.objects[&other].counter_count(CounterKind::Loyalty),
        4
    );
    assert_eq!(
        engine.state.objects[&opponent].counter_count(CounterKind::Loyalty),
        3
    );

    for object_id in [source, other, opponent] {
        engine
            .state
            .objects
            .get_mut(&object_id)
            .expect("planeswalker")
            .counters
            .insert(CounterKind::Loyalty, 3);
    }
    resolve_with_source(
        &mut engine,
        SpellEffectKind::PutCountersAllPlaneswalkers {
            counter: CounterKind::Loyalty,
            count: 1.into(),
            exclude_self: false,
            subtype: None,
        },
        source,
    );
    assert_eq!(
        engine.state.objects[&source].counter_count(CounterKind::Loyalty),
        4,
        "the source is included when exclusion is not requested"
    );
    assert_eq!(
        engine.state.objects[&other].counter_count(CounterKind::Loyalty),
        4
    );
    assert_eq!(
        engine.state.objects[&opponent].counter_count(CounterKind::Loyalty),
        3
    );
}

#[test]
fn issue_444_targeted_player_scope_uses_current_multiplayer_control() {
    let mut engine = setup();
    let caster = deploy(&mut engine, 0, "grizzly_bears");
    let chosen = deploy(&mut engine, 1, "grizzly_bears");
    let other = deploy(&mut engine, 2, "grizzly_bears");
    let scope = MassPlayerSet::TargetedPlayer {
        group_index: 0,
        kind: TargetKind::AnyPlayer,
    };
    let filter = ObjectFilter::default_creature();
    let chosen_player_id = [11];
    let chosen_player = [StackTarget {
        counter_amount: 0,
        object_id: 11,
        group_index: 0,
        damage_amount: 0,
        kind: rv1::TargetRefKind::Player as i32,
        zone_change_generation: None,
        required_controller: None,
    }];
    assert_eq!(
        scoped_battlefield_objects(&engine, 3, scope, &filter, &chosen_player),
        [chosen]
    );
    modify(
        &mut engine,
        other,
        ContinuousEffectKind::Layer2Control {
            controller: ControllerReference::Fixed(11),
        },
    );
    assert_eq!(
        scoped_battlefield_objects(&engine, 3, scope, &filter, &chosen_player),
        [chosen, other]
    );
    resolve_with_target(
        &mut engine,
        SpellEffectKind::TapAll {
            players: scope,
            filter: filter.clone(),
        },
        &chosen_player_id,
        &[0],
    );
    assert!(!engine.state.objects[&caster].tapped);
    assert!(engine.state.objects[&chosen].tapped && engine.state.objects[&other].tapped);
    resolve_with_target(
        &mut engine,
        SpellEffectKind::UntapAll {
            players: scope,
            filter,
        },
        &[],
        &[],
    );
    assert!(
        engine.state.objects[&chosen].tapped && engine.state.objects[&other].tapped,
        "an invalidated player target cannot fall back to the caster or all players"
    );
}

#[test]
fn scopes_use_current_controllers_in_deterministic_battlefield_order() {
    let mut engine = setup();
    let ours = deploy(&mut engine, 0, "grizzly_bears");
    let stolen = deploy(&mut engine, 1, "grizzly_bears");
    let opponent = deploy(&mut engine, 2, "grizzly_bears");
    let filter = ObjectFilter::default_creature();
    assert_eq!(
        scoped_battlefield_objects(&engine, 3, RelativePlayerSet::Opponents, &filter, &[]),
        vec![stolen, opponent]
    );
    modify(
        &mut engine,
        stolen,
        ContinuousEffectKind::Layer2Control {
            controller: ControllerReference::Fixed(3),
        },
    );
    assert_eq!(engine.state.objects[&stolen].owner, 11);
    for (players, expected) in [
        (MassPlayerSet::Controller, vec![ours, stolen]),
        (MassPlayerSet::Opponents, vec![opponent]),
        (MassPlayerSet::All, vec![ours, stolen, opponent]),
    ] {
        assert_eq!(
            scoped_battlefield_objects(&engine, 3, players, &filter, &[]),
            expected
        );
        resolve(
            &mut engine,
            SpellEffectKind::TapAll {
                players,
                filter: filter.clone(),
            },
        );
        for oid in [ours, stolen, opponent] {
            assert_eq!(engine.state.objects[&oid].tapped, expected.contains(&oid));
        }
        resolve(
            &mut engine,
            SpellEffectKind::UntapAll {
                players,
                filter: filter.clone(),
            },
        );
        assert!([ours, stolen, opponent]
            .iter()
            .all(|oid| !engine.state.objects[oid].tapped));
    }
}

#[test]
fn affected_player_mass_scope_selects_only_the_event_player() {
    let mut engine = setup();
    let controller_land = deploy(&mut engine, 0, "forest");
    let affected_land = deploy(&mut engine, 1, "forest");
    let other_land = deploy(&mut engine, 2, "forest");
    let filter = ObjectFilter {
        kind: TargetKind::AnyPermanent,
        permanent_types: vec![PermanentTypeFilter::Land],
        ..Default::default()
    };

    let selected = scoped_battlefield_objects_with_affected_player(
        &engine,
        3,
        MassPlayerSet::AffectedPlayer,
        11,
        &filter,
        &[],
    );
    assert_eq!(selected, [affected_land]);
    assert!(!selected.contains(&controller_land));
    assert!(!selected.contains(&other_land));
}

#[test]
fn current_types_colors_and_protection_drive_untargeted_selection() {
    let mut engine = setup();
    let bear = deploy(&mut engine, 0, "grizzly_bears");
    let land = deploy(&mut engine, 1, "forest");
    let thopter = deploy(&mut engine, 2, "ornithopter");
    let filter = ObjectFilter {
        not_color: Some(Color::White),
        ..ObjectFilter::default_creature()
    };
    assert_eq!(
        scoped_battlefield_objects(&engine, 3, RelativePlayerSet::All, &filter, &[]),
        vec![bear, thopter]
    );
    modify(
        &mut engine,
        bear,
        ContinuousEffectKind::Layer5SetColors(vec![Color::White, Color::Green]),
    );
    modify(
        &mut engine,
        land,
        ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
            card_types: vec![PermanentTypeFilter::Creature],
            ..Default::default()
        }),
    );
    modify(
        &mut engine,
        land,
        ContinuousEffectKind::Layer6AddKeyword(Keyword::Hexproof),
    );
    modify(
        &mut engine,
        thopter,
        ContinuousEffectKind::Layer6AddKeyword(Keyword::Shroud),
    );
    assert_eq!(
        scoped_battlefield_objects(&engine, 3, RelativePlayerSet::All, &filter, &[]),
        vec![land, thopter]
    );
    resolve(
        &mut engine,
        SpellEffectKind::TapAll {
            players: MassPlayerSet::All,
            filter,
        },
    );
    assert!(
        !engine.state.objects[&bear].tapped,
        "white multicolor creatures are excluded"
    );
    assert!(engine.state.objects[&land].tapped && engine.state.objects[&thopter].tapped);
    assert!(engine
        .state
        .objects
        .values()
        .filter(|object| object.zone != Zone::Battlefield)
        .all(|object| !object.tapped));
}

#[test]
fn overlapping_filters_and_no_ops_preserve_one_tap_action() {
    let mut engine = setup();
    let thopter = deploy(&mut engine, 1, "ornithopter");
    let sword = deploy(&mut engine, 1, "short_sword");
    let filter = ObjectFilter {
        any_of: Some(vec![
            ObjectFilter::default_creature(),
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![PermanentTypeFilter::Artifact],
                ..Default::default()
            },
        ]),
        ..Default::default()
    };
    assert_eq!(
        scoped_battlefield_objects(&engine, 3, RelativePlayerSet::Opponents, &filter, &[]),
        vec![thopter, sword]
    );
    engine.state.objects.get_mut(&thopter).unwrap().tapped = true;
    let action = engine.state.next_tap_action_id;
    for _ in 0..2 {
        resolve(
            &mut engine,
            SpellEffectKind::TapAll {
                players: MassPlayerSet::Opponents,
                filter: filter.clone(),
            },
        );
        assert_eq!(
            engine.state.next_tap_action_id,
            action + 1,
            "repeated tap is a no-op"
        );
        assert!(engine.state.objects[&sword].tapped);
    }
    resolve(
        &mut engine,
        SpellEffectKind::TapAll {
            players: MassPlayerSet::Controller,
            filter,
        },
    );
    assert_eq!(
        engine.state.next_tap_action_id,
        action + 1,
        "empty cohort is a no-op"
    );
}

#[test]
fn filtered_untap_keeps_prohibition_and_stun_execution() {
    let mut engine = setup();
    let prohibited = deploy(&mut engine, 0, "forest");
    let stunned = deploy(&mut engine, 1, "forest");
    let ordinary = deploy(&mut engine, 2, "forest");
    let excluded = deploy(&mut engine, 2, "grizzly_bears");
    for oid in [prohibited, stunned, ordinary, excluded] {
        engine.state.objects.get_mut(&oid).unwrap().tapped = true;
    }
    for oid in [prohibited, stunned] {
        engine
            .state
            .objects
            .get_mut(&oid)
            .unwrap()
            .set_counter(CounterKind::Stun, 1);
    }
    modify(&mut engine, prohibited, ContinuousEffectKind::ProhibitUntap);
    let filter = ObjectFilter {
        kind: TargetKind::AnyPermanent,
        permanent_types: vec![PermanentTypeFilter::Land],
        ..Default::default()
    };
    resolve(
        &mut engine,
        SpellEffectKind::UntapAll {
            players: MassPlayerSet::All,
            filter: filter.clone(),
        },
    );
    assert!(engine.state.objects[&prohibited].tapped && engine.state.objects[&stunned].tapped);
    assert!(!engine.state.objects[&ordinary].tapped);
    assert!(engine.state.objects[&excluded].tapped);
    assert_eq!(
        engine.state.objects[&prohibited].counter_count(CounterKind::Stun),
        1
    );
    assert_eq!(
        engine.state.objects[&stunned].counter_count(CounterKind::Stun),
        0
    );
    resolve(
        &mut engine,
        SpellEffectKind::UntapAll {
            players: MassPlayerSet::All,
            filter,
        },
    );
    assert!(!engine.state.objects[&stunned].tapped);
}
