//! Registry conformance for the queue-v99 two-mode modal cohort: Molten Blast, Fiery Intervention,
//! Ready to Rumble and Tangletrap.
//!
//! Every card is a normal-layout instant or sorcery with a `modal_spell` of exactly two modes and
//! `min_modes: max_modes: 1`. Mode 2 is always `Destroy` of a target artifact — the family's stable
//! shape. Mode 1 is a damage payload whose amount and target filter are the family parameters.
//! Names, costs and numbers are printed data; each fingerprint is SHA-256 of the exact pinned
//! normalized Oracle text and is asserted against the refreshed `oracle_fingerprints.tsv`.

use tricerules_cards::primitives::{
    EffectSubject, PermanentTypeFilter, SpellEffectKind, TargetKind,
};
use tricerules_cards::{registry, Layout};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    /// Printed mode-1 damage.
    amount: u32,
    /// Printed mode-1 target filter.
    filter: ExpectedFilter,
    oracle_text_sha256: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ExpectedFilter {
    Creature,
    CreatureOrPlaneswalker,
    CreatureWithFlying,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "molten_blast",
        name: "Molten Blast",
        mana_cost: "{2}{R}",
        mana_value: 3,
        types: &["Instant"],
        amount: 2,
        filter: ExpectedFilter::CreatureOrPlaneswalker,
        oracle_text_sha256: "ec180665f121f3cf09e7ff474b9825d95eb9d0967d0a5f3f0cd8392e6c2c437f",
    },
    ExpectedCard {
        id: "fiery_intervention",
        name: "Fiery Intervention",
        mana_cost: "{4}{R}",
        mana_value: 5,
        types: &["Sorcery"],
        amount: 5,
        filter: ExpectedFilter::Creature,
        oracle_text_sha256: "f45277808c0d9a1f4c74a754a3552445270f496dccf5b885938a5d9b677ae612",
    },
    ExpectedCard {
        id: "ready_to_rumble",
        name: "Ready to Rumble",
        mana_cost: "{4}{R}",
        mana_value: 5,
        types: &["Sorcery"],
        amount: 5,
        filter: ExpectedFilter::CreatureOrPlaneswalker,
        oracle_text_sha256: "ee70c91aa59769c7eb373daf12684311be9854a659228b52cdbdf1fde11c891f",
    },
    ExpectedCard {
        id: "tangletrap",
        name: "Tangletrap",
        mana_cost: "{1}{G}",
        mana_value: 2,
        types: &["Instant"],
        amount: 5,
        filter: ExpectedFilter::CreatureWithFlying,
        oracle_text_sha256: "bd6c2c3861c8254318165bdd3f9dd6aed803fe584337239b60165ff3b5d22cf7",
    },
];

