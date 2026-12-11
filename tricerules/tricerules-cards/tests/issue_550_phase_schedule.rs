//! Issue #550: "followed by an additional main phase", "after this main phase" and the
//! `CurrentPhase` condition, through Seize the Day, Genji Glove and Raph & Leo, Sibling Rivals.
use crate::common;

use common::FaceExpectation;
use tricerules_cards::primitives::{
    AdditionalPhaseAnchor, CombatRole, CurrentPhaseCondition, EffectSubject, SpellEffectKind,
    StaticAbilityDef, TargetKind,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, GameCondition, Keyword, ManaCost, TriggerCondition,
};

const FIRST_COMBAT: GameCondition = GameCondition::CurrentPhase {
    phase: CurrentPhaseCondition::FirstCombatPhaseOfTurn,
};

const ADD_COMBAT_AFTER_THIS_PHASE: SpellEffectKind = SpellEffectKind::AdditionalCombatPhase {
    after: AdditionalPhaseAnchor::ThisPhase,
    followed_by_main_phase: false,
};

#[test]
fn issue_550_registers_complete_seize_the_day() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name("Seize the Day"), Some("seize_the_day"));
    let face = FaceExpectation {
        id: "seize_the_day",
        name: "Seize the Day",
        face_id: "seize_the_day",
        mana_cost: "{3}{R}",
        types: &["Sorcery"],
        keywords: &[],
        power_toughness: None,
    }
    .check();
    assert_eq!(
        face.flashback_cost.as_ref().map(ToString::to_string),
        Some("{2}{R}".to_string())
    );
    let [SpellEffectKind::Untap { subject }, add_phases] = face.spell_effect.as_slice() else {
        panic!("untap target creature, then add the phases");
    };
    assert!(matches!(
        subject,
        EffectSubject::Chosen(filter) if filter.kind == TargetKind::Creature
            && filter.combat_role.is_none()
    ));
    assert_eq!(
        add_phases,
        &SpellEffectKind::AdditionalCombatPhase {
            after: AdditionalPhaseAnchor::ThisMainPhase,
            followed_by_main_phase: true,
        }
    );
    let [group] = face
        .targeting
        .as_ref()
        .expect("one target")
        .groups
        .as_slice()
    else {
        panic!("one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(
        group.effect_indices,
        [0],
        "only the untap targets; an illegal target stops the whole spell (CR 608.2b)"
    );
}

#[test]
fn issue_550_registers_complete_genji_glove() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(registry.id_for_name("Genji Glove"), Some("genji_glove"));
    let face = FaceExpectation {
        id: "genji_glove",
        name: "Genji Glove",
        face_id: "genji_glove",
        mana_cost: "{5}",
        types: &["Artifact", "Equipment"],
        keywords: &[],
        power_toughness: None,
    }
    .check();

    let [static_ability] = face.static_abilities.as_slice() else {
        panic!("equipped creature has double strike");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        &static_ability.definition,
        StaticAbilityDef::AttachedModifier {
            delta_power: 0,
            delta_toughness: 0,
            keywords,
            ..
        } if keywords == &[Keyword::DoubleStrike]
    ));

    let [attacks] = face.triggered_abilities.as_slice() else {
        panic!("one attack trigger");
    };
    assert_eq!(
        attacks.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        attacks.trigger,
        TriggerCondition::WheneverAttachedObjectAttacks
    );
    assert_eq!(
        attacks.intervening_if,
        Some(FIRST_COMBAT),
        "if it's the first combat phase of the turn (CR 603.4)"
    );
    assert!(attacks.targeting.is_none() && !attacks.may);
    assert_eq!(
        attacks.effect,
        [
            SpellEffectKind::Untap {
                subject: EffectSubject::TriggerObject
            },
            ADD_COMBAT_AFTER_THIS_PHASE,
        ],
        "\"untap it\" is the creature that attacked, not a target"
    );

    let [equip] = face.activated_abilities.as_slice() else {
        panic!("equip {{3}}");
    };
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        equip.costs,
        [AbilityCost::Mana(
            ManaCost::parse("{3}").expect("Equip cost")
        )]
    );
    assert!(equip.requires_sorcery_speed());
    assert!(matches!(
        equip.effect.as_slice(),
        [SpellEffectKind::Equip { .. }]
    ));
}

#[test]
fn issue_550_registers_complete_raph_and_leo() {
    let registry = tricerules_cards::registry::global();
    assert_eq!(
        registry.id_for_name("Raph & Leo, Sibling Rivals"),
        Some("raph_&_leo,_sibling_rivals")
    );
    let face = FaceExpectation {
        id: "raph_&_leo,_sibling_rivals",
        name: "Raph & Leo, Sibling Rivals",
        face_id: "raph_leo_sibling_rivals",
        mana_cost: "{1}{R/W}{R/W}",
        types: &["Creature", "Mutant", "Ninja", "Turtle"],
        keywords: &[],
        power_toughness: Some((2, 4)),
    }
    .check();
    assert_eq!(face.supertypes, ["Legendary"]);
    let [attacks] = face.triggered_abilities.as_slice() else {
        panic!("one attack trigger");
    };
    assert_eq!(
        attacks.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        attacks.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    assert_eq!(attacks.intervening_if, Some(FIRST_COMBAT));
    let [SpellEffectKind::Untap { subject }, add_combat] = attacks.effect.as_slice() else {
        panic!("untap the targets, then add a combat phase");
    };
    assert!(matches!(
        subject,
        EffectSubject::Chosen(filter) if filter.kind == TargetKind::Creature
            && filter.combat_role == Some(CombatRole::Attacking)
    ));
    assert_eq!(add_combat, &ADD_COMBAT_AFTER_THIS_PHASE);
    let [group] = attacks
        .targeting
        .as_ref()
        .expect("one target group")
        .groups
        .as_slice()
    else {
        panic!("one target group");
    };
    assert_eq!((group.min, group.max), (1, 2), "one or two targets");
    assert_eq!(group.effect_indices, [0]);
}

#[test]
fn issue_550_additional_combat_shapes_round_trip_and_default_to_after_this_phase() {
    let plain: SpellEffectKind = ron::from_str("AdditionalCombatPhase()").expect("plain");
    assert_eq!(plain, ADD_COMBAT_AFTER_THIS_PHASE);
    assert_eq!(
        ron::to_string(&plain).expect("serialize"),
        "AdditionalCombatPhase()",
        "the defaults serialize as the bare shape"
    );
    let pair: SpellEffectKind =
        ron::from_str("AdditionalCombatPhase(after: ThisMainPhase, followed_by_main_phase: true)")
            .expect("combat then main");
    assert_eq!(
        ron::from_str::<SpellEffectKind>(&ron::to_string(&pair).expect("serialize"))
            .expect("round trip"),
        pair
    );
    for (condition, phase) in [
        (
            "CurrentPhase(phase: MainPhase)",
            CurrentPhaseCondition::MainPhase,
        ),
        (
            "CurrentPhase(phase: CombatPhase)",
            CurrentPhaseCondition::CombatPhase,
        ),
        (
            "CurrentPhase(phase: FirstCombatPhaseOfTurn)",
            CurrentPhaseCondition::FirstCombatPhaseOfTurn,
        ),
    ] {
        let parsed: GameCondition = ron::from_str(condition).expect(condition);
        assert_eq!(parsed, GameCondition::CurrentPhase { phase });
        assert!(parsed.validate().is_ok());
    }
    assert!(
        ron::from_str::<GameCondition>("CurrentPhase(phase: FirstMainPhase)").is_err(),
        "no card asks for the first main phase"
    );
}
