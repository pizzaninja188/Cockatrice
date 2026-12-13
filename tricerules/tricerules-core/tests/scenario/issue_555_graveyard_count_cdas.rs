//! Issue #555: power-defining abilities that count instant and sorcery cards in "your" graveyard.
//!
//! Enigma Drake, Haughty Djinn and Spellheart Chimera each define their power in every zone
//! (CR 604.3, and each card's ruling), so the count also applies while the card is in that
//! graveyard itself. Expectations are the printed Oracle values and hand-counted graveyards, not
//! engine output.

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;

struct Case {
    id: &'static str,
    toughness: u32,
    keywords: &'static [Keyword],
}

const CASES: [Case; 3] = [
    Case {
        id: "enigma_drake",
        toughness: 4,
        keywords: &[Keyword::Flying],
    },
    Case {
        id: "haughty_djinn",
        toughness: 4,
        keywords: &[Keyword::Flying],
    },
    Case {
        id: "spellheart_chimera",
        toughness: 3,
        keywords: &[Keyword::Flying, Keyword::Trample],
    },
];

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", &["divination", "lightning_bolt", "grizzly_bears"]),
        deck_with("mountain", &["shock"]),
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

#[track_caller]
fn power_toughness(e: &GameEngine, oid: u32) -> (Option<u32>, Option<u32>) {
    let values = e.characteristics(oid).expect("characteristics");
    (values.power, values.toughness)
}

/// Player 0's graveyard gets an instant, a sorcery, a split instant, a creature and a land: three
/// instant and sorcery cards. Player 1's gets two instants, which are not "your" graveyard.
fn fill_graveyards(e: &mut GameEngine) {
    for card in [
        "lightning_bolt",
        "divination",
        "fire_ice",
        "grizzly_bears",
        "forest",
    ] {
        inject_graveyard_card(e, 0, card);
    }
    inject_graveyard_card(e, 1, "opt");
    inject_graveyard_card(e, 1, "shock");
}

#[test]
fn issue_555_each_card_counts_instants_and_sorceries_in_its_controllers_graveyard() {
    for (index, case) in CASES.iter().enumerate() {
        let mut e = engine(555_100 + index as u64);
        let creature = inject_permanent_on_battlefield(&mut e, 0, case.id);
        assert_eq!(
            power_toughness(&e, creature),
            (Some(0), Some(case.toughness)),
            "{}: an empty graveyard",
            case.id
        );
        fill_graveyards(&mut e);
        assert_eq!(
            power_toughness(&e, creature),
            (Some(3), Some(case.toughness)),
            "{}: the split card counts once and creatures, lands and the opponent's graveyard do not",
            case.id
        );
        let keywords = e
            .characteristics(creature)
            .expect("characteristics")
            .keywords;
        for keyword in case.keywords {
            assert!(keywords.contains(keyword), "{}: {keyword:?}", case.id);
        }
        assert_eq!(keywords.len(), case.keywords.len(), "{}", case.id);
    }
}

#[test]
fn issue_555_each_card_defines_its_power_in_its_owners_graveyard_including_its_own_presence() {
    for (index, case) in CASES.iter().enumerate() {
        let mut e = engine(555_200 + index as u64);
        let first = inject_graveyard_card(&mut e, 0, case.id);
        let second = inject_graveyard_card(&mut e, 0, case.id);
        assert_eq!(
            power_toughness(&e, first),
            (Some(0), Some(case.toughness)),
            "{}: two copies in the graveyard are creature cards and count nothing",
            case.id
        );
        fill_graveyards(&mut e);
        for oid in [first, second] {
            assert_eq!(
                power_toughness(&e, oid),
                (Some(3), Some(case.toughness)),
                "{}: in the graveyard",
                case.id
            );
        }

        // In hand the ability still counts its owner's graveyard (CR 604.3, 109.5).
        let in_hand = inject_card_into_hand(&mut e, 0, case.id);
        assert_eq!(
            power_toughness(&e, in_hand),
            (Some(3), Some(case.toughness)),
            "{}: in hand",
            case.id
        );

        // The opponent's copy counts the opponent's graveyard: two instants.
        let theirs = inject_graveyard_card(&mut e, 1, case.id);
        assert_eq!(
            power_toughness(&e, theirs),
            (Some(2), Some(case.toughness)),
            "{}: its owner's graveyard",
            case.id
        );
    }
}

#[test]
fn issue_555_power_follows_cards_entering_and_leaving_the_graveyard() {
    let mut e = engine(555_300);
    let drake = inject_permanent_on_battlefield(&mut e, 0, "enigma_drake");
    let in_graveyard = inject_graveyard_card(&mut e, 0, "enigma_drake");
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    assert_eq!(power_toughness(&e, drake), (Some(1), Some(4)));

    ensure_in_hand(&mut e, 0, "divination");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 2,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "divination");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Divination");
    assert_eq!(
        power_toughness(&e, drake),
        (Some(1), Some(4)),
        "a spell on the stack is not in the graveyard"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(count_card_id_in_graveyard(&e, 0, "divination"), 1);
    assert_eq!(power_toughness(&e, drake), (Some(2), Some(4)));
    assert_eq!(power_toughness(&e, in_graveyard), (Some(2), Some(4)));

    e.state.players[0].graveyard.retain(|oid| *oid != bolt);
    e.state.players[0].exile.push(bolt);
    e.state.objects.get_mut(&bolt).expect("bolt").zone = Zone::Exile;
    assert_eq!(power_toughness(&e, drake), (Some(1), Some(4)));
    assert_eq!(power_toughness(&e, in_graveyard), (Some(1), Some(4)));
}

#[track_caller]
fn hand_action_reduction(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let hand_index = hand_index_for_card(e, player, card_id) as u32;
    let batch = e.initial_response_batch();
    batch.legal_by_player[&(player as i32)]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == hand_index)
        .unwrap_or_else(|| panic!("missing cast action for {card_id}"))
        .generic_cost_reduction
}

#[test]
fn issue_555_haughty_djinn_reduces_only_its_controllers_instant_and_sorcery_spells() {
    let mut e = engine(555_400);
    let djinn = inject_permanent_on_battlefield(&mut e, 0, "haughty_djinn");
    for card in ["lightning_bolt", "divination", "grizzly_bears"] {
        ensure_in_hand(&mut e, 0, card);
    }
    ensure_in_hand(&mut e, 1, "shock");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            r: 1,
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert_eq!(hand_action_reduction(&mut e, 0, "lightning_bolt"), 1);
    assert_eq!(hand_action_reduction(&mut e, 0, "divination"), 1);
    assert_eq!(hand_action_reduction(&mut e, 0, "grizzly_bears"), 0);

    // Divination's {2}{U} costs {1}{U} (CR 601.2f): it resolves from exactly that mana, and the
    // Djinn then counts it.
    e.state.players[0].mana_pool.clear();
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "divination");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Divination for {1}{U}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(count_card_id_in_graveyard(&e, 0, "divination"), 1);
    assert_eq!(power_toughness(&e, djinn), (Some(1), Some(4)));
}

#[test]
fn issue_555_an_opponents_haughty_djinn_does_not_reduce_this_players_spells() {
    let mut e = engine(555_500);
    inject_permanent_on_battlefield(&mut e, 1, "haughty_djinn");
    ensure_in_hand(&mut e, 0, "lightning_bolt");
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    assert_eq!(hand_action_reduction(&mut e, 0, "lightning_bolt"), 0);
}
