//! Distinguishing regressions for `StaticAbilityDef::EnteringDoesntCauseTriggers` (#354) at the
//! trigger-collection boundary: simultaneous entry with the suppressor (CR 603.6a), the
//! ability-controller scope Elesh Norn, Mother of Machines needs, a suppressor that has lost its
//! abilities (CR 613.1f), and registry validation. Actual-card play is covered by the
//! `entering_trigger_suppression` scenarios.
use super::*;

/// Elesh Norn, Mother of Machines' "Permanents entering don't cause abilities of permanents
/// your opponents control to trigger" — the scope is not an admitted card.
const OPPONENTS_SCOPE: &str = r#"(
    id: "synthetic_opponent_entry_suppressor", name: "Synthetic Opponent Entry Suppressor",
    face_id: "synthetic_opponent_entry_suppressor", types: ["Artifact"],
    static_abilities: [(ability_id: "static_01", presentation: Fallback,
        definition: EnteringDoesntCauseTriggers(entering: (), ability_controllers: Opponents))],
)"#;

fn fixture() -> GameEngine {
    let registry = CardRegistry::from_chunks_and_tokens(
        &[
            include_str!("../../../tricerules-cards/data/plains.ron"),
            include_str!("../../../tricerules-cards/data/elvish_visionary.ron"),
            include_str!("../../../tricerules-cards/data/soul_warden.ron"),
            include_str!("../../../tricerules-cards/data/torpor_orb.ron"),
            OPPONENTS_SCOPE,
        ],
        &[],
    )
    .unwrap();
    GameEngine::new_with_registry(
        35_400_100,
        &[0, 1],
        20,
        Some(vec![
            EngineDeck {
                mainboard: vec!["plains".into(); 40],
                commanders: vec![],
            };
            2
        ]),
        true,
        Box::leak(Box::new(registry)),
    )
    .unwrap()
}

/// Put a permanent onto the battlefield without an entry event; the test supplies the event.
fn permanent(engine: &mut GameEngine, player: PlayerId, card: &str) -> ObjectId {
    let oid = engine.state.next_object_id;
    engine.state.next_object_id += 1;
    let object = new_object_from_card(
        oid,
        player,
        card,
        Zone::Battlefield,
        engine.registry.get(card).unwrap().primary_face(),
    );
    engine.state.objects.insert(oid, object);
    engine.state.zone_change_generation.insert(oid, 0);
    let idx = engine.state.player_idx(player).unwrap();
    engine.state.players[idx].battlefield.push(oid);
    engine.emit_static_abilities_on_enter(oid);
    oid
}

fn entry(object_id: ObjectId) -> GameEvent {
    GameEvent::EntersBattlefield {
        object_id,
        chosen_x: 0,
        entry_cause: None,
    }
}

fn trigger_sources(triggers: &[triggers::CollectedTrigger]) -> Vec<(ObjectId, PlayerId)> {
    let mut sources: Vec<_> = triggers
        .iter()
        .map(|trigger| (trigger.source_id, trigger.controller))
        .collect();
    sources.sort_unstable();
    sources
}

#[test]
fn a_creature_entering_simultaneously_with_torpor_orb_causes_no_triggers() {
    let mut engine = fixture();
    let warden = permanent(&mut engine, 0, "soul_warden");
    let visionary = permanent(&mut engine, 0, "elvish_visionary");
    assert_eq!(
        trigger_sources(&engine.collect_event_triggers(&[entry(visionary)])),
        [(warden, 0), (visionary, 0)],
        "control: the Visionary's own ability and Soul Warden's observer"
    );

    let orb = permanent(&mut engine, 1, "torpor_orb");
    assert!(
        engine
            .collect_event_triggers(&[entry(orb), entry(visionary)])
            .is_empty(),
        "CR 603.6a: the newcomer Orb's static applies to the creature entering with it"
    );
}

#[test]
fn a_suppressor_without_its_abilities_stops_nothing() {
    let mut engine = fixture();
    let orb = permanent(&mut engine, 0, "torpor_orb");
    let visionary = permanent(&mut engine, 0, "elvish_visionary");
    assert!(engine
        .collect_event_triggers(&[entry(visionary)])
        .is_empty());
    engine.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(orb),
        kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: engine.state.command_index,
    });
    assert_eq!(
        trigger_sources(&engine.collect_event_triggers(&[entry(visionary)])),
        [(visionary, 0)],
        "an Orb that lost all abilities has no static to apply"
    );
}

#[test]
fn opponents_scope_stops_only_abilities_the_suppressors_opponents_control() {
    let mut engine = fixture();
    permanent(&mut engine, 0, "synthetic_opponent_entry_suppressor");
    let own_warden = permanent(&mut engine, 0, "soul_warden");
    permanent(&mut engine, 1, "soul_warden");
    let own_visionary = permanent(&mut engine, 0, "elvish_visionary");
    let enemy_visionary = permanent(&mut engine, 1, "elvish_visionary");
    // The 2023-02-04 ruling: only the triggered ability's controller matters, not the entrant's.
    assert_eq!(
        trigger_sources(&engine.collect_event_triggers(&[entry(own_visionary)])),
        [(own_warden, 0), (own_visionary, 0)],
    );
    assert_eq!(
        trigger_sources(&engine.collect_event_triggers(&[entry(enemy_visionary)])),
        [(own_warden, 0)],
        "the opponent's entrant and observer are stopped; the controller's observer is not"
    );
}

#[test]
fn entry_trigger_suppression_rejects_targeted_scopes_and_source_reading_filters() {
    for definition in [
        "EnteringDoesntCauseTriggers(entering: (), ability_controllers: TargetedPlayer(group_index: 0, kind: AnyPlayer))",
        "EnteringDoesntCauseTriggers(entering: (permanent_type: Some(Creature), exclude_source: true))",
        "EnteringDoesntCauseTriggers(entering: (any_of: Some([(source_only: true)])))",
        "EnteringDoesntCauseTriggers(entering: (any_of: Some([])))",
    ] {
        let data = format!(
            r#"(id: "probe", name: "Probe", face_id: "probe", types: ["Artifact"],
                static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: {definition})])"#
        );
        assert!(
            CardRegistry::from_chunks_and_tokens(&[&data], &[]).is_err(),
            "{definition}"
        );
    }
}
