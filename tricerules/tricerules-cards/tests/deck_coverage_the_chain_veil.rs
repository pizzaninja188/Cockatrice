//! Exact Chain Veil identity and its controller-end-step trigger.

#[test]
fn chain_veil_permission_is_restricted_to_a_flat_battlefield_activated_effect() {
    const VEIL: &str = include_str!("../data/the_chain_veil.ron");
    tricerules_cards::CardRegistry::from_chunks_and_tokens(&[VEIL], &[])
        .expect("the actual activated ability is admitted");
    let wrapped = VEIL.replace(
        "effect: [GrantChainVeilLoyaltyPermission]",
        "effect: [Conditional(condition: ControlsCreatureTiedForGreatestPower, effect: GrantChainVeilLoyaltyPermission)]",
    );
    let siblings = VEIL.replace(
        "effect: [GrantChainVeilLoyaltyPermission]",
        "effect: [GrantChainVeilLoyaltyPermission, Draw(count: 1)]",
    );
    let graveyard = VEIL.replace(
        "costs: [Mana(\"{4}\"), Tap]",
        "source_zone: Graveyard, costs: [Mana(\"{4}\")]",
    );
    let spell = r#"(id: "veil_spell_fixture", name: "Veil Spell Fixture", face_id: "veil_spell_fixture",
        types: ["Sorcery"], spell_effect: [GrantChainVeilLoyaltyPermission])"#;
    let trigger = r#"(id: "veil_trigger_fixture", name: "Veil Trigger Fixture", face_id: "veil_trigger_fixture",
        types: ["Artifact"], triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback,
        trigger: WhenSelfEntersBattlefield, effect: [GrantChainVeilLoyaltyPermission])])"#;
    let program = r#"(id: "veil_program_fixture", name: "Veil Program Fixture", face_id: "veil_program_fixture",
        types: ["Sorcery"], spell_program: Some((body: (steps: [
        (id: "grant", kind: Perform(GrantChainVeilLoyaltyPermission)),
        ]))))"#;
    let nested = r#"(id: "veil_nested_fixture", name: "Veil Nested Fixture", face_id: "veil_nested_fixture",
        types: ["Sorcery"], spell_program: Some((body: (steps: [
        (id: "delay", kind: Perform(CreateDelayedTrigger(subject: None, ability: (
        ability_id: "delayed_01", presentation: Fallback, trigger: AtBeginningOfNextTurnUpkeep,
        effect: [GrantChainVeilLoyaltyPermission],
        )))),
        ]))))"#;
    for (label, definition) in [
        ("wrapper", wrapped.as_str()),
        ("sibling", siblings.as_str()),
        ("graveyard activation", graveyard.as_str()),
        ("spell", spell),
        ("trigger", trigger),
        ("Program", program),
        ("nested Program child", nested),
    ] {
        match tricerules_cards::CardRegistry::from_chunks_and_tokens(&[definition], &[]) {
            Ok(_) => panic!("{label} unexpectedly admitted the specialized grant"),
            Err(error) => assert!(
                !error.to_string().contains("ron parse:"),
                "{label} must reach validation: {error}",
            ),
        }
    }
}
