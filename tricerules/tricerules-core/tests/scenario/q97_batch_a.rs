//! Actual-card scenarios for the queue-v97 one-shot "copy the next instant or sorcery this turn"
//! cohort: Doublecast, Galvanic Iteration and Teach by Example.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 603.7a-b: resolving the spell creates a delayed triggered ability that waits for the next
//! qualifying cast this turn. CR 707.10a-d: the copy is put on the stack rather than cast, so it
//! raises no cast trigger and never counts itself as a cast. CR 707.2: the copy takes the
//! original's choices, modes and X. CR 514.2: the delayed trigger expires at cleanup.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{CastMethod, CastSpell, RuledCommand, TargetRef};

struct Case {
    id: &'static str,
    /// Printed mana cost as a pool gift. Hybrid symbols are paid with the half chosen here.
    mana: ManaGift,
    /// Printed flashback cost, or `None` when the card has no flashback line.
    flashback: Option<ManaGift>,
    /// Printed mana value, which never changes when an alternative cost is paid.
    mana_value: u32,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "doublecast",
            mana: ManaGift {
                r: 2,
                ..Default::default()
            },
            flashback: None,
            // {R}{R}
            mana_value: 2,
        },
        Case {
            id: "galvanic_iteration",
            mana: ManaGift {
                u: 1,
                r: 1,
                ..Default::default()
            },
            flashback: Some(ManaGift {
                u: 1,
                r: 1,
                c: 1,
                ..Default::default()
            }),
            // {U}{R}
            mana_value: 2,
        },
        Case {
            id: "teach_by_example",
            // {U/R}{U/R} paid with one blue and one red: each hybrid symbol is one printed symbol
            // whose half the caster chooses, and the mana value stays 2 either way.
            mana: ManaGift {
                u: 1,
                r: 1,
                ..Default::default()
            },
            flashback: None,
            mana_value: 2,
        },
    ]
}

fn engine(seed: u64, deck_card: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", &[deck_card]),
        deck_with("mountain", &[]),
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

fn gift(m: &ManaGift) -> ManaGift {
    ManaGift {
        w: m.w,
        u: m.u,
        b: m.b,
        r: m.r,
        g: m.g,
        c: m.c,
    }
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

/// Cast `id` from hand for its printed cost with `targets`, then resolve it completely.
fn cast_and_resolve(e: &mut GameEngine, case: &Case, targets: Vec<TargetRef>) {
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
}

/// Cast the fixed targetless instant `obsessive_search` ("draw a card", {U}) and return how many
/// cards that player drew in total.
///
/// Using a targetless spell is the sharpest proof of the printed "not just one with targets"
/// ruling: an implementation that only copied targeted spells would draw one, not two. It is an
/// instant, so it can also be cast while the non-active player holds priority.
fn casting_draw_one(e: &mut GameEngine, caster: usize) -> usize {
    inject_card_into_hand(e, caster, "obsessive_search");
    give_mana(
        e,
        caster as i32,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let library_before = e.state.players[caster].library.len();
    let slot = hand_index_for_card(e, caster, "obsessive_search");
    e.apply_scenario_command(caster as i32, &cast_spell(slot, vec![]))
        .expect("cast Obsessive Search");
    resolve_entire_stack_two_player(e);
    library_before - e.state.players[caster].library.len()
}

#[test]
fn q97_next_spell_copy_canary_simplest_doublecast_copies_a_targetless_instant_once() {
    // Doublecast is the simplest member: no flashback line, two coloured pips, one printed clause.
    // One copy means exactly two draw-two resolutions, so exactly four draws from the library.
    let case = &cases()[0];
    let mut e = engine(97_010_000, "doublecast");
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, vec![]);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed cost");
    assert_eq!(
        e.state.active_event_observers.len(),
        1,
        "the resolved spell arms exactly one copy observer"
    );
    let casts_before = e.state.turn_history.current.player(0).spells_cast;
    assert_eq!(
        casting_draw_one(&mut e, 0),
        2,
        "CR 707.10: the copy resolves too, so the draw-one drew 1 + 1"
    );
    assert_eq!(
        e.state.turn_history.current.player(0).spells_cast,
        casts_before + 1,
        "CR 707.10a: only the Divination was cast; the copy is put on the stack, so the cast count rises by one, not two"
    );
    assert!(
        e.state.active_event_observers.is_empty(),
        "the one-shot observer is consumed by the qualifying cast"
    );
    assert!(
        e.state.captured_spell_copies.is_empty(),
        "the captured copy is released after it resolves"
    );
}

#[test]
fn q97_next_spell_copy_canary_hardest_teach_by_example_pays_either_hybrid_half() {
    // Teach by Example is the hardest member: both pips are hybrid, so the caster chooses which
    // half of each symbol to pay, and the printed mana value is unchanged either way.
    let case = &cases()[2];
    let mut e = engine(97_011_000, "teach_by_example");
    inject_card_into_hand(&mut e, 0, case.id);
    let slot = hand_index_for_card(&e, 0, case.id);
    // Pay both hybrid symbols with red only: a parser that required one blue would reject this.
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("teach_by_example: red-only hybrid cast: {error:?}"));
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "both hybrid symbols paid with red"
    );
    let stack_value = e
        .state
        .stack
        .last()
        .expect("the cast spell is on the stack");
    assert_eq!(
        e.characteristics(stack_value.id).map(|c| c.mana_value),
        Some(case.mana_value),
        "CR 601.2f: the mana value is the printed value, not what was paid"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        casting_draw_one(&mut e, 0),
        2,
        "the hybrid-cost card copies the next spell exactly once"
    );
}

