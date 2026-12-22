#![allow(unused_imports)]
//! Registry conformance for the queue-v185 three-family batch:
//!
//! * `q185-01-mass-sweeps`: Blazing Volley, Creeping Corrosion, Damnation, Final Judgment,
//!   Guan Yu's 1,000-Li March, Morningtide, Ritual of Soot.
//! * `q185-02-etb-modal-creatures`: Aven Surveyor, Federation Probe, Inquisitor Exarch,
//!   Pollenbright Druid, Trusty Retriever.
//! * `q185-03-modal-one-or-both`: Applied Biomancy, Fortuitous Find, Remember the Fallen,
//!   Soul Manipulation, Vandalize.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, CounterKind, EffectSubject, GraveyardDestination, GraveyardOwner,
    Keyword, LibraryPartitionKind, MassPlayerSet, PermanentTypeFilter, PlayerRecipient,
    RelativePlayerSet, SpellEffectKind, TargetController, TargetKind, TriggerCondition,
    ZoneCardFilter,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost, ModalDef,
    ModeDef,
};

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

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

struct NormalIdentity {
    id: &'static str,
    face_id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    colors: &'static [Color],
    color_identity: &'static [Color],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "blazing_volley",
        face_id: "blazing_volley",
        name: "Blazing Volley",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "7e2ebbc7c98f9068f7e83930edd18bcfe78ee64a184eae28267e583afc1b8ccb",
    },
    NormalIdentity {
        id: "creeping_corrosion",
        face_id: "creeping_corrosion",
        name: "Creeping Corrosion",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "e70d214c0a5a6f3499fcf9517de6a82649e18bd8df37d5af07bebb0587d6cbc3",
    },
    NormalIdentity {
        id: "damnation",
        face_id: "damnation",
        name: "Damnation",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "35902648b91a3be15e81176ad891c95767946d2b7268082001fc5c8d9eb50372",
    },
    NormalIdentity {
        id: "final_judgment",
        face_id: "final_judgment",
        name: "Final Judgment",
        cost: "{4}{W}{W}",
        mana_value: 6,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "03d5dd6843b8bf63f55c59377f7a3ed10931e34f278f48aaa743021e0eac52f6",
    },
    NormalIdentity {
        id: "guan_yus_1,000-li_march",
        face_id: "guan_yus_1_000_li_march",
        name: "Guan Yu's 1,000-Li March",
        cost: "{4}{W}{W}",
        mana_value: 6,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "0a12d7bf1dae48f8662b1de9e8f564bd98107b736d7ed72686ecc7faea145f77",
    },
    NormalIdentity {
        id: "morningtide",
        face_id: "morningtide",
        name: "Morningtide",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "cc6d0a2fcc11bb7f8b7adb622481ce11361b1b7834b5c187bf9a428b346f9d13",
    },
    NormalIdentity {
        id: "ritual_of_soot",
        face_id: "ritual_of_soot",
        name: "Ritual of Soot",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "c0ec032eee58720c841d310d69a9b400a5fa8a80eae7901a565034c0d489e4ef",
    },
    NormalIdentity {
        id: "aven_surveyor",
        face_id: "aven_surveyor",
        name: "Aven Surveyor",
        cost: "{3}{U}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Creature", "Bird", "Scout"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "d30aeca9b4f34efcd38f3c93d44ee01449e7c86bd25e663ab88563f35a92131e",
    },
    NormalIdentity {
        id: "federation_probe",
        face_id: "federation_probe",
        name: "Federation Probe",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Artifact", "Creature", "Construct"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "7abaeefbc5c626207fd46d6c07d214c26058105716da67b17a3060e0eb943c0c",
    },
    NormalIdentity {
        id: "inquisitor_exarch",
        face_id: "inquisitor_exarch",
        name: "Inquisitor Exarch",
        cost: "{W}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Phyrexian", "Cleric"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "9ef88076708fb0fcb8ba4fe07c1e1c63b9c73fb0eabd1da9130aa444e5bb5100",
    },
    NormalIdentity {
        id: "pollenbright_druid",
        face_id: "pollenbright_druid",
        name: "Pollenbright Druid",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Creature", "Elf", "Druid"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "577ebd411527d52c02738b7b215b5eb9bb69a75c984431096daf456d30ff77dd",
    },
    NormalIdentity {
        id: "trusty_retriever",
        face_id: "trusty_retriever",
        name: "Trusty Retriever",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Dog"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "6bccc88ec14759b6bc8400219236384d5cf076256d21a1ae4c33dc5addd0e2c1",
    },
    NormalIdentity {
        id: "applied_biomancy",
        face_id: "applied_biomancy",
        name: "Applied Biomancy",
        cost: "{G}{U}",
        mana_value: 2,
        colors: &[Color::Green, Color::Blue],
        color_identity: &[Color::Blue, Color::Green],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "1daa197ba12336ed41b738949c1d0203a92dbe2bec81f7afb55646946e357181",
    },
    NormalIdentity {
        id: "fortuitous_find",
        face_id: "fortuitous_find",
        name: "Fortuitous Find",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "e37fd282c346835a8f930ee0894e941eedae5cbfb9ddca17b9ea9b87f0b33d4c",
    },
    NormalIdentity {
        id: "remember_the_fallen",
        face_id: "remember_the_fallen",
        name: "Remember the Fallen",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "540bfa8d5641cfff61681f376117a23b896abe176c2dfe0f3188c652cbba3073",
    },
    NormalIdentity {
        id: "soul_manipulation",
        face_id: "soul_manipulation",
        name: "Soul Manipulation",
        cost: "{1}{U}{B}",
        mana_value: 3,
        colors: &[Color::Blue, Color::Black],
        color_identity: &[Color::Blue, Color::Black],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "e676b2694ed518cde1d2e6bfd1c522748bda539074fd8e0673291f2d7ecb1a81",
    },
    NormalIdentity {
        id: "vandalize",
        face_id: "vandalize",
        name: "Vandalize",
        cost: "{4}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "0e015cf180d7af86f74fa080c7e0b0a2a76808de917b39c92d365e1c1328accd",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(f.mana_cost, cost(case.cost), "{}: printed cost", case.id);
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert!(f.supertypes.is_empty(), "{}: no supertypes", case.id);
    assert_eq!(f.types, case.types, "{}: types", case.id);
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: keywords", case.id);
    assert!(
        f.activated_abilities.is_empty(),
        "{}: no activated abilities",
        case.id
    );
    assert!(
        f.static_abilities.is_empty(),
        "{}: no static abilities",
        case.id
    );
    assert!(
        f.characteristic_defining_abilities.is_empty(),
        "{}: no CDA",
        case.id
    );
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: name resolution",
        case.id
    );
}

