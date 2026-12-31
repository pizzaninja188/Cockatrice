//! Issue #338: what the card rows cannot say about announced cast costs — published offers,
//! countered spells, cards in exile, abilities on the stack and an opponent's own choices.
use super::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    cast_cost_group_selection::SelectedObject, cost_selection::Selection, CastCostGroupSelection,
    CastCostOptionKind, CostObjectRef, CostObjectRefs, CostSelection, LegalCastCostOption,
    TargetCountFromX,
};

fn object_ref(e: &GameEngine, object_id: u32) -> CostObjectRef {
    CostObjectRef {
        object_id,
        zone_change_generation: generation_of(e, object_id),
    }
}

fn permanent(e: &GameEngine, object_id: u32) -> CastCostGroupSelection {
    CastCostGroupSelection {
        selected_object: Some(SelectedObject::PermanentId(object_id)),
        expected_zone_change_generation: generation_of(e, object_id),
        ..Default::default()
    }
}

/// Put `card` in player 0's hand with ample mana and return the offer for its first cost option.
fn offered(e: &mut GameEngine, card: &str) -> (u32, LegalCastCostOption) {
    let spell = inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, card) as u32;
    let option = e.initial_response_batch().legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == slot && action.cost_choices.is_some())
        .and_then(|action| action.cost_choices.as_ref())
        .unwrap_or_else(|| panic!("{card} is offered"))
        .cast_cost_groups[0]
        .options[0]
        .clone();
    (spell, option)
}

fn cast(
    e: &GameEngine,
    card: &str,
    costs: Vec<CastCostGroupSelection>,
    targets: Vec<TargetRef>,
) -> RuledCommand {
    cast_spell_with_cast_cost_groups(hand_index_for_card(e, 0, card), targets, costs)
}

#[test]
fn issue_338_a_countered_champion_leaves_the_beheld_card_in_exile() {
    let mut e = semantic::main_phase(338_201);
    let kithkin = put_ready(&mut e, 0, "goldmeadow_harrier");
    offered(&mut e, "champion_of_the_clachan");
    let command = cast(
        &e,
        "champion_of_the_clachan",
        vec![permanent(&e, kithkin)],
        vec![],
    );
    semantic::accepted(&mut e, 0, &command);
    let champion = e.state.stack.last().unwrap().id;
    assert_eq!(e.state.objects[&kithkin].zone, Zone::Exile);
    cast_from_hand(
        &mut e,
        0,
        "cancel",
        ManaGift {
            u: 2,
            c: 1,
            ..Default::default()
        },
        stack_target(champion),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&champion].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&kithkin].zone, Zone::Exile);
}

#[test]
fn issue_338_close_encounter_uses_only_its_casters_own_warped_exile_card() {
    let mut e = semantic::main_phase(338_202);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 1, 9);
    // A card exiled some other way and an opponent's warped card are not choices.
    let plain = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    move_graveyard_object_to_exile(&mut e, 0, plain);
    inject_card_into_hand(&mut e, 0, "knight_luminary");
    grant_pool(&mut e, 0);
    let warp = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: Some(hand_cast_source(hand_index_for_card(
                &e,
                0,
                "knight_luminary",
            ))),
            cast_method: CastMethod::Warp as i32,
            ..Default::default()
        })),
    };
    semantic::accepted(&mut e, 0, &warp);
    let knight = e.state.stack.last().unwrap().id;
    resolve_entire_stack_two_player(&mut e);
    advance_to_end_step(&mut e, 0);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&knight].zone, Zone::Exile);

    let (_, option) = offered(&mut e, "close_encounter");
    assert_eq!(option.kind(), CastCostOptionKind::ChooseObject);
    assert!(option.valid_hand_indices.is_empty());
    assert_eq!(
        option
            .valid_exile_objects
            .iter()
            .filter_map(|candidate| candidate.object)
            .collect::<Vec<_>>(),
        [object_ref(&e, knight)]
    );
    let exiled = |object| CastCostGroupSelection {
        exile_object: Some(object),
        ..Default::default()
    };
    let targets = permanent_target(target);
    let stale = CostObjectRef {
        object_id: knight,
        zone_change_generation: generation_of(&e, knight) - 1,
    };
    for illegal in [stale, object_ref(&e, plain)] {
        let command = cast(
            &e,
            "close_encounter",
            vec![exiled(illegal)],
            targets.clone(),
        );
        reject_unchanged(&mut e, 0, &command);
    }
    let command = cast(
        &e,
        "close_encounter",
        vec![exiled(object_ref(&e, knight))],
        targets,
    );
    semantic::accepted(&mut e, 0, &command);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&knight].zone,
        Zone::Exile,
        "choosing is not a move"
    );
    let power = tricerules_cards::registry::global()
        .get("knight_luminary")
        .and_then(|card| card.face(0)?.power)
        .unwrap();
    assert_eq!(e.state.objects[&target].damage, power as u32);
}

