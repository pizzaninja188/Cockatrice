//! Registry conformance for the queue-v30 counter-and-draw cohort.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "dismiss",
        name: "Dismiss",
        fingerprint: "2ad2c7849c896e1c17860fed445c0339f7b6bc5bdff4f78e3ba65c6eab563204",
    },
    Card {
        id: "contradict",
        name: "Contradict",
        fingerprint: "2ad2c7849c896e1c17860fed445c0339f7b6bc5bdff4f78e3ba65c6eab563204",
    },
    Card {
        id: "bone_to_ash",
        name: "Bone to Ash",
        fingerprint: "adc99d32b6dbc7cefd3010315e5b96d6744060b6b676e803e9fc8d277915ba66",
    },
    Card {
        id: "exclude",
        name: "Exclude",
        fingerprint: "adc99d32b6dbc7cefd3010315e5b96d6744060b6b676e803e9fc8d277915ba66",
    },
];

#[test]
fn q30_counter_draw_batch_fingerprints_match_the_pinned_oracle_text() {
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
