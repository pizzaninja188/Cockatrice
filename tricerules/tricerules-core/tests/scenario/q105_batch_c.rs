//! Actual-card scenarios for the queue-v105 "payload then draw" cohort: Healing Hands, Recover,
//! Leave in the Dust, True Love's Kiss and Urborg Uprising.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 608.2c: a spell's instructions are followed in printed order, so the payload resolves before
//! the draw. CR 608.2b: a spell with a single target does not resolve at all if that target is
//! illegal, and "none of its effects happen" includes the draw (pinned Leave in the Dust 2017-02-09
//! and True Love's Kiss 2019-10-04). CR 115.1a/601.2c: the targeting group names the payload only,
//! and CR 121.1 makes the draw a card. CR 119.3 adds life; CR 701.13 exiles; CR 400.7 makes a
//! graveyard card that moves to hand a new object.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

/// One cohort member: printed id, mana value and cost gift, plus the printed payload shape.
struct Case {
    id: &'static str,
    /// Printed mana value.
    mana_value: u32,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
    payload: Payload,
    /// True when the printed timing is sorcery.
    sorcery: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Payload {
    /// Target player gains N life.
    GainsLife(u32),
    /// Return one target creature card from your graveyard to your hand.
    RecoverCreatureCard,
    /// Return up to two target creature cards from your graveyard to your hand.
    RecoverUpToTwoCreatureCards,
    /// Return target nonland permanent to its owner's hand.
    BounceNonlandPermanent,
    /// Exile target artifact or enchantment.
    ExileArtifactOrEnchantment,
}

fn cases() -> [Case; 5] {
    [
        Case {
            id: "healing_hands",
            // {2}{W}
            mana_value: 3,
            mana: ManaGift {
                w: 1,
                c: 2,
                ..Default::default()
            },
            payload: Payload::GainsLife(4),
            sorcery: true,
        },
        Case {
            id: "recover",
            // {2}{B}
            mana_value: 3,
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            payload: Payload::RecoverCreatureCard,
            sorcery: true,
        },
        Case {
            id: "leave_in_the_dust",
            // {3}{U}
            mana_value: 4,
            mana: ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
            payload: Payload::BounceNonlandPermanent,
            sorcery: false,
        },
        Case {
            id: "true_loves_kiss",
            // {2}{W}{W}
            mana_value: 4,
            mana: ManaGift {
                w: 2,
                c: 2,
                ..Default::default()
            },
            payload: Payload::ExileArtifactOrEnchantment,
            sorcery: false,
        },
        Case {
            id: "urborg_uprising",
            // {4}{B}
            mana_value: 5,
            mana: ManaGift {
                b: 1,
                c: 4,
                ..Default::default()
            },
            payload: Payload::RecoverUpToTwoCreatureCards,
            sorcery: true,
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

fn hand_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].hand.len()
}

fn library_size(e: &GameEngine, player: usize) -> usize {
    e.state.players[player].library.len()
}

/// Move an object from a player's hand to their graveyard, as a discard or mill would.
fn move_hand_card_to_graveyard(e: &mut GameEngine, player: usize, object: u32) {
    e.state.players[player]
        .hand
        .retain(|candidate| *candidate != object);
    e.state.players[player].graveyard.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

/// Inject the card and its printed mana, then report the hand and library sizes with the spell in
/// hand. Casting should leave the hand unchanged (spell leaves, draw arrives) and shrink the
/// library by one; a fizzled spell leaves both unchanged.
fn prepare_cast(e: &mut GameEngine, case: &Case) -> (usize, usize) {
    give_mana(e, 0, case.mana);
    inject_card_into_hand(e, 0, case.id);
    (hand_size(e, 0), library_size(e, 0))
}

fn cast_prepared(
    e: &mut GameEngine,
    case: &Case,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) {
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
}

#[test]
fn q105_payload_then_draw_canary_healing_hands_gains_four_then_draws() {
    // Simplest member: a target player gains the printed 4 life and then the caster draws. The
    // opponent is the target, so a "you gain" implementation cannot satisfy both assertions.
    let case = case("healing_hands");
    let mut e = engine(105_030_001);
    let caster_life = e.state.players[0].life;
    let opponent_life = e.state.players[1].life;
    let (hand_before, library_before) = prepare_cast(&mut e, &case);
    cast_prepared(&mut e, &case, target_player(1));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life,
        opponent_life + 4,
        "the printed target player gains exactly 4 life"
    );
    assert_eq!(
        e.state.players[0].life, caster_life,
        "the caster does not gain life from the printed payload"
    );
    assert_eq!(
        hand_size(&e, 0),
        hand_before,
        "the caster's hand is the same size: one spell left, one card drawn"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "exactly one card was drawn from the library"
    );
}

#[test]
fn q105_payload_then_draw_canary_true_loves_kiss_skips_the_draw_when_the_target_leaves() {
    // Hardest member: the pinned 2019-10-04 ruling. The chosen target is exiled with the whole
    // spell on the stack, so its only target is illegal at resolution; the spell does not resolve
    // and the draw does not happen.
    let case = case("true_loves_kiss");
    let mut e = engine(105_030_002);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let (hand_before, library_before) = prepare_cast(&mut e, &case);
    cast_prepared(&mut e, &case, target_object(artifact));
    assert_eq!(e.state.stack.len(), 1, "the spell waits on the stack");
    // Remove the chosen target while the spell is on the stack.
    move_permanent_to_graveyard(&mut e, 1, artifact);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Graveyard,
        "the target was removed by something other than this spell"
    );
    assert_eq!(
        hand_size(&e, 0),
        hand_before - 1,
        "no card was drawn, so the hand only lost the spell that left the stack"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before,
        "the library is untouched, so the draw did not happen"
    );
    assert!(e.state.stack.is_empty(), "the stack emptied");
}

#[test]
fn q105_payload_then_draw_each_member_performs_its_printed_payload() {
    // Every member's payload is exercised end to end. Each expectation is the printed value, not a
    // value read back from the definition.
    for (index, case) in cases().iter().enumerate() {
        let mut e = engine(105_030_100 + index as u64);
        // Capture the library size immediately before the cast, so the one-card draw is asserted
        // against the post-opening-hand library rather than a hardcoded fixture constant.
        prepare_cast(&mut e, case);
        let library_before = library_size(&e, 0);
        match case.payload {
            Payload::GainsLife(amount) => {
                let before = e.state.players[1].life;
                cast_prepared(&mut e, case, target_player(1));
                resolve_entire_stack_two_player(&mut e);
                assert_eq!(
                    e.state.players[1].life,
                    before + i32::try_from(amount).unwrap(),
                    "{}: target player gains the printed {amount}",
                    case.id
                );
            }
            Payload::RecoverCreatureCard => {
                // Put a real creature card in the caster's graveyard.
                let creature = inject_card_into_hand(&mut e, 0, "grizzly_bears");
                move_hand_card_to_graveyard(&mut e, 0, creature);
                assert_eq!(
                    e.state.objects[&creature].zone,
                    Zone::Graveyard,
                    "{}: fixture creature card is in the graveyard",
                    case.id
                );
                cast_prepared(&mut e, case, target_object(creature));
                resolve_entire_stack_two_player(&mut e);
                assert_eq!(
                    e.state.objects[&creature].zone,
                    Zone::Hand,
                    "{}: the printed target creature card returns to its owner's hand",
                    case.id
                );
                assert!(
                    e.state.players[0].hand.contains(&creature),
                    "{}: it returns to the caster's hand",
                    case.id
                );
            }
            Payload::RecoverUpToTwoCreatureCards => {
                let first = inject_card_into_hand(&mut e, 0, "grizzly_bears");
                let second = inject_card_into_hand(&mut e, 0, "grizzly_bears");
                move_hand_card_to_graveyard(&mut e, 0, first);
                move_hand_card_to_graveyard(&mut e, 0, second);
                let mut targets = target_object(first);
                targets.extend(target_object(second));
                cast_prepared(&mut e, case, targets);
                resolve_entire_stack_two_player(&mut e);
                assert_eq!(
                    e.state.objects[&first].zone,
                    Zone::Hand,
                    "{}: the first chosen card returns to hand",
                    case.id
                );
                assert_eq!(
                    e.state.objects[&second].zone,
                    Zone::Hand,
                    "{}: the second chosen card returns to hand",
                    case.id
                );
            }
            Payload::BounceNonlandPermanent => {
                let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
                cast_prepared(&mut e, case, target_object(enchantment));
                resolve_entire_stack_two_player(&mut e);
                assert_eq!(
                    e.state.objects[&enchantment].zone,
                    Zone::Hand,
                    "{}: the printed target nonland permanent returns to its owner's hand",
                    case.id
                );
                assert!(
                    e.state.players[1].hand.contains(&enchantment),
                    "{}: it returns to its owner's hand, not the caster's",
                    case.id
                );
            }
            Payload::ExileArtifactOrEnchantment => {
                let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
                cast_prepared(&mut e, case, target_object(artifact));
                resolve_entire_stack_two_player(&mut e);
                assert_eq!(
                    e.state.objects[&artifact].zone,
                    Zone::Exile,
                    "{}: the printed target is exiled (CR 701.13)",
                    case.id
                );
            }
        }
        // Every member draws exactly one card after its payload resolves.
        assert_eq!(
            library_size(&e, 0),
            library_before - 1,
            "{}: exactly one card was drawn",
            case.id
        );
    }
}

#[test]
fn q105_payload_then_draw_urborg_uprising_accepts_zero_or_one_target_and_still_draws() {
    // CR 115.1a: "up to two" allows zero targets. With no target the spell still resolves and
    // still draws, which distinguishes it from the single-target members.
    let case = case("urborg_uprising");
    let mut e = engine(105_030_200);
    let (hand_before, library_before) = prepare_cast(&mut e, &case);
    cast_prepared(&mut e, &case, vec![]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        hand_size(&e, 0),
        hand_before,
        "the cast plus the draw leaves the hand size unchanged"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "a zero-target cast still draws exactly one card"
    );
    assert!(
        e.state.players[1].graveyard.is_empty(),
        "no other player's graveyard was touched"
    );
}

#[test]
fn q105_payload_then_draw_recover_rejects_a_noncreature_graveyard_card() {
    // CR 115.1a: the target must be a creature card in a graveyard. An instant in the graveyard is
    // not a legal target, so the cast is rejected.
    let case = case("recover");
    let mut e = engine(105_030_300);
    let instant = inject_card_into_hand(&mut e, 0, "shock");
    move_hand_card_to_graveyard(&mut e, 0, instant);
    give_mana(&mut e, 0, case.mana);
    inject_card_into_hand(&mut e, 0, case.id);
    let slot = hand_index_for_card(&e, 0, case.id);
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(instant)))
            .is_err(),
        "an instant card is not a legal Recover target"
    );
    assert_eq!(
        e.state.objects[&instant].zone,
        Zone::Graveyard,
        "the rejected cast leaves the graveyard card alone"
    );
}

