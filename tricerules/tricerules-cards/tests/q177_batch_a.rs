//! Registry conformance for the queue-v177 cohorts.
//!
//! * `q177-01-union-destroy-spells`: Bedevil, Fracture, Creeping Mold, Reclaiming Vines,
//!   Desecration Plague, Lava Flow, Wrecking Ball, Stream of Acid.
//! * `q177-02-filtered-destroy-spells`: Defenestrate, Crush, Saltblast, Reach of Shadows,
//!   Ultimate Price, Bramblecrush, Fragmentize, Natural State.
//! * `q177-03-filtered-exile-spells`: Pillar of Light, Vanishing Verse, Shoot Down,
//!   Celestial Purge, Isolate.
//!
//! Expected values are printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    Color, EffectSubject, Keyword, ObjectFilter, PermanentTypeFilter, PowerComparison,
    SpellEffectKind, TargetKind,
};
use tricerules_cards::{registry, CardDefinition, CardFace, Layout, ManaCost};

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
    types: &'static [&'static str],
    fingerprint: &'static str,
}

const NORMALS: &[NormalIdentity] = &[
    NormalIdentity {
        id: "bedevil",
        face_id: "bedevil",
        name: "Bedevil",
        cost: "{B}{B}{R}",
        mana_value: 3,
        colors: &[Color::Black, Color::Red],
        types: &["Instant"],
        fingerprint: "c61436e2b960021e9901d6541efdabebdae6d7cb0503e9549e4f48986625a9bc",
    },
    NormalIdentity {
        id: "fracture",
        face_id: "fracture",
        name: "Fracture",
        cost: "{W}{B}",
        mana_value: 2,
        colors: &[Color::White, Color::Black],
        types: &["Instant"],
        fingerprint: "6977c4fa378508640f8aa8141e63a52fa02cacf49d2f8baf728d754a6974d66e",
    },
    NormalIdentity {
        id: "creeping_mold",
        face_id: "creeping_mold",
        name: "Creeping Mold",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        types: &["Sorcery"],
        fingerprint: "182c6a6180f362c6a3950cd65e672c7a5729e9661e01f02a249d011305120575",
    },
    NormalIdentity {
        id: "reclaiming_vines",
        face_id: "reclaiming_vines",
        name: "Reclaiming Vines",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        types: &["Sorcery"],
        fingerprint: "182c6a6180f362c6a3950cd65e672c7a5729e9661e01f02a249d011305120575",
    },
    NormalIdentity {
        id: "desecration_plague",
        face_id: "desecration_plague",
        name: "Desecration Plague",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        types: &["Sorcery"],
        fingerprint: "17716a4193157ca010911ed1f605fc027eddaa7c73a86bf510d9ad5fb30ee5a5",
    },
    NormalIdentity {
        id: "lava_flow",
        face_id: "lava_flow",
        name: "Lava Flow",
        cost: "{3}{R}{R}",
        mana_value: 5,
        colors: &[Color::Red],
        types: &["Sorcery"],
        fingerprint: "6b53fd8c4f84307f52e39f0f4a4ed675575958fdeeb7aaf02b8930f2f5e20dab",
    },
    NormalIdentity {
        id: "wrecking_ball",
        face_id: "wrecking_ball",
        name: "Wrecking Ball",
        cost: "{2}{B}{R}",
        mana_value: 4,
        colors: &[Color::Black, Color::Red],
        types: &["Instant"],
        fingerprint: "6b53fd8c4f84307f52e39f0f4a4ed675575958fdeeb7aaf02b8930f2f5e20dab",
    },
    NormalIdentity {
        id: "stream_of_acid",
        face_id: "stream_of_acid",
        name: "Stream of Acid",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        types: &["Sorcery"],
        fingerprint: "dc00f540672c05757a606c2ab523d6df441a23b0b511937bc2eb129fb907c85d",
    },
    NormalIdentity {
        id: "defenestrate",
        face_id: "defenestrate",
        name: "Defenestrate",
        cost: "{2}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        types: &["Instant"],
        fingerprint: "b553b959fe8aaaa42b112b09db045bb2491d2d01da1baeaddb9c38d47fc1d726",
    },
    NormalIdentity {
        id: "crush",
        face_id: "crush",
        name: "Crush",
        cost: "{R}",
        mana_value: 1,
        colors: &[Color::Red],
        types: &["Instant"],
        fingerprint: "4337de644a53a3e9f2c6543e098bfd08cffbb014ad11c20d0fd792c11f6e5616",
    },
    NormalIdentity {
        id: "saltblast",
        face_id: "saltblast",
        name: "Saltblast",
        cost: "{3}{W}{W}",
        mana_value: 5,
        colors: &[Color::White],
        types: &["Sorcery"],
        fingerprint: "e516e3b48e47b94452a623a5ad8f28d945883408311aeaf9751ddd417d0452e8",
    },
    NormalIdentity {
        id: "reach_of_shadows",
        face_id: "reach_of_shadows",
        name: "Reach of Shadows",
        cost: "{4}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        types: &["Instant"],
        fingerprint: "580ba78d62c691440896795fac1773745c3ac8ace0f8dc0858b407cd60a2aaa0",
    },
    NormalIdentity {
        id: "ultimate_price",
        face_id: "ultimate_price",
        name: "Ultimate Price",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        types: &["Instant"],
        fingerprint: "2da3851db0f339589be8b67bbdaccf6d2034e418abea84225b7ea12bc03e55c7",
    },
    NormalIdentity {
        id: "bramblecrush",
        face_id: "bramblecrush",
        name: "Bramblecrush",
        cost: "{2}{G}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        types: &["Sorcery"],
        fingerprint: "616a5563cf63c5e08e974ce7c280b438c3d275f7ea6417782929d212b7b75bfc",
    },
    NormalIdentity {
        id: "fragmentize",
        face_id: "fragmentize",
        name: "Fragmentize",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        types: &["Sorcery"],
        fingerprint: "8b53f5a276a45e9f5a687bfad196ac26edd3776b67a0d4780d4ff94e7601ec2e",
    },
    NormalIdentity {
        id: "natural_state",
        face_id: "natural_state",
        name: "Natural State",
        cost: "{G}",
        mana_value: 1,
        colors: &[Color::Green],
        types: &["Instant"],
        fingerprint: "c042bd958718aed61c754cfe1042b7332c9bdb02124d63d8d39ee204d74f2790",
    },
    NormalIdentity {
        id: "pillar_of_light",
        face_id: "pillar_of_light",
        name: "Pillar of Light",
        cost: "{2}{W}",
        mana_value: 3,
        colors: &[Color::White],
        types: &["Instant"],
        fingerprint: "b5bbde95a0c4c3ca23d76ef604f336852af4c530c18e80a0498886aacf16e0ee",
    },
    NormalIdentity {
        id: "vanishing_verse",
        face_id: "vanishing_verse",
        name: "Vanishing Verse",
        cost: "{W}{B}",
        mana_value: 2,
        colors: &[Color::White, Color::Black],
        types: &["Instant"],
        fingerprint: "bf596f23600c046edcd2c8e8d5a4051e39fc8d0b3b3aa1599cdc4367cda004ac",
    },
    NormalIdentity {
        id: "shoot_down",
        face_id: "shoot_down",
        name: "Shoot Down",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        types: &["Sorcery"],
        fingerprint: "e3ab74c314c40e4737ba6548b719875836bc85bd5b73ea3c6baa62f094e88dd3",
    },
    NormalIdentity {
        id: "celestial_purge",
        face_id: "celestial_purge",
        name: "Celestial Purge",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        types: &["Instant"],
        fingerprint: "e38e57219c5119ff68ab613bed888f1196b82243493e454625fb47a91dd18847",
    },
    NormalIdentity {
        id: "isolate",
        face_id: "isolate",
        name: "Isolate",
        cost: "{W}",
        mana_value: 1,
        colors: &[Color::White],
        types: &["Instant"],
        fingerprint: "2ebad2dafa8723ff28c45ebf99fc09d543a9a746e2ed65817f5f17dc3ea65c93",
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
    assert!(f.supertypes.is_empty(), "{}: supertypes", case.id);
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        case.types,
        "{}: printed types",
        case.id
    );
    assert_eq!(f.power, None, "{}: no power", case.id);
    assert_eq!(f.toughness, None, "{}: no toughness", case.id);
    assert!(f.keywords.is_empty(), "{}: no keywords", case.id);
    assert!(
        f.activated_abilities.is_empty(),
        "{}: no activated",
        case.id
    );
    assert!(
        f.triggered_abilities.is_empty(),
        "{}: no triggered",
        case.id
    );
    assert!(f.static_abilities.is_empty(), "{}: no static", case.id);
    assert!(f.spell_program.is_none(), "{}: direct effects", case.id);
    assert!(
        registry::global().id_for_name(case.name) == Some(case.id),
        "{}: registry resolves printed name",
        case.id
    );
}

