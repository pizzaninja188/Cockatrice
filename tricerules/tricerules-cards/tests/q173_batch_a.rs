//! Registry conformance for the queue-v173 cohorts.
//!
//! * `q173-01-named-etb-search`: Screaming Seahawk, Avarax, Daru Cavalier, Embermage Goblin.
//! * `q173-02-single-card-tutor-spells`: fifteen one-line library-search spells.
//! * `q173-03-embalm-graveyard-copies`: Sacred Cat, Oketra's Attendant, Tah-Crop Skirmisher,
//!   Aven Initiate, Honored Hydra, Unwavering Initiate.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardSearchZone, CardTypeFilter,
    EffectSubject, InstructionKind, Keyword, PlayerRecipient, ResolutionCost, SearchDestination,
    SearchSelectionBounds, SearchZoneSelection, SpellEffectKind, TargetKind, TriggerCondition,
    ZoneCardFilter,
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
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "screaming_seahawk",
        face_id: "screaming_seahawk",
        name: "Screaming Seahawk",
        cost: "{4}{U}",
        mana_value: 5,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Bird"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "65117d54b170548561edef9eaed288ceec5693ece60bb2d84fd55515de3cdb6a",
    },
    NormalIdentity {
        id: "avarax",
        face_id: "avarax",
        name: "Avarax",
        cost: "{3}{R}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Beast"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "00c1c69bc19834c58b527d1af72c2b4119760e3cc98479a5d9b3b9a92e50195a",
    },
    NormalIdentity {
        id: "daru_cavalier",
        face_id: "daru_cavalier",
        name: "Daru Cavalier",
        cost: "{3}{W}",
        mana_value: 4,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Soldier"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "8c08fd99a0473814383187c3ee18ccfa31c37b50fcbe8e2ff79f1406c8c0ee71",
    },
    NormalIdentity {
        id: "embermage_goblin",
        face_id: "embermage_goblin",
        name: "Embermage Goblin",
        cost: "{3}{R}",
        mana_value: 4,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Goblin", "Wizard"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "ab2e058fa2cff8042ab241d637bccb25857451a6497f09dc785da1b705f8bcf3",
    },
    NormalIdentity {
        id: "call_the_gatewatch",
        face_id: "call_the_gatewatch",
        name: "Call the Gatewatch",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "7c9ea527cb1a6a63f418022997de9ae4f2966a8671d4191cbea51d3eeb980fc5",
    },
    NormalIdentity {
        id: "cateran_summons",
        face_id: "cateran_summons",
        name: "Cateran Summons",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "c90d8b6d4b5c0ea9cdd3e93e5645958bd4e151f42f793489312cd46e0338a08e",
    },
    NormalIdentity {
        id: "eerie_procession",
        face_id: "eerie_procession",
        name: "Eerie Procession",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery", "Arcane"],
        power: None,
        toughness: None,
        fingerprint: "df7f0151bc7f6b9f0bfb2a7d5a365242959e4f76cbc66122439faf41fa718faa",
    },
    NormalIdentity {
        id: "eladamris_call",
        face_id: "eladamris_call",
        name: "Eladamri's Call",
        cost: "{G}{W}",
        mana_value: 2,
        colors: &[Color::Green, Color::White],
        color_identity: &[Color::White, Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "4d76ce03e1640e3bba64c450048373c4cdf1e8411debc18db2d32c72d74e7544",
    },
    NormalIdentity {
        id: "fabricate",
        face_id: "fabricate",
        name: "Fabricate",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "89935eef7baef80c6f616448109b71332a1c105f50715fcc8db587a0e3ca2dda",
    },
    NormalIdentity {
        id: "idyllic_tutor",
        face_id: "idyllic_tutor",
        name: "Idyllic Tutor",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "292ddc5052d9ed5d4e0b83508e71d56274baf77cd807caf28d07b94f8c19240f",
    },
    NormalIdentity {
        id: "merchant_scroll",
        face_id: "merchant_scroll",
        name: "Merchant Scroll",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "139a596a57f86fed5428acad87ac3fbe97efaad602a16ce63ae7013d112603bd",
    },
    NormalIdentity {
        id: "open_the_armory",
        face_id: "open_the_armory",
        name: "Open the Armory",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "25cbb083e5343a3dd2fc128c9fdb95c16db4cf7706b4deb354e5de487c1c060b",
    },
    NormalIdentity {
        id: "open_the_gates",
        face_id: "open_the_gates",
        name: "Open the Gates",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "40c3ba755b5c1c39f1586fee92e8ec25ff09d4ace667a164f21574170da3a852",
    },
    NormalIdentity {
        id: "safewright_quest",
        face_id: "safewright_quest",
        name: "Safewright Quest",
        cost: "{G/W}",
        mana_value: 1,
        colors: &[Color::Green, Color::White],
        color_identity: &[Color::White, Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "95c2e2f95339f293af2724f39dfb83ec918d8cf1c8c6b24b11707be50b207132",
    },
    NormalIdentity {
        id: "sarkhans_triumph",
        face_id: "sarkhans_triumph",
        name: "Sarkhan's Triumph",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "5a89b2e6d6437c5f4a6c53d3034ce66900afba305e8661dd10b1d9fae9f0e125",
    },
    NormalIdentity {
        id: "solve_the_equation",
        face_id: "solve_the_equation",
        name: "Solve the Equation",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "e2129284aa47575a50786643af3c842b1690171537b5f0222db270740091555e",
    },
    NormalIdentity {
        id: "steelshapers_gift",
        face_id: "steelshapers_gift",
        name: "Steelshaper's Gift",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "498873c5e70690e7559c8f4ff3f58840519199006981926bcd9ef159970417f3",
    },
    NormalIdentity {
        id: "sylvan_scrying",
        face_id: "sylvan_scrying",
        name: "Sylvan Scrying",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "f134548e082ade7613a939b4f470bf15b3e89336b883957261373a0af0e8e387",
    },
    NormalIdentity {
        id: "time_of_need",
        face_id: "time_of_need",
        name: "Time of Need",
        cost: "{1}{G}",
        mana_value: 2,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "a108f80ae9b4a1a2f464817ee4c4322dc097829abd00426e575b3e2a372d54b6",
    },
    NormalIdentity {
        id: "sacred_cat",
        face_id: "sacred_cat",
        name: "Sacred Cat",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Cat"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "53973dd1cc6b368af1405bd2a16051d0a54d0b936195dfdaa79fff7be8545cac",
    },
    NormalIdentity {
        id: "oketras_attendant",
        face_id: "oketras_attendant",
        name: "Oketra's Attendant",
        cost: "{3}{W}{W}",
        mana_value: 5,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Bird", "Soldier"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "84b0491acefc18e4960210f3c3667187c7b8d55e8076a2d4b7a09b67de9ae23f",
    },
    NormalIdentity {
        id: "tah-crop_skirmisher",
        face_id: "tah_crop_skirmisher",
        name: "Tah-Crop Skirmisher",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Snake", "Warrior"],
        power: Some(2),
        toughness: Some(1),
        fingerprint: "d7ed4242c0e8d51e7eb3f896f4f4bd5531808b0f826fcda3c065c48b3b87d920",
    },
    NormalIdentity {
        id: "aven_initiate",
        face_id: "aven_initiate",
        name: "Aven Initiate",
        cost: "{3}{U}",
        mana_value: 4,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Bird", "Warrior"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "524c5aa1e3e8e9de049ddd08b8b649f12d8b9005423bb3d9e1d4bc6b11421144",
    },
    NormalIdentity {
        id: "honored_hydra",
        face_id: "honored_hydra",
        name: "Honored Hydra",
        cost: "{5}{G}",
        mana_value: 6,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Creature", "Snake", "Hydra"],
        power: Some(6),
        toughness: Some(6),
        fingerprint: "51053857b65044911d068d7531abbc4a375186002697ccfb9171499643eef789",
    },
    NormalIdentity {
        id: "unwavering_initiate",
        face_id: "unwavering_initiate",
        name: "Unwavering Initiate",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Creature", "Human", "Warrior"],
        power: Some(3),
        toughness: Some(2),
        fingerprint: "3dd6812dc1d975865784602eef0f48abdafbabf9b104380db59eeb4a7668d19d",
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
    assert_eq!(
        registry::global().id_for_name(case.name),
        Some(case.id),
        "{}: registry resolves printed name to canonical id",
        case.id
    );
}

#[test]
fn q173_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q173_named_etb_search_matches_printed_programs() {
    let cases = [
        (
            "screaming_seahawk",
            "Screaming Seahawk",
            2u16,
            &[Keyword::Flying][..],
            false,
        ),
        ("avarax", "Avarax", 2, &[Keyword::Haste][..], true),
        (
            "daru_cavalier",
            "Daru Cavalier",
            2,
            &[Keyword::FirstStrike][..],
            false,
        ),
        ("embermage_goblin", "Embermage Goblin", 1, &[][..], true),
    ];
    for (id, name, line, keywords, has_activated) in cases {
        let card = face(id);
        assert!(card.spell_effect.is_empty(), "{id}");
        assert!(card.spell_program.is_none(), "{id}");
        assert!(card.static_abilities.is_empty(), "{id}");
        assert!(card.targeting.is_none(), "{id}");
        assert_eq!(card.keywords, keywords, "{id}: printed keywords");
        let [trigger] = card.triggered_abilities.as_slice() else {
            panic!("{id}: one enter trigger");
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{id}");
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed trigger line"
        );
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert!(trigger.effect.is_empty(), "{id}");
        assert!(
            trigger.targeting.is_none(),
            "{id}: the search does not target"
        );
        assert!(!trigger.may, "{id}");
        let program = trigger
            .program
            .as_ref()
            .unwrap_or_else(|| panic!("{id}: search program"));
        let [choose_step] = program.body.steps.as_slice() else {
            panic!("{id}: one optional choose step");
        };
        let InstructionKind::Choose {
            optional,
            chooser,
            branches,
            otherwise,
            ..
        } = &choose_step.kind
        else {
            panic!("{id}: expected Choose instruction");
        };
        assert!(*optional, "{id}: you may search");
        assert_eq!(*chooser, PlayerRecipient::Controller, "{id}");
        assert!(otherwise.steps.is_empty(), "{id}: decline does nothing");
        let [branch] = branches.as_slice() else {
            panic!("{id}: one search branch");
        };
        assert_eq!(branch.cost, ResolutionCost::None, "{id}");
        let [search_step] = branch.body.steps.as_slice() else {
            panic!("{id}: one search instruction");
        };
        let InstructionKind::Perform(search) = &search_step.kind else {
            panic!("{id}: Perform(SearchLibrary)");
        };
        let SpellEffectKind::SearchLibrary {
            optional,
            count,
            filter,
            zones,
            destination,
            shuffle,
            reveal,
            selection_bounds,
            ..
        } = search.as_ref()
        else {
            panic!("{id}: expected SearchLibrary, got {search:?}");
        };
        assert!(!*optional, "{id}: optionality belongs to the Choose");
        assert_eq!(*count, 1, "{id}");
        assert_eq!(
            filter,
            &Some(ZoneCardFilter {
                exact_name: Some(name.to_string()),
                ..ZoneCardFilter::default()
            }),
            "{id}: exact printed card name"
        );
        assert_eq!(
            zones,
            &SearchZoneSelection::Fixed(vec![CardSearchZone::Library]),
            "{id}"
        );
        assert_eq!(*destination, SearchDestination::Hand, "{id}");
        assert!(*shuffle, "{id}");
        assert!(*reveal, "{id}");
        assert_eq!(
            *selection_bounds,
            Some(SearchSelectionBounds { min: 0, max: 1 }),
            "{id}: may fail to find or choose one"
        );
        assert_eq!(
            card.activated_abilities.len(),
            usize::from(has_activated),
            "{id}"
        );
    }

    let avarax = face("avarax");
    let [pump] = avarax.activated_abilities.as_slice() else {
        panic!("Avarax: one pump ability");
    };
    assert_eq!(pump.ability_id.as_str(), "activated_01");
    assert_eq!(pump.presentation, AbilityPresentation::OracleLines(vec![3]));
    assert_eq!(pump.source_zone, AbilitySourceZone::Battlefield);
    assert_eq!(pump.costs, vec![AbilityCost::Mana(cost("{1}{R}"))]);
    assert_eq!(pump.timing, ActivationTiming::Normal);
    assert!(matches!(
        pump.effect.as_slice(),
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            subject: EffectSubject::Source,
            ..
        }]
    ));

    let goblin = face("embermage_goblin");
    let [ping] = goblin.activated_abilities.as_slice() else {
        panic!("Embermage Goblin: one ping ability");
    };
    assert_eq!(ping.ability_id.as_str(), "activated_01");
    assert_eq!(ping.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(ping.source_zone, AbilitySourceZone::Battlefield);
    assert_eq!(ping.costs, vec![AbilityCost::Tap]);
    assert_eq!(ping.timing, ActivationTiming::Normal);
    assert!(matches!(
        ping.effect.as_slice(),
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(1),
            target,
        }] if target.kind == TargetKind::AnyTarget
    ));
}

