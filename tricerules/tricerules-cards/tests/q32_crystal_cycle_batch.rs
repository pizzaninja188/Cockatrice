//! Registry conformance for the queue-v32 Crystal artifact cycle.
use tricerules_cards::primitives::{AbilityCost, SpellEffectKind};
use tricerules_cards::{AbilityPresentation, AbilitySourceZone, Layout};

struct Card {
    id: &'static str,
    name: &'static str,
    colors: [char; 3],
}

const CARDS: &[Card] = &[
    Card {
        id: "indatha_crystal",
        name: "Indatha Crystal",
        colors: ['w', 'b', 'g'],
    },
    Card {
        id: "ketria_crystal",
        name: "Ketria Crystal",
        colors: ['g', 'u', 'r'],
    },
    Card {
        id: "raugrin_crystal",
        name: "Raugrin Crystal",
        colors: ['u', 'r', 'w'],
    },
    Card {
        id: "savai_crystal",
        name: "Savai Crystal",
        colors: ['r', 'w', 'b'],
    },
    Card {
        id: "zagoth_crystal",
        name: "Zagoth Crystal",
        colors: ['b', 'g', 'u'],
    },
];

fn mask(color: char) -> [u32; 6] {
    match color {
        'w' => [1, 0, 0, 0, 0, 0],
        'u' => [0, 1, 0, 0, 0, 0],
        'b' => [0, 0, 1, 0, 0, 0],
        'r' => [0, 0, 0, 1, 0, 0],
        'g' => [0, 0, 0, 0, 1, 0],
        _ => unreachable!("printed color"),
    }
}

fn amounts(amount: &tricerules_cards::ManaAmount) -> [u32; 6] {
    [amount.w, amount.u, amount.b, amount.r, amount.g, amount.c]
}

#[test]
fn q32_crystal_cycle_batch_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for card in CARDS {
        let definition = registry
            .get(card.id)
            .unwrap_or_else(|| panic!("missing {}", card.id));
        assert_eq!(definition.layout, Layout::Normal, "{}", card.id);
        assert_eq!(registry.id_for_name(card.name), Some(card.id));
        let f = definition.primary_face();
        assert_eq!(f.face_id.as_str(), card.id.replace('-', "_"));
        assert_eq!(f.name, card.name);
        assert_eq!(f.mana_cost.to_string(), "{3}");
        assert_eq!(f.types, ["Artifact"]);
        assert_eq!((f.power, f.toughness), (None, None));
        assert!(f.keywords.is_empty());
        assert!(f.triggered_abilities.is_empty());
        assert!(f.spell_effect.is_empty());
        assert!(f.static_abilities.is_empty());
        assert!(f.targeting.is_none());
        let [mana, cycling] = f.activated_abilities.as_slice() else {
            panic!("{}: two activated abilities", card.id)
        };
        assert_eq!(mana.presentation, AbilityPresentation::OracleLines(vec![1]));
        assert_eq!(mana.costs, [AbilityCost::Tap]);
        assert!(mana.is_mana_ability());
        assert!(
            matches!(
                mana.effect.as_slice(),
                [SpellEffectKind::ProduceMana { options, .. }]
                    if options.len() == 3
                        && amounts(&options[0]) == mask(card.colors[0])
                        && amounts(&options[1]) == mask(card.colors[1])
                        && amounts(&options[2]) == mask(card.colors[2])
            ),
            "{}: three printed options",
            card.id
        );
        assert_eq!(
            cycling.presentation,
            AbilityPresentation::OracleLines(vec![2])
        );
        assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
        assert!(
            matches!(&cycling.costs[..], [AbilityCost::Mana(cost), AbilityCost::DiscardSelf] if cost.to_string() == "{2}"),
            "{}: cycling cost",
            card.id
        );
        assert!(
            matches!(cycling.effect.as_slice(), [SpellEffectKind::Draw { count, .. }] if *count == tricerules_cards::primitives::Amount::Fixed(1)),
            "{}: cycling draw",
            card.id
        );
    }
}
