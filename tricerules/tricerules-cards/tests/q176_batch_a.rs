//! Registry conformance for the queue-v176 cohorts.
//!
//! * `q176-01-protection-choice-spells`: Gods Willing, Center Soul, Emerge Unscathed, Shelter.
//! * `q176-02-flashback-simple-spells`: Homestead Courage, Flaring Pain, Dreams of Laguna,
//!   Faithful Mending.
//! * `q176-03-cycling-two-spells`: Without Weakness, Stinging Shot, Fend Off, Rebuild.
//!
//! Expected values are printed source data from the pinned bulk or printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, Amount, CounterKind, DiscardQuantity, EffectSubject, Keyword,
    LibraryPartitionKind, PermanentTypeFilter, PlayerRecipient, ProtectionGrant, ProtectionQuality,
    SpellEffectKind, SpellKeyword, TargetController, TargetKind,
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
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    power: Option<i32>,
    toughness: Option<i32>,
    keywords: &'static [Keyword],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "gods_willing",
        face_id: "gods_willing",
        name: "Gods Willing",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "b135301e4b9bee51413d9d6d99bf83181962ddbaf2ab168749116953d05c6e0a",
    },
    NormalIdentity {
        id: "center_soul",
        face_id: "center_soul",
        name: "Center Soul",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "75aa4e8e4b2ba7f6c6339077ce8fb6e6240ce2bd4382e032eb79c67e4fe2dffd",
    },
    NormalIdentity {
        id: "emerge_unscathed",
        face_id: "emerge_unscathed",
        name: "Emerge Unscathed",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "75aa4e8e4b2ba7f6c6339077ce8fb6e6240ce2bd4382e032eb79c67e4fe2dffd",
    },
    NormalIdentity {
        id: "shelter",
        face_id: "shelter",
        name: "Shelter",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "f26a939da3fc95c647202913ea1c9df9f31d66c937891d44c760eaae39030b16",
    },
    NormalIdentity {
        id: "homestead_courage",
        face_id: "homestead_courage",
        name: "Homestead Courage",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "b29852667c5dc6864020a38514d2f050bbd727c87e9bd6fe7ea68c1564e2603a",
    },
    NormalIdentity {
        id: "flaring_pain",
        face_id: "flaring_pain",
        name: "Flaring Pain",
        cost: "{1}{R}",
        mana_value: 2,
        colors: &[Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "afc30fc3891e05f156d15f733517ed5f1ce59e21bae135ccb2a78f64a67cfe8d",
    },
    NormalIdentity {
        id: "dreams_of_laguna",
        face_id: "dreams_of_laguna",
        name: "Dreams of Laguna",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "4faf490a057a6fb8859249298bbcd5ce7c4bca1c8efecaaeb15d8ede46dbec04",
    },
    NormalIdentity {
        id: "faithful_mending",
        face_id: "faithful_mending",
        name: "Faithful Mending",
        cost: "{W}{U}",
        mana_value: 2,
        colors: &[Color::White, Color::Blue],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "b4fb7ee4f38fd35d3b8a4f8c761c632a6e5af6e4483b31cffdf251c0e62c4655",
    },
    NormalIdentity {
        id: "without_weakness",
        face_id: "without_weakness",
        name: "Without Weakness",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "00998eacdb7bfeb80209fd8611a0a098d38c9f1ac3b9bf82f8293ceaaecd65a8",
    },
    NormalIdentity {
        id: "stinging_shot",
        face_id: "stinging_shot",
        name: "Stinging Shot",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "51053b33f1b84f97ead39f599514d4765bd54170c2b0703e5e46195556412341",
    },
    NormalIdentity {
        id: "fend_off",
        face_id: "fend_off",
        name: "Fend Off",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "e1edeb914d80653e205d27b75574225b0c18cb837b1aaf798b6d36449d6a49e3",
    },
    NormalIdentity {
        id: "rebuild",
        face_id: "rebuild",
        name: "Rebuild",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        keywords: &[],
        fingerprint: "7d6dcc4c950f451cdb7f7f9c0d3fc28e3a676bbbf3f82dc23cef2a74a5ac21db",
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
        card.color_identity(),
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
fn q176_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

fn assert_chosen_creature(
    subject: &EffectSubject,
    controller: TargetController,
    required_keywords: &[Keyword],
    label: &str,
) {
    let EffectSubject::Chosen(filter) = subject else {
        panic!("{label}: expected a chosen creature target");
    };
    assert_eq!(
        filter.kind,
        TargetKind::Creature,
        "{label}: creature filter"
    );
    assert_eq!(filter.controller, controller, "{label}: controller scope");
    assert_eq!(
        filter.required_keywords, required_keywords,
        "{label}: required keywords"
    );
}

fn assert_chosen_five_color_protection(effect: &SpellEffectKind, label: &str) {
    let SpellEffectKind::GrantProtection {
        subject,
        protection,
    } = effect
    else {
        panic!("{label}: expected GrantProtection");
    };
    assert_chosen_creature(subject, TargetController::You, &[], label);
    assert_eq!(
        protection,
        &ProtectionGrant::Choose(vec![
            ProtectionQuality::Color(Color::White),
            ProtectionQuality::Color(Color::Blue),
            ProtectionQuality::Color(Color::Black),
            ProtectionQuality::Color(Color::Red),
            ProtectionQuality::Color(Color::Green),
        ]),
        "{label}: all five colors in printed choice order"
    );
}

fn assert_single_target_group(e: &CardFace, label: &str, effect_indices: &[u32]) {
    let groups = &e
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{label}: explicit targeting"))
        .groups;
    assert_eq!(groups.len(), 1, "{label}: one target group");
    assert_eq!((groups[0].min, groups[0].max), (1, 1), "{label}");
    assert_eq!(groups[0].effect_indices, effect_indices, "{label}");
}

#[test]
fn q176_protection_choice_spells_match_printed_shapes() {
    for (id, payment, second, rebounded) in [
        ("gods_willing", "{W}", Some("scry"), false),
        ("center_soul", "{1}{W}", None, true),
        ("emerge_unscathed", "{W}", None, true),
        ("shelter", "{1}{W}", Some("draw"), false),
    ] {
        let f = face(id);
        assert_eq!(f.mana_cost, cost(payment), "{id}: printed cost");
        assert!(f.keywords.is_empty(), "{id}: no permanent keyword");
        assert_eq!(
            f.spell_keywords,
            if rebounded {
                vec![SpellKeyword::Rebound]
            } else {
                Vec::new()
            },
            "{id}: Rebound spell keyword"
        );
        assert!(f.flashback_cost.is_none(), "{id}: no flashback");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        let expected_len = if second.is_some() { 2 } else { 1 };
        assert_eq!(f.spell_effect.len(), expected_len, "{id}: effects");
        assert_chosen_five_color_protection(&f.spell_effect[0], id);
        match second {
            Some("scry") => assert!(matches!(
                f.spell_effect[1],
                SpellEffectKind::Scry {
                    count: Amount::Fixed(1)
                }
            )),
            Some("draw") => assert!(matches!(
                f.spell_effect[1],
                SpellEffectKind::Draw {
                    count: Amount::Fixed(1),
                    ..
                }
            )),
            None => {}
            Some(other) => panic!("unknown rid {other}"),
        }
        assert_single_target_group(f, id, &[0]);
    }
}

#[test]
fn q176_flashback_spells_match_printed_shapes() {
    for (id, flashback) in [
        ("homestead_courage", "{W}"),
        ("flaring_pain", "{R}"),
        ("dreams_of_laguna", "{3}{U}"),
        ("faithful_mending", "{1}{W}{U}"),
    ] {
        let f = face(id);
        assert_eq!(
            f.flashback_cost,
            Some(cost(flashback)),
            "{id}: printed flashback cost"
        );
        assert!(f.spell_keywords.is_empty(), "{id}: no spell keyword");
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}: direct legacy effects");
    }

    let homestead = face("homestead_courage");
    assert_eq!(homestead.spell_effect.len(), 2);
    assert!(matches!(
        &homestead.spell_effect[0],
        SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject,
        } if {
            assert_chosen_creature(subject, TargetController::You, &[], "homestead_courage");
            true
        }
    ));
    let SpellEffectKind::GrantKeywords { subject, keywords } = &homestead.spell_effect[1] else {
        panic!("homestead_courage: GrantKeywords");
    };
    assert_chosen_creature(subject, TargetController::You, &[], "homestead_courage");
    assert_eq!(keywords, &vec![Keyword::Vigilance]);
    assert_single_target_group(homestead, "homestead_courage", &[0, 1]);

    let flaring = face("flaring_pain");
    assert!(matches!(
        flaring.spell_effect.as_slice(),
        [SpellEffectKind::DamageCantBePreventedThisTurn]
    ));
    assert!(flaring.targeting.is_none());

    let dreams = face("dreams_of_laguna");
    assert!(matches!(
        dreams.spell_effect.as_slice(),
        [
            SpellEffectKind::LibraryPartition {
                count: 1,
                top_min: 0,
                top_max: None,
                kind: LibraryPartitionKind::Surveil,
            },
            SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }
        ]
    ));
    assert!(dreams.targeting.is_none());

    let mending = face("faithful_mending");
    assert!(matches!(
        mending.spell_effect.as_slice(),
        [
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(2),
                ..
            },
            SpellEffectKind::Draw {
                count: Amount::Fixed(2),
                ..
            },
            SpellEffectKind::Discard {
                who: PlayerRecipient::Controller,
                quantity: DiscardQuantity::Exact(2),
            }
        ]
    ));
    assert!(mending.targeting.is_none());
}

