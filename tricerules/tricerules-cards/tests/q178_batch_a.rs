//! Registry conformance for the queue-v178 cohorts.
//!
//! * `q178-01-destroy-prevent-regeneration`: Befoul, Dark Banishing, Fissure, Purge, Putrefy,
//!   Terror.
//! * `q178-02-dies-token-creatures`: Tukatongue Thallid, Deathbloom Thallid, Doomed Traveler,
//!   Doomed Dissenter, Discordant Piper, Garrison Cat, Hunted Witness.
//! * `q178-03-etb-minus-counters`: Cultbrand Cinder, Pith Driller, Skinrender.
//!
//! Expected values are printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
#![allow(unused_imports)]
use tricerules_cards::primitives::{
    Amount, Color, CounterKind, EffectSubject, ObjectFilter, PermanentTypeFilter, PlayerRecipient,
    SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

fn fingerprint_rows(id: &str) -> Vec<Vec<&'static str>> {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    fingerprints
        .lines()
        .filter(|line| !line.starts_with('#') && line.split('\t').next() == Some(id))
        .map(|line| line.split('\t').collect())
        .collect()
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
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    triggers: usize,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "befoul",
        face_id: "befoul",
        name: "Befoul",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        triggers: 0,
        fingerprint: "e626aecea5db93ec2b0e867c7f00a5a24e3568435685fd2dd6e0516ef0797180",
    },
    NormalIdentity {
        id: "dark_banishing",
        face_id: "dark_banishing",
        name: "Dark Banishing",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        types: &["Instant"],
        power: None,
        toughness: None,
        triggers: 0,
        fingerprint: "80172255f25eef58f0d7bc04c5322679084a674fea5786f8055e3e8e3e30d9b6",
    },
    NormalIdentity {
        id: "fissure",
        face_id: "fissure",
        name: "Fissure",
        cost: "{3}{R}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        types: &["Instant"],
        power: None,
        toughness: None,
        triggers: 0,
        fingerprint: "e96b931d3a660a60840b691823a647603bb8e9c3c8e41aaf7c3dc3ee75d829a0",
    },
    NormalIdentity {
        id: "purge",
        face_id: "purge",
        name: "Purge",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        types: &["Instant"],
        power: None,
        toughness: None,
        triggers: 0,
        fingerprint: "a4be9368944d7883ddf44dcaee36329c78c0cf0daa4ce40d8dd6da2324cc5131",
    },
    NormalIdentity {
        id: "putrefy",
        face_id: "putrefy",
        name: "Putrefy",
        cost: "{1}{B}{G}",
        mana_value: 3,
        colors: &[Color::Black, Color::Green],
        types: &["Instant"],
        power: None,
        toughness: None,
        triggers: 0,
        fingerprint: "ef9194337b0108d3b0a0f091dd76dba2018362b49c8428697bb86a7456c18139",
    },
    NormalIdentity {
        id: "terror",
        face_id: "terror",
        name: "Terror",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        types: &["Instant"],
        power: None,
        toughness: None,
        triggers: 0,
        fingerprint: "b7ddb79a77d1963aa7a140d92b0076133c7a0d7f56988e8f3ef1249f430a7a40",
    },
    NormalIdentity {
        id: "tukatongue_thallid",
        face_id: "tukatongue_thallid",
        name: "Tukatongue Thallid",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        types: &["Creature", "Fungus"],
        power: Some(1),
        toughness: Some(1),
        triggers: 1,
        fingerprint: "32941389d524a953d300fb08b01016509c2de9a5789d9b0311be38b37474ab6b",
    },
    NormalIdentity {
        id: "deathbloom_thallid",
        face_id: "deathbloom_thallid",
        name: "Deathbloom Thallid",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        types: &["Creature", "Fungus"],
        power: Some(3),
        toughness: Some(2),
        triggers: 1,
        fingerprint: "32941389d524a953d300fb08b01016509c2de9a5789d9b0311be38b37474ab6b",
    },
    NormalIdentity {
        id: "doomed_traveler",
        face_id: "doomed_traveler",
        name: "Doomed Traveler",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        types: &["Creature", "Human", "Soldier"],
        power: Some(1),
        toughness: Some(1),
        triggers: 1,
        fingerprint: "2804ac2118e2ce1a86f6d7f563993937eb64c7fff9fcf64da30ac2e4bac1d86a",
    },
    NormalIdentity {
        id: "doomed_dissenter",
        face_id: "doomed_dissenter",
        name: "Doomed Dissenter",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        types: &["Creature", "Human"],
        power: Some(1),
        toughness: Some(1),
        triggers: 1,
        fingerprint: "00de6aebd80e7cbb14e5c390fe9ec8bdd82aae42436a64153d2371874fdf8eeb",
    },
    NormalIdentity {
        id: "discordant_piper",
        face_id: "discordant_piper",
        name: "Discordant Piper",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        types: &["Creature", "Zombie", "Satyr"],
        power: Some(2),
        toughness: Some(1),
        triggers: 1,
        fingerprint: "26651c7c7df6e8a397afc1448fcc8b6581790a64dcd1d273fcdee724f72c5ec4",
    },
    NormalIdentity {
        id: "garrison_cat",
        face_id: "garrison_cat",
        name: "Garrison Cat",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        types: &["Creature", "Cat"],
        power: Some(1),
        toughness: Some(1),
        triggers: 1,
        fingerprint: "802918f22c53b0462e34e3c2f289d005ebaad165cd0cd9fc8b5f989a2eb2a249",
    },
    NormalIdentity {
        id: "hunted_witness",
        face_id: "hunted_witness",
        name: "Hunted Witness",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        types: &["Creature", "Human"],
        power: Some(1),
        toughness: Some(1),
        triggers: 1,
        fingerprint: "d2b7064141efd35caa801d383743c76a78973f14787ff6613e93887bce0fa3f1",
    },
    NormalIdentity {
        id: "cultbrand_cinder",
        face_id: "cultbrand_cinder",
        name: "Cultbrand Cinder",
        cost: "{4}{B/R}",
        mana_value: 5,
        colors: &[Color::Black, Color::Red],
        types: &["Creature", "Elemental", "Shaman"],
        power: Some(3),
        toughness: Some(3),
        triggers: 1,
        fingerprint: "6677581675fe99c88e7d00ae5457ce933b54f831c2e1f87192994dfe35e49fa0",
    },
    NormalIdentity {
        id: "pith_driller",
        face_id: "pith_driller",
        name: "Pith Driller",
        cost: "{4}{B/P}",
        mana_value: 5,
        colors: &[Color::Black],
        types: &["Artifact", "Creature", "Phyrexian", "Horror"],
        power: Some(2),
        toughness: Some(4),
        triggers: 1,
        fingerprint: "e224e85ed60e29d7db777e548884c9a43cdee36d5501684ba0e4804369ffbed0",
    },
    NormalIdentity {
        id: "skinrender",
        face_id: "skinrender",
        name: "Skinrender",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        types: &["Creature", "Phyrexian", "Zombie"],
        power: Some(3),
        toughness: Some(3),
        triggers: 1,
        fingerprint: "e510a3d31c10a4d266f5e02b96a8dc1b4caa8d01a0b8368431cb78f14b7fa638",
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
    assert_eq!(
        f.mana_cost,
        cost(case.cost),
        "{}: printed mana cost",
        case.id
    );
    assert_eq!(
        f.mana_cost.mana_value(),
        case.mana_value,
        "{}: printed mana value",
        case.id
    );
    assert_eq!(f.colors(), case.colors, "{}: printed colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.colors,
        "{}: color identity",
        case.id
    );
    assert!(f.supertypes.is_empty(), "{}: supertypes", case.id);
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: printed types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: printed power", case.id);
    assert_eq!(
        f.toughness, case.toughness,
        "{}: printed toughness",
        case.id
    );
    assert!(f.keywords.is_empty(), "{}: no keywords", case.id);
    assert!(
        f.activated_abilities.is_empty(),
        "{}: no activated abilities",
        case.id
    );
    assert_eq!(
        f.triggered_abilities.len(),
        case.triggers,
        "{}: triggered ability count",
        case.id
    );
    assert!(
        f.static_abilities.is_empty(),
        "{}: no static abilities",
        case.id
    );
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert!(f.modal_spell.is_none(), "{}: no modal spell", case.id);
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: registry resolves printed name",
        case.id
    );
}

