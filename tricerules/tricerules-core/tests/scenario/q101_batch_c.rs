//! Actual-card scenarios for the queue-v101 "forestcycling" cohort: Elvish Aberration,
//! Timberland Ancient and Wirewood Guardian.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 702.29a-f: forestcycling is a variant of cycling and is therefore an activated ability that
//! functions from the hand; it does not draw. CR 118.3: discarding the card is part of the cost, so
//! the card is already in the graveyard when the ability resolves. CR 302.6/602.5a: a
//! summoning-sick creature cannot activate an ability with {T} in its cost; CR 605.1a/605.3a-b: a
//! targetless activated mana ability resolves immediately. CR 106.1a-b: the produced mana's colours.
//! The 2009-02-01 and 2022-12-08 rulings pin that a Forest card may be any land with the Forest
//! land type, that the search may fail to find, and that the search does not draw.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::AbilitySourceZone;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ruled_command::Cmd, ActivateAbility, RuledCommand};

struct Case {
    id: &'static str,
    /// The whole printed mana cost, paid to cast the creature.
    mana: ManaGift,
    /// Printed power and toughness.
    body: (u32, u32),
    /// The printed reach/trample riders, if any.
    keywords: &'static [tricerules_cards::Keyword],
    /// Whether the creature also prints the {T}: Add {G}{G}{G} mana ability.
    has_mana_ability: bool,
    /// Index of the hand-zone forestcycling ability on the face.
    forestcycling_index: u32,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "elvish_aberration",
            // {5}{G}
            mana: ManaGift {
                g: 1,
                c: 5,
                ..Default::default()
            },
            body: (4, 5),
            keywords: &[],
            has_mana_ability: true,
            forestcycling_index: 1,
        },
        Case {
            id: "timberland_ancient",
            // {4}{G}{G}
            mana: ManaGift {
                g: 2,
                c: 4,
                ..Default::default()
            },
            body: (6, 5),
            keywords: &[
                tricerules_cards::Keyword::Reach,
                tricerules_cards::Keyword::Trample,
            ],
            has_mana_ability: false,
            forestcycling_index: 0,
        },
        Case {
            id: "wirewood_guardian",
            // {5}{G}{G}
            mana: ManaGift {
                g: 2,
                c: 5,
                ..Default::default()
            },
            body: (6, 6),
            keywords: &[],
            has_mana_ability: false,
            forestcycling_index: 0,
        },
    ]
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

/// Activate an ability that functions from the hand, with the source generation stamped.
fn hand_ability(e: &GameEngine, source: u32, ability_index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ActivateAbility(ActivateAbility {
            source_object_id: source,
            source_zone: AbilitySourceZone::Hand as i32,
            expected_zone_change_generation: e
                .state
                .zone_change_generation
                .get(&source)
                .copied()
                .unwrap_or(0),
            ability_index,
            ..Default::default()
        })),
    }
}

/// Activate `case`'s forestcycling ability and answer the private search with `pick`.
/// Returns the search choice's offered candidate list so the caller can assert the filter.
fn cycle_for_forest(e: &mut GameEngine, case: &Case, pick: Option<u32>) -> Vec<u32> {
    let source = inject_card_into_hand(e, 0, case.id);
    let _ = source;
    give_mana(
        e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let command = hand_ability(e, source, case.forestcycling_index);
    e.apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("{}: activate forestcycling: {error:?}", case.id));
    assert_eq!(
        pool(e),
        (0, 0, 0, 0, 0, 0),
        "{}: the printed {{2}} cost is spent",
        case.id
    );
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "{}: the discarded card is the ability's own source (CR 118.3)",
        case.id
    );
    assert_eq!(
        e.state.stack.len(),
        1,
        "{}: forestcycling uses the stack",
        case.id
    );
    semantic::accepted(e, 0, &pass());
    let search = semantic::accepted(e, 1, &pass());
    let choice = find_resolution_choice(&search)
        .unwrap_or_else(|| panic!("{}: private Forest search", case.id));
    let candidates = choice.candidate_object_ids.clone();
    semantic::accepted(e, 0, &submit_resolution_choice(pick.into_iter().collect()));
    candidates
}

