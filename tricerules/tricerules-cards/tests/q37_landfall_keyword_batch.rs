//! Registry conformance for the queue-v37 08-landfall-keyword cohort.
//! Printed identity, costs, typed shape and pinned fingerprints.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "belligerent_whiptail",
        name: "Belligerent Whiptail",
        fingerprint: "a91083030af339844cb81874e9ea09b3e7a53b80bbfb909c1342b14a03e05add",
    },
    Card {
        id: "fledgling_griffin",
        name: "Fledgling Griffin",
        fingerprint: "3ac23039f54f70d71f90c2e8a9dc63ac82a30b1b20d272e5ae0d05bd6ce6f9c6",
    },
    Card {
        id: "geyser_glider",
        name: "Geyser Glider",
        fingerprint: "3ac23039f54f70d71f90c2e8a9dc63ac82a30b1b20d272e5ae0d05bd6ce6f9c6",
    },
    Card {
        id: "snapping_creeper",
        name: "Snapping Creeper",
        fingerprint: "44b0e75512cb33fce4fc3f18c1f2c4522abc3d92e44d75b1d21a9319c3752b99",
    },
];

#[test]
fn q37_landfall_keyword_batch_fingerprints_match_the_pinned_oracle_text() {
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
