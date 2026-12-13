//! Issue #357: Loading Zone and the shared `ReplaceCounterPlacement` cohort (Hardened Scales,
//! Branching Evolution, Corpsejack Menace, Winding Constrictor and Optimization Annex).
//! CR 122.6, 614.1a, 614.5, 614.12 and 616.1 govern these scenarios; each card file records its
//! Oracle identity and rulings.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, PaymentMana, PreviewPayment, ResolutionChoiceDecision,
    SubmitResolutionChoice,
};

fn setup(seed: u64) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("forest", &[]), deck_with("island", &[])]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn battlefield_card(engine: &GameEngine, player: usize, card_id: &str) -> u32 {
    engine.state.players[player]
        .battlefield
        .iter()
        .copied()
        .find(|object_id| engine.state.objects[object_id].card_id == card_id)
        .expect("card on battlefield")
}

fn counters(engine: &GameEngine, object_id: u32, kind: CounterKind) -> u32 {
    engine.state.objects[&object_id].counter_count(kind)
}

fn player_counters(engine: &GameEngine, player: i32, kind: CounterKind) -> u32 {
    let index = engine.state.player_idx(player).unwrap();
    engine.state.players[index]
        .counters
        .get(&kind)
        .copied()
        .unwrap_or(0)
}

/// Cast Battlegrowth on `target`, putting one +1/+1 counter on it by an effect.
fn battlegrowth(engine: &mut GameEngine, target: u32) {
    inject_card_into_hand(engine, 0, "battlegrowth");
    give_mana(
        engine,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(engine, 0, "battlegrowth");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Battlegrowth");
    resolve_entire_stack_two_player(engine);
}

/// Pentad Prism enters with one charge counter per color spent (two here).
fn cast_pentad_prism(engine: &mut GameEngine) -> u32 {
    give_mana(
        engine,
        0,
        ManaGift {
            r: 1,
            g: 1,
            ..Default::default()
        },
    );
    inject_card_into_hand(engine, 0, "pentad_prism");
    let mut command = cast_spell(hand_index_for_card(engine, 0, "pentad_prism"), vec![]);
    let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
        unreachable!()
    };
    let preview = engine.preview_payment_scenario(
        0,
        &PreviewPayment {
            cast_spell: Some(cast.clone()),
            ..Default::default()
        },
    );
    assert!(preview.valid, "{preview:?}");
    let mut selection = preview.selection.expect("payment selection");
    selection.mana = Some(PaymentMana {
        r: 1,
        g: 1,
        ..Default::default()
    });
    cast.payment = Some(selection);
    engine
        .apply_scenario_command(0, &command)
        .expect("cast Pentad Prism");
    resolve_entire_stack_two_player(engine);
    battlefield_card(engine, 0, "pentad_prism")
}

/// Cast Endless One for X and stop at any entry-counter replacement order. Returns the
/// replacement-order prompt, when one is required.
fn cast_endless_one(engine: &mut GameEngine, x: u32) -> Option<rv1::ResolutionChoiceRequired> {
    inject_card_into_hand(engine, 0, "endless_one");
    give_mana(
        engine,
        0,
        ManaGift {
            c: x,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(engine, 0, "endless_one");
    engine
        .apply_scenario_command(0, &cast_spell_x(slot, vec![], x))
        .expect("cast Endless One");
    engine
        .apply_scenario_command(0, &pass())
        .expect("first pass");
    let batch = engine
        .apply_scenario_command(1, &pass())
        .expect("resolve Endless One");
    batch.events.into_iter().find_map(|event| match event.ev {
        Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(choice))
            if !choice.replacement_options.is_empty() =>
        {
            Some(choice)
        }
        _ => None,
    })
}

fn choose_replacement(
    engine: &mut GameEngine,
    choice: &rv1::ResolutionChoiceRequired,
    summary: &str,
) {
    let option = choice
        .replacement_options
        .iter()
        .find(|option| option.effect_summary.contains(summary))
        .unwrap_or_else(|| panic!("{summary} offer: {:?}", choice.replacement_options));
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                    resolution_prompt_id: choice.resolution_prompt_id,
                    chosen_object_ids: vec![option.application_id],
                    ..Default::default()
                })),
            },
        )
        .expect("choose the first replacement");
}

