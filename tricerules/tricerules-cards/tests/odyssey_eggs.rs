//! Registry conformance for the Odyssey Egg cycle (#521).
//!
//! Every card is a normal-layout `{1}` artifact whose single ability costs `{2}`, `{T}` and
//! sacrificing itself, adds two printed colors and draws a card. Drawing moves a card from a
//! library, so CR 605.1a (November 6, 2026) makes it a stack ability: its mana is `AddMana`, not
//! mana-ability output. Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{
    AbilityCost, Amount, ManaRetention, PlayerRecipient, SpellEffectKind,
};
use tricerules_cards::{AbilityPresentation, Layout, ManaCost};

struct Card {
    id: &'static str,
    name: &'static str,
    /// W, U, B, R, G, C.
    mana: [u32; 6],
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "darkwater_egg",
        name: "Darkwater Egg",
        mana: [0, 1, 1, 0, 0, 0],
        fingerprint: "39804f5fe9c452e99b8fc007096a737b2445f27d524459efdf7b79072cfaef4a",
    },
    Card {
        id: "mossfire_egg",
        name: "Mossfire Egg",
        mana: [0, 0, 0, 1, 1, 0],
        fingerprint: "732c0539bf70f58bcf476f801bb7169c14bfdc7aa40e3a3aa5d34e5cabecb6e7",
    },
    Card {
        id: "shadowblood_egg",
        name: "Shadowblood Egg",
        mana: [0, 0, 1, 1, 0, 0],
        fingerprint: "176eebd8a47e7ed3a63c571a45d0fa5655114da979f19faab9bc00bf837b0dfc",
    },
    Card {
        id: "skycloud_egg",
        name: "Skycloud Egg",
        mana: [1, 1, 0, 0, 0, 0],
        fingerprint: "e81b8b663a473ed7596ac2670973d3afcfb041aad5814651a39ed10a135d1f73",
    },
    Card {
        id: "sungrass_egg",
        name: "Sungrass Egg",
        mana: [1, 0, 0, 0, 1, 0],
        fingerprint: "1ba78f6b1528ea0e7acef10b17bf43453c4551e7334279e17985356e8deceebb",
    },
];

#[test]
fn odyssey_eggs_map_definitions() {
    let registry = tricerules_cards::registry::global();
    for card in CARDS {
        let definition = registry
            .get(card.id)
            .unwrap_or_else(|| panic!("missing {}", card.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", card.id);
        assert_eq!(
            registry.id_for_name(card.name),
            Some(card.id),
            "{}",
            card.id
        );
        let f = definition.primary_face();
        assert_eq!(f.face_id.as_str(), card.id, "{} face id", card.id);
        assert_eq!(f.name, card.name, "{} name", card.id);
        assert_eq!(f.mana_cost.to_string(), "{1}", "{} mana cost", card.id);
        assert_eq!(f.types, ["Artifact"], "{} types", card.id);
        assert!(f.supertypes.is_empty(), "{}", card.id);
        assert_eq!((f.power, f.toughness), (None, None), "{} body", card.id);
        assert!(f.keywords.is_empty(), "{}", card.id);
        assert!(f.triggered_abilities.is_empty(), "{}", card.id);
        assert!(f.static_abilities.is_empty(), "{}", card.id);
        assert!(f.spell_effect.is_empty(), "{}", card.id);
        assert!(f.targeting.is_none(), "{}", card.id);

        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", card.id);
        };
        assert_eq!(ability.ability_id.as_str(), "activated_01", "{}", card.id);
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{} presentation",
            card.id
        );
        assert_eq!(
            ability.costs,
            [
                AbilityCost::Mana(ManaCost::parse("{2}").unwrap()),
                AbilityCost::Tap,
                AbilityCost::SacrificeSelf,
            ],
            "{}",
            card.id
        );
        assert!(
            !ability.is_mana_ability(),
            "{}: drawing makes it a stack ability (CR 605.1a)",
            card.id
        );
        let [SpellEffectKind::AddMana { amount, retention }, SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }] = ability.effect.as_slice()
        else {
            panic!("{}: add mana, then draw exactly one", card.id);
        };
        assert_eq!(
            [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c],
            card.mana,
            "{}",
            card.id
        );
        assert_eq!(*retention, ManaRetention::EndOfStep, "{}", card.id);
    }
}

#[test]
fn odyssey_eggs_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for card in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{}\t", card.id)))
            .unwrap_or_else(|| panic!("missing fingerprint row for {}", card.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], card.id);
        assert_eq!(fields[1], card.name);
        assert_eq!(fields[2], card.id);
        assert_eq!(
            fields[4], card.fingerprint,
            "fingerprint drift for {}",
            card.id
        );
    }
}
