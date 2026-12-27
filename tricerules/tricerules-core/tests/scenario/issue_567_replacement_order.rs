//! #567: the affected player orders the replacement effects of life gains, deaths and mills
//! (CR 616.1, 616.1f, 614.5), and nothing of the command happens before every choice is made.
//!
//! Expected totals come from the printed cards: Leyline of Hope adds 1 and Rhox Faithmender
//! doubles a life gain, The Darkness Crystal exiles, gains its controller 2 life and remembers the
//! card, Leyline of the Void only exiles, The Water Crystal adds 4 and Bruvac doubles a mill.
use super::helpers::ScenarioCommandExt;
use super::helpers::*;
use prost::Message;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1 as rv1;

const HOPE: &str = "leyline_of_hope";
const DOUBLER: &str = "rhox_faithmender";
const CRYSTAL: &str = "the_darkness_crystal";
const VOID: &str = "leyline_of_the_void";
const BEARS: &str = "grizzly_bears";

fn game(seed: u64) -> GameEngine {
    let deck = deck_with("forest", &[]);
    engine_at_main1(seed, Some([deck.clone(), deck]))
}

fn game_of_three(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1, 2],
        20,
        Some(vec![deck_with("forest", &[]); 3]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut e);
    e
}

fn on_board(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_permanent_on_battlefield(e, player, card)
}

fn creature(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_creature_on_battlefield(e, player, card)
}

fn cast(e: &mut GameEngine, card: &str, targets: Vec<TargetRef>) -> u32 {
    let oid = inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    oid
}

/// Everyone passes until the stack is empty or a player must choose. Returns the last batch.
fn resolve(e: &mut GameEngine) -> RuledEventBatch {
    loop {
        let actor = e.state.priority_player_id();
        let batch = e.apply_scenario_command(actor, &pass()).unwrap();
        if e.state.stack.is_empty() || e.state.blocking_choice().is_some() {
            return batch;
        }
    }
}

fn life(e: &GameEngine) -> Vec<i32> {
    e.state.players.iter().map(|player| player.life).collect()
}

fn zone(e: &GameEngine, oid: u32) -> Zone {
    e.state.objects[&oid].zone
}

/// The player and source names of the open replacement prompt.
fn prompt(batch: &RuledEventBatch) -> (i32, Vec<String>) {
    let choice = find_resolution_choice(batch).expect("a replacement prompt");
    assert_eq!(choice.choice_kind, ChoiceKind::ReplacementEffect as i32);
    assert_ne!(choice.resolution_prompt_id, 0);
    let names = choice
        .replacement_options
        .iter()
        .map(|option| option.source_card_name.clone())
        .collect();
    (choice.deciding_player_id, names)
}

/// Answer the prompt in `batch` with the effect of the source named `source`.
fn choose(e: &mut GameEngine, batch: &RuledEventBatch, source: &str) -> RuledEventBatch {
    let choice = find_resolution_choice(batch).expect("a replacement prompt");
    e.apply_command(choice.deciding_player_id, &answer(&choice, source))
        .unwrap()
}

fn answer(choice: &rv1::ResolutionChoiceRequired, source: &str) -> RuledCommand {
    let option = choice
        .replacement_options
        .iter()
        .find(|option| option.source_card_name == source)
        .unwrap_or_else(|| panic!("{source} in {:?}", choice.replacement_options));
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
            resolution_prompt_id: choice.resolution_prompt_id,
            chosen_object_ids: vec![option.application_id],
            ..Default::default()
        })),
    }
}

/// Whether `crystal`'s last ability, usable now by `player`, can return `card`.
fn crystal_remembers(e: &mut GameEngine, crystal: u32, player: i32, card: u32) -> bool {
    e.initial_response_batch().legal_by_player[&player]
        .valid_targets_by_ability
        .get(&(u64::from(crystal) << 32))
        .is_some_and(|targets| targets.groups[0].valid_exile_ids.contains(&card))
}

