//! Issue #558: protection from a creature or spell subtype and from a color count
//! (`ProtectionQuality::Subtype` and `ProtectionQuality::ColorCount`), with the seven complete
//! cards they unlock. The eighth card, Knights of Thorn, is covered by `issue_558_banding`.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{
    ColorCountQuality, ProtectionQuality, ProtectionSubject, ProtectionSubtype,
};
use tricerules_cards::{CardRegistry, Color, Layout};

fn subtype(value: &str) -> ProtectionQuality {
    ProtectionQuality::Subtype(ProtectionSubtype::new(value).expect("a creature or spell type"))
}

type Card = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    (i32, i32),
    &'static [&'static str],
    &'static str,
);

/// (id, name, mana cost, types, body, printed qualities as RON, fingerprint)
const CARDS: &[Card] = &[
    (
        "guardian_of_the_guildpact",
        "Guardian of the Guildpact",
        "{3}{W}",
        &["Creature", "Spirit"],
        (2, 3),
        &["ColorCount(Monocolored)"],
        "f45f1eb1cae2bc16c0cd78115aea255afae6ecbb7abbb3aaaafa1930974ec0b5",
    ),
    (
        "enemy_of_the_guildpact",
        "Enemy of the Guildpact",
        "{4}{B}",
        &["Creature", "Spirit"],
        (4, 2),
        &["ColorCount(Multicolored)"],
        "706af2713cdbf78d81527c15a2b3c30a7d85d21da91bc73478bcd2e132299eba",
    ),
    (
        "warren-scourge_elf",
        "Warren-Scourge Elf",
        "{1}{G}",
        &["Creature", "Elf", "Warrior"],
        (1, 1),
        &["Subtype(\"Goblin\")"],
        "12a55cbfcf661ca4067d25b7d20dd5b382aa415d8da2741d846e47890e24069b",
    ),
    (
        "shoreline_raider",
        "Shoreline Raider",
        "{2}{U}",
        &["Creature", "Merfolk"],
        (2, 2),
        &["Subtype(\"Kavu\")"],
        "8d3ed2a3d6ffc333cfaee157f80ca60e75d52b138c2bc39c9eece29b92904cd1",
    ),
    (
        "kitsune_riftwalker",
        "Kitsune Riftwalker",
        "{1}{W}{W}",
        &["Creature", "Fox", "Wizard"],
        (2, 1),
        &["Subtype(\"Spirit\")", "Subtype(\"Arcane\")"],
        "f5a732712ebda071dc5c6751e22b75102b82b0fa857e1addd929baedc37afad7",
    ),
    (
        "naths_buffoon",
        "Nath's Buffoon",
        "{1}{B}",
        &["Creature", "Goblin", "Rogue"],
        (1, 1),
        &["Subtype(\"Elf\")"],
        "16fc90cd30ce2443ff1415ec8756a1d0fc689097b6baafc81fb4b240c401df95",
    ),
    (
        "midnight_duelist",
        "Midnight Duelist",
        "{W}",
        &["Creature", "Human", "Soldier"],
        (1, 2),
        &["Subtype(\"Vampire\")"],
        "3789e53b64cfdd9aa2b648d8fbe0077db83ae16d06623f28df6a7a9e0004aa00",
    ),
];

#[test]
fn issue_558_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, mana, types, body, qualities, _) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let f = definition.primary_face();
        assert_eq!(f.face_id.as_str(), id.replace('-', "_"), "{id} face id");
        assert_eq!(f.name, name, "{id} name");
        assert_eq!(f.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            types,
            "{id} types"
        );
        assert!(f.supertypes.is_empty(), "{id}");
        assert_eq!(
            (f.power, f.toughness),
            (Some(body.0), Some(body.1)),
            "{id} body"
        );
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.targeting.is_none(), "{id}");
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.evasions.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert_eq!(
            f.protections
                .iter()
                .map(|quality| ron::to_string(quality).expect("serialize"))
                .collect::<Vec<_>>(),
            qualities,
            "{id}: exactly the printed protection qualities, in printed order"
        );
    }
}

