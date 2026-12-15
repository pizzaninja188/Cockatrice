use tricerules_cards::primitives::{
    Amount, BattlefieldCreatureCountFilter, CountExpression, EffectSubject, Keyword, ObjectFilter,
    PlayerRecipient, PtScale, PtScaleBasis, RelativePlayerSet, SpellEffectKind, TargetKind,
    TriggerCondition, ZoneCardFilter,
};
use tricerules_cards::primitives::{Cohort, CohortAggregate};

fn creature_target() -> ObjectFilter {
    ObjectFilter {
        kind: TargetKind::Creature,
        ..ObjectFilter::default()
    }
}

#[test]
fn issue_84_cards_have_complete_oracle_characteristics_and_shared_amounts() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana_cost, types, power, toughness) in [
        (
            "aerial_assault",
            "Aerial Assault",
            "{2}{W}",
            &["Sorcery"][..],
            None,
            None,
        ),
        (
            "growth_cycle",
            "Growth Cycle",
            "{1}{G}",
            &["Instant"][..],
            None,
            None,
        ),
        (
            "lavakin_brawler",
            "Lavakin Brawler",
            "{3}{R}",
            &["Creature", "Elemental", "Warrior"][..],
            Some(2),
            Some(4),
        ),
        (
            "undead_servant",
            "Undead Servant",
            "{3}{B}",
            &["Creature", "Zombie"][..],
            Some(3),
            Some(2),
        ),
    ] {
        let definition = registry
            .get(id)
            .unwrap_or_else(|| panic!("missing Issue #84 card {id}"));
        assert_eq!(definition.name, name, "{id}");
        let face = definition.primary_face();
        assert_eq!(face.mana_cost.to_string(), mana_cost, "{id}");
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            types,
            "{id}"
        );
        assert_eq!(face.power, power, "{id}");
        assert_eq!(face.toughness, toughness, "{id}");
    }

    let aerial = registry.get("aerial_assault").unwrap().primary_face();
    assert_eq!(
        aerial.spell_effect,
        [
            SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                    kind: TargetKind::Creature,
                    tapped: Some(true),
                    ..ObjectFilter::default()
                })),
            },
            SpellEffectKind::GainLife {
                amount: Amount::Count(CountExpression::BattlefieldCreatures {
                    filter: BattlefieldCreatureCountFilter {
                        controllers: RelativePlayerSet::Controller,
                        exclude_source: false,
                        matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                            kind: tricerules_cards::primitives::TargetKind::Creature,
                            required_keywords: vec![Keyword::Flying],
                            ..tricerules_cards::primitives::ObjectFilter::default()
                        }),
                    },
                }),
                who: tricerules_cards::primitives::PlayerRecipient::Controller,
            },
        ]
    );

    let growth = registry.get("growth_cycle").unwrap().primary_face();
    let same_growths = CountExpression::Cohort {
        cohort: Cohort::Graveyard {
            owners: RelativePlayerSet::Controller,
            filter: Some(ZoneCardFilter {
                exact_name: Some("Growth Cycle".into()),
                ..ZoneCardFilter::default()
            }),
        },
        aggregate: CohortAggregate::Count,
    };
    assert_eq!(
        growth.spell_effect,
        [SpellEffectKind::PumpTarget {
            power: 3,
            toughness: 3,
            scale: Some(PtScale {
                basis: PtScaleBasis::Amount(Amount::Count(same_growths)),
                power_per_unit: 2,
                toughness_per_unit: 2,
            }),
            subject: EffectSubject::Chosen(Box::new(creature_target())),
        }]
    );

    let brawler = registry.get("lavakin_brawler").unwrap().primary_face();
    assert_eq!(brawler.triggered_abilities.len(), 1);
    assert_eq!(
        brawler.triggered_abilities[0].trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    assert_eq!(
        brawler.triggered_abilities[0].effect,
        [SpellEffectKind::PumpTarget {
            power: 0,
            toughness: 0,
            scale: Some(PtScale {
                basis: PtScaleBasis::Amount(Amount::Count(CountExpression::BattlefieldCreatures {
                    filter: BattlefieldCreatureCountFilter {
                        controllers: RelativePlayerSet::Controller,
                        exclude_source: false,
                        matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                            kind: tricerules_cards::primitives::TargetKind::Creature,
                            required_subtypes: vec!["Elemental".into()],
                            ..tricerules_cards::primitives::ObjectFilter::default()
                        }),
                    },
                },)),
                power_per_unit: 1,
                toughness_per_unit: 0,
            }),
            subject: EffectSubject::Source,
        }]
    );

    let servant = registry.get("undead_servant").unwrap().primary_face();
    assert_eq!(servant.triggered_abilities.len(), 1);
    assert_eq!(
        servant.triggered_abilities[0].trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert_eq!(
        servant.triggered_abilities[0].effect,
        [SpellEffectKind::CreateTokens {
            token: "zombie_b_2_2".into(),
            count: Amount::Count(CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: Some(ZoneCardFilter {
                        exact_name: Some("Undead Servant".into()),
                        ..ZoneCardFilter::default()
                    })
                },
                aggregate: CohortAggregate::Count
            }),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }]
    );
}
