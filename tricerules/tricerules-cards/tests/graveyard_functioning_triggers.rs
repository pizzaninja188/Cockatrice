//! Registry conformance for triggered abilities that function from their owner's graveyard
//! (CR 113.6k / 113.6m): Flamewake Phoenix (#349, Oracle 9e43805d-3576-47d4-9331-524869ab99d0),
//! Darklight Phoenix (Oracle e4b51c2d-7e56-435b-89d6-85e33df65879) and Forsaken Miner (Oracle
//! d37e0127-6f68-438e-8b9e-a71bb3c34733). Expectations are the printed Oracle values.

use tricerules_cards::primitives::{
    AbilitySourceZone, CastTriggerPlayer, CombatRestriction, GameCondition, InstructionKind,
    Keyword, ResolutionCost, SpellEffectKind, StaticAbilityDef, TriggerCondition,
};
use tricerules_cards::{AbilityPresentation, CardFace, CardRegistry, Layout, ManaCost};

fn face(id: &str) -> &'static CardFace {
    let registry = tricerules_cards::registry::global();
    let definition = registry.get(id).expect("registered");
    assert_eq!(definition.layout, Layout::Normal);
    assert!(definition.oracle_id.is_none(), "the name is unique");
    definition.primary_face()
}

/// The single printed graveyard trigger, after checking its common shape.
fn graveyard_trigger(face: &CardFace) -> &tricerules_cards::primitives::TriggeredAbilityDef {
    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("exactly the printed graveyard trigger");
    };
    assert_eq!(trigger.source_zone, AbilitySourceZone::Graveyard);
    assert!(!trigger.may, "the payment, not the trigger, is optional");
    assert!(trigger.targeting.is_none() && trigger.modal.is_none());
    assert!(!trigger.triggers_only_once && trigger.max_triggers_per_turn.is_none());
    trigger
}

/// "You may pay {cost}. If you do, return this card from your graveyard to the battlefield."
fn assert_optional_payment_returns_source(
    trigger: &tricerules_cards::primitives::TriggeredAbilityDef,
    cost: &str,
) {
    assert!(trigger.effect.is_empty());
    let program = trigger.program.as_ref().expect("payment program");
    let [step] = program.body.steps.as_slice() else {
        panic!("one optional payment choice");
    };
    let InstructionKind::Choose {
        optional,
        branches,
        otherwise,
        ..
    } = &step.kind
    else {
        panic!("a resolution choice");
    };
    assert!(*optional, "declining is legal");
    assert!(otherwise.steps.is_empty(), "declining does nothing");
    let [branch] = branches.as_slice() else {
        panic!("one paid branch");
    };
    assert_eq!(
        branch.cost,
        ResolutionCost::Mana(ManaCost::parse(cost).expect("printed cost"))
    );
    let [entry] = branch.body.steps.as_slice() else {
        panic!("the paid branch only returns the card");
    };
    assert!(matches!(
        &entry.kind,
        InstructionKind::Perform(effect)
            if **effect == SpellEffectKind::PutAbilitySourceOntoBattlefield
    ));
}

fn ferocious() -> GameCondition {
    ron::from_str(
        "Quantity(count: BattlefieldMaximum(filter: (controllers: Controller, matching: \
         (kind: Creature)), characteristic: Power), min: Some(4))",
    )
    .expect("ferocious condition")
}

#[test]
fn flamewake_phoenix_maps_its_printed_lines() {
    let face = face("flamewake_phoenix");
    assert_eq!(face.name, "Flamewake Phoenix");
    assert_eq!(face.mana_cost.to_string(), "{1}{R}{R}");
    assert_eq!(face.types, ["Creature", "Phoenix"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
    assert_eq!(face.keywords, [Keyword::Flying, Keyword::Haste], "line 1");
    let [must_attack] = face.static_abilities.as_slice() else {
        panic!("exactly the must-attack static");
    };
    assert_eq!(
        must_attack.definition,
        StaticAbilityDef::SelfCombatRestriction {
            restriction: CombatRestriction {
                must_attack: true,
                ..Default::default()
            },
            condition: None,
        },
        "line 2"
    );
    let trigger = graveyard_trigger(face);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        trigger.trigger,
        TriggerCondition::AtBeginningOfCombat {
            player: CastTriggerPlayer::Controller
        },
        "at the beginning of combat on your turn"
    );
    assert_eq!(trigger.intervening_if, Some(ferocious()));
    assert_optional_payment_returns_source(trigger, "{R}");
    assert!(face.activated_abilities.is_empty() && face.spell_effect.is_empty());
}

#[test]
fn darklight_phoenix_maps_its_printed_lines() {
    let face = face("darklight_phoenix");
    assert_eq!(face.name, "Darklight Phoenix");
    assert_eq!(face.mana_cost.to_string(), "{3}{B}");
    assert_eq!(face.types, ["Creature", "Phoenix"]);
    assert_eq!((face.power, face.toughness), (Some(3), Some(2)));
    assert_eq!(face.keywords, [Keyword::Flying, Keyword::Haste], "line 1");
    let trigger = graveyard_trigger(face);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        trigger.trigger,
        TriggerCondition::AtBeginningOfCombat {
            player: CastTriggerPlayer::Controller
        }
    );
    assert_eq!(
        trigger.intervening_if,
        Some(
            ron::from_str("Quantity(count: CreatureDeathsThisTurn, min: Some(2))")
                .expect("two or more creatures died this turn")
        )
    );
    assert!(trigger.program.is_none());
    assert_eq!(
        trigger.effect,
        [SpellEffectKind::PutAbilitySourceOntoBattlefield],
        "a mandatory return"
    );
    assert!(face.static_abilities.is_empty() && face.activated_abilities.is_empty());
}

