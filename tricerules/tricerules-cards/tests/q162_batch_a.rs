//! Registry conformance for the queue-v162 cohorts.
//!
//! * `q162-01-token-doubling`: Adrix and Nev, Twincasters; Exalted Sunborn; Bard, King of Dale.
//! * `q162-02-dies-return-grant`: Supernatural Stamina, Undying Malice, Feign Death,
//!   Infuse with Vitality, Pain 101.
//! * `q162-03-library-reorder`: Inkfathom Divers, Sage of Epityr, Aven Fateshaper, Crystal Seer,
//!   Halimar Depths, Gilt-Leaf Seer, Index, Discombobulate.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CastTriggerPlayer, CounterKind, CounterPlacement,
    DrawReplacementCondition, EffectSubject, EntersTappedAffected, Evasion, EventZone,
    InstructionKind, LibraryPartitionKind, ManaAmount, ResolutionCost, ReturnController,
    SpellEffectKind, StackSpellFilter, StaticAbilityDef, TargetKind, TargetingSourceFilter,
    TriggerCondition, TriggeredAbilityDef, TriggeredCardDestination, TriggeredCardReference,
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
        id: "adrix_and_nev,_twincasters",
        face_id: "adrix_and_nev_twincasters",
        name: "Adrix and Nev, Twincasters",
        cost: "{2}{G}{U}",
        mana_value: 4,
        colors: &[Color::Green, Color::Blue],
        color_identity: &[Color::Blue, Color::Green],
        supertypes: &["Legendary"],
        types: &["Creature", "Merfolk", "Wizard"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "70fb2be3ed51a2e54c327d3d5d373655cecbe5eeb46ea0736f84d610a75df496",
    },
    NormalIdentity {
        id: "exalted_sunborn",
        face_id: "exalted_sunborn",
        name: "Exalted Sunborn",
        cost: "{3}{W}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Angel", "Wizard"],
        power: Some(4),
        toughness: Some(5),
        fingerprint: "94fcdc5f3de595ef6714500e7bb2544327610cf7480c914bcc93532b90d4c7e5",
    },
    NormalIdentity {
        id: "bard,_king_of_dale",
        face_id: "bard_king_of_dale",
        name: "Bard, King of Dale",
        cost: "{4}{W}{U}",
        mana_value: 6,
        colors: &[Color::White, Color::Blue],
        color_identity: &[Color::White, Color::Blue],
        supertypes: &["Legendary"],
        types: &["Creature", "Human", "Noble", "Archer"],
        power: Some(3),
        toughness: Some(5),
        fingerprint: "569c1fd6c02a9b85372cca9bffaebe8b84fb17ebe2cdb0bdcf931cae63321caa",
    },
    NormalIdentity {
        id: "supernatural_stamina",
        face_id: "supernatural_stamina",
        name: "Supernatural Stamina",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "3a9f5d1d51ee31986ca60d6f66969e5b8c6651f77763aaa0c27e139b1934af1b",
    },
    NormalIdentity {
        id: "undying_malice",
        face_id: "undying_malice",
        name: "Undying Malice",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "9b624c29e179644709ae5ddc6069fcf30fb07a8e28cbd59d1afeb2f10f37df6c",
    },
    NormalIdentity {
        id: "feign_death",
        face_id: "feign_death",
        name: "Feign Death",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "9b624c29e179644709ae5ddc6069fcf30fb07a8e28cbd59d1afeb2f10f37df6c",
    },
    NormalIdentity {
        id: "infuse_with_vitality",
        face_id: "infuse_with_vitality",
        name: "Infuse with Vitality",
        cost: "{B}{G}",
        mana_value: 2,
        colors: &[Color::Black, Color::Green],
        color_identity: &[Color::Black, Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "cd34fb02f6e60647232f2814afbd7adfb046ce7c98f9874a17a025ce3a581dd8",
    },
    NormalIdentity {
        id: "pain_101",
        face_id: "pain_101",
        name: "Pain 101",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "5213c673aa30ae9895504907ede127c2f20eda62311afd63cf6c4b869a46e190",
    },
    NormalIdentity {
        id: "inkfathom_divers",
        face_id: "inkfathom_divers",
        name: "Inkfathom Divers",
        cost: "{3}{U}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Merfolk", "Soldier"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "aa52e39e336310a34af1854517ba11af7a324e94b1b996554dafe4feb9986f8f",
    },
    NormalIdentity {
        id: "sage_of_epityr",
        face_id: "sage_of_epityr",
        name: "Sage of Epityr",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Human", "Wizard"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "5cd69a3e860ac31316a72e09db6088878ffa8984359b70046bd6f5283c77ac21",
    },
    NormalIdentity {
        id: "aven_fateshaper",
        face_id: "aven_fateshaper",
        name: "Aven Fateshaper",
        cost: "{6}{U}",
        mana_value: 7,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Bird", "Wizard"],
        power: Some(4),
        toughness: Some(5),
        fingerprint: "de26ac6b3ca1e69f5c2cfb25ff63262cb8eb17db9d4586be63219db8c54985af",
    },
    NormalIdentity {
        id: "crystal_seer",
        face_id: "crystal_seer",
        name: "Crystal Seer",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Vedalken", "Wizard"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "69de8cd6ceaa355b928af4dfcc4534369213538487d96f239dedda0e892d77ea",
    },
    NormalIdentity {
        id: "halimar_depths",
        face_id: "halimar_depths",
        name: "Halimar Depths",
        cost: "",
        mana_value: 0,
        colors: &[],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Land"],
        power: None,
        toughness: None,
        fingerprint: "ad58a06986d2337f3ff20b84378bc57a374614398b991a07f8011d0dc5e3e477",
    },
    NormalIdentity {
        id: "gilt-leaf_seer",
        face_id: "gilt_leaf_seer",
        name: "Gilt-Leaf Seer",
        cost: "{2}{G}",
        mana_value: 3,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Elf", "Shaman"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "f99650e34194b4171d9832e58deb0ea1a7ecc68a52c9492bbe49cd6374c69b7d",
    },
    NormalIdentity {
        id: "index",
        face_id: "index",
        name: "Index",
        cost: "{U}",
        mana_value: 1,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "ae8f36038a16cbbb763d0ca45384d0983af201819b7dd4e67b2e2c7f3d3fbecf",
    },
    NormalIdentity {
        id: "discombobulate",
        face_id: "discombobulate",
        name: "Discombobulate",
        cost: "{2}{U}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "985555e52822e9f274bd9dc752dc8d80d2afe6dc3e39c7d1047d3bc652ab95a8",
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

fn assert_ward_two_ability(ability: &TriggeredAbilityDef, id: &str) {
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverSelfBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
        },
        "{id}: opponent-only becomes-target trigger"
    );
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1]),
        "{id}: Ward line"
    );
    assert!(ability.effect.is_empty(), "{id}: Ward is a Program");
    let program = ability.program.as_ref().expect("Ward Program");
    assert!(program.body.yields.is_empty(), "{id}: Ward yields nothing");
    let [step] = program.body.steps.as_slice() else {
        panic!("{id}: one Ward step");
    };
    let InstructionKind::Perform(effect) = &step.kind else {
        panic!("{id}: Ward Perform leaf");
    };
    assert_eq!(
        **effect,
        SpellEffectKind::CounterTriggeringStackObjectUnlessPays {
            cost: ResolutionCost::Mana(ManaCost::parse("{2}").unwrap()),
        },
        "{id}: Ward {{2}}"
    );
}

