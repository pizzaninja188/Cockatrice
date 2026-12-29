//! Issue #383: how many modes a player may choose: a live limit, a budget, or the same mode again.
//! `card_rows/modal_allowance.ron` covers the cards; this file covers published offers, copies,
//! players leaving and extra turns.
//!
//! CR 601.2b, 700.2a, 700.2d, 700.2i (choosing modes), 608.2b (targets that left), 707.10 (copies),
//! 514.2 ("until the end of your next turn"), 800.4a (leaving).
use super::helpers::semantic::{accepted, generation};
use super::helpers::*;
use tricerules_cards::CardRegistry;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{Concede, LegalHandAction};

const GIANT: &str = r#"(
    id: "giant", name: "Giant", face_id: "giant", mana_cost: "{3}{R}", types: ["Creature", "Giant"],
    power: 3, toughness: 3,
)"#;
/// Up to three pawprints of 2 damage to a target creature.
const VOLLEY: &str = r#"(
    id: "volley", name: "Volley", face_id: "volley", mana_cost: "{0}", types: ["Instant"],
    modal_spell: (min_modes: 0, max_modes: 3, mode_budget: Some(3), repeatable_modes: true, modes: [
        (mode_id: "hit", presentation: Fallback, budget_cost: 1,
         effects: [DamageTarget(amount: 2, target: (kind: Creature))]),
        (mode_id: "gain", presentation: Fallback, budget_cost: 2, effects: [GainLife(amount: 1)]),
    ]),
)"#;
/// One repeatable mode, written as a program whose choice parks the spell each time.
const TUCK: &str = r#"(
    id: "tuck", name: "Tuck", face_id: "tuck", mana_cost: "{0}", types: ["Instant"],
    modal_spell: (min_modes: 1, max_modes: 3, repeatable_modes: true, modes: [(
        mode_id: "tuck", presentation: Fallback,
        program: Some((
            body: (steps: [(id: "tuck", kind: Perform(PutInOwnersLibrary(
                subject: Chosen((kind: Creature)), placement: OwnerChoiceTopOrBottom,
            )))]),
            target_bindings: [(instruction_id: "tuck", role: Subject, target_group_index: 0)],
        )),
        targeting: Some((groups: [(min: 1, max: 1, prompt: "Choose target creature", effect_indices: [])])),
    )]),
)"#;
/// "Choose one. If there are two or more cards in your graveyard, choose one or more instead."
const ECHO: &str = r#"(
    id: "echo", name: "Echo", face_id: "echo", mana_cost: "{0}", types: ["Sorcery"],
    flashback_cost: Some("{0}"),
    modal_spell: (min_modes: 1, max_modes: 2, mode_limit: Some(Conditional(
        condition: Quantity(count: GraveyardCards(owners: Controller), min: Some(2)), when_true: 2, otherwise: 1,
    )), modes: [
        (mode_id: "gain", presentation: Fallback, effects: [GainLife(amount: 1)]),
        (mode_id: "draw", presentation: Fallback, effects: [Draw(count: 1)]),
    ]),
)"#;
const FORESIGHT: &str = r#"(
    id: "foresight", name: "Foresight", face_id: "foresight", mana_cost: "{0}", types: ["Sorcery"],
    spell_effect: [Scry(who: TargetedPlayer(group_index: 0, kind: AnyPlayer), count: 2), GainLife(amount: 1)],
    targeting: Some((groups: [(min: 1, max: 1, prompt: "Choose target player to scry 2", effect_indices: [0])])),
)"#;
/// The exile and burn modes of Season of the Bold as one spell.
const BOLD: &str = r#"(
    id: "bold", name: "Bold", face_id: "bold", mana_cost: "{0}", types: ["Sorcery"],
    spell_effect: [
        ExileTopWithPlayPermission(player: Controller, count: 1),
        CreateRepeatingDelayedTrigger(duration: UntilEndOfYourNextTurn, ability: (
            ability_id: "burn", presentation: Fallback, trigger: WheneverPlayerCastsSpell(caster: Controller),
            effect: [GainLife(amount: 1)],
        )),
    ],
)"#;
const TIME: &str = r#"(
    id: "time", name: "Time", face_id: "time", mana_cost: "{0}", types: ["Sorcery"],
    spell_effect: [TakeExtraTurns(count: 1)],
)"#;