#[test]
fn the_gaining_player_orders_an_addition_and_a_doubling() {
    for (first, expected) in [("Leyline of Hope", 36), ("Rhox Faithmender", 35)] {
        let mut e = game(567_001);
        on_board(&mut e, 0, HOPE);
        creature(&mut e, 0, DOUBLER);
        let mercy = cast(&mut e, "angels_mercy", vec![]);
        let asked = resolve(&mut e);
        assert_eq!(
            prompt(&asked),
            (0, vec!["Leyline of Hope".into(), "Rhox Faithmender".into()])
        );
        // Nothing of the spell has happened yet.
        assert_eq!(life(&e), [20, 20]);
        assert_eq!(zone(&e, mercy), Zone::Stack);
        let done = choose(&mut e, &asked, first);
        assert!(find_resolution_choice(&done).is_none());
        assert_eq!(life(&e), [expected, 20], "{first} first");
        assert_eq!(life_changes_in(&done).len(), 1);
        assert_eq!(zone(&e, mercy), Zone::Graveyard);
    }
}

/// CR 616.1f: with two doublings and an addition, the addition can go first, second or last.
#[test]
fn the_remaining_effects_are_offered_again_after_each_choice() {
    let mut e = game(567_002);
    on_board(&mut e, 0, HOPE);
    creature(&mut e, 0, DOUBLER);
    on_board(&mut e, 0, "boon_reflection");
    cast(&mut e, "angels_mercy", vec![]);
    let asked = resolve(&mut e);
    assert_eq!(prompt(&asked).1.len(), 3);
    let again = choose(&mut e, &asked, "Boon Reflection");
    assert_eq!(
        prompt(&again),
        (0, vec!["Leyline of Hope".into(), "Rhox Faithmender".into()])
    );
    choose(&mut e, &again, "Leyline of Hope");
    assert_eq!(life(&e), [20 + (7 * 2 + 1) * 2, 20]);
}

#[test]
fn doublings_alone_do_not_ask() {
    let mut e = game(567_003);
    creature(&mut e, 0, DOUBLER);
    on_board(&mut e, 0, "boon_reflection");
    cast(&mut e, "angels_mercy", vec![]);
    assert!(find_resolution_choice(&resolve(&mut e)).is_none());
    assert_eq!(life(&e), [48, 20]);
}

/// Combat damage reached through automatic passes: the blocks stay declared and only the damage
/// waits for the choice.
#[test]
fn lifelink_combat_damage_asks_after_blocks_are_declared() {
    for (first, expected) in [("Leyline of Hope", 24), ("Rhox Faithmender", 23)] {
        let deck = deck_with("forest", &[]);
        let mut e = engine_at_attack(567_004, Some([deck.clone(), deck]));
        on_board(&mut e, 0, HOPE);
        // A 1/5 with lifelink.
        let attacker = on_board(&mut e, 0, DOUBLER);
        let blocker = creature(&mut e, 1, BEARS);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .unwrap();
        while e.state.turn_step != tricerules_core::TurnStep::DeclareBlockers {
            let actor = e.state.priority_player_id();
            e.apply_scenario_command(actor, &pass()).unwrap();
        }
        let block = declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]);
        let policies = [0, 1]
            .map(|player_id| rv1::AutoPassPolicy {
                player_id,
                ..Default::default()
            })
            .to_vec();
        let asked = e
            .apply_scenario_command(
                1,
                &RuledCommand {
                    cmd: Some(Cmd::CanonicalGameplay(rv1::CanonicalGameplayCommand {
                        command: block.encode_to_vec(),
                        auto_pass_policies: policies,
                    })),
                },
            )
            .unwrap();
        assert_eq!(prompt(&asked).0, 0);
        assert_eq!(blockers_declared_in(&asked).len(), 1, "the block is public");
        assert_eq!(e.state.objects[&blocker].damage, 0);
        choose(&mut e, &asked, first);
        assert_eq!(life(&e), [expected, 20], "{first} first");
        assert_eq!(e.state.objects[&blocker].damage, 1);
    }
}

/// Player 1's Crystal and Leyline of the Void both exile player 0's dying creature.
fn crystal_and_void(seed: u64) -> (GameEngine, u32, u32) {
    let mut e = game(seed);
    let crystal = on_board(&mut e, 1, CRYSTAL);
    on_board(&mut e, 1, VOID);
    let bears = creature(&mut e, 0, BEARS);
    (e, crystal, bears)
}

