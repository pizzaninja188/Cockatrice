//! Actual-card scenarios for the queue-v153 Adventure cohort.
//!
//! Each card is one creature face plus an Adventure instant/sorcery. The canaries exercise the
//! printed Adventure cost and effect, the exile permission, and the later creature cast from
//! exile. The shared Adventure lifecycle is already covered by Bonecrusher Giant // Stomp.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    CastMethod, CastSpell, ChoiceKind, ChooseTriggerTarget, RuledCommand,
};

fn game(seed: u64, ours: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("forest", ours), deck_with("forest", theirs)]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn choose_trigger_target(targets: Vec<tricerules_proto::ruled::v1::TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

fn assert_adventure_exile_permission(
    engine: &mut GameEngine,
    card_id: &str,
    face_name: &str,
) -> u32 {
    let card = engine.state.players[0]
        .exile
        .iter()
        .copied()
        .find(|&object| engine.state.objects[&object].card_id == card_id)
        .unwrap_or_else(|| panic!("{card_id}: not in exile"));
    assert!(
        engine.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .any(|action| action.object_id == card && action.card_name == face_name),
        "{card_id}: missing the Adventure creature cast permission"
    );
    card
}

fn hand_slot(engine: &GameEngine, card: &str) -> usize {
    hand_slot_for(engine, 0, card)
}

fn hand_slot_for(engine: &GameEngine, player: usize, card: &str) -> usize {
    engine.state.players[player]
        .hand
        .iter()
        .position(|&object| engine.state.objects[&object].card_id == card)
        .expect("card in hand")
}

fn cast_creature_from_adventure_exile(engine: &mut GameEngine, card: &str) -> u32 {
    let action = engine.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.card_name == card)
        .unwrap_or_else(|| panic!("{card}: Adventure exile action"))
        .clone();
    let cast = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(exile_cast_source(
                action.object_id,
                engine.state.zone_change_generation[&action.object_id],
            )),
            face_index: 0,
            casting_permission_id: action.casting_permission_id,
            ..Default::default()
        })),
    };
    engine
        .apply_scenario_command(0, &cast)
        .expect("cast the creature from Adventure exile");
    resolve_entire_stack_two_player(engine);
    action.object_id
}

fn activate_with_costs(
    engine: &GameEngine,
    permanent: u32,
    ability: u32,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
    costs: Vec<tricerules_proto::ruled::v1::CostSelection>,
) -> RuledCommand {
    let mut command = activate_ability_with_costs(permanent, ability, targets, costs);
    if let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() {
        activation.expected_zone_change_generation = engine
            .state
            .zone_change_generation
            .get(&permanent)
            .copied()
            .unwrap_or(0);
    }
    command
}

fn resolve_until_choice(
    engine: &mut GameEngine,
) -> tricerules_proto::ruled::v1::ResolutionChoiceRequired {
    for _ in 0..20 {
        let actor = engine.state.priority_player_id();
        let batch = engine.apply_scenario_command(actor, &pass()).unwrap();
        if let Some(choice) = find_resolution_choice(&batch) {
            return choice.clone();
        }
    }
    panic!("no resolution choice");
}