fn branch(kind: TargetKind, permanent_types: &[PermanentTypeFilter]) -> ObjectFilter {
    ObjectFilter {
        kind,
        permanent_types: permanent_types.to_vec(),
        ..ObjectFilter::default()
    }
}

fn creature() -> ObjectFilter {
    ObjectFilter {
        kind: TargetKind::Creature,
        ..ObjectFilter::default()
    }
}

fn expected_filter(id: &str) -> ObjectFilter {
    match id {
        "bedevil" => ObjectFilter {
            any_of: Some(vec![
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Artifact]),
                creature(),
                branch(
                    TargetKind::AnyPermanent,
                    &[PermanentTypeFilter::Planeswalker],
                ),
            ]),
            ..ObjectFilter::default()
        },
        "fracture" => ObjectFilter {
            any_of: Some(vec![
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Artifact]),
                branch(
                    TargetKind::AnyPermanent,
                    &[PermanentTypeFilter::Enchantment],
                ),
                branch(
                    TargetKind::AnyPermanent,
                    &[PermanentTypeFilter::Planeswalker],
                ),
            ]),
            ..ObjectFilter::default()
        },
        "creeping_mold" | "reclaiming_vines" => ObjectFilter {
            any_of: Some(vec![
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Artifact]),
                branch(
                    TargetKind::AnyPermanent,
                    &[PermanentTypeFilter::Enchantment],
                ),
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Land]),
            ]),
            ..ObjectFilter::default()
        },
        "desecration_plague" => ObjectFilter {
            any_of: Some(vec![
                branch(
                    TargetKind::AnyPermanent,
                    &[PermanentTypeFilter::Enchantment],
                ),
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Land]),
            ]),
            ..ObjectFilter::default()
        },
        "lava_flow" | "wrecking_ball" => ObjectFilter {
            any_of: Some(vec![
                creature(),
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Land]),
            ]),
            ..ObjectFilter::default()
        },
        "stream_of_acid" => ObjectFilter {
            any_of: Some(vec![
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Land]),
                ObjectFilter {
                    kind: TargetKind::Creature,
                    not_color: Some(Color::Black),
                    ..ObjectFilter::default()
                },
            ]),
            ..ObjectFilter::default()
        },
        "defenestrate" => ObjectFilter {
            kind: TargetKind::Creature,
            excluded_keywords: vec![Keyword::Flying],
            ..ObjectFilter::default()
        },
        "crush" => ObjectFilter {
            kind: TargetKind::AnyPermanent,
            permanent_types: vec![PermanentTypeFilter::Artifact],
            excluded_permanent_types: vec![PermanentTypeFilter::Creature],
            ..ObjectFilter::default()
        },
        "saltblast" => ObjectFilter {
            kind: TargetKind::AnyPermanent,
            not_color: Some(Color::White),
            ..ObjectFilter::default()
        },
        "reach_of_shadows" => ObjectFilter {
            kind: TargetKind::Creature,
            min_colors: Some(1),
            ..ObjectFilter::default()
        },
        "ultimate_price" => ObjectFilter {
            kind: TargetKind::Creature,
            min_colors: Some(1),
            max_colors: Some(1),
            ..ObjectFilter::default()
        },
        "bramblecrush" => ObjectFilter {
            kind: TargetKind::AnyPermanent,
            excluded_permanent_types: vec![PermanentTypeFilter::Creature],
            ..ObjectFilter::default()
        },
        "fragmentize" => ObjectFilter {
            kind: TargetKind::AnyPermanent,
            permanent_types: vec![
                PermanentTypeFilter::Artifact,
                PermanentTypeFilter::Enchantment,
            ],
            max_mana_value: Some(4),
            ..ObjectFilter::default()
        },
        "natural_state" => ObjectFilter {
            kind: TargetKind::AnyPermanent,
            permanent_types: vec![
                PermanentTypeFilter::Artifact,
                PermanentTypeFilter::Enchantment,
            ],
            max_mana_value: Some(3),
            ..ObjectFilter::default()
        },
        "pillar_of_light" => ObjectFilter {
            kind: TargetKind::Creature,
            toughness: Some(PowerComparison::AtLeast(4)),
            ..ObjectFilter::default()
        },
        "vanishing_verse" => ObjectFilter {
            kind: TargetKind::AnyPermanent,
            min_colors: Some(1),
            max_colors: Some(1),
            ..ObjectFilter::default()
        },
        "shoot_down" => ObjectFilter {
            any_of: Some(vec![
                branch(TargetKind::AnyPermanent, &[PermanentTypeFilter::Artifact]),
                branch(
                    TargetKind::AnyPermanent,
                    &[PermanentTypeFilter::Enchantment],
                ),
                ObjectFilter {
                    kind: TargetKind::Creature,
                    required_keywords: vec![Keyword::Flying],
                    ..ObjectFilter::default()
                },
            ]),
            ..ObjectFilter::default()
        },
        "celestial_purge" => ObjectFilter {
            any_of: Some(vec![
                ObjectFilter {
                    kind: TargetKind::AnyPermanent,
                    is_color: Some(Color::Black),
                    ..ObjectFilter::default()
                },
                ObjectFilter {
                    kind: TargetKind::AnyPermanent,
                    is_color: Some(Color::Red),
                    ..ObjectFilter::default()
                },
            ]),
            ..ObjectFilter::default()
        },
        "isolate" => ObjectFilter {
            kind: TargetKind::AnyPermanent,
            min_mana_value: Some(1),
            max_mana_value: Some(1),
            ..ObjectFilter::default()
        },
        other => panic!("{other}: no expected filter"),
    }
}

