//! Registry and presentation conformance for issue #327.
//!
//! The eight exact generator templates must register the reviewed Standard identities with their
//! complete typed payloads: CR 122 counter placement on a chosen target; CR 602/611.2a the
//! parameterized {R} self-pump; CR 611.2a the -4/-4 pump; CR 611.3/613.4c the live
//! attacking-creature anthem (attacking per CR 508.1k); CR 603.2b/513.2/701.21 the each-end-step
//! sacrifice; CR 107.5/701.9 the tap-plus-discard activation cost; CR 122 the ETB mass counter
//! excluding the source; and CR 603.6c/700.4 the another-creature-dies counter trigger.

use tricerules_cards::primitives::{
    CastTriggerPlayer, CreatureScopeController, CreatureScopeFilter, EffectSubject,
    PermanentEventFilter, PermanentTypeFilter, PlayerRecipient, SpellEffectKind, StaticAbilityDef,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, Amount, Color, CounterKind, Keyword, ManaCost,
    TriggerCondition,
};

#[test]
fn issue_327_shivan_dragon_keeps_flying_and_single_red_self_pump() {
    let definition = tricerules_cards::registry::global()
        .get("shivan_dragon")
        .expect("Shivan Dragon");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "shivan_dragon");
    assert_eq!(face.mana_cost.to_string(), "{4}{R}{R}");
    assert_eq!(face.types, ["Creature", "Dragon"]);
    assert_eq!((face.power, face.toughness), (Some(5), Some(5)));
    assert_eq!(face.colors(), vec![Color::Red]);
    assert_eq!(face.keywords, [Keyword::Flying]);
    assert!(face.spell_effect.is_empty());
    assert!(face.triggered_abilities.is_empty());

    let [ability] = face.activated_abilities.as_slice() else {
        panic!("Shivan Dragon must have exactly one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        vec![AbilityCost::Mana(ManaCost::parse("{R}").unwrap())]
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::PumpTarget {
            power: 1,
            toughness: 0,
            scale: None,
            subject: EffectSubject::Source,
        }]
    );
    assert!(ability.targeting.is_none());
}

#[test]
fn issue_327_goblin_oriflamme_anthems_attacking_creatures_only() {
    let definition = tricerules_cards::registry::global()
        .get("goblin_oriflamme")
        .expect("Goblin Oriflamme");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "goblin_oriflamme");
    assert_eq!(face.mana_cost.to_string(), "{1}{R}");
    assert_eq!(face.types, ["Enchantment"]);
    assert_eq!(face.colors(), vec![Color::Red]);

    let [ability] = face.static_abilities.as_slice() else {
        panic!("Goblin Oriflamme must have exactly one static ability");
    };
    assert_eq!(ability.ability_id.as_str(), "static_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ability.definition,
        StaticAbilityDef::AnthemPt {
            filter: CreatureScopeFilter {
                controller: Some(CreatureScopeController::YouControl),
                matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                    kind: tricerules_cards::primitives::TargetKind::Creature,
                    combat_role: Some(tricerules_cards::primitives::CombatRole::Attacking),
                    ..Default::default()
                }),
                ..CreatureScopeFilter::default()
            },
            condition: None,
            delta_power: 1,
            delta_toughness: 0,
            count: None,
        }
    );
}

#[test]
fn issue_327_voracious_vermin_keeps_the_rat_etb_and_dies_counter() {
    let definition = tricerules_cards::registry::global()
        .get("voracious_vermin")
        .expect("Voracious Vermin");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "voracious_vermin");
    assert_eq!(face.mana_cost.to_string(), "{2}{B}");
    assert_eq!(face.types, ["Creature", "Rat"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(1)));
    assert_eq!(face.colors(), vec![Color::Black]);
    assert!(face.spell_effect.is_empty());

    let [etb, dies] = face.triggered_abilities.as_slice() else {
        panic!("Voracious Vermin must keep exactly two triggered abilities");
    };
    assert_eq!(etb.ability_id.as_str(), "triggered_01");
    assert_eq!(etb.presentation, AbilityPresentation::OracleLines(vec![1]));
    assert_eq!(etb.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        etb.effect,
        [SpellEffectKind::CreateTokens {
            token: "rat_b_1_1_cant_block".into(),
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }]
    );

    assert_eq!(dies.ability_id.as_str(), "triggered_02");
    assert_eq!(dies.presentation, AbilityPresentation::OracleLines(vec![2]));
    assert_eq!(
        dies.trigger,
        TriggerCondition::WheneverCreatureDies {
            controller: CastTriggerPlayer::Controller,
            filter: PermanentEventFilter {
                permanent_type: Some(PermanentTypeFilter::Creature),
                exclude_source: true,
                ..PermanentEventFilter::default()
            },
        }
    );
    assert_eq!(
        dies.effect,
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    );
    assert!(dies.targeting.is_none());
}
