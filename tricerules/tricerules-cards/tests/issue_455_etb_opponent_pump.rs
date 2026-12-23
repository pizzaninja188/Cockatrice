//! Issue #455 registry and presentation conformance for the ETB opponent-pump family cohort.
//!
//! Burrog Befuddler, Ambush Gigapede, and Sinister Cryologist each print exactly
//! `When this creature enters, target creature an opponent controls gets <power>/<toughness> until
//! end of turn.` in the pinned Scryfall snapshot `27bf3214-1271-490b-bdfe-c0be6c23d02e`. Exact
//! Scryfall records and `rulings_uri` responses were fetched 2026-09-20; none returned a ruling.
//! The expectations below are the reviewed printed Oracle behavior and the shipped typed
//! vocabulary, not a copy of generator output. CR 603.6a (entry triggers), CR 115.1 (targets and
//! controller scope), CR 613.4c (power/toughness modifying effects), and CR 702.185 (Warp) govern
//! the asserted shapes.

use tricerules_cards::primitives::{EffectSubject, SpellEffectKind, TargetController};

#[test]
fn issue_455_shipped_minus_two_zero_identities_are_unchanged() {
    for id in ["cogwork_wrestler", "humbling_elder"] {
        let face = tricerules_cards::registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing shipped {id}"))
            .primary_face();
        let [SpellEffectKind::PumpTarget {
            power,
            toughness,
            subject,
            ..
        }] = face.triggered_abilities[0].effect.as_slice()
        else {
            panic!("{id} must keep its typed pump");
        };
        assert_eq!((*power, *toughness), (-2, 0), "{id}");
        let EffectSubject::Chosen(filter) = subject else {
            panic!("{id} pumps a chosen target");
        };
        assert_eq!(filter.controller, TargetController::Opponent, "{id}");
    }
}
