//! Issue #561: "as long as it's attacking" self statics read the source's live combat status
//! through `GameCondition::ObjectInCombat` (CR 506.4), and the registry refuses continuous-effect
//! conditions the layer pipeline cannot evaluate instead of loading them as effects that never
//! apply. Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{
    CombatRole, ConditionObjectRef, GameCondition, Keyword, ProtectionQuality, StaticAbilityDef,
};
use tricerules_cards::{CardRegistry, Color};

/// (id, name, mana cost, power, toughness, fingerprint)
const CARDS: &[(&str, &str, &str, i32, i32, &str)] = &[
    (
        "grasping_scoundrel",
        "Grasping Scoundrel",
        "{B}",
        1,
        1,
        "31093805daeb7c93e39c2304079feec663a19ed65ae4e0cf733068ddc765a38a",
    ),
    (
        "kitesail_corsair",
        "Kitesail Corsair",
        "{1}{U}",
        2,
        1,
        "d06c7085ecbac3dfb6b739fa0f64a55af27a34986b9db13ae4a8d74d5dbf77af",
    ),
    (
        "kor_scythemaster",
        "Kor Scythemaster",
        "{2}{W}",
        3,
        1,
        "db4513a98dc6f95fe2e7cb89e079a7d505c78a53a22b90fb06b1d073e2a6cd24",
    ),
    (
        "purraj_of_urborg",
        "Purraj of Urborg",
        "{3}{B}{B}",
        2,
        3,
        "450c3e9411433d7597a21829611d2d865b65144fdfa747f4ed19e4e162df2cfb",
    ),
    (
        "spirit_of_the_night",
        "Spirit of the Night",
        "{6}{B}{B}{B}",
        6,
        5,
        "aff56e7710fe1c584a946b3e1db85b3e7423f7a886db9df6d1f9a3c757bf14a5",
    ),
    (
        "thorned_moloch",
        "Thorned Moloch",
        "{2}{R}",
        2,
        2,
        "500fde527549ed8ea0fa59031947b778b04beb2ce407622a28afa0839dd3da0b",
    ),
    (
        "unchained_berserker",
        "Unchained Berserker",
        "{1}{R}",
        1,
        1,
        "0f1b89518d07f8ee82f27b02a74dac3f43dd13a2621d35fcc88d1fbfdc728cc0",
    ),
    (
        "vivid_flying_fish",
        "Vivid Flying Fish",
        "{1}{U}",
        1,
        1,
        "d2005d4097352da4de642d3365333df7f3ed9fdfb8d605272cf980236b29b1be",
    ),
    (
        "voldaren_stinger",
        "Voldaren Stinger",
        "{R}",
        1,
        1,
        "444cb7d99194f06010a260ee63c39f09097db4ba0a6c9e169b74db53cd073990",
    ),
];

/// The modifier each card's attacking static applies: (keywords, delta power).
fn expected_modifier(id: &str) -> (Vec<Keyword>, i32) {
    match id {
        "grasping_scoundrel" => (vec![], 1),
        "unchained_berserker" => (vec![], 2),
        "kitesail_corsair" | "vivid_flying_fish" => (vec![Keyword::Flying], 0),
        _ => (vec![Keyword::FirstStrike], 0),
    }
}

#[test]
fn issue_561_cards_share_one_attacking_self_static() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, mana, power, toughness, _) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let face = definition.primary_face();
        assert_eq!(face.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(
            (face.power, face.toughness),
            (Some(power), Some(toughness)),
            "{id}"
        );
        let [ability] = face.static_abilities.as_slice() else {
            panic!("{id} should have exactly its attacking static");
        };
        let StaticAbilityDef::ConditionalSelfModifier {
            condition,
            keywords,
            delta_power,
            delta_toughness,
            ..
        } = &ability.definition
        else {
            panic!("{id}: a self-scoped conditional modifier");
        };
        assert_eq!(
            condition,
            &GameCondition::ObjectInCombat {
                object: ConditionObjectRef::Source,
                role: CombatRole::Attacking,
            },
            "{id}: as long as it's attacking"
        );
        let (expected_keywords, expected_power) = expected_modifier(id);
        assert_eq!(keywords, &expected_keywords, "{id}");
        assert_eq!(
            (*delta_power, *delta_toughness),
            (expected_power, 0),
            "{id}"
        );
    }
    let berserker = registry.get("unchained_berserker").unwrap().primary_face();
    assert_eq!(
        berserker.protections,
        vec![ProtectionQuality::Color(Color::White)]
    );
    let spirit = registry.get("spirit_of_the_night").unwrap().primary_face();
    assert_eq!(
        spirit.keywords,
        vec![Keyword::Flying, Keyword::Trample, Keyword::Haste]
    );
    assert_eq!(
        spirit.protections,
        vec![ProtectionQuality::Color(Color::Black)]
    );
}

#[test]
fn issue_561_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, _, _, _, expected) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], id);
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}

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
