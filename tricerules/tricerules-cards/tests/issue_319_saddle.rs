//! Issue #319: Saddle (CR 702.171), the saddled designation and the CR 603.2 trigger-event
//! "while" condition, with the first complete Mount cards and Guidelight Matrix. Issue #468:
//! Brazen Blademaster reuses the "while" condition for its artifact count.

use crate::common;
use common::FaceExpectation;
use tricerules_cards::primitives::{
    Amount, CohortAggregate, ConditionObjectRef, CountExpression, EffectSubject, GameCondition,
    ObjectFilter, PermanentDesignation, SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, ActivationTiming, CardFace, Keyword, ObjectContributionKind,
    ObjectPaymentConstraint,
};

fn saddled_while_condition() -> GameCondition {
    GameCondition::ObjectMatches {
        object: ConditionObjectRef::Source,
        filter: Box::new(ObjectFilter {
            kind: TargetKind::AnyPermanent,
            required_designations: vec![PermanentDesignation::Saddled],
            ..Default::default()
        }),
    }
}

/// The face's one saddle ability is exactly CR 702.171a's "Saddle N".
fn assert_saddle(face: &CardFace, n: i64, line: u16) {
    let [saddle] = face.activated_abilities.as_slice() else {
        panic!("{}: one activated ability", face.face_id.as_str());
    };
    assert_eq!(saddle.ability_id.as_str(), "saddle");
    assert_eq!(
        saddle.keyword,
        Some(tricerules_cards::ActivatedKeyword::Saddle)
    );
    assert_eq!(
        saddle.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert_eq!(saddle.timing, ActivationTiming::SorcerySpeed);
    assert!(saddle.targeting.is_none() && saddle.conditions.is_empty());
    let [AbilityCost::TapPermanents {
        constraint:
            ObjectPaymentConstraint::AggregateMinimum {
                minimum,
                contribution: ObjectContributionKind::CurrentPower,
            },
        filter,
        exclude_source: true,
    }] = saddle.costs.as_slice()
    else {
        panic!(
            "{}: tap other creatures by total power",
            face.face_id.as_str()
        );
    };
    assert_eq!(i64::from(*minimum), n, "{}", face.face_id.as_str());
    assert_eq!(filter.kind, TargetKind::Creature);
    assert_eq!(
        saddle.effect,
        [SpellEffectKind::BecomeSaddled {
            subject: EffectSubject::Source
        }]
    );
}

/// The face's one "whenever this creature attacks while saddled" trigger, which is not an
/// intervening-if.
fn saddled_attack_trigger(face: &CardFace, line: u16) -> &[SpellEffectKind] {
    let trigger = face
        .triggered_abilities
        .iter()
        .find(|ability| ability.while_condition.is_some())
        .expect("an attacks-while-saddled trigger");
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![line])
    );
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert_eq!(trigger.while_condition, Some(saddled_while_condition()));
    assert!(trigger.intervening_if.is_none() && !trigger.may && trigger.modal.is_none());
    &trigger.effect
}

fn pump(power: i32, toughness: i32) -> SpellEffectKind {
    SpellEffectKind::PumpTarget {
        power,
        toughness,
        subject: EffectSubject::Source,
        scale: None,
    }
}

fn is_one_token(effect: &SpellEffectKind, expected: &str) -> bool {
    matches!(
        effect,
        SpellEffectKind::CreateTokens { token, count: Amount::Fixed(1), tapped: false, .. }
            if token == expected
    )
}

struct Mount {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    types: &'static [&'static str],
    keywords: &'static [Keyword],
    power_toughness: (i32, i32),
    trigger_line: u16,
    saddle: i64,
    saddle_line: u16,
}

impl Mount {
    fn check(&self) -> &'static CardFace {
        let face = FaceExpectation {
            id: self.id,
            name: self.name,
            face_id: self.id,
            mana_cost: self.mana_cost,
            types: self.types,
            keywords: self.keywords,
            power_toughness: Some(self.power_toughness),
        }
        .check();
        assert_saddle(face, self.saddle, self.saddle_line);
        face
    }
}

