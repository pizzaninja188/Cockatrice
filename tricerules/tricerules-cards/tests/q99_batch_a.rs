//! Registry conformance for the queue-v99 threshold cohort: Nimble Mongoose, Seton's Scout,
//! Werebear and Nantuko Calmer.
//!
//! Every card is a normal-layout creature whose printed characteristics are the Threshold ability
//! word — a layer-7 `ConditionalSelfModifier(GraveyardAggregate(min 7))` — plus one independent
//! typed rider: Shroud, Reach, a `{T}: Add {G}` mana ability, or the `{G}, {T}, Sacrifice this
//! creature: Destroy target enchantment` activation. Names, costs, bodies and numbers are printed
//! data; each fingerprint is SHA-256 of the exact pinned normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{
    AbilityCost, GameCondition, SpellEffectKind, StaticAbilityDef, TargetKind,
};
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
    /// The printed threshold bonus.
    delta: (i64, i64),
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy)]
enum ExpectedRider {
    Shroud,
    Reach,
    ManaAbility { green: u32 },
    SacrificeDestroyEnchantment,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "nimble_mongoose",
        name: "Nimble Mongoose",
        mana_cost: "{G}",
        mana_value: 1,
        power: 1,
        toughness: 1,
        types: &["Creature", "Mongoose"],
        rider: ExpectedRider::Shroud,
        delta: (2, 2),
        oracle_text_sha256: "e7c424321954fb191c0eff74fcca76d9398b9c92b792c8b8c43cfee37fa5ef49",
    },
    ExpectedCard {
        id: "setons_scout",
        name: "Seton's Scout",
        mana_cost: "{1}{G}",
        mana_value: 2,
        power: 2,
        toughness: 1,
        types: &["Creature", "Centaur", "Druid", "Scout", "Archer"],
        rider: ExpectedRider::Reach,
        delta: (2, 2),
        oracle_text_sha256: "7be20b8e21a8b7ca78b63c5360e5298bd28b317b971375df6c6b8fbbe8bc5097",
    },
    ExpectedCard {
        id: "werebear",
        name: "Werebear",
        mana_cost: "{1}{G}",
        mana_value: 2,
        power: 1,
        toughness: 1,
        types: &["Creature", "Human", "Bear", "Druid"],
        rider: ExpectedRider::ManaAbility { green: 1 },
        delta: (3, 3),
        oracle_text_sha256: "6ab4e4b0fcff7d7ea1c172edc42704174954a6e9ce13270bf10ba497c93b389d",
    },
    ExpectedCard {
        id: "nantuko_calmer",
        name: "Nantuko Calmer",
        mana_cost: "{2}{G}{G}",
        mana_value: 4,
        power: 2,
        toughness: 3,
        types: &["Creature", "Insect", "Druid"],
        rider: ExpectedRider::SacrificeDestroyEnchantment,
        delta: (1, 1),
        oracle_text_sha256: "a322dde4491d9fcc5a70a4adfe4fa6576e5fb6e0bc183a3ae15b910b762a301a",
    },
];

/// The one shared typed entry: a live layer-7 self-modifier gated on the controller's graveyard
/// reaching seven cards.
fn threshold_static(face: &tricerules_cards::CardFace) -> &StaticAbilityDef {
    let statics: Vec<&StaticAbilityDef> = face
        .static_abilities
        .iter()
        .map(|ability| &ability.definition)
        .collect();
    assert_eq!(statics.len(), 1, "exactly one static ability");
    statics[0]
}

