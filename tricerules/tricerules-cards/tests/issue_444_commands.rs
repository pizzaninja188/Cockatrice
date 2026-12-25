//! Pinned Oracle identities 7fe5baab-b182-4cd9-bea5-912ce9b1464a and
//! ecc4e230-a546-4cb4-987c-87300060bbe2. Grub's Command stays unregistered while #446 owns its
//! final printed bullet; #445 shipped Ashling's and Brigid's Command.

use tricerules_cards::primitives::{
    CreatureScopeController, MassPlayerSet, SpellEffectKind, TargetKind,
};

#[test]
fn issue_444_mass_modes_bind_one_player_and_keep_ordered_instructions() {
    let registry = tricerules_cards::registry::global();
    let sygg = registry
        .get("syggs_command")
        .unwrap()
        .primary_face()
        .modal_spell
        .as_ref()
        .unwrap();
    let trystan = registry
        .get("trystans_command")
        .unwrap()
        .primary_face()
        .modal_spell
        .as_ref()
        .unwrap();
    assert!(
        matches!(&sygg.modes[1].effects[..], [SpellEffectKind::GrantKeywordsAll { filter, keywords, .. }]
        if matches!(filter.controller, Some(CreatureScopeController::TargetedPlayer { group_index: 0, kind: TargetKind::AnyPlayer }))
            && keywords == &[tricerules_cards::Keyword::Lifelink])
    );
    assert!(
        matches!(&trystan.modes[3].effects[..], [SpellEffectKind::PumpAll { filter, power: 3, toughness: 3, scale: None }, SpellEffectKind::UntapAll { players: MassPlayerSet::TargetedPlayer { group_index: 0, kind: TargetKind::AnyPlayer }, .. }]
        if matches!(filter.controller, Some(CreatureScopeController::TargetedPlayer { group_index: 0, kind: TargetKind::AnyPlayer })))
    );
    for mode in [&sygg.modes[1], &trystan.modes[3]] {
        let group = &mode
            .targeting
            .as_ref()
            .expect("authored target group")
            .groups[0];
        assert_eq!((group.min, group.max), (1, 1));
        assert_eq!(group.effect_indices.len(), mode.effects.len());
        assert_eq!(
            crate::common::compiled_legacy_target_prompt(&mode.effects, mode.targeting.as_ref(), 0),
            "Choose target player"
        );
    }
    let return_mode = &trystan.modes[1];
    let return_group = &return_mode.targeting.as_ref().unwrap().groups[0];
    assert_eq!((return_group.min, return_group.max), (1, 2));
    assert!(return_group.prompt.is_empty());
    assert!(matches!(
        return_mode.effects.as_slice(),
        [SpellEffectKind::MoveGraveyardCards { filter, .. }]
            if filter.card.as_ref() == Some(&crate::common::permanent_card_filter())
    ));
    assert_eq!(
        crate::common::compiled_legacy_target_prompt(
            &return_mode.effects,
            return_mode.targeting.as_ref(),
            0,
        ),
        "Choose one or two target permanent cards from your graveyard"
    );
}
