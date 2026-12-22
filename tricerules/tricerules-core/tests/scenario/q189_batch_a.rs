//! Actual-card scenarios for the queue-v189 three-family batch.
//!
//! * `q189-01-upkeep-pay-or-sacrifice`: Junún Efreet, Whipstitched Zombie, Wild Leotau.
//! * `q189-02-devoid-colorless-activated`: Blinding Drone, Havoc Sower, Maw of Kozilek,
//!   Prophet of Distortion, Slaughter Drone.
//! * `q189-03-artifact-scry-activation`: Crystal Ball, Darksteel Pendant, Seer's Lantern.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    ChoiceKind, ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRef,
    TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("island", &[]), deck_with("forest", &[])]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn permanent_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Permanent as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn give_pool(e: &mut GameEngine, player: i32, gift: ManaGift) {
    give_mana(e, player, gift);
}

fn advance_to_active_player_upkeep(e: &mut GameEngine, player: i32) {
    for _ in 0..60 {
        let (actor, command) = match e.state.cleanup_discard_player {
            Some(cleanup_player) => {
                let player_index = e.state.player_idx(cleanup_player).expect("cleanup player");
                let excess = e.state.players[player_index].hand.len().saturating_sub(7);
                (
                    cleanup_player,
                    discard_cleanup_batch((0..excess as u32).collect()),
                )
            }
            None => (e.state.priority_player_id(), pass()),
        };
        e.apply_scenario_command(actor, &command)
            .expect("pass through turn");
        if e.state.active_player_id() == player && e.state.turn_step == TurnStep::Upkeep {
            answer_trigger_order_in_engine_order(e);
            return;
        }
    }
    panic!("game did not reach player {player}'s upkeep");
}

fn resolve_top_stack(e: &mut GameEngine) -> RuledEventBatch {
    let first = e.state.priority_player_id();
    let second = if first == e.state.players[0].id {
        e.state.players[1].id
    } else {
        e.state.players[0].id
    };
    e.apply_scenario_command(first, &pass())
        .expect("first pass");
    e.apply_scenario_command(second, &pass())
        .expect("second pass resolves the stack item")
}

fn cast_card_to_battlefield(e: &mut GameEngine, card: &str, payment: ManaGift) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Battlefield,
        "{card}: resolved onto the battlefield"
    );
    card_oid
}

fn cast_targeted_spell(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, targets));
    resolve_entire_stack_two_player(e);
    oid
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn underfunded(mut m: ManaGift) -> ManaGift {
    if m.c > 0 {
        m.c -= 1;
    } else if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else {
        m.g -= 1;
    }
    m
}

struct UpkeepCase {
    id: &'static str,
    cast_cost: ManaGift,
    upkeep_cost: ManaGift,
    body: (u32, u32),
    flying: bool,
}

fn upkeep_cases() -> [UpkeepCase; 3] {
    [
        UpkeepCase {
            id: "junun_efreet",
            cast_cost: mana(0, 0, 2, 0, 0, 1),
            upkeep_cost: mana(0, 0, 2, 0, 0, 0),
            body: (3, 3),
            flying: true,
        },
        UpkeepCase {
            id: "whipstitched_zombie",
            cast_cost: mana(0, 0, 1, 0, 0, 1),
            upkeep_cost: mana(0, 0, 1, 0, 0, 0),
            body: (2, 2),
            flying: false,
        },
        UpkeepCase {
            id: "wild_leotau",
            cast_cost: mana(0, 0, 0, 0, 2, 2),
            upkeep_cost: mana(0, 0, 0, 0, 1, 0),
            body: (5, 4),
            flying: false,
        },
    ]
}

// ============================================================================
// Family 01: upkeep pay-or-sacrifice
// ============================================================================

#[test]
fn q189_canary_upkeep_simplest_whipstitched_zombie() {
    // Exact printed cast and body.
    let mut e = engine(189_010_001);
    let zombie = cast_card_to_battlefield(&mut e, "whipstitched_zombie", mana(0, 0, 1, 0, 0, 1));
    assert_eq!(
        (e.effective_power(zombie), e.effective_toughness(zombie)),
        (Some(2), Some(2))
    );
    assert!(!e.effective_has_keyword(zombie, Keyword::Flying));

    // Pay branch during the controller's upkeep: {B} is consumed and the source survives.
    let mut e = engine(189_010_002);
    let source = inject_permanent_on_battlefield(&mut e, 0, "whipstitched_zombie");
    advance_to_active_player_upkeep(&mut e, 0);
    give_pool(&mut e, 0, mana(0, 0, 1, 0, 0, 0));
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("upkeep pay-or-sacrifice branch");
    assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
    assert_eq!(choice.deciding_player_id, 0);
    e.apply_scenario_command(0, &select_branch(0))
        .expect("select the printed {B} payment");
    assert_eq!(
        e.state
            .pending_resolution
            .as_ref()
            .expect("mana payment offer")
            .presentation
            .choice_kind,
        ChoiceKind::ManaPayment
    );
    submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay {B} and finish the trigger");
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "the exact cost was paid");
    assert!(e.state.players[0].graveyard.is_empty());
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());

    // Declining sacrifices the source.
    let mut e = engine(189_010_003);
    let source = inject_permanent_on_battlefield(&mut e, 0, "whipstitched_zombie");
    advance_to_active_player_upkeep(&mut e, 0);
    let batch = pass_both_players_with_batch(&mut e);
    assert!(find_resolution_choice(&batch).is_some());
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the payment");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());
}

