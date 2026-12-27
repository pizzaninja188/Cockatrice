//! Issue #562: Mounts that use the creatures that saddled them: Caustic Bronco, Rambling Possum,
//! The Gitrog, Ravenous Ride, Calamity, Galloping Inferno and Fortune, Loyal Steed. The rows in
//! `card_rows/issue_562_mounts.ron` cover the rest of Caustic Bronco, and Rideable Mantis.
//!
//! Governing rules (CR 2026-11-06): 702.171b-c, 608.2d and 608.2h (choices and last known
//! information on resolution), 701.21a, 508.4 and 508.4a (a permanent put onto the battlefield
//! attacking), 511.2 and 603.7b (end of combat delayed triggers), 400.7 and 111.8.
use super::helpers::*;
use super::issue_562_saddle_record::{
    advance_to_declare_attackers, bears, move_to_graveyard, new_engine, pt, saddle,
};
use crate::helpers::ScenarioCommandExt;
use tricerules_core::state::CombatDefenderTarget;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChoiceKind, ResolutionChoiceRequired, RuledCommand, SubmitResolutionChoice,
    TargetRefKind,
};

/// A hand choice's prompt goes only to its chooser, so read the parked one.
fn private_choice(engine: &GameEngine) -> Option<ResolutionChoiceRequired> {
    let presentation = &engine.state.pending_resolution.as_ref()?.presentation;
    Some(ResolutionChoiceRequired {
        choice_kind: presentation.choice_kind as i32,
        candidate_object_ids: presentation.candidates.clone(),
        min: presentation.min,
        max: presentation.max,
        prompt_text: presentation.prompt.clone(),
        ..Default::default()
    })
}

/// Both players pass until something must be chosen or the stack is empty.
fn settle(engine: &mut GameEngine) -> Option<ResolutionChoiceRequired> {
    answer_trigger_order_in_engine_order(engine);
    while !engine.state.stack.is_empty() && engine.state.pending_resolution.is_none() {
        let actor = engine.state.priority_player_id();
        let batch = engine
            .apply_scenario_command(actor, &pass())
            .expect("pass priority");
        if let Some(choice) = find_resolution_choice(&batch) {
            return Some(choice);
        }
        answer_trigger_order_in_engine_order(engine);
    }
    private_choice(engine)
}

/// Answer the pending choice; returns the next one the same resolution asks, if any.
fn answer(engine: &mut GameEngine, chosen: &[u32]) -> Option<ResolutionChoiceRequired> {
    let batch = engine
        .apply_scenario_command(0, &submit_resolution_choice(chosen.to_vec()))
        .expect("a legal answer");
    find_resolution_choice(&batch).or_else(|| settle(engine))
}

fn sorted(mut ids: Vec<u32>) -> Vec<u32> {
    ids.sort_unstable();
    ids
}

