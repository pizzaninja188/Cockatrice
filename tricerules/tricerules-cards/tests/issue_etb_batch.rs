//! Registry conformance for the reviewed ETB/dies direct-RON batch.
//!
//! Shinra Reinforcements, Sunshower Druid, Vault Plunderer, Fierce Empath, Prickly Pair, Head of the
//! Homestead, Agents of HYDRA and Hero in Training were promoted after complete-definition review
//! against the pinned Scryfall snapshot (exact records and `rulings_uri` fetched 2026-09-21).
//! Governance: CR 603.6a (entry triggers), 603.7/700.4 (dies triggers), 121.1 (draw), 701.13
//! (mill), 118.3/119.3 (life gain/loss), 122.1 (counters), 111.10a-b and 111.10s (predefined
//! tokens), 701.18/701.23 (search), and 608.2c (printed instruction order).

use tricerules_cards::primitives::{
    Amount, EffectSubject, GameCondition, InstructionKind, ObjectFilter, PlayerRecipient,
    SearchDestination, SpellEffectKind, TargetKind, TriggerCondition,
};
use tricerules_cards::CounterKind;

fn creature() -> EffectSubject {
    EffectSubject::Chosen(Box::new(ObjectFilter {
        kind: TargetKind::Creature,
        ..ObjectFilter::default()
    }))
}

fn any_player() -> ObjectFilter {
    ObjectFilter {
        kind: TargetKind::AnyPlayer,
        ..ObjectFilter::default()
    }
}

fn token(token: &str, count: u32) -> SpellEffectKind {
    SpellEffectKind::CreateTokens {
        token: token.into(),
        count: Amount::Fixed(count),
        who: PlayerRecipient::Controller,
        tapped: false,
        sacrifice_timing: None,
        power_toughness: None,
    }
}

