//! Registry and presentation conformance for issue #343.
//!
//! The eight generated Standard identities must register with their complete typed payloads:
//! CR 701.8 the damage-marked opposing-creature destruction; CR 611.2a/514.2/702.15 the +2/+2
//! lifelink pump; CR 602.2/122.1 the parameterized activated +1/+1 counter; CR 603.2/202.3 the
//! mana-value-four cast counter; CR 701.9/111.10a the looting Treasure activation; CR 610.3 the
//! artifact linked exile; CR 404/401 the any-graveyard bottom move; and CR 603.6a/701.3 the
//! Equipment landfall pump of the attached creature.

use tricerules_cards::primitives::{
    CastTriggerPlayer, EffectSubject, GraveyardDestination, GraveyardFilter, GraveyardOwner,
    ObjectFilter, PermanentEventFilter, PermanentTypeFilter, TargetController, TargetKind,
};
use tricerules_cards::{
    AbilityPresentation, Amount, Color, CounterKind, Keyword, SpellEffectKind, TriggerCondition,
};

#[test]
fn issue_343_toadstool_admirer_keeps_ward_and_the_activated_counter() {
    let definition = tricerules_cards::registry::global()
        .get("toadstool_admirer")
        .expect("Toadstool Admirer");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{G}");
    assert_eq!(face.types, ["Creature", "Ouphe"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(1)));
    assert_eq!(face.colors(), vec![Color::Green]);

    let [activated] = face.activated_abilities.as_slice() else {
        panic!("Toadstool Admirer must keep exactly one activated ability");
    };
    assert_eq!(
        activated.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        activated.costs,
        [tricerules_cards::AbilityCost::Mana(
            tricerules_cards::ManaCost::parse("{3}{G}").expect("static cost")
        )]
    );
    assert!(activated.targeting.is_none());
    assert_eq!(
        activated.effect,
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    );

    let [ward] = face.triggered_abilities.as_slice() else {
        panic!("Toadstool Admirer must keep exactly one triggered ability");
    };
    assert_eq!(
        ward.trigger,
        TriggerCondition::WheneverSelfBecomesTarget {
            source: tricerules_cards::primitives::TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
            first_time_each_turn: false,
        }
    );
    assert_eq!(ward.presentation, AbilityPresentation::OracleLines(vec![1]));
}

#[test]
fn issue_343_hoverstone_pilgrim_keeps_flying_ward_and_any_graveyard_bottom() {
    let definition = tricerules_cards::registry::global()
        .get("hoverstone_pilgrim")
        .expect("Hoverstone Pilgrim");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{5}");
    assert_eq!(face.types, ["Artifact", "Creature", "Golem"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(5)));
    assert_eq!(face.keywords, [Keyword::Flying]);
    let [activated] = face.activated_abilities.as_slice() else {
        panic!("Hoverstone Pilgrim must have exactly one activated ability");
    };
    assert_eq!(
        activated.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        activated.effect,
        [SpellEffectKind::MoveGraveyardCards {
            filter: GraveyardFilter {
                owner: GraveyardOwner::AnyPlayer,
                ..GraveyardFilter::default()
            },
            destination: GraveyardDestination::LibraryBottom,
            linked_exile_id: None,
            entry_modifiers: Vec::new(),
            modified_cards: None,
            one_to_battlefield: None,
            attached_to: None,
        }]
    );
    let targeting = activated
        .targeting
        .as_ref()
        .expect("graveyard target group");
    let [group] = targeting.groups.as_slice() else {
        panic!("Hoverstone Pilgrim must own exactly one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);
    assert_eq!(
        crate::common::compiled_legacy_target_prompt(&activated.effect, Some(targeting), 0),
        "Choose target card from a graveyard"
    );

    let [ward] = face.triggered_abilities.as_slice() else {
        panic!("Hoverstone Pilgrim must keep exactly one triggered ability");
    };
    assert_eq!(
        ward.trigger,
        TriggerCondition::WheneverSelfBecomesTarget {
            source: tricerules_cards::primitives::TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
            first_time_each_turn: false,
        }
    );
    assert_eq!(ward.presentation, AbilityPresentation::OracleLines(vec![2]));
}

#[test]
fn issue_343_adventuring_gear_keeps_equip_and_landfall_pump() {
    let definition = tricerules_cards::registry::global()
        .get("adventuring_gear")
        .expect("Adventuring Gear");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{1}");
    assert_eq!(face.types, ["Artifact", "Equipment"]);
    assert_eq!(face.colors(), Vec::<Color>::new());

    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("Adventuring Gear must have exactly one triggered ability");
    };
    assert_eq!(
        trigger.trigger,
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
    assert!(!trigger.may);
    assert!(trigger.targeting.is_none());
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        trigger.effect,
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            scale: None,
            subject: EffectSubject::AttachedObject,
        }]
    );

    let [equip] = face.activated_abilities.as_slice() else {
        panic!("Adventuring Gear must keep exactly one Equip activation");
    };
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![2])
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
