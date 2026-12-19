//! Issue #320: Plot (CR 702.170) with actual cards.
//!
//! CR 116.2k / 702.170a: plotting is a special action taken from hand, any time its owner has
//! priority during their main phase with an empty stack. CR 702.170d: the plotted card's owner
//! may cast it from exile without paying its mana cost, at sorcery timing, on a later turn.
//! Expected values are the printed Oracle values, independent of the emitted events.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{ruled_command::Cmd, ChooseTriggerTarget, LegalPermanentAction};

fn engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![vec!["island".into(); 30], vec!["forest".into(); 30]]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn plot_actions(e: &mut GameEngine, player: i32) -> Vec<LegalPermanentAction> {
    e.initial_response_batch().legal_by_player[&player]
        .permanent_actions
        .iter()
        .filter(|action| action.kind == PermanentActionKind::Plot as i32)
        .cloned()
        .collect()
}

fn plot_command(object_id: u32, generation: u64) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ExecutePermanentAction(ExecutePermanentAction {
            kind: PermanentActionKind::Plot as i32,
            object_id,
            expected_zone_change_generation: generation,
            face_index: Some(0),
            flex_payments: Vec::new(),
            restricted_mana: Vec::new(),
            payment: None,
            face_up_procedure: FaceUpProcedure::Unspecified as i32,
        })),
    }
}

/// Plot `object_id` from player 0's hand, paying from the current pool.
fn plot(
    e: &mut GameEngine,
    object_id: u32,
) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    let generation = e
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    execute_permanent_action_with_payment(e, 0, plot_command(object_id, generation))
}

fn plot_permission(e: &GameEngine, object_id: u32) -> Option<u64> {
    e.state
        .active_exile_play_permissions
        .iter()
        .find(|permission| {
            permission.object_id == object_id
                && permission.origin == tricerules_core::state::ExilePlayPermissionOrigin::Plot
        })
        .map(|permission| permission.group_id)
}

fn exile_cast_action(
    e: &mut GameEngine,
    player: i32,
    object_id: u32,
) -> Option<tricerules_proto::ruled::v1::LegalZoneCastAction> {
    e.initial_response_batch().legal_by_player[&player]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == object_id)
        .cloned()
}

fn cast_plotted(e: &mut GameEngine, object_id: u32, targets: Vec<TargetRef>) {
    let action = exile_cast_action(e, 0, object_id).expect("plotted card is castable");
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                source: Some(exile_cast_source(object_id, action.zone_change_generation)),
                cast_method: action.cast_method,
                casting_permission_id: action.casting_permission_id,
                targets,
                ..Default::default()
            })),
        },
    )
    .expect("cast the plotted card");
}

fn choose_trigger_target(targets: Vec<TargetRef>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets,
        })),
    }
}

/// Pass priority until `player` is in their first main phase of a later turn.
fn advance_to_player_main1(e: &mut GameEngine, player: i32) {
    let start = e.state.turn_instance;
    for _ in 0..120 {
        if e.state.turn_instance > start
            && e.state.turn_step == TurnStep::Main1
            && e.state.active_player_id() == player
        {
            return;
        }
        if let Some(discarding) = e.state.cleanup_discard_player {
            let index = e.state.player_idx(discarding).expect("cleanup player");
            let excess = e.state.players[index].hand.len() - 7;
            e.apply_scenario_command(
                discarding,
                &discard_cleanup_batch((0..excess as u32).collect()),
            )
            .expect("discard to hand size");
        } else {
            pass_priority_round(e);
        }
    }
    panic!("game did not reach player {player}'s main phase");
}

/// Put a printed-body creature onto `player`'s battlefield.
fn battlefield(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    put_creature_on_battlefield(e, player, card)
}

fn pool_is_empty(e: &GameEngine, player: usize) -> bool {
    e.state.players[player].mana_pool.is_empty()
}

