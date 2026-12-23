//! Registry conformance for the queue-v30 filtered creature exile cohort.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "reaver_ambush",
        name: "Reaver Ambush",
        fingerprint: "5e8d3c0744a94842da197794551a02e4097943dcb3c2273aa028efb92a71afc8",
    },
    Card {
        id: "grotesque_demise",
        name: "Grotesque Demise",
        fingerprint: "5e8d3c0744a94842da197794551a02e4097943dcb3c2273aa028efb92a71afc8",
    },
    Card {
        id: "bring_to_trial",
        name: "Bring to Trial",
        fingerprint: "c6d99d748ee464fc1b7c98c8a6929cc4a6613335dce8d80e5e533c34eb9834bb",
    },
    Card {
        id: "blade_banish",
        name: "Blade Banish",
        fingerprint: "c6d99d748ee464fc1b7c98c8a6929cc4a6613335dce8d80e5e533c34eb9834bb",
    },
    Card {
        id: "expel",
        name: "Expel",
        fingerprint: "56f8aac2ac2e54a50991aa9c5476746144ec52a7e804dca6b0d40a9d41e644b2",
    },
    Card {
        id: "excoriate",
        name: "Excoriate",
        fingerprint: "56f8aac2ac2e54a50991aa9c5476746144ec52a7e804dca6b0d40a9d41e644b2",
    },
];

#[test]
fn q30_exile_creature_filtered_batch_fingerprints_match_the_pinned_oracle_text() {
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
