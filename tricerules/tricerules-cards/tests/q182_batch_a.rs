//! Registry conformance for the queue-v182 cohorts.
//!
//! * `q182-01-double-typecycling-creatures`: Igneous Pouncer, Pale Recluse,
//!   Sanctum Plowbeast, Valley Rannet.
//! * `q182-02-heroic-simple-extensions`: Battlewise Hoplite, Phalanx Leader,
//!   Arena Athlete, Wavecrash Triton, Tethmos High Priest.
//! * `q182-03-keyword-only-creatures`: Mirri, Cat Warrior; Stalker Hag;
//!   Rograkh, Son of Rohgahh; Azorius First-Wing; Horizon Drake;
//!   Righteous Avengers; Zodiac Rooster.
//!
//! Expected values are printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
#![allow(unused_imports)]
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, CastTriggerPlayer, CombatRestriction,
    CombatRestrictionScope, CounterKind, CreatureScopeController, EffectSubject, Evasion,
    GraveyardDestination, GraveyardFilter, GraveyardOwner, Keyword, ProtectionCardType,
    ProtectionQuality, SearchDestination, SpellEffectKind, TargetController, TargetKind,
    TargetingSourceFilter, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, AbilitySourceZone, CardDefinition, CardFace, Color, Layout,
    ManaCost,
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
        id: "igneous_pouncer",
        face_id: "igneous_pouncer",
        name: "Igneous Pouncer",
        cost: "{4}{B}{R}",
        mana_value: 6,
        colors: &[Color::Black, Color::Red],
        color_identity: &[Color::Black, Color::Red],
        supertypes: &[],
        types: &["Creature", "Elemental"],
        power: Some(5),
        toughness: Some(1),
        keywords: &[Keyword::Haste],
        triggers: 0,
        activated: 2,
        spells: 0,
        fingerprint: "8b5aac130993f897b846187bbb747db15c70c2bca42fad4bbe122972e9a70920",
    },
    NormalIdentity {
        id: "pale_recluse",
        face_id: "pale_recluse",
        name: "Pale Recluse",
        cost: "{4}{G}{W}",
        mana_value: 6,
        colors: &[Color::Green, Color::White],
        color_identity: &[Color::White, Color::Green],
        supertypes: &[],
        types: &["Creature", "Spider"],
        power: Some(4),
        toughness: Some(5),
        keywords: &[Keyword::Reach],
        triggers: 0,
        activated: 2,
        spells: 0,
        fingerprint: "a9eff1ddea407679a3e341518628f5b15dac18c4dc5fcbac974acfcf40007a35",
    },
    NormalIdentity {
        id: "sanctum_plowbeast",
        face_id: "sanctum_plowbeast",
        name: "Sanctum Plowbeast",
        cost: "{4}{W}{U}",
        mana_value: 6,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Artifact", "Creature", "Beast"],
        power: Some(3),
        toughness: Some(6),
        keywords: &[Keyword::Defender],
        triggers: 0,
        activated: 2,
        spells: 0,
        fingerprint: "61adce49b3586007f926d6c61b8f606b58353126337a4a35be2ada4d9d4e8ca2",
    },
    NormalIdentity {
        id: "valley_rannet",
        face_id: "valley_rannet",
        name: "Valley Rannet",
        cost: "{4}{R}{G}",
        mana_value: 6,
        colors: &[Color::Red, Color::Green],
        color_identity: &[Color::Red, Color::Green],
        supertypes: &[],
        types: &["Creature", "Beast"],
        power: Some(6),
        toughness: Some(3),
        keywords: &[],
        triggers: 0,
        activated: 2,
        spells: 0,
        fingerprint: "0d0a88afdaf3a392833cc9c7e8ea40378d45726b7c918d0853c7fbee39efceba",
    },
    NormalIdentity {
        id: "battlewise_hoplite",
        face_id: "battlewise_hoplite",
        name: "Battlewise Hoplite",
        cost: "{W}{U}",
        mana_value: 2,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "c7508c9acf1a0f4d5f58a63e12ef8c55fa4d31142b3996378c2475fd310b361c",
    },
    NormalIdentity {
        id: "phalanx_leader",
        face_id: "phalanx_leader",
        name: "Phalanx Leader",
        cost: "{W}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "5d82b5b5af055f06cb17c41db163003ee38c6b97c8ca814f9dccc5d248563bfa",
    },
    NormalIdentity {
        id: "arena_athlete",
        face_id: "arena_athlete",
        name: "Arena Athlete",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Human"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "a4ae0ead1895169f40b63a977aa7c6787f66753aeb45d30dacb328302dfd6e04",
    },
    NormalIdentity {
        id: "wavecrash_triton",
        face_id: "wavecrash_triton",
        name: "Wavecrash Triton",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Merfolk", "Wizard"],
        power: Some(1),
        toughness: Some(4),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "02d57181fc4ce0cb6e1a235002c0e5fc516554f12c4299f4408d5f894b0b980a",
    },
    NormalIdentity {
        id: "tethmos_high_priest",
        face_id: "tethmos_high_priest",
        name: "Tethmos High Priest",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Cat", "Cleric"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[],
        triggers: 1,
        activated: 0,
        spells: 0,
        fingerprint: "e771fd5d132d49e096d30933b4775dcde347156178832ec9dcde646c413cca94",
    },
    NormalIdentity {
        id: "mirri,_cat_warrior",
        face_id: "mirri_cat_warrior",
        name: "Mirri, Cat Warrior",
        cost: "{1}{G}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &["Legendary"],
        types: &["Creature", "Cat", "Warrior"],
        power: Some(2),
        toughness: Some(3),
        keywords: &[Keyword::FirstStrike, Keyword::Vigilance],
        triggers: 0,
        activated: 0,
        spells: 0,
        fingerprint: "882424f0f98518f248b2d9db76ef4eaf6cfcd1b49e39c7084d85d9b3b688e113",
    },
    NormalIdentity {
        id: "stalker_hag",
        face_id: "stalker_hag",
        name: "Stalker Hag",
        cost: "{B/G}{B/G}{B/G}",
        mana_value: 3,
        colors: &[Color::Black, Color::Green],
        color_identity: &[Color::Black, Color::Green],
        supertypes: &[],
        types: &["Creature", "Hag"],
        power: Some(3),
        toughness: Some(2),
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 0,
        fingerprint: "88fac40d94f02b6fb393fb70bb9f1c02cb6b1c3ba1706f8c6932a12346618616",
    },
    NormalIdentity {
        id: "rograkh,_son_of_rohgahh",
        face_id: "rograkh_son_of_rohgahh",
        name: "Rograkh, Son of Rohgahh",
        cost: "{0}",
        mana_value: 0,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &["Legendary"],
        types: &["Creature", "Kobold", "Warrior"],
        power: Some(0),
        toughness: Some(1),
        keywords: &[
            Keyword::FirstStrike,
            Keyword::Menace,
            Keyword::Trample,
            Keyword::Partner,
        ],
        triggers: 0,
        activated: 0,
        spells: 0,
        fingerprint: "729d25fef283b3165f711ae69e25b961ba1347a10559fe6d9009ae5c9fd67d2e",
    },
    NormalIdentity {
        id: "azorius_first-wing",
        face_id: "azorius_first_wing",
        name: "Azorius First-Wing",
        cost: "{W}{U}",
        mana_value: 2,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Creature", "Griffin"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Flying],
        triggers: 0,
        activated: 0,
        spells: 0,
        fingerprint: "322c850c3b4eeeb9768bf4345ab7b19e3a468a04d421dc53a3c7c8b2da6d166e",
    },
    NormalIdentity {
        id: "horizon_drake",
        face_id: "horizon_drake",
        name: "Horizon Drake",
        cost: "{1}{U}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Drake"],
        power: Some(3),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        triggers: 0,
        activated: 0,
        spells: 0,
        fingerprint: "c254e86b9e6c11520b518f02c5e9ff0df7ec92a93864094b304d762993d89685",
    },
    NormalIdentity {
        id: "righteous_avengers",
        face_id: "righteous_avengers",
        name: "Righteous Avengers",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(3),
        toughness: Some(1),
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 0,
        fingerprint: "ef95711a31cbd23570c2d0c6b122fa2f6aecb3fe0b47738b7e47438b5da89d3b",
    },
    NormalIdentity {
        id: "zodiac_rooster",
        face_id: "zodiac_rooster",
        name: "Zodiac Rooster",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Bird"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        triggers: 0,
        activated: 0,
        spells: 0,
        fingerprint: "ef95711a31cbd23570c2d0c6b122fa2f6aecb3fe0b47738b7e47438b5da89d3b",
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
        f.activated_abilities.len(),
        case.activated,
        "{}: activated ability count",
        case.id
    );
    assert_eq!(
        f.triggered_abilities.len(),
        case.triggers,
        "{}: trigger count",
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
        "{}: spell effect count",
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

#[test]
fn q182_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

struct TypecyclingShape {
    id: &'static str,
    line: u16,
    keywords: &'static [Keyword],
    subtypes: [&'static str; 2],
}

const TYPECYCLING: &[TypecyclingShape] = &[
    TypecyclingShape {
        id: "igneous_pouncer",
        line: 2,
        keywords: &[Keyword::Haste],
        subtypes: ["Swamp", "Mountain"],
    },
    TypecyclingShape {
        id: "pale_recluse",
        line: 2,
        keywords: &[Keyword::Reach],
        subtypes: ["Forest", "Plains"],
    },
    TypecyclingShape {
        id: "sanctum_plowbeast",
        line: 2,
        keywords: &[Keyword::Defender],
        subtypes: ["Plains", "Island"],
    },
    TypecyclingShape {
        id: "valley_rannet",
        line: 1,
        keywords: &[],
        subtypes: ["Mountain", "Forest"],
    },
];

#[test]
fn q182_double_typecycling_cards_match_printed_shapes() {
    for case in TYPECYCLING {
        let f = face(case.id);
        assert_eq!(f.keywords, case.keywords, "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.static_abilities.is_empty(), "{}", case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert_eq!(f.activated_abilities.len(), 2, "{}", case.id);
        for (index, subtype) in case.subtypes.iter().enumerate() {
            let ability = &f.activated_abilities[index];
            assert_eq!(
                ability.presentation,
                AbilityPresentation::OracleLines(vec![case.line]),
                "{}: shared printed cycling line",
                case.id
            );
            assert_eq!(
                ability.source_zone,
                AbilitySourceZone::Hand,
                "{}: hand-zone ability",
                case.id
            );
            assert_eq!(
                ability.costs,
                vec![AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf,],
                "{}: printed {{2}} and discard cost",
                case.id
            );
            assert!(ability.program.is_none(), "{}", case.id);
            assert!(ability.modal.is_none(), "{}", case.id);
            assert!(ability.targeting.is_none(), "{}", case.id);
            let [SpellEffectKind::SearchLibrary {
                who,
                optional,
                count,
                filter: Some(filter),
                destination,
                shuffle,
                reveal,
                ..
            }] = ability.effect.as_slice()
            else {
                panic!("{}: one library search, got {:?}", case.id, ability.effect);
            };
            assert_eq!(
                *who,
                tricerules_cards::primitives::PlayerRecipient::Controller,
                "{}",
                case.id
            );
            assert!(!optional, "{}: search optional flag is false", case.id);
            assert_eq!(*count, 1, "{}", case.id);
            assert_eq!(
                filter.required_subtypes,
                vec![(*subtype).to_string()],
                "{}: printed land subtype",
                case.id
            );
            assert_eq!(*destination, SearchDestination::Hand, "{}", case.id);
            assert!(*shuffle && *reveal, "{}", case.id);
        }
    }
}

fn assert_group(
    targeting: &Option<tricerules_cards::primitives::TargetingDef>,
    min: u32,
    max: u32,
    effect_indices: &[u32],
    prompt: &str,
    id: &str,
) {
    let targeting = targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{id}: targeting groups"));
    assert_eq!(targeting.groups.len(), 1, "{id}: one target group");
    let group = &targeting.groups[0];
    assert_eq!((group.min, group.max), (min, max), "{id}: target bounds");
    assert_eq!(group.effect_indices, effect_indices, "{id}: effect indices");
    assert_eq!(group.prompt, prompt, "{id}: target prompt");
}

fn assert_heroic_trigger(id: &str) -> &'static tricerules_cards::TriggeredAbilityDef {
    let f = face(id);
    assert!(f.activated_abilities.is_empty(), "{id}");
    assert!(f.static_abilities.is_empty(), "{id}");
    assert!(f.spell_effect.is_empty(), "{id}");
    let trigger = &f.triggered_abilities[0];
    assert_eq!(f.triggered_abilities.len(), 1, "{id}");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1]),
        "{id}: printed heroic line"
    );
    assert!(
        matches!(
            trigger.trigger,
            TriggerCondition::WheneverSelfBecomesTarget {
                source: TargetingSourceFilter::SpellCast,
                source_controller: CastTriggerPlayer::Controller,
            }
        ),
        "{id}: controller casts a spell targeting this creature"
    );
    assert!(!trigger.may, "{id}");
    assert!(trigger.intervening_if.is_none(), "{id}");
    assert!(trigger.program.is_none(), "{id}");
    assert!(trigger.modal.is_none(), "{id}");
    trigger
}

