#[path = "suites/layout.rs"]
mod test_layout;

use tricerules_cards::primitives::{
    AbilityCost, CardTypeFilter, CombatRestrictionScope, EffectSubject, EventZone, GameCondition,
    ObjectCastCostKind, PlayerRecipient, ReturnController, SpellEffectKind, StackSpellFilter,
    StaticAbilityDef, TargetController, TargetKind, TargetingSourceFilter, TriggeredCardReference,
};
use tricerules_cards::{
    Amount, CastCostOptionDef, CastTriggerPlayer, CounterKind, Keyword, PermanentTypeFilter,
    SearchDestination, TriggerCondition,
};

struct ExpectedCard {
    id: &'static str,
    name: &'static str,
    mana_cost: &'static str,
    supertypes: &'static [&'static str],
    types: &'static [&'static str],
    stats: (Option<i32>, Option<i32>),
    keywords: &'static [Keyword],
}

const COHORT: &[ExpectedCard] = &[
    ExpectedCard {
        id: "enduring_curiosity",
        name: "Enduring Curiosity",
        mana_cost: "{2}{U}{U}",
        supertypes: &[],
        types: &["Enchantment", "Creature", "Cat", "Glimmer"],
        stats: (Some(4), Some(3)),
        keywords: &[Keyword::Flash],
    },
    ExpectedCard {
        id: "wan_shi_tong,_librarian",
        name: "Wan Shi Tong, Librarian",
        mana_cost: "{X}{U}{U}",
        supertypes: &["Legendary"],
        types: &["Creature", "Bird", "Spirit"],
        stats: (Some(1), Some(1)),
        keywords: &[Keyword::Flash, Keyword::Flying, Keyword::Vigilance],
    },
    ExpectedCard {
        id: "dream_beavers",
        name: "Dream Beavers",
        mana_cost: "{B}",
        supertypes: &[],
        types: &["Creature", "Beaver", "Nightmare"],
        stats: (Some(1), Some(1)),
        keywords: &[Keyword::Flying],
    },
    ExpectedCard {
        id: "gloomlake_verge",
        name: "Gloomlake Verge",
        mana_cost: "",
        supertypes: &[],
        types: &["Land"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "hidden_lair",
        name: "Hidden Lair",
        mana_cost: "",
        supertypes: &[],
        types: &["Land"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "requiting_hex",
        name: "Requiting Hex",
        mana_cost: "{B}",
        supertypes: &[],
        types: &["Instant"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "shoot_the_sheriff",
        name: "Shoot the Sheriff",
        mana_cost: "{1}{B}",
        supertypes: &[],
        types: &["Instant"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "spell_pierce",
        name: "Spell Pierce",
        mana_cost: "{U}",
        supertypes: &[],
        types: &["Instant"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "we_say_thee_nay!",
        name: "We Say Thee Nay!",
        mana_cost: "{1}{U}",
        supertypes: &[],
        types: &["Instant", "Arcane"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "ba_sing_se",
        name: "Ba Sing Se",
        mana_cost: "",
        supertypes: &[],
        types: &["Land"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "escape_tunnel",
        name: "Escape Tunnel",
        mana_cost: "",
        supertypes: &[],
        types: &["Land"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "glimpse_the_core",
        name: "Glimpse the Core",
        mana_cost: "{1}{G}",
        supertypes: &[],
        types: &["Sorcery"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "demolition_field",
        name: "Demolition Field",
        mana_cost: "",
        supertypes: &[],
        types: &["Land"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "promising_vein",
        name: "Promising Vein",
        mana_cost: "",
        supertypes: &[],
        types: &["Land", "Cave"],
        stats: (None, None),
        keywords: &[],
    },
    ExpectedCard {
        id: "sazhs_chocobo",
        name: "Sazh's Chocobo",
        mana_cost: "{G}",
        supertypes: &[],
        types: &["Creature", "Bird"],
        stats: (Some(0), Some(1)),
        keywords: &[],
    },
    ExpectedCard {
        id: "surrak,_elusive_hunter",
        name: "Surrak, Elusive Hunter",
        mana_cost: "{2}{G}",
        supertypes: &["Legendary"],
        types: &["Creature", "Human", "Warrior"],
        stats: (Some(4), Some(3)),
        keywords: &[Keyword::Trample],
    },
    ExpectedCard {
        id: "spyglass_siren",
        name: "Spyglass Siren",
        mana_cost: "{U}",
        supertypes: &[],
        types: &["Creature", "Siren", "Pirate"],
        stats: (Some(1), Some(1)),
        keywords: &[Keyword::Flying],
    },
];

#[test]
fn current_standard_mainboard_cohort_has_exact_oracle_characteristics() {
    let registry = tricerules_cards::registry::global();
    for expected in COHORT {
        let definition = registry
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing current Standard mainboard card {}", expected.id));
        assert_eq!(definition.name, expected.name, "{}", expected.id);
        assert_eq!(registry.id_for_name(expected.name), Some(expected.id));
        let face = definition.primary_face();
        let expected_face_id = match expected.id {
            "wan_shi_tong,_librarian" => "wan_shi_tong_librarian",
            "surrak,_elusive_hunter" => "surrak_elusive_hunter",
            id => id.trim_end_matches('!'),
        };
        assert_eq!(
            face.face_id.as_str(),
            expected_face_id,
            "{} face id",
            expected.id
        );
        assert_eq!(
            face.mana_cost.to_string(),
            expected.mana_cost,
            "{}",
            expected.id
        );
        assert_eq!(
            face.supertypes.as_slice(),
            expected.supertypes,
            "{}",
            expected.id
        );
        assert_eq!(
            face.types.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.types,
            "{}",
            expected.id
        );
        assert_eq!(
            (face.power, face.toughness),
            expected.stats,
            "{}",
            expected.id
        );
        assert_eq!(
            face.keywords.as_slice(),
            expected.keywords,
            "{}",
            expected.id
        );
    }
}

#[test]
fn enduring_curiosity_uses_generic_damage_and_type_setting_primitives() {
    let face = tricerules_cards::registry::global()
        .get("enduring_curiosity")
        .unwrap()
        .primary_face();
    assert_eq!(face.triggered_abilities.len(), 2);
    assert_eq!(
        face.triggered_abilities[0].ability_id.as_str(),
        "triggered_01"
    );
    assert_eq!(
        face.triggered_abilities[0].trigger,
        TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
            source_controller: CastTriggerPlayer::Controller,
            damaged_player: CastTriggerPlayer::AnyPlayer,
            cardinality: tricerules_cards::CombatDamageTriggerCardinality::EachCreature,
        }
    );
    assert!(matches!(
        face.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
        }]
    ));
    assert_eq!(
        face.triggered_abilities[1].ability_id.as_str(),
        "triggered_02"
    );
    assert_eq!(
        face.triggered_abilities[1].trigger,
        TriggerCondition::WhenSelfDies
    );
    assert!(matches!(
        face.triggered_abilities[1].effect.as_slice(),
        [SpellEffectKind::ReturnTriggeredCard {
            reference: TriggeredCardReference::AbilitySource,
            from,
            destination: tricerules_cards::primitives::TriggeredCardDestination::Battlefield,
            tapped: false,
            controller: ReturnController::Owner,
            entry_counters,
            set_types: Some(replacement),
        }] if from == &[EventZone::Graveyard]
            && entry_counters.is_empty()
            && replacement.card_types == [PermanentTypeFilter::Enchantment]
            && replacement.creature_types.is_empty()
    ));
}

#[test]
fn surrak_uses_stack_counter_prohibition_and_parallel_target_watchers() {
    let face = tricerules_cards::registry::global()
        .get("surrak,_elusive_hunter")
        .unwrap()
        .primary_face();
    assert!(matches!(
        face.static_abilities.as_slice(),
        [ability] if ability.ability_id.as_str() == "static_01"
            && matches!(ability.definition, StaticAbilityDef::SpellCannotBeCountered)
    ));
    assert!(matches!(
        &face.triggered_abilities[0].trigger,
        TriggerCondition::WheneverPermanentBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
            target_controller: CastTriggerPlayer::Controller,
            permanent_type: Some(PermanentTypeFilter::Creature),
            exclude_self: false,
        }
    ));
    assert!(matches!(
        &face.triggered_abilities[1].trigger,
        TriggerCondition::WheneverSpellBecomesTarget {
            source: TargetingSourceFilter::SpellOrAbility,
            source_controller: CastTriggerPlayer::Opponent,
            target_controller: CastTriggerPlayer::Controller,
            spell_filter: StackSpellFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..
            },
        }
    ));
    assert!(face.triggered_abilities.iter().all(|ability| matches!(
        ability.effect.as_slice(),
        [SpellEffectKind::Draw {
            count: Amount::Fixed(1),
            ..
        }]
    )));
}

#[test]
fn wan_shi_tong_uses_etb_x_and_opponent_own_library_search_triggers() {
    let face = tricerules_cards::registry::global()
        .get("wan_shi_tong,_librarian")
        .unwrap()
        .primary_face();
    assert!(matches!(
        face.triggered_abilities[0].effect.as_slice(),
        [
            SpellEffectKind::PutCounters {
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::X,
                subject: EffectSubject::Source,
            },
            SpellEffectKind::Draw {
                count: Amount::DivideRoundedDown { amount, divisor: 2 },
                ..
            }
        ] if amount.as_ref() == &Amount::X
    ));
    assert_eq!(
        face.triggered_abilities[0].trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        face.triggered_abilities[1].trigger,
        TriggerCondition::WheneverPlayerSearchesOwnLibrary {
            player: tricerules_cards::CastTriggerPlayer::Opponent
        }
    ));
}

#[test]
fn dimir_cohort_uses_authoritative_cost_target_and_trigger_shapes() {
    let registry = tricerules_cards::registry::global();

    let dream = registry.get("dream_beavers").unwrap().primary_face();
    assert_eq!(
        dream.triggered_abilities[0].trigger,
        TriggerCondition::WhenSelfEntersBattlefield
    );
    assert!(matches!(
        dream.triggered_abilities[0].effect.as_slice(),
        [
            SpellEffectKind::EachOpponentLosesLifeYouGainEqual { amount: 1 },
            SpellEffectKind::Scry {
                count: Amount::Fixed(1)
            }
        ]
    ));

    let verge = registry.get("gloomlake_verge").unwrap().primary_face();
    assert!(matches!(
        verge.activated_abilities[1].conditions.as_slice(),
        [GameCondition::Quantity {
            count: tricerules_cards::primitives::CountExpression::Cohort {
                cohort: tricerules_cards::primitives::Cohort::Battlefield(_),
                aggregate: tricerules_cards::primitives::CohortAggregate::Count
            },
            min: Some(1),
            ..
        }]
    ));

    let lair = registry.get("hidden_lair").unwrap().primary_face();
    let [GameCondition::AnyOf(branches)] = lair.activated_abilities[1].conditions.as_slice() else {
        panic!("Hidden Lair colored mana must use one condition disjunction");
    };
    assert!(matches!(
        branches.as_slice(),
        [
            GameCondition::Quantity { count: tricerules_cards::primitives::CountExpression::PermanentsEnteredThisTurn { controllers: tricerules_cards::RelativePlayerSet::All, filter }, min: Some(1), max: None },
            GameCondition::Quantity { count: tricerules_cards::primitives::CountExpression::Cohort { cohort: tricerules_cards::primitives::Cohort::Battlefield(basic_filter), aggregate: tricerules_cards::primitives::CohortAggregate::Count }, min: Some(1), max: None, .. },
        ] if filter.source_only
            && basic_filter.controllers == tricerules_cards::RelativePlayerSet::Controller
            && basic_filter.matching.permanent_types == [tricerules_cards::primitives::PermanentTypeFilter::Land] && basic_filter.matching.required_supertypes == ["Basic"]
    ));

    let hex = registry.get("requiting_hex").unwrap().primary_face();
    assert!(matches!(
        hex.cast_cost_groups[0].options.as_slice(),
        [CastCostOptionDef::Blight { count: 1, .. }]
    ));
    assert!(matches!(
        hex.spell_effect.as_slice(),
        [
            SpellEffectKind::Destroy {
                subject: EffectSubject::Chosen(target)
            },
            SpellEffectKind::ConditionalCastCost { effect, .. }
        ] if target.max_mana_value == Some(2)
            && matches!(effect.as_ref(), SpellEffectKind::GainLife { amount: Amount::Fixed(2) , ..})
    ));

    let sheriff = registry.get("shoot_the_sheriff").unwrap().primary_face();
    assert!(matches!(
        sheriff.spell_effect.as_slice(),
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(target)
        }] if target.excluded_subtypes
            == ["Assassin", "Mercenary", "Pirate", "Rogue", "Warlock"]
    ));

    let pierce = registry.get("spell_pierce").unwrap().primary_face();
    assert!(matches!(
        pierce.spell_effect.as_slice(),
        [SpellEffectKind::CounterTargetSpell {
            spell_filter: StackSpellFilter {
                card_type: Some(CardTypeFilter::Noncreature),
                ..
            },
            unless_controller_pays: Some(Amount::Fixed(2)),
            ..
        }]
    ));

    let nay = registry.get("we_say_thee_nay!").unwrap().primary_face();
    assert!(matches!(
        nay.cast_cost_groups[0].options.as_slice(),
        [CastCostOptionDef::TapPermanents {
            kind: ObjectCastCostKind::Teamwork,
            ..
        }]
    ));
    assert!(matches!(
        nay.spell_effect.as_slice(),
        [SpellEffectKind::CounterTargetSpell {
            unless_controller_pays_by_cast_cost: Some(amount),
            ..
        }] if amount.if_selected == 4 && amount.otherwise == 2
    ));
}

#[test]
fn landfall_cohort_uses_authoritative_entry_search_and_combat_shapes() {
    let registry = tricerules_cards::registry::global();

    let ba_sing_se = registry.get("ba_sing_se").unwrap().primary_face();
    assert!(matches!(
        &ba_sing_se.static_abilities[0].definition,
        StaticAbilityDef::EntersTapped {
            condition: Some(GameCondition::Quantity {
                count: tricerules_cards::primitives::CountExpression::Cohort {
                    cohort: tricerules_cards::primitives::Cohort::Battlefield(_),
                    aggregate: tricerules_cards::primitives::CohortAggregate::Count
                },
                max: Some(0),
                ..
            }),
            ..
        }
    ));
    assert!(matches!(
        ba_sing_se.activated_abilities[1].effect.as_slice(),
        [SpellEffectKind::Earthbend {
            count: Amount::Fixed(2)
        }]
    ));

    let tunnel = registry.get("escape_tunnel").unwrap().primary_face();
    assert!(matches!(
        tunnel.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::SearchLibrary {
            destination: SearchDestination::Battlefield { tapped: true },
            ..
        }]
    ));
    assert!(matches!(
        tunnel.activated_abilities[1].effect.as_slice(),
        [SpellEffectKind::ApplyCombatRestriction {
            scope: CombatRestrictionScope::Chosen(target),
            restriction,
        }] if target.kind == TargetKind::Creature
            && restriction.cant_be_blocked
    ));

    let glimpse = registry.get("glimpse_the_core").unwrap().primary_face();
    let modal = glimpse.modal_spell.as_ref().expect("Glimpse modes");
    assert_eq!(modal.modes.len(), 2);
    assert!(matches!(
        modal.modes[0].effects.as_slice(),
        [SpellEffectKind::SearchLibrary {
            destination: SearchDestination::Battlefield { tapped: true },
            ..
        }]
    ));
    assert!(matches!(
        modal.modes[1].effects.as_slice(),
        [SpellEffectKind::MoveGraveyardCards { .. }]
    ));

    let vein = registry.get("promising_vein").unwrap().primary_face();
    assert!(matches!(
        vein.activated_abilities[1].effect.as_slice(),
        [SpellEffectKind::SearchLibrary {
            destination: SearchDestination::Battlefield { tapped: true },
            ..
        }]
    ));

    let field = registry.get("demolition_field").unwrap().primary_face();
    let ability = &field.activated_abilities[1];
    assert!(matches!(
        ability.costs.as_slice(),
        [AbilityCost::Mana(cost), AbilityCost::Tap, AbilityCost::SacrificeSelf]
            if cost.to_string() == "{2}"
    ));
    let [SpellEffectKind::Destroy {
        subject: EffectSubject::Chosen(target),
    }, first, second] = ability.effect.as_slice()
    else {
        panic!("Demolition Field has ordered destroy and search effects")
    };
    assert_eq!(target.controller, TargetController::Opponent);
    assert_eq!(target.permanent_types, [PermanentTypeFilter::Land]);
    assert_eq!(target.excluded_supertypes, ["Basic"]);
    assert!(matches!(
        first,
        SpellEffectKind::SearchLibrary {
            who: PlayerRecipient::ControllerOfTargetGroup { group_index: 0 },
            optional: true,
            destination: SearchDestination::Battlefield { tapped: false },
            ..
        }
    ));
    assert!(matches!(
        second,
        SpellEffectKind::SearchLibrary {
            who: PlayerRecipient::Controller,
            optional: true,
            destination: SearchDestination::Battlefield { tapped: false },
            ..
        }
    ));

    let chocobo = registry.get("sazhs_chocobo").unwrap().primary_face();
    assert!(matches!(
        &chocobo.triggered_abilities[0].trigger,
        TriggerCondition::WheneverPermanentEntersBattlefield { filter, .. }
            if filter.permanent_type == Some(tricerules_cards::PermanentTypeFilter::Land)
    ));
    assert!(matches!(
        chocobo.triggered_abilities[0].effect.as_slice(),
        [SpellEffectKind::PutCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(1),
            subject: EffectSubject::Source,
        }]
    ));
}