#[test]
fn the_dying_creatures_controller_chooses_what_exiles_it() {
    for way in ["murder", "lightning_bolt", "village_rites"] {
        for (source, gained) in [("The Darkness Crystal", 2), ("Leyline of the Void", 0)] {
            let (mut e, crystal, bears) = crystal_and_void(567_100);
            let asked = if way == "village_rites" {
                // Sacrificed as a cost: the spell isn't cast until the choice is made.
                inject_card_into_hand(&mut e, 0, way);
                grant_pool(&mut e, 0);
                let slot = hand_index_for_card(&e, 0, way);
                let cost = permanent_cost_selection(0, bears);
                e.apply_scenario_command(0, &cast_spell_with_costs(slot, vec![], vec![cost]))
                    .unwrap()
            } else {
                cast(&mut e, way, target_object(bears));
                resolve(&mut e)
            };
            assert_eq!(
                prompt(&asked),
                (
                    0,
                    vec!["The Darkness Crystal".into(), "Leyline of the Void".into()]
                ),
                "{way}"
            );
            assert_eq!(zone(&e, bears), Zone::Battlefield);
            let done = choose(&mut e, &asked, source);
            assert_eq!(
                permanents_moved_in(&done)
                    .iter()
                    .filter(|m| m.object_id == bears)
                    .count(),
                1
            );
            assert_eq!(zone(&e, bears), Zone::Exile);
            assert_eq!(life(&e), [20, 20 + gained], "{way}, {source}");
            if way == "village_rites" {
                assert_eq!(e.state.stack.len(), 1, "the spell is cast once");
                resolve(&mut e);
            }
            grant_pool(&mut e, 1);
            e.apply_scenario_command(0, &pass()).unwrap();
            assert_eq!(
                crystal_remembers(&mut e, crystal, 1, bears),
                gained > 0,
                "{way}, {source}"
            );
        }
    }
}

/// CR 122.1h: a finality counter is one more effect that exiles the creature.
#[test]
fn a_finality_counter_is_one_of_the_choices() {
    for (source, gained) in [("The Darkness Crystal", 2), ("Grizzly Bears", 0)] {
        let mut e = game(567_101);
        on_board(&mut e, 1, CRYSTAL);
        let bears = creature(&mut e, 0, BEARS);
        e.state
            .objects
            .get_mut(&bears)
            .unwrap()
            .set_counter(tricerules_cards::CounterKind::Finality, 1);
        cast(&mut e, "murder", target_object(bears));
        let asked = resolve(&mut e);
        choose(&mut e, &asked, source);
        assert_eq!(zone(&e, bears), Zone::Exile);
        assert_eq!(life(&e), [20, 20 + gained]);
    }
}

#[test]
fn plain_exiles_and_creatures_that_survive_do_not_ask() {
    let mut e = game(567_102);
    on_board(&mut e, 1, VOID);
    on_board(&mut e, 1, "rest_in_peace");
    let bears = creature(&mut e, 0, BEARS);
    cast(&mut e, "murder", target_object(bears));
    assert!(find_resolution_choice(&resolve(&mut e)).is_none());
    assert_eq!(zone(&e, bears), Zone::Exile);

    let (mut e, _, regenerating) = crystal_and_void(567_103);
    let myr = creature(&mut e, 0, "darksteel_myr");
    e.state
        .objects
        .get_mut(&regenerating)
        .unwrap()
        .regeneration_shields = 1;
    for survivor in [myr, regenerating] {
        cast(&mut e, "murder", target_object(survivor));
        assert!(find_resolution_choice(&resolve(&mut e)).is_none());
        assert_eq!(zone(&e, survivor), Zone::Battlefield);
    }
}

/// CR 101.4: the active player settles every creature of theirs, then the other player, and then
/// all of them leave together.
#[test]
fn a_board_wipe_collects_both_players_choices_before_anything_leaves() {
    let mut e = game(567_110);
    on_board(&mut e, 0, CRYSTAL);
    on_board(&mut e, 1, CRYSTAL);
    on_board(&mut e, 0, "rest_in_peace");
    let creatures = [
        creature(&mut e, 1, BEARS),
        creature(&mut e, 0, BEARS),
        creature(&mut e, 1, BEARS),
        creature(&mut e, 0, BEARS),
    ];
    cast(&mut e, "wrath_of_god", vec![]);
    let mut batch = resolve(&mut e);
    let mut asked = Vec::new();
    for source in [
        "The Darkness Crystal",
        "Rest in Peace",
        "The Darkness Crystal",
        "The Darkness Crystal",
    ] {
        asked.push(prompt(&batch).0);
        assert!(permanents_moved_in(&batch).is_empty());
        assert!(creatures
            .iter()
            .all(|oid| zone(&e, *oid) == Zone::Battlefield));
        batch = choose(&mut e, &batch, source);
    }
    assert_eq!(asked, [0, 0, 1, 1]);
    assert!(find_resolution_choice(&batch).is_none());
    assert!(creatures.iter().all(|oid| zone(&e, *oid) == Zone::Exile));
    let left = permanents_moved_in(&batch);
    assert!(creatures.iter().all(|oid| left
        .iter()
        .filter(|moved| moved.object_id == *oid)
        .count()
        == 1));
    // One of player 0's creatures went to player 1's Crystal and both of player 1's to player 0's.
    assert_eq!(life(&e), [24, 22]);
}

