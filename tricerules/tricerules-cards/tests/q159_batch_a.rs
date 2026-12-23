//! Registry conformance for the queue-v159 cohorts.
//!
//! 4/4 green Beast token spells, second-from-top library placement, and artifact-entry self-pump
//! triggers. Identity, printed values and typed shapes come from the pinned bulk and printed Oracle
//! text, not from the definitions under test.
use tricerules_cards::primitives::{SpellEffectKind, SpellKeyword};
use tricerules_cards::{registry, Amount, CardDefinition, CardFace, Color, Layout, ManaCost};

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
