use tricerules_cards::primitives::{
    EffectSubject, GameCondition, RelativePlayerSet, SpellEffectKind,
};
use tricerules_cards::{AbilityCost, Keyword};

fn face(card_id: &str) -> &'static tricerules_cards::CardFace {
    let definition = tricerules_cards::registry::global()
        .get(card_id)
        .unwrap_or_else(|| panic!("{card_id} must be registered"));
    definition.primary_face()
}

#[test]
fn goblin_bird_grabber_grants_flying_to_itself_without_a_target() {
    let face = face("goblin_bird-grabber");
    let ability = &face.activated_abilities[0];
    assert!(matches!(
        ability.costs.as_slice(),
        [AbilityCost::Mana(mana)] if mana.to_string() == "{R}"
    ));
    assert!(matches!(
        ability.conditions.as_slice(),
        [GameCondition::Quantity { count: tricerules_cards::primitives::CountExpression::BattlefieldCreatures { filter }, min: Some(1), max: None }]
            if filter.controllers == RelativePlayerSet::Controller
                && filter.matching.required_keywords == [Keyword::Flying]
    ));
    assert_eq!(
        ability.effect,
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords: vec![Keyword::Flying],
        }]
    );
}
