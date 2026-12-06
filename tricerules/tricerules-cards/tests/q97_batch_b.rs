//! Registry conformance for the queue-v97 controller-wide one-shot pump cohort and the
//! must-attack rider cohort.
//!
//! Module 1 covers the five "creatures you control get +N/+M until end of turn" instants and
//! sorceries, each with one printed rider; module 2 covers the three "attacks each combat if able"
//! creatures, each with one printed rider. Names, costs and numbers are printed data; each
//! fingerprint is SHA-256 of the exact pinned normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{
    CardTypeFilter, CastTriggerPlayer, CreatureScopeController, EffectSubject, PermanentTypeFilter,
    RelativePlayerSet, SpellCostModifier, SpellEffectKind, StaticAbilityDef,
};
use tricerules_cards::{
    registry, AbilityCost, AbilityPresentation, AbilitySourceZone, CardFace, Keyword, Layout,
    ManaCost, SpellKeyword, TriggerCondition,
};

fn face(id: &str) -> &'static CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

/// `id` is `slugify(name)`; `face_id` folds every non-alphanumeric run to one underscore.
fn expected_face_id(id: &str) -> String {
    id.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

fn assert_common_identity(id: &str, name: &str, mana: &str, types: &[&str], mana_value: u32) {
    let definition = registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"));
    assert_eq!(definition.layout, Layout::Normal, "{id}");
    assert_eq!(definition.name, name, "{id}");
    assert_eq!(registry::global().id_for_name(name), Some(id), "{id}");
    let f = definition.primary_face();
    assert_eq!(f.face_id.as_str(), expected_face_id(id), "{id}: face id");
    assert_eq!(f.name, name, "{id}: name");
    assert_eq!(f.mana_cost.to_string(), mana, "{id}: printed cost");
    assert_eq!(
        f.mana_cost.mana_value(),
        mana_value,
        "{id}: printed mana value"
    );
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        types,
        "{id}: types"
    );
}

// ── 01 Team-pump riders ──────────────────────────────────────────────────

/// How one member's printed rider is typed, so a reviewer can see the destination of the second
/// clause rather than only the shared payload.
enum Rider {
    AffinityArtifacts,
    AffinityCats,
    Flashback(&'static str),
    Cascade,
    Convoke,
}

struct PumpCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    card_type: &'static str,
    mana_value: u32,
    power: i32,
    toughness: i32,
    rider: Rider,
    fingerprint: &'static str,
}

const PUMPS: &[PumpCase] = &[
    PumpCase {
        id: "plated_onslaught",
        name: "Plated Onslaught",
        mana: "{3}{W}{W}",
        card_type: "Instant",
        mana_value: 5,
        power: 2,
        toughness: 1,
        rider: Rider::AffinityArtifacts,
        fingerprint: "271dfcdc9d3e1308bca1d2798568342414fb8a437ba09e6729797da0ed41a5be",
    },
    PumpCase {
        id: "claws_out",
        name: "Claws Out",
        mana: "{3}{W}{W}",
        card_type: "Instant",
        mana_value: 5,
        power: 2,
        toughness: 2,
        rider: Rider::AffinityCats,
        fingerprint: "89b3e383287afff61022fa8c8c7150672c6cfc48659cdc52d58204b03e89c55e",
    },
    PumpCase {
        id: "rally_the_peasants",
        name: "Rally the Peasants",
        mana: "{2}{W}",
        card_type: "Instant",
        mana_value: 3,
        power: 2,
        toughness: 0,
        rider: Rider::Flashback("{2}{R}"),
        fingerprint: "249cc3be2d35ee503a876fac198f9dfcc2ecdab87d213a48d16624f02bdce321",
    },
    PumpCase {
        id: "violent_outburst",
        name: "Violent Outburst",
        mana: "{1}{R}{G}",
        card_type: "Instant",
        mana_value: 3,
        power: 1,
        toughness: 0,
        rider: Rider::Cascade,
        fingerprint: "9d172644ac539c35270c97bc11480bf82f439f1e1a6b749693f0600c961ff81e",
    },
    PumpCase {
        id: "overwhelm",
        name: "Overwhelm",
        mana: "{5}{G}{G}",
        card_type: "Sorcery",
        mana_value: 7,
        power: 3,
        toughness: 3,
        rider: Rider::Convoke,
        fingerprint: "d89f3ab14fc465d827a9fb7be12d41b935f2bce5d06c9a148b452cd1af17f5ee",
    },
];