fn leaf(
    card_type: Option<CardTypeFilter>,
    subtypes: &[&str],
    supertypes: &[&str],
    color: Option<Color>,
) -> ZoneCardFilter {
    ZoneCardFilter {
        card_type,
        required_subtypes: subtypes.iter().map(|value| (*value).to_string()).collect(),
        required_supertypes: supertypes
            .iter()
            .map(|value| (*value).to_string())
            .collect(),
        is_color: color,
        ..ZoneCardFilter::default()
    }
}

fn any_of(branches: Vec<ZoneCardFilter>) -> ZoneCardFilter {
    ZoneCardFilter {
        any_of: Some(branches),
        ..ZoneCardFilter::default()
    }
}

fn expected_tutor_filter(id: &str) -> ZoneCardFilter {
    match id {
        "call_the_gatewatch" => leaf(Some(CardTypeFilter::Planeswalker), &[], &[], None),
        "cateran_summons" => leaf(None, &["Mercenary"], &[], None),
        "eerie_procession" => leaf(None, &["Arcane"], &[], None),
        "eladamris_call" => leaf(Some(CardTypeFilter::Creature), &[], &[], None),
        "fabricate" => leaf(Some(CardTypeFilter::Artifact), &[], &[], None),
        "idyllic_tutor" => leaf(Some(CardTypeFilter::Enchantment), &[], &[], None),
        "merchant_scroll" => leaf(Some(CardTypeFilter::Instant), &[], &[], Some(Color::Blue)),
        "open_the_armory" => any_of(vec![
            leaf(None, &["Aura"], &[], None),
            leaf(None, &["Equipment"], &[], None),
        ]),
        "open_the_gates" => any_of(vec![
            leaf(Some(CardTypeFilter::BasicLand), &[], &[], None),
            leaf(None, &["Gate"], &[], None),
        ]),
        "safewright_quest" => any_of(vec![
            leaf(None, &["Forest"], &[], None),
            leaf(None, &["Plains"], &[], None),
        ]),
        "sarkhans_triumph" => leaf(Some(CardTypeFilter::Creature), &["Dragon"], &[], None),
        "solve_the_equation" => any_of(vec![
            leaf(Some(CardTypeFilter::Instant), &[], &[], None),
            leaf(Some(CardTypeFilter::Sorcery), &[], &[], None),
        ]),
        "steelshapers_gift" => leaf(None, &["Equipment"], &[], None),
        "sylvan_scrying" => leaf(Some(CardTypeFilter::Land), &[], &[], None),
        "time_of_need" => leaf(Some(CardTypeFilter::Creature), &[], &["Legendary"], None),
        other => panic!("unexpected tutor {other}"),
    }
}