#[test]
fn q101_forestcycling_canary_wirewood_guardian_cycles_for_a_forest() {
    // Simplest canary: the shared entry alone with nothing else printed.
    let case = &cases()[2];
    let mut e = engine(101_030_001);
    let forest = inject_library_card(&mut e, 0, "forest");
    let island = inject_library_card(&mut e, 0, "island");
    let opponent_library_before = e.state.players[1].library.clone();
    let hand_before = e.state.players[0].hand.len();
    let candidates = cycle_for_forest(&mut e, case, Some(forest));
    assert!(
        candidates.contains(&forest),
        "the injected Forest is an eligible candidate"
    );
    assert!(
        !candidates.contains(&island),
        "the search is restricted to cards with the Forest land type (CR 702.29)"
    );
    assert_eq!(
        e.state.objects[&forest].zone,
        Zone::Hand,
        "the found Forest goes to the activating player's hand"
    );
    assert!(
        e.state.players[0].hand.contains(&forest),
        "the found card is in the activator's hand"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "no card is drawn: the discard costs one card and the found Forest adds one"
    );
    assert_eq!(
        e.state.players[1].library, opponent_library_before,
        "the opponent's library is unchanged"
    );
}

#[test]
fn q101_forestcycling_canary_hardest_elvish_aberration_keeps_both_abilities() {
    // Hardest member: two typed activated abilities, one on the battlefield and one in the hand,
    // and the battlefield one is a mana ability with {T} in its cost.
    let case = &cases()[0];
    let mut e = engine(101_030_002);
    let definition = tricerules_cards::registry::global()
        .get(case.id)
        .expect("elvish_aberration");
    let face = definition.primary_face();
    assert_eq!(
        face.activated_abilities.len(),
        2,
        "the printed mana ability and the printed forestcycling ability"
    );
    assert_eq!(
        face.activated_abilities[0].source_zone,
        AbilitySourceZone::Battlefield,
        "the mana ability functions from the battlefield"
    );
    assert_eq!(
        face.activated_abilities[1].source_zone,
        AbilitySourceZone::Hand,
        "forestcycling functions from the hand (CR 702.29)"
    );
    assert_eq!(
        face.activated_abilities[0].costs,
        [tricerules_cards::AbilityCost::Tap],
        "the mana ability costs only {{T}}"
    );

    // The mana ability adds exactly three green.
    let creature = inject_creature_with_stats(&mut e, 0, case.id, case.body.0, case.body.1);
    let command = activate_ability_for(&e, creature, 0, vec![]);
    e.apply_scenario_command(0, &command)
        .expect("activate the printed mana ability");
    let p = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (p.green, p.colorless),
        (3, 0),
        "the printed ability adds exactly {{G}}{{G}}{{G}} (CR 106.1a)"
    );
    assert!(
        e.state.objects[&creature].tapped,
        "the {{T}} cost tapped it"
    );

    // Forestcycling still works from the hand and still finds only Forests.
    let mut second = engine(101_030_003);
    let forest = inject_library_card(&mut second, 0, "forest");
    let swamp = inject_library_card(&mut second, 0, "swamp");
    let candidates = cycle_for_forest(&mut second, case, Some(forest));
    assert!(candidates.contains(&forest), "the Forest is a candidate");
    assert!(!candidates.contains(&swamp), "a Swamp is not a Forest card");
}

