//! Issue #442 — casting cards exiled with a permanent (CR 601.3b, 607.2a, 609.4b). Azula, Cunning
//! Usurper gives a live permission and has the opponent choose what they lose; Boiling Rock Rioter
//! offers one paid cast while its trigger resolves (CR 608.2g).
use super::helpers::*;
use super::issue_339_conditional_investigate::{
    apply, cast_from_hand, decline, game, resolve_top, zone,
};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;

const AZULA: &str = "azula,_cunning_usurper";
const RIOTER: &str = "boiling_rock_rioter";

fn colors(mana: &str) -> ManaGift {
    gift_for(mana)
}

/// Casts Azula targeting player 1 and stops at the opponent's first choice, if there is one.
fn azula_enters(e: &mut GameEngine) -> (u32, Option<ResolutionChoiceRequired>) {
    let azula = cast_from_hand(e, 0, AZULA, vec![]);
    resolve_top(e);
    if e.state.stack.is_empty() {
        apply(e, 0, &choose_trigger_targets(target_player(1)));
    }
    let choice = find_resolution_choice(&resolve_top(e));
    for player in &mut e.state.players {
        player.mana_pool = Default::default();
    }
    (azula, choice)
}

/// Azula with player 1's Grizzly Bears and `card` exiled, in player 0's first main phase.
fn azula_exiles(seed: u64, card: &str) -> (GameEngine, u32, u32, u32) {
    let mut e = game(seed, &[0, 1]);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = inject_graveyard_card(&mut e, 1, card);
    let (azula, _) = azula_enters(&mut e);
    // Their only creature is chosen without a prompt.
    apply(&mut e, 1, &submit_resolution_choice(vec![card]));
    assert_eq!(
        (zone(&e, bears), zone(&e, card)),
        (Zone::Exile, Zone::Exile)
    );
    assert!(e.state.stack.is_empty());
    (e, azula, bears, card)
}

fn offers(e: &mut GameEngine, player: i32, card: u32) -> Vec<rv1::LegalZoneCastAction> {
    e.initial_response_batch().legal_by_player[&player]
        .zone_cast_actions
        .iter()
        .filter(|action| action.object_id == card)
        .cloned()
        .collect()
}

fn announcement(e: &GameEngine, offer: &rv1::LegalZoneCastAction) -> rv1::SpellCastAnnouncement {
    rv1::SpellCastAnnouncement {
        source: Some(exile_cast_source(
            offer.object_id,
            generation_of(e, offer.object_id),
        )),
        cast_method: offer.cast_method,
        face_index: offer.face_index,
        casting_permission_id: offer.casting_permission_id,
        ..Default::default()
    }
}

fn cast(e: &GameEngine, offer: &rv1::LegalZoneCastAction, targets: Vec<TargetRef>) -> RuledCommand {
    let spell = announcement(e, offer);
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: spell.source,
            cast_method: spell.cast_method,
            face_index: spell.face_index,
            casting_permission_id: spell.casting_permission_id,
            targets,
            ..Default::default()
        })),
    }
}

fn commit(e: &GameEngine) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CommitSpellCast(rv1::CommitSpellCast {
            transaction_id: e.state.pending_spell_cast.as_ref().unwrap().transaction_id,
            ..Default::default()
        })),
    }
}

// ---- Azula, Cunning Usurper ----