#[test]
fn q105_payload_then_draw_canary_leave_in_the_dust_skips_the_draw_when_the_target_leaves() {
    // The pinned 2017-02-09 ruling: a stale sole target means the spell does not resolve, so the
    // draw does not happen either. This is the member whose payload and draw are separated by an
    // intervening removal, and it is the same rule as True Love's Kiss.
    let case = case("leave_in_the_dust");
    let mut e = engine(105_030_201);
    let permanent = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let (hand_before, library_before) = prepare_cast(&mut e, &case);
    cast_prepared(&mut e, &case, target_object(permanent));
    assert_eq!(e.state.stack.len(), 1, "the spell waits on the stack");
    // The target leaves the battlefield while the spell is still on the stack.
    move_permanent_to_graveyard(&mut e, 1, permanent);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        hand_size(&e, 0),
        hand_before - 1,
        "no card was drawn, so the hand only lost the spell that left the stack"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before,
        "the library is untouched, so the draw did not happen"
    );
    assert!(e.state.stack.is_empty(), "the stack emptied");
}

#[test]
fn q105_payload_then_draw_leave_in_the_dust_rejects_a_land() {
    // CR 115.1a: the printed filter excludes lands, so a land is not a legal target.
    let case = case("leave_in_the_dust");
    let mut e = engine(105_030_400);
    let land = inject_permanent_on_battlefield(&mut e, 1, "forest");
    give_mana(&mut e, 0, case.mana);
    inject_card_into_hand(&mut e, 0, case.id);
    let slot = hand_index_for_card(&e, 0, case.id);
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, target_object(land)))
            .is_err(),
        "a land is not a legal Leave in the Dust target"
    );
    assert_eq!(
        e.state.objects[&land].zone,
        Zone::Battlefield,
        "the rejected cast leaves the land alone"
    );
}

