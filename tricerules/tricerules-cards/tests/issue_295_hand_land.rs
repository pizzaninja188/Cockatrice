//! Issue #295: the reviewed mappings of the two draw-three, may-put-a-land spells.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    CardTypeFilter, PlayerRecipient, SpellEffectKind, ZoneCardFilter,
};
use tricerules_cards::Amount;

#[test]
fn issue_295_cards_draw_then_may_put_a_land_tapped() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana_cost, types) in [
        (
            "lessons_from_life",
            "Lessons from Life",
            "{2}{G}{U}",
            &["Sorcery"][..],
        ),
        (
            "embrace_the_paradox",
            "Embrace the Paradox",
            "{3}{G}{U}",
            &["Instant"][..],
        ),
    ] {
        assert_eq!(registry.id_for_name(name), Some(id));
        let face = FaceExpectation {
            id,
            name,
            face_id: id,
            mana_cost,
            types,
            keywords: &[],
            power_toughness: None,
        }
        .check();
        assert!(face.targeting.is_none(), "{id}: no target");
        assert_eq!(
            face.spell_effect,
            [
                SpellEffectKind::Draw {
                    who: PlayerRecipient::Controller,
                    count: Amount::Fixed(3),
                },
                SpellEffectKind::PutPermanentFromHand {
                    filter: Some(ZoneCardFilter {
                        card_type: Some(CardTypeFilter::Land),
                        ..ZoneCardFilter::default()
                    }),
                    max_mana_value: None,
                    up_to_count: 1,
                    tapped: true,
                },
            ],
            "{id}"
        );
    }
}
