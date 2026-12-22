//! Actual-card scenarios for the queue-v110 `typecycling riders` family:
//! Noble Templar, Shoreline Ranger, Furnace Host Charger and Twisted Abomination.
//!
//! Expectations are printed Oracle values. CR 702.29a-f: typecycling is a hand-zone activated
//! ability whose cost is the printed mana plus discarding this exact card, and whose effect is a
//! private library search for one card with the named basic land subtype. CR 118.3 is the discarding
//! cost, CR 401.4 is the shuffle, CR 605.1a/605.3a-b (not applicable: this is not a mana ability),
//! and CR 602.2a-b/602.5a are activation and the summoning-sickness restriction (not applicable:
//! the source is a card in hand, not a permanent).
//!
//! Each member's printed rider is asserted separately from the typecycling action: vigilance, flying,
//! haste and the {B} regenerate activation. A definition that merged the rider into the cycling
//! ability, or swapped two subtypes, fails at least one assertion.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::AbilitySourceZone as ModelSourceZone;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, AbilitySourceZone, ActivateAbility, RuledCommand,
};

struct Case {
    id: &'static str,
    mana: ManaGift,
    type_line: &'static [&'static str],
    body: (u32, u32),
    /// The printed keyword rider, asserted on the resolved permanent.
    expected_keywords: &'static [tricerules_cards::Keyword],
    /// The land subtype as the definition prints it (`required_subtypes`).
    printed_subtype: &'static str,
    /// The hand-zone ability index; Twisted Abomination prints the battlefield regenerate first.
    hand_ability_index: u32,
    /// The library card that carries that subtype.
    library_card: &'static str,
}

/// One card of every basic land subtype the family uses, plus a nonbasic land. Each entry names the
/// land subtypes the card actually carries, because the typecycling search is a subtype search, not a
/// basic-land search: the pinned 2016-06-08 rule is "you can choose to find any card with the Swamp
/// land type, including nonbasic lands." Blood Crypt is a Swamp Mountain, so it is a legal Mountain
/// and a legal Swamp find.
const LIBRARY_LANDS: &[(&str, &[&str])] = &[
    ("plains", &["Plains"]),
    ("island", &["Island"]),
    ("swamp", &["Swamp"]),
    ("mountain", &["Mountain"]),
    ("forest", &["Forest"]),
    ("blood_crypt", &["Swamp", "Mountain"]),
];

fn cases() -> [Case; 4] {
    [
        Case {
            id: "noble_templar",
            mana: ManaGift {
                w: 1,
                c: 5,
                ..Default::default()
            },
            type_line: &["Creature", "Human", "Cleric", "Soldier"],
            body: (3, 6),
            expected_keywords: &[tricerules_cards::Keyword::Vigilance],
            printed_subtype: "Plains",
            hand_ability_index: 0,
            library_card: "plains",
        },
        Case {
            id: "shoreline_ranger",
            mana: ManaGift {
                u: 1,
                c: 5,
                ..Default::default()
            },
            type_line: &["Creature", "Bird", "Soldier", "Ranger"],
            body: (3, 4),
            expected_keywords: &[tricerules_cards::Keyword::Flying],
            printed_subtype: "Island",
            hand_ability_index: 0,
            library_card: "island",
        },
        Case {
            id: "furnace_host_charger",
            mana: ManaGift {
                r: 1,
                c: 5,
                ..Default::default()
            },
            type_line: &["Creature", "Phyrexian", "Giant"],
            body: (5, 5),
            expected_keywords: &[tricerules_cards::Keyword::Haste],
            printed_subtype: "Mountain",
            hand_ability_index: 0,
            library_card: "mountain",
        },
        Case {
            id: "twisted_abomination",
            mana: ManaGift {
                b: 1,
                c: 5,
                ..Default::default()
            },
            type_line: &["Creature", "Zombie", "Mutant"],
            body: (5, 3),
            expected_keywords: &[],
            printed_subtype: "Swamp",
            hand_ability_index: 1,
            library_card: "swamp",
        },
    ]
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("forest", &[]), deck_with("island", &[])]);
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

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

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

/// Put every land at the bottom of player 0's library and return the object ids.
fn seed_library(e: &mut GameEngine, player: usize) -> Vec<(&'static str, u32)> {
    LIBRARY_LANDS
        .iter()
        .map(|(card, _)| (*card, inject_library_card(e, player, card)))
        .collect()
}

