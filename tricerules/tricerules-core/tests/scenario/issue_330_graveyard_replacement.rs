//! #330 (Leyline of the Void) and its cohort: "If [an object] would be put into a graveyard,
//! exile it instead" through the typed `ExileInsteadOfGraveyard` static (CR 614.1a, 614.6).
//!
//! Oracle and rulings checked against Scryfall on 2026-12-21. Rulings relied on:
//! - Rest in Peace (2018-03-16) and Leyline of the Void (2024-09-20): dies triggers don't fire;
//!   a discarded card is still discarded and is found in exile; tokens are not cards, so under
//!   Leyline of the Void they still die. Rest in Peace destroyed by a spell is exiled itself.
//! - Dryad Militant (2012-10-01): a spell that destroys it directly still goes to the graveyard,
//!   because the replacement's source has already left.
//! - Misery's Shadow, Stone of Erech: opponents' creatures are exiled and don't die.
//! - Possessed Skaab (2015-06-22): whatever kills it, it is exiled instead.
//!
//! Expected zones come from the printed Oracle text, not from the engine's events.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;

const LEYLINE: &str = "leyline_of_the_void";
const REST: &str = "rest_in_peace";
const MILITANT: &str = "dryad_militant";
const SHADOW: &str = "miserys_shadow";
const STONE: &str = "stone_of_erech";
const SKAAB: &str = "possessed_skaab";
const SHRIEKER: &str = "gloomshrieker";
const ESCORT: &str = "wildwood_escort";

fn engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("plains", &[]), deck_with("island", &[])]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn lots_of_mana(e: &mut GameEngine) {
    give_mana(
        e,
        0,
        ManaGift {
            w: 10,
            u: 10,
            b: 10,
            r: 10,
            g: 10,
            c: 10,
        },
    );
}

/// A permanent with its printed characteristics, ready to act, without an entry trigger.
fn permanent(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    put_creature_on_battlefield(e, player, card)
}

fn resolve_top(e: &mut GameEngine) {
    pass_both_players(e);
}

/// Player 0 casts `card` from hand with `targets` and lets it resolve. Returns the spell card.
fn cast_and_resolve(e: &mut GameEngine, card: &str, targets: Vec<TargetRef>) -> u32 {
    let card_object = inject_card_into_hand(e, 0, card);
    lots_of_mana(e);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_top(e);
    card_object
}

/// Player 0's Mind Rot makes player 1 discard `cards` (their choice, CR 701.9b).
fn mind_rot(e: &mut GameEngine, cards: Vec<u32>) {
    cast_and_resolve(e, "mind_rot", target_player(1));
    e.apply_scenario_command(1, &submit_resolution_choice(cards))
        .expect("player 1 chooses the discards");
}

fn zone(e: &GameEngine, object: u32) -> Zone {
    e.state.objects[&object].zone
}

fn graveyard(e: &GameEngine, player: usize) -> &[u32] {
    &e.state.players[player].graveyard
}

#[test]
fn leyline_of_the_void_exiles_opponents_cards_from_every_zone_but_not_yours() {
    let mut e = engine(330_101);
    permanent(&mut e, 0, LEYLINE);
    // Battlefield: an opponent's creature is exiled instead of dying.
    let theirs = permanent(&mut e, 1, "grizzly_bears");
    let bolt = cast_and_resolve(&mut e, "lightning_bolt", target_object(theirs));
    assert_eq!(zone(&e, theirs), Zone::Exile);
    // The Leyline's controller is not its opponent: their own Bolt reaches their graveyard.
    assert_eq!(zone(&e, bolt), Zone::Graveyard);

    // Library: mill an opponent, then mill yourself.
    let their_top: Vec<u32> = e.state.players[1].library.iter().take(2).copied().collect();
    cast_and_resolve(&mut e, "tome_scour", target_player(1));
    for card in &their_top {
        assert_eq!(zone(&e, *card), Zone::Exile, "milled opponent card");
    }
    assert!(graveyard(&e, 1).is_empty());
    let my_top = e.state.players[0].library[0];
    cast_and_resolve(&mut e, "tome_scour", target_player(0));
    assert_eq!(zone(&e, my_top), Zone::Graveyard, "your own milled card");

    // Hand: an opponent's discards are exiled, and still count as discarded.
    let discarded: Vec<u32> = e.state.players[1].hand.iter().take(2).copied().collect();
    assert_eq!(discarded.len(), 2);
    mind_rot(&mut e, discarded.clone());
    for card in discarded {
        assert!(!e.state.players[1].hand.contains(&card), "discarded");
        assert_eq!(zone(&e, card), Zone::Exile, "discarded opponent card");
    }
    assert!(graveyard(&e, 1).is_empty());
}