#[test]
fn q185_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q185_mass_sweeps_match_printed_shapes() {
    let shapes = [
        ("blazing_volley", "volley"),
        ("creeping_corrosion", "corrosion"),
        ("damnation", "damnation"),
        ("final_judgment", "exile"),
        ("guan_yus_1,000-li_march", "tapped"),
        ("morningtide", "graveyards"),
        ("ritual_of_soot", "soot"),
    ];
    for (id, shape) in shapes {
        let f = face(id);
        assert!(f.triggered_abilities.is_empty(), "{id}: no trigger");
        assert!(f.modal_spell.is_none(), "{id}: no modal spell");
        let [effect] = f.spell_effect.as_slice() else {
            panic!("{id}: one spell effect");
        };
        match shape {
            "volley" => {
                assert!(
                    matches!(
                        effect,
                        SpellEffectKind::DamageAll {
                            amount: Amount::Fixed(1),
                            players: MassPlayerSet::Opponents,
                            kind, and_players: None } if kind.kind == TargetKind::Creature
                            && kind.permanent_types.is_empty()
                    ),
                    "{id}: 1 damage to each opponent-controlled creature"
                );
            }
            "corrosion" => {
                assert!(
                    matches!(
                        effect,
                        SpellEffectKind::DestroyAll { kind, prevent_regeneration: false }
                            if kind.kind == TargetKind::AnyPermanent
                                && kind.permanent_types == [PermanentTypeFilter::Artifact]
                    ),
                    "{id}: destroy all artifacts"
                );
            }
            "damnation" => {
                assert!(
                    matches!(
                        effect,
                        SpellEffectKind::DestroyAll { kind, prevent_regeneration: true }
                            if kind.kind == TargetKind::Creature
                    ),
                    "{id}: destroy all creatures without regeneration"
                );
            }
            "exile" => {
                assert!(
                    matches!(
                        effect,
                        SpellEffectKind::ExileAll {
                            kind,
                            max_mana_value_limit: None,
                            until_source_leaves: false,
                        } if kind.kind == TargetKind::Creature
                    ),
                    "{id}: exile all creatures"
                );
            }
            "tapped" => {
                assert!(
                    matches!(
                        effect,
                        SpellEffectKind::DestroyAll { kind, prevent_regeneration: false }
                            if kind.kind == TargetKind::Creature
                                && kind.tapped == Some(true)
                    ),
                    "{id}: destroy all tapped creatures"
                );
            }
            "graveyards" => {
                assert!(
                    matches!(
                        effect,
                        SpellEffectKind::ExileGraveyards {
                            players: RelativePlayerSet::All,
                            filter: None,
                            ..
                        }
                    ),
                    "{id}: exile all graveyards"
                );
            }
            "soot" => {
                assert!(
                    matches!(
                        effect,
                        SpellEffectKind::DestroyAll { kind, prevent_regeneration: false }
                            if kind.kind == TargetKind::Creature
                                && kind.max_mana_value == Some(3)
                    ),
                    "{id}: destroy all creatures with mana value 3 or less"
                );
            }
            _ => unreachable!(),
        }
    }
}

