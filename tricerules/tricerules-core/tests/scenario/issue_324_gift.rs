//! Issue #324 — Gift is an optional "choose an opponent" cast cost whose chosen player receives
//! the gift.
//!
//! CR 702.174a makes the gift cost "As an additional cost to cast this spell, you may choose an
//! opponent." CR 702.174b gives the gift from an instant or sorcery as it resolves and from a
//! permanent's "When this permanent enters, if its gift cost was paid" trigger. CR 702.174d-h
//! define the Food, card, tapped Fish and Treasure gifts, 702.174j puts a spell's gift before its
//! other effects, 702.174k defines "the gift was promised" and 702.174m adds targets only when it
//! was. The 2024-07-26 rulings: a spell that doesn't resolve gives no gift.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{EngineError, Zone};
use tricerules_proto::ruled::v1::{
    cast_cost_group_selection::SelectedObject, ruled_command::Cmd, ruled_event::Ev,
    CastCostOptionKind, ChooseTriggerTarget, RuledCommand,
};

fn new_game(seed: u64, players: &[i32]) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        None,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn promise_to(player: u32) -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index: 0,
        selected_object: Some(SelectedObject::PlayerId(player)),
        ..Default::default()
    }
}

fn cast(
    engine: &mut GameEngine,
    card_id: &str,
    targets: Vec<TargetRef>,
    gift: Option<u32>,
) -> Result<RuledEventBatch, EngineError> {
    let slot = hand_index_for_card(engine, 0, card_id);
    engine.apply_scenario_command(
        0,
        &cast_spell_with_cast_cost_groups(
            slot,
            targets,
            gift.into_iter().map(promise_to).collect(),
        ),
    )
}

fn life(engine: &GameEngine, player: usize) -> i32 {
    engine.state.players[player].life
}

fn choose_trigger_target(target: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(target),
        })),
    }
}

#[test]
fn legal_actions_offer_the_gift_to_each_current_opponent() {
    let mut engine = new_game(324_001, &[0, 1, 2]);
    inject_card_into_hand(&mut engine, 0, "blooming_blast");
    engine.state.players[0].mana_pool.ordinary_mut().red = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    let bears = inject_creature_on_battlefield(&mut engine, 2, "grizzly_bears");
    let batch = engine.initial_response_batch();
    let action = batch.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.card_name == "Blooming Blast")
        .expect("Blooming Blast cast action");
    let group = &action.cost_choices.as_ref().unwrap().cast_cost_groups[0];
    assert_eq!((group.min, group.max), (0, 1), "the gift is optional");
    let option = &group.options[0];
    assert_eq!(option.kind, CastCostOptionKind::Gift as i32);
    assert!(option.selectable);
    assert_eq!(
        option.valid_player_ids,
        [1, 2],
        "every opponent, never the caster"
    );
    assert_eq!(
        option.presentation.as_ref().unwrap().whole_oracle_lines(),
        [1]
    );

    cast(&mut engine, "blooming_blast", target_object(bears), Some(2))
        .expect("promise the gift to the second opponent");
    let receipt = &engine.state.stack.last().unwrap().cast_cost_receipts[0];
    assert_eq!(receipt.gift_recipient, Some(2));
}

#[test]
fn a_gift_must_name_a_current_opponent_and_a_rejected_cast_changes_nothing() {
    let mut engine = new_game(324_002, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "blooming_blast");
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine.state.players[0].mana_pool.ordinary_mut().red = 2;
    let hand_before = engine.state.players[0].hand.clone();

    let mut no_player = promise_to(1);
    no_player.selected_object = None;
    let slot = hand_index_for_card(&engine, 0, "blooming_blast");
    for (selection, why) in [
        (promise_to(0), "the caster is not an opponent"),
        (promise_to(7), "an unknown player"),
        (no_player, "a promise must name its opponent"),
    ] {
        assert!(
            engine
                .apply_scenario_command(
                    0,
                    &cast_spell_with_cast_cost_groups(slot, target_object(bears), vec![selection]),
                )
                .is_err(),
            "{why}"
        );
        assert!(engine.state.stack.is_empty());
        assert_eq!(engine.state.players[0].hand, hand_before);
        assert_eq!(engine.state.players[0].mana_pool.ordinary_mut().red, 2);
    }

    engine.state.players[1].has_lost = true;
    assert!(
        cast(&mut engine, "blooming_blast", target_object(bears), Some(1)).is_err(),
        "a player who has left the game can't be promised a gift"
    );
}

