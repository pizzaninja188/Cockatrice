//! Actual-card scenarios for the queue-v188 three-family batch.
//!
//! * `q188-01-modal-charm-utility`: Ivory Charm, Evolution Charm, Thirsting Roots, Read the Tides.
//! * `q188-02-creature-compositions`: Ceti Eel, Elgaud Inquisitor, Alloy Animist, Nim Shambler,
//!   Tenacious Tosk.
//! * `q188-03-single-static-entries`: Ghostly Prison, Crucible of Worlds, Ramunap Excavator.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_cards::Keyword;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    self as rv1, ChoiceKind, CommitAttackDeclaration, PaymentMana, PaymentSelection,
    ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRef, TargetRefKind,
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

fn tosk_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", &["tenacious_tosk"]),
        deck_with("forest", &[]),
    ]);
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

fn player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        kind: TargetRefKind::Player as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn graveyard_target(oid: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: oid,
        kind: TargetRefKind::Graveyard as i32,
        group_index: 0,
        ..Default::default()
    }]
}

fn cast_modal_to_stack(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    modes: Vec<(u32, Vec<TargetRef>)>,
) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_modal_spell(slot, modes));
    assert_eq!(pool(e, 0), (0, 0, 0, 0, 0, 0), "{card}: exact printed cost");
    card_oid
}

fn cast_modal_card(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    modes: Vec<(u32, Vec<TargetRef>)>,
) -> u32 {
    let card_oid = cast_modal_to_stack(e, card, payment, modes);
    resolve_entire_stack_two_player(e);
    card_oid
}

fn expect_modal_rejected(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    modes: Vec<(u32, Vec<TargetRef>)>,
) {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    let before_pool = pool(e, 0);
    let stack_before = e.state.stack.len();
    let p0_hand = e.state.players[0].hand.len();
    let p1_hand = e.state.players[1].hand.len();
    let p0_library = e.state.players[0].library.len();
    let p1_library = e.state.players[1].library.len();
    let p0_graveyard = e.state.players[0].graveyard.len();
    let p1_graveyard = e.state.players[1].graveyard.len();
    let p0_battlefield = e.state.players[0].battlefield.len();
    let p1_battlefield = e.state.players[1].battlefield.len();
    let life = (e.state.players[0].life, e.state.players[1].life);
    assert!(
        e.apply_scenario_command(0, &cast_modal_spell(slot, modes))
            .is_err(),
        "{card}: illegal target or mode must be rejected"
    );
    assert_eq!(
        e.state.objects[&card_oid].zone,
        Zone::Hand,
        "{card}: rejected cast leaves the card in hand"
    );
    assert_eq!(before_pool, pool(e, 0), "{card}: no mana was spent");
    assert_eq!(
        e.state.stack.len(),
        stack_before,
        "{card}: rejected cast adds no stack item"
    );
    assert_eq!(
        (
            e.state.players[0].hand.len(),
            e.state.players[1].hand.len(),
            e.state.players[0].library.len(),
            e.state.players[1].library.len(),
            e.state.players[0].graveyard.len(),
            e.state.players[1].graveyard.len(),
            e.state.players[0].battlefield.len(),
            e.state.players[1].battlefield.len(),
            e.state.players[0].life,
            e.state.players[1].life,
        ),
        (
            p0_hand,
            p1_hand,
            p0_library,
            p1_library,
            p0_graveyard,
            p1_graveyard,
            p0_battlefield,
            p1_battlefield,
            life.0,
            life.1,
        ),
        "{card}: rejected cast preserves both players' zones and life totals"
    );
}

fn pass_until_choice(e: &mut GameEngine) -> RuledEventBatch {
    let mut last = e.initial_response_batch();
    for _ in 0..32 {
        if e.state.pending_resolution.is_some() {
            return last;
        }
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        let actor = e.state.priority_player_id();
        last = e
            .apply_scenario_command(actor, &pass())
            .expect("pass toward a resolution choice");
    }
    panic!("no resolution choice parked");
}

fn answer_choice(e: &mut GameEngine, actor: i32, chosen: Vec<u32>) -> RuledEventBatch {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("resolution choice pending");
    assert_eq!(
        pending.deciding_player, actor,
        "the expected player answers the prompt"
    );
    e.apply_scenario_command(actor, &submit_resolution_choice(chosen))
        .expect("answer resolution choice")
}

fn answer_proliferate(
    e: &mut GameEngine,
    actor: i32,
    objects: Vec<u32>,
    players: Vec<i32>,
) -> RuledEventBatch {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("proliferate choice pending");
    assert_eq!(pending.deciding_player, actor);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::Proliferate);
    e.apply_scenario_command(
        actor,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                resolution_prompt_id: 0,
                chosen_object_ids: objects,
                chosen_player_ids: players,
                decision: ResolutionChoiceDecision::Unspecified as i32,
                selected_branch_index: 0,
                ..Default::default()
            })),
        },
    )
    .expect("answer proliferate choice")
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

fn group_permanent_targets(objects: &[u32]) -> Vec<TargetRef> {
    objects
        .iter()
        .map(|oid| TargetRef {
            object_id: *oid,
            kind: TargetRefKind::Permanent as i32,
            group_index: 0,
            ..Default::default()
        })
        .collect()
}