fn assert_mode_targeting_one(mode: &ModeDef, id: &str) {
    let targeting = mode
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{id}: mode owns one targeting definition"));
    let [group] = targeting.groups.as_slice() else {
        panic!("{id}: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1), "{id}: exactly one target");
    assert_eq!(group.effect_indices, [0], "{id}: binds effect 0");
}

fn assert_trigger_modal_two(
    id: &str,
    ability_lines: Vec<u16>,
    mode_lines: (u16, u16),
) -> (ModalDef, ModeDef, ModeDef) {
    let f = face(id);
    assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
    assert!(f.modal_spell.is_none(), "{id}: no modal spell");
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("{id}: one triggered ability");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01", "{id}");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(ability_lines),
        "{id}: trigger presentation"
    );
    assert_eq!(
        ability.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{id}"
    );
    assert!(!ability.may, "{id}");
    assert!(
        ability.effect.is_empty(),
        "{id}: modal replaces flat effects"
    );
    assert!(ability.targeting.is_none(), "{id}: modes own targets");
    let modal = ability.modal.as_ref().expect("printed choose one");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 1), "{id}");
    assert_eq!(modal.modes.len(), 2, "{id}: two printed bullets");
    assert_eq!(
        modal.modes[0].presentation,
        AbilityPresentation::OracleLines(vec![mode_lines.0]),
        "{id}: mode 0 line"
    );
    assert_eq!(
        modal.modes[1].presentation,
        AbilityPresentation::OracleLines(vec![mode_lines.1]),
        "{id}: mode 1 line"
    );
    for mode in &modal.modes {
        assert_eq!(mode.effects.len(), 1, "{id}: one printed effect per mode");
        assert!(mode.program.is_none(), "{id}: legacy mode body");
    }
    let mut modes = modal.modes.clone().into_iter();
    let first = modes.next().expect("mode 0");
    let second = modes.next().expect("mode 1");
    (modal.clone(), first, second)
}