fn land_id(ids: &[(&'static str, u32)], card: &str) -> u32 {
    ids.iter()
        .find(|(name, _)| *name == card)
        .map(|(_, id)| *id)
        .unwrap_or_else(|| panic!("{card}: seeded in the library"))
}

/// The seeded objects the subtype search must offer: every land that actually has the subtype.
fn expected_offers(ids: &[(&'static str, u32)], subtype: &str) -> Vec<u32> {
    LIBRARY_LANDS
        .iter()
        .filter(|(_, subtypes)| subtypes.contains(&subtype))
        .map(|(card, _)| {
            ids.iter()
                .find(|(name, _)| name == card)
                .map(|(_, id)| *id)
                .unwrap_or_else(|| panic!("{card}: seeded in the library"))
        })
        .collect()
}

#[test]
fn q110_typecycling_riders_cast_with_exact_printed_characteristics() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(110_010_000 + index as u64);
        give_mana(&mut e, 0, case.mana);
        inject_card_into_hand(&mut e, 0, case.id);
        let hand_slot = hand_index_for_card(&e, 0, case.id);
        let before = pool(&e, 0);
        semantic::accepted(&mut e, 0, &cast_spell(hand_slot, vec![]));
        let after = pool(&e, 0);
        assert_eq!(
            (
                before.0 - after.0,
                before.1 - after.1,
                before.2 - after.2,
                before.3 - after.3,
                before.4 - after.4,
                before.5 - after.5,
            ),
            (
                case.mana.w,
                case.mana.u,
                case.mana.b,
                case.mana.r,
                case.mana.g,
                case.mana.c
            ),
            "{}: the printed cost is debited exactly",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("{}: registered", case.id));
        let face = definition.primary_face();
        assert_eq!(face.types, case.type_line, "{}: printed type line", case.id);
        assert_eq!(
            (face.power, face.toughness),
            (Some(case.body.0 as i32), Some(case.body.1 as i32)),
            "{}: printed body",
            case.id
        );
    }
}

#[test]
fn q110_typecycling_riders_cycle_for_the_exact_subtype_and_never_draw() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(110_011_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, case.id);
        let lands = seed_library(&mut e, 0);
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 2,
                ..Default::default()
            },
        );
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let opponent_hand_before = e.state.players[1].hand.clone();
        let opponent_library_before = e.state.players[1].library.clone();

        e.apply_scenario_command(0, &hand_ability(&e, card, case.hand_ability_index))
            .unwrap_or_else(|error| panic!("{}: activate typecycling: {error:?}", case.id));
        // The discard is part of the cost, so it has already happened; the search waits.
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Graveyard,
            "{}: the card is discarded as a cost",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before - 1,
            "{}: only the discarded card left the hand",
            case.id
        );
        assert_eq!(
            pool(&e, 0),
            (0, 0, 0, 0, 0, 0),
            "{}: the printed {{2}} is debited exactly",
            case.id
        );
        e.apply_scenario_command(0, &pass())
            .expect("controller passes priority");
        let search = e
            .apply_scenario_command(1, &pass())
            .unwrap_or_else(|error| panic!("{}: opponent passes: {error:?}", case.id));
        let choice = find_resolution_choice(&search)
            .expect("the private library search is published as a resolution choice");
        let offered = expected_offers(&lands, case.printed_subtype);
        assert_eq!(
            choice.candidate_object_ids, offered,
            "{}: the search offers every card with the printed {} subtype",
            case.id, case.printed_subtype
        );
        assert_eq!(choice.min, 0, "{}: the search is optional", case.id);
        assert_eq!(choice.max, 1, "{}: one card is chosen", case.id);
        let expected = land_id(&lands, case.library_card);
        e.apply_scenario_command(0, &submit_resolution_choice(vec![expected]))
            .unwrap_or_else(|error| panic!("{}: choose the land: {error:?}", case.id));
        assert_eq!(
            e.state.objects[&expected].zone,
            Zone::Hand,
            "{}: the found land is revealed into hand",
            case.id
        );
        assert!(e.state.players[0].hand.contains(&expected), "{}", case.id);
        assert_eq!(
            e.state.players[0].library.len(),
            library_before - 1,
            "{}: exactly the found land left the library",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            hand_before,
            "{}: no card is drawn, so the hand is back to its original size",
            case.id
        );
        assert_eq!(
            e.state.players[1].hand, opponent_hand_before,
            "{}: the opponent's hand is untouched",
            case.id
        );
        assert_eq!(
            e.state.players[1].library, opponent_library_before,
            "{}: the opponent's library is untouched",
            case.id
        );
    }
}