#[test]
fn q182_heroic_extensions_match_printed_shapes() {
    // Battlewise Hoplite: counter then scry, no separate target.
    let trigger = assert_heroic_trigger("battlewise_hoplite");
    assert!(trigger.targeting.is_none());
    assert!(matches!(
        trigger.effect.as_slice(),
        [
            SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: EffectSubject::Source,
            },
            SpellEffectKind::Scry {
                count: Amount::Fixed(1),
            }
        ]
    ));

    // Phalanx Leader: +1/+1 counter on each creature you control.
    let trigger = assert_heroic_trigger("phalanx_leader");
    assert!(trigger.targeting.is_none());
    let [SpellEffectKind::PutCountersAll {
        counter,
        count,
        filter,
    }] = trigger.effect.as_slice()
    else {
        panic!("phalanx_leader: PutCountersAll");
    };
    assert_eq!(*counter, CounterKind::PlusOnePlusOne);
    assert_eq!(*count, Amount::Fixed(1));
    assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
    assert!(!filter.exclude_self);

    // Arena Athlete: chosen creature an opponent controls can't block this turn.
    let trigger = assert_heroic_trigger("arena_athlete");
    assert_group(
        &trigger.targeting,
        1,
        1,
        &[0],
        "Choose target creature an opponent controls",
        "arena_athlete",
    );
    let [SpellEffectKind::ApplyCombatRestriction { scope, restriction }] =
        trigger.effect.as_slice()
    else {
        panic!("arena_athlete: ApplyCombatRestriction");
    };
    let CombatRestrictionScope::Chosen(filter) = scope else {
        panic!("arena_athlete: chosen scope");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::Opponent);
    assert_eq!(
        restriction,
        &CombatRestriction {
            cant_block: true,
            ..Default::default()
        }
    );

    // Wavecrash Triton: tap, then skip the controller's next untap step.
    let trigger = assert_heroic_trigger("wavecrash_triton");
    assert_group(
        &trigger.targeting,
        1,
        1,
        &[0, 1],
        "Choose target creature an opponent controls",
        "wavecrash_triton",
    );
    let [SpellEffectKind::Tap { subject }, SpellEffectKind::SkipNextUntap { target }] =
        trigger.effect.as_slice()
    else {
        panic!("wavecrash_triton: Tap + SkipNextUntap");
    };
    let EffectSubject::Chosen(tap_filter) = subject else {
        panic!("wavecrash_triton: chosen tap subject");
    };
    assert_eq!(tap_filter.kind, TargetKind::Creature);
    assert_eq!(tap_filter.controller, TargetController::Opponent);
    assert_eq!(target.kind, TargetKind::Creature);
    assert_eq!(target.controller, TargetController::Opponent);

    // Tethmos High Priest: return target own graveyard creature card with mana value <= 2.
    let trigger = assert_heroic_trigger("tethmos_high_priest");
    assert!(trigger.targeting.is_none());
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination,
        linked_exile_id,
        entry_modifiers,
    }] = trigger.effect.as_slice()
    else {
        panic!("tethmos_high_priest: MoveGraveyardCards");
    };
    assert_eq!(
        filter,
        &GraveyardFilter {
            excluded_objects: vec![],
            owner: GraveyardOwner::Controller,
            card: Some(tricerules_cards::primitives::ZoneCardFilter {
                card_type: Some(CardTypeFilter::Creature),
                max_mana_value: Some(2),
                ..Default::default()
            }),
            mana_value_less_than_trigger_object: false,
        }
    );
    assert_eq!(
        *destination,
        GraveyardDestination::Battlefield { tapped: false }
    );
    assert!(linked_exile_id.is_none());
    assert!(entry_modifiers.is_empty());
}