#[test]
fn q173_single_card_tutor_spells_match_printed_search() {
    let ids = [
        "call_the_gatewatch",
        "cateran_summons",
        "eerie_procession",
        "eladamris_call",
        "fabricate",
        "idyllic_tutor",
        "merchant_scroll",
        "open_the_armory",
        "open_the_gates",
        "safewright_quest",
        "sarkhans_triumph",
        "solve_the_equation",
        "steelshapers_gift",
        "sylvan_scrying",
        "time_of_need",
    ];
    for id in ids {
        let card = face(id);
        assert!(card.keywords.is_empty(), "{id}");
        assert!(card.static_abilities.is_empty(), "{id}");
        assert!(card.triggered_abilities.is_empty(), "{id}");
        assert!(card.activated_abilities.is_empty(), "{id}");
        assert!(card.spell_program.is_none(), "{id}");
        assert!(card.targeting.is_none(), "{id}");
        let [SpellEffectKind::SearchLibrary {
            who,
            optional,
            count,
            filter,
            zones,
            destination,
            shuffle,
            reveal,
            selection_bounds,
            ..
        }] = card.spell_effect.as_slice()
        else {
            panic!("{id}: one direct SearchLibrary");
        };
        assert_eq!(*who, PlayerRecipient::Controller, "{id}");
        assert!(!*optional, "{id}");
        assert_eq!(*count, 1, "{id}");
        assert_eq!(
            filter,
            &Some(expected_tutor_filter(id)),
            "{id}: printed filter"
        );
        assert_eq!(
            zones,
            &SearchZoneSelection::Fixed(vec![CardSearchZone::Library]),
            "{id}"
        );
        assert_eq!(*destination, SearchDestination::Hand, "{id}");
        assert!(*shuffle, "{id}");
        assert!(*reveal, "{id}");
        assert_eq!(*selection_bounds, None, "{id}: direct legacy search");
    }
}