fn activate_with_costs_for(
    e: &GameEngine,
    source: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
    costs: Vec<rv1::CostSelection>,
) -> RuledCommand {
    let mut command = activate_ability_with_costs(source, ability_index, targets, costs);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.expected_zone_change_generation = e
        .state
        .zone_change_generation
        .get(&source)
        .copied()
        .unwrap_or(0);
    command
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

fn enter_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

// ============================================================================
// Family 01: modal charm/utility spells
// ============================================================================

#[test]
fn q188_canary_modal_simplest_thirsting_roots() {
    // Mode 0: private basic-land search, reveal into hand, shuffle and exact {G}.
    let mut e = engine(188_010_001);
    let basic = inject_library_card(&mut e, 0, "plains");
    let nonbasic = inject_library_card(&mut e, 0, "grizzly_bears");
    let nonbasic_land = inject_library_card(&mut e, 0, "barren_moor");
    let card = inject_card_into_hand(&mut e, 0, "thirsting_roots");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    let p1_hand_before = e.state.players[1].hand.len();
    let p1_library_before = e.state.players[1].library.len();
    let slot = hand_index_for_card(&e, 0, "thirsting_roots");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(0, vec![])]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{G}}");
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("private basic-land search");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!(choice.deciding_player_id, 0);
    assert!(choice.candidate_object_ids.contains(&basic));
    assert!(!choice.candidate_object_ids.contains(&nonbasic));
    assert!(
        !choice.candidate_object_ids.contains(&nonbasic_land),
        "a nonbasic land is not a legal basic-land search candidate"
    );
    assert!(choice.public_reveal.is_none(), "library search is private");
    let completed = answer_choice(&mut e, 0, vec![basic]);
    resolve_entire_stack_two_player(&mut e);
    assert!(completed.events.iter().any(|event| matches!(
        &event.ev,
        Some(rv1::ruled_event::Ev::CardsRevealed(reveal))
            if reveal.cards.iter().any(|card| card.object_id == basic)
    )));
    assert!(
        completed.events.iter().any(|event| matches!(
            &event.ev,
            Some(rv1::ruled_event::Ev::Log(log))
                if log.text == "P0 shuffles their library."
        )),
        "the searched library is shuffled after the revealed card moves"
    );
    assert_eq!(e.state.objects[&basic].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&basic));
    assert_eq!(e.state.objects[&nonbasic].zone, Zone::Library);
    assert_eq!(e.state.objects[&nonbasic_land].zone, Zone::Library);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), p1_hand_before);
    assert_eq!(e.state.players[1].library.len(), p1_library_before);
    assert!(e.state.stack.is_empty());

    // Mode 1: proliferate chosen permanent counter kinds and an opponent player, allowing zero
    // and leaving unchosen counter-bearing objects untouched.
    let mut e = engine(188_010_002);
    let own_creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let unchecked_creature = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let own_creature_state = e
        .state
        .objects
        .get_mut(&own_creature)
        .expect("own creature");
    own_creature_state
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    own_creature_state.counters.insert(CounterKind::Stun, 1);
    e.state
        .objects
        .get_mut(&unchecked_creature)
        .expect("unchosen creature")
        .counters
        .insert(CounterKind::MinusOneMinusOne, 1);
    let player_one = e.state.player_idx(1).expect("opponent player");
    e.state.players[player_one]
        .counters
        .insert(CounterKind::Poison, 1);
    let card = cast_modal_to_stack(
        &mut e,
        "thirsting_roots",
        mana(0, 0, 0, 0, 1, 0),
        vec![(1, vec![])],
    );
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("resolution-time proliferate choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::Proliferate);
    assert_eq!(choice.deciding_player_id, 0);
    assert!(choice.candidate_object_ids.contains(&own_creature));
    assert!(choice.candidate_object_ids.contains(&unchecked_creature));
    assert!(
        e.state.pending_resolution.is_some(),
        "proliferation is a resolution-time choice with no priority window inside it"
    );
    answer_proliferate(&mut e, 0, vec![own_creature, unchecked_creature], vec![1]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&own_creature].counters,
        [(CounterKind::PlusOnePlusOne, 2), (CounterKind::Stun, 2),]
            .into_iter()
            .collect(),
        "each existing counter kind on the chosen permanent gains one"
    );
    assert_eq!(
        e.state.objects[&unchecked_creature].counters[&CounterKind::MinusOneMinusOne],
        2,
        "a chosen opponent-controlled permanent also gains one of each existing counter kind"
    );
    assert_eq!(
        e.state.players[player_one].counters[&CounterKind::Poison],
        2,
        "the chosen opponent player gains one existing poison counter"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Zero recipients is legal and changes no counters.
    let mut e = engine(188_010_003);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&bear)
        .expect("counter bearer")
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    inject_creature_on_battlefield(&mut e, 0, "ezuri,_stalker_of_spheres");
    let hand_before_trigger = e.state.players[0].hand.len();
    let library_before_trigger = e.state.players[0].library.len();
    let _card = cast_modal_to_stack(
        &mut e,
        "thirsting_roots",
        mana(0, 0, 0, 0, 1, 0),
        vec![(1, vec![])],
    );
    pass_until_choice(&mut e);
    answer_proliferate(&mut e, 0, vec![], vec![]);
    assert!(
        e.state
            .stack
            .iter()
            .any(|item| item.is_triggered && item.card_id == "ezuri,_stalker_of_spheres"),
        "Whenever you proliferate triggers even with zero chosen recipients"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].counters[&CounterKind::PlusOnePlusOne],
        1,
        "choosing zero recipients adds no counters"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before_trigger + 1,
        "the injected spell left hand (-1) and Ezuri drew one (+1), beyond the pre-injection count"
    );
    assert_eq!(e.state.players[0].library.len(), library_before_trigger - 1);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q188_canary_modal_hardest_evolution_charm() {
    // Mode 0: private basic-land search, reveal to hand, exact {1}{G}.
    let mut e = engine(188_011_001);
    let basic = inject_library_card(&mut e, 0, "plains");
    let nonbasic = inject_library_card(&mut e, 0, "grizzly_bears");
    let nonbasic_land = inject_library_card(&mut e, 0, "barren_moor");
    let card = inject_card_into_hand(&mut e, 0, "evolution_charm");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 1));
    let slot = hand_index_for_card(&e, 0, "evolution_charm");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(0, vec![])]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{1}}{{G}}");
    let batch = pass_until_choice(&mut e);
    let choice = find_resolution_choice(&batch).expect("private basic-land search");
    assert_eq!(choice.choice_kind(), ChoiceKind::LibrarySearch);
    assert_eq!(choice.deciding_player_id, 0);
    assert!(choice.candidate_object_ids.contains(&basic));
    assert!(!choice.candidate_object_ids.contains(&nonbasic));
    assert!(
        !choice.candidate_object_ids.contains(&nonbasic_land),
        "a nonbasic land is not a legal basic-land search candidate"
    );
    assert!(choice.public_reveal.is_none(), "library search is private");
    let completed = answer_choice(&mut e, 0, vec![basic]);
    resolve_entire_stack_two_player(&mut e);
    assert!(completed.events.iter().any(|event| matches!(
        &event.ev,
        Some(rv1::ruled_event::Ev::CardsRevealed(reveal))
            if reveal.cards.iter().any(|card| card.object_id == basic)
    )));
    assert!(
        completed.events.iter().any(|event| matches!(
            &event.ev,
            Some(rv1::ruled_event::Ev::Log(log))
                if log.text == "P0 shuffles their library."
        )),
        "the searched library is shuffled after the revealed card moves"
    );
    assert_eq!(e.state.objects[&basic].zone, Zone::Hand);
    assert_eq!(e.state.objects[&nonbasic].zone, Zone::Library);
    assert_eq!(e.state.objects[&nonbasic_land].zone, Zone::Library);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Mode 1: return a target creature card from the caster's own graveyard.
    let mut e = engine(188_011_002);
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let second_bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let spell_card = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let enemy_bear = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    let enemy_hand_before = e.state.players[1].hand.len();
    let card = cast_modal_card(
        &mut e,
        "evolution_charm",
        mana(0, 0, 0, 0, 1, 1),
        vec![(1, graveyard_target(bear))],
    );
    assert_eq!(e.state.objects[&bear].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&bear));
    assert_eq!(
        e.state.objects[&second_bear].zone,
        Zone::Graveyard,
        "only the chosen creature card is returned"
    );
    assert_eq!(e.state.objects[&spell_card].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enemy_bear].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), enemy_hand_before);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Mode 2: target creature gains flying until cleanup; another creature is unaffected.
    let mut e = engine(188_011_003);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let other = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "evolution_charm",
        mana(0, 0, 0, 0, 1, 1),
        vec![(2, permanent_target(own))],
    );
    assert!(e.effective_has_keyword(own, Keyword::Flying));
    assert!(!e.effective_has_keyword(other, Keyword::Flying));
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(own, Keyword::Flying),
        "the flying grant expires in cleanup"
    );
}

// ============================================================================
// Family 02: creature compositions
// ============================================================================

