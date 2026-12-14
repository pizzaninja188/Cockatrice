//! Registry conformance for the queue-v159 cohorts.
//!
//! 4/4 green Beast token spells, second-from-top library placement, and artifact-entry self-pump
//! triggers. Identity, printed values and typed shapes come from the pinned bulk and printed Oracle
//! text, not from the definitions under test.
use tricerules_cards::primitives::{
    CastTriggerPlayer, CombatRole, CompiledInstructionKind, EffectSubject, LibraryPlacement,
    ObjectFilter, PermanentEventFilter, PermanentTypeFilter, SpellCostModifier, SpellEffectKind,
    SpellKeyword, TargetKind, TargetMatchFilter, TriggerCondition,
};
use tricerules_cards::{
    registry, Amount, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost, ProgramOwnerId,
};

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

fn face(id: &str, index: usize) -> &'static CardFace {
    &definition(id).faces[index]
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
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "beast_attack",
        face_id: "beast_attack",
        name: "Beast Attack",
        cost: "{2}{G}{G}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "0bf238bcd885e901605330a24bbf157fc93d1c8f22c7b9e1b386542b2a583606",
    },
    NormalIdentity {
        id: "hunting_pack",
        face_id: "hunting_pack",
        name: "Hunting Pack",
        cost: "{5}{G}{G}",
        mana_value: 7,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "942177ebb1d23b3db81f7159fd6d1f6acec10eb895b93a886b1ed0bdcd10a5fb",
    },
    NormalIdentity {
        id: "shadowbeast_sighting",
        face_id: "shadowbeast_sighting",
        name: "Shadowbeast Sighting",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "40a41bcb77e1bd32585903c45b6353577efc090375eb70dfa5c2021dcc934a30",
    },
    NormalIdentity {
        id: "isolation_at_orthanc",
        face_id: "isolation_at_orthanc",
        name: "Isolation at Orthanc",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "55ff503fa1529b3f710ad1dbc6a9b2119ca1b963a6d35d34eb8d84713bce675b",
    },
    NormalIdentity {
        id: "chronostutter",
        face_id: "chronostutter",
        name: "Chronostutter",
        cost: "{5}{U}",
        mana_value: 6,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "55ff503fa1529b3f710ad1dbc6a9b2119ca1b963a6d35d34eb8d84713bce675b",
    },
    NormalIdentity {
        id: "bury_in_books",
        face_id: "bury_in_books",
        name: "Bury in Books",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "862eb5293ef886f58b6006a79575ab6b53d51831f7d475b346a5a4a8a21e14b6",
    },
    NormalIdentity {
        id: "glaze_fiend",
        face_id: "glaze_fiend",
        name: "Glaze Fiend",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Artifact", "Creature", "Illusion"],
        power: Some(0),
        toughness: Some(1),
        fingerprint: "2489fc6f5746dea09f9b547b873e44dbe4795d400e6d5c82e61739a67a61cf46",
    },
    NormalIdentity {
        id: "towashi_songshaper",
        face_id: "towashi_songshaper",
        name: "Towashi Songshaper",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Artifact", "Creature", "Human", "Artificer"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "ce42522d80635726329a9c31a8def15428aa9d3c6c01f1368b1aeea224cb0f2d",
    },
    NormalIdentity {
        id: "mandible_justiciar",
        face_id: "mandible_justiciar",
        name: "Mandible Justiciar",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Artifact", "Creature", "Phyrexian", "Cleric"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "b4472db5eb720ba1ed445a9f8be4f8bad3a0b2d5d62eb41a4568917db84d9ff9",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves the printed name",
        case.id
    );
    let face = face(case.id, 0);
    assert_eq!(face.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(face.name, case.name, "{}: face name", case.id);
    assert_eq!(
        face.mana_cost,
        ManaCost::parse(case.cost).expect("printed cost"),
        "{}: cost",
        case.id
    );
    assert_eq!(
        face.mana_cost.mana_value(),
        case.mana_value,
        "{}: mana value",
        case.id
    );
    assert_eq!(face.colors(), case.colors, "{}: colors", case.id);
    assert_eq!(
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert_eq!(
        face.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(face.power, case.power, "{}: power", case.id);
    assert_eq!(face.toughness, case.toughness, "{}: toughness", case.id);
}

#[test]
fn q159_beast_cards_match_token_and_flashback_or_storm() {
    for case in &NORMALS[..3] {
        assert_identity(case);
        let f = face(case.id, 0);
        let [SpellEffectKind::CreateTokens { token, count, .. }] = f.spell_effect.as_slice() else {
            panic!("{}: one Beast token creation", case.id);
        };
        assert_eq!(token.as_str(), "beast_g_4_4", "{}: token id", case.id);
        assert_eq!(*count, Amount::Fixed(1), "{}: one token", case.id);
        assert!(
            f.triggered_abilities.is_empty() && f.activated_abilities.is_empty(),
            "{}: plain token spell",
            case.id
        );
    }
    assert_eq!(
        face("beast_attack", 0).flashback_cost,
        Some(ManaCost::parse("{2}{G}{G}{G}").expect("printed flashback cost"))
    );
    assert_eq!(
        face("shadowbeast_sighting", 0).flashback_cost,
        Some(ManaCost::parse("{6}{G}").expect("printed flashback cost"))
    );
    assert_eq!(
        face("hunting_pack", 0).flashback_cost,
        None,
        "Hunting Pack has no flashback"
    );
    assert_eq!(
        face("hunting_pack", 0).spell_keywords,
        [SpellKeyword::Storm]
    );
    assert!(
        face("beast_attack", 0).spell_keywords.is_empty()
            && face("shadowbeast_sighting", 0).spell_keywords.is_empty()
    );

    let registry = registry::global();
    assert!(registry.is_token("beast_g_4_4"));
    let token = registry.get("beast_g_4_4").expect("Beast token");
    assert_eq!(token.name, "Beast");
    let token_face = token.primary_face();
    assert_eq!(
        token_face
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Creature", "Beast"]
    );
    assert_eq!(token_face.colors(), [Color::Green]);
    assert_eq!((token_face.power, token_face.toughness), (Some(4), Some(4)));
    assert!(token_face.keywords.is_empty());
    assert!(token_face.activated_abilities.is_empty());
    assert!(token_face.triggered_abilities.is_empty());
}

#[test]
fn q159_second_from_top_cards_match_placement_and_reduction() {
    let registry = registry::global();
    for case in &NORMALS[3..6] {
        assert_identity(case);
        let f = face(case.id, 0);
        assert!(f.spell_effect.is_empty(), "{}: Program spell", case.id);
        let program = registry
            .compiled_program_for_owner(&ProgramOwnerId::face(case.id, f.face_id.clone()))
            .expect("typed placement Program");
        assert_eq!(program.target_bindings.len(), 1, "{}", case.id);
        assert!(matches!(
            program.body.steps.as_slice(),
            [step] if matches!(&step.kind,
                CompiledInstructionKind::Perform(effect)
                    if matches!(effect.as_ref(), SpellEffectKind::PutInOwnersLibrary {
                        subject: EffectSubject::Chosen(filter),
                        placement: LibraryPlacement::SecondFromTop,
                    } if **filter == ObjectFilter {
                        kind: TargetKind::Creature,
                        ..ObjectFilter::default()
                    }))
        ));
        let targeting = f.targeting.as_ref().expect("targeting");
        let [group] = targeting.groups.as_slice() else {
            panic!("{}: one target group", case.id);
        };
        assert_eq!((group.min, group.max), (1, 1), "{}", case.id);
        assert!(group.effect_indices.is_empty(), "{}", case.id);
    }
    assert!(face("isolation_at_orthanc", 0).cost_modifiers.is_empty());
    assert!(face("chronostutter", 0).cost_modifiers.is_empty());
    assert_eq!(
        face("bury_in_books", 0).cost_modifiers,
        [SpellCostModifier::TargetMatchGenericReduction {
            amount: 2,
            filter: TargetMatchFilter::Battlefield(ObjectFilter {
                kind: TargetKind::Creature,
                combat_role: Some(CombatRole::Attacking),
                ..ObjectFilter::default()
            }),
        }]
    );
}

fn assert_artifact_trigger(id: &str, power: i32, toughness: i32) {
    let f = face(id, 0);
    let [triggered] = f.triggered_abilities.as_slice() else {
        panic!("{id}: one triggered ability");
    };
    let TriggerCondition::WheneverPermanentEntersBattlefield {
        controller,
        filter,
        creature_filter,
    } = &triggered.trigger
    else {
        panic!("{id}: permanent-entry trigger");
    };
    assert_eq!(*controller, CastTriggerPlayer::Controller, "{id}: you");
    assert_eq!(
        *filter,
        PermanentEventFilter {
            permanent_type: Some(PermanentTypeFilter::Artifact),
            exclude_source: true,
            ..PermanentEventFilter::default()
        },
        "{id}: another artifact you control"
    );
    assert!(creature_filter.is_none(), "{id}: any artifact");
    assert!(!triggered.may, "{id}: mandatory trigger");
    assert!(matches!(
        triggered.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: pump_power,
            toughness: pump_toughness,
            subject: EffectSubject::Source,
            ..
        }] if *pump_power == power && *pump_toughness == toughness
    ));
}

#[test]
fn q159_artifact_pump_cards_match_trigger_and_keywords() {
    for case in &NORMALS[6..] {
        assert_identity(case);
    }
    assert_artifact_trigger("glaze_fiend", 2, 2);
    assert_artifact_trigger("towashi_songshaper", 1, 0);
    assert_artifact_trigger("mandible_justiciar", 1, 1);
    assert_eq!(face("glaze_fiend", 0).keywords, [Keyword::Flying]);
    assert!(face("towashi_songshaper", 0).keywords.is_empty());
    assert_eq!(face("mandible_justiciar", 0).keywords, [Keyword::Lifelink]);
}

#[test]
fn q159_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[1], case.name, "{}: fingerprint name", case.id);
        assert_eq!(row[2], case.face_id, "{}: fingerprint face id", case.id);
        assert_eq!(row[3], case.name, "{}: fingerprint face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
