//! Registry identities for the issue #423 Station threshold batch.
//!
//! Oracle text verified against the pinned Scryfall `oracle_cards` bulk
//! (`27bf3214-1271-490b-bdfe-c0be6c23d02e`, compressed SHA-256
//! `9bb0c7853625c76597fdee2f97d54d376feca71aa16645b7e38b214c74ef807a`) and the
//! full local corpus. CR 702.184 defines Station as a sorcery-speed activated
//! ability that puts charge counters equal to the tapped creature's power on the
//! source; the threshold striations are continuously reevaluated static
//! abilities (CR 611.3/613), with CR 721.2a base P/T for the animation.
//!
//! The excluded cohort identities (Adagia, Entropic Battlecruiser, Susurian
//! Dirgecraft) intentionally have no registry entry here; their unsupported
//! clauses stay fail-closed. The Seriema shipped with #434's tapped legendary scope.

use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardResultAction, CardResultFilter,
    CardResultSource, CardSearchZone, CardTypeFilter, CountExpression, CreatureScopeController,
    CreatureScopeFilter, EffectSubject, GameCondition, ObjectCharacteristic, ObjectFilter,
    ObjectPaymentConstraint, PlayerRecipient, RelativePlayerSet, ResolvingEffectDuration,
    ResolvingPermanentModifier, SearchDestination, SearchZoneSelection, SpellEffectKind,
    StaticAbilityDef, TargetController, TargetKind, TriggerCondition, TypeLineAddition,
    ZoneCardFilter,
};
use tricerules_cards::{
    AbilityPresentation, CardFace, ChoicePresentation, CounterKind, Keyword, ManaCost,
};

struct SpacecraftFixture {
    id: &'static str,
    name: &'static str,
    mana: &'static str,
    power: i32,
    toughness: i32,
    threshold: u32,
    station_line: u16,
    keywords: &'static [Keyword],
}

const SPACECRAFT: [SpacecraftFixture; 7] = [
    SpacecraftFixture {
        id: "atmospheric_greenhouse",
        name: "Atmospheric Greenhouse",
        mana: "{4}{G}",
        power: 5,
        toughness: 4,
        threshold: 8,
        station_line: 2,
        keywords: &[Keyword::Flying, Keyword::Trample],
    },
    SpacecraftFixture {
        id: "dawnsire,_sunstar_dreadnought",
        name: "Dawnsire, Sunstar Dreadnought",
        mana: "{5}",
        power: 20,
        toughness: 20,
        threshold: 20,
        station_line: 1,
        keywords: &[Keyword::Flying],
    },
    SpacecraftFixture {
        id: "larval_scoutlander",
        name: "Larval Scoutlander",
        mana: "{2}{G}",
        power: 3,
        toughness: 3,
        threshold: 7,
        station_line: 2,
        keywords: &[Keyword::Flying],
    },
    SpacecraftFixture {
        id: "lumen-class_frigate",
        name: "Lumen-Class Frigate",
        mana: "{1}{W}",
        power: 3,
        toughness: 5,
        threshold: 12,
        station_line: 1,
        keywords: &[Keyword::Flying, Keyword::Lifelink],
    },
    SpacecraftFixture {
        id: "sledge-class_seedship",
        name: "Sledge-Class Seedship",
        mana: "{2}{G}",
        power: 4,
        toughness: 5,
        threshold: 7,
        station_line: 1,
        keywords: &[Keyword::Flying],
    },
    SpacecraftFixture {
        id: "specimen_freighter",
        name: "Specimen Freighter",
        mana: "{5}{U}",
        power: 4,
        toughness: 7,
        threshold: 9,
        station_line: 2,
        keywords: &[Keyword::Flying],
    },
    SpacecraftFixture {
        id: "synthesizer_labship",
        name: "Synthesizer Labship",
        mana: "{U}",
        power: 4,
        toughness: 4,
        threshold: 9,
        station_line: 1,
        keywords: &[Keyword::Flying, Keyword::Vigilance],
    },
];