fn attack(engine: &mut GameEngine, attacker: u32) {
    advance_to_declare_attackers(engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the Mount");
}

fn zone(engine: &GameEngine, object: u32) -> Zone {
    engine.state.objects[&object].zone
}

/// Give player 1 control of a permanent player 0 controls.
fn give_to_opponent(engine: &mut GameEngine, object: u32) {
    engine.state.players[0]
        .battlefield
        .retain(|other| *other != object);
    engine.state.players[1].battlefield.push(object);
    let permanent = engine.state.objects.get_mut(&object).unwrap();
    permanent.controller = 1;
    permanent.base_controller = 1;
    engine.initial_response_batch();
}

// ---------------------------------------------------------------------------
// Caustic Bronco
// ---------------------------------------------------------------------------

#[test]
fn issue_562_caustic_bronco_uses_whether_it_was_saddled_as_it_left() {
    for (seed, was_saddled) in [(562_100, false), (562_101, true)] {
        let mut engine = new_engine(seed, &["caustic_bronco"]);
        let bronco = relocate_to_battlefield(&mut engine, 0, "caustic_bronco", false);
        let saddlers = bears(&mut engine, 2);
        inject_library_card(&mut engine, 0, "forest");
        let revealed = inject_library_card(&mut engine, 0, "divination");
        let library = &mut engine.state.players[0].library;
        library.retain(|card| *card != revealed);
        library.insert(0, revealed);
        if was_saddled {
            saddle(&mut engine, bronco, &saddlers);
        }
        attack(&mut engine, bronco);
        move_to_graveyard(&mut engine, "Caustic Bronco");
        assert_eq!(settle(&mut engine), None);
        assert_eq!(zone(&engine, revealed), Zone::Hand);
        let life = [engine.state.players[0].life, engine.state.players[1].life];
        assert_eq!(life, if was_saddled { [20, 17] } else { [17, 20] });
    }
}

#[test]
fn issue_562_caustic_bronco_with_an_empty_library_costs_nobody_life() {
    let mut engine = new_engine(562_102, &["caustic_bronco"]);
    let bronco = relocate_to_battlefield(&mut engine, 0, "caustic_bronco", false);
    engine.state.players[0].library.clear();
    attack(&mut engine, bronco);
    assert_eq!(settle(&mut engine), None);
    assert_eq!(
        [engine.state.players[0].life, engine.state.players[1].life],
        [20, 20]
    );
}

// ---------------------------------------------------------------------------
// Rambling Possum
// ---------------------------------------------------------------------------

#[test]
fn issue_562_rambling_possum_returns_any_number_of_its_saddlers_to_their_owners() {
    let mut engine = new_engine(562_110, &["rambling_possum"]);
    let possum = relocate_to_battlefield(&mut engine, 0, "rambling_possum", false);
    let own = bears(&mut engine, 2);
    let borrowed = inject_creature_under_foreign_control(&mut engine, 1, 0, "grizzly_bears");
    let bystander = bears(&mut engine, 1)[0];
    let saddlers = [own[0], own[1], borrowed];
    saddle(&mut engine, possum, &saddlers);
    // It saddled the Possum, whoever controls it now.
    give_to_opponent(&mut engine, own[1]);
    attack(&mut engine, possum);
    let choice = settle(&mut engine).expect("the untargeted choice on resolution");
    assert_eq!(choice.choice_kind, ChoiceKind::PermanentObjects as i32);
    assert_eq!((choice.min, choice.max), (0, 3));
    assert_eq!(
        sorted(choice.candidate_object_ids),
        sorted(saddlers.to_vec())
    );
    assert_eq!(
        choice.prompt_text,
        "Choose 0–3 creatures that saddled it this turn."
    );
    assert_eq!(pt(&engine, possum), (Some(4), Some(5)), "it already grew");
    assert!(engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![bystander]))
        .is_err());
    assert_eq!(answer(&mut engine, &[own[1], borrowed]), None);
    assert!(engine.state.players[0].hand.contains(&own[1]));
    assert!(engine.state.players[1].hand.contains(&borrowed));
    assert_eq!(zone(&engine, own[0]), Zone::Battlefield);
}

#[test]
fn issue_562_rambling_possum_may_return_none_and_ignores_an_unsaddled_attack() {
    let mut engine = new_engine(562_111, &["rambling_possum"]);
    let possum = relocate_to_battlefield(&mut engine, 0, "rambling_possum", false);
    let saddlers = bears(&mut engine, 1);
    saddle(&mut engine, possum, &saddlers);
    attack(&mut engine, possum);
    settle(&mut engine).expect("a choice of its one saddler");
    assert_eq!(answer(&mut engine, &[]), None);
    assert_eq!(zone(&engine, saddlers[0]), Zone::Battlefield);
    assert_eq!(pt(&engine, possum), (Some(4), Some(5)));

    let mut engine = new_engine(562_112, &["rambling_possum"]);
    let possum = relocate_to_battlefield(&mut engine, 0, "rambling_possum", false);
    attack(&mut engine, possum);
    assert!(engine.state.stack.is_empty() && engine.state.staged_trigger_groups.is_empty());
    assert_eq!(pt(&engine, possum), (Some(3), Some(3)));
}

