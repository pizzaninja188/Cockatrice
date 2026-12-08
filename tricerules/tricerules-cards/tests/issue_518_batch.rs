//! Registry conformance for the #518 once-per-combat "Whenever this creature becomes blocked, it
//! gets +X/+Y until end of turn." cohort.
//!
//! Oracle text checked 2026-12-08 against the pinned Scryfall oracle_cards snapshot
//! 27bf3214-1271-490b-bdfe-c0be6c23d02e. Deeproot Warrior and Slashing Tiger have one ruling each,
//! that the ability triggers only once however many creatures block; the rest have none. Each is
//! a copy of Cave Tiger with the CR 509.3c trigger in place of its CR 509.3d per-blocker trigger.
//! Governance: CR 509.3c, 611.2a/514.2 (until end of turn) and 613.4c (layer-7c self pump).

use tricerules_cards::primitives::{EffectSubject, SpellEffectKind, TriggerCondition};
use tricerules_cards::{AbilityPresentation, Layout};

type Card = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    (i32, i32),
    (i32, i32),
    &'static str,
);

const CARDS: [Card; 7] = [
    (
        "deeproot_warrior",
        "Deeproot Warrior",
        "{1}{G}",
        &["Creature", "Merfolk", "Warrior"],
        (2, 2),
        (1, 1),
        "0cd5067ccf4a985899c687a7e09db43b887355d0d9b1036df28a9dba2ec31fce",
    ),
    (
        "snorting_gahr",
        "Snorting Gahr",
        "{2}{G}{G}",
        &["Creature", "Rhino", "Beast"],
        (3, 3),
        (2, 2),
        "6819a0182bc79bc2bc7c7be30e42b513c7917868d389fe52a4739ef76ca8ad5c",
    ),
    (
        "razorclaw_bear",
        "Razorclaw Bear",
        "{2}{G}{G}",
        &["Creature", "Bear"],
        (3, 3),
        (2, 2),
        "6819a0182bc79bc2bc7c7be30e42b513c7917868d389fe52a4739ef76ca8ad5c",
    ),
    (
        "norwood_warrior",
        "Norwood Warrior",
        "{2}{G}",
        &["Creature", "Elf", "Warrior"],
        (2, 2),
        (1, 1),
        "0cd5067ccf4a985899c687a7e09db43b887355d0d9b1036df28a9dba2ec31fce",
    ),
    (
        "slashing_tiger",
        "Slashing Tiger",
        "{2}{G}{G}",
        &["Creature", "Cat"],
        (3, 3),
        (2, 2),
        "6819a0182bc79bc2bc7c7be30e42b513c7917868d389fe52a4739ef76ca8ad5c",
    ),
    (
        "deepwood_wolverine",
        "Deepwood Wolverine",
        "{G}",
        &["Creature", "Wolverine"],
        (1, 1),
        (2, 0),
        "96c88e24fab57da62ca9f4bf7f518798754266d5d4773e597eb4d065cb8a1ecd",
    ),
    (
        "trained_cheetah",
        "Trained Cheetah",
        "{2}{G}",
        &["Creature", "Cat"],
        (2, 2),
        (1, 1),
        "0cd5067ccf4a985899c687a7e09db43b887355d0d9b1036df28a9dba2ec31fce",
    ),
];

#[test]
fn issue_518_batch_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana, types, body, (power, toughness), _) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(registry.id_for_name(name), Some(id));
        let face = definition.primary_face();
        assert_eq!(face.face_id.as_str(), id, "{id} face id");
        assert_eq!(face.name, name, "{id} name");
        assert_eq!(face.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(face.types, types, "{id} types");
        assert_eq!(
            (face.power, face.toughness),
            (Some(body.0), Some(body.1)),
            "{id} p/t"
        );
        assert!(face.keywords.is_empty(), "{id} keywords");
        assert!(face.static_abilities.is_empty(), "{id} statics");
        assert!(face.activated_abilities.is_empty(), "{id} activations");
        let [ability] = face.triggered_abilities.as_slice() else {
            panic!("{id}: one triggered ability");
        };
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}"
        );
        assert_eq!(
            ability.trigger,
            TriggerCondition::WheneverSelfBecomesBlocked,
            "{id}: CR 509.3c once per combat"
        );
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::PumpTarget {
                    power: p,
                    toughness: t,
                    subject: EffectSubject::Source,
                    ..
                }] if (*p, *t) == (power, toughness)
            ),
            "{id}: printed self pump, got {:?}",
            ability.effect
        );
    }
}

#[test]
fn issue_518_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, _, _, _, _, fingerprint) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], id, "face id drift for {id}");
        assert_eq!(fields[4], fingerprint, "fingerprint drift for {id}");
    }
}