fn look_effect(count: u32) -> SpellEffectKind {
    SpellEffectKind::LibraryPartition {
        count,
        top_min: count,
        top_max: Some(count),
        kind: LibraryPartitionKind::Look,
    }
}

#[test]
fn q162_token_doubling_cards_match_printed_shape() {
    for case in &NORMALS[0..3] {
        assert_identity(case);
    }

    let adrix = face("adrix_and_nev,_twincasters");
    assert!(adrix.keywords.is_empty());
    assert!(adrix.evasions.is_empty());
    assert!(adrix.activated_abilities.is_empty());
    assert!(adrix.spell_effect.is_empty());
    assert!(adrix.warp_cost.is_none());
    let [ward] = adrix.triggered_abilities.as_slice() else {
        panic!("Adrix: exactly one triggered ability");
    };
    assert_ward_two_ability(ward, "adrix_and_nev,_twincasters");
    let [tokens] = adrix.static_abilities.as_slice() else {
        panic!("Adrix: exactly one static ability");
    };
    assert_eq!(
        tokens.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        tokens.definition,
        StaticAbilityDef::DoubleTokensCreatedUnderYourControl
    );

    let exalted = face("exalted_sunborn");
    assert_eq!(exalted.keywords, [Keyword::Flying, Keyword::Lifelink]);
    assert_eq!(
        exalted.warp_cost.as_ref().map(ToString::to_string),
        Some("{1}{W}".to_string())
    );
    assert!(exalted.triggered_abilities.is_empty());
    assert!(exalted.activated_abilities.is_empty());
    assert!(exalted.spell_effect.is_empty());
    let [tokens] = exalted.static_abilities.as_slice() else {
        panic!("Exalted Sunborn: exactly one static ability");
    };
    assert_eq!(
        tokens.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        tokens.definition,
        StaticAbilityDef::DoubleTokensCreatedUnderYourControl
    );

    let bard = face("bard,_king_of_dale");
    assert_eq!(bard.keywords, [Keyword::Reach, Keyword::Vigilance]);
    assert!(bard.triggered_abilities.is_empty());
    assert!(bard.activated_abilities.is_empty());
    assert!(bard.spell_effect.is_empty());
    assert!(bard.warp_cost.is_none());
    let [draw, tokens] = bard.static_abilities.as_slice() else {
        panic!("Bard: two static abilities");
    };
    assert_eq!(draw.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(
        draw.definition,
        StaticAbilityDef::DoubleControllerDraws {
            condition: DrawReplacementCondition::ExceptFirstSuccessfulDrawInOwnDrawStep,
        }
    );
    assert_eq!(
        tokens.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        tokens.definition,
        StaticAbilityDef::DoubleTokensCreatedUnderYourControl
    );
}

fn assert_return_grant_ability(
    ability: &TriggeredAbilityDef,
    id: &str,
    returns_with_counter: bool,
) {
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleFragment {
            line: 1,
            part: tricerules_cards::OracleFragmentPart::Quote(1),
        },
        "{id}: quoted printed ability line"
    );
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfDies, "{id}");
    let [SpellEffectKind::ReturnTriggeredCard {
        reference,
        from,
        destination,
        tapped,
        controller,
        entry_counters,
        set_types,
    }] = ability.effect.as_slice()
    else {
        panic!("{id}: one ReturnTriggeredCard effect");
    };
    assert_eq!(*reference, TriggeredCardReference::AbilitySource, "{id}");
    assert_eq!(from.as_slice(), [EventZone::Graveyard], "{id}");
    assert_eq!(*destination, TriggeredCardDestination::Battlefield, "{id}");
    assert!(*tapped, "{id}: returns tapped");
    assert_eq!(*controller, ReturnController::Owner, "{id}");
    if returns_with_counter {
        assert_eq!(
            entry_counters.as_slice(),
            [CounterPlacement {
                counter: CounterKind::PlusOnePlusOne,
                count: 1,
            }],
            "{id}: one +1/+1 entry counter"
        );
    } else {
        assert!(entry_counters.is_empty(), "{id}: no entry counters");
    }
    assert!(set_types.is_none(), "{id}");
}