/// The Crystal's life gain has its own order, chosen by the player who gains the life.
#[test]
fn the_crystals_life_gain_is_ordered_by_its_controller() {
    for (first, gained) in [("Leyline of Hope", 6), ("Rhox Faithmender", 5)] {
        let (mut e, _, bears) = crystal_and_void(567_120);
        on_board(&mut e, 1, HOPE);
        creature(&mut e, 1, DOUBLER);
        cast(&mut e, "murder", target_object(bears));
        let exile = resolve(&mut e);
        assert_eq!(prompt(&exile).0, 0);
        let order = choose(&mut e, &exile, "The Darkness Crystal");
        assert_eq!(
            prompt(&order),
            (1, vec!["Leyline of Hope".into(), "Rhox Faithmender".into()])
        );
        assert_eq!(zone(&e, bears), Zone::Battlefield);
        choose(&mut e, &order, first);
        assert_eq!(zone(&e, bears), Zone::Exile);
        assert_eq!(life(&e), [20, 20 + gained]);
    }
}

#[test]
fn the_milling_player_orders_an_addition_and_a_doubling() {
    for (first, milled) in [("The Water Crystal", 18), ("Bruvac the Grandiloquent", 14)] {
        let deck = vec!["forest".to_string(); 40];
        let mut e = engine_at_main1(567_200, Some([deck.clone(), deck]));
        on_board(&mut e, 0, "the_water_crystal");
        creature(&mut e, 0, "bruvac_the_grandiloquent");
        let library = e.state.players[1].library.len();
        cast(&mut e, "tome_scour", target_player(1));
        let asked = resolve(&mut e);
        assert_eq!(prompt(&asked).0, 1);
        assert_eq!(e.state.players[1].library.len(), library);
        choose(&mut e, &asked, first);
        assert_eq!(e.state.players[1].library.len(), library - milled);
        assert_eq!(e.state.players[1].graveyard.len(), milled);
    }
}

/// Bruvac's ruling: with nothing else, a mill is only doubled, and only for opponents.
#[test]
fn bruvac_alone_doubles_opponents_mills() {
    let mut e = game(567_201);
    creature(&mut e, 0, "bruvac_the_grandiloquent");
    for (player, milled) in [(1, 10), (0, 5)] {
        let library = e.state.players[player as usize].library.len();
        cast(&mut e, "tome_scour", target_player(player));
        assert!(find_resolution_choice(&resolve(&mut e)).is_none());
        assert_eq!(
            e.state.players[player as usize].library.len(),
            library - milled
        );
    }
}

#[test]
fn only_the_current_answer_of_the_choosing_player_is_accepted() {
    let (mut e, _, bears) = crystal_and_void(567_300);
    cast(&mut e, "murder", target_object(bears));
    let asked = resolve(&mut e);
    let choice = find_resolution_choice(&asked).unwrap();
    let good = answer(&choice, "The Darkness Crystal");
    let mut stale = choice.clone();
    stale.resolution_prompt_id += 1;
    let mut unoffered = choice.clone();
    for option in &mut unoffered.replacement_options {
        option.application_id += 100;
    }
    let before = e.diagnostic_snapshot().unwrap();
    for (player, command) in [
        (1, good.clone()),
        (0, answer(&stale, "The Darkness Crystal")),
        (0, answer(&unoffered, "The Darkness Crystal")),
        (0, pass()),
        (0, submit_resolution_choice(vec![])),
    ] {
        assert!(e.apply_command(player, &command).is_err());
        assert!(e.diagnostic_snapshot().unwrap() == before, "state changed");
    }
    // A reconnecting client is shown the same prompt.
    let again = find_resolution_choice(&e.initial_response_batch()).unwrap();
    assert_eq!(again, choice);
    e.apply_command(0, &good).unwrap();
    assert_eq!(life(&e), [20, 22]);
    assert!(e.apply_command(0, &good).is_err(), "answered once");
}

