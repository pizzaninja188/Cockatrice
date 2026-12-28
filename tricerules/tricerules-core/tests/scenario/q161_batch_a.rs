//! Actual-card scenarios for the queue-v161 cohorts.
//!
//! * `q161-01-dies-another-counter`: Algae Gharial, Scavenger Drake, Rockslide Elemental;
//! * `q161-02-creature-spell-mana`: Ancient Ziggurat, Beastcaller Savant, Humble Naturalist;
//! * `q161-03-cast-creature-sacrifice`: Skittering Horror, Skittering Monstrosity,
//!   Skittering Skirge.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    CastCostGroupSelection, CastMethod, CastSource, CastSpell, ManaSpendSelection,
    ResolutionChoiceDecision, SubmitResolutionChoice,
};

fn target(object_id: u32) -> Vec<TargetRef> {
    target_object(object_id)
}

fn game(seed: u64, ours: &[&str], theirs: &[&str]) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("island", ours), deck_with("forest", theirs)]),
    )
}

fn cast_from_hand(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) {
    inject_card_into_hand(engine, player as usize, card_id);
    give_mana(engine, player, mana);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
}

fn play_land_from_hand(engine: &mut GameEngine, player: i32, card_id: &str) -> u32 {
    let oid = inject_card_into_hand(engine, player as usize, card_id);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    engine
        .apply_scenario_command(player, &play_land(slot))
        .unwrap_or_else(|error| panic!("play {card_id}: {error:?}"));
    assert_eq!(
        engine.state.objects[&oid].zone,
        tricerules_core::Zone::Battlefield
    );
    oid
}

fn activate_mana_option(engine: &mut GameEngine, source: u32, option: u32) -> u32 {
    let mut command = activate_ability_for(engine, source, 0, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.mana_option_index = option;
    engine
        .apply_scenario_command(0, &command)
        .expect("activate the any-color mana ability");
    engine.state.players[0]
        .mana_pool
        .restricted_contributions()
        .last()
        .expect("restricted contribution")
        .restriction_group_id
}

fn cast_with_restricted(
    engine: &mut GameEngine,
    player: i32,
    card_id: &str,
    targets: Vec<TargetRef>,
    payments: Vec<ManaSpendSelection>,
) -> RuledCommand {
    inject_card_into_hand(engine, player as usize, card_id);
    let slot = hand_index_for_card(engine, player as usize, card_id);
    let mut command = cast_spell(slot, targets);
    let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
        unreachable!()
    };
    cast.restricted_mana.extend(payments);
    command
}

// ── Hardest canaries ───────────────────────────────────────────────────────

#[test]
fn q161_canary_hardest_algae_gharial_shroud_and_any_creature_death() {
    let mut engine = game(161_010_002, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "algae_gharial",
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let source = battlefield_object_for_card(&engine, 0, "algae_gharial");
    assert_eq!(
        (
            engine.effective_power(source),
            engine.effective_toughness(source)
        ),
        (Some(1), Some(1))
    );
    assert!(
        engine.effective_has_keyword(source, tricerules_cards::Keyword::Shroud),
        "Algae Gharial has shroud"
    );

    inject_card_into_hand(&mut engine, 0, "murder");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
    );
    let hand_before = engine.state.players[0].hand.clone();
    let slot = hand_index_for_card(&engine, 0, "murder");
    let error = engine
        .apply_scenario_command(0, &cast_spell(slot, target(source)))
        .expect_err("shroud prevents targeting Algae Gharial");
    assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
    assert_eq!(
        engine.state.players[0].hand, hand_before,
        "the rejected Murder stays in hand"
    );
    assert_eq!(
        engine.state.objects[&source].zone,
        tricerules_core::Zone::Battlefield
    );

    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let murder_slot = hand_index_for_card(&engine, 0, "murder");
    engine
        .apply_scenario_command(0, &cast_spell(murder_slot, target(victim)))
        .expect("Murder can target the opponent's Grizzly Bears");
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.pending_resolution.is_some());
    answer_optional_triggered_ability_choice(&mut engine, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(
        engine.state.objects[&source].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
        1,
        "an opponent's creature dying triggers the printed any-player death watcher"
    );
    assert_eq!(
        (
            engine.effective_power(source),
            engine.effective_toughness(source)
        ),
        (Some(2), Some(2))
    );
}

