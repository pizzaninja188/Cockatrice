//! Registry conformance for the queue-v167 cohorts.
//!
//! * `q167-01-discard-cost-spells`: Mardu Outrider, Honor the God-Pharaoh, Quarrel's End.
//! * `q167-02-mass-damage-sweeps`: Inferno, Bloodfire Colossus, Pestilence Demon, Thrashing Wumpus.
//! * `q167-03-top-of-library-spells`: Uproot, Temporal Spring, Aura Extraction, Disempower.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, AdditionalCost, Amount, ArmySubtype, CompiledInstructionKind,
    EffectSubject, LibraryPlacement, MassPlayerSet, ObjectFilter, PermanentTypeFilter,
    PlayerRecipient, SpellEffectKind, TargetKind,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Color, Keyword, Layout, ManaCost,
    ProgramOwnerId,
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
        id: "mardu_outrider",
        face_id: "mardu_outrider",
        name: "Mardu Outrider",
        cost: "{1}{B}{B}",
        mana_value: 3,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Orc", "Warrior"],
        power: Some(5),
        toughness: Some(5),
        fingerprint: "162b8efa628e32ff39366b30db893aea5739c53d8cb9234fdf12cc8d2a142c88",
    },
    NormalIdentity {
        id: "honor_the_god-pharaoh",
        face_id: "honor_the_god_pharaoh",
        name: "Honor the God-Pharaoh",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "3b16321279bcf82c32b3e31a241155e377c1a4272283bfaf9bdf5e494d0b819a",
    },
    NormalIdentity {
        id: "quarrels_end",
        face_id: "quarrels_end",
        name: "Quarrel's End",
        cost: "{2}{R}",
        mana_value: 3,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "f4ff43aa6ababf1fbe0c51f0f140331351d76279773c0a2b718001ee152efdef",
    },
    NormalIdentity {
        id: "inferno",
        face_id: "inferno",
        name: "Inferno",
        cost: "{5}{R}{R}",
        mana_value: 7,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "24f5d9209c404186dcd233752193c0d6f3b7cf8e37863c991707437dd75e7748",
    },
    NormalIdentity {
        id: "bloodfire_colossus",
        face_id: "bloodfire_colossus",
        name: "Bloodfire Colossus",
        cost: "{6}{R}{R}",
        mana_value: 8,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Giant"],
        power: Some(6),
        toughness: Some(6),
        fingerprint: "06ee01361f855298a17fb480cac98e8d3fbaa8224e8b45082ae962598563e830",
    },
    NormalIdentity {
        id: "pestilence_demon",
        face_id: "pestilence_demon",
        name: "Pestilence Demon",
        cost: "{5}{B}{B}{B}",
        mana_value: 8,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Demon"],
        power: Some(7),
        toughness: Some(6),
        fingerprint: "f1d2296d2908ba324ae72c51da33fd9e977acf36dfa01a41bbd3b20142100389",
    },
    NormalIdentity {
        id: "thrashing_wumpus",
        face_id: "thrashing_wumpus",
        name: "Thrashing Wumpus",
        cost: "{3}{B}{B}",
        mana_value: 5,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Beast"],
        power: Some(3),
        toughness: Some(3),
        fingerprint: "4bfb67f130e6726507da98af3be676ee3f1044a5adb5ceb48f92d31577926a4f",
    },
    NormalIdentity {
        id: "uproot",
        face_id: "uproot",
        name: "Uproot",
        cost: "{3}{G}",
        mana_value: 4,
        colors: &[Color::Green],
        color_identity: &[Color::Green],
        supertypes: &[],
        types: &["Sorcery", "Arcane"],
        power: None,
        toughness: None,
        fingerprint: "cfc2e057d6aebca96097be6ae7fcc4981aa898cd22ec7a840409ff7fc489a4aa",
    },
    NormalIdentity {
        id: "temporal_spring",
        face_id: "temporal_spring",
        name: "Temporal Spring",
        cost: "{1}{G}{U}",
        mana_value: 3,
        colors: &[Color::Green, Color::Blue],
        color_identity: &[Color::Blue, Color::Green],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "a20ebf8561398ea2e3bc9b6f580077b1364870f8b28dfe7a80caacad2fc04e72",
    },
    NormalIdentity {
        id: "aura_extraction",
        face_id: "aura_extraction",
        name: "Aura Extraction",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "bf79f889f5e9367278b9676af605c6f9dad48c55a69cd8327c5a264e43f541b0",
    },
    NormalIdentity {
        id: "disempower",
        face_id: "disempower",
        name: "Disempower",
        cost: "{1}{W}",
        mana_value: 2,
        colors: &[Color::White],
        color_identity: &[Color::White],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "9df2fb4b6ccbb649c5ca764d060ca647b5794deb071660bc1989a6c4c5891987",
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
fn q167_batch_identities_match_the_pinned_bulk() {
    for case in NORMALS {
        assert_identity(case);
    }
}

#[test]
fn q167_discard_cost_spells_match_printed_shape() {
    for case in &NORMALS[0..3] {
        assert_identity(case);
    }
    for id in ["mardu_outrider", "honor_the_god-pharaoh", "quarrels_end"] {
        let f = face(id);
        assert_eq!(
            f.additional_costs,
            [AdditionalCost::DiscardCard],
            "{id}: flat mandatory discard additional cost"
        );
        assert!(
            f.cast_cost_groups.is_empty(),
            "{id}: no announced cost group"
        );
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        assert!(f.targeting.is_none(), "{id}: no targets");
    }

    let mardu = face("mardu_outrider");
    assert!(mardu.spell_effect.is_empty());
    assert_eq!((mardu.power, mardu.toughness), (Some(5), Some(5)));

    let honor = face("honor_the_god-pharaoh");
    assert_eq!(
        honor.spell_effect,
        [
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(2),
            },
            SpellEffectKind::Amass {
                subtype: ArmySubtype::Zombie,
                count: Amount::Fixed(1),
            },
        ]
    );

    let quarrel = face("quarrels_end");
    assert!(matches!(
        quarrel.spell_effect.as_slice(),
        [
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(2),
            },
            SpellEffectKind::CreateTokens {
                token,
                count: Amount::Fixed(1),
                who: PlayerRecipient::Controller,
                ..
            }
        ] if token == "human_soldier_w_1_1"
    ));
}