#[test]
fn issue_etb_batch_maps_definitions() {
    let registry = tricerules_cards::registry::global();

    // Shinra Reinforcements: entry mill three and gain three life.
    let shinra = registry.get("shinra_reinforcements").expect("registered");
    assert_eq!(shinra.name, "Shinra Reinforcements");
    let f = shinra.primary_face();
    assert_eq!(f.mana_cost.to_string(), "{2}{B}");
    assert_eq!(f.types, ["Creature", "Human", "Soldier"]);
    assert_eq!((f.power, f.toughness), (Some(2), Some(3)));
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.effect,
        [
            SpellEffectKind::Mill {
                count: Amount::Fixed(3),
                who: PlayerRecipient::Controller,
            },
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(3),
                who: tricerules_cards::primitives::PlayerRecipient::Controller,
            },
        ]
    );

    // Sunshower Druid: counter + life.
    let sunshower = registry.get("sunshower_druid").expect("registered");
    let f = sunshower.primary_face();
    assert_eq!(f.mana_cost.to_string(), "{G}");
    assert_eq!(f.types, ["Creature", "Frog", "Druid"]);
    assert_eq!((f.power, f.toughness), (Some(0), Some(2)));
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(
        trigger.effect,
        [
            SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Fixed(1),
                subject: creature(),
            },
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(1),
                who: tricerules_cards::primitives::PlayerRecipient::Controller,
            },
        ]
    );
    let [group] = trigger.targeting.as_ref().unwrap().groups.as_slice() else {
        panic!("one group");
    };
    assert_eq!(group.effect_indices, [0]);

    // Vault Plunderer: target player draws and loses one.
    let vault = registry.get("vault_plunderer").expect("registered");
    let f = vault.primary_face();
    assert_eq!(f.mana_cost.to_string(), "{2}{B}");
    assert_eq!((f.power, f.toughness), (Some(3), Some(1)));
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(
        trigger.effect,
        [
            SpellEffectKind::TargetPlayerDraws {
                count: Amount::Fixed(1),
                target: any_player()
            },
            SpellEffectKind::TargetPlayerLosesLife {
                amount: 1,
                target: any_player()
            },
        ]
    );
    assert_eq!(
        trigger.targeting.as_ref().unwrap().groups[0].effect_indices,
        [0, 1]
    );

    // Fierce Empath: optional search for a 6+ mana-value creature.
    let empath = registry.get("fierce_empath").expect("registered");
    let f = empath.primary_face();
    assert_eq!(f.mana_cost.to_string(), "{2}{G}");
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert!(trigger.effect.is_empty());
    let program_owner =
        tricerules_cards::ProgramOwnerId::ability(tricerules_cards::AbilityDefinitionId {
            card_id: "fierce_empath".into(),
            face_id: f.face_id.clone(),
            ability_path: vec![trigger.ability_id.clone()],
        });
    let program = registry
        .compiled_program_for_owner(&program_owner)
        .expect("Fierce Empath's exact triggered ability owns its search Program");
    let [choice_step] = program.body.steps.as_slice() else {
        panic!("Fierce Empath has one optional search choice");
    };
    let tricerules_cards::CompiledInstructionKind::Choose {
        choice,
        chooser,
        optional,
        branches,
        otherwise,
        ..
    } = &choice_step.kind
    else {
        panic!("Fierce Empath search is a structural Choose");
    };
    assert_eq!(choice.as_str(), "search");
    assert_eq!(*chooser, PlayerRecipient::Controller);
    assert!(*optional, "the search is optional");
    assert!(otherwise.steps.is_empty());
    let [branch] = branches.as_slice() else {
        panic!("one search branch");
    };
    assert_eq!(
        branch.presentation,
        tricerules_cards::ChoicePresentation::Generated
    );
    assert_eq!(
        branch.cost,
        tricerules_cards::primitives::ResolutionCost::None
    );
    let [search_step] = branch.body.steps.as_slice() else {
        panic!("one search operation");
    };
    let tricerules_cards::CompiledInstructionKind::Perform(search) = &search_step.kind else {
        panic!("the branch contains SearchLibrary");
    };
    assert_eq!(
        search.as_ref(),
        &SpellEffectKind::SearchLibrary {
            who: PlayerRecipient::Controller,
            optional: false,
            count: 1,
            count_by_cast_cost: None,
            filter: Some(tricerules_cards::primitives::ZoneCardFilter {
                card_type: Some(tricerules_cards::primitives::CardTypeFilter::Creature),
                min_mana_value: Some(6),
                ..Default::default()
            }),
            selection_constraint: None,
            slots: Vec::new(),
            zones: tricerules_cards::primitives::SearchZoneSelection::Fixed(vec![
                tricerules_cards::primitives::CardSearchZone::Library,
            ]),
            destination: SearchDestination::Hand,
            conditional_destination: None,
            shuffle: true,
            reveal: true,
            selection_bounds: Some(tricerules_cards::primitives::SearchSelectionBounds {
                min: 0,
                max: 1,
            }),
        }
    );

    // Token creators.
    for (id, token_id, count) in [
        ("prickly_pair", "mercenary_r_1_1", 1),
        ("head_of_the_homestead", "rabbit_w_1_1", 2),
    ] {
        let definition = registry.get(id).expect("registered");
        let f = definition.primary_face();
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("one trigger");
        };
        assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
        assert_eq!(trigger.effect, [token(token_id, count)]);
        assert!(registry.is_token(token_id));
    }
    let homestead = registry.get("head_of_the_homestead").expect("registered");
    assert_eq!(
        homestead.primary_face().mana_cost.to_string(),
        "{3}{G/W}{G/W}"
    );

    // Agents of HYDRA: dies token.
    let hydra = registry.get("agents_of_hydra").expect("registered");
    let f = hydra.primary_face();
    assert_eq!(f.mana_cost.to_string(), "{1}{B}");
    assert_eq!(f.types, ["Creature", "Human", "Spy", "Villain"]);
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfDies);
    assert_eq!(trigger.effect, [token("villain_b_2_1_menace", 1)]);
    assert!(registry.is_token("villain_b_2_1_menace"));

    // Hero in Training: draw, then conditionally gain two life.
    let hero = registry.get("hero_in_training").expect("registered");
    let f = hero.primary_face();
    assert_eq!(f.mana_cost.to_string(), "{2}{W}");
    let [trigger] = f.triggered_abilities.as_slice() else {
        panic!("one trigger");
    };
    assert!(
        trigger.effect.is_empty(),
        "Hero is fully authored as a program"
    );
    assert!(trigger.modal.is_none());
    assert!(trigger.targeting.is_none());
    assert!(!trigger.may);
    assert!(trigger.intervening_if.is_none());
    let program = trigger
        .program
        .as_ref()
        .expect("Hero's trigger owns its ordered resolution program");
    assert!(program.body.yields.is_empty());
    assert!(program.target_bindings.is_empty());
    let [draw, another_hero] = program.body.steps.as_slice() else {
        panic!("Hero draws, then checks for another Hero");
    };
    assert_eq!(draw.id, "draw_one");
    match &draw.kind {
        InstructionKind::Perform(effect) => assert_eq!(
            **effect,
            SpellEffectKind::Draw {
                who: PlayerRecipient::Controller,
                count: Amount::Fixed(1),
            }
        ),
        other => panic!("Hero starts with its draw, got {other:?}"),
    }
    assert_eq!(another_hero.id, "another_hero");
    let InstructionKind::If { condition, yes, no } = &another_hero.kind else {
        panic!("Hero checks the battlefield after drawing");
    };
    let GameCondition::Quantity {
        count:
            tricerules_cards::primitives::CountExpression::Cohort {
                cohort: tricerules_cards::primitives::Cohort::Battlefield(filter),
                aggregate: tricerules_cards::primitives::CohortAggregate::Count,
            },
        min,
        max,
    } = condition.as_ref()
    else {
        panic!("Hero uses the general battlefield matcher for another Hero");
    };
    assert_eq!(
        filter.controllers,
        tricerules_cards::RelativePlayerSet::Controller
    );
    assert!(filter.matching.required_supertypes.is_empty());
    assert!(filter.matching.token.is_none());
    assert!(filter.any_of.is_none());
    assert_eq!(
        filter.matching.kind,
        tricerules_cards::primitives::TargetKind::AnyPermanent,
        "Kindred Hero need not be a Creature"
    );
    assert!(filter.matching.permanent_types.is_empty());
    assert!(filter.matching.is_color.is_none());
    assert!(filter.matching.name.is_none());
    assert_eq!(filter.matching.required_subtypes, ["Hero"]);
    assert!(filter.exclude_source, "exclude only the source generation");
    assert_eq!(*min, Some(1));
    assert_eq!(*max, None);
    assert_eq!(yes.steps.len(), 1);
    match &yes.steps[0].kind {
        InstructionKind::Perform(effect) => assert_eq!(
            **effect,
            SpellEffectKind::GainLife {
                amount: Amount::Fixed(2),
                who: tricerules_cards::primitives::PlayerRecipient::Controller,
            }
        ),
        other => panic!("Hero gains two life inside the true body, got {other:?}"),
    }
    assert!(no.steps.is_empty());
}

