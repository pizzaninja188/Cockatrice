//! Registry conformance for the queue-v204 three-family batch.
//!
//! * `q204-01-aura-return-restrictions`: Auras with one attached combat restriction/modifier
//!   and one battlefield-to-graveyard self-return trigger.
//! * `q204-02-self-activated-modifiers`: creatures with self-only activated pump/keyword/return
//!   abilities, including one once-per-turn limit.
//! * `q204-03-activated-surveil-permanents`: permanents with activated surveil abilities and
//!   their exact printed costs/riders.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, ActivationLimit, Cohort, CohortAggregate, CountExpression, EffectSubject,
    EventZone, GameCondition, Keyword, LibraryPartitionKind, PermanentTypeFilter,
    RelativePlayerSet, SpellEffectKind, StaticAbilityDef, TargetController, TargetKind,
    TargetObjectExclusion, TriggerCondition, TriggeredCardDestination, TriggeredCardReference,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost,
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
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "cessation",
        face_id: "cessation",
        name: "Cessation",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "8b74b0470005675fb0df0cd0e7d9e481f57b025a549ee3ab25f376091bd5573d",
    },
    NormalIdentity {
        id: "sluggishness",
        face_id: "sluggishness",
        name: "Sluggishness",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "b58ec7e8a8582935de5f18ca10ba67bf737766d0ad52cae862e18cd0ed2a0f24",
    },
    NormalIdentity {
        id: "undying_rage",
        face_id: "undying_rage",
        name: "Undying Rage",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Enchantment", "Aura"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "e3488d2e8f6d30dabc4a78c792f4a2aa4263f9049645662d79913e95c890ccf9",
    },
    NormalIdentity {
        id: "blighted_bat",
        face_id: "blighted_bat",
        name: "Blighted Bat",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Zombie", "Bat"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "f92caa12795f7011b161f11824ac03d73979a5a702a0e42bf6b48cc6e73f25f2",
    },
    NormalIdentity {
        id: "shriekdiver",
        face_id: "shriekdiver",
        name: "Shriekdiver",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Zombie", "Bird", "Warrior"],
        power: Some(2),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        fingerprint: "f92caa12795f7011b161f11824ac03d73979a5a702a0e42bf6b48cc6e73f25f2",
    },
    NormalIdentity {
        id: "serpentine_kavu",
        face_id: "serpentine_kavu",
        name: "Serpentine Kavu",
        cost: "{4}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        color_identity: &[Color::Red, Color::Green],
        supertypes: &[],
        types: &["Creature", "Kavu"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "0205f491e7daa6e6e2ea0f3700c47b8c7c8c94379409e1ee7a20bac0fb8f0b5d",
    },
    NormalIdentity {
        id: "skyship_stalker",
        face_id: "skyship_stalker",
        name: "Skyship Stalker",
        cost: "{2}{R}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Cat", "Dragon"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        fingerprint: "2ff5e8d0b47f5a70fcc73b8920f3989feefab61a776e3d7719d183d3653db7f3",
    },
    NormalIdentity {
        id: "savage_knuckleblade",
        face_id: "savage_knuckleblade",
        name: "Savage Knuckleblade",
        cost: "{G}{U}{R}",
        mana_value: 3,
        colors: &[Color::Green, Color::Blue, Color::Red],
        color_identity: &[Color::Blue, Color::Red, Color::Green],
        supertypes: &[],
        types: &["Creature", "Ogre", "Warrior"],
        power: Some(4),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "c06fd0d0fefc5a2348e43915c8a9501781fbb6f3b71fa5af918cc78793a2fd3a",
    },
    NormalIdentity {
        id: "rummaging_wizard",
        face_id: "rummaging_wizard",
        name: "Rummaging Wizard",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "4684cceacc557f3d2875cf91c71f99e695db0eceae2b1a0947b9bc98fb7ff35e",
    },
    NormalIdentity {
        id: "house_guildmage",
        face_id: "house_guildmage",
        name: "House Guildmage",
        cost: "{U}{B}",
        mana_value: 2,
        colors: &[Color::Blue, Color::Black],
        color_identity: &[Color::Blue, Color::Black],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "508b8eeb1a01da89cecb2cd9aa33687b330a6f02b02e41d2cb3724f234e2ea53",
    },
    NormalIdentity {
        id: "lunatic_pandora",
        face_id: "lunatic_pandora",
        name: "Lunatic Pandora",
        cost: "{1}",
        mana_value: 1,
        colors: &[],
        color_identity: &[],
        supertypes: &["Legendary"],
        types: &["Artifact"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "ee29ac4028adf9ee818ef4b93802a8b6954ae76f8b81719b4072ecd6d89d70cb",
    },
    NormalIdentity {
        id: "dvana_tendi,_optimistic_ensign",
        face_id: "dvana_tendi_optimistic_ensign",
        name: "D'Vana Tendi, Optimistic Ensign",
        cost: "{1}{G/U}{G/U}",
        mana_value: 3,
        colors: &[Color::Green, Color::Blue],
        color_identity: &[Color::Blue, Color::Green],
        supertypes: &["Legendary"],
        types: &["Creature", "Orion", "Scientist"],
        power: Some(2),
        toughness: Some(4),
        keywords: &[],
        fingerprint: "99df2879107cf7b9b46c0a8d168fee3f7c738ef45d6ca340f582f3126f304419",
    },
    NormalIdentity {
        id: "coastal_bulwark",
        face_id: "coastal_bulwark",
        name: "Coastal Bulwark",
        cost: "{2}",
        mana_value: 2,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact", "Creature", "Wall"],
        power: Some(1),
        toughness: Some(3),
        keywords: &[Keyword::Defender],
        fingerprint: "565a8e3086336a3bfbd99c2adabbd3c6a60123424377a49eabc91bb52fe6ae37",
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
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name",
        case.id
    );
}

#[test]
fn q204_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q204_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        assert_eq!(rows.len(), 1, "{}: one fingerprint row", case.id);
        let row = &rows[0];
        assert_eq!(row.len(), 5, "{}: fingerprint row shape", case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(
            row[4], case.fingerprint,
            "{}: pinned Oracle fingerprint",
            case.id
        );
    }
}

