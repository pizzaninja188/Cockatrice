use tricerules_cards::CardRegistry;

#[test]
fn all_graveyard_return_allows_an_ability_and_rejects_unsupported_scopes_and_filters() {
    let ability = r#"(id: "test", name: "Test", face_id: "test", types: ["Artifact"],
        activated_abilities: [(ability_id: "activated_01", presentation: Fallback,
        costs: [], effect: [ReturnAllGraveyardPermanents(players: All,
        filter: (card_type: Some(Artifact)))])])"#;
    CardRegistry::from_chunks_and_tokens(&[ability], &[])
        .expect("the fixed return can be an activated ability effect");
    let unsupported_scope = r#"(id: "test", name: "Test", face_id: "test", types: ["Sorcery"],
        spell_effect: [ReturnAllGraveyardPermanents(players: Opponents,
        filter: (card_type: Some(Artifact)))])"#;
    let err = CardRegistry::from_chunks_and_tokens(&[unsupported_scope], &[])
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("supports only Controller or All players"),
        "{err}"
    );
    let bad_filter = r#"(id: "test", name: "Test", face_id: "test", types: ["Sorcery"],
        spell_effect: [ReturnAllGraveyardPermanents(players: Controller,
        filter: (any_of: Some([(card_type: Some(Artifact))])))])"#;
    assert!(CardRegistry::from_chunks_and_tokens(&[bad_filter], &[]).is_err());
}
