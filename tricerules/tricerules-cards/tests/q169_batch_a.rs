//! Registry conformance for the queue-v169 cohorts.
//!
//! * `q169-01-heroic-target-team-pump`: Hero of the Nyxborn, Hero of the Winds,
//!   Hero of the Pride, Hero of the Games.
//! * `q169-02-noncreature-cast-team-pump`: Strongarm Monk, Soulblade Djinn,
//!   Winter, Team Player.
//! * `q169-03-sacrifice-land-spells`: Raze, Magma Rift, Shard Volley.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AdditionalCost, Amount, CardTypeFilter, CastTriggerPlayer, CreatureScopeController,
    EffectSubject, PermanentTypeFilter, SpellEffectKind, TargetController, TargetKind,
    TargetingSourceFilter, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost,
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

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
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
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "hero_of_the_nyxborn",
        face_id: "hero_of_the_nyxborn",
        name: "Hero of the Nyxborn",
        cost: "{1}{R}{W}",
        mana_value: 3,
        colors: &[Color::Red, Color::White],
        color_identity: &[Color::White, Color::Red],
        supertypes: &[],
        types: &["Enchantment", "Creature", "Human", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "e22f25765b72f8454ec444af4b201d6fc6b70385973847271a8c70af1eaf9d43",
    },
    NormalIdentity {
        id: "hero_of_the_winds",
        face_id: "hero_of_the_winds",
        name: "Hero of the Winds",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(1),
        toughness: Some(4),
        fingerprint: "f8c77613efe2be19b99ab8bf54bf8a6fb48c0ecd8ef4166b1daea951a223cc7c",
    },
    NormalIdentity {
        id: "hero_of_the_pride",
        face_id: "hero_of_the_pride",
        name: "Hero of the Pride",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Cat", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "57379725d4b6c36a18abf7cc27c616383a826055a69b6837029e36f1c5299c42",
    },
    NormalIdentity {
        id: "hero_of_the_games",
        face_id: "hero_of_the_games",
        name: "Hero of the Games",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "57379725d4b6c36a18abf7cc27c616383a826055a69b6837029e36f1c5299c42",
    },
    NormalIdentity {
        id: "strongarm_monk",
        face_id: "strongarm_monk",
        name: "Strongarm Monk",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Monk"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "ce7b82269b73c6df70ba72fdbef5a6b144abe5adf69b961effd1a9bf7efe3a1e",
    },
    NormalIdentity {
        id: "soulblade_djinn",
        face_id: "soulblade_djinn",
        name: "Soulblade Djinn",
        cost: "{3}{U}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Djinn"],
        power: Some(4),
        toughness: Some(3),
        fingerprint: "c0cbc1dfb38008e1186fa369db170e45b84684dd31d2e46cca63b18ff41584f8",
    },
    NormalIdentity {
        id: "winter,_team_player",
        face_id: "winter_team_player",
        name: "Winter, Team Player",
        cost: "{4}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &["Legendary"],
        types: &["Creature", "Human", "Warrior"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "3e7e6a4139dbba6d513922271c7e7aaaa3b9bf47e3b45d413c8acbd11f102b92",
    },
    NormalIdentity {
        id: "raze",
        face_id: "raze",
        name: "Raze",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "937469879e0276700166e84d514ed2c53c485312dd29707b927cb3d223031e01",
    },
    NormalIdentity {
        id: "magma_rift",
        face_id: "magma_rift",
        name: "Magma Rift",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "1bbab4da7218ff242fbe41ff18e8fcdb52d8eb5e14ddec72b457120e169c86f2",
    },
    NormalIdentity {
        id: "shard_volley",
        face_id: "shard_volley",
        name: "Shard Volley",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "f80ed4f599ea20878d9faa68eb58c72a3d17178b499e8140520e2212ccd9b78e",
    },
];