struct AuraShape {
    id: &'static str,
    delta_power: i32,
    delta_toughness: i32,
    cant_attack: bool,
    cant_block: bool,
}

const AURA_SHAPES: &[AuraShape] = &[
    AuraShape {
        id: "cessation",
        delta_power: 0,
        delta_toughness: 0,
        cant_attack: true,
        cant_block: false,
    },
    AuraShape {
        id: "sluggishness",
        delta_power: 0,
        delta_toughness: 0,
        cant_attack: false,
        cant_block: true,
    },
    AuraShape {
        id: "undying_rage",
        delta_power: 2,
        delta_toughness: 2,
        cant_attack: false,
        cant_block: true,
    },
];

#[test]
fn q204_aura_return_restrictions_match_printed_shapes() {
    for case in AURA_SHAPES {
        let f = face(case.id);
        assert!(f.keywords.is_empty(), "{}", case.id);
        assert!(f.activated_abilities.is_empty(), "{}", case.id);
        assert!(f.supertypes.is_empty(), "{}", case.id);
        assert!(
            matches!(
                f.spell_effect.as_slice(),
                [SpellEffectKind::AuraAttach { target }] if target.kind == TargetKind::Creature
            ),
            "{}: Aura attach targets a creature",
            case.id
        );
        let [static_ability] = f.static_abilities.as_slice() else {
            panic!("{}: one static ability", case.id);
        };
        assert_eq!(static_ability.ability_id.as_str(), "static_01");
        assert_eq!(
            static_ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{}: modifier line",
            case.id
        );
        let StaticAbilityDef::AttachedModifier {
            restriction,
            delta_power,
            delta_toughness,
            keywords,
            ..
        } = &static_ability.definition
        else {
            panic!("{}: attached modifier", case.id);
        };
        assert_eq!(restriction.cant_attack, case.cant_attack, "{}", case.id);
        assert_eq!(restriction.cant_block, case.cant_block, "{}", case.id);
        assert_eq!(
            (*delta_power, *delta_toughness),
            (case.delta_power, case.delta_toughness),
            "{}: printed P/T delta",
            case.id
        );
        assert!(keywords.is_empty(), "{}", case.id);

        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{}: one self-return trigger", case.id);
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01");
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![3]),
            "{}: return trigger line",
            case.id
        );
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WhenSelfDies,
            "{}",
            case.id
        );
        assert!(!trigger.may && trigger.targeting.is_none());
        let [SpellEffectKind::ReturnTriggeredCard {
            reference,
            from,
            destination,
            ..
        }] = trigger.effect.as_slice()
        else {
            panic!("{}: self-return effect", case.id);
        };
        assert_eq!(
            *reference,
            TriggeredCardReference::AbilitySource,
            "{}",
            case.id
        );
        assert_eq!(from.as_slice(), [EventZone::Graveyard], "{}", case.id);
        assert_eq!(*destination, TriggeredCardDestination::Hand, "{}", case.id);
    }
}

