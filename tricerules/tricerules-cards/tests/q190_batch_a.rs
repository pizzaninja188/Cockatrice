#![allow(unused_imports)]
//! Registry conformance for the queue-v190 three-family batch:
//!
//! * `q190-01-graveyard-bottom-cycle`: Junktroller, Reito Lantern, Reito Sentinel.
//! * `q190-02-artifact-self-sacrifice`: Elixir of Vitality, Potion of Healing, Springjaw Trap,
//!   Sarcomite Myr.
//! * `q190-03-self-keyword-grant-creatures`: Mantis Engine, Wall of Tanglecord, Searchlight
//!   Geist, Obscura Initiate.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, EffectSubject, GraveyardDestination, GraveyardOwner, PlayerRecipient,
    SpellEffectKind, StaticAbilityDef, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost,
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
        id: "junktroller",
        face_id: "junktroller",
        name: "Junktroller",
        cost: "{4}",
        mana_value: 4,
        colors: &[],
        color_identity: &[],
        types: &["Artifact", "Creature", "Golem"],
        power: Some(0),
        toughness: Some(6),
        keywords: &[Keyword::Defender],
        fingerprint: "3d1e2ce97231811610379a7e73ab283875952d6e08e4c53295e92cd3f85802a4",
    },
    NormalIdentity {
        id: "reito_lantern",
        face_id: "reito_lantern",
        name: "Reito Lantern",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "5912244294f2695c4dac22a499f4d43ac0f08e7876b9d6bd63949f8ee32b41fa",
    },
    NormalIdentity {
        id: "reito_sentinel",
        face_id: "reito_sentinel",
        name: "Reito Sentinel",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        types: &["Artifact", "Creature", "Construct"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Defender],
        fingerprint: "01e41235e4c0b75d1540e211fe35b25e6312f1cbb8f2bd4a72eedd8b80571e2b",
    },
    NormalIdentity {
        id: "elixir_of_vitality",
        face_id: "elixir_of_vitality",
        name: "Elixir of Vitality",
        cost: "{4}",
        mana_value: 4,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "257143bb3304cfbd90525cb139a5cd1a4f6ea99b35c11a506fed4157ad89a88f",
    },
    NormalIdentity {
        id: "potion_of_healing",
        face_id: "potion_of_healing",
        name: "Potion of Healing",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "868eafe331a69429746a06e6530b6a31c34fc5c919bd638833fabec3f5950515",
    },
    NormalIdentity {
        id: "springjaw_trap",
        face_id: "springjaw_trap",
        name: "Springjaw Trap",
        cost: "{1}",
        mana_value: 1,
        colors: &[],
        color_identity: &[],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flash],
        fingerprint: "821e3f657c8c2ff4e75862069dff1d40152e881cd5339709bf301e7ad48738be",
    },
    NormalIdentity {
        id: "sarcomite_myr",
        face_id: "sarcomite_myr",
        name: "Sarcomite Myr",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        types: &["Artifact", "Creature", "Phyrexian", "Myr"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "8e68d7b1c42ba294d1659053b387d7a35396763991f7a5b1e1dfadbaf04319d9",
    },
    NormalIdentity {
        id: "mantis_engine",
        face_id: "mantis_engine",
        name: "Mantis Engine",
        cost: "{5}",
        mana_value: 5,
        colors: &[],
        color_identity: &[],
        types: &["Artifact", "Creature", "Insect"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "92a8c44f3b3f855bffdfeadcbab632bac216b689eaed1a12e169ed26d38205cc",
    },
    NormalIdentity {
        id: "wall_of_tanglecord",
        face_id: "wall_of_tanglecord",
        name: "Wall of Tanglecord",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[Color::Green],
        types: &["Artifact", "Creature", "Wall"],
        power: Some(0),
        toughness: Some(6),
        keywords: &[Keyword::Defender],
        fingerprint: "f6d5ba7b7aaec3600450b34898af73828ecdcc809df867d7a933f9e8d670606d",
    },
    NormalIdentity {
        id: "searchlight_geist",
        face_id: "searchlight_geist",
        name: "Searchlight Geist",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Spirit"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "1e107a7d24495e0ac7beaae222dec165c39a6a66fd9dd8bdb9518606eda2fd5a",
    },
    NormalIdentity {
        id: "obscura_initiate",
        face_id: "obscura_initiate",
        name: "Obscura Initiate",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::White, Color::Blue, Color::Black],
        types: &["Creature", "Bird", "Citizen"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "34effaa0f1207c6ac9c9184406ec7052d744bc6692ee23e32dafbbc1c0d5e2bf",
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
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert!(
        f.spell_keywords.is_empty(),
        "{}: no spell keywords",
        case.id
    );
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: name resolution",
        case.id
    );
}

#[test]
fn q190_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

fn assert_bottom_move(ability: &tricerules_cards::primitives::ActivatedAbilityDef, id: &str) {
    assert_eq!(
        ability.targeting.as_ref().map(|t| t.groups.len()),
        Some(1),
        "{id}"
    );
    let group = &ability.targeting.as_ref().expect("target group").groups[0];
    assert_eq!((group.min, group.max), (1, 1), "{id}: one target");
    assert_eq!(group.effect_indices, [0], "{id}: effect target");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::MoveGraveyardCards {
            filter,
            destination,
            linked_exile_id,
            entry_modifiers,
        }] if filter.owner == GraveyardOwner::AnyPlayer
            && filter.excluded_objects.is_empty()
            && filter.card.is_none()
            && *destination == GraveyardDestination::LibraryBottom
            && linked_exile_id.is_none()
            && entry_modifiers.is_empty()
    ));
    assert!(ability.program.is_none(), "{id}: legacy effect list");
}