#[test]
fn q105_payload_then_draw_both_effects_complete_with_distinct_objects() {
    // Both printed effects complete, and the two objects they move are distinct: the recovered
    // graveyard card and the drawn library card. This does NOT claim to observe which effect ran
    // first — Recover's two effects touch disjoint zones, so a reordering would leave this end state
    // identical. Printed order is pinned structurally at the definition level by
    // `q105_payload_then_draw_composition_is_payload_then_draw` (the draw is spell_effect[1]).
    let case = case("recover");
    let mut e = engine(105_030_500);
    let recovered = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    move_hand_card_to_graveyard(&mut e, 0, recovered);
    let top = e.state.players[0]
        .library
        .front()
        .copied()
        .expect("top card");
    let (_, library_before) = prepare_cast(&mut e, &case);
    cast_prepared(&mut e, &case, target_object(recovered));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&recovered].zone,
        Zone::Hand,
        "the payload moved the chosen graveyard card to hand"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 1,
        "the draw took exactly one card from the library"
    );
    assert!(
        e.state.players[0].hand.contains(&recovered),
        "the recovered object is one of the hand cards"
    );
    assert!(
        e.state.players[0].hand.contains(&top),
        "the drawn card is the library's top card"
    );
    assert_ne!(
        top, recovered,
        "the recovered graveyard card and the drawn library card are distinct objects"
    );
}