fn assert_activated(
    ability: &tricerules_cards::ActivatedAbilityDef,
    id: &str,
    line: u16,
    label: &str,
) {
    assert_eq!(ability.ability_id.as_str(), id, "{label}");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{label}: presentation line"
    );
    assert!(ability.conditions.is_empty(), "{label}");
}

#[test]
fn q204_self_activated_modifiers_match_printed_shapes() {
    // Blighted Bat and Shriekdiver: Flying; {1}: This creature gains haste until end of turn.
    for id in ["blighted_bat", "shriekdiver"] {
        let f = face(id);
        assert_eq!(f.keywords, [Keyword::Flying], "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_activated(ability, "activated_01", 2, id);
        assert_eq!(ability.activation_limit, None, "{id}");
        assert!(ability.targeting.is_none(), "{id}");
        assert_eq!(ability.costs, [AbilityCost::Mana(cost("{1}"))], "{id}");
        let [SpellEffectKind::GrantKeywords { subject, keywords }] = ability.effect.as_slice()
        else {
            panic!("{id}: haste grant");
        };
        assert_eq!(*subject, EffectSubject::Source, "{id}");
        assert_eq!(keywords.as_slice(), [Keyword::Haste], "{id}");
    }

    // Serpentine Kavu: {R}: This creature gains haste until end of turn.
    let kavu = face("serpentine_kavu");
    assert!(kavu.keywords.is_empty());
    assert!(kavu.static_abilities.is_empty());
    assert!(kavu.triggered_abilities.is_empty());
    assert!(kavu.spell_effect.is_empty());
    let [ability] = kavu.activated_abilities.as_slice() else {
        panic!("serpentine_kavu: one activated ability");
    };
    assert_activated(ability, "activated_01", 1, "serpentine_kavu");
    assert_eq!(ability.activation_limit, None);
    assert!(ability.targeting.is_none());
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{R}"))]);
    let [SpellEffectKind::GrantKeywords { subject, keywords }] = ability.effect.as_slice() else {
        panic!("serpentine_kavu: haste grant");
    };
    assert_eq!(*subject, EffectSubject::Source);
    assert_eq!(keywords.as_slice(), [Keyword::Haste]);

    // Skyship Stalker: Flying; three independent {R} abilities: +1/+0, first strike, haste.
    let skyship = face("skyship_stalker");
    assert_eq!(skyship.keywords, [Keyword::Flying]);
    assert!(skyship.static_abilities.is_empty());
    assert!(skyship.triggered_abilities.is_empty());
    assert!(skyship.spell_effect.is_empty());
    let abilities = &skyship.activated_abilities;
    assert_eq!(abilities.len(), 3);
    for (index, ability) in abilities.iter().enumerate() {
        let id = format!("activated_0{}", index + 1);
        assert_activated(ability, &id, (index + 2) as u16, "skyship_stalker");
        assert_eq!(ability.activation_limit, None, "skyship {id}");
        assert!(ability.targeting.is_none(), "skyship {id}");
        assert_eq!(
            ability.costs,
            [AbilityCost::Mana(cost("{R}"))],
            "skyship {id}"
        );
    }
    assert!(
        matches!(
            abilities[0].effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 0,
                scale: None,
                subject: EffectSubject::Source,
            }]
        ),
        "skyship_stalker: +1/+0 pump"
    );
    assert!(
        matches!(
            abilities[1].effect.as_slice(),
            [SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Source,
                keywords,
            }] if keywords == &[Keyword::FirstStrike]
        ),
        "skyship_stalker: first strike"
    );
    assert!(
        matches!(
            abilities[2].effect.as_slice(),
            [SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Source,
                keywords,
            }] if keywords == &[Keyword::Haste]
        ),
        "skyship_stalker: haste"
    );

    // Savage Knuckleblade: once-per-turn +2/+2, self-bounce to owner's hand, haste.
    let savage = face("savage_knuckleblade");
    assert!(savage.keywords.is_empty());
    assert!(savage.static_abilities.is_empty());
    assert!(savage.triggered_abilities.is_empty());
    assert!(savage.spell_effect.is_empty());
    let abilities = &savage.activated_abilities;
    assert_eq!(abilities.len(), 3);
    assert_activated(&abilities[0], "activated_01", 1, "savage_knuckleblade pump");
    assert!(abilities[0].targeting.is_none());
    assert_eq!(abilities[0].costs, [AbilityCost::Mana(cost("{2}{G}"))]);
    assert_eq!(
        abilities[0].activation_limit,
        Some(ActivationLimit::PerTurn { max_activations: 1 })
    );
    assert!(
        matches!(
            abilities[0].effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 2,
                toughness: 2,
                scale: None,
                subject: EffectSubject::Source,
            }]
        ),
        "savage_knuckleblade: +2/+2 pump"
    );
    assert_activated(
        &abilities[1],
        "activated_02",
        2,
        "savage_knuckleblade bounce",
    );
    assert!(abilities[1].targeting.is_none());
    assert_eq!(abilities[1].activation_limit, None);
    assert_eq!(abilities[1].costs, [AbilityCost::Mana(cost("{2}{U}"))]);
    assert!(
        matches!(
            abilities[1].effect.as_slice(),
            [SpellEffectKind::ReturnToOwnersHand {
                subject: EffectSubject::Source,
            }]
        ),
        "savage_knuckleblade: self-bounce"
    );
    assert_activated(
        &abilities[2],
        "activated_03",
        3,
        "savage_knuckleblade haste",
    );
    assert!(abilities[2].targeting.is_none());
    assert_eq!(abilities[2].activation_limit, None);
    assert_eq!(abilities[2].costs, [AbilityCost::Mana(cost("{R}"))]);
    assert!(
        matches!(
            abilities[2].effect.as_slice(),
            [SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Source,
                keywords,
            }] if keywords == &[Keyword::Haste]
        ),
        "savage_knuckleblade: haste"
    );
}

