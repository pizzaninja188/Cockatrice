//! Issue #402: Avatar Destiny's complete definition. Its dies trigger reads the enchanted
//! creature's last-known power through `ObjectCharacteristic(TriggerObject, Power)`, a typed
//! `TriggerBattlefieldObject` Program input, then returns this exact card to hand and up to one
//! creature card from the bound mill cohort to the battlefield.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::CompiledInstructionKind;
use tricerules_cards::primitives::{
    ChooseCardSource, Cohort, CohortAggregate, ConditionObjectRef, CountExpression,
    GraveyardDestination, ObjectCharacteristic, ProgramRequiredInput, RelativePlayerSet,
    SpellEffectKind, StaticAbilityDef, TargetController, TargetKind, TriggeredCardDestination,
    TriggeredCardReference, ZoneCardFilter,
};
use tricerules_cards::{
    AbilityDefinitionId, AbilityPresentation, ProgramOwnerId, TriggerCondition,
};

#[test]
fn issue_402_registers_complete_avatar_destiny() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(
        registry.id_for_name("Avatar Destiny"),
        Some("avatar_destiny")
    );
    let face = FaceExpectation {
        id: "avatar_destiny",
        name: "Avatar Destiny",
        face_id: "avatar_destiny",
        mana_cost: "{2}{G}{G}",
        types: &["Enchantment", "Aura"],
        keywords: &[],
        power_toughness: None,
    }
    .check();

    let [SpellEffectKind::AuraAttach { target, .. }] = face.spell_effect.as_slice() else {
        panic!("Enchant creature you control");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(target.controller, TargetController::You);

    let [static_ability] = face.static_abilities.as_slice() else {
        panic!("one static ability");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let StaticAbilityDef::AttachedModifier {
        add_types,
        count,
        power_per_match,
        toughness_per_match,
        delta_power: 0,
        delta_toughness: 0,
        condition: None,
        ..
    } = &static_ability.definition
    else {
        panic!("an attached count-scaled modifier");
    };
    assert_eq!(add_types.creature_types, ["Avatar"]);
    assert!(add_types.card_types.is_empty());
    assert_eq!((*power_per_match, *toughness_per_match), (1, 1));
    assert_eq!(
        count,
        &Some(CountExpression::Cohort {
            cohort: Cohort::Graveyard {
                owners: RelativePlayerSet::Controller,
                filter: Some(ZoneCardFilter {
                    card_type: Some(tricerules_cards::primitives::CardTypeFilter::Creature),
                    ..ZoneCardFilter::default()
                }),
            },
            aggregate: CohortAggregate::Count,
        }),
        "one per creature card in your graveyard"
    );

    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one triggered ability");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverAttachedObjectDies
    );
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(!trigger.may && trigger.intervening_if.is_none());

    let owner = ProgramOwnerId::ability(AbilityDefinitionId {
        card_id: "avatar_destiny".into(),
        face_id: tricerules_cards::CardFaceId::new("avatar_destiny").unwrap(),
        ability_path: vec![tricerules_cards::AbilityId::new("triggered_01").unwrap()],
    });
    let compiled = registry
        .compiled_program_for_owner(&owner)
        .expect("the dies trigger compiles to a Program");
    assert_eq!(
        compiled.required_inputs,
        vec![ProgramRequiredInput::TriggerBattlefieldObject]
    );
    let effects: Vec<&SpellEffectKind> = compiled
        .body
        .steps
        .iter()
        .map(|step| match &step.kind {
            CompiledInstructionKind::Perform(effect) => effect.as_ref(),
            other => panic!("only Perform steps: {other:?}"),
        })
        .collect();
    let [mill, return_this_card, choose] = effects.as_slice() else {
        panic!("mill, return this card, choose a milled creature: {effects:?}");
    };
    assert!(matches!(
        mill,
        SpellEffectKind::Mill {
            count: tricerules_cards::primitives::Amount::Count(
                CountExpression::ObjectCharacteristic {
                    object: ConditionObjectRef::TriggerObject,
                    characteristic: ObjectCharacteristic::Power,
                }
            ),
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
        }
    ));
    assert!(matches!(
        return_this_card,
        SpellEffectKind::ReturnTriggeredCard {
            reference: TriggeredCardReference::AbilitySource,
            destination: TriggeredCardDestination::Hand,
            from,
            ..
        } if from.as_slice() == [tricerules_cards::primitives::EventZone::Graveyard]
    ));
    assert!(matches!(
        choose,
        SpellEffectKind::ChooseCard {
            source: ChooseCardSource::CardResultCohort {
                players: RelativePlayerSet::Controller,
            },
            filter: ZoneCardFilter {
                card_type: Some(tricerules_cards::primitives::CardTypeFilter::Creature),
                ..
            },
            destination: GraveyardDestination::Battlefield { tapped: false },
            optional: true,
        }
    ));
}