#[test]
fn blooming_blast_gives_the_treasure_before_dealing_both_damages() {
    let mut engine = new_game(324_003, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "blooming_blast");
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine.state.players[0].mana_pool.ordinary_mut().red = 2;
    cast(&mut engine, "blooming_blast", target_object(bears), Some(1)).expect("cast");

    let batch = pass_both_players_with_batch(&mut engine);
    let treasures = battlefield_token_oids(&engine, 1, "treasure");
    assert_eq!(
        treasures.len(),
        1,
        "the chosen opponent creates the Treasure"
    );
    assert!(battlefield_token_oids(&engine, 0, "treasure").is_empty());
    assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(
        life(&engine, 1),
        17,
        "3 damage to the creature's controller"
    );
    assert_eq!(life(&engine, 0), 20);

    let position = |matches: &dyn Fn(&Ev) -> bool| {
        batch
            .events
            .iter()
            .position(|event| event.ev.as_ref().is_some_and(matches))
            .expect("event published")
    };
    let token = position(&|ev| matches!(ev, Ev::TokenCreated(_)));
    let life_change = position(&|ev| matches!(ev, Ev::LifeChanged(_)));
    assert!(
        token < life_change,
        "CR 702.174j: the gift happens before the spell's other effects"
    );
}

#[test]
fn unpromised_blooming_blast_gives_nothing_and_skips_the_player_damage() {
    let mut engine = new_game(324_004, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "blooming_blast");
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine.state.players[0].mana_pool.ordinary_mut().red = 2;
    cast(&mut engine, "blooming_blast", target_object(bears), None).expect("cast");
    assert!(engine
        .state
        .stack
        .last()
        .unwrap()
        .cast_cost_receipts
        .is_empty());
    pass_both_players(&mut engine);

    assert!(battlefield_token_oids(&engine, 1, "treasure").is_empty());
    assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard);
    assert_eq!(life(&engine, 1), 20);
}

#[test]
fn a_gift_spell_that_does_not_resolve_gives_no_gift() {
    let mut engine = new_game(324_005, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "blooming_blast");
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine.state.players[0].mana_pool.ordinary_mut().red = 2;
    cast(&mut engine, "blooming_blast", target_object(bears), Some(1)).expect("cast");
    move_permanent_to_graveyard(&mut engine, 1, bears);
    pass_both_players(&mut engine);

    assert!(engine.state.stack.is_empty());
    assert!(
        battlefield_token_oids(&engine, 1, "treasure").is_empty(),
        "2024-07-26 ruling: with its only target gone the spell doesn't resolve and gives no gift"
    );
    assert_eq!(life(&engine, 1), 20);
}

#[test]
fn crumb_and_get_it_adds_indestructible_only_when_the_food_was_promised() {
    for (promised, seed) in [(true, 324_006), (false, 324_007)] {
        let mut engine = new_game(seed, &[0, 1]);
        inject_card_into_hand(&mut engine, 0, "crumb_and_get_it");
        let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        engine.state.players[0].mana_pool.ordinary_mut().white = 1;
        assert!(
            cast(
                &mut engine,
                "crumb_and_get_it",
                target_object(theirs),
                Some(1)
            )
            .is_err(),
            "the pump targets a creature you control"
        );
        cast(
            &mut engine,
            "crumb_and_get_it",
            target_object(bears),
            promised.then_some(1),
        )
        .expect("cast");
        pass_both_players(&mut engine);

        assert_eq!(engine.effective_power(bears), Some(4));
        assert_eq!(engine.effective_toughness(bears), Some(4));
        assert_eq!(
            engine.effective_has_keyword(bears, Keyword::Indestructible),
            promised
        );
        assert_eq!(
            battlefield_token_oids(&engine, 1, "food").len(),
            usize::from(promised)
        );
        assert!(battlefield_token_oids(&engine, 0, "food").is_empty());
    }
}

#[test]
fn nocturnal_hunger_costs_two_life_only_without_the_promise() {
    for (promised, seed) in [(true, 324_008), (false, 324_009)] {
        let mut engine = new_game(seed, &[0, 1]);
        inject_card_into_hand(&mut engine, 0, "nocturnal_hunger");
        let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        engine.state.players[0].mana_pool.ordinary_mut().black = 1;
        engine.state.players[0].mana_pool.ordinary_mut().colorless = 2;
        cast(
            &mut engine,
            "nocturnal_hunger",
            target_object(bears),
            promised.then_some(1),
        )
        .expect("cast");
        pass_both_players(&mut engine);

        assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard);
        assert_eq!(life(&engine, 0), if promised { 20 } else { 18 });
        assert_eq!(
            battlefield_token_oids(&engine, 1, "food").len(),
            usize::from(promised)
        );
    }
}