fn game(seed: u64, players: &[i32]) -> GameEngine {
    let card = |name: &str| {
        std::fs::read_to_string(format!(
            "{}/../tricerules-cards/data/{name}.ron",
            env!("CARGO_MANIFEST_DIR")
        ))
        .expect("card data")
    };
    let printed = ["forest", "twincast", "ornithopter", "season_of_loss"].map(card);
    let mut chunks = vec![GIANT, VOLLEY, TUCK, ECHO, FORESIGHT, BOLD, TIME];
    chunks.extend(printed.iter().map(String::as_str));
    let registry = Box::leak(Box::new(
        CardRegistry::from_chunks_and_tokens(&chunks, &[]).expect("registry"),
    ));
    let decks = vec![vec!["forest".into(); 30]; players.len()];
    let mut engine =
        GameEngine::new(registry, seed, players, 20, Some(decks), true).expect("new game");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn offer(engine: &mut GameEngine, card: &str) -> LegalHandAction {
    let slot = hand_index_for_card(engine, 0, card) as u32;
    engine.initial_response_batch().legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == slot && !action.modes.is_empty())
        .expect("a modal offer")
        .clone()
}

fn cast(engine: &mut GameEngine, card: &str, targets: Vec<TargetRef>) -> u32 {
    let object = inject_card_into_hand(engine, 0, card);
    let slot = hand_index_for_card(engine, 0, card);
    accepted(engine, 0, &cast_spell(slot, targets));
    object
}

fn cast_modes(engine: &mut GameEngine, card: &str, modes: Vec<(u32, Vec<TargetRef>)>) -> u32 {
    let object = inject_card_into_hand(engine, 0, card);
    let slot = hand_index_for_card(engine, 0, card);
    accepted(engine, 0, &cast_modal_spell(slot, modes));
    object
}

/// Everyone still in the game passes once.
fn all_pass(engine: &mut GameEngine) -> RuledEventBatch {
    let mut batch = RuledEventBatch::default();
    for _ in 0..engine.state.players.iter().filter(|p| !p.has_lost).count() {
        let actor = engine.state.priority_player_id();
        batch = accepted(engine, actor, &pass());
    }
    batch
}

fn resolve_all(engine: &mut GameEngine) {
    while !engine.state.stack.is_empty() {
        all_pass(engine);
    }
}

fn concede(engine: &mut GameEngine, player: i32) {
    let command = RuledCommand {
        cmd: Some(Cmd::Concede(Concede {})),
    };
    accepted(engine, player, &command);
}

fn finish_turn(engine: &mut GameEngine) {
    let turn = engine.state.turn_instance;
    while engine.state.turn_instance == turn {
        resolve_cleanup_discards_if_any(engine);
        let actor = engine.state.priority_player_id();
        accepted(engine, actor, &pass());
    }
}

#[test]
fn issue_383_an_offer_publishes_its_budget_repeats_and_live_maximum() {
    let mut engine = game(383_001, &[0, 1]);
    inject_card_into_hand(&mut engine, 0, "volley");
    inject_card_into_hand(&mut engine, 0, "echo");
    let volley = offer(&mut engine, "volley");
    assert_eq!((volley.min_modes, volley.max_modes), (0, 3));
    assert_eq!(volley.mode_budget, Some(3));
    assert!(volley.modes_repeatable);
    let costs: Vec<_> = volley.modes.iter().map(|mode| mode.budget_cost).collect();
    assert_eq!(costs, [1, 2]);
    assert!(!volley.modes[0].selectable, "no creature to target");

    inject_graveyard_card(&mut engine, 0, "forest");
    inject_graveyard_card(&mut engine, 1, "forest");
    let echo = offer(&mut engine, "echo");
    assert_eq!((echo.min_modes, echo.max_modes), (1, 1));
    assert_eq!((echo.mode_budget, echo.modes_repeatable), (None, false));
    inject_graveyard_card(&mut engine, 0, "forest");
    assert_eq!(offer(&mut engine, "echo").max_modes, 2);
}

/// "That player" of a delayed cast trigger is the caster, as for a permanent's cast trigger.
#[test]
fn issue_403_a_delayed_cast_trigger_names_the_caster() {
    let mut engine = game(403_010, &[0, 1]);
    cast(&mut engine, "bold", vec![]);
    resolve_all(&mut engine);
    cast(&mut engine, "ornithopter", vec![]);
    let trigger = engine.state.stack.last().expect("the delayed trigger");
    assert_eq!(engine.state.stack.len(), 2);
    assert_eq!(trigger.trigger_context.affected_player, Some(0));
}