fn assert_single_creature_target_group(f: &CardFace, effect_indices: &[u32], id: &str) {
    let targeting = f.targeting.as_ref().expect("targeting definition");
    let [group] = targeting.groups.as_slice() else {
        panic!("{id}: one target group");
    };
    assert_eq!((group.min, group.max), (1, 1), "{id}");
    assert_eq!(group.effect_indices, effect_indices, "{id}");
}

#[test]
fn q162_dies_return_cards_match_printed_shape() {
    for case in &NORMALS[3..8] {
        assert_identity(case);
    }

    let cases = [
        ("supernatural_stamina", false),
        ("undying_malice", true),
        ("feign_death", true),
        ("infuse_with_vitality", false),
        ("pain_101", false),
    ];
    for (id, returns_with_counter) in cases {
        let f = face(id);
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        match id {
            "supernatural_stamina" => {
                let [SpellEffectKind::PumpTarget {
                    power,
                    toughness,
                    subject: EffectSubject::Chosen(filter),
                    ..
                }, SpellEffectKind::GrantTriggeredAbility {
                    subject: EffectSubject::Chosen(grant_filter),
                    ability,
                    ..
                }] = f.spell_effect.as_slice()
                else {
                    panic!("{id}: +2/+0 then dies-return grant");
                };
                assert_eq!((*power, *toughness), (2, 0));
                assert_eq!(filter.kind, TargetKind::Creature);
                assert_eq!(grant_filter.kind, TargetKind::Creature);
                assert_return_grant_ability(ability, id, returns_with_counter);
                assert_single_creature_target_group(f, &[0, 1], id);
            }
            "undying_malice" | "feign_death" => {
                let [SpellEffectKind::GrantTriggeredAbility {
                    subject: EffectSubject::Chosen(filter),
                    ability,
                    ..
                }] = f.spell_effect.as_slice()
                else {
                    panic!("{id}: dies-return grant");
                };
                assert_eq!(filter.kind, TargetKind::Creature);
                assert_return_grant_ability(ability, id, returns_with_counter);
                assert_single_creature_target_group(f, &[0], id);
            }
            "infuse_with_vitality" => {
                let [SpellEffectKind::GrantKeywords {
                    subject: EffectSubject::Chosen(keyword_filter),
                    keywords,
                }, SpellEffectKind::GrantTriggeredAbility {
                    subject: EffectSubject::Chosen(grant_filter),
                    ability,
                    ..
                }, SpellEffectKind::GainLife { amount, .. }] = f.spell_effect.as_slice()
                else {
                    panic!("{id}: deathtouch, dies-return grant, gain 2 life");
                };
                assert_eq!(keyword_filter.kind, TargetKind::Creature);
                assert_eq!(grant_filter.kind, TargetKind::Creature);
                assert_eq!(keywords.as_slice(), [Keyword::Deathtouch]);
                assert_return_grant_ability(ability, id, returns_with_counter);
                assert_eq!(*amount, Amount::Fixed(2));
                assert_single_creature_target_group(f, &[0, 1], id);
            }
            "pain_101" => {
                let [SpellEffectKind::GrantKeywords {
                    subject: EffectSubject::Chosen(keyword_filter),
                    keywords,
                }, SpellEffectKind::GrantTriggeredAbility {
                    subject: EffectSubject::Chosen(grant_filter),
                    ability,
                    ..
                }] = f.spell_effect.as_slice()
                else {
                    panic!("{id}: deathtouch then dies-return grant");
                };
                assert_eq!(keyword_filter.kind, TargetKind::Creature);
                assert_eq!(grant_filter.kind, TargetKind::Creature);
                assert_eq!(keywords.as_slice(), [Keyword::Deathtouch]);
                assert_return_grant_ability(ability, id, returns_with_counter);
                assert_single_creature_target_group(f, &[0, 1], id);
            }
            other => panic!("{other}: unexpected card"),
        }
    }
}

