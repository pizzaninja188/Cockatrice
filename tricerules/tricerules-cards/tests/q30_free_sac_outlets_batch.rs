//! Registry conformance for the queue-v30 free sacrifice outlets.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "blood_pet",
        name: "Blood Pet",
        fingerprint: "ba3965d7647a334077f12f6ffe26c92f26c32fa14c3dcaa65496628b229a6f83",
    },
    Card {
        id: "blood_vassal",
        name: "Blood Vassal",
        fingerprint: "c85597eabb24bfc2c38dbbb24fb1ba8e4c41d311b4f541698f5359bda8c62dd2",
    },
    Card {
        id: "catalyst_elemental",
        name: "Catalyst Elemental",
        fingerprint: "14d83ece8a22f05176be354cde914c35056a3d862eefad439937d23360038d3f",
    },
    Card {
        id: "reckless_barbarian",
        name: "Reckless Barbarian",
        fingerprint: "14d83ece8a22f05176be354cde914c35056a3d862eefad439937d23360038d3f",
    },
    Card {
        id: "alchemists_apprentice",
        name: "Alchemist's Apprentice",
        fingerprint: "cea08b0ec81b829d4cf62b6b7151fe1c50307ceb6fbd49319a0e650122872801",
    },
    Card {
        id: "hapless_researcher",
        name: "Hapless Researcher",
        fingerprint: "0a42735e801bb53c573836b45a63a51272a270f8a321ad0359fb9c943b851da4",
    },
    Card {
        id: "kami_of_false_hope",
        name: "Kami of False Hope",
        fingerprint: "ce21ca5c014d3c8dc9b443be3e8978ec846fd47915f30ced16174df6da9b9c6b",
    },
    Card {
        id: "spore_frog",
        name: "Spore Frog",
        fingerprint: "ce21ca5c014d3c8dc9b443be3e8978ec846fd47915f30ced16174df6da9b9c6b",
    },
];

#[test]
fn q30_free_sac_outlets_batch_fingerprints_match_the_pinned_oracle_text() {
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