#[test]
fn q101_forestcycling_each_member_casts_and_resolves_with_printed_characteristics() {
    // The identity leg: each member is castable for its printed mana and lands with the printed
    // body and keyword riders.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(101_031_000 + index as u64);
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, gift(&case.mana));
        e.apply_scenario_command(0, &cast_spell(hand_index_for_card(&e, 0, case.id), vec![]))
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 0),
            "{}: exact printed cost",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        let permanent = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (
                e.effective_power(permanent),
                e.effective_toughness(permanent)
            ),
            (Some(case.body.0), Some(case.body.1)),
            "{}: printed body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(permanent, *keyword),
                "{}: printed keyword {keyword:?}",
                case.id
            );
        }
        assert!(
            e.state.objects[&permanent].zone == Zone::Battlefield,
            "{}: the creature resolved onto the battlefield",
            case.id
        );
        // The printed mana ability belongs to exactly one member.
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        assert_eq!(
            definition
                .primary_face()
                .activated_abilities
                .iter()
                .any(|ability| ability.source_zone == AbilitySourceZone::Battlefield),
            case.has_mana_ability,
            "{}: printed battlefield mana ability",
            case.id
        );
    }
}

#[test]
fn q101_forestcycling_each_member_cycles_for_the_printed_cost() {
    // Every member costs exactly {2} to forestcycle; the shared scenario pins that each one spends
    // exactly two generic and discards only itself.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(101_032_000 + index as u64);
        let forest = inject_library_card(&mut e, 0, "forest");
        let hand_before = e.state.players[0].hand.len();
        let candidates = cycle_for_forest(&mut e, case, Some(forest));
        assert!(
            candidates.contains(&forest),
            "{}: the injected Forest is an eligible candidate",
            case.id
        );
        assert!(
            candidates.iter().all(|oid| {
                tricerules_cards::registry::global()
                    .get(&e.state.objects[oid].card_id)
                    .map(|definition| {
                        definition
                            .primary_face()
                            .types
                            .iter()
                            .any(|t| t == "Forest")
                    })
                    .unwrap_or(false)
            }),
            "{}: every offered candidate is a Forest-subtype card",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before + 1,
            "{}: forestcycling draws nothing — the discard costs one card and the found Forest adds one",
            case.id
        );
    }
}

#[test]
fn q101_forestcycling_may_fail_to_find() {
    // Pinned 2009-02-01 ruling: "You can also choose not to find a card, even if there is a Forest
    // card in your library." The ability still resolves, the card still stays discarded, and no
    // library card moves.
    let case = &cases()[2];
    let mut e = engine(101_033_001);
    let forest = inject_library_card(&mut e, 0, "forest");
    let library_before = e.state.players[0].library.len();
    let source = inject_card_into_hand(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &hand_ability(&e, source, case.forestcycling_index))
        .expect("activate forestcycling");
    semantic::accepted(&mut e, 0, &pass());
    let search = semantic::accepted(&mut e, 1, &pass());
    assert!(
        find_resolution_choice(&search).is_some(),
        "the private search is offered"
    );
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![]));
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Graveyard,
        "the discarded card stays in the graveyard"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before,
        "declining the search moves no library card"
    );
    assert_eq!(
        e.state.objects[&forest].zone,
        Zone::Library,
        "the Forest is still in the library"
    );
    assert!(
        !e.state.players[0].hand.contains(&forest),
        "the Forest was not taken"
    );
}

#[test]
fn q101_forestcycling_is_an_activated_ability_not_a_spell() {
    // CR 702.29 and the pinned ruling: "Forestcycling is an activated ability. Effects that
    // interact with activated abilities will interact with it. Effects that interact with spells
    // will not." The observable is that the stack item carries the source card's ability identity
    // rather than a card spell identity.
    let case = &cases()[2];
    let mut e = engine(101_034_001);
    let forest = inject_library_card(&mut e, 0, "forest");
    let source = inject_card_into_hand(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &hand_ability(&e, source, case.forestcycling_index))
        .expect("activate forestcycling");
    let item = e.state.stack.last().expect("stack item");
    assert!(
        item.id != source,
        "the ability is its own stack object, not the card spell object"
    );
    let activation_card = item.card_id.clone();
    assert_eq!(
        activation_card, case.id,
        "the stack item is the cycled card's ability"
    );
    assert!(
        item.ability_text.is_some(),
        "the stack item publishes an activated ability, not a card's spell text"
    );
    semantic::accepted(&mut e, 0, &pass());
    let search = semantic::accepted(&mut e, 1, &pass());
    let candidates = find_resolution_choice(&search)
        .expect("private Forest search")
        .candidate_object_ids
        .clone();
    assert!(
        candidates.contains(&forest),
        "the search still resolves normally and offers the injected Forest"
    );
    semantic::accepted(&mut e, 0, &submit_resolution_choice(vec![forest]));
}

