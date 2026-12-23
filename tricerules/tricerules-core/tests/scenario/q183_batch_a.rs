//! Actual-card scenarios for the queue-v183 three-family batch.
//!
//! * `q183-01-token-creation-spells`: March of the Multitudes, Triplicate Spirits,
//!   Spectral Procession, Goblin Offensive, Secure the Wastes.
//! * `q183-02-x-damage-all-spells`: Corrosive Gale, Windstorm, Savage Twister, Starstorm.
//! * `q183-03-threaten-riders`: Turn Against, Mark of Mutiny, Traitorous Instinct, Lose Calm.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 107.3a-b (X is chosen as the spell is cast), 107.4e (monocolored hybrid mana), 107.4f
//! (Phyrexian mana), 111.1/111.10 (token creation), 115.1/601.2c (targets), 118.3 (costs),
//! 119.4 (Phyrexian life payment), 120.3 (damage), 122.1 (counters), 202.3b (stack mana value),
//! 302.6 (summoning sickness), 508.1d (attack restrictions), 509.1b (block restrictions),
//! 601.2f (total cost), 608.2b (stale targets), 611.2a/514.2 (until-end-of-turn expiry),
//! 702.9a (flying), 702.10 (haste), 702.111 (menace), 702.114 (devoid), 702.29a-b (cycling) and
//! 702.51a-c (convoke).
use super::helpers::{activate_first_from_hand, first_player_mana, mana_gift, stack_library_top};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::CounterKind;
use tricerules_cards::{Color, Keyword};
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    BlockPair, CastMethod, CastSpell, FlexPipPayment, ObjectPaymentContribution, ObjectPaymentKind,
    PaymentMana, PaymentSelection, RuledCommand, TargetRef,
};

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("island", &[]), deck_with("island", &[])]),
    )
}

fn object_ref(e: &GameEngine, oid: u32) -> rv1::CostObjectRef {
    rv1::CostObjectRef {
        object_id: oid,
        zone_change_generation: e
            .state
            .zone_change_generation
            .get(&oid)
            .copied()
            .unwrap_or(0),
    }
}

fn draft_convoke_x(
    e: &GameEngine,
    card: &str,
    contributions: &[(u32, ObjectPaymentKind)],
    mana: &ManaGift,
    x_value: u32,
) -> rv1::CastSpell {
    let hand = hand_index_for_card(e, 0, card);
    let hand_object = e.state.players[0].hand[hand];
    CastSpell {
        cast_method: CastMethod::Normal as i32,
        source: Some(hand_cast_source(hand)),
        x_value,
        payment: Some(PaymentSelection {
            waterbend: vec![],
            source: Some(object_ref(e, hand_object)),
            expected_state_revision: e.state.command_index,
            convoke: contributions
                .iter()
                .map(|&(oid, kind)| ObjectPaymentContribution {
                    object: Some(object_ref(e, oid)),
                    kind: kind as i32,
                })
                .collect(),
            mana: Some(PaymentMana {
                w: mana.w,
                u: mana.u,
                b: mana.b,
                r: mana.r,
                g: mana.g,
                c: mana.c,
            }),
        }),
        ..Default::default()
    }
}

fn cast_convoke_x(
    e: &mut GameEngine,
    card: &str,
    contributions: &[(u32, ObjectPaymentKind)],
    mana: &ManaGift,
    x_value: u32,
) {
    let cast = draft_convoke_x(e, card, contributions, mana, x_value);
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(cast)),
        },
    )
    .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
}

fn cast_with_x(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    x_value: u32,
    targets: Vec<TargetRef>,
) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell_x(slot, targets, x_value));
    card_oid
}

fn cast_with_x_flex(
    e: &mut GameEngine,
    card: &str,
    payment: ManaGift,
    x_value: u32,
    flex_payments: Vec<FlexPipPayment>,
) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    let command = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(hand_cast_source(slot)),
            x_value,
            flex_payments,
            ..Default::default()
        })),
    };
    semantic::accepted(e, 0, &command);
    card_oid
}

fn cast_targeted(e: &mut GameEngine, card: &str, payment: ManaGift, target: u32) -> u32 {
    let card_oid = inject_card_into_hand(e, 0, card);
    give_mana(e, 0, payment);
    let slot = hand_index_for_card(e, 0, card);
    semantic::accepted(e, 0, &cast_spell(slot, target_object(target)));
    card_oid
}

struct TokenSpec {
    token_id: &'static str,
    name: &'static str,
    types: &'static [&'static str],
    colors: &'static [Color],
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
}

const SPIRIT_TOKEN: TokenSpec = TokenSpec {
    token_id: "spirit_w_1_1_flying",
    name: "Spirit",
    types: &["Creature", "Spirit"],
    colors: &[Color::White],
    power: 1,
    toughness: 1,
    keywords: &[Keyword::Flying],
};

const SOLDIER_LIFELINK_TOKEN: TokenSpec = TokenSpec {
    token_id: "soldier_w_1_1_lifelink",
    name: "Soldier",
    types: &["Creature", "Soldier"],
    colors: &[Color::White],
    power: 1,
    toughness: 1,
    keywords: &[Keyword::Lifelink],
};

const GOBLIN_TOKEN: TokenSpec = TokenSpec {
    token_id: "goblin_r_1_1",
    name: "Goblin",
    types: &["Creature", "Goblin"],
    colors: &[Color::Red],
    power: 1,
    toughness: 1,
    keywords: &[],
};

const WARRIOR_TOKEN: TokenSpec = TokenSpec {
    token_id: "warrior_w_1_1",
    name: "Warrior",
    types: &["Creature", "Warrior"],
    colors: &[Color::White],
    power: 1,
    toughness: 1,
    keywords: &[],
};

