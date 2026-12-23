use tricerules_cards::{AbilityCost, AdditionalCost};

#[test]
fn aggregate_object_payments_are_typed_card_data() {
    let tap = ron::from_str::<AbilityCost>(
        r#"TapPermanents(constraint: AggregateMinimum(minimum: 10, contribution: CurrentPower), filter: (kind: Creature, controller: You), exclude_source: true)"#,
    );
    assert!(tap.is_ok(), "total-power tap cost must parse: {tap:?}");

    let exile = ron::from_str::<AbilityCost>(
        r#"ExileGraveyardCards(constraint: AggregateMinimum(minimum: 3, contribution: ManaValue), filter: (), exclude_source: false)"#,
    );
    assert!(
        exile.is_ok(),
        "collect-evidence activation cost must parse: {exile:?}"
    );

    let spell = ron::from_str::<AdditionalCost>(
        r#"ExileGraveyardCards(constraint: AggregateMinimum(minimum: 3, contribution: ManaValue), filter: (), exclude_source: false)"#,
    );
    assert!(
        spell.is_ok(),
        "collect-evidence spell cost must parse: {spell:?}"
    );
}
