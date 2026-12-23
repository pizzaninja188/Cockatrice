use tricerules_cards::primitives::{EffectSubject, SpellEffectKind, TargetKind};
use tricerules_cards::{AbilityCost, ActivationTiming, Amount, CounterKind};

#[test]
fn issue_291_reuses_the_predefined_mutagen_token_contract() {
    let registry = tricerules_cards::registry::global();
    let token = registry
        .get("mutagen")
        .expect("Mutagen token")
        .primary_face();
    assert!(registry.is_token("mutagen"));
    assert_eq!(token.types, ["Artifact", "Mutagen"]);
    let [ability] = token.activated_abilities.as_slice() else {
        panic!("Mutagen must have exactly one activated ability");
    };
    assert_eq!(ability.timing, ActivationTiming::SorcerySpeed);
    assert!(matches!(
        ability.costs.as_slice(),
        [AbilityCost::Mana(cost), AbilityCost::Tap, AbilityCost::SacrificeSelf]
            if cost.to_string() == "{1}"
    ));
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Chosen(target),
        }] if target.kind == TargetKind::Creature
    ));
}