struct EmbalmCase {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    types: &'static [&'static str],
    power: i32,
    toughness: i32,
    keywords: &'static [Keyword],
    cycling: bool,
    embalm_cost: &'static str,
    embalm_line: u16,
    token: &'static str,
    token_types: &'static [&'static str],
}

const EMBALM_CASES: &[EmbalmCase] = &[
    EmbalmCase {
        id: "sacred_cat",
        name: "Sacred Cat",
        cost: "{W}",
        types: &["Creature", "Cat"],
        power: 1,
        toughness: 1,
        keywords: &[Keyword::Lifelink],
        cycling: false,
        embalm_cost: "{W}",
        embalm_line: 2,
        token: "sacred_cat_w_1_1_zombie_cat",
        token_types: &["Creature", "Cat", "Zombie"],
    },
    EmbalmCase {
        id: "oketras_attendant",
        name: "Oketra's Attendant",
        cost: "{3}{W}{W}",
        types: &["Creature", "Bird", "Soldier"],
        power: 3,
        toughness: 3,
        keywords: &[Keyword::Flying],
        cycling: true,
        embalm_cost: "{3}{W}{W}",
        embalm_line: 3,
        token: "oketras_attendant_w_3_3_zombie_bird_soldier",
        token_types: &["Creature", "Bird", "Soldier", "Zombie"],
    },
    EmbalmCase {
        id: "tah-crop_skirmisher",
        name: "Tah-Crop Skirmisher",
        cost: "{1}{U}",
        types: &["Creature", "Snake", "Warrior"],
        power: 2,
        toughness: 1,
        keywords: &[],
        cycling: false,
        embalm_cost: "{3}{U}",
        embalm_line: 1,
        token: "tah-crop_skirmisher_w_2_1_zombie_snake_warrior",
        token_types: &["Creature", "Snake", "Warrior", "Zombie"],
    },
    EmbalmCase {
        id: "aven_initiate",
        name: "Aven Initiate",
        cost: "{3}{U}",
        types: &["Creature", "Bird", "Warrior"],
        power: 3,
        toughness: 2,
        keywords: &[Keyword::Flying],
        cycling: false,
        embalm_cost: "{6}{U}",
        embalm_line: 2,
        token: "aven_initiate_w_3_2_zombie_bird_warrior",
        token_types: &["Creature", "Bird", "Warrior", "Zombie"],
    },
    EmbalmCase {
        id: "honored_hydra",
        name: "Honored Hydra",
        cost: "{5}{G}",
        types: &["Creature", "Snake", "Hydra"],
        power: 6,
        toughness: 6,
        keywords: &[Keyword::Trample],
        cycling: false,
        embalm_cost: "{3}{G}",
        embalm_line: 2,
        token: "honored_hydra_w_6_6_zombie_snake_hydra",
        token_types: &["Creature", "Snake", "Hydra", "Zombie"],
    },
    EmbalmCase {
        id: "unwavering_initiate",
        name: "Unwavering Initiate",
        cost: "{2}{W}",
        types: &["Creature", "Human", "Warrior"],
        power: 3,
        toughness: 2,
        keywords: &[Keyword::Vigilance],
        cycling: false,
        embalm_cost: "{4}{W}",
        embalm_line: 2,
        token: "unwavering_initiate_w_3_2_zombie_human_warrior",
        token_types: &["Creature", "Human", "Warrior", "Zombie"],
    },
];

