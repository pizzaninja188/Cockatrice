//! Issue #520: a typed `DamagedPermanents` Program receipt and the
//! `ExileIfWouldDieThisTurn(subject: DealtDamageThisWay(..))` consumer.
//!
//! Annihilating Fire, Incendiary Flow, Pillar of Flame and Yamabushi's Flame damage any target;
//! Anger of the Gods, Yamabushi's Storm and Underworld Fires damage each matching permanent. Each
//! binds its damage receipt into the exile-instead replacement, which is never a target.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, CompiledInstructionKind, ExileInsteadSubject, ObjectFilter, PermanentTypeFilter,
    ResultType, SpellEffectKind, TargetKind,
};
use tricerules_cards::{CardRegistry, ProgramOwnerId};

struct Expected {
    id: &'static str,
    name: &'static str,
    face_id: &'static str,
    mana_cost: &'static str,
    card_type: &'static str,
    damage: u32,
}

const ANY_TARGET: [Expected; 4] = [
    Expected {
        id: "annihilating_fire",
        name: "Annihilating Fire",
        face_id: "annihilating_fire",
        mana_cost: "{1}{R}{R}",
        card_type: "Instant",
        damage: 3,
    },
    Expected {
        id: "incendiary_flow",
        name: "Incendiary Flow",
        face_id: "incendiary_flow",
        mana_cost: "{1}{R}",
        card_type: "Sorcery",
        damage: 3,
    },
    Expected {
        id: "pillar_of_flame",
        name: "Pillar of Flame",
        face_id: "pillar_of_flame",
        mana_cost: "{R}",
        card_type: "Sorcery",
        damage: 2,
    },
    Expected {
        id: "yamabushis_flame",
        name: "Yamabushi's Flame",
        face_id: "yamabushi_s_flame",
        mana_cost: "{2}{R}",
        card_type: "Instant",
        damage: 3,
    },
];

const SWEEPS: [Expected; 3] = [
    Expected {
        id: "anger_of_the_gods",
        name: "Anger of the Gods",
        face_id: "anger_of_the_gods",
        mana_cost: "{1}{R}{R}",
        card_type: "Sorcery",
        damage: 3,
    },
    Expected {
        id: "yamabushis_storm",
        name: "Yamabushi's Storm",
        face_id: "yamabushi_s_storm",
        mana_cost: "{1}{R}",
        card_type: "Sorcery",
        damage: 1,
    },
    Expected {
        id: "underworld_fires",
        name: "Underworld Fires",
        face_id: "underworld_fires",
        mana_cost: "{1}{R}",
        card_type: "Sorcery",
        damage: 1,
    },
];

fn creature_or_planeswalker() -> ObjectFilter {
    ObjectFilter {
        any_of: Some(vec![
            ObjectFilter::default_creature(),
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![PermanentTypeFilter::Planeswalker],
                ..ObjectFilter::default()
            },
        ]),
        ..ObjectFilter::default()
    }
}

/// Checks the card identity and returns its compiled two-instruction body after asserting the
/// damage receipt slot feeds the exile-instead consumer.
fn compiled_damage_then_exile(expected: &Expected) -> (SpellEffectKind, ObjectFilter) {
    let id = expected.id;
    let face = FaceExpectation {
        id,
        name: expected.name,
        face_id: expected.face_id,
        mana_cost: expected.mana_cost,
        types: &[expected.card_type],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    assert!(face.spell_effect.is_empty(), "{id}: authored as a Program");
    assert!(face.activated_abilities.is_empty(), "{id}");
    assert!(face.triggered_abilities.is_empty(), "{id}");
    assert!(face.static_abilities.is_empty(), "{id}");

    let program = tricerules_cards::registry::global()
        .compiled_program_for_owner(&ProgramOwnerId::face(id, face.face_id.clone()))
        .unwrap_or_else(|| panic!("{id}: compiled face Program"));
    let [damage, exile] = program.body.steps.as_slice() else {
        panic!("{id}: damage then exile");
    };
    let [slot] = damage.outputs.as_slice() else {
        panic!("{id}: the damage instruction binds one receipt");
    };
    assert_eq!(
        program.slot(*slot).map(|slot| &slot.result_type),
        Some(&ResultType::DamagedPermanents),
        "{id}"
    );
    assert_eq!(
        exile.input,
        Some(*slot),
        "{id}: the exile reads that receipt"
    );
    assert!(exile.outputs.is_empty(), "{id}");
    let CompiledInstructionKind::Perform(damage) = &damage.kind else {
        panic!("{id}: damage is a Perform leaf");
    };
    let CompiledInstructionKind::Perform(exile) = &exile.kind else {
        panic!("{id}: exile is a Perform leaf");
    };
    let SpellEffectKind::ExileIfWouldDieThisTurn {
        subject: ExileInsteadSubject::DealtDamageThisWay(filter),
    } = exile.as_ref()
    else {
        panic!("{id}: the replacement watches the damage receipt, not a target");
    };
    (damage.as_ref().clone(), filter.clone())
}

#[test]
fn issue_520_any_target_burn_binds_its_damage_receipt_into_the_creature_replacement() {
    for expected in ANY_TARGET {
        let id = expected.id;
        let (damage, filter) = compiled_damage_then_exile(&expected);
        assert_eq!(
            damage,
            SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(expected.damage),
                target: ObjectFilter {
                    kind: TargetKind::AnyTarget,
                    ..ObjectFilter::default()
                },
            },
            "{id}"
        );
        assert_eq!(filter, ObjectFilter::default_creature(), "{id}");

        // One any-target group, bound to the damage only: the replacement adds no target role,
        // so player and planeswalker targets stay legal.
        let face = tricerules_cards::registry::global()
            .get(id)
            .unwrap()
            .primary_face();
        let targeting = face.targeting.as_ref().expect("targeting");
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: one target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}");
        let program = face.spell_program.as_ref().expect("authored Program");
        let [binding] = program.target_bindings.as_slice() else {
            panic!("{id}: one target binding");
        };
        assert_eq!(binding.instruction_id, "damage", "{id}");
        assert_eq!(binding.target_group_index, 0, "{id}");
    }
}

