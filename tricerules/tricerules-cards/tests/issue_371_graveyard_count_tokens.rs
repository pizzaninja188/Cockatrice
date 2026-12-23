//! Issue #371 registry conformance for the eight retained graveyard-count token identities.
//!
//! Each card is generated from one exact typed recipe: public graveyard card counts (CR 404.2)
//! feed `CountExpression::GraveyardCards`, inclusive thresholds bound the same quantity through
//! `GameCondition::Quantity`, the printed "instead" substitution uses the shipped
//! mandatory `FirstApplicable` branch over the face cast snapshot (CR 601.2/608.2), and the
//! activated/triggered surfaces keep their printed timing and costs. Broodspinner, the ninth
//! identity, shipped with #364's distinct-card-types aggregate on the same quantity.

use tricerules_cards::primitives::{
    CardProgram, CardTypeFilter, Cohort, CohortAggregate, CountExpression, PlayerRecipient,
    ZoneCardFilter,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, AbilitySourceZone, Amount, CastTriggerPlayer, Color,
    ManaCost, RelativePlayerSet, SpellEffectKind, TriggerCondition,
};

fn creature_filter() -> ZoneCardFilter {
    ZoneCardFilter {
        card_type: Some(CardTypeFilter::Creature),
        ..ZoneCardFilter::default()
    }
}

fn artifact_or_creature_filter() -> ZoneCardFilter {
    ZoneCardFilter {
        any_of: Some(vec![
            ZoneCardFilter {
                card_type: Some(CardTypeFilter::Artifact),
                ..ZoneCardFilter::default()
            },
            creature_filter(),
        ]),
        ..ZoneCardFilter::default()
    }
}

fn graveyard_count(filter: ZoneCardFilter) -> Amount {
    Amount::Count(tricerules_cards::primitives::CountExpression::Cohort {
        cohort: tricerules_cards::primitives::Cohort::Graveyard {
            owners: RelativePlayerSet::Controller,
            filter: Some(filter),
        },
        aggregate: tricerules_cards::primitives::CohortAggregate::Count,
    })
}

fn create_tokens(token: &str, count: Amount, tapped: bool) -> SpellEffectKind {
    SpellEffectKind::CreateTokens {
        token: token.into(),
        count,
        who: PlayerRecipient::Controller,
        tapped,
        sacrifice_timing: None,
        power_toughness: None,
    }
}

#[test]
fn issue_364_broodspinner_counts_distinct_card_types_for_its_tokens() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name("Broodspinner"), Some("broodspinner"));
    let face = registry
        .get("broodspinner")
        .expect("Broodspinner")
        .primary_face();
    assert_eq!(face.mana_cost.to_string(), "{B}{G}");
    assert_eq!(face.power.zip(face.toughness), Some((2, 3)));
    assert_eq!(face.keywords, [tricerules_cards::Keyword::Reach]);
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("one activated ability");
    };
    assert!(matches!(
        ability.costs.as_slice(),
        [AbilityCost::Mana(mana), AbilityCost::Tap, AbilityCost::SacrificeSelf]
            if mana.to_string() == "{4}{B}{G}"
    ));
    assert_eq!(
        ability.effect,
        [create_tokens(
            "insect_bg_1_1_flying",
            Amount::Count(CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: None
                },
                aggregate: CohortAggregate::DistinctCardTypes
            }),
            false,
        )]
    );
}

