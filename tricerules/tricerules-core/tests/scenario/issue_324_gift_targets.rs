//! Issue #324: what a promised gift changes about a spell's targets, and the engine shapes the last
//! gift cards added. `card_rows/gift.ron` plays each card with and without the promise.
//!
//! CR 702.174m: targets that depend on the gift exist only when it was promised. CR 608.2b reads
//! the shape the spell was cast with, and CR 707.10 gives a copy the same shape.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    self as rv1, cast_cost_group_selection::SelectedObject, LegalActions, SpellTargets,
};

fn promise(player: u32) -> Vec<CastCostGroupSelection> {
    vec![CastCostGroupSelection {
        selected_object: Some(SelectedObject::PlayerId(player)),
        ..Default::default()
    }]
}

fn gift_cast(
    engine: &GameEngine,
    card: &str,
    targets: Vec<TargetRef>,
    gift: Option<u32>,
) -> RuledCommand {
    cast_spell_with_cast_cost_groups(
        hand_index_for_card(engine, 0, card),
        targets,
        gift.map(promise).unwrap_or_default(),
    )
}

/// Puts the card and its mana in player 0's hands, then casts it.
fn cast(engine: &mut GameEngine, card: &str, targets: Vec<TargetRef>, gift: Option<u32>) -> u32 {
    ready(engine, card);
    let command = gift_cast(engine, card, targets, gift);
    engine
        .apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("cast {card}: {error}"));
    engine.state.stack.last().unwrap().id
}

fn ready(engine: &mut GameEngine, card: &str) {
    let cost = tricerules_cards::registry::global()
        .get(card)
        .unwrap()
        .primary_face()
        .mana_cost
        .to_string();
    inject_card_into_hand(engine, 0, card);
    give_mana(engine, 0, gift_for(&cost));
}

fn legal(engine: &mut GameEngine, player: i32) -> LegalActions {
    engine
        .initial_response_batch()
        .legal_by_player
        .remove(&player)
        .expect("legal actions")
}

fn offered(engine: &mut GameEngine, card: &str) -> (bool, SpellTargets) {
    let slot = hand_index_for_card(engine, 0, card) as u32;
    let legal = legal(engine, 0);
    let action = legal
        .hand_actions
        .iter()
        .find(|action| action.hand_index == slot && action.cost_choices.is_some())
        .expect("the spell can be cast");
    let option = &action.cost_choices.as_ref().unwrap().cast_cost_groups[0].options[0];
    (
        option.selectable,
        legal.valid_targets_by_hand_slot[&(slot << 8)].clone(),
    )
}

/// Player 1 crews a Vehicle in player 0's main phase, which leaves player 0 with priority.
fn crewed_vehicle(engine: &mut GameEngine) -> u32 {
    let vehicle = inject_permanent_on_battlefield(engine, 1, "aradara_express");
    let crew: Vec<_> = (0..2)
        .map(|_| inject_creature_on_battlefield(engine, 1, "grizzly_bears"))
        .collect();
    engine.apply_scenario_command(0, &pass()).unwrap();
    let mut command = activate_ability_for(engine, vehicle, 0, vec![]);
    if let Some(Cmd::ActivateAbility(activate)) = &mut command.cmd {
        activate.cost_selections = vec![rv1::CostSelection {
            cost_index: 0,
            selection: Some(rv1::cost_selection::Selection::BattlefieldObjects(
                rv1::CostObjectRefs {
                    objects: crew
                        .iter()
                        .map(|&object_id| rv1::CostObjectRef {
                            object_id,
                            zone_change_generation: generation_of(engine, object_id),
                        })
                        .collect(),
                },
            )),
        }];
    }
    engine.apply_scenario_command(1, &command).expect("crew");
    pass_both_players(engine);
    vehicle
}

#[test]
fn an_unpromised_target_must_still_be_a_creature_when_the_spell_resolves() {
    for (gift, zone) in [(None, Zone::Battlefield), (Some(1), Zone::Hand)] {
        let mut engine = engine_at_main1(324_101, None);
        let vehicle = crewed_vehicle(&mut engine);
        cast(
            &mut engine,
            "into_the_flood_maw",
            target_object(vehicle),
            gift,
        );
        engine.state.continuous_effects.clear();
        pass_both_players(&mut engine);
        assert_eq!(
            engine.state.objects[&vehicle].zone, zone,
            "CR 608.2b: gift {gift:?} decides whether a noncreature is a legal target"
        );
        assert_eq!(
            battlefield_token_oids(&engine, 1, "fish_u_1_1").len(),
            usize::from(gift.is_some())
        );
    }
}

