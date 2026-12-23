//! Issue #355: "End the turn" (CR 725.1) through Time Stop, Ultima and Sundial of the Infinite.

use tricerules_cards::primitives::SpellEffectKind;

#[test]
fn issue_355_end_the_turn_round_trips_as_a_bare_instruction() {
    let parsed: SpellEffectKind = ron::from_str("EndTheTurn").expect("parse");
    assert_eq!(parsed, SpellEffectKind::EndTheTurn);
    assert_eq!(ron::to_string(&parsed).expect("serialize"), "EndTheTurn");
}
