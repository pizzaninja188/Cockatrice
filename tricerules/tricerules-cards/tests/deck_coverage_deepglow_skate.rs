use tricerules_cards::primitives::{EffectContext, ObjectFilter, SpellEffectKind, TargetKind};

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
        assert!(SpellEffectKind::DoubleCounters { target }
            .validate(EffectContext::Ability)
            .is_err());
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
    assert!(SpellEffectKind::DoubleCounters { target }
        .validate(EffectContext::Ability)
        .is_err());
    assert!(SpellEffectKind::DoubleCounters {
        target: ObjectFilter {
            kind: TargetKind::AnyPermanent,
            ..Default::default()
        }
    }
    .validate(EffectContext::Ability)
    .is_ok());
}
