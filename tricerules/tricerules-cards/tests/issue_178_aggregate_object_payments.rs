use tricerules_cards::AbilityCost;

#[test]
fn aggregate_object_payments_are_typed_card_data() {
    let tap = ron::from_str::<AbilityCost>(
        r#"TapPermanents(constraint: AggregateMinimum(minimum: 10, contribution: CurrentPower), filter: (kind: Creature, controller: You), exclude_source: true)"#,
    );
    assert!(tap.is_ok(), "total-power tap cost must parse: {tap:?}");

    let exile = ron::from_str::<AbilityCost>("CollectEvidence(minimum: 3)");
    assert!(
        exile.is_ok(),
        "collect-evidence activation cost must parse: {exile:?}"
    );
}