fn assert_single_chosen(face_id: &str, effect: &SpellEffectKind, destroy: bool) {
    let subject = match (destroy, effect) {
        (true, SpellEffectKind::Destroy { subject }) => subject,
        (
            false,
            SpellEffectKind::Exile {
                subject,
                linked_exile_id: None,
            },
        ) => subject,
        _ => panic!("{face_id}: wrong effect primitive"),
    };
    let EffectSubject::Chosen(filter) = subject else {
        panic!("{face_id}: chosen target subject");
    };
    assert_eq!(
        **filter,
        expected_filter(face_id),
        "{face_id}: exact typed target filter"
    );
    let f = face(face_id);
    let targeting = f
        .targeting
        .as_ref()
        .unwrap_or_else(|| panic!("{face_id}: explicit targeting"));
    assert_eq!(targeting.groups.len(), 1, "{face_id}: one target group");
    assert_eq!(
        (targeting.groups[0].min, targeting.groups[0].max),
        (1, 1),
        "{face_id}: exactly one target"
    );
    assert_eq!(
        targeting.groups[0].effect_indices,
        vec![0],
        "{face_id}: target applies to the effect"
    );
    assert_eq!(f.spell_effect.len(), 1, "{face_id}: one effect");
}

const UNION_IDS: &[&str] = &[
    "bedevil",
    "fracture",
    "creeping_mold",
    "reclaiming_vines",
    "desecration_plague",
    "lava_flow",
    "wrecking_ball",
    "stream_of_acid",
];

