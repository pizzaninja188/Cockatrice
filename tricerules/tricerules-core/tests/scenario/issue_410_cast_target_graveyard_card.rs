//! Casting a target graveyard card for free while the ability resolves (#410). The Dawning Archaic
//! needs prompts, timing, responses and a mana-free payment, which a card row cannot express.
use super::helpers::ScenarioCommandExt;
use super::helpers::*;
use super::issue_339_conditional_investigate::{
    apply, begin_free_cast, cast_from_hand, decline, free_cast, game, resolve_top, zone,
};
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;

/// Attacks with The Dawning Archaic, leaving its trigger waiting for a target.
fn attack(e: &mut GameEngine) -> u32 {
    let archaic = inject_creature_on_battlefield(e, 0, "the_dawning_archaic");
    e.state.objects.get_mut(&archaic).unwrap().summoning_sick = false;
    advance_main1_to_declare_attackers(e);
    apply(e, 0, &declare_attackers(vec![archaic]));
    archaic
}

fn target(oid: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            targets: target_object(oid),
            ..Default::default()
        })),
    }
}

/// Attacks, targets `oid` and lets the trigger resolve as far as its offer, if there is one.
fn offer_for(e: &mut GameEngine, oid: u32) -> Option<ResolutionChoiceRequired> {
    attack(e);
    apply(e, 0, &target(oid));
    find_resolution_choice(&resolve_top(e))
}

fn finished(e: &GameEngine) -> bool {
    e.state.pending_resolution.is_none() && e.state.pending_spell_cast.is_none()
}

#[test]
fn the_dawning_archaic_casts_only_its_target_ignoring_timing_and_mana() {
    let mut e = game(410_001, &[0, 1]);
    let divination = inject_graveyard_card(&mut e, 0, "divination");
    let other = inject_graveyard_card(&mut e, 0, "opt");
    let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let theirs = inject_graveyard_card(&mut e, 1, "opt");
    attack(&mut e);
    for wrong in [creature, theirs] {
        assert!(e.apply_scenario_command(0, &target(wrong)).is_err());
    }
    apply(&mut e, 0, &target(divination));
    assert_eq!(
        zone(&e, divination),
        Zone::Graveyard,
        "not until it resolves"
    );
    let choice = find_resolution_choice(&resolve_top(&mut e)).expect("the offer");
    assert_eq!(choice.choice_kind(), ChoiceKind::SpecialCast);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, [divination]);
    let wrong = begin_free_cast(&e, other, 0, vec![]);
    assert!(e.apply_scenario_command(0, &wrong).is_err());

    // Cancelling the payment puts the card back and keeps the offer.
    let begin = begin_free_cast(&e, divination, 0, vec![]);
    apply(&mut e, 0, &begin);
    assert_eq!(zone(&e, divination), Zone::Stack);
    let transaction_id = e.state.pending_spell_cast.as_ref().unwrap().transaction_id;
    let cancel = RuledCommand {
        cmd: Some(Cmd::CancelSpellCast(rv1::CancelSpellCast {
            transaction_id,
        })),
    };
    let choice = find_resolution_choice(&apply(&mut e, 0, &cancel)).expect("still offered");
    assert_eq!(choice.candidate_object_ids, [divination]);
    assert_eq!(zone(&e, divination), Zone::Graveyard);

    // A sorcery, during combat, with no mana.
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    assert!(free_cast(&mut e, divination, 0, vec![]).is_none());
    assert!(finished(&e));
    let stack: Vec<_> = e.state.stack.iter().map(|item| item.id).collect();
    assert_eq!(stack, [divination], "the trigger has finished resolving");
    let hand = e.state.players[0].hand.len();
    resolve_top(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand + 2);
    assert!(e.state.players[0].exile.contains(&divination));
    assert_eq!(zone(&e, other), Zone::Graveyard);
}

#[test]
fn the_dawning_archaic_declined_offer_leaves_the_card_uncastable() {
    let mut e = game(410_002, &[0, 1]);
    let opt = inject_graveyard_card(&mut e, 0, "opt");
    assert!(offer_for(&mut e, opt).is_some());
    apply(&mut e, 0, &decline());
    assert!(finished(&e) && e.state.stack.is_empty());
    assert_eq!(zone(&e, opt), Zone::Graveyard);
    // "You can't wait to cast it later in the turn."
    let actions = &e.initial_response_batch().legal_by_player[&0];
    assert!(actions
        .zone_cast_actions
        .iter()
        .all(|action| action.object_id != opt));
}

