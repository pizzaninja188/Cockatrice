//! Registry conformance for the queue-v108 cohorts:
//!
//! * "cycling {2} spells": Beneath the Sands, Floodwaters, Greater Sandwurm;
//! * "must attack creatures": Deathbellow Raider, Impetuous Sunchaser, Kuldotha Ringleader;
//! * "indestructible artifact keywords": Darksteel Relic, Darksteel Gargoyle, Darksteel Sentinel.
//!
//! Every name, cost, type line, body and number below is printed data taken from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against
//! the refreshed `oracle_fingerprints.tsv`.
use tricerules_cards::primitives::{AbilityCost, AbilitySourceZone, Keyword, SpellEffectKind};
use tricerules_cards::{registry, Layout};

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
    let fields: Vec<&str> = row.split('\t').collect();
    assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
    fields
}

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
        .primary_face()
}

// ============================================================================
// Family 01: cycling {2} spells
// ============================================================================

struct CyclingSpell {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    card_type: &'static str,
    oracle_text_sha256: &'static str,
}

const CYCLING_SPELLS: &[CyclingSpell] = &[
    CyclingSpell {
        id: "beneath_the_sands",
        name: "Beneath the Sands",
        mana_cost: "{2}{G}",
        mana_value: 3,
        card_type: "Sorcery",
        oracle_text_sha256: "70c28d36e7a02d493cfbf02f24de3aa90884bba1371570358d1d86db834da43f",
    },
    CyclingSpell {
        id: "floodwaters",
        name: "Floodwaters",
        mana_cost: "{4}{U}{U}",
        mana_value: 6,
        card_type: "Sorcery",
        oracle_text_sha256: "9946227c83c181181680de9ed25ce84e51c5d4f63fd13845d9e2ad2afa65a58e",
    },
    CyclingSpell {
        id: "greater_sandwurm",
        name: "Greater Sandwurm",
        mana_cost: "{5}{G}{G}",
        mana_value: 7,
        card_type: "Creature",
        oracle_text_sha256: "2cfeac6e76b787fd14b8d18c11ab52850feb0addfc2959f09145d4e290bffd2d",
    },
];

#[test]
fn q108_cycling_spells_map_definitions_and_share_the_printed_cycling_two() {
    for expected in CYCLING_SPELLS {
        let definition = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("{}: missing", expected.id));
        assert_eq!(definition.name, expected.name, "{}", expected.id);
        assert_eq!(definition.layout, Layout::Normal, "{}", expected.id);
        let face = face(expected.id);
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(
            face.types.first().map(String::as_str),
            Some(expected.card_type),
            "{}: printed card type",
            expected.id
        );
        // Exactly one activated ability: the printed hand-zone Cycling {2}.
        let [cycling] = face.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", expected.id);
        };
        assert_eq!(
            cycling.source_zone,
            AbilitySourceZone::Hand,
            "{}: cycling is a hand-zone ability",
            expected.id
        );
        assert!(
            matches!(
                cycling.costs.as_slice(),
                [AbilityCost::Mana(cost), AbilityCost::DiscardSelf] if cost.to_string() == "{2}"
            ),
            "{}: cycling costs exactly {{2}} and discards this card, got {:?}",
            expected.id,
            cycling.costs
        );
        assert!(
            matches!(
                cycling.effect.as_slice(),
                [SpellEffectKind::Draw {
                    count: tricerules_cards::primitives::Amount::Fixed(1),
                    ..
                }]
            ),
            "{}: cycling draws exactly one card, got {:?}",
            expected.id,
            cycling.effect
        );
    }
}

#[test]
fn q108_cycling_spells_keep_their_own_payload_and_never_list_cycling_as_a_keyword() {
    // Cycling is an activated ability in this engine, not a `Keyword`; a card that put it in
    // `keywords` would fail to express the discard-and-draw cost.
    for expected in CYCLING_SPELLS {
        let face = face(expected.id);
        // `Keyword` has no Cycling variant, so a correct definition can never list cycling as a
        // keyword. The real claim is that no member prints any keyword at all: all three carry
        // their cycling as an activated ability.
        assert!(
            face.keywords.is_empty(),
            "{}: cycling is an activated ability, so no keyword is printed",
            expected.id
        );
    }

    // Beneath the Sands: basic land to the battlefield tapped.
    let sands = face("beneath_the_sands");
    assert!(
        matches!(
            sands.spell_effect.as_slice(),
            [SpellEffectKind::SearchLibrary {
                filter: Some(filter),
                ..
            }] if filter.card_type == Some(tricerules_cards::primitives::CardTypeFilter::BasicLand)
        ),
        "Beneath the Sands searches a filtered card: {:?}",
        sands.spell_effect
    );

    // Floodwaters: up to two creature targets.
    let flood = face("floodwaters");
    assert!(
        matches!(
            flood.spell_effect.as_slice(),
            [SpellEffectKind::ReturnToOwnersHand { .. }]
        ),
        "Floodwaters bounces: {:?}",
        flood.spell_effect
    );
    let targeting = flood.targeting.as_ref().expect("Floodwaters is targeted");
    let [group] = targeting.groups.as_slice() else {
        panic!("Floodwaters has one target group");
    };
    assert_eq!((group.min, group.max), (0, 2), "up to two targets");

    // Greater Sandwurm: the printed power-2-or-less blocking restriction.
    let wurm = face("greater_sandwurm");
    assert_eq!(wurm.power, Some(7), "printed power");
    assert_eq!(wurm.toughness, Some(7), "printed toughness");
    let [restriction] = wurm.static_abilities.as_slice() else {
        panic!("Greater Sandwurm has exactly one static ability");
    };
    match &restriction.definition {
        tricerules_cards::primitives::StaticAbilityDef::SelfCombatRestriction {
            restriction,
            ..
        } => {
            let [blocker] = restriction.cant_be_blocked_by.as_slice() else {
                panic!("Greater Sandwurm carries exactly one blocking restriction");
            };
            assert_eq!(
                blocker.power,
                Some(tricerules_cards::primitives::PowerComparison::AtMost(2)),
                "the printed bound is power 2 or less"
            );
        }
        other => panic!("Greater Sandwurm carries the printed blocking restriction: {other:?}"),
    }
}

