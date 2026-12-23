//! Issue #370 registry conformance for the three retained graveyard-count cost-reduction
//! identities. Chitin Gravestalker, Gargantuan Leech, and Tolarian Terror are complete: every
//! printed clause is covered by an exact recipe, and the cost modifier resolves from the
//! controller's public graveyard at cost determination (CR 601.2f, 404.2).
//!
//! Hollow Marauder (per-opponent discard rider), The Dawning Archaic (graveyard cast
//! permission), Serpent of the Pass (conditional flash permission), and Fugitive Codebreaker
//! (Disguise, #345) stay unretained; their identities keep their existing blockers. Diamond
//! Weapon was completed by #409 and consumes the permanent-card payload proved below; the
//! noncreature-nonland payload still has no retained card consumer.

use tricerules_cards::primitives::{
    Amount, BattlefieldPermanentFilter, CardTypeFilter, Cohort, CohortAggregate, CountExpression,
    QuantityTerm, RelativePlayerSet, SpellCostModifier, ZoneCardFilter,
};
use tricerules_cards::CardRegistry;

fn creature_card_filter() -> ZoneCardFilter {
    ZoneCardFilter {
        card_type: Some(CardTypeFilter::Creature),
        ..ZoneCardFilter::default()
    }
}

fn permanent_card_filter() -> ZoneCardFilter {
    ZoneCardFilter {
        excluded_card_types: vec![CardTypeFilter::Instant, CardTypeFilter::Sorcery],
        ..ZoneCardFilter::default()
    }
}

fn noncreature_nonland_card_filter() -> ZoneCardFilter {
    ZoneCardFilter {
        excluded_card_types: vec![CardTypeFilter::Creature, CardTypeFilter::Land],
        ..ZoneCardFilter::default()
    }
}

fn graveyard_reduction(filter: ZoneCardFilter) -> SpellCostModifier {
    SpellCostModifier::GenericReduction {
        amount: Amount::Count(CountExpression::Cohort {
            cohort: Cohort::Graveyard {
                owners: RelativePlayerSet::Controller,
                filter: Some(filter),
            },
            aggregate: CohortAggregate::Count,
        }),
    }
}

fn registry_with(card: &str) -> Result<CardRegistry, String> {
    CardRegistry::from_chunks_and_tokens(&[card], &[]).map_err(|error| error.to_string())
}

#[test]
fn issue_370_excludes_the_unretained_identities() {
    let registry = tricerules_cards::registry::global();
    for name in [
        "Hollow Marauder",
        "The Dawning Archaic",
        "Serpent of the Pass",
        "Fugitive Codebreaker",
    ] {
        assert_eq!(
            registry.id_for_name(name),
            None,
            "{name} has an unsupported clause and must stay unretained"
        );
    }
}

/// Build one-cost-spell fixture RON around an exact `GenericReduction` amount so the registry
/// proves the unretained recipes' emitted shapes are loadable and keep their filters.
fn reduction_spell_fixture(id: &str, name: &str, amount: &str) -> String {
    format!(
        r#"(id: "{id}", name: "{name}", face_id: "{id}", mana_cost: "{{3}}{{B}}", types: ["Sorcery"],
            cost_modifiers: [GenericReduction(amount: {amount})],
            spell_effect: [GainLife(amount: 1)])"#
    )
}

#[test]
fn issue_370_unretained_recipe_payloads_validate_in_the_registry() {
    let cases = [
        (
            "gy_permanent",
            "Gy Permanent",
            "Count(GraveyardCards(owners: Controller, filter: Some((excluded_card_types: [Instant, Sorcery]))))",
            graveyard_reduction(permanent_card_filter()),
        ),
        (
            "gy_noncreature_nonland",
            "Gy Noncreature Nonland",
            "Count(GraveyardCards(owners: Controller, filter: Some((excluded_card_types: [Creature, Land]))))",
            graveyard_reduction(noncreature_nonland_card_filter()),
        ),
        (
            "gy_artifact_creature",
            "Gy Artifact Creature",
            "Count(GraveyardCards(owners: Controller, filter: Some((any_of: Some([(card_type: Some(Artifact)), (card_type: Some(Creature))])))))",
            graveyard_reduction(ZoneCardFilter {
                any_of: Some(vec![
                    ZoneCardFilter {
                        card_type: Some(CardTypeFilter::Artifact),
                        ..ZoneCardFilter::default()
                    },
                    creature_card_filter(),
                ]),
                ..ZoneCardFilter::default()
            }),
        ),
    ];
    for (id, name, amount, expected) in cases {
        let registry = registry_with(&reduction_spell_fixture(id, name, amount))
            .unwrap_or_else(|error| panic!("{id} payload must be registry-loadable: {error}"));
        assert_eq!(
            registry
                .get(id)
                .expect("fixture registered")
                .primary_face()
                .cost_modifiers
                .as_slice(),
            [expected],
            "{id}"
        );
    }

    let caves_amount = "Count(Affine(constant: 0, terms: [\
        (coefficient: 1, quantity: BattlefieldPermanents(filter: (any_of: None, \
            controllers: Controller, exclude_source: false, \
            matching: (kind: AnyPermanent, required_subtypes: [\"Cave\"])))), \
        (coefficient: 1, quantity: GraveyardCards(owners: Controller, \
            filter: Some((required_subtypes: [\"Cave\"]))))\
        ]))";
    let caves = registry_with(&reduction_spell_fixture(
        "gy_caves",
        "Gy Caves",
        caves_amount,
    ))
    .unwrap_or_else(|error| panic!("Cave affine payload must be registry-loadable: {error}"));
    assert_eq!(
        caves
            .get("gy_caves")
            .expect("fixture registered")
            .primary_face()
            .cost_modifiers
            .as_slice(),
        [SpellCostModifier::GenericReduction {
            amount: Amount::Count(CountExpression::Affine {
                constant: 0,
                terms: vec![
                    QuantityTerm {
                        coefficient: 1,
                        quantity: CountExpression::Cohort {
                            cohort: Cohort::Battlefield(BattlefieldPermanentFilter {
                                any_of: None,
                                controllers: RelativePlayerSet::Controller,
                                exclude_source: false,
                                matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                                    kind: tricerules_cards::primitives::TargetKind::AnyPermanent,
                                    required_subtypes: vec!["Cave".to_string()],
                                    ..tricerules_cards::primitives::ObjectFilter::default()
                                }),
                            }),
                            aggregate: CohortAggregate::Count
                        },
                    },
                    QuantityTerm {
                        coefficient: 1,
                        quantity: CountExpression::Cohort {
                            cohort: Cohort::Graveyard {
                                owners: RelativePlayerSet::Controller,
                                filter: Some(ZoneCardFilter {
                                    required_subtypes: vec!["Cave".to_string()],
                                    ..ZoneCardFilter::default()
                                })
                            },
                            aggregate: CohortAggregate::Count
                        },
                    },
                ],
            }),
        }]
    );
}
