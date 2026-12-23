//! Registry and presentation conformance for issue #350.
//!
//! The Harmonize cast-method template must register the two completed Standard identities with
//! their complete typed payloads: CR 702.180 the graveyard alternative cost on the generated
//! sorcery face, plus the preserved basic-land search and return-target-creature effects.

use tricerules_cards::primitives::{CardTypeFilter, SearchDestination};
use tricerules_cards::{Color, SpellEffectKind};

#[test]
fn issue_350_roamers_routine_keeps_the_basic_land_search_and_harmonize_cost() {
    let definition = tricerules_cards::registry::global()
        .get("roamers_routine")
        .expect("Roamer's Routine");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{2}{G}");
    assert_eq!(
        face.harmonize_cost.as_ref().map(ToString::to_string),
        Some("{4}{G}".to_string())
    );
    assert!(face.flashback_cost.is_none());
    assert!(face.warp_cost.is_none());
    assert_eq!(face.types, ["Sorcery"]);
    assert_eq!(face.colors(), vec![Color::Green]);

    let [SpellEffectKind::SearchLibrary {
        optional,
        count,
        filter,
        destination,
        shuffle,
        reveal,
        ..
    }] = face.spell_effect.as_slice()
    else {
        panic!("Roamer's Routine must keep exactly one library-search effect");
    };
    assert!(!optional);
    assert_eq!(*count, tricerules_cards::Amount::Fixed(1));
    let filter = filter
        .as_ref()
        .expect("the search must filter by card type");
    assert_eq!(filter.card_type, Some(CardTypeFilter::BasicLand));
    assert_eq!(
        *destination,
        SearchDestination::Battlefield { tapped: true }
    );
    assert!(shuffle);
    assert!(!reveal);
    assert!(face.targeting.is_none());
    assert!(face.triggered_abilities.is_empty());
}

#[test]
fn issue_350_urenis_rebuff_keeps_the_return_effect_and_harmonize_cost() {
    let definition = tricerules_cards::registry::global()
        .get("urenis_rebuff")
        .expect("Ureni's Rebuff");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{1}{U}");
    assert_eq!(
        face.harmonize_cost.as_ref().map(ToString::to_string),
        Some("{5}{U}".to_string())
    );
    assert!(face.flashback_cost.is_none());
    assert!(face.warp_cost.is_none());
    assert_eq!(face.types, ["Sorcery"]);
    assert_eq!(face.colors(), vec![Color::Blue]);
    assert_eq!(
        face.spell_effect,
        [SpellEffectKind::ReturnToOwnersHand {
            subject: tricerules_cards::primitives::EffectSubject::Chosen(Box::new(
                tricerules_cards::primitives::ObjectFilter::default_creature()
            )),
        }]
    );
    assert!(face.targeting.is_none());
    assert!(face.triggered_abilities.is_empty());
}
