use tricerules_cards::primitives::{
    Amount, CastTriggerPlayer, CompiledChooseBranch, CompiledInstructionKind, CompiledProgram,
    PlayerRecipient, ResolutionCost, SpellEffectKind, TriggerCondition, TriggeredAbilityDef,
};
use tricerules_cards::{
    AbilityDefinitionId, AbilityPresentation, CardFace, CardRegistry, ChoicePresentation, ManaCost,
    ProgramOwnerId,
};

fn program_for_ability<'a>(
    registry: &'a CardRegistry,
    card_id: &str,
    face: &CardFace,
    ability: &TriggeredAbilityDef,
) -> &'a CompiledProgram {
    let owner = ProgramOwnerId::ability(AbilityDefinitionId {
        card_id: card_id.to_owned(),
        face_id: face.face_id.clone(),
        ability_path: vec![ability.ability_id.clone()],
    });
    registry
        .compiled_program_for_owner(&owner)
        .unwrap_or_else(|| panic!("missing compiled program for {owner:?}"))
}

fn choose_branches<'a>(
    program: &'a CompiledProgram,
    choice_id: &str,
    optional: bool,
    branch_ids: &[&str],
) -> &'a [CompiledChooseBranch] {
    assert!(program.required_inputs.is_empty());
    assert!(program.target_bindings.is_empty());
    assert!(program.slots.is_empty());
    assert!(program.body.yields.is_empty());
    let [instruction] = program.body.steps.as_slice() else {
        panic!("the owner has one top-level Choose instruction");
    };
    let CompiledInstructionKind::Choose {
        choice,
        chooser,
        optional: actual_optional,
        branches,
        otherwise,
        ..
    } = &instruction.kind
    else {
        panic!("the owner instruction is a compiled Choose");
    };
    assert_eq!(choice.as_str(), choice_id);
    assert_eq!(*chooser, PlayerRecipient::Controller);
    assert_eq!(*actual_optional, optional);
    assert!(otherwise.steps.is_empty() && otherwise.yields.is_empty());
    assert_eq!(branches.len(), branch_ids.len());
    for (branch, expected_id) in branches.iter().zip(branch_ids) {
        assert_eq!(branch.branch_id.as_str(), *expected_id);
        assert!(matches!(
            &branch.requirement,
            tricerules_cards::primitives::CompiledChooseRequirement::Always
        ));
        assert!(branch.body.yields.is_empty());
    }
    branches
}

fn assert_single_perform(branch: &CompiledChooseBranch, expected: SpellEffectKind) {
    let [instruction] = branch.body.steps.as_slice() else {
        panic!("each selected branch has one leaf operation");
    };
    let CompiledInstructionKind::Perform(effect) = &instruction.kind else {
        panic!("each branch leaf is a Perform instruction");
    };
    assert_eq!(**effect, expected);
}

#[test]
fn consecrated_sphinx_registry_keeps_the_optional_free_draw_two_branch() {
    let registry = tricerules_cards::registry::global();
    let face = registry
        .get("consecrated_sphinx")
        .expect("Consecrated Sphinx")
        .primary_face();
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Consecrated Sphinx keeps one draw trigger");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01");
    assert!(matches!(
        &ability.trigger,
        TriggerCondition::WheneverPlayerDrawsCard {
            drawer: CastTriggerPlayer::Opponent
        }
    ));
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(ability.effect.is_empty());
    let branches = choose_branches(
        program_for_ability(registry, "consecrated_sphinx", face, ability),
        "sphinx_draw",
        true,
        &["draw_two"],
    );
    assert_eq!(branches[0].cost, ResolutionCost::None);
    assert_eq!(
        branches[0].presentation,
        ChoicePresentation::OracleLines(vec![2])
    );
    assert_single_perform(
        &branches[0],
        SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(2),
        },
    );
}

#[test]
fn mentor_of_the_meek_registry_keeps_its_event_filter_and_optional_paid_draw() {
    let registry = tricerules_cards::registry::global();
    let face = registry
        .get("mentor_of_the_meek")
        .expect("Mentor of the Meek")
        .primary_face();
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Mentor of the Meek keeps one entry trigger");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01");
    assert!(matches!(
        &ability.trigger,
        TriggerCondition::WheneverPermanentEntersBattlefield { .. }
    ));
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(ability.effect.is_empty());
    let branches = choose_branches(
        program_for_ability(registry, "mentor_of_the_meek", face, ability),
        "mentor_pay_draw",
        true,
        &["pay_1"],
    );
    assert!(matches!(
        &branches[0].cost,
        ResolutionCost::Mana(cost) if cost == &ManaCost::parse("{1}").unwrap()
    ));
    assert_eq!(branches[0].presentation, ChoicePresentation::Generated);
    assert_eq!(branches[0].fallback_label(), "Pay {1}");
    assert_single_perform(
        &branches[0],
        SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        },
    );
}