#[test]
fn the_dawning_archaic_spell_is_exiled_when_countered_or_left_without_a_target() {
    let mut e = game(410_003, &[0, 1]);
    let divination = inject_graveyard_card(&mut e, 0, "divination");
    offer_for(&mut e, divination);
    free_cast(&mut e, divination, 0, vec![]);
    apply(&mut e, 0, &pass());
    cast_from_hand(&mut e, 1, "counterspell", target_object(divination));
    resolve_top(&mut e);
    assert_eq!(zone(&e, divination), Zone::Exile);

    let mut e = game(410_004, &[0, 1]);
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    offer_for(&mut e, bolt);
    free_cast(&mut e, bolt, 0, target_object(bears));
    apply(&mut e, 0, &pass());
    cast_from_hand(&mut e, 1, "unsummon", target_object(bears));
    resolve_top(&mut e);
    resolve_top(&mut e);
    assert_eq!(zone(&e, bears), Zone::Hand);
    assert_eq!(zone(&e, bolt), Zone::Exile);
}

#[test]
fn the_dawning_archaic_offers_nothing_when_its_target_left_or_cannot_be_cast() {
    let mut e = game(410_005, &[0, 1]);
    let opt = inject_graveyard_card(&mut e, 0, "opt");
    attack(&mut e);
    apply(&mut e, 0, &target(opt));
    apply(&mut e, 0, &pass());
    cast_from_hand(&mut e, 1, "coffin_purge", target_object(opt));
    resolve_top(&mut e);
    assert_eq!(zone(&e, opt), Zone::Exile);
    assert!(find_resolution_choice(&resolve_top(&mut e)).is_none());
    assert!(finished(&e) && e.state.stack.is_empty());

    // Counterspell needs a spell to target, and only this ability is on the stack.
    let mut e = game(410_006, &[0, 1]);
    let counterspell = inject_graveyard_card(&mut e, 0, "counterspell");
    assert!(offer_for(&mut e, counterspell).is_none());
    assert!(finished(&e) && e.state.stack.is_empty());
    assert_eq!(zone(&e, counterspell), Zone::Graveyard);
}

#[test]
fn the_dawning_archaic_spell_has_x_zero_and_still_pays_additional_costs() {
    let mut e = game(410_007, &[0, 1]);
    let blaze = inject_graveyard_card(&mut e, 0, "blaze");
    offer_for(&mut e, blaze);
    let mut with_x = begin_free_cast(&e, blaze, 0, target_player(1));
    let Some(Cmd::SubmitResolutionChoice(answer)) = with_x.cmd.as_mut() else {
        unreachable!()
    };
    answer.spell_cast_announcement.as_mut().unwrap().x_value = 3;
    assert!(e.apply_scenario_command(0, &with_x).is_err());
    free_cast(&mut e, blaze, 0, target_player(1));
    resolve_top(&mut e);
    assert_eq!(e.state.players[1].life, 20);
    assert_eq!(zone(&e, blaze), Zone::Exile);

    let mut e = game(410_008, &[0, 1]);
    let voice = inject_graveyard_card(&mut e, 0, "tormenting_voice");
    let discarded = e.state.players[0].hand[0];
    offer_for(&mut e, voice);
    let unpaid = begin_free_cast(&e, voice, 0, vec![]);
    assert!(e.apply_scenario_command(0, &unpaid).is_err());
    let mut paid = unpaid;
    let Some(Cmd::SubmitResolutionChoice(answer)) = paid.cmd.as_mut() else {
        unreachable!()
    };
    answer
        .spell_cast_announcement
        .as_mut()
        .unwrap()
        .cost_selections = vec![hand_cost_selection(0, 0)];
    apply(&mut e, 0, &paid);
    let transaction_id = e.state.pending_spell_cast.as_ref().unwrap().transaction_id;
    let commit = RuledCommand {
        cmd: Some(Cmd::CommitSpellCast(rv1::CommitSpellCast {
            transaction_id,
            ..Default::default()
        })),
    };
    apply(&mut e, 0, &commit);
    assert_eq!(zone(&e, discarded), Zone::Graveyard);
    let hand = e.state.players[0].hand.len();
    resolve_top(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand + 2);
    assert_eq!(zone(&e, voice), Zone::Exile);
}

#[test]
fn the_dawning_archaic_modal_card_is_cast_but_never_played_as_a_land() {
    let mut e = game(410_009, &[0, 1]);
    let card = inject_graveyard_card(&mut e, 0, "sundering_eruption_volcanic_fissure");
    let land = inject_creature_on_battlefield(&mut e, 1, "forest");
    offer_for(&mut e, card).expect("its front face is a sorcery");
    let land_face = begin_free_cast(&e, card, 1, vec![]);
    assert!(e.apply_scenario_command(0, &land_face).is_err());
    free_cast(&mut e, card, 0, target_object(land));
    assert_eq!(e.state.stack.len(), 1);
}
