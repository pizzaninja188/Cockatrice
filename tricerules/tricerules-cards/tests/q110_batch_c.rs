//! Registry conformance for the queue-v110 `defender activations` family:
//! Shire Scarecrow, Suspicious Bookcase and Battle Rampart.
//!
//! Every name, cost, type line and number below is printed data taken from the pinned Scryfall bulk.
//! Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the refreshed
//! `oracle_fingerprints.tsv`.
//!
//! The shared typed entry is the printed `Defender` keyword, and each member owns exactly one shipped
//! activated ability. The three activations are deliberately three shapes: a once-per-turn any-color
//! mana ability, a mana-plus-tap combat restriction and a tap-only keyword grant.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, CombatRestriction, CombatRestrictionScope, EffectSubject,
    SpellEffectKind,
};
use tricerules_cards::AbilityPresentation;
use tricerules_cards::{registry, Keyword, Layout};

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

fn definition(id: &str) -> &'static tricerules_cards::CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    definition(id).primary_face()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Activation {
    AnyColorManaOncePerTurn,
    MakeTargetUnblockable,
    GrantHaste,
}

struct DefenderActivation {
    id: &'static str,
    name: &'static str,
    face_id: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    activation: Activation,
    oracle_text_sha256: &'static str,
}

const DEFENDER_ACTIVATIONS: &[DefenderActivation] = &[
    DefenderActivation {
        id: "shire_scarecrow",
        name: "Shire Scarecrow",
        face_id: "shire_scarecrow",
        mana_cost: "{2}",
        mana_value: 2,
        types: &["Artifact", "Creature", "Scarecrow"],
        power: 0,
        toughness: 3,
        activation: Activation::AnyColorManaOncePerTurn,
        oracle_text_sha256: "7548f8a45b4f73b6745cf78aac28484f88e7f6cde098d10c420c2904ee72c351",
    },
    DefenderActivation {
        id: "suspicious_bookcase",
        name: "Suspicious Bookcase",
        face_id: "suspicious_bookcase",
        mana_cost: "{2}",
        mana_value: 2,
        types: &["Artifact", "Creature", "Wall"],
        power: 0,
        toughness: 4,
        activation: Activation::MakeTargetUnblockable,
        oracle_text_sha256: "558f2197100eac55f3ee322e7b8e65cabba1075d9e3640c09e62cf2566818b02",
    },
    DefenderActivation {
        id: "battle_rampart",
        name: "Battle Rampart",
        face_id: "battle_rampart",
        mana_cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Wall"],
        power: 1,
        toughness: 3,
        activation: Activation::GrantHaste,
        oracle_text_sha256: "042e36da1dbb98d032ca48f226568edf46549374fbce82c7fb0476fad478f3f0",
    },
];

