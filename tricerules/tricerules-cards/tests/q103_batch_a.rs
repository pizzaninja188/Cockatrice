//! Registry conformance for the queue-v103 "modal one or both" cohort: Subtle Strike, Winterflame,
//! Artful Takedown and Crush Contraband.
//!
//! Every card is the same `modal_spell: (min_modes: 1, max_modes: 2, ...)` shape with exactly two
//! legacy single-effect modes and no cast-cost group. Each expectation below is a printed Oracle
//! value or a Comprehensive Rules citation, never a value read back from the engine definition it is
//! checking.
use tricerules_cards::primitives::{
    EffectSubject, PermanentTypeFilter, SpellEffectKind, TargetKind,
};
use tricerules_cards::{registry, AbilityPresentation, Layout, ManaCost};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    oracle_text_sha256: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "subtle_strike",
        name: "Subtle Strike",
        mana_cost: "{1}{B}",
        mana_value: 2,
        types: &["Instant"],
        oracle_text_sha256: "a92a085ce2167db789efdc2ec545205c4c1428c547ed510d39a49960f06cdf15",
    },
    ExpectedCard {
        id: "winterflame",
        name: "Winterflame",
        mana_cost: "{1}{U}{R}",
        mana_value: 3,
        types: &["Instant"],
        oracle_text_sha256: "a6f9b0423b0722fd0ec806ae31375ee2868793f2db27b979f62a73a33dd920bc",
    },
    ExpectedCard {
        id: "artful_takedown",
        name: "Artful Takedown",
        mana_cost: "{2}{U}{B}",
        mana_value: 4,
        types: &["Instant"],
        oracle_text_sha256: "c5056577723b7cd35f2d006a169a2b933b5aff46169a32dd08a4c13ffd9d42a0",
    },
    ExpectedCard {
        id: "crush_contraband",
        name: "Crush Contraband",
        mana_cost: "{3}{W}",
        mana_value: 4,
        types: &["Instant"],
        oracle_text_sha256: "a78ca6755a91b8b72c8e70782dfe70a0ede1750a357743bdea596ece5fb76c98",
    },
];

#[test]
fn q103_modal_one_or_both_maps_definitions() {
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
            face.mana_cost,
            ManaCost::parse(expected.mana_cost).expect("printed cost"),
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{id}: printed mana value"
        );
        assert_eq!(
            face.types,
            expected
                .types
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            "{id}: printed card types"
        );

        // The shared entry: the printed "choose one or both" modal form.
        let modal = face
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: one printed modal ability"));
        assert_eq!(
            (modal.min_modes, modal.max_modes),
            (1, 2),
            "{id}: CR 700.2 choose one or both"
        );
        assert_eq!(modal.modes.len(), 2, "{id}: exactly two printed modes");
        // The line that prints "Choose one or both —" is the modal ability itself.
        assert_eq!(
            modal.modes[0].presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{id}: mode 1 maps the first bullet"
        );
        assert_eq!(
            modal.modes[1].presentation,
            AbilityPresentation::OracleLines(vec![3]),
            "{id}: mode 2 maps the second bullet"
        );
        assert!(
            face.cast_cost_groups.is_empty(),
            "{id}: there is no printed additional or alternative cost"
        );
        assert!(
            face.additional_costs.is_empty(),
            "{id}: no printed additional cost"
        );
        for (index, mode) in modal.modes.iter().enumerate() {
            assert!(
                mode.linked_cast_cost.is_none(),
                "{id}: mode {index} is not tied to a cast-cost option"
            );
            assert!(
                mode.program.is_none(),
                "{id}: the legacy single-effect body is the whole mode"
            );
            assert_eq!(
                mode.effects.len(),
                1,
                "{id}: mode {index} prints exactly one effect"
            );
            // CR 115.1: each mode owns one mandatory target group referencing its own effect.
            let targeting = mode
                .targeting
                .as_ref()
                .unwrap_or_else(|| panic!("{id}: mode {index} prints a target"));
            assert_eq!(targeting.groups.len(), 1, "{id}: mode {index}");
            assert_eq!(
                (targeting.groups[0].min, targeting.groups[0].max),
                (1, 1),
                "{id}: mode {index} takes exactly one target"
            );
            assert_eq!(
                targeting.groups[0].effect_indices,
                [0],
                "{id}: mode {index} reads its own effect"
            );
        }
    }
}

