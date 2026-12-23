//! Actual-card scenarios for the queue-v35 trample self-pump cohort.
//!
//! Expectations are printed Oracle values. CR 602.1/602.2 and 118.3 govern the
//! mana activation; CR 611.2a/514.2 give the keyword grant its duration and
//! CR 613 layer 6 applies it to the source only.
use super::helpers::first_player_mana;

use super::helpers::*;
use tricerules_cards::Keyword;

struct Case {
    id: &'static str,
    cost: ManaGift,
    body: (u32, u32),
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "henge_guardian",
            cost: ManaGift {
                c: 2,
                ..Default::default()
            },
            body: (3, 4),
        },
        Case {
            id: "igneous_golem",
            cost: ManaGift {
                c: 2,
                ..Default::default()
            },
            body: (3, 4),
        },
        Case {
            id: "viashino_grappler",
            cost: ManaGift {
                g: 1,
                ..Default::default()
            },
            body: (3, 1),
        },
    ]
}

fn engine(seed: u64, card: &str) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("forest", &[card]), deck_with("forest", &[card])]),
    )
}

fn activate(e: &mut GameEngine, case: &Case, player: i32, source: u32) {
    give_mana(e, player, case.cost);
    apply_ability(e, player, source, 0, vec![])
        .unwrap_or_else(|error| panic!("{}: activate: {error:?}", case.id));
    assert_eq!(
        first_player_mana(e),
        (0, 0, 0, 0, 0, 0),
        "{}: exact printed cost",
        case.id
    );
    resolve_entire_stack_two_player(e);
}

#[test]
fn q35_trample_pump_canary_hardest() {
    let case = &cases()[0];
    let mut e = engine(35_020_002, case.id);
    let source = move_ready_to_battlefield(&mut e, 0, case.id);
    activate(&mut e, case, 0, source);
    assert!(
        e.effective_has_keyword(source, Keyword::Trample),
        "Henge Guardian gains trample"
    );
}

#[test]
fn q35_trample_pump_cards_grant_trample_to_the_source_only() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(35_021_000 + index as u64, case.id);
        let source = move_ready_to_battlefield(&mut e, 0, case.id);
        let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        assert!(
            !e.effective_has_keyword(source, Keyword::Trample),
            "{}: no trample before activation",
            case.id
        );
        activate(&mut e, case, 0, source);
        assert!(
            e.effective_has_keyword(source, Keyword::Trample),
            "{}: the source gains trample",
            case.id
        );
        assert!(
            !e.effective_has_keyword(bystander, Keyword::Trample),
            "{}: only the source is affected",
            case.id
        );
        end_active_turn(&mut e, 0);
        assert!(
            !e.effective_has_keyword(source, Keyword::Trample),
            "{}: the grant ends with the turn",
            case.id
        );
    }
}