#[test]
fn q173_embalm_cards_match_printed_graveyard_abilities() {
    for case in EMBALM_CASES {
        let card = face(case.id);
        assert!(card.spell_effect.is_empty(), "{}", case.id);
        assert!(card.spell_program.is_none(), "{}", case.id);
        assert!(card.triggered_abilities.is_empty(), "{}", case.id);
        assert!(card.static_abilities.is_empty(), "{}", case.id);
        assert!(card.targeting.is_none(), "{}", case.id);
        assert_eq!(card.mana_cost, cost(case.cost), "{}", case.id);
        assert_eq!(
            card.types.iter().map(String::as_str).collect::<Vec<_>>(),
            case.types,
            "{}",
            case.id
        );
        assert_eq!(card.power, Some(case.power), "{}", case.id);
        assert_eq!(card.toughness, Some(case.toughness), "{}", case.id);
        assert_eq!(card.keywords, case.keywords, "{}", case.id);
        let abilities = card.activated_abilities.as_slice();
        if case.cycling {
            assert_eq!(abilities.len(), 2, "{}: cycling and embalm", case.id);
            let cycling = &abilities[0];
            assert_eq!(cycling.ability_id.as_str(), "activated_01", "{}", case.id);
            assert_eq!(
                cycling.presentation,
                AbilityPresentation::OracleLines(vec![2]),
                "{}: printed cycling line",
                case.id
            );
            assert_eq!(cycling.source_zone, AbilitySourceZone::Hand, "{}", case.id);
            assert_eq!(
                cycling.costs,
                vec![AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf],
                "{}: cycling cost",
                case.id
            );
            assert_eq!(cycling.timing, ActivationTiming::Normal, "{}", case.id);
            assert!(matches!(
                cycling.effect.as_slice(),
                [SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }]
            ));
        } else {
            assert_eq!(abilities.len(), 1, "{}: embalm only", case.id);
        }
        let embalm = abilities.last().expect("embalm ability");
        assert_eq!(
            embalm.ability_id.as_str(),
            if case.cycling {
                "activated_02"
            } else {
                "activated_01"
            },
            "{}",
            case.id
        );
        assert_eq!(
            embalm.presentation,
            AbilityPresentation::OracleLines(vec![case.embalm_line]),
            "{}: printed embalm line",
            case.id
        );
        assert_eq!(
            embalm.source_zone,
            AbilitySourceZone::Graveyard,
            "{}",
            case.id
        );
        assert_eq!(embalm.timing, ActivationTiming::SorcerySpeed, "{}", case.id);
        assert!(embalm.program.is_none(), "{}", case.id);
        assert!(embalm.targeting.is_none(), "{}", case.id);
        assert_eq!(
            embalm.costs,
            vec![
                AbilityCost::Mana(cost(case.embalm_cost)),
                AbilityCost::ExileSelf
            ],
            "{}: embalm cost",
            case.id
        );
        let [SpellEffectKind::CreateTokens { token, count, .. }] = embalm.effect.as_slice() else {
            panic!("{}: one token creation", case.id);
        };
        assert_eq!(token, case.token, "{}", case.id);
        assert_eq!(*count, Amount::Fixed(1), "{}", case.id);
    }
}