fn assert_identity(case: &NormalIdentity) {
    let card = definition(case.id);
    assert_eq!(card.name, case.name, "{}: name", case.id);
    assert_eq!(card.layout, Layout::Normal, "{}: layout", case.id);
    assert_eq!(card.face_count(), 1, "{}: single face", case.id);
    assert_eq!(
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    let f = face(case.id);
    assert_eq!(f.face_id.as_str(), case.face_id, "{}: face id", case.id);
    assert_eq!(f.name, case.name, "{}: face name", case.id);
    assert_eq!(
        f.mana_cost,
        ManaCost::parse(case.cost).expect("printed mana cost"),
        "{}: mana cost",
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
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

#[test]
fn q169_batch_identities_match_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q169_heroic_target_team_pump_matches_printed_shape() {
    struct Case {
        id: &'static str,
        line: u16,
        token: bool,
        flying: bool,
    }
    let cases = [
        Case {
            id: "hero_of_the_nyxborn",
            line: 2,
            token: true,
            flying: false,
        },
        Case {
            id: "hero_of_the_winds",
            line: 2,
            token: false,
            flying: true,
        },
        Case {
            id: "hero_of_the_pride",
            line: 1,
            token: false,
            flying: false,
        },
        Case {
            id: "hero_of_the_games",
            line: 1,
            token: false,
            flying: false,
        },
    ];
    for case in cases {
        let identity = NORMALS
            .iter()
            .find(|normal| normal.id == case.id)
            .unwrap_or_else(|| panic!("{}: identity", case.id));
        assert_identity(identity);
        let f = face(case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(f.protections.is_empty(), "{}", case.id);
        assert_eq!(
            f.keywords.contains(&Keyword::Flying),
            case.flying,
            "{}: printed Flying",
            case.id
        );
        assert_eq!(
            f.keywords.len(),
            usize::from(case.flying),
            "{}: only printed Flying",
            case.id
        );
        let heroic = f
            .triggered_abilities
            .iter()
            .find(|ability| ability.ability_id.as_str() == "heroic")
            .unwrap_or_else(|| panic!("{}: heroic trigger", case.id));
        assert_eq!(
            heroic.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: heroic line",
            case.id
        );
        assert!(
            matches!(
                heroic.trigger,
                TriggerCondition::WheneverSelfBecomesTarget {
                    source: TargetingSourceFilter::SpellCast,
                    source_controller: CastTriggerPlayer::Controller,
                }
            ),
            "{}: heroic trigger shape",
            case.id
        );
        assert!(heroic.targeting.is_none(), "{}", case.id);
        let [SpellEffectKind::PumpAll {
            filter,
            power,
            toughness,
            scale: None,
        }] = heroic.effect.as_slice()
        else {
            panic!("{}: one team pump", case.id);
        };
        assert_eq!((*power, *toughness), (1, 0), "{}", case.id);
        assert_eq!(
            filter.controller,
            Some(CreatureScopeController::YouControl),
            "{}: controlled creatures",
            case.id
        );
        assert!(!filter.exclude_self, "{}: includes the Hero", case.id);
        if case.token {
            assert_eq!(f.triggered_abilities.len(), 2, "{}", case.id);
            let etb = f
                .triggered_abilities
                .iter()
                .find(|ability| ability.ability_id.as_str() == "triggered_01")
                .expect("entry trigger");
            assert_eq!(
                etb.presentation,
                AbilityPresentation::OracleLines(vec![1]),
                "{}: entry line",
                case.id
            );
            assert_eq!(etb.trigger, TriggerCondition::WhenSelfEntersBattlefield);
            assert!(etb.targeting.is_none(), "{}", case.id);
            assert!(
                matches!(
                    etb.effect.as_slice(),
                    [SpellEffectKind::CreateTokens {
                        token,
                        count: Amount::Fixed(1),
                        ..
                    }] if token == "human_soldier_w_1_1"
                ),
                "{}: Human Soldier token",
                case.id
            );
        } else {
            assert_eq!(f.triggered_abilities.len(), 1, "{}", case.id);
        }
    }
}

#[test]
fn q169_noncreature_cast_team_pump_matches_printed_shape() {
    struct Case {
        id: &'static str,
        line: u16,
        keywords: &'static [Keyword],
        delta: (i32, i32),
    }
    let cases = [
        Case {
            id: "strongarm_monk",
            line: 1,
            keywords: &[],
            delta: (1, 1),
        },
        Case {
            id: "soulblade_djinn",
            line: 2,
            keywords: &[Keyword::Flying],
            delta: (1, 1),
        },
        Case {
            id: "winter,_team_player",
            line: 2,
            keywords: &[Keyword::Convoke],
            delta: (1, 0),
        },
    ];
    for case in cases {
        let identity = NORMALS
            .iter()
            .find(|normal| normal.id == case.id)
            .unwrap_or_else(|| panic!("{}: identity", case.id));
        assert_identity(identity);
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{}: one trigger", case.id);
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{}", case.id);
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![case.line]),
            "{}: trigger line",
            case.id
        );
        match &trigger.trigger {
            TriggerCondition::WheneverPlayerCastsSpell {
                caster,
                filter,
                ordinal,
                ..
            } => {
                assert_eq!(*caster, CastTriggerPlayer::Controller, "{}", case.id);
                assert!(ordinal.is_none(), "{}", case.id);
                assert_eq!(
                    filter.card_type,
                    Some(CardTypeFilter::Noncreature),
                    "{}",
                    case.id
                );
                assert!(filter.any_of.is_none(), "{}", case.id);
                assert!(filter.is_color.is_none(), "{}", case.id);
                assert!(!filter.is_multicolored, "{}", case.id);
                assert!(filter.targeted_permanent_type.is_none(), "{}", case.id);
                assert!(filter.required_subtypes.is_empty(), "{}", case.id);
                assert!(filter.min_mana_value.is_none(), "{}", case.id);
                assert!(filter.max_mana_value.is_none(), "{}", case.id);
                assert!(filter.origin.is_none(), "{}", case.id);
            }
            other => panic!(
                "{}: expected noncreature cast trigger, got {other:?}",
                case.id
            ),
        }
        assert!(trigger.targeting.is_none(), "{}", case.id);
        let [SpellEffectKind::PumpAll {
            filter,
            power,
            toughness,
            scale: None,
        }] = trigger.effect.as_slice()
        else {
            panic!("{}: one team pump", case.id);
        };
        assert_eq!(
            (*power, *toughness),
            case.delta,
            "{}: printed pump",
            case.id
        );
        assert_eq!(
            filter.controller,
            Some(CreatureScopeController::YouControl),
            "{}: controlled creatures",
            case.id
        );
        assert!(!filter.exclude_self, "{}: includes the source", case.id);
    }
}

#[test]
fn q169_sacrifice_land_spells_match_printed_shape() {
    for case in &NORMALS[7..10] {
        assert_identity(case);
        let f = face(case.id);
        assert!(f.keywords.is_empty(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        let [AdditionalCost::SacrificePermanent { filter }] = f.additional_costs.as_slice() else {
            panic!("{}: exactly one additional land sacrifice", case.id);
        };
        assert_eq!(filter.kind, TargetKind::AnyPermanent, "{}", case.id);
        assert_eq!(filter.controller, TargetController::You, "{}", case.id);
        assert_eq!(
            filter.permanent_types,
            [PermanentTypeFilter::Land],
            "{}",
            case.id
        );
        assert!(filter.any_of.is_none(), "{}", case.id);
    }

    let raze = face("raze");
    assert!(matches!(
        raze.spell_effect.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::AnyPermanent
            && filter.permanent_types == [PermanentTypeFilter::Land]
    ));
    let targeting = raze.targeting.as_ref().expect("Raze: one target group");
    let [group] = targeting.groups.as_slice() else {
        panic!("Raze: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(group.effect_indices, [0]);

    let rift = face("magma_rift");
    assert!(matches!(
        rift.spell_effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(5),
            target,
        }] if target.kind == TargetKind::Creature
    ));
    assert!(rift.targeting.is_none());

    let volley = face("shard_volley");
    assert!(matches!(
        volley.spell_effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(3),
            target,
        }] if target.kind == TargetKind::AnyTarget
    ));
    assert!(volley.targeting.is_none());
}

#[test]
fn q169_cards_fingerprint_match_pinned_oracle_text() {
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
