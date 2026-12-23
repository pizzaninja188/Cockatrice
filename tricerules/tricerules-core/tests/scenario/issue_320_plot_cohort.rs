//! Issue #320: the Plot cards whose text needed new engine support. `card_rows/plot.ron` covers
//! the rest, and `issue_320_plot.rs` covers plotting itself.
//!
//! Expected values come from the printed Oracle text and the 2024-04-12 rulings.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use super::issue_320_plot::{
    advance_to_player_main1, battlefield, cast_plotted, engine, exile_cast_action, plot,
    plot_actions,
};
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, ruled_event::Ev, ResolutionChoiceDecision};

const SHUFFLE: u32 = 0;
const DECLINE: u32 = 1;

fn cast_from_hand(e: &mut GameEngine, card: &str, targets: Vec<TargetRef>) -> u32 {
    let object = inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let index = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(index, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    object
}

/// Move every card in a player's hand to the graveyard without a discard event.
fn empty_hand(e: &mut GameEngine, player: usize) {
    for object in std::mem::take(&mut e.state.players[player].hand) {
        e.state.players[player].graveyard.push(object);
        e.state.objects.get_mut(&object).expect("hand card").zone = Zone::Graveyard;
    }
}

fn size(e: &GameEngine, object: u32) -> (Option<u32>, Option<u32>) {
    (e.effective_power(object), e.effective_toughness(object))
}

fn counters(e: &GameEngine, object: u32, kind: CounterKind) -> u32 {
    e.state.objects[&object].counter_count(kind)
}

fn candidates(e: &GameEngine) -> Vec<u32> {
    e.state
        .pending_resolution
        .as_ref()
        .expect("a pending choice")
        .presentation
        .candidates
        .clone()
}

/// Player 0's library, top card first.
fn library(e: &GameEngine) -> Vec<u32> {
    e.state.players[0].library.iter().copied().collect()
}

fn plot_cost(e: &mut GameEngine, object: u32) -> String {
    plot_actions(e, 0)
        .into_iter()
        .find(|action| action.object_id == object)
        .expect("a plot action")
        .mana_cost
}

#[test]
fn issue_320_doc_aurlock_reduces_only_the_generic_part_of_its_controllers_plot_costs() {
    let mut e = engine(320_101);
    let djinn = inject_card_into_hand(&mut e, 0, "djinn_of_fools_fall");
    let ruckus = inject_card_into_hand(&mut e, 0, "demonic_ruckus");
    battlefield(&mut e, 1, "doc_aurlock,_grizzled_genius");
    assert_eq!(plot_cost(&mut e, djinn), "{3}{U}", "an opponent's Doc");

    battlefield(&mut e, 0, "doc_aurlock,_grizzled_genius");
    assert_eq!(plot_cost(&mut e, djinn), "{1}{U}");
    assert_eq!(plot_cost(&mut e, ruckus), "{R}", "colored mana stays");

    // One mana short of the reduced cost, then exactly the reduced cost.
    let blue = ManaGift {
        u: 1,
        ..Default::default()
    };
    give_mana(&mut e, 0, blue);
    plot(&mut e, djinn).expect_err("{U} does not pay {1}{U}");
    assert_eq!(e.state.objects[&djinn].zone, Zone::Hand);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    plot(&mut e, djinn).expect("plot for {1}{U}");
    assert_eq!(e.state.objects[&djinn].zone, Zone::Exile);
    assert!(e.state.players[0].mana_pool.is_empty());
}

#[test]
fn issue_320_doc_aurlock_reduces_spells_cast_from_graveyard_and_exile_but_not_hand() {
    // Slickshot Lockpicker gives Divination ({2}{U}) flashback for its mana cost.
    let mut e = engine(320_102);
    battlefield(&mut e, 0, "doc_aurlock,_grizzled_genius");
    let divination = inject_graveyard_card(&mut e, 0, "divination");
    let in_hand = inject_card_into_hand(&mut e, 0, "divination");
    cast_from_hand(&mut e, "slickshot_lockpicker", Vec::new());
    pass_priority_round(&mut e);
    e.apply_scenario_command(0, &choose_trigger_targets(target_object(divination)))
        .expect("target the graveyard Divination");
    resolve_entire_stack_two_player(&mut e);
    e.state.players[0].mana_pool.clear();

    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let index = e.state.players[0]
        .hand
        .iter()
        .position(|object| *object == in_hand)
        .expect("Divination in hand");
    e.apply_scenario_command(0, &cast_spell(index, Vec::new()))
        .expect_err("the hand cast still costs {2}{U}");
    let action = exile_cast_action(&mut e, 0, divination).expect("flashback is offered");
    assert_eq!(
        (action.cost.as_str(), action.generic_cost_reduction),
        ("{2}{U}", 2)
    );
    let hand = e.state.players[0].hand.len();
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                source: Some(graveyard_cast_source(
                    divination,
                    action.zone_change_generation,
                )),
                cast_method: action.cast_method,
                casting_permission_id: action.casting_permission_id,
                ..Default::default()
            })),
        },
    )
    .expect("flashback Divination for {U}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand + 2);
    assert_eq!(e.state.objects[&divination].zone, Zone::Exile);

    // Irascible Wolverine lets its controller play the exiled top card this turn.
    let mut e = engine(320_103);
    battlefield(&mut e, 0, "doc_aurlock,_grizzled_genius");
    let top = put_on_library_top(&mut e, 0, "divination");
    cast_from_hand(&mut e, "irascible_wolverine", Vec::new());
    resolve_entire_stack_two_player(&mut e);
    let action = exile_cast_action(&mut e, 0, top).expect("the exiled card is castable");
    assert_eq!(
        (action.cost.as_str(), action.generic_cost_reduction),
        ("{2}{U}", 2)
    );
}