#[test]
fn q185_etb_modal_creatures_match_printed_shapes() {
    let (_, aven_counter, aven_bounce) =
        assert_trigger_modal_two("aven_surveyor", vec![2, 3, 4], (3, 4));
    assert!(
        matches!(
            aven_counter.effects.as_slice(),
            [SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: EffectSubject::Source,
            }]
        ),
        "aven_surveyor: self +1/+1 counter"
    );
    assert!(
        aven_counter.targeting.is_none(),
        "aven_surveyor: untargeted counter"
    );
    assert!(
        matches!(
            aven_bounce.effects.as_slice(),
            [SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::Creature
        ),
        "aven_surveyor: return target creature"
    );
    assert_mode_targeting_one(&aven_bounce, "aven_surveyor");

    let (_, probe_pump, probe_surveil) =
        assert_trigger_modal_two("federation_probe", vec![2, 3, 4], (3, 4));
    assert!(
        matches!(
            probe_pump.effects.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 1,
                scale: None,
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::Creature
        ),
        "federation_probe: target creature +1/+1"
    );
    assert_mode_targeting_one(&probe_pump, "federation_probe");
    assert!(
        matches!(
            probe_surveil.effects.as_slice(),
            [SpellEffectKind::LibraryPartition {
                count: 1,
                top_min: 0,
                top_max: None,
                kind: LibraryPartitionKind::Surveil,
            }]
        ),
        "federation_probe: surveil 1"
    );
    assert!(
        probe_surveil.targeting.is_none(),
        "federation_probe: no target"
    );

    let (_, exarch_gain, exarch_drain) =
        assert_trigger_modal_two("inquisitor_exarch", vec![1, 2, 3], (2, 3));
    assert!(
        matches!(
            exarch_gain.effects.as_slice(),
            [SpellEffectKind::GainLife {
                amount: Amount::Fixed(2),
                who: PlayerRecipient::Controller,
            }]
        ),
        "inquisitor_exarch: gain 2 life"
    );
    assert!(
        exarch_gain.targeting.is_none(),
        "inquisitor_exarch: untargeted gain"
    );
    assert!(
        matches!(
            exarch_drain.effects.as_slice(),
            [SpellEffectKind::TargetPlayerLosesLife { amount: 2, target }]
                if target.kind == TargetKind::OpponentPlayer
        ),
        "inquisitor_exarch: target opponent loses 2"
    );
    assert_mode_targeting_one(&exarch_drain, "inquisitor_exarch");

    let (_, druid_counter, druid_proliferate) =
        assert_trigger_modal_two("pollenbright_druid", vec![1, 2, 3], (2, 3));
    assert!(
        matches!(
            druid_counter.effects.as_slice(),
            [SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::Creature
        ),
        "pollenbright_druid: target creature +1/+1 counter"
    );
    assert_mode_targeting_one(&druid_counter, "pollenbright_druid");
    assert!(
        matches!(
            druid_proliferate.effects.as_slice(),
            [SpellEffectKind::Proliferate]
        ),
        "pollenbright_druid: proliferate"
    );
    assert!(
        druid_proliferate.targeting.is_none(),
        "pollenbright_druid: untargeted"
    );

    let (_, retriever_counter, retriever_return) =
        assert_trigger_modal_two("trusty_retriever", vec![1, 2, 3], (2, 3));
    assert!(
        matches!(
            retriever_counter.effects.as_slice(),
            [SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: EffectSubject::Source,
            }]
        ),
        "trusty_retriever: self +1/+1 counter"
    );
    assert!(
        retriever_counter.targeting.is_none(),
        "trusty_retriever: untargeted"
    );
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination: GraveyardDestination::Hand,
        ..
    }] = retriever_return.effects.as_slice()
    else {
        panic!("trusty_retriever: return artifact/enchantment card from graveyard");
    };
    assert_eq!(filter.owner, GraveyardOwner::Controller);
    let card_filter = filter.card.as_ref().expect("printed card filter");
    let branches = card_filter
        .any_of
        .as_ref()
        .expect("artifact or enchantment");
    assert_eq!(
        branches.len(),
        2,
        "trusty_retriever: two card-type branches"
    );
    assert!(branches
        .iter()
        .any(|b| b.card_type == Some(CardTypeFilter::Artifact)));
    assert!(branches
        .iter()
        .any(|b| b.card_type == Some(CardTypeFilter::Enchantment)));
    assert_mode_targeting_one(&retriever_return, "trusty_retriever");
}

