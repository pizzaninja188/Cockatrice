use tricerules_cards::CardRegistry;

#[test]
fn dynamic_commander_life_cost_does_not_weaken_fixed_zero_life_validation() {
    let source = include_str!("../data/war_room.ron");
    assert!(CardRegistry::from_chunks_and_tokens(&[source], &[]).is_ok());
    let zero = source.replace("PayCommanderColorIdentityLife", "PayLife(amount: 0)");
    let result = CardRegistry::from_chunks_and_tokens(&[&zero], &[]);
    assert!(matches!(result,
        Err(tricerules_cards::registry::RegistryError::InvalidCard { reason, .. })
            if reason.contains("positive amount")));
    let positive = source.replace("PayCommanderColorIdentityLife", "PayLife(amount: 1)");
    assert!(CardRegistry::from_chunks_and_tokens(&[&positive], &[]).is_ok());
}