fn assert_token_bodies(e: &GameEngine, player: usize, spec: &TokenSpec, count: usize) {
    let tokens = battlefield_token_oids(e, player, spec.token_id);
    assert_eq!(tokens.len(), count, "{}: token count", spec.token_id);
    assert!(
        battlefield_token_oids(e, 1 - player, spec.token_id).is_empty(),
        "{}: no opponent token",
        spec.token_id
    );
    for token in tokens {
        let characteristics = e.characteristics(token).expect("token characteristics");
        assert_eq!(characteristics.names, vec![spec.name.to_string()]);
        assert_eq!(
            characteristics.types,
            spec.types
                .iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>()
        );
        assert_eq!(characteristics.colors, spec.colors.to_vec());
        assert_eq!(characteristics.power, Some(spec.power));
        assert_eq!(characteristics.toughness, Some(spec.toughness));
        assert_eq!(characteristics.keywords, spec.keywords.to_vec());
        assert_eq!(e.state.objects[&token].card_id, spec.token_id);
        assert_eq!(
            (
                e.state.objects[&token].owner,
                e.state.objects[&token].controller
            ),
            (0, 0)
        );
        assert_eq!(e.state.objects[&token].zone, Zone::Battlefield);
        assert!(!e.state.objects[&token].tapped);
    }
}

// ============================================================================
// q183-01-token-creation-spells
// ============================================================================

/// Simplest family canary: Spectral Procession is a single fixed token-creation line whose
/// monocolored hybrid cost can be paid with three white mana; it creates exactly three 1/1 white
/// Spirit tokens with flying and leaves every other zone untouched.
#[test]
fn q183_canary_token_creation_simplest_spectral_procession() {
    let mut e = engine(183_010_001);
    let card = inject_card_into_hand(&mut e, 0, "spectral_procession");
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opp_hand = e.state.players[1].hand.clone();
    let opp_library = e.state.players[1].library.clone();
    give_mana(&mut e, 0, mana_gift(3, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "spectral_procession");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    let spell = e.state.stack.last().expect("Spectral Procession").id;
    let characteristics = e.characteristics(spell).expect("stack characteristics");
    assert_eq!(characteristics.mana_value, 6, "printed mana value is 6");
    assert_eq!(
        characteristics.colors,
        vec![Color::White],
        "a monocolored hybrid card is white regardless of payment (2008-05-01 ruling)"
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{2/W}}x3 cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_token_bodies(&e, 0, &SPIRIT_TOKEN, 3);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].hand.len(), hand_before - 1);
    assert_eq!(e.state.players[0].library.len(), library_before);
    assert_eq!(e.state.players[1].hand, opp_hand);
    assert_eq!(e.state.players[1].library, opp_library);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
}

/// Hardest family canary: March of the Multitudes announces X=2, convokes two summoning-sick
/// creatures to pay the two generic symbols, pays {G}{W}{W} from the pool, and creates exactly
/// two 1/1 white Soldier tokens with lifelink.
#[test]
fn q183_canary_token_creation_hardest_march_of_the_multitudes() {
    let mut e = engine(183_010_002);
    let card = inject_card_into_hand(&mut e, 0, "march_of_the_multitudes");
    let mut convoked = vec![];
    for _ in 0..2 {
        let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        e.state
            .objects
            .get_mut(&creature)
            .expect("convoke outlet")
            .summoning_sick = true;
        convoked.push((creature, ObjectPaymentKind::Generic));
    }
    let payment = mana_gift(2, 0, 0, 0, 1, 0);
    give_mana(&mut e, 0, payment);
    cast_convoke_x(&mut e, "march_of_the_multitudes", &convoked, &payment, 2);
    let spell = e.state.stack.last().expect("March of the Multitudes").id;
    assert_eq!(e.state.stack.last().unwrap().chosen_x, 2);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{G}}{{W}}{{W}}"
    );
    assert!(
        convoked.iter().all(|(oid, _)| e.state.objects[oid].tapped),
        "convoke tapped both outlets"
    );
    let _ = spell;
    resolve_entire_stack_two_player(&mut e);
    assert_token_bodies(&e, 0, &SOLDIER_LIFELINK_TOKEN, 2);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
    assert!(e.state.stack.is_empty());
}

#[test]
fn q183_token_creation_cards_cast_at_exact_costs_and_create_exact_tokens() {
    // March of the Multitudes: X=2 via two generic convoke outlets, paying {G}{W}{W}.
    {
        let mut e = engine(183_011_001);
        inject_card_into_hand(&mut e, 0, "march_of_the_multitudes");
        let outlets = [
            (
                inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2),
                ObjectPaymentKind::Generic,
            ),
            (
                inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2),
                ObjectPaymentKind::Generic,
            ),
        ];
        let payment = mana_gift(2, 0, 0, 0, 1, 0);
        give_mana(&mut e, 0, payment);
        cast_convoke_x(&mut e, "march_of_the_multitudes", &outlets, &payment, 2);
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_token_bodies(&e, 0, &SOLDIER_LIFELINK_TOKEN, 2);
        assert!(e.state.stack.is_empty());
    }
    // Triplicate Spirits: six printed symbols, four generic convoked, {W}{W} paid.
    {
        let mut e = engine(183_011_002);
        inject_card_into_hand(&mut e, 0, "triplicate_spirits");
        let mut outlets = vec![];
        for _ in 0..4 {
            let oid = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
            e.state.objects.get_mut(&oid).unwrap().summoning_sick = true;
            outlets.push((oid, ObjectPaymentKind::Generic));
        }
        let payment = mana_gift(2, 0, 0, 0, 0, 0);
        give_mana(&mut e, 0, payment);
        cast_convoke_x(&mut e, "triplicate_spirits", &outlets, &payment, 0);
        let spell = e.state.stack.last().expect("Triplicate Spirits").id;
        assert_eq!(
            e.characteristics(spell).map(|value| value.mana_value),
            Some(6)
        );
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_token_bodies(&e, 0, &SPIRIT_TOKEN, 3);
        assert!(
            outlets.iter().all(|(oid, _)| e.state.objects[oid].tapped),
            "summoning-sick creatures may pay convoke (2024-01-12 ruling)"
        );
    }
    // Spectral Procession: {2/W}x3 paid entirely with white.
    {
        let mut e = engine(183_011_003);
        inject_card_into_hand(&mut e, 0, "spectral_procession");
        give_mana(&mut e, 0, mana_gift(3, 0, 0, 0, 0, 0));
        let slot = hand_index_for_card(&e, 0, "spectral_procession");
        semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_token_bodies(&e, 0, &SPIRIT_TOKEN, 3);
    }
    // Goblin Offensive: X=3 with {X}{1}{R}{R} paid as four generic + two red.
    {
        let mut e = engine(183_011_004);
        let card = cast_with_x(
            &mut e,
            "goblin_offensive",
            mana_gift(0, 0, 0, 2, 0, 4),
            3,
            vec![],
        );
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_token_bodies(&e, 0, &GOBLIN_TOKEN, 3);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    }
    // Secure the Wastes: X=2 with {X}{W} paid as two generic + one white.
    {
        let mut e = engine(183_011_005);
        let card = cast_with_x(
            &mut e,
            "secure_the_wastes",
            mana_gift(1, 0, 0, 0, 0, 2),
            2,
            vec![],
        );
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_token_bodies(&e, 0, &WARRIOR_TOKEN, 2);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    }
}