#[test]
fn q190_bottom_cycle_shapes() {
    let junktroller = face("junktroller");
    assert_eq!(junktroller.keywords, [Keyword::Defender]);
    assert!(
        junktroller.triggered_abilities.is_empty()
            && junktroller.static_abilities.is_empty()
            && junktroller.characteristic_defining_abilities.is_empty()
            && junktroller.spell_effect.is_empty()
    );
    let [ability] = junktroller.activated_abilities.as_slice() else {
        panic!("junktroller: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs, [AbilityCost::Tap]);
    assert_bottom_move(ability, "junktroller");

    let lantern = face("reito_lantern");
    assert!(lantern.keywords.is_empty());
    assert!(
        lantern.triggered_abilities.is_empty()
            && lantern.static_abilities.is_empty()
            && lantern.characteristic_defining_abilities.is_empty()
            && lantern.spell_effect.is_empty()
    );
    let [ability] = lantern.activated_abilities.as_slice() else {
        panic!("reito_lantern: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{3}"))]);
    assert_bottom_move(ability, "reito_lantern");

    let sentinel = face("reito_sentinel");
    assert_eq!(sentinel.keywords, [Keyword::Defender]);
    assert!(
        sentinel.static_abilities.is_empty()
            && sentinel.characteristic_defining_abilities.is_empty()
            && sentinel.spell_effect.is_empty()
    );
    assert_eq!(sentinel.triggered_abilities.len(), 1);
    let trigger = &sentinel.triggered_abilities[0];
    assert_eq!(trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    ));
    assert!(trigger.targeting.is_none());
    assert!(active_trigger_effect_mills(trigger));
    let [ability] = sentinel.activated_abilities.as_slice() else {
        panic!("reito_sentinel: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{3}"))]);
    assert_bottom_move(ability, "reito_sentinel");
}

fn active_trigger_effect_mills(trigger: &tricerules_cards::TriggeredAbilityDef) -> bool {
    matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::MillTargetPlayer { count: 3, target }]
            if target.kind == TargetKind::AnyPlayer
    )
}