#[test]
fn q189_canary_upkeep_hardest_junun_efreet() {
    // Exact printed cast as a flying 3/3 Efreet for {1}{B}{B}.
    let mut e = engine(189_011_001);
    let efreet = cast_card_to_battlefield(&mut e, "junun_efreet", mana(0, 0, 2, 0, 0, 1));
    assert_eq!(
        (e.effective_power(efreet), e.effective_toughness(efreet)),
        (Some(3), Some(3))
    );
    assert!(e.effective_has_keyword(efreet, Keyword::Flying));

    // Paying {B}{B} during upkeep preserves the source and consumes both black mana.
    let mut e = engine(189_011_002);
    let source = inject_permanent_on_battlefield(&mut e, 0, "junun_efreet");
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    advance_to_active_player_upkeep(&mut e, 0);
    give_pool(&mut e, 0, mana(0, 0, 2, 0, 0, 0));
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("upkeep pay-or-sacrifice branch");
    assert_eq!(choice.choice_kind(), ChoiceKind::ResolutionBranch);
    e.apply_scenario_command(0, &select_branch(0))
        .expect("select the printed {B}{B} payment");
    submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
        .expect("pay {B}{B} and finish the trigger");
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_resolution.is_none());

    // One black and one colorless mana cannot pay {B}{B}: the payment is rejected atomically.
    let mut e = engine(189_011_003);
    let source = inject_permanent_on_battlefield(&mut e, 0, "junun_efreet");
    advance_to_active_player_upkeep(&mut e, 0);
    give_pool(&mut e, 0, mana(0, 0, 1, 0, 0, 1));
    let batch = pass_both_players_with_batch(&mut e);
    assert!(find_resolution_choice(&batch).is_some());
    e.apply_scenario_command(0, &select_branch(0))
        .expect("select the printed {B}{B} payment");
    assert_eq!(
        e.state
            .pending_resolution
            .as_ref()
            .expect("mana payment offer")
            .presentation
            .choice_kind,
        ChoiceKind::ManaPayment
    );
    assert!(
        submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana).is_err(),
        "one black and one colorless mana cannot satisfy {{B}}{{B}}"
    );
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 1, 0, 0, 1),
        "rejected payment leaves the mana pool untouched"
    );
    assert!(e.state.pending_resolution.is_some());
}

