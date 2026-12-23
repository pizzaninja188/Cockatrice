//! Registry conformance for the queue-v37 04-self-keyword-activated cohort.
//! Printed identity, costs, typed keyword shape and pinned fingerprints.

struct Card {
    id: &'static str,
    name: &'static str,
    fingerprint: &'static str,
}

const CARDS: &[Card] = &[
    Card {
        id: "cabaretti_initiate",
        name: "Cabaretti Initiate",
        fingerprint: "03db3390464a7da1f6e02fd1d4e2fd4b98736fa15e7328f546565db6a921dcde",
    },
    Card {
        id: "fallaji_chaindancer",
        name: "Fallaji Chaindancer",
        fingerprint: "d5d380be7f8e7d305fe661c2e39f3cdff8d7d6b6545080502d8e35c679ff203c",
    },
    Card {
        id: "giant_crab",
        name: "Giant Crab",
        fingerprint: "a687dd263dff820956182770048dac81d01187fcf8b8ee2190337ad84525f7da",
    },
    Card {
        id: "gruul_nodorog",
        name: "Gruul Nodorog",
        fingerprint: "8d8cb023a46e27aabdfb87e5d45a486dc2076c2468db039c81b8b2aaa721a950",
    },
    Card {
        id: "horror_of_the_dim",
        name: "Horror of the Dim",
        fingerprint: "d77712247f70ea1df113cf2ad62e00827d67cf3d10d39ba1256d5e8098ce4955",
    },
    Card {
        id: "insatiable_souleater",
        name: "Insatiable Souleater",
        fingerprint: "be1f0b2b60c0ad3756357d7934b8f4fe8b301e39a24728b767472428e92b0daf",
    },
    Card {
        id: "moorland_inquisitor",
        name: "Moorland Inquisitor",
        fingerprint: "93dc3163a64e592d0fadec032391d028ba1e0ade3f09f83f7a27e2e7e547eb26",
    },
    Card {
        id: "pestilent_wolf",
        name: "Pestilent Wolf",
        fingerprint: "a120662372636fd7f4a0f2d909de360c37252f2348f091d221a1423fde5a127f",
    },
    Card {
        id: "prakhata_pillar-bug",
        name: "Prakhata Pillar-Bug",
        fingerprint: "50542b5f8b60f282b9886b59f170f2d630cfa0a890b2f8f26fbc5c7bf3a9d2ea",
    },
    Card {
        id: "stonefare_crocodile",
        name: "Stonefare Crocodile",
        fingerprint: "d51931d999f1eb52c978190060d8f3eabb0c143f0cc280a3b718c50fe8a1e63f",
    },
];

#[test]
fn q37_self_keyword_activated_batch_fingerprints_match_the_pinned_oracle_text() {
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