#[test]
fn q110_typecycling_riders_reject_underfunded_and_stale_activations() {
    let case = &cases()[0];
    let mut e = engine(110_012_000);
    let card = inject_card_into_hand(&mut e, 0, case.id);
    // A missing definition would make both rejections trivially true; require the card to exist and
    // to expose exactly one hand-zone ability before the rejections mean anything.
    let definition = tricerules_cards::registry::global()
        .get(case.id)
        .unwrap_or_else(|| panic!("{}: registered", case.id));
    assert_eq!(
        definition
            .primary_face()
            .activated_abilities
            .iter()
            .filter(|ability| ability.source_zone == ModelSourceZone::Hand)
            .count(),
        1,
        "{}: the hand-zone activation under test exists",
        case.id
    );
    seed_library(&mut e, 0);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &hand_ability(&e, card, 0))
        .expect_err("one mana cannot pay the printed {2}");
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Hand,
        "a rejected activation leaves the card in hand"
    );
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 1),
        "a rejected activation spends nothing"
    );

    let stale = hand_ability(&e, card, 0);
    let mut stale = stale;
    let Some(Cmd::ActivateAbility(command)) = stale.cmd.as_mut() else {
        unreachable!()
    };
    command.expected_zone_change_generation = 99;
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &stale)
        .expect_err("a stale hand generation is rejected");
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(
        pool(&e, 0),
        (0, 0, 0, 0, 0, 3),
        "the stale activation spends nothing"
    );
}

#[test]
fn q110_typecycling_riders_decline_an_available_land() {
    // The pinned 2016-06-08 Swampcycling ruling: "You can also choose not to find a card, even if
    // there is a Swamp card in your library." This leg is the Twisted Abomination clause.
    let mut e = engine(110_013_000);
    let card = inject_card_into_hand(&mut e, 0, "twisted_abomination");
    let lands = seed_library(&mut e, 0);
    let swamp = land_id(&lands, "swamp");
    let hand_before = e.state.players[0].hand.len();
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &hand_ability(&e, card, 1))
        .expect("activate Swampcycling");
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Graveyard,
        "the cycling discard is a cost even when the search is declined"
    );
    e.apply_scenario_command(0, &pass())
        .expect("controller passes priority");
    let search = e
        .apply_scenario_command(1, &pass())
        .expect("opponent passes and opens the search");
    let choice = find_resolution_choice(&search).expect("library search");
    // One seeded card is Blood Crypt, a Swamp Mountain; the pinned "any card with the Swamp land
    // type, including nonbasic lands" clause requires it in the offer list too.
    let mut offered = choice.candidate_object_ids.clone();
    offered.sort_unstable();
    assert_eq!(
        offered,
        expected_offers(&lands, "Swamp"),
        "the offer list is every Swamp, basic or not"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![]))
        .expect("decline to find a card");
    for (card, id) in &lands {
        assert_eq!(
            e.state.objects[id].zone,
            Zone::Library,
            "{card}: a declined search moves no card"
        );
    }
    let hand_after = e.state.players[0].hand.len();
    assert!(
        !e.state.players[0].hand.contains(&swamp),
        "declining does not move the Swamp"
    );
    assert_eq!(
        hand_after,
        hand_before - 1,
        "no card is drawn: only the discarded source left the hand"
    );
}