#[test]
fn q183_spectral_procession_accepts_every_printed_hybrid_payment_choice() {
    for (index, payment) in [
        mana_gift(3, 0, 0, 0, 0, 0),
        mana_gift(1, 0, 0, 0, 0, 4),
        mana_gift(2, 0, 0, 0, 0, 2),
        mana_gift(0, 0, 0, 0, 0, 6),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(183_012_000 + index as u64);
        inject_card_into_hand(&mut e, 0, "spectral_procession");
        give_mana(&mut e, 0, payment);
        let slot = hand_index_for_card(&e, 0, "spectral_procession");
        // Each {2/W} chooses either {W} or {2}; the four printed splits are W W W,
        // W + 2 + 2, 2 + W + W, and 2 + 2 + 2.
        semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
        let spell = e.state.stack.last().expect("Spectral Procession").id;
        let characteristics = e.characteristics(spell).expect("stack characteristics");
        assert_eq!(
            characteristics.colors,
            vec![Color::White],
            "monocolored hybrid is white regardless of payment (2008-05-01 ruling)"
        );
        assert_eq!(
            characteristics.mana_value, 6,
            "monocolored hybrid mana value is 6 regardless of payment (2008-05-01 ruling)"
        );
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_token_bodies(&e, 0, &SPIRIT_TOKEN, 3);
    }
}

#[test]
fn q183_march_and_triplicate_convoke_colored_pips_and_multicolor_choice() {
    // March X=0 costs {G}{W}{W}: three creatures convoke the three colored pips with zero mana.
    // The multicolor creature pays one chosen color (white) under the 2024-01-12 ruling.
    {
        let mut e = engine(183_013_001);
        inject_card_into_hand(&mut e, 0, "march_of_the_multitudes");
        let green = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let white = inject_creature_with_stats(&mut e, 0, "serra_angel", 4, 4);
        let multicolor = inject_creature_with_stats(&mut e, 0, "azorius_first-wing", 2, 2);
        let outlets = [
            (green, ObjectPaymentKind::Green),
            (white, ObjectPaymentKind::White),
            (multicolor, ObjectPaymentKind::White),
        ];
        cast_convoke_x(
            &mut e,
            "march_of_the_multitudes",
            &outlets,
            &ManaGift::default(),
            0,
        );
        assert!(
            outlets.iter().all(|(oid, _)| e.state.objects[oid].tapped),
            "all three colored pips were convoked"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            battlefield_token_oids(&e, 0, SOLDIER_LIFELINK_TOKEN.token_id).len(),
            0,
            "X=0 creates no Soldier tokens"
        );
    }
    // March X=1 costs {1}{G}{W}{W}: four outlets pay one generic and three colored pips with the
    // multicolor creature paying the generic symbol.
    {
        let mut e = engine(183_013_002);
        inject_card_into_hand(&mut e, 0, "march_of_the_multitudes");
        let green = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let white_a = inject_creature_with_stats(&mut e, 0, "serra_angel", 4, 4);
        let white_b = inject_creature_with_stats(&mut e, 0, "healer_of_the_pride", 2, 2);
        let multicolor = inject_creature_with_stats(&mut e, 0, "azorius_first-wing", 2, 2);
        let outlets = [
            (green, ObjectPaymentKind::Green),
            (white_a, ObjectPaymentKind::White),
            (white_b, ObjectPaymentKind::White),
            (multicolor, ObjectPaymentKind::Generic),
        ];
        cast_convoke_x(
            &mut e,
            "march_of_the_multitudes",
            &outlets,
            &ManaGift::default(),
            1,
        );
        resolve_entire_stack_two_player(&mut e);
        assert_token_bodies(&e, 0, &SOLDIER_LIFELINK_TOKEN, 1);
    }
    // Triplicate Spirits {4}{W}{W}: the four generic symbols are convoked and the two white
    // pips are paid from the pool; a white pip cannot be replaced by a generic contribution.
    {
        let mut e = engine(183_013_003);
        inject_card_into_hand(&mut e, 0, "triplicate_spirits");
        let mut outlets = vec![];
        for _ in 0..4 {
            outlets.push((
                inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2),
                ObjectPaymentKind::Generic,
            ));
        }
        let payment = mana_gift(2, 0, 0, 0, 0, 0);
        give_mana(&mut e, 0, payment);
        cast_convoke_x(&mut e, "triplicate_spirits", &outlets, &payment, 0);
        resolve_entire_stack_two_player(&mut e);
        assert_token_bodies(&e, 0, &SPIRIT_TOKEN, 3);

        let mut rejected = engine(183_013_004);
        inject_card_into_hand(&mut rejected, 0, "triplicate_spirits");
        let mut six_generic = vec![];
        for _ in 0..6 {
            six_generic.push((
                inject_creature_with_stats(&mut rejected, 0, "grizzly_bears", 2, 2),
                ObjectPaymentKind::Generic,
            ));
        }
        let cast = draft_convoke_x(
            &rejected,
            "triplicate_spirits",
            &six_generic,
            &ManaGift::default(),
            0,
        );
        let error = rejected
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::CastSpell(cast)),
                },
            )
            .expect_err("generic convoke cannot pay the two white pips (CR 702.51a)");
        assert!(error.to_string().contains("payment"), "{error}");
        assert!(
            six_generic
                .iter()
                .all(|(oid, _)| !rejected.state.objects[oid].tapped),
            "a rejected cast consumes no outlet"
        );
        assert!(battlefield_token_oids(&rejected, 0, SPIRIT_TOKEN.token_id).is_empty());
    }
}

