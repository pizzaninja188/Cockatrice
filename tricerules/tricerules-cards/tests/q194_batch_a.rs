#![allow(unused_imports)]
//! Registry conformance for the queue-v194 three-family batch:
//!
//! * `q194-01-protection-activated`: Apostle of Purifying Light, Stromgald Crusader,
//!   White Shield Crusader, Withered Wretch.
//! * `q194-02-self-modify-creatures`: Duergar Cave-Guard, Pavel Maliki, Rakshasa
//!   Deathdealer, Trestle Troll, Truefire Paladin.
//! * `q194-03-mana-ability-compositions`: Blood Celebrant, Crystal Vein, Fire Sprites,
//!   Goldhound, Skyshroud Elf.
//!
//! Every name, cost, type line, color, mana value, body and fingerprint below is printed data
//! from the pinned Scryfall bulk or printed Oracle text, never a value read back from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, EffectSubject, GraveyardDestination,
    GraveyardOwner, Keyword, PlayerRecipient, ProtectionQuality, SpellEffectKind, TargetKind,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Layout, ManaCost,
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
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    protections: &'static [ProtectionQuality],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "apostle_of_purifying_light",
        face_id: "apostle_of_purifying_light",
        name: "Apostle of Purifying Light",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Human", "Cleric"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        protections: &[ProtectionQuality::Color(Color::Black)],
        fingerprint: "db2c7471bfa79752f2505b6bf482c0bbe93a4501f3598ef97bc5656135e13dbd",
    },
    NormalIdentity {
        id: "stromgald_crusader",
        face_id: "stromgald_crusader",
        name: "Stromgald Crusader",
        cost: "{B}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Zombie", "Knight"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        protections: &[ProtectionQuality::Color(Color::White)],
        fingerprint: "c2aa982ea4038178df7dc2b5a9978be4f2fe8ee088ba36053d5637df5f06a63e",
    },
    NormalIdentity {
        id: "white_shield_crusader",
        face_id: "white_shield_crusader",
        name: "White Shield Crusader",
        cost: "{W}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        types: &["Creature", "Human", "Knight"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(1),
        keywords: &[],
        protections: &[ProtectionQuality::Color(Color::Black)],
        fingerprint: "b122dbd27a5c8017b086b1dbed7a941f57e38394b19b5f7ddc480484f5afc850",
    },
    NormalIdentity {
        id: "withered_wretch",
        face_id: "withered_wretch",
        name: "Withered Wretch",
        cost: "{B}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Zombie", "Cleric"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        protections: &[],
        fingerprint: "971f6329b49edabab2b232377848651d4a816022e6598fd34a8ea5ff429216b3",
    },
    NormalIdentity {
        id: "duergar_cave-guard",
        face_id: "duergar_cave_guard",
        name: "Duergar Cave-Guard",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        color_identity: &[Color::White, Color::Red],
        types: &["Creature", "Dwarf", "Warrior"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(3),
        keywords: &[Keyword::Wither],
        protections: &[],
        fingerprint: "4a6d4046a72f0137bb0f99f04ffab0d51efc602903f47c0d620c70845128637b",
    },
    NormalIdentity {
        id: "pavel_maliki",
        face_id: "pavel_maliki",
        name: "Pavel Maliki",
        cost: "{4}{B}{R}",
        mana_value: 6,
        colors: &[Color::Black, Color::Red],
        color_identity: &[Color::Black, Color::Red],
        types: &["Creature", "Human"],
        supertypes: &["Legendary"],
        power: Some(5),
        toughness: Some(3),
        keywords: &[],
        protections: &[],
        fingerprint: "55f54d716c13185b786a29beb26464b4388c46276cfe4fe95121555716b5c437",
    },
    NormalIdentity {
        id: "rakshasa_deathdealer",
        face_id: "rakshasa_deathdealer",
        name: "Rakshasa Deathdealer",
        cost: "{B}{G}",
        mana_value: 2,
        colors: &[Color::Black, Color::Green],
        color_identity: &[Color::Black, Color::Green],
        types: &["Creature", "Demon"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        protections: &[],
        fingerprint: "40dc3f714e7974ee927dfa61508ea587f763d735b3ec6d6437b402939598866b",
    },
    NormalIdentity {
        id: "trestle_troll",
        face_id: "trestle_troll",
        name: "Trestle Troll",
        cost: "{1}{B}{G}",
        mana_value: 3,
        colors: &[Color::Black, Color::Green],
        color_identity: &[Color::Black, Color::Green],
        types: &["Creature", "Troll"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(4),
        keywords: &[Keyword::Defender, Keyword::Reach],
        protections: &[],
        fingerprint: "670c61c1700e221890ba715a50fd4b9edbfdda49d3b87b437b5d39c7fb3be189",
    },
    NormalIdentity {
        id: "truefire_paladin",
        face_id: "truefire_paladin",
        name: "Truefire Paladin",
        cost: "{R}{W}",
        mana_value: 2,
        colors: &[Color::Red, Color::White],
        color_identity: &[Color::White, Color::Red],
        types: &["Creature", "Human", "Knight"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        keywords: &[Keyword::Vigilance],
        protections: &[],
        fingerprint: "3f5024835ff98088c2cafe07100424bb94deccd3cc913cfa6a173cdc32722c3c",
    },
    NormalIdentity {
        id: "blood_celebrant",
        face_id: "blood_celebrant",
        name: "Blood Celebrant",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        types: &["Creature", "Human", "Cleric"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        protections: &[],
        fingerprint: "e0febe2fd6a18a9fe3cb602e1620c7ecac19ae33dc50d209fc5f8765b2822601",
    },
    NormalIdentity {
        id: "crystal_vein",
        face_id: "crystal_vein",
        name: "Crystal Vein",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[],
        types: &["Land"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        protections: &[],
        fingerprint: "5b4b599eb55433f534f756b6070acf041d123bd546d5ee955e30414809d267bc",
    },
    NormalIdentity {
        id: "fire_sprites",
        face_id: "fire_sprites",
        name: "Fire Sprites",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Red, Color::Green],
        types: &["Creature", "Faerie"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Flying],
        protections: &[],
        fingerprint: "d3ed8c73c519366131d9a346ce8cfa5f7ecf9e1a6e0cddd5060cb328fddc2344",
    },
    NormalIdentity {
        id: "goldhound",
        face_id: "goldhound",
        name: "Goldhound",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        types: &["Artifact", "Creature", "Treasure", "Dog"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::FirstStrike, Keyword::Menace],
        protections: &[],
        fingerprint: "7272a3356f1f572ba10d282367bcc5d41234aa5f9226cd3d7444051157094990",
    },
    NormalIdentity {
        id: "skyshroud_elf",
        face_id: "skyshroud_elf",
        name: "Skyshroud Elf",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::White, Color::Red, Color::Green],
        types: &["Creature", "Elf", "Druid"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        protections: &[],
        fingerprint: "ed572f4676a08d82c25d512064f5a133927c24dcbc2439ff52af270fca8a2b69",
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
        card.color_identity().as_slice(),
        case.color_identity,
        "{}: color identity",
        case.id
    );
    assert_eq!(f.supertypes, case.supertypes, "{}: supertypes", case.id);
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: types",
        case.id
    );
    assert_eq!(f.power, case.power, "{}: power", case.id);
    assert_eq!(f.toughness, case.toughness, "{}: toughness", case.id);
    assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
    assert_eq!(
        f.protections.as_slice(),
        case.protections,
        "{}: protection qualities",
        case.id
    );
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

fn assert_mana_cost_with(actual: &AbilityCost, expected: &str, id: &str) {
    match actual {
        AbilityCost::Mana(mana) => assert_eq!(mana.to_string(), expected, "{id}"),
        other => panic!("{id}: expected mana cost, got {other:?}"),
    }
}

fn produce_options(effect: &SpellEffectKind) -> Vec<(u32, u32, u32, u32, u32, u32)> {
    let SpellEffectKind::ProduceMana { options, .. } = effect else {
        panic!("expected ProduceMana, got {effect:?}");
    };
    options
        .iter()
        .map(|o| (o.w, o.u, o.b, o.r, o.g, o.c))
        .collect()
}

#[test]
fn q194_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q194_protection_activated_shapes() {
    // Apostle of Purifying Light: protection from black and {2}: exile target graveyard card.
    let apostle = face("apostle_of_purifying_light");
    assert_eq!(
        apostle.protections,
        [ProtectionQuality::Color(Color::Black)]
    );
    assert!(apostle.keywords.is_empty());
    assert!(apostle.spell_effect.is_empty() && apostle.spell_program.is_none());
    assert!(apostle.static_abilities.is_empty() && apostle.triggered_abilities.is_empty());
    let [ability] = apostle.activated_abilities.as_slice() else {
        panic!("apostle: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield);
    assert_eq!(ability.timing, ActivationTiming::Normal);
    assert_eq!(ability.costs.len(), 1);
    assert_mana_cost_with(&ability.costs[0], "{2}", "apostle");
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination,
        linked_exile_id,
        entry_modifiers,
    }] = ability.effect.as_slice()
    else {
        panic!("apostle: graveyard exile effect");
    };
    assert_eq!(filter.owner, GraveyardOwner::AnyPlayer);
    assert!(filter.card.is_none() && filter.excluded_objects.is_empty());
    assert_eq!(*destination, GraveyardDestination::Exile);
    assert!(linked_exile_id.is_none() && entry_modifiers.is_empty());
    let targeting = ability.targeting.as_ref().expect("graveyard target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(targeting.groups[0].effect_indices, [0]);
    assert_eq!(
        targeting.groups[0].prompt,
        "Choose target card in a graveyard"
    );
    assert!(ability.program.is_none());

    // Withered Wretch: {1}: exile target card from a graveyard.
    let wretch = face("withered_wretch");
    assert!(wretch.keywords.is_empty() && wretch.protections.is_empty());
    assert!(wretch.spell_effect.is_empty() && wretch.static_abilities.is_empty());
    let [ability] = wretch.activated_abilities.as_slice() else {
        panic!("wretch: one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield);
    assert_eq!(ability.timing, ActivationTiming::Normal);
    assert_eq!(ability.costs.len(), 1);
    assert_mana_cost_with(&ability.costs[0], "{1}", "wretch");
    let [SpellEffectKind::MoveGraveyardCards {
        filter,
        destination,
        ..
    }] = ability.effect.as_slice()
    else {
        panic!("wretch: graveyard exile effect");
    };
    assert_eq!(filter.owner, GraveyardOwner::AnyPlayer);
    assert!(filter.card.is_none());
    assert_eq!(*destination, GraveyardDestination::Exile);
    let targeting = ability.targeting.as_ref().expect("graveyard target group");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (1, 1));
    assert_eq!(
        targeting.groups[0].prompt,
        "Choose target card in a graveyard"
    );
    assert!(ability.program.is_none());

    // Stromgald Crusader / White Shield Crusader: color protection, flying grant, pump.
    for (id, protection, fly_cost, pump_cost) in [
        ("stromgald_crusader", Color::White, "{B}", "{B}{B}"),
        ("white_shield_crusader", Color::Black, "{W}", "{W}{W}"),
    ] {
        let f = face(id);
        assert_eq!(f.protections, [ProtectionQuality::Color(protection)]);
        assert!(f.keywords.is_empty() && f.spell_effect.is_empty());
        let [fly, pump] = f.activated_abilities.as_slice() else {
            panic!("{id}: two activated abilities");
        };
        assert_eq!(fly.presentation, AbilityPresentation::OracleLines(vec![2]));
        assert_eq!(fly.costs.len(), 1);
        assert_mana_cost_with(&fly.costs[0], fly_cost, id);
        assert!(matches!(
            fly.effect.as_slice(),
            [SpellEffectKind::GrantKeywords {
                subject: EffectSubject::Source,
                keywords,
            }] if keywords == &vec![Keyword::Flying]
        ));
        assert!(fly.targeting.is_none() && fly.program.is_none());
        assert_eq!(pump.presentation, AbilityPresentation::OracleLines(vec![3]));
        assert_eq!(pump.costs.len(), 1);
        assert_mana_cost_with(&pump.costs[0], pump_cost, id);
        assert!(matches!(
            pump.effect.as_slice(),
            [SpellEffectKind::PumpTarget {
                power: 1,
                toughness: 0,
                subject: EffectSubject::Source,
                ..
            }]
        ));
        assert!(pump.targeting.is_none() && pump.program.is_none());
    }
}

#[test]
fn q194_self_modify_shapes() {
    // Duergar Cave-Guard: Wither plus {R/W} +1/+0.
    let duergar = face("duergar_cave-guard");
    assert_eq!(duergar.keywords, [Keyword::Wither]);
    assert!(duergar.spell_effect.is_empty() && duergar.static_abilities.is_empty());
    let [ability] = duergar.activated_abilities.as_slice() else {
        panic!("duergar: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs.len(), 1);
    assert_mana_cost_with(&ability.costs[0], "{R/W}", "duergar");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Pavel Maliki: Legendary plus {B}{R} +1/+0.
    let pavel = face("pavel_maliki");
    assert_eq!(
        pavel
            .supertypes
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Legendary"]
    );
    assert!(pavel.keywords.is_empty() && pavel.spell_effect.is_empty());
    let [ability] = pavel.activated_abilities.as_slice() else {
        panic!("pavel: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.costs.len(), 1);
    assert_mana_cost_with(&ability.costs[0], "{B}{R}", "pavel");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Rakshasa Deathdealer: {B}{G} +2/+2 and {B}{G} regenerate.
    let rakshasa = face("rakshasa_deathdealer");
    assert!(rakshasa.keywords.is_empty() && rakshasa.protections.is_empty());
    let [pump, regenerate] = rakshasa.activated_abilities.as_slice() else {
        panic!("rakshasa: two activated abilities");
    };
    assert_eq!(pump.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(pump.costs.len(), 1);
    assert_mana_cost_with(&pump.costs[0], "{B}{G}", "rakshasa");
    assert!(matches!(
        pump.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 2,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    assert_eq!(
        regenerate.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(regenerate.costs.len(), 1);
    assert_mana_cost_with(&regenerate.costs[0], "{B}{G}", "rakshasa");
    assert!(matches!(
        regenerate.effect.as_slice(),
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::Source,
        }]
    ));
    assert!(pump.targeting.is_none() && regenerate.targeting.is_none());

    // Trestle Troll: Defender, Reach, and {1}{B}{G} regenerate.
    let troll = face("trestle_troll");
    assert_eq!(troll.keywords, [Keyword::Defender, Keyword::Reach]);
    let [ability] = troll.activated_abilities.as_slice() else {
        panic!("troll: one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(ability.costs.len(), 1);
    assert_mana_cost_with(&ability.costs[0], "{1}{B}{G}", "troll");
    assert!(matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::Source,
        }]
    ));
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Truefire Paladin: Vigilance, {R}{W} +2/+0, {R}{W} first strike.
    let paladin = face("truefire_paladin");
    assert_eq!(paladin.keywords, [Keyword::Vigilance]);
    let [pump, first_strike] = paladin.activated_abilities.as_slice() else {
        panic!("paladin: two activated abilities");
    };
    assert_eq!(pump.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(pump.costs.len(), 1);
    assert_mana_cost_with(&pump.costs[0], "{R}{W}", "paladin");
    assert!(matches!(
        pump.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 2,
            toughness: 0,
            subject: EffectSubject::Source,
            ..
        }]
    ));
    assert_eq!(
        first_strike.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(first_strike.costs.len(), 1);
    assert_mana_cost_with(&first_strike.costs[0], "{R}{W}", "paladin");
    assert!(matches!(
        first_strike.effect.as_slice(),
        [SpellEffectKind::GrantKeywords {
            subject: EffectSubject::Source,
            keywords,
        }] if keywords == &vec![Keyword::FirstStrike]
    ));
    assert!(pump.targeting.is_none() && first_strike.targeting.is_none());
}

#[test]
fn q194_mana_ability_shapes() {
    // Blood Celebrant: {B}, Pay 1 life: Add one mana of any color.
    let celebrant = face("blood_celebrant");
    assert!(celebrant.keywords.is_empty() && celebrant.spell_effect.is_empty());
    let [ability] = celebrant.activated_abilities.as_slice() else {
        panic!("celebrant: one mana ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.costs.len(), 2);
    assert_mana_cost_with(&ability.costs[0], "{B}", "celebrant");
    assert_eq!(ability.costs[1], AbilityCost::PayLife { amount: 1 });
    assert_eq!(
        produce_options(&ability.effect[0]),
        vec![
            (1, 0, 0, 0, 0, 0),
            (0, 1, 0, 0, 0, 0),
            (0, 0, 1, 0, 0, 0),
            (0, 0, 0, 1, 0, 0),
            (0, 0, 0, 0, 1, 0),
        ]
    );
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Crystal Vein: {T}: Add {C}; {T}, Sacrifice this land: Add {C}{C}.
    let vein = face("crystal_vein");
    assert_eq!(
        vein.types.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Land"]
    );
    assert!(vein.keywords.is_empty() && vein.mana_cost.is_empty());
    let [colorless, two] = vein.activated_abilities.as_slice() else {
        panic!("crystal_vein: two land mana abilities");
    };
    assert_eq!(
        colorless.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(colorless.costs, [AbilityCost::Tap]);
    assert_eq!(
        produce_options(&colorless.effect[0]),
        vec![(0, 0, 0, 0, 0, 1)]
    );
    assert_eq!(two.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(two.costs, [AbilityCost::Tap, AbilityCost::SacrificeSelf]);
    assert_eq!(produce_options(&two.effect[0]), vec![(0, 0, 0, 0, 0, 2)]);
    assert!(colorless.targeting.is_none() && two.targeting.is_none());

    // Fire Sprites: Flying and {G}, {T}: Add {R}.
    let sprites = face("fire_sprites");
    assert_eq!(sprites.keywords, [Keyword::Flying]);
    let [ability] = sprites.activated_abilities.as_slice() else {
        panic!("fire_sprites: one mana ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(ability.costs.len(), 2);
    assert_mana_cost_with(&ability.costs[0], "{G}", "fire_sprites");
    assert_eq!(ability.costs[1], AbilityCost::Tap);
    assert_eq!(
        produce_options(&ability.effect[0]),
        vec![(0, 0, 0, 1, 0, 0)]
    );
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Goldhound: First strike, Menace, {T}, Sacrifice this creature: Add one mana of any color.
    let goldhound = face("goldhound");
    assert_eq!(goldhound.keywords, [Keyword::FirstStrike, Keyword::Menace]);
    assert_eq!(
        goldhound
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Artifact", "Creature", "Treasure", "Dog"]
    );
    let [ability] = goldhound.activated_abilities.as_slice() else {
        panic!("goldhound: one mana ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        ability.costs,
        [AbilityCost::Tap, AbilityCost::SacrificeSelf]
    );
    assert_eq!(
        produce_options(&ability.effect[0]),
        vec![
            (1, 0, 0, 0, 0, 0),
            (0, 1, 0, 0, 0, 0),
            (0, 0, 1, 0, 0, 0),
            (0, 0, 0, 1, 0, 0),
            (0, 0, 0, 0, 1, 0),
        ]
    );
    assert!(ability.targeting.is_none() && ability.program.is_none());

    // Skyshroud Elf: {T}: Add {G} and {1}: Add {R} or {W}.
    let elf = face("skyshroud_elf");
    assert!(elf.keywords.is_empty() && elf.spell_effect.is_empty());
    let [green, choice] = elf.activated_abilities.as_slice() else {
        panic!("skyshroud_elf: two mana abilities");
    };
    assert_eq!(
        green.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(green.costs, [AbilityCost::Tap]);
    assert_eq!(produce_options(&green.effect[0]), vec![(0, 0, 0, 0, 1, 0)]);
    assert_eq!(
        choice.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(choice.costs.len(), 1);
    assert_mana_cost_with(&choice.costs[0], "{1}", "skyshroud_elf");
    assert_eq!(
        produce_options(&choice.effect[0]),
        vec![(0, 0, 0, 1, 0, 0), (1, 0, 0, 0, 0, 0)]
    );
    assert!(green.targeting.is_none() && choice.targeting.is_none());
}

#[test]
fn q194_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let row = fingerprint_row(case.id);
        assert_eq!(row[0], case.id, "{}: card id", case.id);
        assert_eq!(row[1], case.name, "{}: card name", case.id);
        assert_eq!(row[2], case.face_id, "{}: face id", case.id);
        assert_eq!(row[3], case.name, "{}: face name", case.id);
        assert_eq!(row[4], case.fingerprint, "{}: pinned fingerprint", case.id);
    }
}