#[test]
fn issue_etb_batch_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, fingerprint) in [
        (
            "shinra_reinforcements",
            "Shinra Reinforcements",
            "e9b6b36685ba2cbd3604e169162b8c540cc2b7fe39324c3642b8f363637b8373",
        ),
        (
            "sunshower_druid",
            "Sunshower Druid",
            "fee02361b6b2ceb1c6be45a4438c9fd87504f006e37e530ac1b57ce8187e5734",
        ),
        (
            "vault_plunderer",
            "Vault Plunderer",
            "5faeae9b5945479e0121383e2d375f589ef361c6e6b15e98e23e49b36737f8b6",
        ),
        (
            "fierce_empath",
            "Fierce Empath",
            "25641c9fc05c267599a14f05d49e6537ac24c0787156a108584d11aa78360c78",
        ),
        (
            "prickly_pair",
            "Prickly Pair",
            "005ea77c859e94ac248c28fe32b7f7cd6022c54b25dc71f0e717c3b884991324",
        ),
        (
            "head_of_the_homestead",
            "Head of the Homestead",
            "c5c13fdb2b93f455eb80cc4a0313b19737bb63b6b67890756838bea6e6b65a7d",
        ),
        (
            "agents_of_hydra",
            "Agents of HYDRA",
            "3a54a129cfb81adc11a48dc85e42b5dc944b6e9a93af0564512b00b4200c5000",
        ),
        (
            "hero_in_training",
            "Hero in Training",
            "5a74ebd15c0eadd128de2dfc007f63f160e68c2450d8a933853671bbe4306925",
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
