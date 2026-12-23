//! Registry conformance for the queue-v32 self-sacrifice ping cohort.
use tricerules_cards::primitives::{AbilityCost, SpellEffectKind};
use tricerules_cards::{AbilityPresentation, Layout};

struct Card {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    types: &'static [&'static str],
    body: Option<(i32, i32)>,
    amount: u32,
}

const CARDS: &[Card] = &[
    Card {
        id: "mogg_fanatic",
        name: "Mogg Fanatic",
        mana_cost: "{R}",
        types: &["Creature", "Goblin"],
        body: Some((1, 1)),
        amount: 1,
    },
    Card {
        id: "moonglove_extract",
        name: "Moonglove Extract",
        mana_cost: "{3}",
        types: &["Artifact"],
        body: None,
        amount: 2,
    },
    Card {
        id: "seal_of_fire",
        name: "Seal of Fire",
        mana_cost: "{R}",
        types: &["Enchantment"],
        body: None,
        amount: 2,
    },
    Card {
        id: "shock_troops",
        name: "Shock Troops",
        mana_cost: "{3}{R}",
        types: &["Creature", "Human", "Soldier"],
        body: Some((2, 2)),
        amount: 2,
    },
];

#[test]
fn q32_self_sac_ping_batch_maps_definitions() {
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
        assert_eq!(f.mana_cost.to_string(), card.mana_cost);
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            card.types.to_vec()
        );
        assert_eq!(
            (f.power, f.toughness),
            match card.body {
                Some((power, toughness)) => (Some(power), Some(toughness)),
                None => (None, None),
            }
        );
        assert!(f.keywords.is_empty());
        assert!(f.triggered_abilities.is_empty());
        assert!(f.static_abilities.is_empty());
        assert!(f.spell_effect.is_empty());
        assert!(f.targeting.is_none());
        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{}: one activated ability", card.id)
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![1])
        );
        assert_eq!(ability.costs, [AbilityCost::SacrificeSelf]);
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::DamageTarget { amount, target }]
                    if amount == &tricerules_cards::primitives::Amount::Fixed(card.amount)
                        && target.kind == tricerules_cards::primitives::TargetKind::AnyTarget
            ),
            "{}: any-target damage",
            card.id
        );
    }
}
