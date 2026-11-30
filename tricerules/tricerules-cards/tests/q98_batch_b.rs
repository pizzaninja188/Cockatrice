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
use tricerules_cards::{registry, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    card_type: &'static str,
    rider: ExpectedRider,
    amount: u32,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy)]
enum ExpectedRider {
    Madness { cost: &'static str },
    Cascade,
    BasicLandcycling { cost: &'static str },
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "alchemists_greeting",
        name: "Alchemist's Greeting",
        mana_cost: "{4}{R}",
        mana_value: 5,
        card_type: "Sorcery",
        rider: ExpectedRider::Madness { cost: "{1}{R}" },
        amount: 4,
        oracle_text_sha256: "9612ec040dfaeb65ec16eaac7c327cf649afb88c4afa6f111f2ded1b56633bc8",
    },
    ExpectedCard {
        id: "bituminous_blast",
        name: "Bituminous Blast",
        mana_cost: "{3}{B}{R}",
        mana_value: 5,
        card_type: "Instant",
        rider: ExpectedRider::Cascade,
        amount: 4,
        oracle_text_sha256: "20543d61d5b775672cb30066047f1b6a10bf0e1ced5047744e113ec7513a0c3f",
    },
    ExpectedCard {
        id: "marvelous_melee",
        name: "Marvelous Melee",
        mana_cost: "{4}{R}",
        mana_value: 5,
        card_type: "Instant",
        rider: ExpectedRider::BasicLandcycling { cost: "{2}" },
        amount: 6,
        oracle_text_sha256: "b31074d41950946c20a1e7084bd7d89dbf6c4eadaf2eb7635f800e9ede63e616",
    },
];

/// `id` is `slugify(name)`; `face_id` folds every non-alphanumeric run to one underscore.
fn expected_face_id(id: &str) -> String {
    id.split(|ch: char| !ch.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("_")
}

#[test]
fn q98_creature_damage_maps_definitions_and_their_one_payload() {
    for expected in CARDS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}"
        );
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), expected_face_id(id), "{id}: face id");
        assert_eq!(face.name, expected.name, "{id}: name");
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: mana value"
        );
        assert_eq!(face.types, [expected.card_type], "{id}: printed type line");
        assert!(
            !face.is_permanent(),
            "{id}: an instant or sorcery is not a permanent"
        );

        // The one payload, with a creature-only target - which is what separates this family from
        // family 01's AnyTarget payload.
        let [effect] = face.spell_effect.as_slice() else {
            panic!("{id}: exactly one spell effect");
        };
        assert!(
            matches!(
                effect,
                SpellEffectKind::DamageTarget { amount: a, target }
                    if *a == Amount::Fixed(expected.amount) && target.kind == TargetKind::Creature
            ),
            "{id}: printed {}-damage creature-target payload: {effect:?}",
            expected.amount
        );

        // The one printed rider, as its own typed entry.
        match expected.rider {
            ExpectedRider::Madness { cost } => {
                assert!(face.keywords.is_empty(), "{id}: madness is not a Keyword");
                assert!(face.spell_keywords.is_empty(), "{id}: no spell keyword");
                assert!(
                    face.activated_abilities.is_empty(),
                    "{id}: no activated ability"
                );
                let madness: Vec<_> = face
                    .static_abilities
                    .iter()
                    .filter(|ability| {
                        matches!(
                            &ability.definition,
                            tricerules_cards::primitives::StaticAbilityDef::Madness { .. }
                        )
                    })
                    .collect();
                assert_eq!(madness.len(), 1, "{id}: exactly one madness static");
                assert!(
                    matches!(
                        &madness[0].definition,
                        tricerules_cards::primitives::StaticAbilityDef::Madness { cost: printed }
                            if printed.to_string() == cost
                    ),
                    "{id}: printed madness cost {cost}"
                );
            }
            ExpectedRider::Cascade => {
                assert!(face.keywords.is_empty(), "{id}: cascade is not a Keyword");
                assert!(
                    face.spell_keywords
                        .contains(&tricerules_cards::SpellKeyword::Cascade),
                    "{id}: printed cascade spell keyword"
                );
                assert_eq!(
                    face.spell_keywords.len(),
                    1,
                    "{id}: cascade is the only spell keyword"
                );
                assert!(face.static_abilities.is_empty(), "{id}: no static ability");
                assert!(
                    face.activated_abilities.is_empty(),
                    "{id}: no activated ability"
                );
            }
            ExpectedRider::BasicLandcycling { cost } => {
                assert!(
                    face.keywords.is_empty(),
                    "{id}: landcycling is not a Keyword"
                );
                assert!(
                    face.spell_keywords.is_empty(),
                    "{id}: landcycling is not a spell keyword"
                );
                assert!(face.static_abilities.is_empty(), "{id}: no static ability");
                assert_eq!(
                    face.activated_abilities.len(),
                    1,
                    "{id}: exactly one activated ability"
                );
                let ability = &face.activated_abilities[0];
                assert_eq!(
                    ability.source_zone,
                    tricerules_cards::primitives::AbilitySourceZone::Hand,
                    "{id}: CR 702.29a - landcycling activates from hand"
                );
                assert!(
                    ability.costs.iter().any(
                        |c| matches!(c, tricerules_cards::primitives::AbilityCost::Mana(m)
                            if m.to_string() == cost)
                    ),
                    "{id}: printed {{2}} mana cost"
                );
                assert!(
                    ability.costs.iter().any(|c| matches!(
                        c,
                        tricerules_cards::primitives::AbilityCost::DiscardSelf
                    )),
                    "{id}: discarding this card is part of the cost"
                );
            }
        }
    }
}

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

#[test]
fn q98_creature_damage_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(expected.id))
            .unwrap_or_else(|| panic!("{}: missing fingerprint row", expected.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{}: fingerprint row shape", expected.id);
        assert_eq!(fields[1], expected.name, "{}: row name", expected.id);
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}