#[test]
fn issue_320_plot_is_a_main_phase_special_action_published_on_the_hand_card() {
    let mut e = engine(320_001);
    let djinn = inject_card_into_hand(&mut e, 0, "djinn_of_fools_fall");
    let hand_index = hand_index_for_card(&e, 0, "djinn_of_fools_fall");

    let actions = plot_actions(&mut e, 0);
    let [action] = actions.as_slice() else {
        panic!("one plot action: {actions:?}");
    };
    assert_eq!(action.object_id, djinn);
    assert_eq!(action.hand_index, Some(hand_index as u32));
    assert_eq!(action.face_index, Some(0));
    assert_eq!(action.mana_cost, "{3}{U}");
    assert_eq!(action.label, "Plot Djinn of Fool's Fall — {3}{U}");
    assert!(
        plot_actions(&mut e, 1).is_empty(),
        "only the owner may plot"
    );

    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 3,
            ..Default::default()
        },
    );
    let stack_before = e.state.stack.len();
    plot(&mut e, djinn).expect("plot Djinn of Fool's Fall");

    // CR 116.2k: a special action does not use the stack and the player keeps priority.
    assert_eq!(e.state.stack.len(), stack_before);
    assert_eq!(e.state.priority_player_id(), 0);
    assert_eq!(e.state.objects[&djinn].zone, Zone::Exile);
    assert!(
        !e.state.objects[&djinn].face_down,
        "plotted cards are face up"
    );
    assert!(!e.state.players[0].hand.contains(&djinn));
    assert!(pool_is_empty(&e, 0), "the plot cost was paid");
    assert!(plot_permission(&e, djinn).is_some());
    let permission = e
        .state
        .active_exile_play_permissions
        .iter()
        .find(|permission| permission.object_id == djinn)
        .expect("plotted permission");
    assert_eq!(permission.player_id, 0, "the owner may cast it");
    assert_eq!(permission.source_label, "Plot — Djinn of Fool's Fall");
}

#[test]
fn issue_320_plotted_card_waits_a_turn_then_casts_free_only_at_sorcery_timing() {
    let mut e = engine(320_002);
    let djinn = inject_card_into_hand(&mut e, 0, "djinn_of_fools_fall");
    grant_pool(&mut e, 0);
    plot(&mut e, djinn).expect("plot");

    // CR 702.170d: not during the turn it became plotted.
    assert!(exile_cast_action(&mut e, 0, djinn).is_none());

    // Not during the opponent's turn, even at their main phase.
    advance_to_player_main1(&mut e, 1);
    assert!(exile_cast_action(&mut e, 0, djinn).is_none());
    assert_eq!(e.state.objects[&djinn].zone, Zone::Exile);

    // The owner's next main phase: cast without paying its mana cost.
    advance_to_player_main1(&mut e, 0);
    e.state.players[0].mana_pool.clear();
    let action = exile_cast_action(&mut e, 0, djinn).expect("castable on a later turn");
    assert_eq!(action.cast_method, CastMethod::Permission as i32);
    assert_eq!(action.cost, "");
    assert_eq!(action.casting_permission_id, plot_permission(&e, djinn));
    cast_plotted(&mut e, djinn, Vec::new());
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&djinn].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(djinn), e.effective_toughness(djinn)),
        (Some(4), Some(3))
    );
    assert!(e
        .characteristics(djinn)
        .expect("Djinn characteristics")
        .keywords
        .contains(&Keyword::Flying));
    assert!(
        plot_permission(&e, djinn).is_none(),
        "leaving exile ends the plotted permission"
    );
}