fn assert_etb_look(triggered: &TriggeredAbilityDef, line: u16, count: u32, id: &str) {
    assert_eq!(
        triggered.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{id}"
    );
    assert_eq!(
        triggered.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{id}: entry trigger line"
    );
    assert_eq!(
        triggered.effect.as_slice(),
        [look_effect(count)],
        "{id}: look at {count} and keep all on top"
    );
}

#[test]
fn q162_library_reorder_cards_match_printed_shape() {
    for case in &NORMALS[8..16] {
        assert_identity(case);
    }

    let inkfathom = face("inkfathom_divers");
    assert!(inkfathom.keywords.is_empty());
    assert_eq!(
        inkfathom.evasions.as_slice(),
        [Evasion::Landwalk {
            land_subtype: "Island".to_string(),
        }]
    );
    assert!(inkfathom.spell_effect.is_empty());
    assert!(inkfathom.activated_abilities.is_empty());
    assert!(inkfathom.static_abilities.is_empty());
    let [triggered] = inkfathom.triggered_abilities.as_slice() else {
        panic!("Inkfathom Divers: one trigger");
    };
    assert_etb_look(triggered, 2, 4, "inkfathom_divers");

    let sage = face("sage_of_epityr");
    assert!(sage.keywords.is_empty());
    assert!(sage.evasions.is_empty());
    assert!(sage.spell_effect.is_empty());
    assert!(sage.activated_abilities.is_empty());
    assert!(sage.static_abilities.is_empty());
    let [triggered] = sage.triggered_abilities.as_slice() else {
        panic!("Sage of Epityr: one trigger");
    };
    assert_etb_look(triggered, 1, 4, "sage_of_epityr");

    let aven = face("aven_fateshaper");
    assert_eq!(aven.keywords, [Keyword::Flying]);
    assert!(aven.spell_effect.is_empty());
    assert!(aven.static_abilities.is_empty());
    let [triggered] = aven.triggered_abilities.as_slice() else {
        panic!("Aven Fateshaper: one trigger");
    };
    assert_etb_look(triggered, 2, 4, "aven_fateshaper");
    let [activated] = aven.activated_abilities.as_slice() else {
        panic!("Aven Fateshaper: one activated ability");
    };
    assert_eq!(
        activated.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        activated.costs,
        [AbilityCost::Mana(ManaCost::parse("{4}{U}").unwrap())]
    );
    assert_eq!(activated.effect.as_slice(), [look_effect(4)]);

    let crystal = face("crystal_seer");
    assert!(crystal.keywords.is_empty());
    assert!(crystal.spell_effect.is_empty());
    assert!(crystal.static_abilities.is_empty());
    let [triggered] = crystal.triggered_abilities.as_slice() else {
        panic!("Crystal Seer: one trigger");
    };
    assert_etb_look(triggered, 1, 4, "crystal_seer");
    let [activated] = crystal.activated_abilities.as_slice() else {
        panic!("Crystal Seer: one activated ability");
    };
    assert_eq!(
        activated.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        activated.costs,
        [AbilityCost::Mana(ManaCost::parse("{4}{U}").unwrap())]
    );
    assert_eq!(
        activated.effect.as_slice(),
        [SpellEffectKind::ReturnToOwnersHand {
            subject: EffectSubject::Source,
        }]
    );

    let halimar = face("halimar_depths");
    assert!(halimar.keywords.is_empty());
    assert!(halimar.spell_effect.is_empty());
    assert_eq!(
        halimar.color_identity(),
        [Color::Blue],
        "the {{T}}: Add {{U}} ability contributes blue color identity"
    );
    let [entry] = halimar.static_abilities.as_slice() else {
        panic!("Halimar Depths: one static ability");
    };
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        entry.definition,
        StaticAbilityDef::EntersTapped {
            affected: EntersTappedAffected::Self_,
            condition: None,
            unless_cost: None,
        }
    );
    let [triggered] = halimar.triggered_abilities.as_slice() else {
        panic!("Halimar Depths: one trigger");
    };
    assert_etb_look(triggered, 2, 3, "halimar_depths");
    let [activated] = halimar.activated_abilities.as_slice() else {
        panic!("Halimar Depths: one activated ability");
    };
    assert_eq!(
        activated.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(activated.costs, [AbilityCost::Tap]);
    assert_eq!(
        activated.effect.as_slice(),
        [SpellEffectKind::ProduceMana {
            options: vec![ManaAmount {
                u: 1,
                ..Default::default()
            }],
            commander_color_identity: false,
            restriction: None,
            conditional: None,
        }]
    );

    let seer = face("gilt-leaf_seer");
    assert!(seer.keywords.is_empty());
    assert!(seer.spell_effect.is_empty());
    assert!(seer.triggered_abilities.is_empty());
    assert!(seer.static_abilities.is_empty());
    let [activated] = seer.activated_abilities.as_slice() else {
        panic!("Gilt-Leaf Seer: one activated ability");
    };
    assert_eq!(
        activated.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        activated.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{G}").unwrap()),
            AbilityCost::Tap,
        ]
    );
    assert_eq!(activated.effect.as_slice(), [look_effect(2)]);

    let index = face("index");
    assert!(index.keywords.is_empty());
    assert!(index.triggered_abilities.is_empty());
    assert!(index.activated_abilities.is_empty());
    assert!(index.static_abilities.is_empty());
    assert_eq!(index.spell_effect.as_slice(), [look_effect(5)]);

    let discombobulate = face("discombobulate");
    assert!(discombobulate.keywords.is_empty());
    assert!(discombobulate.triggered_abilities.is_empty());
    assert!(discombobulate.activated_abilities.is_empty());
    assert!(discombobulate.static_abilities.is_empty());
    let [SpellEffectKind::CounterTargetSpell {
        spell_filter,
        unless_controller_pays,
        unless_controller_pays_by_cast_cost,
        destination: tricerules_cards::primitives::SpellCardDestination::Graveyard,
    }, look] = discombobulate.spell_effect.as_slice()
    else {
        panic!("Discombobulate: counter then look");
    };
    assert_eq!(*spell_filter, StackSpellFilter::default());
    assert!(unless_controller_pays.is_none());
    assert!(unless_controller_pays_by_cast_cost.is_none());
    assert_eq!(*look, look_effect(4));
    assert_single_creature_target_group(discombobulate, &[0], "discombobulate");
}

#[test]
fn q162_cards_fingerprint_match_pinned_oracle_text() {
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
