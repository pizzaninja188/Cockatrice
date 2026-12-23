//! Registry conformance for the queue-v37 05-target-keyword-activated cohort.
//! Printed identity, costs, typed keyword shape and pinned fingerprints.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "whip_sergeant",
        name: "Whip Sergeant",
        fingerprint: "870080411d54bbf9603736cf10a7990b7d55becf8ccf1f07cf98c0fb42d7062f",
    },
    Card {
        id: "zephyr_charge",
        name: "Zephyr Charge",
        fingerprint: "8637586d1ff7389237d3ad4c72689e59b6fbc7a36b7c66685a8fabce967b0680",
    },
    Card {
        id: "elvish_herder",
        name: "Elvish Herder",
        fingerprint: "f1466222023f62d0d3196b3a3b0d2730de7cd8a418cc437ef61db15324cd0d27",
    },
    Card {
        id: "keen_glidemaster",
        name: "Keen Glidemaster",
        fingerprint: "8b00ccd24ccf61d3a5f2061cd8edb90d45d8e02a0cdefe703346b5627523ff0e",
    },
    Card {
        id: "noble_steeds",
        name: "Noble Steeds",
        fingerprint: "cec00bf52cb4009ae0c503d25fde57fa1d5f8b8851980adf68a6a1594ac3ca0f",
    },
];

#[test]
fn q37_target_keyword_activated_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for card in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{}\t", card.id)))
            .unwrap_or_else(|| panic!("missing fingerprint row for {}", card.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{}", card.id);
        assert_eq!(fields[0], card.id);
        assert_eq!(fields[1], card.name);
        assert_eq!(fields[2], card.id.replace('-', "_"));
        assert_eq!(
            fields[4], card.fingerprint,
            "fingerprint drift for {}",
            card.id
        );
    }
}
