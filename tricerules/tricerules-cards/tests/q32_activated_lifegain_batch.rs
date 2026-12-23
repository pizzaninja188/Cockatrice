//! Registry conformance for the queue-v32 activated life-gain cohort.
use tricerules_cards::primitives::{AbilityCost, Amount, SpellEffectKind};
use tricerules_cards::{AbilityPresentation, Layout};

struct Card {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    types: &'static [&'static str],
    body: Option<(i32, i32)>,
    activation: &'static str,
    amount: u32,
}

const CARDS: &[Card] = &[
    Card {
        id: "fountain_of_youth",
        name: "Fountain of Youth",
        mana_cost: "{0}",
        types: &["Artifact"],
        body: None,
        activation: "{2}",
        amount: 1,
    },
    Card {
        id: "stone_haven_medic",
        name: "Stone Haven Medic",
        mana_cost: "{1}{W}",
        types: &["Creature", "Kor", "Cleric"],
        body: Some((1, 3)),
        activation: "{W}",
        amount: 1,
    },
    Card {
        id: "tanglebloom",
        name: "Tanglebloom",
        mana_cost: "{1}",
        types: &["Artifact"],
        body: None,
        activation: "{1}",
        amount: 1,
    },
    Card {
        id: "tower_of_eons",
        name: "Tower of Eons",
        mana_cost: "{4}",
        types: &["Artifact"],
        body: None,
        activation: "{8}",
        amount: 10,
    },
];

#[test]
fn q32_activated_lifegain_batch_maps_definitions() {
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
        assert!(
            matches!(&ability.costs[..], [AbilityCost::Mana(cost), AbilityCost::Tap] if cost.to_string() == card.activation),
            "{}: printed mana plus tap",
            card.id
        );
        assert!(
            matches!(ability.effect.as_slice(), [SpellEffectKind::GainLife { amount, .. }] if amount == &Amount::Fixed(card.amount)),
            "{}: printed life",
            card.id
        );
    }
}
