//! Registry conformance for the queue-v155 simple-Saga token cohort.
//!
//! The four cards are three-chapter Sagas whose chapter effects reuse existing typed instructions.
//! Expectations come from the pinned bulk and printed Oracle text, not from the definitions under
//! test. CR 715 governs the Saga chapter frame.
use tricerules_cards::primitives::{
    Amount, CardTypeFilter, Color, CounterKind, CreatureScopeController, EffectSubject, Keyword,
    LifeAmount, PlayerRecipient, SpellEffectKind, TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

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

struct Identity {
    id: &'static str,
    name: &'static str,
    cost: &'static str,
    mana_value: u32,
    color: Color,
    fingerprint: &'static str,
}

const CASES: &[Identity] = &[
    Identity {
        id: "history_of_benalia",
        name: "History of Benalia",
        cost: "{1}{W}{W}",
        mana_value: 3,
        color: Color::White,
        fingerprint: "1ecd726ae35fef8f94b5c886770c18f36191d204106f54559b570dd5f043ded8",
    },
    Identity {
        id: "the_birth_of_meletis",
        name: "The Birth of Meletis",
        cost: "{1}{W}",
        mana_value: 2,
        color: Color::White,
        fingerprint: "a3967e8dbe2676e5068c80a3bb0c913896c3626e8543133bcb78cd339c167faa",
    },
    Identity {
        id: "oath_of_the_grey_host",
        name: "Oath of the Grey Host",
        cost: "{3}{B}",
        mana_value: 4,
        color: Color::Black,
        fingerprint: "ac2a9d074f529217f815e44cea6a438b16b56ffc92465b83400ebdf50d39e5f5",
    },
    Identity {
        id: "origin_of_the_hulk",
        name: "Origin of the Hulk",
        cost: "{2}{G}",
        mana_value: 3,
        color: Color::Green,
        fingerprint: "b540a91b603449561562577e1da2aa9e15063f3cc73341454ce63b0cd2702d5f",
    },
];

#[test]
fn q155_saga_identity_matches_the_pinned_bulk() {
    for expected in CASES {
        let card = definition(expected.id);
        assert_eq!(card.name, expected.name, "{}: name", expected.id);
        assert_eq!(card.layout, Layout::Normal, "{}: layout", expected.id);
        assert_eq!(card.face_count(), 1, "{}: single face", expected.id);
        let f = face(expected.id);
        assert_eq!(f.face_id.as_str(), expected.id, "{}", expected.id);
        assert_eq!(f.name, expected.name, "{}", expected.id);
        assert_eq!(
            f.mana_cost,
            ManaCost::parse(expected.cost).expect("printed cost"),
            "{}: cost",
            expected.id
        );
        assert_eq!(
            f.mana_cost.mana_value(),
            expected.mana_value,
            "{}: MV",
            expected.id
        );
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            ["Enchantment", "Saga"],
            "{}: type line",
            expected.id
        );
        assert_eq!(f.colors(), vec![expected.color], "{}: colors", expected.id);
        assert_eq!(f.power, None, "{}: no power", expected.id);
        assert_eq!(f.toughness, None, "{}: no toughness", expected.id);
        assert_eq!(
            registry::global().id_for_name(expected.name),
            Some(expected.id),
            "{}: RON id equals slugify(name)",
            expected.id
        );
    }
}

fn chapters(ability: &tricerules_cards::TriggeredAbilityDef) -> Vec<u32> {
    match &ability.trigger {
        TriggerCondition::SagaChapter { chapters } => chapters.clone(),
        other => panic!("expected SagaChapter, got {other:?}"),
    }
}

#[test]
fn q155_history_of_benalia_has_the_printed_knights_and_pump() {
    let f = face("history_of_benalia");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(
        f.static_abilities.len(),
        1,
        "the only static ability is the intrinsic lore entry replacement"
    );
    assert_eq!(
        f.static_abilities[0].ability_id.as_str(),
        "intrinsic_saga_lore"
    );
    assert_eq!(f.triggered_abilities.len(), 2);
    let first = &f.triggered_abilities[0];
    assert_eq!(chapters(first), [1, 2]);
    assert_eq!(
        first.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        first.effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count: Amount::Fixed(1), .. }]
            if token == "knight_w_2_2_vigilance"
    ));
    let second = &f.triggered_abilities[1];
    assert_eq!(chapters(second), [3]);
    assert_eq!(
        second.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    let [SpellEffectKind::PumpAll {
        filter,
        power: 2,
        toughness: 1,
        scale: None,
    }] = second.effect.as_slice()
    else {
        panic!("chapter III must be a +2/+1 PumpAll");
    };
    assert_eq!(filter.controller, Some(CreatureScopeController::YouControl));
    assert_eq!(filter.matching.required_subtypes, ["Knight"]);
}

#[test]
fn q155_birth_of_meletis_has_the_printed_search_wall_and_life() {
    let f = face("the_birth_of_meletis");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(
        f.static_abilities.len(),
        1,
        "the only static ability is the intrinsic lore entry replacement"
    );
    assert_eq!(
        f.static_abilities[0].ability_id.as_str(),
        "intrinsic_saga_lore"
    );
    assert_eq!(f.triggered_abilities.len(), 3);
    assert_eq!(chapters(&f.triggered_abilities[0]), [1]);
    let [SpellEffectKind::SearchLibrary {
        filter: Some(filter),
        reveal: true,
        ..
    }] = f.triggered_abilities[0].effect.as_slice()
    else {
        panic!("chapter I must be a revealing library search");
    };
    assert_eq!(filter.card_type, Some(CardTypeFilter::BasicLand));
    assert_eq!(filter.required_subtypes, ["Plains"]);
    assert_eq!(chapters(&f.triggered_abilities[1]), [2]);
    assert!(matches!(
        f.triggered_abilities[1].effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count: Amount::Fixed(1), .. }]
            if token == "wall_c_0_4_defender"
    ));
    assert_eq!(chapters(&f.triggered_abilities[2]), [3]);
    assert!(matches!(
        f.triggered_abilities[2].effect.as_slice(),
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(2),
            ..
        }]
    ));
}