#[test]
fn q188_canary_creature_simplest_elgaud_inquisitor() {
    // Cast at exact printed cost as a printed 2/2 with lifelink.
    let mut e = engine(188_020_001);
    let elgaud = cast_card_to_battlefield(&mut e, "elgaud_inquisitor", mana(1, 0, 0, 0, 0, 3));
    assert_eq!(
        (e.effective_power(elgaud), e.effective_toughness(elgaud)),
        (Some(2), Some(2))
    );
    assert!(e.effective_has_keyword(elgaud, Keyword::Lifelink));
    let characteristics = e.characteristics(elgaud).expect("characteristics");
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Human"));
    assert!(characteristics.has_type("Cleric"));

    // Lifelink gains the controller life for combat damage; dies trigger creates the Spirit.
    let mut e = engine(188_020_002);
    let elgaud = inject_creature_on_battlefield(&mut e, 0, "elgaud_inquisitor");
    enter_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![elgaud]))
        .expect("declare Elgaud Inquisitor as attacker");
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.players[1].life, 18,
        "2 combat damage to the opponent"
    );
    assert_eq!(
        e.state.players[0].life, 22,
        "lifelink gains the controller 2 life"
    );
    assert!(
        battlefield_token_oids(&e, 0, "spirit_w_1_1_flying").is_empty(),
        "no dies trigger while the creature lives"
    );

    let mut e = engine(188_020_003);
    let elgaud = cast_card_to_battlefield(&mut e, "elgaud_inquisitor", mana(1, 0, 0, 0, 0, 3));
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
    semantic::accepted(&mut e, 0, &cast_spell(bolt_slot, permanent_target(elgaud)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&elgaud].zone, Zone::Graveyard);
    let tokens = battlefield_token_oids(&e, 0, "spirit_w_1_1_flying");
    assert_eq!(
        tokens.len(),
        1,
        "exactly one printed token under the controller"
    );
    assert!(battlefield_token_oids(&e, 1, "spirit_w_1_1_flying").is_empty());
    let token = e.characteristics(tokens[0]).expect("token characteristics");
    assert_eq!(token.names, vec!["Spirit".to_string()]);
    assert_eq!(
        token.types,
        vec!["Creature".to_string(), "Spirit".to_string()]
    );
    assert_eq!(token.colors, vec![tricerules_cards::Color::White]);
    assert_eq!((token.power, token.toughness), (Some(1), Some(1)));
    assert_eq!(token.keywords, vec![Keyword::Flying]);
    assert_eq!(e.state.players[1].hand.len(), 7);
    assert_eq!(e.state.players[1].library.len(), 13);

    // A dying opponent-controlled copy creates its token under that creature's controller.
    let mut e = engine(188_020_005);
    let enemy = inject_creature_on_battlefield(&mut e, 1, "elgaud_inquisitor");
    cast_targeted_spell(
        &mut e,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        permanent_target(enemy),
    );
    assert_eq!(e.state.objects[&enemy].zone, Zone::Graveyard);
    assert_eq!(
        battlefield_token_oids(&e, 1, "spirit_w_1_1_flying").len(),
        1,
        "the dying creature's controller receives the token"
    );
    assert!(battlefield_token_oids(&e, 0, "spirit_w_1_1_flying").is_empty());

    // Exile does not trigger the dies ability.
    let mut e = engine(188_020_004);
    let elgaud = inject_creature_on_battlefield(&mut e, 0, "elgaud_inquisitor");
    inject_card_into_hand(&mut e, 0, "swords_to_plowshares");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "swords_to_plowshares");
    semantic::accepted(&mut e, 0, &cast_spell(slot, permanent_target(elgaud)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&elgaud].zone, Zone::Exile);
    assert!(battlefield_token_oids(&e, 0, "spirit_w_1_1_flying").is_empty());
}

#[test]
fn q188_canary_creature_hardest_tenacious_tosk() {
    let mut e = engine(188_021_001);
    let tosk = cast_card_to_battlefield(&mut e, "tenacious_tosk", mana(0, 0, 0, 0, 1, 3));
    assert_eq!(
        (e.effective_power(tosk), e.effective_toughness(tosk)),
        (Some(4), Some(4))
    );

    // Maximum-one-blocker restriction: two blockers illegal, one legal, annotation published.
    let mut e = tosk_engine(188_021_002);
    let tosk = move_ready_to_battlefield(&mut e, 0, "tenacious_tosk");
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    enter_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![tosk]))
        .expect("declare Tosk as attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after declaring attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes after attackers are declared");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
    let before = e.state.command_index;
    let error = e
        .apply_scenario_command(
            1,
            &declare_blockers(vec![
                BlockPair {
                    attacker_id: tosk,
                    blocker_id: first,
                },
                BlockPair {
                    attacker_id: tosk,
                    blocker_id: second,
                },
            ]),
        )
        .expect_err("two blockers cannot be declared");
    assert!(matches!(error, tricerules_core::EngineError::Illegal(_)));
    assert_eq!(e.state.command_index, before);
    assert!(e.state.combat.as_ref().expect("combat").blockers.is_empty());

    let mut e = tosk_engine(188_021_003);
    let tosk = move_ready_to_battlefield(&mut e, 0, "tenacious_tosk");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    enter_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![tosk]))
        .expect("declare Tosk as attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after declaring attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes after attackers are declared");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: tosk,
            blocker_id: blocker,
        }]),
    )
    .expect("one blocker is legal");
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&tosk],
        vec![blocker]
    );

    // Unblocked combat damage to a player adds exactly one +1/+1 counter.
    let mut e = tosk_engine(188_021_004);
    let tosk = move_ready_to_battlefield(&mut e, 0, "tenacious_tosk");
    enter_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![tosk]))
        .expect("declare Tosk as attacker");
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(e.state.players[1].life, 16, "4 combat damage to the player");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&tosk].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "one +1/+1 counter"
    );
    assert_eq!(
        (e.effective_power(tosk), e.effective_toughness(tosk)),
        (Some(5), Some(5))
    );

    // Combat damage to a planeswalker is not combat damage to a player: no counter.
    let mut e = tosk_engine(188_021_005);
    let tosk = move_ready_to_battlefield(&mut e, 0, "tenacious_tosk");
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 3);
    enter_declare_attackers(&mut e);
    let assignment = rv1::AttackAssignment {
        attacker_object_id: tosk,
        attacker_zone_change_generation: e
            .state
            .zone_change_generation
            .get(&tosk)
            .copied()
            .unwrap_or(0),
        defender: Some(permanent_target(jace).remove(0)),
        defender_zone_change_generation: e
            .state
            .zone_change_generation
            .get(&jace)
            .copied()
            .unwrap_or(0),
        defending_player_id: 1,
    };
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::DeclareAttackers(rv1::DeclareAttackers {
                assignments: vec![assignment],
            })),
        },
    )
    .expect("declare Tosk attacking Jace");
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&jace].zone,
        Zone::Graveyard,
        "Jace took lethal 4 combat damage from Tosk"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.players[1].life, 20, "no damage to the player");
    assert_eq!(
        e.state.objects[&tosk].counter_count(CounterKind::PlusOnePlusOne),
        0,
        "no trigger without combat damage to a player"
    );
}

// ============================================================================
// Family 03: single static entries
// ============================================================================

fn play_land_from_graveyard(object_id: u32, generation: u64) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::PlayLand(rv1::PlayLand {
            resolution_prompt_id: 0,
            source: Some(rv1::LandSource {
                location: Some(rv1::land_source::Location::GraveyardObjectId(object_id)),
                expected_zone_change_generation: Some(generation),
            }),
            face_index: 0,
        })),
    }
}

fn graveyard_land_actions(e: &mut GameEngine) -> Vec<rv1::LegalZoneLandAction> {
    e.initial_response_batch().legal_by_player[&0]
        .zone_land_actions
        .clone()
}

