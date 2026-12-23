//! Registry conformance for the queue-v37 07-grant-keyword cohort.
//! Printed identity, costs, typed shape and pinned fingerprints.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "battle-rage_blessing",
        name: "Battle-Rage Blessing",
        fingerprint: "db2a20d2c23c4e23fbb744661572a6082eb4d22c6e4ba340bd779f36b429ceec",
    },
    Card {
        id: "jump",
        name: "Jump",
        fingerprint: "c48522980e2af999adbc793d489037e75d3d4527d516fd661a2fe171dbdcb6ba",
    },
    Card {
        id: "serpents_gift",
        name: "Serpent's Gift",
        fingerprint: "145e556d94b3f5de17ce214142044245d2eada57cb4cdf770a77233c4792a131",
    },
    Card {
        id: "unnatural_speed",
        name: "Unnatural Speed",
        fingerprint: "715ad6bc67229f0f257405d09285d6490b4749025f5551c91c42cdb9957e06d7",
    },
    Card {
        id: "withstand_death",
        name: "Withstand Death",
        fingerprint: "02c219d7eb74c962707b1e000f29d41955ef3a4931258b06bfe4b0768bc10d7a",
    },
];

#[test]
fn q37_grant_keyword_batch_fingerprints_match_the_pinned_oracle_text() {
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