#[test]
fn issue_320_plot_rejects_wrong_timing_and_insufficient_mana_without_changing_state() {
    let mut e = engine(320_003);
    let djinn = inject_card_into_hand(&mut e, 0, "djinn_of_fools_fall");
    let generation = e
        .state
        .zone_change_generation
        .get(&djinn)
        .copied()
        .unwrap_or(0);

    // Insufficient mana: {3}{U} cannot be paid with {U}.
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    assert!(plot(&mut e, djinn).is_err());
    assert_eq!(e.state.objects[&djinn].zone, Zone::Hand);
    assert_eq!(e.state.players[0].mana_pool.total().blue, 1);

    // A nonempty stack closes the window (CR 702.170a).
    grant_pool(&mut e, 0);
    let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
    let bolt_index = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(bolt_index, target_player(1)))
        .expect("cast Lightning Bolt");
    assert_eq!(e.state.objects[&bolt].zone, Zone::Stack);
    assert!(plot_actions(&mut e, 0).is_empty());
    assert!(e
        .apply_scenario_command(0, &plot_command(djinn, generation))
        .is_err());
    resolve_entire_stack_two_player(&mut e);

    // Outside a main phase.
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    assert_ne!(e.state.turn_step, TurnStep::Main1);
    assert!(plot_actions(&mut e, 0).is_empty());
    assert!(plot(&mut e, djinn).is_err());

    // During the opponent's main phase.
    advance_to_player_main1(&mut e, 1);
    assert!(plot_actions(&mut e, 0).is_empty());
    assert_eq!(e.state.objects[&djinn].zone, Zone::Hand);

    // A stale generation is refused.
    advance_to_player_main1(&mut e, 0);
    grant_pool(&mut e, 0);
    assert!(e
        .apply_scenario_command(0, &plot_command(djinn, generation + 1))
        .is_err());
    assert_eq!(e.state.objects[&djinn].zone, Zone::Hand);
}

#[test]
fn issue_320_plotted_creature_entering_later_runs_its_enters_trigger() {
    let mut e = engine(320_004);
    let security = inject_card_into_hand(&mut e, 0, "stagecoach_security");
    let bear = battlefield(&mut e, 0, "grizzly_bears");
    grant_pool(&mut e, 0);
    plot(&mut e, security).expect("plot Stagecoach Security for {3}{W}");
    advance_to_player_main1(&mut e, 0);
    cast_plotted(&mut e, security, Vec::new());
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&security].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(security), e.effective_toughness(security)),
        (Some(5), Some(6))
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3))
    );
    for creature in [security, bear] {
        assert!(e
            .characteristics(creature)
            .expect("creature characteristics")
            .keywords
            .contains(&Keyword::Vigilance));
    }
}

#[test]
fn issue_320_longhorn_sharpshooter_deals_two_damage_when_it_becomes_plotted() {
    let mut e = engine(320_005);
    let sharpshooter = inject_card_into_hand(&mut e, 0, "longhorn_sharpshooter");
    grant_pool(&mut e, 0);
    plot(&mut e, sharpshooter).expect("plot Longhorn Sharpshooter for {3}{R}");
    assert_eq!(e.state.objects[&sharpshooter].zone, Zone::Exile);
    assert_eq!(e.state.pending_triggers.len(), 1, "becomes-plotted trigger");

    e.apply_scenario_command(0, &choose_trigger_target(target_player(1)))
        .expect("target the opponent");
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.objects[&sharpshooter].zone, Zone::Exile);
    assert!(plot_permission(&e, sharpshooter).is_some());

    // Casting it later does not trigger again; it is a 3/3 with reach.
    advance_to_player_main1(&mut e, 0);
    cast_plotted(&mut e, sharpshooter, Vec::new());
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.pending_triggers.is_empty());
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(
        (
            e.effective_power(sharpshooter),
            e.effective_toughness(sharpshooter)
        ),
        (Some(3), Some(3))
    );
    assert!(e
        .characteristics(sharpshooter)
        .expect("characteristics")
        .keywords
        .contains(&Keyword::Reach));
}

#[test]
fn issue_320_aloe_alchemist_pumps_a_target_creature_when_it_becomes_plotted() {
    let mut e = engine(320_006);
    let bear = battlefield(&mut e, 0, "grizzly_bears");
    let alchemist = inject_card_into_hand(&mut e, 0, "aloe_alchemist");
    grant_pool(&mut e, 0);
    plot(&mut e, alchemist).expect("plot Aloe Alchemist for {1}{G}");
    e.apply_scenario_command(0, &choose_trigger_target(target_object(bear)))
        .expect("target Grizzly Bears");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(5), Some(4))
    );
    assert!(e
        .characteristics(bear)
        .expect("bear characteristics")
        .keywords
        .contains(&Keyword::Trample));
    assert_eq!(e.state.objects[&alchemist].zone, Zone::Exile);
}