fn registered_face(card_id: &str) -> CardFace {
    tricerules_cards::registry::global()
        .get(card_id)
        .unwrap_or_else(|| panic!("{card_id} must be registered"))
        .primary_face()
        .clone()
}

fn station_cost() -> AbilityCost {
    AbilityCost::TapPermanents {
        constraint: ObjectPaymentConstraint::ExactCount(1),
        filter: ObjectFilter {
            kind: TargetKind::Creature,
            controller: TargetController::You,
            ..ObjectFilter::default()
        },
        exclude_source: true,
    }
}

fn station_effect() -> SpellEffectKind {
    SpellEffectKind::PutCounters {
        counter: CounterKind::Charge,
        count: Amount::Count(CountExpression::CardResultCharacteristicSum {
            filter: CardResultFilter {
                source: CardResultSource::Payment,
                action: CardResultAction::Tap,
                players: RelativePlayerSet::Controller,
                card_type: Some(CardTypeFilter::Creature),
            },
            characteristic: ObjectCharacteristic::Power,
        }),
        subject: EffectSubject::Source,
    }
}

fn threshold_static(face: &CardFace, threshold: u32) -> StaticAbilityDef {
    face.static_abilities
        .iter()
        .find(|ability| {
            matches!(
                ability.definition,
                StaticAbilityDef::ConditionalSelfModifier {
                    condition: GameCondition::Quantity { count: CountExpression::SourceCounterCount { counter: CounterKind::Charge }, min: Some(min), max: None },
                    ..
                } if min == i64::from(threshold)
            )
        })
        .unwrap_or_else(|| panic!("{} must have a {threshold}+ charge threshold", face.name))
        .definition
        .clone()
}

#[test]
fn issue_423_spacecraft_faces_have_exact_station_activation_and_thresholds() {
    for SpacecraftFixture {
        id,
        name,
        mana,
        power,
        toughness,
        threshold,
        station_line,
        keywords,
    } in SPACECRAFT
    {
        let face = registered_face(id);
        assert_eq!(face.name, name, "{id}");
        assert_eq!(
            face.mana_cost,
            ManaCost::parse(mana).expect("printed cost"),
            "{id}"
        );
        assert_eq!(face.types, ["Artifact", "Spacecraft"], "{id}");
        assert_eq!(
            (face.power, face.toughness),
            (Some(power), Some(toughness)),
            "{id}"
        );
        assert_eq!(
            face.keywords,
            Vec::<Keyword>::new(),
            "{id} prints no standalone keyword"
        );

        let [station] = face.activated_abilities.as_slice() else {
            panic!("{id} must have exactly one printed activated ability");
        };
        assert_eq!(station.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(station.source_zone, AbilitySourceZone::Battlefield, "{id}");
        assert_eq!(station.timing, ActivationTiming::SorcerySpeed, "{id}");
        assert_eq!(station.costs, [station_cost()], "{id}");
        assert_eq!(station.effect, [station_effect()], "{id}");
        assert_eq!(
            station.presentation,
            AbilityPresentation::OracleLines(vec![station_line]),
            "{id} maps the activation to its printed Station line"
        );

        let StaticAbilityDef::ConditionalSelfModifier {
            condition,
            add_types,
            base_power,
            base_toughness,
            keywords: static_keywords,
            ..
        } = threshold_static(&face, threshold)
        else {
            panic!("{id} threshold must be a conditional self modifier");
        };
        assert_eq!(
            condition,
            GameCondition::Quantity {
                count: CountExpression::SourceCounterCount {
                    counter: CounterKind::Charge
                },
                min: Some(i64::from(threshold)),
                max: None
            },
            "{id}"
        );
        assert_eq!(
            add_types,
            TypeLineAddition {
                land_types: Vec::new(),
                card_types: vec![tricerules_cards::primitives::PermanentTypeFilter::Creature],
                creature_types: Vec::new(),
            },
            "{id} animates into an artifact creature"
        );
        assert_eq!(
            (base_power, base_toughness),
            (Some(power as i64), Some(toughness as i64)),
            "{id}"
        );
        assert_eq!(static_keywords, keywords, "{id}");
    }
}

#[test]
fn issue_423_dawnsire_striation_grants_the_threshold_attack_trigger() {
    let face = registered_face("dawnsire,_sunstar_dreadnought");
    assert_eq!(face.supertypes, ["Legendary"]);
    let StaticAbilityDef::ConditionalSelfModifier {
        condition,
        triggered_abilities,
        ..
    } = threshold_static(&face, 10)
    else {
        panic!("Dawnsire's 10+ striation must be a conditional self modifier");
    };
    assert_eq!(
        condition,
        GameCondition::Quantity {
            count: CountExpression::SourceCounterCount {
                counter: CounterKind::Charge
            },
            min: Some(10),
            max: None
        }
    );
    let [attack] = triggered_abilities.as_slice() else {
        panic!("Dawnsire's 10+ striation grants exactly one triggered ability");
    };
    assert_eq!(
        attack.trigger,
        TriggerCondition::WheneverControllerAttacks {
            min_attackers: None,
            max_attackers: None,
            attacker_filter: None,
        }
    );
    assert_eq!(
        attack.effect,
        [SpellEffectKind::DamageTarget {
            amount: Amount::Fixed(100),
            target: ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![
                    tricerules_cards::primitives::PermanentTypeFilter::Creature,
                    tricerules_cards::primitives::PermanentTypeFilter::Planeswalker,
                ],
                ..ObjectFilter::default()
            },
        }]
    );
    let targeting = attack
        .targeting
        .as_ref()
        .expect("Dawnsire's trigger targets");
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (0, 1));
}

