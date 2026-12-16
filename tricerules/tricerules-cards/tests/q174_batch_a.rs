//! Registry conformance for the queue-v174 cohorts.
//!
//! * `q174-01-rebound-spells`: nine Rebound instants and sorceries.
//! * `q174-02-affinity-spells`: five affinity spells and permanents.
//! * `q174-03-onna-spirit-bounce`: Haru-Onna, Kemuri-Onna, Kiri-Onna, Nikko-Onna, Yuki-Onna.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    Amount, BattlefieldPermanentFilter, CastTriggerPlayer, CohortAggregate,
    CreatureScopeController, EffectSubject, HandCardAction, HandCardChooser, PermanentTypeFilter,
    RelativePlayerSet, SpellCostModifier, SpellEffectKind, SpellKeyword, TargetController,
    TargetKind, TriggerCondition,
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
        id: "staggershock",
        face_id: "staggershock",
        name: "Staggershock",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "f63afbe5a858b4c2730c59d2bb1f97d4ebdfd1d2bce0e4fead55949ca17bf4e7",
    },
    NormalIdentity {
        id: "ojutais_breath",
        face_id: "ojutais_breath",
        name: "Ojutai's Breath",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "d8d800d2bbf01277841487b337bc5c15a6ea7c116200441fdbfa4fb13c98f43d",
    },
    NormalIdentity {
        id: "preys_vengeance",
        face_id: "preys_vengeance",
        name: "Prey's Vengeance",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "ac0a1f93c7edbad6375ed25d1e57b981a9a65193f0a7cd452730d68d7805cec9",
    },
    NormalIdentity {
        id: "trumpeting_herd",
        face_id: "trumpeting_herd",
        name: "Trumpeting Herd",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "1fbc3dbdf064b99dc97f9f354a188324e58b8f23053cdd75c7906bdf4b4bf7c9",
    },
    NormalIdentity {
        id: "virulent_swipe",
        face_id: "virulent_swipe",
        name: "Virulent Swipe",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "67ad13cc0e8ecb5628e18d622b29bd7dc4748e210217fe9af3d3845de7812d41",
    },
    NormalIdentity {
        id: "artful_maneuver",
        face_id: "artful_maneuver",
        name: "Artful Maneuver",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "ac0a1f93c7edbad6375ed25d1e57b981a9a65193f0a7cd452730d68d7805cec9",
    },
    NormalIdentity {
        id: "great_teachers_decree",
        face_id: "great_teachers_decree",
        name: "Great Teacher's Decree",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "b2d7637446398236f988544c51a8719d303230ce7aa44da843f733b0d98d439a",
    },
    NormalIdentity {
        id: "sight_beyond_sight",
        face_id: "sight_beyond_sight",
        name: "Sight Beyond Sight",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "48a8972b58f3dc7d2431c8ed14da9cc94f890b5db6621b987b38a129207bb383",
    },
    NormalIdentity {
        id: "void_squall",
        face_id: "void_squall",
        name: "Void Squall",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "051d60a5900dd9344d708df37f93b71b60de916df38aef051d683810cff47514",
    },
    NormalIdentity {
        id: "banish_to_another_universe",
        face_id: "banish_to_another_universe",
        name: "Banish to Another Universe",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "d44d6b6cf56d972eb9cbf3740ed9b2e1d5664155b3cde10be1102115334b7ca6",
    },
    NormalIdentity {
        id: "travel_the_overworld",
        face_id: "travel_the_overworld",
        name: "Travel the Overworld",
        cost: "{5}{U}{U}",
        mana_value: 7,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "be05863e67d32cd0dc7fb057afc49c07fdad566d3a760e5ac9c9330c5d4be0b4",
    },
    NormalIdentity {
        id: "voyage_home",
        face_id: "voyage_home",
        name: "Voyage Home",
        cost: "{5}{W}{U}",
        mana_value: 7,
        colors: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "d185ccd2d81dafe8dad29d0f1945e7e35b92e050c855784b2d26bb8ad74cd029",
    },
    NormalIdentity {
        id: "thought_monitor",
        face_id: "thought_monitor",
        name: "Thought Monitor",
        cost: "{6}{U}",
        mana_value: 7,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Artifact", "Creature", "Construct"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        fingerprint: "17df5c34cf08e0895c88175992bb65c7c1b797760dd5cb1f18789639d5d900ad",
    },
    NormalIdentity {
        id: "into_thin_air",
        face_id: "into_thin_air",
        name: "Into Thin Air",
        cost: "{5}{U}",
        mana_value: 6,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "6fe0a70c496e07e729324ee17dde357d4151798252e1c42d9e90bf6367c9f48b",
    },
    NormalIdentity {
        id: "haru-onna",
        face_id: "haru_onna",
        name: "Haru-Onna",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Spirit"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "19da36ee1e92447cb9fdaa34e2aac80c6920cca66476b840cdaaec556143d0c0",
    },
    NormalIdentity {
        id: "kemuri-onna",
        face_id: "kemuri_onna",
        name: "Kemuri-Onna",
        cost: "{4}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Spirit"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "f6d8624004f3ca70b44c23eeb0f7f32524740a66cd73b907ba2d8e2a16b7fc4c",
    },
    NormalIdentity {
        id: "kiri-onna",
        face_id: "kiri_onna",
        name: "Kiri-Onna",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Spirit"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "9311d53dfc868b07c816498ec3fc2d2ab5e73fc38d6a022137049db7f0399b9d",
    },
    NormalIdentity {
        id: "nikko-onna",
        face_id: "nikko_onna",
        name: "Nikko-Onna",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Spirit"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "a2b2fc54b88ae3b3f1f6235975c27a0911a616aec206a8f34a8752f2df95bc85",
    },
    NormalIdentity {
        id: "yuki-onna",
        face_id: "yuki_onna",
        name: "Yuki-Onna",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Spirit"],
        power: Some(3),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "5d32cbf9c87ba572ba78f18846bdf2592de8900a941da8222441b7252169d04c",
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
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

#[test]
fn q174_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

fn chosen_creature(subject: &EffectSubject, controller: TargetController) -> bool {
    matches!(
        subject,
        EffectSubject::Chosen(filter)
            if filter.kind == TargetKind::Creature && filter.controller == controller
    )
}

#[test]
fn q174_rebound_spells_match_printed_rebound_shapes() {
    for (id, types) in [
        ("staggershock", &["Instant"][..]),
        ("ojutais_breath", &["Instant"][..]),
        ("preys_vengeance", &["Instant"][..]),
        ("trumpeting_herd", &["Sorcery"][..]),
        ("virulent_swipe", &["Instant"][..]),
        ("artful_maneuver", &["Instant"][..]),
        ("great_teachers_decree", &["Sorcery"][..]),
        ("sight_beyond_sight", &["Sorcery"][..]),
        ("void_squall", &["Sorcery"][..]),
    ] {
        let f = face(id);
        assert_eq!(f.spell_keywords, vec![SpellKeyword::Rebound], "{id}");
        assert!(f.keywords.is_empty(), "{id}: no permanent keyword");
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            types,
            "{id}: printed spell types"
        );
        assert!(
            f.spell_program.is_none(),
            "{id}: direct legacy spell effect"
        );
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.cost_modifiers.is_empty(), "{id}");
        assert!(f.additional_costs.is_empty(), "{id}");
    }

    let staggershock = face("staggershock");
    assert!(matches!(
        staggershock.spell_effect.as_slice(),
        [SpellEffectKind::DamageTarget { amount, target }]
            if *amount == Amount::Fixed(2) && target.kind == TargetKind::AnyTarget
    ));

    let breath = face("ojutais_breath");
    assert!(matches!(
        breath.spell_effect.as_slice(),
        [SpellEffectKind::Tap { subject }, SpellEffectKind::SkipNextUntap { target }]
            if chosen_creature(subject, TargetController::Any)
                && target.kind == TargetKind::Creature
    ));
    let groups = &breath.targeting.as_ref().expect("one target group").groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0, 1]);

    for (id, power, toughness) in [("preys_vengeance", 2, 2), ("artful_maneuver", 2, 2)] {
        let f = face(id);
        assert!(
            matches!(
                f.spell_effect.as_slice(),
                [SpellEffectKind::PumpTarget { power: p, toughness: t, subject, .. }]
                    if *p == power
                        && *t == toughness
                        && chosen_creature(subject, TargetController::Any)
            ),
            "{id}: +{power}/+{toughness} target pump"
        );
        let groups = &f.targeting.as_ref().expect("one target group").groups;
        assert_eq!(groups.len(), 1);
        assert_eq!((groups[0].min, groups[0].max), (1, 1));
        assert_eq!(groups[0].effect_indices, vec![0]);
    }

    let swipe = face("virulent_swipe");
    assert!(matches!(
        swipe.spell_effect.as_slice(),
        [
            SpellEffectKind::PumpTarget { power: 2, toughness: 0, subject: pump_subject, .. },
            SpellEffectKind::GrantKeywords { subject: keyword_subject, keywords }
        ] if chosen_creature(pump_subject, TargetController::Any)
            && chosen_creature(keyword_subject, TargetController::Any)
            && keywords == &[Keyword::Deathtouch]
    ));
    let groups = &swipe.targeting.as_ref().expect("one target group").groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0, 1]);

    let decree = face("great_teachers_decree");
    assert!(matches!(
        decree.spell_effect.as_slice(),
        [SpellEffectKind::PumpAll { filter, power: 2, toughness: 1, .. }]
            if filter.controller == Some(CreatureScopeController::YouControl)
                && !filter.exclude_self
    ));

    let herd = face("trumpeting_herd");
    assert!(matches!(
        herd.spell_effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count, .. }]
            if token == "elephant_g_3_3" && *count == Amount::Fixed(1)
    ));

    let sight = face("sight_beyond_sight");
    assert!(matches!(
        sight.spell_effect.as_slice(),
        [SpellEffectKind::LookChooseToHand {
            count: 2,
            min: 1,
            max: 1,
            reveal: false,
            bottom_order: tricerules_cards::primitives::LibraryBottomOrder::Chosen,
            ..
        }]
    ));

    let squall = face("void_squall");
    assert!(matches!(
        squall.spell_effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand { subject: EffectSubject::Chosen(filter) }]
            if filter.kind == TargetKind::AnyPermanent
                && filter.excluded_permanent_types == vec![PermanentTypeFilter::Land]
    ));
    let groups = &squall.targeting.as_ref().expect("one target group").groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0]);
}

