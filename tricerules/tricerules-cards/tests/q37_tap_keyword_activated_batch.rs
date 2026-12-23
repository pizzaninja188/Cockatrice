//! Registry conformance for the queue-v37 09-tap-keyword-activated cohort.
//! Printed identity, costs, typed shape and pinned fingerprints.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "flying_carpet",
        name: "Flying Carpet",
        fingerprint: "667ae43c48f13dd61148c228689cd4913c271d5c5101e151ff51575928794fc2",
    },
    Card {
        id: "caller_of_gales",
        name: "Caller of Gales",
        fingerprint: "9a03c890cc57ed3428ce8f7f136de37360cb9f821cc51be6e0c4459d03a26ebb",
    },
    Card {
        id: "war_chariot",
        name: "War Chariot",
        fingerprint: "7e62c93fa49aa6623af66e87cd153f019bf930f2ae12aaaafab84225b3e2c061",
    },
];

#[test]
fn q37_tap_keyword_activated_batch_fingerprints_match_the_pinned_oracle_text() {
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