/// A land that became a creature fits the unpromised wording and not the promised one.
#[test]
fn an_animated_land_is_a_target_only_without_the_promise() {
    let mut engine = engine_at_main1(324_102, None);
    let ravine = inject_permanent_on_battlefield(&mut engine, 1, "raging_ravine");
    let ring = inject_permanent_on_battlefield(&mut engine, 1, "sol_ring");
    give_mana(&mut engine, 1, gift_for("{2}{R}{G}"));
    engine.apply_scenario_command(0, &pass()).unwrap();
    let animate = activate_ability_for(&engine, ravine, 1, vec![]);
    engine.apply_scenario_command(1, &animate).expect("animate");
    pass_both_players(&mut engine);

    ready(&mut engine, "into_the_flood_maw");
    let (_, targets) = offered(&mut engine, "into_the_flood_maw");
    assert_eq!(targets.groups[0].valid_permanent_ids, [ravine, ring]);
    let [linked] = targets.cast_cost_requirements.as_slice() else {
        panic!("{targets:?}");
    };
    let ids = |targets: &[rv1::TargetCandidateRef]| -> Vec<_> {
        targets.iter().map(|target| target.object_id).collect()
    };
    assert_eq!(ids(&linked.excluded_targets), [ravine]);
    assert_eq!(ids(&linked.affected_targets), [ring]);
    let promised = gift_cast(
        &engine,
        "into_the_flood_maw",
        target_object(ravine),
        Some(1),
    );
    reject_unchanged(&mut engine, 0, &promised);
    let unpromised = gift_cast(&engine, "into_the_flood_maw", target_object(ravine), None);
    engine.apply_scenario_command(0, &unpromised).expect("cast");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&ravine].zone, Zone::Hand);
}

#[test]
fn a_gift_that_needs_more_targets_than_exist_is_not_offered() {
    let mut engine = engine_at_main1(324_103, None);
    let first = inject_permanent_on_battlefield(&mut engine, 1, "sol_ring");
    ready(&mut engine, "wear_down");
    let (selectable, targets) = offered(&mut engine, "wear_down");
    assert!(!selectable, "one artifact can't be two targets");
    assert_eq!((targets.groups[0].min, targets.groups[0].max), (1, 1));

    let second = inject_permanent_on_battlefield(&mut engine, 1, "rest_in_peace");
    let (selectable, targets) = offered(&mut engine, "wear_down");
    assert!(selectable);
    let promised = targets.groups[0].required_cast_cost.as_ref().unwrap();
    assert_eq!((promised.min, promised.max), (2, 2));
    assert_eq!(targets.groups[0].valid_permanent_ids, [first, second]);
}

/// CR 707.10c: the copy was promised or not exactly as the original was.
#[test]
fn a_copy_keeps_the_unpromised_target_shape() {
    let mut engine = engine_at_main1(324_104, None);
    let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut engine, 1, "giant_spider");
    let ring = inject_permanent_on_battlefield(&mut engine, 1, "sol_ring");
    let original = cast(
        &mut engine,
        "into_the_flood_maw",
        target_object(bears),
        None,
    );
    ready(&mut engine, "twincast");
    let slot = hand_index_for_card(&engine, 0, "twincast");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(original)))
        .expect("Twincast");
    pass_both_players(&mut engine);
    let pending = engine.state.pending_resolution.as_ref();
    let candidates = pending.map(|pending| pending.presentation.candidates.clone());
    if let Some(candidates) = candidates {
        assert!(!candidates.contains(&ring), "{candidates:?}");
    }
    reject_unchanged(&mut engine, 0, &submit_resolution_choice(vec![ring]));
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![other]))
        .expect("a new creature target");
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.objects[&other].zone, Zone::Hand);
    assert_eq!(engine.state.objects[&bears].zone, Zone::Hand);
    assert_eq!(engine.state.objects[&ring].zone, Zone::Battlefield);
}

