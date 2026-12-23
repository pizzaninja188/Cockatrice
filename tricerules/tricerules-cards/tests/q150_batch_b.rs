//! Registry conformance for the queue-v150 player-damage cohort.
//!
//! Sizzle and Breath of Malfegor deal fixed damage to each opponent; Flame Rift deals fixed
//! damage to each player. The only differences are the printed amount, scope and cost. Every
//! fingerprint is SHA-256 of the normalized Oracle text from the pinned bulk.
use tricerules_cards::primitives::{Amount, PlayerRecipient, SpellEffectKind};
use tricerules_cards::{registry, CardDefinition, CardFace};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

struct Identity {
    id: &'static str,
    amount: u32,
    who: PlayerRecipient,
}

const CASES: &[Identity] = &[
    Identity {
        id: "sizzle",
        amount: 3,
        who: PlayerRecipient::EachOpponent,
    },
    Identity {
        id: "breath_of_malfegor",
        amount: 5,
        who: PlayerRecipient::EachOpponent,
    },
    Identity {
        id: "flame_rift",
        amount: 4,
        who: PlayerRecipient::EachPlayer,
    },
];

#[test]
fn q150_player_damage_spells_have_only_the_printed_damage_instruction() {
    for expected in CASES {
        let f = face(expected.id);
        assert_eq!(
            f.spell_effect,
            [SpellEffectKind::DamagePlayer {
                amount: Amount::Fixed(expected.amount),
                who: expected.who,
            }],
            "{}: our only instruction",
            expected.id
        );
        assert!(f.keywords.is_empty(), "{}: no keyword", expected.id);
        assert!(f.protections.is_empty(), "{}: no protection", expected.id);
        assert!(
            f.triggered_abilities.is_empty(),
            "{}: no trigger",
            expected.id
        );
        assert!(
            f.activated_abilities.is_empty(),
            "{}: no activated ability",
            expected.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: no static ability",
            expected.id
        );
        assert!(
            f.targeting.is_none(),
            "{}: the printed spell has no target",
            expected.id
        );
    }
}
