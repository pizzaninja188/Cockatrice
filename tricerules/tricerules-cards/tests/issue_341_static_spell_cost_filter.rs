//! Direct-RON conformance for the five complete Standard unlocks from issue #341.
//!
//! Oracle identities were matched to the pinned Scryfall snapshot and rechecked against current
//! card records/rulings. Ballyrush Banneret's ruling confirms a Kithkin Soldier matches once;
//! Dragonlord's Servant and Geyser Drake reduce only generic mana and do not change mana value;
//! Uncle Iroh's Firebending mana uses the stack and lasts through end of combat. CR 105.2,
//! 118.7/118.7a, 601.2f, 611.3, and 702.73a govern the color, cost, static, and Changeling cases.

use tricerules_cards::primitives::{RelativePlayerSet, SpellCostFilter, StaticAbilityDef};
use tricerules_cards::CardRegistry;

#[test]
fn static_spell_cost_filter_accepts_distinct_subtype_alternatives() {
    let card = r#"(id: "reducer_source_probe", name: "Reducer Source Probe", face_id: "reducer_source_probe",
        types: ["Creature", "Kithkin", "Soldier"], power: 2, toughness: 2,
        static_abilities: [(ability_id: "static_01", presentation: Fallback,
            definition: SpellGenericReduction(casters: Controller,
                spell_filter: Some((any_of: Some([
                    (required_subtypes: ["Kithkin"]),
                    (required_subtypes: ["Soldier"]),
                ]))), amount: 1))])"#;
    let definition: StaticAbilityDef = ron::from_str(
        r#"SpellGenericReduction(casters: Controller,
            spell_filter: Some((any_of: Some([
                (required_subtypes: ["Kithkin"]),
                (required_subtypes: ["Soldier"]),
            ]))), amount: 1)"#,
    )
    .expect("the static reduction schema should parse a subtype filter");
    let roundtrip = ron::to_string(&definition).expect("the typed filter should serialize");
    assert!(
        roundtrip.contains("spell_filter"),
        "the filter must be retained as typed ability data instead of silently discarded"
    );

    let StaticAbilityDef::SpellGenericReduction {
        casters,
        spell_filter,
        ..
    } = &definition
    else {
        panic!("expected a source-owned spell-cost reduction");
    };
    assert_eq!(*casters, RelativePlayerSet::Controller);
    assert_eq!(
        spell_filter.as_ref(),
        Some(&SpellCostFilter {
            any_of: Some(vec![
                SpellCostFilter {
                    required_subtypes: vec!["Kithkin".into()],
                    ..Default::default()
                },
                SpellCostFilter {
                    required_subtypes: vec!["Soldier".into()],
                    ..Default::default()
                },
            ]),
            ..Default::default()
        })
    );

    CardRegistry::from_chunks_and_tokens(&[card], &[])
        .expect("the registry should accept a validated type/subtype/color cost filter");
}

#[test]
fn static_spell_cost_filter_rejects_empty_and_duplicate_alternatives() {
    for filter in [
        "Some(())",
        "Some((required_subtypes: [\"\"]))",
        "Some((any_of: Some([(required_subtypes: [\"Dragon\"]), (required_subtypes: [\"Dragon\"])])))",
    ] {
        let card = format!(
            r#"(id: "reducer_source_probe", name: "Reducer Source Probe", face_id: "reducer_source_probe",
                types: ["Creature"], power: 2, toughness: 2,
                static_abilities: [(ability_id: "static_01", presentation: Fallback,
                    definition: SpellGenericReduction(casters: Controller, spell_filter: {filter}, amount: 1))])"#
        );
        assert!(
            CardRegistry::from_chunks_and_tokens(&[&card], &[]).is_err(),
            "invalid filter must be rejected: {filter}"
        );
    }
}