#[test]
fn issue_320_freestrider_commando_gets_counters_only_when_no_mana_was_spent() {
    let mut e = engine(320_104);
    let paid = cast_from_hand(&mut e, "freestrider_commando", Vec::new());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(size(&e, paid), (Some(3), Some(3)), "cast for {{2}}{{G}}");

    // The mana that paid the plot cost was not spent to cast the spell.
    let mut e = engine(320_105);
    let plotted = inject_card_into_hand(&mut e, 0, "freestrider_commando");
    grant_pool(&mut e, 0);
    plot(&mut e, plotted).expect("plot Freestrider Commando");
    advance_to_player_main1(&mut e, 1);
    advance_to_player_main1(&mut e, 0);
    cast_plotted(&mut e, plotted, Vec::new());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(counters(&e, plotted, CounterKind::PlusOnePlusOne), 2);
    assert_eq!(size(&e, plotted), (Some(5), Some(5)));

    // Returned to the battlefield, it was not cast at all.
    let mut e = engine(320_106);
    let returned = inject_graveyard_card(&mut e, 0, "freestrider_commando");
    cast_from_hand(&mut e, "zombify", target_object(returned));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(size(&e, returned), (Some(5), Some(5)));
}

#[test]
fn issue_320_dust_animus_needs_five_untapped_lands_for_both_kinds_of_counter() {
    for (untapped, doubled, plus_one, lifelink) in
        [(4, false, 0, 0), (5, false, 2, 1), (5, true, 4, 2)]
    {
        let mut e = engine(320_107);
        for _ in 0..untapped {
            inject_permanent_on_battlefield(&mut e, 0, "plains");
        }
        let tapped = inject_permanent_on_battlefield(&mut e, 0, "plains");
        e.state.objects.get_mut(&tapped).expect("land").tapped = true;
        inject_permanent_on_battlefield(&mut e, 1, "plains");
        if doubled {
            inject_permanent_on_battlefield(&mut e, 0, "doubling_season");
        }
        let animus = cast_from_hand(&mut e, "dust_animus", Vec::new());
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (
                counters(&e, animus, CounterKind::PlusOnePlusOne),
                counters(&e, animus, CounterKind::Keyword(Keyword::Lifelink)),
                e.effective_has_keyword(animus, Keyword::Lifelink),
            ),
            (plus_one, lifelink, lifelink > 0),
            "{untapped} untapped lands, doubled: {doubled}"
        );
        assert_eq!(size(&e, animus), (Some(2 + plus_one), Some(3 + plus_one)));
        assert!(e.effective_has_keyword(animus, Keyword::Flying));
    }
}