#[test]
fn q183_token_creation_cards_create_no_tokens_for_x_zero() {
    // March X=0 still pays {G}{W}{W} and creates zero Soldiers.
    {
        let mut e = engine(183_014_001);
        inject_card_into_hand(&mut e, 0, "march_of_the_multitudes");
        give_mana(&mut e, 0, mana_gift(2, 0, 0, 0, 1, 0));
        let slot = hand_index_for_card(&e, 0, "march_of_the_multitudes");
        semantic::accepted(&mut e, 0, &cast_spell_x(slot, vec![], 0));
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            battlefield_token_oids(&e, 0, SOLDIER_LIFELINK_TOKEN.token_id).len(),
            0
        );
        assert!(battlefield_token_oids(&e, 0, SPIRIT_TOKEN.token_id).is_empty());
    }
    // Goblin Offensive X=0 still pays {1}{R}{R} and creates zero Goblins.
    {
        let mut e = engine(183_014_002);
        inject_card_into_hand(&mut e, 0, "goblin_offensive");
        give_mana(&mut e, 0, mana_gift(0, 0, 0, 2, 0, 1));
        let slot = hand_index_for_card(&e, 0, "goblin_offensive");
        semantic::accepted(&mut e, 0, &cast_spell_x(slot, vec![], 0));
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            battlefield_token_oids(&e, 0, GOBLIN_TOKEN.token_id).len(),
            0
        );
    }
    // Secure the Wastes X=0 still pays {W} and creates zero Warriors.
    {
        let mut e = engine(183_014_003);
        inject_card_into_hand(&mut e, 0, "secure_the_wastes");
        give_mana(&mut e, 0, mana_gift(1, 0, 0, 0, 0, 0));
        let slot = hand_index_for_card(&e, 0, "secure_the_wastes");
        semantic::accepted(&mut e, 0, &cast_spell_x(slot, vec![], 0));
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            battlefield_token_oids(&e, 0, WARRIOR_TOKEN.token_id).len(),
            0
        );
    }
}

#[test]
fn q183_token_creation_cards_reject_underfunded_casts_atomically() {
    // Spectral Procession: only two white mana cannot pay three {2/W} symbols.
    {
        let mut e = engine(183_015_001);
        let card = inject_card_into_hand(&mut e, 0, "spectral_procession");
        give_mana(&mut e, 0, mana_gift(2, 0, 0, 0, 0, 0));
        let before = first_player_mana(&e);
        let slot = hand_index_for_card(&e, 0, "spectral_procession");
        assert!(e
            .apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err());
        assert_eq!(first_player_mana(&e), before);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(battlefield_token_oids(&e, 0, SPIRIT_TOKEN.token_id).is_empty());
        assert!(e.state.stack.is_empty());
    }
    // Goblin Offensive: four mana cannot pay {X}{1}{R}{R} with X=2.
    {
        let mut e = engine(183_015_002);
        let card = inject_card_into_hand(&mut e, 0, "goblin_offensive");
        give_mana(&mut e, 0, mana_gift(0, 0, 0, 2, 0, 2));
        let before = first_player_mana(&e);
        let slot = hand_index_for_card(&e, 0, "goblin_offensive");
        assert!(e
            .apply_scenario_command(0, &cast_spell_x(slot, vec![], 2))
            .is_err());
        assert_eq!(first_player_mana(&e), before);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(battlefield_token_oids(&e, 0, GOBLIN_TOKEN.token_id).is_empty());
    }
    // Secure the Wastes: two colorless mana cannot pay the required {W}.
    {
        let mut e = engine(183_015_003);
        let card = inject_card_into_hand(&mut e, 0, "secure_the_wastes");
        give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 2));
        let before = first_player_mana(&e);
        let slot = hand_index_for_card(&e, 0, "secure_the_wastes");
        assert!(e
            .apply_scenario_command(0, &cast_spell_x(slot, vec![], 1))
            .is_err());
        assert_eq!(first_player_mana(&e), before);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(battlefield_token_oids(&e, 0, WARRIOR_TOKEN.token_id).is_empty());
    }
    // Triplicate Spirits: four convoke outlets cannot pay the two white pips with no mana.
    {
        let mut e = engine(183_015_004);
        let card = inject_card_into_hand(&mut e, 0, "triplicate_spirits");
        let mut outlets = vec![];
        for _ in 0..4 {
            outlets.push((
                inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2),
                ObjectPaymentKind::Generic,
            ));
        }
        let cast = draft_convoke_x(&e, "triplicate_spirits", &outlets, &ManaGift::default(), 0);
        assert!(e
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::CastSpell(cast))
                }
            )
            .is_err());
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(outlets.iter().all(|(oid, _)| !e.state.objects[oid].tapped));
        assert!(battlefield_token_oids(&e, 0, SPIRIT_TOKEN.token_id).is_empty());
    }
    // March of the Multitudes: two convoke outlets plus one green and one white mana cannot pay
    // the required {X}{G}{W}{W} with X=2 (one white pip is short).
    {
        let mut e = engine(183_015_005);
        let card = inject_card_into_hand(&mut e, 0, "march_of_the_multitudes");
        let mut outlets = vec![];
        for _ in 0..2 {
            outlets.push((
                inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2),
                ObjectPaymentKind::Generic,
            ));
        }
        let payment = mana_gift(1, 0, 0, 0, 1, 0);
        give_mana(&mut e, 0, payment);
        let before = first_player_mana(&e);
        let cast = draft_convoke_x(&e, "march_of_the_multitudes", &outlets, &payment, 2);
        assert!(e
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::CastSpell(cast))
                }
            )
            .is_err());
        assert_eq!(first_player_mana(&e), before);
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(outlets.iter().all(|(oid, _)| !e.state.objects[oid].tapped));
        assert!(battlefield_token_oids(&e, 0, SOLDIER_LIFELINK_TOKEN.token_id).is_empty());
    }
}

// ============================================================================
// q183-02-x-damage-all-spells
// ============================================================================