#[test]
fn into_the_flood_maw_reaches_noncreature_permanents_only_when_the_fish_is_promised() {
    let mut engine = new_game(324_010, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "into_the_flood_maw");
    let ring = inject_permanent_on_battlefield(&mut engine, 1, "sol_ring");
    let forest = inject_permanent_on_battlefield(&mut engine, 1, "forest");
    let mine = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
    for (target, gift, why) in [
        (
            ring,
            None,
            "CR 702.174m: the noncreature target needs the promise",
        ),
        (forest, Some(1), "never a land"),
        (mine, Some(1), "never your own permanent"),
    ] {
        assert!(
            cast(
                &mut engine,
                "into_the_flood_maw",
                target_object(target),
                gift
            )
            .is_err(),
            "{why}"
        );
        assert!(engine.state.stack.is_empty());
    }

    cast(
        &mut engine,
        "into_the_flood_maw",
        target_object(ring),
        Some(1),
    )
    .expect("cast");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&ring].zone, Zone::Hand);
    let fish = battlefield_token_oids(&engine, 1, "fish_u_1_1");
    let [fish] = fish.as_slice() else {
        panic!("expected one Fish, got {fish:?}");
    };
    assert!(
        engine.state.objects[fish].tapped,
        "the gifted Fish is tapped"
    );
}

#[test]
fn into_the_flood_maw_without_the_promise_returns_an_opposing_creature() {
    let mut engine = new_game(324_011, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "into_the_flood_maw");
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    engine.state.players[0].mana_pool.ordinary_mut().blue = 1;
    cast(
        &mut engine,
        "into_the_flood_maw",
        target_object(bears),
        None,
    )
    .expect("cast");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&bears].zone, Zone::Hand);
    assert!(battlefield_token_oids(&engine, 1, "fish_u_1_1").is_empty());
}

#[test]
fn scrapshooter_gives_a_card_and_destroys_an_opposing_artifact_when_promised() {
    let mut engine = new_game(324_012, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "scrapshooter");
    let ring = inject_permanent_on_battlefield(&mut engine, 1, "sol_ring");
    engine.state.players[0].mana_pool.ordinary_mut().green = 2;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    let opponent_hand = engine.state.players[1].hand.len();
    let caster_hand = engine.state.players[0].hand.len();
    cast(&mut engine, "scrapshooter", Vec::new(), Some(1)).expect("cast");
    pass_both_players(&mut engine);

    let shooter = battlefield_object_for_card(&engine, 0, "scrapshooter");
    assert!(engine.effective_has_keyword(shooter, Keyword::Reach));
    answer_trigger_order_in_engine_order(&mut engine);
    while !engine.state.pending_triggers.is_empty() {
        engine
            .apply_scenario_command(0, &choose_trigger_target(ring))
            .expect("target the opposing artifact");
    }
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(
        engine.state.players[1].hand.len(),
        opponent_hand + 1,
        "the chosen opponent draws the gifted card"
    );
    assert_eq!(engine.state.players[0].hand.len(), caster_hand - 1);
    assert_eq!(engine.state.objects[&ring].zone, Zone::Graveyard);
}

#[test]
fn unpromised_scrapshooter_has_neither_enters_trigger() {
    let mut engine = new_game(324_013, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "scrapshooter");
    let ring = inject_permanent_on_battlefield(&mut engine, 1, "sol_ring");
    engine.state.players[0].mana_pool.ordinary_mut().green = 2;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    let opponent_hand = engine.state.players[1].hand.len();
    cast(&mut engine, "scrapshooter", Vec::new(), None).expect("cast");
    pass_both_players(&mut engine);

    assert!(engine.state.stack.is_empty());
    assert!(engine.state.pending_triggers.is_empty());
    assert_eq!(engine.state.players[1].hand.len(), opponent_hand);
    assert_eq!(engine.state.objects[&ring].zone, Zone::Battlefield);
}

#[test]
fn scrapshooter_gift_still_reaches_the_opponent_after_it_leaves() {
    let mut engine = new_game(324_014, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "scrapshooter");
    engine.state.players[0].mana_pool.ordinary_mut().green = 2;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    let opponent_hand = engine.state.players[1].hand.len();
    cast(&mut engine, "scrapshooter", Vec::new(), Some(1)).expect("cast");
    pass_both_players(&mut engine);
    answer_trigger_order_in_engine_order(&mut engine);
    // Nothing for the destroy trigger to target, so only the gift trigger waits on the stack.
    assert_eq!(engine.state.stack.len(), 1);
    let shooter = battlefield_object_for_card(&engine, 0, "scrapshooter");
    move_permanent_to_graveyard(&mut engine, 0, shooter);
    resolve_entire_stack_two_player(&mut engine);

    assert_eq!(
        engine.state.players[1].hand.len(),
        opponent_hand + 1,
        "CR 603.4: the trigger reads the receipt of the incarnation that entered"
    );
}
