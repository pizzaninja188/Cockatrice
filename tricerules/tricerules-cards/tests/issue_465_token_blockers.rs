//! Registry conformance for the #465 token-definition batch: the Hero, Fungus, and Dinosaur
//! predefined tokens plus the three Standard cards they unblock.
//!
//! Dwarven Castle Guard, Synapse Necromage and Scalestorm Summoner were promoted after
//! complete-definition review against the pinned Scryfall snapshot (exact records and
//! `rulings_uri` fetched 2026-09-21). Governance: CR 111.1 (tokens), 603.6c (dies triggers),
//! 508.1/603.2c (attack triggers), and 608.2 (a conditional instruction is evaluated as it
//! resolves).

use tricerules_cards::primitives::{
    Amount, GameCondition, PlayerRecipient, RelativePlayerSet, SpellEffectKind, StaticAbilityDef,
    TriggerCondition,
};
use tricerules_cards::{Color, Layout};

#[test]
fn issue_465_token_blockers_maps_definitions() {
    let registry = tricerules_cards::registry::global();

    // The three predefined tokens carry their printed name, color, types and P/T.
    for (id, name, types, colors, power, toughness) in [
        (
            "hero_c_1_1",
            "Hero",
            &["Creature", "Hero"][..],
            Some(Vec::new()),
            1u32,
            1u32,
        ),
        (
            "fungus_b_1_1_cant_block",
            "Fungus",
            &["Creature", "Fungus"][..],
            Some(vec![Color::Black]),
            1,
            1,
        ),
        (
            "dinosaur_r_3_1",
            "Dinosaur",
            &["Creature", "Dinosaur"][..],
            Some(vec![Color::Red]),
            3,
            1,
        ),
    ] {
        let definition = registry
            .get(id)
            .unwrap_or_else(|| panic!("missing token {id}"));
        assert!(registry.is_token(id), "{id} is a token");
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(definition.name, name, "{id}");
        let f = definition.primary_face();
        assert_eq!(f.types, types, "{id} types");
        assert_eq!(
            (f.power, f.toughness),
            (Some(power as i32), Some(toughness as i32)),
            "{id}"
        );
        assert_eq!(f.colors_override, colors, "{id} colors");
        assert!(
            f.triggered_abilities.is_empty() && f.activated_abilities.is_empty(),
            "{id} has only printed characteristics"
        );
    }

    // The Fungus token cannot block.
    let fungus = registry
        .get("fungus_b_1_1_cant_block")
        .expect("token")
        .primary_face();
    assert!(fungus.static_abilities.iter().any(|ability| matches!(
        &ability.definition,
        StaticAbilityDef::SelfCombatRestriction {
            restriction,
            condition: None,
        } if restriction.cant_block
    )));

    // The Hero token is colorless.
    assert_eq!(
        registry
            .get("hero_c_1_1")
            .expect("token")
            .primary_face()
            .colors_override,
        Some(Vec::new())
    );

    // Two dies triggers that create the new tokens.
    for (id, name, mana, types, power, toughness, token, count) in [
        (
            "dwarven_castle_guard",
            "Dwarven Castle Guard",
            "{1}{W}",
            &["Creature", "Dwarf", "Soldier"][..],
            2,
            1,
            "hero_c_1_1",
            1,
        ),
        (
            "synapse_necromage",
            "Synapse Necromage",
            "{2}{B}",
            &["Creature", "Fungus", "Wizard"][..],
            3,
            1,
            "fungus_b_1_1_cant_block",
            2,
        ),
    ] {
        let definition = registry.get(id).expect("registered");
        let f = definition.primary_face();
        assert_eq!(f.name, name);
        assert_eq!(f.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(f.types, types, "{id} types");
        assert_eq!((f.power, f.toughness), (Some(power), Some(toughness)));
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{id} has one trigger");
        };
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfDies);
        let [effect] = trigger.effect.as_slice() else {
            panic!("{id} has one effect");
        };
        assert!(
            matches!(
                effect,
                SpellEffectKind::CreateTokens { token: got, count: got_count, who: PlayerRecipient::Controller, .. }
                    if got == token && *got_count == Amount::Fixed(count)
            ),
            "{id} creates {count} {token}, got {effect:?}"
        );
    }

    // Scalestorm Summoner: an attack trigger whose Dinosaur is created only while the controller
    // has a creature with power 4 or greater, rechecked as the trigger resolves.
    let scalestorm = registry.get("scalestorm_summoner").expect("registered");
    let f = scalestorm.primary_face();
    assert_eq!(f.name, "Scalestorm Summoner");
    assert_eq!(f.mana_cost.to_string(), "{2}{R}");
    assert_eq!(f.types, ["Creature", "Human", "Warlock"]);
    assert_eq!((f.power, f.toughness), (Some(3), Some(3)));
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(
        trigger.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
            others_have_greater_power: false
        }
    );
    assert!(
        trigger.effect.is_empty(),
        "the authored Program replaces the legacy effect list"
    );
    let program = trigger
        .program
        .as_ref()
        .expect("the attack trigger owns an authored Program");
    assert!(program.body.yields.is_empty());
    let [instruction] = program.body.steps.as_slice() else {
        panic!("one ProgramIf instruction");
    };
    let tricerules_cards::primitives::InstructionKind::If { condition, yes, no } =
        &instruction.kind
    else {
        panic!(
            "authored condition is a ProgramIf, got {:?}",
            instruction.kind
        );
    };
    assert!(
        matches!(
            condition.as_ref(),
            GameCondition::Quantity { count: tricerules_cards::primitives::CountExpression::Cohort { cohort: tricerules_cards::primitives::Cohort::Battlefield(filter), aggregate: tricerules_cards::primitives::CohortAggregate::Maximum(_) }, min: Some(4), max: None } if filter.controllers == RelativePlayerSet::Controller
                && filter.matching.kind == tricerules_cards::primitives::TargetKind::Creature
                && filter.matching.required_supertypes.is_empty()
                && filter.matching.token.is_none()
                && filter.any_of.is_none()
                && filter.matching.is_color.is_none()
                && filter.matching.name.is_none()
                && filter.matching.required_subtypes.is_empty()
                && !filter.exclude_source
        ),
        "power-4 condition, got {:?}",
        condition
    );
    assert!(instruction.bind.is_empty());
    assert!(instruction.input.is_none());
    let [create_token] = yes.steps.as_slice() else {
        panic!("the qualifying ProgramIf body has one instruction");
    };
    let tricerules_cards::primitives::InstructionKind::Perform(effect) = &create_token.kind else {
        panic!(
            "the qualifying body creates a token, got {:?}",
            create_token.kind
        );
    };
    assert_eq!(
        effect.as_ref(),
        &SpellEffectKind::CreateTokens {
            token: "dinosaur_r_3_1".into(),
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }
    );
    assert!(create_token.bind.is_empty());
    assert!(create_token.input.is_none());
    assert!(yes.yields.is_empty());
    assert!(no.steps.is_empty() && no.yields.is_empty());
}

#[test]
fn issue_465_token_blockers_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, fingerprint) in [
        (
            "dwarven_castle_guard",
            "Dwarven Castle Guard",
            "723e672d91d358f4c42f8002ec93fd94decbe8f34abc01bdf437c7957825ccd4",
        ),
        (
            "synapse_necromage",
            "Synapse Necromage",
            "0c3d2340b62b0555d542df9b182a2bf71cdae716fbb79a428741bc41cfd794a7",
        ),
        (
            "scalestorm_summoner",
            "Scalestorm Summoner",
            "1cdca9b779c8629ee9f110dbdc2298a50438b70972786cda6f510a19f3b45aa7",
        ),
    ] {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[4], fingerprint, "fingerprint drift for {id}");
    }
}