#[test]
fn issue_423_lumen_and_synthesizer_striations_are_threshold_gated() {
    let lumen = registered_face("lumen-class_frigate");
    let anthem = lumen
        .static_abilities
        .iter()
        .find_map(|ability| match &ability.definition {
            StaticAbilityDef::AnthemPt {
                condition,
                filter,
                delta_power,
                delta_toughness,
            } => Some((
                condition.clone(),
                filter.clone(),
                *delta_power,
                *delta_toughness,
            )),
            _ => None,
        })
        .expect("Lumen-Class Frigate prints the 2+ anthem");
    assert_eq!(
        anthem.0,
        Some(GameCondition::Quantity {
            count: CountExpression::SourceCounterCount {
                counter: CounterKind::Charge
            },
            min: Some(2),
            max: None
        })
    );
    assert_eq!(
        anthem.1.controller,
        Some(CreatureScopeController::YouControl)
    );
    assert!(anthem.1.exclude_self, "the anthem excludes its own source");
    assert_eq!((anthem.2, anthem.3), (1, 1));

    let synthesizer = registered_face("synthesizer_labship");
    let StaticAbilityDef::ConditionalSelfModifier {
        condition,
        triggered_abilities,
        ..
    } = threshold_static(&synthesizer, 2)
    else {
        panic!("Synthesizer's 2+ striation must be a conditional self modifier");
    };
    assert_eq!(
        condition,
        GameCondition::Quantity {
            count: CountExpression::SourceCounterCount {
                counter: CounterKind::Charge
            },
            min: Some(2),
            max: None
        }
    );
    let [combat] = triggered_abilities.as_slice() else {
        panic!("Synthesizer's 2+ striation grants exactly one triggered ability");
    };
    assert_eq!(
        combat.trigger,
        TriggerCondition::AtBeginningOfCombat {
            player: tricerules_cards::CastTriggerPlayer::Controller,
        }
    );
    assert_eq!(combat.effect.len(), 3);
    let [SpellEffectKind::ApplyPermanentModifier {
        modifier: ResolvingPermanentModifier::AddTypes(addition),
        duration: ResolvingEffectDuration::UntilEndOfTurn,
        ..
    }, SpellEffectKind::ApplyPermanentModifier {
        modifier: ResolvingPermanentModifier::SetBasePowerToughness { power, toughness },
        duration: ResolvingEffectDuration::UntilEndOfTurn,
        ..
    }, SpellEffectKind::ApplyPermanentModifier {
        modifier: ResolvingPermanentModifier::GrantKeywords(keywords),
        duration: ResolvingEffectDuration::UntilEndOfTurn,
        ..
    }] = combat.effect.as_slice()
    else {
        panic!("Synthesizer composes type, base P/T, and keyword modifiers");
    };
    assert_eq!(
        addition.card_types,
        [tricerules_cards::primitives::PermanentTypeFilter::Creature]
    );
    assert_eq!((*power, *toughness), (2, 2));
    assert_eq!(keywords, &[Keyword::Flying]);
    let targeting = combat.targeting.as_ref().expect("the animation targets");
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (0, 1));
}

