use tricerules_cards::primitives::{
    EffectContext, LibraryBottomOrder, SpellEffectKind, ZoneCardFilter,
};

#[test]
fn issue_228_bounds_and_unfiltered_selection_are_validated() {
    for (count, min, max, valid) in [
        (3, 2, 2, true),
        (3, 0, 1, true),
        (0, 0, 1, false),
        (2, 2, 1, false),
        (2, 0, 3, false),
        (2, 0, 0, false),
    ] {
        let mut effect = SpellEffectKind::LookChooseToHand {
            count: tricerules_cards::Amount::Fixed(count),
            filter: None,
            min,
            max,
            reveal: false,
            bottom_order: LibraryBottomOrder::Chosen,
        };
        assert_eq!(effect.validate(EffectContext::Spell).is_ok(), valid);
        if let SpellEffectKind::LookChooseToHand { filter, .. } = &mut effect {
            *filter = Some(ZoneCardFilter::default());
        }
        assert!(
            effect.validate(EffectContext::Spell).is_err(),
            "empty filters still fail closed"
        );
    }
}
