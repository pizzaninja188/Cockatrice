use tricerules_cards::primitives::CreatureScopeFilter;

#[test]
fn creature_scope_filter_rejects_blank_names() {
    assert!(CreatureScopeFilter {
        matching: Box::new(tricerules_cards::primitives::ObjectFilter {
            kind: tricerules_cards::primitives::TargetKind::Creature,
            name: Some("  ".to_string()),
            ..Default::default()
        }),
        ..CreatureScopeFilter::default()
    }
    .validate()
    .is_err());
    assert!(CreatureScopeFilter::default().validate().is_ok());
}
