use tricerules_cards::primitives::{
    EffectContext, EffectSubject, ObjectFilter, SpellEffectKind, TargetKind,
};

fn double(target: ObjectFilter) -> SpellEffectKind {
    SpellEffectKind::DoubleCounters {
        counter: None,
        subject: EffectSubject::Chosen(Box::new(target)),
    }
}

#[test]
fn counter_doubling_rejects_player_and_mixed_player_target_filters() {
    for kind in [
        TargetKind::AnyPlayer,
        TargetKind::OpponentPlayer,
        TargetKind::AnyTarget,
    ] {
        let target = ObjectFilter {
            kind,
            ..Default::default()
        };
        assert!(double(target).validate(EffectContext::Ability).is_err());
    }
    let target = ObjectFilter {
        any_of: Some(vec![
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                ..Default::default()
            },
            ObjectFilter {
                kind: TargetKind::AnyPlayer,
                ..Default::default()
            },
        ]),
        ..Default::default()
    };
    assert!(double(target).validate(EffectContext::Ability).is_err());
    assert!(double(ObjectFilter {
        kind: TargetKind::AnyPermanent,
        ..Default::default()
    })
    .validate(EffectContext::Ability)
    .is_ok());
}