#[test]
fn q190_artifact_sacrifice_shapes() {
    let elixir = face("elixir_of_vitality");
    assert!(elixir.keywords.is_empty());
    assert!(
        elixir.triggered_abilities.is_empty()
            && elixir.characteristic_defining_abilities.is_empty()
            && elixir.spell_effect.is_empty()
    );
    let [static_ability] = elixir.static_abilities.as_slice() else {
        panic!("elixir_of_vitality: one static ability");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        static_ability.definition,
        StaticAbilityDef::EntersTapped { .. }
    ));
    let [gain_four, gain_eight] = elixir.activated_abilities.as_slice() else {
        panic!("elixir_of_vitality: two activated abilities");
    };
    assert_eq!(gain_four.ability_id.as_str(), "activated_01");
    assert_eq!(
        gain_four.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        gain_four.costs,
        [AbilityCost::Tap, AbilityCost::SacrificeSelf]
    );
    assert!(matches!(
        gain_four.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(4),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(gain_four.targeting.is_none());
    assert!(gain_four.program.is_none());
    assert_eq!(gain_eight.ability_id.as_str(), "activated_02");
    assert_eq!(
        gain_eight.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        gain_eight.costs,
        [
            AbilityCost::Mana(cost("{8}")),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf,
        ]
    );
    assert!(matches!(
        gain_eight.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(8),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(gain_eight.targeting.is_none());
    assert!(gain_eight.program.is_none());

    let potion = face("potion_of_healing");
    assert!(potion.keywords.is_empty());
    assert!(
        potion.static_abilities.is_empty()
            && potion.characteristic_defining_abilities.is_empty()
            && potion.spell_effect.is_empty()
    );
    let [trigger] = potion.triggered_abilities.as_slice() else {
        panic!("potion_of_healing: one triggered ability");
    };
    assert_eq!(trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    ));
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(trigger.targeting.is_none());
    let [ability] = potion.activated_abilities.as_slice() else {
        panic!("potion_of_healing: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(cost("{W}")),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf,
        ]
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(3),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(ability.targeting.is_none());
    assert!(ability.program.is_none());

    let trap = face("springjaw_trap");
    assert_eq!(trap.keywords, [Keyword::Flash]);
    assert!(
        trap.triggered_abilities.is_empty()
            && trap.static_abilities.is_empty()
            && trap.characteristic_defining_abilities.is_empty()
            && trap.spell_effect.is_empty()
    );
    let [ability] = trap.activated_abilities.as_slice() else {
        panic!("springjaw_trap: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(cost("{4}")),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf,
        ]
    );
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::DamageTarget { amount, target }]
            if *amount == Amount::Fixed(3) && target.kind == TargetKind::AnyTarget
    ));
    let group = &ability
        .targeting
        .as_ref()
        .expect("trap target group")
        .groups[0];
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);
    assert!(ability.program.is_none());

    let myr = face("sarcomite_myr");
    assert!(myr.keywords.is_empty());
    assert!(
        myr.triggered_abilities.is_empty()
            && myr.static_abilities.is_empty()
            && myr.characteristic_defining_abilities.is_empty()
            && myr.spell_effect.is_empty()
    );
    let [flying, draw] = myr.activated_abilities.as_slice() else {
        panic!("sarcomite_myr: two activated abilities");
    };
    assert_eq!(flying.ability_id.as_str(), "activated_01");
    assert_eq!(
        flying.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(flying.costs, [AbilityCost::Mana(cost("{2}"))]);
    assert!(matches!(
        flying.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &vec![Keyword::Flying]
    ));
    assert!(flying.targeting.is_none());
    assert!(flying.program.is_none());
    assert_eq!(draw.ability_id.as_str(), "activated_02");
    assert_eq!(draw.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(
        draw.costs,
        [AbilityCost::Mana(cost("{2}")), AbilityCost::SacrificeSelf]
    );
    assert!(matches!(
        draw.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert!(draw.targeting.is_none());
    assert!(draw.program.is_none());
}

fn assert_self_keyword_grant(id: &str, line: u16, mana: &str, keyword: Keyword) {
    let f = face(id);
    assert!(
        f.triggered_abilities.is_empty()
            && f.static_abilities.is_empty()
            && f.characteristic_defining_abilities.is_empty()
            && f.spell_effect.is_empty(),
        "{id}: only the printed keyword and activated grant"
    );
    let [ability] = f.activated_abilities.as_slice() else {
        panic!("{id}: one activated grant");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert_eq!(ability.costs, [AbilityCost::Mana(cost(mana))]);
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &vec![keyword]
    ));
    assert!(ability.targeting.is_none(), "{id}: no target");
    assert!(ability.program.is_none(), "{id}: legacy effect list");
}

#[test]
fn q190_self_keyword_grant_shapes() {
    let mantis = face("mantis_engine");
    assert!(mantis.keywords.is_empty());
    assert!(
        mantis.triggered_abilities.is_empty()
            && mantis.static_abilities.is_empty()
            && mantis.characteristic_defining_abilities.is_empty()
            && mantis.spell_effect.is_empty()
    );
    let [flying, first_strike] = mantis.activated_abilities.as_slice() else {
        panic!("mantis_engine: two activated grants");
    };
    assert_eq!(flying.ability_id.as_str(), "activated_01");
    assert_eq!(
        flying.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(flying.costs, [AbilityCost::Mana(cost("{2}"))]);
    assert!(matches!(
        flying.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &vec![Keyword::Flying]
    ));
    assert!(flying.targeting.is_none() && flying.program.is_none());
    assert_eq!(first_strike.ability_id.as_str(), "activated_02");
    assert_eq!(
        first_strike.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(first_strike.costs, [AbilityCost::Mana(cost("{2}"))]);
    assert!(matches!(
        first_strike.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &vec![Keyword::FirstStrike]
    ));
    assert!(first_strike.targeting.is_none() && first_strike.program.is_none());

    let wall = face("wall_of_tanglecord");
    assert_eq!(wall.keywords, [Keyword::Defender]);
    assert_self_keyword_grant("wall_of_tanglecord", 2, "{G}", Keyword::Reach);

    let geist = face("searchlight_geist");
    assert_eq!(geist.keywords, [Keyword::Flying]);
    assert_self_keyword_grant("searchlight_geist", 2, "{3}{B}", Keyword::Deathtouch);

    let initiate = face("obscura_initiate");
    assert_eq!(initiate.keywords, [Keyword::Flying]);
    assert_self_keyword_grant("obscura_initiate", 2, "{1}{W/B}", Keyword::Lifelink);
}

#[test]
fn q190_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
