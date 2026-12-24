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
        (
            r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [TriggeringSpellEntersWithCounters(counter: PlusOnePlusOne, count: 1)])]"#,
            "an entry trigger has no spell that could enter with counters",
        ),
        (
            r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [DestroyAll(kind: (kind: Creature, max_mana_value_count: Some(ManaColorsSpentToCast)))])]"#,
            "a counted limit is read only for a target",
        ),
        (
            r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, program: Some((body: (steps: [(id: "choose", bind: ["chosen"], kind: Perform(ChoosePermanents(chooser: Controller, filter: (kind: Creature, max_mana_value_count: Some(ManaColorsSpentToCast)), min: 0, max: 1)))]))))]"#,
            "a choice on resolution is not a target",
        ),
        (
            r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [Exile(subject: Chosen((kind: Creature, max_mana_value: Some(2), max_mana_value_count: Some(ManaColorsSpentToCast))))])]"#,
            "one limit, not two",
        ),
        (
            r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, effect: [Exile(subject: Chosen((kind: Creature, max_mana_value_count: Some(TriggeringSpellManaColorsSpent))))])]"#,
            "a target limit is read from the source, not a triggering spell",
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
    let choice_without_limit = card(
        r#"triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback, trigger: WhenSelfEntersBattlefield, program: Some((body: (steps: [(id: "choose", bind: ["chosen"], kind: Perform(ChoosePermanents(chooser: Controller, filter: (kind: Creature), min: 0, max: 1)))]))))]"#,
    );
    CardRegistry::from_chunks_and_tokens(&[&choice_without_limit], &[])
        .expect("only the counted limit makes the choice above invalid");
    CardRegistry::from_chunks_and_tokens(&[&ability_reads_own_cast], &[])
        .expect("a permanent's ability reads the receipt of the cast that became it");
}

#[test]
fn issue_326_registry_limits_spell_targets_and_excess_damage_inputs() {
    let sorcery = |body: &str| {
        format!(
            r#"(id: "test", name: "Test", face_id: "test", mana_cost: "{R}", types: ["Sorcery"], {body})"#,
            R = "{R}"
        )
    };
    let agony = |bind: &str, input: &str| {
        sorcery(&format!(
            r#"spell_program: Some((body: (steps: [
                (id: "damage", bind: [{bind}],
                  kind: Perform(DamageTarget(amount: 3, target: (kind: Creature)))),
                (id: "exile", input: Some("{input}"),
                  kind: Perform(ExileTopWithPlayPermission(player: Controller, count: Count(ProgramInputCount)))),
              ]), target_bindings: [(instruction_id: "damage", role: Target, target_group_index: 0)])),
              targeting: Some((groups: [(min: 1, max: 1, prompt: "Choose target creature", effect_indices: [])]))"#
        ))
    };
    CardRegistry::from_chunks_and_tokens(&[&agony(r#""damaged", "excess""#, "excess")], &[])
        .expect("the damage step's second result counts the excess damage");
    for (definition, reason) in [
        (
            agony(r#""damaged", "excess""#, "damaged"),
            "damaged permanents are not a count",
        ),
        (
            sorcery(
                r#"spell_effect: [Destroy(subject: Chosen((kind: Creature, max_mana_value_count: Some(ManaColorsSpentToCast))))]"#,
            ),
            "a spell's targets are chosen before its mana is paid (CR 601.2c, 601.2h)",
        ),
    ] {
        assert!(
            CardRegistry::from_chunks_and_tokens(&[&definition], &[]).is_err(),
            "{reason}"
        );
    }
}
