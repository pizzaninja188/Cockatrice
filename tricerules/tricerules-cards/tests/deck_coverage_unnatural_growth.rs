use tricerules_cards::primitives::{
    CreatureScopeController, CreatureScopeFilter, EffectContext, SpellEffectKind, TargetKind,
};

#[test]
fn growth_instruction_validates_scope_and_shared_player_target_roles() {
    let valid = SpellEffectKind::DoublePowerToughnessAll {
        filter: CreatureScopeFilter {
            controller: Some(CreatureScopeController::TargetedPlayer {
                group_index: 7,
                kind: TargetKind::AnyPlayer,
            }),
            ..Default::default()
        },
    };
    valid.validate(EffectContext::Ability).unwrap();
    assert_eq!(valid.target_roles().len(), 1);
    let invalid_player = SpellEffectKind::DoublePowerToughnessAll {
        filter: CreatureScopeFilter {
            controller: Some(CreatureScopeController::TargetedPlayer {
                group_index: 7,
                kind: TargetKind::Creature,
            }),
            ..Default::default()
        },
    };
    assert!(invalid_player.validate(EffectContext::Ability).is_err());
    let invalid_filter = SpellEffectKind::DoublePowerToughnessAll {
        filter: CreatureScopeFilter {
            matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                kind: tricerules_cards::primitives::TargetKind::Creature,
                name: Some(" ".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
    };
    assert!(invalid_filter.validate(EffectContext::Ability).is_err());
    let encoded = ron::to_string(&valid).unwrap();
    assert_eq!(ron::from_str::<SpellEffectKind>(&encoded).unwrap(), valid);
}
