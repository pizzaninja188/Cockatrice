//! Actual-card scenarios for the queue-v150 counter-keyword-anthem cohort.
//!
//! Crowned Ceratok, Bushmaster, Coiled Henchman and Hagra Constrictor each grant a printed
//! keyword to creatures you control that have a +1/+1 counter. Expectations are printed Oracle
//! values. CR 122.1 (counters), 613.4c (layer-7c P/T), 613.6 (keyword grants) and 702.2/702.19/
//! 702.111 (deathtouch, trample, menace) govern. Hagra's pinned 2020-09-25 ruling confirms
//! multiple menace instances are redundant; no other card has a pinned ruling.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_cards::Keyword;
use tricerules_core::Zone;

struct Case {
    id: &'static str,
    mana: ManaGift,
    body: (u32, u32),
    printed_keyword: Option<Keyword>,
    granted_keyword: Keyword,
}

const fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "crowned_ceratok",
            mana: mana(0, 0, 0, 0, 1, 3),
            body: (4, 3),
            printed_keyword: Some(Keyword::Trample),
            granted_keyword: Keyword::Trample,
        },
        Case {
            id: "bushmaster,_coiled_henchman",
            mana: mana(0, 0, 0, 0, 1, 1),
            body: (2, 1),
            printed_keyword: Some(Keyword::Deathtouch),
            granted_keyword: Keyword::Deathtouch,
        },
        Case {
            id: "hagra_constrictor",
            mana: mana(0, 0, 1, 0, 0, 2),
            body: (2, 2),
            printed_keyword: None,
            granted_keyword: Keyword::Menace,
        },
    ]
}

fn case(id: &str) -> Case {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("forest", &[])]);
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

fn cast_creature(e: &mut GameEngine, case: &Case) -> u32 {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, gift(&case.mana));
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("cast {}: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
    battlefield_object_for_card(e, 0, case.id)
}

fn add_counters(e: &mut GameEngine, object: u32, count: u32) {
    e.state
        .objects
        .get_mut(&object)
        .expect("object")
        .add_counters(CounterKind::PlusOnePlusOne, count, e.state.command_index);
    e.initial_response_batch();
}

#[test]
fn q150_counter_anthem_canary_simplest_crowned_ceratok_grants_trample_only_with_a_counter() {
    let case = case("crowned_ceratok");
    let mut e = engine(150_030_001);
    let ceratok = cast_creature(&mut e, &case);
    assert_eq!(
        (e.effective_power(ceratok), e.effective_toughness(ceratok)),
        (Some(4), Some(3))
    );
    assert!(e.effective_has_keyword(ceratok, Keyword::Trample));

    let with_counter = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let without_counter = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    add_counters(&mut e, with_counter, 1);
    assert!(
        e.effective_has_keyword(with_counter, Keyword::Trample),
        "a creature with a +1/+1 counter gains trample"
    );
    assert!(
        !e.effective_has_keyword(without_counter, Keyword::Trample),
        "a creature without a counter does not gain trample"
    );
    assert_eq!(e.effective_power(with_counter), Some(3));

    e.state
        .objects
        .get_mut(&with_counter)
        .expect("counter holder")
        .counters
        .remove(&CounterKind::PlusOnePlusOne);
    e.initial_response_batch();
    assert!(
        !e.effective_has_keyword(with_counter, Keyword::Trample),
        "the anthem is continuously reevaluated when the counter leaves"
    );
}

#[test]
fn q150_counter_anthem_canary_hardest_hagra_enters_with_two_counters_and_has_menace() {
    let case = case("hagra_constrictor");
    let mut e = engine(150_030_002);
    let hagra = cast_creature(&mut e, &case);
    assert_eq!(
        e.state.objects[&hagra].counter_count(CounterKind::PlusOnePlusOne),
        2,
        "the printed entry replacement places exactly two +1/+1 counters"
    );
    assert_eq!(
        (e.effective_power(hagra), e.effective_toughness(hagra)),
        (Some(2), Some(2)),
        "the printed 0/0 plus its two counters"
    );
    assert!(
        e.effective_has_keyword(hagra, Keyword::Menace),
        "the source has a counter, so its own anthem grants menace"
    );

    let with_counter = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let without_counter = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    add_counters(&mut e, with_counter, 1);
    assert!(e.effective_has_keyword(with_counter, Keyword::Menace));
    assert!(!e.effective_has_keyword(without_counter, Keyword::Menace));
    assert_eq!(e.state.objects[&hagra].zone, Zone::Battlefield);
}

#[test]
fn q150_counter_anthem_cards_grant_only_their_printed_keyword_to_counter_holders() {
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(150_031_000 + index as u64);
        let source = cast_creature(&mut e, case);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body (including Hagra's counters)",
            case.id
        );
        for keyword in [
            Keyword::Trample,
            Keyword::Deathtouch,
            Keyword::Menace,
            Keyword::Flying,
        ] {
            if Some(keyword) != case.printed_keyword && keyword != case.granted_keyword {
                assert!(
                    !e.effective_has_keyword(source, keyword),
                    "{}: no unrelated {keyword:?}",
                    case.id
                );
            }
        }

        let holder = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let bystander = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        add_counters(&mut e, holder, 2);
        assert!(
            e.effective_has_keyword(holder, case.granted_keyword),
            "{}: the counter holder gains the printed keyword",
            case.id
        );
        assert!(
            !e.effective_has_keyword(bystander, case.granted_keyword),
            "{}: a creature without a counter gains nothing",
            case.id
        );
        assert_eq!(
            e.effective_power(holder),
            Some(4),
            "{}: the two counters also add P/T",
            case.id
        );
        assert!(
            e.effective_has_keyword(source, case.granted_keyword),
            "{}: the source keeps its printed or self-granted keyword",
            case.id
        );
    }
}

#[test]
fn q150_counter_anthem_bushmaster_grants_deathtouch_to_other_counter_holders() {
    let case = case("bushmaster,_coiled_henchman");
    let mut e = engine(150_032_001);
    let bushmaster = cast_creature(&mut e, &case);
    assert!(e.effective_has_keyword(bushmaster, Keyword::Deathtouch));
    let holder = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    add_counters(&mut e, holder, 1);
    assert!(
        e.effective_has_keyword(holder, Keyword::Deathtouch),
        "another creature with a counter gains deathtouch"
    );
    assert!(!e.effective_has_keyword(bystander, Keyword::Deathtouch));

    e.state
        .objects
        .get_mut(&holder)
        .expect("counter holder")
        .counters
        .remove(&CounterKind::PlusOnePlusOne);
    e.initial_response_batch();
    assert!(
        !e.effective_has_keyword(holder, Keyword::Deathtouch),
        "the grant ends when the counter leaves"
    );
}