#[test]
fn q161_canary_hardest_beastcaller_savant_haste_and_restricted_creature_mana() {
    let mut engine = game(161_020_002, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "beastcaller_savant",
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let source = battlefield_object_for_card(&engine, 0, "beastcaller_savant");
    assert_eq!(
        (
            engine.effective_power(source),
            engine.effective_toughness(source)
        ),
        (Some(1), Some(1))
    );
    assert!(
        engine.effective_has_keyword(source, tricerules_cards::Keyword::Haste),
        "Beastcaller Savant has haste"
    );
    assert!(engine.state.objects[&source].summoning_sick);

    let group = activate_mana_option(&mut engine, source, 3);
    assert!(
        engine.state.objects[&source].tapped,
        "haste lets the summoning-sick Savant pay its tap cost immediately"
    );
    assert!(engine.state.stack.is_empty());

    let bad_spell = cast_with_restricted(
        &mut engine,
        0,
        "lightning_bolt",
        target_player(1),
        vec![ManaSpendSelection {
            restriction_group_id: group,
            r: 1,
            ..Default::default()
        }],
    );
    let hand_before = engine.state.players[0].hand.clone();
    let error = engine
        .apply_scenario_command(0, &bad_spell)
        .expect_err("Savant mana cannot cast an instant");
    assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
    assert_eq!(engine.state.players[0].hand, hand_before);
    assert_eq!(
        engine.state.players[0]
            .mana_pool
            .restricted_contributions()
            .len(),
        1
    );

    let hound = inject_permanent_on_battlefield(&mut engine, 0, "fiery_hellhound");
    let mut activation = activate_ability_for(&engine, hound, 0, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = activation.cmd.as_mut() else {
        unreachable!()
    };
    ability.restricted_mana.push(ManaSpendSelection {
        restriction_group_id: group,
        r: 1,
        ..Default::default()
    });
    let error = engine
        .apply_scenario_command(0, &activation)
        .expect_err("Savant mana cannot pay an activated ability");
    assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
    assert_eq!(
        engine.state.players[0]
            .mana_pool
            .restricted_contributions()
            .len(),
        1
    );
    assert_eq!(engine.state.players[1].life, 20);
    assert_eq!(
        (
            engine.effective_power(hound),
            engine.effective_toughness(hound)
        ),
        (Some(2), Some(2))
    );

    let goblin = cast_with_restricted(
        &mut engine,
        0,
        "crazed_goblin",
        vec![],
        vec![ManaSpendSelection {
            restriction_group_id: group,
            r: 1,
            ..Default::default()
        }],
    );
    engine
        .apply_scenario_command(0, &goblin)
        .expect("Savant mana casts a creature spell");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&battlefield_object_for_card(&engine, 0, "crazed_goblin")].zone,
        tricerules_core::Zone::Battlefield
    );
    assert!(engine.state.players[0]
        .mana_pool
        .restricted_contributions()
        .is_empty());
}

/// The Emperor of Palamecia is the noncreature opposite of Beastcaller Savant, and its restricted
/// mana still counts toward the four mana its other ability asks for (CR 106.6).
#[test]
fn emperor_of_palamecia_mana_casts_only_noncreature_spells_and_counts_as_spent() {
    let payment = |group, blue: bool| ManaSpendSelection {
        restriction_group_id: group,
        u: blue.into(),
        r: (!blue).into(),
        ..Default::default()
    };
    for (option, creature, spell, ordinary) in [
        (
            0,
            "flying_men",
            "tidings",
            ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
        ),
        (
            1,
            "crazed_goblin",
            "stoke_the_flames",
            ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
        ),
    ] {
        let mut engine = game(390_001 + u64::from(option), &[], &[]);
        let emperor = inject_permanent_on_battlefield(
            &mut engine,
            0,
            "the_emperor_of_palamecia_the_lord_master_of_hell",
        );
        let group = activate_mana_option(&mut engine, emperor, option);
        let payment = payment(group, option == 0);

        let illegal = cast_with_restricted(&mut engine, 0, creature, vec![], vec![payment]);
        let hand_before = engine.state.players[0].hand.clone();
        engine
            .apply_scenario_command(0, &illegal)
            .expect_err("the Emperor's mana cannot cast a creature spell");
        assert_eq!(engine.state.players[0].hand, hand_before);
        let held = engine.state.players[0].mana_pool.restricted_contributions();
        assert_eq!(held.len(), 1);

        let targets = if option == 0 {
            vec![]
        } else {
            target_player(1)
        };
        give_mana(&mut engine, 0, ordinary);
        let legal = cast_with_restricted(&mut engine, 0, spell, targets, vec![payment]);
        engine
            .apply_scenario_command(0, &legal)
            .unwrap_or_else(|error| panic!("cast {spell}: {error:?}"));
        let held = engine.state.players[0].mana_pool.restricted_contributions();
        assert!(held.is_empty());
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&emperor].counter_count(CounterKind::PlusOnePlusOne),
            1
        );
    }
}

