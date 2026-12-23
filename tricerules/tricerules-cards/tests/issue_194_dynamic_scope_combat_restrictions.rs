use tricerules_cards::primitives::CreatureScopeFilter;
use tricerules_cards::CounterKind;

#[test]
fn creature_scope_counter_predicates_are_mutually_exclusive() {
    assert!(CreatureScopeFilter {
        matching: Box::new(tricerules_cards::primitives::ObjectFilter {
            kind: tricerules_cards::primitives::TargetKind::Creature,
            requires_any_counter: true,
            required_counter: Some(CounterKind::PlusOnePlusOne),
            ..Default::default()
        }),
        ..CreatureScopeFilter::default()
    }
    .validate()
    .is_err());
    assert!(CreatureScopeFilter {
        matching: Box::new(tricerules_cards::primitives::ObjectFilter {
            kind: tricerules_cards::primitives::TargetKind::Creature,
            requires_any_counter: true,
            ..Default::default()
        }),
        ..CreatureScopeFilter::default()
    }
    .validate()
    .is_ok());
    assert!(CreatureScopeFilter {
        matching: Box::new(tricerules_cards::primitives::ObjectFilter {
            kind: tricerules_cards::primitives::TargetKind::Creature,
            required_counter: Some(CounterKind::PlusOnePlusOne),
            ..Default::default()
        }),
        ..CreatureScopeFilter::default()
    }
    .validate()
    .is_ok());
}
