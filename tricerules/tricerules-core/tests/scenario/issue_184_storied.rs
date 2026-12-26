use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::Keyword;

fn advance_to_active_player_upkeep(engine: &mut GameEngine, player: i32) {
    for _ in 0..60 {
        let (actor, command) = match engine.state.cleanup_discard_player {
            Some(cleanup_player) => {
                let player_index = engine
                    .state
                    .player_idx(cleanup_player)
                    .expect("cleanup player");
                let excess = engine.state.players[player_index].hand.len() - 7;
                (
                    cleanup_player,
                    discard_cleanup_batch((0..excess as u32).collect()),
                )
            }
            None => (engine.state.priority_player_id(), pass()),
        };
        engine
            .apply_scenario_command(actor, &command)
            .expect("pass toward requested upkeep");
        if engine.state.active_player_id() == player
            && engine.state.turn_step == tricerules_core::TurnStep::Upkeep
        {
            return;
        }
    }
    panic!("game did not reach player {player}'s upkeep");
}

#[test]
fn storied_latches_once_and_is_published() {
    let mut engine = engine_at_main1(
        184_001,
        Some([
            deck_with(
                "mountain",
                &["oin_the_brave", "bottle_gnomes", "bottle_gnomes"],
            ),
            deck_with("forest", &[]),
        ]),
    );

    move_ready_to_battlefield(&mut engine, 0, "oin_the_brave");
    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    assert!(!engine.state.players[0].has_enduring_story);

    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    assert!(engine.state.players[0].has_enduring_story);

    let view = engine.initial_response_batch();
    let player_view = view
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => view.per_player.iter().find(|player| player.player_id == 0),
            _ => None,
        })
        .expect("player zone view");
    assert!(player_view.has_enduring_story);

    engine.state.players[0].battlefield.pop();
    assert!(engine.state.players[0].has_enduring_story);
}

#[test]
fn oin_bonus_turns_on_at_the_designation_boundary() {
    let mut engine = engine_at_main1(
        184_002,
        Some([
            deck_with(
                "mountain",
                &["oin_the_brave", "bottle_gnomes", "bottle_gnomes"],
            ),
            deck_with("forest", &[]),
        ]),
    );

    let oin = move_ready_to_battlefield(&mut engine, 0, "oin_the_brave");
    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    assert_eq!(engine.characteristics(oin).expect("Óin").power, Some(1));
    assert!(!engine.effective_has_keyword(oin, Keyword::Haste));

    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    assert_eq!(engine.characteristics(oin).expect("Óin").power, Some(2));
    assert!(engine.effective_has_keyword(oin, Keyword::Haste));
}

#[test]
fn bifur_doubles_its_dwarf_trigger_when_entry_establishes_story() {
    let mut engine = engine_at_main1(
        184_003,
        Some([
            deck_with(
                "mountain",
                &["bifur,_melodic_rider", "bottle_gnomes", "bottle_gnomes"],
            ),
            deck_with("forest", &[]),
        ]),
    );
    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");

    move_ready_to_battlefield(&mut engine, 0, "bifur,_melodic_rider");

    assert!(engine.state.players[0].has_enduring_story);
    assert_eq!(
        engine
            .state
            .pending_trigger_order
            .as_ref()
            .expect("two simultaneous Bifur triggers require ordering")
            .candidates
            .len(),
        2
    );
}

#[test]
fn bombur_stays_tapped_without_a_story_then_untaps_with_one() {
    let mut engine = engine_at_main1(
        184_004,
        Some([
            deck_with(
                "mountain",
                &["bombur,_gentle_dreamer", "bottle_gnomes", "bottle_gnomes"],
            ),
            deck_with("forest", &[]),
        ]),
    );
    let bombur = move_ready_to_battlefield(&mut engine, 0, "bombur,_gentle_dreamer");
    engine
        .state
        .objects
        .get_mut(&bombur)
        .expect("Bombur")
        .tapped = true;

    advance_to_active_player_upkeep(&mut engine, 0);
    assert!(engine.state.objects[&bombur].tapped);

    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    assert!(engine.state.players[0].has_enduring_story);
    advance_to_active_player_upkeep(&mut engine, 1);
    advance_to_active_player_upkeep(&mut engine, 0);
    assert!(!engine.state.objects[&bombur].tapped);
}

#[test]
fn thorin_grants_ward_to_controlled_artifacts_after_story_is_gained() {
    let mut engine = engine_at_main1(
        184_005,
        Some([
            deck_with(
                "mountain",
                &["thorin_oakenshield", "bottle_gnomes", "bottle_gnomes"],
            ),
            deck_with("island", &["unsummon"]),
        ]),
    );
    move_ready_to_battlefield(&mut engine, 0, "thorin_oakenshield");
    let target = move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    move_ready_to_battlefield(&mut engine, 0, "bottle_gnomes");
    assert!(engine.state.players[0].has_enduring_story);

    ensure_in_hand(&mut engine, 1, "unsummon");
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
        .expect("pass priority");
    let unsummon = hand_index_for_card(&engine, 1, "unsummon");
    engine
        .apply_scenario_command(1, &cast_spell(unsummon, target_object(target)))
        .expect("target Thorin-granted ward permanent");

    assert_eq!(engine.state.stack.len(), 2, "ward is above Unsummon");
    assert!(
        engine
            .state
            .stack
            .last()
            .expect("ward trigger")
            .is_triggered
    );
}