#[test]
fn q188_canary_static_simplest_crucible_of_worlds() {
    let mut e = engine(188_030_001);
    let crucible = cast_card_to_battlefield(&mut e, "crucible_of_worlds", mana(0, 0, 0, 0, 0, 3));
    let characteristics = e
        .characteristics(crucible)
        .expect("artifact characteristics");
    assert!(characteristics.has_type("Artifact"));
    assert!(!characteristics.has_type("Creature"));
    assert_eq!(characteristics.power, None);
    assert_eq!(characteristics.toughness, None);

    let own_forest = inject_graveyard_card(&mut e, 0, "forest");
    let second_forest = inject_graveyard_card(&mut e, 0, "forest");
    let cycling_land = inject_graveyard_card(&mut e, 0, "barren_moor");
    let opponent_forest = inject_graveyard_card(&mut e, 1, "forest");
    let generation = e
        .state
        .zone_change_generation
        .get(&own_forest)
        .copied()
        .unwrap_or(0);

    let legal = graveyard_land_actions(&mut e);
    assert!(legal.iter().any(|action| {
        action.source_zone == rv1::CastSourceZone::Graveyard as i32
            && action.object_id == own_forest
            && action.face_index == 0
            && action.zone_change_generation == generation
    }));
    assert!(!legal
        .iter()
        .any(|action| action.object_id == opponent_forest));
    let opponent_generation = e
        .state
        .zone_change_generation
        .get(&opponent_forest)
        .copied()
        .unwrap_or(0);
    assert!(
        e.apply_scenario_command(
            0,
            &play_land_from_graveyard(opponent_forest, opponent_generation)
        )
        .is_err(),
        "an opponent's graveyard land is not playable by this controller"
    );
    assert_eq!(e.state.objects[&opponent_forest].zone, Zone::Graveyard);
    assert_eq!(e.state.lands_played_this_turn, 0);
    assert!(
        e.initial_response_batch().legal_by_player[&0]
            .zone_ability_actions
            .is_empty(),
        "Crucible grants no activated ability of graveyard land cards"
    );

    // Non-main timing rejects and publishes no land action.
    let mut upkeep = engine(188_030_002);
    cast_card_to_battlefield(&mut upkeep, "crucible_of_worlds", mana(0, 0, 0, 0, 0, 3));
    let upkeep_forest = inject_graveyard_card(&mut upkeep, 0, "forest");
    let upkeep_generation = upkeep
        .state
        .zone_change_generation
        .get(&upkeep_forest)
        .copied()
        .unwrap_or(0);
    upkeep.state.turn_step = TurnStep::Upkeep;
    assert!(graveyard_land_actions(&mut upkeep).is_empty());
    assert!(upkeep
        .apply_scenario_command(
            0,
            &play_land_from_graveyard(upkeep_forest, upkeep_generation)
        )
        .is_err());
    upkeep.state.turn_step = TurnStep::Main1;

    // Stale generation rejects without changing zone or land count.
    let mut stale = engine(188_030_003);
    cast_card_to_battlefield(&mut stale, "crucible_of_worlds", mana(0, 0, 0, 0, 0, 3));
    let stale_forest = inject_graveyard_card(&mut stale, 0, "forest");
    let old_generation = stale
        .state
        .zone_change_generation
        .get(&stale_forest)
        .copied()
        .unwrap_or(0);
    *stale
        .state
        .zone_change_generation
        .entry(stale_forest)
        .or_default() += 1;
    let stale_command = play_land_from_graveyard(stale_forest, old_generation);
    assert!(stale.apply_scenario_command(0, &stale_command).is_err());
    assert_eq!(stale.state.objects[&stale_forest].zone, Zone::Graveyard);
    assert_eq!(stale.state.lands_played_this_turn, 0);

    // Successful graveyard play, one-land-per-turn limit, and source leaving ends permission.
    assert!(graveyard_land_actions(&mut e)
        .iter()
        .any(|action| action.object_id == cycling_land));
    e.apply_scenario_command(0, &play_land_from_graveyard(own_forest, generation))
        .expect("play Forest from own graveyard");
    assert_eq!(e.state.objects[&own_forest].zone, Zone::Battlefield);
    assert_eq!(e.state.lands_played_this_turn, 1);
    let second_generation = e
        .state
        .zone_change_generation
        .get(&second_forest)
        .copied()
        .unwrap_or(0);
    assert!(!graveyard_land_actions(&mut e)
        .iter()
        .any(|action| action.object_id == second_forest));
    assert!(e
        .apply_scenario_command(
            0,
            &play_land_from_graveyard(second_forest, second_generation)
        )
        .is_err());
    assert_eq!(e.state.objects[&second_forest].zone, Zone::Graveyard);

    e.state.lands_played_this_turn = 0;
    assert!(
        graveyard_land_actions(&mut e)
            .iter()
            .any(|action| action.object_id == second_forest),
        "with the source present and no land played this turn, the second graveyard land is offered"
    );
    move_permanent_to_graveyard(&mut e, 0, crucible);
    assert!(
        graveyard_land_actions(&mut e).is_empty(),
        "source leaving removes the own-graveyard land-play permission"
    );
    assert!(e
        .apply_scenario_command(
            0,
            &play_land_from_graveyard(second_forest, second_generation)
        )
        .is_err());
    assert_eq!(e.state.objects[&second_forest].zone, Zone::Graveyard);
}

#[test]
fn q188_canary_static_hardest_ghostly_prison() {
    let mut cast = engine(188_031_001);
    let prison = cast_card_to_battlefield(&mut cast, "ghostly_prison", mana(1, 0, 0, 0, 0, 2));
    let characteristics = cast
        .characteristics(prison)
        .expect("enchantment characteristics");
    assert!(characteristics.has_type("Enchantment"));
    assert_eq!(characteristics.power, None);

    // One attacker locks {2}, rejects underpayment atomically, and commits after payment.
    let mut e = engine(188_031_002);
    inject_permanent_on_battlefield(&mut e, 1, "ghostly_prison");
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    enter_declare_attackers(&mut e);
    let batch = e
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker against Ghostly Prison");
    let pending = batch.legal_by_player[&0]
        .pending_attack_declaration
        .as_ref()
        .expect("Ghostly Prison tax due")
        .clone();
    assert_eq!(pending.generic_mana_cost, 2);
    assert!(e.state.objects[&attacker].tapped);
    assert!(!e.state.combat.as_ref().expect("combat").attackers_declared);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    assert!(e
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::CommitAttackDeclaration(CommitAttackDeclaration {
                    transaction_id: pending.transaction_id,
                    expected_revision: pending.revision,
                    payment: Some(PaymentSelection {
                        expected_state_revision: e.state.command_index,
                        mana: Some(PaymentMana {
                            c: 2,
                            ..Default::default()
                        }),
                        ..Default::default()
                    }),
                    ..Default::default()
                })),
            },
        )
        .is_err());
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.pending_attack_declaration.is_some());
    assert!(!e.state.combat.as_ref().expect("combat").attackers_declared);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
    let pending = e
        .state
        .pending_attack_declaration
        .as_ref()
        .expect("pending attack tax")
        .clone();
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CommitAttackDeclaration(CommitAttackDeclaration {
                transaction_id: pending.transaction_id,
                expected_revision: pending.revision,
                payment: Some(PaymentSelection {
                    expected_state_revision: e.state.command_index,
                    mana: Some(PaymentMana {
                        c: 2,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            })),
        },
    )
    .expect("pay the locked two-mana attack tax");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0));
    assert!(e.state.pending_attack_declaration.is_none());
    assert!(e.state.combat.as_ref().expect("combat").attackers_declared);

    // Two attackers with one Ghostly Prison lock {4}.
    let mut e = engine(188_031_006);
    inject_permanent_on_battlefield(&mut e, 1, "ghostly_prison");
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    enter_declare_attackers(&mut e);
    let batch = e
        .apply_scenario_command(0, &declare_attackers(vec![first, second]))
        .expect("declare two attackers against one Ghostly Prison");
    let pending = batch.legal_by_player[&0]
        .pending_attack_declaration
        .as_ref()
        .expect("one-copy cumulative tax")
        .clone();
    assert_eq!(pending.generic_mana_cost, 4);
    assert!(e.state.objects[&first].tapped);
    assert!(e.state.objects[&second].tapped);
    assert!(!e.state.combat.as_ref().expect("combat").attackers_declared);

    // Two attackers with two Ghostly Prisons lock four mana each (eight total).
    let mut e = engine(188_031_003);
    inject_permanent_on_battlefield(&mut e, 1, "ghostly_prison");
    inject_permanent_on_battlefield(&mut e, 1, "ghostly_prison");
    let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    enter_declare_attackers(&mut e);
    let batch = e
        .apply_scenario_command(0, &declare_attackers(vec![first, second]))
        .expect("declare two attackers against two Ghostly Prisons");
    let pending = batch.legal_by_player[&0]
        .pending_attack_declaration
        .as_ref()
        .expect("cumulative tax")
        .clone();
    assert_eq!(pending.generic_mana_cost, 8);
    assert!(e.state.objects[&first].tapped);
    assert!(e.state.objects[&second].tapped);
    assert!(!e.state.combat.as_ref().expect("combat").attackers_declared);

    // Attacking a planeswalker is untaxed (2014-02-01 ruling).
    let mut e = engine(188_031_004);
    inject_permanent_on_battlefield(&mut e, 1, "ghostly_prison");
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .expect("Jace")
        .set_counter(CounterKind::Loyalty, 3);
    enter_declare_attackers(&mut e);
    let assignment = rv1::AttackAssignment {
        attacker_object_id: attacker,
        attacker_zone_change_generation: e
            .state
            .zone_change_generation
            .get(&attacker)
            .copied()
            .unwrap_or(0),
        defender: Some(permanent_target(jace).remove(0)),
        defender_zone_change_generation: e
            .state
            .zone_change_generation
            .get(&jace)
            .copied()
            .unwrap_or(0),
        defending_player_id: 1,
    };
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::DeclareAttackers(rv1::DeclareAttackers {
                assignments: vec![assignment],
            })),
        },
    )
    .expect("Ghostly Prison does not tax a planeswalker attack");
    assert!(e.state.pending_attack_declaration.is_none());
    assert!(e.state.combat.as_ref().expect("combat").attackers_declared);

    // Multiplayer: attacking another player is untaxed by a Ghostly Prison controller.
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        188_031_005,
        &[0, 1, 2],
        20,
        None,
        true,
    )
    .expect("three-player engine");
    advance_to_main1_from_game_start(&mut e);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_permanent_on_battlefield(&mut e, 1, "ghostly_prison");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    for _ in 0..3 {
        let actor = e.state.priority_player_id();
        e.apply_scenario_command(actor, &pass())
            .expect("pass beginning-of-combat priority");
    }
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    let assignment = rv1::AttackAssignment {
        attacker_object_id: attacker,
        attacker_zone_change_generation: e
            .state
            .zone_change_generation
            .get(&attacker)
            .copied()
            .unwrap_or(0),
        defender: Some(rv1::TargetRef {
            object_id: e.state.players[2].id as u32,
            kind: rv1::TargetRefKind::Player as i32,
            ..Default::default()
        }),
        defending_player_id: e.state.players[2].id,
        ..Default::default()
    };
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::DeclareAttackers(rv1::DeclareAttackers {
                assignments: vec![assignment],
            })),
        },
    )
    .expect("Ghostly Prison controlled by another player does not tax this attack");
    assert!(e.state.pending_attack_declaration.is_none());
    assert!(e.state.combat.as_ref().expect("combat").attackers_declared);
}

