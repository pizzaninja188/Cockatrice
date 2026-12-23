//! Registry conformance for the queue-v30 filtered creature destruction cohort.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "wing_snare",
        name: "Wing Snare",
        fingerprint: "e53687c51d51cfe53d72d3cfc5cfa12eb4356043e6d22e46a5f484f696cb2bd7",
    },
    Card {
        id: "plummet",
        name: "Plummet",
        fingerprint: "e53687c51d51cfe53d72d3cfc5cfa12eb4356043e6d22e46a5f484f696cb2bd7",
    },
    Card {
        id: "vanquish_the_weak",
        name: "Vanquish the Weak",
        fingerprint: "90ad31ace2de9b75f2ffc49004d2b9beb0c36212d2ef10e7e0ee22c2b69e1a46",
    },
    Card {
        id: "reave_soul",
        name: "Reave Soul",
        fingerprint: "90ad31ace2de9b75f2ffc49004d2b9beb0c36212d2ef10e7e0ee22c2b69e1a46",
    },
    Card {
        id: "sungold_barrage",
        name: "Sungold Barrage",
        fingerprint: "ac0fea0f743a9c80a1f5ad22f0c01c67ce9a640821098d9a3d36481814476665",
    },
    Card {
        id: "collar_the_culprit",
        name: "Collar the Culprit",
        fingerprint: "ac0fea0f743a9c80a1f5ad22f0c01c67ce9a640821098d9a3d36481814476665",
    },
    Card {
        id: "ghostly_visit",
        name: "Ghostly Visit",
        fingerprint: "40617ff36b22cc008888b92fb5328535a50cb9b2de37295992dedfb8d6e62234",
    },
    Card {
        id: "hand_of_death",
        name: "Hand of Death",
        fingerprint: "40617ff36b22cc008888b92fb5328535a50cb9b2de37295992dedfb8d6e62234",
    },
    Card {
        id: "flesh_to_dust",
        name: "Flesh to Dust",
        fingerprint: "21cd73015b875a9852cf967b2a0b94fe507124f7887056ca38d05a48d35e3368",
    },
    Card {
        id: "terminate",
        name: "Terminate",
        fingerprint: "21cd73015b875a9852cf967b2a0b94fe507124f7887056ca38d05a48d35e3368",
    },
];

#[test]
fn q30_destroy_creature_filtered_batch_fingerprints_match_the_pinned_oracle_text() {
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
