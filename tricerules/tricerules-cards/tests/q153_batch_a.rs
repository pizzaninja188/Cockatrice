//! Registry conformance for the queue-v153 Adventure cohort.
//!
//! Each card is one creature face plus an Adventure instant/sorcery. Identity, printed insets and
//! the one Adventure-half effect shape come from the pinned bulk, not the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, EffectSubject, Keyword,
    PowerComparison, SpellCastFilter, SpellEffectKind, TargetController, TargetKind,
    TriggerCondition,
};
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
        id: "frolicking_familiar_blow_off_steam",
        name: "Frolicking Familiar // Blow Off Steam",
        faces: [
            FaceIdentity {
                id: "frolicking_familiar",
                name: "Frolicking Familiar",
                cost: "{2}{U}",
                mana_value: 3,
                types: &["Creature", "Otter", "Wizard"],
                power: Some(2),
                toughness: Some(2),
            },
            FaceIdentity {
                id: "blow_off_steam",
                name: "Blow Off Steam",
                cost: "{R}",
                mana_value: 1,
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "frolicking_familiar",
                "1b4d9518f22ed18741c89d90c53cecb3bddfee811fbbc885f40bad1cf7099651",
            ),
            (
                "blow_off_steam",
                "c2491813bd2ba00735502ba857d27b20afac0b582085eeb66851d95239f1c671",
            ),
        ],
    },
    Identity {
        id: "giant_killer_chop_down",
        name: "Giant Killer // Chop Down",
        faces: [
            FaceIdentity {
                id: "giant_killer",
                name: "Giant Killer",
                cost: "{W}",
                mana_value: 1,
                types: &["Creature", "Human", "Peasant"],
                power: Some(1),
                toughness: Some(2),
            },
            FaceIdentity {
                id: "chop_down",
                name: "Chop Down",
                cost: "{2}{W}",
                mana_value: 3,
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "giant_killer",
                "d4a6526cc5f965f32891eb8878e54bd2e945eb203388b5215b4ca22710fe1ddd",
            ),
            (
                "chop_down",
                "502eba568b6ce6e16de7988038a92f3fb53c0322cd46e4b685e35bc55cb0847d",
            ),
        ],
    },
    Identity {
        id: "merchant_of_the_vale_haggle",
        name: "Merchant of the Vale // Haggle",
        faces: [
            FaceIdentity {
                id: "merchant_of_the_vale",
                name: "Merchant of the Vale",
                cost: "{2}{R}",
                mana_value: 3,
                types: &["Creature", "Human", "Peasant"],
                power: Some(2),
                toughness: Some(3),
            },
            FaceIdentity {
                id: "haggle",
                name: "Haggle",
                cost: "{R}",
                mana_value: 1,
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "merchant_of_the_vale",
                "e28ebdb310bd584f7e3867b1eb4ff9cfd42e4a3b1f82a8f456b95824a5ebfa5c",
            ),
            (
                "haggle",
                "72b8cc8417e267bc45878d9748ff16aff154b420d0820df395d377b8037a0a8c",
            ),
        ],
    },
    Identity {
        id: "shrouded_shepherd_cleave_shadows",
        name: "Shrouded Shepherd // Cleave Shadows",
        faces: [
            FaceIdentity {
                id: "shrouded_shepherd",
                name: "Shrouded Shepherd",
                cost: "{1}{W}",
                mana_value: 2,
                types: &["Creature", "Spirit", "Warrior"],
                power: Some(2),
                toughness: Some(2),
            },
            FaceIdentity {
                id: "cleave_shadows",
                name: "Cleave Shadows",
                cost: "{1}{B}",
                mana_value: 2,
                types: &["Sorcery", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "shrouded_shepherd",
                "6e6042713b69c84139191ba553cebfa3e4df7bdd6dd2d3abd1e63ec7a1dfaa39",
            ),
            (
                "cleave_shadows",
                "903d983cbd2b91f30920c841f3dbee15204a9b4490020aa220685c210561e9c4",
            ),
        ],
    },
    Identity {
        id: "tempest_hart_scan_the_clouds",
        name: "Tempest Hart // Scan the Clouds",
        faces: [
            FaceIdentity {
                id: "tempest_hart",
                name: "Tempest Hart",
                cost: "{3}{G}",
                mana_value: 4,
                types: &["Creature", "Elemental", "Elk"],
                power: Some(3),
                toughness: Some(4),
            },
            FaceIdentity {
                id: "scan_the_clouds",
                name: "Scan the Clouds",
                cost: "{1}{U}",
                mana_value: 2,
                types: &["Instant", "Adventure"],
                power: None,
                toughness: None,
            },
        ],
        fingerprints: &[
            (
                "tempest_hart",
                "631da193f586430964667c19e4f28875eaac79e2f8d063800abcef7124f0858f",
            ),
            (
                "scan_the_clouds",
                "df639ce6bbe6c477019368d57ad923d69c66c32fc93b0d256c9bba1f59a43751",
            ),
        ],
    },
];

