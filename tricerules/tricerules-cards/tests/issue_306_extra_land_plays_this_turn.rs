//! Issue #306: "You may play [up to N] additional land[s] this turn" (CR 305.2, 611.2a, 514.2)
//! through `SpellEffectKind::ExtraLandPlaysThisTurn`.

use tricerules_cards::primitives::SpellEffectKind;

#[test]
fn issue_306_extra_land_plays_this_turn_round_trips() {
    let parsed: SpellEffectKind = ron::from_str("ExtraLandPlaysThisTurn(count: 3)").expect("parse");
    assert_eq!(parsed, SpellEffectKind::ExtraLandPlaysThisTurn { count: 3 });
    assert_eq!(
        ron::to_string(&parsed).expect("serialize"),
        "ExtraLandPlaysThisTurn(count:3)"
    );
}
