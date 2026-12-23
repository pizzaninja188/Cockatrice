//! Registry conformance for the queue-v155 simple-Saga token cohort.
//!
//! The four cards are three-chapter Sagas whose chapter effects reuse existing typed instructions.
//! Expectations come from the pinned bulk and printed Oracle text, not from the definitions under
//! test. CR 715 governs the Saga chapter frame.
use tricerules_cards::primitives::{
    Amount, Color, CounterKind, EffectSubject, Keyword, LifeAmount, PlayerRecipient,
    SpellEffectKind, TargetController, TargetKind, TriggerCondition,
};
use tricerules_cards::{registry, CardDefinition, CardFace};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn chapters(ability: &tricerules_cards::TriggeredAbilityDef) -> Vec<u32> {
    match &ability.trigger {
        TriggerCondition::SagaChapter { chapters } => chapters.clone(),
        other => panic!("expected SagaChapter, got {other:?}"),
    }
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
