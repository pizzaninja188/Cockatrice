//! Issue #551: `Keyword::Fear` (CR 702.36) and its first complete cards: six printed-fear
//! creatures, Nezumi Cutthroat, Undercity Shade, and the Fear and Cursed Flesh Auras.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{EffectSubject, SpellEffectKind, StaticAbilityDef, TargetKind};
use tricerules_cards::{AbilityCost, AbilityPresentation, Keyword};

/// Card id, name, mana cost, type line and power/toughness of a printed-fear creature.
type FearCreature = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    (i32, i32),
);

const FEAR_CREATURES: [FearCreature; 6] = [
    (
        "severed_legion",
        "Severed Legion",
        "{1}{B}{B}",
        &["Creature", "Zombie"],
        (2, 2),
    ),
    (
        "dross_prowler",
        "Dross Prowler",
        "{2}{B}",
        &["Creature", "Zombie"],
        (2, 1),
    ),
    (
        "squirming_mass",
        "Squirming Mass",
        "{1}{B}",
        &["Creature", "Horror"],
        (1, 1),
    ),
    (
        "gluttonous_zombie",
        "Gluttonous Zombie",
        "{4}{B}",
        &["Creature", "Zombie"],
        (3, 3),
    ),
    (
        "razortooth_rats",
        "Razortooth Rats",
        "{2}{B}",
        &["Creature", "Rat"],
        (2, 1),
    ),
    (
        "prickly_boggart",
        "Prickly Boggart",
        "{B}",
        &["Creature", "Goblin", "Rogue"],
        (1, 1),
    ),
];

#[test]
fn issue_551_fear_keyword_round_trips_and_is_not_a_counter_kind() {
    assert_eq!(Keyword::Fear.as_str(), "Fear");
    let ron = ron::to_string(&Keyword::Fear).expect("serialize");
    assert_eq!(ron, "Fear");
    assert_eq!(
        ron::from_str::<Keyword>("Fear").expect("deserialize"),
        Keyword::Fear
    );
    // CR 122.1b does not list fear among keyword counters.
    assert!(!Keyword::Fear.can_be_keyword_counter());
    assert!(Keyword::Fear.permanent_presentation_rank().is_some());
}

#[test]
fn issue_551_fear_creatures_map_definitions() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana_cost, types, body) in FEAR_CREATURES {
        assert_eq!(registry.id_for_name(name), Some(id));
        let face = FaceExpectation {
            id,
            name,
            face_id: id,
            mana_cost,
            types,
            keywords: &[Keyword::Fear],
            power_toughness: Some(body),
        }
        .check();
        assert!(face.static_abilities.is_empty(), "{id}");
        assert!(face.activated_abilities.is_empty(), "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
        assert!(face.spell_effect.is_empty(), "{id}");
    }
}

#[test]
fn issue_551_nezumi_cutthroat_maps_fear_and_cant_block() {
    let face = FaceExpectation {
        id: "nezumi_cutthroat",
        name: "Nezumi Cutthroat",
        face_id: "nezumi_cutthroat",
        mana_cost: "{1}{B}",
        types: &["Creature", "Rat", "Warrior"],
        keywords: &[Keyword::Fear],
        power_toughness: Some((2, 1)),
    }
    .check();
    let [ability] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        &ability.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, condition: None }
            if restriction.cant_block
                && !restriction.cant_attack
                && !restriction.cant_be_blocked
    ));
    assert!(face.activated_abilities.is_empty());
    assert!(face.triggered_abilities.is_empty());
}

#[test]
fn issue_551_undercity_shade_maps_fear_and_self_pump() {
    let face = FaceExpectation {
        id: "undercity_shade",
        name: "Undercity Shade",
        face_id: "undercity_shade",
        mana_cost: "{4}{B}",
        types: &["Creature", "Shade"],
        keywords: &[Keyword::Fear],
        power_toughness: Some((1, 1)),
    }
    .check();
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let [AbilityCost::Mana(cost)] = ability.costs.as_slice() else {
        panic!("a mana cost only");
    };
    assert_eq!(cost.to_string(), "{B}");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            scale: None,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    assert!(face.static_abilities.is_empty());
    assert!(face.triggered_abilities.is_empty());
}

#[test]
fn issue_551_fear_auras_map_definitions() {
    for (id, name, mana_cost, delta) in [
        ("fear", "Fear", "{B}{B}", 0),
        ("cursed_flesh", "Cursed Flesh", "{B}", -1),
    ] {
        let face = FaceExpectation {
            id,
            name,
            face_id: id,
            mana_cost,
            types: &["Enchantment", "Aura"],
            keywords: &[],
            power_toughness: None,
        }
        .check();
        assert!(
            matches!(
                face.spell_effect.as_slice(),
                [SpellEffectKind::AuraAttach { target }] if target.kind == TargetKind::Creature
            ),
            "{id}: enchant creature"
        );
        let [ability] = face.static_abilities.as_slice() else {
            panic!("{id}: one static ability");
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{id}"
        );
        let StaticAbilityDef::AttachedModifier {
            condition,
            delta_power,
            delta_toughness,
            keywords,
            restriction,
            ..
        } = &ability.definition
        else {
            panic!("{id}: attached modifier");
        };
        assert!(condition.is_none(), "{id}");
        assert_eq!((*delta_power, *delta_toughness), (delta, delta), "{id}");
        assert_eq!(keywords, &vec![Keyword::Fear], "{id}");
        assert_eq!(restriction, &Default::default(), "{id}");
        assert!(face.activated_abilities.is_empty(), "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
    }
}

#[test]
fn issue_551_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let cards = FEAR_CREATURES
        .iter()
        .map(|(id, name, ..)| (*id, *name))
        .chain([
            ("nezumi_cutthroat", "Nezumi Cutthroat"),
            ("undercity_shade", "Undercity Shade"),
            ("fear", "Fear"),
            ("cursed_flesh", "Cursed Flesh"),
        ]);
    for (id, name) in cards {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, name, id, name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
}