#[test]
fn issue_320_visage_bandit_copies_only_your_creature_and_stays_a_shapeshifter_rogue() {
    let mut e = engine(320_108);
    let angel = battlefield(&mut e, 0, "serra_angel");
    let theirs = battlefield(&mut e, 1, "grizzly_bears");
    let bandit = cast_from_hand(&mut e, "visage_bandit", Vec::new());
    pass_priority_round(&mut e);
    assert_eq!(candidates(&e), [angel]);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![theirs]))
        .expect_err("an opponent's creature");
    e.apply_scenario_command(0, &submit_resolution_choice(vec![angel]))
        .expect("copy Serra Angel");
    resolve_entire_stack_two_player(&mut e);
    let copy = e.characteristics(bandit).expect("copy");
    assert_eq!(copy.types, ["Creature", "Angel", "Shapeshifter", "Rogue"]);
    assert_eq!(size(&e, bandit), (Some(4), Some(4)));
    assert!(copy.keywords.contains(&Keyword::Flying));

    // The added types are copiable, so a second copy keeps them.
    let second = cast_from_hand(&mut e, "clone", Vec::new());
    pass_priority_round(&mut e);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![bandit]))
        .expect("Clone copies the copy");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.characteristics(second).expect("second copy").types,
        ["Creature", "Angel", "Shapeshifter", "Rogue"]
    );

    let mut e = engine(320_109);
    battlefield(&mut e, 0, "serra_angel");
    let bandit = cast_from_hand(&mut e, "visage_bandit", Vec::new());
    pass_priority_round(&mut e);
    e.apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
        .expect("copy nothing");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(size(&e, bandit), (Some(2), Some(2)));

    // With no creature of your own there is nothing to choose.
    let mut e = engine(320_110);
    battlefield(&mut e, 1, "grizzly_bears");
    let bandit = cast_from_hand(&mut e, "visage_bandit", Vec::new());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(size(&e, bandit), (Some(2), Some(2)));
}

#[test]
fn issue_320_created_tokens_take_their_size_from_the_resolving_effect() {
    // Outlaw Stitcher: two counters for each spell cast this turn other than the first.
    for (earlier_spells, expected) in [(0, 2), (1, 4), (2, 6)] {
        let mut e = engine(320_111);
        for _ in 0..earlier_spells {
            cast_from_hand(&mut e, "lightning_bolt", target_player(1));
            resolve_entire_stack_two_player(&mut e);
        }
        let older = battlefield(&mut e, 0, "grizzly_bears");
        cast_from_hand(&mut e, "outlaw_stitcher", Vec::new());
        resolve_entire_stack_two_player(&mut e);
        let tokens = battlefield_token_oids(&e, 0, "zombie_rogue_ub_2_2");
        let [token] = tokens.as_slice() else {
            panic!("one token: {tokens:?}");
        };
        assert_eq!(size(&e, *token), (Some(expected), Some(expected)));
        assert_eq!(size(&e, older), (Some(2), Some(2)), "only that token");
    }

    // Tumbleweed Rising: the greatest power among creatures you control, fixed on resolution.
    let mut e = engine(320_112);
    let angel = battlefield(&mut e, 0, "serra_angel");
    battlefield(&mut e, 0, "grizzly_bears");
    battlefield(&mut e, 1, "railway_brawler");
    cast_from_hand(&mut e, "tumbleweed_rising", Vec::new());
    resolve_entire_stack_two_player(&mut e);
    let tokens = battlefield_token_oids(&e, 0, "elemental_g_x_x");
    let [token] = tokens.as_slice() else {
        panic!("one token: {tokens:?}");
    };
    assert_eq!(size(&e, *token), (Some(4), Some(4)));
    move_permanent_to_graveyard(&mut e, 0, angel);
    assert_eq!(size(&e, *token), (Some(4), Some(4)), "X does not change");
}