#[test]
fn q161_canary_hardest_skittering_skirge_sacrifices_even_when_spell_is_countered() {
    let mut engine = game(161_030_002, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "skittering_skirge",
        ManaGift {
            b: 2,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let source = battlefield_object_for_card(&engine, 0, "skittering_skirge");
    assert_eq!(
        (
            engine.effective_power(source),
            engine.effective_toughness(source)
        ),
        (Some(3), Some(2))
    );
    assert!(
        engine.effective_has_keyword(source, tricerules_cards::Keyword::Flying),
        "Skittering Skirge has flying"
    );

    let bear = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Grizzly Bears");
    assert_eq!(engine.state.stack.len(), 2);
    engine
        .apply_scenario_command(0, &pass())
        .expect("give the opponent priority");
    inject_card_into_hand(&mut engine, 1, "counterspell");
    give_mana(
        &mut engine,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let counter_slot = hand_index_for_card(&engine, 1, "counterspell");
    engine
        .apply_scenario_command(1, &cast_spell(counter_slot, target(bear)))
        .expect("counter the creature spell");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bear].zone,
        tricerules_core::Zone::Graveyard,
        "the creature spell was countered"
    );
    assert_eq!(
        engine.state.objects[&source].zone,
        tricerules_core::Zone::Graveyard,
        "the cast trigger still resolves and sacrifices Skittering Skirge"
    );
    assert!(engine.state.stack.is_empty());
}

// ── Simplicity canaries ────────────────────────────────────────────────────

#[test]
fn q161_canary_simplest_scavenger_drake_adds_counter_for_another_creature() {
    let mut engine = game(161_010_001, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "scavenger_drake",
        ManaGift {
            b: 1,
            c: 3,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let source = battlefield_object_for_card(&engine, 0, "scavenger_drake");
    assert_eq!(
        (
            engine.effective_power(source),
            engine.effective_toughness(source)
        ),
        (Some(1), Some(1)),
        "Scavenger Drake is a 1/1"
    );
    assert!(
        engine.effective_has_keyword(source, tricerules_cards::Keyword::Flying),
        "Scavenger Drake has flying"
    );

    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    cast_from_hand(
        &mut engine,
        0,
        "murder",
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
        target(victim),
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&victim].zone,
        tricerules_core::Zone::Graveyard
    );
    assert!(
        engine.state.pending_resolution.is_some(),
        "the optional dies trigger awaits its controller's choice"
    );
    answer_optional_triggered_ability_choice(&mut engine, ResolutionChoiceDecision::SelectBranch);
    assert_eq!(
        engine.state.objects[&source].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
        1,
        "accepting the optional trigger adds one +1/+1 counter"
    );
    assert_eq!(
        (
            engine.effective_power(source),
            engine.effective_toughness(source)
        ),
        (Some(2), Some(2)),
        "the counter modifies Scavenger Drake's printed body"
    );
    assert!(engine.state.stack.is_empty());
}

#[test]
fn q161_canary_simplest_ancient_ziggurat_casts_only_a_creature_spell() {
    let mut engine = game(161_020_001, &[], &[]);
    let ziggurat = play_land_from_hand(&mut engine, 0, "ancient_ziggurat");
    let group = activate_mana_option(&mut engine, ziggurat, 4);
    assert!(engine.state.objects[&ziggurat].tapped);
    assert!(
        engine.state.stack.is_empty(),
        "Ancient Ziggurat's {{T}} ability is a mana ability"
    );
    let restricted = engine.state.players[0].mana_pool.restricted_contributions();
    assert_eq!(restricted.len(), 1);
    assert_eq!(restricted[0].restriction_group_id, group);
    assert_eq!(restricted[0].amount.g, 1);

    let beater = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let bad = cast_with_restricted(
        &mut engine,
        0,
        "giant_growth",
        target(beater),
        vec![ManaSpendSelection {
            restriction_group_id: group,
            g: 1,
            ..Default::default()
        }],
    );
    let hand_before = engine.state.players[0].hand.clone();
    let error = engine
        .apply_scenario_command(0, &bad)
        .expect_err("restricted mana cannot cast an instant");
    assert!(
        matches!(error, tricerules_core::EngineError::Illegal(_)),
        "noncreature spell rejection should be an illegality: {error:?}"
    );
    assert_eq!(
        engine.state.players[0].hand, hand_before,
        "the rejected noncreature cast leaves the card in hand"
    );
    assert_eq!(
        engine.state.objects[&beater].zone,
        tricerules_core::Zone::Battlefield,
        "the rejected spell's target remains on the battlefield"
    );
    assert_eq!(
        engine.state.players[0]
            .mana_pool
            .restricted_contributions()
            .len(),
        1,
        "the rejected cast does not spend the restricted mana"
    );
    assert!(
        engine.state.stack.is_empty(),
        "no spell was placed on the stack"
    );

    let bear = cast_with_restricted(
        &mut engine,
        0,
        "grizzly_bears",
        vec![],
        vec![ManaSpendSelection {
            restriction_group_id: group,
            g: 1,
            ..Default::default()
        }],
    );
    // Grizzly Bears costs {1}{G}; pay the generic with ordinary mana so the restricted green
    // pays the colored pip.
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &bear)
        .expect("restricted mana pays the colored pip of a creature spell");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&battlefield_object_for_card(&engine, 0, "grizzly_bears")].zone,
        tricerules_core::Zone::Battlefield
    );
    assert!(
        engine.state.players[0]
            .mana_pool
            .restricted_contributions()
            .is_empty(),
        "the restricted group is consumed"
    );
}

#[test]
fn q161_canary_simplest_skittering_horror_sacrifices_for_a_creature_spell() {
    let mut engine = game(161_030_001, &[], &[]);
    cast_from_hand(
        &mut engine,
        0,
        "skittering_horror",
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut engine);
    let source = battlefield_object_for_card(&engine, 0, "skittering_horror");
    assert_eq!(
        engine.state.objects[&source].zone,
        tricerules_core::Zone::Battlefield,
        "casting Skittering Horror itself does not trigger its battlefield ability"
    );
    assert_eq!(
        (
            engine.effective_power(source),
            engine.effective_toughness(source)
        ),
        (Some(4), Some(3))
    );

    let bear = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "grizzly_bears");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Grizzly Bears");
    assert_eq!(
        engine.state.stack.len(),
        2,
        "the cast trigger and the creature spell are both on the stack"
    );
    pass_both_players(&mut engine);
    assert_eq!(
        engine.state.objects[&source].zone,
        tricerules_core::Zone::Graveyard,
        "the trigger resolves first and sacrifices Skittering Horror"
    );
    assert_eq!(
        engine.state.objects[&bear].zone,
        tricerules_core::Zone::Stack,
        "Grizzly Bears is still a spell after the sacrifice trigger resolves"
    );
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&bear].zone,
        tricerules_core::Zone::Battlefield,
        "the creature spell resolves after the sacrifice trigger"
    );
    assert!(engine.state.stack.is_empty());
}

