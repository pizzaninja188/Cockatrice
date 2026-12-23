//! Issue #367: Wick's Patrol mills three, then a reflexive "when you do" ability gives target
//! creature an opponent controls -X/-X, where X is the greatest mana value among cards in its
//! controller's graveyard. The gate is the generic `Performed` receipt of the bound Mill result
//! (CR 603.12, 609.3); X is `GraveyardCards(aggregate: Maximum(ManaValue))` read as the reflexive
//! ability resolves (CR 608.2h).

use tricerules_cards::CardRegistry;

#[test]
fn issue_367_wicks_patrol_shape_rejects_an_unbound_receipt_and_admits_a_power_maximum() {
    let base = include_str!("../data/wicks_patrol.ron");
    let unbound = base.replace(r#"input: Some("milled"), "#, "");
    assert_ne!(unbound, base);
    assert!(
        CardRegistry::from_chunks_and_tokens(&[&unbound], &[]).is_err(),
        "Performed needs the explicitly bound mill receipt"
    );

    // #546: graveyard power is a derived characteristic now, so a power maximum is admitted.
    let power = base.replace("characteristic: ManaValue", "characteristic: Power");
    assert_ne!(power, base);
    assert!(
        CardRegistry::from_chunks_and_tokens(&[&power], &[]).is_ok(),
        "a graveyard power maximum reads CDA-derived graveyard power (CR 604.3)"
    );
}