#[test]
fn issue_320_railway_brawler_uses_last_known_power_and_never_a_new_object() {
    let mut e = engine(320_113);
    battlefield(&mut e, 0, "railway_brawler");
    let bear = cast_from_hand(&mut e, "grizzly_bears", Vec::new());
    pass_priority_round(&mut e);
    move_permanent_to_graveyard(&mut e, 0, bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(counters(&e, bear, CounterKind::PlusOnePlusOne), 0);
}

#[test]
fn issue_320_pillage_the_bog_looks_at_twice_your_lands() {
    let mut e = engine(320_114);
    for player in [0, 0, 1] {
        inject_permanent_on_battlefield(&mut e, player, "forest");
    }
    let looked = library(&e)[..4].to_vec();
    let below = e.state.players[0].library[4];
    let size_before = e.state.players[0].library.len();
    cast_from_hand(&mut e, "pillage_the_bog", Vec::new());
    pass_priority_round(&mut e);
    assert_eq!(candidates(&e), looked);
    e.apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
        .expect_err("one card must be taken");
    e.apply_scenario_command(0, &submit_resolution_choice(vec![looked[2]]))
        .expect("take the third card");
    assert!(e.state.players[0].hand.contains(&looked[2]));
    assert_eq!(library(&e).len(), size_before - 1);
    assert_eq!(e.state.players[0].library[0], below);
    let mut bottom = library(&e)[size_before - 4..].to_vec();
    let mut rest = vec![looked[0], looked[1], looked[3]];
    bottom.sort_unstable();
    rest.sort_unstable();
    assert_eq!(bottom, rest);

    let mut e = engine(320_115);
    let before = library(&e);
    let hand = e.state.players[0].hand.len();
    cast_from_hand(&mut e, "pillage_the_bog", Vec::new());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(library(&e), before, "no lands, no look");
    assert_eq!(e.state.players[0].hand.len(), hand);
}

#[test]
fn issue_320_pitiless_carnage_sacrifices_any_number_and_draws_that_many() {
    for chosen in 0..=3 {
        let mut e = engine(320_116);
        let mine = [
            battlefield(&mut e, 0, "grizzly_bears"),
            inject_permanent_on_battlefield(&mut e, 0, "forest"),
            inject_permanent_on_battlefield(&mut e, 0, "doubling_season"),
        ];
        let theirs = battlefield(&mut e, 1, "grizzly_bears");
        cast_from_hand(&mut e, "pitiless_carnage", Vec::new());
        let hand = e.state.players[0].hand.len();
        pass_priority_round(&mut e);
        e.apply_scenario_command(0, &submit_resolution_choice(vec![theirs]))
            .expect_err("an opponent's permanent");
        e.apply_scenario_command(0, &submit_resolution_choice(mine[..chosen].to_vec()))
            .expect("sacrifice");
        if e.state.pending_resolution.is_some() {
            // CR 404.3: the owner orders cards that reach the graveyard together.
            let order = candidates(&e);
            e.apply_scenario_command(0, &submit_resolution_choice(order))
                .expect("graveyard order");
        }
        resolve_entire_stack_two_player(&mut e);
        for (index, object) in mine.iter().enumerate() {
            let zone = if index < chosen {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            };
            assert_eq!(e.state.objects[object].zone, zone);
        }
        assert_eq!(e.state.objects[&theirs].zone, Zone::Battlefield);
        assert_eq!(e.state.players[0].hand.len(), hand + chosen);
    }

    // With nothing to sacrifice the spell simply finishes.
    let mut e = engine(320_117);
    let carnage = cast_from_hand(&mut e, "pitiless_carnage", Vec::new());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&carnage].zone, Zone::Graveyard);
}

#[test]
fn issue_320_plan_the_heist_surveils_only_with_an_empty_hand() {
    let mut e = engine(320_118);
    let hand = e.state.players[0].hand.len();
    cast_from_hand(&mut e, "plan_the_heist", Vec::new());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand + 3);

    let mut e = engine(320_119);
    empty_hand(&mut e, 0);
    let top = library(&e)[..3].to_vec();
    cast_from_hand(&mut e, "plan_the_heist", Vec::new());
    pass_priority_round(&mut e);
    assert_eq!(candidates(&e), top);
}

