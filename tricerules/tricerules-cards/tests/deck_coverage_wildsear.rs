use tricerules_cards::primitives::{SpellKeyword, StaticAbilityDef};
use tricerules_cards::CardRegistry;

#[test]
fn wildsear_spell_keyword_filter_and_cascade_keyword_round_trip() {
    let parsed: StaticAbilityDef = ron::from_str(
        r#"GrantSpellKeyword(
            filter: (card_type: Some(Enchantment), origin: Some(Hand)),
            keyword: Cascade,
        )"#,
    )
    .expect("typed Wildsear filter");
    assert_eq!(
        ron::from_str::<StaticAbilityDef>(&ron::to_string(&parsed).unwrap()).unwrap(),
        parsed
    );
    assert_eq!(
        ron::from_str::<SpellKeyword>("Cascade").unwrap(),
        SpellKeyword::Cascade
    );

    let invalid = r#"(
        id: "invalid_wildsear_filter",
        name: "Invalid Wildsear Filter",
        face_id: "invalid_wildsear_filter",
        types: ["Creature"],
        static_abilities: [(
            ability_id: "bad_filter",
            presentation: Fallback,
            definition: GrantSpellKeyword(
                filter: (min_mana_value: Some(4), max_mana_value: Some(2)),
                keyword: Cascade,
            ),
        )],
    )"#;
    assert!(CardRegistry::from_chunks_and_tokens(&[invalid], &[]).is_err());
}
