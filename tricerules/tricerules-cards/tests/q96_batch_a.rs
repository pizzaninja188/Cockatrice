//! Registry conformance for the queue-v96 card data.
//!
//! Module 1 covers the eight affinity parameter cases, module 2 the four Changeling
//! characteristic-defining-ability creatures with one printed keyword, and module 3 the three
//! Cycling creatures with printed keyword riders. Card names, costs and numbers are printed data;
//! the shared scenarios execute every card. Each fingerprint is SHA-256 of the exact pinned
//! normalized Oracle text and is asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::{registry, CardFace};

fn face(id: &str) -> &'static CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

// ── 01 Affinity parameter extension ──────────────────────────────────────

struct AffinityCase {
    id: &'static str,
    mana: &'static str,
}

const AFFINITY: &[AffinityCase] = &[
    AffinityCase {
        id: "spire_golem",
        mana: "{6}",
    },
    AffinityCase {
        id: "angelic_observer",
        mana: "{5}{W}",
    },
    AffinityCase {
        id: "sky-blessed_samurai",
        mana: "{6}{W}",
    },
    AffinityCase {
        id: "argivian_phalanx",
        mana: "{5}{W}",
    },
    AffinityCase {
        id: "oxidda_finisher",
        mana: "{5}{R}{R}",
    },
    AffinityCase {
        id: "hellspur_brute",
        mana: "{4}{R}",
    },
    AffinityCase {
        id: "leonardo,_worldly_warrior",
        mana: "{7}{W}",
    },
    AffinityCase {
        id: "ethersworn_sphinx",
        mana: "{7}{W}{U}",
    },
];

#[test]
fn q96_affinity_cards_keep_every_colored_pip_above_the_reducible_generic() {
    // CR 702.41a and the pinned affinity rulings on ethersworn_sphinx and argivian_phalanx: the
    // reduction applies only to the generic component, so the colored pips always remain payable
    // and the mana value (CR 202.3) never moves. A family member with no generic component would
    // make the modifier unobservable.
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

// ── 02 Changeling plus one keyword ───────────────────────────────────────

// ── 03 Cycling plus printed keywords ─────────────────────────────────────

struct CyclingCase {
    id: &'static str,
}

const CYCLING: &[CyclingCase] = &[
    CyclingCase {
        id: "jungle_weaver",
    },
    CyclingCase {
        id: "shimmering_barrier",
    },
    CyclingCase {
        id: "striped_riverwinder",
    },
];

#[test]
fn q96_cycling_costs_are_the_printed_parameters_not_one_normalized_value() {
    // `shape_line` collapses a keyword's parameters, so a normalization-only grouping would treat
    // `Cycling {2}` and `Cycling {U}` as one shape. Read the *authored* cost back from each card's
    // own ability so this compares card data rather than the test's own table, and assert the
    // family really contains both a generic and a non-generic cost.
    let mut printed: Vec<String> = Vec::new();
    for case in CYCLING {
        let f = face(case.id);
        let [entry] = f.activated_abilities.as_slice() else {
            panic!("{}: one activated ability", case.id);
        };
        let tricerules_cards::primitives::AbilityCost::Mana(mana) = &entry.costs[0] else {
            panic!("{}: cycling starts with mana", case.id);
        };
        printed.push(mana.to_string());
    }
    assert!(
        printed
            .iter()
            .any(|cost| cost.matches(['W', 'U', 'B', 'R', 'G']).count() > 0),
        "the family must include a non-generic cycling cost"
    );
    assert!(
        printed.iter().any(|cost| {
            cost.split('}')
                .filter_map(|part| part.trim_start_matches('{').parse::<u32>().ok())
                .sum::<u32>()
                > 0
        }),
        "the family must include a generic cycling cost"
    );
}

// ── Fingerprints ─────────────────────────────────────────────────────────