#[test]
fn q167_mass_damage_sweeps_match_printed_shape() {
    for case in &NORMALS[3..7] {
        assert_identity(case);
    }
    let creature_filter = ObjectFilter {
        kind: TargetKind::Creature,
        ..ObjectFilter::default()
    };

    let inferno = face("inferno");
    assert!(inferno.keywords.is_empty());
    assert!(inferno.activated_abilities.is_empty());
    assert!(inferno.triggered_abilities.is_empty());
    assert!(inferno.static_abilities.is_empty());
    assert!(inferno.spell_program.is_none());
    assert!(inferno.targeting.is_none(), "Inferno takes no targets");
    assert!(matches!(
        inferno.spell_effect.as_slice(),
        [
            SpellEffectKind::DamageAll {
                amount: Amount::Fixed(6),
                kind,
                and_players: Some(MassPlayerSet::All),
                ..
            }
        ] if *kind == creature_filter
    ));

    for (id, ability_id, amount, line) in [
        ("bloodfire_colossus", "activated_01", 6u32, 1u16),
        ("pestilence_demon", "damage_each", 1, 2u16),
        ("thrashing_wumpus", "damage_each", 1, 1u16),
    ] {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        assert!(f.targeting.is_none(), "{id}: abilities take no targets");
        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_eq!(ability.ability_id.as_str(), ability_id, "{id}");
        assert_eq!(
            ability.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed ability line"
        );
        // The Demon and the Wumpus deal one damage event to both recipient sets (CR 120.2b).
        let single_event = matches!(
            ability.effect.as_slice(),
            [SpellEffectKind::DamageAll {
                amount: Amount::Fixed(effect_amount),
                kind,
                and_players: Some(MassPlayerSet::All),
                ..
            }] if *effect_amount == amount && *kind == creature_filter
        );
        let split_pair = matches!(
            ability.effect.as_slice(),
            [
                SpellEffectKind::DamageAll {
                    amount: Amount::Fixed(effect_amount),
                    kind,
                    ..
                },
                SpellEffectKind::DamagePlayer {
                    amount: Amount::Fixed(player_amount),
                    who: PlayerRecipient::EachPlayer,
                }
            ] if *effect_amount == amount && *player_amount == amount && *kind == creature_filter
        );
        assert!(
            if id == "bloodfire_colossus" {
                split_pair
            } else {
                single_event
            },
            "{id}: damage program"
        );
        assert!(
            matches!(
                ability.costs.as_slice(),
                [AbilityCost::Mana(cost)] if cost.to_string() == "{B}"
            ) || (id == "bloodfire_colossus"
                && matches!(
                    ability.costs.as_slice(),
                    [AbilityCost::Mana(cost), AbilityCost::SacrificeSelf]
                        if cost.to_string() == "{R}"
                ))
        );
    }

    assert!(face("bloodfire_colossus").keywords.is_empty());
    assert!(face("thrashing_wumpus").keywords.is_empty());
    assert_eq!(face("pestilence_demon").keywords, [Keyword::Flying]);
}

