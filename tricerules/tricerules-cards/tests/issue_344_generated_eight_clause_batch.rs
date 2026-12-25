//! Registry and presentation conformance for issue #344.
//!
//! The eight generated Standard identities must register with their complete typed payloads:
//! CR 603.2/121 the controller's second-spell cast counter; CR 603.6a/611.2a the landfall +1/+0
//! self pump; CR 701.6/701.9 the unrestricted counter followed by the loot; CR 701.9/121 the
//! discard-then-draw-two; CR 301.5/701.3/111.10a the Equipment Ally token and self-attachment;
//! CR 614.1c/122/508.1 the conditional Raid entry counter; CR 603.6/508.1/120 the intervening Raid
//! damage trigger; and CR 603.6/701.14/115.1 the Aura fight with its up-to-one target.

use tricerules_cards::primitives::{
    CastTriggerPlayer, EffectSubject, GameCondition, ObjectFilter, PermanentEventFilter,
    PermanentTypeFilter, RelativePlayerSet, SpellEffectKind, StaticAbilityDef, TargetController,
    TargetKind,
};
use tricerules_cards::{AbilityPresentation, Amount, Color, Keyword, TriggerCondition};

#[test]
fn issue_344_icecave_crasher_keeps_trample_and_landfall() {
    let definition = tricerules_cards::registry::global()
        .get("icecave_crasher")
        .expect("Icecave Crasher");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{G}");
    assert_eq!(face.types, ["Creature", "Beast"]);
    assert_eq!((face.power, face.toughness), (Some(4), Some(4)));
    assert_eq!(face.colors(), vec![Color::Green]);
    assert_eq!(face.keywords, [Keyword::Trample]);
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Icecave Crasher must have exactly one triggered ability");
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
    assert!(!ability.may);
    assert!(ability.targeting.is_none());
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );
}

#[test]
fn issue_344_kyoshi_battle_fan_creates_and_attaches_an_ally() {
    let definition = tricerules_cards::registry::global()
        .get("kyoshi_battle_fan")
        .expect("Kyoshi Battle Fan");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{2}");
    assert_eq!(face.types, ["Artifact", "Equipment"]);
    assert_eq!(face.colors(), Vec::<Color>::new());

    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("Kyoshi Battle Fan must have exactly one triggered ability");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!trigger.may);
    assert!(trigger.targeting.is_none());
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(trigger.effect.is_empty());
    let program = trigger
        .program
        .as_ref()
        .expect("Kyoshi's completed token cohort must feed its typed receipt consumer");
    let expected: tricerules_cards::CardProgram = ron::from_str(
        r#"(body: (steps: [
            (id: "create_tokens", bind: ["created_tokens"], input: None,
                kind: Perform(CreateTokens(token: "ally_w_1_1", count: 1,
                    who: Controller, tapped: false, sacrifice_timing: None))),
            (id: "attach_created_tokens", bind: [], input: Some("created_tokens"),
                kind: Perform(AttachEquipment(
                    equipment: Source, creature: PreviousEffectObjects))),
        ], yields: []), target_bindings: [])"#,
    )
    .expect("the authored Kyoshi receipt Program parses");
    assert_eq!(program, &expected);

    let [modifier] = face.static_abilities.as_slice() else {
        panic!("Kyoshi Battle Fan must keep the equipped-creature modifier");
    };
    assert_eq!(
        modifier.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(
        matches!(
            &modifier.definition,
            StaticAbilityDef::AttachedModifier {
                delta_power: 1,
                delta_toughness: 0,
                ..
            }
        ),
        "the equipped creature must keep +1/+0"
    );

    let [equip] = face.activated_abilities.as_slice() else {
        panic!("Kyoshi Battle Fan must keep exactly one Equip activation");
    };
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        equip.costs,
        [tricerules_cards::AbilityCost::Mana(
            tricerules_cards::ManaCost::parse("{2}").expect("static cost")
        )]
    );
    assert_eq!(
        equip.effect,
        [SpellEffectKind::Equip {
            target: ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::You,
                ..ObjectFilter::default()
            },
        }]
    );
}

#[test]
fn issue_344_gorehorn_raider_deals_two_only_after_attacking() {
    let definition = tricerules_cards::registry::global()
        .get("gorehorn_raider")
        .expect("Gorehorn Raider");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{4}{R}");
    assert_eq!(face.types, ["Creature", "Minotaur", "Pirate"]);
    assert_eq!((face.power, face.toughness), (Some(4), Some(4)));
    assert_eq!(face.colors(), vec![Color::Red]);
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Gorehorn Raider must have exactly one triggered ability");
    };
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        ability.intervening_if,
        Some(GameCondition::ForPlayers {
            players: tricerules_cards::primitives::ConditionPlayerSet::Relative(
                RelativePlayerSet::Controller
            ),
            quantifier: tricerules_cards::primitives::PlayerQuantifier::Any,
            predicate: tricerules_cards::primitives::PlayerPredicate::AttackedThisTurn
        })
    );
    assert!(!ability.may);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(2),
            target: ObjectFilter {
                kind: TargetKind::AnyTarget,
                ..ObjectFilter::default()
            },
        }]
    );
    let targeting = ability.targeting.as_ref().expect("damage target group");
    let [group] = targeting.groups.as_slice() else {
        panic!("Gorehorn Raider must own exactly one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);
    assert_eq!(
        crate::common::compiled_legacy_target_prompt(&ability.effect, Some(targeting), 0),
        "Choose any target"
    );
}
