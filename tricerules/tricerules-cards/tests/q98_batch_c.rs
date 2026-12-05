//! Registry conformance for the queue-v98 `Flying, haste` rider cohort: Kitchen Imp, Shivan
//! Branch-Burner and Stormchaser Mage.
//!
//! Every card is a normal-layout creature whose printed characteristics are exactly `Flying, Haste`
//! plus one rider that is an independent typed entry: Madness (`StaticAbilityDef::Madness`), Convoke
//! (`Keyword::Convoke`), or prowess (a `WheneverPlayerCastsSpell(Noncreature)` pump trigger). Names,
//! costs, bodies and numbers are printed data; each fingerprint is SHA-256 of the exact pinned
//! normalized Oracle text and is asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{SpellEffectKind, StaticAbilityDef, TriggerCondition};
use tricerules_cards::{registry, Keyword, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    power: i32,
    toughness: i32,
    types: &'static [&'static str],
    rider: ExpectedRider,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy)]
enum ExpectedRider {
    Madness { cost: &'static str },
    Convoke,
    Prowess,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "kitchen_imp",
        name: "Kitchen Imp",
        mana_cost: "{3}{B}",
        mana_value: 4,
        power: 2,
        toughness: 2,
        types: &["Creature", "Imp"],
        rider: ExpectedRider::Madness { cost: "{B}" },
        oracle_text_sha256: "1806c51aafd9c2a30d1ca899ec05ca797980e45c7423a1349f09aaf7ea4f1e32",
    },
    ExpectedCard {
        id: "shivan_branch-burner",
        name: "Shivan Branch-Burner",
        mana_cost: "{5}{R}{R}",
        mana_value: 7,
        power: 4,
        toughness: 4,
        types: &["Creature", "Dragon"],
        rider: ExpectedRider::Convoke,
        oracle_text_sha256: "5a7d4cadb061a117e009bd5ba2ee03376519450da5f5d1335cc79118269cbfee",
    },
    ExpectedCard {
        id: "stormchaser_mage",
        name: "Stormchaser Mage",
        mana_cost: "{U}{R}",
        mana_value: 2,
        power: 1,
        toughness: 3,
        // The card's printed type line is "Creature — Human Wizard".
        types: &["Creature", "Human", "Wizard"],
        rider: ExpectedRider::Prowess,
        oracle_text_sha256: "f20e09ca47e96974c7ed373b6b7ffe4f3e8c97bd95ff7fb9ad0a57e89ce3c5c5",
    },
];

