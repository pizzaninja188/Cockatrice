//! Registry conformance for the queue-v145 three-family batch:
//!
//! * `q145-01-count-creature`: ten creature-count P/T CDA cards;
//! * `q145-02-count-land`: four land-count P/T CDA cards;
//! * `q145-03-cant-be-blocked-by`: nine keyword-filtered evasion cards.
//!
//! Every name, cost, type line, body and fingerprint below is printed data from the pinned
//! Scryfall bulk. Each fingerprint is SHA-256 of the raw normalized Oracle text and is asserted
//! against the refreshed `oracle_fingerprints.tsv`. The tests never derive an expectation from the
//! definition under test.
use tricerules_cards::primitives::{
    Cohort, CohortAggregate, CountExpression, Keyword, PermanentTypeFilter, RelativePlayerSet,
    SpellEffectKind, StaticAbilityDef, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    registry, CardDefinition, CardFace, CharacteristicDefiningAbility, Layout, ManaCost,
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

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    types: &'static [&'static str],
    supertypes: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const CARDS: &[Identity] = &[
    // q145-01 creature-count P/T CDA
    Identity {
        id: "battle_squadron",
        name: "Battle Squadron",
        cost: "{3}{R}{R}",
        mana_value: 5,
        types: &["Creature", "Goblin"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[Keyword::Flying],
        fingerprint: "2eaa84c48eed60503d88bf42adcc3a5f261900a3285eedc11077e1ea05e458cb",
    },
    Identity {
        id: "burrowguard_mentor",
        name: "Burrowguard Mentor",
        cost: "{G}{W}",
        mana_value: 2,
        types: &["Creature", "Rabbit", "Soldier"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[Keyword::Trample],
        fingerprint: "a65b238394a184a0455b92c694e22bb7eb25237d933576d6aa95d27190373ed7",
    },
    Identity {
        id: "crusader_of_odric",
        name: "Crusader of Odric",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Human", "Soldier"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "2bf10b69c61743ffef1e5d3dcbdeba4cf1dc76a55a709890b9532fe3db7867e3",
    },
    Identity {
        id: "scion_of_the_wild",
        name: "Scion of the Wild",
        cost: "{1}{G}{G}",
        mana_value: 3,
        types: &["Creature", "Avatar"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "526625a6931ac260e560c5cdedde57a98e6b1cb2fa35bfa611bfbf33df0b2221",
    },
    Identity {
        id: "seraph_of_the_masses",
        name: "Seraph of the Masses",
        cost: "{5}{W}{W}",
        mana_value: 7,
        types: &["Creature", "Angel"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[Keyword::Convoke, Keyword::Flying],
        fingerprint: "30b87598fc42bda294ed4f4be471ec5a94e2b1b8e9008ea5e3419d8aa9b8f659",
    },
    Identity {
        id: "esgaroth_garrison",
        name: "Esgaroth Garrison",
        cost: "{4}{W}",
        mana_value: 5,
        types: &["Creature", "Human", "Soldier"],
        supertypes: &[],
        power: None,
        toughness: Some(5),
        keywords: &[],
        fingerprint: "9915c9453a0160bbae2c9a11f886da44522a495743f24b3f6806a4f4f0502a11",
    },
    Identity {
        id: "freedom_fighter_recruit",
        name: "Freedom Fighter Recruit",
        cost: "{1}{R}",
        mana_value: 2,
        types: &["Creature", "Human", "Rebel", "Ally"],
        supertypes: &[],
        power: None,
        toughness: Some(2),
        keywords: &[],
        fingerprint: "492860134cf349c8f77d74cfe04d01bbcb04d75186bdf459adc68d9e8c05660a",
    },
    Identity {
        id: "snow_villiers",
        name: "Snow Villiers",
        cost: "{2}{W}",
        mana_value: 3,
        types: &["Creature", "Human", "Rebel", "Monk"],
        supertypes: &["Legendary"],
        power: None,
        toughness: Some(3),
        keywords: &[Keyword::Vigilance],
        fingerprint: "eac67950c7da8e079a1b2a4f662cf7244fc322c2dd29887bda0805567cea64b7",
    },
    Identity {
        id: "soulsurge_elemental",
        name: "Soulsurge Elemental",
        cost: "{3}{R}",
        mana_value: 4,
        types: &["Creature", "Elemental"],
        supertypes: &[],
        power: None,
        toughness: Some(1),
        keywords: &[Keyword::FirstStrike],
        fingerprint: "a2d70dc81063a09118744367ff469c8a6b662f7c81a4fae47fcda8f7e3416025",
    },
    Identity {
        id: "zurgos_vanguard",
        name: "Zurgo's Vanguard",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Dog", "Soldier"],
        supertypes: &[],
        power: None,
        toughness: Some(3),
        keywords: &[],
        fingerprint: "71a80328682ceb0222932140fbd54fb959b03f099be5a9c63d7c2e33fd3e396b",
    },
    // q145-02 land-count P/T CDA
    Identity {
        id: "dakkon_blackblade",
        name: "Dakkon Blackblade",
        cost: "{2}{W}{U}{U}{B}",
        mana_value: 6,
        types: &["Creature", "Human", "Warrior"],
        supertypes: &["Legendary"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "eebfbe796462251db940944aab1b27bd8c55f4fd8415b02bee9d48d2ce1ab578",
    },
    Identity {
        id: "flora_colossus",
        name: "Flora Colossus",
        cost: "{5}{G}{G}",
        mana_value: 7,
        types: &["Creature", "Treefolk"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[Keyword::Hexproof],
        fingerprint: "32149e0ae7d2912a64973e73b070d8a09755558a4ab3df54028f242fc5ba70ca",
    },
    Identity {
        id: "harmonious_grovestrider",
        name: "Harmonious Grovestrider",
        cost: "{3}{G}{G}",
        mana_value: 5,
        types: &["Creature", "Beast"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "13d413632ca534466f19ab5186244f0d6345adb7e9f0019d20355095caeabf47",
    },
    Identity {
        id: "mirkwood_pathmaker",
        name: "Mirkwood Pathmaker",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Elf", "Ranger"],
        supertypes: &[],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "c78fbb514f76a2d424530a91077d68d80b0ed676db11ce58211c31291b8d4a29",
    },
    // q145-03 keyword-filtered evasion
    Identity {
        id: "gnat_alley_creeper",
        name: "Gnat Alley Creeper",
        cost: "{2}{R}",
        mana_value: 3,
        types: &["Creature", "Human", "Rogue"],
        supertypes: &[],
        power: Some(3),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "e599e658d12284cda3f58f699b3c7b94c18cda7ade1b2ff198f9fe07cf720aa2",
    },
    Identity {
        id: "skyscythe_engulfer",
        name: "Skyscythe Engulfer",
        cost: "{5}{G}",
        mana_value: 6,
        types: &["Creature", "Phyrexian", "Beast"],
        supertypes: &[],
        power: Some(6),
        toughness: Some(5),
        keywords: &[Keyword::Reach, Keyword::Trample],
        fingerprint: "bc87ea17ff0b093c8e57a0aa145a6607ee72ab8658e8455fdb550171392440b2",
    },
    Identity {
        id: "stone_spirit",
        name: "Stone Spirit",
        cost: "{4}{R}",
        mana_value: 5,
        types: &["Creature", "Elemental", "Spirit"],
        supertypes: &[],
        power: Some(4),
        toughness: Some(3),
        keywords: &[],
        fingerprint: "e599e658d12284cda3f58f699b3c7b94c18cda7ade1b2ff198f9fe07cf720aa2",
    },
    Identity {
        id: "orchard_spirit",
        name: "Orchard Spirit",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Spirit"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "87ae22a9c772720623654e3793b02449ac0995182d7d1716daad3f7f7320c659",
    },
    Identity {
        id: "signal_pest",
        name: "Signal Pest",
        cost: "{1}",
        mana_value: 1,
        types: &["Artifact", "Creature", "Pest"],
        supertypes: &[],
        power: Some(0),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "1853002e99c6907edb71a87b5e44a9a40e0114b45e844386d9ef880845e56692",
    },
    Identity {
        id: "spire_tracer",
        name: "Spire Tracer",
        cost: "{G}",
        mana_value: 1,
        types: &["Creature", "Elf", "Scout"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "87ae22a9c772720623654e3793b02449ac0995182d7d1716daad3f7f7320c659",
    },
    Identity {
        id: "silhana_ledgewalker",
        name: "Silhana Ledgewalker",
        cost: "{1}{G}",
        mana_value: 2,
        types: &["Creature", "Elf", "Rogue"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[Keyword::Hexproof],
        fingerprint: "b31cc05dc84e1170e3c842107e06fe640b9b186cb7f93407b7df8b33a9970ea8",
    },
    Identity {
        id: "treetop_rangers",
        name: "Treetop Rangers",
        cost: "{2}{G}",
        mana_value: 3,
        types: &["Creature", "Elf", "Ranger"],
        supertypes: &[],
        power: Some(2),
        toughness: Some(2),
        keywords: &[],
        fingerprint: "c298718befd5ca8bae397644cfae1cef4240429c806e6c429db2b3987b9c9b15",
    },
    Identity {
        id: "treetop_scout",
        name: "Treetop Scout",
        cost: "{G}",
        mana_value: 1,
        types: &["Creature", "Elf", "Scout"],
        supertypes: &[],
        power: Some(1),
        toughness: Some(1),
        keywords: &[],
        fingerprint: "c298718befd5ca8bae397644cfae1cef4240429c806e6c429db2b3987b9c9b15",
    },
];

#[test]
fn q145_batch_identity_matches_the_pinned_bulk() {
    for expected in CARDS {
        let def = definition(expected.id);
        assert_eq!(def.name, expected.name, "{}: name", expected.id);
        assert_eq!(def.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
        let card = face(expected.id);
        assert_eq!(
            card.face_id.as_str(),
            expected.id,
            "{}: face id",
            expected.id
        );
        assert_eq!(
            card.mana_cost,
            cost(expected.cost),
            "{}: printed mana cost",
            expected.id
        );
        assert_eq!(
            card.mana_cost.mana_value(),
            expected.mana_value,
            "{}: printed mana value",
            expected.id
        );
        let types: Vec<&str> = card.types.iter().map(String::as_str).collect();
        assert_eq!(types, expected.types, "{}: printed types", expected.id);
        let supertypes: Vec<&str> = card.supertypes.iter().map(String::as_str).collect();
        assert_eq!(
            supertypes, expected.supertypes,
            "{}: printed supertypes",
            expected.id
        );
        assert_eq!(card.power, expected.power, "{}: base power", expected.id);
        assert_eq!(
            card.toughness, expected.toughness,
            "{}: base toughness",
            expected.id
        );
        assert_eq!(
            card.keywords, expected.keywords,
            "{}: printed keywords",
            expected.id
        );
        assert!(
            card.activated_abilities.is_empty(),
            "{}: no activated abilities",
            expected.id
        );
        assert!(
            card.spell_effect.is_empty(),
            "{}: no spell effects",
            expected.id
        );
    }
}

#[test]
fn q145_batch_fingerprints_match_the_pinned_oracle_text() {
    for expected in CARDS {
        let row = fingerprint_row(expected.id);
        assert_eq!(row[1], expected.name, "{}: fingerprint name", expected.id);
        assert_eq!(row[2], expected.id, "{}: fingerprint face id", expected.id);
        assert_eq!(
            row[3], expected.name,
            "{}: fingerprint face name",
            expected.id
        );
        assert_eq!(
            row[4], expected.fingerprint,
            "{}: pinned normalized Oracle text fingerprint",
            expected.id
        );
    }
}

fn single_cda(id: &str) -> (&'static CharacteristicDefiningAbility, i32, i32) {
    let card = face(id);
    let [ability] = card.characteristic_defining_abilities.as_slice() else {
        panic!("{id}: exactly one CDA");
    };
    let CharacteristicDefiningAbility::CountScaledPowerToughness {
        power_per_match,
        toughness_per_match,
        ..
    } = &ability.definition
    else {
        panic!("{id}: expected a count-scaled P/T CDA");
    };
    (&ability.definition, *power_per_match, *toughness_per_match)
}

#[test]
fn q145_count_creature_cards_match_the_printed_cda() {
    let cases = [
        ("battle_squadron", 1, 1),
        ("burrowguard_mentor", 1, 1),
        ("crusader_of_odric", 1, 1),
        ("scion_of_the_wild", 1, 1),
        ("seraph_of_the_masses", 1, 1),
        ("esgaroth_garrison", 1, 0),
        ("freedom_fighter_recruit", 1, 0),
        ("snow_villiers", 1, 0),
        ("soulsurge_elemental", 1, 0),
        ("zurgos_vanguard", 1, 0),
    ];
    for (id, power, toughness) in cases {
        let (definition, power_per_match, toughness_per_match) = single_cda(id);
        assert_eq!(
            (power_per_match, toughness_per_match),
            (power, toughness),
            "{id}: printed multipliers"
        );
        let CharacteristicDefiningAbility::CountScaledPowerToughness { count, .. } = definition
        else {
            unreachable!();
        };
        let CountExpression::BattlefieldCreatures { filter } = count else {
            panic!("{id}: expected a battlefield-creature count, got {count:?}");
        };
        assert_eq!(
            filter.controllers,
            RelativePlayerSet::Controller,
            "{id}: counts creatures you control"
        );
        assert!(!filter.exclude_source, "{id}: counts the source");
        assert_eq!(
            filter.matching.kind,
            TargetKind::Creature,
            "{id}: creatures"
        );
        assert!(
            filter.matching.power.is_none() && filter.matching.toughness.is_none(),
            "{id}: no characteristic predicate"
        );
    }
}

#[test]
fn q145_count_land_cards_match_the_printed_cda() {
    for id in [
        "dakkon_blackblade",
        "flora_colossus",
        "harmonious_grovestrider",
        "mirkwood_pathmaker",
    ] {
        let (definition, power_per_match, toughness_per_match) = single_cda(id);
        assert_eq!(
            (power_per_match, toughness_per_match),
            (1, 1),
            "{id}: printed multipliers"
        );
        let CharacteristicDefiningAbility::CountScaledPowerToughness { count, .. } = definition
        else {
            unreachable!();
        };
        let CountExpression::Cohort { cohort, aggregate } = count else {
            panic!("{id}: expected a battlefield cohort, got {count:?}");
        };
        assert_eq!(*aggregate, CohortAggregate::Count, "{id}: a plain count");
        let Cohort::Battlefield(filter) = cohort else {
            panic!("{id}: expected a battlefield cohort, got {cohort:?}");
        };
        assert_eq!(
            filter.controllers,
            RelativePlayerSet::Controller,
            "{id}: counts lands you control"
        );
        assert!(!filter.exclude_source, "{id}: counts every land");
        assert_eq!(
            filter.matching.kind,
            TargetKind::AnyPermanent,
            "{id}: any permanent kind, narrowed by the type filter"
        );
        assert_eq!(
            filter.matching.permanent_types,
            [PermanentTypeFilter::Land],
            "{id}: lands"
        );
        assert!(
            filter.matching.power.is_none()
                && filter.matching.toughness.is_none()
                && filter.matching.required_keywords.is_empty()
                && filter.matching.excluded_keywords.is_empty(),
            "{id}: no extra characteristic predicate"
        );
    }
}

#[test]
fn q145_cant_be_blocked_cards_match_the_printed_restriction() {
    #[derive(Clone, Copy, PartialEq)]
    enum Filter {
        Flying,
        NonFlying,
        NonFlyingOrReach,
    }
    let cases = [
        ("gnat_alley_creeper", Filter::Flying),
        ("skyscythe_engulfer", Filter::Flying),
        ("stone_spirit", Filter::Flying),
        ("silhana_ledgewalker", Filter::NonFlying),
        ("treetop_rangers", Filter::NonFlying),
        ("treetop_scout", Filter::NonFlying),
        ("orchard_spirit", Filter::NonFlyingOrReach),
        ("spire_tracer", Filter::NonFlyingOrReach),
        ("signal_pest", Filter::NonFlyingOrReach),
    ];
    for (id, expected) in cases {
        let card = face(id);
        let [ability] = card.static_abilities.as_slice() else {
            panic!("{id}: exactly one static ability");
        };
        assert_eq!(ability.ability_id.as_str(), "static_01", "{id}: stable id");
        let StaticAbilityDef::SelfCombatRestriction { restriction, .. } = &ability.definition
        else {
            panic!("{id}: expected a self combat restriction");
        };
        assert!(!restriction.cant_block, "{id}: not a blocking prohibition");
        assert!(
            !restriction.cant_be_blocked,
            "{id}: not an unconditional evasion"
        );
        let [filter] = restriction.cant_be_blocked_by.as_slice() else {
            panic!("{id}: one prohibited-blocker filter");
        };
        assert_eq!(filter.kind, TargetKind::Creature, "{id}: creatures");
        match expected {
            Filter::Flying => {
                assert_eq!(
                    filter.required_keywords,
                    [Keyword::Flying],
                    "{id}: only flyers are prohibited"
                );
                assert!(
                    filter.excluded_keywords.is_empty(),
                    "{id}: no exclusion list"
                );
            }
            Filter::NonFlying => {
                assert!(
                    filter.required_keywords.is_empty(),
                    "{id}: no inclusion list"
                );
                assert_eq!(
                    filter.excluded_keywords,
                    [Keyword::Flying],
                    "{id}: nonflyers are prohibited"
                );
            }
            Filter::NonFlyingOrReach => {
                assert!(
                    filter.required_keywords.is_empty(),
                    "{id}: no inclusion list"
                );
                assert_eq!(
                    filter.excluded_keywords,
                    [Keyword::Flying, Keyword::Reach],
                    "{id}: nonflyers and non-reach creatures are prohibited"
                );
            }
        }
    }
}

#[test]
fn q145_special_clauses_match_the_printed_text() {
    // Zurgo's Vanguard: Mobilize 1.
    let zurgo = face("zurgos_vanguard");
    let [mobilize] = zurgo.triggered_abilities.as_slice() else {
        panic!("zurgos_vanguard: exactly one triggered ability");
    };
    assert_eq!(
        mobilize.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        },
        "zurgos_vanguard: attack trigger"
    );
    let [SpellEffectKind::CreateAttackingTokens {
        token,
        count,
        sacrifice_timing,
    }] = mobilize.effect.as_slice()
    else {
        panic!("zurgos_vanguard: Mobilize, got {:?}", mobilize.effect);
    };
    assert_eq!(token, "warrior_r_1_1");
    assert_eq!(*count, tricerules_cards::primitives::Amount::Fixed(1));
    assert_eq!(
        *sacrifice_timing,
        Some(tricerules_cards::primitives::DelayedTokenSacrificeTiming::NextEndStep)
    );

    // Esgaroth Garrison: draw, discard, then create a Soldier only for a nonland discard.
    let esgaroth = face("esgaroth_garrison");
    let [recruit] = esgaroth.triggered_abilities.as_slice() else {
        panic!("esgaroth_garrison: exactly one triggered ability");
    };
    assert_eq!(recruit.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let program = recruit.program.as_ref().expect("recruit program");
    assert_eq!(program.body.steps.len(), 3, "recruit has three steps");
    assert!(matches!(
        &program.body.steps[0].kind,
        tricerules_cards::primitives::InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::Draw { count, .. } if *count == tricerules_cards::primitives::Amount::Fixed(1))
    ));
    assert!(matches!(
        &program.body.steps[1].kind,
        tricerules_cards::primitives::InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::Discard { .. })
    ));
    let tricerules_cards::primitives::InstructionKind::IfResult { condition, yes, .. } =
        &program.body.steps[2].kind
    else {
        panic!("esgaroth_garrison: recruit branches on the discard result");
    };
    assert!(matches!(
        condition,
        tricerules_cards::primitives::ProgramResultCondition::DiscardCount {
            players: RelativePlayerSet::Controller,
            card_type: Some(tricerules_cards::primitives::CardTypeFilter::Nonland),
            min: Some(1),
            ..
        }
    ));
    assert!(matches!(
        &yes.steps[0].kind,
        tricerules_cards::primitives::InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::CreateTokens { token, count, .. }
                if token == "human_soldier_w_1_1" && *count == tricerules_cards::primitives::Amount::Fixed(1))
    ));

    // Harmonious Grovestrider: Ward {2}.
    let grovestrider = face("harmonious_grovestrider");
    let [ward] = grovestrider.triggered_abilities.as_slice() else {
        panic!("harmonious_grovestrider: exactly one triggered ability");
    };
    assert_eq!(
        ward.trigger,
        TriggerCondition::WheneverSelfBecomesTarget {
            source: tricerules_cards::primitives::TargetingSourceFilter::SpellOrAbility,
            source_controller: tricerules_cards::primitives::CastTriggerPlayer::Opponent,
        }
    );
    let program = ward.program.as_ref().expect("Ward program");
    assert!(matches!(
        &program.body.steps[0].kind,
        tricerules_cards::primitives::InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::CounterTriggeringStackObjectUnlessPays { cost: ward_cost }
                    if *ward_cost == tricerules_cards::primitives::ResolutionCost::Mana(cost("{2}"))
            )
    ));

    // Signal Pest: battle cry pumps each other attacking creature.
    let pest = face("signal_pest");
    let [battle_cry] = pest.triggered_abilities.as_slice() else {
        panic!("signal_pest: exactly one triggered ability");
    };
    assert_eq!(
        battle_cry.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false
        }
    );
    let [SpellEffectKind::PumpAll {
        filter,
        power,
        toughness,
        ..
    }] = battle_cry.effect.as_slice()
    else {
        panic!("signal_pest: battle cry, got {:?}", battle_cry.effect);
    };
    assert_eq!((*power, *toughness), (1, 0));
    assert!(filter.exclude_self, "signal_pest: each other attacker");
    assert_eq!(filter.controller, None, "signal_pest: any controller");
    assert_eq!(
        filter.matching.kind,
        TargetKind::Creature,
        "signal_pest: creatures"
    );
    assert_eq!(
        filter.matching.combat_role,
        Some(tricerules_cards::primitives::CombatRole::Attacking)
    );
}