#[test]
fn q101_forestcycling_finds_any_land_with_the_forest_subtype() {
    // Pinned 2009-02-01 and 2022-12-08 rulings: "The card you find can be a basic Forest or any
    // land card with the Forest land type." A nonbasic Forest-subtype land must therefore also be
    // a candidate.
    let case = &cases()[2];
    let mut e = engine(101_035_001);
    let basic = inject_library_card(&mut e, 0, "forest");
    let nonbasic = inject_library_card(&mut e, 0, "arctic_treeline");
    let swamp = inject_library_card(&mut e, 0, "swamp");
    let candidates = cycle_for_forest(&mut e, case, Some(nonbasic));
    assert!(candidates.contains(&basic), "a basic Forest is eligible");
    assert!(
        candidates.contains(&nonbasic),
        "a nonbasic land with the Forest land type is eligible (pinned 2009-02-01)"
    );
    assert!(!candidates.contains(&swamp), "a Swamp is not eligible");
    assert_eq!(
        e.state.objects[&nonbasic].zone,
        Zone::Hand,
        "the chosen Forest-subtype land went to hand"
    );
}

#[test]
fn q101_forestcycling_requires_the_printed_mana_cost() {
    // The forestcycling cost is {2}; supplying one generic must be rejected and must not discard
    // the card, because the cost is paid before the ability is activated (CR 118.3).
    let case = &cases()[2];
    let mut e = engine(101_036_001);
    let source = inject_card_into_hand(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(0, &hand_ability(&e, source, case.forestcycling_index))
            .is_err(),
        "one generic is not enough for the printed {{2}} forestcycling cost"
    );
    assert_eq!(
        e.state.objects[&source].zone,
        Zone::Hand,
        "the rejected activation did not discard the card"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 1),
        "the rejected activation spent no mana"
    );
}

#[test]
fn q101_forestcycling_mana_ability_needs_the_battlefield_and_no_summoning_sickness() {
    // CR 302.6/602.5a: a summoning-sick creature cannot activate an ability with {T} in its cost.
    // Elvish Aberration has exactly that ability, so the negative is precise.
    let case = &cases()[0];
    let mut e = engine(101_037_001);
    let creature = inject_creature_with_stats(&mut e, 0, case.id, case.body.0, case.body.1);
    e.state
        .objects
        .get_mut(&creature)
        .expect("creature")
        .summoning_sick = true;
    let command = activate_ability_for(&e, creature, 0, vec![]);
    assert!(
        e.apply_scenario_command(0, &command).is_err(),
        "a summoning-sick Elvish Aberration cannot tap for mana"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the rejected activation produced no mana"
    );
    assert!(
        !e.state.objects[&creature].tapped,
        "the rejected activation did not tap the creature"
    );
}

#[test]
fn q101_forestcycling_hand_ability_is_not_offered_on_the_battlefield() {
    // Forestcycling's source zone is the hand. After the creature resolves it must not be
    // activatable from the battlefield, and the battlefield mana ability must not exist in hand.
    let case = &cases()[0];
    let mut e = engine(101_038_001);
    let on_battlefield = inject_creature_with_stats(&mut e, 0, case.id, case.body.0, case.body.1);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let command = activate_ability_for(&e, on_battlefield, case.forestcycling_index, vec![]);
    assert!(
        e.apply_scenario_command(0, &command).is_err(),
        "forestcycling is a hand-only ability"
    );
    let in_hand = inject_card_into_hand(&mut e, 0, case.id);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    assert!(
        e.apply_scenario_command(0, &hand_ability(&e, in_hand, 0))
            .is_err(),
        "the {{T}} mana ability cannot be activated from the hand"
    );
}
