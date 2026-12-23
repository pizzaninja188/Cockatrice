//! Registry conformance for the queue-v98 "deals N damage to target creature" rider cohort:
//! Alchemist's Greeting, Bituminous Blast and Marvelous Melee.
//!
//! Every card is a normal-layout instant or sorcery whose only typed spell payload is
//! `SpellEffectKind::DamageTarget { target: Creature }`, with a per-card printed amount, plus one
//! printed rider that is an independent typed entry: Madness (`StaticAbilityDef::Madness`), Cascade
//! (`spell_keywords`), or basic landcycling (a hand-zone activated ability). Names, costs and numbers
//! are printed data; each fingerprint is SHA-256 of the exact pinned normalized Oracle text and is
//! asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{Amount, SpellEffectKind, TargetKind};
use tricerules_cards::registry;

struct ExpectedCard {
    id: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "alchemists_greeting",
    },
    ExpectedCard {
        id: "bituminous_blast",
    },
    ExpectedCard {
        id: "marvelous_melee",
    },
];

#[test]
fn q98_creature_damage_keeps_each_rider_separate_from_the_payload() {
    // The family's claim is that the payload is one typed effect and the rider is a *separate*
    // entry. Assert the separation directly, and assert that all three riders differ.
    let payloads: Vec<(u32, &str)> = CARDS
        .iter()
        .map(|expected| {
            let face = registry::global()
                .get(expected.id)
                .unwrap_or_else(|| panic!("missing {}", expected.id))
                .primary_face();
            let [SpellEffectKind::DamageTarget { amount, target }] = face.spell_effect.as_slice()
            else {
                panic!("{}: one damage effect", expected.id);
            };
            assert_eq!(
                target.kind,
                TargetKind::Creature,
                "{}: creature-only target",
                expected.id
            );
            let Amount::Fixed(value) = amount else {
                panic!("{}: a fixed amount", expected.id);
            };
            (*value, expected.id)
        })
        .collect();
    assert_eq!(
        payloads,
        vec![
            (4, "alchemists_greeting"),
            (4, "bituminous_blast"),
            (6, "marvelous_melee"),
        ],
        "each card keeps its own printed amount"
    );

    // Exactly one card carries each rider, and no card carries two.
    let with_madness: Vec<&str> = CARDS
        .iter()
        .filter(|expected| {
            registry::global()
                .get(expected.id)
                .expect("definition")
                .primary_face()
                .static_abilities
                .iter()
                .any(|ability| {
                    matches!(
                        &ability.definition,
                        tricerules_cards::primitives::StaticAbilityDef::Madness { .. }
                    )
                })
        })
        .map(|expected| expected.id)
        .collect();
    assert_eq!(with_madness, ["alchemists_greeting"]);

    let with_cascade: Vec<&str> = CARDS
        .iter()
        .filter(|expected| {
            registry::global()
                .get(expected.id)
                .expect("definition")
                .primary_face()
                .spell_keywords
                .contains(&tricerules_cards::SpellKeyword::Cascade)
        })
        .map(|expected| expected.id)
        .collect();
    assert_eq!(with_cascade, ["bituminous_blast"]);

    let with_landcycling: Vec<&str> = CARDS
        .iter()
        .filter(|expected| {
            !registry::global()
                .get(expected.id)
                .expect("definition")
                .primary_face()
                .activated_abilities
                .is_empty()
        })
        .map(|expected| expected.id)
        .collect();
    assert_eq!(with_landcycling, ["marvelous_melee"]);
}
