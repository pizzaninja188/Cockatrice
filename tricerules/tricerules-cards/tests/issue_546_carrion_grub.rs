//! Issue #546: Carrion Grub gets +X/+0, where X is the greatest power among creature cards in its
//! controller's graveyard, and mills four as it enters. X is
//! `GraveyardCards(filter: creature, aggregate: Maximum(Power))`: each card's derived graveyard
//! power, a characteristic-defining ability included (CR 604.3).

use tricerules_cards::CardRegistry;

#[test]
fn issue_546_a_cda_cannot_read_graveyard_power() {
    let cda = r#"(id: "gy_power_cda", name: "Gy Power Cda", face_id: "gy_power_cda",
        types: ["Creature"],
        characteristic_defining_abilities: [(ability_id: "characteristic_01", presentation: Fallback,
            definition: CountScaledPowerToughness(
                count: GraveyardCards(owners: Controller, aggregate: Maximum(characteristic: Power)),
                power_per_match: 1, toughness_per_match: 1))])"#;
    let error = CardRegistry::from_chunks_and_tokens(&[cda], &[])
        .expect_err("a graveyard power CDA could read itself in the graveyard")
        .to_string();
    assert!(error.contains("CR 604.3"), "{error}");

    let mana_value = cda.replace("characteristic: Power", "characteristic: ManaValue");
    assert!(
        CardRegistry::from_chunks_and_tokens(&[&mana_value], &[]).is_ok(),
        "a graveyard mana value CDA stays valid (Monstrous War-Leech)"
    );
}
