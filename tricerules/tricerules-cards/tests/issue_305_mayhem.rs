//! Issue #305: the reviewed mappings of the two Mayhem {1}{R} cards.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{Color, SpellEffectKind, TargetKind};
use tricerules_cards::Amount;

#[test]
fn issue_305_cards_have_the_printed_characteristics_and_mayhem_cost() {
    let registry = tricerules_cards::registry::global();
    for (id, name, mana_cost, types, power_toughness) in [
        (
            "electros_bolt",
            "Electro's Bolt",
            "{2}{R}",
            &["Sorcery"][..],
            None,
        ),
        (
            "spider-islanders",
            "Spider-Islanders",
            "{3}{R}",
            &["Creature", "Spider", "Horror", "Citizen"][..],
            Some((4, 3)),
        ),
    ] {
        assert_eq!(registry.id_for_name(name), Some(id));
        let face = FaceExpectation {
            id,
            name,
            face_id: &id.replace('-', "_"),
            mana_cost,
            types,
            keywords: &[],
            power_toughness,
        }
        .check();
        assert_eq!(
            face.mayhem_cost.as_ref().map(ToString::to_string),
            Some("{1}{R}".to_owned()),
            "{id}"
        );
        assert!(face.flashback_cost.is_none(), "{id}");
        assert_eq!(face.color_identity(), [Color::Red], "{id}");
        assert!(face.static_abilities.is_empty(), "{id}");
        assert!(face.triggered_abilities.is_empty(), "{id}");
        assert!(face.activated_abilities.is_empty(), "{id}");
        if power_toughness.is_some() {
            assert!(face.spell_effect.is_empty(), "{id}: no other rules text");
            continue;
        }
        let [SpellEffectKind::DamageTarget { amount, target, .. }] = face.spell_effect.as_slice()
        else {
            panic!("{id}: {:?}", face.spell_effect);
        };
        assert_eq!(*amount, Amount::Fixed(4));
        assert_eq!(target.kind, TargetKind::Creature);
    }
}
