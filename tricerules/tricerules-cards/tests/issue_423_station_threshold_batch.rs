//! Registry identities for the issue #423 Station threshold batch.
//!
//! Oracle text verified against the pinned Scryfall `oracle_cards` bulk
//! (`27bf3214-1271-490b-bdfe-c0be6c23d02e`, compressed SHA-256
//! `9bb0c7853625c76597fdee2f97d54d376feca71aa16645b7e38b214c74ef807a`) and the
//! full local corpus. CR 702.184 defines Station as a sorcery-speed activated
//! ability that puts charge counters equal to the tapped creature's power on the
//! source; the threshold striations are continuously reevaluated static
//! abilities (CR 611.3/613), with CR 721.2a base P/T for the animation.
//!
//! The excluded cohort identities (Entropic Battlecruiser, Susurian
//! Dirgecraft) intentionally have no registry entry here; their unsupported
//! clauses stay fail-closed. The Seriema shipped with #434's tapped legendary scope.

use tricerules_cards::primitives::{
    Amount, CardSearchZone, CardTypeFilter, CountExpression, CreatureScopeController,
    CreatureScopeFilter, GameCondition, ObjectFilter, PlayerRecipient, SearchDestination,
    SearchZoneSelection, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TriggerCondition, ZoneCardFilter,
};
use tricerules_cards::{AbilityPresentation, CardFace, ChoicePresentation, CounterKind};

fn registered_face(card_id: &str) -> CardFace {
    tricerules_cards::registry::global()
        .get(card_id)
        .unwrap_or_else(|| panic!("{card_id} must be registered"))
        .primary_face()
        .clone()
}

fn threshold_static(face: &CardFace, threshold: u32) -> StaticAbilityDef {
    face.static_abilities
        .iter()
        .find(|ability| {
            matches!(
                ability.definition,
                StaticAbilityDef::ConditionalSelfModifier {
                    condition: GameCondition::Quantity { count: CountExpression::SourceCounterCount { counter: CounterKind::Charge }, min: Some(min), max: None },
                    ..
                } if min == i64::from(threshold)
            )
        })
        .unwrap_or_else(|| panic!("{} must have a {threshold}+ charge threshold", face.name))
        .definition
        .clone()
}