/// CR 702.11c: only the caster is protected, and only from the opponents of the caster.
#[test]
fn dawns_truce_makes_one_player_untargetable_by_their_opponents() {
    let mut engine = three_player_main1(324_105);
    cast(&mut engine, "dawns_truce", vec![], None);
    resolve_entire_stack_three_player(&mut engine);
    engine.apply_scenario_command(0, &pass()).unwrap();
    inject_card_into_hand(&mut engine, 1, "lightning_bolt");
    give_mana(&mut engine, 1, gift_for("{R}"));
    let slot = hand_index_for_card(&engine, 1, "lightning_bolt");
    let offer = legal(&mut engine, 1).valid_targets_by_hand_slot[&((slot as u32) << 8)].clone();
    assert_eq!(offer.groups[0].valid_player_ids, [1, 2]);
    reject_unchanged(&mut engine, 1, &cast_spell(slot, target_player(0)));
    engine
        .apply_scenario_command(1, &cast_spell(slot, target_player(2)))
        .expect("another player is a legal target");

    // Its own controller still can.
    let mut engine = engine_at_main1(324_106, None);
    cast(&mut engine, "dawns_truce", vec![], None);
    pass_both_players(&mut engine);
    ready(&mut engine, "lightning_bolt");
    let slot = hand_index_for_card(&engine, 0, "lightning_bolt");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_player(0)))
        .expect("you can target yourself");
}

/// CR 611.2c: the sweep is fixed on resolution, while the caster's own hexproof lasts the turn.
#[test]
fn dawns_truce_does_not_protect_a_permanent_that_arrives_later() {
    let mut engine = engine_at_main1(324_107, None);
    let early = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast(&mut engine, "dawns_truce", vec![], Some(1));
    pass_both_players(&mut engine);
    let late = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    for keyword in [Keyword::Hexproof, Keyword::Indestructible] {
        assert!(engine.effective_has_keyword(early, keyword));
        assert!(!engine.effective_has_keyword(late, keyword));
    }
}

fn heist(card: &str, gift: Option<u32>, seed: u64) -> (GameEngine, u32) {
    let mut engine = engine_at_main1(seed, None);
    let stolen = inject_card_into_hand(&mut engine, 1, card);
    let command_target = target_player(1);
    cast(&mut engine, "cruelclaws_heist", command_target, gift);
    pass_both_players(&mut engine);
    let choice = engine.state.pending_resolution.as_ref().unwrap();
    assert_eq!(choice.deciding_player, 0, "the caster chooses");
    let forest = engine.state.players[1]
        .hand
        .iter()
        .copied()
        .find(|id| engine.state.objects[id].card_id == "forest")
        .unwrap();
    reject_unchanged(&mut engine, 0, &submit_resolution_choice(vec![forest]));
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![stolen]))
        .expect("choose the nonland card");
    assert_eq!(engine.state.objects[&stolen].zone, Zone::Exile);
    (engine, stolen)
}

fn cast_from_exile(
    engine: &mut GameEngine,
    player: i32,
    object_id: u32,
    targets: Vec<TargetRef>,
) -> Option<RuledCommand> {
    let action = legal(engine, player)
        .zone_cast_actions
        .into_iter()
        .find(|action| action.object_id == object_id)?;
    Some(RuledCommand {
        cmd: Some(Cmd::CastSpell(rv1::CastSpell {
            source: Some(exile_cast_source(
                object_id,
                generation_of(engine, object_id),
            )),
            face_index: action.face_index,
            cast_method: action.cast_method,
            casting_permission_id: action.casting_permission_id,
            targets,
            ..Default::default()
        })),
    })
}