fn artifact_affinity(filter: &BattlefieldPermanentFilter) -> bool {
    filter.controllers == RelativePlayerSet::Controller
        && filter.any_of.is_none()
        && filter.matching.kind == TargetKind::AnyPermanent
        && filter.matching.permanent_types == vec![PermanentTypeFilter::Artifact]
        && filter.matching.required_subtypes.is_empty()
        && filter.matching.required_supertypes.is_empty()
}

#[test]
fn q174_affinity_cards_match_printed_cost_modifiers() {
    for id in [
        "banish_to_another_universe",
        "travel_the_overworld",
        "voyage_home",
        "thought_monitor",
        "into_thin_air",
    ] {
        assert!(face(id).spell_keywords.is_empty(), "{id}: no spell keyword");
    }

    for id in ["banish_to_another_universe", "travel_the_overworld"] {
        let f = face(id);
        assert_eq!(f.cost_modifiers.len(), 1, "{id}: one affinity modifier");
        let SpellCostModifier::BattlefieldCountGenericReduction {
            amount_per_match,
            aggregate,
            ..
        } = &f.cost_modifiers[0]
        else {
            panic!("{id}: affinity modifier");
        };
        assert_eq!(*amount_per_match, 1, "{id}");
        assert_eq!(*aggregate, CohortAggregate::Count, "{id}");
    }

    let banish = face("banish_to_another_universe");
    let SpellCostModifier::BattlefieldCountGenericReduction { filter, .. } =
        &banish.cost_modifiers[0]
    else {
        panic!("Banish: affinity modifier");
    };
    assert_eq!(filter.controllers, RelativePlayerSet::Controller);
    let branches = filter.any_of.as_ref().expect("three historic branches");
    assert_eq!(branches.len(), 3);
    assert!(branches.iter().all(|branch| {
        branch.controllers == RelativePlayerSet::Controller
            && branch.any_of.is_none()
            && branch.matching.kind == TargetKind::AnyPermanent
    }));
    assert_eq!(
        branches[0].matching.permanent_types,
        vec![PermanentTypeFilter::Artifact]
    );
    assert_eq!(
        branches[1].matching.required_supertypes,
        vec!["Legendary".to_string()]
    );
    assert_eq!(
        branches[2].matching.required_subtypes,
        vec!["Saga".to_string()]
    );
    assert_eq!(banish.triggered_abilities.len(), 1);
    let trigger = &banish.triggered_abilities[0];
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::ExileUntilSourceLeaves { target }]
            if target.kind == TargetKind::AnyPermanent
                && target.controller == TargetController::Opponent
                && target.excluded_permanent_types == vec![PermanentTypeFilter::Land]
    ));

    let travel = face("travel_the_overworld");
    let SpellCostModifier::BattlefieldCountGenericReduction { filter, .. } =
        &travel.cost_modifiers[0]
    else {
        panic!("Travel: affinity modifier");
    };
    assert_eq!(filter.controllers, RelativePlayerSet::Controller);
    assert!(filter.any_of.is_none());
    assert_eq!(filter.matching.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.matching.required_subtypes, vec!["Town".to_string()]);
    assert!(matches!(
        travel.spell_effect.as_slice(),
        [SpellEffectKind::Draw { count, .. }] if *count == Amount::Fixed(4)
    ));

    for id in ["voyage_home", "thought_monitor", "into_thin_air"] {
        let f = face(id);
        assert_eq!(f.cost_modifiers.len(), 1, "{id}");
        let SpellCostModifier::BattlefieldCountGenericReduction { filter, .. } =
            &f.cost_modifiers[0]
        else {
            panic!("{id}: artifact affinity modifier");
        };
        assert!(artifact_affinity(filter), "{id}: artifact affinity filter");
    }

    let voyage = face("voyage_home");
    assert!(matches!(
        voyage.spell_effect.as_slice(),
        [
            SpellEffectKind::Draw { count, .. },
            SpellEffectKind::GainLife { amount, .. }
        ] if *count == Amount::Fixed(3) && *amount == Amount::Fixed(3)
    ));

    let monitor = face("thought_monitor");
    assert_eq!(monitor.keywords, vec![Keyword::Flying]);
    assert_eq!(monitor.triggered_abilities.len(), 1);
    assert_eq!(
        monitor.triggered_abilities[0].trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        monitor.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::Draw { count, .. }] if *count == Amount::Fixed(2)
    ));

    let air = face("into_thin_air");
    assert!(matches!(
        air.spell_effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand { subject: EffectSubject::Chosen(filter) }]
            if filter.kind == TargetKind::AnyPermanent
                && filter.permanent_types == vec![PermanentTypeFilter::Artifact]
    ));
    let groups = &air.targeting.as_ref().expect("one target group").groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, vec![0]);
}

