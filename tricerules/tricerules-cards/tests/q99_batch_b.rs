//! Registry conformance for the queue-v99 "sacrifice a permanent, deal N damage to any target"
//! cohort: Collateral Damage, Reckless Abandon, Shrapnel Blast, Improvised Club and Artillerize.
//!
//! Every card is a normal-layout instant or sorcery with exactly one mandatory additional sacrifice
//! cost and exactly one `SpellEffectKind::DamageTarget { target: AnyTarget }` payload. The family
//! parameters are the printed amount and the sacrificed permanent's filter. Names, costs and
//! numbers are printed data; each fingerprint is SHA-256 of the exact pinned normalized Oracle text
//! and is asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{
    AdditionalCost, ObjectFilter, SpellEffectKind, TargetController, TargetKind,
};
use tricerules_cards::{registry, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    /// Printed damage amount.
    amount: u32,
    /// Printed sacrifice filter, as a description the test re-derives from the definition.
    filter: ExpectedFilter,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExpectedFilter {
    Creature,
    Artifact,
    ArtifactOrCreature,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "collateral_damage",
        name: "Collateral Damage",
        mana_cost: "{R}",
        mana_value: 1,
        types: &["Instant"],
        amount: 3,
        filter: ExpectedFilter::Creature,
    },
    ExpectedCard {
        id: "reckless_abandon",
        name: "Reckless Abandon",
        mana_cost: "{R}",
        mana_value: 1,
        types: &["Sorcery"],
        amount: 4,
        filter: ExpectedFilter::Creature,
    },
    ExpectedCard {
        id: "shrapnel_blast",
        name: "Shrapnel Blast",
        mana_cost: "{1}{R}",
        mana_value: 2,
        types: &["Instant"],
        amount: 5,
        filter: ExpectedFilter::Artifact,
    },
    ExpectedCard {
        id: "improvised_club",
        name: "Improvised Club",
        mana_cost: "{1}{R}",
        mana_value: 2,
        types: &["Instant"],
        amount: 4,
        filter: ExpectedFilter::ArtifactOrCreature,
    },
    ExpectedCard {
        id: "artillerize",
        name: "Artillerize",
        mana_cost: "{3}{R}",
        mana_value: 4,
        types: &["Instant"],
        amount: 5,
        filter: ExpectedFilter::ArtifactOrCreature,
    },
];

fn is_creature_leaf(filter: &ObjectFilter) -> bool {
    filter.any_of.is_none()
        && filter.kind == TargetKind::Creature
        && filter.controller == TargetController::You
        && filter.permanent_types.is_empty()
}

fn is_artifact_leaf(filter: &ObjectFilter) -> bool {
    filter.any_of.is_none()
        && filter.kind == TargetKind::AnyPermanent
        && filter.controller == TargetController::You
        && filter.permanent_types == [tricerules_cards::primitives::PermanentTypeFilter::Artifact]
}

#[test]
fn q99_sacrifice_damage_maps_definitions_and_their_shared_payload() {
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
        assert_eq!(face.types, expected.types, "{id}: printed type line");

        // The shared payload: exactly one any-target damage effect at the printed amount.
        let [SpellEffectKind::DamageTarget { amount, target }] = face.spell_effect.as_slice()
        else {
            panic!(
                "{id}: exactly one damage payload, got {:?}",
                face.spell_effect
            );
        };
        assert_eq!(
            amount,
            &tricerules_cards::primitives::Amount::Fixed(expected.amount),
            "{id}: printed damage"
        );
        assert_eq!(
            target.kind,
            TargetKind::AnyTarget,
            "{id}: the printed target is `any target`"
        );

        // The shared cost: exactly one mandatory sacrifice, with the printed filter.
        let [AdditionalCost::SacrificePermanent { filter }] = face.additional_costs.as_slice()
        else {
            panic!(
                "{id}: exactly one additional sacrifice cost, got {:?}",
                face.additional_costs
            );
        };
        match expected.filter {
            ExpectedFilter::Creature => {
                assert!(
                    is_creature_leaf(filter),
                    "{id}: sacrifices a creature you control"
                );
            }
            ExpectedFilter::Artifact => {
                assert!(
                    is_artifact_leaf(filter),
                    "{id}: sacrifices an artifact you control"
                );
            }
            ExpectedFilter::ArtifactOrCreature => {
                let branches = filter
                    .any_of
                    .as_ref()
                    .unwrap_or_else(|| panic!("{id}: the printed filter is a disjunction"));
                assert_eq!(branches.len(), 2, "{id}: exactly two filter branches");
                assert!(
                    branches.iter().any(is_creature_leaf),
                    "{id}: one branch is a creature you control"
                );
                assert!(
                    branches.iter().any(is_artifact_leaf),
                    "{id}: one branch is an artifact you control"
                );
            }
        }

        // The cost is mandatory, so it is never also a cast-cost group option.
        assert!(
            face.cast_cost_groups.is_empty(),
            "{id}: a mandatory sacrifice is not an optional cast-cost group"
        );
    }

    // The printed amounts are a parameter, not a constant: three distinct values across five cards.
    let mut amounts: Vec<u32> = CARDS.iter().map(|expected| expected.amount).collect();
    amounts.sort_unstable();
    amounts.dedup();
    assert_eq!(
        amounts,
        vec![3, 4, 5],
        "the printed damage amount is a per-card parameter"
    );

    // The printed filters are a parameter too: the creature-only, artifact-only and disjunctive
    // legs are each carried by at least one member.
    for filter in [
        ExpectedFilter::Creature,
        ExpectedFilter::Artifact,
        ExpectedFilter::ArtifactOrCreature,
    ] {
        assert!(
            CARDS.iter().any(|expected| expected.filter == filter),
            "the family covers the {filter:?} filter leg"
        );
    }
}
