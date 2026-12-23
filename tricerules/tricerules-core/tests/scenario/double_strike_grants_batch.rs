//! Actual-card scenarios for the queue-v28 double-strike grant cohort.
//!
//! Expectations are printed Oracle values. CR 115.1 chooses one creature target;
//! CR 613.1f and 702.4 grant double strike in layer 6 until end of turn; CR 514.2
//! removes the grant during cleanup.
use super::helpers::advance_to_next_upkeep;
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;

struct Case {
    id: &'static str,
    mana: ManaGift,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "ticked_off",
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        },
        Case {
            id: "assault_strobe",
            mana: ManaGift {
                r: 1,
                ..Default::default()
            },
        },
        Case {
            id: "double_cleave",
            mana: ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    engine_at_main1(
        seed,
        Some([
            deck_with("mountain", &[card, "grizzly_bears", "savannah_lions"]),
            deck_with("forest", &["grizzly_bears"]),
        ]),
    )
}

fn cast_grant(e: &mut GameEngine, case: &Case, target: u32) {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
}

#[test]
fn double_strike_grants_batch_cards_grant_double_strike_to_the_chosen_creature() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(28_040_000 + index as u64, case.id);
        let target = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
        let bystander = move_ready_to_battlefield(&mut e, 0, "savannah_lions");
        assert!(!e.effective_has_keyword(target, Keyword::DoubleStrike));
        cast_grant(&mut e, &case, target);
        assert!(
            e.effective_has_keyword(target, Keyword::DoubleStrike),
            "{}: the chosen creature gains double strike",
            case.id
        );
        assert!(
            !e.effective_has_keyword(bystander, Keyword::DoubleStrike),
            "{}: an unchosen creature is unaffected",
            case.id
        );
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            (Some(2), Some(2)),
            "{}: double strike does not change the body",
            case.id
        );

        advance_to_next_upkeep(&mut e);
        assert!(
            !e.effective_has_keyword(target, Keyword::DoubleStrike),
            "{}: cleanup ends the grant",
            case.id
        );
    }
}

#[test]
fn double_strike_grants_batch_cards_reject_a_noncreature_target() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(28_041_000 + index as u64, case.id);
        let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
        ensure_in_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.mana);
        let slot = hand_index_for_card(&e, 0, case.id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_object(land)))
                .is_err(),
            "{}: a land is not a legal creature target",
            case.id
        );
        assert_eq!(
            count_card_id_in_graveyard(&e, 0, case.id),
            0,
            "{}: the rejected spell stays in hand",
            case.id
        );
    }
}
