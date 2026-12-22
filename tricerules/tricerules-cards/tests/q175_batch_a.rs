//! Registry conformance and typed-shape checks for the queue-v175 cohorts.
//!
//! * `q175-01-alliance-payoffs`: Attended Socialite, Witty Roastmaster, Raphael, Tough Turtle,
//!   Elegant Entourage, Devilish Valet.
//! * `q175-02-expend-payoffs`: Junkblade Bruiser, Roughshod Duo, Brambleguard Veteran.
//! * `q175-03-sneak-creatures`: Raphael, the Nightwatcher; Oroku Saki, Shredder Rising;
//!   Leonardo, Cutting Edge; Elektra, Daughter of the Hand; Splinter, Hamato Yoshi.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    Amount, CastTriggerPlayer, CombatRole, CounterKind, CreatureScopeController, EffectSubject,
    LifeAmount, PermanentTypeFilter, PlayerRecipient, PowerToughnessCharacteristic, PtScaleBasis,
    SpellEffectKind, StaticAbilityDef, TargetController, TargetKind, TriggerCondition,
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
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "attended_socialite",
        face_id: "attended_socialite",
        name: "Attended Socialite",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Elf", "Druid"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "85b5796576e55016a0a9d194d9baa30e612fc681a82ea83fbf02c9e39613ae9b",
    },
    NormalIdentity {
        id: "witty_roastmaster",
        face_id: "witty_roastmaster",
        name: "Witty Roastmaster",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Devil", "Citizen"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "aefcfb55afd7676ca7228134ec3a177aa5327ddc5218c45d8b719db933ec4406",
    },
    NormalIdentity {
        id: "raphael,_tough_turtle",
        face_id: "raphael_tough_turtle",
        name: "Raphael, Tough Turtle",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        supertypes: &["Legendary"],
        types: &["Creature", "Mutant", "Ninja", "Turtle"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "91c20695e716f3f77ae569d0c19cd9e6f61847a1772e21d77463c141aa960155",
    },
    NormalIdentity {
        id: "elegant_entourage",
        face_id: "elegant_entourage",
        name: "Elegant Entourage",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Elf", "Druid"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "e9bce85a19231717cfdd1a22c1ebaa6549be312ce49158e2fe3236f5cbe76c45",
    },
    NormalIdentity {
        id: "devilish_valet",
        face_id: "devilish_valet",
        name: "Devilish Valet",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Devil", "Warrior"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[Keyword::Trample, Keyword::Haste],
        fingerprint: "ceedd2be4f7f6ccbf9bb66e7c0fd0884878cd74fc8c9855ab81e3046ce554688",
    },
    NormalIdentity {
        id: "junkblade_bruiser",
        face_id: "junkblade_bruiser",
        name: "Junkblade Bruiser",
        cost: "{3}{R/G}{R/G}",
        mana_value: 5,
        colors: &[Color::Red, Color::Green],
        supertypes: &[],
        types: &["Creature", "Raccoon", "Berserker"],
        power: Some(4),
        toughness: Some(5),
        keywords: &[Keyword::Trample],
        fingerprint: "36d33ff1f80ccfbce9038f595aaf37b82e59157d232b0bdb03f2c81a2fcc6cb2",
    },
    NormalIdentity {
        id: "roughshod_duo",
        face_id: "roughshod_duo",
        name: "Roughshod Duo",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Mouse", "Raccoon"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[Keyword::Trample],
        fingerprint: "34dcbd601f510a68112ba18809db6a76d28aa4c36f39c61ba4fedbd3486f28db",
    },
    NormalIdentity {
        id: "brambleguard_veteran",
        face_id: "brambleguard_veteran",
        name: "Brambleguard Veteran",
        cost: "{1}{G}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Raccoon", "Warrior"],
        power: Some(3),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "b23b64fbbbd5819a72bd2c3eceaa7f9079794c741e531e589c726a589184bedc",
    },
    NormalIdentity {
        id: "raphael,_the_nightwatcher",
        face_id: "raphael_the_nightwatcher",
        name: "Raphael, the Nightwatcher",
        cost: "{2}{R}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        supertypes: &["Legendary"],
        types: &["Creature", "Mutant", "Ninja", "Turtle"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "a94c6f7c508bf6d710c495c2cd1887ff6680e69cbfefd14c981e31de230ccaaf",
    },
    NormalIdentity {
        id: "oroku_saki,_shredder_rising",
        face_id: "oroku_saki_shredder_rising",
        name: "Oroku Saki, Shredder Rising",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        supertypes: &["Legendary"],
        types: &["Creature", "Human", "Ninja"],
        power: Some(3),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "5ea2982b966ef62ca85ae709325c382c75bf5b7029240d53631d70500dc94f20",
    },
    NormalIdentity {
        id: "leonardo,_cutting_edge",
        face_id: "leonardo_cutting_edge",
        name: "Leonardo, Cutting Edge",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        supertypes: &["Legendary"],
        types: &["Creature", "Mutant", "Ninja", "Turtle"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Lifelink],
        fingerprint: "09d6f108bf46585efce48b734f0af0eeb937ef571dde1f4faac7bf442c9a8040",
    },
    NormalIdentity {
        id: "elektra,_daughter_of_the_hand",
        face_id: "elektra_daughter_of_the_hand",
        name: "Elektra, Daughter of the Hand",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        supertypes: &["Legendary"],
        types: &["Creature", "Human", "Ninja", "Villain"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "8906d78b0e0220533d1c7a781470465ba8bfd1c773503e53a409b2f4637ca3c6",
    },
    NormalIdentity {
        id: "splinter,_hamato_yoshi",
        face_id: "splinter_hamato_yoshi",
        name: "Splinter, Hamato Yoshi",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        supertypes: &["Legendary"],
        types: &["Creature", "Mutant", "Ninja", "Rat"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[Keyword::Menace],
        fingerprint: "de548d556c78504412351b4adc4a6c8a988ea5ce65f1de1bc234e90bea1554d7",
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
        card.color_identity().as_slice(),
        case.colors,
        "{}: color identity",
        case.id
    );
    assert_eq!(
        f.supertypes.iter().map(String::as_str).collect::<Vec<_>>(),
        case.supertypes,
        "{}: printed supertypes",
        case.id
    );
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
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert!(f.spell_keywords.is_empty(), "{}: no spell keyword", case.id);
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

#[test]
fn q175_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q175_cards_fingerprint_match_pinned_oracle_text() {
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

fn alliance_trigger(ability: &tricerules_cards::primitives::TriggeredAbilityDef) {
    let TriggerCondition::WheneverPermanentEntersBattlefield {
        controller, filter, ..
    } = &ability.trigger
    else {
        panic!("expected another-creature-enters Alliance trigger");
    };
    assert_eq!(*controller, CastTriggerPlayer::Controller);
    assert_eq!(
        filter.permanent_type,
        Some(PermanentTypeFilter::Creature),
        "creature entry filter"
    );
    assert!(filter.exclude_source, "Alliance excludes the source itself");
    assert!(filter.required_subtypes.is_empty());
    assert!(ability.targeting.is_none() || !ability.effect.is_empty());
    assert!(!ability.may);
}

#[test]
fn q175_alliance_cards_match_printed_triggers_and_effects() {
    for (id, line) in [
        ("attended_socialite", 1u16),
        ("witty_roastmaster", 1),
        ("raphael,_tough_turtle", 1),
        ("elegant_entourage", 1),
        ("devilish_valet", 2),
    ] {
        let f = face(id);
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert_eq!(f.triggered_abilities.len(), 1, "{id}");
        let ability = &f.triggered_abilities[0];
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed Alliance line"
        );
        alliance_trigger(ability);
    }

    let attended = face("attended_socialite");
    assert!(matches!(
        attended.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    assert!(attended.triggered_abilities[0].targeting.is_none());

    let witty = face("witty_roastmaster");
    assert!(matches!(
        witty.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::DamagePlayer {
            amount: Amount::Fixed(1),
            who: PlayerRecipient::EachOpponent,
        }]
    ));
    assert!(witty.triggered_abilities[0].targeting.is_none());

    let raphael = face("raphael,_tough_turtle");
    assert!(matches!(
        raphael.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::DamageTarget { amount: Amount::Fixed(1), target }]
            if target.kind == TargetKind::OpponentPlayer
                && target.controller == TargetController::Any
    ));
    let groups = &raphael.triggered_abilities[0]
        .targeting
        .as_ref()
        .expect("one opponent target group")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0]);

    let entourage = face("elegant_entourage");
    let ability = &entourage.triggered_abilities[0];
    assert_eq!(ability.effect.len(), 2);
    assert!(matches!(
        &ability.effect[0],
        SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            subject: EffectSubject::Chosen(filter),
            ..
        } if filter.kind == TargetKind::Creature
            && filter.controller == TargetController::Any
            && !filter.excluded_objects.is_empty()
    ));
    assert!(matches!(
        &ability.effect[1],
        SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Chosen(filter),
            keywords,
        } if filter.kind == TargetKind::Creature
            && filter.controller == TargetController::Any
            && !filter.excluded_objects.is_empty()
            && keywords == &[Keyword::Trample]
    ));
    let groups = &ability
        .targeting
        .as_ref()
        .expect("one creature target")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0, 1]);

    let valet = face("devilish_valet");
    assert_eq!(valet.keywords, vec![Keyword::Trample, Keyword::Haste]);
    assert!(matches!(
        &valet.triggered_abilities[0].effect[0],
        SpellEffectKind::PumpTarget {
            power: 0,
            toughness: 0,
            scale: Some(scale),
            subject: EffectSubject::Source,
            ..
        } if scale.basis == PtScaleBasis::Subject(PowerToughnessCharacteristic::Power)
            && scale.power_per_unit == 1
            && scale.toughness_per_unit == 0
    ));
    assert!(valet.triggered_abilities[0].targeting.is_none());
}