#[test]
fn q189_upkeep_cards_pay_printed_cost_or_are_sacrificed() {
    for (index, case) in upkeep_cases().iter().enumerate() {
        // Exact cast cost, printed body and printed Flying keyword.
        let mut e = engine(189_012_000 + index as u64 * 10);
        let source = cast_card_to_battlefield(&mut e, case.id, case.cast_cost);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(source, Keyword::Flying),
            case.flying,
            "{}: printed Flying",
            case.id
        );

        // Pay the printed upkeep cost: survives and spends exactly that mana.
        let mut e = engine(189_012_001 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        advance_to_active_player_upkeep(&mut e, 0);
        give_pool(&mut e, 0, case.upkeep_cost);
        let batch = pass_both_players_with_batch(&mut e);
        let choice = find_resolution_choice(&batch).expect("pay-or-sacrifice branch");
        assert_eq!(
            choice.choice_kind(),
            ChoiceKind::ResolutionBranch,
            "{}",
            case.id
        );
        e.apply_scenario_command(0, &select_branch(0))
            .unwrap_or_else(|error| panic!("{}: select pay: {error:?}", case.id));
        assert_eq!(
            e.state
                .pending_resolution
                .as_ref()
                .expect("mana payment offer")
                .presentation
                .choice_kind,
            ChoiceKind::ManaPayment,
            "{}",
            case.id
        );
        submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
            .unwrap_or_else(|error| panic!("{}: pay upkeep: {error:?}", case.id));
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Battlefield,
            "{}: paid and survived",
            case.id
        );
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "{}: exact cost", case.id);
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);

        // Decline: the source is sacrificed.
        let mut e = engine(189_012_002 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        advance_to_active_player_upkeep(&mut e, 0);
        let batch = pass_both_players_with_batch(&mut e);
        assert!(
            find_resolution_choice(&batch).is_some(),
            "{}: choice",
            case.id
        );
        e.apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .unwrap_or_else(|error| panic!("{}: decline: {error:?}", case.id));
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Graveyard,
            "{}: declining sacrifices the source",
            case.id
        );
        assert!(e.state.stack.is_empty(), "{}", case.id);
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);

        // Opponent's upkeep does not trigger the controller-only trigger.
        let mut e = engine(189_012_003 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        advance_to_active_player_upkeep(&mut e, 1);
        let batch = pass_both_players_with_batch(&mut e);
        assert!(
            find_resolution_choice(&batch).is_none(),
            "{}: no payment choice on the opponent's upkeep",
            case.id
        );
        assert!(e.state.pending_resolution.is_none(), "{}", case.id);
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Battlefield,
            "{}: controller-only upkeep trigger",
            case.id
        );

        // Wrong-color mana cannot pay the printed cost: the payment is rejected atomically.
        let mut e = engine(189_012_004 + index as u64 * 10);
        let source = inject_permanent_on_battlefield(&mut e, 0, case.id);
        advance_to_active_player_upkeep(&mut e, 0);
        give_pool(&mut e, 0, mana(2, 0, 0, 0, 0, 0));
        let batch = pass_both_players_with_batch(&mut e);
        assert!(
            find_resolution_choice(&batch).is_some(),
            "{}: branch",
            case.id
        );
        e.apply_scenario_command(0, &select_branch(0))
            .unwrap_or_else(|error| panic!("{}: select pay: {error:?}", case.id));
        assert_eq!(
            e.state
                .pending_resolution
                .as_ref()
                .expect("mana payment offer")
                .presentation
                .choice_kind,
            ChoiceKind::ManaPayment,
            "{}",
            case.id
        );
        assert!(
            submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana).is_err(),
            "{}: two white mana cannot pay the printed colored cost",
            case.id
        );
        assert_eq!(
            e.state.objects[&source].zone,
            Zone::Battlefield,
            "{}: rejected payment does not sacrifice the source",
            case.id
        );
        assert_eq!(
            pool(&e, 0),
            (2, 0, 0, 0, 0, 0),
            "{}: rejected payment leaves the mana pool untouched",
            case.id
        );
        assert!(e.state.pending_resolution.is_some(), "{}", case.id);
    }
}

// ============================================================================
// Family 02: devoid + colorless activated abilities
// ============================================================================

#[test]
fn q189_canary_devoid_simplest_prophet_of_distortion() {
    // Cast for {U}: a colorless 1/2 Eldrazi Drone despite the blue pip in its cost.
    let mut e = engine(189_020_001);
    let prophet = cast_card_to_battlefield(&mut e, "prophet_of_distortion", mana(0, 1, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(prophet), e.effective_toughness(prophet)),
        (Some(1), Some(2))
    );
    let characteristics = e.characteristics(prophet).expect("prophet characteristics");
    assert!(
        characteristics.colors.is_empty(),
        "CR 702.114a: Devoid is colorless on the battlefield"
    );
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Eldrazi"));
    assert!(characteristics.has_type("Drone"));

    // {3}{C}: draw one card.
    let top = seat_on_top(&mut e, 0, &["grizzly_bears"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 4));
    apply_ability(&mut e, 0, prophet, 0, vec![]).expect("activate Prophet of Distortion");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{3}}{{C}} cost");
    assert!(!e.state.objects[&prophet].tapped, "no tap cost");
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&top[0]));
    assert_eq!(e.state.players[0].hand.len(), hand_before + 1);
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[0].life, 20);
    assert!(e.state.stack.is_empty());

    // Colored mana alone cannot pay {3}{C}; insufficient colorless is rejected atomically.
    let mut e = engine(189_020_002);
    let prophet = inject_permanent_on_battlefield(&mut e, 0, "prophet_of_distortion");
    let top = seat_on_top(&mut e, 0, &["grizzly_bears"]);
    give_mana(&mut e, 0, mana(0, 4, 0, 0, 0, 0));
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, prophet, 0, vec![]).is_err(),
        "four blue mana cannot satisfy the printed {{C}} symbol"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 4, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Library);

    let mut e = engine(189_020_003);
    let prophet = inject_permanent_on_battlefield(&mut e, 0, "prophet_of_distortion");
    let top = seat_on_top(&mut e, 0, &["grizzly_bears"]);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 3));
    assert!(apply_ability(&mut e, 0, prophet, 0, vec![]).is_err());
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 3));
    assert!(e.state.stack.is_empty());
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, prophet, 0, vec![]).expect("activate with exact four colorless");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);

    // Devoid is a characteristic-defining ability: the card stays colorless in every zone.
    let mut e = engine(189_020_004);
    let in_hand = inject_card_into_hand(&mut e, 0, "prophet_of_distortion");
    assert!(
        e.characteristics(in_hand)
            .expect("hand characteristics")
            .colors
            .is_empty(),
        "CR 702.114a: Devoid is colorless in the hand too"
    );
    let in_graveyard = inject_graveyard_card(&mut e, 0, "slaughter_drone");
    assert!(
        e.characteristics(in_graveyard)
            .expect("graveyard characteristics")
            .colors
            .is_empty(),
        "CR 702.114a: Devoid is colorless in the graveyard too"
    );
}