// ============================================================================
// Family 02: attacks each combat if able
// ============================================================================

struct MustAttackCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    power: i32,
    toughness: i32,
    oracle_text_sha256: &'static str,
}

const MUST_ATTACK_CARDS: &[MustAttackCard] = &[
    MustAttackCard {
        id: "deathbellow_raider",
        name: "Deathbellow Raider",
        mana_cost: "{1}{R}",
        power: 2,
        toughness: 3,
        oracle_text_sha256: "9525ff80ee3efce995fdcd6b68b48cb2e85ee829ab593a3f6968bfd798be3303",
    },
    MustAttackCard {
        id: "impetuous_sunchaser",
        name: "Impetuous Sunchaser",
        mana_cost: "{1}{R}",
        power: 1,
        toughness: 1,
        oracle_text_sha256: "a67603dcf3ff5e362bc0e56a693ef414df222efa936807c49759e5dd79626f43",
    },
    MustAttackCard {
        id: "kuldotha_ringleader",
        name: "Kuldotha Ringleader",
        mana_cost: "{4}{R}",
        power: 4,
        toughness: 4,
        oracle_text_sha256: "8c453950b90b64ed7b099ba317224d98020f585d5c464e6171ec8c5a22659961",
    },
];

#[test]
fn q108_must_attack_cards_map_definitions_and_carry_the_printed_characteristic() {
    for expected in MUST_ATTACK_CARDS {
        let definition = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("{}: missing", expected.id));
        assert_eq!(definition.name, expected.name, "{}", expected.id);
        let face = face(expected.id);
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            face.power,
            Some(expected.power),
            "{}: printed power",
            expected.id
        );
        assert_eq!(
            face.toughness,
            Some(expected.toughness),
            "{}: printed toughness",
            expected.id
        );
        assert!(
            crate::common::has_printed_must_attack(face),
            "{}: the printed must-attack characteristic is authored",
            expected.id
        );
        assert!(
            crate::common::statics_besides_must_attack(face).is_empty(),
            "{}: the card prints no block requirement or other static",
            expected.id
        );
    }
}

#[test]
fn q108_must_attack_cards_keep_only_their_printed_riders() {
    // Deathbellow Raider: exactly the {2}{B} regenerate ability.
    let raider = face("deathbellow_raider");
    let [regenerate] = raider.activated_abilities.as_slice() else {
        panic!("Deathbellow Raider has exactly one activated ability");
    };
    assert!(
        matches!(
            regenerate.costs.as_slice(),
            [AbilityCost::Mana(cost)] if cost.to_string() == "{2}{B}"
        ),
        "Deathbellow Raider regenerates for {{2}}{{B}}: {:?}",
        regenerate.costs
    );
    assert!(
        matches!(
            regenerate.effect.as_slice(),
            [SpellEffectKind::Regenerate { .. }]
        ),
        "Deathbellow Raider's ability regenerates it: {:?}",
        regenerate.effect
    );
    assert!(
        raider.triggered_abilities.is_empty(),
        "Deathbellow Raider has no triggered ability"
    );

    // Impetuous Sunchaser: one printed line, two keywords, and only the must-attack static.
    let sunchaser = face("impetuous_sunchaser");
    assert_eq!(
        sunchaser.keywords.as_slice(),
        &[Keyword::Flying, Keyword::Haste],
        "Impetuous Sunchaser prints exactly flying and haste"
    );
    assert!(
        sunchaser.activated_abilities.is_empty(),
        "Impetuous Sunchaser has no activated ability"
    );
    assert!(
        sunchaser.triggered_abilities.is_empty(),
        "Impetuous Sunchaser has no triggered ability"
    );
    assert!(
        crate::common::statics_besides_must_attack(sunchaser).is_empty(),
        "Impetuous Sunchaser has no static ability besides must-attack"
    );

    // Kuldotha Ringleader: battle cry as one attack trigger, not a `Keyword`.
    let ringleader = face("kuldotha_ringleader");
    assert!(
        ringleader.keywords.is_empty(),
        "battle cry is modelled as a trigger, not a Keyword"
    );
    let [battle_cry] = ringleader.triggered_abilities.as_slice() else {
        panic!("Kuldotha Ringleader has exactly one triggered ability");
    };
    assert!(
        matches!(
            battle_cry.trigger,
            tricerules_cards::primitives::TriggerCondition::WheneverSelfAttacks { .. }
        ),
        "battle cry triggers on attacking: {:?}",
        battle_cry.trigger
    );
    assert!(
        matches!(
            battle_cry.effect.as_slice(),
            [SpellEffectKind::PumpAll {
                power: 1,
                toughness: 0,
                ..
            }]
        ),
        "battle cry pumps +1/+0: {:?}",
        battle_cry.effect
    );
    assert!(
        ringleader.activated_abilities.is_empty(),
        "Kuldotha Ringleader has no activated ability"
    );
}