#[test]
fn q153_adventure_canary_simplest_giant_killer_taps_then_chops_after_return() {
    // Chop Down destroys only a creature with power 4 or greater.
    let mut engine = game(
        153_010_001,
        &["giant_killer_chop_down"],
        &["craw_wurm", "hill_giant"],
    );
    let big = move_ready_to_battlefield(&mut engine, 1, "craw_wurm");
    let small = move_ready_to_battlefield(&mut engine, 1, "hill_giant");
    assert_eq!(engine.effective_power(big), Some(6));
    inject_card_into_hand(&mut engine, 0, "giant_killer_chop_down");
    let slot = hand_slot(&engine, "giant_killer_chop_down");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(big), 1))
        .expect("cast Chop Down");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&big].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&small].zone, Zone::Battlefield);
    assert_adventure_exile_permission(&mut engine, "giant_killer_chop_down", "Giant Killer");

    // Power 3 is not a legal Chop Down target: the cast is rejected and the card stays in hand.
    let mut engine = game(153_010_002, &["giant_killer_chop_down"], &["hill_giant"]);
    let small = move_ready_to_battlefield(&mut engine, 1, "hill_giant");
    inject_card_into_hand(&mut engine, 0, "giant_killer_chop_down");
    let slot = hand_slot(&engine, "giant_killer_chop_down");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    let card = engine.state.players[0].hand[slot];
    assert!(
        engine
            .apply_scenario_command(0, &cast_spell_face(slot, target_object(small), 1))
            .is_err(),
        "Chop Down must reject a power-3 target"
    );
    assert_eq!(
        engine.state.objects[&card].zone,
        Zone::Hand,
        "the rejected card stays in hand"
    );

    // The creature cast from Adventure exile is the printed 1/2 Giant Killer and entered this
    // turn, so its {1}{W}, {T} tap cost cannot be paid yet (CR 302.6).
    let mut engine = game(153_010_003, &["giant_killer_chop_down"], &["craw_wurm"]);
    let big = move_ready_to_battlefield(&mut engine, 1, "craw_wurm");
    inject_card_into_hand(&mut engine, 0, "giant_killer_chop_down");
    let slot = hand_slot(&engine, "giant_killer_chop_down");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(big), 1))
        .expect("cast Chop Down");
    resolve_entire_stack_two_player(&mut engine);
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            ..Default::default()
        },
    );
    let creature = cast_creature_from_adventure_exile(&mut engine, "Giant Killer");
    assert_eq!(engine.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(engine.effective_power(creature), Some(1));
    assert_eq!(engine.effective_toughness(creature), Some(2));
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    assert!(
        engine
            .apply_scenario_command(
                0,
                &activate_ability_for(&engine, creature, 0, target_object(victim))
            )
            .is_err(),
        "a summoning-sick Giant Killer cannot pay a tap cost"
    );

    // A ready Giant Killer taps the chosen creature for {1}{W} and {T}.
    let mut engine = game(153_010_005, &["giant_killer_chop_down"], &[]);
    let ready = move_ready_to_battlefield(&mut engine, 0, "giant_killer_chop_down");
    let victim = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(
            0,
            &activate_ability_for(&engine, ready, 0, target_object(victim)),
        )
        .expect("activate Giant Killer");
    assert!(engine.state.objects[&ready].tapped);
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.objects[&victim].tapped);
}