#[test]
fn q97_team_pump_maps_the_shared_payload_and_each_printed_rider() {
    for case in PUMPS {
        let id = case.id;
        assert_common_identity(id, case.name, case.mana, &[case.card_type], case.mana_value);
        let f = face(id);
        assert!(f.targeting.is_none(), "{id}: the pump is untargeted");
        assert!(f.activated_abilities.is_empty(), "{id}: no activation");
        let [SpellEffectKind::PumpAll {
            filter,
            power,
            toughness,
            scale: None,
        }] = f.spell_effect.as_slice()
        else {
            panic!("{id}: exactly one untargeted PumpAll payload");
        };
        assert_eq!(*power, case.power, "{id}: printed power delta");
        assert_eq!(*toughness, case.toughness, "{id}: printed toughness delta");
        assert_eq!(
            filter.controller,
            Some(CreatureScopeController::YouControl),
            "{id}: the pump is controller-scoped"
        );
        assert!(
            !filter.exclude_self,
            "{id}: the card itself is not a creature"
        );

        match case.rider {
            Rider::AffinityArtifacts => {
                let [SpellCostModifier::BattlefieldCountGenericReduction {
                    amount_per_match,
                    filter,
                    ..
                }] = f.cost_modifiers.as_slice()
                else {
                    panic!("{id}: exactly one counted generic reduction");
                };
                assert_eq!(*amount_per_match, 1, "{id}: one generic per artifact");
                assert_eq!(
                    filter.controllers,
                    RelativePlayerSet::Controller,
                    "{id}: only artifacts its controller controls reduce the cost"
                );
                assert_eq!(
                    filter.matching.permanent_types,
                    vec![PermanentTypeFilter::Artifact],
                    "{id}: the counting class is exactly Artifact"
                );
                assert!(
                    f.keywords.is_empty() && f.spell_keywords.is_empty(),
                    "{id}: the artifact version prints no keyword"
                );
            }
            Rider::AffinityCats => {
                let [SpellCostModifier::BattlefieldCountGenericReduction {
                    amount_per_match,
                    filter,
                    ..
                }] = f.cost_modifiers.as_slice()
                else {
                    panic!("{id}: exactly one counted generic reduction");
                };
                assert_eq!(*amount_per_match, 1, "{id}: one generic per Cat");
                assert_eq!(
                    filter.controllers,
                    RelativePlayerSet::Controller,
                    "{id}: only Cats its controller controls reduce the cost"
                );
                assert_eq!(
                    filter
                        .matching
                        .required_subtypes
                        .iter()
                        .map(String::as_str)
                        .collect::<Vec<_>>(),
                    vec!["Cat"],
                    "{id}: the counting class is exactly Cat"
                );
                assert!(
                    f.keywords.is_empty() && f.spell_keywords.is_empty(),
                    "{id}: the Cat version prints no keyword"
                );
            }
            Rider::Flashback(cost) => {
                assert!(f.cost_modifiers.is_empty(), "{id}: no cost modifier");
                assert_eq!(
                    f.flashback_cost.as_ref().map(ToString::to_string),
                    Some(cost.to_string()),
                    "{id}: printed flashback cost"
                );
                assert!(
                    f.keywords.is_empty() && f.spell_keywords.is_empty(),
                    "{id}: the flashback version prints no keyword"
                );
            }
            Rider::Cascade => {
                assert!(f.cost_modifiers.is_empty(), "{id}: no cost modifier");
                assert!(f.flashback_cost.is_none(), "{id}: no flashback");
                assert!(f.keywords.is_empty(), "{id}: cascade is a spell keyword");
                assert_eq!(
                    f.spell_keywords,
                    vec![SpellKeyword::Cascade],
                    "{id}: printed cascade as a spell keyword"
                );
            }
            Rider::Convoke => {
                assert!(f.cost_modifiers.is_empty(), "{id}: no cost modifier");
                assert!(f.flashback_cost.is_none(), "{id}: no flashback");
                assert!(
                    f.spell_keywords.is_empty(),
                    "{id}: convoke is not a spell keyword"
                );
                assert_eq!(
                    f.keywords,
                    vec![Keyword::Convoke],
                    "{id}: printed convoke as a keyword"
                );
            }
        }
    }
}

#[test]
fn q97_team_pump_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let rows: Vec<(&str, &str, &str)> = PUMPS
        .iter()
        .map(|case| (case.id, case.name, case.fingerprint))
        .chain(
            ATTACKS
                .iter()
                .map(|case| (case.id, case.name, case.fingerprint)),
        )
        .collect();
    for (id, name, fingerprint) in rows {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], expected_face_id(id));
        assert_eq!(fields[4], fingerprint, "fingerprint drift for {id}");
    }
}

// ── 02 Must-attack riders ────────────────────────────────────────────────

