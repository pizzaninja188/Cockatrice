//! Actual-card scenarios for the queue-v104 "discard additional cost" cohort: Wild Guess, Waste
//! Away and Electric Revelation.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 118.8 and 601.2f-h: "As an additional cost to cast this spell, discard a card" is paid while
//! casting, before the spell is on the stack, so the cast is illegal with no card to discard.
//! CR 601.2b and 702.34a: an alternative cost replaces only the mana cost, so the flashback cast
//! still pays the printed additional cost. CR 702.34a: the card is exiled instead of going
//! anywhere else when the flashback spell leaves the stack. CR 115.1 fixes the single creature
//! target, CR 613.4c applies the printed -5/-5 in layer 7c, and CR 121.1 is the draw.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, CastMethod, CastSpell, CostSelection, RuledCommand,
};

use tricerules_proto::ruled::v1::cost_selection::Selection;

struct Case {
    id: &'static str,
    /// Printed mana cost as an exact pool gift.
    cost: ManaGift,
    /// Printed mana value.
    mana_value: u32,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "wild_guess",
            // {R}{R}
            cost: ManaGift {
                r: 2,
                ..Default::default()
            },
            mana_value: 2,
        },
        Case {
            id: "waste_away",
            // {4}{B}
            cost: ManaGift {
                b: 1,
                c: 4,
                ..Default::default()
            },
            mana_value: 5,
        },
        Case {
            id: "electric_revelation",
            // {2}{R}
            cost: ManaGift {
                r: 1,
                c: 2,
                ..Default::default()
            },
            mana_value: 3,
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
    let decks = Some(vec![deck_with("mountain", &[]), deck_with("forest", &[])]);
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

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let pool = &e.state.players[0].mana_pool.unrestricted();
    (
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    )
}

fn gift(cost: &ManaGift) -> ManaGift {
    *cost
}

/// The single printed discard additional cost is cost index 0; its receipt is a hand slot.
fn discard_hand_slot(slot: u32) -> Vec<CostSelection> {
    vec![CostSelection {
        cost_index: 0,
        selection: Some(Selection::HandIndex(slot)),
    }]
}

fn cast_with_discard(
    e: &mut GameEngine,
    case: &Case,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) {
    give_mana(e, 0, gift(&case.cost));
    inject_card_into_hand(e, 0, case.id);
    let card_slot = hand_index_for_card(e, 0, case.id);
    let fodder = inject_card_into_hand(e, 0, "grizzly_bears");
    let waste_slot = hand_index_for_card(e, 0, "grizzly_bears");
    semantic::accepted(
        e,
        0,
        &cast_spell_with_costs(card_slot, targets, discard_hand_slot(waste_slot as u32)),
    );
    assert_eq!(
        e.state.objects[&fodder].zone,
        Zone::Graveyard,
        "{}: the discarded card is in the graveyard before resolution",
        case.id
    );
    resolve_entire_stack_two_player(e);
}

#[test]
fn q104_discard_additional_canary_wild_guess_discards_then_draws_two() {
    // The simplest member: one printed additional cost and a symmetric draw. The discarded card
    // leaves hand as a cost and exactly two cards replace it, which a `Draw(count: 3)` or a
    // skipped cost both fail.
    let case = case("wild_guess");
    let mut e = engine(104_020_001);
    give_mana(&mut e, 0, gift(&case.cost));
    let slot = inject_card_into_hand(&mut e, 0, case.id);
    let card_slot = hand_index_for_card(&e, 0, case.id);
    let fodder = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let waste_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    // Seed two library cards so the printed draw has exact cards to find.
    let first = inject_library_card(&mut e, 0, "forest");
    let second = inject_library_card(&mut e, 0, "forest");
    e.state.players[0]
        .library
        .retain(|oid| *oid != first && *oid != second);
    e.state.players[0].library.push_front(second);
    e.state.players[0].library.push_front(first);
    let hand_before = e.state.players[0].hand.len();
    semantic::accepted(
        &mut e,
        0,
        &cast_spell_with_costs(card_slot, vec![], discard_hand_slot(waste_slot as u32)),
    );
    assert_eq!(
        e.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the discarded card is a cost paid before the spell resolves"
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "the printed two red mana is consumed"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before - 2,
        "the discarded card and the cast card both leave hand before resolution"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Graveyard,
        "the sorcery resolves into the graveyard"
    );
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "exactly two cards are drawn to replace the two that left hand"
    );
    assert!(
        e.state.players[0].hand.contains(&first) && e.state.players[0].hand.contains(&second),
        "the drawn cards are the top two library cards"
    );
}