#[test]
fn leyline_of_the_void_lets_opponents_tokens_die() {
    let mut e = engine(330_102);
    permanent(&mut e, 0, LEYLINE);
    cast_and_resolve(&mut e, "raise_the_alarm", vec![]);
    let token = battlefield_token_oids(&e, 0, "soldier_w_1_1")[0];
    // Fixture: make the token the opponent's, as if they had created it.
    e.state.players[0]
        .battlefield
        .retain(|object| *object != token);
    e.state.players[1].battlefield.push(token);
    e.state.objects.get_mut(&token).unwrap().controller = e.state.players[1].id;
    e.state.objects.get_mut(&token).unwrap().owner = e.state.players[1].id;
    cast_and_resolve(&mut e, "lightning_bolt", target_object(token));
    // It died: it went to the graveyard and ceased to exist there (CR 111.7), never to exile.
    assert!(
        e.state
            .objects
            .get(&token)
            .is_none_or(|object| object.zone != Zone::Exile),
        "tokens are not cards, so Leyline of the Void does not exile them"
    );
}

#[test]
fn rest_in_peace_exiles_all_graveyards_on_entry_then_every_card_and_token() {
    let mut e = engine(330_103);
    let mine = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let theirs = inject_graveyard_card(&mut e, 1, "lightning_bolt");
    let rest = cast_and_resolve(&mut e, REST, vec![]);
    assert_eq!(zone(&e, rest), Zone::Battlefield);
    // The entry trigger is on the stack; resolve it.
    assert_eq!(e.state.stack.len(), 1, "entry trigger");
    resolve_top(&mut e);
    assert_eq!(zone(&e, mine), Zone::Exile);
    assert_eq!(zone(&e, theirs), Zone::Exile);

    // Your own creature, your own spell, and a token are all exiled.
    let bears = permanent(&mut e, 0, "grizzly_bears");
    let bolt = cast_and_resolve(&mut e, "lightning_bolt", target_object(bears));
    assert_eq!(zone(&e, bears), Zone::Exile);
    assert_eq!(zone(&e, bolt), Zone::Exile);
    cast_and_resolve(&mut e, "raise_the_alarm", vec![]);
    let token = battlefield_token_oids(&e, 0, "soldier_w_1_1")[0];
    cast_and_resolve(&mut e, "lightning_bolt", target_object(token));
    assert!(
        e.state
            .objects
            .get(&token)
            .is_none_or(|object| object.zone != Zone::Graveyard),
        "a card or token: the token is exiled, not put into a graveyard"
    );
    assert!(graveyard(&e, 0).is_empty() && graveyard(&e, 1).is_empty());
}