/// Simplest family canary: Savage Twister's printed scope is every creature (both controllers);
/// with X=2 a 2/2 dies, a 4/4 survives with 2 damage, and players/life/zones are untouched.
#[test]
fn q183_canary_x_damage_simplest_savage_twister() {
    let mut e = engine(183_020_001);
    let own_small = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let own_big = inject_creature_with_stats(&mut e, 0, "serra_angel", 4, 4);
    let opp_big = inject_creature_with_stats(&mut e, 1, "silvercoat_lion", 3, 3);
    let card = cast_with_x(
        &mut e,
        "savage_twister",
        mana_gift(0, 0, 0, 1, 1, 2),
        2,
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{R}}{{G}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_small].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_small].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_big].damage, 2);
    assert_eq!(e.state.objects[&opp_big].damage, 2);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    assert!(e.state.stack.is_empty());
    end_active_turn(&mut e, 0);
    assert_eq!(
        e.state.objects[&own_big].damage, 0,
        "damage clears during cleanup (CR 514.2)"
    );
    assert_eq!(e.state.objects[&own_big].zone, Zone::Battlefield);
}

/// Hardest family canary: Corrosive Gale is paid with green mana and hits only flying creatures
/// (both controllers) for X=2, leaving nonflyers and players untouched.
#[test]
fn q183_canary_x_damage_hardest_corrosive_gale() {
    let mut e = engine(183_020_002);
    let own_flyer = inject_creature_with_stats(&mut e, 0, "storm_crow", 1, 2);
    let opp_flyer = inject_creature_with_stats(&mut e, 1, "wind_drake", 2, 2);
    let own_ground = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opp_ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let card = cast_with_x(
        &mut e,
        "corrosive_gale",
        mana_gift(0, 0, 0, 0, 1, 2),
        2,
        vec![],
    );
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{G/P}} via green"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_flyer].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&opp_flyer].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&own_ground].damage, 0);
    assert_eq!(e.state.objects[&opp_ground].damage, 0);
    assert_eq!(e.state.objects[&own_ground].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opp_ground].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
}

#[test]
fn q183_x_damage_all_cards_damage_only_their_printed_scope() {
    // Windstorm X=2: only flying creatures, same powered scope as Corrosive Gale.
    {
        let mut e = engine(183_021_001);
        let flying_survivor = inject_creature_with_stats(&mut e, 0, "storm_crow", 1, 4);
        let flying_dead = inject_creature_with_stats(&mut e, 1, "wind_drake", 2, 2);
        let ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card = cast_with_x(&mut e, "windstorm", mana_gift(0, 0, 0, 0, 1, 2), 2, vec![]);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "exact {{2}}{{G}}"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&flying_survivor].damage, 2);
        assert_eq!(e.state.objects[&flying_dead].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&ground].damage, 0);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
    }
    // Savage Twister X=1: every creature takes 1; a 1/1 dies and a 2/2 survives with 1 damage.
    {
        let mut e = engine(183_021_002);
        let one_one = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 1, 1);
        let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card = cast_with_x(
            &mut e,
            "savage_twister",
            mana_gift(0, 0, 0, 1, 1, 1),
            1,
            vec![],
        );
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "exact {{1}}{{R}}{{G}}"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&one_one].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&bear].damage, 1);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    }
    // Starstorm X=3: every creature takes 3; a 4/4 survives with 3 damage and a 2/2 dies.
    {
        let mut e = engine(183_021_003);
        let big = inject_creature_with_stats(&mut e, 0, "serra_angel", 4, 4);
        let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card = cast_with_x(&mut e, "starstorm", mana_gift(0, 0, 0, 2, 0, 3), 3, vec![]);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "exact {{3}}{{R}}{{R}}"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&big].damage, 3);
        assert_eq!(e.state.objects[&big].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&small].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    }
    // Corrosive Gale X=2: both controllers' flying creatures are hit; a 1/4 survives with 2
    // damage, a 2/2 dies, and nonflyers, players and life totals are untouched.
    {
        let mut e = engine(183_021_004);
        let flying_survivor = inject_creature_with_stats(&mut e, 0, "storm_crow", 1, 4);
        let flying_dead = inject_creature_with_stats(&mut e, 1, "wind_drake", 2, 2);
        let ground_own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let ground_opp = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let card = cast_with_x(
            &mut e,
            "corrosive_gale",
            mana_gift(0, 0, 0, 0, 1, 2),
            2,
            vec![],
        );
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "exact {{2}}{{G/P}} via green"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&flying_survivor].damage, 2);
        assert_eq!(e.state.objects[&flying_survivor].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&flying_dead].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&ground_own].damage, 0);
        assert_eq!(e.state.objects[&ground_opp].damage, 0);
        assert_eq!(e.state.objects[&ground_own].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&ground_opp].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
    }
}

#[test]
fn q183_x_damage_all_cards_treat_x_zero_as_zero_damage() {
    for (index, (card, payment)) in [
        ("corrosive_gale", mana_gift(0, 0, 0, 0, 1, 0)),
        ("windstorm", mana_gift(0, 0, 0, 0, 1, 0)),
        ("savage_twister", mana_gift(0, 0, 0, 1, 1, 0)),
        ("starstorm", mana_gift(0, 0, 0, 2, 0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(183_022_000 + index as u64);
        let flyer = inject_creature_with_stats(&mut e, 0, "storm_crow", 1, 1);
        let ground = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let cast = cast_with_x(&mut e, card, payment, 0, vec![]);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "{card}: exact printed cost"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&flyer].damage, 0, "{card}: X=0");
        assert_eq!(e.state.objects[&ground].damage, 0, "{card}: X=0");
        assert_eq!(e.state.objects[&flyer].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&ground].zone, Zone::Battlefield);
        assert_eq!(e.state.objects[&cast].zone, Zone::Graveyard);
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 20);
    }
}