#[test]
fn q176_cycling_two_spells_match_printed_shapes() {
    for (id, payment) in [
        ("without_weakness", "{1}{B}"),
        ("stinging_shot", "{G}"),
        ("fend_off", "{1}{W}"),
        ("rebuild", "{2}{U}"),
    ] {
        let f = face(id);
        assert_eq!(f.mana_cost, cost(payment), "{id}: printed cost");
        assert!(f.flashback_cost.is_none(), "{id}");
        assert!(f.spell_keywords.is_empty(), "{id}");
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{id}: one printed activated ability");
        };
        assert_eq!(ability.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![2]),
            "{id}: printed Cycling line"
        );
        assert_eq!(ability.source_zone, AbilitySourceZone::Hand, "{id}");
        assert_eq!(
            ability.costs,
            vec![AbilityCost::Mana(cost("{2}")), AbilityCost::DiscardSelf],
            "{id}: exact Cycling {{2}} costs"
        );
        assert!(matches!(
            ability.effect.as_slice(),
            [SpellEffectKind::Draw {
                count: Amount::Fixed(1),
                ..
            }]
        ));
        assert!(ability.program.is_none(), "{id}");
        assert!(ability.targeting.is_none(), "{id}");
    }

    let weakness = face("without_weakness");
    assert!(matches!(
        &weakness.spell_effect[0],
        SpellEffectKind::GrantKeywords { subject, keywords }
            if {
                assert_chosen_creature(subject, TargetController::You, &[], "without_weakness");
                keywords == &vec![Keyword::Indestructible]
            }
    ));
    assert_single_target_group(weakness, "without_weakness", &[0]);

    let shot = face("stinging_shot");
    assert!(matches!(
        &shot.spell_effect[0],
        SpellEffectKind::PutCounters {
            counter: CounterKind::MinusOneMinusOne,
            count: Amount::Fixed(3),
            subject,
        } if {
            assert_chosen_creature(
                subject,
                TargetController::Any,
                &[Keyword::Flying],
                "stinging_shot",
            );
            true
        }
    ));
    assert_single_target_group(shot, "stinging_shot", &[0]);

    let fend = face("fend_off");
    let [SpellEffectKind::PreventAllCombatDamageByTargetTurn { target }] =
        fend.spell_effect.as_slice()
    else {
        panic!("fend_off: targeted combat damage prevention");
    };
    assert_eq!(target.kind, TargetKind::Creature);
    assert_single_target_group(fend, "fend_off", &[0]);

    let rebuild = face("rebuild");
    let [SpellEffectKind::ReturnAllToOwnersHand { kind }] = rebuild.spell_effect.as_slice() else {
        panic!("rebuild: ReturnAllToOwnersHand");
    };
    assert_eq!(kind.kind, TargetKind::AnyPermanent);
    assert_eq!(kind.permanent_types, vec![PermanentTypeFilter::Artifact]);
    assert!(rebuild.targeting.is_none());
}

#[test]
fn q176_cards_fingerprint_match_pinned_oracle_text() {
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
