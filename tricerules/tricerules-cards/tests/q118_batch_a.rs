#![allow(unused_imports)]
//! Registry conformance for the queue-v118 three-family batch:
//!
//! * `q118-01-convoke-payloads`: Conclave Phalanx, Covenant of Blood, Endless Obedience,
//!   Transcendent Message;
//! * `q118-02-two-mode-commands`: Auntie's Sentence, Consult the Necrosages, Defend the Campus,
//!   Fortify, Go Forth, Perfected Theory;
//! * `q118-03-flying-etb-riders`: Angel of Renewal, Cadaver Imp, Griffin Dreamfinder,
//!   Plundering Predator, Soul-Guide Gryff, Toucan-Puffin, Virtuous Variant, Windgrace Acolyte.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    Amount, CounterKind, EffectSubject, Keyword, ObjectFilter, SpellEffectKind, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{registry, CardFace, Layout, ManaCost};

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
        id: "conclave_phalanx",
        face_id: "conclave_phalanx",
        name: "Conclave Phalanx",
        cost: "{4}{W}",
        mana_value: 5,
        types: &["Creature", "Human", "Soldier"],
        power: Some(2),
        toughness: Some(4),
        fingerprint: "18ed5922086a7c00ea92775de2ba13107e4ee2f05673a203bbb25e7eba467412",
    },
    Identity {
        id: "covenant_of_blood",
        face_id: "covenant_of_blood",
        name: "Covenant of Blood",
        cost: "{6}{B}",
        mana_value: 7,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "74f56e1b7cbfb623b682a06c852dd4fe477b03be76ce0c5f71a0fb3ac4db066c",
    },
    Identity {
        id: "endless_obedience",
        face_id: "endless_obedience",
        name: "Endless Obedience",
        cost: "{4}{B}{B}",
        mana_value: 6,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "b74aa843ca8bce4923b31f909888057e37865d705eed4cdeb5e4120ed411882a",
    },
    Identity {
        id: "transcendent_message",
        face_id: "transcendent_message",
        name: "Transcendent Message",
        cost: "{X}{U}{U}{U}{U}",
        mana_value: 4,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "53f02b3709f1dd780004c47bacc6765f0dcf7ed9f90c78848ed186d0192f15f4",
    },
    Identity {
        id: "aunties_sentence",
        face_id: "aunties_sentence",
        name: "Auntie's Sentence",
        cost: "{1}{B}",
        mana_value: 2,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "15ab9de447936cb182d1f2ff3dc617b9adacac75ab347ae8df1367b05b1357a2",
    },
    Identity {
        id: "consult_the_necrosages",
        face_id: "consult_the_necrosages",
        name: "Consult the Necrosages",
        cost: "{1}{U}{B}",
        mana_value: 3,
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "74fb7553b0a8e85c1cf6b6bfd01a94e03d1b8473455f76cfc206d48ad85cc10d",
    },
    Identity {
        id: "defend_the_campus",
        face_id: "defend_the_campus",
        name: "Defend the Campus",
        cost: "{3}{W}",
        mana_value: 4,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "33a1f5f8a95efc1c32f0ac16b5300e3288d6ccf64e03c9464a60cac625934182",
    },
    Identity {
        id: "fortify",
        face_id: "fortify",
        name: "Fortify",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "3d90b73f82468410b82c5e3c869d6bd73714f71fdcf89dc6e5f11ef791951e40",
    },
    Identity {
        id: "go_forth",
        face_id: "go_forth",
        name: "Go Forth",
        cost: "{G}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "4fbe40d407a362ded6a8af9ca9ebbbb266bedc3ac029151a674a006f235a0a3c",
    },
    Identity {
        id: "perfected_theory",
        face_id: "perfected_theory",
        name: "Perfected Theory",
        cost: "{U}",
        mana_value: 1,
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "830e525380decd0d70404824f4533b40fe9391c4f0541c865d5ef7947d6231f5",
    },
    Identity {
        id: "angel_of_renewal",
        face_id: "angel_of_renewal",
        name: "Angel of Renewal",
        cost: "{5}{W}",
        mana_value: 6,
        types: &["Creature", "Angel", "Ally"],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "52646f8585de5942fe6dfde8ef93a8d958820e3b06529404ba420adc73572ec2",
    },
    Identity {
        id: "cadaver_imp",
        face_id: "cadaver_imp",
        name: "Cadaver Imp",
        cost: "{1}{B}{B}",
        mana_value: 3,
        types: &["Creature", "Imp"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "026f544a5dc4475a530ea5592da279b2b0e906cf60a6ad645983c9c99a3aec33",
    },
    Identity {
        id: "griffin_dreamfinder",
        face_id: "griffin_dreamfinder",
        name: "Griffin Dreamfinder",
        cost: "{3}{W}{W}",
        mana_value: 5,
        types: &["Creature", "Griffin"],
        power: Some(1),
        toughness: Some(4),
        fingerprint: "9d240b9115c1478b8859121dd5a70bdde4b253911bfea4b75f1a321db320f8b3",
    },
    Identity {
        id: "plundering_predator",
        face_id: "plundering_predator",
        name: "Plundering Predator",
        cost: "{4}{R}",
        mana_value: 5,
        types: &["Creature", "Dragon"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "4bad22fe8b7e2c02f2e5f453a99dac0d2dde759b9ac774ac1e2da4b3db40faaf",
    },
    Identity {
        id: "soul-guide_gryff",
        face_id: "soul_guide_gryff",
        name: "Soul-Guide Gryff",
        cost: "{4}{W}",
        mana_value: 5,
        types: &["Creature", "Hippogriff", "Spirit"],
        power: Some(3),
        toughness: Some(4),
        fingerprint: "66b3e98e6d73b4421626b79ec92f939c9f1d9101d173e855bf815c8b835f9341",
    },
    Identity {
        id: "toucan-puffin",
        face_id: "toucan_puffin",
        name: "Toucan-Puffin",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Bird"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "428d55412449c5a94933474495a677864ec0621c7639c9f867480cfe5ece336f",
    },
    Identity {
        id: "virtuous_variant",
        face_id: "virtuous_variant",
        name: "Virtuous Variant",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Spider", "Human", "Hero"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "22c94e7db77a6bf94731e7373d17fb3e65f4556da640f3d47acaa7c0aa2ddbc7",
    },
    Identity {
        id: "windgrace_acolyte",
        face_id: "windgrace_acolyte",
        name: "Windgrace Acolyte",
        cost: "{4}{B}",
        mana_value: 5,
        types: &["Creature", "Cat", "Warrior"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "805c188013a9cde78e9dca71626362b9830cded5e8fa2e7c199f7eeedc9faf35",
    },
];

#[test]
fn q118_batch_identities_and_mana_values_match_the_pinned_bulk() {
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
fn q118_batch_fingerprints_match_the_pinned_oracle_text() {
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
fn q118_convoke_cards_map_each_printed_payload() {
    for id in [
        "conclave_phalanx",
        "covenant_of_blood",
        "endless_obedience",
        "transcendent_message",
    ] {
        assert_eq!(
            face(id).keywords,
            vec![Keyword::Convoke],
            "{id}: the shared printed entry is Convoke"
        );
    }

    let phalanx = &face("conclave_phalanx").triggered_abilities[0];
    assert_eq!(phalanx.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(matches!(
        phalanx.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Count(_),
            ..
        }]
    ));

    let covenant = &face("covenant_of_blood").spell_effect;
    assert!(matches!(
        covenant.as_slice(),
        [
            SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(4),
                target
            },
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(4),
                ..
            }
        ] if target.kind == TargetKind::AnyTarget
    ));

    let obedience = &face("endless_obedience");
    assert!(matches!(
        obedience.spell_effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards { filter, .. }]
            if filter.owner == tricerules_cards::primitives::GraveyardOwner::AnyPlayer
                && filter.card.as_ref().is_some_and(|card| card.card_type
                    == Some(tricerules_cards::primitives::CardTypeFilter::Creature))
    ));
    let group = &obedience
        .targeting
        .as_ref()
        .expect("printed target group")
        .groups[0];
    assert_eq!((group.min, group.max), (1, 1));

    assert!(matches!(
        face("transcendent_message").spell_effect.as_slice(),
        [SpellEffectKind::Draw { count, .. }] if *count == Amount::X
    ));
}