// ============================================================================
// Remaining modal modes, invalid paths and underfunded casts
// ============================================================================

#[test]
fn q188_modal_ivory_charm_modes_and_boundaries() {
    // Mode 0: every creature gets -2/-0 through cleanup; toughness is untouched.
    let mut e = engine(188_012_001);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let card = cast_modal_card(
        &mut e,
        "ivory_charm",
        mana(1, 0, 0, 0, 0, 0),
        vec![(0, vec![])],
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(0), Some(2)),
        "2/2 becomes 0/2"
    );
    assert_eq!(
        (e.effective_power(enemy), e.effective_toughness(enemy)),
        (Some(1), Some(3)),
        "3/3 becomes 1/3"
    );
    let late = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(2), Some(2)),
        "a creature entering after resolution is unaffected"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "the -2/-0 expires in cleanup"
    );
    assert_eq!(
        (e.effective_power(enemy), e.effective_toughness(enemy)),
        (Some(3), Some(3))
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Mode 1: tap target creature.
    let mut e = engine(188_012_002);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "ivory_charm",
        mana(1, 0, 0, 0, 0, 0),
        vec![(1, permanent_target(enemy))],
    );
    assert!(e.state.objects[&enemy].tapped);
    assert!(!e.state.objects[&own].tapped);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Mode 2: prevent the next 1 damage to a creature; the shield is consumed.
    let mut e = engine(188_012_003);
    let target = inject_creature_with_stats(&mut e, 0, "hill_giant", 3, 3);
    let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let card = cast_modal_card(
        &mut e,
        "ivory_charm",
        mana(1, 0, 0, 0, 0, 0),
        vec![(2, permanent_target(target))],
    );
    cast_targeted_spell(
        &mut e,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        permanent_target(target),
    );
    assert_eq!(
        e.state.objects[&target].damage, 2,
        "1 of the 3 damage is prevented"
    );
    assert_eq!(e.state.objects[&bystander].damage, 0);
    cast_targeted_spell(
        &mut e,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        permanent_target(bystander),
    );
    assert_eq!(
        e.state.objects[&bystander].damage, 3,
        "the shield belonged to the chosen target only"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);

    // Mode 2: prevent the next 1 damage to a player; a second damage event is not prevented.
    let mut e = engine(188_012_004);
    let card = cast_modal_card(
        &mut e,
        "ivory_charm",
        mana(1, 0, 0, 0, 0, 0),
        vec![(2, player_target(1))],
    );
    cast_targeted_spell(
        &mut e,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        player_target(1),
    );
    assert_eq!(e.state.players[1].life, 18, "3 damage minus 1 prevented");
    cast_targeted_spell(
        &mut e,
        "lightning_bolt",
        mana(0, 0, 0, 1, 0, 0),
        player_target(1),
    );
    assert_eq!(e.state.players[1].life, 15, "the one-point shield is spent");
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Mode 2: an unconsumed shield expires in cleanup before the next turn's damage.
    let mut e = engine(188_012_005);
    let target = inject_creature_with_stats(&mut e, 0, "hill_giant", 4, 4);
    let _card = cast_modal_card(
        &mut e,
        "ivory_charm",
        mana(1, 0, 0, 0, 0, 0),
        vec![(2, permanent_target(target))],
    );
    end_active_turn(&mut e, 0);
    while e.state.turn_step != TurnStep::Main1 {
        pass_priority_round(&mut e);
    }
    assert_eq!(e.state.active_player_id(), 1);
    inject_card_into_hand(&mut e, 1, "lightning_bolt");
    give_mana(&mut e, 1, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 1, "lightning_bolt");
    semantic::accepted(&mut e, 1, &cast_spell(slot, permanent_target(target)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].damage, 3,
        "the unconsumed until-end-of-turn prevention shield expires in cleanup"
    );
}