#[test]
fn q155_oath_of_the_grey_host_has_the_printed_token_and_drain_chapters() {
    let f = face("oath_of_the_grey_host");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(
        f.static_abilities.len(),
        1,
        "the only static ability is the intrinsic lore entry replacement"
    );
    assert_eq!(
        f.static_abilities[0].ability_id.as_str(),
        "intrinsic_saga_lore"
    );
    assert_eq!(f.triggered_abilities.len(), 3);
    assert_eq!(chapters(&f.triggered_abilities[0]), [1]);
    let chapter_i = &f.triggered_abilities[0];
    assert_eq!(
        chapter_i.targeting.as_ref().map(|t| t.groups.len()),
        Some(1),
        "chapter I targets one opponent"
    );
    let [SpellEffectKind::CreateTokens {
        token: food_you,
        count: Amount::Fixed(1),
        who: PlayerRecipient::Controller,
        ..
    }, SpellEffectKind::CreateTokens {
        token: food_them,
        count: Amount::Fixed(1),
        who:
            PlayerRecipient::TargetedPlayer {
                group_index: 0,
                kind: TargetKind::OpponentPlayer,
            },
        ..
    }] = chapter_i.effect.as_slice()
    else {
        panic!("chapter I must create one Food for each named player");
    };
    assert_eq!(food_you, "food");
    assert_eq!(food_them, "food");

    assert_eq!(chapters(&f.triggered_abilities[1]), [2]);
    let [SpellEffectKind::LoseLife {
        amount: LifeAmount::Fixed(3),
        who: PlayerRecipient::EachOpponent,
    }, SpellEffectKind::CreateTokens {
        token: treasure,
        count: Amount::Fixed(1),
        ..
    }] = f.triggered_abilities[1].effect.as_slice()
    else {
        panic!("chapter II must drain each opponent and create one Treasure");
    };
    assert_eq!(treasure, "treasure");

    assert_eq!(chapters(&f.triggered_abilities[2]), [3]);
    assert!(matches!(
        f.triggered_abilities[2].effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count: Amount::Fixed(3), tapped: true, .. }]
            if token == "spirit_w_1_1_flying"
    ));
}

#[test]
fn q155_origin_of_the_hulk_has_the_printed_token_counters_and_pump() {
    let f = face("origin_of_the_hulk");
    assert!(f.spell_effect.is_empty() && f.activated_abilities.is_empty());
    assert_eq!(
        f.static_abilities.len(),
        1,
        "the only static ability is the intrinsic lore entry replacement"
    );
    assert_eq!(
        f.static_abilities[0].ability_id.as_str(),
        "intrinsic_saga_lore"
    );
    assert_eq!(f.triggered_abilities.len(), 3);
    assert_eq!(chapters(&f.triggered_abilities[0]), [1]);
    assert!(matches!(
        f.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count: Amount::Fixed(1), .. }]
            if token == "citizen_gw_1_1"
    ));
    assert_eq!(chapters(&f.triggered_abilities[1]), [2]);
    assert!(matches!(
        f.triggered_abilities[1].effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(2),
            subject: EffectSubject::Chosen(filter),
        }] if filter.kind == TargetKind::Creature && filter.controller == TargetController::You
    ));
    assert_eq!(chapters(&f.triggered_abilities[2]), [3]);
    let [SpellEffectKind::PumpTarget {
        power: 3,
        toughness: 3,
        subject: EffectSubject::Chosen(pump_filter),
        ..
    }, SpellEffectKind::GrantKeywords {
        subject: EffectSubject::Chosen(keyword_filter),
        keywords,
    }] = f.triggered_abilities[2].effect.as_slice()
    else {
        panic!("chapter III must pump and grant trample to one creature");
    };
    assert_eq!(pump_filter.kind, TargetKind::Creature);
    assert_eq!(pump_filter.controller, TargetController::You);
    assert_eq!(keyword_filter.kind, TargetKind::Creature);
    assert_eq!(keyword_filter.controller, TargetController::You);
    assert_eq!(keywords, &[Keyword::Trample]);
}

#[test]
fn q155_saga_tokens_match_the_printed_bodies() {
    let wall = definition("wall_c_0_4_defender");
    assert!(registry::global().is_token("wall_c_0_4_defender"));
    let wall = wall.primary_face();
    assert_eq!(wall.name, "Wall");
    assert_eq!(
        wall.types.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Artifact", "Creature", "Wall"]
    );
    assert!(wall.colors().is_empty(), "the Wall is colorless");
    assert_eq!((wall.power, wall.toughness), (Some(0), Some(4)));
    assert_eq!(wall.keywords, [Keyword::Defender]);

    let citizen = definition("citizen_gw_1_1");
    assert!(registry::global().is_token("citizen_gw_1_1"));
    let citizen = citizen.primary_face();
    assert_eq!(citizen.name, "Citizen");
    assert_eq!(
        citizen.types.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Creature", "Citizen"]
    );
    assert_eq!(citizen.colors(), [Color::Green, Color::White]);
    assert_eq!((citizen.power, citizen.toughness), (Some(1), Some(1)));
}

#[test]
fn q155_saga_fingerprints_match_the_pinned_oracle_text() {
    for expected in CASES {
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
