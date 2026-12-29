//! Issue #395: "Add X mana of any one color, where X is [a count]" (The Core, The Eternity Elevator)
//! and the counted lands seen by other cards. `card_rows/issue_395_counted_mana.ron` has the other
//! abilities.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::EngineError;
use tricerules_proto::ruled::v1::AbilityInfo;

const CORE: &str = "matzalantli,_the_great_door_the_core";
const ELEVATOR: &str = "the_eternity_elevator";
const EVENDO: &str = "evendo,_waking_haven";

fn main_phase() -> GameEngine {
    engine_at_main1(395, Some([forest_only_deck(), forest_only_deck()]))
}

fn the_core(e: &mut GameEngine, player: usize) -> u32 {
    let core = inject_permanent_on_battlefield(e, player, CORE);
    e.state.objects.get_mut(&core).unwrap().face_up_index = 1;
    e.initial_response_batch();
    core
}

/// Puts charge counters on a permanent and taps it for its first ability, after which the engine
/// has the abilities of its new striation.
fn charge(e: &mut GameEngine, permanent: u32, counters: u32) {
    let object = e.state.objects.get_mut(&permanent).unwrap();
    object.tapped = false;
    object.set_counter(CounterKind::Charge, counters);
    apply_ability(e, 0, permanent, 0, vec![]).unwrap();
    e.state.players[0].mana_pool.clear();
}

/// Enters with its static abilities working.
fn enter(e: &mut GameEngine, card: &str) -> u32 {
    inject_card_into_hand(e, 0, card);
    move_ready_to_battlefield(e, 0, card)
}

/// The abilities the client is offered on this permanent.
fn abilities(e: &mut GameEngine, source: u32) -> Vec<AbilityInfo> {
    e.initial_response_batch()
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => view
                .per_player
                .iter()
                .flat_map(|player| &player.battlefield_objects)
                .find(|object| object.object_id == source)
                .map(|object| object.activated_abilities.clone()),
            _ => None,
        })
        .expect("the permanent is in the view")
}

/// Untaps the source and activates its last ability for this color, counted in WUBRG order.
fn tap_for(e: &mut GameEngine, source: u32, color: u32) -> Result<[u32; 6], EngineError> {
    e.state.players[0].mana_pool.clear();
    e.state.objects.get_mut(&source).unwrap().tapped = false;
    let slot = abilities(e, source).last().unwrap().ability_index;
    let mut command = activate_ability_for(e, source, slot, vec![]);
    let Some(Cmd::ActivateAbility(activation)) = command.cmd.as_mut() else {
        unreachable!()
    };
    activation.mana_option_index = color;
    e.apply_scenario_command(0, &command)?;
    assert!(e.state.stack.is_empty(), "a mana ability (CR 605.3b)");
    assert!(e.state.objects[&source].tapped);
    Ok(e.state.players[0].mana_pool.total().as_array())
}

#[test]
fn the_core_makes_one_chosen_color_for_each_permanent_card_in_your_graveyard() {
    let mut e = main_phase();
    let core = the_core(&mut e, 0);

    // Nothing to count: it still taps, and the client can still name a color (CR 605.2).
    inject_graveyard_card(&mut e, 0, "shock");
    inject_graveyard_card(&mut e, 0, "tarfire");
    inject_graveyard_card(&mut e, 1, "hill_giant");
    let offered = abilities(&mut e, core).last().unwrap().clone();
    assert!(offered.is_mana_ability && offered.has_only_tap_cost);
    assert_eq!(offered.mana_produced, "");
    assert_eq!(offered.mana_option_labels, ["W", "U", "B", "R", "G"]);
    assert_eq!(tap_for(&mut e, core, 2).unwrap(), [0; 6]);

    // Every kind of permanent card counts once, whatever its types.
    for card in ["ornithopter", "bound_in_silence", "island"] {
        inject_graveyard_card(&mut e, 0, card);
    }
    let offered = abilities(&mut e, core).last().unwrap().clone();
    assert_eq!(offered.mana_produced, "WWW/UUU/BBB/RRR/GGG");
    for color in 0..5 {
        let mut expected = [0; 6];
        expected[color as usize] = 3;
        assert_eq!(tap_for(&mut e, core, color).unwrap(), expected);
    }
    assert!(
        tap_for(&mut e, core, 5).is_err(),
        "colorless is not a color"
    );
}

#[test]
fn the_eternity_elevator_counts_its_charge_counters_from_twenty() {
    let mut e = main_phase();
    let elevator = enter(&mut e, ELEVATOR);
    charge(&mut e, elevator, 19);
    assert_eq!(abilities(&mut e, elevator).len(), 2, "no 20+ ability yet");
    for counters in [20, 21] {
        charge(&mut e, elevator, counters);
        assert_eq!(abilities(&mut e, elevator).len(), 3);
        assert_eq!(
            tap_for(&mut e, elevator, 3).unwrap(),
            [0, 0, 0, counters, 0, 0]
        );
    }
}

/// CR 106.7: what a land could produce ignores the cost of its ability but not its current count.
#[test]
fn exotic_orchard_sees_the_colors_a_counted_land_would_make_now() {
    let mut e = main_phase();
    let orchard = inject_permanent_on_battlefield(&mut e, 0, "exotic_orchard");
    the_core(&mut e, 1);
    assert_eq!(abilities(&mut e, orchard)[0].mana_produced, "");
    inject_graveyard_card(&mut e, 0, "hill_giant");
    assert_eq!(abilities(&mut e, orchard)[0].mana_produced, "");
    inject_graveyard_card(&mut e, 1, "hill_giant");
    assert_eq!(abilities(&mut e, orchard)[0].mana_produced, "W/U/B/R/G");
}

/// The highlighting search pays Evendo's {G} from the pool, then casts with what it makes.
#[test]
fn evendo_makes_a_spell_affordable_only_with_green_mana_to_filter() {
    let mut e = main_phase();
    for id in e.state.players[0].battlefield.clone() {
        e.state.objects.get_mut(&id).unwrap().tapped = true;
    }
    let evendo = enter(&mut e, EVENDO);
    charge(&mut e, evendo, 12);
    e.state.objects.get_mut(&evendo).unwrap().tapped = false;
    for _ in 0..4 {
        inject_creature_on_battlefield(&mut e, 0, "hill_giant");
    }
    inject_card_into_hand(&mut e, 0, "font_of_mythos");
    let castable = |e: &mut GameEngine| {
        let slot = hand_index_for_card(e, 0, "font_of_mythos") as u32;
        e.initial_response_batch().legal_by_player[&0]
            .affordable_hand_indices
            .contains(&slot)
    };
    assert!(!castable(&mut e));
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    assert!(castable(&mut e));
}