#[test]
fn issue_558_labels_use_the_printed_quality_wording() {
    for (quality, label) in [
        (
            ProtectionQuality::ColorCount(ColorCountQuality::Monocolored),
            "Protection from monocolored",
        ),
        (
            ProtectionQuality::ColorCount(ColorCountQuality::Multicolored),
            "Protection from multicolored",
        ),
        (subtype("Goblin"), "Protection from Goblins"),
        (subtype("Kavu"), "Protection from Kavu"),
        (subtype("Spirit"), "Protection from Spirits"),
        (subtype("Arcane"), "Protection from Arcane"),
        (subtype("Elf"), "Protection from Elves"),
        (subtype("Vampire"), "Protection from Vampires"),
        (subtype("Werewolf"), "Protection from Werewolves"),
        (subtype("Elk"), "Protection from Elk"),
        (subtype("Fox"), "Protection from Foxes"),
    ] {
        assert_eq!(quality.label(), label);
    }
}

fn subject<'a>(colors: &'a [Color], types: &'a [String], all: bool) -> ProtectionSubject<'a> {
    ProtectionSubject {
        colors,
        types,
        all_creature_types: all,
    }
}

#[test]
fn issue_558_quality_matching_follows_cr_105_2_and_702_73a() {
    let types = |values: &[&str]| {
        values
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
    };
    let goblin = &types(&["Creature", "Goblin"]);
    let shapeshifter = &types(&["Creature", "Shapeshifter"]);
    let arcane = &types(&["Instant", "Arcane"]);

    let mono = ProtectionQuality::ColorCount(ColorCountQuality::Monocolored);
    let multi = ProtectionQuality::ColorCount(ColorCountQuality::Multicolored);
    assert!(mono.matches(subject(&[Color::Red], goblin, false)));
    assert!(!mono.matches(subject(&[], goblin, false)), "colorless");
    assert!(!mono.matches(subject(&[Color::Black, Color::Red], goblin, false)));
    assert!(multi.matches(subject(&[Color::Black, Color::Red], goblin, false)));
    assert!(!multi.matches(subject(&[Color::Red], goblin, false)));
    assert!(
        !multi.matches(subject(&[Color::Red, Color::Red], goblin, false)),
        "a repeated color is still one color"
    );

    assert!(subtype("Goblin").matches(subject(&[], goblin, false)));
    assert!(!subtype("Goblin").matches(subject(&[], shapeshifter, false)));
    assert!(
        subtype("Goblin").matches(subject(&[], shapeshifter, true)),
        "Changeling is every creature type"
    );
    assert!(
        !subtype("Arcane").matches(subject(&[], shapeshifter, true)),
        "Changeling grants creature types, not spell types"
    );
    assert!(subtype("Arcane").matches(subject(&[], arcane, false)));
}

fn fixture(protections: &str) -> String {
    format!(
        r#"(id: "protection_fixture", name: "Protection Fixture", face_id: "protection_fixture",
            mana_cost: "{{1}}", types: ["Creature", "Bear"], power: 1, toughness: 1,
            protections: [{protections}])"#
    )
}

#[test]
fn issue_558_registry_rejects_subtypes_that_are_not_creature_or_spell_types() {
    for word in ["Creature", "Goblins", "goblin", "Forest", "Legendary", ""] {
        let source = fixture(&format!("Subtype({word:?})"));
        let error = match CardRegistry::from_chunks_and_tokens(&[&source], &[]) {
            Ok(_) => panic!("Subtype({word:?}) must be rejected"),
            Err(error) => error.to_string(),
        };
        assert!(
            error.contains("is not a creature type"),
            "Subtype({word:?}): {error}"
        );
    }
    for accepted in [
        "Subtype(\"Goblin\")",
        "Subtype(\"Arcane\")",
        "ColorCount(Multicolored)",
    ] {
        CardRegistry::from_chunks_and_tokens(&[&fixture(accepted)], &[])
            .unwrap_or_else(|error| panic!("{accepted}: {error}"));
    }
}

#[test]
fn issue_558_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, _, _, _, _, expected) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], id.replace('-', "_"));
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