#[test]
fn issue_371_lluwen_and_morcant_payloads_are_exact() {
    let registry = tricerules_cards::registry::global();

    let lluwen = registry
        .get("lluwen,_imperfect_naturalist")
        .expect("Lluwen, Imperfect Naturalist")
        .primary_face();
    let activated = &lluwen.activated_abilities[0];
    assert_eq!(
        activated.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        activated.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}{B/G}{B/G}{B/G}").expect("printed hybrid cost")),
            AbilityCost::Tap,
            AbilityCost::DiscardCard {
                filter: CardTypeFilter::Land,
            },
        ]
    );
    assert_eq!(
        activated.effect,
        [create_tokens(
            "worm_bg_1_1",
            graveyard_count(ZoneCardFilter {
                card_type: Some(CardTypeFilter::Land),
                ..ZoneCardFilter::default()
            }),
            false,
        )]
    );
    let etb = &lluwen.triggered_abilities[0];
    assert_eq!(etb.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(etb.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(etb.effect.is_empty());
    let expected: CardProgram = ron::from_str(
        r#"(body: (steps: [
            (id: "mill_four", bind: ["milled"], input: None,
                kind: Perform(Mill(count: 4, who: Controller))),
            (id: "choose_creature_or_land", bind: [], input: Some("milled"),
                kind: Perform(ChooseCard(
                    source: CardResultCohort(players: Controller),
                    filter: (any_of: Some([
                        (card_type: Some(Creature)),
                        (card_type: Some(Land)),
                    ])),
                    destination: LibraryTop,
                    optional: true,
                )))
        ], yields: []), target_bindings: [])"#,
    )
    .expect("the exact Lluwen ETB program is valid RON");
    assert_eq!(etb.program.as_ref(), Some(&expected));

    let morcant = registry
        .get("morcants_eyes")
        .expect("Morcant's Eyes")
        .primary_face();
    let upkeep = &morcant.triggered_abilities[0];
    assert_eq!(
        upkeep.trigger,
        TriggerCondition::AtBeginningOfUpkeep {
            player: CastTriggerPlayer::Controller,
        }
    );
    assert_eq!(
        upkeep.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let sacrifice = &morcant.activated_abilities[0];
    assert_eq!(
        sacrifice.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(sacrifice.source_zone, AbilitySourceZone::Battlefield);
    assert_eq!(
        sacrifice.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{4}{G}{G}").expect("printed mana cost")),
            AbilityCost::SacrificeSelf,
        ]
    );
    assert_eq!(
        sacrifice.timing,
        tricerules_cards::ActivationTiming::SorcerySpeed
    );
    assert_eq!(
        sacrifice.effect,
        [create_tokens(
            "elf_bg_2_2",
            graveyard_count(ZoneCardFilter {
                required_subtypes: vec!["Elf".into()],
                ..ZoneCardFilter::default()
            }),
            false,
        )]
    );
}

#[test]
fn issue_371_tokens_are_registered_with_exact_characteristics() {
    let registry = tricerules_cards::registry::global();
    for (id, name, types, supertypes, colors, stats, keywords) in [
        (
            "insect_g_1_1",
            "Insect",
            vec!["Creature", "Insect"],
            vec![],
            vec![Color::Green],
            (1, 1),
            vec![],
        ),
        (
            "worm_bg_1_1",
            "Worm",
            vec!["Creature", "Worm"],
            vec![],
            vec![Color::Black, Color::Green],
            (1, 1),
            vec![],
        ),
        (
            "elf_bg_2_2",
            "Elf",
            vec!["Creature", "Elf"],
            vec![],
            vec![Color::Black, Color::Green],
            (2, 2),
            vec![],
        ),
        (
            "rat_b_1_1",
            "Rat",
            vec!["Creature", "Rat"],
            vec![],
            vec![Color::Black],
            (1, 1),
            vec![],
        ),
        (
            "horror_b_2_2",
            "Horror",
            vec!["Creature", "Horror"],
            vec![],
            vec![Color::Black],
            (2, 2),
            vec![],
        ),
        (
            "scion_of_the_deep",
            "Scion of the Deep",
            vec!["Creature", "Octopus"],
            vec!["Legendary"],
            vec![Color::Blue],
            (8, 8),
            vec![],
        ),
    ] {
        assert!(registry.is_token(id), "{id} must be a token identity");
        let token = registry
            .get(id)
            .unwrap_or_else(|| panic!("missing token {id}"));
        assert_eq!(token.primary_face().name, name);
        assert_eq!(token.primary_face().types, types);
        assert_eq!(token.primary_face().supertypes, supertypes);
        assert_eq!(token.primary_face().colors_override, Some(colors));
        assert_eq!(
            token
                .primary_face()
                .power
                .zip(token.primary_face().toughness),
            Some(stats)
        );
        assert_eq!(token.primary_face().keywords, keywords);
    }

    // The printed Rat has no combat restriction, so the existing can't-block identity stays
    // unused by this cohort.
    let rat = registry.get("rat_b_1_1").expect("Rat token").primary_face();
    assert!(rat.static_abilities.is_empty());
    // The reusable Villain identity is shared rather than duplicated.
    assert!(registry.is_token("villain_b_2_1_menace"));

    // Guard the shared graveyard filter shape used by the Aatchik recipe against drift.
    let counted = graveyard_count(artifact_or_creature_filter());
    let Amount::Count(tricerules_cards::primitives::CountExpression::Cohort {
        cohort: tricerules_cards::primitives::Cohort::Graveyard { filter, .. },
        aggregate: tricerules_cards::primitives::CohortAggregate::Count,
    }) = counted
    else {
        panic!("Aatchik must count graveyard cards");
    };
    assert_eq!(
        filter
            .as_ref()
            .and_then(|f| f.any_of.as_ref())
            .map(Vec::len),
        Some(2)
    );
}
