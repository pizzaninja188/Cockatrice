//! Issue #424 registry conformance for the eight retained triggered-modal identities.
//!
//! Every generated identity must expose its exact printed mana cost, types, keywords, and
//! `When this creature enters, choose one —` structure (CR 603.3c, 700.2b). Modal-only bullets
//! never leak into ordinary `effect` slots, and the two cohort cards whose unsupported modes lack
//! shipped vocabulary stay unregistered.

use tricerules_cards::primitives::{
    Amount, ObjectFilter, ResolutionCost, SpellEffectKind, TargetKind, TargetSchema,
};
use tricerules_cards::{ModalDef, TriggerCondition};

fn modal_ability(card_id: &str) -> tricerules_cards::TriggeredAbilityDef {
    let definition = tricerules_cards::registry::global()
        .get(card_id)
        .unwrap_or_else(|| panic!("{card_id} is registered"));
    let face = definition.primary_face();
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("{card_id} has exactly one triggered ability")
    };
    assert_eq!(
        ability.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{card_id}"
    );
    assert!(ability.effect.is_empty(), "{card_id}");
    assert!(ability.targeting.is_none(), "{card_id}");
    assert!(!ability.may, "{card_id}");
    assert!(ability.intervening_if.is_none(), "{card_id}");
    ability.clone()
}

fn modal(card_id: &str) -> ModalDef {
    modal_ability(card_id)
        .modal
        .unwrap_or_else(|| panic!("{card_id} is a modal trigger"))
}

fn assert_modal_schema(card_id: &str, modal: &ModalDef) {
    for mode in &modal.modes {
        TargetSchema::compile(&mode.effects, mode.targeting.as_ref()).unwrap_or_else(|error| {
            panic!("{card_id} mode {} target schema: {error}", mode.mode_id)
        });
    }
}

#[test]
fn issue_424_butcher_modes_bind_the_rat_token_another_sacrifice_and_team_menace() {
    use tricerules_cards::primitives::{
        CompiledChooseRequirement, CompiledInstructionKind, ProgramTargetProjection,
    };

    let butcher = modal("lord_skitters_butcher");
    assert_eq!(butcher.modes.len(), 3);
    assert_eq!(
        butcher
            .modes
            .iter()
            .map(|mode| mode.mode_id.as_str())
            .collect::<Vec<_>>(),
        ["mode_01", "mode_02", "mode_03"]
    );

    let registry = tricerules_cards::registry::global();
    let ability = modal_ability("lord_skitters_butcher");
    let ability_id = tricerules_cards::AbilityDefinitionId {
        card_id: "lord_skitters_butcher".into(),
        face_id: tricerules_cards::CardFaceId::new("lord_skitter_s_butcher").unwrap(),
        ability_path: vec![ability.ability_id],
    };
    let programs = butcher
        .modes
        .iter()
        .map(|mode| {
            assert!(
                mode.effects.is_empty(),
                "{} has no legacy effects",
                mode.mode_id
            );
            let owner = tricerules_cards::ProgramOwnerId::ability_mode(
                ability_id.clone(),
                mode.mode_id.clone(),
            );
            let program = registry
                .compiled_program_for_owner(&owner)
                .unwrap_or_else(|| panic!("missing compiled Program owner {owner:?}"));
            assert_eq!(program.owner, owner);
            assert_eq!(
                program.target_projection,
                ProgramTargetProjection::ModeLocal {
                    mode_id: mode.mode_id.clone(),
                }
            );
            assert!(program.body.yields.is_empty());
            (mode, program)
        })
        .collect::<Vec<_>>();

    let [rat_mode, sacrifice_mode, menace_mode] = programs.as_slice() else {
        panic!("all three printed modes have compiled Programs")
    };
    assert_eq!(rat_mode.0.mode_id.as_str(), "mode_01");
    let [rat] = rat_mode.1.body.steps.as_slice() else {
        panic!("the Rat mode performs one token creation")
    };
    assert!(rat.outputs.is_empty());
    assert!(matches!(
        &rat.kind,
        CompiledInstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::CreateTokens {
                token,
                count: Amount::Fixed(1),
                who: tricerules_cards::primitives::PlayerRecipient::Controller,
                tapped: false,
                sacrifice_timing: None,
                power_toughness: None,
            } if token == "rat_b_1_1_cant_block")
    ));

    assert_eq!(sacrifice_mode.0.mode_id.as_str(), "mode_02");
    let [choice] = sacrifice_mode.1.body.steps.as_slice() else {
        panic!("the sacrifice mode has one optional resolution choice")
    };
    let CompiledInstructionKind::Choose {
        choice: choice_id,
        chooser,
        optional,
        branches,
        otherwise,
        ..
    } = &choice.kind
    else {
        panic!("the sacrifice mode compiles as Choose")
    };
    assert_eq!(choice_id.as_str(), "sacrifice_another_creature");
    assert_eq!(
        *chooser,
        tricerules_cards::primitives::PlayerRecipient::Controller
    );
    assert!(*optional, "the printed sacrifice is optional");
    assert!(otherwise.steps.is_empty() && otherwise.yields.is_empty());
    let [branch] = branches.as_slice() else {
        panic!("the sacrifice mode has exactly one branch")
    };
    assert_eq!(branch.branch_id.as_str(), "sacrifice_another_creature");
    assert_eq!(
        branch.presentation,
        tricerules_cards::ChoicePresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        &branch.requirement,
        CompiledChooseRequirement::Always
    ));
    assert_eq!(
        branch.cost,
        ResolutionCost::SacrificePermanent {
            filter: ObjectFilter {
                kind: TargetKind::Creature,
                controller: tricerules_cards::primitives::TargetController::You,
                excluded_objects: vec![tricerules_cards::TargetObjectExclusion::Source],
                ..ObjectFilter::default()
            },
            source_only: false,
        },
        "the sacrifice keeps the source-relative another-creature exclusion"
    );
    assert!(branch.body.yields.is_empty());
    let [scry, draw] = branch.body.steps.as_slice() else {
        panic!("the paid branch scries 2 then draws 1")
    };
    assert!(matches!(
        &scry.kind,
        CompiledInstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::Scry { who: tricerules_cards::primitives::PlayerRecipient::Controller,
                count: Amount::Fixed(2),
            })
    ));
    assert!(matches!(
        &draw.kind,
        CompiledInstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::Draw {
                who: tricerules_cards::primitives::PlayerRecipient::Controller,
                count: Amount::Fixed(1),
            })
    ));

    assert_eq!(menace_mode.0.mode_id.as_str(), "mode_03");
    let [grant] = menace_mode.1.body.steps.as_slice() else {
        panic!("the Menace mode performs one team grant")
    };
    assert!(grant.outputs.is_empty());
    assert!(matches!(
        &grant.kind,
        CompiledInstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::GrantKeywordsAll {
                filter: tricerules_cards::primitives::CreatureScopeFilter {
                    controller: Some(tricerules_cards::primitives::CreatureScopeController::YouControl),
                    ..
                },
                keywords,
                ..
            } if keywords == &[tricerules_cards::Keyword::Menace])
    ));
    assert_modal_schema("lord_skitters_butcher", &butcher);
}