#[test]
fn q173_embalm_tokens_carry_exact_white_zombie_copies() {
    for case in EMBALM_CASES {
        let token = definition(case.token);
        assert!(registry::global().is_token(case.token), "{}", case.id);
        assert_eq!(token.name, case.name, "{}: token name", case.id);
        assert_eq!(token.face_count(), 1, "{}", case.id);
        let f = token.primary_face();
        let expected_face_id = if case.id == "tah-crop_skirmisher" {
            "tah_crop_skirmisher_w_2_1_zombie_snake_warrior"
        } else {
            case.token
        };
        assert_eq!(f.face_id.as_str(), expected_face_id, "{}", case.id);
        assert_eq!(f.name, case.name, "{}", case.id);
        assert_eq!(f.mana_cost.to_string(), "", "{}: no mana cost", case.id);
        assert_eq!(f.mana_cost.mana_value(), 0, "{}: MV 0", case.id);
        assert_eq!(
            f.colors_override,
            Some(vec![Color::White]),
            "{}: white",
            case.id
        );
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            case.token_types,
            "{}: types + Zombie",
            case.id
        );
        assert_eq!(f.power, Some(case.power), "{}: printed power", case.id);
        assert_eq!(
            f.toughness,
            Some(case.toughness),
            "{}: printed toughness",
            case.id
        );
        assert_eq!(f.keywords, case.keywords, "{}: printed keywords", case.id);
        let abilities = f.activated_abilities.as_slice();
        assert_eq!(
            abilities.len(),
            if case.cycling { 2 } else { 1 },
            "{}",
            case.id
        );
        if case.cycling {
            let cycling = &abilities[0];
            assert_eq!(cycling.source_zone, AbilitySourceZone::Hand, "{}", case.id);
            assert_eq!(
                cycling.costs,
                vec![AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf],
                "{}",
                case.id
            );
            assert_eq!(
                cycling.presentation,
                AbilityPresentation::Fallback,
                "{}",
                case.id
            );
        }
        let embalm = abilities.last().expect("copied embalm ability");
        assert_eq!(
            embalm.source_zone,
            AbilitySourceZone::Graveyard,
            "{}",
            case.id
        );
        assert_eq!(embalm.timing, ActivationTiming::SorcerySpeed, "{}", case.id);
        assert_eq!(
            embalm.presentation,
            AbilityPresentation::Fallback,
            "{}",
            case.id
        );
        assert_eq!(
            embalm.costs,
            vec![
                AbilityCost::Mana(cost(case.embalm_cost)),
                AbilityCost::ExileSelf
            ],
            "{}: copied cost",
            case.id
        );
        let [SpellEffectKind::CreateTokens { token, count, .. }] = embalm.effect.as_slice() else {
            panic!("{}: copied token creation", case.id);
        };
        assert_eq!(token, case.token, "{}", case.id);
        assert_eq!(*count, Amount::Fixed(1), "{}", case.id);
    }
}

#[test]
fn q173_cards_fingerprint_match_pinned_oracle_text() {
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
