//! Registry conformance for the queue-v163 cohorts.
//!
//! * `q163-01-amass-zombies`: Invading Manticore, Lazotep Reaver, Aven Eternal.
//! * `q163-02-exile-graveyard-three`: Decompose, Rapid Decay, Scarab Feast.
//! * `q163-03-discard-sorcery-speed`: Cat Burglar, Vodalian Hypnotist, Wall of Distortion.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, ArmySubtype, GraveyardDestination,
    GraveyardOwner, HandCardAction, HandCardChooser, HandChoiceVisibility, ObjectFilter,
    SpellEffectKind, TargetGroupRelation, TargetKind, TargetingDef, TriggerCondition,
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
        id: "lazotep_reaver",
        face_id: "lazotep_reaver",
        name: "Lazotep Reaver",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Zombie", "Beast"],
        power: Some(1),
        toughness: Some(2),
        fingerprint: "65f359fbc71f0e975f2b25a47c85e6310d09d1936c53c625cc4588d0e2444c05",
    },
    NormalIdentity {
        id: "invading_manticore",
        face_id: "invading_manticore",
        name: "Invading Manticore",
        cost: "{5}{R}",
        mana_value: 6,
        colors: &[Color::Red],
        color_identity: &[Color::Red],
        supertypes: &[],
        types: &["Creature", "Zombie", "Manticore"],
        power: Some(4),
        toughness: Some(5),
        fingerprint: "81c3bfab59e217193419ec64e6ddb800398443813452b4fcab80d684f62371fa",
    },
    NormalIdentity {
        id: "aven_eternal",
        face_id: "aven_eternal",
        name: "Aven Eternal",
        cost: "{2}{U}",
        mana_value: 3,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue],
        supertypes: &[],
        types: &["Creature", "Zombie", "Bird", "Warrior"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "b37f50aab20255a5756ff3bb06c3e18dd05d907b3008f202078072f3eee040a8",
    },
    NormalIdentity {
        id: "decompose",
        face_id: "decompose",
        name: "Decompose",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Sorcery"],
        power: None,
        toughness: None,
        fingerprint: "104b312be1910f9c9396b888914b8349448b19ded89d8dc0e23a4d7be28ef9f6",
    },
    NormalIdentity {
        id: "rapid_decay",
        face_id: "rapid_decay",
        name: "Rapid Decay",
        cost: "{1}{B}",
        mana_value: 2,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "0340c7567a991466924c6aa92c5a8df647a7b72a94ee86599e1a5996133cfa17",
    },
    NormalIdentity {
        id: "scarab_feast",
        face_id: "scarab_feast",
        name: "Scarab Feast",
        cost: "{B}",
        mana_value: 1,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Instant"],
        power: None,
        toughness: None,
        fingerprint: "4351b2176e2b74ba7dfd0f693cd895100a21338a0accf8203435a85f0010658a",
    },
    NormalIdentity {
        id: "cat_burglar",
        face_id: "cat_burglar",
        name: "Cat Burglar",
        cost: "{3}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Kor", "Rogue", "Minion"],
        power: Some(2),
        toughness: Some(2),
        fingerprint: "55afed4942fcaf6b778248d8a860462cae0b6d56796e2b16f97817fa39fe2417",
    },
    NormalIdentity {
        id: "vodalian_hypnotist",
        face_id: "vodalian_hypnotist",
        name: "Vodalian Hypnotist",
        cost: "{1}{U}",
        mana_value: 2,
        colors: &[Color::Blue],
        color_identity: &[Color::Blue, Color::Black],
        supertypes: &[],
        types: &["Creature", "Merfolk", "Wizard"],
        power: Some(1),
        toughness: Some(1),
        fingerprint: "55afed4942fcaf6b778248d8a860462cae0b6d56796e2b16f97817fa39fe2417",
    },
    NormalIdentity {
        id: "wall_of_distortion",
        face_id: "wall_of_distortion",
        name: "Wall of Distortion",
        cost: "{2}{B}{B}",
        mana_value: 4,
        colors: &[Color::Black],
        color_identity: &[Color::Black],
        supertypes: &[],
        types: &["Creature", "Wall"],
        power: Some(1),
        toughness: Some(3),
        fingerprint: "368b98d7b0e2b8dc24ab9a474b367accce553fa3de1f5d2584443868f26efd0b",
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

fn assert_amass_trigger(
    triggered: &tricerules_cards::primitives::TriggeredAbilityDef,
    line: u16,
    count: u32,
    id: &str,
) {
    assert_eq!(
        triggered.trigger,
        TriggerCondition::WhenSelfEntersBattlefield,
        "{id}"
    );
    assert_eq!(
        triggered.presentation,
        AbilityPresentation::OracleLines(vec![line]),
        "{id}: printed entry-trigger line"
    );
    assert!(triggered.program.is_none(), "{id}");
    assert!(triggered.targeting.is_none(), "{id}");
    assert_eq!(
        triggered.effect.as_slice(),
        [SpellEffectKind::Amass {
            subtype: ArmySubtype::Zombie,
            count: Amount::Fixed(count),
        }],
        "{id}: amass Zombies {count}"
    );
}

#[test]
fn q163_amass_zombies_cards_match_printed_shape() {
    for case in &NORMALS[0..3] {
        assert_identity(case);
    }

    let reaver = face("lazotep_reaver");
    assert!(reaver.keywords.is_empty());
    assert!(reaver.evasions.is_empty());
    assert!(reaver.spell_effect.is_empty());
    assert!(reaver.activated_abilities.is_empty());
    assert!(reaver.static_abilities.is_empty());
    let [triggered] = reaver.triggered_abilities.as_slice() else {
        panic!("Lazotep Reaver: exactly one triggered ability");
    };
    assert_amass_trigger(triggered, 1, 1, "lazotep_reaver");

    let manticore = face("invading_manticore");
    assert!(manticore.keywords.is_empty());
    assert!(manticore.evasions.is_empty());
    assert!(manticore.spell_effect.is_empty());
    assert!(manticore.activated_abilities.is_empty());
    assert!(manticore.static_abilities.is_empty());
    let [triggered] = manticore.triggered_abilities.as_slice() else {
        panic!("Invading Manticore: exactly one triggered ability");
    };
    assert_amass_trigger(triggered, 1, 2, "invading_manticore");

    let aven = face("aven_eternal");
    assert_eq!(aven.keywords, [Keyword::Flying]);
    assert!(aven.evasions.is_empty());
    assert!(aven.spell_effect.is_empty());
    assert!(aven.activated_abilities.is_empty());
    assert!(aven.static_abilities.is_empty());
    let [triggered] = aven.triggered_abilities.as_slice() else {
        panic!("Aven Eternal: exactly one triggered ability");
    };
    assert_amass_trigger(triggered, 2, 1, "aven_eternal");
}

#[test]
fn q163_exile_graveyard_cards_match_printed_shape() {
    for case in &NORMALS[3..6] {
        assert_identity(case);
    }

    for (index, id) in ["decompose", "rapid_decay", "scarab_feast"]
        .into_iter()
        .enumerate()
    {
        let f = face(id);
        assert!(f.keywords.is_empty(), "{id}");
        assert!(f.evasions.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert_eq!(f.spell_effect.len(), 1, "{id}: one spell effect");
        let SpellEffectKind::MoveGraveyardCards {
            filter,
            destination,
            linked_exile_id,
            entry_modifiers,
        } = &f.spell_effect[0]
        else {
            panic!("{id}: graveyard move effect");
        };
        assert!(filter.excluded_objects.is_empty(), "{id}");
        assert_eq!(filter.owner, GraveyardOwner::AnyPlayer, "{id}");
        assert!(filter.card.is_none(), "{id}: any card in a graveyard");
        assert!(!filter.mana_value_less_than_trigger_object, "{id}");
        assert_eq!(*destination, GraveyardDestination::Exile, "{id}");
        assert!(linked_exile_id.is_none(), "{id}");
        assert!(entry_modifiers.is_empty(), "{id}");

        let Some(TargetingDef { groups }) = &f.targeting else {
            panic!("{id}: one graveyard target group");
        };
        assert_eq!(groups.len(), 1, "{id}");
        assert_eq!((groups[0].min, groups[0].max), (0, 3), "{id}");
        assert_eq!(groups[0].effect_indices, [0], "{id}");
        assert_eq!(
            groups[0].relation,
            Some(TargetGroupRelation::SameGraveyard),
            "{id}: single-graveyard relation"
        );

        if index == 0 {
            assert!(f.activated_abilities.is_empty(), "Decompose: no cycling");
        } else {
            let expected_cost = if index == 1 { "{2}" } else { "{B}" };
            let [activated] = f.activated_abilities.as_slice() else {
                panic!("{id}: one cycling ability");
            };
            assert_eq!(activated.ability_id.as_str(), "activated_01", "{id}");
            assert_eq!(
                activated.presentation,
                AbilityPresentation::OracleLines(vec![2]),
                "{id}: printed Cycling line"
            );
            assert_eq!(
                activated.source_zone,
                AbilitySourceZone::Hand,
                "{id}: cycling functions from hand"
            );
            assert_eq!(
                activated.costs,
                [
                    AbilityCost::Mana(ManaCost::parse(expected_cost).expect("cycling mana")),
                    AbilityCost::DiscardSelf,
                ],
                "{id}: printed cycling cost"
            );
            assert!(
                matches!(
                    activated.effect.as_slice(),
                    [SpellEffectKind::Draw {
                        count: Amount::Fixed(1),
                        ..
                    }]
                ),
                "{id}: cycling draws one card"
            );
            assert!(activated.targeting.is_none(), "{id}");
        }
    }
}

#[test]
fn q163_discard_cards_match_printed_shape() {
    for case in &NORMALS[6..9] {
        assert_identity(case);
    }

    let cases = [
        ("cat_burglar", 1u16, false),
        ("vodalian_hypnotist", 1, false),
        ("wall_of_distortion", 2, true),
    ];
    for (id, ability_line, defender) in cases {
        let f = face(id);
        assert!(f.evasions.is_empty(), "{id}");
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.triggered_abilities.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        if defender {
            assert_eq!(f.keywords, [Keyword::Defender], "{id}");
        } else {
            assert!(f.keywords.is_empty(), "{id}");
        }
        let [activated] = f.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_eq!(activated.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            activated.presentation,
            AbilityPresentation::OracleLines(vec![ability_line]),
            "{id}: printed activation line"
        );
        assert_eq!(
            activated.source_zone,
            AbilitySourceZone::Battlefield,
            "{id}"
        );
        assert_eq!(
            activated.costs,
            [
                AbilityCost::Mana(ManaCost::parse("{2}{B}").expect("ability mana")),
                AbilityCost::Tap,
            ],
            "{id}: printed {{2}}{{B}}, {{T}} cost"
        );
        assert_eq!(
            activated.timing,
            ActivationTiming::SorcerySpeed,
            "{id}: Activate only as a sorcery"
        );
        let [SpellEffectKind::ChooseHandCards {
            action,
            count,
            target,
            chooser,
            card_filter,
            optional,
            visibility,
        }] = activated.effect.as_slice()
        else {
            panic!("{id}: target player discards a card");
        };
        assert_eq!(*action, HandCardAction::Discard, "{id}");
        assert_eq!(*count, 1, "{id}");
        assert_eq!(
            *target,
            ObjectFilter {
                kind: TargetKind::AnyPlayer,
                ..ObjectFilter::default()
            },
            "{id}: any player target"
        );
        assert_eq!(*chooser, HandCardChooser::AffectedPlayer, "{id}");
        assert!(card_filter.is_none(), "{id}");
        assert!(!*optional, "{id}: discard is mandatory when able");
        assert_eq!(*visibility, HandChoiceVisibility::PrivateLook, "{id}");
        let Some(TargetingDef { groups }) = &activated.targeting else {
            panic!("{id}: one player target group");
        };
        assert_eq!(groups.len(), 1, "{id}");
        assert_eq!((groups[0].min, groups[0].max), (1, 1), "{id}");
        assert_eq!(groups[0].effect_indices, [0], "{id}");
        assert!(activated.program.is_none(), "{id}");
        assert!(activated.modal.is_none(), "{id}");
    }
}

#[test]
fn q163_cards_fingerprint_match_pinned_oracle_text() {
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