#[test]
fn q103_modal_one_or_both_payloads_are_the_printed_ones() {
    let face = |id: &str| {
        registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"))
            .primary_face()
    };

    // Subtle Strike: -1/-1 then a +1/+1 counter, in printed order.
    let strike = face("subtle_strike");
    let modes = &strike.modal_spell.as_ref().expect("Subtle Strike").modes;
    assert_eq!(
        modes[0].effects,
        [SpellEffectKind::PumpTarget {
            power: -1,
            toughness: -1,
            subject: EffectSubject::Chosen(Box::new(
                tricerules_cards::primitives::ObjectFilter::default_creature()
            )),
            scale: None,
        }],
        "mode 1 is the printed -1/-1"
    );
    assert_eq!(
        modes[1].effects,
        [SpellEffectKind::PutCounters {
            counter: tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
            count: tricerules_cards::primitives::Amount::Fixed(1),
            subject: EffectSubject::Chosen(Box::new(
                tricerules_cards::primitives::ObjectFilter::default_creature()
            )),
        }],
        "mode 2 is the printed +1/+1 counter"
    );

    // Winterflame: tap then 2 damage.
    let flame = face("winterflame");
    let modes = &flame.modal_spell.as_ref().expect("Winterflame").modes;
    assert_eq!(
        modes[0].effects,
        [SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(Box::new(
                tricerules_cards::primitives::ObjectFilter::default_creature()
            ))
        }],
        "mode 1 is the printed creature-only tap"
    );
    assert_eq!(
        modes[1].effects,
        [SpellEffectKind::DamageTarget {
            amount: tricerules_cards::primitives::Amount::Fixed(2),
            target: tricerules_cards::primitives::ObjectFilter::default_creature(),
        }],
        "mode 2 is the printed 2 damage"
    );

    // Artful Takedown: tap then the asymmetric -2/-4.
    let takedown = face("artful_takedown");
    let modes = &takedown
        .modal_spell
        .as_ref()
        .expect("Artful Takedown")
        .modes;
    assert_eq!(
        modes[0].effects,
        [SpellEffectKind::Tap {
            subject: EffectSubject::Chosen(Box::new(
                tricerules_cards::primitives::ObjectFilter::default_creature()
            ))
        }],
        "mode 1 is the printed creature-only tap"
    );
    assert_eq!(
        modes[1].effects,
        [SpellEffectKind::PumpTarget {
            power: -2,
            toughness: -4,
            subject: EffectSubject::Chosen(Box::new(
                tricerules_cards::primitives::ObjectFilter::default_creature()
            )),
            scale: None,
        }],
        "mode 2 is the printed -2/-4, which is asymmetric"
    );

    // Crush Contraband: two distinct permanent-type exiles.
    let contraband = face("crush_contraband");
    let modes = &contraband
        .modal_spell
        .as_ref()
        .expect("Crush Contraband")
        .modes;
    let artifact_filter = match modes[0].effects.as_slice() {
        [SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(filter),
            ..
        }] => filter,
        other => panic!("Crush Contraband mode 1: one exile, got {other:?}"),
    };
    assert_eq!(artifact_filter.kind, TargetKind::AnyPermanent);
    assert_eq!(
        artifact_filter.permanent_types,
        [PermanentTypeFilter::Artifact],
        "mode 1 is artifact-only"
    );
    let enchantment_filter = match modes[1].effects.as_slice() {
        [SpellEffectKind::Exile {
            subject: EffectSubject::Chosen(filter),
            ..
        }] => filter,
        other => panic!("Crush Contraband mode 2: one exile, got {other:?}"),
    };
    assert_eq!(enchantment_filter.kind, TargetKind::AnyPermanent);
    assert_eq!(
        enchantment_filter.permanent_types,
        [PermanentTypeFilter::Enchantment],
        "mode 2 is enchantment-only"
    );
}

#[test]
fn q103_modal_one_or_both_cards_print_no_other_mechanics() {
    // These four instants are exactly the modal spell; there is no keyword or rider to check.
    for expected in CARDS {
        let face = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id))
            .primary_face();
        assert!(
            face.keywords.is_empty(),
            "{}: no printed keyword",
            expected.id
        );
        assert!(
            face.triggered_abilities.is_empty(),
            "{}: no printed trigger",
            expected.id
        );
        assert!(
            face.activated_abilities.is_empty(),
            "{}: no printed activated ability",
            expected.id
        );
        assert!(
            face.static_abilities.is_empty(),
            "{}: no printed static ability",
            expected.id
        );
        assert!(
            face.spell_effect.is_empty(),
            "{}: the modes own the resolution, not a flat list",
            expected.id
        );
        assert!(
            face.spell_program.is_none(),
            "{}: the modes own the resolution, not a spell program",
            expected.id
        );
    }
}

#[test]
fn q103_modal_one_or_both_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for expected in CARDS {
        let id = expected.id;
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
            .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
        assert_eq!(fields[1], expected.name, "{id}: row name");
        assert_eq!(
            fields[4], expected.oracle_text_sha256,
            "{id}: pinned normalized Oracle text fingerprint"
        );
    }
}