// ============================================================================
// Family 03: indestructible artifact keywords
// ============================================================================

struct IndestructibleArtifact {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    keywords: &'static [Keyword],
    power_toughness: Option<(i32, i32)>,
    oracle_text_sha256: &'static str,
}

const INDESTRUCTIBLE_ARTIFACTS: &[IndestructibleArtifact] = &[
    IndestructibleArtifact {
        id: "darksteel_relic",
        name: "Darksteel Relic",
        mana_cost: "{0}",
        keywords: &[Keyword::Indestructible],
        power_toughness: None,
        oracle_text_sha256: "455cab482050f80f907cf5d7195406defb9520dfe47c6af154c6974ca53aa449",
    },
    IndestructibleArtifact {
        id: "darksteel_gargoyle",
        name: "Darksteel Gargoyle",
        mana_cost: "{7}",
        keywords: &[Keyword::Flying, Keyword::Indestructible],
        power_toughness: Some((3, 3)),
        oracle_text_sha256: "63483150c5a35b6c878e1d32a7774b9c76f9b818973e07f6cd3eeb4c3973f4b7",
    },
    IndestructibleArtifact {
        id: "darksteel_sentinel",
        name: "Darksteel Sentinel",
        mana_cost: "{6}",
        keywords: &[Keyword::Flash, Keyword::Vigilance, Keyword::Indestructible],
        power_toughness: Some((3, 3)),
        oracle_text_sha256: "23153a9717563946f263ddc2f55264370bcc1bf95be5d8ce2a7cf99fc022755a",
    },
];

#[test]
fn q108_indestructible_artifacts_map_definitions_and_print_only_keyword_lines() {
    for expected in INDESTRUCTIBLE_ARTIFACTS {
        let definition = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("{}: missing", expected.id));
        assert_eq!(definition.name, expected.name, "{}", expected.id);
        let face = face(expected.id);
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            face.keywords.as_slice(),
            expected.keywords,
            "{}: exact printed keyword set",
            expected.id
        );
        assert!(
            face.keywords.contains(&Keyword::Indestructible),
            "{}: prints Indestructible",
            expected.id
        );
        assert_eq!(
            face.power.zip(face.toughness),
            expected.power_toughness,
            "{}: printed body",
            expected.id
        );
        // Every printed line is a keyword line, so nothing else may be authored.
        assert!(
            face.activated_abilities.is_empty(),
            "{}: no activated ability",
            expected.id
        );
        assert!(
            face.triggered_abilities.is_empty(),
            "{}: no triggered ability",
            expected.id
        );
        assert!(
            face.static_abilities.is_empty(),
            "{}: no static ability",
            expected.id
        );
        assert!(
            face.spell_effect.is_empty(),
            "{}: no spell effect",
            expected.id
        );
        // The artifact type is printed on all three; only the creatures carry a body.
        assert!(
            face.types.iter().any(|t| t == "Artifact"),
            "{}: prints the Artifact type",
            expected.id
        );
        assert_eq!(
            face.types.iter().any(|t| t == "Creature"),
            expected.power_toughness.is_some(),
            "{}: creature type matches the printed body",
            expected.id
        );
    }
}

#[test]
fn q108_indestructible_artifacts_have_distinct_printed_keyword_sets() {
    let mut seen: Vec<&[Keyword]> = Vec::new();
    for expected in INDESTRUCTIBLE_ARTIFACTS {
        let keywords = &face(expected.id).keywords;
        assert!(
            !seen.contains(&keywords.as_slice()),
            "{}: keyword set is unique in the cohort",
            expected.id
        );
        seen.push(keywords.as_slice());
    }
}

// ============================================================================
// Shared fingerprint guard
// ============================================================================

#[test]
fn q108_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CYCLING_SPELLS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
    for expected in MUST_ATTACK_CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
    for expected in INDESTRUCTIBLE_ARTIFACTS {
        let row = fingerprint_row(expected.id);
        assert_eq!(
            row[1], expected.name,
            "{}: fingerprint row names the printed card",
            expected.id
        );
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