// ---------------------------------------------------------------------------
// The Gitrog, Ravenous Ride
// ---------------------------------------------------------------------------

const GITROG: &str = "the_gitrog,_ravenous_ride";

/// Saddle The Gitrog, connect with it, and stop as its trigger offers the sacrifice.
fn gitrog_connects(
    engine: &mut GameEngine,
    saddlers: &[u32],
    before_damage: impl FnOnce(&mut GameEngine),
) -> Option<ResolutionChoiceRequired> {
    let gitrog = relocate_to_battlefield(engine, 0, GITROG, false);
    saddle(engine, gitrog, saddlers);
    attack(engine, gitrog);
    before_damage(engine);
    for _ in 0..8 {
        if !engine.state.stack.is_empty() {
            return settle(engine);
        }
        pass_priority_round(engine);
    }
    panic!("The Gitrog never dealt combat damage");
}

#[test]
fn issue_562_the_gitrog_draws_and_puts_lands_equal_to_the_sacrificed_creatures_last_power() {
    let mut engine = new_engine(562_120, &[GITROG]);
    let saddlers = bears(&mut engine, 2);
    let bystander = bears(&mut engine, 1)[0];
    // X is its power as it last existed on the battlefield: 2 plus this counter.
    engine
        .state
        .objects
        .get_mut(&saddlers[0])
        .unwrap()
        .set_counter(tricerules_cards::CounterKind::PlusOnePlusOne, 1);
    let choice = gitrog_connects(&mut engine, &saddlers, |_| {}).expect("may sacrifice");
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(
        sorted(choice.candidate_object_ids),
        sorted(saddlers.clone())
    );
    assert!(choice.prompt_text.contains("that saddled it this turn"));
    assert!(engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![bystander]))
        .is_err());

    let hand = engine.state.players[0].hand.len();
    let lands = answer(&mut engine, &[saddlers[0]]).expect("the land choice");
    assert_eq!(zone(&engine, saddlers[0]), Zone::Graveyard);
    assert_eq!(engine.state.players[0].hand.len(), hand + 3);
    assert_eq!((lands.min, lands.max), (0, 3), "up to X lands");
    let entering = lands.candidate_object_ids[..2].to_vec();
    let order = answer(&mut engine, &entering).expect("CR 613.7m: their timestamp order");
    assert_eq!(order.choice_kind, ChoiceKind::SimultaneousEntryOrder as i32);
    assert_eq!(answer(&mut engine, &entering), None);
    for land in entering {
        assert_eq!(zone(&engine, land), Zone::Battlefield);
        assert!(engine.state.objects[&land].tapped);
    }
    assert_eq!(zone(&engine, bystander), Zone::Battlefield);
}

#[test]
fn issue_562_the_gitrog_does_nothing_more_when_declined_or_when_x_is_zero() {
    for (seed, powerless) in [(562_121, false), (562_122, true)] {
        let mut engine = new_engine(seed, &[GITROG]);
        let bear = bears(&mut engine, 1)[0];
        let thopter = inject_permanent_on_battlefield(&mut engine, 0, "ornithopter");
        gitrog_connects(&mut engine, &[bear, thopter], |_| {}).expect("may sacrifice");
        let hand = engine.state.players[0].hand.len();
        let sacrificed: &[u32] = if powerless { &[thopter] } else { &[] };
        assert_eq!(answer(&mut engine, sacrificed), None, "no land choice");
        assert_eq!(engine.state.players[0].hand.len(), hand);
        assert_eq!(zone(&engine, bear), Zone::Battlefield);
        assert_eq!(zone(&engine, thopter) == Zone::Graveyard, powerless);
    }
}

#[test]
fn issue_562_the_gitrog_offers_only_saddlers_you_still_control() {
    let mut engine = new_engine(562_123, &[GITROG]);
    let saddler = bears(&mut engine, 1)[0];
    bears(&mut engine, 1);
    // CR 701.21a: you can't sacrifice a permanent you don't control.
    let offered = gitrog_connects(&mut engine, &[saddler], |engine| {
        give_to_opponent(engine, saddler);
    });
    assert_eq!(offered, None);
    assert_eq!(zone(&engine, saddler), Zone::Battlefield);
}