/// CR 601.2a: a spell cast from the graveyard has left it before its modes are chosen.
#[test]
fn issue_383_a_spell_cast_from_the_graveyard_does_not_count_itself() {
    let mut engine = game(383_002, &[0, 1]);
    let echo = inject_graveyard_card(&mut engine, 0, "echo");
    inject_graveyard_card(&mut engine, 0, "forest");
    let offered = |engine: &mut GameEngine| {
        engine.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .find(|action| action.object_id == echo)
            .expect("a flashback offer")
            .max_modes
    };
    let mut both = flashback_cast(echo, 0, generation(&engine, echo));
    if let Some(Cmd::CastSpell(cast)) = both.cmd.as_mut() {
        cast.targets.clear();
        cast.selected_modes = [0, 1]
            .map(
                |mode_index| tricerules_proto::ruled::v1::SelectedSpellMode {
                    mode_index,
                    targets: Vec::new(),
                },
            )
            .to_vec();
    }
    assert_eq!(offered(&mut engine), 1);
    assert!(engine.apply_scenario_command(0, &both).is_err());
    inject_graveyard_card(&mut engine, 0, "forest");
    assert_eq!(offered(&mut engine), 2);
    accepted(&mut engine, 0, &both);
}

/// CR 700.2d and 608.2b: each choice of a mode keeps its own target, even when another's is gone.
#[test]
fn issue_383_repeats_of_a_mode_keep_their_own_targets() {
    let mut engine = game(383_003, &[0, 1]);
    let giants = [(); 3].map(|()| inject_permanent_on_battlefield(&mut engine, 1, "giant"));
    let modes = giants.map(|giant| (0, target_object(giant))).to_vec();
    cast_modes(&mut engine, "volley", modes);
    move_battlefield_to_hand(&mut engine, 1, giants[0]);
    resolve_all(&mut engine);
    let damage = giants.map(|giant| engine.state.objects[&giant].damage);
    assert_eq!(damage, [0, 2, 2]);

    // Two at one creature are lethal together.
    let modes = vec![(0, target_object(giants[1])), (1, vec![])];
    cast_modes(&mut engine, "volley", modes);
    resolve_all(&mut engine);
    assert_eq!(engine.state.objects[&giants[1]].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&giants[2]].zone, Zone::Battlefield);
    assert_eq!(engine.state.players[0].life, 21);
}

/// The same through mode programs, each of which stops for the owner's choice.
#[test]
fn issue_383_repeats_of_a_program_mode_keep_their_own_targets() {
    let mut engine = game(383_009, &[0, 1]);
    let giants = [(); 3].map(|()| inject_permanent_on_battlefield(&mut engine, 1, "giant"));
    let modes = giants.map(|giant| (0, target_object(giant))).to_vec();
    cast_modes(&mut engine, "tuck", modes);
    move_battlefield_to_hand(&mut engine, 1, giants[1]);
    let mut batch = all_pass(&mut engine);
    for giant in [giants[0], giants[2]] {
        assert_eq!(engine.state.objects[&giant].zone, Zone::Battlefield);
        let choice = find_resolution_choice(&batch).expect("top or bottom");
        assert_eq!(choice.deciding_player_id, 1);
        batch = accepted(&mut engine, 1, &select_resolution_branch(1));
        assert_eq!(engine.state.objects[&giant].zone, Zone::Library);
    }
    assert!(engine.state.stack.is_empty());
    assert_eq!(engine.state.objects[&giants[1]].zone, Zone::Hand);
}

/// CR 707.10c: a copy keeps the chosen modes, and each repeat may get a new target of its own.
#[test]
fn issue_383_a_copy_retargets_each_repeat_of_a_mode() {
    let mut engine = game(383_004, &[0, 1]);
    let giants = [(); 4].map(|()| inject_permanent_on_battlefield(&mut engine, 1, "giant"));
    let modes = vec![(0, target_object(giants[0])), (0, target_object(giants[1]))];
    let volley = cast_modes(&mut engine, "volley", modes);
    give_mana(&mut engine, 0, mana_gift(0, 2, 0, 0, 0, 0));
    cast(&mut engine, "twincast", target_object(volley));
    all_pass(&mut engine);
    for giant in [giants[2], giants[3]] {
        accepted(&mut engine, 0, &submit_resolution_choice(vec![giant]));
    }
    assert!(engine.state.pending_resolution.is_none());
    all_pass(&mut engine);
    let damage = |engine: &GameEngine| giants.map(|giant| engine.state.objects[&giant].damage);
    assert_eq!(damage(&engine), [0, 0, 2, 2]);
    resolve_all(&mut engine);
    assert_eq!(damage(&engine), [2, 2, 2, 2]);
}