#[test]
fn rest_in_peace_applies_to_itself_and_its_cohort_when_destroyed_at_once() {
    let mut e = engine(330_104);
    let rest = permanent(&mut e, 0, REST);
    let shrieker = permanent(&mut e, 0, SHRIEKER);
    let leyline = permanent(&mut e, 1, LEYLINE);
    // CR 701.8: Tranquility destroys every enchantment at once. Rest in Peace is on the
    // battlefield as that event happens, so it exiles itself and the rest; Tranquility is then
    // put into its owner's graveyard because both replacement sources have left (2018-03-16).
    let spell = cast_and_resolve(&mut e, "tranquility", vec![]);
    assert_eq!(zone(&e, rest), Zone::Exile);
    assert_eq!(zone(&e, shrieker), Zone::Exile);
    assert_eq!(zone(&e, leyline), Zone::Exile);
    assert_eq!(zone(&e, spell), Zone::Graveyard);

    // Destroyed alone by Naturalize: exiled, then the spell reaches the graveyard.
    let mut e = engine(330_109);
    let rest = permanent(&mut e, 0, REST);
    let naturalize = cast_and_resolve(&mut e, "naturalize", target_object(rest));
    assert_eq!(zone(&e, rest), Zone::Exile);
    assert_eq!(zone(&e, naturalize), Zone::Graveyard);
}

#[test]
fn dryad_militant_exiles_only_instant_and_sorcery_cards_while_it_is_on_the_battlefield() {
    let mut e = engine(330_105);
    let militant = permanent(&mut e, 0, MILITANT);
    let bears = permanent(&mut e, 1, "grizzly_bears");
    let bolt = cast_and_resolve(&mut e, "lightning_bolt", target_object(bears));
    assert_eq!(zone(&e, bolt), Zone::Exile, "an instant card");
    assert_eq!(
        zone(&e, bears),
        Zone::Graveyard,
        "a creature card is not affected"
    );
    // A discarded instant is exiled (and still discarded); a discarded land is not.
    let instant = inject_card_into_hand(&mut e, 1, "lightning_bolt");
    let land = inject_card_into_hand(&mut e, 1, "island");
    e.state.players[1]
        .hand
        .retain(|card| *card == instant || *card == land);
    mind_rot(&mut e, vec![instant, land]);
    assert_eq!(zone(&e, instant), Zone::Exile, "a discarded instant card");
    assert_eq!(zone(&e, land), Zone::Graveyard, "a discarded land card");
    // Murder destroys Militant directly, so Murder resolves after its source has left.
    let murder = cast_and_resolve(&mut e, "murder", target_object(militant));
    assert_eq!(zone(&e, militant), Zone::Graveyard);
    assert_eq!(
        zone(&e, murder),
        Zone::Graveyard,
        "Dryad Militant had already left when Murder was put into the graveyard"
    );
}

#[test]
fn miserys_shadow_exiles_opponents_dying_creatures_without_dies_triggers() {
    let mut e = engine(330_106);
    let shadow = permanent(&mut e, 0, SHADOW);
    let fisher = permanent(&mut e, 1, "aven_fisher");
    cast_and_resolve(&mut e, "lightning_bolt", target_object(fisher));
    assert_eq!(zone(&e, fisher), Zone::Exile);
    assert!(
        e.state.stack.is_empty(),
        "Aven Fisher did not die, so its dies trigger did not trigger"
    );
    // Your own creature still dies.
    let mine = permanent(&mut e, 0, "aven_fisher");
    cast_and_resolve(&mut e, "lightning_bolt", target_object(mine));
    assert_eq!(zone(&e, mine), Zone::Graveyard);
    assert_eq!(e.state.stack.len(), 1, "your Aven Fisher's dies trigger");
    resolve_top(&mut e);
    answer_optional_triggered_ability_choice(&mut e, rv1::ResolutionChoiceDecision::Decline);

    // {1}: +1/+1 until end of turn.
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, shadow, 0, vec![]).expect("pump");
    resolve_top(&mut e);
    let shadow_now = e.characteristics(shadow).unwrap();
    assert_eq!((shadow_now.power, shadow_now.toughness), (Some(3), Some(3)));
}

