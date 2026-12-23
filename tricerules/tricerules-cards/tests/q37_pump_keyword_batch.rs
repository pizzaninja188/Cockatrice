//! Registry conformance for the queue-v37 06-pump-keyword cohort.
//! Printed identity, costs, typed keyword shape and pinned fingerprints.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "aerial_maneuver",
        name: "Aerial Maneuver",
        fingerprint: "bb9a948dd89f192ca5f344c0f435dfb4b5b6c8b34c36318e1afaf35f1f420199",
    },
    Card {
        id: "angelic_blessing",
        name: "Angelic Blessing",
        fingerprint: "5218dc03d6f00ed9809095c3a558858902089ffe0eae73f840b8c297c8f47483",
    },
    Card {
        id: "coat_with_venom",
        name: "Coat with Venom",
        fingerprint: "3a9bc19d26ef3ca7977e18d236df8be5b360d9f524090eef93490aec347a625e",
    },
    Card {
        id: "fervent_strike",
        name: "Fervent Strike",
        fingerprint: "736fd8986c9ecf9a361a41157b127f06b352ae1981986615f555de40fc535c5b",
    },
    Card {
        id: "gift_of_strength",
        name: "Gift of Strength",
        fingerprint: "3493b3e860ad5fcac475c547a4c5cba9bcdd567ad3380a8c7ab61c9639c94b98",
    },
];

#[test]
fn q37_pump_keyword_batch_fingerprints_match_the_pinned_oracle_text() {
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
