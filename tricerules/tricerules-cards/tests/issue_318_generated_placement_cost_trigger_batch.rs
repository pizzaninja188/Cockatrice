//! Registry and presentation conformance for issue #318.
//!
//! The five exact generator templates must register the five reviewed Standard identities with
//! their complete typed payloads: CR 400.3/608.2d owner-choice library placement, CR 601.2f
//! target-matching cost reduction, CR 111.1/701.6 the registered 1/1 black Rat token, CR
//! 611.2a/514.2 until-end-of-turn keyword grants, and CR 603.2/120.3 self-damage-to-opponent
//! draw triggers.

use tricerules_cards::primitives::{
    CombatRole, CompiledInstructionKind, EffectSubject, LibraryPlacement, ObjectFilter,
    SpellCostModifier, TargetGroupDef, TargetMatchFilter,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, AbilitySourceZone, Amount, Color, ManaCost, ProgramOwnerId,
    SpellEffectKind, TriggerCondition,
};

fn single_group(targeting: &tricerules_cards::primitives::TargetingDef) -> &TargetGroupDef {
    let [group] = targeting.groups.as_slice() else {
        panic!("expected exactly one authored target group");
    };
    group
}

#[test]
fn issue_318_run_behind_reduces_only_for_attacking_targets() {
    let definition = tricerules_cards::registry::global()
        .get("run_behind")
        .expect("Run Behind");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "run_behind");
    assert_eq!(face.mana_cost.to_string(), "{3}{U}");
    assert_eq!(face.types, ["Instant"]);
    assert_eq!(face.colors(), vec![Color::Blue]);
    assert_eq!(
        face.cost_modifiers,
        [SpellCostModifier::TargetMatchGenericReduction {
            amount: 1,
            filter: TargetMatchFilter::Battlefield(ObjectFilter {
                kind: tricerules_cards::primitives::TargetKind::Creature,
                combat_role: Some(CombatRole::Attacking),
                ..ObjectFilter::default()
            }),
        }]
    );
    assert!(face.spell_effect.is_empty());
    let program = tricerules_cards::registry::global()
        .compiled_program_for_owner(&ProgramOwnerId::face("run_behind", face.face_id.clone()))
        .expect("Run Behind has a typed owner-choice Program");
    assert_eq!(program.target_bindings.len(), 1);
    assert!(matches!(
        program.body.steps.as_slice(),
        [step] if matches!(&step.kind,
            CompiledInstructionKind::Perform(effect)
                if matches!(effect.as_ref(), SpellEffectKind::PutInOwnersLibrary {
                    subject: EffectSubject::Chosen(filter),
                    placement: LibraryPlacement::OwnerChoiceTopOrBottom,
                } if **filter == ObjectFilter::default_creature()))
    ));
    let targeting = face
        .targeting
        .as_ref()
        .expect("Run Behind targets a creature");
    let group = single_group(targeting);
    assert_eq!((group.min, group.max), (1, 1));
    let schema =
        tricerules_cards::primitives::TargetSchema::compile_program(program, Some(targeting))
            .expect("Run Behind target schema");
    assert_eq!(schema.groups[0].prompt, "Choose target creature");
    assert!(group.effect_indices.is_empty());
}

#[test]
fn issue_318_edgewall_pack_keeps_menace_and_creates_the_blockless_rat() {
    let definition = tricerules_cards::registry::global()
        .get("edgewall_pack")
        .expect("Edgewall Pack");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "edgewall_pack");
    assert_eq!(face.mana_cost.to_string(), "{3}{R}");
    assert_eq!(face.types, ["Creature", "Dog"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(3)));
    assert_eq!(face.colors(), vec![Color::Red]);
    assert_eq!(face.keywords, [tricerules_cards::Keyword::Menace]);
    assert!(face.spell_effect.is_empty());
    assert!(face.activated_abilities.is_empty());

    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Edgewall Pack must have exactly one ETB trigger");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!ability.may);
    assert!(ability.intervening_if.is_none());
    assert!(ability.targeting.is_none());
    assert_eq!(
        ability.effect,
        [SpellEffectKind::CreateTokens {
            token: "rat_b_1_1_cant_block".into(),
            count: Amount::Fixed(1),
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }]
    );
}

#[test]
fn issue_318_stratosoarer_grants_flying_and_keeps_basic_landcycling() {
    let definition = tricerules_cards::registry::global()
        .get("stratosoarer")
        .expect("Stratosoarer");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "stratosoarer");
    assert_eq!(face.mana_cost.to_string(), "{4}{U}");
    assert_eq!(face.types, ["Creature", "Elemental"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(5)));
    assert_eq!(face.colors(), vec![Color::Blue]);
    assert_eq!(face.keywords, [tricerules_cards::Keyword::Flying]);
    assert!(face.spell_effect.is_empty());

    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Stratosoarer must have exactly one ETB trigger");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        ability.effect,
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter::default_creature())),
            keywords: vec![tricerules_cards::Keyword::Flying],
        }]
    );
    let targeting = ability.targeting.as_ref().expect("flying ETB targets");
    let group = single_group(targeting);
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(
        crate::common::compiled_legacy_target_prompt(&ability.effect, Some(targeting), 0),
        "Choose target creature"
    );
    assert_eq!(group.effect_indices, [0]);

    let [cycling] = face.activated_abilities.as_slice() else {
        panic!("Stratosoarer must keep exactly one Basic landcycling ability");
    };
    assert_eq!(cycling.ability_id.as_str(), "activated_01");
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(
        cycling.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}{U}").expect("printed landcycling cost")),
            AbilityCost::DiscardSelf,
        ]
    );
    assert_eq!(
        cycling.effect,
        [SpellEffectKind::SearchLibrary {
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            optional: false,
            count: Amount::Fixed(1),
            mana_value_x: None,
            selection_constraint: None,
            filter: Some(tricerules_cards::primitives::ZoneCardFilter {
                card_type: Some(tricerules_cards::primitives::CardTypeFilter::BasicLand),
                ..tricerules_cards::primitives::ZoneCardFilter::default()
            }),
            slots: Vec::new(),
            zones: tricerules_cards::primitives::SearchZoneSelection::default(),
            destination: tricerules_cards::primitives::SearchDestination::Hand,
            conditional_destination: None,
            shuffle: true,
            reveal: true,
            selection_bounds: None,
        }]
    );
    assert!(cycling.targeting.is_none());
    assert_eq!(cycling.timing, tricerules_cards::ActivationTiming::Normal);
    assert!(cycling.activation_limit.is_none());
}