#[test]
fn issue_320_normal_casts_keep_the_printed_bodies_and_enter_effects() {
    // Spinewoods Paladin: trample, gain 3 life.
    let mut e = engine(320_007);
    grant_pool(&mut e, 0);
    inject_card_into_hand(&mut e, 0, "spinewoods_paladin");
    let index = hand_index_for_card(&e, 0, "spinewoods_paladin");
    e.apply_scenario_command(0, &cast_spell(index, Vec::new()))
        .expect("cast Spinewoods Paladin");
    resolve_entire_stack_two_player(&mut e);
    let paladin = battlefield_object_for_card(&e, 0, "spinewoods_paladin");
    assert_eq!(
        (e.effective_power(paladin), e.effective_toughness(paladin)),
        (Some(5), Some(4))
    );
    assert!(e
        .characteristics(paladin)
        .expect("paladin")
        .keywords
        .contains(&Keyword::Trample));
    assert_eq!(e.state.players[0].life, 23);

    // Cunning Coyote: another target creature you control gets +1/+1 and haste.
    let mut e = engine(320_008);
    grant_pool(&mut e, 0);
    let bear = battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "cunning_coyote");
    let index = hand_index_for_card(&e, 0, "cunning_coyote");
    e.apply_scenario_command(0, &cast_spell(index, Vec::new()))
        .expect("cast Cunning Coyote");
    pass_priority_round(&mut e);
    let coyote = battlefield_object_for_card(&e, 0, "cunning_coyote");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(target_object(coyote)))
            .is_err(),
        "another creature"
    );
    e.apply_scenario_command(0, &choose_trigger_target(target_object(bear)))
        .expect("target Grizzly Bears");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3))
    );
    assert!(e
        .characteristics(bear)
        .expect("bear")
        .keywords
        .contains(&Keyword::Haste));
    assert!(e
        .characteristics(coyote)
        .expect("coyote")
        .keywords
        .contains(&Keyword::Haste));
    assert_eq!(
        (e.effective_power(coyote), e.effective_toughness(coyote)),
        (Some(2), Some(2))
    );
}

