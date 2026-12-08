//! Registry conformance for the three "Blocking creatures get +X/+Y until end of turn." instants
//! of #530: Piety, Hold the Line and Rally.
//!
//! Oracle text checked 2026-12-08 against the pinned Scryfall oracle_cards snapshot
//! 27bf3214-1271-490b-bdfe-c0be6c23d02e; none has rulings. Each is a copy of Trumpet Blast with the
//! blocking role and its printed bonus. Governance: CR 509.1g (blocking creatures), 611.2c (the set
//! is fixed at resolution), 613.4c (layer-7c pump), 514.2 (until end of turn).

use tricerules_cards::primitives::{
    CombatRole, CreatureScopeController, SpellEffectKind, TargetKind,
};
use tricerules_cards::Layout;

const CARDS: [(&str, &str, &str, i32, i32); 3] = [
    ("piety", "Piety", "{2}{W}", 0, 3),
    ("hold_the_line", "Hold the Line", "{1}{W}{W}", 7, 7),
    ("rally", "Rally", "{W}{W}", 1, 1),
];

#[test]
fn issue_530_batch_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana, power, toughness) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        let face = definition.primary_face();
        assert_eq!(face.name, name, "{id} name");
        assert_eq!(face.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(face.types, ["Instant"], "{id} types");
        assert_eq!((face.power, face.toughness), (None, None), "{id} p/t");
        assert!(face.targeting.is_none(), "{id} has no targets");
        let [SpellEffectKind::PumpAll {
            filter,
            power: printed_power,
            toughness: printed_toughness,
            scale: None,
        }] = face.spell_effect.as_slice()
        else {
            panic!("{id}: one PumpAll, got {:?}", face.spell_effect);
        };
        assert_eq!(
            (*printed_power, *printed_toughness),
            (power, toughness),
            "{id} bonus"
        );
        assert_eq!(
            filter.controller, None::<CreatureScopeController>,
            "{id}: every player's blocking creatures"
        );
        assert!(!filter.exclude_self, "{id}");
        assert_eq!(filter.matching.kind, TargetKind::Creature, "{id}");
        assert_eq!(
            filter.matching.combat_role,
            Some(CombatRole::Blocking),
            "{id}: blocking creatures only"
        );
    }
}

#[test]
fn issue_530_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, fingerprint) in [
        (
            "piety",
            "Piety",
            "471d450926adf08b43346000baeeb2cbd2bfa0ffab2d77bf57e4523f917e2b26",
        ),
        (
            "hold_the_line",
            "Hold the Line",
            "b3662997fe8fec17cfe136e27ec55d793cae76e20e9b7cc0e9d72a640b6a0bfa",
        ),
        (
            "rally",
            "Rally",
            "ebd4caaf66e7314eb63e6b701a0b53e476a522cc6575cc7eaf30d4963159831c",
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