#[test]
fn q189_canary_devoid_hardest_blinding_drone() {
    // Cast for {1}{U}: a colorless 1/3 Eldrazi Drone.
    let mut e = engine(189_021_001);
    let drone = cast_card_to_battlefield(&mut e, "blinding_drone", mana(0, 1, 0, 0, 0, 1));
    assert_eq!(
        (e.effective_power(drone), e.effective_toughness(drone)),
        (Some(1), Some(3))
    );
    let characteristics = e.characteristics(drone).expect("drone characteristics");
    assert!(
        characteristics.colors.is_empty(),
        "CR 702.114a: Devoid is colorless on the battlefield"
    );
    assert!(characteristics.has_type("Eldrazi"));
    assert!(characteristics.has_type("Drone"));

    // {C}, {T}: tap target creature. The tap cost is paid at activation; the target taps on
    // resolution and an unrelated creature stays untapped.
    let mut e = engine(189_021_002);
    let drone = inject_creature_on_battlefield(&mut e, 0, "blinding_drone");
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy_bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, drone, 0, permanent_target(enemy_bear))
        .expect("activate Blinding Drone");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{C}} cost");
    assert!(
        e.state.objects[&drone].tapped,
        "the tap symbol is an activation cost"
    );
    assert!(
        !e.state.objects[&enemy_bear].tapped,
        "the target taps only on resolution"
    );
    assert!(!e.state.objects[&own_bear].tapped);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&enemy_bear].tapped);
    assert!(!e.state.objects[&own_bear].tapped);
    assert!(e.state.stack.is_empty());
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // While tapped, a second activation is rejected even with colorless mana available.
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, drone, 0, permanent_target(own_bear)).is_err(),
        "the tap cost cannot be paid twice"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.stack.is_empty());
    assert!(!e.state.objects[&own_bear].tapped);

    // Own creatures are legal targets too.
    let mut e = engine(189_021_003);
    let drone = inject_creature_on_battlefield(&mut e, 0, "blinding_drone");
    let own_bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, drone, 0, permanent_target(own_bear)).expect("tap own creature");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&own_bear].tapped);

    // Noncreature and missing targets are rejected without paying costs or tapping the source.
    let mut e = engine(189_021_004);
    let drone = inject_creature_on_battlefield(&mut e, 0, "blinding_drone");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let land = inject_permanent_on_battlefield(&mut e, 1, "island");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    for targets in [permanent_target(artifact), permanent_target(land), vec![]] {
        assert!(apply_ability(&mut e, 0, drone, 0, targets).is_err());
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
        assert!(!e.state.objects[&drone].tapped);
        assert!(e.state.stack.is_empty());
    }

    // Colored blue mana cannot satisfy {C}, and no mana leaves the activation unaffordable.
    let mut e = engine(189_021_005);
    let drone = inject_creature_on_battlefield(&mut e, 0, "blinding_drone");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 0));
    let before = e.state.command_index;
    assert!(apply_ability(&mut e, 0, drone, 0, permanent_target(target)).is_err());
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 1, 0, 0, 0, 0));
    assert!(!e.state.objects[&drone].tapped);
    let mut e = engine(189_021_007);
    let drone = inject_creature_on_battlefield(&mut e, 0, "blinding_drone");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let before = e.state.command_index;
    assert!(apply_ability(&mut e, 0, drone, 0, permanent_target(target)).is_err());
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(!e.state.objects[&drone].tapped);
    assert!(!e.state.objects[&target].tapped);
    assert!(e.state.stack.is_empty());

    // A stale target that leaves before resolution fizzles; no bystander is tapped.
    let mut e = engine(189_021_006);
    let drone = inject_creature_on_battlefield(&mut e, 0, "blinding_drone");
    let target = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, drone, 0, permanent_target(target))
        .expect("activate on a legal target");
    move_permanent_to_graveyard(&mut e, 1, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);
    assert!(!e.state.objects[&bystander].tapped);
    assert!(
        e.state.objects[&drone].tapped,
        "the tap activation cost remains paid"
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q189_devoid_sower_and_maw_pump_until_cleanup() {
    // Havoc Sower: {3}{B} 3/3 colorless, {1}{C}: +2/+1 until cleanup.
    let mut e = engine(189_022_001);
    let sower = cast_card_to_battlefield(&mut e, "havoc_sower", mana(0, 0, 1, 0, 0, 3));
    assert_eq!(
        (e.effective_power(sower), e.effective_toughness(sower)),
        (Some(3), Some(3))
    );
    assert!(e
        .characteristics(sower)
        .expect("characteristics")
        .colors
        .is_empty());

    let mut e = engine(189_022_002);
    let sower = inject_creature_with_stats(&mut e, 0, "havoc_sower", 3, 3);
    for expected in [(5, 4), (7, 5)] {
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
        apply_ability(&mut e, 0, sower, 0, vec![]).expect("activate Havoc Sower");
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}}{{C}} cost");
        assert!(!e.state.objects[&sower].tapped, "no tap cost");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(sower), e.effective_toughness(sower)),
            (Some(expected.0), Some(expected.1))
        );
    }
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(sower), e.effective_toughness(sower)),
        (Some(3), Some(3)),
        "the pumps expire during cleanup"
    );

    // Colored-only and underfunded activations are rejected atomically.
    let mut e = engine(189_022_003);
    let sower = inject_creature_with_stats(&mut e, 0, "havoc_sower", 3, 3);
    give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 0));
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, sower, 0, vec![]).is_err(),
        "black mana cannot pay {{C}}"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 2, 0, 0, 0));
    assert_eq!(
        (e.effective_power(sower), e.effective_toughness(sower)),
        (Some(3), Some(3))
    );
    assert!(e.state.stack.is_empty());

    let mut e = engine(189_022_004);
    let sower = inject_creature_with_stats(&mut e, 0, "havoc_sower", 3, 3);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(
        apply_ability(&mut e, 0, sower, 0, vec![]).is_err(),
        "one mana is insufficient for {{1}}{{C}}"
    );
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.stack.is_empty());

    // Maw of Kozilek: {3}{R} 2/5 colorless, {C}: +2/-2 until cleanup.
    let mut e = engine(189_022_010);
    let maw = cast_card_to_battlefield(&mut e, "maw_of_kozilek", mana(0, 0, 0, 1, 0, 3));
    assert_eq!(
        (e.effective_power(maw), e.effective_toughness(maw)),
        (Some(2), Some(5))
    );
    assert!(e
        .characteristics(maw)
        .expect("characteristics")
        .colors
        .is_empty());

    let mut e = engine(189_022_011);
    let maw = inject_creature_with_stats(&mut e, 0, "maw_of_kozilek", 2, 5);
    for expected in [(4, 3), (6, 1)] {
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
        apply_ability(&mut e, 0, maw, 0, vec![]).expect("activate Maw of Kozilek");
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{C}} cost");
        assert!(!e.state.objects[&maw].tapped, "no tap cost");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(maw), e.effective_toughness(maw)),
            (Some(expected.0), Some(expected.1))
        );
    }
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(maw), e.effective_toughness(maw)),
        (Some(2), Some(5)),
        "the pumps expire during cleanup"
    );

    let mut e = engine(189_022_012);
    let maw = inject_creature_with_stats(&mut e, 0, "maw_of_kozilek", 2, 5);
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, maw, 0, vec![]).is_err(),
        "red mana cannot pay {{C}}"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 0, 1, 0, 0));
    assert_eq!(
        (e.effective_power(maw), e.effective_toughness(maw)),
        (Some(2), Some(5))
    );
    assert!(e.state.stack.is_empty());
    let mut e = engine(189_022_013);
    let maw = inject_creature_with_stats(&mut e, 0, "maw_of_kozilek", 2, 5);
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, maw, 0, vec![]).is_err(),
        "no mana cannot pay {{C}}"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        (e.effective_power(maw), e.effective_toughness(maw)),
        (Some(2), Some(5))
    );
    assert!(e.state.stack.is_empty());
}