#[test]
fn issue_320_intervening_if_enter_triggers_check_their_conditions() {
    // Beastbond Outcaster draws only while you control a creature with power 4 or greater.
    for (with_big_creature, drawn) in [(false, 0), (true, 1)] {
        let mut e = engine(320_009 + with_big_creature as u64);
        if with_big_creature {
            battlefield(&mut e, 0, "spinewoods_paladin");
        }
        grant_pool(&mut e, 0);
        inject_card_into_hand(&mut e, 0, "beastbond_outcaster");
        let index = hand_index_for_card(&e, 0, "beastbond_outcaster");
        e.apply_scenario_command(0, &cast_spell(index, Vec::new()))
            .expect("cast Beastbond Outcaster");
        let hand_after_cast = e.state.players[0].hand.len();
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.players[0].hand.len(), hand_after_cast + drawn);
        let outcaster = battlefield_object_for_card(&e, 0, "beastbond_outcaster");
        assert_eq!(
            (
                e.effective_power(outcaster),
                e.effective_toughness(outcaster)
            ),
            (Some(3), Some(3))
        );
    }

    // Loan Shark draws only if you've cast two or more spells this turn (itself included).
    for (spells_first, drawn) in [(0, 0), (1, 1)] {
        let mut e = engine(320_011 + spells_first);
        grant_pool(&mut e, 0);
        for _ in 0..spells_first {
            inject_card_into_hand(&mut e, 0, "lightning_bolt");
            let index = hand_index_for_card(&e, 0, "lightning_bolt");
            e.apply_scenario_command(0, &cast_spell(index, target_player(1)))
                .expect("cast Lightning Bolt");
            resolve_entire_stack_two_player(&mut e);
        }
        inject_card_into_hand(&mut e, 0, "loan_shark");
        let index = hand_index_for_card(&e, 0, "loan_shark");
        e.apply_scenario_command(0, &cast_spell(index, Vec::new()))
            .expect("cast Loan Shark");
        let hand_after_cast = e.state.players[0].hand.len();
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_after_cast + drawn as usize
        );
        let shark = battlefield_object_for_card(&e, 0, "loan_shark");
        assert_eq!(
            (e.effective_power(shark), e.effective_toughness(shark)),
            (Some(3), Some(4))
        );
    }

    // Rictus Robber creates a 2/2 blue and black Zombie Rogue only if a creature died.
    for (death_first, tokens) in [(false, 0), (true, 1)] {
        let mut e = engine(320_013 + death_first as u64);
        grant_pool(&mut e, 0);
        if death_first {
            let bear = battlefield(&mut e, 1, "grizzly_bears");
            inject_card_into_hand(&mut e, 0, "lightning_bolt");
            let index = hand_index_for_card(&e, 0, "lightning_bolt");
            e.apply_scenario_command(0, &cast_spell(index, target_object(bear)))
                .expect("Lightning Bolt the bear");
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
        }
        inject_card_into_hand(&mut e, 0, "rictus_robber");
        let index = hand_index_for_card(&e, 0, "rictus_robber");
        e.apply_scenario_command(0, &cast_spell(index, Vec::new()))
            .expect("cast Rictus Robber");
        resolve_entire_stack_two_player(&mut e);
        let created = battlefield_token_oids(&e, 0, "zombie_rogue_ub_2_2");
        assert_eq!(created.len(), tokens);
        if let [token] = created.as_slice() {
            let characteristics = e.characteristics(*token).expect("token");
            assert_eq!(characteristics.types, ["Creature", "Zombie", "Rogue"]);
            assert_eq!(
                (e.effective_power(*token), e.effective_toughness(*token)),
                (Some(2), Some(2))
            );
        }
        let robber = battlefield_object_for_card(&e, 0, "rictus_robber");
        assert_eq!(
            (e.effective_power(robber), e.effective_toughness(robber)),
            (Some(4), Some(3))
        );
    }
}

#[test]
fn issue_320_slickshot_show_off_and_irascible_wolverine_keep_their_printed_text() {
    // Slickshot Show-Off: flying, haste, +2/+0 whenever you cast a noncreature spell.
    let mut e = engine(320_015);
    grant_pool(&mut e, 0);
    let show_off = battlefield(&mut e, 0, "slickshot_show-off");
    let keywords = e.characteristics(show_off).expect("show-off").keywords;
    assert!(keywords.contains(&Keyword::Flying) && keywords.contains(&Keyword::Haste));
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let index = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(index, Vec::new()))
        .expect("cast a creature spell");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(show_off),
        Some(1),
        "creature spells don't count"
    );
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    let index = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(index, target_player(1)))
        .expect("cast Lightning Bolt");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(show_off), e.effective_toughness(show_off)),
        (Some(3), Some(2))
    );

    // Irascible Wolverine: exile the top card; it may be played this turn only.
    let mut e = engine(320_016);
    grant_pool(&mut e, 0);
    let top = e.state.players[0].library[0];
    inject_card_into_hand(&mut e, 0, "irascible_wolverine");
    let index = hand_index_for_card(&e, 0, "irascible_wolverine");
    e.apply_scenario_command(0, &cast_spell(index, Vec::new()))
        .expect("cast Irascible Wolverine");
    resolve_entire_stack_two_player(&mut e);
    let exiled = e
        .state
        .active_exile_play_permissions
        .iter()
        .find(|permission| permission.player_id == 0)
        .expect("play permission for the exiled card")
        .clone();
    assert_eq!(exiled.object_id, top);
    assert_eq!(e.state.objects[&top].zone, Zone::Exile);
    assert_eq!(
        exiled.expires_at_cleanup_turn_instance,
        Some(e.state.turn_instance)
    );
    let wolverine = battlefield_object_for_card(&e, 0, "irascible_wolverine");
    assert_eq!(
        (
            e.effective_power(wolverine),
            e.effective_toughness(wolverine)
        ),
        (Some(3), Some(2))
    );
}