// ── Shared family scenarios ────────────────────────────────────────────────

struct DiesCase {
    id: &'static str,
    mana: ManaGift,
    keyword: Keyword,
}

fn dies_cases() -> [DiesCase; 3] {
    [
        DiesCase {
            id: "algae_gharial",
            mana: ManaGift {
                g: 1,
                c: 3,
                ..Default::default()
            },
            keyword: Keyword::Shroud,
        },
        DiesCase {
            id: "scavenger_drake",
            mana: ManaGift {
                b: 1,
                c: 3,
                ..Default::default()
            },
            keyword: Keyword::Flying,
        },
        DiesCase {
            id: "rockslide_elemental",
            mana: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            keyword: Keyword::FirstStrike,
        },
    ]
}

fn cast_dies_source(engine: &mut GameEngine, case: &DiesCase) -> u32 {
    cast_from_hand(engine, 0, case.id, case.mana, vec![]);
    resolve_entire_stack_two_player(engine);
    battlefield_object_for_card(engine, 0, case.id)
}

fn murder_from_p0(engine: &mut GameEngine, victim: u32) {
    cast_from_hand(
        engine,
        0,
        "murder",
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
        target(victim),
    );
    resolve_entire_stack_two_player(engine);
}

#[test]
fn q161_dies_another_counter_cards_cast_and_match_printed_keywords() {
    for (index, case) in dies_cases().into_iter().enumerate() {
        let mut engine = game(161_011_000 + index as u64, &[], &[]);
        let source = cast_dies_source(&mut engine, &case);
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(1), Some(1)),
            "{}: printed 1/1 body",
            case.id
        );
        for keyword in [Keyword::Shroud, Keyword::Flying, Keyword::FirstStrike] {
            assert_eq!(
                engine.effective_has_keyword(source, keyword),
                keyword == case.keyword,
                "{}: printed keyword {keyword:?} only",
                case.id
            );
        }
        assert_eq!(
            engine.state.objects[&source].counter_count(CounterKind::PlusOnePlusOne),
            0,
            "{}: no counter without a death",
            case.id
        );
    }
}

#[test]
fn q161_dies_another_counter_cards_trigger_for_any_other_creature_and_may_decline() {
    for (index, case) in dies_cases().into_iter().enumerate() {
        let mut engine = game(161_012_000 + index as u64, &[], &[]);
        let source = cast_dies_source(&mut engine, &case);

        let opposing = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        murder_from_p0(&mut engine, opposing);
        assert_eq!(
            engine.state.objects[&opposing].zone,
            tricerules_core::Zone::Graveyard
        );
        assert!(
            engine.state.pending_resolution.is_some(),
            "{}: opponent's creature death triggers the optional ability",
            case.id
        );
        answer_optional_triggered_ability_choice(&mut engine, ResolutionChoiceDecision::Decline);
        assert_eq!(
            engine.state.objects[&source].counter_count(CounterKind::PlusOnePlusOne),
            0,
            "{}: declining adds no counter",
            case.id
        );
        assert!(engine.state.stack.is_empty(), "{}", case.id);

        let own = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        murder_from_p0(&mut engine, own);
        assert!(
            engine.state.pending_resolution.is_some(),
            "{}: own creature death triggers the optional ability",
            case.id
        );
        answer_optional_triggered_ability_choice(
            &mut engine,
            ResolutionChoiceDecision::SelectBranch,
        );
        assert_eq!(
            engine.state.objects[&source].counter_count(CounterKind::PlusOnePlusOne),
            1,
            "{}: accepting adds one +1/+1 counter",
            case.id
        );
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(2), Some(2)),
            "{}: counter modifies the printed body",
            case.id
        );

        let second = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        murder_from_p0(&mut engine, second);
        assert!(engine.state.pending_resolution.is_some(), "{}", case.id);
        answer_optional_triggered_ability_choice(
            &mut engine,
            ResolutionChoiceDecision::SelectBranch,
        );
        assert_eq!(
            engine.state.objects[&source].counter_count(CounterKind::PlusOnePlusOne),
            2,
            "{}: one trigger per other creature death",
            case.id
        );
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(3), Some(3)),
            "{}: two counters",
            case.id
        );
    }
}

