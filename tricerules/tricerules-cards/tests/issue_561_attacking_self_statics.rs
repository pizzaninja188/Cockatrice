//! Issue #561: "as long as it's attacking" self statics read the source's live combat status
//! through `GameCondition::ObjectInCombat` (CR 506.4), and the registry refuses continuous-effect
//! conditions the layer pipeline cannot evaluate instead of loading them as effects that never
//! apply. Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::CardRegistry;

fn self_static(condition: &str) -> String {
    format!(
        r#"(id: "combat_fixture", name: "Combat Fixture", face_id: "combat_fixture",
            mana_cost: "{{1}}", types: ["Creature", "Bear"], power: 1, toughness: 1,
            static_abilities: [(ability_id: "static_01", presentation: OracleLines([1]),
                definition: ConditionalSelfModifier(condition: {condition},
                    keywords: [FirstStrike]))])"#
    )
}

fn intervening_if(condition: &str) -> String {
    format!(
        r#"(id: "combat_fixture", name: "Combat Fixture", face_id: "combat_fixture",
            mana_cost: "{{1}}", types: ["Creature", "Bear"], power: 1, toughness: 1,
            triggered_abilities: [(ability_id: "triggered_01", presentation: OracleLines([1]),
                trigger: AtBeginningOfEndStep(), intervening_if: Some({condition}),
                effect: [GainLife(amount: 1)])])"#
    )
}

fn rejected(source: &str) -> String {
    match CardRegistry::from_chunks_and_tokens(&[source], &[]) {
        Ok(_) => panic!("fixture must be rejected:\n{source}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn issue_561_registry_admits_source_combat_status_and_refuses_unevaluable_static_conditions() {
    for role in ["Attacking", "Blocking", "AttackingOrBlocking"] {
        let condition = format!("ObjectInCombat(object: Source, role: {role})");
        CardRegistry::from_chunks_and_tokens(&[&self_static(&condition)], &[])
            .unwrap_or_else(|error| panic!("{role} self static registers: {error}"));
        CardRegistry::from_chunks_and_tokens(&[&intervening_if(&condition)], &[])
            .unwrap_or_else(|error| panic!("{role} intervening-if registers: {error}"));
    }
    for (case, condition, expected) in [
        (
            "characteristics through ObjectMatches",
            "ObjectMatches(object: Source, filter: (kind: Creature, combat_role: Some(Attacking)))",
            "ObjectMatches",
        ),
        (
            "nested ObjectMatches",
            "AnyOf([ActivePlayer(players: Controller), ObjectMatches(object: Source, filter: (kind: Creature))])",
            "ObjectMatches",
        ),
        (
            "a non-source combat object",
            "ObjectInCombat(object: ChosenTarget(group_index: 0, target_index: 0), role: Attacking)",
            "only its Source",
        ),
        (
            "a non-source tapped object",
            "ObjectTapped(object: ChosenTarget(group_index: 0, target_index: 0), tapped: true)",
            "only its Source",
        ),
        (
            "per-turn damage history",
            "ObjectWasDealtDamageThisTurn(object: Source)",
            "damage history",
        ),
    ] {
        let error = rejected(&self_static(condition));
        assert!(error.contains(expected), "{case}: {error}");
    }
}
