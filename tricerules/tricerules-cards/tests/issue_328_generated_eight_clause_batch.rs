//! Registry and presentation conformance for issue #328.
//!
//! The eight exact generator templates must register the reviewed Standard identities with their
//! complete typed payloads: CR 508.1/701.13 the attacking-only exile; CR 118.12a/602.2b/701.21 the
//! sacrifice-as-cost enchantment destruction; CR 503.1/603.2b/120.3 the upkeep controller-relative
//! self-damage; CR 701.25 the tap-for-surveil private partition; CR 611.2a/514.2 the tap-to-grant
//! haste activation; CR 110.4a the permanent-card graveyard return; CR 509.1b/611.2c the bounded
//! can't-block spell; and CR 611.2a/514.2/701.22 the shared-target pump + first strike + scry one.

use tricerules_cards::primitives::{CombatRole, EffectSubject, ObjectFilter, TargetKind};
use tricerules_cards::{Color, SpellEffectKind};

#[test]
fn issue_328_not_on_my_watch_exiles_only_attackers() {
    let definition = tricerules_cards::registry::global()
        .get("not_on_my_watch")
        .expect("Not on My Watch");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "not_on_my_watch");
    assert_eq!(face.mana_cost.to_string(), "{1}{W}");
    assert_eq!(face.types, ["Instant"]);
    assert_eq!(face.colors(), vec![Color::White]);
    assert_eq!(
        face.spell_effect,
        [SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::Creature,
                combat_role: Some(CombatRole::Attacking),
                ..ObjectFilter::default()
            })),
            linked_exile_id: None,
        }]
    );
    assert!(face.targeting.is_none());
}
