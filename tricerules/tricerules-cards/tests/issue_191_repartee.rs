use tricerules_cards::primitives::ResolutionCost;
use tricerules_cards::{AbilityPresentation, SpellEffectKind};

#[test]
fn forum_necroscribe_keeps_ward_and_oracle_line_identity() {
    let forum = tricerules_cards::registry::global()
        .get("forum_necroscribe")
        .expect("Forum Necroscribe")
        .primary_face();
    assert_eq!(forum.triggered_abilities.len(), 2);
    assert_eq!(
        forum.triggered_abilities[0].presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    let ward = &forum.triggered_abilities[0];
    assert!(
        ward.effect.is_empty(),
        "Ward is owned by a resultless Program"
    );
    let program = ward.program.as_ref().expect("Forum Ward Program");
    assert!(program.body.yields.is_empty());
    let [instruction] = program.body.steps.as_slice() else {
        panic!("Forum Ward has one Program leaf");
    };
    assert!(instruction.bind.is_empty());
    assert!(instruction.input.is_none());
    let tricerules_cards::primitives::InstructionKind::Perform(effect) = &instruction.kind else {
        panic!("Forum Ward is a Perform leaf");
    };
    assert_eq!(
        **effect,
        SpellEffectKind::CounterTriggeringStackObjectUnlessPays {
            cost: ResolutionCost::DiscardCard { filter: None },
        }
    );
    assert_eq!(
        forum.triggered_abilities[1].presentation,
        AbilityPresentation::OracleLines(vec![2])
    );

    let graduation = tricerules_cards::registry::global()
        .get("graduation_day")
        .expect("Graduation Day")
        .primary_face();
    assert_eq!(
        graduation.triggered_abilities[0].presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
}