fn endless_one(engine: &GameEngine) -> u32 {
    engine
        .state
        .objects
        .values()
        .find(|object| object.card_id == "endless_one")
        .expect("Endless One")
        .id
}

fn proliferate(engine: &mut GameEngine, objects: Vec<u32>, players: Vec<i32>) {
    let bastion = inject_permanent_on_battlefield(engine, 0, "karns_bastion");
    grant_pool(engine, 0);
    apply_ability(engine, 0, bastion, 1, vec![]).expect("activate Karn's Bastion");
    pass_both_players(engine);
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                    chosen_object_ids: objects,
                    chosen_player_ids: players,
                    decision: ResolutionChoiceDecision::Unspecified as i32,
                    ..Default::default()
                })),
            },
        )
        .expect("choose proliferate recipients");
    resolve_entire_stack_two_player(engine);
}

#[test]
fn loading_zone_doubles_effect_and_entry_counters_and_two_copies_quadruple() {
    let mut engine = setup(357_101);
    inject_permanent_on_battlefield(&mut engine, 0, "loading_zone");
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    battlegrowth(&mut engine, bear);
    assert_eq!(counters(&engine, bear, CounterKind::PlusOnePlusOne), 2);

    inject_permanent_on_battlefield(&mut engine, 0, "loading_zone");
    let choice = cast_endless_one(&mut engine, 2)
        .expect("the entrant's controller orders the two Loading Zones");
    assert_eq!(choice.replacement_options.len(), 2);
    choose_replacement(&mut engine, &choice, "Loading Zone doubles counters");
    let entrant = endless_one(&engine);
    assert_eq!(engine.state.objects[&entrant].zone, Zone::Battlefield);
    assert_eq!(
        counters(&engine, entrant, CounterKind::PlusOnePlusOne),
        8,
        "two Loading Zones multiply the two entry counters by four"
    );
}

#[test]
fn loading_zone_covers_spacecraft_and_planets_but_not_other_noncreature_permanents() {
    let mut engine = setup(357_102);
    inject_permanent_on_battlefield(&mut engine, 0, "loading_zone");
    let spacecraft = inject_permanent_on_battlefield(&mut engine, 0, "debris_field_crusher");
    let planet = inject_permanent_on_battlefield(&mut engine, 0, "andoria");
    let mind_stone = inject_permanent_on_battlefield(&mut engine, 0, "mind_stone");
    let opposing_bear = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    for object_id in [spacecraft, planet, mind_stone] {
        engine
            .state
            .objects
            .get_mut(&object_id)
            .unwrap()
            .counters
            .insert(CounterKind::Charge, 1);
    }
    engine
        .state
        .objects
        .get_mut(&opposing_bear)
        .unwrap()
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);

    proliferate(
        &mut engine,
        vec![spacecraft, planet, mind_stone, opposing_bear],
        vec![],
    );
    assert_eq!(counters(&engine, spacecraft, CounterKind::Charge), 3);
    assert_eq!(counters(&engine, planet, CounterKind::Charge), 3);
    assert_eq!(counters(&engine, mind_stone, CounterKind::Charge), 2);
    assert_eq!(
        counters(&engine, opposing_bear, CounterKind::PlusOnePlusOne),
        2,
        "an opponent's creature is outside \"you control\""
    );
}

#[test]
fn loading_zone_cast_for_warp_replaces_until_it_is_exiled_at_the_end_step() {
    let mut engine = setup(357_103);
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let zone = inject_card_into_hand(&mut engine, 0, "loading_zone");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "loading_zone");
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CastSpell(CastSpell {
                    source: Some(hand_cast_source(slot)),
                    cast_method: CastMethod::Warp as i32,
                    ..Default::default()
                })),
            },
        )
        .expect("cast Loading Zone for its warp cost {G}");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&zone].zone, Zone::Battlefield);
    battlegrowth(&mut engine, bear);
    assert_eq!(counters(&engine, bear, CounterKind::PlusOnePlusOne), 2);

    engine.state.turn_step = TurnStep::Main2;
    pass_both_players(&mut engine);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&zone].zone, Zone::Exile);
}