/// Player 0 attacks player 1, who controls Dáin and `artifacts` Ornithopters, with two Grizzly
/// Bears. Returns the attack tax due, or `None` when the attack is declared at once.
fn dain_attack_tax(seed: u64, artifacts: usize) -> Option<u32> {
    let mut engine = engine_at_main1(
        seed,
        Some([deck_with("forest", &[]), deck_with("plains", &[])]),
    );
    let attackers = vec![
        inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears"),
        inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears"),
    ];
    inject_creature_on_battlefield(&mut engine, 1, "dain,_lord_of_the_iron_hills");
    for _ in 0..artifacts {
        inject_creature_on_battlefield(&mut engine, 1, "ornithopter");
    }
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    pass_priority_round(&mut engine);
    assert_eq!(
        engine.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
    let batch = engine
        .apply_scenario_command(0, &declare_attackers(attackers))
        .expect("choose both attackers");
    let pending = batch.legal_by_player[&0]
        .pending_attack_declaration
        .as_ref()
        .map(|pending| pending.generic_mana_cost);
    let declared = engine
        .state
        .combat
        .as_ref()
        .expect("combat")
        .attackers_declared;
    assert_eq!(declared, pending.is_none());
    pending
}

#[test]
fn dain_taxes_each_attacker_only_while_its_controller_has_a_story() {
    assert_eq!(dain_attack_tax(362_001, 1), None);
    assert_eq!(dain_attack_tax(362_002, 2), Some(2));
}

/// Every slot offered for this Equipment: `(slot, text, mana cost)`.
fn equip_offers(engine: &mut GameEngine, equipment: u32) -> Vec<(u32, String, String)> {
    let view = engine.initial_response_batch();
    let battlefield = view.events.iter().find_map(|event| match &event.ev {
        Some(Ev::ZoneView(view)) => Some(view),
        _ => None,
    });
    battlefield
        .expect("zone view")
        .per_player
        .iter()
        .flat_map(|player| &player.battlefield_objects)
        .find(|object| object.object_id == equipment)
        .expect("equipment view")
        .activated_abilities
        .iter()
        .map(|ability| {
            (
                ability.ability_index,
                ability.text.clone(),
                ability.mana_cost.clone(),
            )
        })
        .collect()
}

/// Kíli, two Vulshok Morningstars (equip {2}) and a creature for player 0. Two Equipment and Kíli
/// give the enduring story.
fn kili_engine(seed: u64) -> (GameEngine, u32, u32, u32) {
    let mut engine = engine_at_main1(
        seed,
        Some([deck_with("plains", &[]), deck_with("plains", &[])]),
    );
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    inject_creature_on_battlefield(&mut engine, 0, "kili_the_resourceful");
    let first = inject_permanent_on_battlefield(&mut engine, 0, "vulshok_morningstar");
    let second = inject_permanent_on_battlefield(&mut engine, 0, "vulshok_morningstar");
    // The opponent's Equipment is never cheaper.
    inject_permanent_on_battlefield(&mut engine, 1, "vulshok_morningstar");
    refresh_offers(&mut engine);
    assert!(engine.state.players[0].has_enduring_story);
    (engine, bears, first, second)
}

/// Offers are published after an accepted command.
fn refresh_offers(engine: &mut GameEngine) {
    let ring = inject_permanent_on_battlefield(engine, 0, "sol_ring");
    engine
        .apply_scenario_command(0, &activate_ability(ring, 0, vec![]))
        .expect("tap Sol Ring");
    *engine.state.players[0].mana_pool.ordinary_mut() = Default::default();
}

fn alternative_slot(engine: &mut GameEngine, equipment: u32) -> Option<u32> {
    let offers = equip_offers(engine, equipment);
    assert_eq!(offers[0].2, "{2}", "the printed cost stays available");
    offers.get(1).map(|(slot, text, cost)| {
        assert_eq!(text, "Equip {0} (alternative cost)");
        assert_eq!(cost, "");
        *slot
    })
}

#[test]
fn kili_offers_a_free_first_equip_each_turn_beside_the_printed_cost() {
    let (mut engine, bears, first, second) = kili_engine(362_003);
    let free = alternative_slot(&mut engine, first).expect("free equip offered");
    assert!(alternative_slot(&mut engine, second).is_some());
    engine
        .apply_scenario_command(0, &activate_ability(first, free, target_object(bears)))
        .expect("equip for {0}");
    // The offer is used up on activation, for every Equipment, before the ability resolves.
    assert_eq!(engine.state.stack.len(), 1);
    assert_eq!(alternative_slot(&mut engine, first), None);
    assert_eq!(alternative_slot(&mut engine, second), None);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.state.objects[&first].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(bears))
    );
    assert!(engine
        .apply_scenario_command(0, &activate_ability(second, free, target_object(bears)))
        .is_err());

    // The next turn offers it again.
    end_active_turn(&mut engine, 0);
    assert!(alternative_slot(&mut engine, first).is_some());
}

