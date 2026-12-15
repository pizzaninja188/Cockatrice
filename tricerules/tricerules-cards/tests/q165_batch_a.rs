//! Registry conformance for the queue-v165 cohorts.
//!
//! * `q165-01-shrink-compositions`: Agony Warp, Ichor Slick, Blight Grenade.
//! * `q165-02-counter-entry-creatures`: Krakilin, Spiteful Squad, Suntouched Myr.
//! * `q165-03-static-only-creatures`: Icehide Golem, Yargle, Inkwell Leviathan,
//!   Melira's Keepers, Graceful Adept.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CountExpression, CounterKind,
    CounterPlacementAffected, CounterSnapshotSource, CreatureScopeFilter, EffectSubject, Evasion,
    MaximumHandSizeRule, ObjectFilter, RelativePlayerSet, SpellEffectKind, StaticAbilityDef,
    TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost};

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
        id: "agony_warp",
        face_id: "agony_warp",
        name: "Agony Warp",
        cost: "{U}{B}",
        mana_value: 2,
        colors: &[Color::Blue, Color::Black],
        color_identity: &[Color::Blue, Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "1456637001852a3b2aa44db8b74a2c73b3c9c48ff1cbe43abb4abe223d340acf",
    },
    NormalIdentity {
        id: "ichor_slick",
        face_id: "ichor_slick",
        name: "Ichor Slick",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "e27866c7450a22b893411318d67d6fb49e3b1c1e2a82dd36b064932147250012",
    },
    NormalIdentity {
        id: "blight_grenade",
        face_id: "blight_grenade",
        name: "Blight Grenade",
        cost: "{4}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "16244583bbcfe4cd75709dab3234ad10931ea919eeeb1e1ae3d21202f03304c6",
    },
    NormalIdentity {
        id: "krakilin",
        face_id: "krakilin",
        name: "Krakilin",
        cost: "{X}{G}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Beast"],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "3f2ee7d388993e61c8be314acff20f9cf76129b56f67b360706e37a16834d575",
    },
    NormalIdentity {
        id: "spiteful_squad",
        face_id: "spiteful_squad",
        name: "Spiteful Squad",
        cost: "{2}{W}{B}",
        mana_value: 4,
        colors: &[Color::White, Color::Black],
        color_identity: &[Color::White, Color::Black],
        supertypes: &[],
        types: &["Creature", "Human", "Warlock"],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "fe32f27a389e7877925d036ee74a2bca9c657a0388dcbb8d2719f06726b0284d",
    },
    NormalIdentity {
        id: "suntouched_myr",
        face_id: "suntouched_myr",
        name: "Suntouched Myr",
        cost: "{3}",
        mana_value: 3,
        colors: &[],
        color_identity: &[],
        supertypes: &[],
        types: &["Artifact", "Creature", "Myr"],
        power: Some(0),
        toughness: Some(0),
        fingerprint: "281b1907b9edf556b4c1f4a4d94386f1b215ad24cecfa3f1978a49992124fddd",
    },
    NormalIdentity {
        id: "icehide_golem",
        face_id: "icehide_golem",
        name: "Icehide Golem",
        cost: "{S}",
        mana_value: 1,
        colors: &[],
        color_identity: &[],
        supertypes: &["Snow"],
        types: &["Artifact", "Creature", "Golem"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "f21a349d0debe6477bcebb1969f3eb465ad4fb3e52e32f483b2dd24c1bb1d92c",
    },
    NormalIdentity {
        id: "yargle,_goliath_of_otaria",
        face_id: "yargle_goliath_of_otaria",
        name: "Yargle, Goliath of Otaria",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &["Legendary"],
        types: &["Creature", "Frog", "Spirit"],
        power: Some(3),
        toughness: Some(9),
        fingerprint: "",
    },
    NormalIdentity {
        id: "inkwell_leviathan",
        face_id: "inkwell_leviathan",
        name: "Inkwell Leviathan",
        cost: "{7}{U}{U}",
        mana_value: 9,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Artifact", "Creature", "Leviathan"],
        power: Some(7),
        toughness: Some(11),
        fingerprint: "2c232b09d1d35ad3b558e90a58a4c2f972f0f5b9882ad76b35cd3820c5612b2c",
    },
    NormalIdentity {
        id: "meliras_keepers",
        face_id: "meliras_keepers",
        name: "Melira's Keepers",
        cost: "{4}{G}",
        mana_value: 5,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Human", "Warrior"],
        power: Some(4),
        toughness: Some(4),
        fingerprint: "9375e25068b11df3b2a8c78970fd25bc6bb3b2d2d86c874799d9f2a8dea2655f",
    },
    NormalIdentity {
        id: "graceful_adept",
        face_id: "graceful_adept",
        name: "Graceful Adept",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "3e8ec77233a81ecc949cbebfbc1157c952a3e4fa0a8de0a1a6c4ef6fe22b7858",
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
fn q165_batch_identities_match_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q165_shrink_compositions_match_printed_shape() {
    for case in &NORMALS[0..3] {
        assert_identity(case);
    }

    let warp = face("agony_warp");
    assert!(warp.keywords.is_empty());
    assert!(warp.activated_abilities.is_empty());
    assert!(warp.triggered_abilities.is_empty());
    assert!(warp.static_abilities.is_empty());
    assert_eq!(warp.spell_effect.len(), 2, "Agony Warp: two shrink halves");
    assert!(matches!(
        &warp.spell_effect[0],
        SpellEffectKind::PumpTarget {
            power: -3,
            toughness: 0,
            subject: EffectSubject::Chosen(filter),
            ..
        } if **filter == ObjectFilter::default_creature()
    ));
    assert!(matches!(
        &warp.spell_effect[1],
        SpellEffectKind::PumpTarget {
            power: 0,
            toughness: -3,
            subject: EffectSubject::Chosen(filter),
            ..
        } if **filter == ObjectFilter::default_creature()
    ));
    let groups = &warp
        .targeting
        .as_ref()
        .expect("Agony Warp: explicit targeting")
        .groups;
    assert_eq!(groups.len(), 2);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    assert_eq!((groups[1].min, groups[1].max), (1, 1));
    assert_eq!(groups[1].effect_indices, [1]);
    assert!(
        groups.iter().all(|group| group.distinct_from.is_empty()),
        "the two instances may name the same creature"
    );

    let slick = face("ichor_slick");
    assert_eq!(
        slick.spell_effect,
        [SpellEffectKind::PumpTarget {
            power: -3,
            toughness: -3,
            scale: None,
            subject: EffectSubject::Chosen(Box::new(ObjectFilter::default_creature())),
        }]
    );
    let groups = &slick
        .targeting
        .as_ref()
        .expect("Ichor Slick: explicit targeting")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
    let [cycling] = slick.activated_abilities.as_slice() else {
        panic!("Ichor Slick: one cycling ability");
    };
    assert_eq!(cycling.ability_id.as_str(), "activated_01");
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(
        cycling.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").expect("cycling cost")),
            AbilityCost::DiscardSelf,
        ]
    );
    assert_eq!(
        cycling.effect,
        [SpellEffectKind::Draw {
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    );
    assert_eq!(cycling.timing, ActivationTiming::Normal);
    assert!(cycling.targeting.is_none());
    let [madness] = slick.static_abilities.as_slice() else {
        panic!("Ichor Slick: one madness static");
    };
    assert_eq!(
        madness.definition,
        StaticAbilityDef::Madness {
            cost: ManaCost::parse("{3}{B}").expect("madness cost")
        }
    );

    let grenade = face("blight_grenade");
    assert_eq!(grenade.spell_effect.len(), 2);
    assert!(matches!(
        &grenade.spell_effect[0],
        SpellEffectKind::Destroy { subject: EffectSubject::Chosen(filter) }
            if **filter == ObjectFilter::default_creature()
    ));
    assert_eq!(
        grenade.spell_effect[1],
        SpellEffectKind::PumpAll {
            filter: CreatureScopeFilter::default(),
            power: -3,
            toughness: -3,
            scale: None,
        }
    );
    let groups = &grenade
        .targeting
        .as_ref()
        .expect("Blight Grenade: explicit targeting")
        .groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].effect_indices, [0]);
}

#[test]
fn q165_counter_entry_creatures_match_printed_shape() {
    for case in &NORMALS[3..6] {
        assert_identity(case);
    }

    let krakilin = face("krakilin");
    let [entry] = krakilin.static_abilities.as_slice() else {
        panic!("Krakilin: one entry counter static");
    };
    assert_eq!(
        entry.definition,
        StaticAbilityDef::EntersWithCounters {
            affected: tricerules_cards::primitives::EntersWithCountersAffected::Self_,
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::X,
            cast_cost_condition: None,
        }
    );
    let [regen] = krakilin.activated_abilities.as_slice() else {
        panic!("Krakilin: one regenerate ability");
    };
    assert_eq!(
        regen.costs,
        [AbilityCost::Mana(
            ManaCost::parse("{1}{G}").expect("regenerate cost")
        )]
    );
    assert_eq!(
        regen.effect,
        [SpellEffectKind::Regenerate {
            subject: EffectSubject::Source,
        }]
    );

    let squad = face("spiteful_squad");
    assert_eq!(squad.keywords, [Keyword::Deathtouch]);
    let [entry] = squad.static_abilities.as_slice() else {
        panic!("Spiteful Squad: one entry counter static");
    };
    assert_eq!(
        entry.definition,
        StaticAbilityDef::EntersWithCounters {
            affected: tricerules_cards::primitives::EntersWithCountersAffected::Self_,
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Fixed(2),
            cast_cost_condition: None,
        }
    );
    let [dies] = squad.triggered_abilities.as_slice() else {
        panic!("Spiteful Squad: one dies trigger");
    };
    assert_eq!(dies.trigger, TriggerCondition::WhenSelfDies);
    assert_eq!(
        dies.effect,
        [SpellEffectKind::PutCounterSnapshot {
            from: CounterSnapshotSource::Source,
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::Creature,
                controller: tricerules_cards::primitives::TargetController::You,
                ..ObjectFilter::default()
            })),
        }]
    );

    let myr = face("suntouched_myr");
    let [entry] = myr.static_abilities.as_slice() else {
        panic!("Suntouched Myr: one sunburst static");
    };
    assert_eq!(
        entry.definition,
        StaticAbilityDef::EntersWithCounters {
            affected: tricerules_cards::primitives::EntersWithCountersAffected::Self_,
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Count(CountExpression::ManaColorsSpentToCast),
            cast_cost_condition: None,
        }
    );
}