#[test]
fn q153_adventure_identity_matches_the_pinned_bulk() {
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
        let mut rows = fingerprint_rows(expected.id);
        rows.sort_by_key(|row| row[2].to_string());
        let mut expected_rows = expected.fingerprints.to_vec();
        expected_rows.sort_by_key(|row| row.0);
        assert_eq!(
            rows.len(),
            expected_rows.len(),
            "{}: row count",
            expected.id
        );
        for (row, (face_id, hash)) in rows.iter().zip(expected_rows) {
            assert_eq!(row[2], face_id, "{}: fingerprint face", expected.id);
            assert_eq!(row[4], hash, "{}: fingerprint hash", expected.id);
            let printed = expected
                .faces
                .iter()
                .find(|face| face.id == face_id)
                .expect("fingerprinted face is printed");
            assert_eq!(row[3], printed.name, "{}: face name", expected.id);
        }
    }
}

#[test]
fn q153_adventure_cards_match_the_printed_creature_and_adventure_shape() {
    // Frolicking Familiar: flying plus the instant-or-sorcery cast trigger that pumps itself.
    let frolicking = face("frolicking_familiar_blow_off_steam", 0);
    assert_eq!(frolicking.keywords, [Keyword::Flying]);
    let [trigger] = frolicking.triggered_abilities.as_slice() else {
        panic!("Frolicking Familiar: one cast trigger");
    };
    assert!(matches!(
        &trigger.trigger,
        TriggerCondition::WheneverPlayerCastsSpell {
            caster: CastTriggerPlayer::Controller,
            filter: SpellCastFilter {
                card_type: Some(CardTypeFilter::InstantOrSorcery),
                min_mana_value: None,
                ..
            },
            ..
        }
    ));
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            ..
        }]
    ));
    assert!(matches!(
        face("frolicking_familiar_blow_off_steam", 1)
            .spell_effect
            .as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(1),
            ..
        }]
    ));

    // Giant Killer: the {1}{W}, {T} tap activation and the power-4 destruction.
    let killer = face("giant_killer_chop_down", 0);
    let [activation] = killer.activated_abilities.as_slice() else {
        panic!("Giant Killer: one activated ability");
    };
    assert_eq!(activation.costs.len(), 2, "Giant Killer: mana and tap");
    assert!(matches!(
        activation.effect.as_slice(),
        [SpellEffectKind::Tap { .. }]
    ));
    assert!(!face("giant_killer_chop_down", 1).spell_effect.is_empty());
    assert!(matches!(
        face("giant_killer_chop_down", 1).spell_effect.as_slice(),
        [SpellEffectKind::Destroy { subject }]
            if matches!(
                subject,
                EffectSubject::Chosen(filter)
                    if filter.power == Some(PowerComparison::AtLeast(4))
            )
    ));

    // Merchant of the Vale: the discard-cost activation; Haggle's optional discard program.
    let merchant = face("merchant_of_the_vale_haggle", 0);
    let [activation] = merchant.activated_abilities.as_slice() else {
        panic!("Merchant of the Vale: one activated ability");
    };
    assert_eq!(activation.costs.len(), 2, "Merchant: mana and discard");
    assert!(matches!(
        activation.costs.as_slice(),
        [AbilityCost::Mana(_), AbilityCost::Discard]
    ));
    assert!(matches!(
        activation.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    ));
    assert!(face("merchant_of_the_vale_haggle", 1)
        .spell_program
        .is_some());

    // Shrouded Shepherd: the entry pump; Cleave Shadows' opponent-only shrink.
    let shepherd = face("shrouded_shepherd_cleave_shadows", 0);
    let [trigger] = shepherd.triggered_abilities.as_slice() else {
        panic!("Shrouded Shepherd: one entry trigger");
    };
    assert!(matches!(
        &trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    ));
    let [group] = trigger
        .targeting
        .as_ref()
        .expect("entry-pump targets")
        .groups
        .as_slice()
    else {
        panic!("Shrouded Shepherd: one entry-pump group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            subject: EffectSubject::Chosen(filter),
            ..
        }] if filter.controller == TargetController::You
            && filter.kind == TargetKind::Creature
    ));
    assert!(matches!(
        face("shrouded_shepherd_cleave_shadows", 1)
            .spell_effect
            .as_slice(),
        [SpellEffectKind::PumpAll {
            power: -1,
            toughness: -1,
            ..
        }]
    ));

    // Tempest Hart: trample plus the mana-value-5 cast trigger and the loot program.
    let hart = face("tempest_hart_scan_the_clouds", 0);
    assert_eq!(hart.keywords, [Keyword::Trample]);
    let [trigger] = hart.triggered_abilities.as_slice() else {
        panic!("Tempest Hart: one cast trigger");
    };
    assert!(matches!(
        &trigger.trigger,
        TriggerCondition::WheneverPlayerCastsSpell {
            caster: CastTriggerPlayer::Controller,
            filter: SpellCastFilter {
                min_mana_value: Some(5),
                card_type: None,
                ..
            },
            ..
        }
    ));
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::PutCounters { .. }]
    ));
    assert!(face("tempest_hart_scan_the_clouds", 1)
        .spell_program
        .is_some());
}