// ---------------------------------------------------------------------------
// Calamity, Galloping Inferno
// ---------------------------------------------------------------------------

const CALAMITY: &str = "calamity,_galloping_inferno";

/// Answer an attack-recipient prompt with the player or permanent `recipient`.
fn attack_recipient(
    engine: &mut GameEngine,
    prompt: &ResolutionChoiceRequired,
    kind: TargetRefKind,
    recipient: u32,
) -> Option<ResolutionChoiceRequired> {
    assert_eq!(
        prompt.choice_kind,
        ChoiceKind::AttackingTokenDefender as i32
    );
    let option = *prompt
        .combat_defender_options
        .iter()
        .find(|option| {
            option.defender.as_ref().is_some_and(|defender| {
                defender.kind == kind as i32 && defender.object_id == recipient
            })
        })
        .expect("a legal recipient");
    let command = RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            chosen_combat_defender: Some(option),
            ..Default::default()
        })),
    };
    let batch = engine
        .apply_scenario_command(0, &command)
        .expect("choose the recipient");
    find_resolution_choice(&batch).or_else(|| settle(engine))
}

fn tokens(engine: &GameEngine) -> Vec<u32> {
    engine.state.players[0]
        .battlefield
        .iter()
        .copied()
        .filter(|object| engine.state.objects[object].is_token())
        .collect()
}

fn attacked_by(engine: &GameEngine, attacker: u32) -> Option<CombatDefenderTarget> {
    let combat = engine.state.combat.as_ref()?;
    combat
        .attack_assignments
        .get(&attacker)
        .map(|assignment| assignment.defender)
}

#[test]
fn issue_562_calamity_copies_a_nonlegendary_saddler_twice_each_with_its_own_recipient() {
    let mut engine = new_engine(562_130, &[CALAMITY, "kolodin,_triumph_caster"]);
    let calamity = relocate_to_battlefield(&mut engine, 0, CALAMITY, false);
    let legend = relocate_to_battlefield(&mut engine, 0, "kolodin,_triumph_caster", false);
    let bear = bears(&mut engine, 1)[0];
    let lions = inject_permanent_on_battlefield(&mut engine, 0, "savannah_lions");
    let walker = inject_permanent_on_battlefield(&mut engine, 1, "jace_beleren");
    engine
        .state
        .objects
        .get_mut(&walker)
        .unwrap()
        .set_counter(tricerules_cards::CounterKind::Loyalty, 5);
    saddle(&mut engine, calamity, &[legend, bear, lions]);
    advance_to_declare_attackers(&mut engine);
    let options = engine.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .clone();
    let assignment = options
        .into_iter()
        .find(|option| {
            option.attacker_object_id == calamity
                && option.defender.as_ref().unwrap().kind == TargetRefKind::Player as i32
        })
        .unwrap();
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DeclareAttackers(
                    tricerules_proto::ruled::v1::DeclareAttackers {
                        assignments: vec![assignment],
                    },
                )),
            },
        )
        .expect("Calamity attacks the player");

    let first = settle(&mut engine).expect("the first copy's source");
    assert_eq!((first.min, first.max), (1, 1), "the choice isn't optional");
    assert_eq!(
        sorted(first.candidate_object_ids),
        sorted(vec![bear, lions]),
        "the legendary saddler can't be chosen"
    );
    let recipient = answer(&mut engine, &[bear]).expect("the first copy's recipient");
    let second = attack_recipient(&mut engine, &recipient, TargetRefKind::Permanent, walker)
        .expect("the process repeats once");
    let created = tokens(&engine);
    let [first_token] = created[..] else {
        panic!("one token so far: {created:?}");
    };
    // 2024-04-12 ruling: the same creature may be chosen again.
    assert_eq!(
        sorted(second.candidate_object_ids),
        sorted(vec![bear, lions])
    );
    let recipient = answer(&mut engine, &[bear]).expect("the second copy's recipient");
    assert_eq!(
        attack_recipient(&mut engine, &recipient, TargetRefKind::Player, 1),
        None,
        "it repeats only once"
    );

    let created = tokens(&engine);
    assert_eq!(created.len(), 2);
    for &token in &created {
        assert!(engine.state.objects[&token].tapped);
        assert_eq!(pt(&engine, token), (Some(2), Some(2)));
    }
    let second_token = *created.iter().find(|id| **id != first_token).unwrap();
    assert!(matches!(
        attacked_by(&engine, first_token),
        Some(CombatDefenderTarget::Permanent(permanent)) if permanent.object_id == walker
    ));
    assert_eq!(
        attacked_by(&engine, second_token),
        Some(CombatDefenderTarget::Player(1))
    );
    // Never declared as attackers (2024-04-12 ruling).
    assert_eq!(
        engine.state.turn_history.current.declared_attackers.len(),
        1
    );

    for _ in 0..12 {
        if engine.state.turn_step == TurnStep::EndStep {
            break;
        }
        pass_priority_round(&mut engine);
    }
    assert_eq!(settle(&mut engine), None);
    assert!(tokens(&engine).is_empty(), "sacrificed at the end step");
    assert_eq!(zone(&engine, bear), Zone::Battlefield);
}