#[test]
fn paying_the_printed_equip_cost_first_uses_up_kilis_offer() {
    let (mut engine, bears, first, second) = kili_engine(362_004);
    engine
        .apply_scenario_command(0, &activate_ability(first, 0, target_object(bears)))
        .expect_err("the printed cost is still {2}");
    grant_pool(&mut engine, 0);
    let before = engine.state.players[0].mana_pool.ordinary_mut().total();
    engine
        .apply_scenario_command(0, &activate_ability(first, 0, target_object(bears)))
        .expect("choose to pay {2}");
    assert_eq!(
        engine.state.players[0].mana_pool.ordinary_mut().total(),
        before - 2
    );
    assert_eq!(alternative_slot(&mut engine, second), None);
    resolve_entire_stack_two_player(&mut engine);
}

#[test]
fn two_kilis_offer_one_alternative_for_any_kind_of_equip_cost() {
    let (mut engine, bears, _, _) = kili_engine(362_006);
    let kept = inject_creature_on_battlefield(&mut engine, 0, "kili_the_resourceful");
    // "Equip—Pay 3 life. Activate only once each turn."
    let sword = inject_permanent_on_battlefield(&mut engine, 0, "dark_knights_greatsword");
    refresh_offers(&mut engine);
    let offers = equip_offers(&mut engine, sword);
    assert_eq!(offers.len(), 2, "{offers:?}");
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![kept]))
        .expect("the legend rule keeps one Kíli");
    let life = engine.state.players[0].life;
    engine
        .apply_scenario_command(
            0,
            &activate_ability(sword, offers[1].0, target_object(bears)),
        )
        .expect("equip for {0} instead of 3 life");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[0].life, life);
    assert!(
        engine
            .apply_scenario_command(
                0,
                &activate_ability(sword, offers[0].0, target_object(bears))
            )
            .is_err(),
        "both offers are the same ability, which can be activated only once each turn"
    );
}

#[test]
fn alternative_offers_name_what_each_equip_ability_attaches_to() {
    let (mut engine, _, _, _) = kili_engine(362_008);
    let luxior = inject_permanent_on_battlefield(&mut engine, 0, "luxior,_giadas_gift");
    refresh_offers(&mut engine);
    let labels: Vec<_> = equip_offers(&mut engine, luxior)
        .into_iter()
        .skip(2)
        .map(|(_, text, _)| text)
        .collect();
    assert_eq!(
        labels,
        [
            "Equip planeswalker {0} (alternative cost)",
            "Equip {0} (alternative cost)",
        ]
    );
}

#[test]
fn an_equip_before_kili_arrives_is_still_the_first_one() {
    let mut engine = engine_at_main1(
        362_007,
        Some([deck_with("plains", &[]), deck_with("plains", &[])]),
    );
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let equipment = inject_permanent_on_battlefield(&mut engine, 0, "vulshok_morningstar");
    grant_pool(&mut engine, 0);
    engine
        .apply_scenario_command(0, &activate_ability(equipment, 0, target_object(bears)))
        .expect("equip for {2}");
    resolve_entire_stack_two_player(&mut engine);
    inject_creature_on_battlefield(&mut engine, 0, "kili_the_resourceful");
    inject_permanent_on_battlefield(&mut engine, 0, "sol_ring");
    refresh_offers(&mut engine);
    assert!(engine.state.players[0].has_enduring_story);
    assert_eq!(alternative_slot(&mut engine, equipment), None);
    end_active_turn(&mut engine, 0);
    assert!(alternative_slot(&mut engine, equipment).is_some());
}

#[test]
fn kili_needs_an_enduring_story() {
    let mut engine = engine_at_main1(
        362_005,
        Some([deck_with("plains", &[]), deck_with("plains", &[])]),
    );
    inject_creature_on_battlefield(&mut engine, 0, "kili_the_resourceful");
    let equipment = inject_permanent_on_battlefield(&mut engine, 0, "vulshok_morningstar");
    let forest = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    engine
        .apply_scenario_command(0, &activate_ability(forest, 0, vec![]))
        .expect("tap Forest");
    assert!(!engine.state.players[0].has_enduring_story);
    assert_eq!(alternative_slot(&mut engine, equipment), None);
}