fn branch(kind: TargetKind, permanent_types: &[PermanentTypeFilter]) -> ObjectFilter {
    ObjectFilter {
        kind,
        permanent_types: permanent_types.to_vec(),
        ..ObjectFilter::default()
    }
}

fn creature() -> ObjectFilter {
    ObjectFilter {
        kind: TargetKind::Creature,
        ..ObjectFilter::default()
    }
}

fn expected_filter(id: &str) -> ObjectFilter {
    match id {
        "befoul" => ObjectFilter {
            any_of: Some(vec![
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Land]),
                ObjectFilter {
                    kind: TargetKind::Creature,
                    not_color: Some(Color::Black),
                    ..ObjectFilter::default()
                },
            ]),
            ..ObjectFilter::default()
        },
        "dark_banishing" => ObjectFilter {
            kind: TargetKind::Creature,
            not_color: Some(Color::Black),
            ..ObjectFilter::default()
        },
        "fissure" => ObjectFilter {
            any_of: Some(vec![
                creature(),
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Land]),
            ]),
            ..ObjectFilter::default()
        },
        "purge" => ObjectFilter {
            any_of: Some(vec![
                ObjectFilter {
                    kind: TargetKind::Creature,
                    permanent_types: vec![PermanentTypeFilter::Artifact],
                    ..ObjectFilter::default()
                },
                ObjectFilter {
                    kind: TargetKind::Creature,
                    is_color: Some(Color::Black),
                    ..ObjectFilter::default()
                },
            ]),
            ..ObjectFilter::default()
        },
        "putrefy" => ObjectFilter {
            any_of: Some(vec![
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Artifact]),
                creature(),
            ]),
            ..ObjectFilter::default()
        },
        "terror" => ObjectFilter {
            kind: TargetKind::Creature,
            excluded_permanent_types: vec![PermanentTypeFilter::Artifact],
            not_color: Some(Color::Black),
            ..ObjectFilter::default()
        },
        other => panic!("{other}: no expected filter"),
    }
}