#[test]
fn q104_discard_additional_canary_waste_away_shrinks_one_creature_by_the_printed_amount() {
    // The hardest payload: one mandatory creature target and the printed -5/-5. A 3/6 leaves exactly
    // a 0/1 body under the symmetric -5/-5 (a -4/-4 would leave 0/2 and a -2/-2 would leave 1/4),
    // and a 4/4 struck by the same card dies, so the amount and the lethality are both observable.
    let case = case("waste_away");
    let mut e = engine(104_020_002);
    let shrunk = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 6);
    let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 6, 6);
    cast_with_discard(&mut e, &case, target_object(shrunk));
    assert_eq!(
        e.state.objects[&shrunk].zone,
        Zone::Battlefield,
        "the 6-toughness target survives the printed -5/-5"
    );
    assert_eq!(
        (e.effective_power(shrunk), e.effective_toughness(shrunk)),
        (Some(0), Some(1)),
        "exactly the printed -5/-5 applies: 3/6 becomes 0/1"
    );
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "the un-targeted 6/6 is untouched"
    );
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(6), Some(6)),
        "the other creature keeps its printed body"
    );

    // A second cast on a 4/4 proves the same printed amount is lethal there (CR 704.5f).
    let dies = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    cast_with_discard(&mut e, &case, target_object(dies));
    assert_eq!(
        e.state.objects[&dies].zone,
        Zone::Graveyard,
        "the printed -5/-5 is lethal to a 4/4 (CR 704.5f)"
    );
    assert_eq!(
        (e.effective_power(shrunk), e.effective_toughness(shrunk)),
        (Some(0), Some(1)),
        "the earlier shrink is unchanged by the second cast"
    );
}

#[test]
fn q104_discard_additional_each_card_requires_the_printed_discard() {
    // CR 118.8/601.2h: the printed additional cost is mandatory, so a cast without it is illegal
    // and commits nothing. CR 601.2b: exactly one card is discarded, never two.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(104_021_000 + index as u64);
        give_mana(&mut e, 0, gift(&case.cost));
        let slot = inject_card_into_hand(&mut e, 0, case.id);
        let card_slot = hand_index_for_card(&e, 0, case.id);
        let fodder = inject_card_into_hand(&mut e, 0, "grizzly_bears");
        let waste_slot = hand_index_for_card(&e, 0, "grizzly_bears");
        let before_pool = pool(&e);
        let before_command_index = e.state.command_index;
        let before_hand = e.state.players[0].hand.len();

        // No additional-cost selection at all.
        assert!(
            e.apply_scenario_command(0, &cast_spell_with_costs(card_slot, vec![], vec![]),)
                .is_err(),
            "{}: the printed discard cost is mandatory",
            case.id
        );
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Hand,
            "{}: a rejected cast leaves the card in hand",
            case.id
        );
        assert_eq!(
            e.state.objects[&fodder].zone,
            Zone::Hand,
            "{}: a rejected cast discards nothing",
            case.id
        );
        assert_eq!(pool(&e), before_pool, "{}: no mana is spent", case.id);
        assert_eq!(
            e.state.command_index, before_command_index,
            "{}: a rejected cast does not advance the command position",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            before_hand,
            "{}: a rejected cast changes no hand size",
            case.id
        );

        // Two discard selections for one printed cost.
        assert!(
            e.apply_scenario_command(
                0,
                &cast_spell_with_costs(
                    card_slot,
                    vec![],
                    vec![
                        CostSelection {
                            cost_index: 0,
                            selection: Some(Selection::HandIndex(waste_slot as u32)),
                        },
                        CostSelection {
                            cost_index: 0,
                            selection: Some(Selection::HandIndex(card_slot as u32 + 1)),
                        },
                    ],
                ),
            )
            .is_err(),
            "{}: one printed cost selects exactly one card",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            before_hand,
            "{}: the duplicate selection commits nothing",
            case.id
        );
    }
}