#[test]
fn q183_corrosive_gale_pays_phyrexian_with_green_or_two_life_and_rejects_at_one_life() {
    // Life payment branch: {X}{G/P} with X=1 costs {1} plus 2 life.
    {
        let mut e = engine(183_023_001);
        let flyer = inject_creature_with_stats(&mut e, 1, "storm_crow", 1, 1);
        let life_before = e.state.players[0].life;
        let card = cast_with_x_flex(
            &mut e,
            "corrosive_gale",
            mana_gift(0, 0, 0, 0, 0, 1),
            1,
            vec![FlexPipPayment {
                pip_index: 1,
                pay_life: true,
                mana_color: 0,
            }],
        );
        let spell = e.state.stack.last().expect("Corrosive Gale").id;
        assert_eq!(
            e.characteristics(spell)
                .expect("stack characteristics")
                .colors,
            vec![Color::Green],
            "a Phyrexian symbol makes the card green even when paid with life"
        );
        assert_eq!(e.state.players[0].life, life_before - 2);
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&flyer].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert_eq!(e.state.players[0].life, life_before - 2);
    }
    // At 1 life the life branch is rejected and the green branch remains legal.
    {
        let mut e = engine(183_023_002);
        e.state.players[0].life = 1;
        let flyer = inject_creature_with_stats(&mut e, 1, "storm_crow", 1, 1);
        let card = inject_card_into_hand(&mut e, 0, "corrosive_gale");
        give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 1));
        let slot = hand_index_for_card(&e, 0, "corrosive_gale");
        let before = first_player_mana(&e);
        let rejected = RuledCommand {
            cmd: Some(Cmd::CastSpell(CastSpell {
                cast_method: CastMethod::Normal as i32,
                source: Some(hand_cast_source(slot)),
                x_value: 1,
                flex_payments: vec![FlexPipPayment {
                    pip_index: 1,
                    pay_life: true,
                    mana_color: 0,
                }],
                ..Default::default()
            })),
        };
        assert!(
            e.apply_scenario_command(0, &rejected).is_err(),
            "a player at 1 life cannot pay 2 life"
        );
        assert_eq!(e.state.players[0].life, 1);
        assert_eq!(
            first_player_mana(&e),
            before,
            "rejected payment spends no mana"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
        assert_eq!(e.state.objects[&flyer].zone, Zone::Battlefield);

        give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 1, 0));
        let slot = hand_index_for_card(&e, 0, "corrosive_gale");
        semantic::accepted(&mut e, 0, &cast_spell_x(slot, vec![], 1));
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        assert_eq!(e.state.players[0].life, 1);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&flyer].zone, Zone::Graveyard);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    }
    // Paying green does not cost life.
    {
        let mut e = engine(183_023_003);
        let card = cast_with_x(
            &mut e,
            "corrosive_gale",
            mana_gift(0, 0, 0, 0, 1, 1),
            1,
            vec![],
        );
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    }
}

#[test]
fn q183_starstorm_cycles_from_hand_for_three_and_draws_one() {
    let mut e = engine(183_024_001);
    let source = inject_card_into_hand(&mut e, 0, "starstorm");
    let top = stack_library_top(&mut e, 0, &["grizzly_bears"]);
    let hand_before = e.state.players[0].hand.len();
    let library_before = e.state.players[0].library.len();
    let opp_hand = e.state.players[1].hand.clone();
    let opp_library = e.state.players[1].library.clone();
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 3));
    e.apply_scenario_command(0, &activate_first_from_hand(&e, source))
        .expect("activate Cycling {3}");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}} cycling cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Hand);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before,
        "discard one, draw one"
    );
    assert_eq!(e.state.players[0].library.len(), library_before - 1);
    assert_eq!(e.state.players[1].hand, opp_hand);
    assert_eq!(e.state.players[1].library, opp_library);
    assert!(e.state.stack.is_empty());

    // Underfunded cycling is rejected atomically; after the discard, the graveyard card cannot
    // be cycled again from hand.
    let mut e = engine(183_024_002);
    let source = inject_card_into_hand(&mut e, 0, "starstorm");
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 2));
    assert!(e
        .apply_scenario_command(0, &activate_first_from_hand(&e, source))
        .is_err());
    assert_eq!(e.state.objects[&source].zone, Zone::Hand);
    assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 2));
    assert!(e.state.stack.is_empty());

    // After a successful activation discards Starstorm, its hand ability cannot be used again
    // from the graveyard even when funded.
    let mut e = engine(183_024_003);
    let source = inject_card_into_hand(&mut e, 0, "starstorm");
    stack_library_top(&mut e, 0, &["grizzly_bears"]);
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 3));
    e.apply_scenario_command(0, &activate_first_from_hand(&e, source))
        .expect("activate Cycling {3}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    give_mana(&mut e, 0, mana_gift(0, 0, 0, 0, 0, 3));
    assert!(e
        .apply_scenario_command(0, &activate_first_from_hand(&e, source))
        .is_err());
    assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 3));
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q183_x_damage_all_cards_reject_underfunded_casts_atomically() {
    for (index, (card, payment, x)) in [
        ("corrosive_gale", mana_gift(0, 0, 0, 0, 1, 0), 2),
        ("windstorm", mana_gift(0, 0, 0, 0, 1, 1), 2),
        ("savage_twister", mana_gift(0, 0, 0, 2, 0, 1), 2),
        ("starstorm", mana_gift(0, 0, 0, 1, 0, 1), 2),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(183_025_000 + index as u64);
        let flyer = inject_creature_with_stats(&mut e, 1, "storm_crow", 1, 1);
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, payment);
        let before = first_player_mana(&e);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_spell_x(slot, vec![], x))
                .is_err(),
            "{card}: underfunded X cast must be rejected"
        );
        assert_eq!(first_player_mana(&e), before, "{card}: no mana spent");
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand);
        assert_eq!(e.state.objects[&flyer].damage, 0);
        assert!(e.state.stack.is_empty());
    }
}

// ============================================================================
// q183-03-threaten-riders
// ============================================================================

