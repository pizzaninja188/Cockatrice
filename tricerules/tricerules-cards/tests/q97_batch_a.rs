//! Registry conformance for the queue-v97 one-shot "copy the next instant or sorcery this turn"
//! cohort: Doublecast, Galvanic Iteration and Teach by Example.
//!
//! Every card is a normal-layout instant or sorcery whose only typed spell payload is
//! `SpellEffectKind::CopyNextSpellThisTurn`, optionally with a printed flashback cost. Names, costs
//! and numbers are printed data; each fingerprint is SHA-256 of the exact pinned normalized Oracle
//! text and is asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::SpellEffectKind;
use tricerules_cards::{registry, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    card_type: &'static str,
    /// Printed mana value, which an alternative cost never changes.
    mana_value: u32,
    flashback_cost: Option<&'static str>,
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "doublecast",
        name: "Doublecast",
        mana_cost: "{R}{R}",
        card_type: "Sorcery",
        mana_value: 2,
        flashback_cost: None,
        oracle_text_sha256: "6e7e202fab7f6287f9a8df942e779175bfdce4bc1433d7cc6a794f8225b867e0",
    },
    ExpectedCard {
        id: "galvanic_iteration",
        name: "Galvanic Iteration",
        mana_cost: "{U}{R}",
        card_type: "Instant",
        mana_value: 2,
        flashback_cost: Some("{1}{U}{R}"),
        oracle_text_sha256: "ba00e0fe5a419ce873d2b3cb3886496f473f5e35dfcb581f6789ff7b1649d283",
    },
    ExpectedCard {
        id: "teach_by_example",
        name: "Teach by Example",
        mana_cost: "{U/R}{U/R}",
        card_type: "Instant",
        mana_value: 2,
        flashback_cost: None,
        oracle_text_sha256: "a587115707ce0ef2589b1cff3fc4d9d9ad984bc726c9c9cf585ab357d46e136d",
    },
];

/// `id` is `slugify(name)`; `face_id` folds every non-alphanumeric run to one underscore.
fn expected_face_id(id: &str) -> String {
    id.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

#[test]
fn q97_next_spell_copy_maps_definitions_and_their_one_payload() {
    for expected in CARDS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}"
        );
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), expected_face_id(id), "{id}: face id");
        assert_eq!(face.name, expected.name, "{id}: name");
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{id}: printed cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: printed mana value"
        );
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            vec![expected.card_type],
            "{id}: card type"
        );
        assert_eq!(
            face.flashback_cost.as_ref().map(ToString::to_string),
            expected.flashback_cost.map(str::to_string),
            "{id}: printed flashback cost"
        );
        assert!(
            face.additional_costs.is_empty(),
            "{id}: the printed text has no additional cost"
        );
        assert!(face.keywords.is_empty(), "{id}: no printed keyword");
        assert!(
            face.spell_keywords.is_empty(),
            "{id}: no printed spell keyword"
        );
        assert!(
            face.activated_abilities.is_empty(),
            "{id}: no activated ability"
        );
        assert!(
            face.triggered_abilities.is_empty(),
            "{id}: no printed trigger"
        );
        assert!(
            face.static_abilities.is_empty(),
            "{id}: no printed static ability"
        );
        assert!(face.cost_modifiers.is_empty(), "{id}: no cost modifier");
        assert!(face.targeting.is_none(), "{id}: the spell has no target");
        assert!(
            face.characteristic_defining_abilities.is_empty(),
            "{id}: no characteristic-defining ability"
        );
        let [SpellEffectKind::CopyNextSpellThisTurn] = face.spell_effect.as_slice() else {
            panic!("{id}: exactly one next-spell-copy payload");
        };
    }
}

#[test]
fn q97_next_spell_copy_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let id = expected.id;
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], expected.name);
        assert_eq!(fields[2], expected_face_id(id));
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "fingerprint drift for {id}"
        );
    }
}