#[test]
fn q153_adventure_canary_hardest_tempest_hart_counts_five_drops_and_loots() {
    let mut engine = game(153_011_001, &["tempest_hart_scan_the_clouds"], &[]);
    inject_card_into_hand(&mut engine, 0, "tempest_hart_scan_the_clouds");
    let slot = hand_slot(&engine, "tempest_hart_scan_the_clouds");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, vec![], 0))
        .expect("cast Tempest Hart");
    resolve_entire_stack_two_player(&mut engine);
    let hart = engine.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|&object| engine.state.objects[&object].card_id == "tempest_hart_scan_the_clouds")
        .expect("Tempest Hart on the battlefield");
    assert_eq!(engine.effective_power(hart), Some(3));
    assert_eq!(engine.effective_toughness(hart), Some(4));
    assert!(engine.effective_has_keyword(hart, Keyword::Trample));

    // A spell with mana value 4 does not trigger the counter.
    inject_card_into_hand(&mut engine, 0, "hoverguard_observer");
    let four = hand_slot(&engine, "hoverguard_observer");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 2,
            c: 2,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(four, vec![], 0))
        .expect("cast a four-mana spell");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(hart), Some(3));

    // A spell with mana value 5 triggers it.
    inject_card_into_hand(&mut engine, 0, "air_elemental");
    let big = hand_slot(&engine, "air_elemental");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 2,
            c: 3,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(big, vec![], 0))
        .expect("cast a five-mana spell");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(hart), Some(4));
    assert_eq!(engine.effective_toughness(hart), Some(5));

    // An opponent's mana-value-5 cast does not trigger "whenever you cast".
    inject_card_into_hand(&mut engine, 1, "jaces_ingenuity");
    let opponent_big = hand_slot_for(&engine, 1, "jaces_ingenuity");
    give_mana(
        &mut engine,
        1,
        ManaGift {
            u: 2,
            c: 3,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    engine
        .apply_scenario_command(1, &cast_spell_face(opponent_big, vec![], 0))
        .expect("opponent casts a five-mana spell");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(hart), Some(4));

    // Scan the Clouds draws two, discards two, and exiles the card with the creature permission.
    inject_card_into_hand(&mut engine, 0, "tempest_hart_scan_the_clouds");
    let slot = hand_slot(&engine, "tempest_hart_scan_the_clouds");
    let hand_before = engine.state.players[0].hand.len();
    let grave_before = engine.state.players[0].graveyard.len();
    give_mana(
        &mut engine,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
        .expect("cast Scan the Clouds");
    let choice = resolve_until_choice(&mut engine);
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!((choice.min, choice.max), (2, 2));
    let discarded = vec![
        choice.candidate_object_ids[0],
        choice.candidate_object_ids[1],
    ];
    engine
        .apply_scenario_command(0, &submit_resolution_choice(discarded))
        .expect("discard two cards");
    resolve_entire_stack_two_player(&mut engine);
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.players[0].hand.len(), hand_before - 1);
    assert_eq!(engine.state.players[0].graveyard.len(), grave_before + 2);
    assert_adventure_exile_permission(&mut engine, "tempest_hart_scan_the_clouds", "Tempest Hart");

    // The creature cast later from exile is a new object with no +1/+1 counter.
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 3,
            ..Default::default()
        },
    );
    let creature = cast_creature_from_adventure_exile(&mut engine, "Tempest Hart");
    assert_eq!(engine.state.objects[&creature].zone, Zone::Battlefield);
    assert_eq!(engine.effective_power(creature), Some(3));
    assert_eq!(engine.effective_toughness(creature), Some(4));
    assert!(engine.effective_has_keyword(creature, Keyword::Trample));
}

#[test]
fn q153_adventure_cards_apply_their_printed_abilities_and_adventure_half() {
    // Frolicking Familiar // Blow Off Steam: the cast trigger pumps it, the Adventure deals one.
    let mut engine = game(153_012_001, &["frolicking_familiar_blow_off_steam"], &[]);
    let familiar = move_ready_to_battlefield(&mut engine, 0, "frolicking_familiar_blow_off_steam");
    let target = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    inject_card_into_hand(&mut engine, 0, "frolicking_familiar_blow_off_steam");
    let slot = hand_slot(&engine, "frolicking_familiar_blow_off_steam");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, target_object(target), 1))
        .expect("cast Blow Off Steam");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(familiar), Some(3));
    assert_eq!(engine.effective_toughness(familiar), Some(3));
    assert_eq!(engine.state.objects[&target].damage, 1);
    assert_adventure_exile_permission(
        &mut engine,
        "frolicking_familiar_blow_off_steam",
        "Frolicking Familiar",
    );

    // A creature spell does not trigger the instant-or-sorcery pump.
    inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    let creature_spell = hand_slot(&engine, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(creature_spell, vec![], 0))
        .expect("cast a creature spell");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(familiar), Some(3));

    // An opponent's instant cast does not trigger "whenever you cast".
    inject_card_into_hand(&mut engine, 1, "opt");
    let opponent_spell = hand_slot_for(&engine, 1, "opt");
    give_mana(
        &mut engine,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    engine
        .apply_scenario_command(1, &cast_spell_face(opponent_spell, vec![], 0))
        .expect("opponent casts an instant");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(familiar), Some(3));

    // Shrouded Shepherd // Cleave Shadows: the entry pump targets only your creature; the
    // Adventure shrinks only the opponents' creatures.
    let mut engine = game(153_012_002, &["shrouded_shepherd_cleave_shadows"], &[]);
    let own = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let opponent_creature = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    move_ready_to_battlefield(&mut engine, 0, "shrouded_shepherd_cleave_shadows");
    assert!(
        engine
            .apply_scenario_command(0, &choose_trigger_target(target_object(opponent_creature)))
            .is_err(),
        "the entry pump cannot target a creature an opponent controls"
    );
    engine
        .apply_scenario_command(0, &choose_trigger_target(target_object(own)))
        .expect("choose the entry-pump target");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(own), Some(4));
    assert_eq!(engine.effective_toughness(own), Some(4));

    inject_card_into_hand(&mut engine, 0, "shrouded_shepherd_cleave_shadows");
    let slot = hand_slot(&engine, "shrouded_shepherd_cleave_shadows");
    let enemy = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    engine
        .apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
        .expect("cast Cleave Shadows");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.effective_power(enemy), Some(1));
    assert_eq!(engine.effective_toughness(enemy), Some(1));
    assert_eq!(engine.effective_power(own), Some(4));
    assert_adventure_exile_permission(
        &mut engine,
        "shrouded_shepherd_cleave_shadows",
        "Shrouded Shepherd",
    );
}

