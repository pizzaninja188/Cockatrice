//! Planner probes for `StaticAbilityDef::ReplaceCounterPlacement` scopes (#357), using the
//! shipped card definitions. Each probe asks which live replacements cover one proposed event,
//! independent of the producers that later create such events in gameplay.
use super::*;
use crate::engine::continuous::CounterPlacementOrigin as Origin;

fn engine(seed: u64) -> GameEngine {
    let deck = vec!["forest".to_owned(); 12];
    GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck; 2]),
        true,
    )
    .expect("two-player counter scope fixture")
}

fn permanent(engine: &mut GameEngine, controller: PlayerId, card_id: &str) -> ObjectId {
    let player_index = engine.state.player_idx(controller).expect("fixture player");
    let object_id = engine.state.players[player_index].hand.remove(0);
    {
        let object = engine
            .state
            .objects
            .get_mut(&object_id)
            .expect("fixture hand object");
        object.card_id = card_id.into();
        object.zone = Zone::Battlefield;
        object.base_controller = controller;
        object.controller = controller;
    }
    engine.state.players[player_index]
        .battlefield
        .push(object_id);
    engine.emit_static_abilities_on_enter(object_id);
    object_id
}

/// The replacement sources that cover a placement by `actor` of `counters` on `recipient`.
fn covering_sources(
    engine: &mut GameEngine,
    actor: PlayerId,
    recipient: ObjectId,
    counters: &[(CounterKind, u32)],
    origin: Origin,
) -> Vec<ObjectId> {
    let event = engine
        .proposed_object_counter_placement(actor, recipient, counters.iter().copied(), origin)
        .expect("recipient accepts the probe");
    engine
        .counter_replacement_candidates(&event)
        .into_iter()
        .map(|(instance, _)| instance.source_object_id)
        .collect()
}

fn covering_player_sources(
    engine: &mut GameEngine,
    actor: PlayerId,
    recipient: PlayerId,
    counters: &[(CounterKind, u32)],
) -> Vec<ObjectId> {
    let event = engine
        .proposed_player_counter_placement(
            actor,
            recipient,
            counters.iter().copied(),
            Origin::Effect,
        )
        .expect("player accepts the probe");
    engine
        .counter_replacement_candidates(&event)
        .into_iter()
        .map(|(instance, _)| instance.source_object_id)
        .collect()
}

#[test]
fn loading_zone_covers_creatures_spacecraft_and_planets_you_control_from_any_origin() {
    let mut engine = engine(357_001);
    let zone = permanent(&mut engine, 0, "loading_zone");
    let season = permanent(&mut engine, 0, "doubling_season");
    let bear = permanent(&mut engine, 0, "grizzly_bears");
    let spacecraft = permanent(&mut engine, 0, "debris_field_crusher");
    let planet = permanent(&mut engine, 0, "andoria");
    let prism = permanent(&mut engine, 0, "pentad_prism");
    let opposing_bear = permanent(&mut engine, 1, "grizzly_bears");

    for origin in [
        Origin::Effect,
        Origin::Cost,
        Origin::TurnBased,
        Origin::Damage,
    ] {
        let sources = covering_sources(&mut engine, 0, bear, &[(CounterKind::Stun, 1)], origin);
        assert!(sources.contains(&zone), "Loading Zone covers {origin:?}");
        assert_eq!(
            sources.contains(&season),
            origin == Origin::Effect,
            "Doubling Season covers only effects, not {origin:?}"
        );
    }
    for recipient in [spacecraft, planet] {
        assert!(covering_sources(
            &mut engine,
            1,
            recipient,
            &[(CounterKind::Charge, 1)],
            Origin::Effect
        )
        .contains(&zone));
    }
    assert!(
        !covering_sources(
            &mut engine,
            0,
            prism,
            &[(CounterKind::Charge, 2)],
            Origin::Effect
        )
        .contains(&zone),
        "a noncreature artifact that is not a Spacecraft is outside Loading Zone's scope"
    );
    assert!(!covering_sources(
        &mut engine,
        0,
        opposing_bear,
        &[(CounterKind::PlusOnePlusOne, 1)],
        Origin::Effect
    )
    .contains(&zone));
    assert!(covering_player_sources(&mut engine, 0, 0, &[(CounterKind::Poison, 1)]).is_empty());
}

