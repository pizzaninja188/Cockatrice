use tricerules_cards::primitives::{ActivationTiming, EffectSubject, TargetController, TargetKind};
use tricerules_cards::{AbilityCost, AbilityPresentation, SpellEffectKind};

#[test]
fn issue_206_map_token_has_the_exact_explore_activation() {
    let registry = tricerules_cards::registry::global();
    assert!(registry.is_token("map"));
    let map = registry.get("map").expect("Map token");
    let face = map.primary_face();
    assert_eq!(map.name, "Map");
    assert_eq!(face.types, ["Artifact", "Map"]);
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("Map has one activated ability");
    };
    // Token templates cannot bind a normal-card Oracle fingerprint.
    assert_eq!(ability.presentation, AbilityPresentation::Fallback);
    assert_eq!(ability.fallback_text("Map"),
        "{1}, {T}, Sacrifice Map: Target creature you control explores. Activate only as a sorcery.");
    assert_eq!(ability.timing, ActivationTiming::SorcerySpeed);
    assert!(matches!(
        ability.costs.as_slice(),
        [AbilityCost::Mana(cost), AbilityCost::Tap, AbilityCost::SacrificeSelf]
            if cost.to_string() == "{1}"
    ));
    let [SpellEffectKind::Explore {
        subject: EffectSubject::Chosen(filter),
    }] = ability.effect.as_slice()
    else {
        panic!("Map makes one chosen creature explore");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::You);
}
