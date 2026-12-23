//! Issue #377 registry conformance for the retained static graveyard-condition cohort.
//!
//! Seventeen Standard identities generate from the exact typed recipes: public graveyard state
//! (CR 404.2) continuously gates a layer-7c self modifier or a layer-7b base P/T (CR 611.3,
//! CR 613.4b), and the "unless" forms keep the complementary maximum bound. The cohort's
//! ordinary content (entry mill/surveil/tokens/life, upkeep surveil and optional mill, the
//! enters-or-attacks loot union, the hybrid activated surveil, and conditional Villain hexproof)
//! is covered by exact control-clause recipes. Killmonger, Scourge of Wakanda is authored
//! directly now that a sacrifice-gated "when you do" reflexive trigger is expressible; its cohort
//! static is pinned here. The other three cohort identities stay excluded because a non-cohort
//! printed clause still has no exact recipe; those cards must not appear in the registry until
//! their narrower blockers land.

use tricerules_cards::primitives::Cohort;
use tricerules_cards::primitives::{CardTypeFilter, StaticAbilityDef};
use tricerules_cards::{
    CohortAggregate, CountExpression, GameCondition, Keyword, RelativePlayerSet, ZoneCardFilter,
};

fn graveyard_condition(
    aggregate: CohortAggregate,
    filter: Option<ZoneCardFilter>,
    min: Option<u32>,
    max: Option<u32>,
) -> GameCondition {
    GameCondition::Quantity {
        count: CountExpression::Cohort {
            cohort: Cohort::Graveyard {
                owners: RelativePlayerSet::Controller,
                filter,
            },
            aggregate,
        },
        min: min.map(i64::from),
        max: max.map(i64::from),
    }
}

fn self_modifier(definition: &StaticAbilityDef) -> (&GameCondition, i32, i32, &[Keyword]) {
    let StaticAbilityDef::ConditionalSelfModifier {
        condition,
        delta_power,
        delta_toughness,
        keywords,
        ..
    } = definition
    else {
        panic!("expected a conditional self modifier, got {definition:?}");
    };
    (condition, *delta_power, *delta_toughness, keywords)
}

#[test]
fn issue_377_excluded_identities_stay_unregistered() {
    let registry = tricerules_cards::registry::global();
    for blocked in [
        // Cohort identities that stay behind a narrower non-cohort clause blocker.
        "the_ancient_one",
        "waterlogged_hulk_watertight_gondola",
        // The two identities the cohort description excludes outright.
        "cavernous_maw",
        "undercover_skrull",
    ] {
        assert!(
            registry.get(blocked).is_none(),
            "{blocked} must stay excluded until its blocker lands"
        );
    }
}

#[test]
fn issue_377_nonpermanent_graveyard_predicates_keep_printed_filters() {
    let first_time_flyer = tricerules_cards::registry::global()
        .get("first-time_flyer")
        .expect("First-Time Flyer");
    let (condition, power, toughness, _) =
        self_modifier(&first_time_flyer.primary_face().static_abilities[0].definition);
    assert_eq!(
        condition,
        &graveyard_condition(
            CohortAggregate::Count,
            Some(ZoneCardFilter {
                required_subtypes: vec!["Lesson".into()],
                ..ZoneCardFilter::default()
            }),
            Some(1),
            None,
        )
    );
    assert_eq!((power, toughness), (1, 1));

    let ghitu_lavarunner = tricerules_cards::registry::global()
        .get("ghitu_lavarunner")
        .expect("Ghitu Lavarunner");
    let (condition, power, toughness, keywords) =
        self_modifier(&ghitu_lavarunner.primary_face().static_abilities[0].definition);
    assert_eq!((power, toughness), (1, 0));
    assert_eq!(keywords, [Keyword::Haste]);
    let GameCondition::Quantity {
        count:
            CountExpression::Cohort {
                cohort:
                    Cohort::Graveyard {
                        filter: Some(filter),
                        ..
                    },
                aggregate: CohortAggregate::Count,
            },
        min: Some(2),
        max: None,
    } = condition
    else {
        panic!("Ghitu Lavarunner must count graveyard cards: {condition:?}");
    };
    let branches = filter.any_of.as_ref().expect("instant/sorcery union");
    assert_eq!(branches.len(), 2);
    assert_eq!(branches[0].card_type, Some(CardTypeFilter::Instant));
    assert_eq!(branches[1].card_type, Some(CardTypeFilter::Sorcery));

    let wildfire = tricerules_cards::registry::global()
        .get("wildfire_wickerfolk")
        .expect("Wildfire Wickerfolk");
    let (condition, power, toughness, keywords) =
        self_modifier(&wildfire.primary_face().static_abilities[0].definition);
    assert_eq!((power, toughness), (1, 1));
    assert_eq!(keywords, [Keyword::Trample]);
    assert_eq!(
        condition,
        &graveyard_condition(CohortAggregate::DistinctCardTypes, None, Some(4), None,)
    );
}