#[test]
fn issue_319_saddled_token_mounts_create_their_printed_tokens() {
    for (mount, expected) in [
        (
            Mount {
                id: "seraphic_steed",
                name: "Seraphic Steed",
                mana_cost: "{G}{W}",
                types: &["Creature", "Unicorn", "Mount"],
                keywords: &[Keyword::FirstStrike, Keyword::Lifelink],
                power_toughness: (2, 2),
                trigger_line: 2,
                saddle: 4,
                saddle_line: 3,
            },
            "angel_w_3_3_flying",
        ),
        (
            Mount {
                id: "bridled_bighorn",
                name: "Bridled Bighorn",
                mana_cost: "{3}{W}",
                types: &["Creature", "Sheep", "Mount"],
                keywords: &[Keyword::Vigilance],
                power_toughness: (3, 4),
                trigger_line: 2,
                saddle: 2,
                saddle_line: 3,
            },
            "sheep_w_1_1",
        ),
        (
            Mount {
                id: "gilded_ghoda",
                name: "Gilded Ghoda",
                mana_cost: "{1}{R}",
                types: &["Creature", "Horse", "Mount"],
                keywords: &[],
                power_toughness: (2, 2),
                trigger_line: 1,
                saddle: 1,
                saddle_line: 2,
            },
            "treasure",
        ),
        (
            Mount {
                id: "autarch_mammoth",
                name: "Autarch Mammoth",
                mana_cost: "{4}{G}{G}",
                types: &["Creature", "Elephant", "Mount"],
                keywords: &[],
                power_toughness: (5, 5),
                trigger_line: 1,
                saddle: 5,
                saddle_line: 2,
            },
            "elephant_g_3_3",
        ),
    ] {
        let face = mount.check();
        let effects = saddled_attack_trigger(face, mount.trigger_line);
        assert!(
            matches!(effects, [effect] if is_one_token(effect, expected)),
            "{}: {effects:?}",
            mount.id
        );
    }
    let mammoth = tricerules_cards::registry::global()
        .get("autarch_mammoth")
        .unwrap()
        .primary_face();
    let [entry, attack] = mammoth.triggered_abilities.as_slice() else {
        panic!("Autarch Mammoth prints an entry and an attack trigger on one line");
    };
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(entry.while_condition.is_none() && entry.intervening_if.is_none());
    assert!(matches!(entry.effect.as_slice(), [effect] if is_one_token(effect, "elephant_g_3_3")));
    assert_eq!(entry.presentation, attack.presentation);

    let registry = tricerules_cards::registry::global();
    assert!(registry.is_token("angel_w_3_3_flying") && registry.is_token("sheep_w_1_1"));
    let angel = registry
        .get("angel_w_3_3_flying")
        .expect("Angel token")
        .primary_face();
    assert_eq!(angel.types, ["Creature", "Angel"]);
    assert_eq!((angel.power, angel.toughness), (Some(3), Some(3)));
    assert_eq!(angel.keywords, [Keyword::Flying]);
    let sheep = registry
        .get("sheep_w_1_1")
        .expect("Sheep token")
        .primary_face();
    assert_eq!(sheep.types, ["Creature", "Sheep"]);
    assert_eq!((sheep.power, sheep.toughness), (Some(1), Some(1)));
    assert!(sheep.keywords.is_empty());
}

#[test]
fn issue_468_brazen_blademaster_counts_its_artifacts_only_as_it_attacks() {
    let face = FaceExpectation {
        id: "brazen_blademaster",
        name: "Brazen Blademaster",
        face_id: "brazen_blademaster",
        mana_cost: "{2}{R}",
        types: &["Creature", "Orc", "Pirate"],
        keywords: &[],
        power_toughness: Some((2, 3)),
    }
    .check();
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("one attack trigger");
    };
    assert!(trigger.intervening_if.is_none(), "not a CR 603.4 clause");
    assert!(matches!(
        trigger.while_condition.as_ref(),
        Some(GameCondition::Quantity {
            count: CountExpression::Cohort {
                aggregate: CohortAggregate::Count,
                ..
            },
            min: Some(2),
            max: None,
        })
    ));
    assert_eq!(trigger.effect, [pump(2, 1)]);
}
