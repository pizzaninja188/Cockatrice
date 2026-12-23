use tricerules_cards::primitives::{CreatureScopeController, SpellEffectKind};
use tricerules_cards::{Color, Keyword};

#[test]
fn audited_cards_have_exact_oracle_characteristics() {
    let registry = tricerules_cards::registry::global();
    let cases = [
        (
            "environmental_scientist",
            "Environmental Scientist",
            "{1}{G}",
            vec!["Creature", "Human", "Druid"],
            Some((2, 2)),
        ),
        (
            "hire_a_crew",
            "Hire a Crew",
            "{2}{R}",
            vec!["Instant"],
            None,
        ),
        (
            "front_porch_sentries",
            "Front Porch Sentries",
            "{1}{B}",
            vec!["Creature", "Goblin", "Soldier"],
            Some((2, 2)),
        ),
        (
            "the_mountain-kings_return",
            "The Mountain-king's Return",
            "{2}{W}",
            vec!["Enchantment", "Saga"],
            None,
        ),
    ];

    for (id, name, mana_cost, types, stats) in cases {
        let definition = registry
            .get(id)
            .unwrap_or_else(|| panic!("missing audited card {id}"));
        assert_eq!(definition.name, name);
        assert_eq!(registry.id_for_name(name), Some(id));
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), id.replace('-', "_").as_str());
        assert_eq!(face.mana_cost.to_string(), mana_cost);
        assert_eq!(face.types, types);
        assert_eq!(face.power.zip(face.toughness), stats);
    }
}

#[test]
fn hire_a_crew_creates_exact_villain_then_pumps_controlled_creatures() {
    let registry = tricerules_cards::registry::global();
    let face = registry
        .get("hire_a_crew")
        .expect("Hire a Crew")
        .primary_face();
    assert!(matches!(
        face.spell_effect.as_slice(),
        [
            SpellEffectKind::CreateTokens { token, count: tricerules_cards::Amount::Fixed(1), .. },
            SpellEffectKind::PumpAll { filter, power: 1, toughness: 0, scale: None },
        ] if token == "villain_b_2_1_menace" && filter.controller == Some(CreatureScopeController::YouControl)
    ));

    let token = registry
        .get("villain_b_2_1_menace")
        .expect("black 2/1 Villain token")
        .primary_face();
    assert!(registry.is_token("villain_b_2_1_menace"));
    assert_eq!(token.name, "Villain");
    assert_eq!(token.types, ["Creature", "Villain"]);
    assert_eq!(token.colors_override, Some(vec![Color::Black]));
    assert_eq!((token.power, token.toughness), (Some(2), Some(1)));
    assert_eq!(token.keywords, [Keyword::Menace]);
}