enum AttackRider {
    Cycling(&'static str),
    Prowess,
    Madness(&'static str),
}

struct AttackCase {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: (i32, i32),
    mana_value: u32,
    rider: AttackRider,
    fingerprint: &'static str,
}

const ATTACKS: &[AttackCase] = &[
    AttackCase {
        id: "monstrous_carabid",
        name: "Monstrous Carabid",
        mana: "{3}{B}{R}",
        types: &["Creature", "Insect"],
        body: (4, 4),
        mana_value: 5,
        rider: AttackRider::Cycling("{B/R}"),
        fingerprint: "8b59a57c51c613b3adc756fbef0041cb8f1152b4427623e450dcdfe9785cf6f4",
    },
    AttackCase {
        id: "mage-ring_bully",
        name: "Mage-Ring Bully",
        mana: "{1}{R}",
        types: &["Creature", "Human", "Warrior"],
        body: (2, 2),
        mana_value: 2,
        rider: AttackRider::Prowess,
        fingerprint: "6d824a5007fa9e30b65e8ef43ea638ce5465ce60e5912341e0d4d027d9e97952",
    },
    AttackCase {
        id: "insatiable_gorgers",
        name: "Insatiable Gorgers",
        mana: "{2}{R}{R}",
        types: &["Creature", "Vampire", "Berserker"],
        body: (5, 3),
        mana_value: 4,
        rider: AttackRider::Madness("{3}{R}"),
        fingerprint: "6026b8145ab7f4a74e1a1c250e3dbf86891bad5937f9cc1cc837351381d6fff0",
    },
];

#[test]
fn q97_must_attack_maps_the_printed_requirement_and_each_rider() {
    for case in ATTACKS {
        let id = case.id;
        assert_common_identity(id, case.name, case.mana, case.types, case.mana_value);
        let f = face(id);
        assert!(
            crate::common::has_printed_must_attack(f),
            "{id}: CR 508.1d printed 'attacks each combat if able'"
        );
        assert_eq!(
            (f.power, f.toughness),
            (Some(case.body.0), Some(case.body.1)),
            "{id}: printed body"
        );
        assert!(f.spell_effect.is_empty(), "{id}: not a spell");
        assert!(f.targeting.is_none(), "{id}: no target");
        assert!(
            !f.activated_abilities.is_empty() || !matches!(case.rider, AttackRider::Cycling(_)),
            "{id}: the cycling member prints an activation"
        );
        assert!(f.cost_modifiers.is_empty(), "{id}: no cost modifier");
        assert!(f.keywords.is_empty(), "{id}: no printed keyword");

        match case.rider {
            AttackRider::Cycling(cost) => {
                assert!(f.triggered_abilities.is_empty(), "{id}: no trigger");
                assert!(
                    crate::common::statics_besides_must_attack(f).is_empty(),
                    "{id}: no static ability"
                );
                let [ability] = f.activated_abilities.as_slice() else {
                    panic!("{id}: exactly one activated ability");
                };
                assert!(
                    ability.presentation != AbilityPresentation::Fallback,
                    "{id}"
                );
                assert_eq!(
                    ability.source_zone,
                    AbilitySourceZone::Hand,
                    "{id}: cycling is a hand-zone ability"
                );
                assert_eq!(ability.effect.len(), 1, "{id}: one effect");
                assert_eq!(
                    ability.effect,
                    vec![SpellEffectKind::Draw {
                        who: Default::default(),
                        count: 1.into()
                    }],
                    "{id}: cycling draws one"
                );
                assert_eq!(
                    ability.costs[0],
                    AbilityCost::Mana(ManaCost::parse(cost).expect("printed hybrid cost")),
                    "{id}: printed hybrid cycling cost"
                );
            }
            AttackRider::Prowess => {
                assert!(f.activated_abilities.is_empty(), "{id}: no activation");
                assert!(
                    crate::common::statics_besides_must_attack(f).is_empty(),
                    "{id}: no static ability"
                );
                let [ability] = f.triggered_abilities.as_slice() else {
                    panic!("{id}: exactly one trigger");
                };
                let TriggerCondition::WheneverPlayerCastsSpell { caster, filter, .. } =
                    &ability.trigger
                else {
                    panic!("{id}: prowess is a cast trigger")
                };
                assert_eq!(
                    *caster,
                    CastTriggerPlayer::Controller,
                    "{id}: prowess watches only its controller's casts"
                );
                assert_eq!(
                    filter.card_type,
                    Some(CardTypeFilter::Noncreature),
                    "{id}: CR 702.108a: prowess triggers only on a NONCREATURE spell"
                );
                assert_eq!(
                    ability.effect,
                    vec![SpellEffectKind::PumpTarget {
                        power: 1,
                        toughness: 1,
                        subject: EffectSubject::Source,
                        scale: Default::default(),
                    }],
                    "{id}: prowess pumps the source by +1/+1"
                );
            }
            AttackRider::Madness(cost) => {
                assert!(f.activated_abilities.is_empty(), "{id}: no activation");
                assert!(f.triggered_abilities.is_empty(), "{id}: no trigger");
                let [ability] = crate::common::statics_besides_must_attack(f)[..] else {
                    panic!("{id}: exactly one static ability");
                };
                assert_eq!(
                    ability.definition,
                    StaticAbilityDef::Madness {
                        cost: ManaCost::parse(cost).expect("printed madness cost")
                    },
                    "{id}: printed madness cost"
                );
            }
        }
    }
}