#[test]
fn issue_562_calamity_makes_nothing_when_only_legendary_creatures_saddled_it() {
    let mut engine = new_engine(562_131, &[CALAMITY, "kolodin,_triumph_caster"]);
    let calamity = relocate_to_battlefield(&mut engine, 0, CALAMITY, false);
    let legend = relocate_to_battlefield(&mut engine, 0, "kolodin,_triumph_caster", false);
    bears(&mut engine, 1);
    saddle(&mut engine, calamity, &[legend]);
    attack(&mut engine, calamity);
    assert_eq!(settle(&mut engine), None);
    assert!(tokens(&engine).is_empty());
}

#[test]
fn issue_562_a_copy_that_is_not_a_creature_enters_tapped_but_never_attacks() {
    // Kolodin makes the entering Vehicle a creature, so it can saddle Calamity. The copy has only
    // its copiable values (CR 707.2), so it isn't a creature (CR 508.4a).
    let mut engine = new_engine(
        562_132,
        &[CALAMITY, "kolodin,_triumph_caster", "sleek_schooner"],
    );
    let calamity = relocate_to_battlefield(&mut engine, 0, CALAMITY, false);
    move_ready_to_battlefield(&mut engine, 0, "kolodin,_triumph_caster");
    let schooner = move_ready_to_battlefield(&mut engine, 0, "sleek_schooner");
    settle(&mut engine);
    saddle(&mut engine, calamity, &[schooner]);
    attack(&mut engine, calamity);
    assert_eq!(settle(&mut engine), None);
    let created = tokens(&engine);
    assert_eq!(created.len(), 2);
    for token in created {
        assert!(engine.state.objects[&token].tapped);
        assert_eq!(attacked_by(&engine, token), None);
    }
}

#[test]
fn issue_562_a_token_whose_chosen_recipient_leaves_before_it_enters_does_not_attack() {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        562_133,
        &[0, 1, 2],
        20,
        Some(vec![
            deck_with("plains", &[CALAMITY]),
            deck_with("forest", &[]),
            deck_with("forest", &[]),
        ]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    let calamity = relocate_to_battlefield(&mut engine, 0, CALAMITY, false);
    // Its copy asks for a color as it enters, after the recipient was chosen.
    let mare = inject_permanent_on_battlefield(&mut engine, 0, "diamond_mare");
    engine
        .apply_scenario_command(
            0,
            &super::issue_562_saddle_record::activate_keyword(
                &engine,
                calamity,
                tricerules_cards::ActivatedKeyword::Saddle,
                &[mare],
            ),
        )
        .expect("saddle Calamity");
    settle(&mut engine);
    advance_to_declare_attackers(&mut engine);
    let assignment = engine.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .iter()
        .find(|option| option.attacker_object_id == calamity && option.defending_player_id == 1)
        .cloned()
        .unwrap();
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DeclareAttackers(
                    tricerules_proto::ruled::v1::DeclareAttackers {
                        assignments: vec![assignment],
                    },
                )),
            },
        )
        .expect("attack player 1");
    let recipient = settle(&mut engine).expect("the first copy's recipient");
    let color = attack_recipient(&mut engine, &recipient, TargetRefKind::Player, 2)
        .expect("a color as the copy enters");
    assert_ne!(color.choice_kind, ChoiceKind::AttackingTokenDefender as i32);
    engine
        .apply_scenario_command(2, &concede())
        .expect("player 2 leaves the game");
    engine
        .apply_scenario_command(0, &select_resolution_branch(0))
        .expect("choose the color");
    let created = tokens(&engine);
    assert_eq!(created.len(), 1, "the second copy is asking for its color");
    assert!(engine.state.objects[&created[0]].tapped);
    assert_eq!(attacked_by(&engine, created[0]), None);
}