#[test]
fn q175_expend_cards_match_printed_triggers_and_effects() {
    for (id, line) in [
        ("junkblade_bruiser", 2u16),
        ("roughshod_duo", 2),
        ("brambleguard_veteran", 1),
    ] {
        let f = face(id);
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert_eq!(f.triggered_abilities.len(), 1, "{id}");
        let ability = &f.triggered_abilities[0];
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed expend line"
        );
        let TriggerCondition::WheneverPlayerExpendsMana { player, amount } = &ability.trigger
        else {
            panic!("{id}: expected WheneverPlayerExpendsMana");
        };
        assert_eq!(*player, CastTriggerPlayer::Controller);
        assert_eq!(*amount, 4, "{id}");
        assert!(!ability.may);
    }

    let bruiser = face("junkblade_bruiser");
    assert_eq!(bruiser.keywords, vec![Keyword::Trample]);
    assert!(matches!(
        bruiser.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 1,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    assert!(bruiser.triggered_abilities[0].targeting.is_none());

    let duo = face("roughshod_duo");
    assert_eq!(duo.keywords, vec![Keyword::Trample]);
    let ability = &duo.triggered_abilities[0];
    assert_eq!(ability.effect.len(), 2);
    assert!(matches!(
        &ability.effect[0],
        SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 1,
            subject: EffectSubject::Chosen(filter),
            ..
        } if filter.kind == TargetKind::Creature && filter.controller == TargetController::You
    ));
    assert!(matches!(
        &ability.effect[1],
        SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Chosen(filter),
            keywords,
        } if filter.kind == TargetKind::Creature
            && filter.controller == TargetController::You
            && keywords == &[Keyword::Trample]
    ));
    let groups = &ability
        .targeting
        .as_ref()
        .expect("one controlled target")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0, 1]);

    let veteran = face("brambleguard_veteran");
    assert!(veteran.keywords.is_empty());
    let ability = &veteran.triggered_abilities[0];
    assert_eq!(ability.effect.len(), 2);
    assert!(matches!(
        &ability.effect[0],
        SpellEffectKind::PumpAll { filter, power: 1, toughness: 1, .. }
            if filter.controller == Some(CreatureScopeController::YouControl)
                && !filter.exclude_self
                && filter.matching.kind == TargetKind::Creature
                && filter.matching.required_subtypes == vec!["Raccoon".to_string()]
    ));
    assert!(matches!(
        &ability.effect[1],
        SpellEffectKind::GrantKeywordsAll { filter, keywords }
            if filter.controller == Some(CreatureScopeController::YouControl)
                && !filter.exclude_self
                && filter.matching.kind == TargetKind::Creature
                && filter.matching.required_subtypes == vec!["Raccoon".to_string()]
                && keywords == &[Keyword::Vigilance]
    ));
    assert!(ability.targeting.is_none());
}

