//! Registry conformance for the queue-v203 three-family batch.
//!
//! * `q203-01-color-anthem-paragons`: five mono-color anthem Paragons with an activated
//!   "another target [color] creature you control gains [keyword]" ability.
//! * `q203-02-attack-trigger-pump-riders`: five creatures/Vehicle with attack-triggered
//!   targeted pump riders.
//! * `q203-03-sacrifice-seals`: four sacrifice-self Enchantment Seals.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CombatRole, CountExpression, EffectSubject, Keyword,
    ObjectContributionKind, ObjectFilter, ObjectPaymentConstraint, PermanentTypeFilter, PtScale,
    PtScaleBasis, RelativePlayerSet, SpellEffectKind, StaticAbilityDef, TargetController,
    TargetKind, TargetObjectExclusion, TriggerCondition,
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
        id: "paragon_of_new_dawns",
        face_id: "paragon_of_new_dawns",
        name: "Paragon of New Dawns",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "199f5e170fd31d777cc2bb71ea8f2435959279ca74a4ea73e674ca772f153e4b",
    },
    NormalIdentity {
        id: "paragon_of_gathering_mists",
        face_id: "paragon_of_gathering_mists",
        name: "Paragon of Gathering Mists",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "081619fb648d2a56e582dd2aa9c42436093b7d6c5a9e2cf890a05deaa4052b5b",
    },
    NormalIdentity {
        id: "paragon_of_open_graves",
        face_id: "paragon_of_open_graves",
        name: "Paragon of Open Graves",
        cost: "{3}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Skeleton", "Warrior"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "b6c1f95ccfd2fbb3e4f844dd04d26fb5e2fb835c90f511da9024515cdd99ebc1",
    },
    NormalIdentity {
        id: "paragon_of_fierce_defiance",
        face_id: "paragon_of_fierce_defiance",
        name: "Paragon of Fierce Defiance",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Human", "Warrior"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "1df3b1d4f2b090582b76a71ee6af6d50f5ee7b1f2ec7135e0540137ad7ba7b2c",
    },
    NormalIdentity {
        id: "paragon_of_eternal_wilds",
        face_id: "paragon_of_eternal_wilds",
        name: "Paragon of Eternal Wilds",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Human", "Druid"],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "c1a8b562a6c3a8a37ea0d58287dba07eec1b4d4b3910933249ce9e42c2edc187",
    },
    NormalIdentity {
        id: "eel-hounds",
        face_id: "eel_hounds",
        name: "Eel-Hounds",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Fish", "Dog"],
        power: Some(4),
        toughness: Some(2),
        keywords: &[Keyword::Trample],
        fingerprint: "bcd97add69636dd3152a4bf4857df14dced90cc0f4b77aed238fafe3a9c68c3d",
    },
    NormalIdentity {
        id: "burrenton_shield-bearers",
        face_id: "burrenton_shield_bearers",
        name: "Burrenton Shield-Bearers",
        cost: "{4}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Kithkin", "Soldier"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "f0a3c9769b5255bfe72a1c80a2cabc204731c381fb6f6ede5bf258364652f103",
    },
    NormalIdentity {
        id: "seedpod_squire",
        face_id: "seedpod_squire",
        name: "Seedpod Squire",
        cost: "{3}{W/U}",
        mana_value: 4,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Creature", "Bird", "Scout"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Flying],
        fingerprint: "a02ed7e49166604bfb2cb736aec71b2c7f58472ca7750347d6a5bcb4d04e2364",
    },
    NormalIdentity {
        id: "marshal_of_the_lost",
        face_id: "marshal_of_the_lost",
        name: "Marshal of the Lost",
        cost: "{2}{W}{B}",
        mana_value: 4,
        colors: &[Color::White, Color::Black],
        color_identity: &[Color::White, Color::Black],
        supertypes: &[],
        types: &["Creature", "Orc", "Warrior"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[Keyword::Deathtouch],
        fingerprint: "fb9ed2dd6bf550f84627fb9139772f00c32165859e827b971ac9abeee3b62f83",
    },
    NormalIdentity {
        id: "haunted_hellride",
        face_id: "haunted_hellride",
        name: "Haunted Hellride",
        cost: "{1}{U}{B}",
        mana_value: 3,
        colors: &[Color::Blue, Color::Black],
        color_identity: &[Color::Blue, Color::Black],
        supertypes: &[],
        types: &["Artifact", "Vehicle"],
        power: Some(3),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "6bf64f328873ba23ee8b3c036e5906b8ba86bbfbee6f1cf1d595b93d43ad0f87",
    },
    NormalIdentity {
        id: "seal_of_doom",
        face_id: "seal_of_doom",
        name: "Seal of Doom",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "ed6f0d73973806acf77825e800be1aac7a9d390a09cb307610eb9a653974079d",
    },
    NormalIdentity {
        id: "seal_of_cleansing",
        face_id: "seal_of_cleansing",
        name: "Seal of Cleansing",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "122badaed60ee74e1462f0b0b397efbb9d67480e4fe5048aa4fa1a67b2f96c76",
    },
    NormalIdentity {
        id: "seal_of_primordium",
        face_id: "seal_of_primordium",
        name: "Seal of Primordium",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "122badaed60ee74e1462f0b0b397efbb9d67480e4fe5048aa4fa1a67b2f96c76",
    },
    NormalIdentity {
        id: "seal_of_removal",
        face_id: "seal_of_removal",
        name: "Seal of Removal",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Enchantment"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "aa86fe3e18a880cefb018681546cd62753a1a7a2216fc6c9e7924b0359031a52",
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
fn q203_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q203_cards_fingerprint_match_pinned_oracle_text() {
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
    assert_eq!(ability.activation_limit, None, "{label}");
}

struct ParagonShape {
    id: &'static str,
    color: Color,
    activation_cost: &'static str,
    keyword: Keyword,
}

const PARAGON_SHAPES: &[ParagonShape] = &[
    ParagonShape {
        id: "paragon_of_new_dawns",
        color: Color::White,
        activation_cost: "{W}",
        keyword: Keyword::Vigilance,
    },
    ParagonShape {
        id: "paragon_of_gathering_mists",
        color: Color::Blue,
        activation_cost: "{U}",
        keyword: Keyword::Flying,
    },
    ParagonShape {
        id: "paragon_of_open_graves",
        color: Color::Black,
        activation_cost: "{2}{B}",
        keyword: Keyword::Deathtouch,
    },
    ParagonShape {
        id: "paragon_of_fierce_defiance",
        color: Color::Red,
        activation_cost: "{R}",
        keyword: Keyword::Haste,
    },
    ParagonShape {
        id: "paragon_of_eternal_wilds",
        color: Color::Green,
        activation_cost: "{G}",
        keyword: Keyword::Trample,
    },
];

#[test]
fn q203_color_anthem_paragons_match_printed_shapes() {
    for case in PARAGON_SHAPES {
        let f = face(case.id);
        assert!(f.keywords.is_empty(), "{}", case.id);
        assert!(f.spell_effect.is_empty(), "{}", case.id);
        assert!(f.targeting.is_none(), "{}", case.id);
        assert!(f.triggered_abilities.is_empty(), "{}", case.id);
        assert!(f.supertypes.is_empty(), "{}", case.id);
        assert_eq!(
            f.static_abilities.len(),
            1,
            "{}: one static anthem",
            case.id
        );
        let anthem = &f.static_abilities[0];
        assert_eq!(anthem.ability_id.as_str(), "static_01", "{}", case.id);
        assert_eq!(
            anthem.presentation,
            AbilityPresentation::OracleLines(vec![1]),
            "{}: anthem line",
            case.id
        );
        let StaticAbilityDef::AnthemPt {
            filter,
            condition,
            delta_power,
            delta_toughness,
        } = &anthem.definition
        else {
            panic!("{}: expected AnthemPt", case.id);
        };
        assert_eq!(*condition, None, "{}", case.id);
        assert_eq!(
            filter.controller,
            Some(tricerules_cards::primitives::CreatureScopeController::YouControl),
            "{}: controlled creatures",
            case.id
        );
        assert!(filter.exclude_self, "{}: other excludes source", case.id);
        assert_eq!(filter.matching.kind, TargetKind::Creature, "{}", case.id);
        assert_eq!(
            filter.matching.is_color,
            Some(case.color),
            "{}: color filter",
            case.id
        );
        assert_eq!((*delta_power, *delta_toughness), (1, 1), "{}", case.id);

        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{}: one activated ability", case.id);
        };
        assert_activated(ability, "activated_01", 2, case.id);
        assert_eq!(
            ability.costs,
            [
                AbilityCost::Mana(cost(case.activation_cost)),
                AbilityCost::Tap
            ],
            "{}: activation cost",
            case.id
        );
        let [SpellEffectKind::GrantKeywords { subject, keywords }] = ability.effect.as_slice()
        else {
            panic!("{}: keyword grant", case.id);
        };
        let EffectSubject::Chosen(target) = subject else {
            panic!("{}: chosen target", case.id);
        };
        assert_eq!(target.kind, TargetKind::Creature, "{}", case.id);
        assert_eq!(target.controller, TargetController::You, "{}", case.id);
        assert_eq!(target.is_color, Some(case.color), "{}", case.id);
        assert_eq!(
            target.excluded_objects,
            [TargetObjectExclusion::Source],
            "{}: another excludes source",
            case.id
        );
        assert_eq!(
            keywords.as_slice(),
            [case.keyword],
            "{}: granted keyword",
            case.id
        );
        let groups = &ability.targeting.as_ref().expect("targeting").groups;
        assert_eq!(groups.len(), 1, "{}", case.id);
        assert_eq!((groups[0].min, groups[0].max), (1, 1), "{}", case.id);
        assert_eq!(groups[0].effect_indices, [0], "{}", case.id);
    }
}

fn chosen_creature_filter(subject: &EffectSubject) -> &ObjectFilter {
    let EffectSubject::Chosen(filter) = subject else {
        panic!("expected chosen creature subject");
    };
    assert_eq!(filter.kind, TargetKind::Creature);
    filter
}

fn assert_single_trigger_group(
    ability: &tricerules_cards::TriggeredAbilityDef,
    prompt: &str,
    effects: usize,
    line: u16,
) {
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert!(ability.program.is_none());
    assert!(ability.modal.is_none());
    assert!(!ability.may);
    let groups = &ability.targeting.as_ref().expect("targeting").groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (1, 1));
    assert_eq!(groups[0].prompt, prompt);
    assert_eq!(
        groups[0].effect_indices,
        (0..effects as u32).collect::<Vec<_>>()
    );
}

