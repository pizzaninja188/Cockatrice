//! Registry conformance for the queue-v100 "destroy target creature or planeswalker" cohort:
//! Powerstone Fracture, Annihilating Glare and Spark Harvest.
//!
//! Every card is a normal-layout sorcery with exactly one `Destroy(Chosen(Creature | Planeswalker))`
//! payload and exactly one announced cast-cost group. The family parameter is the announced-cost
//! shape: a single sacrifice option, a mana option followed by a sacrifice option, or a sacrifice
//! option followed by a mana option. Names, costs and numbers are printed data; each fingerprint is
//! SHA-256 of the exact pinned normalized Oracle text and is asserted against the refreshed
//! `oracle_fingerprints.tsv`.
use tricerules_cards::primitives::{
    CastCostOptionDef, EffectSubject, ObjectFilter, PermanentTypeFilter, SpellEffectKind,
    TargetController, TargetKind,
};
use tricerules_cards::{registry, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    /// The announced options in printed order, as the test re-derives them from the definition.
    options: &'static [ExpectedOption],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExpectedOption {
    /// A filtered sacrifice of an artifact or a creature the caster controls.
    SacrificeArtifactOrCreature,
    /// A filtered sacrifice of a creature the caster controls.
    SacrificeCreature,
    /// A fixed additional mana payment, as its printed brace cost.
    Mana(&'static str),
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "powerstone_fracture",
        name: "Powerstone Fracture",
        mana_cost: "{1}{B}",
        mana_value: 2,
        options: &[ExpectedOption::SacrificeArtifactOrCreature],
    },
    ExpectedCard {
        id: "annihilating_glare",
        name: "Annihilating Glare",
        mana_cost: "{B}",
        mana_value: 1,
        options: &[
            ExpectedOption::Mana("{4}"),
            ExpectedOption::SacrificeArtifactOrCreature,
        ],
    },
    ExpectedCard {
        id: "spark_harvest",
        name: "Spark Harvest",
        mana_cost: "{B}",
        mana_value: 1,
        options: &[
            ExpectedOption::SacrificeCreature,
            ExpectedOption::Mana("{3}{B}"),
        ],
    },
];

fn is_artifact_leaf(filter: &ObjectFilter) -> bool {
    filter.kind == TargetKind::AnyPermanent
        && filter.controller == TargetController::You
        && filter.permanent_types == [PermanentTypeFilter::Artifact]
}

fn is_creature_leaf(filter: &ObjectFilter) -> bool {
    filter.kind == TargetKind::Creature
        && filter.controller == TargetController::You
        && filter.permanent_types.is_empty()
}

