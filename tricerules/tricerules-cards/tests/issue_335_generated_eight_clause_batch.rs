//! Registry and presentation conformance for issue #335.
//!
//! The eight generated Standard identities must register with their complete typed payloads:
//! CR 508/119.3 the attack trigger whose each-opponent life loss excludes its controller;
//! CR 603.6c/119.3 the dies gain-two-life trigger; CR 603.6a the self-or-other creature entry
//! trigger with the source included; CR 701.13/115 the mandatory creature-or-enchantment exile;
//! CR 603.6a the land's own entry gain-two-life trigger; CR 604.1/611.3/613.1f layer 6 the
//! counter-filtered trample anthem; CR 603.6a/611.2a the Landfall self pump; and CR 602.2/701.9
//! the {1}{U}, {T} draw-then-discard loot activation.

use crate::common::draw_discard_program::{
    assert_ability_draw_discard_steps, AuthoredDrawDiscardExpectation, AuthoredDrawDiscardOrder,
};
use tricerules_cards::primitives::{
    CreatureScopeController, CreatureScopeFilter, EffectSubject, ObjectFilter,
    PermanentEventFilter, PermanentTypeFilter, PlayerRecipient, StaticAbilityDef,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, Amount, CastTriggerPlayer, Color, CounterKind, Keyword,
    ManaCost, SpellEffectKind, TriggerCondition,
};

#[test]
fn issue_335_drix_fatemaker_keeps_its_warp_counter_and_counter_filtered_anthem() {
    let definition = tricerules_cards::registry::global()
        .get("drix_fatemaker")
        .expect("Drix Fatemaker");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{G}");
    assert_eq!(
        face.warp_cost.as_ref().map(ToString::to_string),
        Some("{1}{G}".to_string())
    );
    assert_eq!(face.types, ["Creature", "Drix", "Wizard"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(2)));
    assert_eq!(face.colors(), vec![Color::Green]);
    assert!(
        face.keywords.is_empty(),
        "Warp is a face cast-method cost, not a battlefield keyword"
    );
    assert!(face.activated_abilities.is_empty());

    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("Drix Fatemaker must keep exactly one ETB trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        trigger.effect,
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Chosen(Box::new(ObjectFilter::default_creature())),
        }]
    );
    let targeting = trigger.targeting.as_ref().expect("Drix ETB target group");
    let [group] = targeting.groups.as_slice() else {
        panic!("Drix Fatemaker must own exactly one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(
        crate::common::compiled_legacy_target_prompt(&trigger.effect, Some(targeting), 0),
        "Choose target creature"
    );
    assert_eq!(group.effect_indices, [0]);

    let [anthem] = face.static_abilities.as_slice() else {
        panic!("Drix Fatemaker must own exactly one static ability");
    };
    assert_eq!(
        anthem.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        anthem.definition,
        StaticAbilityDef::AnthemKeyword {
            filter: CreatureScopeFilter {
                controller: Some(CreatureScopeController::YouControl),
                matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                    kind: tricerules_cards::primitives::TargetKind::Creature,
                    required_counter: Some(CounterKind::PlusOnePlusOne),
                    ..Default::default()
                }),
                ..CreatureScopeFilter::default()
            },
            condition: None,
            keyword: Keyword::Trample,
        }
    );
}

#[test]
fn issue_335_attercop_keeps_reach_deathtouch_and_landfall_pump() {
    let definition = tricerules_cards::registry::global()
        .get("attercop")
        .expect("Attercop");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{1}{G}");
    assert_eq!(face.types, ["Creature", "Spider"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(1)));
    assert_eq!(face.colors(), vec![Color::Green]);
    assert_eq!(face.keywords, [Keyword::Reach, Keyword::Deathtouch]);
    assert!(face.activated_abilities.is_empty());
    assert!(face.static_abilities.is_empty());

    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Attercop must have exactly one triggered ability");
    };
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverPermanentEntersBattlefield {
            controller: CastTriggerPlayer::Controller,
            filter: PermanentEventFilter {
                permanent_type: Some(PermanentTypeFilter::Land),
                ..PermanentEventFilter::default()
            },
            creature_filter: None,
            cardinality: tricerules_cards::primitives::ZoneEventCardinality::EachObject,
        }
    );
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );
    assert!(ability.targeting.is_none());
    assert!(!ability.may);
}

#[test]
fn issue_335_strix_lookout_keeps_flying_vigilance_and_tap_loot() {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get("strix_lookout").expect("Strix Lookout");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{1}{U}");
    assert_eq!(face.types, ["Creature", "Bird"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(2)));
    assert_eq!(face.colors(), vec![Color::Blue]);
    assert_eq!(face.keywords, [Keyword::Flying, Keyword::Vigilance]);
    assert!(face.triggered_abilities.is_empty());
    assert!(face.static_abilities.is_empty());

    let [ability] = face.activated_abilities.as_slice() else {
        panic!("Strix Lookout must have exactly one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}{U}").expect("fixed mana cost")),
            AbilityCost::Tap,
        ]
    );
    assert!(ability.effect.is_empty() && ability.program.is_some());
    assert!(ability.targeting.is_none());
    assert_ability_draw_discard_steps(
        registry,
        "strix_lookout",
        &face.face_id,
        &ability.ability_id,
        AuthoredDrawDiscardExpectation {
            first_instruction: 0,
            trailing_instructions: 0,
            who: PlayerRecipient::Controller,
            draw_count: 1,
            discard_count: 1,
            order: AuthoredDrawDiscardOrder::DrawThenDiscard,
        },
    );
}