#[test]
fn q161_dies_another_counter_cards_exclude_own_death_and_do_not_save_source_on_simultaneous_death()
{
    for (index, case) in dies_cases().into_iter().enumerate() {
        let mut engine = game(161_013_000 + index as u64, &[], &[]);
        let source = cast_dies_source(&mut engine, &case);
        cast_from_hand(
            &mut engine,
            0,
            "wrath_of_god",
            ManaGift {
                w: 2,
                c: 2,
                ..Default::default()
            },
            vec![],
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&source].zone,
            tricerules_core::Zone::Graveyard,
            "{}: own death",
            case.id
        );
        assert!(
            engine.state.pending_triggers.is_empty()
                && engine.state.staged_trigger_groups.is_empty()
                && engine.state.stack.is_empty()
                && engine.state.pending_resolution.is_none(),
            "{}: another-creature wording excludes the source's own death",
            case.id
        );
        assert_eq!(
            engine.state.objects[&source].counter_count(CounterKind::PlusOnePlusOne),
            0,
            "{}: own death adds no counter",
            case.id
        );

        let mut wiped = game(161_014_000 + index as u64, &[], &[]);
        let source = cast_dies_source(&mut wiped, &case);
        let other = inject_creature_on_battlefield(&mut wiped, 0, "grizzly_bears");
        cast_from_hand(
            &mut wiped,
            0,
            "wrath_of_god",
            ManaGift {
                w: 2,
                c: 2,
                ..Default::default()
            },
            vec![],
        );
        resolve_entire_stack_two_player(&mut wiped);
        assert_eq!(
            wiped.state.objects[&source].zone,
            tricerules_core::Zone::Graveyard,
            "{}: simultaneous destruction",
            case.id
        );
        assert_eq!(
            wiped.state.objects[&other].zone,
            tricerules_core::Zone::Graveyard,
            "{}: other creature also destroyed",
            case.id
        );
        assert_eq!(
            wiped.state.objects[&source].counter_count(CounterKind::PlusOnePlusOne),
            0,
            "{}: the trigger cannot add a counter after the source died",
            case.id
        );
        assert!(
            wiped.state.pending_resolution.is_none()
                && wiped.state.pending_triggers.is_empty()
                && wiped.state.staged_trigger_groups.is_empty()
                && wiped.state.stack.is_empty(),
            "{}: unavailable optional effect auto-declines and the stack empties",
            case.id
        );
    }
}

struct ManaCase {
    id: &'static str,
    mana: ManaGift,
    is_land: bool,
    power: u32,
    toughness: u32,
    haste: bool,
}

fn mana_cases() -> [ManaCase; 3] {
    [
        ManaCase {
            id: "ancient_ziggurat",
            mana: ManaGift::default(),
            is_land: true,
            power: 0,
            toughness: 0,
            haste: false,
        },
        ManaCase {
            id: "beastcaller_savant",
            mana: ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
            is_land: false,
            power: 1,
            toughness: 1,
            haste: true,
        },
        ManaCase {
            id: "humble_naturalist",
            mana: ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
            is_land: false,
            power: 1,
            toughness: 3,
            haste: false,
        },
    ]
}

fn restricted_red(group: u32) -> ManaSpendSelection {
    ManaSpendSelection {
        restriction_group_id: group,
        r: 1,
        ..Default::default()
    }
}

#[test]
fn q161_creature_spell_mana_cards_cast_and_match_printed_characteristics() {
    for (index, case) in mana_cases().into_iter().enumerate() {
        let mut engine = game(161_021_000 + index as u64, &[], &[]);
        let source = if case.is_land {
            play_land_from_hand(&mut engine, 0, case.id)
        } else {
            cast_from_hand(&mut engine, 0, case.id, case.mana, vec![]);
            resolve_entire_stack_two_player(&mut engine);
            battlefield_object_for_card(&engine, 0, case.id)
        };
        if !case.is_land {
            assert_eq!(
                (
                    engine.effective_power(source),
                    engine.effective_toughness(source)
                ),
                (Some(case.power), Some(case.toughness)),
                "{}: printed body",
                case.id
            );
            assert_eq!(
                engine.effective_has_keyword(source, Keyword::Haste),
                case.haste,
                "{}: haste only on Beastcaller Savant",
                case.id
            );
            assert!(
                engine.state.objects[&source].summoning_sick,
                "{}: just cast",
                case.id
            );
        }
        let activation = activate_ability_for(&engine, source, 0, vec![]);
        if !case.is_land && !case.haste {
            let before = engine.state.players[0]
                .mana_pool
                .restricted_contributions()
                .len();
            let error = engine
                .apply_scenario_command(0, &activation)
                .expect_err("a summoning-sick Humble Naturalist cannot tap");
            assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
            assert_eq!(
                engine.state.players[0]
                    .mana_pool
                    .restricted_contributions()
                    .len(),
                before
            );
            assert!(!engine.state.objects[&source].tapped);
        } else {
            engine
                .apply_scenario_command(0, &activation)
                .unwrap_or_else(|error| panic!("{}: activate mana ability: {error:?}", case.id));
            assert!(engine.state.objects[&source].tapped, "{}", case.id);
            assert!(
                engine.state.stack.is_empty(),
                "{}: mana ability uses no stack",
                case.id
            );
            assert_eq!(
                engine.state.players[0]
                    .mana_pool
                    .restricted_contributions()
                    .len(),
                1,
                "{}: one restricted unit",
                case.id
            );
        }
    }
}

