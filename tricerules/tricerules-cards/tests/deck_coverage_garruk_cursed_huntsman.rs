//! Exact Garruk identity and the ordered -3 loyalty ability.
use tricerules_cards::primitives::{
    AbilityCost, Amount, Color, CounterKind, PlaneswalkerCounterSubtype, PlayerRecipient,
    SpellEffectKind, TriggerCondition,
};
use tricerules_cards::AbilityPresentation;

#[test]
fn garruk_zero_creates_two_exact_wolves_with_a_death_trigger() {
    let registry = tricerules_cards::registry::global();
    let card = registry
        .get("garruk,_cursed_huntsman")
        .expect("Garruk, Cursed Huntsman must be registered");
    let ability = card
        .primary_face()
        .activated_abilities
        .iter()
        .find(|ability| ability.ability_id.as_str() == "activated_01")
        .expect("Garruk has the 0 loyalty ability");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.costs, [AbilityCost::Loyalty(0)]);
    assert!(ability.program.is_none() && ability.targeting.is_none());
    assert!(
        matches!(ability.effect.as_slice(), [SpellEffectKind::CreateTokens {
        token, count: Amount::Fixed(2), who: PlayerRecipient::Controller,
        tapped: false, sacrifice_timing: None,
        power_toughness: None,
    }] if token == "wolf_bg_2_2_garruk_loyalty")
    );

    let token_id = "wolf_bg_2_2_garruk_loyalty";
    assert!(registry.is_token(token_id));
    let wolf = registry
        .get(token_id)
        .expect("Garruk's Wolf token definition")
        .primary_face();
    assert_eq!(wolf.name, "Wolf");
    assert_eq!(wolf.face_id.as_str(), "wolf");
    assert_eq!(wolf.types, ["Creature", "Wolf"]);
    assert_eq!(wolf.colors(), [Color::Black, Color::Green]);
    assert_eq!((wolf.power, wolf.toughness), (Some(2), Some(2)));
    let [death] = wolf.triggered_abilities.as_slice() else {
        panic!("one Wolf death trigger")
    };
    assert_eq!(death.ability_id.as_str(), "triggered_01");
    assert_eq!(death.presentation, AbilityPresentation::Fallback);
    assert_eq!(death.trigger, TriggerCondition::WhenSelfDies);
    assert!(death.program.is_none() && death.targeting.is_none());
    assert!(matches!(
        death.effect.as_slice(),
        [SpellEffectKind::PutCountersAllPlaneswalkers {
            counter: CounterKind::Loyalty,
            count: Amount::Fixed(1),
            exclude_self: false,
            subtype: Some(PlaneswalkerCounterSubtype::Garruk),
        }]
    ));
}