#[test]
fn azulas_opponent_chooses_their_own_nontoken_creature_then_nonland_graveyard_card() {
    let mut e = game(442_001, &[0, 1]);
    let mine = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let creatures = [
        inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"),
        inject_creature_on_battlefield(&mut e, 1, "savannah_lions"),
    ];
    cast_from_hand(&mut e, 0, "raise_the_alarm", vec![]);
    resolve_top(&mut e);
    answer_simultaneous_entry_order_in_engine_order(&mut e);
    for token in battlefield_token_oids(&e, 0, "soldier_w_1_1") {
        let token = e.state.objects.get_mut(&token).unwrap();
        (token.controller, token.base_controller) = (1, 1);
    }
    inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let cards = [
        inject_graveyard_card(&mut e, 1, "lightning_bolt"),
        inject_graveyard_card(&mut e, 1, "divination"),
    ];
    inject_graveyard_card(&mut e, 1, "forest");

    let (_, choice) = azula_enters(&mut e);
    let choice = choice.expect("the creature");
    assert_eq!(choice.deciding_player_id, 1);
    let mut offered = choice.candidate_object_ids;
    offered.sort_unstable();
    assert_eq!(offered, creatures);
    let answer = submit_resolution_choice(vec![creatures[1]]);
    reject_unchanged(&mut e, 0, &answer);
    let choice = find_resolution_choice(&apply(&mut e, 1, &answer)).expect("the card");
    assert_eq!(zone(&e, creatures[1]), Zone::Exile, "exiled first");
    assert_eq!(
        (choice.deciding_player_id, choice.min, choice.max),
        (1, 1, 1)
    );
    assert_eq!(choice.choice_kind(), ChoiceKind::GraveyardCards);
    assert_eq!(choice.candidate_object_ids, cards);
    let answer = submit_resolution_choice(vec![cards[0]]);
    reject_unchanged(&mut e, 0, &answer);
    apply(&mut e, 1, &answer);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(zone(&e, cards[0]), Zone::Exile);
    assert_eq!(zone(&e, creatures[0]), Zone::Battlefield);
    assert_eq!(zone(&e, mine), Zone::Battlefield);
    assert_eq!(offers(&mut e, 0, creatures[1]).len(), 1);
}

#[test]
fn azulas_opponent_exiles_whichever_of_the_two_they_have() {
    let mut e = game(442_002, &[0, 1]);
    let bolt = inject_graveyard_card(&mut e, 1, "lightning_bolt");
    let (_, choice) = azula_enters(&mut e);
    assert_eq!(choice.expect("the card").candidate_object_ids, [bolt]);
    apply(&mut e, 1, &submit_resolution_choice(vec![bolt]));
    assert_eq!(offers(&mut e, 0, bolt).len(), 1);

    let mut e = game(442_003, &[0, 1]);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let (_, choice) = azula_enters(&mut e);
    assert!(choice.is_none(), "one creature is no choice");
    assert_eq!(zone(&e, bears), Zone::Exile);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(offers(&mut e, 0, bears).len(), 1);
}

#[test]
fn azulas_controller_casts_the_cards_with_any_mana_and_flash_on_their_own_turns() {
    let (mut e, _, bears, divination) = azula_exiles(442_004, "divination");
    let unrelated = inject_exiled_card(&mut e, 1, "grizzly_bears");
    assert!(
        offers(&mut e, 0, unrelated).is_empty(),
        "not exiled with Azula"
    );
    assert!(
        offers(&mut e, 1, bears).is_empty(),
        "\"you\" is Azula's controller"
    );

    // Not on the opponent's turn, even with flash.
    advance_to_main1_for(&mut e, 1);
    let priority = e.state.priority_player_id();
    apply(&mut e, priority, &pass());
    assert_eq!(e.state.priority_player_id(), 0);
    assert!(offers(&mut e, 0, bears).is_empty());

    advance_to_main1_for(&mut e, 0);
    advance_main1_to_declare_attackers(&mut e);
    apply(&mut e, 0, &declare_attackers(vec![]));
    while e.state.turn_step != TurnStep::EndCombat && e.state.turn_step != TurnStep::Main2 {
        pass_priority_round(&mut e);
    }
    e.state.turn_step = TurnStep::EndCombat;
    let [offer] = offers(&mut e, 0, bears).try_into().expect("one offer");
    assert_eq!(offer.cast_method, CastMethod::Normal as i32);
    assert_eq!(offer.cost, "{1}{G}");
    assert!(!offer.base_cost_unpayable);
    let command = cast(&e, &offer, vec![]);
    reject_unchanged(&mut e, 0, &command);
    give_mana(&mut e, 0, colors("{R}{R}"));
    apply(&mut e, 0, &command);
    assert_eq!(zone(&e, bears), Zone::Stack);

    // A sorcery above it on the stack, in the combat phase.
    let [offer] = offers(&mut e, 0, divination).try_into().expect("flash");
    give_mana(&mut e, 0, colors("{R}{R}{R}"));
    let command = cast(&e, &offer, vec![]);
    apply(&mut e, 0, &command);
    let hand = hand_size(&e, 0);
    resolve_top(&mut e);
    assert_eq!(hand_size(&e, 0), hand + 2);
    assert_eq!(zone(&e, divination), Zone::Graveyard);
    resolve_top(&mut e);
    assert_eq!(zone(&e, bears), Zone::Battlefield);
    assert_eq!(e.state.objects[&bears].controller, 0);
    assert_eq!(e.state.objects[&bears].owner, 1);

    // CR 400.7: exiled again by something else, it isn't the card Azula exiled.
    cast_from_hand(&mut e, 0, "swords_to_plowshares", target_object(bears));
    resolve_top(&mut e);
    assert_eq!(zone(&e, bears), Zone::Exile);
    assert!(offers(&mut e, 0, bears).is_empty());
}