#[test]
fn q161_creature_spell_mana_cards_offer_all_five_printed_colors() {
    for (index, case) in mana_cases().into_iter().enumerate() {
        for option in 0u32..5 {
            let mut engine = game(
                161_022_000 + index as u64 * 10 + u64::from(option),
                &[],
                &[],
            );
            let source = inject_permanent_on_battlefield(&mut engine, 0, case.id);
            let group = activate_mana_option(&mut engine, source, option);
            let restricted = engine.state.players[0].mana_pool.restricted_contributions();
            assert_eq!(restricted.len(), 1, "{} option {option}", case.id);
            assert_eq!(restricted[0].restriction_group_id, group);
            let amount = restricted[0].amount;
            let expected = match option {
                0 => (1, 0, 0, 0, 0, 0),
                1 => (0, 1, 0, 0, 0, 0),
                2 => (0, 0, 1, 0, 0, 0),
                3 => (0, 0, 0, 1, 0, 0),
                4 => (0, 0, 0, 0, 1, 0),
                _ => unreachable!(),
            };
            assert_eq!(
                (amount.w, amount.u, amount.b, amount.r, amount.g, amount.c),
                expected,
                "{} option {option} produces exactly one mana of that color",
                case.id
            );
            let ordinary = engine.state.players[0].mana_pool.unrestricted();
            assert_eq!(
                (
                    ordinary.white,
                    ordinary.blue,
                    ordinary.black,
                    ordinary.red,
                    ordinary.green,
                    ordinary.colorless
                ),
                (0, 0, 0, 0, 0, 0),
                "{} option {option}: restricted mana is not ordinary mana",
                case.id
            );
            assert!(engine.state.objects[&source].tapped);
            assert!(engine.state.stack.is_empty());
        }
    }
}

#[test]
fn q161_creature_spell_mana_cards_pay_additional_creature_spell_costs() {
    for (index, case) in mana_cases().into_iter().enumerate() {
        let mut engine = game(161_023_000 + index as u64, &[], &[]);
        let mut group = 0;
        for option in [3u32, 4, 0, 1] {
            let source = inject_permanent_on_battlefield(&mut engine, 0, case.id);
            let activated_group = activate_mana_option(&mut engine, source, option);
            if group == 0 {
                group = activated_group;
            } else {
                assert_eq!(
                    activated_group, group,
                    "{}: identical non-source-bound restrictions share one stable group",
                    case.id
                );
            }
        }
        let payments = vec![ManaSpendSelection {
            restriction_group_id: group,
            w: 1,
            u: 1,
            r: 1,
            g: 1,
            ..Default::default()
        }];
        let rider = inject_card_into_hand(&mut engine, 0, "viashino_branchrider");
        let slot = hand_index_for_card(&engine, 0, "viashino_branchrider");
        let mut command = cast_spell_with_cast_cost_groups(
            slot,
            vec![],
            vec![CastCostGroupSelection {
                group_index: 0,
                option_index: 0,
                ..Default::default()
            }],
        );
        let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
            unreachable!()
        };
        cast.restricted_mana.extend(payments);
        engine
            .apply_scenario_command(0, &command)
            .unwrap_or_else(|error| {
                panic!(
                    "{}: restricted mana pays the kicked creature spell total cost: {error:?}",
                    case.id
                )
            });
        assert!(
            engine.state.players[0]
                .mana_pool
                .restricted_contributions()
                .is_empty(),
            "{}: all four restricted units paid the total cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&rider].zone,
            tricerules_core::Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            (
                engine.effective_power(rider),
                engine.effective_toughness(rider)
            ),
            (Some(3), Some(3)),
            "{}: kicked Viashino Branchrider entered with two +1/+1 counters",
            case.id
        );
    }
}

#[test]
fn q161_creature_spell_mana_cards_pay_alternative_creature_spell_costs() {
    for (index, case) in mana_cases().into_iter().enumerate() {
        let mut engine = game(161_025_000 + index as u64, &[], &[]);
        let mut group = 0;
        for _ in 0..3 {
            let source = inject_permanent_on_battlefield(&mut engine, 0, case.id);
            let activated_group = activate_mana_option(&mut engine, source, 4);
            if group == 0 {
                group = activated_group;
            } else {
                assert_eq!(activated_group, group, "{}", case.id);
            }
        }
        let prophet = inject_permanent_on_battlefield(&mut engine, 0, "mad_prophet");
        let wurm = inject_card_into_hand(&mut engine, 0, "arrogant_wurm");
        let discard_slot = hand_index_for_card(&engine, 0, "arrogant_wurm");
        engine
            .apply_scenario_command(
                0,
                &activate_ability_with_costs(
                    prophet,
                    0,
                    vec![],
                    vec![hand_cost_selection(1, discard_slot as u32)],
                ),
            )
            .expect("discard Arrogant Wurm to Mad Prophet");
        pass_both_players(&mut engine);
        assert_eq!(
            engine.state.objects[&wurm].zone,
            tricerules_core::Zone::Exile,
            "{}: madness replaces the discard with exile",
            case.id
        );
        assert!(
            engine.state.pending_resolution.is_some(),
            "{}: madness offers an alternative-cost cast",
            case.id
        );
        let offer_id = engine
            .state
            .pending_resolution
            .as_ref()
            .expect("madness offer")
            .continuation
            .stack()
            .expect("madness offer stack")
            .item
            .id as u64;
        let command = RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                resolution_prompt_id: 0,
                decision: ResolutionChoiceDecision::CastSpell as i32,
                cast_spell: Some(CastSpell {
                    source: Some(CastSource {
                        location: Some(
                            tricerules_proto::ruled::v1::cast_source::Location::ExileObjectId(wurm),
                        ),
                        expected_zone_change_generation: Some(
                            engine.state.zone_change_generation[&wurm],
                        ),
                    }),
                    cast_method: CastMethod::Madness as i32,
                    casting_permission_id: Some(offer_id),
                    targets: vec![],
                    restricted_mana: vec![ManaSpendSelection {
                        restriction_group_id: group,
                        g: 3,
                        ..Default::default()
                    }],
                    ..Default::default()
                }),
                ..Default::default()
            })),
        };
        engine
            .apply_scenario_command(0, &command)
            .unwrap_or_else(|error| {
                panic!(
                    "{}: restricted mana pays the {{2}}{{G}} madness alternative cost: {error:?}",
                    case.id
                )
            });
        assert!(
            engine.state.players[0]
                .mana_pool
                .restricted_contributions()
                .is_empty(),
            "{}: three restricted green units paid the alternative cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&wurm].zone,
            tricerules_core::Zone::Battlefield,
            "{}: the madness creature spell resolved",
            case.id
        );
        assert_eq!(
            (
                engine.effective_power(wurm),
                engine.effective_toughness(wurm)
            ),
            (Some(4), Some(4)),
            "{}: Arrogant Wurm is a 4/4",
            case.id
        );
    }
}