/// CR 118.14: mana of any type pays colored, colorless and hybrid symbols, but {S} still needs
/// mana from a snow source (CR 107.4h).
#[test]
fn a_promised_heist_casts_the_card_with_mana_of_any_type() {
    for (card, black, castable) in [
        ("lightning_bolt", 1, true),
        ("spatial_contortion", 2, true),
        ("icehide_golem", 3, false),
    ] {
        let (mut engine, stolen) = heist(card, Some(1), 324_108);
        assert!(
            cast_from_exile(&mut engine, 1, stolen, vec![]).is_none(),
            "{card}: its owner has no permission"
        );
        let bears = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        engine.state.players[0].mana_pool.ordinary_mut().black = black;
        let command = cast_from_exile(&mut engine, 0, stolen, target_object(bears));
        if !castable {
            if let Some(command) = command {
                reject_unchanged(&mut engine, 0, &command);
            }
            continue;
        }
        engine
            .apply_scenario_command(0, &command.expect("offered"))
            .unwrap_or_else(|error| panic!("{card}: {error}"));
        assert_eq!(engine.state.players[0].mana_pool.ordinary_mut().black, 0);
        pass_both_players(&mut engine);
        assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard, "{card}");
        assert_eq!(engine.state.objects[&stolen].zone, Zone::Graveyard);
    }
}

/// The permission covers the spell cast with it, never the caster's other spells.
#[test]
fn any_type_mana_applies_only_to_the_heisted_card() {
    let (mut engine, stolen) = heist("lightning_bolt", Some(1), 324_109);
    inject_card_into_hand(&mut engine, 0, "shock");
    engine.state.players[0].mana_pool.ordinary_mut().black = 1;
    let slot = hand_index_for_card(&engine, 0, "shock");
    reject_unchanged(&mut engine, 0, &cast_spell(slot, target_player(1)));

    // It lasts past the turn it was granted in.
    advance_to_next_own_main1(&mut engine);
    engine.state.players[0].mana_pool.ordinary_mut().black = 1;
    let command = cast_from_exile(&mut engine, 0, stolen, target_player(1)).expect("still offered");
    engine.apply_scenario_command(0, &command).expect("cast");
}

/// Creatures convoke by color as usual, and mana of any type pays what is left.
#[test]
fn a_heisted_convoke_spell_mixes_tapped_creatures_with_any_type_mana() {
    let (mut engine, stolen) = heist("appeal_to_eirdu", Some(1), 324_110);
    let creatures: Vec<_> = (0..3)
        .map(|_| inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears"))
        .collect();
    engine.state.players[0].mana_pool.ordinary_mut().black = 1;
    let mut command =
        cast_from_exile(&mut engine, 0, stolen, target_object(creatures[0])).expect("offered");
    let object_ref = |engine: &GameEngine, object_id| rv1::CostObjectRef {
        object_id,
        zone_change_generation: generation_of(engine, object_id),
    };
    if let Some(Cmd::CastSpell(spell)) = &mut command.cmd {
        spell.payment = Some(rv1::PaymentSelection {
            source: Some(object_ref(&engine, stolen)),
            expected_state_revision: engine.state.command_index,
            convoke: creatures
                .iter()
                .map(|&oid| rv1::ObjectPaymentContribution {
                    object: Some(object_ref(&engine, oid)),
                    kind: rv1::ObjectPaymentKind::Generic as i32,
                })
                .collect(),
            mana: Some(rv1::PaymentMana {
                b: 1,
                ..Default::default()
            }),
            ..Default::default()
        });
    }
    engine
        .apply_scenario_command(0, &command)
        .expect("three creatures and one black mana pay {3}{W}");
    pass_both_players(&mut engine);
    assert_eq!(engine.effective_power(creatures[0]), Some(4));
}

#[test]
fn an_unpromised_heist_only_exiles_the_card() {
    let (mut engine, stolen) = heist("lightning_bolt", None, 324_111);
    engine.state.players[0].mana_pool.ordinary_mut().red = 1;
    for player in [0, 1] {
        assert!(cast_from_exile(&mut engine, player, stolen, vec![]).is_none());
    }
}

/// "A creature card put into your graveyard this way": the owner's graveyard decides, not who
/// controlled the creature. Tokens and creatures that were exiled instead can't come back.
#[test]
fn starfall_invocation_offers_only_cards_that_reached_its_casters_graveyard() {
    let mut engine = engine_at_main1(324_112, None);
    let lent = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let borrowed = inject_creature_on_battlefield(&mut engine, 1, "giant_spider");
    for (object, from, to) in [(lent, 0_usize, 1_usize), (borrowed, 1, 0)] {
        engine.state.players[from]
            .battlefield
            .retain(|id| *id != object);
        engine.state.players[to].battlefield.push(object);
        engine.state.objects.get_mut(&object).unwrap().controller = to as i32;
    }
    inject_creature_on_battlefield(&mut engine, 0, "human_w_1_1");
    cast(&mut engine, "starfall_invocation", vec![], Some(1));
    pass_both_players(&mut engine);
    let choice = engine.state.pending_resolution.as_ref().unwrap();
    assert_eq!(choice.presentation.candidates, [lent]);
    assert_eq!(choice.presentation.min, 1, "the return isn't optional");
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![lent]))
        .unwrap();
    let returned = &engine.state.objects[&lent];
    assert_eq!((returned.zone, returned.controller), (Zone::Battlefield, 0));

    let mut engine = engine_at_main1(324_113, None);
    inject_permanent_on_battlefield(&mut engine, 0, "rest_in_peace");
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    cast(&mut engine, "starfall_invocation", vec![], Some(1));
    pass_both_players(&mut engine);
    assert!(engine.state.pending_resolution.is_none());
    assert!(engine.state.stack.is_empty());
    assert_eq!(engine.state.objects[&bears].zone, Zone::Exile);
}

