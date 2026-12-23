//! Issue #520: a typed `DamagedPermanents` Program receipt and the
//! `ExileIfWouldDieThisTurn(subject: DealtDamageThisWay(..))` consumer.
//!
//! Annihilating Fire, Incendiary Flow, Pillar of Flame and Yamabushi's Flame damage any target;
//! Anger of the Gods, Yamabushi's Storm and Underworld Fires damage each matching permanent. Each
//! binds its damage receipt into the exile-instead replacement, which is never a target.

use tricerules_cards::primitives::{ExileInsteadSubject, SpellEffectKind};
use tricerules_cards::CardRegistry;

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