#[test]
fn q167_top_library_spells_match_printed_shape() {
    for case in &NORMALS[7..11] {
        assert_identity(case);
    }
    let registry = registry::global();
    let cases = [
        (
            "uproot",
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![PermanentTypeFilter::Land],
                ..ObjectFilter::default()
            },
        ),
        (
            "temporal_spring",
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                ..ObjectFilter::default()
            },
        ),
        (
            "aura_extraction",
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![PermanentTypeFilter::Enchantment],
                ..ObjectFilter::default()
            },
        ),
        (
            "disempower",
            ObjectFilter {
                any_of: Some(vec![
                    ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        permanent_types: vec![PermanentTypeFilter::Artifact],
                        ..ObjectFilter::default()
                    },
                    ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        permanent_types: vec![PermanentTypeFilter::Enchantment],
                        ..ObjectFilter::default()
                    },
                ]),
                ..ObjectFilter::default()
            },
        ),
    ];
    for (id, expected_filter) in cases {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}: Program spell");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        let program = registry
            .compiled_program_for_owner(&ProgramOwnerId::face(id, f.face_id.clone()))
            .unwrap_or_else(|| panic!("{id}: typed placement Program"));
        assert_eq!(program.target_bindings.len(), 1, "{id}");
        assert!(
            matches!(
                program.body.steps.as_slice(),
                [step] if matches!(
                    &step.kind,
                    CompiledInstructionKind::Perform(effect)
                        if matches!(
                            effect.as_ref(),
                            SpellEffectKind::PutInOwnersLibrary {
                                subject: EffectSubject::Chosen(filter),
                                placement: LibraryPlacement::Top,
                            } if **filter == expected_filter
                        )
                )
            ),
            "{id}: PutInOwnersLibrary(placement: Top) over the printed filter"
        );
        let targeting = f.targeting.as_ref().expect("targeting");
        let [group] = targeting.groups.as_slice() else {
            panic!("{id}: one target group");
        };
        assert_eq!((group.min, group.max), (1, 1), "{id}");
        assert!(group.effect_indices.is_empty(), "{id}");
    }

    for id in ["uproot", "temporal_spring", "aura_extraction", "disempower"] {
        assert!(face(id).keywords.is_empty(), "{id}");
    }
    for id in ["uproot", "temporal_spring", "disempower"] {
        assert!(face(id).activated_abilities.is_empty(), "{id}");
    }

    let aura = face("aura_extraction");
    let [cycling] = aura.activated_abilities.as_slice() else {
        panic!("Aura Extraction: one activated ability");
    };
    assert_eq!(cycling.ability_id.as_str(), "activated_01");
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(
        cycling.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(
        matches!(
            cycling.costs.as_slice(),
            [AbilityCost::Mana(cost), AbilityCost::DiscardSelf] if cost.to_string() == "{2}"
        ),
        "Aura Extraction: Cycling {{2}} costs exactly the printed mana and self-discard"
    );
    assert!(matches!(
        cycling.effect.as_slice(),
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    ));
}

#[test]
fn q167_cards_fingerprint_match_pinned_oracle_text() {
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
