//! Registry conformance for the queue-v104 "discard additional cost" cohort (Wild Guess, Waste
//! Away, Electric Revelation) and the "ETB choose one" cohort (Tormentor Exarch, Defiant Ogre,
//! Hooded Assassin).
//!
//! Each expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
use tricerules_cards::primitives::{
    AdditionalCost, Amount, EffectSubject, ObjectFilter, PermanentTypeFilter, PlayerRecipient,
    SpellEffectKind, TargetKind,
};
use tricerules_cards::{registry, AbilityPresentation, Layout, ManaCost};

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

#[test]
fn q104_batch_bc_discard_cohort_maps_the_printed_additional_cost() {
    for (id, mana_cost, mana_value, types) in [
        ("wild_guess", "{R}{R}", 2, vec!["Sorcery"]),
        ("waste_away", "{4}{B}", 5, vec!["Instant"]),
        ("electric_revelation", "{2}{R}", 3, vec!["Instant"]),
    ] {
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(
            registry::global().id_for_name(&definition.name),
            Some(id),
            "{id}: the RON id equals slugify(name)"
        );
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(mana_cost).expect("printed cost"),
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            mana_value,
            "{id}: printed mana value"
        );
        assert_eq!(
            face.types,
            types.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "{id}: printed card types"
        );
        assert_eq!(
            face.additional_costs,
            [AdditionalCost::DiscardCard],
            "{id}: CR 118.8/601.2h printed discard additional cost"
        );
        assert!(
            face.cast_cost_groups.is_empty(),
            "{id}: the cost is mandatory, not an announced option"
        );
    }
}

#[test]
fn q104_batch_bc_discard_cohort_payloads_are_the_printed_ones() {
    let wild = face("wild_guess");
    assert_eq!(
        wild.spell_effect,
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(2),
        }],
        "Wild Guess prints exactly 'Draw two cards.'"
    );

    let waste = face("waste_away");
    assert_eq!(
        waste.spell_effect,
        [SpellEffectKind::PumpTarget {
            power: -5,
            toughness: -5,
            scale: None,
            subject: EffectSubject::default(),
        }],
        "Waste Away prints the symmetric -5/-5"
    );
    let targeting = waste.targeting.as_ref().expect("the printed target");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!(
        (targeting.groups[0].min, targeting.groups[0].max),
        (1, 1),
        "exactly one mandatory creature target"
    );

    let electric = face("electric_revelation");
    assert_eq!(
        electric.spell_effect,
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(2),
        }],
        "Electric Revelation prints exactly 'Draw two cards.'"
    );
    assert_eq!(
        electric.flashback_cost,
        Some(ManaCost::parse("{3}{R}").expect("printed cost")),
        "the printed flashback cost is exactly three generic and one red"
    );
    assert!(
        electric.flashback_cost.is_some(),
        "CR 702.34: flashback is the printed face-level alternative cost"
    );
}

#[test]
fn q104_batch_bc_etb_modal_cohort_maps_the_printed_modal_shape() {
    for (id, mana_cost, mana_value, power, toughness) in [
        ("tormentor_exarch", "{3}{R}", 4, 2, 2),
        ("defiant_ogre", "{5}{R}", 6, 3, 5),
        ("hooded_assassin", "{2}{B}", 3, 1, 2),
    ] {
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(
            registry::global().id_for_name(&definition.name),
            Some(id),
            "{id}: the RON id equals slugify(name)"
        );
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(mana_cost).expect("printed cost"),
            "{id}: printed mana cost"
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            mana_value,
            "{id}: printed mana value"
        );
        assert_eq!(face.power, Some(power), "{id}: printed power");
        assert_eq!(face.toughness, Some(toughness), "{id}: printed toughness");
        assert_eq!(
            face.triggered_abilities.len(),
            1,
            "{id}: one printed entry trigger"
        );
        let trigger = &face.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![1, 2, 3]),
            "{id}: the printed trigger line owns all three Oracle lines"
        );
        let modal = trigger.modal.as_ref().expect("{id}: printed choose one");
        assert_eq!(
            (modal.min_modes, modal.max_modes),
            (1, 1),
            "{id}: CR 700.2b choose exactly one"
        );
        assert_eq!(modal.modes.len(), 2, "{id}: exactly two printed bullets");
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
            modal.modes.iter().all(|mode| mode.program.is_none()),
            "{id}: each mode is a legacy single-effect body"
        );
        assert!(
            modal.modes.iter().all(|mode| mode.effects.len() == 1),
            "{id}: each mode prints exactly one effect"
        );
    }
}