const DESTROY_IDS: &[&str] = &[
    "befoul",
    "dark_banishing",
    "fissure",
    "purge",
    "putrefy",
    "terror",
];

const DIES_TOKEN_IDS: &[&str] = &[
    "tukatongue_thallid",
    "deathbloom_thallid",
    "doomed_traveler",
    "doomed_dissenter",
    "discordant_piper",
    "garrison_cat",
    "hunted_witness",
];

#[test]
fn q178_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q178_destroy_prevent_regeneration_spells_match_printed_shapes() {
    for id in DESTROY_IDS {
        let f = face(id);
        assert_eq!(f.spell_effect.len(), 1, "{id}: one effect");
        let SpellEffectKind::DestroyPreventingRegeneration {
            subject: EffectSubject::Chosen(filter),
        } = &f.spell_effect[0]
        else {
            panic!("{id}: DestroyPreventingRegeneration with a chosen subject");
        };
        assert_eq!(
            **filter,
            expected_filter(id),
            "{id}: exact typed target filter"
        );
        let targeting = f
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: explicit targeting"));
        assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
        assert_eq!(
            (targeting.groups[0].min, targeting.groups[0].max),
            (1, 1),
            "{id}: exactly one target"
        );
        assert_eq!(
            targeting.groups[0].effect_indices,
            vec![0],
            "{id}: target applies to the effect"
        );
        assert!(f.triggered_abilities.is_empty(), "{id}: no triggers");
    }
}

fn expected_token(id: &str) -> &'static str {
    match id {
        "tukatongue_thallid" | "deathbloom_thallid" => "saproling_g_1_1",
        "doomed_traveler" => "spirit_w_1_1_flying",
        "doomed_dissenter" => "zombie_b_2_2",
        "discordant_piper" => "goat_w_0_1",
        "garrison_cat" => "human_soldier_w_1_1",
        "hunted_witness" => "soldier_w_1_1_lifelink",
        other => panic!("{other}: no expected token"),
    }
}

#[test]
fn q178_dies_token_creatures_match_printed_shapes() {
    for id in DIES_TOKEN_IDS {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
        assert!(f.targeting.is_none(), "{id}: no spell targeting");
        assert_eq!(f.triggered_abilities.len(), 1, "{id}: one trigger");
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{id}: printed line 1"
        );
        assert!(
            matches!(trigger.trigger, TriggerCondition::WhenSelfDies),
            "{id}: WhenSelfDies trigger"
        );
        assert!(trigger.targeting.is_none(), "{id}: untargeted trigger");
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::CreateTokens {
                    token,
                    count: Amount::Fixed(1),
                    who: PlayerRecipient::Controller,
                    tapped: false,
                    sacrifice_timing: None, power_toughness: None }] if token == expected_token(id)
            ),
            "{id}: creates one printed token under its controller"
        );
        assert!(!trigger.may, "{id}: mandatory trigger");
        assert!(trigger.intervening_if.is_none(), "{id}: no intervening if");
    }
}

#[test]
fn q178_etb_minus_counter_creatures_match_printed_shapes() {
    let expected_counts = [
        ("cultbrand_cinder", 1u32, 1u16),
        ("pith_driller", 1, 2),
        ("skinrender", 3, 1),
    ];
    for (id, count, line) in expected_counts {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}: no spell effect");
        assert!(f.targeting.is_none(), "{id}: no spell targeting");
        assert_eq!(f.triggered_abilities.len(), 1, "{id}: one trigger");
        let trigger = &f.triggered_abilities[0];
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed ability line"
        );
        assert!(
            matches!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield),
            "{id}: entry trigger"
        );
        let SpellEffectKind::PutCounters {
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(actual),
            subject: EffectSubject::Chosen(filter),
        } = &trigger.effect[0]
        else {
            panic!("{id}: PutCounters(MinusOneMinusOne) with a chosen subject");
        };
        assert_eq!(*actual, count, "{id}: printed counter count");
        assert_eq!(trigger.effect.len(), 1, "{id}: one effect");
        assert_eq!(**filter, creature(), "{id}: target any creature");
        let targeting = trigger
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: explicit trigger targeting"));
        assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
        assert_eq!(
            (targeting.groups[0].min, targeting.groups[0].max),
            (1, 1),
            "{id}: exactly one mandatory target"
        );
        assert_eq!(
            targeting.groups[0].effect_indices,
            vec![0],
            "{id}: target applies to the effect"
        );
        assert!(!trigger.may, "{id}: mandatory trigger");
    }
}

#[test]
fn q178_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(row[2], case.face_id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], case.name, "{}: fingerprint face name", case.id);
        assert_eq!(
            row[4], case.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            case.id
        );
    }
}