#[test]
fn q118_modal_commands_map_two_one_line_modes() {
    let expected: &[(&str, [&str; 2], [bool; 2])] = &[
        (
            "aunties_sentence",
            ["ChooseHandCards", "PumpTarget"],
            [false, true],
        ),
        (
            "consult_the_necrosages",
            ["TargetPlayerDraws", "ChooseHandCards"],
            [true, true],
        ),
        ("defend_the_campus", ["PumpAll", "Destroy"], [false, true]),
        ("fortify", ["PumpAll", "PumpAll"], [false, false]),
        ("go_forth", ["SearchLibrary", "PumpTarget"], [false, true]),
        (
            "perfected_theory",
            ["SetBasePowerToughness", "SetBasePowerToughness"],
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
                SpellEffectKind::ChooseHandCards { .. } => "ChooseHandCards",
                SpellEffectKind::PumpTarget { .. } => "PumpTarget",
                SpellEffectKind::TargetPlayerDraws { .. } => "TargetPlayerDraws",
                SpellEffectKind::PumpAll { .. } => "PumpAll",
                SpellEffectKind::Destroy { .. } => "Destroy",
                SpellEffectKind::SearchLibrary { .. } => "SearchLibrary",
                SpellEffectKind::SetBasePowerToughness { .. } => "SetBasePowerToughness",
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
fn q118_modal_commands_pin_printed_payload_parameters() {
    let mode = |id: &str, index: usize| {
        &face(id)
            .modal_spell
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: modal"))
            .modes[index]
    };

    match &mode("aunties_sentence", 0).effects[0] {
        SpellEffectKind::ChooseHandCards {
            count,
            target,
            chooser,
            card_filter,
            visibility,
            ..
        } => {
            assert_eq!(*count, 1);
            assert_eq!(target.kind, TargetKind::OpponentPlayer);
            assert_eq!(
                *chooser,
                tricerules_cards::primitives::HandCardChooser::Controller
            );
            assert_eq!(
                *card_filter,
                Some(tricerules_cards::primitives::CardTypeFilter::NonlandPermanent)
            );
            assert_eq!(
                *visibility,
                tricerules_cards::primitives::HandChoiceVisibility::PublicReveal
            );
        }
        other => panic!("Auntie's Sentence mode 1: {other:?}"),
    }
    match &mode("aunties_sentence", 1).effects[0] {
        SpellEffectKind::PumpTarget {
            power, toughness, ..
        } => assert_eq!((*power, *toughness), (-2, -2)),
        other => panic!("Auntie's Sentence mode 2: {other:?}"),
    }

    match &mode("consult_the_necrosages", 0).effects[0] {
        SpellEffectKind::TargetPlayerDraws { count, target } => {
            assert_eq!(*count, Amount::Fixed(2));
            assert_eq!(target.kind, TargetKind::AnyPlayer);
        }
        other => panic!("Consult the Necrosages mode 1: {other:?}"),
    }
    match &mode("consult_the_necrosages", 1).effects[0] {
        SpellEffectKind::ChooseHandCards { count, target, .. } => {
            assert_eq!(*count, 2);
            assert_eq!(target.kind, TargetKind::AnyPlayer);
        }
        other => panic!("Consult the Necrosages mode 2: {other:?}"),
    }

    match &mode("defend_the_campus", 0).effects[0] {
        SpellEffectKind::PumpAll {
            power, toughness, ..
        } => assert_eq!((*power, *toughness), (1, 1)),
        other => panic!("Defend the Campus mode 1: {other:?}"),
    }
    match &mode("defend_the_campus", 1).effects[0] {
        SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        } => {
            assert_eq!(filter.kind, TargetKind::Creature);
            assert_eq!(
                filter.power,
                Some(tricerules_cards::primitives::PowerComparison::AtLeast(4))
            );
        }
        other => panic!("Defend the Campus mode 2: {other:?}"),
    }

    match &mode("fortify", 0).effects[0] {
        SpellEffectKind::PumpAll {
            power, toughness, ..
        } => assert_eq!((*power, *toughness), (2, 0)),
        other => panic!("Fortify mode 1: {other:?}"),
    }
    match &mode("fortify", 1).effects[0] {
        SpellEffectKind::PumpAll {
            power, toughness, ..
        } => assert_eq!((*power, *toughness), (0, 2)),
        other => panic!("Fortify mode 2: {other:?}"),
    }

    match &mode("go_forth", 0).effects[0] {
        SpellEffectKind::SearchLibrary { filter, reveal, .. } => {
            assert_eq!(
                filter.as_ref().and_then(|filter| filter.card_type),
                Some(tricerules_cards::primitives::CardTypeFilter::BasicLand)
            );
            assert!(*reveal);
        }
        other => panic!("Go Forth mode 1: {other:?}"),
    }
    match &mode("go_forth", 1).effects[0] {
        SpellEffectKind::PumpTarget {
            power,
            toughness,
            subject: EffectSubject::Chosen(filter),
            ..
        } => {
            assert_eq!((*power, *toughness), (2, 2));
            assert_eq!(filter.kind, TargetKind::Creature);
        }
        other => panic!("Go Forth mode 2: {other:?}"),
    }

    for (index, (power, toughness)) in [(1, 1), (4, 5)].into_iter().enumerate() {
        match &mode("perfected_theory", index).effects[0] {
            SpellEffectKind::SetBasePowerToughness {
                target,
                power: set_power,
                toughness: set_toughness,
                ..
            } => {
                assert_eq!(target.kind, TargetKind::Creature);
                assert_eq!(
                    *set_power,
                    tricerules_cards::primitives::BasePowerToughnessValue::Fixed(power as i64)
                );
                assert_eq!(
                    *set_toughness,
                    tricerules_cards::primitives::BasePowerToughnessValue::Fixed(toughness as i64)
                );
            }
            other => panic!("Perfected Theory mode {}: {other:?}", index + 1),
        }
    }
}

#[test]
fn q118_flying_cards_map_the_shared_entry_and_each_rider() {
    let ids = [
        "angel_of_renewal",
        "cadaver_imp",
        "griffin_dreamfinder",
        "plundering_predator",
        "soul-guide_gryff",
        "toucan-puffin",
        "virtuous_variant",
        "windgrace_acolyte",
    ];
    for id in ids {
        let card = face(id);
        assert_eq!(card.keywords, vec![Keyword::Flying], "{id}: printed Flying");
        assert_eq!(card.triggered_abilities.len(), 1, "{id}: one entry trigger");
        assert_eq!(
            card.triggered_abilities[0].trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}: entry trigger"
        );
    }

    assert!(
        face("cadaver_imp").triggered_abilities[0].may,
        "the printed \"you may\" return is optional"
    );
    assert!(
        face("plundering_predator").triggered_abilities[0]
            .program
            .is_some(),
        "the printed discard-then-draw is an ordered program"
    );
    let gryff = &face("soul-guide_gryff").triggered_abilities[0];
    let group = &gryff
        .targeting
        .as_ref()
        .expect("up to one target group")
        .groups[0];
    assert_eq!((group.min, group.max), (0, 1));
    assert!(matches!(
        gryff.effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards { destination, .. }]
            if *destination == tricerules_cards::primitives::GraveyardDestination::Exile
    ));
    assert!(matches!(
        face("windgrace_acolyte").triggered_abilities[0]
            .effect
            .as_slice(),
        [
            SpellEffectKind::Mill {
                count: Amount::Fixed(3),
                ..
            },
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(3),
                ..
            }
        ]
    ));
    assert!(matches!(
        face("angel_of_renewal").triggered_abilities[0]
            .effect
            .as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Count(_),
            ..
        }]
    ));
    assert!(matches!(
        face("toucan-puffin").triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 0,
            subject: EffectSubject::Chosen(filter),
            ..
        }] if filter.kind == TargetKind::Creature
    ));
    assert!(matches!(
        face("virtuous_variant").triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Chosen(filter),
            ..
        }] if filter.kind == TargetKind::Creature
    ));
}
