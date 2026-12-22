//! Registry conformance for the queue-v158 cohorts.
//!
//! Adventure vanilla fronts, counted life gain, and Eldrazi Scion entry triggers. Identity,
//! printed values and typed shapes come from the pinned bulk and printed Oracle text, not from the
//! definitions under test.
use tricerules_cards::primitives::{
    Amount, CountExpression, CounterKind, EffectSubject, PermanentTypeFilter, RelativePlayerSet,
    SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, CardDefinition, CardFace, CharacteristicDefiningAbility, Color, Keyword, Layout,
    ManaCost,
};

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
    colors: &'static [Color],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
}

struct AdventureIdentity {
    id: &'static str,
    name: &'static str,
    faces: [FaceIdentity; 2],
}

const ADVENTURES: &[AdventureIdentity] = &[
    AdventureIdentity {
        id: "embereth_shieldbreaker_battle_display",
        name: "Embereth Shieldbreaker // Battle Display",
        faces: [
            FaceIdentity {
                id: "embereth_shieldbreaker",
                name: "Embereth Shieldbreaker",
                cost: "{1}{R}",
                mana_value: 2,
                colors: &[Color::Red],
                types: &["Creature", "Human", "Knight"],
                power: Some(2),
                toughness: Some(1),
            },
            FaceIdentity {
                id: "battle_display",
                name: "Battle Display",
                cost: "{R}",
                mana_value: 1,
                colors: &[Color::Red],
                types: &["Sorcery", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
    },
    AdventureIdentity {
        id: "garenbrig_carver_shields_might",
        name: "Garenbrig Carver // Shield's Might",
        faces: [
            FaceIdentity {
                id: "garenbrig_carver",
                name: "Garenbrig Carver",
                cost: "{3}{G}",
                mana_value: 4,
                colors: &[Color::Green],
                types: &["Creature", "Human", "Warrior"],
                power: Some(3),
                toughness: Some(2),
            },
            FaceIdentity {
                id: "shields_might",
                name: "Shield's Might",
                cost: "{1}{G}",
                mana_value: 2,
                colors: &[Color::Green],
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
    },
    AdventureIdentity {
        id: "silverflame_squire_on_alert",
        name: "Silverflame Squire // On Alert",
        faces: [
            FaceIdentity {
                id: "silverflame_squire",
                name: "Silverflame Squire",
                cost: "{1}{W}",
                mana_value: 2,
                colors: &[Color::White],
                types: &["Creature", "Human", "Soldier"],
                power: Some(2),
                toughness: Some(1),
            },
            FaceIdentity {
                id: "on_alert",
                name: "On Alert",
                cost: "{2}{W}",
                mana_value: 3,
                colors: &[Color::White],
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
    },
    AdventureIdentity {
        id: "tuinvale_treefolk_oaken_boon",
        name: "Tuinvale Treefolk // Oaken Boon",
        faces: [
            FaceIdentity {
                id: "tuinvale_treefolk",
                name: "Tuinvale Treefolk",
                cost: "{5}{G}",
                mana_value: 6,
                colors: &[Color::Green],
                types: &["Creature", "Treefolk", "Druid"],
                power: Some(6),
                toughness: Some(5),
            },
            FaceIdentity {
                id: "oaken_boon",
                name: "Oaken Boon",
                cost: "{3}{G}",
                mana_value: 4,
                colors: &[Color::Green],
                types: &["Sorcery", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
    },
];

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    color_identity: &'static [Color],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "folk_medicine",
        face_id: "folk_medicine",
        name: "Folk Medicine",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green, Color::White],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "786ed891dfa14f844a3c7838f7f6a55a1532fbead2e2eb6c9d8e8e4e4f319194",
    },
    NormalIdentity {
        id: "festival_of_trokin",
        face_id: "festival_of_trokin",
        name: "Festival of Trokin",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "88ff08beadaa63a429d2ebec82960f4f12de30507dafcc2fd86506cd06972d57",
    },
    NormalIdentity {
        id: "peach_garden_oath",
        face_id: "peach_garden_oath",
        name: "Peach Garden Oath",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "88ff08beadaa63a429d2ebec82960f4f12de30507dafcc2fd86506cd06972d57",
    },
    NormalIdentity {
        id: "incubator_drone",
        face_id: "incubator_drone",
        name: "Incubator Drone",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[],
        color_identity: &[Color::Blue],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "50cc3573ee977b76801b503f639be2e49959fc4a30a64ab3c12d16defe8cf10b",
    },
    NormalIdentity {
        id: "eldrazi_skyspawner",
        face_id: "eldrazi_skyspawner",
        name: "Eldrazi Skyspawner",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[],
        color_identity: &[Color::Blue],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "3c77acc4720f96228998244e6c3076bb6b5cbe731c947a5b617d3a7f669a7408",
    },
    NormalIdentity {
        id: "scion_summoner",
        face_id: "scion_summoner",
        name: "Scion Summoner",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[],
        color_identity: &[Color::Green],
        types: &["Creature", "Eldrazi", "Drone"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "14c63c00737d89a990b582d2c3b57a93f6ba39c4fc972093f2de9166bc73b717",
    },
];

#[test]
fn q158_adventure_identity_and_shape_matches_pinned_bulk() {
    for case in ADVENTURES {
        let card = definition(case.id);
        assert_eq!(card.name, case.name, "{}: name", case.id);
        assert_eq!(card.layout, Layout::Adventure, "{}: layout", case.id);
        assert_eq!(card.face_count(), 2, "{}: two faces", case.id);
        for (index, expected) in case.faces.iter().enumerate() {
            let face = face(case.id, index);
            assert_eq!(face.face_id.as_str(), expected.id, "{}: face id", case.id);
            assert_eq!(face.name, expected.name, "{}: face name", case.id);
            assert_eq!(
                face.mana_cost,
                ManaCost::parse(expected.cost).expect("printed cost"),
                "{}: face cost",
                case.id
            );
            assert_eq!(
                face.mana_cost.mana_value(),
                expected.mana_value,
                "{}: face mana value",
                case.id
            );
            assert_eq!(face.colors(), expected.colors, "{}: face colors", case.id);
            assert_eq!(
                face.types.iter().map(String::as_str).collect::<Vec<_>>(),
                expected.types,
                "{}: face types",
                case.id
            );
            assert_eq!(face.power, expected.power, "{}: power", case.id);
            assert_eq!(face.toughness, expected.toughness, "{}: toughness", case.id);
        }
        assert_eq!(
            registry::global().id_for_name(case.name),
            Some(case.id),
            "{}: registry resolves the printed name",
            case.id
        );
    }

    let battle_display = face("embereth_shieldbreaker_battle_display", 1);
    let [SpellEffectKind::Destroy { subject }] = battle_display.spell_effect.as_slice() else {
        panic!("Battle Display: destroy target artifact");
    };
    let EffectSubject::Chosen(filter) = subject else {
        panic!("Battle Display: chosen artifact");
    };
    assert_eq!(filter.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.permanent_types, [PermanentTypeFilter::Artifact]);
    let groups = battle_display
        .targeting
        .as_ref()
        .expect("target group")
        .groups
        .as_slice();
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0]);

    let shields_might = face("garenbrig_carver_shields_might", 1);
    let [SpellEffectKind::PumpTarget {
        power,
        toughness,
        subject,
        ..
    }] = shields_might.spell_effect.as_slice()
    else {
        panic!("Shield's Might: +2/+2 pump");
    };
    assert_eq!((*power, *toughness), (2, 2));
    let EffectSubject::Chosen(filter) = subject else {
        panic!("Shield's Might: chosen creature");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    let groups = shields_might
        .targeting
        .as_ref()
        .expect("target group")
        .groups
        .as_slice();
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0]);

    let on_alert = face("silverflame_squire_on_alert", 1);
    let [SpellEffectKind::PumpTarget {
        power,
        toughness,
        subject,
        ..
    }, SpellEffectKind::Untap {
        subject: untap_subject,
    }] = on_alert.spell_effect.as_slice()
    else {
        panic!("On Alert: pump then untap");
    };
    assert_eq!((*power, *toughness), (2, 2));
    let EffectSubject::Chosen(filter) = subject else {
        panic!("On Alert: chosen creature pump");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    let EffectSubject::Chosen(untap_filter) = untap_subject else {
        panic!("On Alert: chosen creature untap");
    };
    assert_eq!(untap_filter.kind, TargetKind::Creature);
    let groups = on_alert
        .targeting
        .as_ref()
        .expect("target group")
        .groups
        .as_slice();
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(
        groups[0].effect_indices,
        vec![0, 1],
        "both instructions share the one chosen creature"
    );

    let oaken_boon = face("tuinvale_treefolk_oaken_boon", 1);
    let [SpellEffectKind::PutCounters {
        counter,
        count,
        subject,
    }] = oaken_boon.spell_effect.as_slice()
    else {
        panic!("Oaken Boon: two counters");
    };
    assert_eq!(*counter, CounterKind::PlusOnePlusOne);
    assert_eq!(*count, Amount::Fixed(2));
    let EffectSubject::Chosen(filter) = subject else {
        panic!("Oaken Boon: chosen creature");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    let groups = oaken_boon
        .targeting
        .as_ref()
        .expect("target group")
        .groups
        .as_slice();
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0]);
}

fn assert_counted_gain(face: &CardFace, coefficient: i32) {
    let [SpellEffectKind::GainLife { amount, .. }] = face.spell_effect.as_slice() else {
        panic!("{}: life gain", face.name);
    };
    let amount = match amount {
        Amount::Count(CountExpression::BattlefieldCreatures { filter }) => {
            assert_eq!(filter.controllers, RelativePlayerSet::Controller);
            assert!(!filter.exclude_source);
            assert_eq!(filter.matching.kind, TargetKind::Creature);
            1
        }
        Amount::Count(CountExpression::Affine { constant, terms }) => {
            assert_eq!(*constant, 0);
            assert_eq!(terms.len(), 1);
            let term = &terms[0];
            assert_eq!(term.coefficient, coefficient);
            match &term.quantity {
                CountExpression::BattlefieldCreatures { filter } => {
                    assert_eq!(filter.controllers, RelativePlayerSet::Controller);
                    assert!(!filter.exclude_source);
                    assert_eq!(filter.matching.kind, TargetKind::Creature);
                }
                other => panic!("{}: unexpected counted quantity {other:?}", face.name),
            }
            coefficient
        }
        other => panic!("{}: unexpected life amount {other:?}", face.name),
    };
    assert_eq!(amount, coefficient);
}

#[test]
fn q158_life_cards_match_counted_gain_and_flashback() {
    for case in &NORMALS[..3] {
        let card = definition(case.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
        assert_eq!(card.face_count(), 1, "{}: single face", case.id);
        let face = face(case.id, 0);
        assert_eq!(face.face_id.as_str(), case.face_id, "{}: face id", case.id);
        assert_eq!(face.name, case.name, "{}: name", case.id);
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(case.cost).expect("printed cost"),
            "{}: cost",
            case.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            case.mana_value,
            "{}: mana value",
            case.id
        );
        assert_eq!(face.colors(), case.colors, "{}: colors", case.id);
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            case.types,
            "{}: types",
            case.id
        );
        assert_eq!(face.power, case.power, "{}: power", case.id);
        assert_eq!(face.toughness, case.toughness, "{}: toughness", case.id);
    }
    assert_counted_gain(face("folk_medicine", 0), 1);
    assert_eq!(
        face("folk_medicine", 0).flashback_cost,
        Some(ManaCost::parse("{1}{W}").expect("printed flashback cost"))
    );
    assert_counted_gain(face("festival_of_trokin", 0), 2);
    assert_counted_gain(face("peach_garden_oath", 0), 2);
}

#[test]
fn q158_scion_cards_match_devoid_and_token_trigger() {
    for case in &NORMALS[3..] {
        let card = definition(case.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
        let face = face(case.id, 0);
        assert_eq!(face.face_id.as_str(), case.face_id, "{}: face id", case.id);
        assert_eq!(face.name, case.name, "{}: name", case.id);
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(case.cost).expect("printed cost"),
            "{}: cost",
            case.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            case.mana_value,
            "{}: mana value",
            case.id
        );
        assert_eq!(
            face.colors(),
            case.colors,
            "{}: colorless under Devoid",
            case.id
        );
        assert_eq!(
            card.color_identity().as_slice(),
            case.color_identity,
            "{}: color identity still reads the mana cost",
            case.id
        );
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            case.types,
            "{}: types",
            case.id
        );
        assert_eq!(face.power, case.power, "{}: power", case.id);
        assert_eq!(face.toughness, case.toughness, "{}: toughness", case.id);
        assert!(
            face.characteristic_defining_abilities
                .iter()
                .any(|ability| {
                    matches!(ability.definition, CharacteristicDefiningAbility::Devoid)
                }),
            "{}: Devoid",
            case.id
        );
        let [triggered] = face.triggered_abilities.as_slice() else {
            panic!("{}: one entry trigger", case.id);
        };
        assert_eq!(
            triggered.trigger,
            TriggerCondition::WhenSelfEntersBattlefield
        );
        let [SpellEffectKind::CreateTokens { token, count, .. }] = triggered.effect.as_slice()
        else {
            panic!("{}: Scion token creation", case.id);
        };
        assert_eq!(token.as_str(), "eldrazi_scion_c_1_1");
        assert_eq!(*count, Amount::Fixed(1));
    }
    assert_eq!(face("eldrazi_skyspawner", 0).keywords, [Keyword::Flying]);
    assert!(face("incubator_drone", 0).keywords.is_empty());
    assert!(face("scion_summoner", 0).keywords.is_empty());
}

#[test]
fn q158_reuse_cohort_fingerprints_match_the_pinned_oracle_text() {
    // These Adventure cards have textless creature fronts, so the pinned table has a row only for
    // the text-bearing Adventure face.
    let adventure_fingerprints = [
        (
            "embereth_shieldbreaker_battle_display",
            "057c88ac1d8930ec47ca6b350cb1f1bf7628b3e03196cb62f7283d6d85e3b126",
        ),
        (
            "garenbrig_carver_shields_might",
            "6e541de4d5f7c9c13e9bd17238018f14ed6914094fc1797fb23f014e96aeb0aa",
        ),
        (
            "silverflame_squire_on_alert",
            "ca883a1efe76a7722e79eb5fe150a3a4d05443464e8b042d0960571d4f29b5f2",
        ),
        (
            "tuinvale_treefolk_oaken_boon",
            "ebec904f7307adea9a4984faa97982b9bde0748c74773b51cc93916f59019b2e",
        ),
    ];
    assert_eq!(adventure_fingerprints.len(), ADVENTURES.len());
    for (case, (id, fingerprint)) in ADVENTURES.iter().zip(adventure_fingerprints) {
        assert_eq!(case.id, id);
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one text-bearing face", case.id);
        let adventure = &case.faces[1];
        assert_eq!(rows[0][1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(rows[0][2], adventure.id, "{}: fingerprint face id", case.id);
        assert_eq!(
            rows[0][3], adventure.name,
            "{}: fingerprint face name",
            case.id
        );
        assert_eq!(rows[0][4], fingerprint, "{}: pinned fingerprint", case.id);
    }
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row[1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(row[2], case.face_id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], case.name, "{}: fingerprint face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