// ---------------------------------------------------------------------------
// Fortune, Loyal Steed
// ---------------------------------------------------------------------------

const FORTUNE: &str = "fortune,_loyal_steed";

/// Saddle Fortune, attack with it, and resolve the attack trigger.
fn fortune_attacks(engine: &mut GameEngine, saddlers: &[u32]) -> u32 {
    let fortune = relocate_to_battlefield(engine, 0, FORTUNE, false);
    saddle(engine, fortune, saddlers);
    attack(engine, fortune);
    assert_eq!(settle(engine), None);
    assert_eq!(engine.state.active_event_observers.len(), 1);
    fortune
}

/// Pass to the end of combat step and stop at the delayed trigger's choice.
fn end_combat(engine: &mut GameEngine) -> Option<ResolutionChoiceRequired> {
    for _ in 0..8 {
        if engine.state.turn_step == TurnStep::EndCombat {
            assert_eq!(
                engine.state.stack.len(),
                1,
                "it triggered as the step began"
            );
            assert!(engine.state.active_event_observers.is_empty());
            return settle(engine);
        }
        assert!(engine.state.stack.is_empty(), "not before end of combat");
        pass_priority_round(engine);
    }
    panic!("combat did not end");
}

#[test]
fn issue_562_fortune_blinks_itself_and_one_saddler_at_end_of_combat() {
    let mut engine = new_engine(562_140, &[FORTUNE]);
    let own = bears(&mut engine, 1)[0];
    let borrowed = inject_creature_under_foreign_control(&mut engine, 1, 0, "grizzly_bears");
    let bystander = bears(&mut engine, 1)[0];
    let fortune = fortune_attacks(&mut engine, &[own, borrowed]);
    assert_eq!(zone(&engine, fortune), Zone::Battlefield);
    let before = [fortune, borrowed].map(|object| generation_of(&engine, object));

    let choice = end_combat(&mut engine).expect("up to one saddler");
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(
        sorted(choice.candidate_object_ids),
        sorted(vec![own, borrowed])
    );
    assert!(engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![bystander]))
        .is_err());
    // Fortune's own enters trigger scries 2 once it is back.
    let scry = answer(&mut engine, &[borrowed]).expect("Fortune's scry");
    assert_eq!(scry.candidate_object_ids.len(), 2);
    for (object, old) in [fortune, borrowed].into_iter().zip(before) {
        assert_eq!(zone(&engine, object), Zone::Battlefield);
        assert!(!engine.state.objects[&object].tapped, "a new object");
        assert!(generation_of(&engine, object) > old);
    }
    assert_eq!(engine.state.objects[&fortune].controller, 0);
    assert_eq!(
        engine.state.objects[&borrowed].controller, 1,
        "returned under its owner's control"
    );
    assert!(engine.state.objects[&own].tapped, "not chosen");
}