fn assert_single_target_group(
    ability: &tricerules_cards::ActivatedAbilityDef,
    prompt: &str,
    label: &str,
) {
    let targeting = ability
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{label}: targeting"));
    assert_eq!(targeting.groups.len(), 1, "{label}");
    let group = &targeting.groups[0];
    assert_eq!((group.min, group.max), (1, 1), "{label}");
    assert_eq!(group.prompt, prompt, "{label}");
    assert_eq!(group.effect_indices, [0], "{label}");
}

fn assert_surveil(effect: &SpellEffectKind, count: u32, label: &str) {
    assert!(
        matches!(
            effect,
            SpellEffectKind::LibraryPartition {
                count: actual_count,
                top_min: 0,
                top_max: None,
                kind: LibraryPartitionKind::Surveil,
            } if *actual_count == count
        ),
        "{label}: Surveil {count}"
    );
}

#[test]
fn q204_activated_surveil_permanents_match_printed_shapes() {
    // Rummaging Wizard: {2}{U}: Surveil 1.
    let wizard = face("rummaging_wizard");
    assert!(wizard.keywords.is_empty());
    assert!(wizard.static_abilities.is_empty());
    assert!(wizard.triggered_abilities.is_empty());
    let [ability] = wizard.activated_abilities.as_slice() else {
        panic!("rummaging_wizard: one ability");
    };
    assert_activated(ability, "activated_01", 1, "rummaging_wizard");
    assert_eq!(ability.costs, [AbilityCost::Mana(cost("{2}{U}"))]);
    assert!(ability.targeting.is_none());
    assert_eq!(ability.activation_limit, None);
    let [effect] = ability.effect.as_slice() else {
        panic!("rummaging_wizard: one effect");
    };
    assert_surveil(effect, 1, "rummaging_wizard");

    // House Guildmage: {1}{U},{T}: target creature skips next untap; {2}{B},{T}: Surveil 2.
    let mage = face("house_guildmage");
    assert!(mage.keywords.is_empty());
    assert!(mage.static_abilities.is_empty());
    assert!(mage.triggered_abilities.is_empty());
    assert_eq!(mage.activated_abilities.len(), 2);
    let first = &mage.activated_abilities[0];
    assert_activated(first, "activated_01", 1, "house_guildmage first");
    assert_eq!(
        first.costs,
        [AbilityCost::Mana(cost("{1}{U}")), AbilityCost::Tap]
    );
    assert_eq!(first.activation_limit, None);
    assert_single_target_group(first, "Choose target creature", "house_guildmage first");
    assert!(
        matches!(
            first.effect.as_slice(),
            [SpellEffectKind::SkipNextUntap { target }]
                if target.kind == TargetKind::Creature
                    && target.controller == TargetController::Any
        ),
        "house_guildmage: skip next untap for target creature"
    );
    let second = &mage.activated_abilities[1];
    assert_activated(second, "activated_02", 2, "house_guildmage second");
    assert_eq!(
        second.costs,
        [AbilityCost::Mana(cost("{2}{B}")), AbilityCost::Tap]
    );
    assert_eq!(second.activation_limit, None);
    assert!(second.targeting.is_none());
    let [effect] = second.effect.as_slice() else {
        panic!("house_guildmage second: one effect");
    };
    assert_surveil(effect, 2, "house_guildmage second");

    // Lunatic Pandora: {2},{T}: Surveil 1; {6},{T},Sacrifice: Destroy target nonland permanent.
    let pandora = face("lunatic_pandora");
    assert!(pandora.keywords.is_empty());
    assert!(pandora.static_abilities.is_empty());
    assert!(pandora.triggered_abilities.is_empty());
    assert_eq!(pandora.activated_abilities.len(), 2);
    let first = &pandora.activated_abilities[0];
    assert_activated(first, "activated_01", 1, "lunatic_pandora first");
    assert_eq!(
        first.costs,
        [AbilityCost::Mana(cost("{2}")), AbilityCost::Tap]
    );
    assert!(first.targeting.is_none());
    let [effect] = first.effect.as_slice() else {
        panic!("lunatic_pandora first: one effect");
    };
    assert_surveil(effect, 1, "lunatic_pandora first");
    let second = &pandora.activated_abilities[1];
    assert_activated(second, "activated_02", 2, "lunatic_pandora second");
    assert_eq!(
        second.costs,
        [
            AbilityCost::Mana(cost("{6}")),
            AbilityCost::Tap,
            AbilityCost::SacrificeSelf,
        ]
    );
    assert_single_target_group(
        second,
        "Choose target nonland permanent",
        "lunatic_pandora second",
    );
    assert!(
        matches!(
            second.effect.as_slice(),
            [SpellEffectKind::Destroy { subject: EffectSubject::Chosen(filter) }]
                if filter.kind == TargetKind::AnyPermanent
                    && filter.excluded_permanent_types == [PermanentTypeFilter::Land]
        ),
        "lunatic_pandora: destroy target nonland permanent"
    );

    // D'Vana Tendi: {T}: Untap another target permanent; {3}: Surveil 1.
    let dvana = face("dvana_tendi,_optimistic_ensign");
    assert!(dvana.keywords.is_empty());
    assert!(dvana.static_abilities.is_empty());
    assert!(dvana.triggered_abilities.is_empty());
    assert_eq!(dvana.activated_abilities.len(), 2);
    let first = &dvana.activated_abilities[0];
    assert_activated(first, "activated_01", 1, "dvana first");
    assert_eq!(first.costs, [AbilityCost::Tap]);
    assert_eq!(first.activation_limit, None);
    assert_single_target_group(first, "Choose another target permanent", "dvana first");
    assert!(
        matches!(
            first.effect.as_slice(),
            [SpellEffectKind::Untap { subject: EffectSubject::Chosen(filter) }]
                if filter.kind == TargetKind::AnyPermanent
                    && filter.excluded_objects == [TargetObjectExclusion::Source]
        ),
        "dvana: untap another target permanent"
    );
    let second = &dvana.activated_abilities[1];
    assert_activated(second, "activated_02", 2, "dvana second");
    assert_eq!(second.costs, [AbilityCost::Mana(cost("{3}"))]);
    assert_eq!(second.activation_limit, None);
    assert!(second.targeting.is_none());
    let [effect] = second.effect.as_slice() else {
        panic!("dvana second: one effect");
    };
    assert_surveil(effect, 1, "dvana second");

    // Coastal Bulwark: Defender; +2/+0 while you control an Island; {2},{T}: Surveil 1.
    let bulwark = face("coastal_bulwark");
    assert_eq!(bulwark.keywords, [Keyword::Defender]);
    assert!(bulwark.triggered_abilities.is_empty());
    let [static_ability] = bulwark.static_abilities.as_slice() else {
        panic!("coastal_bulwark: one static ability");
    };
    assert_eq!(static_ability.ability_id.as_str(), "static_01");
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    let StaticAbilityDef::ConditionalSelfModifier {
        condition,
        delta_power,
        delta_toughness,
        keywords,
        ..
    } = &static_ability.definition
    else {
        panic!("coastal_bulwark: conditional self modifier");
    };
    assert_eq!((*delta_power, *delta_toughness), (2, 0));
    assert!(keywords.is_empty());
    let GameCondition::Quantity {
        count:
            CountExpression::Cohort {
                cohort: Cohort::Battlefield(filter),
                aggregate: CohortAggregate::Count,
            },
        min,
        max,
    } = condition
    else {
        panic!("coastal_bulwark: battlefield aggregate condition");
    };
    assert_eq!((*min, *max), (Some(1), None));
    assert_eq!(filter.controllers, RelativePlayerSet::Controller);
    assert_eq!(filter.matching.kind, TargetKind::AnyPermanent);
    assert_eq!(filter.matching.permanent_types, [PermanentTypeFilter::Land]);
    assert_eq!(
        filter
            .matching
            .required_subtypes
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Island"]
    );
    let [ability] = bulwark.activated_abilities.as_slice() else {
        panic!("coastal_bulwark: one activated ability");
    };
    assert_activated(ability, "activated_01", 3, "coastal_bulwark");
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(cost("{2}")), AbilityCost::Tap]
    );
    assert!(ability.targeting.is_none());
    assert_eq!(ability.activation_limit, None);
    let [effect] = ability.effect.as_slice() else {
        panic!("coastal_bulwark: one effect");
    };
    assert_surveil(effect, 1, "coastal_bulwark");
}