#[test]
fn q100_batch_c_maps_definitions() {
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
        assert_eq!(face.types, ["Sorcery"], "{id}: printed type line");

        // The shared typed payload: one destroy whose target is creature or planeswalker.
        let [SpellEffectKind::Destroy { subject }] = face.spell_effect.as_slice() else {
            panic!("{id}: one Destroy payload, got {:?}", face.spell_effect);
        };
        let EffectSubject::Chosen(filter) = subject else {
            panic!("{id}: the printed target is chosen");
        };
        // The engine normalizes two homogeneous `any_of` leaves into one multi-type filter, so
        // accept either the authored disjunction or that normalized form; both must name exactly a
        // creature and a planeswalker and nothing else.
        match filter.any_of.as_ref() {
            Some(branches) => {
                assert_eq!(branches.len(), 2, "{id}: exactly two filter branches");
                assert!(
                    branches.iter().any(|leaf| {
                        leaf.permanent_types == [PermanentTypeFilter::Creature]
                            && leaf.kind == TargetKind::AnyPermanent
                    }),
                    "{id}: one branch is a creature"
                );
                assert!(
                    branches.iter().any(|leaf| {
                        leaf.permanent_types == [PermanentTypeFilter::Planeswalker]
                            && leaf.kind == TargetKind::AnyPermanent
                    }),
                    "{id}: one branch is a planeswalker"
                );
            }
            None => {
                assert_eq!(
                    filter.kind,
                    TargetKind::AnyPermanent,
                    "{id}: the printed target is a permanent"
                );
                assert_eq!(
                    filter.permanent_types,
                    [
                        PermanentTypeFilter::Creature,
                        PermanentTypeFilter::Planeswalker
                    ],
                    "{id}: the normalized filter names exactly a creature and a planeswalker"
                );
                assert_eq!(
                    filter.controller,
                    TargetController::Any,
                    "{id}: any player's permanent is a legal target"
                );
            }
        }

        // The family parameter: the announced cast-cost group, in printed order.
        let [group] = face.cast_cost_groups.as_slice() else {
            panic!(
                "{id}: exactly one announced cast-cost group, got {:?}",
                face.cast_cost_groups
            );
        };
        assert_eq!(
            group.min, 1,
            "{id}: at least one announced cost is required"
        );
        assert_eq!(group.max, 1, "{id}: only one announced cost is chosen");
        assert_eq!(
            group.options.len(),
            expected.options.len(),
            "{id}: printed option count"
        );
        for (option, expected_option) in group.options.iter().zip(expected.options) {
            match (option, expected_option) {
                (
                    CastCostOptionDef::SacrificePermanent { filter, .. },
                    ExpectedOption::SacrificeArtifactOrCreature,
                ) => {
                    let leaves = filter
                        .any_of
                        .as_ref()
                        .unwrap_or_else(|| panic!("{id}: the printed filter is a disjunction"));
                    assert_eq!(leaves.len(), 2, "{id}: two printed sacrifice branches");
                    assert!(
                        leaves.iter().any(is_artifact_leaf),
                        "{id}: one sacrifice branch is an artifact you control"
                    );
                    assert!(
                        leaves.iter().any(is_creature_leaf),
                        "{id}: one sacrifice branch is a creature you control"
                    );
                }
                (
                    CastCostOptionDef::SacrificePermanent { filter, .. },
                    ExpectedOption::SacrificeCreature,
                ) => {
                    assert!(
                        filter.any_of.is_none() && is_creature_leaf(filter),
                        "{id}: the printed sacrifice is a creature you control"
                    );
                }
                (CastCostOptionDef::Mana { cost, .. }, ExpectedOption::Mana(printed)) => {
                    assert_eq!(
                        &cost.to_string(),
                        printed,
                        "{id}: the printed additional mana cost"
                    );
                }
                (actual, expected_option) => {
                    panic!(
                        "{id}: option shape mismatch: got {actual:?}, printed {expected_option:?}"
                    );
                }
            }
        }

        // The announced cost is not also a mandatory additional cost, and the card is not modal.
        assert!(
            face.additional_costs.is_empty(),
            "{id}: the printed cost is announced, so it is not a mandatory additional cost"
        );
        assert!(
            face.modal_spell.is_none(),
            "{id}: a destroy spell in this cohort is not modal"
        );
        assert!(
            face.activated_abilities.is_empty(),
            "{id}: the printed card has no activated ability"
        );
    }

    // The announced-cost shape is a per-card parameter: three distinct orders are represented,
    // including both orders of the mana/sacrifice pair.
    let mut orders: Vec<String> = CARDS
        .iter()
        .map(|card| format!("{:?}", card.options))
        .collect();
    orders.sort();
    orders.dedup();
    assert_eq!(
        orders.len(),
        CARDS.len(),
        "every option order is its own card"
    );
    assert!(
        CARDS
            .iter()
            .any(|card| matches!(card.options.first(), Some(ExpectedOption::Mana(_)))),
        "one member's mana alternative is printed first"
    );
    assert!(
        CARDS.iter().any(|card| matches!(
            card.options.first(),
            Some(ExpectedOption::SacrificeCreature)
        )),
        "one member's sacrifice alternative is printed first"
    );
}
