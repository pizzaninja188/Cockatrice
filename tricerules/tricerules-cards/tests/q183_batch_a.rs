#![allow(unused_imports)]
//! Registry conformance for the queue-v183 three-family batch:
//!
//! * `q183-01-token-creation-spells`: March of the Multitudes, Triplicate Spirits,
//!   Spectral Procession, Goblin Offensive, Secure the Wastes;
//! * `q183-02-x-damage-all-spells`: Corrosive Gale, Windstorm, Savage Twister, Starstorm;
//! * `q183-03-threaten-riders`: Turn Against, Mark of Mutiny, Traitorous Instinct, Lose Calm.
//!
//! Every name, cost, type line, color, mana value and fingerprint below is printed data from the
//! pinned Scryfall bulk or the printed Oracle text, never a value read back from the definition
//! under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CounterKind, EffectSubject, GainControlDuration, Keyword, MassPlayerSet,
    ObjectFilter, PlayerRecipient, SpellEffectKind, TargetKind,
};
use tricerules_cards::{
    registry, AbilityPresentation, AbilitySourceZone, CardDefinition, CardFace,
    CharacteristicDefiningAbility, Color, Layout, ManaCost,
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
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    triggers: usize,
    activated: usize,
    spells: usize,
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "march_of_the_multitudes",
        face_id: "march_of_the_multitudes",
        name: "March of the Multitudes",
        cost: "{X}{G}{W}{W}",
        mana_value: 3,
        colors: &[Color::Green, Color::White],
        color_identity: &[Color::White, Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Convoke],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "c87c8ee5a28e6211d3f9446ae1bb5ac1076f5e28738cc182dc33708303c19f17",
    },
    NormalIdentity {
        id: "triplicate_spirits",
        face_id: "triplicate_spirits",
        name: "Triplicate Spirits",
        cost: "{4}{W}{W}",
        mana_value: 6,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[Keyword::Convoke],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "cbdc209e9645a56af29810d9799becf9f3c90200bcf87b638b24f5ba4f0039bc",
    },
    NormalIdentity {
        id: "spectral_procession",
        face_id: "spectral_procession",
        name: "Spectral Procession",
        cost: "{2/W}{2/W}{2/W}",
        mana_value: 6,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "f92494ff3c542b1575d45bd8994729da085d9484abccae6804d4125c5caee76d",
    },
    NormalIdentity {
        id: "goblin_offensive",
        face_id: "goblin_offensive",
        name: "Goblin Offensive",
        cost: "{X}{1}{R}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "bc12f3c0ea3a19229fdb025deee30584a695cdd11f49638377a09856e01a6e9c",
    },
    NormalIdentity {
        id: "secure_the_wastes",
        face_id: "secure_the_wastes",
        name: "Secure the Wastes",
        cost: "{X}{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "9df5c5a6eec295229d794b6f02621d95289b5c61d2ac02b7d3fb8f46787c60ca",
    },
    NormalIdentity {
        id: "corrosive_gale",
        face_id: "corrosive_gale",
        name: "Corrosive Gale",
        cost: "{X}{G/P}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "5ea4736f458ff476edcf66e6b7b80b1ecfd009ee827c79e3ca879575acc3ea99",
    },
    NormalIdentity {
        id: "windstorm",
        face_id: "windstorm",
        name: "Windstorm",
        cost: "{X}{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "0453749f541f0291487d3737c8dedf5f92c2f45dff22755a21c5dad17fbe24c8",
    },
    NormalIdentity {
        id: "savage_twister",
        face_id: "savage_twister",
        name: "Savage Twister",
        cost: "{X}{R}{G}",
        mana_value: 2,
        colors: &[Color::Red, Color::Green],
        color_identity: &[Color::Red, Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 1,
        fingerprint: "a03879aa64b8f5424f6c5125fb0ed0c2f88deffa780e5a979586663a46fa5db9",
    },
    NormalIdentity {
        id: "starstorm",
        face_id: "starstorm",
        name: "Starstorm",
        cost: "{X}{R}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 1,
        spells: 1,
        fingerprint: "c3cb3c1898d9e8113645b65baf23f5d4a9a7ec4e34491908f4124fa93ca70668",
    },
    NormalIdentity {
        id: "turn_against",
        face_id: "turn_against",
        name: "Turn Against",
        cost: "{4}{R}",
        mana_value: 5,
        colors: &[],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 3,
        fingerprint: "03606010f64326455c39f6d713ca14e0e59b93682aa8cfc09784bcf4f3cfae6b",
    },
    NormalIdentity {
        id: "mark_of_mutiny",
        face_id: "mark_of_mutiny",
        name: "Mark of Mutiny",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 4,
        fingerprint: "ae9e96e3a22959d71df253dfb139a773f35b55bdcebab00ff7b54c7197493510",
    },
    NormalIdentity {
        id: "traitorous_instinct",
        face_id: "traitorous_instinct",
        name: "Traitorous Instinct",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 4,
        fingerprint: "17041afb6a54e4e3dad20bbb7be92a0175581849fe49be469d0b572c5f7b89e1",
    },
    NormalIdentity {
        id: "lose_calm",
        face_id: "lose_calm",
        name: "Lose Calm",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 3,
        fingerprint: "9d1f793af60982c94b29312fb812051229ffb6878441547861b9cb6d7a54c31c",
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
    assert_eq!(f.colors(), case.colors, "{}: printed colors", case.id);
    assert_eq!(
        card.color_identity(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert_eq!(
        f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
        case.supertypes,
        "{}: supertypes",
        case.id
    );
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: keywords", case.id);
    assert_eq!(
        f.activated_abilities.len(),
        case.activated,
        "{}: activated",
        case.id
    );
    assert_eq!(
        f.triggered_abilities.len(),
        case.triggers,
        "{}: triggers",
        case.id
    );
    assert!(
        f.static_abilities.is_empty(),
        "{}: no static abilities",
        case.id
    );
    assert_eq!(
        f.spell_effect.len(),
        case.spells,
        "{}: spell effects",
        case.id
    );
    assert!(f.spell_program.is_none(), "{}: no spell program", case.id);
    assert!(f.modal_spell.is_none(), "{}: no modal spell", case.id);
    assert!(
        f.targeting.is_none(),
        "{}: inferred targeting only",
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
fn q183_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

struct TokenSpellShape {
    id: &'static str,
    line: u16,
    token: &'static str,
    count: Amount,
    convoke: bool,
}

const TOKEN_SPELLS: &[TokenSpellShape] = &[
    TokenSpellShape {
        id: "march_of_the_multitudes",
        line: 2,
        token: "soldier_w_1_1_lifelink",
        count: Amount::X,
        convoke: true,
    },
    TokenSpellShape {
        id: "triplicate_spirits",
        line: 2,
        token: "spirit_w_1_1_flying",
        count: Amount::Fixed(3),
        convoke: true,
    },
    TokenSpellShape {
        id: "spectral_procession",
        line: 1,
        token: "spirit_w_1_1_flying",
        count: Amount::Fixed(3),
        convoke: false,
    },
    TokenSpellShape {
        id: "goblin_offensive",
        line: 1,
        token: "goblin_r_1_1",
        count: Amount::X,
        convoke: false,
    },
    TokenSpellShape {
        id: "secure_the_wastes",
        line: 1,
        token: "warrior_w_1_1",
        count: Amount::X,
        convoke: false,
    },
];

#[test]
fn q183_token_creation_spells_match_printed_shapes() {
    for case in TOKEN_SPELLS {
        let f = face(case.id);
        assert_eq!(f.characteristic_defining_abilities.len(), 0, "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        if case.convoke {
            assert_eq!(
                f.keywords,
                vec![Keyword::Convoke],
                "{}: printed Convoke",
                case.id
            );
        } else {
            assert!(f.keywords.is_empty(), "{}: no printed keyword", case.id);
        }
        let [SpellEffectKind::CreateTokens {
            token,
            count,
            who,
            tapped,
            sacrifice_timing,
            power_toughness: None,
        }] = f.spell_effect.as_slice()
        else {
            panic!("{}: one CreateTokens effect", case.id);
        };
        assert_eq!(token, case.token, "{}: token id", case.id);
        assert_eq!(count, &case.count, "{}: printed count", case.id);
        assert!(
            matches!(who, PlayerRecipient::Controller),
            "{}: controller creates the tokens",
            case.id
        );
        assert!(!tapped, "{}: tokens enter untapped", case.id);
        assert!(sacrifice_timing.is_none(), "{}", case.id);
        let _ = case.line;
    }
}

struct DamageAllShape {
    id: &'static str,
    line: u16,
    flying_only: bool,
    cycling: bool,
}

const DAMAGE_ALL: &[DamageAllShape] = &[
    DamageAllShape {
        id: "corrosive_gale",
        line: 1,
        flying_only: true,
        cycling: false,
    },
    DamageAllShape {
        id: "windstorm",
        line: 1,
        flying_only: true,
        cycling: false,
    },
    DamageAllShape {
        id: "savage_twister",
        line: 1,
        flying_only: false,
        cycling: false,
    },
    DamageAllShape {
        id: "starstorm",
        line: 1,
        flying_only: false,
        cycling: true,
    },
];

#[test]
fn q183_x_damage_all_spells_match_printed_shapes() {
    for case in DAMAGE_ALL {
        let f = face(case.id);
        assert!(f.keywords.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        let [SpellEffectKind::DamageAll {
            amount,
            players,
            kind,
            and_players: None,
        }] = f.spell_effect.as_slice()
        else {
            panic!("{}: one DamageAll sweep", case.id);
        };
        assert_eq!(amount, &Amount::X, "{}: printed X damage", case.id);
        assert!(
            matches!(players, MassPlayerSet::All),
            "{}: all creatures",
            case.id
        );
        assert_eq!(
            kind.kind,
            TargetKind::Creature,
            "{}: creature sweep",
            case.id
        );
        let expected_keywords = if case.flying_only {
            vec![Keyword::Flying]
        } else {
            vec![]
        };
        assert_eq!(
            kind.required_keywords, expected_keywords,
            "{}: flying filter",
            case.id
        );
        if case.cycling {
            let [ability] = f.activated_abilities.as_slice() else {
                panic!("{}: one Cycling ability", case.id);
            };
            assert_eq!(ability.ability_id.as_str(), "cycling", "{}", case.id);
            assert_eq!(
                ability.presentation,
                AbilityPresentation::OracleLines(vec![2]),
                "{}: printed Cycling line",
                case.id
            );
            assert_eq!(ability.source_zone, AbilitySourceZone::Hand, "{}", case.id);
            assert_eq!(
                ability.costs,
                vec![AbilityCost::Mana(cost("{3}")), AbilityCost::DiscardSelf],
                "{}: Cycling {{3}}",
                case.id
            );
            assert_eq!(
                ability.effect,
                vec![SpellEffectKind::Draw {
                    who: PlayerRecipient::Controller,
                    count: Amount::Fixed(1),
                }],
                "{}: cycling draws one",
                case.id
            );
            assert!(ability.program.is_none(), "{}", case.id);
            assert!(ability.targeting.is_none(), "{}", case.id);
            assert!(ability.modal.is_none(), "{}", case.id);
        } else {
            assert!(f.activated_abilities.is_empty(), "{}", case.id);
        }
        let _ = case.line;
    }
}

#[test]
fn q183_threaten_riders_match_printed_shapes() {
    let creature = ObjectFilter::default_creature();
    let chosen = EffectSubject::Chosen(Box::new(creature.clone()));
    let control = SpellEffectKind::GainControl {
        target: creature,
        duration: GainControlDuration::UntilEndOfTurn,
    };
    let untap = SpellEffectKind::Untap {
        subject: chosen.clone(),
    };
    let haste = SpellEffectKind::GrantKeywords {
        subject: chosen.clone(),
        keywords: vec![Keyword::Haste],
    };

    assert_eq!(
        face("turn_against").spell_effect,
        [control.clone(), untap.clone(), haste.clone()]
    );
    let [devoid] = face("turn_against")
        .characteristic_defining_abilities
        .as_slice()
    else {
        panic!("Turn Against: one Devoid CDA");
    };
    assert_eq!(devoid.ability_id.as_str(), "devoid");
    assert_eq!(
        devoid.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(devoid.definition, CharacteristicDefiningAbility::Devoid);
    assert!(face("turn_against").activated_abilities.is_empty());

    assert_eq!(
        face("mark_of_mutiny").spell_effect,
        [
            control.clone(),
            SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: chosen.clone(),
            },
            untap.clone(),
            haste.clone(),
        ]
    );
    assert_eq!(
        face("traitorous_instinct").spell_effect,
        [
            control.clone(),
            untap.clone(),
            SpellEffectKind::PumpTarget {
                power: 2,
                toughness: 0,
                scale: None,
                subject: chosen.clone(),
            },
            haste.clone(),
        ]
    );
    assert_eq!(
        face("lose_calm").spell_effect,
        [
            control,
            untap,
            SpellEffectKind::GrantKeywords {
                subject: chosen,
                keywords: vec![Keyword::Haste, Keyword::Menace],
            },
        ]
    );
    for id in ["mark_of_mutiny", "traitorous_instinct", "lose_calm"] {
        let f = face(id);
        assert!(f.characteristic_defining_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
    }
}

#[test]
fn q183_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