#[test]
fn q98_flying_haste_maps_definitions_and_their_two_shared_keywords() {
    for expected in CARDS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}"
        );
        let face = definition.primary_face();
        assert_eq!(
            face.face_id.as_str(),
            expected.id.replace('-', "_"),
            "{id}: face id"
        );
        assert_eq!(face.name, expected.name, "{id}: name");
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: mana value"
        );
        assert_eq!(face.types, expected.types, "{id}: printed type line");
        assert_eq!(face.power, Some(expected.power), "{id}: printed power");
        assert_eq!(
            face.toughness,
            Some(expected.toughness),
            "{id}: printed toughness"
        );
        assert!(face.is_permanent(), "{id}: a creature is a permanent");
        assert!(
            face.spell_effect.is_empty(),
            "{id}: a printed creature has no spell effect"
        );

        // The shared pair, which is the family's stable shape.
        assert!(
            face.keywords.contains(&Keyword::Flying),
            "{id}: printed Flying"
        );
        assert!(
            face.keywords.contains(&Keyword::Haste),
            "{id}: printed Haste"
        );

        // The one rider, as its own typed entry, and never leaked into the shared pair.
        match expected.rider {
            ExpectedRider::Madness { cost } => {
                assert_eq!(
                    face.keywords.len(),
                    2,
                    "{id}: madness is not a Keyword, so the pair is the whole keyword list"
                );
                let madness: Vec<_> = face
                    .static_abilities
                    .iter()
                    .filter(|ability| {
                        matches!(&ability.definition, StaticAbilityDef::Madness { .. })
                    })
                    .collect();
                assert_eq!(madness.len(), 1, "{id}: exactly one madness static");
                assert!(
                    matches!(
                        &madness[0].definition,
                        StaticAbilityDef::Madness { cost: printed } if printed.to_string() == cost
                    ),
                    "{id}: printed madness cost {cost}"
                );
                assert!(
                    face.triggered_abilities.is_empty(),
                    "{id}: no triggered ability beyond madness"
                );
            }
            ExpectedRider::Convoke => {
                assert_eq!(
                    face.keywords.len(),
                    3,
                    "{id}: Convoke is a Keyword, so the list is the pair plus Convoke"
                );
                assert!(
                    face.keywords.contains(&Keyword::Convoke),
                    "{id}: printed Convoke"
                );
                assert!(face.static_abilities.is_empty(), "{id}: no static ability");
                assert!(
                    face.triggered_abilities.is_empty(),
                    "{id}: no triggered ability"
                );
            }
            ExpectedRider::Prowess => {
                assert_eq!(
                    face.keywords.len(),
                    2,
                    "{id}: prowess is not a Keyword in this model"
                );
                assert!(face.static_abilities.is_empty(), "{id}: no static ability");
                let [triggered] = face.triggered_abilities.as_slice() else {
                    panic!("{id}: exactly one triggered ability");
                };
                assert!(
                    matches!(
                        &triggered.trigger,
                        TriggerCondition::WheneverPlayerCastsSpell { filter, .. }
                            if filter.card_type == Some(tricerules_cards::primitives::CardTypeFilter::Noncreature)
                    ),
                    "{id}: prowess triggers on a noncreature cast: {:?}",
                    triggered.trigger
                );
                assert_eq!(
                    triggered.effect,
                    [SpellEffectKind::PumpTarget {
                        power: 1,
                        toughness: 1,
                        subject: tricerules_cards::primitives::EffectSubject::Source,
                        scale: None,
                    }],
                    "{id}: prowess pumps the source by +1/+1"
                );
            }
        }
    }
}

#[test]
fn q98_flying_haste_shares_the_pair_and_differs_only_in_the_rider() {
    // The family's claim: `Flying, Haste` is the stable typed shape and the rider is the only
    // difference. Assert that directly, and assert the riders are all distinct.
    for expected in CARDS {
        let face = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id))
            .primary_face();
        assert!(
            face.keywords.contains(&Keyword::Flying) && face.keywords.contains(&Keyword::Haste),
            "{}: the shared pair",
            expected.id
        );
    }

    let with_convoke: Vec<&str> = CARDS
        .iter()
        .filter(|expected| {
            registry::global()
                .get(expected.id)
                .expect("definition")
                .primary_face()
                .keywords
                .contains(&Keyword::Convoke)
        })
        .map(|expected| expected.id)
        .collect();
    assert_eq!(with_convoke, ["shivan_branch-burner"]);

    let with_madness: Vec<&str> = CARDS
        .iter()
        .filter(|expected| {
            registry::global()
                .get(expected.id)
                .expect("definition")
                .primary_face()
                .static_abilities
                .iter()
                .any(|ability| matches!(&ability.definition, StaticAbilityDef::Madness { .. }))
        })
        .map(|expected| expected.id)
        .collect();
    assert_eq!(with_madness, ["kitchen_imp"]);

    let with_prowess: Vec<&str> = CARDS
        .iter()
        .filter(|expected| {
            registry::global()
                .get(expected.id)
                .expect("definition")
                .primary_face()
                .triggered_abilities
                .iter()
                .any(|ability| {
                    matches!(
                        &ability.trigger,
                        TriggerCondition::WheneverPlayerCastsSpell { filter, .. }
                            if filter.card_type
                                == Some(tricerules_cards::primitives::CardTypeFilter::Noncreature)
                    )
                })
        })
        .map(|expected| expected.id)
        .collect();
    assert_eq!(with_prowess, ["stormchaser_mage"]);
}

#[test]
fn q98_flying_haste_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(expected.id))
            .unwrap_or_else(|| panic!("{}: missing fingerprint row", expected.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{}: fingerprint row shape", expected.id);
        assert_eq!(fields[1], expected.name, "{}: row name", expected.id);
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}
