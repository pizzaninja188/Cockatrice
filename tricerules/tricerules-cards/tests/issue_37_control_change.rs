use tricerules_cards::primitives::{EffectSubject, ObjectFilter, SpellEffectKind};
use tricerules_cards::Keyword;

#[test]
fn issue_37_cards_are_registered_as_complete() {
    let registry = tricerules_cards::registry::global();
    for id in [
        "mind_control",
        "confiscate",
        "act_of_treason",
        "threaten",
        "cartouche_of_knowledge",
    ] {
        registry
            .get(id)
            .unwrap_or_else(|| panic!("{id} must be registered"));
    }
}

#[test]
fn temporary_control_spells_preserve_their_oracle_effect_order() {
    let registry = tricerules_cards::registry::global();
    let target = ObjectFilter::default_creature();
    let chosen = EffectSubject::Chosen(Box::new(target.clone()));
    let control = SpellEffectKind::GainControl {
        target: target.clone(),
        duration: tricerules_cards::GainControlDuration::UntilEndOfTurn,
    };
    let untap = SpellEffectKind::Untap {
        subject: chosen.clone(),
    };
    let haste = SpellEffectKind::GrantKeywords {
        subject: chosen,
        keywords: vec![Keyword::Haste],
    };

    assert_eq!(
        registry
            .get("act_of_treason")
            .expect("Act of Treason")
            .primary_face()
            .spell_effect,
        [control.clone(), untap.clone(), haste.clone()]
    );
    assert_eq!(
        registry
            .get("threaten")
            .expect("Threaten")
            .primary_face()
            .spell_effect,
        [untap, control, haste]
    );
}