#[test]
fn q153_adventure_merchant_of_the_vale_haggle_discards_on_cost_and_on_resolution() {
    // The activated ability requires the discard as a cost.
    let mut engine = game(153_013_001, &["merchant_of_the_vale_haggle"], &[]);
    let merchant = move_ready_to_battlefield(&mut engine, 0, "merchant_of_the_vale_haggle");
    let discard = inject_card_into_hand(&mut engine, 0, "divination");
    let hand_before = engine.state.players[0].hand.len();
    let grave_before = engine.state.players[0].graveyard.len();
    give_mana(
        &mut engine,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let hand_index = engine.state.players[0]
        .hand
        .iter()
        .position(|&object| object == discard)
        .expect("discard candidate in hand") as u32;
    let command = activate_with_costs(
        &engine,
        merchant,
        0,
        vec![],
        vec![hand_cost_selection(1, hand_index)],
    );
    engine
        .apply_scenario_command(0, &command)
        .expect("activate Merchant of the Vale");
    assert_eq!(engine.state.objects[&discard].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].hand.len(), hand_before);
    assert_eq!(engine.state.players[0].graveyard.len(), grave_before + 1);

    // Haggle's discard is chosen as it resolves: accepting discards then draws, declining draws
    // nothing (the 2019-10-04 Merchant of the Vale ruling).
    for accept in [true, false] {
        let mut engine = game(153_013_010 + u64::from(accept), &[], &[]);
        inject_card_into_hand(&mut engine, 0, "merchant_of_the_vale_haggle");
        let slot = hand_slot(&engine, "merchant_of_the_vale_haggle");
        inject_card_into_hand(&mut engine, 0, "grizzly_bears");
        let hand_before = engine.state.players[0].hand.len();
        let grave_before = engine.state.players[0].graveyard.len();
        give_mana(
            &mut engine,
            0,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        engine
            .apply_scenario_command(0, &cast_spell_face(slot, vec![], 1))
            .expect("cast Haggle");
        let choice = resolve_until_choice(&mut engine);
        assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
        assert_eq!((choice.min, choice.max), (0, 1));
        let chosen = if accept {
            vec![choice.candidate_object_ids[0]]
        } else {
            Vec::new()
        };
        engine
            .apply_scenario_command(0, &submit_resolution_choice(chosen))
            .expect("answer Haggle");
        resolve_entire_stack_two_player(&mut engine);
        assert!(engine.state.pending_resolution.is_none());
        let drawn = usize::from(accept);
        let discarded = usize::from(accept);
        assert_eq!(
            engine.state.players[0].hand.len(),
            hand_before - 1 + drawn - discarded,
            "accept={accept}"
        );
        assert_eq!(
            engine.state.players[0].graveyard.len(),
            grave_before + discarded
        );
        assert_adventure_exile_permission(
            &mut engine,
            "merchant_of_the_vale_haggle",
            "Merchant of the Vale",
        );
    }
}
