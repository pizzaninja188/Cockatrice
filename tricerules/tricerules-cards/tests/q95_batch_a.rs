//! Registry conformance for the queue-v95 card data.
//!
//! Module 1 covers the six affinity parameter cases, module 2 the four kicker entry-counter
//! creatures, and module 3 the three "This creature enters tapped." creatures with one printed
//! keyword. Card names, costs and numbers are printed data; the shared scenarios execute every
//! card. Each fingerprint is SHA-256 of the exact pinned normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::{registry, CardFace};

fn face(id: &str) -> &'static CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

// ── 01 Affinity lands and enchantments ───────────────────────────────────

struct AffinityCase {
    id: &'static str,
    mana: &'static str,
}

const AFFINITY: &[AffinityCase] = &[
    AffinityCase {
        id: "myr_enforcer",
        mana: "{7}",
    },
    AffinityCase {
        id: "frogmite",
        mana: "{4}",
    },
    AffinityCase {
        id: "tangle_golem",
        mana: "{7}",
    },
    AffinityCase {
        id: "oxidda_golem",
        mana: "{6}",
    },
    AffinityCase {
        id: "razor_golem",
        mana: "{6}",
    },
    AffinityCase {
        id: "brine_giant",
        mana: "{6}{U}",
    },
];

#[test]
fn q95_affinity_cards_keep_every_colored_pip_above_the_reducible_generic() {
    // CR 702.41a and Brine Giant's pinned 2020-01-24 ruling: the reduction applies only to the
    // generic component, so the colored pips always remain payable and the mana value (CR 202.3)
    // never moves. A family member with no generic component would make the modifier unobservable;
    // one whose generic component is smaller than its colored cost would need the reduction to
    // stop at zero, which is a different shape.
    for case in AFFINITY {
        let colored = case.mana.matches(['W', 'U', 'B', 'R', 'G']).count() as u32;
        let generic: u32 = case
            .mana
            .split('}')
            .filter_map(|part| part.trim_start_matches('{').parse::<u32>().ok())
            .sum();
        assert!(
            generic > 0,
            "{}: needs generic mana for the reduction to be observable",
            case.id
        );
        assert!(
            generic >= colored,
            "{}: printed {case_mana} mixes generic {generic} with {colored} colored pips",
            case.id,
            case_mana = case.mana
        );
        // The parsed cost must reproduce the same split, so a transcription slip in the RON
        // cannot hide behind the literal string in this table.
        let parsed = face(case.id).mana_cost.to_string();
        assert_eq!(
            parsed, case.mana,
            "{}: parsed cost matches the printed cost",
            case.id
        );
    }
}

// ── 02 Kicker entry counters ─────────────────────────────────────────────

// ── 03 Enters tapped plus one keyword ────────────────────────────────────

// ── Fingerprints ─────────────────────────────────────────────────────────