#[test]
fn q189_devoid_slaughter_drone_grants_deathtouch() {
    let mut e = engine(189_023_001);
    let drone = cast_card_to_battlefield(&mut e, "slaughter_drone", mana(0, 0, 1, 0, 0, 1));
    assert_eq!(
        (e.effective_power(drone), e.effective_toughness(drone)),
        (Some(2), Some(2))
    );
    assert!(e
        .characteristics(drone)
        .expect("characteristics")
        .colors
        .is_empty());
    assert!(!e.effective_has_keyword(drone, Keyword::Deathtouch));

    let mut e = engine(189_023_002);
    let drone = inject_creature_on_battlefield(&mut e, 0, "slaughter_drone");
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(!e.effective_has_keyword(drone, Keyword::Deathtouch));
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, drone, 0, vec![]).expect("activate Slaughter Drone");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{C}} cost");
    assert!(!e.state.objects[&drone].tapped, "no tap cost");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(drone, Keyword::Deathtouch));
    assert!(!e.effective_has_keyword(other, Keyword::Deathtouch));
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(drone, Keyword::Deathtouch),
        "the deathtouch grant expires during cleanup"
    );

    let mut e = engine(189_023_003);
    let drone = inject_creature_on_battlefield(&mut e, 0, "slaughter_drone");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, drone, 0, vec![]).is_err(),
        "white mana cannot pay {{C}}"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (1, 0, 0, 0, 0, 0));
    assert!(!e.effective_has_keyword(drone, Keyword::Deathtouch));
    assert!(e.state.stack.is_empty());
    let mut e = engine(189_023_004);
    let drone = inject_creature_on_battlefield(&mut e, 0, "slaughter_drone");
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, drone, 0, vec![]).is_err(),
        "no mana cannot pay {{C}}"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(!e.effective_has_keyword(drone, Keyword::Deathtouch));
    assert!(e.state.stack.is_empty());
}

