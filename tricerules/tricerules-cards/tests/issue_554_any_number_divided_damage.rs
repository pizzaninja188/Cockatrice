//! Issue #554: a fixed amount of damage divided as you choose among any number of targets
//! (CR 107.1c, 601.2d): Pyrotechnics, Boulderfall, Violent Eruption and Volley of Boulders.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, DamageDivision, SpellEffectKind, StaticAbilityDef, TargetKind,
};
use tricerules_cards::AbilityPresentation;

enum Rider {
    None,
    Flashback(&'static str),
    Madness(&'static str),
}

struct Expected {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    card_type: &'static str,
    damage: u32,
    rider: Rider,
}

const CARDS: [Expected; 4] = [
    Expected {
        id: "pyrotechnics",
        name: "Pyrotechnics",
        mana_cost: "{4}{R}",
        card_type: "Sorcery",
        damage: 4,
        rider: Rider::None,
    },
    Expected {
        id: "boulderfall",
        name: "Boulderfall",
        mana_cost: "{6}{R}{R}",
        card_type: "Instant",
        damage: 5,
        rider: Rider::None,
    },
    Expected {
        id: "violent_eruption",
        name: "Violent Eruption",
        mana_cost: "{1}{R}{R}{R}",
        card_type: "Instant",
        damage: 4,
        rider: Rider::Madness("{1}{R}{R}"),
    },
    Expected {
        id: "volley_of_boulders",
        name: "Volley of Boulders",
        mana_cost: "{8}{R}",
        card_type: "Sorcery",
        damage: 6,
        rider: Rider::Flashback("{R}{R}{R}{R}{R}{R}"),
    },
];

#[test]
fn issue_554_cards_map_a_fixed_choose_at_cast_division_over_any_number_of_targets() {
    for expected in CARDS {
        let id = expected.id;
        let face = FaceExpectation {
            id,
            name: expected.name,
            face_id: id,
            mana_cost: expected.mana_cost,
            types: &[expected.card_type],
            keywords: &[],
            power_toughness: None,
        }
        .check();
        let [SpellEffectKind::DamageTargets {
            amount,
            target,
            division,
            extra_mana_per_target,
        }] = face.spell_effect.as_slice()
        else {
            panic!("{id}: exactly one DamageTargets");
        };
        assert_eq!(*amount, Amount::Fixed(expected.damage), "{id}");
        assert_eq!(target.kind, TargetKind::AnyTarget, "{id}");
        assert_eq!(*division, DamageDivision::ChooseAtCast, "{id}");
        assert_eq!(*extra_mana_per_target, 0, "{id}");

        // "Any number of targets": one group, zero allowed, no printed upper bound.
        let targeting = face
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: targeting"));
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: one target group");
        };
        assert_eq!((group.min, group.max), (0, u32::MAX), "{id}");
        assert_eq!(group.effect_indices, [0], "{id}");

        assert!(face.activated_abilities.is_empty(), "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
        assert!(face.spell_keywords.is_empty(), "{id}");
        match expected.rider {
            Rider::None => {
                assert!(face.static_abilities.is_empty(), "{id}");
                assert!(face.flashback_cost.is_none(), "{id}");
            }
            Rider::Flashback(cost) => {
                assert!(face.static_abilities.is_empty(), "{id}");
                assert_eq!(
                    face.flashback_cost.as_ref().map(ToString::to_string),
                    Some(cost.to_string()),
                    "{id}"
                );
            }
            Rider::Madness(cost) => {
                assert!(face.flashback_cost.is_none(), "{id}");
                let [madness] = face.static_abilities.as_slice() else {
                    panic!("{id}: one static ability");
                };
                assert_eq!(
                    madness.presentation,
                    AbilityPresentation::OracleLines(vec![2]),
                    "{id}"
                );
                assert!(
                    matches!(
                        &madness.definition,
                        StaticAbilityDef::Madness { cost: printed } if printed.to_string() == cost
                    ),
                    "{id}: madness {cost}"
                );
            }
        }
    }
}

#[test]
fn issue_554_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let id = expected.id;
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[..4], [id, expected.name, id, expected.name], "{id}");
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
        assert!(
            fields[4].chars().all(|ch| ch.is_ascii_hexdigit()),
            "fingerprint digest for {id}"
        );
    }
}
