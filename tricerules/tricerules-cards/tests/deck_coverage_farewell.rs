use tricerules_cards::primitives::{EffectContext, ObjectFilter, SpellEffectKind, TargetKind};

#[test]
fn mass_exile_rejects_player_and_relative_owner_controller_filters() {
    use tricerules_cards::primitives::TargetController;
    for kind in [
        TargetKind::AnyPlayer,
        TargetKind::AnyTarget,
        TargetKind::OpponentPlayer,
    ] {
        let effect = SpellEffectKind::ExileAll {
            kind: ObjectFilter {
                kind,
                ..Default::default()
            },
            until_source_leaves: false,
            max_mana_value_limit: None,
        };
        assert!(effect.validate(EffectContext::Spell).is_err());
    }
    let effect = SpellEffectKind::ExileAll {
        kind: ObjectFilter {
            kind: TargetKind::AnyPermanent,
            controller: TargetController::You,
            ..Default::default()
        },
        until_source_leaves: false,
        max_mana_value_limit: None,
    };
    assert!(effect.validate(EffectContext::Spell).is_err());
    assert!(SpellEffectKind::ExileAll {
        kind: ObjectFilter {
            kind: TargetKind::Creature,
            ..Default::default()
        },
        until_source_leaves: false,
        max_mana_value_limit: None,
    }
    .validate(EffectContext::Spell)
    .is_ok());
}