// ============================================================================
// Family 03: artifact scry activations
// ============================================================================

#[test]
fn q189_canary_scry_simplest_crystal_ball() {
    // Exact printed cast as a colorless {3} Artifact with no creature body.
    let mut e = engine(189_030_001);
    let ball = cast_card_to_battlefield(&mut e, "crystal_ball", mana(0, 0, 0, 0, 0, 3));
    let characteristics = e.characteristics(ball).expect("artifact characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert!(characteristics.colors.is_empty());
    assert_eq!(
        (e.effective_power(ball), e.effective_toughness(ball)),
        (None, None)
    );

    // {1}, {T}: Scry 2. Only the top two cards are offered, privately to the activating player.
    let top = seat_on_top(
        &mut e,
        0,
        &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, ball, 0, vec![]).expect("activate Crystal Ball");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}} cost");
    assert!(
        e.state.objects[&ball].tapped,
        "the tap symbol is an activation cost"
    );
    assert_eq!(e.state.stack.len(), 1);
    let batch = resolve_top_stack(&mut e);
    let choice = find_resolution_choice(&batch).expect("Scry 2 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 2));
    assert_eq!(choice.candidate_object_ids, top[..2]);
    assert!(
        choice.public_reveal.is_none(),
        "the looked-at cards remain private"
    );
    let library_before = e.state.players[0].library.clone();
    assert!(
        e.apply_scenario_command(1, &submit_resolution_choice(vec![top[0]]))
            .is_err(),
        "only the activating player answers the private scry choice"
    );
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(top[..3].to_vec()))
            .is_err(),
        "more than the printed scry count is rejected"
    );
    assert_eq!(e.state.players[0].library, library_before);
    assert!(e.state.pending_resolution.is_some());
    e.apply_scenario_command(0, &submit_resolution_choice(top[..2].to_vec()))
        .expect("put both looked-at cards on the bottom");
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.players[0].library.len(), library_before.len());
    assert_eq!(e.state.players[0].library.front(), Some(&top[2]));
    assert_eq!(e.state.players[0].library.back(), Some(&top[1]));

    // Choosing zero keeps the top card and leaves the library order unchanged.
    let mut e = engine(189_030_002);
    let ball = inject_permanent_on_battlefield(&mut e, 0, "crystal_ball");
    let top = seat_on_top(
        &mut e,
        0,
        &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
    );
    let library_before = e.state.players[0].library.clone();
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, ball, 0, vec![]).expect("activate Crystal Ball");
    let batch = resolve_top_stack(&mut e);
    let choice = find_resolution_choice(&batch).expect("Scry 2 choice");
    assert_eq!(choice.candidate_object_ids, top[..2]);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("keep both looked-at cards on top");
    assert!(
        e.state.pending_resolution.is_some(),
        "two retained cards need a private top-order choice"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[1], top[0]]))
        .expect("order both retained cards back on top");
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.players[0].library, library_before);
}

