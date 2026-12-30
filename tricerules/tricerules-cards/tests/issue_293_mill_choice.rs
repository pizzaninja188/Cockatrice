//! Issue #293: the reviewed mappings of the mill-then-choose cards.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::{
    CardResultAction, CardTypeFilter, ChooseCardSource, CompiledInstructionKind,
    CompiledProgramCondition, CompiledProgramResultCondition, EffectSubject, GraveyardDestination,
    PlayerRecipient, RelativePlayerSet, ResultType, SpellEffectKind,
};
use tricerules_cards::{
    AbilityDefinitionId, AbilityPresentation, Amount, CounterKind, ProgramOwnerId, TriggerCondition,
};

#[test]
fn issue_293_enters_creatures_branch_on_the_land_choice() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana_cost, types, power_toughness) in [
        (
            "ostrich-horse",
            "Ostrich-Horse",
            "{2}{G}",
            &["Creature", "Bird", "Horse"][..],
            (3, 1),
        ),
        (
            "ainok_wayfarer",
            "Ainok Wayfarer",
            "{1}{G}",
            &["Creature", "Dog", "Scout"][..],
            (1, 1),
        ),
    ] {
        assert_eq!(registry.id_for_name(name), Some(id));
        let face = FaceExpectation {
            id,
            name,
            face_id: &id.replace('-', "_"),
            mana_cost,
            types,
            keywords: &[],
            power_toughness: Some(power_toughness),
        }
        .check();
        let [trigger] = face.triggered_abilities.as_slice() else {
            panic!("{id}: one trigger");
        };
        assert!(matches!(
            trigger.trigger,
            TriggerCondition::WhenSelfEntersBattlefield
        ));
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![1])
        );
        assert!(!trigger.may, "{id}: only the land is optional");
        let program = registry
            .compiled_program_for_owner(&ProgramOwnerId::ability(AbilityDefinitionId {
                card_id: id.into(),
                face_id: face.face_id.clone(),
                ability_path: vec![trigger.ability_id.clone()],
            }))
            .expect("compiled program");
        let [mill, take, branch] = program.body.steps.as_slice() else {
            panic!("{id}: mill, choose, branch");
        };
        assert!(
            matches!(&mill.kind, CompiledInstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::Mill { count: Amount::Fixed(3), .. }))
        );
        assert_eq!(take.input, Some(mill.outputs[0]), "{id}: this mill's cards");
        assert!(
            matches!(&take.kind, CompiledInstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::ChooseCard {
                source: ChooseCardSource::CardResultCohort { players: RelativePlayerSet::Controller },
                filter,
                destination: GraveyardDestination::Hand,
                optional: true,
                count: 1,
                max_total_mana_value: None,
                chooser: PlayerRecipient::Controller,
                linked_exile_id: None,
            } if filter.card_type == Some(CardTypeFilter::Land)))
        );
        assert!(matches!(
            program.slot(take.outputs[0]).unwrap().result_type,
            ResultType::CardResultCohort {
                action: CardResultAction::ChooseCard,
                ..
            }
        ));
        let CompiledInstructionKind::If { condition, yes, no } = &branch.kind else {
            panic!("{id}: If you don't");
        };
        assert_eq!(
            **condition,
            CompiledProgramCondition::Result(CompiledProgramResultCondition::CardResultCount {
                result: take.outputs[0],
                card_type: None,
                min: None,
                max: Some(0),
            })
        );
        assert!(no.steps.is_empty());
        let [counter] = yes.steps.as_slice() else {
            panic!("{id}: one fallback");
        };
        assert!(
            matches!(&counter.kind, CompiledInstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: EffectSubject::Source,
            }))
        );
    }
}
