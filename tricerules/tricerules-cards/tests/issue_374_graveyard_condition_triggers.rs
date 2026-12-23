//! Issue #374 registry conformance for the five retained graveyard-condition trigger identities.
//!
//! Every retained card is keyed on public graveyard state (CR 404.2) through the shipped
//! graveyard `Quantity` condition, rechecked at trigger creation and resolution (CR 603.4). The
//! Elf/Lesson predicates use `required_subtypes`, the Descend-4 permanent predicate uses the
//! shipped instant/sorcery exclusion, and the Delirium gate counts distinct card types. Creakwood
//! Safewright's unconditional entry replacement is the generic three -1/-1 counter template. The
//! remaining blocked cohort identities stay unregistered until their narrower non-graveyard primitives
//! land.

#[test]
fn issue_374_blocked_identities_stay_unregistered() {
    let registry = tricerules_cards::registry::global();
    for name in [
        "Fear of Burning Alive",
        "Osseous Sticktwister",
        "Starving Revenant",
        "Trystan, Callous Cultivator // Trystan, Penitent Culler",
    ] {
        assert!(
            registry.id_for_name(name).is_none(),
            "{name} must stay fail-closed until its narrower blocker lands"
        );
    }
}