/// Player 9 is scrying for player 4's spell.
fn scry_by_another_player(seed: u64) -> GameEngine {
    let mut engine = game(seed, &[4, 9, 15]);
    let slot = inject_card_into_hand(&mut engine, 0, "foresight");
    assert!(engine.state.players[0].hand.contains(&slot));
    let slot = hand_index_for_card(&engine, 0, "foresight");
    accepted(&mut engine, 4, &cast_spell(slot, target_player(9)));
    let batch = all_pass(&mut engine);
    let choice = find_resolution_choice(&batch).expect("a scry choice");
    assert_eq!(choice.deciding_player_id, 9);
    let library = &engine.state.players[1].library;
    let mut candidates = choice.candidate_object_ids.clone();
    candidates.sort_unstable();
    let mut top = library.iter().take(2).copied().collect::<Vec<_>>();
    top.sort_unstable();
    assert_eq!(candidates, top, "the target looks at its own library");
    engine
}

#[test]
fn issue_383_the_rest_of_the_spell_happens_when_the_scrying_player_leaves() {
    let mut engine = scry_by_another_player(383_005);
    concede(&mut engine, 9);
    assert!(engine.state.pending_resolution.is_none());
    assert!(engine.state.stack.is_empty());
    assert_eq!(engine.state.players[0].life, 21);
}

#[test]
fn issue_383_another_player_finishes_its_scry_when_the_controller_leaves() {
    let mut engine = scry_by_another_player(383_006);
    concede(&mut engine, 4);
    let top = engine.state.players[1].library[0];
    assert!(engine.state.pending_resolution.is_some());
    accepted(&mut engine, 9, &submit_resolution_choice(vec![top]));
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(engine.state.players[1].library.back(), Some(&top));
}

/// CR 514.2: an extra turn is the player's next turn, and another player's turns never are.
#[test]
fn issue_383_until_the_end_of_your_next_turn_ends_with_an_extra_turn() {
    let mut engine = game(383_007, &[0, 1]);
    cast(&mut engine, "bold", vec![]);
    resolve_all(&mut engine);
    cast(&mut engine, "time", vec![]);
    // The watcher sees this cast too.
    resolve_all(&mut engine);
    assert_eq!(engine.state.players[0].life, 21);
    finish_turn(&mut engine);
    assert_eq!(engine.state.active_player_id(), 0, "the extra turn");
    while engine.state.turn_step != tricerules_core::TurnStep::Main1 {
        all_pass(&mut engine);
    }
    assert_eq!(engine.state.active_exile_play_permissions.len(), 1);
    cast(&mut engine, "ornithopter", vec![]);
    resolve_all(&mut engine);
    assert_eq!(engine.state.players[0].life, 22);

    finish_turn(&mut engine);
    assert_eq!(engine.state.active_player_id(), 1);
    assert!(engine.state.active_exile_play_permissions.is_empty());
    assert!(engine.state.active_event_observers.is_empty());
}

/// "Died under your control" looks at who controlled the creature last, not who owns it.
#[test]
fn issue_383_season_of_loss_counts_a_borrowed_creature_for_its_controller() {
    let mut engine = game(383_008, &[0, 1]);
    let borrowed = inject_permanent_on_battlefield(&mut engine, 0, "giant");
    engine.state.objects.get_mut(&borrowed).unwrap().owner = 1;
    let theirs = inject_permanent_on_battlefield(&mut engine, 1, "giant");
    give_mana(&mut engine, 0, mana_gift(0, 0, 5, 0, 0, 0));
    let library = engine.state.players[0].library.len();
    cast_modes(
        &mut engine,
        "season_of_loss",
        vec![(0, vec![]), (1, vec![])],
    );
    all_pass(&mut engine);
    // Both cards enter their owner's graveyard together, and that player orders them.
    accepted(
        &mut engine,
        1,
        &submit_resolution_choice(vec![borrowed, theirs]),
    );
    for giant in [borrowed, theirs] {
        assert_eq!(engine.state.objects[&giant].zone, Zone::Graveyard);
    }
    assert!(engine.state.players[1].graveyard.contains(&borrowed));
    assert_eq!(engine.state.players[0].library.len(), library - 1);
}