fn three_players(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        Some(vec![
            deck_with("island", &[]),
            deck_with("forest", &[]),
            deck_with("plains", &[]),
        ]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn deciding_player(e: &GameEngine) -> i32 {
    e.state
        .pending_resolution
        .as_ref()
        .expect("a shuffle choice")
        .deciding_player
}

fn public_text(batch: &RuledEventBatch) -> String {
    batch
        .events
        .iter()
        .filter(
            |event| !matches!(&event.ev, Some(Ev::Log(log)) if log.visible_to_player_id.is_some()),
        )
        .map(|event| format!("{event:?}\n"))
        .collect()
}

#[test]
fn issue_320_step_between_worlds_asks_in_turn_order_then_shuffles_and_draws_seven() {
    let mut e = three_players(320_120);
    let secret = inject_card_into_hand(&mut e, 1, "serra_angel");
    let grave = inject_graveyard_card(&mut e, 1, "lightning_bolt");
    let kept_grave = inject_graveyard_card(&mut e, 2, "grizzly_bears");
    let kept_hand = e.state.players[2].hand.clone();
    // Player 0 accepts with both zones empty: they still shuffle and draw.
    empty_hand(&mut e, 0);
    e.state.players[0].graveyard.clear();
    let owned = |e: &GameEngine, player: usize| {
        let player = &e.state.players[player];
        player.library.len() + player.hand.len() + player.graveyard.len()
    };
    let before = [owned(&e, 0), owned(&e, 1), owned(&e, 2)];
    let step = cast_from_hand(&mut e, "step_between_worlds", Vec::new());
    pass_priority_round(&mut e);

    assert_eq!(deciding_player(&e), 0);
    e.apply_scenario_command(1, &select_resolution_branch(SHUFFLE))
        .expect_err("player 1 decides after player 0");
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect_err("a branch answers this choice");
    e.apply_scenario_command(0, &select_resolution_branch(SHUFFLE))
        .expect("player 0 accepts");
    assert_eq!(deciding_player(&e), 1);
    e.apply_scenario_command(1, &select_resolution_branch(SHUFFLE))
        .expect("player 1 accepts");
    // Nothing moves until every player has answered.
    assert_eq!(e.state.objects[&secret].zone, Zone::Hand);
    assert_eq!(e.state.objects[&grave].zone, Zone::Graveyard);
    assert_eq!(deciding_player(&e), 2);
    let batch = e
        .apply_scenario_command(2, &select_resolution_branch(DECLINE))
        .expect("player 2 declines");

    assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
    for player in [0, 1] {
        assert_eq!(e.state.players[player].hand.len(), 7);
        assert!(e.state.players[player].graveyard.is_empty());
    }
    assert_eq!([owned(&e, 0), owned(&e, 1), owned(&e, 2)], before);
    assert_eq!(e.state.players[2].hand, kept_hand);
    assert_eq!(e.state.players[2].graveyard, [kept_grave]);
    assert_eq!(
        e.state.objects[&step].zone,
        Zone::Exile,
        "exiled, not shuffled in"
    );
    let public = public_text(&batch);
    assert!(
        !public.contains("Serra Angel"),
        "hidden card leaked: {public}"
    );
    assert!(
        public.contains("Lightning Bolt"),
        "the graveyard is public: {public}"
    );
}

#[test]
fn issue_320_step_between_worlds_continues_when_a_player_leaves_during_the_choices() {
    let mut e = three_players(320_121);
    let step = cast_from_hand(&mut e, "step_between_worlds", Vec::new());
    pass_priority_round(&mut e);
    e.apply_scenario_command(0, &select_resolution_branch(SHUFFLE))
        .expect("player 0 accepts");
    e.apply_scenario_command(1, &concede())
        .expect("player 1 concedes at their choice");
    assert_eq!(deciding_player(&e), 2);
    e.apply_scenario_command(2, &select_resolution_branch(SHUFFLE))
        .expect("player 2 accepts");
    assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.players[2].hand.len(), 7);
    assert_eq!(e.state.objects[&step].zone, Zone::Exile);
}

#[test]
fn issue_320_step_between_worlds_declined_by_everyone_only_exiles_itself() {
    let mut e = three_players(320_122);
    let hands: Vec<_> = (0..3).map(|p| e.state.players[p].hand.clone()).collect();
    let step = cast_from_hand(&mut e, "step_between_worlds", Vec::new());
    pass_priority_round(&mut e);
    for player in 0..3 {
        e.apply_scenario_command(player, &select_resolution_branch(DECLINE))
            .expect("decline");
    }
    for (player, hand) in hands.iter().enumerate() {
        assert_eq!(&e.state.players[player].hand, hand);
    }
    assert_eq!(e.state.objects[&step].zone, Zone::Exile);
}

#[test]
fn issue_320_step_between_worlds_lets_a_commander_go_to_the_command_zone_from_a_hidden_hand() {
    // CR 903.9b: branch 0 is the command zone, branch 1 the library. The last case has the
    // commander's owner leave the game instead of answering.
    for (seed, answer) in [(320_123, Some(0)), (320_124, Some(1)), (320_125, None)] {
        let mut e = GameEngine::new_with_commander_decks(
            tricerules_cards::registry::global(),
            seed,
            &[0, 1, 2],
            20,
            Some(
                [None, Some("kami_of_the_crescent_moon"), None]
                    .into_iter()
                    .map(|commander: Option<&str>| tricerules_core::EngineDeck {
                        mainboard: vec!["island".into(); 40],
                        commanders: commander.into_iter().map(String::from).collect(),
                    })
                    .collect(),
            ),
            true,
        )
        .expect("engine");
        advance_to_main1_from_game_start(&mut e);
        let (commander, _) = put_declared_commander_in_hand(&mut e, 1, 0);
        let step = cast_from_hand(&mut e, "step_between_worlds", Vec::new());
        pass_priority_round(&mut e);
        let mut public = String::new();
        for (player, branch) in [(0, SHUFFLE), (1, SHUFFLE), (2, DECLINE)] {
            let batch = e
                .apply_scenario_command(player, &select_resolution_branch(branch))
                .expect("shuffle answer");
            public += &public_logs(&batch);
        }
        assert_eq!(deciding_player(&e), 1, "the commander's owner chooses");
        assert_eq!(e.state.objects[&commander].zone, Zone::Hand);
        let command = answer.map_or_else(concede, select_resolution_branch);
        let batch = e
            .apply_scenario_command(1, &command)
            .expect("commander answer");
        public += &public_logs(&batch);

        assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
        assert_eq!(e.state.players[0].hand.len(), 7);
        assert_eq!(e.state.objects[&step].zone, Zone::Exile);
        if answer.is_some() {
            assert_eq!(e.state.players[1].hand.len(), 7);
        }
        let in_command_zone = e.state.players[1].command_zone.contains(&commander);
        assert_eq!(in_command_zone, answer == Some(0));
        // A commander that stays hidden is never named; one in the command zone is public.
        assert_eq!(
            public.contains("Kami of the Crescent Moon"),
            answer == Some(0),
            "{public}"
        );
    }
}

/// The text of every log line all players can read.
fn public_logs(batch: &RuledEventBatch) -> String {
    batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::Log(log)) if log.visible_to_player_id.is_none() => {
                Some(format!("{}\n", log.text))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn issue_320_a_copy_of_step_between_worlds_shuffles_and_leaves_the_original_on_the_stack() {
    let mut e = engine(320_126);
    let step = cast_from_hand(&mut e, "step_between_worlds", Vec::new());
    cast_from_hand(&mut e, "twincast", target_object(step));
    pass_priority_round(&mut e);
    let copy = e.state.stack.last().expect("the copy").id;
    assert_ne!(copy, step);
    pass_priority_round(&mut e);
    e.apply_scenario_command(0, &select_resolution_branch(SHUFFLE))
        .expect("accept");
    let batch = e
        .apply_scenario_command(1, &select_resolution_branch(DECLINE))
        .expect("decline");
    assert_eq!(e.state.players[0].hand.len(), 7);
    assert_eq!(e.state.objects[&step].zone, Zone::Stack);
    let destination = batch.events.iter().find_map(|event| match &event.ev {
        Some(Ev::StackResolved(resolved)) if resolved.object_id == copy => {
            Some(resolved.destination)
        }
        _ => None,
    });
    assert_eq!(
        destination,
        Some(tricerules_proto::ruled::v1::StackResolveDestination::Exile as i32)
    );
}

#[test]
fn issue_320_stingerback_terror_loses_one_for_each_card_in_its_controllers_hand() {
    let mut e = engine(320_127);
    empty_hand(&mut e, 0);
    let terror = cast_from_hand(&mut e, "stingerback_terror", Vec::new());
    resolve_entire_stack_two_player(&mut e);
    for cards in 0..3 {
        assert_eq!(size(&e, terror), (Some(7 - cards), Some(7 - cards)));
        inject_card_into_hand(&mut e, 0, "island");
    }
    for keyword in [Keyword::Flying, Keyword::Trample] {
        assert!(e.effective_has_keyword(terror, keyword));
    }
}