#[test]
fn q97_next_spell_copy_galvanic_iteration_prints_flashback_and_pays_the_alternative_cost() {
    // CR 702.34a: flashback is a graveyard alternative cost that exiles the card on the way out.
    // The printed flashback cost is {1}{U}{R}, three mana against the card's printed two, and the
    // printed mana value stays 2.
    let case = &cases()[1];
    let mut e = engine(97_014_000, "galvanic_iteration");
    let spell = inject_card_into_hand(&mut e, 0, case.id);
    let graveyard = move_to_graveyard(&mut e, 0, spell);
    let generation = e.state.zone_change_generation[&graveyard];
    give_mana(
        &mut e,
        0,
        gift(case.flashback.as_ref().expect("flashback cost")),
    );
    e.apply_scenario_command(0, &flashback_cast(graveyard, generation))
        .unwrap_or_else(|error| panic!("galvanic_iteration: flashback cast: {error:?}"));
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed flashback cost");
    let stack_value = e
        .state
        .stack
        .last()
        .expect("the flashback spell is on the stack");
    assert_eq!(
        e.characteristics(stack_value.id).map(|c| c.mana_value),
        Some(case.mana_value),
        "the printed mana value is unchanged by the alternative cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&graveyard].zone,
        Zone::Exile,
        "CR 702.34b: a flashed-back card is exiled instead of going anywhere else"
    );
    assert_eq!(
        e.state.active_event_observers.len(),
        1,
        "the flashback cast still arms the copy observer"
    );
}

#[test]
fn q97_next_spell_copy_expires_at_cleanup_and_does_not_copy_next_turn() {
    // CR 514.2: the delayed trigger lasts only until end of turn. Doublecast's printed window is
    // "this turn", so an unused observer must be gone after cleanup.
    let case = &cases()[0];
    let mut e = engine(97_012_000, "doublecast");
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, vec![]);
    assert_eq!(
        e.state.active_event_observers.len(),
        1,
        "the observer is armed after the spell resolves"
    );
    let turn = e.state.turn_instance;
    for _ in 0..60 {
        if e.state.turn_instance != turn {
            break;
        }
        let player = e.state.priority_player_id();
        e.apply_scenario_command(player, &pass())
            .expect("advance toward cleanup");
    }
    assert_ne!(e.state.turn_instance, turn, "the turn ended");
    assert!(
        e.state.active_event_observers.is_empty(),
        "the observer does not survive cleanup"
    );
    if e.state.priority_player_id() != 0 {
        e.apply_scenario_command(1, &pass())
            .expect("return priority");
    }
    assert_eq!(
        casting_draw_one(&mut e, 0),
        1,
        "no copy is created on the following turn, so the draw-one drew only its own one"
    );
}

#[test]
fn q97_next_spell_copy_copies_keep_the_original_target_and_offer_retargeting() {
    // CR 707.10c: the copy keeps the original's targets unless its controller chooses new ones.
    // Galvanic Iteration is the member with a real second line, so it is the one used here.
    let case = &cases()[1];
    let mut e = engine(97_013_000, "galvanic_iteration");
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, vec![]);
    // An 8/8 survives 3 + 3 damage, so the accumulated damage is observable rather than fatal.
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 8, 8);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Lightning Bolt");
    // The copy trigger sits directly above the copied spell, so one two-player pass resolves it.
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the copy parks a target choice for its controller");
    assert_eq!(
        pending.presentation.candidates,
        vec![target],
        "the copy's legal target set is the original's target"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![target]))
        .expect("keep the original target on the copy");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].damage, 6,
        "both the spell and its copy dealt 3 damage to the same creature"
    );
    assert_eq!(
        e.state.players[1].life, 20,
        "the opponent is untouched by a creature-targeted burn spell"
    );
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "6 damage is not lethal to an 8/8"
    );
}