#[test]
fn a_replacement_source_destroyed_with_its_cohort_still_applies_to_the_cohort() {
    let mut e = engine(330_107);
    let shadow = permanent(&mut e, 0, SHADOW);
    let theirs = [
        permanent(&mut e, 1, "grizzly_bears"),
        permanent(&mut e, 1, "aven_fisher"),
    ];
    let mine = permanent(&mut e, 0, "grizzly_bears");
    let wrath = cast_and_resolve(&mut e, "wrath_of_god", vec![]);
    // CR 701.8 / 614.6: every creature is destroyed at once while Misery's Shadow is on the
    // battlefield, whichever is moved first.
    for creature in theirs {
        assert_eq!(zone(&e, creature), Zone::Exile, "opponent's creature");
    }
    assert_eq!(zone(&e, shadow), Zone::Graveyard, "your own creatures die");
    assert_eq!(zone(&e, mine), Zone::Graveyard);
    assert_eq!(zone(&e, wrath), Zone::Graveyard);
    assert!(
        e.state.stack.is_empty(),
        "the opponent's Aven Fisher was exiled, so nothing triggered"
    );
}

#[test]
fn stone_of_erech_exiles_dying_opponents_creatures_and_its_target_players_graveyard() {
    let mut e = engine(330_108);
    let stone = permanent(&mut e, 0, STONE);
    let theirs = permanent(&mut e, 1, "grizzly_bears");
    cast_and_resolve(&mut e, "lightning_bolt", target_object(theirs));
    assert_eq!(zone(&e, theirs), Zone::Exile);

    let buried = [
        inject_graveyard_card(&mut e, 1, "grizzly_bears"),
        inject_graveyard_card(&mut e, 1, "island"),
    ];
    let mine = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let hand = e.state.players[0].hand.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, stone, 0, target_player(1)).expect("activate Stone of Erech");
    assert_eq!(zone(&e, stone), Zone::Graveyard, "sacrificed as a cost");
    resolve_top(&mut e);
    for card in buried {
        assert_eq!(zone(&e, card), Zone::Exile, "target player's graveyard");
    }
    assert_eq!(
        zone(&e, mine),
        Zone::Graveyard,
        "only the target player's graveyard"
    );
    assert_eq!(e.state.players[0].hand.len(), hand + 1, "draw a card");
}

#[test]
fn self_exiling_creatures_return_a_card_on_entry_and_are_exiled_instead_of_dying() {
    // (card, a matching graveyard card, a nonmatching one)
    let cases = [
        (SKAAB, "lightning_bolt", "island"),
        (SHRIEKER, "island", "lightning_bolt"),
        (ESCORT, "grizzly_bears", "island"),
    ];
    for (index, (card, matching, other)) in cases.into_iter().enumerate() {
        let mut e = engine(330_110 + index as u64);
        let wanted = inject_graveyard_card(&mut e, 0, matching);
        let unwanted = inject_graveyard_card(&mut e, 0, other);
        let creature = cast_and_resolve(&mut e, card, vec![]);
        assert_eq!(zone(&e, creature), Zone::Battlefield, "{card}");
        let rejected = e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                    decline: false,
                    selected_modes: Vec::new(),
                    targets: target_object(unwanted),
                })),
            },
        );
        assert!(rejected.is_err(), "{card}: {other} is not a legal target");
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                    decline: false,
                    selected_modes: Vec::new(),
                    targets: target_object(wanted),
                })),
            },
        )
        .unwrap_or_else(|error| panic!("{card}: target {matching}: {error:?}"));
        resolve_top(&mut e);
        assert_eq!(zone(&e, wanted), Zone::Hand, "{card}");
        assert_eq!(zone(&e, unwanted), Zone::Graveyard, "{card}");

        // It is exiled instead of dying; another creature of yours still dies.
        let bears = permanent(&mut e, 0, "grizzly_bears");
        cast_and_resolve(&mut e, "lightning_bolt", target_object(creature));
        assert_eq!(zone(&e, creature), Zone::Exile, "{card}");
        cast_and_resolve(&mut e, "lightning_bolt", target_object(bears));
        assert_eq!(zone(&e, bears), Zone::Graveyard, "{card}: only itself");
    }
}
