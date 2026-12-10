//! Issue #402: Avatar Destiny's dies trigger through the authoritative command path.
//!
//! CR 603.10a makes "when enchanted creature dies" look back in time, and CR 608.2h makes "mill
//! cards equal to its power" read that creature's last-known power, including the Aura's own
//! graveyard-count bonus and counters it had. CR 400.7 returns only this exact Aura card, and only
//! from the graveyard it reached after the creature died. "Up to one creature card milled this
//! way" offers only creature cards from that exact mill cohort, and the chosen card enters under
//! the ability controller's control (CR 110.2a).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;

struct Setup {
    engine: GameEngine,
    aura: u32,
    creature: u32,
    graveyard_creature: u32,
    /// Library top, in order: creature, instant, creature, land, then the card left on top.
    library: Vec<u32>,
}

/// Player 0 controls Avatar Destiny on their own Grizzly Bears with one +1/+1 counter, and has
/// one creature card (Savannah Lions) in their graveyard: the Bears is 2 + 1 + 1 = 4 power.
fn setup(seed: u64) -> Setup {
    let decks = Some(vec![
        deck_with("forest", &["avatar_destiny", "grizzly_bears"]),
        deck_with("forest", &[]),
    ]);
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    let graveyard_creature = inject_graveyard_card(&mut engine, 0, "savannah_lions");
    let library = crate::helpers::authoring_fixture::library_top(
        &mut engine,
        0,
        &[
            "trained_armodon",
            "lightning_bolt",
            "giant_spider",
            "forest",
            "island",
        ],
    );
    let creature = relocate_to_battlefield(&mut engine, 0, "grizzly_bears", false);
    engine
        .state
        .objects
        .get_mut(&creature)
        .expect("creature")
        .counters
        .insert(CounterKind::PlusOnePlusOne, 1);
    inject_card_into_hand(&mut engine, 0, "avatar_destiny");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 2,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&engine, 0, "avatar_destiny");
    engine
        .apply_scenario_command(0, &cast_spell(slot, target_object(creature)))
        .expect("cast Avatar Destiny on the Bears");
    resolve_entire_stack_two_player(&mut engine);
    let aura = battlefield_object_for_card(&engine, 0, "avatar_destiny");
    assert_eq!(
        engine.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(creature))
    );
    Setup {
        engine,
        aura,
        creature,
        graveyard_creature,
        library,
    }
}

/// Give the enchanted creature lethal damage and let state-based actions put the creature, then
/// the unattached Aura, into the graveyard; the dies trigger is then on the stack.
fn kill_enchanted_creature(setup: &mut Setup) {
    let engine = &mut setup.engine;
    engine
        .state
        .objects
        .get_mut(&setup.creature)
        .expect("creature")
        .damage = 20;
    let priority = engine.state.priority_player_id();
    engine
        .apply_scenario_command(priority, &pass())
        .expect("lethal damage and the unattached Aura are state-based actions");
    assert_eq!(engine.state.objects[&setup.creature].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&setup.aura].zone, Zone::Graveyard);
    assert_eq!(engine.state.stack.len(), 1, "one dies trigger");
}

fn resolve_trigger(engine: &mut GameEngine) -> RuledEventBatch {
    let first = engine.state.priority_player_id();
    let second = if first == engine.state.players[0].id {
        engine.state.players[1].id
    } else {
        engine.state.players[0].id
    };
    engine
        .apply_scenario_command(first, &pass())
        .expect("first pass");
    engine
        .apply_scenario_command(second, &pass())
        .expect("second pass resolves the trigger")
}

