//! Issue #404: Fear of Missing Out and Aurelia, the Warleader, the first consumers of the
//! `AdditionalCombatPhase` instruction (CR 500.8) and of the "attacks for the first time each
//! turn" qualifier on `WheneverSelfAttacks`.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    AdditionalPhaseAnchor, Amount, DiscardQuantity, EffectSubject, InstructionKind, MassPlayerSet,
    PlayerRecipient, TargetKind,
};
use tricerules_cards::{
    AbilityPresentation, Cohort, CohortAggregate, CountExpression, GameCondition, Keyword,
    RelativePlayerSet, SpellEffectKind, TriggerCondition,
};

const FIRST_ATTACK_EACH_TURN: TriggerCondition = TriggerCondition::WheneverSelfAttacks {
    minimum_other_attackers: 0,
    first_time_each_turn: true,
};

#[test]
fn issue_404_registers_complete_fear_of_missing_out() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(
        registry.id_for_name("Fear of Missing Out"),
        Some("fear_of_missing_out")
    );
    let face = FaceExpectation {
        id: "fear_of_missing_out",
        name: "Fear of Missing Out",
        face_id: "fear_of_missing_out",
        mana_cost: "{1}{R}",
        types: &["Enchantment", "Creature", "Nightmare"],
        keywords: &[],
        power_toughness: Some((2, 3)),
    }
    .check();
    let [enters, attacks] = face.triggered_abilities.as_slice() else {
        panic!("an enters trigger and a Delirium attack trigger");
    };

    assert_eq!(
        enters.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(enters.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!enters.may, "the discard-then-draw is mandatory");
    let steps = &enters
        .program
        .as_ref()
        .expect("discard, then draw, in printed order")
        .body
        .steps;
    let ops: Vec<&SpellEffectKind> = steps
        .iter()
        .map(|step| match &step.kind {
            InstructionKind::Perform(op) => op.as_ref(),
            other => panic!("unexpected instruction {other:?}"),
        })
        .collect();
    assert_eq!(
        ops,
        [
            &SpellEffectKind::Discard {
                who: PlayerRecipient::Controller,
                quantity: DiscardQuantity::Exact(1),
            },
            &SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(1),
            },
        ]
    );

    assert_eq!(
        attacks.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(attacks.trigger, FIRST_ATTACK_EACH_TURN);
    assert_eq!(
        attacks.max_triggers_per_turn, None,
        "\"for the first time each turn\" is not a trigger-count cap"
    );
    assert!(!attacks.triggers_only_once);
    assert_eq!(
        attacks.intervening_if,
        Some(GameCondition::Quantity {
            count: CountExpression::Cohort {
                cohort: Cohort::Graveyard {
                    owners: RelativePlayerSet::Controller,
                    filter: None,
                },
                aggregate: CohortAggregate::DistinctCardTypes,
            },
            min: Some(4),
            max: None,
        }),
        "Delirium is an intervening-if (CR 603.4)"
    );
    let [SpellEffectKind::Untap { subject }, SpellEffectKind::AdditionalCombatPhase {
        after: AdditionalPhaseAnchor::ThisPhase,
        followed_by_main_phase: false,
    }] = attacks.effect.as_slice()
    else {
        panic!("untap target creature, then add a combat phase");
    };
    assert!(matches!(
        subject,
        EffectSubject::Chosen(filter) if filter.kind == TargetKind::Creature
    ));
    let groups = &attacks.targeting.as_ref().expect("one target group").groups;
    let [group] = groups.as_slice() else {
        panic!("one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(
        group.effect_indices,
        [0],
        "only the untap is targeted; the added combat depends on the ability resolving"
    );
}

#[test]
fn issue_404_registers_complete_aurelia_the_warleader() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(
        registry.id_for_name("Aurelia, the Warleader"),
        Some("aurelia,_the_warleader")
    );
    let face = FaceExpectation {
        id: "aurelia,_the_warleader",
        name: "Aurelia, the Warleader",
        face_id: "aurelia_the_warleader",
        mana_cost: "{2}{R}{R}{W}{W}",
        types: &["Creature", "Angel"],
        keywords: &[Keyword::Flying, Keyword::Vigilance, Keyword::Haste],
        power_toughness: Some((3, 4)),
    }
    .check();
    assert_eq!(face.supertypes, ["Legendary"]);
    let [attacks] = face.triggered_abilities.as_slice() else {
        panic!("one attack trigger");
    };
    assert_eq!(
        attacks.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(attacks.trigger, FIRST_ATTACK_EACH_TURN);
    assert!(attacks.targeting.is_none() && attacks.intervening_if.is_none() && !attacks.may);
    assert!(matches!(
        attacks.effect.as_slice(),
        [
            SpellEffectKind::UntapAll {
                players: MassPlayerSet::Controller,
                filter,
            },
            SpellEffectKind::AdditionalCombatPhase {
                after: AdditionalPhaseAnchor::ThisPhase,
                followed_by_main_phase: false,
            },
        ] if filter.kind == TargetKind::Creature
    ));
}

#[test]
fn issue_404_first_attack_qualifier_round_trips_and_defaults_off() {
    let ordinary: TriggerCondition =
        ron::from_str("WheneverSelfAttacks(minimum_other_attackers: 0)").expect("ordinary");
    assert_eq!(
        ordinary,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    assert_eq!(
        ron::to_string(&ordinary).expect("serialize"),
        "WheneverSelfAttacks(minimum_other_attackers:0)",
        "existing definitions serialize unchanged"
    );
    let first: TriggerCondition = ron::from_str(
        "WheneverSelfAttacks(minimum_other_attackers: 0, first_time_each_turn: true)",
    )
    .expect("first attack each turn");
    assert_eq!(first, FIRST_ATTACK_EACH_TURN);
}
