use tricerules_cards::primitives::{
    EffectSubject, LibraryPartitionKind, SpellEffectKind, TargetController, TargetKind,
};
use tricerules_cards::{Keyword, TriggerCondition};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    types: &'static [&'static str],
    stats: (Option<i32>, Option<i32>),
    keywords: &'static [Keyword],
}

const COHORT: &[ExpectedCard] = &[
    ExpectedCard {
        id: "chrome_companion",
        name: "Chrome Companion",
        mana_cost: "{2}",
        types: &["Artifact", "Creature", "Dog"],
        stats: (Some(2), Some(1)),
        keywords: &[],
    },
    ExpectedCard {
        id: "starfighter_pilot",
        name: "Starfighter Pilot",
        mana_cost: "{1}{W}",
        types: &["Creature", "Human", "Pilot"],
        stats: (Some(2), Some(2)),
        keywords: &[],
    },
    ExpectedCard {
        id: "compassionate_healer",
        name: "Compassionate Healer",
        mana_cost: "{1}{W}",
        types: &["Creature", "Human", "Cleric", "Ally"],
        stats: (Some(2), Some(2)),
        keywords: &[],
    },
    ExpectedCard {
        id: "tributary_vaulter",
        name: "Tributary Vaulter",
        mana_cost: "{2}{W}",
        types: &["Creature", "Merfolk", "Warrior"],
        stats: (Some(1), Some(3)),
        keywords: &[Keyword::Flying],
    },
    ExpectedCard {
        id: "wanderbrine_preacher",
        name: "Wanderbrine Preacher",
        mana_cost: "{1}{W}",
        types: &["Creature", "Merfolk", "Cleric"],
        stats: (Some(2), Some(2)),
        keywords: &[],
    },
    ExpectedCard {
        id: "cryoshatter",
        name: "Cryoshatter",
        mana_cost: "{U}",
        types: &["Enchantment", "Aura"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "cryogen_relic",
        name: "Cryogen Relic",
        mana_cost: "{1}{U}",
        types: &["Artifact"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "pirate_peddlers",
        name: "Pirate Peddlers",
        mana_cost: "{2}{B}",
        types: &["Creature", "Human", "Pirate"],
        stats: (Some(2), Some(2)),
        keywords: &[Keyword::Deathtouch],
    },
];

#[test]
fn issue_156_cohort_has_exact_oracle_characteristics() {
    let registry = tricerules_cards::registry::global();
    for expected in COHORT {
        let definition = registry
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing issue #156 card {}", expected.id));
        assert_eq!(definition.name, expected.name, "{}", expected.id);
        assert_eq!(registry.id_for_name(expected.name), Some(expected.id));
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}",
            expected.id
        );
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}",
            expected.id
        );
        assert_eq!(
            (face.power, face.toughness),
            expected.stats,
            "{}",
            expected.id
        );
        assert_eq!(
            face.keywords.as_slice(),
            expected.keywords,
            "{}",
            expected.id
        );
    }
}

#[test]
fn issue_156_tap_cards_use_shared_trigger_and_effect_shapes() {
    let registry = tricerules_cards::registry::global();
    for id in [
        "chrome_companion",
        "starfighter_pilot",
        "compassionate_healer",
        "tributary_vaulter",
        "wanderbrine_preacher",
    ] {
        assert_eq!(
            registry.get(id).unwrap().primary_face().triggered_abilities[0].trigger,
            TriggerCondition::WheneverSelfBecomesTapped,
            "{id}",
        );
    }

    let pilot = registry.get("starfighter_pilot").unwrap().primary_face();
    assert!(matches!(
        pilot.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::LibraryPartition {
            count: 1,
            kind: LibraryPartitionKind::Surveil,
            ..
        }]
    ));

    let vaulter = registry.get("tributary_vaulter").unwrap().primary_face();
    assert!(matches!(
        vaulter.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::PumpTarget { power: 2, toughness: 0, subject: EffectSubject::Chosen(filter), .. }]
            if filter.kind == TargetKind::Creature
                && filter.controller == TargetController::You
                && filter.excluded_objects.contains(&tricerules_cards::TargetObjectExclusion::Source)
                && filter.required_subtypes == ["Merfolk"]
    ));
}
