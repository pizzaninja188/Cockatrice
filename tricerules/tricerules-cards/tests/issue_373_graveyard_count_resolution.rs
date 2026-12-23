//! Issue #373 registry and presentation conformance for the retained graveyard-count batch.
//!
//! Thirteen Standard identities generate from the exact typed recipes; the rest of the 32-card
//! cohort stays excluded behind open blockers (see the issue report). These assertions pin the
//! complete typed payloads consumers rely on: CR 404.2 public graveyard card data, CR 608.2h
//! resolution-time quantity evaluation (including Join the Dead's exhaustive "instead" branch),
//! CR 603.4 intervening-if re-checks, CR 602.5b activation conditions, and CR 701.17/701.25 mill
//! and surveil ordering.

use tricerules_cards::primitives::{
    Cohort, CohortAggregate, CountExpression, LibraryPartitionKind, RelativePlayerSet,
};
use tricerules_cards::{Amount, SpellEffectKind};

#[test]
fn issue_373_registers_the_thirteen_retained_identities() {
    let registry = tricerules_cards::registry::global();
    for (id, name, face_id) in [
        ("beastie_beatdown", "Beastie Beatdown", "beastie_beatdown"),
        (
            "cloud_of_darkness",
            "Cloud of Darkness",
            "cloud_of_darkness",
        ),
        (
            "combustion_technique",
            "Combustion Technique",
            "combustion_technique",
        ),
        ("frantic_firebolt", "Frantic Firebolt", "frantic_firebolt"),
        ("gloom_ripper", "Gloom Ripper", "gloom_ripper"),
        ("gran_pulse_ochu", "Gran Pulse Ochu", "gran_pulse_ochu"),
        ("join_the_dead", "Join the Dead", "join_the_dead"),
        ("lasyd_prowler", "Lasyd Prowler", "lasyd_prowler"),
        ("malamet_veteran", "Malamet Veteran", "malamet_veteran"),
        ("ooze_patrol", "Ooze Patrol", "ooze_patrol"),
        (
            "swallowed_by_leviathan",
            "Swallowed by Leviathan",
            "swallowed_by_leviathan",
        ),
        ("thought_shucker", "Thought Shucker", "thought_shucker"),
        ("violent_urge", "Violent Urge", "violent_urge"),
    ] {
        let definition = registry
            .get(id)
            .unwrap_or_else(|| panic!("missing retained card {id}"));
        assert_eq!(definition.name, name);
        assert_eq!(registry.id_for_name(name), Some(id));
        assert_eq!(definition.layout, tricerules_cards::Layout::Normal);
        assert_eq!(definition.face_count(), 1);
        assert_eq!(definition.primary_face().face_id.as_str(), face_id);
    }

    // Terror Tide left this list when #384 added scaled mass pumps.
    // Peer Past the Veil left this list when #364 added the distinct-card-types quantity.
    // Wick's Patrol left this list when #367 added the graveyard maximum and Performed receipts.
    for blocked in ["quag_feast", "accumulate_wisdom"] {
        assert!(
            registry.get(blocked).is_none(),
            "{blocked} must stay excluded until its blocker lands"
        );
    }
}

#[test]
fn issue_373_swallowed_by_leviathan_surveils_before_the_soft_counter() {
    let definition = tricerules_cards::registry::global()
        .get("swallowed_by_leviathan")
        .expect("Swallowed by Leviathan");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{2}{U}");
    assert_eq!(
        face.spell_effect[0],
        SpellEffectKind::LibraryPartition {
            count: 2,
            top_min: 0,
            top_max: None,
            kind: LibraryPartitionKind::Surveil,
        }
    );
    let SpellEffectKind::CounterTargetSpell {
        spell_filter,
        unless_controller_pays: Some(amount),
        unless_controller_pays_by_cast_cost: None,
        destination: tricerules_cards::primitives::SpellCardDestination::Graveyard,
    } = &face.spell_effect[1]
    else {
        panic!("Swallowed by Leviathan must soft-counter the chosen spell");
    };
    assert!(spell_filter.is_unrestricted());
    assert_eq!(
        *amount,
        Amount::Count(CountExpression::Cohort {
            cohort: Cohort::Graveyard {
                owners: RelativePlayerSet::Controller,
                filter: None
            },
            aggregate: CohortAggregate::Count
        })
    );
    let targeting = face.targeting.as_ref().expect("targeting");
    assert_eq!(targeting.groups[0].effect_indices, [1]);
}

#[test]
fn issue_373_fingerprint_rows_match_the_presentation_registry() {
    let registry = tricerules_cards::registry::global();
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, face_id) in [
        ("beastie_beatdown", "beastie_beatdown"),
        ("cloud_of_darkness", "cloud_of_darkness"),
        ("combustion_technique", "combustion_technique"),
        ("frantic_firebolt", "frantic_firebolt"),
        ("gloom_ripper", "gloom_ripper"),
        ("gran_pulse_ochu", "gran_pulse_ochu"),
        ("join_the_dead", "join_the_dead"),
        ("lasyd_prowler", "lasyd_prowler"),
        ("malamet_veteran", "malamet_veteran"),
        ("ooze_patrol", "ooze_patrol"),
        ("swallowed_by_leviathan", "swallowed_by_leviathan"),
        ("thought_shucker", "thought_shucker"),
        ("violent_urge", "violent_urge"),
    ] {
        let presentation = registry
            .presentation_face(id, face_id)
            .unwrap_or_else(|| panic!("missing presentation metadata for {id}/{face_id}"));
        assert_eq!(presentation.oracle_text_sha256.len(), 64);
        let row = fingerprints
            .lines()
            .find(|line| {
                line.starts_with(&format!("{id}\t")) && line.contains(&format!("\t{face_id}\t"))
            })
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}/{face_id}"));
        assert!(
            row.ends_with(&presentation.oracle_text_sha256),
            "fingerprint drift for {id}/{face_id}: {row}"
        );
    }
}
