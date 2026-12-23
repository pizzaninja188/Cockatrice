//! Issue #454 registry and presentation conformance for the activated mana-and-tap Surveil 1
//! family cohort.
//!
//! All seven identities print exactly `<mana cost>, {T}: Surveil 1.` in the pinned Scryfall
//! snapshot `27bf3214-1271-490b-bdfe-c0be6c23d02e`; exact-name records and `rulings_uri`
//! responses were fetched 2026-09-19 and none returned rulings. The expectations below are the
//! reviewed printed Oracle behavior and the shipped typed vocabulary, not a copy of generator
//! output. CR 701.25 (surveil), CR 602.2b (activated-ability costs), CR 614.1c (enters tapped),
//! and CR 605 (mana abilities) govern the asserted shapes.

use tricerules_cards::primitives::{LibraryPartitionKind, SpellEffectKind};
use tricerules_cards::{AbilityCost, ActivatedAbilityDef, CardFace, ManaCost};

fn surveil_activated(face: &CardFace) -> &ActivatedAbilityDef {
    face.activated_abilities
        .iter()
        .find(|ability| {
            matches!(
                ability.effect.as_slice(),
                [SpellEffectKind::LibraryPartition {
                    kind: LibraryPartitionKind::Surveil,
                    ..
                }]
            )
        })
        .expect("face prints the reviewed activated surveil ability")
}

#[test]
fn issue_454_excluded_two_mana_identities_stay_unregistered() {
    // Lunatic Pandora and Coastal Bulwark were admitted as complete cards by queue-v204
    // (q204-03-activated-surveil-permanents); Laser Screwdriver still prints unsupported clauses.
    let registry = tricerules_cards::registry::global();
    let id = "laser_screwdriver";
    let name = "Laser Screwdriver";
    assert!(
        registry.get(id).is_none(),
        "{id} prints other unsupported clauses and must stay unregistered"
    );
    assert!(
        registry.id_for_name(name).is_none(),
        "{id} must not resolve by name"
    );
}

#[test]
fn issue_454_shipped_surveil_identities_stay_unchanged() {
    let registry = tricerules_cards::registry::global();

    for id in [
        "ominous_asylum",
        "savage_mansion",
        "university_campus",
        "sinister_hideout",
        "suburban_sanctuary",
    ] {
        let definition = registry
            .get(id)
            .unwrap_or_else(|| panic!("missing shipped four-mana surveil land {id}"));
        let ability = surveil_activated(definition.primary_face());
        assert_eq!(
            ability.costs,
            [
                AbilityCost::Mana(ManaCost::parse("{4}").expect("reviewed cost")),
                AbilityCost::Tap,
            ],
            "{id} must keep its four-mana surveil cost"
        );
    }

    let wall = registry
        .get("rune-sealed_wall")
        .expect("Rune-Sealed Wall must stay registered");
    let ability = surveil_activated(wall.primary_face());
    assert_eq!(
        ability.costs,
        [AbilityCost::Tap],
        "Rune-Sealed Wall must keep its no-mana surveil cost"
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::LibraryPartition {
            count: 1,
            top_min: 0,
            top_max: None,
            kind: LibraryPartitionKind::Surveil,
        }]
    );
}
