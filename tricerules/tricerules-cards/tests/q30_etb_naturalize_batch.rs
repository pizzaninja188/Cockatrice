//! Registry conformance for the queue-v30 optional enters-destroy cohort.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "war_priest_of_thune",
        name: "War Priest of Thune",
        fingerprint: "1c8be40df8eea76c6f36d66534ba8551fc74e963e8a807a68ff981a19a142cc7",
    },
    Card {
        id: "enlightened_ascetic",
        name: "Enlightened Ascetic",
        fingerprint: "1c8be40df8eea76c6f36d66534ba8551fc74e963e8a807a68ff981a19a142cc7",
    },
    Card {
        id: "wild_celebrants",
        name: "Wild Celebrants",
        fingerprint: "bedb0ee57a95a3023f42c342fb1d58e3c40036557fda8b8dfb9444a1cdf3c927",
    },
    Card {
        id: "batterhorn",
        name: "Batterhorn",
        fingerprint: "bedb0ee57a95a3023f42c342fb1d58e3c40036557fda8b8dfb9444a1cdf3c927",
    },
];

#[test]
fn q30_etb_naturalize_batch_fingerprints_match_the_pinned_oracle_text() {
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