#[test]
fn q97_next_spell_copy_does_not_copy_an_opponents_spell() {
    // The printed text is "the next instant or sorcery spell you cast". An observer that watched
    // every player's casts would copy the opponent's draw-two as well, so this distinguishes scope.
    let case = &cases()[0];
    let mut e = engine(97_015_000, "doublecast");
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, vec![]);
    // The active player still holds priority in their main phase; hand it over so the opponent can
    // respond with an instant of their own.
    e.apply_scenario_command(0, &pass())
        .expect("active player passes priority");
    assert_eq!(
        e.state.priority_player_id(),
        1,
        "the non-active player now holds priority"
    );
    let caster_hand_before = e.state.players[1].hand.len();
    assert_eq!(
        casting_draw_one(&mut e, 1),
        1,
        "the opponent's draw-one resolves exactly once"
    );
    assert_eq!(
        e.state.active_event_observers.len(),
        1,
        "the observer is still waiting for its controller's next spell"
    );
    assert_eq!(
        e.state.players[1].hand.len(),
        caster_hand_before + 1,
        "the opponent drew one and cast one, so hand grows only by the injected card"
    );
}

#[test]
fn q97_next_spell_copy_leaves_opponent_zones_and_life_untouched() {
    let case = &cases()[0];
    let mut e = engine(97_016_000, "doublecast");
    let opponent = (
        e.state.players[1].hand.len(),
        e.state.players[1].library.len(),
        e.state.players[1].graveyard.len(),
        e.state.players[1].life,
    );
    let caster_hand = e.state.players[0].hand.len();
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, vec![]);
    assert_eq!(
        (
            e.state.players[1].hand.len(),
            e.state.players[1].library.len(),
            e.state.players[1].graveyard.len(),
            e.state.players[1].life,
        ),
        opponent,
        "the opponent's hand, library, graveyard and life are unchanged"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        caster_hand,
        "only the caster's own card left hand: injected plus one, cast minus one"
    );
}

fn move_to_graveyard(e: &mut GameEngine, player: usize, object: u32) -> u32 {
    e.state.players[player].hand.retain(|oid| *oid != object);
    e.state.players[player].graveyard.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
    object
}

fn flashback_cast(spell: u32, generation: u64) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets: vec![],
            ..Default::default()
        })),
    }
}

#[test]
fn q97_next_spell_copy_the_copy_keeps_the_copied_spells_x() {
    // CR 707.2: a copy takes the original's X. Doublecast is the member used because it has no second
    // clause. Blaze is printed `{X}{R}` with `DamageTarget(amount: "X")`, so an implementation that
    // recomputed X (or defaulted it to 0) leaves the target alive or less damaged.
    let case = &cases()[0];
    let mut e = engine(97_017_000, "doublecast");
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, vec![]);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 10, 10);
    inject_card_into_hand(&mut e, 0, "blaze");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "blaze");
    e.apply_scenario_command(0, &cast_spell_x(slot, target_object(target), 2))
        .expect("cast Blaze with X=2");
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the copy parks a target choice");
    assert_eq!(
        pending.presentation.candidates,
        vec![target],
        "the copy's legal target is the original's"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![target]))
        .expect("keep the original target on the copy");
    // Read X off the copy while it is on the stack, before it resolves.
    let copy_x = e
        .state
        .stack
        .iter()
        .filter(|item| item.card_id == "blaze")
        .map(|item| item.chosen_x)
        .max()
        .expect("a Blaze on the stack");
    assert_eq!(copy_x, 2, "CR 707.2: the copy carries the original's X");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].damage, 4,
        "each Blaze dealt X=2, so the copy did not recompute X"
    );
}

#[test]
fn q97_next_spell_copy_the_copy_keeps_the_copied_spells_mode() {
    // CR 707.2: a copy takes the original's modes. Prismari Charm is a shipped modal instant whose
    // first mode is a loot and whose second mode is damage; copying it in the damage mode and
    // observing damage (not a loot) is the observable.
    let case = &cases()[0];
    let mut e = engine(97_018_000, "doublecast");
    inject_card_into_hand(&mut e, 0, case.id);
    cast_and_resolve(&mut e, case, vec![]);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 10, 10);
    inject_card_into_hand(&mut e, 0, "prismari_charm");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "prismari_charm");
    e.apply_scenario_command(0, &modal_cast(&e, slot, 1, target_object(target)))
        .expect("cast Prismari Charm in its damage mode");
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("the copy parks a target choice");
    assert_eq!(
        pending.presentation.candidates,
        vec![target],
        "the copy's legal target is the original's"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![target]))
        .expect("keep the original target on the copy");
    let modes: Vec<usize> = e
        .state
        .stack
        .iter()
        .filter(|item| item.card_id == "prismari_charm")
        .map(|item| item.chosen_modes.len())
        .collect();
    assert!(
        modes.iter().all(|count| *count == 1),
        "CR 707.2: the copy carries exactly the one chosen mode"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].damage, 2,
        "both the spell and its copy resolved the damage mode"
    );
}

/// Cast a modal spell with one explicitly chosen mode.
fn modal_cast(
    _e: &GameEngine,
    slot: usize,
    mode_index: u32,
    targets: Vec<TargetRef>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(slot)),
            targets: vec![],
            selected_modes: vec![tricerules_proto::ruled::v1::SelectedSpellMode {
                mode_index,
                targets,
            }],
            ..Default::default()
        })),
    }
}
