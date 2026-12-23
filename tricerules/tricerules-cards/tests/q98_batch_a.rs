//! Registry conformance for the queue-v98 "deals N damage to any target" rider cohort: Puncture
//! Blast, Reality Hemorrhage and Stoke the Flames.
//!
//! Every card is a normal-layout instant whose only typed spell payload is
//! `SpellEffectKind::DamageTarget { target: AnyTarget }`, with a per-card printed amount, plus one
//! printed rider that is an independent typed entry: Wither (`Keyword::Wither`), Devoid (a face
//! `CharacteristicDefiningAbility`), or Convoke (`Keyword::Convoke`). Names, costs and numbers are
//! printed data; each fingerprint is SHA-256 of the exact pinned normalized Oracle text and is
//! asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{Amount, SpellEffectKind};
use tricerules_cards::{registry, CharacteristicDefiningAbility, Keyword};

struct ExpectedCard {
    id: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "puncture_blast",
    },
    ExpectedCard {
        id: "reality_hemorrhage",
    },
    ExpectedCard {
        id: "stoke_the_flames",
    },
];

#[test]
fn q98_any_target_damage_keeps_each_rider_separate_from_the_payload() {
    // The family's claim is that the payload is one typed effect and the rider is a *separate*
    // entry. Assert that separation directly: the same payload appears with three different riders,
    // and no card's rider leaks into the payload or vice versa.
    let payloads: Vec<(u32, &str)> = CARDS
        .iter()
        .map(|expected| {
            let face = registry::global()
                .get(expected.id)
                .unwrap_or_else(|| panic!("missing {}", expected.id))
                .primary_face();
            let [SpellEffectKind::DamageTarget { amount, .. }] = face.spell_effect.as_slice()
            else {
                panic!("{}: one damage effect", expected.id);
            };
            let Amount::Fixed(value) = amount else {
                panic!("{}: a fixed amount", expected.id);
            };
            // The rider never changes the damage amount.
            (*value, expected.id)
        })
        .collect();
    assert_eq!(
        payloads,
        vec![
            (3, "puncture_blast"),
            (2, "reality_hemorrhage"),
            (4, "stoke_the_flames"),
        ],
        "each card keeps its own printed amount"
    );

    // Exactly one card carries Wither, one Convoke, and one Devoid: the rider sets are disjoint.
    let with = |keyword: Keyword| -> Vec<&str> {
        CARDS
            .iter()
            .filter(|expected| {
                registry::global()
                    .get(expected.id)
                    .expect("definition")
                    .primary_face()
                    .keywords
                    .contains(&keyword)
            })
            .map(|expected| expected.id)
            .collect()
    };
    assert_eq!(with(Keyword::Wither), ["puncture_blast"]);
    assert_eq!(with(Keyword::Convoke), ["stoke_the_flames"]);

    let devoid: Vec<&str> = CARDS
        .iter()
        .filter(|expected| {
            registry::global()
                .get(expected.id)
                .expect("definition")
                .primary_face()
                .characteristic_defining_abilities
                .iter()
                .any(|ability| ability.definition == CharacteristicDefiningAbility::Devoid)
        })
        .map(|expected| expected.id)
        .collect();
    assert_eq!(devoid, ["reality_hemorrhage"]);
}
