//! Issue #372 registry conformance for the four retained count-scaled static P/T identities.
//!
//! Xande and Moon-Vigil Adherents author `StaticAbilityDef::CountScaledSelfPt` over a public
//! graveyard count (CR 404.2, 613.4c); Song of Stupefaction authors the attached-scope
//! `AttachedModifier` count; Neo Exdeath authors a `CountScaledPowerToughness` CDA that defines
//! only power (CR 208.2a, 604.3). The ordinary printed clauses are covered by exact recipes too:
//! the Aura enchant line, Song's optional entry mill, and Exdeath's end-step transform trigger.
//! Avatar Destiny shares the attached count shape and is retained by #402
//! (`issue_402_avatar_destiny`). Cid, Timeless Artificer stays blocked by #368.

#[test]
fn issue_372_excludes_the_unretained_identities() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(
        registry.id_for_name("Cid, Timeless Artificer"),
        None,
        "Cid, Timeless Artificer has an unsupported clause and must stay unretained"
    );
}