#[test]
fn q165_static_only_creatures_match_printed_shape() {
    for case in &NORMALS[6..11] {
        assert_identity(case);
    }

    let golem = face("icehide_golem");
    assert!(golem.spell_effect.is_empty());
    assert!(golem.keywords.is_empty());
    assert!(golem.evasions.is_empty());
    assert!(golem.static_abilities.is_empty());
    assert!(golem.activated_abilities.is_empty());
    assert!(golem.triggered_abilities.is_empty());

    let yargle = face("yargle,_goliath_of_otaria");
    assert!(yargle.spell_effect.is_empty());
    assert!(yargle.keywords.is_empty());
    assert!(yargle.evasions.is_empty());
    assert!(yargle.static_abilities.is_empty());
    assert!(yargle.activated_abilities.is_empty());
    assert!(yargle.triggered_abilities.is_empty());

    let leviathan = face("inkwell_leviathan");
    assert!(leviathan.spell_effect.is_empty());
    assert_eq!(leviathan.keywords, [Keyword::Trample, Keyword::Shroud]);
    assert_eq!(
        leviathan.evasions,
        [Evasion::Landwalk {
            land_subtype: "Island".into()
        }]
    );
    assert!(leviathan.activated_abilities.is_empty());
    assert!(leviathan.triggered_abilities.is_empty());
    assert!(leviathan.static_abilities.is_empty());

    let melira = face("meliras_keepers");
    assert!(melira.spell_effect.is_empty());
    assert!(melira.keywords.is_empty());
    assert!(melira.evasions.is_empty());
    assert!(melira.activated_abilities.is_empty());
    assert!(melira.triggered_abilities.is_empty());
    let [prohibit] = melira.static_abilities.as_slice() else {
        panic!("Melira's Keepers: one counter prohibition");
    };
    assert_eq!(
        prohibit.definition,
        StaticAbilityDef::ProhibitCounters {
            affected: CounterPlacementAffected::Self_,
        }
    );

    let adept = face("graceful_adept");
    assert!(adept.spell_effect.is_empty());
    assert!(adept.keywords.is_empty());
    assert!(adept.evasions.is_empty());
    assert!(adept.activated_abilities.is_empty());
    assert!(adept.triggered_abilities.is_empty());
    let [hand] = adept.static_abilities.as_slice() else {
        panic!("Graceful Adept: one hand-size static");
    };
    assert_eq!(
        hand.definition,
        StaticAbilityDef::MaximumHandSize {
            players: RelativePlayerSet::Controller,
            maximum: MaximumHandSizeRule::Unlimited,
        }
    );
}

#[test]
fn q165_cards_fingerprint_match_pinned_oracle_text() {
    for case in NORMALS {
        let rows = fingerprint_rows(case.id);
        if case.id == "yargle,_goliath_of_otaria" {
            assert!(
                rows.is_empty(),
                "Yargle has no Oracle text, so the fingerprint table has no row"
            );
            continue;
        }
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
