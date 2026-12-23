use tricerules_cards::primitives::{EffectContext, ObjectFilter, TargetController, TargetKind};
use tricerules_cards::{MassPlayerSet, SpellEffectKind};

#[test]
fn mass_sacrifice_rejects_player_and_relative_controller_filters() {
    for filter in [
        ObjectFilter {
            kind: TargetKind::AnyPlayer,
            ..Default::default()
        },
        ObjectFilter {
            kind: TargetKind::AnyTarget,
            ..Default::default()
        },
        ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            ..Default::default()
        },
    ] {
        assert!(SpellEffectKind::SacrificeAll {
            players: MassPlayerSet::All,
            filter
        }
        .validate(EffectContext::Spell)
        .is_err());
    }
    assert!(SpellEffectKind::SacrificeAll {
        players: MassPlayerSet::TargetedPlayer {
            group_index: 0,
            kind: TargetKind::AnyPlayer
        },
        filter: ObjectFilter {
            kind: TargetKind::Creature,
            ..Default::default()
        },
    }
    .validate(EffectContext::Spell)
    .is_ok());
    assert!(SpellEffectKind::SacrificeAll {
        players: MassPlayerSet::TargetedPlayer {
            group_index: 0,
            kind: TargetKind::Creature
        },
        filter: ObjectFilter {
            kind: TargetKind::Creature,
            ..Default::default()
        },
    }
    .validate(EffectContext::Spell)
    .is_err());
}