#[test]
fn q188_modal_read_the_tides_modes_and_up_to_two() {
    // Mode 0: draw exactly three cards.
    let mut e = engine(188_013_001);
    let top = seat_on_top(&mut e, 0, &["opt", "forest", "island"]);
    let card = inject_card_into_hand(&mut e, 0, "read_the_tides");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 5));
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let p1_hand_before = e.state.players[1].hand.len();
    let p1_library_before = e.state.players[1].library.len();
    let slot = hand_index_for_card(&e, 0, "read_the_tides");
    semantic::accepted(&mut e, 0, &cast_modal_spell(slot, vec![(0, vec![])]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{5}}{{U}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 1 + 3,
        "spell left hand and drew three"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 3);
    for oid in &top {
        assert_eq!(e.state.objects[oid].zone, Zone::Hand);
    }
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), p1_hand_before);
    assert_eq!(e.state.players[1].library.len(), p1_library_before);

    // Mode 1 accepts zero targets.
    let mut e = engine(188_013_002);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_card(
        &mut e,
        "read_the_tides",
        mana(0, 1, 0, 0, 0, 5),
        vec![(1, vec![])],
    );
    assert_eq!(e.state.objects[&own].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&enemy].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // One target returns to its owner's hand.
    let mut e = engine(188_013_003);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let enemy_hand_before = e.state.players[1].hand.len();
    let card = cast_modal_card(
        &mut e,
        "read_the_tides",
        mana(0, 1, 0, 0, 0, 5),
        vec![(1, permanent_target(enemy))],
    );
    assert_eq!(e.state.objects[&enemy].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&enemy));
    assert_eq!(e.state.players[1].hand.len(), enemy_hand_before + 1);
    assert_eq!(e.state.objects[&own].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // Two targets return each to its owner's hand; a bystander stays.
    let mut e = engine(188_013_004);
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let own_hand_before = e.state.players[0].hand.len();
    let enemy_hand_before = e.state.players[1].hand.len();
    let card = cast_modal_card(
        &mut e,
        "read_the_tides",
        mana(0, 1, 0, 0, 0, 5),
        vec![(1, group_permanent_targets(&[own, enemy]))],
    );
    assert_eq!(e.state.objects[&own].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own));
    assert_eq!(e.state.players[0].hand.len(), own_hand_before + 1);
    assert_eq!(e.state.objects[&enemy].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&enemy));
    assert_eq!(e.state.players[1].hand.len(), enemy_hand_before + 1);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // One of two targets leaving leaves the remaining target legal and returned.
    let mut e = engine(188_013_005);
    let first = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let second = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_to_stack(
        &mut e,
        "read_the_tides",
        mana(0, 1, 0, 0, 0, 5),
        vec![(1, group_permanent_targets(&[first, second]))],
    );
    move_permanent_to_graveyard(&mut e, 1, first);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&first].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second].zone, Zone::Hand);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    // When every target is stale the spell fizzles with no effect.
    let mut e = engine(188_013_006);
    let only = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_modal_to_stack(
        &mut e,
        "read_the_tides",
        mana(0, 1, 0, 0, 0, 5),
        vec![(1, permanent_target(only))],
    );
    move_permanent_to_graveyard(&mut e, 1, only);
    let enemy_hand_before = e.state.players[1].hand.len();
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&only].zone, Zone::Graveyard);
    assert_eq!(e.state.players[1].hand.len(), enemy_hand_before);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q188_modal_spells_reject_illegal_targets_and_underfunded_casts() {
    let ivory = mana(1, 0, 0, 0, 0, 0);
    let evolution = mana(0, 0, 0, 0, 1, 1);
    let roots = mana(0, 0, 0, 0, 1, 0);
    let tides = mana(0, 1, 0, 0, 0, 5);

    let mut e = engine(188_014_001);
    expect_modal_rejected(&mut e, "ivory_charm", ivory, vec![]);
    let mut e = engine(188_014_002);
    expect_modal_rejected(&mut e, "ivory_charm", ivory, vec![(3, vec![])]);
    let mut e = engine(188_014_003);
    expect_modal_rejected(&mut e, "ivory_charm", ivory, vec![(1, vec![])]);
    let mut e = engine(188_014_004);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    expect_modal_rejected(
        &mut e,
        "ivory_charm",
        ivory,
        vec![(1, permanent_target(artifact))],
    );
    let mut e = engine(188_014_005);
    expect_modal_rejected(&mut e, "ivory_charm", ivory, vec![(2, vec![])]);
    let mut e = engine(188_014_006);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    expect_modal_rejected(
        &mut e,
        "ivory_charm",
        ivory,
        vec![(2, permanent_target(artifact))],
    );
    let mut e = engine(188_014_007);
    expect_modal_rejected(&mut e, "ivory_charm", ivory, vec![(0, vec![]), (1, vec![])]);

    // Evolution Charm illegal modes and targets.
    let mut e = engine(188_014_010);
    expect_modal_rejected(&mut e, "evolution_charm", evolution, vec![]);
    let mut e = engine(188_014_011);
    expect_modal_rejected(&mut e, "evolution_charm", evolution, vec![(3, vec![])]);
    let mut e = engine(188_014_012);
    let enemy_bear = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    expect_modal_rejected(
        &mut e,
        "evolution_charm",
        evolution,
        vec![(1, graveyard_target(enemy_bear))],
    );
    let mut e = engine(188_014_013);
    let own_bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    expect_modal_rejected(
        &mut e,
        "evolution_charm",
        evolution,
        vec![(1, graveyard_target(own_bolt))],
    );
    let mut e = engine(188_014_014);
    expect_modal_rejected(&mut e, "evolution_charm", evolution, vec![(1, vec![])]);
    let mut e = engine(188_014_015);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    expect_modal_rejected(
        &mut e,
        "evolution_charm",
        evolution,
        vec![(2, permanent_target(artifact))],
    );
    let mut e = engine(188_014_016);
    expect_modal_rejected(&mut e, "evolution_charm", evolution, vec![(2, vec![])]);

    // Thirsting Roots illegal modes.
    let mut e = engine(188_014_020);
    expect_modal_rejected(&mut e, "thirsting_roots", roots, vec![]);
    let mut e = engine(188_014_021);
    expect_modal_rejected(&mut e, "thirsting_roots", roots, vec![(2, vec![])]);

    // Read the Tides illegal modes, targets and counts.
    let mut e = engine(188_014_030);
    expect_modal_rejected(&mut e, "read_the_tides", tides, vec![]);
    let mut e = engine(188_014_031);
    expect_modal_rejected(&mut e, "read_the_tides", tides, vec![(2, vec![])]);
    let mut e = engine(188_014_032);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    expect_modal_rejected(
        &mut e,
        "read_the_tides",
        tides,
        vec![(1, permanent_target(artifact))],
    );
    let mut e = engine(188_014_033);
    let a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let b = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let c = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "read_the_tides",
        tides,
        vec![(1, group_permanent_targets(&[a, b, c]))],
    );
    let mut e = engine(188_014_034);
    let a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    expect_modal_rejected(
        &mut e,
        "read_the_tides",
        tides,
        vec![(1, group_permanent_targets(&[a, a]))],
    );
}