#[test]
fn q189_canary_scry_hardest_seers_lantern() {
    // Exact printed cast as a colorless {3} Artifact.
    let mut e = engine(189_031_001);
    let lantern = cast_card_to_battlefield(&mut e, "seers_lantern", mana(0, 0, 0, 0, 0, 3));
    let characteristics = e
        .characteristics(lantern)
        .expect("artifact characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert!(characteristics.colors.is_empty());
    assert_eq!(
        (e.effective_power(lantern), e.effective_toughness(lantern)),
        (None, None)
    );

    // {T}: Add {C} resolves immediately without using the stack; the same tap cannot also pay
    // for the scry activation.
    apply_ability(&mut e, 0, lantern, 0, vec![]).expect("tap Seer's Lantern for {C}");
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 1),
        "exactly one colorless mana"
    );
    assert!(e.state.objects[&lantern].tapped);
    assert!(
        e.state.stack.is_empty(),
        "mana abilities resolve immediately"
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    let before = e.state.command_index;
    assert!(
        apply_ability(&mut e, 0, lantern, 1, vec![]).is_err(),
        "the tapped artifact cannot also pay the scry activation's tap cost"
    );
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 3));
    assert!(e.state.stack.is_empty());

    // {2}, {T}: Scry 1 moves the top card to the bottom when chosen.
    let mut e = engine(189_031_002);
    let lantern = inject_permanent_on_battlefield(&mut e, 0, "seers_lantern");
    let top = seat_on_top(
        &mut e,
        0,
        &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, 0, lantern, 1, vec![]).expect("activate Seer's Lantern scry");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}} cost");
    assert!(
        e.state.objects[&lantern].tapped,
        "the tap symbol is an activation cost"
    );
    assert_eq!(e.state.stack.len(), 1);
    let batch = resolve_top_stack(&mut e);
    let choice = find_resolution_choice(&batch).expect("Scry 1 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, top[..1]);
    assert!(
        choice.public_reveal.is_none(),
        "the looked-at card remains private"
    );
    assert!(
        e.apply_scenario_command(0, &submit_resolution_choice(top[..2].to_vec()))
            .is_err(),
        "more than the printed scry count is rejected"
    );
    assert!(e.state.pending_resolution.is_some());
    e.apply_scenario_command(0, &submit_resolution_choice(top[..1].to_vec()))
        .expect("put the looked-at card on the bottom");
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(e.state.players[0].library.back(), Some(&top[0]));
}

#[test]
fn q189_scry_darksteel_pendant_indestructible_and_scry_one() {
    // Cast for {2}: colorless Artifact with Indestructible and {1}, {T}: Scry 1.
    let mut e = engine(189_032_001);
    let pendant = cast_card_to_battlefield(&mut e, "darksteel_pendant", mana(0, 0, 0, 0, 0, 2));
    let characteristics = e
        .characteristics(pendant)
        .expect("artifact characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert!(characteristics.colors.is_empty());
    assert!(e.effective_has_keyword(pendant, Keyword::Indestructible));

    // Indestructible prevents a real destroy effect; a control artifact without it is destroyed.
    let control = inject_permanent_on_battlefield(&mut e, 0, "bonesplitter");
    cast_targeted_spell(
        &mut e,
        "shatter",
        mana(0, 0, 0, 1, 0, 1),
        permanent_target(pendant),
    );
    assert_eq!(
        e.state.objects[&pendant].zone,
        Zone::Battlefield,
        "Indestructible prevents destruction by Shatter"
    );
    cast_targeted_spell(
        &mut e,
        "shatter",
        mana(0, 0, 0, 1, 0, 1),
        permanent_target(control),
    );
    assert_eq!(e.state.objects[&control].zone, Zone::Graveyard);

    // {1}, {T}: Scry 1; exact cost, tap restriction and one-card candidate set.
    let top = seat_on_top(
        &mut e,
        0,
        &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
    );
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    apply_ability(&mut e, 0, pendant, 0, vec![]).expect("activate Darksteel Pendant");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{1}} cost");
    assert!(e.state.objects[&pendant].tapped);
    assert_eq!(e.state.stack.len(), 1);
    let batch = resolve_top_stack(&mut e);
    let choice = find_resolution_choice(&batch).expect("Scry 1 choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop);
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1));
    assert_eq!(choice.candidate_object_ids, top[..1]);
    assert!(choice.public_reveal.is_none());
    assert!(e
        .apply_scenario_command(0, &submit_resolution_choice(top[..2].to_vec()))
        .is_err());
    assert!(e.state.pending_resolution.is_some());
    e.apply_scenario_command(0, &submit_resolution_choice(top[..1].to_vec()))
        .expect("put the looked-at card on the bottom");
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.players[0].library.front(), Some(&top[1]));
    assert_eq!(e.state.players[0].library.back(), Some(&top[0]));
    assert!(e.state.stack.is_empty());
    // The tapped artifact cannot activate Scry 1 again until it untaps.
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let before = e.state.command_index;
    assert!(apply_ability(&mut e, 0, pendant, 0, vec![]).is_err());
    assert_eq!(e.state.command_index, before);
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q189_scry_artifacts_require_printed_activation_costs() {
    for (index, (id, ability_index, cost)) in [
        ("crystal_ball", 0u32, 1u32),
        ("darksteel_pendant", 0, 1),
        ("seers_lantern", 1, 2),
    ]
    .into_iter()
    .enumerate()
    {
        // Underfunded activation is rejected atomically.
        let mut e = engine(189_033_000 + index as u64 * 10);
        let artifact = inject_permanent_on_battlefield(&mut e, 0, id);
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, cost - 1));
        let before = e.state.command_index;
        assert!(
            apply_ability(&mut e, 0, artifact, ability_index, vec![]).is_err(),
            "{id}: underfunded activation"
        );
        assert_eq!(e.state.command_index, before, "{id}");
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, cost - 1), "{id}");
        assert!(!e.state.objects[&artifact].tapped, "{id}");
        assert!(e.state.stack.is_empty(), "{id}");

        // Exact activation succeeds, taps the source, and parks the printed scry count.
        let top = seat_on_top(
            &mut e,
            0,
            &["storm_crow", "grizzly_bears", "hill_giant", "forest"],
        );
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
        apply_ability(&mut e, 0, artifact, ability_index, vec![])
            .unwrap_or_else(|error| panic!("{id}: exact activation: {error:?}"));
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "{id}: exact cost");
        assert!(e.state.objects[&artifact].tapped, "{id}");
        assert_eq!(e.state.stack.len(), 1, "{id}");
        let batch = resolve_top_stack(&mut e);
        let choice = find_resolution_choice(&batch).expect("scry choice");
        assert_eq!(choice.choice_kind(), ChoiceKind::LibraryTop, "{id}");
        assert_eq!(choice.deciding_player_id, 0, "{id}");
        let count: usize = if id == "crystal_ball" { 2 } else { 1 };
        assert_eq!((choice.min, choice.max), (0, count as u32), "{id}");
        assert_eq!(choice.candidate_object_ids, top[..count], "{id}");
        assert!(choice.public_reveal.is_none(), "{id}");
        e.apply_scenario_command(0, &submit_resolution_choice(top[..count].to_vec()))
            .unwrap_or_else(|error| panic!("{id}: bottom the looked-at cards: {error:?}"));
        assert!(e.state.pending_resolution.is_none(), "{id}");
        assert!(e.state.stack.is_empty(), "{id}");

        // A second activation is rejected while the source is tapped.
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, cost));
        let before = e.state.command_index;
        assert!(
            apply_ability(&mut e, 0, artifact, ability_index, vec![]).is_err(),
            "{id}: tapped activation"
        );
        assert_eq!(e.state.command_index, before, "{id}");
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, cost), "{id}");
        assert!(e.state.stack.is_empty(), "{id}");
    }
}

