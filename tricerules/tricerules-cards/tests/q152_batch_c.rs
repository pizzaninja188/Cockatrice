//! Registry conformance for the queue-v152 adventure cohort.
//!
//! Each card is one creature face plus an Adventure instant/sorcery. Identity, printed insets and
//! the one Adventure-half effect shape come from the pinned bulk, not the definition under test.
use tricerules_cards::primitives::{Keyword, SpellEffectKind, StaticAbilityDef, TargetKind};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect()
}

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str, index: usize) -> &'static CardFace {
    &definition(id).faces[index]
}

struct FaceIdentity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
}

struct Identity {
    id: &'static str,
    name: &'static str,
    faces: [FaceIdentity; 2],
    fingerprints: &'static [(&'static str, &'static str)],
}

const CASES: &[Identity] = &[
    Identity {
        id: "faerie_guidemother_gift_of_the_fae",
        name: "Faerie Guidemother // Gift of the Fae",
        faces: [
            FaceIdentity {
                id: "faerie_guidemother",
                name: "Faerie Guidemother",
                cost: "{W}",
                mana_value: 1,
                types: &["Creature", "Faerie"],
                power: Some(1),
                toughness: Some(1),
            },
            FaceIdentity {
                id: "gift_of_the_fae",
                name: "Gift of the Fae",
                cost: "{1}{W}",
                mana_value: 2,
                types: &["Sorcery", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "faerie_guidemother",
                "75a4c2fe3b9e4d3cd2bd3d7787c7c138adf405fad5c27011227787947baf9b14",
            ),
            (
                "gift_of_the_fae",
                "dafc4deb6de36ab081d5d43abc055d1bc19ed43d2b66d85d9b10a68c251b6954",
            ),
        ],
    },
    Identity {
        id: "rimrock_knight_boulder_rush",
        name: "Rimrock Knight // Boulder Rush",
        faces: [
            FaceIdentity {
                id: "rimrock_knight",
                name: "Rimrock Knight",
                cost: "{1}{R}",
                mana_value: 2,
                types: &["Creature", "Dwarf", "Knight"],
                power: Some(3),
                toughness: Some(1),
            },
            FaceIdentity {
                id: "boulder_rush",
                name: "Boulder Rush",
                cost: "{R}",
                mana_value: 1,
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "rimrock_knight",
                "6789c3591d527fd5afdf867fd8025debf5f054e7c7b4f17a17a7b2153cbbb60c",
            ),
            (
                "boulder_rush",
                "3a01666d79f49d113b2e863b57ef04d214c5075bf5dfb452c1c4287f295e6414",
            ),
        ],
    },
    Identity {
        id: "ettercap_web_shot",
        name: "Ettercap // Web Shot",
        faces: [
            FaceIdentity {
                id: "ettercap",
                name: "Ettercap",
                cost: "{4}{G}",
                mana_value: 5,
                types: &["Creature", "Spider", "Beast"],
                power: Some(2),
                toughness: Some(5),
            },
            FaceIdentity {
                id: "web_shot",
                name: "Web Shot",
                cost: "{2}{G}",
                mana_value: 3,
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "ettercap",
                "2068b81b75d4b2b1dba07f5d37f972b989b5d265f5469bd0a12d087db49f200b",
            ),
            (
                "web_shot",
                "a490f178d1187b048e3dfffa89e0d638760b9624102e0a9b47ab5696f04397ff",
            ),
        ],
    },
    Identity {
        id: "order_of_midnight_alter_fate",
        name: "Order of Midnight // Alter Fate",
        faces: [
            FaceIdentity {
                id: "order_of_midnight",
                name: "Order of Midnight",
                cost: "{1}{B}",
                mana_value: 2,
                types: &["Creature", "Human", "Knight"],
                power: Some(2),
                toughness: Some(2),
            },
            FaceIdentity {
                id: "alter_fate",
                name: "Alter Fate",
                cost: "{1}{B}",
                mana_value: 2,
                types: &["Sorcery", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "order_of_midnight",
                "eb15f687af89e0f5524e2e6907d8dc1055c4a4764dd27eca280563049849b622",
            ),
            (
                "alter_fate",
                "f30034a9f8300e6aa97ee2798b960e5f58804c68bcbfe5e3207b015e353b1d5b",
            ),
        ],
    },
    Identity {
        id: "ardenvale_tactician_dizzying_swoop",
        name: "Ardenvale Tactician // Dizzying Swoop",
        faces: [
            FaceIdentity {
                id: "ardenvale_tactician",
                name: "Ardenvale Tactician",
                cost: "{1}{W}{W}",
                mana_value: 3,
                types: &["Creature", "Human", "Knight"],
                power: Some(2),
                toughness: Some(3),
            },
            FaceIdentity {
                id: "dizzying_swoop",
                name: "Dizzying Swoop",
                cost: "{1}{W}",
                mana_value: 2,
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "ardenvale_tactician",
                "75a4c2fe3b9e4d3cd2bd3d7787c7c138adf405fad5c27011227787947baf9b14",
            ),
            (
                "dizzying_swoop",
                "6b2f1cb268e457dab0895b8d9814a93a2504bbe5cda9292056270c857b10c74c",
            ),
        ],
    },
];

#[test]
fn q152_adventure_identity_matches_the_pinned_bulk() {
    for expected in CASES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Adventure, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 2, "{}: two faces", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        for (index, expected_face) in expected.faces.iter().enumerate() {
            let f = face(expected.id, index);
            assert_eq!(
                f.face_id.as_str(),
                expected_face.id,
                "{}: face id",
                expected.id
            );
            assert_eq!(f.name, expected_face.name, "{}: face name", expected.id);
            assert_eq!(
                f.mana_cost,
                ManaCost::parse(expected_face.cost).expect("printed face cost"),
                "{}: {} face cost",
                expected.id,
                expected_face.name
            );
            assert_eq!(
                f.mana_cost.mana_value(),
                expected_face.mana_value,
                "{}: {} face MV",
                expected.id,
                expected_face.name
            );
            assert_eq!(
                f.types.iter().map(String::as_str).collect::<Vec<_>>(),
                expected_face.types,
                "{}: {} type line",
                expected.id,
                expected_face.name
            );
            assert_eq!(
                f.power, expected_face.power,
                "{}: {} power",
                expected.id, expected_face.name
            );
            assert_eq!(
                f.toughness, expected_face.toughness,
                "{}: {} toughness",
                expected.id, expected_face.name
            );
        }
    }
}

#[test]
fn q152_adventure_cards_match_the_printed_creature_and_adventure_shape() {
    assert_eq!(
        face("faerie_guidemother_gift_of_the_fae", 0).keywords,
        [Keyword::Flying]
    );
    assert!(matches!(
        face("faerie_guidemother_gift_of_the_fae", 1).spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget { power: 2, toughness: 1, .. },
            SpellEffectKind::GrantKeywords { keywords: grant, .. }
        ] if grant.as_slice() == [Keyword::Flying]
    ));

    let rimrock = face("rimrock_knight_boulder_rush", 0);
    let [restriction] = rimrock.static_abilities.as_slice() else {
        panic!("Rimrock Knight: one combat restriction");
    };
    assert!(matches!(
        &restriction.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, .. } if restriction.cant_block
    ));
    assert!(matches!(
        face("rimrock_knight_boulder_rush", 1)
            .spell_effect
            .as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 0,
            ..
        }]
    ));

    assert_eq!(face("ettercap_web_shot", 0).keywords, [Keyword::Reach]);
    assert!(matches!(
        face("ettercap_web_shot", 1).spell_effect.as_slice(),
        [SpellEffectKind::Destroy { subject }]
            if matches!(
                subject,
                tricerules_cards::primitives::EffectSubject::Chosen(filter)
                    if filter.required_keywords == [Keyword::Flying]
            )
    ));

    let order = face("order_of_midnight_alter_fate", 0);
    assert_eq!(order.keywords, [Keyword::Flying]);
    let [restriction] = order.static_abilities.as_slice() else {
        panic!("Order of Midnight: one combat restriction");
    };
    assert!(matches!(
        &restriction.definition,
        StaticAbilityDef::SelfCombatRestriction { restriction, .. } if restriction.cant_block
    ));
    assert!(matches!(
        face("order_of_midnight_alter_fate", 1).spell_effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards { destination, .. }]
            if *destination == tricerules_cards::primitives::GraveyardDestination::Hand
    ));

    assert_eq!(
        face("ardenvale_tactician_dizzying_swoop", 0).keywords,
        [Keyword::Flying]
    );
    let swoop = face("ardenvale_tactician_dizzying_swoop", 1);
    assert!(matches!(
        swoop.spell_effect.as_slice(),
        [SpellEffectKind::Tap { subject }]
            if matches!(
                subject,
                tricerules_cards::primitives::EffectSubject::Chosen(filter)
                    if filter.kind == TargetKind::Creature
            )
    ));
    assert_eq!(swoop.targeting.as_ref().unwrap().groups[0].min, 0);
    assert_eq!(swoop.targeting.as_ref().unwrap().groups[0].max, 2);
}

#[test]
fn q152_adventure_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASES {
        let rows = fingerprint_rows(expected.id);
        assert_eq!(
            rows.len(),
            expected.fingerprints.len(),
            "{}: nonempty face rows",
            expected.id
        );
        for ((face_id, fingerprint), row) in expected.fingerprints.iter().zip(rows) {
            assert_eq!(row[1], expected.name, "{}: card name", expected.id);
            assert_eq!(row[2], *face_id, "{}: face id", expected.id);
            assert_eq!(
                row[4], *fingerprint,
                "{}: {} fingerprint",
                expected.id, face_id
            );
        }
    }
}
