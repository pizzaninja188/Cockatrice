//! Registry and presentation conformance for issue #351.
//!
//! The eight generated Standard identities must register with their complete typed payloads:
//! CR 611.2a/514.2/702.17 the +2/+2 reach pump with untap; CR 611.2a/702.7 the +3/+0 reach and
//! first-strike pump; CR 508.1/603.2/119.3 the defending-player attack drain; CR 603.2/115.9b the
//! Repartee instant-or-sorcery cast trigger; CR 602.1/702.17 the activated reach grant; CR
//! 602.1/509.1b/208 the power-bounded unblockable activation; CR 603.6a/611.3 the source-excluding
//! mass -2/-2; and CR 604.1/611.3 the live control-an-artifact self modifier.

use tricerules_cards::primitives::{
    BattlefieldPermanentFilter, CardTypeFilter, CreatureScopeFilter, EffectSubject, GameCondition,
    RelativePlayerSet, SpellCastFilter, StaticAbilityDef, TypeLineAddition,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, Amount, CastTriggerPlayer, Color, CounterKind, Keyword,
    ManaCost, PermanentTypeFilter, SpellEffectKind, TriggerCondition,
};

#[test]
fn issue_351_lecturing_scornmage_keeps_the_targeted_repartee() {
    let definition = tricerules_cards::registry::global()
        .get("lecturing_scornmage")
        .expect("Lecturing Scornmage");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{B}");
    assert_eq!(face.types, ["Creature", "Human", "Warlock"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(1)));
    assert_eq!(face.colors(), vec![Color::Black]);
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Lecturing Scornmage must have exactly one triggered ability");
    };
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverPlayerCastsSpell {
            caster: CastTriggerPlayer::Controller,
            filter: SpellCastFilter {
                card_type: Some(CardTypeFilter::InstantOrSorcery),
                targeted_permanent_type: Some(PermanentTypeFilter::Creature),
                ..SpellCastFilter::default()
            },
            ordinal: None,
            ordinal_scope: Default::default(),
        }
    );
    assert!(!ability.may);
    assert!(ability.targeting.is_none());
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    );
}

#[test]
fn issue_351_frog_butler_keeps_deathtouch_mana_and_reach() {
    let definition = tricerules_cards::registry::global()
        .get("frog_butler")
        .expect("Frog Butler");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{1}{G}");
    assert_eq!(face.types, ["Creature", "Frog", "Spirit"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(1)));
    assert_eq!(face.colors(), vec![Color::Green]);
    assert_eq!(face.keywords, [Keyword::Deathtouch]);
    let [mana, reach] = face.activated_abilities.as_slice() else {
        panic!("Frog Butler must keep its mana ability and gain the reach grant");
    };
    assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert!(mana
        .effect
        .iter()
        .any(|effect| matches!(effect, SpellEffectKind::ProduceMana { .. })));
    assert_eq!(
        reach.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        reach.costs,
        [AbilityCost::Mana(
            ManaCost::parse("{2}").expect("valid cost")
        )]
    );
    assert_eq!(
        reach.effect,
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords: vec![Keyword::Reach],
        }]
    );
    assert!(reach.targeting.is_none());
}

#[test]
fn issue_351_shefet_archfiend_keeps_flying_cycling_and_the_sweep() {
    let definition = tricerules_cards::registry::global()
        .get("shefet_archfiend")
        .expect("Shefet Archfiend");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{5}{B}{B}");
    assert_eq!(face.types, ["Creature", "Demon"]);
    assert_eq!((face.power, face.toughness), (Some(5), Some(5)));
    assert_eq!(face.colors(), vec![Color::Black]);
    assert_eq!(face.keywords, [Keyword::Flying]);
    let [cycling] = face.activated_abilities.as_slice() else {
        panic!("Shefet Archfiend must keep exactly the Cycling activation");
    };
    assert_eq!(
        cycling.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").expect("valid cost")),
            AbilityCost::DiscardSelf,
        ]
    );
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Shefet Archfiend must have exactly one triggered ability");
    };
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!ability.may);
    assert!(ability.targeting.is_none());
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::PumpAll {
            filter: CreatureScopeFilter {
                exclude_self: true,
                ..CreatureScopeFilter::default()
            },
            power: -2,
            toughness: -2,
            scale: None,
        }]
    );
}

#[test]
fn issue_351_gravblade_heavy_keeps_the_artifact_condition() {
    let definition = tricerules_cards::registry::global()
        .get("gravblade_heavy")
        .expect("Gravblade Heavy");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{B}");
    assert_eq!(face.types, ["Creature", "Human", "Soldier"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(4)));
    assert_eq!(face.colors(), vec![Color::Black]);
    assert!(face.keywords.is_empty());
    let [modifier] = face.static_abilities.as_slice() else {
        panic!("Gravblade Heavy must have exactly one static ability");
    };
    assert_eq!(
        modifier.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        modifier.definition,
        StaticAbilityDef::ConditionalSelfModifier {
            condition: GameCondition::Quantity {
                count: tricerules_cards::primitives::CountExpression::Cohort {
                    cohort: tricerules_cards::primitives::Cohort::Battlefield(
                        BattlefieldPermanentFilter {
                            any_of: None,
                            controllers: RelativePlayerSet::Controller,
                            exclude_source: false,
                            matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                                kind: tricerules_cards::primitives::TargetKind::AnyPermanent,
                                permanent_types: vec![
                                    tricerules_cards::primitives::PermanentTypeFilter::Artifact
                                ],
                                ..tricerules_cards::primitives::ObjectFilter::default()
                            }),
                        }
                    ),
                    aggregate: tricerules_cards::primitives::CohortAggregate::Count
                },
                min: Some(1),
                max: None
            },
            remove_creature: false,
            set_types: None,
            add_types: TypeLineAddition::default(),
            base_power: None,
            base_toughness: None,
            delta_power: 1,
            delta_toughness: 0,
            keywords: vec![Keyword::Deathtouch],
            activated_abilities: Vec::new(),
            triggered_abilities: Vec::new(),
            can_attack_as_though_without_defender: false,
        }
    );
}
