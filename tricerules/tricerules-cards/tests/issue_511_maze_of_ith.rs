use tricerules_cards::CardRegistry;

#[test]
fn outgoing_combat_prevention_rejects_player_and_noncreature_target_filters() {
    for kind in ["AnyPlayer", "AnyPermanent"] {
        let ron = format!("(id: \"test\", name: \"Test\", face_id: \"test\", mana_cost: \"{{W}}\", types: [\"Instant\"], spell_effect: [PreventAllCombatDamageByTargetTurn(target: (kind: {kind}))])");
        assert!(matches!(CardRegistry::from_chunks_and_tokens(&[&ron], &[]),
            Err(tricerules_cards::registry::RegistryError::InvalidCard { reason, .. }) if reason.contains("creature target filter")));
    }
}