#[test]
fn issue_520_sweeps_bind_every_damaged_permanent_into_the_replacement() {
    for expected in SWEEPS {
        let id = expected.id;
        let (damage, filter) = compiled_damage_then_exile(&expected);
        let SpellEffectKind::DamageAll {
            amount,
            players,
            kind,
            and_players: None,
        } = damage
        else {
            panic!("{id}: DamageAll");
        };
        assert_eq!(amount, Amount::Fixed(expected.damage), "{id}");
        assert_eq!(
            players,
            Default::default(),
            "{id}: each player's permanents"
        );
        let face = tricerules_cards::registry::global()
            .get(id)
            .unwrap()
            .primary_face();
        assert!(face.targeting.is_none(), "{id}: untargeted");
        if id == "underworld_fires" {
            // "each creature and each planeswalker" / "a permanent dealt damage this way".
            assert_eq!(kind, creature_or_planeswalker(), "{id}");
            assert_eq!(
                filter,
                ObjectFilter {
                    kind: TargetKind::AnyPermanent,
                    ..ObjectFilter::default()
                },
                "{id}"
            );
        } else {
            assert_eq!(kind, ObjectFilter::default_creature(), "{id}");
            assert_eq!(filter, ObjectFilter::default_creature(), "{id}");
        }
    }
}

#[test]
fn issue_520_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in ANY_TARGET.iter().chain(SWEEPS.iter()) {
        let id = expected.id;
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(
            fields[..4],
            [id, expected.name, expected.face_id, expected.name],
            "{id}"
        );
        assert_eq!(fields[4].len(), 64, "fingerprint length for {id}");
    }
}

#[test]
fn issue_520_shipped_target_replacements_keep_their_target_subject() {
    let registry = tricerules_cards::registry::global();
    for id in ["lava_coil", "scorching_dragonfire", "flame-blessed_bolt"] {
        let face = registry.get(id).unwrap().primary_face();
        let [SpellEffectKind::DamageTarget { target, .. }, SpellEffectKind::ExileIfWouldDieThisTurn {
            subject: ExileInsteadSubject::Target(watched),
        }] = face.spell_effect.as_slice()
        else {
            panic!("{id}: damage and a target-bound replacement");
        };
        assert_eq!(
            target, watched,
            "{id}: the replacement shares the damage target"
        );
    }
}

fn sorcery(body: &str) -> String {
    format!(
        r#"(id: "receipt_fixture", name: "Receipt Fixture", face_id: "receipt_fixture",
            mana_cost: "{{R}}", types: ["Sorcery"], {body})"#
    )
}

fn rejection(source: &str) -> String {
    match CardRegistry::from_chunks_and_tokens(&[source], &[]) {
        Ok(_) => panic!("fixture must be rejected:\n{source}"),
        Err(error) => error.to_string(),
    }
}

fn program(damage_bind: &str, exile_input: &str, filter: &str) -> String {
    sorcery(&format!(
        r#"spell_program: Some((body: (steps: [
            (id: "damage", bind: [{damage_bind}], kind: Perform(DamageAll(amount: 2))),
            (id: "exile", input: {exile_input},
              kind: Perform(ExileIfWouldDieThisTurn(subject: DealtDamageThisWay({filter})))),
        ])))"#
    ))
}

#[test]
fn issue_520_the_shared_receipt_fixture_is_accepted() {
    CardRegistry::from_chunks_and_tokens(
        &[&program(
            r#""damaged""#,
            r#"Some("damaged")"#,
            "(kind: Creature)",
        )],
        &[],
    )
    .expect("a bound damage receipt registers");
}

#[test]
fn issue_520_a_flat_effect_list_cannot_read_a_damage_receipt() {
    let error = rejection(&sorcery(
        r#"spell_effect: [
            DamageAll(amount: 2),
            ExileIfWouldDieThisTurn(subject: DealtDamageThisWay((kind: Creature))),
        ]"#,
    ));
    assert!(
        error.contains("requires its typed DamagedPermanents Program input"),
        "{error}"
    );
}

#[test]
fn issue_520_the_receipt_consumer_requires_a_bound_damage_receipt() {
    let unbound = rejection(&program("", "None", "(kind: Creature)"));
    assert!(
        unbound.contains("requires an explicitly bound input result"),
        "{unbound}"
    );

    let wrong_type = rejection(&sorcery(
        r#"spell_program: Some((body: (steps: [
            (id: "draw", bind: ["drawn"], kind: Perform(Draw(count: 1))),
            (id: "exile", input: Some("drawn"),
              kind: Perform(ExileIfWouldDieThisTurn(subject: DealtDamageThisWay((kind: Creature))))),
        ])))"#,
    ));
    assert!(
        wrong_type.contains("has the wrong type for this instruction"),
        "{wrong_type}"
    );
}

#[test]
fn issue_520_a_receipt_filter_selects_only_permanents() {
    let error = rejection(&program(
        r#""damaged""#,
        r#"Some("damaged")"#,
        "(kind: AnyTarget)",
    ));
    assert!(
        error.contains("DealtDamageThisWay filter must select Creature or AnyPermanent"),
        "{error}"
    );
}