#[test]
fn q104_batch_bc_etb_modal_cohort_payloads_are_the_printed_ones() {
    // Tormentor Exarch: +2/+0 then -0/-2, both targeted creature pumps.
    let exarch = face("tormentor_exarch");
    let modes = &exarch.triggered_abilities[0]
        .modal
        .as_ref()
        .expect("Tormentor Exarch")
        .modes;
    assert_eq!(
        modes[0].effects,
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 0,
            scale: None,
            subject: EffectSubject::default(),
        }],
        "mode 1 is the printed +2/+0"
    );
    assert_eq!(
        modes[1].effects,
        [SpellEffectKind::PumpTarget {
            power: 0,
            toughness: -2,
            scale: None,
            subject: EffectSubject::default(),
        }],
        "mode 2 is the printed -0/-2, not a symmetric -2/-2"
    );
    for (index, mode) in modes.iter().enumerate() {
        let targeting = mode
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("mode {index} prints a target"));
        assert_eq!(
            (targeting.groups[0].min, targeting.groups[0].max),
            (1, 1),
            "mode {index} takes exactly one target"
        );
    }

    // Defiant Ogre: source-only +1/+1 counter then artifact destruction.
    let ogre = face("defiant_ogre");
    let modes = &ogre.triggered_abilities[0]
        .modal
        .as_ref()
        .expect("Defiant Ogre")
        .modes;
    assert_eq!(
        modes[0].effects,
        [SpellEffectKind::PutCounters {
            counter: tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }],
        "mode 1 is the printed counter on this creature"
    );
    assert!(modes[0].targeting.is_none(), "mode 1 takes no target");
    let artifact = match modes[1].effects.as_slice() {
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
            ..
        }] => filter,
        other => panic!("Defiant Ogre mode 2: one destroy, got {other:?}"),
    };
    assert_eq!(artifact.kind, TargetKind::AnyPermanent);
    assert_eq!(
        artifact.permanent_types,
        [PermanentTypeFilter::Artifact],
        "mode 2 is artifact-only"
    );

    // Hooded Assassin: source-only counter then the turn-scoped damaged-creature destroy.
    let assassin = face("hooded_assassin");
    let modes = &assassin.triggered_abilities[0]
        .modal
        .as_ref()
        .expect("Hooded Assassin")
        .modes;
    assert_eq!(
        modes[0].effects,
        [SpellEffectKind::PutCounters {
            counter: tricerules_cards::primitives::CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }],
        "mode 1 is the printed counter on this creature"
    );
    let damaged = match modes[1].effects.as_slice() {
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
            ..
        }] => filter,
        other => panic!("Hooded Assassin mode 2: one destroy, got {other:?}"),
    };
    assert_eq!(damaged.kind, TargetKind::Creature);
    assert_eq!(
        damaged.was_dealt_damage_this_turn,
        Some(true),
        "mode 2 reads the turn-scoped damaged history, not a live damage tally"
    );
}

#[test]
fn q104_batch_bc_etb_modal_cohort_prints_no_other_mechanics() {
    // Every member is exactly its printed entry trigger; a copied rider would show up here.
    for id in ["tormentor_exarch", "defiant_ogre", "hooded_assassin"] {
        let face = face(id);
        assert!(face.keywords.is_empty(), "{id}: no printed keyword");
        assert!(
            face.activated_abilities.is_empty(),
            "{id}: no printed activated ability"
        );
        assert!(
            face.static_abilities.is_empty(),
            "{id}: no printed static ability"
        );
        assert!(
            face.spell_effect.is_empty() && face.spell_program.is_none(),
            "{id}: a creature spell has no resolution of its own"
        );
    }
}

#[test]
fn q104_batch_bc_etb_modal_cohort_keeps_the_two_modes_distinct() {
    // Each card's two modes differ in more than a parameter, so a future merge would lose a
    // printed ability. Pin the distinguishing typed field per card.
    let ogre = face("defiant_ogre");
    let modes = &ogre.triggered_abilities[0].modal.as_ref().unwrap().modes;
    assert!(
        !matches!(modes[0].effects[0], SpellEffectKind::Destroy { .. }),
        "Defiant Ogre mode 1 is not removal"
    );
    assert!(
        matches!(modes[1].effects[0], SpellEffectKind::Destroy { .. }),
        "Defiant Ogre mode 2 is removal"
    );

    let assassin = face("hooded_assassin");
    let modes = &assassin.triggered_abilities[0]
        .modal
        .as_ref()
        .unwrap()
        .modes;
    assert!(
        modes[1].targeting.is_some(),
        "Hooded Assassin mode 2 takes a target while mode 1 takes none"
    );

    let exarch = face("tormentor_exarch");
    let modes = &exarch.triggered_abilities[0].modal.as_ref().unwrap().modes;
    let first_power = match &modes[0].effects[0] {
        SpellEffectKind::PumpTarget { power, .. } => *power,
        other => panic!("Tormentor Exarch mode 1: {other:?}"),
    };
    let second_power = match &modes[1].effects[0] {
        SpellEffectKind::PumpTarget { power, .. } => *power,
        other => panic!("Tormentor Exarch mode 2: {other:?}"),
    };
    assert_eq!(
        (first_power, second_power),
        (2, 0),
        "the two modes are a pump and a shrink, not one parameterized pump"
    );
}