#[test]
fn minds_eye_registry_keeps_the_optional_paid_draw_and_oracle_presentation() {
    let registry = tricerules_cards::registry::global();
    let face = registry
        .get("minds_eye")
        .expect("Mind's Eye")
        .primary_face();
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Mind's Eye keeps one opponent-draw trigger");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01");
    assert!(matches!(
        &ability.trigger,
        TriggerCondition::WheneverPlayerDrawsCard {
            drawer: CastTriggerPlayer::Opponent
        }
    ));
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(ability.effect.is_empty());
    let branches = choose_branches(
        program_for_ability(registry, "minds_eye", face, ability),
        "minds_eye_pay_draw",
        true,
        &["pay_1"],
    );
    assert!(matches!(
        &branches[0].cost,
        ResolutionCost::Mana(cost) if cost == &ManaCost::parse("{1}").unwrap()
    ));
    assert_eq!(
        branches[0].presentation,
        ChoicePresentation::OracleLines(vec![1])
    );
    assert_single_perform(
        &branches[0],
        SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        },
    );
}

#[test]
fn icewrought_sentry_and_sparktongue_compile_their_paid_reflexive_programs() {
    let registry = tricerules_cards::registry::global();

    let sentry = registry
        .get("icewrought_sentry")
        .expect("Icewrought Sentry")
        .primary_face();
    let [attack, tap] = sentry.triggered_abilities.as_slice() else {
        panic!("Icewrought Sentry keeps its attack and tap triggers");
    };
    assert_eq!(attack.ability_id.as_str(), "triggered_01");
    assert_eq!(
        attack.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert_eq!(
        attack.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(attack.effect.is_empty());
    let [sentry_branch] = choose_branches(
        program_for_ability(registry, "icewrought_sentry", sentry, attack),
        "icewrought_pay_to_tap",
        true,
        &["pay_1_u"],
    ) else {
        panic!("Icewrought Sentry has one optional paid branch");
    };
    assert_eq!(
        sentry_branch.cost,
        ResolutionCost::Mana(ManaCost::parse("{1}{U}").unwrap())
    );
    assert_eq!(sentry_branch.presentation, ChoicePresentation::Generated);
    assert_single_perform(
        sentry_branch,
        ron::from_str::<SpellEffectKind>(
            r#"CreateReflexiveTrigger(ability: (
                ability_id: "reflexive_01",
                presentation: OracleFragment(line: 2, part: Sentence(2)),
                effect: [Tap(subject: Chosen((kind: Creature, controller: Opponent)))],
            ))"#,
        )
        .expect("the Sentry's resultless reflexive tap shape parses"),
    );
    assert_eq!(tap.ability_id.as_str(), "triggered_02");
    assert!(!tap.effect.is_empty());

    let dragon = registry
        .get("sparktongue_dragon")
        .expect("Sparktongue Dragon")
        .primary_face();
    let [entry] = dragon.triggered_abilities.as_slice() else {
        panic!("Sparktongue Dragon keeps one entry trigger");
    };
    assert_eq!(entry.ability_id.as_str(), "triggered_01");
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(entry.effect.is_empty());
    let [dragon_branch] = choose_branches(
        program_for_ability(registry, "sparktongue_dragon", dragon, entry),
        "sparktongue_pay_to_damage",
        true,
        &["pay_2_r"],
    ) else {
        panic!("Sparktongue Dragon has one optional paid branch");
    };
    assert_eq!(
        dragon_branch.cost,
        ResolutionCost::Mana(ManaCost::parse("{2}{R}").unwrap())
    );
    assert_eq!(dragon_branch.presentation, ChoicePresentation::Generated);
    assert_single_perform(
        dragon_branch,
        ron::from_str::<SpellEffectKind>(
            r#"CreateReflexiveTrigger(ability: (
                ability_id: "reflexive_01",
                presentation: OracleFragment(line: 2, part: Sentence(2)),
                effect: [DamageTarget(amount: 3, target: (kind: AnyTarget))],
            ))"#,
        )
        .expect("the Dragon's resultless reflexive damage shape parses"),
    );
}