#[test]
fn forsaken_miner_maps_its_printed_lines() {
    let face = face("forsaken_miner");
    assert_eq!(face.name, "Forsaken Miner");
    assert_eq!(face.mana_cost.to_string(), "{B}");
    assert_eq!(face.types, ["Creature", "Skeleton", "Rogue"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
    assert!(face.keywords.is_empty());
    let [cant_block] = face.static_abilities.as_slice() else {
        panic!("exactly the can't-block static");
    };
    assert_eq!(
        cant_block.definition,
        StaticAbilityDef::SelfCombatRestriction {
            restriction: CombatRestriction {
                cant_block: true,
                ..Default::default()
            },
            condition: None,
        },
        "line 1"
    );
    let trigger = graveyard_trigger(face);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverPlayerCommitsCrime {
            player: CastTriggerPlayer::Controller
        },
        "whenever you commit a crime"
    );
    assert!(trigger.intervening_if.is_none());
    assert_optional_payment_returns_source(trigger, "{B}");
}

#[test]
fn battlefield_triggers_keep_their_serialized_shape() {
    // Review maps read typed paths from the serialized faces: the default zone is omitted.
    let registry = tricerules_cards::registry::global();
    let trigger = |id: &str| {
        ron::to_string(&registry.get(id).expect("registered").faces[0].triggered_abilities[0])
            .expect("serialize")
    };
    assert!(!trigger("hardbristle_bandit").contains("source_zone"));
    assert!(trigger("forsaken_miner").contains("source_zone:Graveyard"));
}

fn probe(triggered: &str) -> Result<(), String> {
    let card = format!(
        r#"(id: "probe", name: "Probe", face_id: "probe", mana_cost: "{{B}}",
            types: ["Creature"], power: 1, toughness: 1, {triggered})"#
    );
    CardRegistry::from_chunks_and_tokens(&[&card], &[])
        .map(|_| ())
        .map_err(|error| error.to_string())
}

const RETURN: &str = "effect: [PutAbilitySourceOntoBattlefield]";
const PAY_TO_RETURN: &str = r#"program: Some((body: (steps: [(id: "pay", kind: Choose(
    choice: "pay", chooser: Controller, optional: true, branches: [(branch_id: "b",
    presentation: OracleLines([1]), cost: Mana("{B}"), body: (steps: [(id: "r",
    kind: Perform(PutAbilitySourceOntoBattlefield))]))], otherwise: ()))])))"#;

fn trigger(zone: &str, trigger: &str, rest: &str) -> String {
    format!(
        r#"triggered_abilities: [(ability_id: "t", presentation: Fallback,
            source_zone: {zone}, trigger: {trigger}, {rest})]"#
    )
}

#[test]
fn graveyard_trigger_definitions_are_admitted_only_in_their_supported_shape() {
    for condition in [
        "AtBeginningOfCombat()",
        "AtBeginningOfUpkeep()",
        "AtBeginningOfEndStep()",
        "WheneverPlayerCommitsCrime()",
    ] {
        probe(&trigger("Graveyard", condition, RETURN)).expect(condition);
        probe(&trigger("Graveyard", condition, PAY_TO_RETURN)).expect(condition);
    }

    // Self and zone-change conditions describe a permanent (CR 113.6).
    for condition in [
        "WhenSelfDies",
        "WhenSelfEntersBattlefield",
        "WheneverSelfAttacks(minimum_other_attackers: 0)",
    ] {
        let error = probe(&trigger("Graveyard", condition, RETURN)).unwrap_err();
        assert!(
            error.contains("phase-beginning or crime"),
            "{condition}: {error}"
        );
    }
    // Only a non-battlefield ability can put its own source onto the battlefield.
    for body in [RETURN, PAY_TO_RETURN] {
        let error = probe(&trigger("Battlefield", "AtBeginningOfCombat()", body)).unwrap_err();
        assert!(error.contains("graveyard triggered ability"), "{error}");
    }
    let error = probe(&trigger("Hand", "AtBeginningOfCombat()", RETURN)).unwrap_err();
    assert!(error.contains("hand source"), "{error}");
    // Trigger limits are per battlefield object.
    for limit in ["triggers_only_once: true", "max_triggers_per_turn: Some(1)"] {
        let error = probe(&trigger(
            "Graveyard",
            "AtBeginningOfCombat()",
            &format!("{RETURN}, {limit}"),
        ))
        .unwrap_err();
        assert!(error.contains("per battlefield object"), "{limit}: {error}");
    }
}

#[test]
fn created_abilities_and_activated_programs_cannot_borrow_the_graveyard_zone() {
    let grant = r#"spell_effect: [GrantTriggeredAbility(subject: Chosen((kind: Creature)),
        ability: (ability_id: "g", presentation: Fallback, source_zone: Graveyard,
        trigger: AtBeginningOfCombat(), effect: [GainLife(amount: 1)]))]"#;
    let card = format!(
        r#"(id: "grant", name: "Grant", face_id: "grant", mana_cost: "{{W}}",
            types: ["Sorcery"], {grant})"#
    );
    let error = CardRegistry::from_chunks_and_tokens(&[&card], &[])
        .map(|_| ())
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("only a printed triggered ability"),
        "{error}"
    );

    let activated = r#"activated_abilities: [(ability_id: "a", presentation: Fallback,
        source_zone: Graveyard, costs: [Mana("{B}")], effect: [], program: Some((body: (steps: [(id: "r",
        kind: Perform(PutAbilitySourceOntoBattlefield))]))))]"#;
    let error = probe(activated).unwrap_err();
    assert!(
        error.contains("flat effect paired with its cost"),
        "{error}"
    );
}