#[test]
fn q110_typecycling_riders_keep_their_printed_riders_separate() {
    use tricerules_cards::Keyword;

    // The rider keywords are also observable on the resolved permanent, so a definition that only
    // carried the data would fail this half.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(110_015_000 + index as u64);
        give_mana(&mut e, 0, case.mana);
        inject_card_into_hand(&mut e, 0, case.id);
        let hand_slot = hand_index_for_card(&e, 0, case.id);
        semantic::accepted(&mut e, 0, &cast_spell(hand_slot, vec![]));
        resolve_entire_stack_two_player(&mut e);
        let permanent = e.state.players[0]
            .battlefield
            .iter()
            .copied()
            .find(|id| e.state.objects[id].card_id == case.id)
            .unwrap_or_else(|| panic!("{}: resolved to the battlefield", case.id));
        for keyword in case.expected_keywords {
            assert!(
                e.effective_has_keyword(permanent, *keyword),
                "{}: {} is printed on the resolved permanent",
                case.id,
                keyword.as_str()
            );
        }
    }

    // Noble Templar prints vigilance, Shoreline Ranger prints flying, Furnace Host Charger prints
    // haste, and Twisted Abomination prints the {B} regenerate activation instead of a keyword.
    let expected: [(&str, &[Keyword], bool); 4] = [
        ("noble_templar", &[Keyword::Vigilance], false),
        ("shoreline_ranger", &[Keyword::Flying], false),
        ("furnace_host_charger", &[Keyword::Haste], false),
        ("twisted_abomination", &[], true),
    ];
    for (id, keywords, has_regenerate) in expected {
        let definition = tricerules_cards::registry::global()
            .get(id)
            .unwrap_or_else(|| panic!("{id}: registered"));
        let face = definition.primary_face();
        assert_eq!(face.keywords, keywords, "{id}: printed keyword rider");
        let regenerate = face
            .activated_abilities
            .iter()
            .find(|ability| ability.source_zone != ModelSourceZone::Hand);
        match (has_regenerate, regenerate) {
            (true, Some(ability)) => {
                assert_eq!(ability.ability_id.as_str(), "activated_01", "{id}");
                assert!(matches!(
                    ability.effect.as_slice(),
                    [tricerules_cards::SpellEffectKind::Regenerate {
                        subject: tricerules_cards::primitives::EffectSubject::Source
                    }]
                ));
            }
            (true, None) => panic!("{id}: the printed regenerate activation is missing"),
            (false, Some(_)) => panic!("{id}: no battlefield activation is printed"),
            (false, None) => {}
        }
        // Exactly one hand-zone typecycling ability, at the printed cost and subtype.
        let hand_abilities: Vec<_> = face
            .activated_abilities
            .iter()
            .filter(|ability| ability.source_zone == ModelSourceZone::Hand)
            .collect();
        assert_eq!(
            hand_abilities.len(),
            1,
            "{id}: exactly one hand-zone typecycling"
        );
        let case = cases()
            .into_iter()
            .find(|case| case.id == id)
            .expect("case");
        assert!(matches!(
            hand_abilities[0].effect.as_slice(),
            [tricerules_cards::SpellEffectKind::SearchLibrary {
                filter: Some(filter),
                ..
            }] if filter.required_subtypes == [case.printed_subtype]
        ));
        assert_eq!(hand_abilities[0].costs.len(), 2, "{id}: mana plus discard");
    }

    // Twisted Abomination's two activations must stay index 0 = regenerate and index 1 = cycling,
    // because the hand-zone activation path names the index. Assert the order explicitly.
    let face = tricerules_cards::registry::global()
        .get("twisted_abomination")
        .expect("registered")
        .primary_face();
    assert_eq!(
        face.activated_abilities[0].source_zone,
        ModelSourceZone::Battlefield,
        "index 0 is the battlefield regenerate"
    );
    assert_eq!(
        face.activated_abilities[1].source_zone,
        ModelSourceZone::Hand,
        "index 1 is the hand-zone Swampcycling"
    );
}

#[test]
fn q110_typecycling_riders_battlefield_regenerate_pays_black_once() {
    // The Twisted Abomination clause end to end: the printed {B} activation is a battlefield
    // ability whose whole effect is Regenerate(Source), and it is not the typecycling index.
    let mut e = engine(110_014_000);
    let source = inject_creature_on_battlefield(&mut e, 0, "twisted_abomination");
    give_mana(
        &mut e,
        0,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let before = pool(&e, 0);
    apply_ability(&mut e, 0, source, 0, vec![])
        .unwrap_or_else(|error| panic!("activate the printed regenerate: {error:?}"));
    resolve_entire_stack_two_player(&mut e);
    let after = pool(&e, 0);
    assert_eq!(
        (before.2 - after.2, before.5 - after.5),
        (1, 0),
        "exactly one black mana is debited and no colourless mana is touched"
    );
    assert_eq!(
        e.state.objects[&source].regeneration_shields, 1,
        "the printed regenerate grants exactly one shield"
    );
}
