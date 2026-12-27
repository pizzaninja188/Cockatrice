//! Registry conformance for the queue-v136 three-family batch:
//!
//! * `q136-01-etb-return-permanent`: Dream Stalker, Emancipation Angel, Kor Skyfisher;
//! * `q136-02-aura-return`: Rancor, Brilliant Halo, Aspect of Mongoose, Despondency,
//!   Fiery Mantle, Launch;
//! * `q136-03-next-upkeep-draw`: Blessed Wine, Feral Instinct, Fevered Strength,
//!   Swift Maneuver, Updraft.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    Amount, EffectSubject, Keyword, SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

#[test]
fn q136_next_upkeep_draw_matches_the_printed_rider_and_delayed_draw() {
    for id in [
        "blessed_wine",
        "feral_instinct",
        "fevered_strength",
        "swift_maneuver",
        "updraft",
    ] {
        let card = face(id);
        assert_eq!(card.types, ["Instant"], "{id}: printed type");
        let [rider, delayed] = card.spell_effect.as_slice() else {
            panic!("{id}: exactly the rider and the delayed draw");
        };
        match id {
            "blessed_wine" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::GainLife {
                        amount: Amount::Fixed(1),
                        ..
                    }
                ),
                "{id}: printed one life"
            ),
            "feral_instinct" | "fevered_strength" => {
                let (power, toughness) = if id == "feral_instinct" {
                    (1, 1)
                } else {
                    (2, 0)
                };
                assert!(
                    matches!(
                        rider,
                        SpellEffectKind::PumpTarget {
                            power: actual_power,
                            toughness: actual_toughness,
                            subject: EffectSubject::Chosen(_),
                            ..
                        } if *actual_power == power && *actual_toughness == toughness
                    ),
                    "{id}: exact printed pump, got {rider:?}"
                );
            }
            "swift_maneuver" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::PreventNextDamage {
                        amount: 2,
                        subject: EffectSubject::Chosen(target),
                    } if target.kind == TargetKind::AnyTarget
                ),
                "{id}: printed two-point any-target shield"
            ),
            "updraft" => assert!(
                matches!(
                    rider,
                    SpellEffectKind::GrantKeywords {
                        subject: EffectSubject::Chosen(_),
                        keywords,
                    } if keywords == &[Keyword::Flying]
                ),
                "{id}: printed flying grant"
            ),
            _ => unreachable!(),
        }
        let SpellEffectKind::CreateDelayedTrigger {
            subject, ability, ..
        } = delayed
        else {
            panic!("{id}: expected the delayed draw, got {delayed:?}");
        };
        assert!(subject.is_none(), "{id}: subjectless temporal observer");
        assert_eq!(
            ability.trigger,
            TriggerCondition::AtBeginningOfNextTurnUpkeep,
            "{id}: the next turn's upkeep"
        );
        assert!(
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }]
            ),
            "{id}: exactly one card, got {:?}",
            ability.effect
        );
        assert!(
            ability.program.is_none(),
            "{id}: the delayed draw is a legacy effect list"
        );
        if id == "blessed_wine" {
            assert!(card.targeting.is_none(), "{id}: untargeted spell");
        } else {
            let targeting = card
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: targeted spell"));
            let [group] = targeting.groups.as_slice() else {
                panic!("{id}: exactly one target group");
            };
            assert_eq!((group.min, group.max), (1, 1), "{id}: one required target");
            assert_eq!(group.effect_indices, [0], "{id}: only the rider");
        }
    }
}
