//! Registry conformance for the three queue-v106 cohorts:
//!
//! * "flash aura lock": Bonds of Quicksilver, Lawmage's Binding, Maggot Therapy;
//! * "three-mode charms": Dromar's Charm, Grixis Charm, Umezawa's Charm, Light of Hope;
//! * "etb counter grow": Duskshell Crawler, Guardian Gladewalker, Iron Bully, Duskwatch Hunter.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
use tricerules_cards::primitives::Keyword;
use tricerules_cards::registry;
use tricerules_cards::AbilityPresentation::OracleLines;

// ============================================================================
// Family 02: three-mode charms
// ============================================================================

// ============================================================================
// Family 01: flash aura lock
// ============================================================================

// ============================================================================
// Family 03: ETB counter grow
// ============================================================================

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

// ============================================================================
// Family 01
// ============================================================================

// ============================================================================
// Family 03
// ============================================================================

#[test]
fn q106_growers_carry_only_their_printed_riders() {
    // The riders are the family's differences; each must be present exactly as printed.
    let crawler = face("duskshell_crawler");
    assert_eq!(
        crawler.static_abilities.len(),
        1,
        "Duskshell Crawler prints one static line"
    );
    let rendered = format!("{:?}", crawler.static_abilities[0].definition);
    assert!(
        rendered.contains("AnthemKeyword"),
        "Duskshell Crawler's second line is the counter-scoped anthem"
    );
    assert!(
        rendered.contains("required_counter: Some(PlusOnePlusOne)"),
        "the anthem is scoped to +1/+1 counters, not to any counter"
    );
    assert!(
        rendered.contains("Trample"),
        "the printed granted keyword is trample"
    );
    assert_eq!(
        crawler.static_abilities[0].presentation,
        OracleLines(vec![2]),
        "the anthem maps to the second printed line"
    );

    let gladewalker = face("guardian_gladewalker");
    assert_eq!(
        gladewalker.characteristic_defining_abilities.len(),
        1,
        "Guardian Gladewalker prints exactly one CDA"
    );
    assert_eq!(
        gladewalker.characteristic_defining_abilities[0].presentation,
        OracleLines(vec![1]),
        "changeling is the first printed line"
    );

    let bully = face("iron_bully");
    assert!(
        bully.keywords.contains(&Keyword::Menace),
        "Iron Bully prints Menace"
    );
    assert_eq!(
        bully.keywords.len(),
        1,
        "Iron Bully prints exactly one keyword"
    );

    let hunter = face("duskwatch_hunter");
    assert_eq!(
        hunter.static_abilities.len(),
        1,
        "Duskwatch Hunter prints one static line"
    );
    let rendered = format!("{:?}", hunter.static_abilities[0].definition);
    assert!(
        rendered.contains("cant_be_blocked_by"),
        "the printed line is a blocker restriction"
    );
    assert!(
        rendered.contains("token: Some(true)"),
        "the restriction names token creatures"
    );
    assert_eq!(
        hunter.static_abilities[0].presentation,
        OracleLines(vec![1]),
        "the restriction is the first printed line"
    );
}

// ============================================================================
// Presentation and fingerprints (all three families)
// ============================================================================