#[test]
fn q104_discard_additional_the_spell_itself_cannot_pay_the_discard() {
    // The engine's additional-cost path rejects discarding the spell's own card as its cost, which
    // is the only way the printed "discard a card" could be mistaken for "discard this card". Wild
    // Guess has no other card in hand, so the cast must fail.
    for (index, case) in cases().into_iter().enumerate() {
        if case.id == "waste_away" {
            // Waste Away's printed creature target is required, so a cast with only the self-discard
            // selection would be rejected for a missing target rather than for the self-discard.
            // Its mandatory-discard path is covered by the cohort test; the self-discard rule is
            // exercised by the two targetless members.
            continue;
        }
        let mut e = engine(104_022_000 + index as u64);
        give_mana(&mut e, 0, gift(&case.cost));
        let _slot = inject_card_into_hand(&mut e, 0, case.id);
        // Remove every other hand card so the spell's own card is the only candidate.
        let others: Vec<u32> = e.state.players[0]
            .hand
            .iter()
            .copied()
            .filter(|oid| e.state.objects[oid].card_id != case.id)
            .collect();
        for oid in others {
            e.state.players[0].hand.retain(|held| *held != oid);
            e.state.players[0].library.push_front(oid);
        }
        let card_slot = hand_index_for_card(&e, 0, case.id);
        let card_oid = e.state.players[0].hand[card_slot];
        let before_pool = pool(&e);
        assert!(
            e.apply_scenario_command(
                0,
                &cast_spell_with_costs(card_slot, vec![], discard_hand_slot(card_slot as u32),),
            )
            .is_err(),
            "{}: a spell cannot discard itself as its additional cost",
            case.id
        );
        assert_eq!(
            pool(&e),
            before_pool,
            "{}: the rejected cast spends no mana",
            case.id
        );
        assert_eq!(
            e.state.players[0].hand[card_slot], card_oid,
            "{}: the same physical card stays in hand",
            case.id
        );
        assert_eq!(
            e.state.objects[&card_oid].zone,
            Zone::Hand,
            "{}: the spell's own card is still in hand",
            case.id
        );
    }
}

#[test]
fn q104_discard_additional_canary_electric_revelation_flashback_pays_the_discard_again() {
    // Pinned 2021-09-24: "If you cast Electric Revelation using flashback, you must still pay its
    // additional cost of discarding a card." CR 702.34a: flashback is an alternative cost, not a
    // free cast, and the same rule exiles the card instead of returning it to the graveyard.
    let case = case("electric_revelation");
    let mut e = engine(104_023_001);
    // First cast from hand pays the printed cost and the printed discard.
    let spell = inject_card_into_hand(&mut e, 0, case.id);
    cast_with_discard(&mut e, &case, vec![]);
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Graveyard,
        "the first cast resolves into the graveyard"
    );

    // Flashback from the graveyard requires the printed discard again.
    let generation = e.state.zone_change_generation[&spell];
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 3,
            ..Default::default()
        },
    );
    let _fodder = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let fodder_slot = hand_index_for_card(&e, 0, "grizzly_bears");
    let no_cost = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets: vec![],
            ..Default::default()
        })),
    };
    let before_pool = pool(&e);
    assert!(
        e.apply_scenario_command(0, &no_cost).is_err(),
        "the flashback cast still needs its printed additional cost"
    );
    assert_eq!(
        pool(&e),
        before_pool,
        "the rejected flashback spends no mana"
    );
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Graveyard,
        "the rejected flashback leaves the card in the graveyard"
    );

    // Pay it and require the card to exile itself.
    let discard = discard_hand_slot(fodder_slot as u32);
    let with_cost = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets: vec![],
            cost_selections: discard,
            ..Default::default()
        })),
    };
    let fodder = e.state.players[0].hand[fodder_slot];
    semantic::accepted(&mut e, 0, &with_cost);
    assert_eq!(
        e.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the flashback cast pays the printed discard"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Exile,
        "CR 702.34a exiles the flashback spell instead of the graveyard"
    );
    assert_eq!(
        e.state.objects[&fodder].zone,
        Zone::Graveyard,
        "the discarded card stays in the graveyard"
    );

    // The exiled physical spell cannot be flashback-cast again.
    let again = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(spell, generation)),
            targets: vec![],
            cost_selections: discard_hand_slot(0),
            ..Default::default()
        })),
    };
    assert!(
        e.apply_scenario_command(0, &again).is_err(),
        "the exiled spell cannot be cast from the graveyard"
    );
}

#[test]
fn q104_discard_additional_each_card_maps_the_printed_additional_cost() {
    let registry = tricerules_cards::registry::global();
    for case in cases() {
        let face = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id))
            .primary_face();
        assert_eq!(
            face.mana_cost.mana_value(),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
        assert_eq!(
            face.additional_costs,
            [tricerules_cards::primitives::AdditionalCost::DiscardCard],
            "{}: the printed discard is a flat mandatory additional cost, not an announced group",
            case.id
        );
        assert!(
            face.cast_cost_groups.is_empty(),
            "{}: no printed announced cast-cost group",
            case.id
        );
        // The printed line is the first line of Oracle text for all three cards.
        assert_eq!(
            face.additional_costs.len(),
            1,
            "{}: exactly one printed additional cost",
            case.id
        );
    }
}

