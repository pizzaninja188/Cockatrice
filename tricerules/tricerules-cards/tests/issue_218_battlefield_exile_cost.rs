use tricerules_cards::CardRegistry;

fn fixture(source_zone: &str) -> String {
    format!(
        r#"
            (
              id: "self_exile_test",
              name: "Self Exile Test",
              face_id: "self_exile_test",
              mana_cost: "{{1}}",
              types: ["Enchantment"],
              activated_abilities: [(
                ability_id: "activated_01",
                presentation: Fallback,
                source_zone: {source_zone},
                costs: [Mana("{{1}}"), ExileSelf],
                effect: [GainLife(amount: 1)],
              )],
            )
            "#
    )
}

#[test]
fn issue_218_battlefield_exile_self_cost_loads() {
    CardRegistry::from_chunks_and_tokens(&[&fixture("Battlefield")], &[])
        .expect("battlefield activated abilities may exile their source as a cost");
}

#[test]
fn issue_218_hand_exile_self_cost_remains_invalid() {
    let error = CardRegistry::from_chunks_and_tokens(&[&fixture("Hand")], &[])
        .expect_err("hand self-exile is unsupported");
    assert!(error
        .to_string()
        .contains("battlefield or graveyard source"));
}
