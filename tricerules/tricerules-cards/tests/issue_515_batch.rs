//! Registry conformance for the ten "deals N damage to target attacking or blocking creature"
//! instants unblocked by #515's combat-role persistence contract.
//!
//! Oracle text checked 2026-12-07 against the pinned Scryfall oracle_cards snapshot
//! 27bf3214-1271-490b-bdfe-c0be6c23d02e; each is a copy of Cosmium Blast with its printed cost and
//! amount. Governance: CR 115.1 (targets), 120.3 (damage), 506.4/509.1g (combat roles).

use tricerules_cards::primitives::{Amount, CombatRole, SpellEffectKind, TargetKind};
use tricerules_cards::Layout;

const CARDS: [(&str, &str, &str, u32); 10] = [
    ("arrows_of_justice", "Arrows of Justice", "{2}{R/W}", 4),
    ("divine_arrow", "Divine Arrow", "{1}{W}", 4),
    ("dragons_presence", "Dragon's Presence", "{2}{W}", 5),
    ("gideons_reproach", "Gideon's Reproach", "{1}{W}", 4),
    ("hamato_ninpō", "Hamato Ninpō", "{1}{W}", 4),
    ("impeccable_timing", "Impeccable Timing", "{1}{W}", 3),
    ("righteous_blow", "Righteous Blow", "{W}", 2),
    ("sandblast", "Sandblast", "{2}{W}", 5),
    ("slash_of_talons", "Slash of Talons", "{W}", 2),
    (
        "wanderers_intervention",
        "Wanderer's Intervention",
        "{1}{W}",
        4,
    ),
];

#[test]
fn issue_515_batch_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana, amount) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        let face = definition.primary_face();
        assert_eq!(face.name, name, "{id} name");
        assert_eq!(face.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(face.types, ["Instant"], "{id} types");
        assert_eq!((face.power, face.toughness), (None, None), "{id} p/t");
        assert_eq!(face.spell_effect.len(), 1, "{id} has one instruction");
        assert!(
            matches!(&face.spell_effect[0], SpellEffectKind::DamageTarget { amount: dealt, target }
                if *dealt == Amount::Fixed(amount)
                    && target.kind == TargetKind::Creature
                    && target.combat_role == Some(CombatRole::AttackingOrBlocking)),
            "{id}: {:?}",
            face.spell_effect[0]
        );
        let groups = &face.targeting.as_ref().expect("targeted").groups;
        assert_eq!(groups.len(), 1, "{id}");
        assert_eq!((groups[0].min, groups[0].max), (1, 1), "{id}");
        assert_eq!(groups[0].effect_indices, [0], "{id}");
    }
}

#[test]
fn issue_515_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, fingerprint) in [
        (
            "arrows_of_justice",
            "Arrows of Justice",
            "1d894fea56f04cc98b0a034bea2429d17f8f52104b8e01ee91347ea398d0d460",
        ),
        (
            "divine_arrow",
            "Divine Arrow",
            "d9e47c56df078d5452c17911a503306e11f391ae75670c0dd8f16a2c786b5601",
        ),
        (
            "dragons_presence",
            "Dragon's Presence",
            "c416b8ee8cf6cd741c40fa6fe4a8cb2af27a774e3f6e541d618b391ac8269c15",
        ),
        (
            "gideons_reproach",
            "Gideon's Reproach",
            "a19f9df233d4178be2f0a643d2c5aa98fd44a59c906e5c075f8e558bba7e639c",
        ),
        (
            "hamato_ninpō",
            "Hamato Ninpō",
            "ce4ff8cd8401c7546b9ce04d23c2d0a3d45635aa42af6684b47eb3c8f2202a07",
        ),
        (
            "impeccable_timing",
            "Impeccable Timing",
            "32524b058e0894143f3130539e6a8aaaea10e313b16d2b4696f2a6130a581a33",
        ),
        (
            "righteous_blow",
            "Righteous Blow",
            "71713f228076d1ba01b8a78e9fafc1f65635faa50dafd78b1d66a7e8db17e6e0",
        ),
        (
            "sandblast",
            "Sandblast",
            "e244d658c4b3fb082218f0e2eab2548603c1f9fd04c1a8c4b035adf2fcdaa08f",
        ),
        (
            "slash_of_talons",
            "Slash of Talons",
            "2b94c882bcaafa0be01750d852e2b5200115996fa46dbb6374ae719c11bd0661",
        ),
        (
            "wanderers_intervention",
            "Wanderer's Intervention",
            "919feea60885d8f6ec5c4825a1484557dc9fea76ede70a313fcdd3356c0ff0c4",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[4], fingerprint, "fingerprint drift for {id}");
    }
}