#[test]
fn q99_modal_damage_maps_definitions_and_their_two_modes() {
    for expected in CARDS {
        let id = expected.id;
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, expected.name, "{id}");
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(id),
            "{id}"
        );
        let face = definition.primary_face();
        assert_eq!(
            face.face_id.as_str(),
            expected.id.replace('-', "_"),
            "{id}: face id"
        );
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: mana value"
        );
        assert_eq!(face.types, expected.types, "{id}: printed type line");
        assert!(
            face.spell_effect.is_empty(),
            "{id}: a modal spell carries its effects on the modes"
        );

        let modal = face
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: a modal spell"));
        assert_eq!(modal.min_modes, 1, "{id}: choose exactly one mode");
        assert_eq!(modal.max_modes, 1, "{id}: choose exactly one mode");
        let [mode_one, mode_two] = modal.modes.as_slice() else {
            panic!("{id}: exactly two modes, got {}", modal.modes.len());
        };

        // Mode 1 is the damage payload; its amount and filter are the family parameters.
        let [SpellEffectKind::DamageTarget { amount, target }] = mode_one.effects.as_slice() else {
            panic!(
                "{id}: mode 1 is one damage payload, got {:?}",
                mode_one.effects
            );
        };
        assert_eq!(
            amount,
            &tricerules_cards::primitives::Amount::Fixed(expected.amount),
            "{id}: printed mode-1 damage"
        );
        match expected.filter {
            ExpectedFilter::Creature => {
                assert_eq!(
                    target.kind,
                    TargetKind::Creature,
                    "{id}: mode 1 targets a creature"
                );
                assert!(target.any_of.is_none(), "{id}: mode 1 is creature-only");
                assert!(
                    target.required_keywords.is_empty(),
                    "{id}: mode 1 has no keyword restriction"
                );
            }
            ExpectedFilter::CreatureOrPlaneswalker => {
                let branches = target
                    .any_of
                    .as_ref()
                    .unwrap_or_else(|| panic!("{id}: mode 1 is a union target"));
                assert_eq!(branches.len(), 2, "{id}: exactly two union branches");
                assert!(
                    branches
                        .iter()
                        .any(|branch| branch.kind == TargetKind::Creature),
                    "{id}: one branch is a creature"
                );
                assert!(
                    branches.iter().any(|branch| {
                        branch.kind == TargetKind::AnyPermanent
                            && branch.permanent_types == [PermanentTypeFilter::Planeswalker]
                    }),
                    "{id}: one branch is a planeswalker"
                );
            }
            ExpectedFilter::CreatureWithFlying => {
                assert_eq!(
                    target.kind,
                    TargetKind::Creature,
                    "{id}: mode 1 targets a creature"
                );
                assert!(target.any_of.is_none(), "{id}: mode 1 is a single leaf");
                assert_eq!(
                    target.required_keywords,
                    [tricerules_cards::Keyword::Flying],
                    "{id}: mode 1 requires flying"
                );
            }
        }

        // Mode 2 is the shared typed entry, identical on every member.
        let [SpellEffectKind::Destroy { subject }] = mode_two.effects.as_slice() else {
            panic!("{id}: mode 2 is one Destroy, got {:?}", mode_two.effects);
        };
        assert_eq!(
            subject,
            &EffectSubject::Chosen(Box::new(tricerules_cards::primitives::ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![PermanentTypeFilter::Artifact],
                ..Default::default()
            })),
            "{id}: mode 2 destroys a target artifact"
        );

        // Each mode carries its own targeting group, which is what keeps the two modes disjoint.
        for (index, mode) in [mode_one, mode_two].into_iter().enumerate() {
            let targeting = mode
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: mode {index} has a targeting group"));
            let [group] = targeting.groups.as_slice() else {
                panic!("{id}: mode {index} has one target group");
            };
            assert_eq!(group.min, 1, "{id}: mode {index} requires a target");
            assert_eq!(group.max, 1, "{id}: mode {index} takes one target");
            // A group that is not bound to its own mode's effect would offer a target the effect
            // never reads, so pin the binding rather than only the count.
            assert_eq!(
                group.effect_indices,
                [0],
                "{id}: mode {index}'s group binds its own effect"
            );
        }
    }

    // The mode-1 amount and filter are parameters: two distinct amounts and three distinct filters.
    let mut amounts: Vec<u32> = CARDS.iter().map(|expected| expected.amount).collect();
    amounts.sort_unstable();
    amounts.dedup();
    assert_eq!(
        amounts,
        vec![2, 5],
        "the printed mode-1 amount is a per-card parameter"
    );
    for filter in [
        ExpectedFilter::Creature,
        ExpectedFilter::CreatureOrPlaneswalker,
        ExpectedFilter::CreatureWithFlying,
    ] {
        assert!(
            CARDS.iter().any(|expected| expected.filter == filter),
            "the family covers the {filter:?} mode-1 filter leg"
        );
    }
}

#[test]
fn q99_modal_damage_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(expected.id))
            .unwrap_or_else(|| panic!("{}: missing fingerprint row", expected.id));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{}: fingerprint row shape", expected.id);
        assert_eq!(fields[1], expected.name, "{}: row name", expected.id);
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}
