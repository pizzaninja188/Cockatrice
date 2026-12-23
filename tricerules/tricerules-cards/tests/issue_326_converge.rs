//! Issue #326: converge reads one cast receipt of the distinct colors of mana spent to cast an
//! object, wherever that cast is in scope: the entering object's own replacement (Rancorous
//! Archaic), the resolving spell itself (Together as One) and, through
//! `CountExpression::TriggeringSpellManaColorsSpent`, a cast trigger (Magmablood Archaic).
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::CardRegistry;

#[test]
fn issue_326_registry_rejects_cast_colors_where_no_cast_is_in_scope() {
    let card = |abilities: &str| {
        format!(
            r#"(id: "test", name: "Test", face_id: "test", types: ["Creature"], power: 1, toughness: 1, {abilities})"#
        )
    };
    for (abilities, reason) in [
        (
            r#"static_abilities: [(ability_id: "static_01", presentation: Fallback, definition: EntersWithCounters(affected: Creatures((who: Controller)), counter: PlusOnePlusOne, amount: Count(ManaColorsSpentToCast)))]"#,
            "another creature's entry is not this object's cast",
        ),
        (
            r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: Count(TriggeringSpellManaColorsSpent))])]"#,
            "an entry trigger has no triggering spell",
        ),
        (
            r#"activated_abilities: [(ability_id: "activated_01", presentation: Fallback, costs: [Tap], effect: [GainLife(amount: Count(TriggeringSpellManaColorsSpent))])]"#,
            "an activated ability has no triggering spell",
        ),
    ] {
        assert!(
            CardRegistry::from_chunks_and_tokens(&[&card(abilities)], &[]).is_err(),
            "{reason}"
        );
    }
    let ability_reads_own_cast = card(
        r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [GainLife(amount: Count(ManaColorsSpentToCast))])]"#,
    );
    CardRegistry::from_chunks_and_tokens(&[&ability_reads_own_cast], &[])
        .expect("a permanent's ability reads the receipt of the cast that became it");
}