#[test]
fn q189_all_cards_reject_underfunded_casts_atomically() {
    let cases: [(&str, ManaGift); 11] = [
        ("junun_efreet", mana(0, 0, 2, 0, 0, 1)),
        ("whipstitched_zombie", mana(0, 0, 1, 0, 0, 1)),
        ("wild_leotau", mana(0, 0, 0, 0, 2, 2)),
        ("blinding_drone", mana(0, 1, 0, 0, 0, 1)),
        ("havoc_sower", mana(0, 0, 1, 0, 0, 3)),
        ("maw_of_kozilek", mana(0, 0, 0, 1, 0, 3)),
        ("prophet_of_distortion", mana(0, 1, 0, 0, 0, 0)),
        ("slaughter_drone", mana(0, 0, 1, 0, 0, 1)),
        ("crystal_ball", mana(0, 0, 0, 0, 0, 3)),
        ("darksteel_pendant", mana(0, 0, 0, 0, 0, 2)),
        ("seers_lantern", mana(0, 0, 0, 0, 0, 3)),
    ];
    for (index, (card, payment)) in cases.into_iter().enumerate() {
        let mut e = engine(189_090_000 + index as u64);
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, underfunded(payment));
        let slot = hand_index_for_card(&e, 0, card);
        let before_pool = pool(&e, 0);
        let before = (
            e.state.players[0].hand.len(),
            e.state.players[0].library.len(),
            e.state.players[0].graveyard.len(),
            e.state.players[0].battlefield.len(),
            e.state.players[1].hand.len(),
            e.state.players[1].library.len(),
            e.state.players[1].graveyard.len(),
            e.state.players[1].battlefield.len(),
            e.state.players[0].life,
            e.state.players[1].life,
        );
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, vec![]))
                .is_err(),
            "{card}: underfunded cast must be rejected"
        );
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand, "{card}");
        assert_eq!(pool(&e, 0), before_pool, "{card}: no mana spent");
        assert!(e.state.stack.is_empty(), "{card}: no stack item");
        assert_eq!(
            (
                e.state.players[0].hand.len(),
                e.state.players[0].library.len(),
                e.state.players[0].graveyard.len(),
                e.state.players[0].battlefield.len(),
                e.state.players[1].hand.len(),
                e.state.players[1].library.len(),
                e.state.players[1].graveyard.len(),
                e.state.players[1].battlefield.len(),
                e.state.players[0].life,
                e.state.players[1].life,
            ),
            before,
            "{card}: rejected cast preserves both players' zones and life totals"
        );
    }
}