#[test]
fn q105_payload_then_draw_urborg_uprising_skips_the_draw_when_every_chosen_target_is_illegal() {
    // Pinned 2022-12-08: "If you chose at least one target and all targets are illegal as Urborg
    // Uprising tries to resolve, the spell won't resolve and you won't draw a card." This is the
    // optional-target case of the family's stale-target rule: choosing one target and losing it
    // suppresses the draw, unlike choosing none.
    let case = case("urborg_uprising");
    let mut e = engine(105_030_202);
    let chosen = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    move_hand_card_to_graveyard(&mut e, 0, chosen);
    let (hand_before, library_before) = prepare_cast(&mut e, &case);
    cast_prepared(&mut e, &case, target_object(chosen));
    assert_eq!(e.state.stack.len(), 1, "the spell waits on the stack");
    // Make the only chosen target stale: re-push through a zone-change generation bump. The card
    // stays in the graveyard, but its captured stack identity no longer matches, which is the
    // CR 400.7 new-object condition the pinned ruling names.
    move_permanent_to_graveyard(&mut e, 0, chosen);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        hand_size(&e, 0),
        hand_before - 1,
        "no card was drawn, so the hand only lost the spell"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before,
        "the library is untouched, so the draw did not happen"
    );
    assert_eq!(
        e.state.objects[&chosen].zone,
        Zone::Graveyard,
        "the spell did not return the removed card"
    );
    assert!(e.state.stack.is_empty(), "the stack emptied");
}

#[test]
fn q105_payload_then_draw_urborg_uprising_returns_its_chosen_target_of_two_available() {
    // The printed "up to two": choosing exactly one is legal, the spell resolves, and the draw
    // happens. This is the one-target path the zero-target canary cannot cover.
    let case = case("urborg_uprising");
    let mut e = engine(105_030_203);
    let first = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let second = inject_card_into_hand(&mut e, 0, "grizzly_bears");
    move_hand_card_to_graveyard(&mut e, 0, first);
    move_hand_card_to_graveyard(&mut e, 0, second);
    let (_, library_before) = prepare_cast(&mut e, &case);
    cast_prepared(&mut e, &case, target_object(first));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&first].zone,
        Zone::Hand,
        "the one chosen card returns to hand"
    );
    assert_eq!(
        e.state.objects[&second].zone,
        Zone::Graveyard,
        "the unchosen card stays in the graveyard"
    );
    assert_eq!(
        library_size(&e, 0),
        library_before - 1,
        "a legal one-target cast draws"
    );
}

#[test]
fn q105_payload_then_draw_each_member_has_its_printed_mana_value_and_timing() {
    // The printed mana value and card type are unchanged by the composition.
    for case in cases() {
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        let face = definition.primary_face();
        assert_eq!(
            face.mana_cost.mana_value(),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
        let is_sorcery = face.types.iter().any(|t| t == "Sorcery");
        assert_eq!(
            is_sorcery, case.sorcery,
            "{}: printed card type timing",
            case.id
        );
        assert_eq!(
            face.spell_effect.len(),
            2,
            "{}: exactly two printed effects (payload then draw)",
            case.id
        );
        assert!(
            matches!(
                face.spell_effect.last(),
                Some(tricerules_cards::primitives::SpellEffectKind::Draw { .. })
            ),
            "{}: the second printed effect is the draw",
            case.id
        );
        let targeting = face
            .targeting
            .as_ref()
            .unwrap_or_else(|| panic!("{}: the payload takes a target", case.id));
        assert_eq!(
            targeting.groups.len(),
            1,
            "{}: one targeting group",
            case.id
        );
        assert_eq!(
            targeting.groups[0].effect_indices,
            vec![0],
            "{}: the targeting group names only the payload effect",
            case.id
        );
    }
}
