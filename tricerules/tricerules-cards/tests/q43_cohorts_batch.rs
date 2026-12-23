//! Registry conformance for the queue-v43 reuse-only cohorts.
#![allow(clippy::type_complexity)]
use tricerules_cards::primitives::{Amount, SpellEffectKind};
use tricerules_cards::{CardDefinition, Layout};

fn definition(id: &str) -> &'static CardDefinition {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
}

struct Card {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    types: &'static [&'static str],
    body: Option<(i32, i32)>,
}

fn identity(card: &Card) -> &'static tricerules_cards::CardFace {
    let definition = definition(card.id);
    assert_eq!(definition.layout, Layout::Normal, "{}", card.id);
    assert_eq!(
        tricerules_cards::registry::global().id_for_name(card.name),
        Some(card.id),
        "{}",
        card.id
    );
    let f = definition.primary_face();
    assert_eq!(f.face_id.as_str(), card.id, "{} face id", card.id);
    assert_eq!(f.name, card.name, "{} name", card.id);
    assert_eq!(f.mana_cost.to_string(), card.mana, "{} mana", card.id);
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        card.types,
        "{} types",
        card.id
    );
    assert_eq!(
        (f.power, f.toughness),
        card.body.map_or((None, None), |(p, t)| (Some(p), Some(t))),
        "{} body",
        card.id
    );
    f
}

#[test]
fn q43_goblin_tokens_maps_definitions() {
    let cases = [
        ("goblin_rally", "Goblin Rally", "{3}{R}{R}", 4u32),
        ("krenkos_command", "Krenko's Command", "{1}{R}", 2),
        ("hordeling_outburst", "Hordeling Outburst", "{1}{R}{R}", 3),
    ];
    for (id, name, mana, count) in cases {
        let f = identity(&Card {
            id,
            name,
            mana,
            types: &["Sorcery"],
            body: None,
        });
        assert!(
            matches!(
                f.spell_effect.as_slice(),
                [SpellEffectKind::CreateTokens { token, count: Amount::Fixed(actual), .. }]
                    if token == "goblin_r_1_1" && *actual == count
            ),
            "{id}: {} Goblin tokens",
            count
        );
    }
}