fn assert_modal_spell_two(id: &str) -> (ModalDef, ModeDef, ModeDef) {
    let f = face(id);
    assert!(f.spell_effect.is_empty(), "{id}: no flat spell effect");
    assert!(f.triggered_abilities.is_empty(), "{id}: no trigger");
    let modal = f.modal_spell.as_ref().expect("printed choose one or both");
    assert_eq!(
        (modal.min_modes, modal.max_modes),
        (1, 2),
        "{id}: choose one or both"
    );
    assert_eq!(modal.modes.len(), 2, "{id}: two printed bullets");
    assert_eq!(
        modal.modes[0].presentation,
        AbilityPresentation::OracleLines(vec![2]),
        "{id}: mode 0 line"
    );
    assert_eq!(
        modal.modes[1].presentation,
        AbilityPresentation::OracleLines(vec![3]),
        "{id}: mode 1 line"
    );
    for mode in &modal.modes {
        assert_eq!(mode.effects.len(), 1, "{id}: one printed effect per mode");
        assert!(mode.program.is_none(), "{id}: legacy mode body");
        assert_mode_targeting_one(mode, id);
    }
    let mut modes = modal.modes.clone().into_iter();
    let first = modes.next().expect("mode 0");
    let second = modes.next().expect("mode 1");
    (modal.clone(), first, second)
}

#[test]
fn q185_modal_one_or_both_spells_match_printed_shapes() {
    let (_, biomancy_pump, biomancy_bounce) = assert_modal_spell_two("applied_biomancy");
    assert!(
        matches!(
            biomancy_pump.effects.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 1,
                scale: None,
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::Creature
        ),
        "applied_biomancy: target creature +1/+1"
    );
    assert!(
        matches!(
            biomancy_bounce.effects.as_slice(),
            [SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Chosen(filter),
            }] if filter.kind == TargetKind::Creature
        ),
        "applied_biomancy: return target creature"
    );

    for (id, first_type, second_type) in [
        (
            "fortuitous_find",
            CardTypeFilter::Artifact,
            CardTypeFilter::Creature,
        ),
        (
            "remember_the_fallen",
            CardTypeFilter::Creature,
            CardTypeFilter::Artifact,
        ),
    ] {
        let (_, first, second) = assert_modal_spell_two(id);
        for (mode, expected) in [(&first, first_type), (&second, second_type)] {
            let [SpellEffectKind::MoveGraveyardCards {
                filter,
                destination: GraveyardDestination::Hand,
                ..
            }] = mode.effects.as_slice()
            else {
                panic!("{id}: return printed graveyard card to hand");
            };
            assert_eq!(filter.owner, GraveyardOwner::Controller, "{id}");
            let card_filter: &ZoneCardFilter =
                filter.card.as_ref().expect("{id}: printed card filter");
            assert_eq!(card_filter.card_type, Some(expected), "{id}");
        }
    }

    let (_, soul_counter, soul_return) = assert_modal_spell_two("soul_manipulation");
    assert!(
        matches!(
            soul_counter.effects.as_slice(),
            [SpellEffectKind::CounterTargetSpell {
                spell_filter,
                unless_controller_pays: None,
                unless_controller_pays_by_cast_cost: None, destination: tricerules_cards::primitives::SpellCardDestination::Graveyard }] if spell_filter.card_type == Some(CardTypeFilter::Creature)
                && spell_filter.any_of.is_none()
        ),
        "soul_manipulation: counter target creature spell"
    );
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination: GraveyardDestination::Hand,
        ..
    }] = soul_return.effects.as_slice()
    else {
        panic!("soul_manipulation: return target creature card from your graveyard");
    };
    assert_eq!(filter.owner, GraveyardOwner::Controller);
    assert_eq!(
        filter.card.as_ref().and_then(|card| card.card_type),
        Some(CardTypeFilter::Creature)
    );

    let (_, vandalize_artifact, vandalize_land) = assert_modal_spell_two("vandalize");
    for (mode, expected_type) in [
        (&vandalize_artifact, PermanentTypeFilter::Artifact),
        (&vandalize_land, PermanentTypeFilter::Land),
    ] {
        assert!(
            matches!(
                mode.effects.as_slice(),
                [SpellEffectKind::Destroy {
                    subject: EffectSubject::Chosen(filter),
                }] if filter.kind == TargetKind::AnyPermanent
                    && filter.permanent_types == [expected_type]
            ),
            "vandalize: destroy target artifact/land"
        );
    }
}

#[test]
fn q185_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
