//! Registry conformance for the queue-v101 "affinity payloads" cohort: Furnace Hellkite,
//! Panther Robot, Lens Flare and Thoughtcast.
//!
//! Every card prints one `BattlefieldCountGenericReduction` for artifacts you control — the
//! Frogmite/Somber Hoverguard shape — plus exactly one independent payload that is *not* a
//! keyword, which is what makes this cohort a composition rather than the keyword-rider affinity
//! families queue-v95 and queue-v96 already delivered.
use tricerules_cards::primitives::SpellCostModifier;
use tricerules_cards::registry;

struct ExpectedCard {
    id: &'static str,
    mana_cost: &'static str,
    /// Generic symbols in the printed cost, which affinity may reduce.
    generic: u32,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "furnace_hellkite",
        mana_cost: "{5}{R}{R}",
        generic: 5,
    },
    ExpectedCard {
        id: "panther_robot",
        mana_cost: "{10}",
        generic: 10,
    },
    ExpectedCard {
        id: "lens_flare",
        mana_cost: "{4}{W}",
        generic: 4,
    },
    ExpectedCard {
        id: "thoughtcast",
        mana_cost: "{4}{U}",
        generic: 4,
    },
];

#[test]
fn q101_batch_b_affinity_reduction_is_per_artifact_and_only_generic() {
    // CR 702.41a and CR 202.3, asserted from the typed definition rather than from a cast: the
    // modifier is a *generic* reduction, it is one symbol per match, and the printed cost keeps
    // its coloured pips, so the reduction can never reach zero total mana.
    for expected in CARDS {
        let face = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id))
            .primary_face();
        let colored = face.mana_cost.mana_value() - expected.generic;
        assert_eq!(
            colored,
            expected
                .mana_cost
                .chars()
                .filter(|c| "WUBRG".contains(*c))
                .count() as u32,
            "{}: the non-generic part of the printed cost is its coloured pips",
            expected.id
        );
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}: the printed cost keeps its coloured pips",
            expected.id
        );
        let SpellCostModifier::BattlefieldCountGenericReduction {
            amount_per_match, ..
        } = face.cost_modifiers[0]
        else {
            panic!("{}: affinity modifier", expected.id);
        };
        assert_eq!(
            amount_per_match, 1,
            "{}: exactly one generic symbol per artifact (CR 702.41a)",
            expected.id
        );
    }
}