#[test]
fn q203_attack_trigger_pump_riders_match_printed_shapes() {
    // Eel-Hounds: Trample; attacks -> another target creature you control +2/+2 and trample.
    let eel = face("eel-hounds");
    assert_eq!(eel.keywords, [Keyword::Trample]);
    assert!(eel.static_abilities.is_empty());
    let [eel_trigger] = eel.triggered_abilities.as_slice() else {
        panic!("eel-hounds: one trigger");
    };
    assert_eq!(eel_trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        eel_trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        }
    );
    assert_single_trigger_group(
        eel_trigger,
        "Choose another target creature you control",
        2,
        2,
    );
    let [SpellEffectKind::PumpTarget {
        power: eel_power,
        toughness: eel_toughness,
        scale: eel_scale,
        subject: eel_subject,
    }, SpellEffectKind::GrantKeywords {
        subject: eel_keyword_subject,
        keywords: eel_keywords,
    }] = eel_trigger.effect.as_slice()
    else {
        panic!("eel-hounds: pump plus trample grant");
    };
    assert_eq!((*eel_power, *eel_toughness), (2, 2));
    assert!(eel_scale.is_none());
    let eel_target = chosen_creature_filter(eel_subject);
    assert_eq!(eel_target.controller, TargetController::You);
    assert_eq!(
        eel_target.excluded_objects,
        [TargetObjectExclusion::Source],
        "another excludes source"
    );
    assert_eq!(eel_keyword_subject, eel_subject);
    assert_eq!(eel_keywords.as_slice(), [Keyword::Trample]);

    // Burrenton Shield-Bearers: attacks -> target creature +0/+3.
    let burrenton = face("burrenton_shield-bearers");
    assert!(burrenton.keywords.is_empty());
    let [burrenton_trigger] = burrenton.triggered_abilities.as_slice() else {
        panic!("burrenton: one trigger");
    };
    assert_eq!(burrenton_trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        burrenton_trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        }
    );
    assert_single_trigger_group(burrenton_trigger, "Choose target creature", 1, 1);
    let [SpellEffectKind::PumpTarget {
        power: burrenton_power,
        toughness: burrenton_toughness,
        scale: burrenton_scale,
        subject: burrenton_subject,
    }] = burrenton_trigger.effect.as_slice()
    else {
        panic!("burrenton: pump target");
    };
    assert_eq!((*burrenton_power, *burrenton_toughness), (0, 3));
    assert!(burrenton_scale.is_none());
    let burrenton_target = chosen_creature_filter(burrenton_subject);
    assert_eq!(burrenton_target.controller, TargetController::Any);

    // Seedpod Squire: Flying; attacks -> controlled target without flying +1/+1.
    let seedpod = face("seedpod_squire");
    assert_eq!(seedpod.keywords, [Keyword::Flying]);
    let [seedpod_trigger] = seedpod.triggered_abilities.as_slice() else {
        panic!("seedpod: one trigger");
    };
    assert_eq!(seedpod_trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        seedpod_trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        }
    );
    assert_single_trigger_group(
        seedpod_trigger,
        "Choose target creature you control without flying",
        1,
        2,
    );
    let [SpellEffectKind::PumpTarget {
        power: seedpod_power,
        toughness: seedpod_toughness,
        scale: seedpod_scale,
        subject: seedpod_subject,
    }] = seedpod_trigger.effect.as_slice()
    else {
        panic!("seedpod: pump target");
    };
    assert_eq!((*seedpod_power, *seedpod_toughness), (1, 1));
    assert!(seedpod_scale.is_none());
    let seedpod_target = chosen_creature_filter(seedpod_subject);
    assert_eq!(seedpod_target.controller, TargetController::You);
    assert_eq!(seedpod_target.excluded_keywords, [Keyword::Flying]);

    // Marshal of the Lost: Deathtouch; whenever you attack -> target creature +X/+X where X is
    // the number of attacking creatures.
    let marshal = face("marshal_of_the_lost");
    assert_eq!(marshal.keywords, [Keyword::Deathtouch]);
    let [marshal_trigger] = marshal.triggered_abilities.as_slice() else {
        panic!("marshal: one trigger");
    };
    assert_eq!(marshal_trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        marshal_trigger.trigger,
        TriggerCondition::WheneverControllerAttacks {
            min_attackers: None,
            max_attackers: None,
            attacker_filter: None
        }
    );
    assert_single_trigger_group(marshal_trigger, "Choose target creature", 1, 2);
    let [SpellEffectKind::PumpTarget {
        power: marshal_power,
        toughness: marshal_toughness,
        scale: marshal_scale,
        subject: marshal_subject,
    }] = marshal_trigger.effect.as_slice()
    else {
        panic!("marshal: dynamic pump");
    };
    assert_eq!((*marshal_power, *marshal_toughness), (0, 0));
    let marshal_target = chosen_creature_filter(marshal_subject);
    assert_eq!(marshal_target.controller, TargetController::Any);
    let Some(PtScale {
        basis: PtScaleBasis::Amount(Amount::Count(CountExpression::BattlefieldCreatures { filter })),
        power_per_unit,
        toughness_per_unit,
    }) = marshal_scale
    else {
        panic!("marshal: battlefied creature count scale");
    };
    assert_eq!(*power_per_unit, 1);
    assert_eq!(*toughness_per_unit, 1);
    assert_eq!(filter.controllers, RelativePlayerSet::All);
    assert_eq!(filter.matching.kind, TargetKind::Creature);
    assert_eq!(filter.matching.combat_role, Some(CombatRole::Attacking));

    // Haunted Hellride: Vehicle; whenever you attack -> target controlled creature +1/+0,
    // deathtouch, untap it; Crew 1.
    let haunted = face("haunted_hellride");
    assert!(haunted.keywords.is_empty());
    let [haunted_trigger] = haunted.triggered_abilities.as_slice() else {
        panic!("haunted: one trigger");
    };
    assert_eq!(haunted_trigger.ability_id.as_str(), "triggered_01");
    assert_eq!(
        haunted_trigger.trigger,
        TriggerCondition::WheneverControllerAttacks {
            min_attackers: None,
            max_attackers: None,
            attacker_filter: None
        }
    );
    assert_single_trigger_group(haunted_trigger, "Choose target creature you control", 3, 1);
    let [SpellEffectKind::PumpTarget {
        power: haunted_power,
        toughness: haunted_toughness,
        scale: haunted_scale,
        subject: haunted_subject,
    }, SpellEffectKind::GrantKeywords {
        subject: haunted_keyword_subject,
        keywords: haunted_keywords,
    }, SpellEffectKind::Untap {
        subject: haunted_untap_subject,
    }] = haunted_trigger.effect.as_slice()
    else {
        panic!("haunted: pump, deathtouch, untap");
    };
    assert_eq!((*haunted_power, *haunted_toughness), (1, 0));
    assert!(haunted_scale.is_none());
    let haunted_target = chosen_creature_filter(haunted_subject);
    assert_eq!(haunted_target.controller, TargetController::You);
    assert_eq!(haunted_keyword_subject, haunted_subject);
    assert_eq!(haunted_keywords.as_slice(), [Keyword::Deathtouch]);
    assert_eq!(haunted_untap_subject, haunted_subject);
    let [crew] = haunted.activated_abilities.as_slice() else {
        panic!("haunted: crew ability");
    };
    assert_activated(crew, "activated_01", 2, "haunted_hellride crew");
    let [AbilityCost::TapPermanents {
        constraint,
        filter,
        exclude_source,
    }] = crew.costs.as_slice()
    else {
        panic!("haunted: aggregate tap cost");
    };
    assert_eq!(
        *constraint,
        ObjectPaymentConstraint::AggregateMinimum {
            minimum: 1,
            contribution: ObjectContributionKind::CurrentPower
        }
    );
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(filter.controller, TargetController::You);
    assert!(*exclude_source);
    let [SpellEffectKind::AddTypes { subject, addition }] = crew.effect.as_slice() else {
        panic!("haunted: crew adds creature type");
    };
    assert_eq!(*subject, EffectSubject::Source);
    assert_eq!(addition.card_types, [PermanentTypeFilter::Creature]);
}