#[test]
fn q188_all_cards_reject_underfunded_casts_atomically() {
    let cases: [(&str, ManaGift, bool); 12] = [
        ("ivory_charm", mana(1, 0, 0, 0, 0, 0), true),
        ("evolution_charm", mana(0, 0, 0, 0, 1, 1), true),
        ("thirsting_roots", mana(0, 0, 0, 0, 1, 0), true),
        ("read_the_tides", mana(0, 1, 0, 0, 0, 5), true),
        ("ceti_eel", mana(0, 0, 1, 0, 0, 3), false),
        ("elgaud_inquisitor", mana(1, 0, 0, 0, 0, 3), false),
        ("alloy_animist", mana(0, 0, 0, 0, 1, 0), false),
        ("nim_shambler", mana(0, 0, 2, 0, 0, 2), false),
        ("tenacious_tosk", mana(0, 0, 0, 0, 1, 3), false),
        ("ghostly_prison", mana(1, 0, 0, 0, 0, 2), false),
        ("crucible_of_worlds", mana(0, 0, 0, 0, 0, 3), false),
        ("ramunap_excavator", mana(0, 0, 0, 0, 1, 2), false),
    ];
    for (index, (card, payment, modal)) in cases.into_iter().enumerate() {
        let mut e = engine(188_090_000 + index as u64);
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
        let command = if modal {
            cast_modal_spell(slot, vec![(0, vec![])])
        } else {
            cast_spell(slot, vec![])
        };
        assert!(
            e.apply_scenario_command(0, &command).is_err(),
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

// ============================================================================
// Remaining creature compositions
// ============================================================================

#[test]
fn q188_creature_ceti_eel_and_alloy_animist() {
    // Ceti Eel: cast as a 2/2, mill two, then count own-graveyard artifact/creature cards once.
    let mut e = engine(188_022_001);
    let graveyard_bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let graveyard_artifact = inject_graveyard_card(&mut e, 0, "bonesplitter");
    let graveyard_island = inject_graveyard_card(&mut e, 0, "island");
    let enemy_artifact = inject_graveyard_card(&mut e, 1, "ornithopter");
    let milled = seat_on_top(&mut e, 0, &["ornithopter", "lightning_bolt"]);
    let card = inject_card_into_hand(&mut e, 0, "ceti_eel");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 3));
    let library_before = e.state.players[0].library.len();
    let hand_before = e.state.players[0].hand.len();
    let enemy_hand_before = e.state.players[1].hand.len();
    let enemy_library_before = e.state.players[1].library.len();
    let slot = hand_index_for_card(&e, 0, "ceti_eel");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact printed {{3}}{{B}}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(card), e.effective_toughness(card)),
        (Some(5), Some(5)),
        "2/2 plus three +1/+1 counters"
    );
    assert_eq!(
        e.state.objects[&card].counter_count(CounterKind::PlusOnePlusOne),
        3,
        "grizzly_bears, artifact-only bonesplitter and milled artifact-creature ornithopter each count once; island, lightning bolt and opponent card do not"
    );
    assert_eq!(e.state.objects[&milled[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&milled[1]].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].library.len(), library_before - 2);
    assert_eq!(e.state.players[0].hand.len(), hand_before - 1);
    assert!(e.state.players[0].graveyard.contains(&graveyard_bear));
    assert!(e.state.players[0].graveyard.contains(&graveyard_artifact));
    assert!(e.state.players[0].graveyard.contains(&graveyard_island));
    assert_eq!(e.state.players[1].graveyard, vec![enemy_artifact]);
    assert_eq!(e.state.players[1].hand.len(), enemy_hand_before);
    assert_eq!(e.state.players[1].library.len(), enemy_library_before);
    assert_eq!((e.state.players[0].life, e.state.players[1].life), (20, 20));

    // Alloy Animist: cast as a 1/1 and animate an artifact land, retaining its other types and
    // subtypes until cleanup (pinned 2022-10-14 ruling).
    let mut e = engine(188_022_002);
    let animist = cast_card_to_battlefield(&mut e, "alloy_animist", mana(0, 0, 0, 0, 1, 0));
    assert_eq!(
        (e.effective_power(animist), e.effective_toughness(animist)),
        (Some(1), Some(1))
    );
    let land = inject_permanent_on_battlefield(&mut e, 0, "scene_of_the_crime");
    let initial = e
        .characteristics(land)
        .expect("artifact land characteristics");
    assert!(initial.has_type("Artifact"));
    assert!(initial.has_type("Land"));
    assert!(initial.has_type("Clue"));
    assert!(!initial.has_type("Creature"));
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    apply_ability(&mut e, 0, animist, 0, permanent_target(land)).expect("activate Alloy Animist");
    assert_eq!(pool(&e, 0), (0, 0, 0, 0, 0, 0), "exact {{2}}{{G}} cost");
    assert_eq!(e.state.stack.len(), 1);
    assert_eq!(
        e.effective_power(land),
        None,
        "animation waits for resolution"
    );
    assert!(
        !e.state.objects[&animist].tapped,
        "the ability has no tap cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(land), e.effective_toughness(land)),
        (Some(4), Some(4))
    );
    let animated = e.characteristics(land).expect("animated characteristics");
    assert!(animated.has_type("Artifact"));
    assert!(animated.has_type("Creature"));
    assert!(animated.has_type("Land"));
    assert!(
        animated.has_type("Clue"),
        "other types and subtypes are retained"
    );
    assert_eq!(e.state.objects[&land].card_id, "scene_of_the_crime");
    end_active_turn(&mut e, 0);
    let reverted = e.characteristics(land).expect("reverted characteristics");
    assert_eq!(e.effective_power(land), None);
    assert_eq!(e.effective_toughness(land), None);
    assert!(!reverted.has_type("Creature"));
    assert!(reverted.has_type("Artifact"));
    assert!(reverted.has_type("Land"));
    assert!(reverted.has_type("Clue"));

    // Invalid animation targets and underfunded activation are rejected without spending mana.
    let mut e = engine(188_022_003);
    let animist = cast_card_to_battlefield(&mut e, "alloy_animist", mana(0, 0, 0, 0, 1, 0));
    let creature_artifact = inject_creature_on_battlefield(&mut e, 0, "ornithopter");
    let enemy_artifact = inject_permanent_on_battlefield(&mut e, 1, "hedron_archive");
    let nonartifact_creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let nonartifact_permanent = inject_permanent_on_battlefield(&mut e, 0, "forest");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 2));
    for target in [
        creature_artifact,
        enemy_artifact,
        nonartifact_creature,
        nonartifact_permanent,
    ] {
        assert!(
            apply_ability(&mut e, 0, animist, 0, permanent_target(target)).is_err(),
            "illegal Alloy Animist target"
        );
        assert_eq!(pool(&e, 0), (0, 0, 0, 0, 1, 2));
        assert!(e.state.stack.is_empty());
    }
    assert!(apply_ability(&mut e, 0, animist, 0, vec![]).is_err());

    // A legal target that leaves before resolution fizzles the ability without animation.
    let mut stale = engine(188_022_005);
    let animist = cast_card_to_battlefield(&mut stale, "alloy_animist", mana(0, 0, 0, 0, 1, 0));
    let target = inject_permanent_on_battlefield(&mut stale, 0, "hedron_archive");
    let bystander = inject_permanent_on_battlefield(&mut stale, 0, "gilded_lotus");
    give_mana(&mut stale, 0, mana(0, 0, 0, 0, 1, 2));
    apply_ability(&mut stale, 0, animist, 0, permanent_target(target))
        .expect("activate Alloy Animist on a legal target");
    assert_eq!(stale.state.stack.len(), 1);
    move_permanent_to_graveyard(&mut stale, 0, target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(
        stale.effective_power(bystander),
        None,
        "the stale target fizzle does not animate another artifact"
    );
    assert!(!stale
        .characteristics(bystander)
        .expect("bystander characteristics")
        .has_type("Creature"));
    assert!(stale.state.stack.is_empty());

    let mut underfunded_engine = engine(188_022_004);
    let animist = cast_card_to_battlefield(
        &mut underfunded_engine,
        "alloy_animist",
        mana(0, 0, 0, 0, 1, 0),
    );
    let artifact = inject_permanent_on_battlefield(&mut underfunded_engine, 0, "hedron_archive");
    give_mana(&mut underfunded_engine, 0, mana(0, 0, 0, 0, 1, 1));
    assert!(apply_ability(
        &mut underfunded_engine,
        0,
        animist,
        0,
        permanent_target(artifact)
    )
    .is_err());
    assert_eq!(pool(&underfunded_engine, 0), (0, 0, 0, 0, 1, 1));
    assert!(underfunded_engine.state.stack.is_empty());
}