#[test]
fn q104_batch_bc_each_card_is_a_single_normal_face() {
    for id in [
        "wild_guess",
        "waste_away",
        "electric_revelation",
        "tormentor_exarch",
        "defiant_ogre",
        "hooded_assassin",
    ] {
        let definition = registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.faces.len(), 1, "{id}: single-faced card");
        assert_eq!(
            definition.faces[0].face_id.as_str(),
            id,
            "{id}: one face owns the whole card"
        );
    }
}

#[test]
fn q104_batch_bc_discard_cohort_takes_no_other_printed_cost() {
    for (id, flashback) in [
        ("wild_guess", None),
        ("waste_away", None),
        ("electric_revelation", Some("{3}{R}")),
    ] {
        let face = face(id);
        assert!(
            face.cast_cost_groups.is_empty(),
            "{id}: no announced cast-cost group"
        );
        assert_eq!(
            face.flashback_cost.as_ref().map(|cost| cost.to_string()),
            flashback.map(|cost| cost.to_string()),
            "{id}: the printed alternative cost"
        );
        assert!(face.modal_spell.is_none(), "{id}: no printed modes");
        assert!(face.spell_program.is_none(), "{id}: no authored program");
        assert_eq!(
            face.spell_effect.len(),
            1,
            "{id}: exactly one printed resolution effect"
        );
    }
}

#[test]
fn q104_batch_bc_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, digest) in [
        (
            "wild_guess",
            "Wild Guess",
            "be6c82d2ad1424ca059be6c864de656543aa343aa6e8b35b2cf9494bdaabfd28",
        ),
        (
            "waste_away",
            "Waste Away",
            "94df5ca08e52752bbced5fff732f8af37e0ed2fc777868eb463fe3570a39cefc",
        ),
        (
            "electric_revelation",
            "Electric Revelation",
            "83b4806d7d0eac67def4ee5486bcbb52234d13f1696ad8c00766b3aa57211b8d",
        ),
        (
            "tormentor_exarch",
            "Tormentor Exarch",
            "a8be8d6ee1e67839406287ac2217597a51040a4a4ddb26f0460cae0d2291a4b3",
        ),
        (
            "defiant_ogre",
            "Defiant Ogre",
            "2272b97a4e64c5bbf9bf58ec6d25ae69a79a299f1580cc03c3407beaa9d87df2",
        ),
        (
            "hooded_assassin",
            "Hooded Assassin",
            "722afa37216047c3ebe51e1e88131312e4ea9cafc25e076a3cf065629a065967",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
            .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
        assert_eq!(fields[1], name, "{id}: row name");
        assert_eq!(fields[2], id, "{id}: face id equals the card id");
        assert_eq!(fields[3], name, "{id}: single face name");
        assert_eq!(
            fields[4], digest,
            "{id}: pinned normalized Oracle text fingerprint"
        );
    }
}

#[test]
fn q104_batch_bc_prints_no_unmodelled_filter() {
    // Guard against an over-broad copy: only the two intended target filters exist, and neither
    // borrows a controller restriction the printed text does not have.
    let waste = face("waste_away");
    let targeting = waste.targeting.as_ref().expect("the printed target");
    assert!(
        targeting.groups[0].relation.is_none(),
        "Waste Away's single target has no same-zone relation"
    );

    for id in ["defiant_ogre", "hooded_assassin"] {
        let face = face(id);
        let modes = &face.triggered_abilities[0].modal.as_ref().unwrap().modes;
        let filter: &ObjectFilter = match &modes[1].effects[0] {
            SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(filter),
                ..
            } => filter,
            other => panic!("{id}: {other:?}"),
        };
        assert_eq!(
            filter.controller,
            tricerules_cards::primitives::TargetController::Any,
            "{id}: the printed destroy has no controller restriction"
        );
        assert!(
            filter.required_subtypes.is_empty() && filter.required_keywords.is_empty(),
            "{id}: no unprinted subtype or keyword requirement"
        );
    }
}
