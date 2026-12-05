//! #549: a type-changing effect gated on a type-reading count is admitted because layer 4 is
//! dependency-ordered (CR 613.8a): an effect whose condition another type effect changes waits
//! for it, whatever their timestamps.
use super::*;

fn artifact_gated_engine() -> (GameEngine, ObjectId, ObjectId) {
    let source = r#"(
        id: "artifact_gated_golem", name: "Artifact-Gated Golem", face_id: "artifact_gated_golem",
        mana_cost: "{3}", types: ["Artifact", "Golem"],
        static_abilities: [(ability_id: "static_01", presentation: Fallback,
            definition: ConditionalSelfModifier(
                condition: Quantity(count: BattlefieldPermanents(filter: (controllers: Controller,
                    matching: (kind: AnyPermanent, permanent_types: [Artifact]))), min: Some(2)),
                add_types: (card_types: [Creature]),
                base_power: Some(3), base_toughness: Some(3)))],
    )"#;
    let support = r#"(
        id: "artifact_gated_support", name: "Artifact-Gated Support",
        face_id: "artifact_gated_support", mana_cost: "{1}", types: ["Enchantment"],
    )"#;
    let registry = CardRegistry::from_chunks_and_tokens(&[source, support], &[])
        .expect("a type writer may read types: layer 4 is dependency-ordered");
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        700_549,
        &[0, 1],
        20,
        None,
        true,
    )
    .unwrap();
    engine.registry = Box::leak(Box::new(registry));
    let source = insert_fixture(&mut engine, 0, "artifact_gated_golem", Zone::Battlefield);
    engine.emit_static_abilities_on_enter(source);
    let support = insert_fixture(&mut engine, 0, "artifact_gated_support", Zone::Battlefield);
    (engine, source, support)
}

#[test]
fn type_condition_waits_for_the_type_effect_it_depends_on_regardless_of_timestamp() {
    let (engine, source, _) = artifact_gated_engine();
    let alone = engine.characteristics(source).unwrap();
    assert!(
        !alone.is_creature(),
        "one artifact does not satisfy the condition"
    );

    for addition_time in [1, 3] {
        let (mut engine, source, support) = artifact_gated_engine();
        for effect in &mut engine.state.continuous_effects {
            effect.timestamp = 2;
        }
        engine
            .state
            .continuous_effects
            .push(early_layer_type_effect(
                AffectedScope::Single(support),
                ContinuousEffectKind::Layer4AddTypes(TypeLineAddition {
                    card_types: vec![PermanentTypeFilter::Artifact],
                    ..Default::default()
                }),
                addition_time,
            ));
        assert!(engine.characteristics(support).unwrap().is_artifact());
        let result = engine.characteristics(source).unwrap();
        assert!(
            result.is_creature() && result.is_artifact() && result.has_type("Golem"),
            "the artifact addition at timestamp {addition_time} applies first (CR 613.8a)"
        );
        assert_eq!((result.power, result.toughness), (Some(3), Some(3)));
    }
}
