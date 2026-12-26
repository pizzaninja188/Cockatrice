//! Issue #456 registry and presentation conformance for the conditional dual-land mana family.
//!
//! The four identities print exactly `{T}: Add {C}.` followed by
//! `{T}: Add <c1> or <c2>. Activate only if this land entered this turn or if you control a basic
//! land.` in the pinned Scryfall snapshot `27bf3214-1271-490b-bdfe-c0be6c23d02e`; exact-name
//! records and `rulings_uri` responses were fetched 2026-09-20 and none returned rulings. The
//! expectations below are the reviewed printed Oracle behavior and the handwritten Hidden Lair
//! anchor, not a copy of generator output. CR 605.1a / 605.3 (mana abilities and their normal
//! timing), CR 602.5 (activation restrictions), CR 400.7 and 603.6 (source-relative "entered this
//! turn"), and CR 205.4a (basic land supertype) govern the asserted shapes.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::{
    BattlefieldPermanentFilter, GameCondition, PermanentEventFilter,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, ActivatedAbilityDef, CardFace, ManaAmount, RelativePlayerSet,
};

type ManaOption = (u32, u32, u32, u32, u32, u32);

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing reviewed card {id}"))
        .primary_face()
}

fn mana_options(ability: &ActivatedAbilityDef) -> Vec<ManaOption> {
    ability
        .mana_options()
        .expect("generated mana ability publishes typed options")
        .iter()
        .map(|option: &ManaAmount| (option.w, option.u, option.b, option.r, option.g, option.c))
        .collect()
}

/// The exact Hidden Lair condition shape: the source's own entry this turn (any controller,
/// source-only event filter) or a basic land controlled by the activating player.
fn hidden_lair_condition() -> GameCondition {
    GameCondition::AnyOf(vec![
        GameCondition::Quantity {
            count: tricerules_cards::primitives::CountExpression::PermanentsEnteredThisTurn {
                controllers: RelativePlayerSet::All,
                filter: Box::new(PermanentEventFilter {
                    source_only: true,
                    ..PermanentEventFilter::default()
                }),
            },
            min: Some(1),
            max: None,
        },
        GameCondition::Quantity {
            count: tricerules_cards::primitives::CountExpression::Cohort {
                cohort: tricerules_cards::primitives::Cohort::Battlefield(
                    BattlefieldPermanentFilter {
                        any_of: None,
                        controllers: RelativePlayerSet::Controller,
                        exclude_source: false,
                        matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                            kind: tricerules_cards::primitives::TargetKind::AnyPermanent,
                            permanent_types: vec![
                                tricerules_cards::primitives::PermanentTypeFilter::Land,
                            ],
                            required_supertypes: vec!["Basic".into()],
                            ..tricerules_cards::primitives::ObjectFilter::default()
                        }),
                    },
                ),
                aggregate: tricerules_cards::primitives::CohortAggregate::Count,
            },
            min: Some(1),
            max: None,
        },
    ])
}

fn assert_colorless_mana_ability(ability: &ActivatedAbilityDef, card_id: &str) {
    assert_eq!(ability.ability_id.as_str(), "activated_01", "{card_id}");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1]),
        "{card_id}"
    );
    assert_eq!(ability.costs, [AbilityCost::Tap], "{card_id}");
    assert_eq!(mana_options(ability), [(0, 0, 0, 0, 0, 1)], "{card_id}");
}

#[test]
fn issue_456_hidden_lair_keeps_its_handwritten_definition() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name("Hidden Lair"), Some("hidden_lair"));
    FaceExpectation {
        id: "hidden_lair",
        name: "Hidden Lair",
        face_id: "hidden_lair",
        mana_cost: "",
        types: &["Land"],
        keywords: &[],
        power_toughness: None,
    }
    .check();

    let hidden_lair = face("hidden_lair");
    let [mana, pair] = hidden_lair.activated_abilities.as_slice() else {
        panic!("Hidden Lair keeps its two handwritten activated abilities");
    };
    assert_colorless_mana_ability(mana, "hidden_lair");
    assert_eq!(pair.ability_id.as_str(), "activated_02");
    assert_eq!(pair.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(
        mana_options(pair),
        [(0, 1, 0, 0, 0, 0), (0, 0, 1, 0, 0, 0)],
        "Hidden Lair keeps its `{{U}}` then `{{B}}` printed option order"
    );
    assert_eq!(
        pair.conditions,
        [hidden_lair_condition()],
        "the generated family must mirror this exact handwritten condition shape"
    );
}