#[test]
fn q203_sacrifice_seals_match_printed_shapes() {
    // Seal of Doom: sacrifice; Destroy target nonblack creature. It can't be regenerated.
    let doom = face("seal_of_doom");
    assert!(doom.keywords.is_empty());
    assert!(doom.spell_effect.is_empty());
    assert!(doom.static_abilities.is_empty());
    assert!(doom.triggered_abilities.is_empty());
    let [doom_ability] = doom.activated_abilities.as_slice() else {
        panic!("seal_of_doom: one ability");
    };
    assert_activated(doom_ability, "activated_01", 1, "seal_of_doom");
    assert_eq!(doom_ability.costs, [AbilityCost::SacrificeSelf]);
    let [SpellEffectKind::DestroyPreventingRegeneration { subject }] =
        doom_ability.effect.as_slice()
    else {
        panic!("seal_of_doom: destroy preventing regeneration");
    };
    let doom_target = chosen_creature_filter(subject);
    assert_eq!(doom_target.not_color, Some(Color::Black));
    assert_eq!(doom_target.controller, TargetController::Any);
    assert_eq!(
        doom_ability
            .targeting
            .as_ref()
            .expect("doom targeting")
            .groups[0]
            .prompt,
        "Choose target nonblack creature"
    );

    // Seal of Cleansing and Seal of Primordium: sacrifice; Destroy target artifact or enchantment.
    for id in ["seal_of_cleansing", "seal_of_primordium"] {
        let f = face(id);
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{id}: one ability");
        };
        assert_activated(ability, "activated_01", 1, id);
        assert_eq!(ability.costs, [AbilityCost::SacrificeSelf], "{id}");
        let [SpellEffectKind::Destroy { subject }] = ability.effect.as_slice() else {
            panic!("{id}: destroy effect");
        };
        let EffectSubject::Chosen(target) = subject else {
            panic!("{id}: chosen destroy target");
        };
        let branches = target
            .any_of
            .as_ref()
            .expect("union artifact-or-enchantment filter");
        assert_eq!(branches.len(), 2, "{id}");
        assert_eq!(branches[0].kind, TargetKind::AnyPermanent, "{id}");
        assert_eq!(
            branches[0].permanent_types,
            [PermanentTypeFilter::Artifact],
            "{id}"
        );
        assert_eq!(branches[1].kind, TargetKind::AnyPermanent, "{id}");
        assert_eq!(
            branches[1].permanent_types,
            [PermanentTypeFilter::Enchantment],
            "{id}"
        );
        let groups = &ability.targeting.as_ref().expect("targeting").groups;
        assert_eq!(groups.len(), 1, "{id}");
        assert_eq!((groups[0].min, groups[0].max), (1, 1), "{id}");
        assert_eq!(groups[0].effect_indices, [0], "{id}");
        assert_eq!(
            groups[0].prompt, "Choose target artifact or enchantment",
            "{id}"
        );
    }

    // Seal of Removal: sacrifice; Return target creature to its owner's hand.
    let removal = face("seal_of_removal");
    assert!(removal.keywords.is_empty());
    assert!(removal.spell_effect.is_empty());
    assert!(removal.static_abilities.is_empty());
    assert!(removal.triggered_abilities.is_empty());
    let [removal_ability] = removal.activated_abilities.as_slice() else {
        panic!("seal_of_removal: one ability");
    };
    assert_activated(removal_ability, "activated_01", 1, "seal_of_removal");
    assert_eq!(removal_ability.costs, [AbilityCost::SacrificeSelf]);
    let [SpellEffectKind::ReturnToOwnersHand { subject }] = removal_ability.effect.as_slice()
    else {
        panic!("seal_of_removal: return to owners hand");
    };
    let removal_target = chosen_creature_filter(subject);
    assert_eq!(removal_target.controller, TargetController::Any);
    assert_eq!(
        removal_ability
            .targeting
            .as_ref()
            .expect("removal targeting")
            .groups[0]
            .prompt,
        "Choose target creature"
    );
}