/// Simplest family canary: Lose Calm gains control, untaps, grants haste and menace until end
/// of turn, and reverts at cleanup.
#[test]
fn q183_canary_threaten_simplest_lose_calm() {
    let mut e = engine(183_030_001);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state.objects.get_mut(&bear).expect("bear").tapped = true;
    let card = cast_targeted(&mut e, "lose_calm", mana_gift(0, 0, 0, 1, 0, 3), bear);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{3}}{{R}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].controller, 0);
    assert!(!e.state.objects[&bear].tapped);
    assert!(e.effective_has_keyword(bear, Keyword::Haste));
    assert!(e.effective_has_keyword(bear, Keyword::Menace));
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].life, 20);
    assert_eq!(e.state.players[1].life, 20);
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.objects[&bear].controller, 1);
    assert!(!e.effective_has_keyword(bear, Keyword::Haste));
    assert!(!e.effective_has_keyword(bear, Keyword::Menace));
}

/// Hardest family canary: Mark of Mutiny puts a +1/+1 counter on the target and untaps it; the
/// control change and haste end at cleanup but the +1/+1 counter persists.
#[test]
fn q183_canary_threaten_hardest_mark_of_mutiny() {
    let mut e = engine(183_030_002);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state.objects.get_mut(&bear).expect("bear").tapped = true;
    let card = cast_targeted(&mut e, "mark_of_mutiny", mana_gift(0, 0, 0, 1, 0, 2), bear);
    assert_eq!(
        first_player_mana(&e),
        (0, 0, 0, 0, 0, 0),
        "exact {{2}}{{R}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].controller, 0);
    assert!(!e.state.objects[&bear].tapped);
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3))
    );
    assert!(e.effective_has_keyword(bear, Keyword::Haste));
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.objects[&bear].controller, 1);
    assert!(!e.effective_has_keyword(bear, Keyword::Haste));
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        1,
        "the +1/+1 counter remains after the control change ends (2017-11-17 ruling)"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3))
    );
}

#[test]
fn q183_threaten_riders_cast_at_exact_costs_and_apply_printed_riders() {
    // Mark of Mutiny: control, +1/+1 counter, untap and haste; the counter persists.
    {
        let mut e = engine(183_031_003);
        let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        e.state.objects.get_mut(&bear).unwrap().tapped = true;
        let card = cast_targeted(&mut e, "mark_of_mutiny", mana_gift(0, 0, 0, 1, 0, 2), bear);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "exact {{2}}{{R}}"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&bear].controller, 0);
        assert!(!e.state.objects[&bear].tapped);
        assert_eq!(
            e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
            1
        );
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(3), Some(3))
        );
        assert!(e.effective_has_keyword(bear, Keyword::Haste));
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        end_active_turn(&mut e, 0);
        assert_eq!(e.state.objects[&bear].controller, 1);
        assert!(!e.effective_has_keyword(bear, Keyword::Haste));
        assert_eq!(
            e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
            1
        );
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(3), Some(3))
        );
    }
    // Lose Calm: control, untap, haste and menace until end of turn.
    {
        let mut e = engine(183_031_004);
        let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        e.state.objects.get_mut(&bear).unwrap().tapped = true;
        let card = cast_targeted(&mut e, "lose_calm", mana_gift(0, 0, 0, 1, 0, 3), bear);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "exact {{3}}{{R}}"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&bear].controller, 0);
        assert!(!e.state.objects[&bear].tapped);
        assert!(e.effective_has_keyword(bear, Keyword::Haste));
        assert!(e.effective_has_keyword(bear, Keyword::Menace));
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        end_active_turn(&mut e, 0);
        assert_eq!(e.state.objects[&bear].controller, 1);
        assert!(!e.effective_has_keyword(bear, Keyword::Haste));
        assert!(!e.effective_has_keyword(bear, Keyword::Menace));
    }
    // Traitorous Instinct: control, untap, +2/+0 and haste until end of turn.
    {
        let mut e = engine(183_031_001);
        let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        e.state.objects.get_mut(&bear).unwrap().tapped = true;
        cast_targeted(
            &mut e,
            "traitorous_instinct",
            mana_gift(0, 0, 0, 1, 0, 3),
            bear,
        );
        assert_eq!(first_player_mana(&e), (0, 0, 0, 0, 0, 0));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&bear].controller, 0);
        assert!(!e.state.objects[&bear].tapped);
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(4), Some(2))
        );
        assert!(e.effective_has_keyword(bear, Keyword::Haste));
        end_active_turn(&mut e, 0);
        assert_eq!(e.state.objects[&bear].controller, 1);
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(2), Some(2))
        );
        assert!(!e.effective_has_keyword(bear, Keyword::Haste));
    }
    // Turn Against: Devoid makes the card colorless in every zone while its mana cost still
    // defines red color identity; it gains control, untaps and grants haste.
    {
        let mut e = engine(183_031_002);
        let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        e.state.objects.get_mut(&bear).unwrap().tapped = true;
        let card = cast_targeted(&mut e, "turn_against", mana_gift(0, 0, 0, 1, 0, 4), bear);
        assert_eq!(
            first_player_mana(&e),
            (0, 0, 0, 0, 0, 0),
            "exact {{4}}{{R}}"
        );
        let spell = e.state.stack.last().expect("Turn Against").id;
        assert!(
            e.characteristics(spell)
                .map(|value| value.colors.is_empty())
                .unwrap_or(false),
            "Devoid makes the spell colorless on the stack"
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&bear].controller, 0);
        assert!(!e.state.objects[&bear].tapped);
        assert!(e.effective_has_keyword(bear, Keyword::Haste));
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert!(
            e.characteristics(card)
                .map(|value| value.colors.is_empty())
                .unwrap_or(false),
            "Devoid works in every zone (2015-08-25 ruling)"
        );
        end_active_turn(&mut e, 0);
        assert_eq!(e.state.objects[&bear].controller, 1);
        assert!(!e.effective_has_keyword(bear, Keyword::Haste));
    }
}

#[test]
fn q183_threaten_riders_allow_own_or_untapped_targets() {
    // Pinned rulings on Mark of Mutiny, Traitorous Instinct, Lose Calm and Turn Against all
    // permit targeting a creature the caster already controls or one that is already untapped.
    for (index, (card, payment)) in [
        ("mark_of_mutiny", mana_gift(0, 0, 0, 1, 0, 2)),
        ("traitorous_instinct", mana_gift(0, 0, 0, 1, 0, 3)),
        ("lose_calm", mana_gift(0, 0, 0, 1, 0, 3)),
        ("turn_against", mana_gift(0, 0, 0, 1, 0, 4)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(183_032_000 + index as u64);
        let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        cast_targeted(&mut e, card, payment, own);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&own].controller, 0, "{card}");
        assert_eq!(e.state.objects[&own].zone, Zone::Battlefield, "{card}");
    }
}