const FILTERED_DESTROY_IDS: &[&str] = &[
    "defenestrate",
    "crush",
    "saltblast",
    "reach_of_shadows",
    "ultimate_price",
    "bramblecrush",
    "fragmentize",
    "natural_state",
];

const FILTERED_EXILE_IDS: &[&str] = &[
    "pillar_of_light",
    "vanishing_verse",
    "shoot_down",
    "celestial_purge",
    "isolate",
];

#[test]
fn q177_batch_identity_matches_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q177_union_destroy_spells_match_printed_shapes() {
    for id in UNION_IDS {
        let f = face(id);
        assert_eq!(f.spell_effect.len(), 1, "{id}");
        assert_single_chosen(id, &f.spell_effect[0], true);
    }
}

#[test]
fn q177_filtered_destroy_spells_match_printed_shapes() {
    for id in FILTERED_DESTROY_IDS {
        let f = face(id);
        assert_eq!(f.spell_effect.len(), 1, "{id}");
        assert_single_chosen(id, &f.spell_effect[0], true);
    }
}

#[test]
fn q177_filtered_exile_spells_match_printed_shapes() {
    for id in FILTERED_EXILE_IDS {
        let f = face(id);
        assert_eq!(f.spell_effect.len(), 1, "{id}");
        assert_single_chosen(id, &f.spell_effect[0], false);
    }
}

#[test]
fn q177_cards_fingerprint_match_pinned_oracle_text() {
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