/// The logged commands alone reproduce the game.
#[test]
fn a_replay_of_the_commands_reaches_the_same_state() {
    let play = |log: Option<&[(i32, RuledCommand)]>| {
        let (mut e, _, bears) = crystal_and_void(567_310);
        on_board(&mut e, 1, HOPE);
        creature(&mut e, 1, DOUBLER);
        inject_card_into_hand(&mut e, 0, "murder");
        grant_pool(&mut e, 0);
        if let Some(log) = log {
            for (player, command) in log {
                e.apply_command(*player, command).unwrap();
            }
            return (e, Vec::new());
        }
        let slot = hand_index_for_card(&e, 0, "murder");
        let mut log = vec![
            (0, cast_spell(slot, target_object(bears))),
            (0, pass()),
            (1, pass()),
        ];
        let mut batch = RuledEventBatch::default();
        for (player, command) in &log {
            batch = e.apply_command(*player, command).unwrap();
        }
        for source in ["The Darkness Crystal", "Rhox Faithmender"] {
            let choice = find_resolution_choice(&batch).unwrap();
            let command = answer(&choice, source);
            batch = e
                .apply_command(choice.deciding_player_id, &command)
                .unwrap();
            log.push((choice.deciding_player_id, command));
        }
        assert_eq!(life(&e), [20, 25]);
        (e, log)
    };
    let (first, log) = play(None);
    let (second, _) = play(Some(&log));
    assert!(first.diagnostic_snapshot().unwrap() == second.diagnostic_snapshot().unwrap());
}

/// CR 104.3a: conceding is always allowed, by the player choosing or by another one. The rest of
/// the table finishes the spell without the player who left.
#[test]
fn a_player_can_leave_while_a_choice_is_open() {
    for leaver in [1, 2] {
        let mut e = game_of_three(567_320);
        let crystal = on_board(&mut e, 2, CRYSTAL);
        on_board(&mut e, 2, VOID);
        let theirs = creature(&mut e, 1, BEARS);
        let mine = creature(&mut e, 0, BEARS);
        let wrath = cast(&mut e, "wrath_of_god", vec![]);
        let asked = resolve(&mut e);
        assert_eq!(prompt(&asked).0, 0);
        let asked = choose(&mut e, &asked, "Leyline of the Void");
        assert_eq!(prompt(&asked).0, 1);
        let after = e.apply_command(leaver, &concede()).unwrap();
        if leaver == 1 {
            // Player 0 is asked again, now for the smaller event.
            assert_eq!(prompt(&after).0, 0);
            choose(&mut e, &after, "The Darkness Crystal");
            assert_eq!(zone(&e, mine), Zone::Exile);
            assert_eq!(life(&e)[2], 22);
            assert_eq!(zone(&e, wrath), Zone::Exile);
        } else {
            // The pass that resolved the spell left with player 2, and so did both exile effects.
            assert!(find_resolution_choice(&after).is_none());
            assert_eq!(zone(&e, wrath), Zone::Stack);
            assert!(find_resolution_choice(&resolve(&mut e)).is_none());
            assert_eq!(zone(&e, mine), Zone::Graveyard);
            assert!(!e.state.objects.contains_key(&crystal));
            assert_eq!(zone(&e, theirs), Zone::Graveyard);
            assert_eq!(zone(&e, wrath), Zone::Graveyard);
        }
        assert!(e.state.blocking_choice().is_none());
    }
}

/// The game goes on from before the action when the player who took it leaves.
#[test]
fn an_action_is_withdrawn_when_its_player_leaves() {
    let mut e = game_of_three(567_321);
    on_board(&mut e, 1, CRYSTAL);
    on_board(&mut e, 1, VOID);
    let bears = creature(&mut e, 0, BEARS);
    inject_card_into_hand(&mut e, 0, "village_rites");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "village_rites");
    let cost = permanent_cost_selection(0, bears);
    let asked = e
        .apply_scenario_command(0, &cast_spell_with_costs(slot, vec![], vec![cost]))
        .unwrap();
    assert_eq!(prompt(&asked).0, 0);
    let after = e.apply_command(0, &concede()).unwrap();
    assert!(find_resolution_choice(&after).is_none());
    assert!(e.state.stack.is_empty());
    assert!(e.state.blocking_choice().is_none());
    assert_eq!(life(&e)[1], 20);
    let next = e.state.priority_player_id();
    assert_ne!(next, 0);
    e.apply_scenario_command(next, &pass()).unwrap();
}