#[test]
fn issue_402_avatar_destiny_mills_last_known_power_and_returns_both_cards() {
    let mut setup = setup(402_001);
    assert_eq!(
        setup.engine.characteristics(setup.creature).map(|c| (
            c.signed_power(),
            c.types.iter().any(|kind| kind == "Avatar")
        )),
        Some((Some(4), true)),
        "2 base + 1 counter + 1 creature card in the graveyard, and an Avatar"
    );
    kill_enchanted_creature(&mut setup);
    let Setup {
        mut engine,
        aura,
        creature,
        graveyard_creature,
        library,
    } = setup;
    let library_before = engine.state.players[0].library.len();

    let batch = resolve_trigger(&mut engine);
    assert_eq!(
        engine.state.players[0].library.len(),
        library_before - 4,
        "mills the creature's last-known power (4), not its graveyard power (2)"
    );
    assert_eq!(
        engine.state.players[0].library.front().copied(),
        Some(library[4]),
        "exactly the top four cards are milled"
    );
    assert_eq!(
        engine.state.objects[&aura].zone,
        Zone::Hand,
        "this card returns to its owner's hand"
    );
    assert!(engine.state.players[0].hand.contains(&aura));

    let choice = find_resolution_choice(&batch).expect("milled creature choice");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!((choice.min, choice.max), (0, 1), "up to one creature card");
    let mut offered = choice.candidate_object_ids.clone();
    offered.sort_unstable();
    let mut expected = vec![library[0], library[2]];
    expected.sort_unstable();
    assert_eq!(
        offered, expected,
        "only creature cards milled this way: not the instant or land, the earlier graveyard \
         creature, or the creature that died"
    );
    assert!(!offered.contains(&graveyard_creature));
    assert!(!offered.contains(&creature));

    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![library[0]]))
        .expect("return the milled Armodon");
    resolve_entire_stack_two_player(&mut engine);
    let armodon = &engine.state.objects[&library[0]];
    assert_eq!(armodon.zone, Zone::Battlefield);
    assert_eq!(armodon.controller, 0, "enters under your control");
    assert!(engine.state.players[0].battlefield.contains(&library[0]));
    for milled in [library[1], library[2], library[3]] {
        assert!(engine.state.players[0].graveyard.contains(&milled));
    }
    assert!(engine.state.pending_resolution.is_none());
}

#[test]
fn issue_402_avatar_destiny_may_return_no_creature() {
    let mut setup = setup(402_002);
    kill_enchanted_creature(&mut setup);
    let Setup {
        mut engine,
        aura,
        library,
        ..
    } = setup;
    let batch = resolve_trigger(&mut engine);
    assert!(find_resolution_choice(&batch).is_some());
    engine
        .apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
        .expect("decline the optional creature");
    assert_eq!(engine.state.objects[&aura].zone, Zone::Hand);
    for milled in &library[..4] {
        assert_eq!(engine.state.objects[milled].zone, Zone::Graveyard);
    }
    assert!(engine.state.stack.is_empty());
    assert!(engine.state.pending_resolution.is_none());
}

#[test]
fn issue_402_avatar_destiny_stays_put_after_leaving_the_graveyard() {
    let mut setup = setup(402_003);
    kill_enchanted_creature(&mut setup);
    let Setup {
        mut engine,
        aura,
        library,
        ..
    } = setup;
    // The Aura leaves the graveyard and comes back before the trigger resolves: it is a new
    // object (CR 400.7), so "this card" no longer refers to it.
    for (from, to) in [
        (Zone::Graveyard, Zone::Exile),
        (Zone::Exile, Zone::Graveyard),
    ] {
        let player = &mut engine.state.players[0];
        match from {
            Zone::Graveyard => player.graveyard.retain(|oid| *oid != aura),
            _ => player.exile.retain(|oid| *oid != aura),
        }
        match to {
            Zone::Graveyard => player.graveyard.push(aura),
            _ => player.exile.push(aura),
        }
        engine.state.objects.get_mut(&aura).unwrap().zone = to;
        *engine.state.zone_change_generation.entry(aura).or_default() += 1;
    }

    let batch = resolve_trigger(&mut engine);
    assert_eq!(
        engine.state.objects[&aura].zone,
        Zone::Graveyard,
        "a new graveyard object is not the card the trigger refers to"
    );
    assert_eq!(engine.state.objects[&library[0]].zone, Zone::Graveyard);
    assert!(
        find_resolution_choice(&batch).is_some(),
        "the mill and creature choice still happen"
    );
}