#[test]
fn issue_338_a_revealed_card_that_leaves_the_hand_keeps_its_last_known_power() {
    let mut e = semantic::main_phase(338_207);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 1, 9);
    let revealed = inject_card_into_hand(&mut e, 0, "colossal_dreadmaw");
    offered(&mut e, "monstrous_emergence");
    let command = cast(
        &e,
        "monstrous_emergence",
        vec![CastCostGroupSelection {
            selected_object: Some(SelectedObject::HandIndex(hand_index_for_card(
                &e,
                0,
                "colossal_dreadmaw",
            ) as u32)),
            ..Default::default()
        }],
        permanent_target(target),
    );
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(
        move_ready_to_battlefield(&mut e, 0, "colossal_dreadmaw"),
        revealed
    );
    e.state.objects.get_mut(&revealed).unwrap().power = Some(1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].damage, 6);
}

#[test]
fn issue_338_soul_immolation_publishes_the_bound_of_its_announced_x() {
    let mut e = semantic::main_phase(338_203);
    let (_, option) = offered(&mut e, "soul_immolation");
    assert_eq!(option.maximum_x, Some(0), "no creature leaves only X = 0");
    let small = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let large = inject_creature_with_stats(&mut e, 0, "hill_giant", 1, 5);
    inject_creature_with_stats(&mut e, 1, "grizzly_bears", 9, 9);
    let (_, option) = offered(&mut e, "soul_immolation");
    assert_eq!(option.kind(), CastCostOptionKind::Blight);
    assert_eq!(option.maximum_x, Some(5));
    assert_eq!(option.valid_permanent_ids, [small, large]);
    assert!(option.selectable);
}