#[test]
fn q99_threshold_maps_definitions_and_their_shared_static() {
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

        // The shared typed entry, which is the family's stable shape.
        match threshold_static(face) {
            StaticAbilityDef::ConditionalSelfModifier {
                condition,
                delta_power,
                delta_toughness,
                ..
            } => {
                assert_eq!(
                    condition,
                    &GameCondition::Quantity {
                        count: tricerules_cards::primitives::CountExpression::Cohort {
                            cohort: tricerules_cards::primitives::Cohort::Graveyard {
                                owners: tricerules_cards::primitives::RelativePlayerSet::Controller,
                                filter: None,
                            },
                            aggregate: tricerules_cards::primitives::CohortAggregate::Count,
                        },
                        min: Some(7),
                        max: None,
                    },
                    "{id}: threshold counts the controller's graveyard at seven"
                );
                assert_eq!(
                    (*delta_power, *delta_toughness),
                    (expected.delta.0 as i32, expected.delta.1 as i32),
                    "{id}: printed threshold bonus"
                );
            }
            other => panic!("{id}: expected a conditional self-modifier, got {other:?}"),
        }

        // The one rider, as its own typed entry, and never leaked into the shared static.
        match expected.rider {
            ExpectedRider::Shroud => {
                assert_eq!(face.keywords, [Keyword::Shroud], "{id}: printed Shroud");
                assert!(face.activated_abilities.is_empty(), "{id}: no ability");
                assert!(face.triggered_abilities.is_empty(), "{id}: no trigger");
            }
            ExpectedRider::Reach => {
                assert_eq!(face.keywords, [Keyword::Reach], "{id}: printed Reach");
                assert!(face.activated_abilities.is_empty(), "{id}: no ability");
                assert!(face.triggered_abilities.is_empty(), "{id}: no trigger");
            }
            ExpectedRider::ManaAbility { green } => {
                assert!(face.keywords.is_empty(), "{id}: no printed keyword");
                let [ability] = face.activated_abilities.as_slice() else {
                    panic!("{id}: exactly one activated ability");
                };
                assert_eq!(
                    ability.costs,
                    vec![AbilityCost::Tap],
                    "{id}: `{{T}}` is the whole cost"
                );
                assert_eq!(
                    ability.effect,
                    vec![SpellEffectKind::ProduceMana {
                        options: vec![tricerules_cards::primitives::ManaAmount {
                            g: green,
                            ..Default::default()
                        }],
                        commander_color_identity: false,
                        conditional: None,
                        restriction: None,
                    }],
                    "{id}: produces exactly one green mana"
                );
            }
            ExpectedRider::SacrificeDestroyEnchantment => {
                assert!(face.keywords.is_empty(), "{id}: no printed keyword");
                let [ability] = face.activated_abilities.as_slice() else {
                    panic!("{id}: exactly one activated ability");
                };
                assert_eq!(
                    ability.costs,
                    vec![
                        AbilityCost::Mana(tricerules_cards::ManaCost::parse("{G}").unwrap()),
                        AbilityCost::Tap,
                        AbilityCost::SacrificeSelf,
                    ],
                    "{id}: `{{G}}, {{T}}, Sacrifice this creature` in printed order"
                );
                assert_eq!(
                    ability.effect,
                    vec![SpellEffectKind::Destroy {
                        subject: tricerules_cards::primitives::EffectSubject::Chosen(Box::new(
                            tricerules_cards::primitives::ObjectFilter {
                                kind: TargetKind::AnyPermanent,
                                permanent_types: vec![
                                    tricerules_cards::primitives::PermanentTypeFilter::Enchantment
                                ],
                                ..Default::default()
                            }
                        )),
                    }],
                    "{id}: destroys a target enchantment only"
                );
            }
        }
    }

    // The threshold bonus is a printed parameter, not a constant: the family spans three distinct
    // deltas, and Mongoose and Seton's Scout deliberately share one.
    let mut deltas: Vec<(i64, i64)> = CARDS.iter().map(|expected| expected.delta).collect();
    deltas.sort_unstable();
    deltas.dedup();
    assert_eq!(
        deltas,
        vec![(1, 1), (2, 2), (3, 3)],
        "the printed threshold bonus is a per-card parameter"
    );
}

#[test]
fn q99_threshold_fingerprints_match_the_pinned_oracle_text() {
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
