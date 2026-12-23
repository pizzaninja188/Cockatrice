//! Registry conformance for the queue-v30 protection remnants.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "cemetery_gate",
        name: "Cemetery Gate",
        fingerprint: "e12c7f16b0df76dbb307215ebee223d10c5ae552684503e1f64255b7bbd2e828",
    },
    Card {
        id: "wall_of_light",
        name: "Wall of Light",
        fingerprint: "e12c7f16b0df76dbb307215ebee223d10c5ae552684503e1f64255b7bbd2e828",
    },
    Card {
        id: "vodalian_zombie",
        name: "Vodalian Zombie",
        fingerprint: "8bfac064ac724bf8731c621a14bc72d33741119079031d61424e5ebe6f3be7b2",
    },
    Card {
        id: "zombie_outlander",
        name: "Zombie Outlander",
        fingerprint: "8bfac064ac724bf8731c621a14bc72d33741119079031d61424e5ebe6f3be7b2",
    },
    Card {
        id: "voice_of_reason",
        name: "Voice of Reason",
        fingerprint: "611928e93658a7877576af0a0d6ea0a250c3f8ee1fe83381c3f707b9f399de49",
    },
    Card {
        id: "windreaper_falcon",
        name: "Windreaper Falcon",
        fingerprint: "611928e93658a7877576af0a0d6ea0a250c3f8ee1fe83381c3f707b9f399de49",
    },
    Card {
        id: "darkwatch_elves",
        name: "Darkwatch Elves",
        fingerprint: "73702a8fa84d2064c843b0bf870c9db62c769a84906cb53994d426bd72fc9c73",
    },
    Card {
        id: "disciple_of_grace",
        name: "Disciple of Grace",
        fingerprint: "73702a8fa84d2064c843b0bf870c9db62c769a84906cb53994d426bd72fc9c73",
    },
];

#[test]
fn q30_protection_remnants_batch_fingerprints_match_the_pinned_oracle_text() {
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