#[test]
fn hardened_scales_and_corpsejack_menace_apply_in_the_chosen_order() {
    for (pick_scales_first, expected) in [(true, 4), (false, 3)] {
        let mut engine = setup(357_104 + u64::from(pick_scales_first));
        inject_permanent_on_battlefield(&mut engine, 0, "hardened_scales");
        inject_creature_on_battlefield(&mut engine, 0, "corpsejack_menace");
        let choice = cast_endless_one(&mut engine, 1).expect("two replacements need an order");
        assert_eq!(choice.replacement_options.len(), 2);
        let scales = "Hardened Scales adds one +1/+1 counter";
        let menace = "Corpsejack Menace doubles +1/+1 counters";
        assert!(choice
            .replacement_options
            .iter()
            .any(|option| option.effect_summary.contains(menace)));
        choose_replacement(
            &mut engine,
            &choice,
            if pick_scales_first { scales } else { menace },
        );
        assert_eq!(
            counters(&engine, endless_one(&engine), CounterKind::PlusOnePlusOne),
            expected,
            "1 + 1 then doubled is 4; doubled then + 1 is 3"
        );
    }
}

#[test]
fn hardened_scales_adds_nothing_when_no_counters_would_be_put() {
    let mut engine = setup(357_106);
    inject_permanent_on_battlefield(&mut engine, 0, "hardened_scales");
    assert!(cast_endless_one(&mut engine, 0).is_none());
    assert!(engine.state.pending_resolution.is_none());
    let entrant = endless_one(&engine);
    assert_eq!(engine.state.objects[&entrant].zone, Zone::Graveyard);
    assert_eq!(counters(&engine, entrant, CounterKind::PlusOnePlusOne), 0);
}

#[test]
fn branching_evolution_doubles_plus_one_counters_but_not_minus_one_counters() {
    let mut engine = setup(357_107);
    inject_permanent_on_battlefield(&mut engine, 0, "branching_evolution");
    let bear = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    battlegrowth(&mut engine, bear);
    assert_eq!(counters(&engine, bear, CounterKind::PlusOnePlusOne), 2);

    inject_card_into_hand(&mut engine, 0, "ornery_kudu");
    grant_pool(&mut engine, 0);
    let slot = hand_index_for_card(&engine, 0, "ornery_kudu");
    engine
        .apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Ornery Kudu");
    pass_both_players(&mut engine);
    let kudu = battlefield_card(&engine, 0, "ornery_kudu");
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::ChooseTriggerTarget(rv1::ChooseTriggerTarget {
                    decline: false,
                    selected_modes: Vec::new(),
                    targets: target_object(kudu),
                })),
            },
        )
        .expect("target Ornery Kudu with its own trigger");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(counters(&engine, kudu, CounterKind::MinusOneMinusOne), 1);
}

#[test]
fn winding_constrictor_adds_one_to_artifacts_creatures_and_its_controller() {
    let mut engine = setup(357_108);
    inject_creature_on_battlefield(&mut engine, 0, "winding_constrictor");
    let prism = cast_pentad_prism(&mut engine);
    assert_eq!(counters(&engine, prism, CounterKind::Charge), 3);

    let enchantment = inject_permanent_on_battlefield(&mut engine, 0, "loading_zone");
    engine
        .state
        .objects
        .get_mut(&enchantment)
        .unwrap()
        .counters
        .insert(CounterKind::Charge, 1);
    for player in [0, 1] {
        let index = engine.state.player_idx(player).unwrap();
        engine.state.players[index]
            .counters
            .insert(CounterKind::Poison, 1);
    }
    proliferate(&mut engine, vec![prism, enchantment], vec![0, 1]);
    assert_eq!(counters(&engine, prism, CounterKind::Charge), 5);
    assert_eq!(
        counters(&engine, enchantment, CounterKind::Charge),
        2,
        "an enchantment is neither an artifact nor a creature"
    );
    assert_eq!(player_counters(&engine, 0, CounterKind::Poison), 3);
    assert_eq!(player_counters(&engine, 1, CounterKind::Poison), 2);
}

#[test]
fn optimization_annex_adds_one_charge_counter_to_artifacts_only() {
    let mut engine = setup(357_109);
    let annex = inject_creature_on_battlefield(&mut engine, 0, "optimization_annex");
    let prism = cast_pentad_prism(&mut engine);
    assert_eq!(counters(&engine, prism, CounterKind::Charge), 3);
    battlegrowth(&mut engine, annex);
    assert_eq!(counters(&engine, annex, CounterKind::PlusOnePlusOne), 1);
}