#[test]
fn issue_423_companion_abilities_are_registered_exactly() {
    let greenhouse = registered_face("atmospheric_greenhouse");
    let [entry] = greenhouse.triggered_abilities.as_slice() else {
        panic!("Atmospheric Greenhouse has one entry trigger");
    };
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        entry.effect,
        [SpellEffectKind::PutCountersAll {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            filter: CreatureScopeFilter {
                controller: Some(CreatureScopeController::YouControl),
                ..CreatureScopeFilter::default()
            },
        }]
    );

    let larval = registered_face("larval_scoutlander");
    let [entry] = larval.triggered_abilities.as_slice() else {
        panic!("Larval Scoutlander has one entry trigger");
    };
    assert_eq!(entry.ability_id.as_str(), "triggered_01");
    assert_eq!(
        entry.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(entry.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(
        entry.effect.is_empty(),
        "Larval's trigger uses its Program body"
    );
    assert!(entry.program.is_some());

    let owner = tricerules_cards::ProgramOwnerId::ability(tricerules_cards::AbilityDefinitionId {
        card_id: "larval_scoutlander".to_owned(),
        face_id: larval.face_id.clone(),
        ability_path: vec![entry.ability_id.clone()],
    });
    let program = tricerules_cards::registry::global()
        .compiled_program_for_owner(&owner)
        .expect("Larval's exact triggered ability owns a compiled Program");
    assert_eq!(program.owner, owner);
    assert!(program.body.yields.is_empty());
    let [choice] = program.body.steps.as_slice() else {
        panic!("Larval's compiled trigger has one optional sacrifice choice");
    };
    let tricerules_cards::primitives::CompiledInstructionKind::Choose {
        chooser,
        optional,
        branches,
        otherwise,
        ..
    } = &choice.kind
    else {
        panic!("Larval's optionality remains on the compiled Choose");
    };
    assert_eq!(*chooser, PlayerRecipient::Controller);
    assert!(*optional);
    assert!(otherwise.steps.is_empty());
    let [branch] = branches.as_slice() else {
        panic!("Larval has exactly one sacrifice branch");
    };
    assert_eq!(branch.branch_id.as_str(), "sacrifice_a_land_or_lander");
    assert_eq!(
        branch.presentation,
        ChoicePresentation::OracleLines(vec![1])
    );
    assert_eq!(
        branch.cost,
        tricerules_cards::primitives::ResolutionCost::SacrificePermanent {
            filter: ObjectFilter {
                any_of: Some(vec![
                    ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        controller: TargetController::You,
                        permanent_types: vec![
                            tricerules_cards::primitives::PermanentTypeFilter::Land
                        ],
                        ..ObjectFilter::default()
                    },
                    ObjectFilter {
                        kind: TargetKind::AnyPermanent,
                        controller: TargetController::You,
                        required_subtypes: vec!["Lander".into()],
                        ..ObjectFilter::default()
                    },
                ]),
                ..ObjectFilter::default()
            },
            source_only: false,
        }
    );
    assert!(branch.body.yields.is_empty());
    let [search] = branch.body.steps.as_slice() else {
        panic!("Larval's sacrifice branch performs one library search");
    };
    assert!(search.outputs.is_empty(), "the direct search has no result");
    let tricerules_cards::primitives::CompiledInstructionKind::Perform(effect) = &search.kind
    else {
        panic!("Larval's branch performs the direct search");
    };
    assert!(matches!(
        effect.as_ref(),
        SpellEffectKind::SearchLibrary {
            who: PlayerRecipient::Controller,
            optional: false,
            count: 2,
            count_by_cast_cost: None,
            filter: Some(filter),
            selection_constraint: None,
            slots,
            zones,
            destination: SearchDestination::Battlefield { tapped: true },
            conditional_destination: None,
            shuffle: true,
            reveal: false,
            selection_bounds: Some(
                tricerules_cards::primitives::SearchSelectionBounds { min: 0, max: 2 },
            ),
        } if filter == &ZoneCardFilter {
            card_type: Some(CardTypeFilter::BasicLand),
            ..ZoneCardFilter::default()
        } && zones == &SearchZoneSelection::default()
            && slots.is_empty()
            && filter.validate().is_ok()
    ));

    // CR 722.2: the attack triggers are printed in the threshold striations, so the threshold
    // static ability grants them; neither exists below the threshold.
    let sledge = registered_face("sledge-class_seedship");
    assert!(sledge.triggered_abilities.is_empty());
    let StaticAbilityDef::ConditionalSelfModifier {
        triggered_abilities: sledge_granted,
        ..
    } = threshold_static(&sledge, 7)
    else {
        panic!("Sledge-Class Seedship's 7+ striation");
    };
    let [attack] = sledge_granted.as_slice() else {
        panic!("Sledge-Class Seedship's 7+ striation grants one attack trigger");
    };
    assert_eq!(
        attack.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        attack.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    let [SpellEffectKind::SearchLibrary {
        optional,
        zones,
        destination,
        shuffle,
        filter,
        ..
    }] = attack.effect.as_slice()
    else {
        panic!("Sledge-Class Seedship puts a hand card onto the battlefield");
    };
    assert!(*optional);
    assert_eq!(
        zones,
        &SearchZoneSelection::Fixed(vec![CardSearchZone::Hand])
    );
    assert_eq!(
        destination,
        &SearchDestination::Battlefield { tapped: false }
    );
    assert!(!*shuffle);
    assert_eq!(
        filter,
        &Some(ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..ZoneCardFilter::default()
        })
    );

    let specimen = registered_face("specimen_freighter");
    let [bounce] = specimen.triggered_abilities.as_slice() else {
        panic!("Specimen Freighter prints one ungated entry trigger");
    };
    assert!(bounce
        .effect
        .iter()
        .any(|effect| matches!(effect, SpellEffectKind::ReturnToOwnersHand { .. })));
    assert_eq!(bounce.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    let targeting = bounce.targeting.as_ref().expect("the bounce targets");
    assert_eq!((targeting.groups[0].min, targeting.groups[0].max), (0, 2));
    let StaticAbilityDef::ConditionalSelfModifier {
        triggered_abilities: specimen_granted,
        ..
    } = threshold_static(&specimen, 9)
    else {
        panic!("Specimen Freighter's 9+ striation");
    };
    let mill = specimen_granted
        .iter()
        .find(|ability| {
            ability
                .effect
                .iter()
                .any(|effect| matches!(effect, SpellEffectKind::Mill { .. }))
        })
        .expect("Specimen Freighter's attack mills");
    assert_eq!(
        mill.trigger,
        TriggerCondition::WheneverSelfAttacks {
            minimum_other_attackers: 0,
            first_time_each_turn: false,
        }
    );
    assert_eq!(
        mill.effect,
        [SpellEffectKind::Mill {
            count: Amount::Fixed(4),
            who: PlayerRecipient::DefendingPlayer,
        }]
    );
}

#[test]
fn issue_423_planets_grant_their_twelve_plus_activated_abilities() {
    for (id, name, basic) in [
        ("kavaron,_memorial_world", "Kavaron, Memorial World", "r"),
        (
            "susur_secundi,_void_altar",
            "Susur Secundi, Void Altar",
            "b",
        ),
    ] {
        let face = registered_face(id);
        assert_eq!(face.name, name);
        assert_eq!(
            face.mana_cost,
            ManaCost::parse("").expect("land cost"),
            "{id}"
        );
        assert_eq!(face.types, ["Land", "Planet"], "{id}");
        assert_eq!((face.power, face.toughness), (None, None), "{id}");
        assert_eq!(
            face.activated_abilities.len(),
            2,
            "{id} prints Station plus a mana ability"
        );
        assert_eq!(
            face.activated_abilities[1].ability_id.as_str(),
            "activated_02",
            "{id}"
        );
        assert_eq!(
            face.activated_abilities[1].costs,
            [AbilityCost::Tap],
            "{id}"
        );
        assert!(
            matches!(
                &face.activated_abilities[1].effect[0],
                SpellEffectKind::ProduceMana { .. }
            ),
            "{id} produces {basic} mana"
        );

        let StaticAbilityDef::ConditionalSelfModifier {
            condition,
            activated_abilities,
            ..
        } = threshold_static(&face, 12)
        else {
            panic!("{id} must gate its activation at 12+");
        };
        assert_eq!(
            condition,
            GameCondition::Quantity {
                count: CountExpression::SourceCounterCount {
                    counter: CounterKind::Charge
                },
                min: Some(12),
                max: None
            }
        );
        let [inner] = activated_abilities.as_slice() else {
            panic!("{id} grants exactly one threshold activation");
        };
        assert_eq!(inner.timing, ActivationTiming::SorcerySpeed, "{id}");
    }

    let kavaron = registered_face("kavaron,_memorial_world");
    let StaticAbilityDef::ConditionalSelfModifier {
        activated_abilities,
        ..
    } = threshold_static(&kavaron, 12)
    else {
        unreachable!()
    };
    assert_eq!(
        activated_abilities[0].costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}{R}").expect("printed cost")),
            AbilityCost::Tap,
            AbilityCost::SacrificePermanent {
                count: 1,
                filter: ObjectFilter {
                    kind: TargetKind::AnyPermanent,
                    controller: TargetController::You,
                    permanent_types: vec![tricerules_cards::primitives::PermanentTypeFilter::Land],
                    ..ObjectFilter::default()
                },
            },
        ]
    );
    assert_eq!(activated_abilities[0].effect.len(), 3);

    let susur = registered_face("susur_secundi,_void_altar");
    let StaticAbilityDef::ConditionalSelfModifier {
        activated_abilities,
        ..
    } = threshold_static(&susur, 12)
    else {
        unreachable!()
    };
    assert_eq!(
        activated_abilities[0].costs,
        [
            AbilityCost::Mana(ManaCost::parse("{1}{B}").expect("printed cost")),
            AbilityCost::Tap,
            AbilityCost::PayLife { amount: 2 },
            AbilityCost::SacrificePermanent {
                count: 1,
                filter: ObjectFilter {
                    kind: TargetKind::Creature,
                    controller: TargetController::You,
                    ..ObjectFilter::default()
                },
            },
        ]
    );
    assert_eq!(
        activated_abilities[0].effect,
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Count(CountExpression::CardResultCharacteristicSum {
                filter: CardResultFilter {
                    source: CardResultSource::Payment,
                    action: CardResultAction::Sacrifice,
                    players: RelativePlayerSet::Controller,
                    card_type: Some(CardTypeFilter::Creature),
                },
                characteristic: ObjectCharacteristic::Power,
            }),
        }]
    );
}

#[test]
fn issue_423_excluded_cohort_identities_have_no_registry_entry() {
    for id in [
        "adagia,_windswept_bastion",
        "entropic_battlecruiser",
        // Infinite Guideline Station shipped with #433's color-count filter.
        "susurian_dirgecraft",
        // The Seriema shipped with #434's tapped legendary creature scope.
    ] {
        assert!(
            tricerules_cards::registry::global().get(id).is_none(),
            "{id} must stay unsupported until its missing capability ships"
        );
    }
}