#[test]
fn q175_sneak_cards_match_printed_costs_and_abilities() {
    for (id, sneak) in [
        ("raphael,_the_nightwatcher", "{1}{R}{R}"),
        ("oroku_saki,_shredder_rising", "{1}{B}"),
        ("leonardo,_cutting_edge", "{W}"),
        ("elektra,_daughter_of_the_hand", "{1}{B}{B}"),
        ("splinter,_hamato_yoshi", "{B}"),
    ] {
        let f = face(id);
        assert_eq!(f.sneak_cost, Some(cost(sneak)), "{id}: printed sneak cost");
        assert!(!definition(id).primary_face().supertypes.is_empty(), "{id}");
    }

    let raphael = face("raphael,_the_nightwatcher");
    assert!(raphael.triggered_abilities.is_empty());
    assert_eq!(raphael.static_abilities.len(), 1);
    assert!(matches!(
        &raphael.static_abilities[0].definition,
        StaticAbilityDef::AnthemKeyword { filter, keyword: Keyword::DoubleStrike, .. }
            if filter.controller == Some(CreatureScopeController::YouControl)
                && !filter.exclude_self
                && filter.matching.kind == TargetKind::Creature
                && filter.matching.combat_role == Some(CombatRole::Attacking)
    ));

    let saki = face("oroku_saki,_shredder_rising");
    assert!(saki.static_abilities.is_empty());
    assert_eq!(saki.triggered_abilities.len(), 1);
    assert_eq!(
        saki.triggered_abilities[0].trigger,
        TriggerCondition::WheneverSelfDealsCombatDamageToPlayer
    );
    assert_eq!(
        saki.triggered_abilities[0].presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        saki.triggered_abilities[0].effect.as_slice(),
        [
            SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            },
            SpellEffectKind::LoseLife {
                amount: LifeAmount::Fixed(1),
                ..
            }
        ]
    ));

    let leonardo = face("leonardo,_cutting_edge");
    assert_eq!(leonardo.keywords, vec![Keyword::Lifelink]);
    assert_eq!(leonardo.triggered_abilities.len(), 1);
    assert_eq!(
        leonardo.triggered_abilities[0].trigger,
        TriggerCondition::WheneverPlayerGainsLife {
            player: CastTriggerPlayer::Controller,
            first_during_your_turn: false,
        }
    );
    assert_eq!(
        leonardo.triggered_abilities[0].presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert!(matches!(
        leonardo.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));

    let elektra = face("elektra,_daughter_of_the_hand");
    assert!(elektra.static_abilities.is_empty());
    assert_eq!(elektra.triggered_abilities.len(), 1);
    assert_eq!(
        elektra.triggered_abilities[0].trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        elektra.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::Destroy { subject: EffectSubject::Chosen(filter) }]
            if filter.kind == TargetKind::Creature
                && filter.controller == TargetController::Opponent
                && filter.power == Some(tricerules_cards::primitives::PowerComparison::AtMost(3))
    ));
    let groups = &elektra.triggered_abilities[0]
        .targeting
        .as_ref()
        .expect("one restricted target")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0]);

    let splinter = face("splinter,_hamato_yoshi");
    assert_eq!(splinter.keywords, vec![Keyword::Menace]);
    assert!(splinter.triggered_abilities.is_empty());
    assert_eq!(splinter.static_abilities.len(), 1);
    assert!(matches!(
        &splinter.static_abilities[0].definition,
        StaticAbilityDef::AnthemPt {
            filter,
            delta_power: 1,
            delta_toughness: 1,
            ..
        } if filter.controller == Some(CreatureScopeController::YouControl)
            && filter.exclude_self
            && filter.matching.kind == TargetKind::Creature
            && filter.matching.required_subtypes == vec!["Ninja".to_string()]
    ));
}
