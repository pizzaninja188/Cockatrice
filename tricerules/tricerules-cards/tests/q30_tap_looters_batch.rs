//! Registry conformance for the queue-v30 tap-looter cohort.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "thought_courier",
        name: "Thought Courier",
        fingerprint: "8637575a3fa5971c99f20f79d93d4f3c1248248df8a78d5c943f11f8c54f639f",
    },
    Card {
        id: "merfolk_looter",
        name: "Merfolk Looter",
        fingerprint: "8637575a3fa5971c99f20f79d93d4f3c1248248df8a78d5c943f11f8c54f639f",
    },
    Card {
        id: "bazaar_of_baghdad",
        name: "Bazaar of Baghdad",
        fingerprint: "776e19e4b887a7a885d417afb1e9ebaa6259ff4e747949b6c664cbeba13fea01",
    },
    Card {
        id: "magus_of_the_bazaar",
        name: "Magus of the Bazaar",
        fingerprint: "776e19e4b887a7a885d417afb1e9ebaa6259ff4e747949b6c664cbeba13fea01",
    },
];

#[test]
fn q30_tap_looters_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for card in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{}\t", card.id)))
            .unwrap_or_else(|| panic!("missing fingerprint row for {}", card.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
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
