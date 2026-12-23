//! Issue #551: `Keyword::Fear` (CR 702.36) and its first complete cards: six printed-fear
//! creatures, Nezumi Cutthroat, Undercity Shade, and the Fear and Cursed Flesh Auras.

use tricerules_cards::Keyword;

#[test]
fn issue_551_fear_keyword_round_trips_and_is_not_a_counter_kind() {
    assert_eq!(Keyword::Fear.as_str(), "Fear");
    let ron = ron::to_string(&Keyword::Fear).expect("serialize");
    assert_eq!(ron, "Fear");
    assert_eq!(
        ron::from_str::<Keyword>("Fear").expect("deserialize"),
        Keyword::Fear
    );
    // CR 122.1b does not list fear among keyword counters.
    assert!(!Keyword::Fear.can_be_keyword_counter());
    assert!(Keyword::Fear.permanent_presentation_rank().is_some());
}