#[test]
fn counter_kind_scope_reads_only_its_kind_and_modifies_only_that_kind() {
    let mut engine = engine(357_002);
    let scales = permanent(&mut engine, 0, "hardened_scales");
    let annex = permanent(&mut engine, 0, "optimization_annex");
    let bear = permanent(&mut engine, 0, "grizzly_bears");
    let prism = permanent(&mut engine, 0, "pentad_prism");

    assert_eq!(
        covering_sources(
            &mut engine,
            1,
            bear,
            &[(CounterKind::PlusOnePlusOne, 1)],
            Origin::Effect
        ),
        vec![scales],
        "Hardened Scales covers an opponent's +1/+1 placement on its controller's creature"
    );
    assert!(covering_sources(
        &mut engine,
        0,
        bear,
        &[(CounterKind::Stun, 1)],
        Origin::Effect
    )
    .is_empty());
    assert_eq!(
        covering_sources(
            &mut engine,
            0,
            prism,
            &[(CounterKind::Charge, 2)],
            Origin::Effect
        ),
        vec![annex]
    );
    assert!(
        covering_sources(
            &mut engine,
            0,
            annex,
            &[(CounterKind::PlusOnePlusOne, 1)],
            Origin::Effect
        ) == vec![scales],
        "Optimization Annex reads only charge counters, even on itself"
    );

    let mut mixed = engine
        .proposed_object_counter_placement(
            0,
            bear,
            [(CounterKind::PlusOnePlusOne, 2), (CounterKind::Stun, 1)],
            Origin::Effect,
        )
        .unwrap();
    let (instance, label) = engine
        .counter_replacement_candidates(&mixed)
        .into_iter()
        .next()
        .expect("Hardened Scales covers the +1/+1 part");
    assert!(label.ends_with("adds one +1/+1 counter"), "{label}");
    GameEngine::apply_counter_replacement(&mut mixed, &instance);
    assert_eq!(
        mixed.counters,
        BTreeMap::from([(CounterKind::PlusOnePlusOne, 3), (CounterKind::Stun, 1)])
    );
}

#[test]
fn winding_constrictor_covers_artifacts_creatures_and_its_controller_as_a_player() {
    let mut engine = engine(357_003);
    let constrictor = permanent(&mut engine, 0, "winding_constrictor");
    let prism = permanent(&mut engine, 0, "pentad_prism");
    let zone = permanent(&mut engine, 0, "loading_zone");

    assert_eq!(
        covering_sources(
            &mut engine,
            1,
            prism,
            &[(CounterKind::Charge, 1)],
            Origin::Cost
        ),
        vec![constrictor]
    );
    assert!(
        !covering_sources(
            &mut engine,
            0,
            zone,
            &[(CounterKind::Charge, 1)],
            Origin::Effect
        )
        .contains(&constrictor),
        "an enchantment is neither an artifact nor a creature"
    );
    for actor in [0, 1] {
        assert_eq!(
            covering_player_sources(&mut engine, actor, 0, &[(CounterKind::Poison, 1)]),
            vec![constrictor],
            "its controller gets the extra counter whoever places it"
        );
    }
    assert!(covering_player_sources(&mut engine, 0, 1, &[(CounterKind::Poison, 1)]).is_empty());

    let mut poison = engine
        .proposed_player_counter_placement(
            1,
            0,
            [(CounterKind::Poison, 2), (CounterKind::Luck, 1)],
            Origin::Effect,
        )
        .unwrap();
    let (instance, _) = engine
        .counter_replacement_candidates(&poison)
        .into_iter()
        .next()
        .unwrap();
    GameEngine::apply_counter_replacement(&mut poison, &instance);
    assert_eq!(
        poison.counters,
        BTreeMap::from([(CounterKind::Poison, 3), (CounterKind::Luck, 2)])
    );
}

#[test]
fn receipt_validators_reject_replacements_that_cannot_reach_the_player() {
    let engine = engine(357_004);
    let player_scope = |text: &str| -> CounterPlacementReplacementDef {
        ron::from_str(text).expect("replacement fixture")
    };
    let constrictor = player_scope("(players: Some(Controller), modification: PlusOne)");
    assert!(engine.counter_replacement_could_apply_to_player(&constrictor, 1, 0));
    let doubling = CounterReplacementKind::DoublingSeason.definition();
    assert!(!engine.counter_replacement_could_apply_to_player(&doubling, 0, 0));
    let laezel = CounterReplacementKind::Laezel.definition();
    assert!(engine.counter_replacement_could_apply_to_player(&laezel, 0, 0));
    assert!(!engine.counter_replacement_could_apply_to_player(&laezel, 0, 1));
    let halve = CounterReplacementKind::HalveCountersOpponentsWouldPut.definition();
    assert!(engine.counter_replacement_could_apply_to_player(&halve, 0, 0));
}
