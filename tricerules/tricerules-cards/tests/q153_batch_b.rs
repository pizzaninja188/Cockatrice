//! Registry conformance for the queue-v153 split-card remainder.
//!
//! Each card is one `Layout::Split` card with two independently castable halves. Identity and the
//! printed half effects come from the pinned bulk, not the definition under test.
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, EffectSubject, GraveyardDestination, Keyword, PlayerRecipient,
    SpellEffectKind, TargetKind,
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
}

struct Identity {
    id: &'static str,
    name: &'static str,
    faces: [FaceIdentity; 2],
    fingerprints: &'static [(&'static str, &'static str)],
}

const CASES: &[Identity] = &[
    Identity {
        id: "collision_colossus",
        name: "Collision // Colossus",
        faces: [
            FaceIdentity {
                id: "collision",
                name: "Collision",
                cost: "{1}{R/G}",
                mana_value: 2,
                types: &["Instant"],
            },
            FaceIdentity {
                id: "colossus",
                name: "Colossus",
                cost: "{R}{G}",
                mana_value: 2,
                types: &["Instant"],
            },
        ],
        fingerprints: &[
            (
                "collision",
                "dfe466001edf05945e237b396fafb4e6700b656c6e51f930d3e02189458feebb",
            ),
            (
                "colossus",
                "b83b413efdaa376f154651b066e987e1d247094ce255073d2fc3b06c9149a6df",
            ),
        ],
    },
    Identity {
        id: "integrity_intervention",
        name: "Integrity // Intervention",
        faces: [
            FaceIdentity {
                id: "integrity",
                name: "Integrity",
                cost: "{R/W}",
                mana_value: 1,
                types: &["Instant"],
            },
            FaceIdentity {
                id: "intervention",
                name: "Intervention",
                cost: "{2}{R}{W}",
                mana_value: 4,
                types: &["Instant"],
            },
        ],
        fingerprints: &[
            (
                "integrity",
                "2ce12040b02982bed3be3596d752055206196900b3edef6408ea34ec2d0237af",
            ),
            (
                "intervention",
                "13af2e8869f2707e65c760cc45897c20127c87777fd812da1d96be0652a36924",
            ),
        ],
    },
    Identity {
        id: "said_done",
        name: "Said // Done",
        faces: [
            FaceIdentity {
                id: "said",
                name: "Said",
                cost: "{2}{U}",
                mana_value: 3,
                types: &["Sorcery"],
            },
            FaceIdentity {
                id: "done",
                name: "Done",
                cost: "{3}{U}",
                mana_value: 4,
                types: &["Instant"],
            },
        ],
        fingerprints: &[
            (
                "said",
                "4a3efdd91ff3960cb1abbe81ee60aa41533d25f924559762e51c932295da054e",
            ),
            (
                "done",
                "c5855c88ddbbba405bd5ef19f202e84ef8ec97cbc139dcef75141aa75a58d957",
            ),
        ],
    },
];

#[test]
fn q153_split_identity_matches_the_pinned_bulk() {
    for expected in CASES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Split, "{}: layout", expected.id);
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
            assert_eq!(f.power, None, "{}: split face has no power", expected.id);
            assert_eq!(
                f.toughness, None,
                "{}: split face has no toughness",
                expected.id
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
fn q153_split_cards_match_the_printed_half_effects() {
    // Collision: six damage to a creature with flying.
    assert!(matches!(
        face("collision_colossus", 0).spell_effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(6),
            target,
        }] if target.required_keywords == [Keyword::Flying]
            && target.kind == TargetKind::Creature
    ));
    // Colossus: +4/+2 and trample, one shared creature target.
    assert!(matches!(
        face("collision_colossus", 1).spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget {
                power: 4,
                toughness: 2,
                ..
            },
            SpellEffectKind::GrantKeywords { keywords, .. }
        ] if keywords.as_slice() == [Keyword::Trample]
    ));

    // Integrity: +2/+2. Intervention: three damage to any target and three life.
    assert!(matches!(
        face("integrity_intervention", 0).spell_effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            ..
        }]
    ));
    assert!(matches!(
        face("integrity_intervention", 1).spell_effect.as_slice(),
        [
            SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(3),
                target,
            },
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(3),
                who: PlayerRecipient::Controller
            }
        ] if target.kind == TargetKind::AnyTarget
    ));

    // Said: instant-or-sorcery card from the graveyard to hand.
    assert!(matches!(
        face("said_done", 0).spell_effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards {
            filter,
            destination,
            ..
        }] if *destination == GraveyardDestination::Hand
            && filter.card.as_ref().is_some_and(|card| {
                card.card_type == Some(tricerules_cards::primitives::CardTypeFilter::InstantOrSorcery)
            })
    ));
    // Done: tap up to two and skip their next untap step.
    assert!(matches!(
        face("said_done", 1).spell_effect.as_slice(),
        [
            SpellEffectKind::Tap {
                subject: EffectSubject::Chosen(_)
            },
            SpellEffectKind::SkipNextUntap { .. }
        ]
    ));
    let done = face("said_done", 1);
    let [group] = done
        .targeting
        .as_ref()
        .expect("Done targets")
        .groups
        .as_slice()
    else {
        panic!("Done: one target group");
    };
    assert_eq!((group.min, group.max), (0, 2));
    assert_eq!(group.effect_indices, [0, 1]);
    assert!(matches!(
        face("said_done", 0)
            .spell_effect
            .as_slice(),
        [SpellEffectKind::MoveGraveyardCards { filter, .. }]
            if filter.card.as_ref().is_some_and(|card| {
                card.card_type == Some(CardTypeFilter::InstantOrSorcery)
            })
    ));
}
