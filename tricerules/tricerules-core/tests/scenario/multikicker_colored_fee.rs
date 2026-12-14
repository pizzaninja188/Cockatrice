//! Issue #556: actual-card Multikicker with a generic-plus-colored fee (CR 702.33, 601.2f).
//! Skitter of Lizards, Gnarlid Pack and Apex Hawks pay the whole printed fee once per repetition
//! and enter with exactly that many +1/+1 counters.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    dev_command::Dev, ruled_command::Cmd, CastCostGroupSelection, DevCommand, DevPutCardInZone,
    DevZone,
};

struct Card {
    id: &'static str,
    name: &'static str,
    basic: &'static str,
    /// Mana for the printed cost plus `count` fees, given the color of the card.
    mana: fn(u32) -> ManaGift,
    printed: (u32, u32),
}

const CARDS: [Card; 3] = [
    Card {
        id: "skitter_of_lizards",
        name: "Skitter of Lizards",
        basic: "mountain",
        mana: |n| ManaGift {
            r: 1 + n,
            c: n,
            ..Default::default()
        },
        printed: (1, 1),
    },
    Card {
        id: "gnarlid_pack",
        name: "Gnarlid Pack",
        basic: "forest",
        mana: |n| ManaGift {
            g: 1 + n,
            c: 1 + n,
            ..Default::default()
        },
        printed: (2, 2),
    },
    Card {
        id: "apex_hawks",
        name: "Apex Hawks",
        basic: "plains",
        mana: |n| ManaGift {
            w: 1 + n,
            c: 2 + n,
            ..Default::default()
        },
        printed: (2, 2),
    },
];

fn game(card: &Card, seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with(card.basic, &[]), deck_with("island", &[])]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut e);
    e.enable_dev_commands();
    e
}

fn cast_command(
    e: &GameEngine,
    card: &Card,
    count: u32,
) -> tricerules_proto::ruled::v1::RuledCommand {
    let selections = if count == 0 {
        vec![]
    } else {
        vec![CastCostGroupSelection {
            repetitions: Some(count),
            ..Default::default()
        }]
    };
    cast_spell_with_cast_cost_groups(hand_index_for_card(e, 0, card.id), vec![], selections)
}

fn pool_is_empty(e: &GameEngine) -> bool {
    let pool = e.state.players[0].mana_pool.unrestricted();
    [
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    ] == [0; 6]
}

#[test]
fn multikicker_colored_fee_cards_cast_zero_one_three_and_enter_with_that_many_counters() {
    for (index, card) in CARDS.iter().enumerate() {
        for count in [0, 1, 3] {
            let mut e = game(card, 556_000 + 10 * index as u64 + u64::from(count));
            let oid = inject_card_into_hand(&mut e, 0, card.id);
            give_mana(&mut e, 0, (card.mana)(count));
            let command = cast_command(&e, card, count);
            semantic::accepted(&mut e, 0, &command);
            assert!(pool_is_empty(&e), "{} x{count} pays exactly", card.id);
            let item = e.state.stack.last().unwrap();
            assert_eq!(item.card_id, card.id);
            match item.cast_cost_receipts.as_slice() {
                [] => assert_eq!(count, 0),
                [receipt] => assert_eq!(receipt.multikicker.as_ref().unwrap().repetitions, count),
                other => panic!("unexpected receipts {other:?}"),
            }
            semantic::complete(&mut e, 8, |_| None).require_exercised();
            assert_eq!(e.state.objects[&oid].zone, Zone::Battlefield);
            assert_eq!(
                e.state.objects[&oid].counter_count(CounterKind::PlusOnePlusOne),
                count,
                "{} x{count}",
                card.id
            );
            assert_eq!(e.state.objects[&oid].counters.len(), usize::from(count > 0));
            let (power, toughness) = card.printed;
            assert_eq!(
                (e.effective_power(oid), e.effective_toughness(oid)),
                (Some(power + count), Some(toughness + count))
            );
        }
    }
}

#[test]
fn multikicker_colored_fee_cards_reject_generic_mana_for_a_colored_repetition() {
    for (index, card) in CARDS.iter().enumerate() {
        let mut e = game(card, 556_100 + index as u64);
        inject_card_into_hand(&mut e, 0, card.id);
        // The total is enough for three repetitions, but one colored symbol is paid as colorless.
        let mut gift = (card.mana)(3);
        for colored in [&mut gift.r, &mut gift.g, &mut gift.w] {
            if *colored > 0 {
                *colored -= 1;
            }
        }
        gift.c += 1;
        give_mana(&mut e, 0, gift);
        let command = cast_command(&e, card, 3);
        let before = format!("{:?}", e.state);
        assert!(
            e.apply_scenario_command(0, &command).is_err(),
            "{} accepted colorless for a colored fee symbol",
            card.id
        );
        assert_eq!(format!("{:?}", e.state), before, "{} mutated", card.id);
    }
}

#[test]
fn multikicker_colored_fee_cards_put_onto_the_battlefield_uncast_get_no_counters() {
    for (index, card) in CARDS.iter().enumerate() {
        let mut e = game(card, 556_200 + index as u64);
        e.apply_scenario_command(
            0,
            &tricerules_proto::ruled::v1::RuledCommand {
                cmd: Some(Cmd::DevCommand(DevCommand {
                    target_player_id: 0,
                    dev: Some(Dev::PutCardInZone(DevPutCardInZone {
                        card_name: card.name.into(),
                        zone: DevZone::Battlefield as i32,
                        ready: true,
                    })),
                })),
            },
        )
        .unwrap();
        let oid = e.state.next_object_id - 1;
        assert_eq!(e.state.objects[&oid].card_id, card.id);
        assert_eq!(e.state.objects[&oid].zone, Zone::Battlefield);
        assert!(e.state.objects[&oid].counters.is_empty(), "{}", card.id);
    }
}

#[test]
fn multikicker_colored_fee_skitter_of_lizards_attacks_with_haste_the_turn_it_is_kicked() {
    let card = &CARDS[0];
    let mut e = game(card, 556_300);
    let oid = inject_card_into_hand(&mut e, 0, card.id);
    give_mana(&mut e, 0, (card.mana)(2));
    let command = cast_command(&e, card, 2);
    semantic::accepted(&mut e, 0, &command);
    semantic::complete(&mut e, 8, |_| None).require_exercised();
    assert_eq!(
        (e.effective_power(oid), e.effective_toughness(oid)),
        (Some(3), Some(3))
    );
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![oid]))
        .expect("hasty Skitter of Lizards attacks the turn it enters");
}