#[test]
fn issue_562_fortunes_return_waits_for_a_choice_a_saddler_makes_as_it_enters() {
    let mut engine = new_engine(562_145, &[FORTUNE]);
    let mare = inject_permanent_on_battlefield(&mut engine, 0, "diamond_mare");
    let fortune = fortune_attacks(&mut engine, &[mare]);
    let before = [fortune, mare].map(|object| generation_of(&engine, object));
    end_combat(&mut engine).expect("up to one saddler");
    answer(&mut engine, &[mare]).expect("a color as Diamond Mare enters");
    engine
        .apply_scenario_command(0, &select_resolution_branch(0))
        .expect("choose the color");
    let order = settle(&mut engine).expect("CR 613.7m: their timestamp order");
    assert_eq!(order.choice_kind, ChoiceKind::SimultaneousEntryOrder as i32);
    answer(&mut engine, &[fortune, mare]).expect("Fortune's scry, once both have returned");
    for (object, old) in [fortune, mare].into_iter().zip(before) {
        assert_eq!(zone(&engine, object), Zone::Battlefield);
        assert!(generation_of(&engine, object) > old);
    }
}

#[test]
fn issue_562_fortune_may_blink_alone() {
    let mut engine = new_engine(562_141, &[FORTUNE]);
    let bear = bears(&mut engine, 1)[0];
    let fortune = fortune_attacks(&mut engine, &[bear]);
    let before = [fortune, bear].map(|object| generation_of(&engine, object));
    end_combat(&mut engine).expect("up to one saddler");
    answer(&mut engine, &[]).expect("Fortune's scry");
    assert!(generation_of(&engine, fortune) > before[0]);
    assert_eq!(generation_of(&engine, bear), before[1]);
}

#[test]
fn issue_562_fortunes_delayed_trigger_blinks_the_saddler_after_fortune_died() {
    let mut engine = new_engine(562_142, &[FORTUNE]);
    let bear = bears(&mut engine, 1)[0];
    let fortune = fortune_attacks(&mut engine, &[bear]);
    let before = generation_of(&engine, bear);
    move_to_graveyard(&mut engine, "Fortune, Loyal Steed");
    end_combat(&mut engine).expect("the 2024-04-12 ruling: it still happens");
    assert_eq!(answer(&mut engine, &[bear]), None);
    assert_eq!(zone(&engine, fortune), Zone::Graveyard);
    assert_eq!(zone(&engine, bear), Zone::Battlefield);
    assert!(generation_of(&engine, bear) > before);
}

#[test]
fn issue_562_a_token_fortune_exiles_does_not_return() {
    let mut engine = new_engine(562_143, &[FORTUNE]);
    let warrior = inject_permanent_on_battlefield(&mut engine, 0, "warrior_r_1_1");
    let fortune = fortune_attacks(&mut engine, &[warrior]);
    end_combat(&mut engine).expect("up to one saddler");
    answer(&mut engine, &[warrior]).expect("Fortune's scry");
    assert_eq!(zone(&engine, fortune), Zone::Battlefield);
    assert!(battlefield_token_oids(&engine, 0, "warrior_r_1_1").is_empty());
}

#[test]
fn issue_562_end_of_combat_begins_however_combat_was_skipped() {
    // The delayed trigger waits for the next end of combat step (CR 603.7b), so ending the first
    // combat early leaves it to a later combat that never has an attack.
    for (seed, declares) in [(562_144, true), (562_145, false)] {
        let mut engine = new_engine(seed, &[FORTUNE]);
        let bear = bears(&mut engine, 1)[0];
        let ready = bears(&mut engine, 1)[0];
        let fortune = fortune_attacks(&mut engine, &[bear]);
        engine.state.combat = None;
        engine.state.turn_step = TurnStep::BeginCombat;
        engine.state.objects.get_mut(&ready).unwrap().tapped = !declares;
        pass_priority_round(&mut engine);
        if declares {
            assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
            engine
                .apply_scenario_command(0, &declare_attackers(vec![]))
                .expect("declare no attackers");
        }
        let before = generation_of(&engine, fortune);
        end_combat(&mut engine).expect("up to one saddler");
        answer(&mut engine, &[]).expect("Fortune's scry");
        assert!(generation_of(&engine, fortune) > before);
    }
}