#[test]
fn q104_discard_additional_payloads_are_the_printed_ones() {
    let registry = tricerules_cards::registry::global();
    let wild = registry
        .get("wild_guess")
        .expect("wild_guess")
        .primary_face();
    assert_eq!(
        wild.spell_effect,
        [tricerules_cards::primitives::SpellEffectKind::Draw {
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            count: tricerules_cards::primitives::Amount::Fixed(2)
        }],
        "Wild Guess prints exactly 'Draw two cards.'"
    );
    assert!(wild.targeting.is_none(), "Wild Guess takes no target");

    let waste = registry
        .get("waste_away")
        .expect("waste_away")
        .primary_face();
    assert_eq!(
        waste.spell_effect,
        [tricerules_cards::primitives::SpellEffectKind::PumpTarget {
            power: -5,
            toughness: -5,
            scale: None,
            subject: tricerules_cards::primitives::EffectSubject::default(),
        }],
        "Waste Away prints the asymmetric -5/-5"
    );
    let targeting = waste.targeting.as_ref().expect("the printed target");
    assert_eq!(targeting.groups.len(), 1);
    assert_eq!(
        (targeting.groups[0].min, targeting.groups[0].max),
        (1, 1),
        "exactly one mandatory creature target"
    );

    let electric = registry
        .get("electric_revelation")
        .expect("electric_revelation")
        .primary_face();
    assert_eq!(
        electric.spell_effect,
        [tricerules_cards::primitives::SpellEffectKind::Draw {
            who: tricerules_cards::primitives::PlayerRecipient::Controller,
            count: tricerules_cards::primitives::Amount::Fixed(2)
        }],
        "Electric Revelation prints exactly 'Draw two cards.'"
    );
    assert_eq!(
        electric.flashback_cost,
        Some(tricerules_cards::ManaCost::parse("{3}{R}").expect("printed cost")),
        "the printed flashback cost is exactly three generic and one red"
    );
    assert!(
        electric.targeting.is_none(),
        "Electric Revelation takes no target"
    );
}

#[test]
fn q104_discard_additional_wild_guess_and_electric_revelation_differ_only_by_flashback() {
    // The two draw-two members print identical cast text; the only difference is the face-level
    // flashback alternative cost. A future merge into one definition would lose one printed card.
    let registry = tricerules_cards::registry::global();
    let wild = registry
        .get("wild_guess")
        .expect("wild_guess")
        .primary_face();
    let electric = registry
        .get("electric_revelation")
        .expect("electric_revelation")
        .primary_face();
    assert_eq!(
        wild.additional_costs, electric.additional_costs,
        "both print the same additional cost"
    );
    assert_eq!(
        wild.spell_effect, electric.spell_effect,
        "both print the same resolution"
    );
    assert_eq!(wild.flashback_cost, None, "Wild Guess has no flashback");
    assert!(
        electric.flashback_cost.is_some(),
        "Electric Revelation prints flashback"
    );
    assert_eq!(wild.mana_cost.mana_value(), 2, "Wild Guess is mana value 2");
    assert_eq!(
        electric.mana_cost.mana_value(),
        3,
        "Electric Revelation is mana value 3"
    );
    assert_ne!(wild.name, electric.name, "distinct printed names");
}

#[test]
fn q104_discard_additional_waste_away_is_not_a_modal_or_program_spell() {
    // Guard the copied shape: Waste Away is one flat effect with one target group, not a modal
    // spell or an authored program.
    let face = tricerules_cards::registry::global()
        .get("waste_away")
        .expect("waste_away")
        .primary_face();
    assert!(face.modal_spell.is_none(), "no printed modes");
    assert!(face.spell_program.is_none(), "no authored program");
    assert_eq!(
        face.spell_effect.len(),
        1,
        "exactly one printed resolution effect"
    );
    assert!(
        face.activated_abilities.is_empty() && face.triggered_abilities.is_empty(),
        "no other printed ability"
    );
}

#[test]
fn q104_discard_additional_all_three_are_instants_or_sorceries_with_no_body() {
    let registry = tricerules_cards::registry::global();
    for case in cases() {
        let face = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id))
            .primary_face();
        assert!(
            face.types.iter().any(|t| t == "Instant" || t == "Sorcery"),
            "{}: a spell",
            case.id
        );
        assert_eq!(face.power, None, "{}: no printed power", case.id);
        assert_eq!(face.toughness, None, "{}: no printed toughness", case.id);
        assert!(
            face.keywords.is_empty(),
            "{}: no printed keyword other than the flashback cost field",
            case.id
        );
    }
    // Electric Revelation's printed Flashback is a face-level alternative cost, not a `Keyword`.
    let electric = registry
        .get("electric_revelation")
        .expect("electric_revelation")
        .primary_face();
    assert!(
        electric.keywords.is_empty(),
        "flashback is authored as `flashback_cost`, not a keyword variant"
    );
}