#[test]
fn issue_423_companion_abilities_are_registered_exactly() {
    let greenhouse = registered_face("atmospheric_greenhouse");
    let [entry] = greenhouse.triggered_abilities.as_slice() else {
        panic!("Atmospheric Greenhouse has one entry trigger");
    };
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        entry.effect,
        [SpellEffectKind::PutCountersAll {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            filter: CreatureScopeFilter {
                controller: Some(CreatureScopeController::YouControl),
                ..CreatureScopeFilter::default()
            },
        }]
    );

    let larval = registered_face("larval_scoutlander");
    let [entry] = larval.triggered_abilities.as_slice() else {
        panic!("Larval Scoutlander has one entry trigger");
    };
    assert_eq!(entry.ability_id.as_str(), "triggered_01");
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(
        entry.effect.is_empty(),
        "Larval's trigger uses its Program body"
    );
    assert!(entry.program.is_some());

    let owner = tricerules_cards::ProgramOwnerId::ability(tricerules_cards::AbilityDefinitionId {
        card_id: "larval_scoutlander".to_owned(),
        face_id: larval.face_id.clone(),
        ability_path: vec![entry.ability_id.clone()],
    });
    let program = tricerules_cards::registry::global()
        .compiled_program_for_owner(&owner)
        .expect("Larval's exact triggered ability owns a compiled Program");
    assert_eq!(program.owner, owner);
    assert!(program.body.yields.is_empty());
    let [choice] = program.body.steps.as_slice() else {
        panic!("Larval's compiled trigger has one optional sacrifice choice");
    };
    let tricerules_cards::primitives::CompiledInstructionKind::Choose {
        chooser,
        optional,
        branches,
        otherwise,
        ..
    } = &choice.kind
    else {
        panic!("Larval's optionality remains on the compiled Choose");
    };
    assert_eq!(*chooser, PlayerRecipient::Controller);
    assert!(*optional);
    assert!(otherwise.steps.is_empty());
    let [branch] = branches.as_slice() else {
        panic!("Larval has exactly one sacrifice branch");
    };
    assert_eq!(branch.branch_id.as_str(), "sacrifice_a_land_or_lander");
    assert_eq!(
        branch.presentation,
        ChoicePresentation::OracleLines(vec![1])
    );
    assert_eq!(
        branch.cost,
        tricerules_cards::primitives::ResolutionCost::SacrificePermanent {
            filter: ObjectFilter {
                any_of: Some(vec![
                    ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        controller: TargetController::You,
                        permanent_types: vec![
                            tricerules_cards::primitives::PermanentTypeFilter::Land
                        ],
                        ..ObjectFilter::default()
                    },
                    ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        controller: TargetController::You,
                        required_subtypes: vec!["Lander".into()],
                        ..ObjectFilter::default()
                    },
                ]),
                ..ObjectFilter::default()
            },
            source_only: false,
        }
    );
    assert!(branch.body.yields.is_empty());
    let [search] = branch.body.steps.as_slice() else {
        panic!("Larval's sacrifice branch performs one library search");
    };
    assert!(search.outputs.is_empty(), "the direct search has no result");
    let tricerules_cards::primitives::CompiledInstructionKind::Perform(effect) = &search.kind
    else {
        panic!("Larval's branch performs the direct search");
    };
    assert!(matches!(
        effect.as_ref(),
        SpellEffectKind::SearchLibrary {
            who: PlayerRecipient::Controller,
            optional: false,
            count: Amount::Fixed(2),
            filter: Some(filter),
            mana_value_x: None,
            selection_constraint: None,
            slots,
            zones,
            destination: SearchDestination::Battlefield { tapped: true },
            conditional_destination: None,
            shuffle: true,
            reveal: false,
            selection_bounds: Some(
                tricerules_cards::primitives::SearchSelectionBounds { min: 0, max: 2 },
            ),
        } if filter == &ZoneCardFilter {
            card_type: Some(CardTypeFilter::BasicLand),
            ..ZoneCardFilter::default()
        } && zones == &SearchZoneSelection::default()
            && slots.is_empty()
            && filter.validate().is_ok()
    ));

    // CR 722.2: the attack triggers are printed in the threshold striations, so the threshold
    // static ability grants them; neither exists below the threshold.
    let sledge = registered_face("sledge-class_seedship");
    assert!(sledge.triggered_abilities.is_empty());
    let StaticAbilityDef::ConditionalSelfModifier {
        triggered_abilities: sledge_granted,
        ..
    } = threshold_static(&sledge, 7)
    else {
        panic!("Sledge-Class Seedship's 7+ striation");
    };
    let [attack] = sledge_granted.as_slice() else {
        panic!("Sledge-Class Seedship's 7+ striation grants one attack trigger");
    };
    assert_eq!(
        attack.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        attack.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    let [SpellEffectKind::SearchLibrary {
        optional,
        zones,
        destination,
        shuffle,
        filter,
        ..
    }] = attack.effect.as_slice()
    else {
        panic!("Sledge-Class Seedship puts a hand card onto the battlefield");
    };
    assert!(*optional);
    assert_eq!(
        zones,
        &SearchZoneSelection::Fixed(vec![CardSearchZone::Hand])
    );
    assert_eq!(
        destination,
        &SearchDestination::Battlefield { tapped: false }
    );
    assert!(!*shuffle);
    assert_eq!(
        filter,
        &Some(ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..ZoneCardFilter::default()
        })
    );

    let specimen = registered_face("specimen_freighter");
    let [bounce] = specimen.triggered_abilities.as_slice() else {
        panic!("Specimen Freighter prints one ungated entry trigger");
    };
    assert!(bounce
        .effect
        .iter()
        .any(|effect| matches!(effect, SpellEffectKind::ReturnToOwnersHand { .. })));
    assert_eq!(bounce.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let targeting = bounce.targeting.as_ref().expect("the bounce targets");
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (0, 2));
    let StaticAbilityDef::ConditionalSelfModifier {
        triggered_abilities: specimen_granted,
        ..
    } = threshold_static(&specimen, 9)
    else {
        panic!("Specimen Freighter's 9+ striation");
    };
    let mill = specimen_granted
        .iter()
        .find(|ability| {
            ability
                .effect
                .iter()
                .any(|effect| matches!(effect, SpellEffectKind::Mill { .. }))
        })
        .expect("Specimen Freighter's attack mills");
    assert_eq!(
        mill.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert_eq!(
        mill.effect,
        [SpellEffectKind::Mill {
            count: Amount::Fixed(4),
            who: PlayerRecipient::DefendingPlayer,
        }]
    );
}

#[test]
fn issue_423_excluded_cohort_identities_have_no_registry_entry() {
    for id in [
        // Adagia, Windswept Bastion shipped with #393's legendary copy exception.
        "entropic_battlecruiser",
        // Infinite Guideline Station shipped with #433's color-count filter.
        "susurian_dirgecraft",
        // The Seriema shipped with #434's tapped legendary creature scope.
    ] {
        assert!(
            tricerules_cards::registry::global().get(id).is_none(),
            "{id} must stay unsupported until its missing capability ships"
        );
    }
}
