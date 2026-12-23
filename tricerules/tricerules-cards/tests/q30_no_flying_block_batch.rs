//! Registry conformance for the queue-v30 "creatures without flying can't block" cohort.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "magmatic_chasm",
        name: "Magmatic Chasm",
        fingerprint: "31bd5d5c5bb69be1400ecc3ae2e9bffe0df22c1d6f085bd2c151910237c23e7a",
    },
    Card {
        id: "seismic_stomp",
        name: "Seismic Stomp",
        fingerprint: "31bd5d5c5bb69be1400ecc3ae2e9bffe0df22c1d6f085bd2c151910237c23e7a",
    },
    Card {
        id: "falter",
        name: "Falter",
        fingerprint: "31bd5d5c5bb69be1400ecc3ae2e9bffe0df22c1d6f085bd2c151910237c23e7a",
    },
];

#[test]
fn q30_no_flying_block_batch_fingerprints_match_the_pinned_oracle_text() {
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