#[test]
fn azulas_permission_follows_her_control_and_ends_with_her() {
    let (mut e, azula, bears, _) = azula_exiles(442_005, "lightning_bolt");
    advance_to_main1_for(&mut e, 1);
    cast_from_hand(&mut e, 1, "control_magic", target_object(azula));
    resolve_top(&mut e);
    assert_eq!(
        offers(&mut e, 1, bears).len(),
        1,
        "her new controller's turn"
    );
    assert!(offers(&mut e, 0, bears).is_empty());
    advance_to_main1_for(&mut e, 0);
    assert!(offers(&mut e, 0, bears).is_empty());
    assert!(offers(&mut e, 1, bears).is_empty());

    // Blinked, she is a new object with no memory of the cards.
    let (mut e, azula, bears, bolt) = azula_exiles(442_006, "lightning_bolt");
    cast_from_hand(&mut e, 0, "cloudshift", target_object(azula));
    resolve_top(&mut e);
    if e.state.stack.is_empty() {
        apply(&mut e, 0, &choose_trigger_targets(target_player(1)));
    }
    resolve_top(&mut e);
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(zone(&e, azula), Zone::Battlefield);
    assert!(offers(&mut e, 0, bears).is_empty() && offers(&mut e, 0, bolt).is_empty());
}

#[test]
fn azula_leaving_while_the_spell_is_paid_for_ends_mana_of_any_type() {
    let (mut e, azula, bears, _) = azula_exiles(442_007, "lightning_bolt");
    let [offer] = offers(&mut e, 0, bears).try_into().expect("one offer");
    let begin = RuledCommand {
        cmd: Some(Cmd::BeginSpellCast(rv1::BeginSpellCast {
            announcement: Some(announcement(&e, &offer)),
        })),
    };
    apply(&mut e, 0, &begin);
    move_permanent_to_graveyard(&mut e, 0, azula);
    give_mana(&mut e, 0, colors("{R}{R}"));
    let commit = commit(&e);
    assert!(e.apply_scenario_command(0, &commit).is_err());
    give_mana(&mut e, 0, colors("{G}"));
    apply(&mut e, 0, &commit);
    assert_eq!(zone(&e, bears), Zone::Stack, "the cast itself stays legal");
}