#[test]
fn q161_creature_spell_mana_cards_reject_noncreature_spells_and_abilities_atomically() {
    for (index, case) in mana_cases().into_iter().enumerate() {
        let mut engine = game(161_024_000 + index as u64, &[], &[]);
        let source = inject_permanent_on_battlefield(&mut engine, 0, case.id);
        let group = activate_mana_option(&mut engine, source, 3);

        let bolt = cast_with_restricted(
            &mut engine,
            0,
            "lightning_bolt",
            target_player(1),
            vec![restricted_red(group)],
        );
        let hand_before = engine.state.players[0].hand.clone();
        let error = engine
            .apply_scenario_command(0, &bolt)
            .expect_err("restricted mana cannot cast an instant");
        assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
        assert_eq!(engine.state.players[0].hand, hand_before);
        assert_eq!(engine.state.players[1].life, 20);
        assert_eq!(
            engine.state.players[0].mana_pool.restricted_contributions()[0]
                .amount
                .r,
            1
        );
        assert!(engine.state.stack.is_empty());

        let artifact = cast_with_restricted(
            &mut engine,
            0,
            "bonesplitter",
            vec![],
            vec![restricted_red(group)],
        );
        let hand_before = engine.state.players[0].hand.clone();
        let error = engine
            .apply_scenario_command(0, &artifact)
            .expect_err("restricted mana cannot cast a noncreature artifact spell");
        assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
        assert_eq!(engine.state.players[0].hand, hand_before);
        assert_eq!(
            engine.state.players[0].mana_pool.restricted_contributions()[0]
                .amount
                .r,
            1
        );
        assert!(engine.state.stack.is_empty());

        let hound = inject_permanent_on_battlefield(&mut engine, 0, "fiery_hellhound");
        let mut activation = activate_ability_for(&engine, hound, 0, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = activation.cmd.as_mut() else {
            unreachable!()
        };
        ability.restricted_mana.push(restricted_red(group));
        let error = engine
            .apply_scenario_command(0, &activation)
            .expect_err("restricted mana cannot pay an activated ability");
        assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
        assert_eq!(
            engine.state.players[0].mana_pool.restricted_contributions()[0]
                .amount
                .r,
            1
        );
        assert_eq!(
            (
                engine.effective_power(hound),
                engine.effective_toughness(hound)
            ),
            (Some(2), Some(2))
        );
        assert!(!engine.state.objects[&hound].tapped);
    }
}

struct CastSacCase {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    flying: bool,
}

fn cast_sac_cases() -> [CastSacCase; 3] {
    [
        CastSacCase {
            id: "skittering_horror",
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            power: 4,
            toughness: 3,
            flying: false,
        },
        CastSacCase {
            id: "skittering_monstrosity",
            mana: ManaGift {
                b: 2,
                c: 3,
                ..Default::default()
            },
            power: 5,
            toughness: 5,
            flying: false,
        },
        CastSacCase {
            id: "skittering_skirge",
            mana: ManaGift {
                b: 2,
                ..Default::default()
            },
            power: 3,
            toughness: 2,
            flying: true,
        },
    ]
}

fn cast_sac_source(engine: &mut GameEngine, case: &CastSacCase) -> u32 {
    cast_from_hand(engine, 0, case.id, case.mana, vec![]);
    resolve_entire_stack_two_player(engine);
    battlefield_object_for_card(engine, 0, case.id)
}

#[test]
fn q161_cast_creature_sacrifice_cards_cast_and_match_printed_characteristics() {
    for (index, case) in cast_sac_cases().into_iter().enumerate() {
        let mut engine = game(161_031_000 + index as u64, &[], &[]);
        let source = cast_sac_source(&mut engine, &case);
        assert_eq!(
            engine.state.objects[&source].zone,
            tricerules_core::Zone::Battlefield,
            "{}: casting the source itself does not trigger its battlefield ability",
            case.id
        );
        assert_eq!(
            (
                engine.effective_power(source),
                engine.effective_toughness(source)
            ),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            engine.effective_has_keyword(source, Keyword::Flying),
            case.flying,
            "{}: flying only on Skittering Skirge",
            case.id
        );
        assert!(engine.state.stack.is_empty(), "{}", case.id);
    }
}

#[test]
fn q161_cast_creature_sacrifice_cards_trigger_for_any_creature_spell_before_entry() {
    for (index, case) in cast_sac_cases().into_iter().enumerate() {
        let mut engine = game(161_032_000 + index as u64, &[], &[]);
        let source = cast_sac_source(&mut engine, &case);
        let bear = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
        give_mana(
            &mut engine,
            0,
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&engine, 0, "grizzly_bears");
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast Grizzly Bears");
        assert_eq!(engine.state.stack.len(), 2, "{}", case.id);
        pass_both_players(&mut engine);
        assert_eq!(
            engine.state.objects[&source].zone,
            tricerules_core::Zone::Graveyard,
            "{}: trigger resolves before the creature spell enters",
            case.id
        );
        assert_eq!(
            engine.state.objects[&bear].zone,
            tricerules_core::Zone::Stack,
            "{}: the creature spell is still on the stack",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&bear].zone,
            tricerules_core::Zone::Battlefield,
            "{}: the creature spell resolves afterwards",
            case.id
        );

        let mut artifact_engine = game(161_033_000 + index as u64, &[], &[]);
        let source = cast_sac_source(&mut artifact_engine, &case);
        let myr = inject_card_into_hand(&mut artifact_engine, 0, "alloy_myr");
        give_mana(
            &mut artifact_engine,
            0,
            ManaGift {
                c: 3,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&artifact_engine, 0, "alloy_myr");
        artifact_engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast artifact creature spell Alloy Myr");
        resolve_entire_stack_two_player(&mut artifact_engine);
        assert_eq!(
            artifact_engine.state.objects[&source].zone,
            tricerules_core::Zone::Graveyard,
            "{}: an artifact creature spell is still a creature spell",
            case.id
        );
        assert_eq!(
            artifact_engine.state.objects[&myr].zone,
            tricerules_core::Zone::Battlefield,
            "{}",
            case.id
        );
    }
}

#[test]
fn q161_cast_creature_sacrifice_cards_ignore_noncreature_and_opponent_spells() {
    for (index, case) in cast_sac_cases().into_iter().enumerate() {
        let mut engine = game(161_034_000 + index as u64, &[], &[]);
        let source = cast_sac_source(&mut engine, &case);

        cast_from_hand(
            &mut engine,
            0,
            "divination",
            ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            vec![],
        );
        assert_eq!(
            engine.state.stack.len(),
            1,
            "{}: a noncreature spell does not add a sacrifice trigger",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&source].zone,
            tricerules_core::Zone::Battlefield,
            "{}: noncreature spell ignored",
            case.id
        );

        engine
            .apply_scenario_command(0, &pass())
            .expect("give the opponent priority");
        let defender = inject_card_into_hand(&mut engine, 1, "defender_of_law");
        give_mana(
            &mut engine,
            1,
            ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&engine, 1, "defender_of_law");
        engine
            .apply_scenario_command(1, &cast_spell(slot, vec![]))
            .expect("opponent casts the flash creature spell Defender of Law");
        assert_eq!(
            engine.state.stack.len(),
            1,
            "{}: opponent's creature spell does not add a sacrifice trigger",
            case.id
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&source].zone,
            tricerules_core::Zone::Battlefield,
            "{}: opponent's creature spell ignored",
            case.id
        );
        assert_eq!(
            engine.state.objects[&defender].zone,
            tricerules_core::Zone::Battlefield,
            "{}: opponent's creature spell resolved",
            case.id
        );
    }
}

