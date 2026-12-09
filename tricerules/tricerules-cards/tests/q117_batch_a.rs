#![allow(unused_imports)]
//! Registry conformance for the queue-v117 three-family batch:
//!
//! * `q117-01-two-mode-commands`: Command Decision, Healing Leaves, Professor's Warning,
//!   Rip Apart, Thunderbolt;
//! * `q117-02-entry-lifegain`: Essence Warden, Greenhouse Propagator, Kor Celebrant,
//!   Prosperous Innkeeper;
//! * `q117-03-becomes-tapped-riders`: Vampire Envoy, Wakandan Tusker, Reckless Racer.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CastTriggerPlayer, CounterKind, EffectSubject, InstructionKind,
    ObjectFilter, PermanentTypeFilter, PowerComparison, SpellEffectKind, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardFace, Keyword, Layout, ManaCost};

fn fingerprint_row(id: &str) -> Vec<&'static str> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    let row = fingerprints
        .lines()
        .find(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .unwrap_or_else(|| panic!("{id}: missing fingerprint row"));
    let fields: Vec<&str> = row.split('\t').collect();
    assert_eq!(fields.len(), 5, "{id}: fingerprint row shape");
    fields
}

fn definition(id: &str) -> &'static tricerules_cards::CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

struct Identity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    Identity {
        id: "command_decision",
        face_id: "command_decision",
        name: "Command Decision",
        cost: "{1}{W}",
        mana_value: 2,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "db70e28badb3d553ba0d7d6c2bb7b83f04814ebbbaa440b1969044f8e913dcc9",
    },
    Identity {
        id: "healing_leaves",
        face_id: "healing_leaves",
        name: "Healing Leaves",
        cost: "{G}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "e9e4b2aa2b6508aacb34b1bbdc5d9c27130542ffb712cefac90d40aaf6f7e92e",
    },
    Identity {
        id: "professors_warning",
        face_id: "professors_warning",
        name: "Professor's Warning",
        cost: "{B}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "7ebdb1c910afa93f2d24950a75b9679f8f464058ff18ae0be21c8c26d30304c3",
    },
    Identity {
        id: "rip_apart",
        face_id: "rip_apart",
        name: "Rip Apart",
        cost: "{R}{W}",
        mana_value: 2,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "9040322e0d5c35ec1aef993de12dd2609e6f3f99923a66936e81de42681592a1",
    },
    Identity {
        id: "thunderbolt",
        face_id: "thunderbolt",
        name: "Thunderbolt",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "d383ca57b33a80546317b695a1d13b08003b02bffe842df7110078b9aba42c9e",
    },
    Identity {
        id: "essence_warden",
        face_id: "essence_warden",
        name: "Essence Warden",
        cost: "{G}",
        mana_value: 1,
        types: &["Creature", "Elf", "Shaman"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "d3938d0dcd6ceea3318c5d87220a4842f86a1b30fc1aff0908e41caaeabf828d",
    },
    Identity {
        id: "greenhouse_propagator",
        face_id: "greenhouse_propagator",
        name: "Greenhouse Propagator",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Cat", "Druid"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "2e1c13a8f29d326d3214071b137845b13c609b01bf1564d68c45bfc13055d52f",
    },
    Identity {
        id: "kor_celebrant",
        face_id: "kor_celebrant",
        name: "Kor Celebrant",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Kor", "Cleric"],
        power: Some(1),
        toughness: Some(4),
        fingerprint: "ea50821ff0f1fa3239c0301245356ce7bc2fea0ef8db4e57733a627f54ab0e4b",
    },
    Identity {
        id: "prosperous_innkeeper",
        face_id: "prosperous_innkeeper",
        name: "Prosperous Innkeeper",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Halfling", "Citizen"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "fb6acee581faa6fc4892ecc538bb3bd9e10491eb76b34fb3567bf4da56dca630",
    },
    Identity {
        id: "vampire_envoy",
        face_id: "vampire_envoy",
        name: "Vampire Envoy",
        cost: "{2}{B}",
        mana_value: 3,
        types: &["Creature", "Vampire", "Cleric", "Ally"],
        power: Some(1),
        toughness: Some(4),
        fingerprint: "6241fc7a8cccb3a689ba288c0e05ed8c81435a312dfb89f8eb524bb0e796eb87",
    },
    Identity {
        id: "wakandan_tusker",
        face_id: "wakandan_tusker",
        name: "Wakandan Tusker",
        cost: "{1}{G/W}",
        mana_value: 2,
        types: &["Creature", "Elephant"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "3d40f4e589ae4bc514396ecbb6711d8e13f1bb86e3dd080b92656e5c2d89e9e3",
    },
    Identity {
        id: "reckless_racer",
        face_id: "reckless_racer",
        name: "Reckless Racer",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Human", "Pilot"],
        power: Some(2),
        toughness: Some(3),
        fingerprint: "fe8f9bbd6c32c1f9b267f8e431aabd254924a85f58e769b485e16e76311f9ac7",
    },
];

#[test]
fn q117_batch_identities_and_mana_values_match_the_pinned_bulk() {
    for expected in CARDS {
        let card = definition(expected.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(card.name, expected.name, "{}: printed name", expected.id);
        assert_eq!(card.faces.len(), 1, "{}: single face", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let face = face(expected.id);
        assert_eq!(
            face.face_id.as_str(),
            expected.face_id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(expected.cost).expect("printed cost"),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            face.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        let types: Vec<&str> = face.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        assert_eq!(face.power, expected.power, "{}: printed power", expected.id);
        assert_eq!(
            face.toughness, expected.toughness,
            "{}: printed toughness",
            expected.id
        );
    }
}

#[test]
fn q117_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

#[test]
fn q117_modal_commands_map_two_one_line_modes() {
    let expected: &[(&str, [&str; 2], [bool; 2])] = &[
        ("command_decision", ["Destroy", "Draw"], [true, false]),
        (
            "healing_leaves",
            ["TargetPlayerGainsLife", "PreventNextDamage"],
            [false, false],
        ),
        (
            "professors_warning",
            ["PutCounters", "GrantKeywords"],
            [true, true],
        ),
        ("rip_apart", ["DamageTarget", "Destroy"], [true, true]),
        (
            "thunderbolt",
            ["DamageTarget", "DamageTarget"],
            [true, true],
        ),
    ];
    for (id, effects, targeted) in expected {
        let card = face(id);
        let modal = card
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: printed modal spell"));
        assert_eq!(
            (modal.min_modes, modal.max_modes),
            (1, 1),
            "{id}: choose one"
        );
        assert_eq!(modal.modes.len(), 2, "{id}: two printed bullets");
        for (index, expected_effect) in effects.iter().enumerate() {
            let mode = &modal.modes[index];
            assert_eq!(
                mode.effects.len(),
                1,
                "{id}: mode {} has one printed effect",
                index + 1
            );
            let symbol = match &mode.effects[0] {
                SpellEffectKind::Destroy { .. } => "Destroy",
                SpellEffectKind::Draw { .. } => "Draw",
                SpellEffectKind::TargetPlayerGainsLife { .. } => "TargetPlayerGainsLife",
                SpellEffectKind::PreventNextDamage { .. } => "PreventNextDamage",
                SpellEffectKind::PutCounters { .. } => "PutCounters",
                SpellEffectKind::GrantKeywords { .. } => "GrantKeywords",
                SpellEffectKind::DamageTarget { .. } => "DamageTarget",
                other => panic!("unexpected effect {other:?}"),
            };
            assert_eq!(symbol, *expected_effect, "{id}: mode {}", index + 1);
            assert_eq!(
                mode.targeting.is_some(),
                targeted[index],
                "{id}: mode {} targeting shape",
                index + 1
            );
        }
    }
}

#[test]
fn q117_modal_commands_pin_the_printed_payload_parameters() {
    let mode = |id: &str, index: usize| {
        &face(id)
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: modal"))
            .modes[index]
    };

    match &mode("healing_leaves", 0).effects[0] {
        SpellEffectKind::TargetPlayerGainsLife { amount, target } => {
            assert_eq!(*amount, Amount::Fixed(3));
            assert_eq!(target.kind, TargetKind::AnyPlayer);
        }
        other => panic!("Healing Leaves mode 1: {other:?}"),
    }
    match &mode("healing_leaves", 1).effects[0] {
        SpellEffectKind::PreventNextDamage { amount, target } => {
            assert_eq!(*amount, 3);
            assert_eq!(target.kind, TargetKind::AnyTarget);
        }
        other => panic!("Healing Leaves mode 2: {other:?}"),
    }

    match &mode("command_decision", 0).effects[0] {
        SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        } => {
            assert_eq!(filter.kind, TargetKind::Creature);
            assert_eq!(filter.power, Some(PowerComparison::AtLeast(4)));
        }
        other => panic!("Command Decision mode 1: {other:?}"),
    }
    match &mode("command_decision", 1).effects[0] {
        SpellEffectKind::Draw { count, .. } => assert_eq!(*count, Amount::Fixed(1)),
        other => panic!("Command Decision mode 2: {other:?}"),
    }

    match &mode("professors_warning", 0).effects[0] {
        SpellEffectKind::PutCounters {
            counter,
            count,
            subject: EffectSubject::Chosen(filter),
        } => {
            assert_eq!(*counter, CounterKind::PlusOnePlusOne);
            assert_eq!(*count, Amount::Fixed(1));
            assert_eq!(filter.kind, TargetKind::Creature);
        }
        other => panic!("Professor's Warning mode 1: {other:?}"),
    }
    match &mode("professors_warning", 1).effects[0] {
        SpellEffectKind::GrantKeywords { keywords, subject } => {
            assert_eq!(keywords, &[Keyword::Indestructible]);
            match subject {
                EffectSubject::Chosen(filter) => {
                    assert_eq!(filter.kind, TargetKind::Creature);
                }
                other => panic!("Professor's Warning mode 2 subject: {other:?}"),
            }
        }
        other => panic!("Professor's Warning mode 2: {other:?}"),
    }

    match &mode("rip_apart", 0).effects[0] {
        SpellEffectKind::DamageTarget { amount, target } => {
            assert_eq!(*amount, Amount::Fixed(3));
            let branches = target.any_of.as_ref().expect("creature-or-planeswalker");
            assert_eq!(branches.len(), 2);
            assert_eq!(branches[0].kind, TargetKind::Creature);
            assert_eq!(branches[1].kind, TargetKind::AnyPermanent);
            assert_eq!(
                branches[1].permanent_types,
                vec![PermanentTypeFilter::Planeswalker]
            );
        }
        other => panic!("Rip Apart mode 1: {other:?}"),
    }
    match &mode("rip_apart", 1).effects[0] {
        SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        } => {
            assert_eq!(
                filter.permanent_types,
                vec![
                    PermanentTypeFilter::Artifact,
                    PermanentTypeFilter::Enchantment
                ]
            );
        }
        other => panic!("Rip Apart mode 2: {other:?}"),
    }

    match &mode("thunderbolt", 0).effects[0] {
        SpellEffectKind::DamageTarget { amount, target } => {
            assert_eq!(*amount, Amount::Fixed(3));
            let branches = target.any_of.as_ref().expect("player-or-planeswalker");
            assert_eq!(branches.len(), 2);
            assert_eq!(branches[0].kind, TargetKind::AnyPlayer);
            assert_eq!(branches[1].kind, TargetKind::AnyPermanent);
            assert_eq!(
                branches[1].permanent_types,
                vec![PermanentTypeFilter::Planeswalker]
            );
        }
        other => panic!("Thunderbolt mode 1: {other:?}"),
    }
    match &mode("thunderbolt", 1).effects[0] {
        SpellEffectKind::DamageTarget { amount, target } => {
            assert_eq!(*amount, Amount::Fixed(4));
            assert_eq!(target.kind, TargetKind::Creature);
            assert_eq!(target.required_keywords, vec![Keyword::Flying]);
        }
        other => panic!("Thunderbolt mode 2: {other:?}"),
    }
}

fn entry_trigger(id: &str, index: usize) -> &'static tricerules_cards::TriggeredAbilityDef {
    &face(id).triggered_abilities[index]
}

#[test]
fn q117_entry_lifegain_maps_each_printed_trigger() {
    let expected: &[(&str, usize, CastTriggerPlayer, bool)] = &[
        ("essence_warden", 0, CastTriggerPlayer::AnyPlayer, true),
        (
            "greenhouse_propagator",
            0,
            CastTriggerPlayer::Controller,
            true,
        ),
        ("kor_celebrant", 0, CastTriggerPlayer::Controller, false),
        (
            "prosperous_innkeeper",
            1,
            CastTriggerPlayer::Controller,
            true,
        ),
    ];
    for (id, index, expected_controller, excluded) in expected {
        let trigger = &entry_trigger(id, *index).trigger;
        match trigger {
            TriggerCondition::WheneverPermanentEntersBattlefield {
                controller, filter, ..
            } => {
                assert_eq!(controller, expected_controller, "{id}: controller scope");
                assert_eq!(
                    filter.permanent_type,
                    Some(PermanentTypeFilter::Creature),
                    "{id}: creature filter"
                );
                assert_eq!(filter.exclude_source, *excluded, "{id}: source scope");
            }
            other => panic!("{id}: unexpected trigger {other:?}"),
        }
    }
    assert_eq!(
        face("prosperous_innkeeper").triggered_abilities.len(),
        2,
        "the entry Treasure and the controlled-entry life trigger are separate"
    );
    let propagator = &face("greenhouse_propagator").activated_abilities[0];
    assert!(
        matches!(propagator.costs.as_slice(), [AbilityCost::Tap]),
        "the printed mana ability costs only {{T}}"
    );
    assert!(
        matches!(
            propagator.effect.as_slice(),
            [SpellEffectKind::ProduceMana { .. }]
        ),
        "the printed mana ability produces green mana"
    );
}

#[test]
fn q117_becomes_tapped_maps_the_shared_trigger_and_each_rider() {
    for id in ["vampire_envoy", "wakandan_tusker", "reckless_racer"] {
        let card = face(id);
        assert_eq!(
            card.triggered_abilities[0].trigger,
            TriggerCondition::WheneverSelfBecomesTapped,
            "{id}: shared becomes-tapped trigger"
        );
    }

    let envoy = face("vampire_envoy");
    assert_eq!(envoy.keywords, vec![Keyword::Flying]);
    assert!(matches!(
        envoy.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(1),
            ..
        }]
    ));

    let tusker = face("wakandan_tusker");
    assert!(tusker.keywords.is_empty());
    assert!(matches!(
        tusker.triggered_abilities[0].effect.as_slice(),
        [
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(1),
                ..
            },
            SpellEffectKind::Scry {
                count: Amount::Fixed(1)
            }
        ]
    ));

    let racer = face("reckless_racer");
    assert_eq!(racer.keywords, vec![Keyword::FirstStrike]);
    assert!(racer.triggered_abilities[0].program.is_some());
}