#[test]
fn azulas_ability_finishes_when_the_choosing_opponent_leaves() {
    for at_graveyard_choice in [false, true] {
        let mut e = game(442_008, &[0, 1, 2]);
        let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        inject_creature_on_battlefield(&mut e, 1, "savannah_lions");
        inject_graveyard_card(&mut e, 1, "lightning_bolt");
        azula_enters(&mut e);
        if at_graveyard_choice {
            apply(&mut e, 1, &submit_resolution_choice(vec![bears]));
        }
        assert_eq!(
            e.state.pending_resolution.as_ref().unwrap().deciding_player,
            1
        );
        apply(&mut e, 1, &concede());
        // Another player makes the departed player's permanent choice (CR 800.4i).
        for _ in 0..2 {
            let Some(pending) = e.state.pending_resolution.as_ref() else {
                break;
            };
            assert_ne!(pending.deciding_player, 1);
            let (player, first) = (pending.deciding_player, pending.presentation.candidates[0]);
            apply(&mut e, player, &submit_resolution_choice(vec![first]));
        }
        assert!(
            e.state.pending_resolution.is_none(),
            "{at_graveyard_choice}"
        );
        assert!(e.state.stack.is_empty(), "{at_graveyard_choice}");
        let priority = e.state.priority_player_id();
        apply(&mut e, priority, &pass());
    }
}

// ---- Boiling Rock Rioter ----