#[test]
fn q110_defender_activations_map_definitions_and_print_defender_plus_one_activation() {
    for expected in DEFENDER_ACTIVATIONS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: registry id equals slugify(name)",
            expected.id
        );
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.face_id, "{}", expected.id);
        assert_eq!(f.name, expected.name, "{}", expected.id);
        assert_eq!(
            f.mana_cost.to_string(),
            expected.mana_cost,
            "{}: printed cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        assert_eq!(f.types, expected.types, "{}: printed types", expected.id);
        assert_eq!(f.power, Some(expected.power), "{}: power", expected.id);
        assert_eq!(
            f.toughness,
            Some(expected.toughness),
            "{}: toughness",
            expected.id
        );
        assert_eq!(
            f.keywords,
            [Keyword::Defender],
            "{}: the whole printed keyword set is Defender",
            expected.id
        );
        assert!(
            f.protections.is_empty(),
            "{}: no protection is printed",
            expected.id
        );
        assert!(
            f.evasions.is_empty(),
            "{}: no landwalk is printed",
            expected.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: Defender is a keyword, not an authored static",
            expected.id
        );
        assert!(
            f.triggered_abilities.is_empty(),
            "{}: no trigger is printed",
            expected.id
        );
        assert!(
            f.spell_effect.is_empty(),
            "{}: the family is creatures, not spells",
            expected.id
        );
        assert!(
            f.modal_spell.is_none(),
            "{}: the family is not modal",
            expected.id
        );
        assert!(
            f.spell_program.is_none(),
            "{}: the family has no spell program",
            expected.id
        );

        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", expected.id);
        };
        assert_eq!(
            ability.ability_id.as_str(),
            "activated_01",
            "{}",
            expected.id
        );
        assert_eq!(
            ability.source_zone,
            AbilitySourceZone::Battlefield,
            "{}: the activation is a battlefield ability",
            expected.id
        );
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: the activation is printed on line 2",
            expected.id
        );
        match expected.activation {
            Activation::AnyColorManaOncePerTurn => {
                assert!(
                    matches!(
                        ability.costs.as_slice(),
                        [AbilityCost::Mana(mana)] if mana.to_string() == "{1}"
                    ),
                    "{}: printed activation cost {{1}}, got {:?}",
                    expected.id,
                    ability.costs
                );
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::ProduceMana { options, .. }]
                            if options.len() == 5
                    ),
                    "{}: 'one mana of any color' is the five-option producer, got {:?}",
                    expected.id,
                    ability.effect
                );
                assert_eq!(
                    ability.activation_limit,
                    Some(tricerules_cards::primitives::ActivationLimit::PerTurn {
                        max_activations: 1
                    }),
                    "{}: the printed 'Activate only once each turn' is a per-turn limit, not a \
                     per-object lifetime limit",
                    expected.id
                );
                assert!(
                    ability.targeting.is_none(),
                    "{}: the mana ability takes no target",
                    expected.id
                );
            }
            Activation::MakeTargetUnblockable => {
                assert!(
                    matches!(
                        ability.costs.as_slice(),
                        [AbilityCost::Mana(mana), AbilityCost::Tap]
                            if mana.to_string() == "{3}"
                    ),
                    "{}: printed {{3}}, {{T}}, got {:?}",
                    expected.id,
                    ability.costs
                );
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::ApplyCombatRestriction {
                            scope: CombatRestrictionScope::Chosen(_),
                            restriction: CombatRestriction {
                                cant_be_blocked: true,
                                cant_attack: false,
                                cant_block: false,
                                ..
                            },
                        }]
                    ),
                    "{}: the whole effect is the unblockable restriction, got {:?}",
                    expected.id,
                    ability.effect
                );
                assert!(
                    ability.activation_limit.is_none(),
                    "{}: no printed limit",
                    expected.id
                );
                let targeting = ability
                    .targeting
                    .as_ref()
                    .unwrap_or_else(|| panic!("{}: the printed ability targets", expected.id));
                let [group] = targeting.groups.as_slice() else {
                    panic!("{}: exactly one target group", expected.id);
                };
                assert_eq!(
                    (group.min, group.max),
                    (1, 1),
                    "{}: 'Target creature' is one mandatory target",
                    expected.id
                );
                assert!(matches!(
                    &ability.effect[0],
                    SpellEffectKind::ApplyCombatRestriction {
                        scope: CombatRestrictionScope::Chosen(filter),
                        ..
                    } if filter.kind == tricerules_cards::primitives::TargetKind::Creature
                ));
            }
            Activation::GrantHaste => {
                assert!(
                    matches!(ability.costs.as_slice(), [AbilityCost::Tap]),
                    "{}: printed {{T}} only, got {:?}",
                    expected.id,
                    ability.costs
                );
                assert!(
                    matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::GrantKeywords {
                            subject: EffectSubject::Chosen(_),
                            keywords,
                        }] if keywords == &[Keyword::Haste]
                    ),
                    "{}: the whole effect is the haste grant, got {:?}",
                    expected.id,
                    ability.effect
                );
                assert!(
                    ability.activation_limit.is_none(),
                    "{}: no printed limit",
                    expected.id
                );
                let targeting = ability
                    .targeting
                    .as_ref()
                    .unwrap_or_else(|| panic!("{}: the printed ability targets", expected.id));
                let [group] = targeting.groups.as_slice() else {
                    panic!("{}: exactly one target group", expected.id);
                };
                assert_eq!(
                    (group.min, group.max),
                    (1, 1),
                    "{}: 'Target creature' is one mandatory target",
                    expected.id
                );
                assert!(matches!(
                    &ability.effect[0],
                    SpellEffectKind::GrantKeywords {
                        subject: EffectSubject::Chosen(filter),
                        ..
                    } if filter.kind == tricerules_cards::primitives::TargetKind::Creature
                ));
            }
        }
    }
}

#[test]
fn q110_defender_activations_are_one_family_of_three_activation_shapes() {
    let shapes: Vec<Activation> = DEFENDER_ACTIVATIONS
        .iter()
        .map(|card| card.activation)
        .collect();
    assert_eq!(
        shapes,
        vec![
            Activation::AnyColorManaOncePerTurn,
            Activation::MakeTargetUnblockable,
            Activation::GrantHaste,
        ],
        "one mana ability, one restriction and one grant"
    );
    // The defender static is the only keyword on all three, including the artifact creature.
    for expected in DEFENDER_ACTIVATIONS {
        assert_eq!(
            face(expected.id).keywords,
            [Keyword::Defender],
            "{}",
            expected.id
        );
    }
    // Only the Scarecrow's mana ability is limited; a copied limit onto the others would fail here.
    let limited: Vec<&str> = DEFENDER_ACTIVATIONS
        .iter()
        .filter(|card| {
            face(card.id)
                .activated_abilities
                .first()
                .is_some_and(|ability| ability.activation_limit.is_some())
        })
        .map(|card| card.id)
        .collect();
    assert_eq!(limited, vec!["shire_scarecrow"]);
    // The Bookcase's restriction is the one Manifold Key ships; assert the exact primitive path so a
    // future widening of CombatRestriction cannot silently drop a field.
    assert!(matches!(
        face("suspicious_bookcase").activated_abilities[0]
            .effect
            .as_slice(),
        [SpellEffectKind::ApplyCombatRestriction {
            restriction: CombatRestriction {
                cant_be_blocked: true,
                cant_attack: false,
                cant_block: false,
                ..
            },
            ..
        }]
    ));
}

#[test]
fn q110_batch_c_fingerprints_match_the_pinned_oracle_text() {
    for expected in DEFENDER_ACTIVATIONS {
        assert!(
            registry::global().get(expected.id).is_some(),
            "{}: the fingerprint row must describe an implemented card",
            expected.id
        );
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: row names the card", expected.id);
        assert_eq!(
            row[4], expected.oracle_text_sha256,
            "{}: normalized Oracle text fingerprint",
            expected.id
        );
    }
}
