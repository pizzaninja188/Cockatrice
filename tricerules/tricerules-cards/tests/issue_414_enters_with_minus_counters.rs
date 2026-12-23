//! Issue #414 registry conformance for the five retained enters-with-minus-counter identities.
//!
//! Each retained card is generated from exact typed recipes: CR 614.1c / 122.6 entry replacements
//! place one or two -1/-1 counters through `StaticAbilityDef::EntersWithCounters`, and the companion
//! sorcery-speed activations pay `{mana}` plus one or two counters from the exact source generation
//! as an atomic cost (CR 602.2b / 601.2h / 122.1) before applying the shipped typed effect.
//! "Remove two counters from this creature" (Gnarlbark Elm and Reaping Willow) is authored as two
//! any-one-counter components so mixed-kind payment stays exact. The remaining unmapped siblings
//! stay unretained.

#[test]
fn issue_414_excludes_the_unmapped_siblings() {
    let registry = tricerules_cards::registry::global();
    for name in [
        "Flitterwing Nuisance",
        "Glen Elendra Guardian",
        "Slumbering Walker",
    ] {
        assert_eq!(
            registry.id_for_name(name),
            None,
            "{name} must stay unretained until its missing capability lands"
        );
    }
}