#[test]
fn issue_338_champion_of_the_weird_makes_the_opponent_choose_their_own_creature() {
    let mut e = semantic::main_phase(338_204);
    let champion = put_ready(&mut e, 0, "champion_of_the_weird");
    let theirs = inject_creature_with_stats(&mut e, 1, "hill_giant", 6, 6);
    let other = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let command = RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: champion,
            targets: target_player(1),
            source_zone: tricerules_proto::ruled::v1::AbilitySourceZone::Battlefield as i32,
            expected_zone_change_generation: generation_of(&e, champion),
            cost_selections: vec![CostSelection {
                cost_index: 1,
                selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
                    objects: vec![object_ref(&e, champion)],
                })),
            }],
            ..Default::default()
        })),
    };
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(e.state.players[0].life, 19);
    let minus =
        |e: &GameEngine, id| e.state.objects[&id].counter_count(CounterKind::MinusOneMinusOne);
    assert_eq!(minus(&e, champion), 2);
    pass_priority_round(&mut e);
    let blight = |id| submit_resolution_choice(vec![id]);
    reject_unchanged(&mut e, 0, &blight(theirs));
    reject_unchanged(&mut e, 1, &blight(champion));
    semantic::accepted(&mut e, 1, &blight(other));
    assert_eq!(
        (minus(&e, champion), minus(&e, theirs), minus(&e, other)),
        (2, 0, 2)
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn issue_338_louisoixs_sacrifice_counters_abilities_as_well_as_spells() {
    let mut e = semantic::main_phase(338_205);
    let ours = put_ready(&mut e, 0, "prodigal_pyromancer");
    let ping = activate_ability_for(&e, ours, 0, target_player(1));
    semantic::accepted(&mut e, 0, &ping);
    let ability = e.state.stack.last().unwrap().id;
    let (_, option) = offered(&mut e, "louisoixs_sacrifice");
    assert!(!option.selectable, "no legendary creature to sacrifice");
    let command = cast(
        &e,
        "louisoixs_sacrifice",
        vec![CastCostGroupSelection {
            option_index: 1,
            ..Default::default()
        }],
        stack_target(ability),
    );
    semantic::accepted(&mut e, 0, &command);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(e.state.objects[&ours].zone, Zone::Battlefield);

    // A triggered ability is a target too.
    cast_from_hand(
        &mut e,
        0,
        "elvish_visionary",
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
        vec![],
    );
    pass_priority_round(&mut e);
    let trigger = e.state.stack.last().unwrap().id;
    offered(&mut e, "louisoixs_sacrifice");
    let hand = hand_size(&e, 0);
    let command = cast(
        &e,
        "louisoixs_sacrifice",
        vec![CastCostGroupSelection {
            option_index: 1,
            ..Default::default()
        }],
        stack_target(trigger),
    );
    semantic::accepted(&mut e, 0, &command);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(hand_size(&e, 0), hand - 1, "the visionary draws nothing");
}

#[test]
fn issue_338_urgent_necropsy_offers_evidence_before_its_targets_fix_the_amount() {
    let mut e = semantic::main_phase(338_206);
    let evidence = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let (_, option) = offered(&mut e, "urgent_necropsy");
    assert_eq!(option.kind(), CastCostOptionKind::ExileGraveyardCards);
    let minimum = option.aggregate_minimum.expect("a mana-value total");
    assert_eq!(minimum.minimum, 0, "no target means evidence 0");
    assert_eq!(option.candidate_objects.len(), 1);
    assert_eq!(option.candidate_objects[0].contribution, 2);
    // CR 601.2b/701.59: with no targets the cost is met without exiling a card.
    let command = cast(
        &e,
        "urgent_necropsy",
        vec![CastCostGroupSelection {
            graveyard_objects: Some(Default::default()),
            ..Default::default()
        }],
        vec![],
    );
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(e.state.objects[&evidence].zone, Zone::Graveyard);
}

#[test]
fn issue_338_a_waterbend_x_offer_carries_its_x_to_the_target_count() {
    let mut e = semantic::main_phase(338_301);
    inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let (_, option) = offered(&mut e, "crashing_wave");
    assert_eq!(option.kind(), CastCostOptionKind::Waterbend);
    assert_eq!(option.additional_mana_cost, "{X}");
    assert_eq!(option.maximum_x, Some(99));
    assert!(option.selectable);
    let slot = hand_index_for_card(&e, 0, "crashing_wave") as u32;
    let batch = e.initial_response_batch();
    let targets = &batch.legal_by_player[&0].valid_targets_by_hand_slot[&(slot << 8)];
    assert_eq!(targets.groups[0].min, 0);
    assert_eq!(
        targets.groups[0].count_from_x(),
        TargetCountFromX::UpTo,
        "the client limits the targets to the X it announces"
    );
}

/// Three players with empty hands; player 0 is active with ample mana.
fn three_players(seed: u64) -> GameEngine {
    let mut e = semantic::main_phase(seed);
    append_third_player(&mut e);
    for player in &mut e.state.players {
        let hand = std::mem::take(&mut player.hand);
        for object in &hand {
            e.state.objects.get_mut(object).unwrap().zone = Zone::Library;
        }
        player.library.extend(hand);
    }
    e
}

fn all_pass(e: &mut GameEngine) -> RuledEventBatch {
    let mut last = RuledEventBatch::default();
    for _ in 0..e.state.players.iter().filter(|p| !p.has_lost).count() {
        let player = e.state.priority_player_id();
        last = semantic::accepted(e, player, &pass());
    }
    last
}

fn answer(e: &mut GameEngine, player: i32, chosen: &[u32]) -> RuledEventBatch {
    let deciding = e.state.pending_resolution.as_ref().unwrap().deciding_player;
    assert_eq!(deciding, player);
    semantic::accepted(e, player, &submit_resolution_choice(chosen.to_vec()))
}

fn branch(e: &mut GameEngine, player: i32, index: u32) -> RuledEventBatch {
    let deciding = e.state.pending_resolution.as_ref().unwrap().deciding_player;
    assert_eq!(deciding, player);
    semantic::accepted(e, player, &select_resolution_branch(index))
}

fn selectable(batch: &RuledEventBatch) -> Vec<bool> {
    find_resolution_choice(batch)
        .expect("a published choice")
        .resolution_branches
        .iter()
        .map(|option| option.selectable)
        .collect()
}

fn zone(e: &GameEngine, object: u32) -> Zone {
    e.state.objects[&object].zone
}

/// Cast a waterbend {X} spell, paying X with mana.
fn cast_with_x(e: &mut GameEngine, card: &str, x: u32, targets: Vec<TargetRef>) {
    let mut command = cast(e, card, vec![CastCostGroupSelection::default()], targets);
    let Some(Cmd::CastSpell(spell)) = command.cmd.as_mut() else {
        unreachable!()
    };
    spell.x_value = x;
    semantic::accepted(e, 0, &command);
}

/// Rottenmouth Viper has entered and its trigger is on the stack; it already has `counters`.
fn viper_entered(e: &mut GameEngine, counters: u32) -> u32 {
    let viper = inject_card_into_hand(e, 0, "rottenmouth_viper");
    grant_pool(e, 0);
    let command = cast(e, "rottenmouth_viper", vec![], vec![]);
    semantic::accepted(e, 0, &command);
    all_pass(e);
    assert_eq!(
        (zone(e, viper), e.state.stack.len()),
        (Zone::Battlefield, 1)
    );
    let object = e.state.objects.get_mut(&viper).unwrap();
    object.set_counter(CounterKind::Blight, counters);
    viper
}

#[test]
fn issue_338_viper_asks_one_opponent_every_time_before_the_next_and_acts_once() {
    let mut e = three_players(338_302);
    viper_entered(&mut e, 2);
    let bears = put_ready(&mut e, 1, "grizzly_bears");
    let thrown = inject_card_into_hand(&mut e, 1, "serra_angel");
    let giant = put_ready(&mut e, 2, "hill_giant");
    let first = all_pass(&mut e);
    assert_eq!(selectable(&first), [true, true, true]);
    branch(&mut e, 1, 0);
    // A lone candidate needs no further answer, and can't be chosen twice.
    assert_eq!(zone(&e, bears), Zone::Battlefield, "nothing moves yet");
    let offer = e.state.pending_resolution.clone().unwrap();
    assert!(offer.presentation.prompt.ends_with("(2 of 3)."));
    reject_unchanged(&mut e, 1, &select_resolution_branch(0));
    // The third time, player 1 has nothing left to sacrifice or discard.
    let next = branch(&mut e, 1, 1);
    assert_eq!(zone(&e, thrown), Zone::Hand);
    assert_eq!(find_resolution_choice(&next).unwrap().deciding_player_id, 2);
    assert!(!format!("{next:?}").contains("Serra Angel"));
    branch(&mut e, 2, 2);
    branch(&mut e, 2, 0);
    // The only creature is taken and the hand is empty, so there is no third choice. Both of
    // player 1's cards reach their graveyard in one event, in the order they choose (CR 404.3).
    answer(&mut e, 1, &[bears, thrown]);
    assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
    assert_eq!(
        [bears, thrown, giant].map(|object| zone(&e, object)),
        [Zone::Graveyard; 3]
    );
    let life: Vec<_> = e.state.players.iter().map(|player| player.life).collect();
    assert_eq!(life, [20, 16, 12]);
}

#[test]
fn issue_338_a_departed_viper_uses_its_last_known_counters() {
    let mut e = three_players(338_303);
    let viper = viper_entered(&mut e, 2);
    inject_card_into_hand(&mut e, 0, "murder");
    grant_pool(&mut e, 0);
    let murder = cast(&e, "murder", vec![], target_object(viper));
    semantic::accepted(&mut e, 0, &murder);
    all_pass(&mut e);
    assert_eq!(zone(&e, viper), Zone::Graveyard);
    all_pass(&mut e);
    let life: Vec<_> = e.state.players.iter().map(|player| player.life).collect();
    assert_eq!(life, [20, 12, 12], "two counters, and nobody could act");
}

#[test]
fn issue_338_a_leaving_opponent_ends_only_their_own_viper_choices() {
    for leaver in [1, 2] {
        let mut e = three_players(338_304);
        viper_entered(&mut e, 1);
        for player in [1, 2] {
            inject_card_into_hand(&mut e, player, "serra_angel");
            inject_card_into_hand(&mut e, player, "hill_giant");
        }
        all_pass(&mut e);
        branch(&mut e, 1, 2);
        semantic::accepted(&mut e, leaver, &concede());
        let survivor = 3 - leaver;
        if survivor == 1 {
            branch(&mut e, 1, 2);
        } else {
            branch(&mut e, 2, 2);
            branch(&mut e, 2, 2);
        }
        assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
        assert_eq!(e.state.players[survivor as usize].life, 12, "{leaver}");
    }
}

#[test]
fn issue_338_crashing_wave_divides_its_counters_and_places_them_together() {
    let mut e = three_players(338_305);
    let stun = |e: &GameEngine, id| e.state.objects[&id].counter_count(CounterKind::Stun);
    // Vorinclex halves what an opponent puts on each permanent, rounded down: three counters
    // placed together on the Giant become one, and a lone one on the Bears becomes none.
    let halved = put_ready(&mut e, 1, "hill_giant");
    put_ready(&mut e, 1, "vorinclex,_monstrous_raider");
    let lone = put_ready(&mut e, 2, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "crashing_wave");
    grant_pool(&mut e, 0);
    let mut targets = target_object(halved);
    targets.extend(target_object(lone));
    cast_with_x(&mut e, "crashing_wave", 2, targets);
    all_pass(&mut e);
    answer(&mut e, 0, &[halved]);
    assert_eq!(stun(&e, halved), 0, "counters wait for the whole division");
    // Only the first choice may be declined.
    reject_unchanged(&mut e, 0, &submit_resolution_choice(vec![]));
    answer(&mut e, 0, &[halved]);
    answer(&mut e, 0, &[lone]);
    assert_eq!((stun(&e, halved), stun(&e, lone)), (1, 0));
    assert!(e.state.stack.is_empty());
}

#[test]
fn issue_338_crashing_wave_without_targets_still_stuns_and_survives_a_departure() {
    let mut e = three_players(338_306);
    let stun = |e: &GameEngine, id| e.state.objects[&id].counter_count(CounterKind::Stun);
    let left = put_ready(&mut e, 1, "hill_giant");
    let stays = put_ready(&mut e, 2, "grizzly_bears");
    let own = put_ready(&mut e, 0, "savannah_lions");
    for creature in [left, stays, own] {
        e.state.objects.get_mut(&creature).unwrap().tapped = true;
    }
    for declined in [true, false] {
        inject_card_into_hand(&mut e, 0, "crashing_wave");
        grant_pool(&mut e, 0);
        cast_with_x(&mut e, "crashing_wave", 0, vec![]);
        all_pass(&mut e);
        reject_unchanged(&mut e, 0, &submit_resolution_choice(vec![own]));
        if declined {
            answer(&mut e, 0, &[]);
            assert!(e.state.stack.is_empty());
            assert_eq!((stun(&e, left), stun(&e, stays)), (0, 0));
        }
    }
    answer(&mut e, 0, &[left]);
    answer(&mut e, 0, &[stays]);
    semantic::accepted(&mut e, 1, &concede());
    // The leaver's creature took its assigned counter along; the rest go to the only one left.
    assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
    assert_eq!(stun(&e, stays), 3);
}

#[test]
fn issue_338_foggy_swamp_visions_copies_only_the_cards_it_exiled() {
    let mut e = three_players(338_307);
    let gone = inject_graveyard_card(&mut e, 1, "hill_giant");
    let copied = inject_graveyard_card(&mut e, 2, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "foggy_swamp_visions");
    grant_pool(&mut e, 0);
    let graveyard = |object_id| TargetRef {
        object_id,
        kind: TargetRefKind::Graveyard as i32,
        ..Default::default()
    };
    cast_with_x(
        &mut e,
        "foggy_swamp_visions",
        2,
        vec![graveyard(gone), graveyard(copied)],
    );
    // One target leaves its graveyard in response.
    e.state.players[1].graveyard.retain(|card| *card != gone);
    e.state.players[1].hand.push(gone);
    e.state.objects.get_mut(&gone).unwrap().zone = Zone::Hand;
    all_pass(&mut e);
    assert_eq!(
        (zone(&e, gone), zone(&e, copied)),
        (Zone::Hand, Zone::Exile)
    );
    let tokens: Vec<_> = e
        .state
        .objects
        .values()
        .filter(|object| object.is_token())
        .map(|object| (object.card_id.clone(), object.controller))
        .collect();
    assert_eq!(tokens, [("grizzly_bears".to_string(), 0)]);
}

/// Cast Deadly Cover-Up with six mana value of evidence and stop at its first choice.
fn cover_up(e: &mut GameEngine) {
    let evidence = inject_graveyard_card(e, 0, "colossal_dreadmaw");
    inject_card_into_hand(e, 0, "deadly_cover-up");
    grant_pool(e, 0);
    let selection = CastCostGroupSelection {
        graveyard_objects: Some(CostObjectRefs {
            objects: vec![object_ref(e, evidence)],
        }),
        ..Default::default()
    };
    let command = cast(e, "deadly_cover-up", vec![selection], vec![]);
    semantic::accepted(e, 0, &command);
    all_pass(e);
}

#[test]
fn issue_338_cover_up_searches_the_exiled_cards_owner_and_may_find_less() {
    let mut e = three_players(338_308);
    let other = inject_graveyard_card(&mut e, 2, "grizzly_bears");
    let picked = inject_graveyard_card(&mut e, 1, "forest");
    let held = inject_card_into_hand(&mut e, 1, "forest");
    let library = e.state.players[1].library.len();
    let secret = inject_card_into_hand(&mut e, 1, "serra_angel");
    cover_up(&mut e);
    let offered = &e.state.pending_resolution.as_ref().unwrap().presentation;
    assert_eq!(offered.candidates, [picked, other]);
    assert_eq!((offered.min, offered.max), (1, 1));
    let search = answer(&mut e, 0, &[picked]);
    let search = find_resolution_choice(&search).unwrap();
    // The limit is the number of cards looked at, which everyone can count, not how many match.
    assert_eq!(search.max as usize, library + 2);
    assert_eq!(search.min, 0);
    reject_unchanged(&mut e, 0, &submit_resolution_choice(vec![secret]));
    answer(&mut e, 0, &[held]);
    assert_eq!(zone(&e, held), Zone::Exile);
    assert_eq!(e.state.players[1].hand.len(), 2, "one card drawn for one");
    assert_eq!(e.state.players[1].library.len(), library - 1);
    assert!(e.state.stack.is_empty());
}

#[test]
fn issue_338_cover_up_searches_for_either_half_of_a_split_card() {
    let mut e = three_players(338_309);
    let picked = inject_graveyard_card(&mut e, 1, "assault_battery");
    let held = inject_card_into_hand(&mut e, 1, "assault_battery");
    cover_up(&mut e);
    answer(&mut e, 0, &[picked]);
    answer(&mut e, 0, &[held]);
    assert_eq!(zone(&e, held), Zone::Exile);
}

#[test]
fn issue_338_cover_up_with_no_opponents_graveyard_searches_nothing() {
    let mut e = three_players(338_310);
    let library = e.state.players[1].library.clone();
    cover_up(&mut e);
    assert!(e.state.pending_resolution.is_none() && e.state.stack.is_empty());
    assert_eq!(e.state.players[1].library, library, "nobody shuffled");
}

#[test]
fn issue_338_viper_offers_every_nonland_permanent_with_its_reduction() {
    let mut e = semantic::main_phase(338_311);
    let ring = put_ready(&mut e, 0, "sol_ring");
    let bears = put_ready(&mut e, 0, "grizzly_bears");
    put_ready(&mut e, 0, "forest");
    let (_, option) = offered(&mut e, "rottenmouth_viper");
    assert_eq!(option.kind(), CastCostOptionKind::SacrificePermanent);
    let candidates: Vec<_> = option
        .candidate_objects
        .iter()
        .map(|candidate| candidate.object.as_ref().unwrap().object_id)
        .collect();
    assert_eq!(candidates, [ring, bears]);
    assert_eq!((option.object_min, option.object_max), (1, 2));
    assert_eq!(option.generic_cost_reduction_per_object, 1);
}