#[test]
fn q183_lose_calm_menace_requires_two_blockers() {
    let mut e = engine(183_033_001);
    let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let blocker_a = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let blocker_b = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_targeted(&mut e, "lose_calm", mana_gift(0, 0, 0, 1, 0, 3), attacker);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(attacker, Keyword::Menace));
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the menace attacker");
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker_a,
            }]),
        )
        .is_err(),
        "a single blocker cannot block a menace creature"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![
            BlockPair {
                attacker_id: attacker,
                blocker_id: blocker_a,
            },
            BlockPair {
                attacker_id: attacker,
                blocker_id: blocker_b,
            },
        ]),
    )
    .expect("two blockers may block a menace creature");
}

#[test]
fn q183_threaten_riders_reject_wrong_targets_and_underfunded_casts() {
    for (index, (card, payment, underfunded)) in [
        (
            "mark_of_mutiny",
            mana_gift(0, 0, 0, 1, 0, 2),
            mana_gift(0, 0, 0, 1, 0, 1),
        ),
        (
            "traitorous_instinct",
            mana_gift(0, 0, 0, 1, 0, 3),
            mana_gift(0, 0, 0, 1, 0, 2),
        ),
        (
            "lose_calm",
            mana_gift(0, 0, 0, 1, 0, 3),
            mana_gift(0, 0, 0, 1, 0, 2),
        ),
        (
            "turn_against",
            mana_gift(0, 0, 0, 1, 0, 4),
            mana_gift(0, 0, 0, 1, 0, 3),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(183_034_000 + index as u64);
        inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
        let card_oid = inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, payment);
        let before = first_player_mana(&e);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_object(artifact)))
                .is_err(),
            "{card}: only a creature is a legal target"
        );
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_player(1)))
                .is_err(),
            "{card}: a player is not a legal target"
        );
        assert_eq!(first_player_mana(&e), before);
        assert_eq!(e.state.objects[&card_oid].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());

        let mut under = engine(183_035_000 + index as u64);
        let target = inject_creature_with_stats(&mut under, 1, "grizzly_bears", 2, 2);
        let card_oid = inject_card_into_hand(&mut under, 0, card);
        give_mana(&mut under, 0, underfunded);
        let before = first_player_mana(&under);
        let slot = hand_index_for_card(&under, 0, card);
        assert!(
            under
                .apply_scenario_command(0, &cast_spell(slot, target_object(target)))
                .is_err(),
            "{card}: underfunded cast rejected"
        );
        assert_eq!(first_player_mana(&under), before);
        assert_eq!(under.state.objects[&card_oid].zone, Zone::Hand);
        assert_eq!(under.state.objects[&target].controller, 1);
        assert!(!under.state.objects[&target].tapped);
        assert_eq!(
            under.state.objects[&target].counter_count(CounterKind::PlusOnePlusOne),
            0
        );
        assert_eq!(
            (
                under.effective_power(target),
                under.effective_toughness(target)
            ),
            (Some(2), Some(2))
        );
        assert!(!under.effective_has_keyword(target, Keyword::Haste));
        assert!(!under.effective_has_keyword(target, Keyword::Menace));
        assert_eq!(under.state.players[0].life, 20);
        assert_eq!(under.state.players[1].life, 20);
        assert!(under.state.stack.is_empty());
    }
}

#[test]
fn q183_threaten_riders_fizzle_on_a_stale_target() {
    for (index, (card, payment)) in [
        ("mark_of_mutiny", mana_gift(0, 0, 0, 1, 0, 2)),
        ("traitorous_instinct", mana_gift(0, 0, 0, 1, 0, 3)),
        ("lose_calm", mana_gift(0, 0, 0, 1, 0, 3)),
        ("turn_against", mana_gift(0, 0, 0, 1, 0, 4)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(183_036_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let spell_card = cast_targeted(&mut e, card, payment, target);
        e.apply_scenario_command(0, &pass()).expect("p0 pass");
        inject_card_into_hand(&mut e, 1, "murder");
        give_mana(&mut e, 1, mana_gift(0, 0, 2, 0, 0, 1));
        let murder = hand_index_for_card(&e, 1, "murder");
        e.apply_scenario_command(1, &cast_spell(murder, target_object(target)))
            .expect("destroy the sole target in response");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&target].zone, Zone::Graveyard, "{card}");
        assert_eq!(e.state.objects[&spell_card].zone, Zone::Graveyard, "{card}");
        assert!(!e.effective_has_keyword(target, Keyword::Haste));
        assert_eq!(
            e.state.objects[&target].counter_count(CounterKind::PlusOnePlusOne),
            0
        );
        assert!(e.state.pending_resolution.is_none());
    }
}

#[test]
fn q183_threaten_does_not_move_attached_equipment() {
    let mut e = engine(183_037_001);
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let equipment = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let aura = inject_permanent_on_battlefield(&mut e, 1, "holy_armor");
    e.state.objects.get_mut(&equipment).unwrap().attached_to =
        Some(tricerules_core::state::AttachmentRecipient::Object(bear));
    e.state.objects.get_mut(&aura).unwrap().attached_to =
        Some(tricerules_core::state::AttachmentRecipient::Object(bear));
    cast_targeted(&mut e, "lose_calm", mana_gift(0, 0, 0, 1, 0, 3), bear);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].controller, 0);
    for attached in [equipment, aura] {
        assert_eq!(e.state.objects[&attached].controller, 1);
        assert_eq!(
            e.state.objects[&attached].attached_to,
            Some(tricerules_core::state::AttachmentRecipient::Object(bear))
        );
        assert_eq!(e.state.objects[&attached].zone, Zone::Battlefield);
    }
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.objects[&bear].controller, 1);
    for attached in [equipment, aura] {
        assert_eq!(
            e.state.objects[&attached].attached_to,
            Some(tricerules_core::state::AttachmentRecipient::Object(bear))
        );
    }
}
