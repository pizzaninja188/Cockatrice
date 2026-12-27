//! Registry and presentation conformance for issue #352.
//!
//! The eight generated Standard identities must register with their complete typed payloads:
//! CR 611.2a/514.2/702.7 the +2/+2 first-strike pump; CR 701.8/115.1 the creature-or-Vehicle
//! destroy union; CR 602.2/509.1b the mana activation making a creature unblockable; CR
//! 508.1/603.2/119.3 the self-attack lifegain; CR 602.2/701.9/701.21 the discard-and-sacrifice
//! draw; CR 602.2/701.9/702.12/701.26 the discard-to-grant-indestructible-and-tap; CR
//! 603.6a/611.2a the Alliance source-excluding pump; and CR 614.1c/122.6 the conditional entry
//! counter.

use tricerules_cards::primitives::{
    EffectSubject, EntersWithCountersAffected, GameCondition, PermanentEventFilter,
    StaticAbilityDef,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, Amount, CastTriggerPlayer, Color, CounterKind, Keyword,
    PermanentTypeFilter, SpellEffectKind, TriggerCondition,
};

#[test]
fn issue_352_moonrise_cleric_keeps_flying_and_gains_one_on_attack() {
    let definition = tricerules_cards::registry::global()
        .get("moonrise_cleric")
        .expect("Moonrise Cleric");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{1}{W/B}{W/B}");
    assert_eq!(face.types, ["Creature", "Bat", "Cleric"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(3)));
    assert_eq!(face.colors(), vec![Color::White, Color::Black]);
    assert_eq!(face.keywords, [Keyword::Flying]);
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Moonrise Cleric must have exactly one triggered ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert!(!ability.may);
    assert!(ability.targeting.is_none());
    assert_eq!(
        ability.effect,
        [SpellEffectKind::GainLife {
            amount: Amount::Fixed(1),
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
        }]
    );
}

#[test]
fn issue_352_masked_meower_keeps_haste_and_the_discard_sacrifice_loot() {
    let definition = tricerules_cards::registry::global()
        .get("masked_meower")
        .expect("Masked Meower");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{R}");
    assert_eq!(face.types, ["Creature", "Spider", "Cat", "Hero"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(1)));
    assert_eq!(face.colors(), vec![Color::Red]);
    assert_eq!(face.keywords, [Keyword::Haste]);
    let [ability] = face.activated_abilities.as_slice() else {
        panic!("Masked Meower must have exactly one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        [AbilityCost::Discard, AbilityCost::SacrificeSelf]
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::Draw {
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    );
    assert!(ability.targeting.is_none());
}

#[test]
fn issue_352_east_wind_avatar_keeps_keywords_and_alliance_pump() {
    let definition = tricerules_cards::registry::global()
        .get("east_wind_avatar")
        .expect("East Wind Avatar");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{W}");
    assert_eq!(face.types, ["Creature", "Bird", "Spirit", "Avatar"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(4)));
    assert_eq!(face.colors(), vec![Color::White]);
    assert_eq!(face.keywords, [Keyword::Flying, Keyword::Vigilance]);
    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("East Wind Avatar must have exactly one triggered ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.trigger,
        TriggerCondition::WheneverPermanentEntersBattlefield {
            controller: CastTriggerPlayer::Controller,
            filter: PermanentEventFilter {
                permanent_type: Some(PermanentTypeFilter::Creature),
                exclude_source: true,
                ..PermanentEventFilter::default()
            },
            creature_filter: None,
            cardinality: tricerules_cards::primitives::ZoneEventCardinality::EachObject,
        }
    );
    assert!(!ability.may);
    assert!(ability.targeting.is_none());
    assert_eq!(
        ability.effect,
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );
}

#[test]
fn issue_352_cackling_slasher_keeps_deathtouch_and_the_conditional_entry_counter() {
    let definition = tricerules_cards::registry::global()
        .get("cackling_slasher")
        .expect("Cackling Slasher");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{B}");
    assert_eq!(face.types, ["Creature", "Human", "Assassin"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(3)));
    assert_eq!(face.colors(), vec![Color::Black]);
    assert_eq!(face.keywords, [Keyword::Deathtouch]);
    let [ability] = face.static_abilities.as_slice() else {
        panic!("Cackling Slasher must have exactly one static ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.definition,
        StaticAbilityDef::EntersWithCounters {
            affected: EntersWithCountersAffected::Self_,
            counter: CounterKind::PlusOnePlusOne,
            amount: Amount::Conditional {
                condition: GameCondition::Quantity {
                    count: tricerules_cards::primitives::CountExpression::CreatureDeathsThisTurn,
                    min: Some(1),
                    max: None
                },
                when_true: 1,
                otherwise: 0,
            },
            also: Vec::new(),
            cast_cost_condition: None,
        }
    );
}