struct KeywordOnlyExpected {
    id: &'static str,
    landwalks: &'static [&'static str],
    protections: &'static [ProtectionQuality],
    color_indicator: Option<&'static [Color]>,
}

#[test]
fn q182_keyword_only_cards_match_printed_shapes() {
    let cases = [
        KeywordOnlyExpected {
            id: "mirri,_cat_warrior",
            landwalks: &["Forest"],
            protections: &[],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "stalker_hag",
            landwalks: &["Swamp", "Forest"],
            protections: &[],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "rograkh,_son_of_rohgahh",
            landwalks: &[],
            protections: &[],
            color_indicator: Some(&[Color::Red]),
        },
        KeywordOnlyExpected {
            id: "azorius_first-wing",
            landwalks: &[],
            protections: &[ProtectionQuality::CardType(ProtectionCardType::Enchantment)],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "horizon_drake",
            landwalks: &[],
            protections: &[ProtectionQuality::CardType(ProtectionCardType::Land)],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "righteous_avengers",
            landwalks: &["Plains"],
            protections: &[],
            color_indicator: None,
        },
        KeywordOnlyExpected {
            id: "zodiac_rooster",
            landwalks: &["Plains"],
            protections: &[],
            color_indicator: None,
        },
    ];
    for case in cases {
        let id = case.id;
        let f = face(id);
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert_eq!(
            f.evasions,
            case.landwalks
                .iter()
                .map(|subtype| Evasion::Landwalk {
                    land_subtype: (*subtype).to_string(),
                })
                .collect::<Vec<_>>(),
            "{id}: printed landwalks"
        );
        assert_eq!(f.protections, case.protections, "{id}: printed protections");
        assert_eq!(
            f.color_indicator.as_deref(),
            case.color_indicator,
            "{id}: printed color indicator"
        );
    }
    assert_eq!(
        face("rograkh,_son_of_rohgahh").keywords,
        [
            Keyword::FirstStrike,
            Keyword::Menace,
            Keyword::Trample,
            Keyword::Partner
        ]
    );
    assert_eq!(face("stalker_hag").mana_cost, cost("{B/G}{B/G}{B/G}"));
}

#[test]
fn q182_cards_fingerprint_match_pinned_oracle_text() {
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