#[test]
fn q188_creature_nim_shambler_static_and_regenerate() {
    // Cast as printed 2/1 and count only artifacts its controller controls.
    let mut e = engine(188_023_001);
    let nim = cast_card_to_battlefield(&mut e, "nim_shambler", mana(0, 0, 2, 0, 0, 2));
    assert_eq!(
        (e.effective_power(nim), e.effective_toughness(nim)),
        (Some(2), Some(1)),
        "no other artifact controlled"
    );
    let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "gilded_lotus");
    let own_artifact_creature = inject_creature_on_battlefield(&mut e, 0, "ornithopter");
    inject_permanent_on_battlefield(&mut e, 1, "hedron_archive");
    assert_eq!(
        (e.effective_power(nim), e.effective_toughness(nim)),
        (Some(4), Some(1)),
        "two controlled artifacts add two power and no toughness; opponent's does not count"
    );
    move_permanent_to_graveyard(&mut e, 0, own_artifact);
    assert_eq!(
        (e.effective_power(nim), e.effective_toughness(nim)),
        (Some(3), Some(1)),
        "the live count decreases when a controlled artifact leaves"
    );
    move_permanent_to_graveyard(&mut e, 0, own_artifact_creature);
    assert_eq!(
        (e.effective_power(nim), e.effective_toughness(nim)),
        (Some(2), Some(1))
    );

    // Sacrifice a creature: regenerate the source; the shield replaces one destruction.
    let mut e = engine(188_023_002);
    let nim = cast_card_to_battlefield(&mut e, "nim_shambler", mana(0, 0, 2, 0, 0, 2));
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let enemy_fodder = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(
        0,
        &activate_with_costs_for(
            &e,
            nim,
            0,
            vec![],
            vec![permanent_cost_selection(0, fodder)],
        ),
    )
    .expect("sacrifice a controlled creature to regenerate Nim Shambler");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enemy_fodder].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&nim].zone, Zone::Battlefield);
    assert!(!e.state.objects[&nim].tapped, "no tap cost");
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&nim].regeneration_shields, 1);
    cast_targeted_spell(
        &mut e,
        "murder",
        mana(0, 0, 2, 0, 0, 1),
        permanent_target(nim),
    );
    assert_eq!(
        e.state.objects[&nim].zone,
        Zone::Battlefield,
        "the regeneration shield replaces destruction"
    );
    assert!(e.state.objects[&nim].tapped);
    assert_eq!(e.state.objects[&nim].regeneration_shields, 0);
    cast_targeted_spell(
        &mut e,
        "murder",
        mana(0, 0, 2, 0, 0, 1),
        permanent_target(nim),
    );
    assert_eq!(e.state.objects[&nim].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&enemy_fodder].zone, Zone::Battlefield);

    // An opponent's creature cannot pay the sacrifice cost.
    let mut e = engine(188_023_003);
    let nim = cast_card_to_battlefield(&mut e, "nim_shambler", mana(0, 0, 2, 0, 0, 2));
    let enemy_fodder = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert!(e
        .apply_scenario_command(
            0,
            &activate_with_costs_for(
                &e,
                nim,
                0,
                vec![],
                vec![permanent_cost_selection(0, enemy_fodder)],
            ),
        )
        .is_err());
    assert_eq!(e.state.objects[&enemy_fodder].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&nim].zone, Zone::Battlefield);
    assert!(!e.state.objects[&nim].tapped);
    assert!(e.state.stack.is_empty());

    // The source itself is a creature and may pay the sacrifice cost; it receives no shield.
    let mut e = engine(188_023_004);
    let nim = cast_card_to_battlefield(&mut e, "nim_shambler", mana(0, 0, 2, 0, 0, 2));
    e.apply_scenario_command(
        0,
        &activate_with_costs_for(&e, nim, 0, vec![], vec![permanent_cost_selection(0, nim)]),
    )
    .expect("the source creature can sacrifice itself");
    assert_eq!(e.state.objects[&nim].zone, Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&nim].regeneration_shields, 0);
}

// ============================================================================
// Remaining single-static entry
// ============================================================================

#[test]
fn q188_static_ramunap_excavator_and_land_play_restrictions() {
    let mut e = engine(188_032_001);
    let excavator = cast_card_to_battlefield(&mut e, "ramunap_excavator", mana(0, 0, 0, 0, 1, 2));
    assert_eq!(
        (
            e.effective_power(excavator),
            e.effective_toughness(excavator)
        ),
        (Some(2), Some(3))
    );
    let characteristics = e.characteristics(excavator).expect("characteristics");
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Snake"));
    assert!(characteristics.has_type("Cleric"));

    let own_forest = inject_graveyard_card(&mut e, 0, "forest");
    let second_forest = inject_graveyard_card(&mut e, 0, "forest");
    inject_graveyard_card(&mut e, 0, "barren_moor");
    let opponent_forest = inject_graveyard_card(&mut e, 1, "forest");
    let generation = e
        .state
        .zone_change_generation
        .get(&own_forest)
        .copied()
        .unwrap_or(0);
    let legal = graveyard_land_actions(&mut e);
    assert!(legal.iter().any(|action| {
        action.source_zone == rv1::CastSourceZone::Graveyard as i32
            && action.object_id == own_forest
            && action.zone_change_generation == generation
    }));
    assert!(!legal
        .iter()
        .any(|action| action.object_id == opponent_forest));
    let opponent_generation = e
        .state
        .zone_change_generation
        .get(&opponent_forest)
        .copied()
        .unwrap_or(0);
    assert!(
        e.apply_scenario_command(
            0,
            &play_land_from_graveyard(opponent_forest, opponent_generation)
        )
        .is_err(),
        "an opponent's graveyard land is not playable by this controller"
    );
    assert_eq!(e.state.objects[&opponent_forest].zone, Zone::Graveyard);
    assert_eq!(e.state.lands_played_this_turn, 0);
    assert!(
        e.initial_response_batch().legal_by_player[&0]
            .zone_ability_actions
            .is_empty(),
        "Ramunap does not grant activated abilities of graveyard land cards"
    );
    e.apply_scenario_command(0, &play_land_from_graveyard(own_forest, generation))
        .expect("play a land from own graveyard with Ramunap Excavator");
    assert_eq!(e.state.objects[&own_forest].zone, Zone::Battlefield);
    assert_eq!(e.state.lands_played_this_turn, 1);
    let second_generation = e
        .state
        .zone_change_generation
        .get(&second_forest)
        .copied()
        .unwrap_or(0);
    assert!(!graveyard_land_actions(&mut e)
        .iter()
        .any(|action| action.object_id == second_forest));
    assert!(e
        .apply_scenario_command(
            0,
            &play_land_from_graveyard(second_forest, second_generation)
        )
        .is_err());
    assert_eq!(e.state.objects[&second_forest].zone, Zone::Graveyard);

    // The permission ends when the source leaves the battlefield.
    e.state.lands_played_this_turn = 0;
    assert!(
        graveyard_land_actions(&mut e)
            .iter()
            .any(|action| action.object_id == second_forest),
        "with the source present and no land played this turn, the second graveyard land is offered"
    );
    move_permanent_to_graveyard(&mut e, 0, excavator);
    assert!(
        graveyard_land_actions(&mut e).is_empty(),
        "source leaving removes the own-graveyard land-play permission"
    );
    assert!(e
        .apply_scenario_command(
            0,
            &play_land_from_graveyard(second_forest, second_generation)
        )
        .is_err());
    assert_eq!(e.state.objects[&second_forest].zone, Zone::Graveyard);

    // Opponent-controlled Ramunap Excavator does not grant this player's graveyard land play.
    let mut e = engine(188_032_002);
    inject_creature_on_battlefield(&mut e, 1, "ramunap_excavator");
    let own_forest = inject_graveyard_card(&mut e, 0, "forest");
    assert!(!graveyard_land_actions(&mut e)
        .iter()
        .any(|action| action.object_id == own_forest));
    assert!(graveyard_land_actions(&mut e).is_empty());

    // Main-phase timing and stale generation are required for this permission too.
    let mut e = engine(188_032_003);
    cast_card_to_battlefield(&mut e, "ramunap_excavator", mana(0, 0, 0, 0, 1, 2));
    let forest = inject_graveyard_card(&mut e, 0, "forest");
    let generation = e
        .state
        .zone_change_generation
        .get(&forest)
        .copied()
        .unwrap_or(0);
    e.state.turn_step = TurnStep::Upkeep;
    assert!(graveyard_land_actions(&mut e).is_empty());
    assert!(e
        .apply_scenario_command(0, &play_land_from_graveyard(forest, generation))
        .is_err());
    e.state.turn_step = TurnStep::Main1;
    *e.state.zone_change_generation.entry(forest).or_default() += 1;
    assert!(e
        .apply_scenario_command(0, &play_land_from_graveyard(forest, generation))
        .is_err());
    assert_eq!(e.state.objects[&forest].zone, Zone::Graveyard);
    assert_eq!(e.state.lands_played_this_turn, 0);
}