/// A player whose sacrifice everyone is waiting for leaves, which finishes the spell and so needs
/// an order itself. A second player leaving meanwhile doesn't bring the first one back.
#[test]
fn a_concession_that_needs_an_order_survives_another_concession() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        567_322,
        &[0, 1, 2, 3],
        20,
        Some(vec![deck_with("forest", &[]); 4]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut e);
    on_board(&mut e, 0, CRYSTAL);
    on_board(&mut e, 0, VOID);
    let sacrificed = creature(&mut e, 1, BEARS);
    let kept = creature(&mut e, 1, BEARS);
    creature(&mut e, 3, BEARS);
    creature(&mut e, 3, BEARS);
    let blood = cast(&mut e, "innocent_blood", vec![]);
    let first = find_resolution_choice(&resolve(&mut e)).unwrap();
    assert_eq!(first.deciding_player_id, 1);
    let second = e
        .apply_scenario_command(1, &submit_resolution_choice(vec![sacrificed]))
        .unwrap();
    assert_eq!(
        find_resolution_choice(&second).unwrap().deciding_player_id,
        3
    );
    let asked = e.apply_command(3, &concede()).unwrap();
    assert_eq!(prompt(&asked).0, 1);
    let again = e.apply_command(2, &concede()).unwrap();
    assert_eq!(prompt(&again).0, 1);
    choose(&mut e, &again, "The Darkness Crystal");
    let left: Vec<_> = e.state.players.iter().map(|p| p.has_lost).collect();
    assert_eq!(left, [false, false, true, true]);
    assert_eq!(zone(&e, sacrificed), Zone::Exile);
    assert_eq!(zone(&e, kept), Zone::Battlefield);
    assert_eq!(zone(&e, blood), Zone::Graveyard);
    assert_eq!(life(&e)[0], 22);
    assert!(e.state.blocking_choice().is_none());
}

/// Undoing an earlier mana ability of an attack payment keeps a later one, with the order chosen
/// for it.
#[test]
fn an_attack_payment_undo_keeps_the_order_chosen_for_another_mana_ability() {
    for (source, gained) in [("The Darkness Crystal", 2), ("Leyline of the Void", 0)] {
        let deck = deck_with("forest", &[]);
        let mut e = engine_at_attack(567_330, Some([deck.clone(), deck]));
        on_board(&mut e, 1, "propaganda");
        on_board(&mut e, 1, CRYSTAL);
        on_board(&mut e, 1, VOID);
        let attacker = creature(&mut e, 0, BEARS);
        let bears = creature(&mut e, 0, BEARS);
        let thermopod = on_board(&mut e, 0, "thermopod");
        let forest = on_board(&mut e, 0, "forest");
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .unwrap();
        e.apply_scenario_command(0, &activate_ability_for(&e, forest, 0, vec![]))
            .unwrap();
        let mut sacrifice = activate_ability_for(&e, thermopod, 1, vec![]);
        let Some(Cmd::ActivateAbility(activation)) = sacrifice.cmd.as_mut() else {
            unreachable!()
        };
        activation.cost_selections = vec![permanent_cost_selection(0, bears)];
        let asked = e.apply_scenario_command(0, &sacrifice).unwrap();
        let paid = choose(&mut e, &asked, source);
        assert_eq!(life(&e), [20, 20 + gained]);
        let pending = paid.legal_by_player[&0]
            .pending_attack_declaration
            .as_ref()
            .unwrap();
        let undo = pending
            .mana_ability_undo_options
            .iter()
            .find(|option| option.source_object_id == forest)
            .unwrap();
        assert!(undo.reversible, "{}", undo.unavailable_reason);
        let undone = e
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::UndoManaAbility(rv1::UndoManaAbility {
                        attack_transaction_id: pending.transaction_id,
                        activation_command_index: undo.activation_command_index,
                    })),
                },
            )
            .unwrap();
        assert!(find_resolution_choice(&undone).is_none(), "{source}");
        assert!(!e.state.objects[&forest].tapped);
        assert_eq!(zone(&e, bears), Zone::Exile);
        assert_eq!(life(&e), [20, 20 + gained], "{source}");
    }
}