fn exile_with(e: &mut GameEngine, rioter: u32, tapped: u32, card: u32) -> Result<(), String> {
    let mut target = target_object(card);
    target[0].kind = TargetRefKind::Graveyard as i32;
    target[0].expected_zone_change_generation = Some(generation_of(e, card));
    let mut command = activate_ability_for(e, rioter, 0, target);
    let Some(Cmd::ActivateAbility(activate)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activate.cost_selections = vec![tap_cost(e, tapped)];
    e.apply_scenario_command(0, &command)
        .map_err(|error| error.to_string())?;
    resolve_top(e);
    Ok(())
}

fn tap_cost(e: &GameEngine, object_id: u32) -> CostSelection {
    CostSelection {
        cost_index: 0,
        selection: Some(rv1::cost_selection::Selection::BattlefieldObjects(
            rv1::CostObjectRefs {
                objects: vec![rv1::CostObjectRef {
                    object_id,
                    zone_change_generation: generation_of(e, object_id),
                }],
            },
        )),
    }
}

/// Player 0's Rioter with these graveyard cards exiled by it, each paid for by a fresh Ally.
fn rioter_exiles<const N: usize>(e: &mut GameEngine, cards: [(usize, &str); N]) -> (u32, [u32; N]) {
    let rioter = inject_creature_on_battlefield(e, 0, RIOTER);
    let exiled = cards.map(|(owner, card)| {
        let card = inject_graveyard_card(e, owner, card);
        let ally = inject_creature_on_battlefield(e, 0, "cliffside_lookout");
        exile_with(e, rioter, ally, card).unwrap();
        assert_eq!(zone(e, card), Zone::Exile);
        card
    });
    (rioter, exiled)
}

/// Attacks with Rioter and resolves its triggers to the offer, if there is one.
fn attack(e: &mut GameEngine, rioter: u32) -> Option<ResolutionChoiceRequired> {
    e.state.objects.get_mut(&rioter).unwrap().summoning_sick = false;
    advance_main1_to_declare_attackers(e);
    apply(e, 0, &declare_attackers(vec![rioter]));
    answer_trigger_order_in_engine_order(e);
    for _ in 0..2 {
        if e.state.stack.is_empty() {
            break;
        }
        if let Some(choice) = find_resolution_choice(&resolve_top(e)) {
            return Some(choice);
        }
    }
    None
}

fn begin(
    e: &mut GameEngine,
    card: u32,
    change: impl Fn(&mut rv1::SpellCastAnnouncement),
) -> RuledCommand {
    let mut spell = rv1::SpellCastAnnouncement {
        source: Some(exile_cast_source(card, generation_of(e, card))),
        cast_method: CastMethod::Normal as i32,
        ..Default::default()
    };
    change(&mut spell);
    let mut command = submit_resolution_choice(vec![]);
    let Some(Cmd::SubmitResolutionChoice(answer)) = command.cmd.as_mut() else {
        unreachable!()
    };
    answer.decision = ResolutionChoiceDecision::CastSpell as i32;
    answer.spell_cast_announcement = Some(spell);
    command
}

#[test]
fn rioter_taps_any_untapped_ally_to_exile_a_card_from_any_graveyard() {
    let mut e = game(442_101, &[0, 1]);
    let rioter = inject_creature_on_battlefield(&mut e, 0, RIOTER);
    e.state.objects.get_mut(&rioter).unwrap().summoning_sick = true;
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let their_ally = inject_creature_on_battlefield(&mut e, 1, "cliffside_lookout");
    let forest = inject_graveyard_card(&mut e, 1, "forest");
    let opt = inject_graveyard_card(&mut e, 0, "opt");
    for not_yours_or_not_an_ally in [bears, their_ally] {
        assert!(exile_with(&mut e, rioter, not_yours_or_not_an_ally, forest).is_err());
    }
    exile_with(&mut e, rioter, rioter, forest).expect("its own cost has no {T}");
    assert!(e.state.objects[&rioter].tapped);
    assert_eq!(zone(&e, forest), Zone::Exile);
    assert!(exile_with(&mut e, rioter, rioter, opt).is_err(), "tapped");
}

#[test]
fn rioter_casts_one_owned_ally_for_its_cost_as_the_trigger_resolves() {
    let mut e = game(442_102, &[0, 1]);
    let (rioter, [ally, second, bears, theirs]) = rioter_exiles(
        &mut e,
        [
            (0, "kazandu_blademaster"),
            (0, "hada_freeblade"),
            (0, "grizzly_bears"),
            (1, "hada_freeblade"),
        ],
    );
    let elsewhere = inject_exiled_card(&mut e, 0, "hada_freeblade");
    assert!(
        offers(&mut e, 0, ally).is_empty(),
        "only as the trigger resolves"
    );
    let choice = attack(&mut e, rioter).expect("the offer");
    assert_eq!(choice.choice_kind(), ChoiceKind::SpecialCast);
    assert_eq!(
        (choice.deciding_player_id, choice.min, choice.max),
        (0, 0, 1)
    );
    let mut offered = choice.candidate_object_ids;
    offered.sort_unstable();
    assert_eq!(offered, [ally, second]);
    let [offer] = offers(&mut e, 0, ally).try_into().expect("one offer");
    assert_eq!(offer.cast_method, CastMethod::Normal as i32);
    assert_eq!(offer.cost, "{W}{W}");
    for wrong in [bears, theirs, elsewhere] {
        let command = begin(&mut e, wrong, |_| {});
        reject_unchanged(&mut e, 0, &command);
    }
    let free = begin(&mut e, ally, |spell| {
        spell.cast_method = CastMethod::WithoutManaCost as i32;
    });
    reject_unchanged(&mut e, 0, &free);

    // The cost is owed, and cancelling keeps the offer.
    let command = begin(&mut e, ally, |_| {});
    apply(&mut e, 0, &command);
    let pay = commit(&e);
    assert!(e.apply_scenario_command(0, &pay).is_err());
    let cancel = RuledCommand {
        cmd: Some(Cmd::CancelSpellCast(rv1::CancelSpellCast {
            transaction_id: e.state.pending_spell_cast.as_ref().unwrap().transaction_id,
        })),
    };
    let choice = find_resolution_choice(&apply(&mut e, 0, &cancel)).expect("still offered");
    assert_eq!(choice.candidate_object_ids.len(), 2);
    assert_eq!(zone(&e, ally), Zone::Exile);

    // A creature spell in the declare attackers step.
    let command = begin(&mut e, ally, |_| {});
    apply(&mut e, 0, &command);
    give_mana(&mut e, 0, colors("{W}{W}"));
    let pay = commit(&e);
    apply(&mut e, 0, &pay);
    assert!(e.state.pending_resolution.is_none(), "one spell only");
    assert_eq!(e.state.stack.last().unwrap().id, ally);
    assert_eq!(zone(&e, second), Zone::Exile);
    assert!(offers(&mut e, 0, second).is_empty());
    resolve_top(&mut e);
    assert_eq!(zone(&e, ally), Zone::Battlefield);
}

#[test]
fn rioter_offers_x_and_alternative_costs() {
    let mut e = game(442_103, &[0, 1]);
    inject_permanent_on_battlefield(&mut e, 0, "leyline_of_mutation");
    let (rioter, [elf]) = rioter_exiles(&mut e, [(0, "skyrider_elf")]);
    attack(&mut e, rioter).expect("the offer");
    let [offer] = offers(&mut e, 0, elf).try_into().expect("one offer");
    let [leyline] = offer.alternative_costs.as_slice() else {
        panic!("{:?}", offer.alternative_costs);
    };
    let command = begin(&mut e, elf, |spell| {
        spell.alternative_cost_source = leyline.source;
    });
    let mut other = e.clone();
    apply(&mut other, 0, &command);
    give_mana(&mut other, 0, colors("{W}{U}{B}{R}{G}"));
    let pay = commit(&other);
    apply(&mut other, 0, &pay);
    assert_eq!(zone(&other, elf), Zone::Stack);

    // CR 107.3a: X is chosen, because the mana cost is paid.
    let command = begin(&mut e, elf, |spell| spell.x_value = 2);
    apply(&mut e, 0, &command);
    give_mana(&mut e, 0, colors("{W}{B}{G}{U}"));
    let pay = commit(&e);
    apply(&mut e, 0, &pay);
    resolve_top(&mut e);
    assert_eq!(plus_one_counters(&e, elf), 4, "converge over four colors");
}

#[test]
fn rioter_may_decline_and_offers_nothing_without_an_eligible_card() {
    let mut e = game(442_104, &[0, 1]);
    let (rioter, [ally]) = rioter_exiles(&mut e, [(0, "hada_freeblade")]);
    attack(&mut e, rioter).expect("the offer");
    apply(&mut e, 0, &decline());
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(zone(&e, ally), Zone::Exile);
    assert!(offers(&mut e, 0, ally).is_empty());

    let mut e = game(442_105, &[0, 1]);
    let (rioter, _) = rioter_exiles(&mut e, [(1, "hada_freeblade"), (0, "opt")]);
    assert!(attack(&mut e, rioter).is_none());
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());

    // Another Rioter exiled the card.
    let mut e = game(442_106, &[0, 1]);
    rioter_exiles(&mut e, [(0, "hada_freeblade")]);
    let other = inject_creature_on_battlefield(&mut e, 0, RIOTER);
    assert!(attack(&mut e, other).is_none());
}

#[test]
fn rioter_spell_is_paid_with_lands_whose_mana_can_be_undone() {
    let mut e = game(442_107, &[0, 1]);
    let (rioter, [ally]) = rioter_exiles(&mut e, [(0, "hada_freeblade")]);
    let plains = inject_permanent_on_battlefield(&mut e, 0, "plains");
    attack(&mut e, rioter).expect("the offer");
    let command = begin(&mut e, ally, |_| {});
    apply(&mut e, 0, &command);
    let tap = activate_ability_for(&e, plains, 0, vec![]);
    apply(&mut e, 0, &tap);
    assert!(e.state.objects[&plains].tapped);
    apply(&mut e, 0, &undo_mana_ability());
    assert!(!e.state.objects[&plains].tapped);
    assert!(e.state.pending_spell_cast.is_some(), "still paying");
    apply(&mut e, 0, &tap);
    let pay = commit(&e);
    apply(&mut e, 0, &pay);
    assert_eq!(zone(&e, ally), Zone::Stack);
}