fn chosen_filter_has_kind(subject: &EffectSubject, kind: TargetKind) -> bool {
    matches!(subject, EffectSubject::Chosen(filter) if filter.kind == kind)
}

fn assert_spirit_or_arcane_trigger(trigger: &TriggerCondition, id: &str) {
    let TriggerCondition::WheneverPlayerCastsSpell { caster, filter, .. } = trigger else {
        panic!("{id}: Spirit or Arcane cast trigger");
    };
    assert_eq!(*caster, CastTriggerPlayer::Controller);
    let branches = filter.any_of.as_ref().expect("Spirit and Arcane branches");
    assert_eq!(branches.len(), 2, "{id}");
    assert_eq!(
        branches[0].required_subtypes,
        vec!["Spirit".to_string()],
        "{id}"
    );
    assert_eq!(
        branches[1].required_subtypes,
        vec!["Arcane".to_string()],
        "{id}"
    );
    assert!(branches.iter().all(|branch| branch.card_type.is_none()));
}

#[test]
fn q174_onnas_match_printed_etb_and_cast_triggers() {
    for (id, etb_kind) in [
        ("haru-onna", "draw"),
        ("kemuri-onna", "discard"),
        ("kiri-onna", "bounce"),
        ("nikko-onna", "destroy_enchantment"),
        ("yuki-onna", "destroy_artifact"),
    ] {
        let f = face(id);
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            ["Creature", "Spirit"],
            "{id}"
        );
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.spell_keywords.is_empty(), "{id}");
        assert!(f.cost_modifiers.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        assert_eq!(f.triggered_abilities.len(), 2, "{id}");
        let etb = &f.triggered_abilities[0];
        assert_eq!(
            etb.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert!(!etb.may, "{id}: ETB is mandatory");
        match etb_kind {
            "draw" => {
                assert!(matches!(
                    etb.effect.as_slice(),
                    [SpellEffectKind::Draw { count, .. }] if *count == Amount::Fixed(1)
                ));
                assert!(etb.targeting.is_none(), "{id}: draw does not target");
            }
            "discard" => {
                assert!(matches!(
                    etb.effect.as_slice(),
                    [SpellEffectKind::ChooseHandCards {
                        action: HandCardAction::Discard,
                        count: 1,
                        target,
                        chooser: HandCardChooser::AffectedPlayer,
                        ..
                    }] if target.kind == TargetKind::AnyPlayer
                ));
                let groups = &etb.targeting.as_ref().expect("target player group").groups;
                assert_eq!(groups.len(), 1);
                assert_eq!((groups[0].min, groups[0].max), (1, 1));
                assert_eq!(groups[0].effect_indices, vec![0]);
            }
            "bounce" => {
                assert!(matches!(
                    etb.effect.as_slice(),
                    [SpellEffectKind::ReturnToOwnersHand { subject }]
                        if chosen_filter_has_kind(subject, TargetKind::Creature)
                ));
                let groups = &etb
                    .targeting
                    .as_ref()
                    .expect("target creature group")
                    .groups;
                assert_eq!(groups.len(), 1);
                assert_eq!((groups[0].min, groups[0].max), (1, 1));
                assert_eq!(groups[0].effect_indices, vec![0]);
            }
            "destroy_enchantment" | "destroy_artifact" => {
                let expected = if etb_kind == "destroy_enchantment" {
                    PermanentTypeFilter::Enchantment
                } else {
                    PermanentTypeFilter::Artifact
                };
                assert!(matches!(
                    etb.effect.as_slice(),
                    [SpellEffectKind::Destroy { subject: EffectSubject::Chosen(filter) }]
                        if filter.kind == TargetKind::AnyPermanent
                            && filter.permanent_types == vec![expected]
                ));
                let groups = &etb
                    .targeting
                    .as_ref()
                    .expect("target permanent group")
                    .groups;
                assert_eq!(groups.len(), 1);
                assert_eq!((groups[0].min, groups[0].max), (1, 1));
                assert_eq!(groups[0].effect_indices, vec![0]);
            }
            other => panic!("unknown etb kind {other}"),
        }

        let cast = &f.triggered_abilities[1];
        assert_spirit_or_arcane_trigger(&cast.trigger, id);
        assert!(cast.may, "{id}: may return itself");
        assert!(
            cast.targeting.is_none(),
            "{id}: self return is not targeted"
        );
        assert!(matches!(
            cast.effect.as_slice(),
            [SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Source
            }]
        ));
    }
}

#[test]
fn q174_cards_fingerprint_match_pinned_oracle_text() {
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