#[test]
fn q161_cast_creature_sacrifice_cards_trigger_survives_counterspell() {
    for (index, case) in cast_sac_cases().into_iter().enumerate() {
        let mut engine = game(161_035_000 + index as u64, &[], &[]);
        let source = cast_sac_source(&mut engine, &case);

        let bear = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
        give_mana(
            &mut engine,
            0,
            ManaGift {
                g: 1,
                c: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&engine, 0, "grizzly_bears");
        engine
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast Grizzly Bears");
        assert_eq!(engine.state.stack.len(), 2, "{}", case.id);
        engine
            .apply_scenario_command(0, &pass())
            .expect("give the opponent priority");
        inject_card_into_hand(&mut engine, 1, "counterspell");
        give_mana(
            &mut engine,
            1,
            ManaGift {
                u: 2,
                ..Default::default()
            },
        );
        let counter_slot = hand_index_for_card(&engine, 1, "counterspell");
        engine
            .apply_scenario_command(1, &cast_spell(counter_slot, target(bear)))
            .expect("counter the creature spell");
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(
            engine.state.objects[&bear].zone,
            tricerules_core::Zone::Graveyard,
            "{}: the creature spell was countered",
            case.id
        );
        assert_eq!(
            engine.state.objects[&source].zone,
            tricerules_core::Zone::Graveyard,
            "{}: the cast trigger still resolves and sacrifices the source",
            case.id
        );
        assert!(engine.state.stack.is_empty(), "{}", case.id);
    }
}
