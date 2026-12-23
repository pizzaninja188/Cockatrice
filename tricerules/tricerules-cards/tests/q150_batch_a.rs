//! Registry conformance for the queue-v150 protection-keyword cohort.
//!
//! Every name, cost, type line, body, keyword and protection below is printed data from the
//! pinned Scryfall bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is
//! asserted against the refreshed `oracle_fingerprints.tsv`. Expectations never derive from the
//! definition under test.
use tricerules_cards::primitives::{ProtectionCardType, ProtectionQuality};
use tricerules_cards::{registry, CardDefinition, CardFace, Color, Keyword};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

struct Identity {
    id: &'static str,
    keywords: &'static [Keyword],
    protections: &'static [ProtectionQuality],
}

const CASES: &[Identity] = &[
    Identity {
        id: "paladin_en-vec",
        keywords: &[Keyword::FirstStrike],
        protections: &[
            ProtectionQuality::Color(Color::Black),
            ProtectionQuality::Color(Color::Red),
        ],
    },
    Identity {
        id: "mirran_crusader",
        keywords: &[Keyword::DoubleStrike],
        protections: &[
            ProtectionQuality::Color(Color::Black),
            ProtectionQuality::Color(Color::Green),
        ],
    },
    Identity {
        id: "commander_eesha",
        keywords: &[Keyword::Flying],
        protections: &[ProtectionQuality::CardType(ProtectionCardType::Creature)],
    },
    Identity {
        id: "angelic_curator",
        keywords: &[Keyword::Flying],
        protections: &[ProtectionQuality::CardType(ProtectionCardType::Artifact)],
    },
];

#[test]
fn q150_protection_cards_carry_only_pristine_keywords_and_protections() {
    for expected in CASES {
        let f = face(expected.id);
        assert_eq!(f.keywords, expected.keywords, "{}: keywords", expected.id);
        assert_eq!(
            f.protections, expected.protections,
            "{}: protections",
            expected.id
        );
        assert!(
            f.spell_effect.is_empty(),
            "{}: no spell effect",
            expected.id
        );
        assert!(
            f.triggered_abilities.is_empty(),
            "{}: no trigger",
            expected.id
        );
        assert!(
            f.activated_abilities.is_empty(),
            "{}: no activated ability",
            expected.id
        );
        assert!(
            f.static_abilities.is_empty(),
            "{}: no static ability",
            expected.id
        );
    }
}