#[test]
fn coiling_rebirths_token_is_a_1_1_copy() {
    let mut engine = engine_at_main1(324_114, None);
    let spider = inject_graveyard_card(&mut engine, 0, "giant_spider");
    let target = vec![target_in_group(0, spider)];
    cast(&mut engine, "coiling_rebirth", target, Some(1));
    pass_both_players(&mut engine);
    let mut tokens = battlefield_token_oids(&engine, 0, "giant_spider");
    tokens.retain(|id| engine.state.objects[id].is_token());
    let [token] = tokens.as_slice() else {
        panic!("one token copy: {tokens:?}");
    };
    assert_eq!(
        (
            engine.effective_power(*token),
            engine.effective_toughness(*token)
        ),
        (Some(1), Some(1))
    );
    assert!(engine.effective_has_keyword(*token, Keyword::Reach));
    assert_eq!(
        engine.effective_power(spider),
        Some(2),
        "the card is unchanged"
    );
}

/// CR 101.2 and 601.3: the ban covers every player, including the one who made it.
#[test]
fn a_promised_bilbos_gambit_stops_every_player() {
    let mut engine = engine_at_main1(324_115, None);
    let bolt = cast(&mut engine, "lightning_bolt", target_player(1), None);
    cast(&mut engine, "bilbos_gambit", target_object(bolt), Some(1));
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Hand);
    for player in [0_usize, 1] {
        ready_for(&mut engine, player, "lightning_bolt");
        if player == 1 {
            engine.apply_scenario_command(0, &pass()).unwrap();
        }
        let slot = hand_index_for_card(&engine, player, "lightning_bolt");
        reject_unchanged(
            &mut engine,
            player as i32,
            &cast_spell(slot, target_player(1)),
        );
    }
}

fn ready_for(engine: &mut GameEngine, player: usize, card: &str) {
    inject_card_into_hand(engine, player, card);
    give_mana(engine, player as i32, gift_for("{R}"));
}

/// CR 613.7: a later effect that grants flying applies after the Sword's removal.
#[test]
fn starforged_sword_removes_only_earlier_flying() {
    let mut engine = engine_at_main1(324_116, None);
    let crow = inject_creature_on_battlefield(&mut engine, 0, "storm_crow");
    cast(&mut engine, "starforged_sword", vec![], None);
    pass_both_players(&mut engine);
    let sword = battlefield_object_for_card(&engine, 0, "starforged_sword");
    give_mana(&mut engine, 0, gift_for("{3}"));
    let equip = activate_ability_for(&engine, sword, 0, target_object(crow));
    engine.apply_scenario_command(0, &equip).expect("equip");
    pass_both_players(&mut engine);
    assert!(!engine.effective_has_keyword(crow, Keyword::Flying));
    cast(&mut engine, "jump", target_object(crow), None);
    pass_both_players(&mut engine);
    assert!(engine.effective_has_keyword(crow, Keyword::Flying));
}
