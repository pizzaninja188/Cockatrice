//! Actual-card scenarios for the queue-v202 three-family batch.
//!
//! * `q202-01-subtype-anthem-lords-ii`: Drogskol Captain; Knight Exemplar; Stromkirk Captain;
//!   Oathsworn Giant; Battleground Geist; Chief of the Foundry.
//! * `q202-02-aura-modifiers-ii`: Cast into Darkness; Defensive Stance; Sinister Strength;
//!   Call to Serve; Tall as a Beanstalk.
//! * `q202-03-snow-activated-cohort`: Frost Raptor; Ohran Yeti; Icebind Pillar;
//!   Phyrexian Snowcrusher; Goblin Rimerunner; Thermopod; Diamond Faerie; Icehide Troll;
//!   Mouth of Ronom.
//!
//! Expectations are printed Oracle values or Comprehensive Rules consequences, never values
//! read back from the definition under test.
use super::helpers::{mana_gift, move_permanent_to_graveyard, player_mana};
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{registry, Color, Keyword};
use tricerules_core::{AttachmentRecipient, TurnStep, Zone};
use tricerules_proto::ruled::v1::BlockPair;

fn pid(player: usize) -> i32 {
    player as i32
}

fn fresh_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("island", &[])]);
    let mut e =
        GameEngine::new(registry::global(), seed, &[0, 1], 20, decks, true).expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn fresh_engine_with(seed: u64, card_id: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", &[card_id]),
        deck_with("island", &[]),
    ]);
    let mut e =
        GameEngine::new(registry::global(), seed, &[0, 1], 20, decks, true).expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn cast_from_hand_with_targets(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(pid(player), &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    assert_eq!(
        player_mana(e, player),
        (0, 0, 0, 0, 0, 0),
        "{card_id}: exact printed mana cost is spent"
    );
    card
}

fn cast_permanent(e: &mut GameEngine, card_id: &str, payment: ManaGift) -> u32 {
    let object = cast_from_hand_with_targets(e, 0, card_id, payment, vec![]);
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&object].zone,
        Zone::Battlefield,
        "{card_id}: resolves onto the battlefield"
    );
    object
}

fn cast_aura(e: &mut GameEngine, card_id: &str, payment: ManaGift, target: u32) -> u32 {
    let object = cast_from_hand_with_targets(e, 0, card_id, payment, target_object(target));
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&object].zone,
        Zone::Battlefield,
        "{card_id}: resolves onto the battlefield"
    );
    assert_eq!(
        e.state.objects[&object].attached_to,
        Some(AttachmentRecipient::Object(target)),
        "{card_id}: attaches to its target"
    );
    object
}

fn underfunded(payment: &ManaGift) -> ManaGift {
    let mut m = *payment;
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else if m.c > 0 {
        m.c -= 1;
    } else {
        panic!("underfunded requires a nonzero printed mana cost");
    }
    m
}

fn assert_cast_rejected(
    e: &mut GameEngine,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, pid(0), payment);
    let slot = hand_index_for_card(e, 0, card_id);
    let before = player_mana(e, 0);
    assert!(
        e.apply_scenario_command(pid(0), &cast_spell(slot, targets))
            .is_err(),
        "{card_id}: the illegal cast must be rejected"
    );
    assert_eq!(player_mana(e, 0), before, "{card_id}: no mana is spent");
    assert!(
        e.state.stack.is_empty(),
        "{card_id}: nothing reaches the stack"
    );
    assert!(
        e.state.players[0].hand.contains(&card),
        "{card_id}: the card stays in hand"
    );
}

fn reach_declare_attackers_from_main1(e: &mut GameEngine) {
    e.apply_scenario_command(pid(0), &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn attack_with(e: &mut GameEngine, attacker: u32) {
    reach_declare_attackers_from_main1(e);
    e.apply_scenario_command(pid(0), &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(e);
}

fn try_block(e: &mut GameEngine, attacker: u32, blocker: u32) -> bool {
    e.apply_scenario_command(
        pid(1),
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .is_ok()
}

fn tap_snow_land(e: &mut GameEngine, player: usize, card_id: &str) -> u32 {
    let land = inject_permanent_on_battlefield(e, player, card_id);
    let before = player_mana(e, player);
    apply_ability(e, pid(player), land, 0, vec![]).expect("tap snow land for snow mana");
    let after = player_mana(e, player);
    assert_eq!(
        after.0 + after.1 + after.2 + after.3 + after.4 + after.5,
        before.0 + before.1 + before.2 + before.3 + before.4 + before.5 + 1,
        "{card_id}: adds one snow-provenance mana"
    );
    land
}

// ============================================================================
// Family 01: subtype/artifact anthem lords II
// ============================================================================

struct LordCase {
    id: &'static str,
    buddy: &'static str,
    other: &'static str,
    all_other_creatures: bool,
    printed_power: u32,
    printed_toughness: u32,
    delta_power: i32,
    delta_toughness: i32,
    printed_keywords: &'static [Keyword],
    granted_keyword: Option<Keyword>,
    payment: ManaGift,
}

fn lord_cases() -> Vec<LordCase> {
    vec![
        LordCase {
            id: "drogskol_captain",
            buddy: "accursed_spirit",
            other: "grizzly_bears",
            all_other_creatures: false,
            printed_power: 2,
            printed_toughness: 2,
            delta_power: 1,
            delta_toughness: 1,
            printed_keywords: &[Keyword::Flying],
            granted_keyword: Some(Keyword::Hexproof),
            payment: mana_gift(1, 1, 0, 0, 0, 1),
        },
        LordCase {
            id: "knight_exemplar",
            buddy: "galinas_knight",
            other: "grizzly_bears",
            all_other_creatures: false,
            printed_power: 2,
            printed_toughness: 2,
            delta_power: 1,
            delta_toughness: 1,
            printed_keywords: &[Keyword::FirstStrike],
            granted_keyword: Some(Keyword::Indestructible),
            payment: mana_gift(2, 0, 0, 0, 0, 1),
        },
        LordCase {
            id: "stromkirk_captain",
            buddy: "child_of_night",
            other: "grizzly_bears",
            all_other_creatures: false,
            printed_power: 2,
            printed_toughness: 2,
            delta_power: 1,
            delta_toughness: 1,
            printed_keywords: &[Keyword::FirstStrike],
            granted_keyword: Some(Keyword::FirstStrike),
            payment: mana_gift(0, 0, 1, 1, 0, 1),
        },
        LordCase {
            id: "oathsworn_giant",
            buddy: "grizzly_bears",
            other: "savannah_lions",
            all_other_creatures: true,
            printed_power: 3,
            printed_toughness: 4,
            delta_power: 0,
            delta_toughness: 2,
            printed_keywords: &[Keyword::Vigilance],
            granted_keyword: Some(Keyword::Vigilance),
            payment: mana_gift(2, 0, 0, 0, 0, 4),
        },
        LordCase {
            id: "battleground_geist",
            buddy: "accursed_spirit",
            other: "grizzly_bears",
            all_other_creatures: false,
            printed_power: 3,
            printed_toughness: 3,
            delta_power: 1,
            delta_toughness: 0,
            printed_keywords: &[Keyword::Flying],
            granted_keyword: None,
            payment: mana_gift(0, 1, 0, 0, 0, 4),
        },
        LordCase {
            id: "chief_of_the_foundry",
            buddy: "memnite",
            other: "grizzly_bears",
            all_other_creatures: false,
            printed_power: 2,
            printed_toughness: 3,
            delta_power: 1,
            delta_toughness: 1,
            printed_keywords: &[],
            granted_keyword: None,
            payment: mana_gift(0, 0, 0, 0, 0, 3),
        },
    ]
}

fn expected_power(base: u32, delta: i32) -> u32 {
    u32::try_from(i64::from(base) + i64::from(delta)).expect("nonnegative effective power")
}

fn expected_toughness(base: u32, delta: i32) -> u32 {
    u32::try_from(i64::from(base) + i64::from(delta)).expect("nonnegative effective toughness")
}

fn all_keywords() -> [Keyword; 6] {
    [
        Keyword::Flying,
        Keyword::FirstStrike,
        Keyword::Vigilance,
        Keyword::Hexproof,
        Keyword::Indestructible,
        Keyword::Trample,
    ]
}

#[test]
fn q202_canary_lords_simplest_battleground_geist_pumps_only_another_spirit() {
    let mut e = fresh_engine(202_010_001);
    let source = cast_permanent(&mut e, "battleground_geist", mana_gift(0, 1, 0, 0, 0, 4));
    let spirit = inject_creature_with_stats(&mut e, 0, "accursed_spirit", 2, 2);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing_spirit = inject_creature_with_stats(&mut e, 1, "accursed_spirit", 2, 2);

    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(3), Some(3)),
        "the printed body excludes the source itself"
    );
    assert!(e.effective_has_keyword(source, Keyword::Flying));
    assert_eq!(
        (e.effective_power(spirit), e.effective_toughness(spirit)),
        (Some(3), Some(2)),
        "another Spirit you control receives the printed +1/+0"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "a non-Spirit creature you control is unaffected"
    );
    assert_eq!(
        (
            e.effective_power(opposing_spirit),
            e.effective_toughness(opposing_spirit)
        ),
        (Some(2), Some(2)),
        "an opponent's Spirit is not affected"
    );
    assert!(!e.effective_has_keyword(spirit, Keyword::Flying));
}

#[test]
fn q202_canary_lords_hardest_knight_exemplar_grants_indestructible_and_survives_destruction() {
    let mut e = fresh_engine(202_010_002);
    let source = cast_permanent(&mut e, "knight_exemplar", mana_gift(2, 0, 0, 0, 0, 1));
    let knight = inject_creature_with_stats(&mut e, 0, "galinas_knight", 2, 2);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing_knight = inject_creature_with_stats(&mut e, 1, "galinas_knight", 2, 2);

    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "the printed body excludes its own anthem"
    );
    assert!(e.effective_has_keyword(source, Keyword::FirstStrike));
    assert!(
        !e.effective_has_keyword(source, Keyword::Indestructible),
        "the printed other excludes the source from its own indestructible grant"
    );
    assert_eq!(
        (e.effective_power(knight), e.effective_toughness(knight)),
        (Some(3), Some(3)),
        "another Knight you control gets +1/+1"
    );
    assert!(
        e.effective_has_keyword(knight, Keyword::Indestructible),
        "another Knight you control gains indestructible"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "a non-Knight is unaffected"
    );
    assert!(!e.effective_has_keyword(bear, Keyword::Indestructible));
    assert_eq!(
        (
            e.effective_power(opposing_knight),
            e.effective_toughness(opposing_knight)
        ),
        (Some(2), Some(2)),
        "an opponent's Knight is unaffected"
    );
    assert!(!e.effective_has_keyword(opposing_knight, Keyword::Indestructible));

    // Destroy effects cannot destroy the indestructible Knight while Exemplar is present.
    let murder = inject_card_into_hand(&mut e, 0, "murder");
    give_mana(&mut e, pid(0), mana_gift(0, 0, 2, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(pid(0), &cast_spell(slot, target_object(knight)))
        .expect("cast Murder targeting the indestructible Knight");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&knight].zone,
        Zone::Battlefield,
        "indestructible survives Murder"
    );
    assert_eq!(e.state.objects[&murder].zone, Zone::Graveyard);

    // Pinned 2013-07-01 ruling: damage remains marked and becomes lethal when Exemplar leaves.
    e.state.objects.get_mut(&knight).unwrap().damage = 2;
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&knight].zone,
        Zone::Battlefield,
        "2 damage on a 3/3 indestructible Knight is not lethal while Exemplar remains"
    );
    let murder_source = inject_card_into_hand(&mut e, 0, "murder");
    give_mana(&mut e, pid(0), mana_gift(0, 0, 2, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(pid(0), &cast_spell(slot, target_object(source)))
        .expect("cast Murder targeting Knight Exemplar");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&knight].zone,
        Zone::Graveyard,
        "marked damage becomes lethal once Knight Exemplar leaves the battlefield"
    );
    assert_eq!(e.state.objects[&murder_source].zone, Zone::Graveyard);
}

#[test]
fn q202_lords_each_card_pumps_only_matching_other_controlled_creatures() {
    for (index, case) in lord_cases().iter().enumerate() {
        let mut e = fresh_engine(202_011_000 + index as u64);
        let source = cast_permanent(&mut e, case.id, case.payment);
        let buddy = inject_creature_with_stats(&mut e, 0, case.buddy, 2, 2);
        let other = inject_creature_with_stats(&mut e, 0, case.other, 2, 2);
        let opposing = inject_creature_with_stats(&mut e, 1, case.buddy, 2, 2);
        let artifact = inject_permanent_on_battlefield(&mut e, 0, "fellwar_stone");

        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.printed_power), Some(case.printed_toughness)),
            "{}: printed body and self-exclusion",
            case.id
        );
        assert_eq!(
            (e.effective_power(buddy), e.effective_toughness(buddy)),
            (
                Some(expected_power(2, case.delta_power)),
                Some(expected_toughness(2, case.delta_toughness))
            ),
            "{}: matching other creature receives its printed bonus",
            case.id
        );
        let other_expected = if case.all_other_creatures {
            (
                Some(expected_power(2, case.delta_power)),
                Some(expected_toughness(2, case.delta_toughness)),
            )
        } else {
            (Some(2), Some(2))
        };
        assert_eq!(
            (e.effective_power(other), e.effective_toughness(other)),
            other_expected,
            "{}: other creature expectation",
            case.id
        );
        assert_eq!(
            (e.effective_power(opposing), e.effective_toughness(opposing)),
            (Some(2), Some(2)),
            "{}: opponent's matching creature is unaffected",
            case.id
        );
        assert_eq!(
            e.effective_power(artifact),
            None,
            "{}: noncreature artifact is not pumped",
            case.id
        );
        for keyword in all_keywords() {
            let expected_source = case.printed_keywords.contains(&keyword);
            assert_eq!(
                e.effective_has_keyword(source, keyword),
                expected_source,
                "{}: source keyword {:?}",
                case.id,
                keyword
            );
            if let Some(granted) = case.granted_keyword {
                assert_eq!(
                    e.effective_has_keyword(buddy, keyword),
                    keyword == granted,
                    "{}: buddy keyword {:?}",
                    case.id,
                    keyword
                );
                let other_should_have = keyword == granted && case.all_other_creatures;
                assert_eq!(
                    e.effective_has_keyword(other, keyword),
                    other_should_have,
                    "{}: other creature keyword {:?}",
                    case.id,
                    keyword
                );
                assert!(
                    !e.effective_has_keyword(opposing, keyword),
                    "{}: opponent does not gain {:?}",
                    case.id,
                    keyword
                );
            } else {
                assert!(
                    !e.effective_has_keyword(buddy, keyword),
                    "{}: buddy gains no unexpected keyword {:?}",
                    case.id,
                    keyword
                );
                assert!(
                    !e.effective_has_keyword(other, keyword),
                    "{}: other gains no unexpected keyword {:?}",
                    case.id,
                    keyword
                );
            }
        }
    }
}

#[test]
fn q202_lords_apply_dynamically_stack_and_stop_when_source_leaves() {
    for (index, case) in lord_cases().iter().enumerate() {
        let mut e = fresh_engine(202_012_000 + index as u64);
        let first = cast_permanent(&mut e, case.id, case.payment);
        let late = inject_creature_with_stats(&mut e, 0, case.buddy, 2, 2);
        assert_eq!(
            (e.effective_power(late), e.effective_toughness(late)),
            (
                Some(expected_power(2, case.delta_power)),
                Some(expected_toughness(2, case.delta_toughness))
            ),
            "{}: a later entry gains the anthem dynamically",
            case.id
        );
        move_permanent_to_graveyard(&mut e, 0, first);
        assert_eq!(
            (e.effective_power(late), e.effective_toughness(late)),
            (Some(2), Some(2)),
            "{}: the bonus ends when the source leaves",
            case.id
        );
        if let Some(keyword) = case.granted_keyword {
            assert!(
                !e.effective_has_keyword(late, keyword),
                "{}: granted keyword ends with the source",
                case.id
            );
        }

        let mut stacked = fresh_engine(202_013_000 + index as u64);
        let second_copy = cast_permanent(&mut stacked, case.id, case.payment);
        let third_copy = cast_permanent(&mut stacked, case.id, case.payment);
        let buddy = inject_creature_with_stats(&mut stacked, 0, case.buddy, 2, 2);
        assert_eq!(
            (
                stacked.effective_power(buddy),
                stacked.effective_toughness(buddy)
            ),
            (
                Some(expected_power(2, 2 * case.delta_power)),
                Some(expected_toughness(2, 2 * case.delta_toughness))
            ),
            "{}: two anthem copies stack",
            case.id
        );
        for copy in [second_copy, third_copy] {
            assert_eq!(
                (
                    stacked.effective_power(copy),
                    stacked.effective_toughness(copy)
                ),
                (
                    Some(expected_power(case.printed_power, case.delta_power)),
                    Some(expected_toughness(
                        case.printed_toughness,
                        case.delta_toughness
                    ))
                ),
                "{}: each copy is affected only by the other copy",
                case.id
            );
            if let Some(keyword) = case.granted_keyword {
                assert!(
                    stacked.effective_has_keyword(copy, keyword),
                    "{}: each matching copy grants the other {:?}",
                    case.id,
                    keyword
                );
            }
        }
    }
}

#[test]
fn q202_lords_cast_costs_and_underfunded_rejections() {
    for (index, case) in lord_cases().iter().enumerate() {
        let mut rejected = fresh_engine(202_014_000 + index as u64);
        let partial = underfunded(&case.payment);
        assert_cast_rejected(&mut rejected, case.id, partial, vec![]);

        let mut e = fresh_engine(202_014_500 + index as u64);
        let source = cast_permanent(&mut e, case.id, case.payment);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.printed_power), Some(case.printed_toughness)),
            "{}: exact cost cast",
            case.id
        );
        for keyword in case.printed_keywords {
            assert!(e.effective_has_keyword(source, *keyword));
        }
    }
}

#[test]
fn q202_lords_hexproof_prevents_opponent_targeting_and_allows_controller_targeting() {
    let mut e = fresh_engine(202_015_001);
    let captain = cast_permanent(&mut e, "drogskol_captain", mana_gift(1, 1, 0, 0, 0, 1));
    let spirit = inject_creature_with_stats(&mut e, 0, "accursed_spirit", 2, 2);

    // Opponent cannot target the hexproof Spirit.
    let bounce = inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(&mut e, pid(1), mana_gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 1, "unsummon");
    let before = player_mana(&e, 1);
    assert!(
        e.apply_scenario_command(pid(1), &cast_spell(slot, target_object(spirit)))
            .is_err(),
        "hexproof prevents an opponent's spell from targeting the Spirit"
    );
    assert_eq!(player_mana(&e, 1), before);
    assert!(e.state.players[1].hand.contains(&bounce));
    assert!(e.state.stack.is_empty());

    // The controller may still target its own hexproof Spirit.
    let own_bounce = inject_card_into_hand(&mut e, 0, "unsummon");
    give_mana(&mut e, pid(0), mana_gift(0, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "unsummon");
    e.apply_scenario_command(pid(0), &cast_spell(slot, target_object(spirit)))
        .expect("hexproof does not stop its controller from targeting");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&spirit].zone, Zone::Hand);
    assert_eq!(e.state.objects[&own_bounce].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&captain].zone, Zone::Battlefield);
}

#[test]
fn q202_knight_exemplar_rulings_and_chief_of_the_foundry_marked_damage() {
    // Ruling 2010-08-15: simultaneous destroy of Exemplar and another Knight destroys only the
    // Exemplar (the other Knight is indestructible; the Exemplar does not pump itself).
    let mut e = fresh_engine(202_016_001);
    let exemplar = cast_permanent(&mut e, "knight_exemplar", mana_gift(2, 0, 0, 0, 0, 1));
    let other_knight = inject_creature_with_stats(&mut e, 0, "galinas_knight", 2, 2);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_from_hand_with_targets(&mut e, 0, "damnation", mana_gift(0, 0, 2, 0, 0, 2), vec![]);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&exemplar].zone,
        Zone::Graveyard,
        "Damnation destroys Knight Exemplar itself"
    );
    assert_eq!(
        e.state.objects[&other_knight].zone,
        Zone::Battlefield,
        "the other Knight is indestructible and survives simultaneous destruction"
    );
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Graveyard,
        "a non-Knight creature is destroyed"
    );

    // Ruling 2013-07-01: toughness 0 destroys an indestructible creature.
    let mut zero = fresh_engine(202_016_002);
    cast_permanent(&mut zero, "knight_exemplar", mana_gift(2, 0, 0, 0, 0, 1));
    let fragile = inject_creature_with_stats(&mut zero, 0, "galinas_knight", 1, 1);
    cast_from_hand_with_targets(
        &mut zero,
        0,
        "disfigure",
        mana_gift(0, 0, 1, 0, 0, 0),
        target_object(fragile),
    );
    resolve_entire_stack_two_player(&mut zero);
    assert_eq!(
        zero.state.objects[&fragile].zone,
        Zone::Graveyard,
        "a 1/1 Knight with +1/+1 and indestructible dies when Disfigure makes its toughness 0"
    );

    // Ruling 2013-07-01: two Exemplars grant each other +1/+1 and indestructible.
    let mut pair = fresh_engine(202_016_003);
    let first = cast_permanent(&mut pair, "knight_exemplar", mana_gift(2, 0, 0, 0, 0, 1));
    let second = cast_permanent(&mut pair, "knight_exemplar", mana_gift(2, 0, 0, 0, 0, 1));
    for copy in [first, second] {
        assert_eq!(
            (pair.effective_power(copy), pair.effective_toughness(copy)),
            (Some(3), Some(3)),
            "each Knight Exemplar pumps the other"
        );
        assert!(pair.effective_has_keyword(copy, Keyword::Indestructible));
    }
    move_permanent_to_graveyard(&mut pair, 0, first);
    assert_eq!(
        (
            pair.effective_power(second),
            pair.effective_toughness(second)
        ),
        (Some(2), Some(2))
    );
    assert!(!pair.effective_has_keyword(second, Keyword::Indestructible));

    // Chief of the Foundry's pinned 2020-08-07 ruling: nonlethal damage on an artifact creature
    // becomes lethal if the Chief leaves the battlefield during that turn.
    let mut foundry = fresh_engine(202_016_004);
    let chief = cast_permanent(
        &mut foundry,
        "chief_of_the_foundry",
        mana_gift(0, 0, 0, 0, 0, 3),
    );
    let myr = inject_creature_with_stats(&mut foundry, 0, "alloy_myr", 2, 2);
    assert_eq!(
        (
            foundry.effective_power(myr),
            foundry.effective_toughness(myr)
        ),
        (Some(3), Some(3)),
        "Chief of the Foundry pumps an artifact creature"
    );
    cast_from_hand_with_targets(
        &mut foundry,
        0,
        "shock",
        mana_gift(0, 0, 0, 1, 0, 0),
        target_object(myr),
    );
    resolve_entire_stack_two_player(&mut foundry);
    assert_eq!(foundry.state.objects[&myr].zone, Zone::Battlefield);
    assert_eq!(foundry.state.objects[&myr].damage, 2);
    cast_from_hand_with_targets(
        &mut foundry,
        0,
        "murder",
        mana_gift(0, 0, 2, 0, 0, 1),
        target_object(chief),
    );
    resolve_entire_stack_two_player(&mut foundry);
    assert_eq!(foundry.state.objects[&chief].zone, Zone::Graveyard);
    assert_eq!(
        foundry.state.objects[&myr].zone,
        Zone::Graveyard,
        "2 marked damage becomes lethal on the 2/2 Myr once Chief of the Foundry leaves"
    );
}

#[test]
fn q202_stromkirk_captain_first_strike_and_losing_it_after_first_strike_damage() {
    let mut e = fresh_engine(202_017_001);
    let captain = cast_permanent(&mut e, "stromkirk_captain", mana_gift(0, 0, 1, 1, 0, 1));
    let vampire = inject_creature_with_stats(&mut e, 0, "child_of_night", 1, 2);
    let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 3);
    assert_eq!(
        (e.effective_power(vampire), e.effective_toughness(vampire)),
        (Some(2), Some(3)),
        "Stromkirk Captain pumps another Vampire"
    );
    assert!(e.effective_has_keyword(vampire, Keyword::FirstStrike));
    reach_declare_attackers_from_main1(&mut e);
    e.apply_scenario_command(pid(0), &declare_attackers(vec![vampire]))
        .expect("declare the Vampire attacker");
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
    e.apply_scenario_command(
        pid(1),
        &declare_blockers(vec![BlockPair {
            attacker_id: vampire,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the blocker");
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::FirstStrikeDamage);
    assert_eq!(
        e.state.objects[&blocker].damage, 2,
        "the first-strike Vampire deals its pumped power in the first-strike step"
    );
    assert_eq!(e.state.objects[&vampire].damage, 0);

    // Pinned 2011-01-22 ruling: the Vampire dealt first-strike damage; remove the Captain before
    // the regular combat damage step. It must not deal combat damage a second time. (Fixture
    // removal: the engine does not currently admit instant casts in the FirstStrikeDamage step.)
    move_permanent_to_graveyard(&mut e, 0, captain);
    assert_eq!(e.state.objects[&captain].zone, Zone::Graveyard);
    assert_eq!(
        (e.effective_power(vampire), e.effective_toughness(vampire)),
        (Some(1), Some(2)),
        "the Vampire loses the Captain's +1/+1 and first strike"
    );
    assert!(!e.effective_has_keyword(vampire, Keyword::FirstStrike));
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::CombatDamage);
    assert_eq!(
        e.state.objects[&blocker].damage, 2,
        "the Vampire does not deal regular combat damage after first-strike damage"
    );
    assert_eq!(
        e.state.objects[&blocker].zone,
        Zone::Battlefield,
        "the 2/3 blocker survives with 2 marked damage"
    );
    assert_eq!(
        e.state.objects[&vampire].zone,
        Zone::Graveyard,
        "the 1/2 Vampire dies to the blocker's regular combat damage"
    );
}

// ============================================================================
// Family 02: Aura modifiers II
// ============================================================================

struct AuraCase {
    id: &'static str,
    payment: ManaGift,
    delta_power: i32,
    delta_toughness: i32,
    keywords: &'static [Keyword],
    cant_block: bool,
    set_black: bool,
    added_type: Option<&'static str>,
    enchant_not_black: bool,
}

fn aura_cases() -> Vec<AuraCase> {
    vec![
        AuraCase {
            id: "cast_into_darkness",
            payment: mana_gift(0, 0, 1, 0, 0, 1),
            delta_power: -2,
            delta_toughness: 0,
            keywords: &[],
            cant_block: true,
            set_black: false,
            added_type: None,
            enchant_not_black: false,
        },
        AuraCase {
            id: "defensive_stance",
            payment: mana_gift(0, 1, 0, 0, 0, 0),
            delta_power: -1,
            delta_toughness: 1,
            keywords: &[],
            cant_block: false,
            set_black: false,
            added_type: None,
            enchant_not_black: false,
        },
        AuraCase {
            id: "sinister_strength",
            payment: mana_gift(0, 0, 1, 0, 0, 1),
            delta_power: 3,
            delta_toughness: 1,
            keywords: &[],
            cant_block: false,
            set_black: true,
            added_type: None,
            enchant_not_black: false,
        },
        AuraCase {
            id: "call_to_serve",
            payment: mana_gift(1, 0, 0, 0, 0, 1),
            delta_power: 1,
            delta_toughness: 2,
            keywords: &[Keyword::Flying],
            cant_block: false,
            set_black: false,
            added_type: Some("Angel"),
            enchant_not_black: true,
        },
        AuraCase {
            id: "tall_as_a_beanstalk",
            payment: mana_gift(0, 0, 0, 0, 1, 3),
            delta_power: 3,
            delta_toughness: 3,
            keywords: &[Keyword::Reach],
            cant_block: false,
            set_black: false,
            added_type: Some("Giant"),
            enchant_not_black: false,
        },
    ]
}

fn aura_expected_pt(case: &AuraCase, base_power: u32, base_toughness: u32) -> (u32, u32) {
    (
        expected_power(base_power, case.delta_power),
        expected_toughness(base_toughness, case.delta_toughness),
    )
}

#[test]
fn q202_canary_auras_simplest_defensive_stance_changes_stats() {
    let mut e = fresh_engine(202_020_001);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
    let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let aura = cast_aura(
        &mut e,
        "defensive_stance",
        mana_gift(0, 1, 0, 0, 0, 0),
        target,
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(1), Some(3)),
        "the printed -1/+1 applies in layer 7c"
    );
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(2), Some(1))
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2))
    );
    let characteristics = e.characteristics(target).expect("characteristics");
    assert_eq!(characteristics.colors, vec![Color::Green]);
    assert!(characteristics.has_type("Creature"));
    assert!(characteristics.has_type("Bear"));
    assert!(!characteristics.has_type("Angel"));
    assert!(!characteristics.has_type("Giant"));
    for keyword in [Keyword::Flying, Keyword::Reach] {
        assert!(!e.effective_has_keyword(target, keyword));
    }
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(target))
    );
}

#[test]
fn q202_canary_auras_hardest_call_to_serve_grants_angel_flying_and_nonblack_restriction() {
    let mut rejected = fresh_engine(202_020_002);
    let black_creature = inject_creature_with_stats(&mut rejected, 0, "child_of_night", 2, 1);
    assert_cast_rejected(
        &mut rejected,
        "call_to_serve",
        mana_gift(1, 0, 0, 0, 0, 1),
        target_object(black_creature),
    );
    let mut e = fresh_engine(202_020_003);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let aura = cast_aura(&mut e, "call_to_serve", mana_gift(1, 0, 0, 0, 0, 1), target);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(3), Some(4)),
        "the printed +1/+2 applies"
    );
    assert!(e.effective_has_keyword(target, Keyword::Flying));
    let characteristics = e.characteristics(target).expect("characteristics");
    assert_eq!(characteristics.colors, vec![Color::Green]);
    assert!(
        characteristics.has_type("Bear"),
        "the original type remains"
    );
    assert!(
        characteristics.has_type("Angel"),
        "Angel is added in addition to its other types"
    );

    // The colorless artifact creature is nonblack and a legal enchant target.
    let memnite = inject_creature_with_stats(&mut e, 0, "memnite", 1, 1);
    let second = cast_aura(
        &mut e,
        "call_to_serve",
        mana_gift(1, 0, 0, 0, 0, 1),
        memnite,
    );
    assert_eq!(
        (e.effective_power(memnite), e.effective_toughness(memnite)),
        (Some(2), Some(3))
    );
    assert!(e.effective_has_keyword(memnite, Keyword::Flying));
    let characteristics = e.characteristics(memnite).expect("characteristics");
    assert!(characteristics.has_type("Angel"));
    assert!(characteristics.has_type("Artifact"));
    assert!(characteristics.has_type("Construct"));
    assert_eq!(
        e.state.objects[&second].attached_to,
        Some(AttachmentRecipient::Object(memnite))
    );

    // Pinned 2012-05-01 ruling: if the enchanted creature becomes black, Call to Serve is put
    // into its owner's graveyard by state-based actions.
    cast_aura(
        &mut e,
        "sinister_strength",
        mana_gift(0, 0, 1, 0, 0, 1),
        target,
    );
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "the creature remains on the battlefield"
    );
    assert_eq!(
        e.characteristics(target).expect("characteristics").colors,
        vec![Color::Black],
        "Sinister Strength makes the creature black"
    );
    assert_eq!(
        e.state.objects[&aura].zone,
        Zone::Graveyard,
        "Call to Serve is put into its owner's graveyard once the creature is black"
    );
    assert!(
        e.state.players[0].graveyard.contains(&aura),
        "the Aura is in its owner's graveyard"
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(5), Some(3)),
        "only Sinister Strength's +3/+1 remains"
    );
    assert!(!e.effective_has_keyword(target, Keyword::Flying));
    let characteristics = e.characteristics(target).expect("characteristics");
    assert!(!characteristics.has_type("Angel"));
    assert!(characteristics.has_type("Bear"));
}

#[test]
fn q202_aura_modifiers_ii_each_card_applies_printed_stats_keywords_types_and_restrictions() {
    for (index, case) in aura_cases().iter().enumerate() {
        let mut e = fresh_engine(202_021_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let bystander = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
        let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let aura = cast_aura(&mut e, case.id, case.payment, target);
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            {
                let (power, toughness) = aura_expected_pt(case, 2, 2);
                (Some(power), Some(toughness))
            },
            "{}: printed P/T modifier",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(bystander),
                e.effective_toughness(bystander)
            ),
            (Some(2), Some(1)),
            "{}: bystander unaffected",
            case.id
        );
        assert_eq!(
            (e.effective_power(opposing), e.effective_toughness(opposing)),
            (Some(2), Some(2)),
            "{}: opponent creature unaffected",
            case.id
        );
        for keyword in [
            Keyword::Flying,
            Keyword::Reach,
            Keyword::Vigilance,
            Keyword::Shroud,
        ] {
            assert_eq!(
                e.effective_has_keyword(target, keyword),
                case.keywords.contains(&keyword),
                "{}: target keyword {:?}",
                case.id,
                keyword
            );
            assert!(
                !e.effective_has_keyword(bystander, keyword),
                "{}: bystander lacks {:?}",
                case.id,
                keyword
            );
            assert!(
                !e.effective_has_keyword(opposing, keyword),
                "{}: opponent lacks {:?}",
                case.id,
                keyword
            );
        }
        let characteristics = e.characteristics(target).expect("characteristics");
        let expected_colors = if case.set_black {
            vec![Color::Black]
        } else {
            vec![Color::Green]
        };
        assert_eq!(
            characteristics.colors, expected_colors,
            "{}: colors",
            case.id
        );
        assert!(
            characteristics.has_type("Bear"),
            "{}: original type remains",
            case.id
        );
        assert_eq!(
            characteristics.has_type("Angel"),
            case.added_type == Some("Angel"),
            "{}: Angel type",
            case.id
        );
        assert_eq!(
            characteristics.has_type("Giant"),
            case.added_type == Some("Giant"),
            "{}: Giant type",
            case.id
        );
        let labels = zone_view_rules_annotation_labels(&mut e, 0, target);
        assert_eq!(
            labels.iter().any(|label| label == "Can't block"),
            case.cant_block,
            "{}: can't block label",
            case.id
        );
        assert!(
            !labels.iter().any(|label| label == "Can't attack"),
            "{}: no can't attack restriction",
            case.id
        );
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(target)),
            "{}: attachment",
            case.id
        );

        // Exile the Aura: every modifier disappears and the creature returns to its printed values.
        cast_from_hand_with_targets(
            &mut e,
            0,
            "revoke_existence",
            mana_gift(1, 0, 0, 0, 0, 1),
            target_object(aura),
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&aura].zone, Zone::Exile, "{}", case.id);
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            (Some(2), Some(2)),
            "{}: P/T modifier removed with the Aura",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                !e.effective_has_keyword(target, *keyword),
                "{}: granted keyword {:?} removed with the Aura",
                case.id,
                keyword
            );
        }
        let characteristics = e.characteristics(target).expect("characteristics");
        assert_eq!(
            characteristics.colors,
            vec![Color::Green],
            "{}: color restored",
            case.id
        );
        assert!(characteristics.has_type("Bear"), "{}", case.id);
        assert!(!characteristics.has_type("Angel"), "{}", case.id);
        assert!(!characteristics.has_type("Giant"), "{}", case.id);
        let labels = zone_view_rules_annotation_labels(&mut e, 0, target);
        assert!(!labels.iter().any(|label| label == "Can't block"));
    }
}

#[test]
fn q202_aura_modifiers_ii_reject_illegal_targets_and_fizzle_stale_targets() {
    for (index, case) in aura_cases().iter().enumerate() {
        let mut e = fresh_engine(202_022_000 + index as u64);
        let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
        assert_cast_rejected(&mut e, case.id, case.payment, target_object(land));
        if case.enchant_not_black {
            let black = inject_creature_with_stats(&mut e, 0, "child_of_night", 2, 1);
            assert_cast_rejected(&mut e, case.id, case.payment, target_object(black));
        }

        let mut stale = fresh_engine(202_023_000 + index as u64);
        let target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
        let aura = cast_from_hand_with_targets(
            &mut stale,
            0,
            case.id,
            case.payment,
            target_object(target),
        );
        move_permanent_to_graveyard(&mut stale, 1, target);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            stale.state.objects[&aura].zone,
            Zone::Graveyard,
            "{}: a fizzled Aura goes to the graveyard",
            case.id
        );
        assert!(
            stale.state.players[0].graveyard.contains(&aura),
            "{}: the Aura spell is in its owner's graveyard",
            case.id
        );
        assert!(
            !stale.state.players[1].graveyard.contains(&aura),
            "{}: it is not in the target controller's graveyard",
            case.id
        );
        assert!(stale.state.stack.is_empty());
    }
}

#[test]
fn q202_aura_modifiers_ii_cast_costs_and_underfunded_rejections() {
    for (index, case) in aura_cases().iter().enumerate() {
        let mut rejected = fresh_engine(202_024_000 + index as u64);
        let target = inject_creature_with_stats(&mut rejected, 0, "grizzly_bears", 2, 2);
        assert_cast_rejected(
            &mut rejected,
            case.id,
            underfunded(&case.payment),
            target_object(target),
        );

        let mut e = fresh_engine(202_024_500 + index as u64);
        let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        cast_aura(&mut e, case.id, case.payment, target);
        assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    }
}

#[test]
fn q202_aura_modifiers_ii_can_enchant_opponent_creatures_and_apply_combat_restrictions() {
    for (index, case) in aura_cases().iter().enumerate() {
        let mut e = fresh_engine(202_025_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let own = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
        cast_aura(&mut e, case.id, case.payment, target);
        let (power, toughness) = aura_expected_pt(case, 2, 2);
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            (Some(power), Some(toughness)),
            "{}: Aura may enchant an opponent's nonblack creature",
            case.id
        );
        assert_eq!(
            (e.effective_power(own), e.effective_toughness(own)),
            (Some(2), Some(1)),
            "{}: own creature unaffected",
            case.id
        );
        if case.set_black {
            assert_eq!(
                e.characteristics(target).expect("characteristics").colors,
                vec![Color::Black]
            );
        }
    }

    // Cast into Darkness: the enchanted creature cannot block, but may still attack.
    let mut e = fresh_engine(202_025_010);
    let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_aura(
        &mut e,
        "cast_into_darkness",
        mana_gift(0, 0, 1, 0, 0, 1),
        blocker,
    );
    let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    attack_with(&mut e, attacker);
    assert!(
        !try_block(&mut e, attacker, blocker),
        "Cast into Darkness prevents the enchanted creature from blocking"
    );

    // Cast into Darkness does not prevent attacking.
    let mut attack_engine = fresh_engine(202_025_011);
    let dark_attacker = inject_creature_with_stats(&mut attack_engine, 0, "grizzly_bears", 2, 2);
    cast_aura(
        &mut attack_engine,
        "cast_into_darkness",
        mana_gift(0, 0, 1, 0, 0, 1),
        dark_attacker,
    );
    reach_declare_attackers_from_main1(&mut attack_engine);
    attack_engine
        .apply_scenario_command(pid(0), &declare_attackers(vec![dark_attacker]))
        .expect("a creature that can't block may still attack");

    // Sinister Strength sets the creature's color to black, affecting color predicates.
    let mut color_engine = fresh_engine(202_025_012);
    let bear = inject_creature_with_stats(&mut color_engine, 0, "grizzly_bears", 2, 2);
    inject_card_into_hand(&mut color_engine, 0, "doom_blade");
    give_mana(&mut color_engine, pid(0), mana_gift(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&color_engine, 0, "doom_blade");
    color_engine
        .apply_scenario_command(pid(0), &cast_spell(slot, target_object(bear)))
        .expect("Doom Blade may target a green nonblack creature");
    resolve_entire_stack_two_player(&mut color_engine);
    assert_eq!(color_engine.state.objects[&bear].zone, Zone::Graveyard);

    let mut color_engine = fresh_engine(202_025_013);
    let bear = inject_creature_with_stats(&mut color_engine, 0, "grizzly_bears", 2, 2);
    cast_aura(
        &mut color_engine,
        "sinister_strength",
        mana_gift(0, 0, 1, 0, 0, 1),
        bear,
    );
    assert_eq!(
        color_engine
            .characteristics(bear)
            .expect("characteristics")
            .colors,
        vec![Color::Black]
    );
    assert_cast_rejected(
        &mut color_engine,
        "doom_blade",
        mana_gift(0, 0, 1, 0, 0, 1),
        target_object(bear),
    );

    // Tall as a Beanstalk grants reach, letting a ground creature block a flyer.
    let mut reach_engine = fresh_engine(202_025_014);
    let blocker = inject_creature_with_stats(&mut reach_engine, 1, "grizzly_bears", 2, 2);
    let flyer = inject_creature_with_stats(&mut reach_engine, 0, "storm_crow", 1, 2);
    attack_with(&mut reach_engine, flyer);
    assert!(
        !try_block(&mut reach_engine, flyer, blocker),
        "a ground creature without flying or reach cannot block a flyer"
    );
    let mut reach_engine = fresh_engine(202_025_015);
    let blocker = inject_creature_with_stats(&mut reach_engine, 1, "grizzly_bears", 2, 2);
    cast_aura(
        &mut reach_engine,
        "tall_as_a_beanstalk",
        mana_gift(0, 0, 0, 0, 1, 3),
        blocker,
    );
    let flyer = inject_creature_with_stats(&mut reach_engine, 0, "storm_crow", 1, 2);
    attack_with(&mut reach_engine, flyer);
    assert!(
        try_block(&mut reach_engine, flyer, blocker),
        "reach from Tall as a Beanstalk lets the enchanted creature block a flyer"
    );
}

// ============================================================================
// Family 03: snow activated cohort
// ============================================================================

struct SnowCastCase {
    id: &'static str,
    payment: ManaGift,
    colors: &'static [Color],
    body: (u32, u32),
    keywords: &'static [Keyword],
}

fn snow_cast_cases() -> Vec<SnowCastCase> {
    vec![
        SnowCastCase {
            id: "frost_raptor",
            payment: mana_gift(0, 1, 0, 0, 0, 2),
            colors: &[Color::Blue],
            body: (2, 2),
            keywords: &[Keyword::Flying],
        },
        SnowCastCase {
            id: "ohran_yeti",
            payment: mana_gift(0, 0, 0, 1, 0, 3),
            colors: &[Color::Red],
            body: (3, 3),
            keywords: &[],
        },
        SnowCastCase {
            id: "icebind_pillar",
            payment: mana_gift(0, 1, 0, 0, 0, 2),
            colors: &[Color::Blue],
            body: (0, 0),
            keywords: &[],
        },
        SnowCastCase {
            id: "phyrexian_snowcrusher",
            payment: mana_gift(0, 0, 0, 0, 0, 6),
            colors: &[],
            body: (6, 5),
            keywords: &[],
        },
        SnowCastCase {
            id: "goblin_rimerunner",
            payment: mana_gift(0, 0, 0, 1, 0, 2),
            colors: &[Color::Red],
            body: (2, 2),
            keywords: &[],
        },
        SnowCastCase {
            id: "thermopod",
            payment: mana_gift(0, 0, 0, 1, 0, 4),
            colors: &[Color::Red],
            body: (4, 3),
            keywords: &[],
        },
        SnowCastCase {
            id: "diamond_faerie",
            payment: mana_gift(1, 1, 0, 0, 1, 2),
            colors: &[Color::Green, Color::White, Color::Blue],
            body: (3, 3),
            keywords: &[Keyword::Flying],
        },
        SnowCastCase {
            id: "icehide_troll",
            payment: mana_gift(0, 0, 0, 0, 1, 2),
            colors: &[Color::Green],
            body: (2, 3),
            keywords: &[],
        },
    ]
}

#[test]
fn q202_canary_snow_simplest_frost_raptor_grants_shroud_with_two_snow_mana() {
    let mut e = fresh_engine(202_030_001);
    let raptor = cast_permanent(&mut e, "frost_raptor", mana_gift(0, 1, 0, 0, 0, 2));
    let characteristics = e.characteristics(raptor).expect("characteristics");
    assert!(characteristics.supertypes.iter().any(|s| s == "Snow"));
    assert_eq!(characteristics.colors, vec![Color::Blue]);
    assert_eq!(
        (e.effective_power(raptor), e.effective_toughness(raptor)),
        (Some(2), Some(2))
    );
    assert!(e.effective_has_keyword(raptor, Keyword::Flying));
    assert!(!e.effective_has_keyword(raptor, Keyword::Shroud));

    tap_snow_land(&mut e, 0, "snow-covered_island");
    tap_snow_land(&mut e, 0, "snow-covered_island");
    assert_eq!(player_mana(&e, 0), (0, 2, 0, 0, 0, 0));
    apply_ability(&mut e, pid(0), raptor, 0, vec![]).expect("pay {S}{S} with snow mana");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(raptor, Keyword::Shroud));

    for (caster, label) in [(1usize, "opponent"), (0usize, "controller")] {
        let bounce = inject_card_into_hand(&mut e, caster, "unsummon");
        give_mana(&mut e, pid(caster), mana_gift(0, 1, 0, 0, 0, 0));
        let slot = hand_index_for_card(&e, caster, "unsummon");
        let before = player_mana(&e, caster);
        assert!(
            e.apply_scenario_command(pid(caster), &cast_spell(slot, target_object(raptor)))
                .is_err(),
            "{label}: shroud prevents targeting the Raptor"
        );
        assert_eq!(player_mana(&e, caster), before);
        assert!(e.state.players[caster].hand.contains(&bounce));
        assert!(e.state.stack.is_empty());
    }

    end_active_turn(&mut e, pid(0));
    assert!(
        !e.effective_has_keyword(raptor, Keyword::Shroud),
        "the shroud grant expires at cleanup"
    );
}

#[test]
fn q202_canary_snow_hardest_icehide_troll_activates_while_tapped_and_survives_destruction() {
    let mut e = fresh_engine(202_030_002);
    let troll = cast_permanent(&mut e, "icehide_troll", mana_gift(0, 0, 0, 0, 1, 2));
    let characteristics = e.characteristics(troll).expect("characteristics");
    assert!(characteristics.supertypes.iter().any(|s| s == "Snow"));
    assert_eq!(
        (e.effective_power(troll), e.effective_toughness(troll)),
        (Some(2), Some(3))
    );
    assert!(!e.effective_has_keyword(troll, Keyword::Indestructible));

    tap_snow_land(&mut e, 0, "snow-covered_forest");
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 2, 0));
    apply_ability(&mut e, pid(0), troll, 0, vec![]).expect("pay {S}{S} with snow mana");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(e.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(troll), e.effective_toughness(troll)),
        (Some(4), Some(3)),
        "the printed +2/+0 applies"
    );
    assert!(e.effective_has_keyword(troll, Keyword::Indestructible));
    assert!(e.state.objects[&troll].tapped, "the ability taps the Troll");

    // Pinned 2021-02-05 ruling: the last ability can be activated even if already tapped.
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    apply_ability(&mut e, pid(0), troll, 0, vec![])
        .expect("the {S}{S} ability has no tap cost and can be activated while tapped");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(troll), e.effective_toughness(troll)),
        (Some(6), Some(3)),
        "a second activation stacks +2/+0"
    );
    assert!(e.state.objects[&troll].tapped);

    // Destroy and lethal damage cannot destroy the indestructible Troll.
    cast_from_hand_with_targets(
        &mut e,
        0,
        "murder",
        mana_gift(0, 0, 2, 0, 0, 1),
        target_object(troll),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&troll].zone, Zone::Battlefield);
    e.state.objects.get_mut(&troll).unwrap().damage = 3;
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&troll].zone,
        Zone::Battlefield,
        "lethal damage does not destroy an indestructible creature"
    );

    // The bonuses expire at cleanup.
    let mut expiry = fresh_engine(202_030_003);
    let troll = cast_permanent(&mut expiry, "icehide_troll", mana_gift(0, 0, 0, 0, 1, 2));
    tap_snow_land(&mut expiry, 0, "snow-covered_forest");
    tap_snow_land(&mut expiry, 0, "snow-covered_forest");
    apply_ability(&mut expiry, pid(0), troll, 0, vec![]).expect("activate Icehide Troll");
    resolve_entire_stack_two_player(&mut expiry);
    assert_eq!(
        (
            expiry.effective_power(troll),
            expiry.effective_toughness(troll)
        ),
        (Some(4), Some(3))
    );
    end_active_turn(&mut expiry, pid(0));
    assert_eq!(
        (
            expiry.effective_power(troll),
            expiry.effective_toughness(troll)
        ),
        (Some(2), Some(3)),
        "the +2/+0 expires at cleanup"
    );
    assert!(!expiry.effective_has_keyword(troll, Keyword::Indestructible));
}

#[test]
fn q202_snow_cards_cast_with_exact_characteristics_and_snow_supertype() {
    for (index, case) in snow_cast_cases().iter().enumerate() {
        let mut e = fresh_engine(202_031_000 + index as u64);
        let source = cast_permanent(&mut e, case.id, case.payment);
        let characteristics = e.characteristics(source).expect("characteristics");
        assert!(
            characteristics.supertypes.iter().any(|s| s == "Snow"),
            "{}: Snow is a supertype",
            case.id
        );
        assert_eq!(characteristics.colors, case.colors, "{}: colors", case.id);
        if case.id == "icebind_pillar" {
            assert!(characteristics.has_type("Artifact"));
            assert!(!characteristics.is_creature());
            assert_eq!(
                (e.effective_power(source), e.effective_toughness(source)),
                (None, None)
            );
        } else {
            assert!(characteristics.is_creature(), "{}: creature", case.id);
            assert_eq!(
                (e.effective_power(source), e.effective_toughness(source)),
                (Some(case.body.0), Some(case.body.1)),
                "{}: printed body",
                case.id
            );
        }
        for keyword in [Keyword::Flying, Keyword::Reach, Keyword::Haste] {
            assert_eq!(
                e.effective_has_keyword(source, keyword),
                case.keywords.contains(&keyword),
                "{}: keyword {:?}",
                case.id,
                keyword
            );
        }
    }

    let land = face_for_test("mouth_of_ronom");
    assert_eq!(land.supertypes, ["Snow"]);
    assert_eq!(land.types, ["Land"]);
}

fn face_for_test(id: &str) -> &'static tricerules_cards::CardFace {
    registry::global().get(id).expect(id).primary_face()
}

#[test]
fn q202_snow_cards_cast_costs_and_underfunded_rejections() {
    for (index, case) in snow_cast_cases().iter().enumerate() {
        let mut rejected = fresh_engine(202_032_000 + index as u64);
        assert_cast_rejected(&mut rejected, case.id, underfunded(&case.payment), vec![]);

        let mut e = fresh_engine(202_032_500 + index as u64);
        cast_permanent(&mut e, case.id, case.payment);
        assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    }
}

#[test]
fn q202_ohran_yeti_targets_only_snow_creatures_and_grants_first_strike_until_cleanup() {
    let mut e = fresh_engine(202_033_001);
    let yeti = inject_permanent_on_battlefield(&mut e, 0, "ohran_yeti");
    let snow_creature = inject_creature_with_stats(&mut e, 0, "boreal_centaur", 2, 2);
    let non_snow = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing_snow = inject_creature_with_stats(&mut e, 1, "boreal_centaur", 2, 2);
    let snow_land = inject_permanent_on_battlefield(&mut e, 0, "snow-covered_plains");

    // Illegal targets are rejected without spending mana.
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 2));
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    let before = player_mana(&e, 0);
    assert!(
        apply_ability(&mut e, pid(0), yeti, 0, target_object(non_snow)).is_err(),
        "a nonsnow creature is not a legal target"
    );
    assert_eq!(player_mana(&e, 0), before);
    assert!(
        apply_ability(&mut e, pid(0), yeti, 0, target_object(snow_land)).is_err(),
        "a snow land is not a snow creature"
    );
    assert_eq!(player_mana(&e, 0), before);
    assert!(e.state.stack.is_empty());

    apply_ability(&mut e, pid(0), yeti, 0, target_object(snow_creature))
        .expect("target snow creature gains first strike");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(snow_creature, Keyword::FirstStrike));
    assert!(!e.effective_has_keyword(non_snow, Keyword::FirstStrike));

    // The target may be an opponent's snow creature.
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 2));
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    apply_ability(&mut e, pid(0), yeti, 0, target_object(opposing_snow))
        .expect("an opponent's snow creature is a legal target");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(opposing_snow, Keyword::FirstStrike));

    end_active_turn(&mut e, pid(0));
    assert!(!e.effective_has_keyword(snow_creature, Keyword::FirstStrike));
    assert!(!e.effective_has_keyword(opposing_snow, Keyword::FirstStrike));
}

#[test]
fn q202_icebind_pillar_taps_target_artifact_or_creature_with_snow_and_tap_cost() {
    let mut e = fresh_engine(202_034_001);
    let pillar = inject_permanent_on_battlefield(&mut e, 0, "icebind_pillar");
    let artifact_creature = inject_permanent_on_battlefield(&mut e, 0, "memnite");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "fellwar_stone");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");

    for (label, target) in [
        ("artifact creature", artifact_creature),
        ("noncreature artifact", artifact),
        ("opponent creature", creature),
    ] {
        e.state.objects.get_mut(&pillar).unwrap().tapped = false;
        tap_snow_land(&mut e, 0, "snow-covered_forest");
        apply_ability(&mut e, pid(0), pillar, 0, target_object(target))
            .unwrap_or_else(|error| panic!("{label}: {error:?}"));
        assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
        assert!(e.state.objects[&pillar].tapped, "{label}: {{T}} is paid");
        assert_eq!(e.state.stack.len(), 1);
        resolve_entire_stack_two_player(&mut e);
        assert!(e.state.objects[&target].tapped, "{label}: target is tapped");
    }

    // A land is neither an artifact nor a creature: rejected without paying {S} or {T}.
    e.state.objects.get_mut(&pillar).unwrap().tapped = false;
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    let before = player_mana(&e, 0);
    assert!(
        apply_ability(&mut e, pid(0), pillar, 0, target_object(land)).is_err(),
        "a land is not a legal target"
    );
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.state.objects[&pillar].tapped);
    assert!(!e.state.objects[&land].tapped);

    // A tapped Pillar cannot pay the {T} cost again.
    e.state.objects.get_mut(&pillar).unwrap().tapped = true;
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    let before = player_mana(&e, 0);
    assert!(
        apply_ability(&mut e, pid(0), pillar, 0, target_object(artifact)).is_err(),
        "a tapped source cannot pay the tap cost"
    );
    assert_eq!(player_mana(&e, 0), before);
}

#[test]
fn q202_phyrexian_snowcrusher_must_attack_and_pumps_until_cleanup() {
    let mut e = fresh_engine(202_035_001);
    let crusher = cast_permanent(&mut e, "phyrexian_snowcrusher", mana_gift(0, 0, 0, 0, 0, 6));
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 1));
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    apply_ability(&mut e, pid(0), crusher, 0, vec![]).expect("pay {1}{S}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(crusher), e.effective_toughness(crusher)),
        (Some(7), Some(5)),
        "the printed +1/+0 applies"
    );
    // Tap the must-attack creature so the turn can pass without an illegal empty attack.
    e.state.objects.get_mut(&crusher).unwrap().tapped = true;
    end_active_turn(&mut e, pid(0));
    assert_eq!(
        (e.effective_power(crusher), e.effective_toughness(crusher)),
        (Some(6), Some(5)),
        "the +1/+0 expires at cleanup"
    );

    // Actual attack requirement: omitting the able creature is rejected, declaring it is legal.
    let mut combat = fresh_engine_with(202_035_002, "phyrexian_snowcrusher");
    let crusher = move_ready_to_battlefield(&mut combat, 0, "phyrexian_snowcrusher");
    assert!(combat.effective_combat_restriction(crusher).must_attack);
    reach_declare_attackers_from_main1(&mut combat);
    assert!(
        combat
            .apply_scenario_command(pid(0), &declare_attackers(vec![]))
            .is_err(),
        "an able must-attack creature cannot be omitted"
    );
    combat
        .apply_scenario_command(pid(0), &declare_attackers(vec![crusher]))
        .expect("declaring the must-attack creature is legal");

    // A tapped must-attack creature may be omitted.
    let mut tapped = fresh_engine_with(202_035_003, "phyrexian_snowcrusher");
    let crusher = move_ready_to_battlefield(&mut tapped, 0, "phyrexian_snowcrusher");
    tapped.state.objects.get_mut(&crusher).unwrap().tapped = true;
    inject_creature_with_stats(&mut tapped, 0, "grizzly_bears", 2, 2);
    reach_declare_attackers_from_main1(&mut tapped);
    tapped
        .apply_scenario_command(pid(0), &declare_attackers(vec![]))
        .expect("a tapped must-attack creature cannot attack and may be omitted");
}

#[test]
fn q202_goblin_rimerunner_restricts_blocking_and_grants_haste() {
    let mut e = fresh_engine(202_036_001);
    let rimerunner = inject_permanent_on_battlefield(&mut e, 0, "goblin_rimerunner");
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let other_blocker = inject_creature_with_stats(&mut e, 1, "savannah_lions", 2, 1);
    apply_ability(&mut e, pid(0), rimerunner, 0, target_object(target))
        .expect("activate {T}: target creature can't block");
    assert!(e.state.objects[&rimerunner].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, target)
            .iter()
            .any(|label| label == "Can't block"),
        "the targeted creature is marked as unable to block"
    );
    let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    attack_with(&mut e, attacker);
    assert!(
        !try_block(&mut e, attacker, target),
        "the targeted creature cannot block this turn"
    );
    assert!(
        try_block(&mut e, attacker, other_blocker),
        "an untargeted creature can still block"
    );

    // {S}: gains haste until end of turn; before that, a summoning-sick Rimerunner cannot tap.
    let mut haste_engine = fresh_engine(202_036_002);
    let rimerunner = cast_permanent(
        &mut haste_engine,
        "goblin_rimerunner",
        mana_gift(0, 0, 0, 1, 0, 2),
    );
    let bear = inject_creature_with_stats(&mut haste_engine, 1, "grizzly_bears", 2, 2);
    assert!(
        apply_ability(
            &mut haste_engine,
            pid(0),
            rimerunner,
            0,
            target_object(bear)
        )
        .is_err(),
        "a summoning-sick creature cannot activate a {{T}} ability"
    );
    assert!(haste_engine.state.objects[&bear].zone == Zone::Battlefield);
    tap_snow_land(&mut haste_engine, 0, "snow-covered_forest");
    apply_ability(&mut haste_engine, pid(0), rimerunner, 1, vec![]).expect("pay {S}: gains haste");
    resolve_entire_stack_two_player(&mut haste_engine);
    assert!(haste_engine.effective_has_keyword(rimerunner, Keyword::Haste));
    apply_ability(
        &mut haste_engine,
        pid(0),
        rimerunner,
        0,
        target_object(bear),
    )
    .expect("haste permits the {T} ability on the turn it entered");
    resolve_entire_stack_two_player(&mut haste_engine);
    assert!(haste_engine.state.objects[&rimerunner].tapped);
    assert!(
        zone_view_rules_annotation_labels(&mut haste_engine, 1, bear)
            .iter()
            .any(|label| label == "Can't block")
    );
    end_active_turn(&mut haste_engine, pid(0));
    assert!(
        !zone_view_rules_annotation_labels(&mut haste_engine, 1, bear)
            .iter()
            .any(|label| label == "Can't block"),
        "the can't-block restriction lasts only until end of turn"
    );
    assert!(
        !haste_engine.effective_has_keyword(rimerunner, Keyword::Haste),
        "the haste grant expires at cleanup"
    );

    // Haste also permits attacking on the turn it entered.
    let mut attack_engine = fresh_engine(202_036_003);
    let rimerunner = cast_permanent(
        &mut attack_engine,
        "goblin_rimerunner",
        mana_gift(0, 0, 0, 1, 0, 2),
    );
    tap_snow_land(&mut attack_engine, 0, "snow-covered_forest");
    apply_ability(&mut attack_engine, pid(0), rimerunner, 1, vec![]).expect("pay {S}: gains haste");
    resolve_entire_stack_two_player(&mut attack_engine);
    reach_declare_attackers_from_main1(&mut attack_engine);
    attack_engine
        .apply_scenario_command(pid(0), &declare_attackers(vec![rimerunner]))
        .expect("haste lets the summoning-sick Rimerunner attack");
}

#[test]
fn q202_thermopod_grants_haste_and_sacrifices_a_creature_for_red_mana() {
    let mut e = fresh_engine(202_037_001);
    let thermopod = inject_permanent_on_battlefield(&mut e, 0, "thermopod");
    let fodder = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opposing_fodder = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert!(
        e.apply_scenario_command(
            pid(0),
            &activate_ability_with_costs(
                thermopod,
                1,
                vec![],
                vec![permanent_cost_selection(0, opposing_fodder)],
            )
        )
        .is_err(),
        "an opponent's creature cannot pay the sacrifice cost"
    );
    assert_eq!(e.state.objects[&opposing_fodder].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&thermopod].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    let before = player_mana(&e, 0);
    e.apply_scenario_command(
        pid(0),
        &activate_ability_with_costs(
            thermopod,
            1,
            vec![],
            vec![permanent_cost_selection(0, fodder)],
        ),
    )
    .expect("sacrifice a creature: add {R}");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&thermopod].zone, Zone::Battlefield);
    assert!(
        e.state.stack.is_empty(),
        "the targetless mana ability resolves immediately"
    );
    let after = player_mana(&e, 0);
    assert_eq!(
        (after.0, after.1, after.2, after.3, after.4, after.5),
        (
            before.0,
            before.1,
            before.2,
            before.3 + 1,
            before.4,
            before.5
        )
    );

    // Thermopod can sacrifice itself to pay the cost.
    let mut self_sac = fresh_engine(202_037_002);
    let thermopod = inject_permanent_on_battlefield(&mut self_sac, 0, "thermopod");
    let before = player_mana(&self_sac, 0);
    self_sac
        .apply_scenario_command(
            pid(0),
            &activate_ability_with_costs(
                thermopod,
                1,
                vec![],
                vec![permanent_cost_selection(0, thermopod)],
            ),
        )
        .expect("Thermopod may sacrifice itself for mana");
    assert_eq!(self_sac.state.objects[&thermopod].zone, Zone::Graveyard);
    let after = player_mana(&self_sac, 0);
    assert_eq!(after.3, before.3 + 1);
    assert!(self_sac.state.stack.is_empty());

    // {S}: gains haste until end of turn; before that, a summoning-sick Thermopod cannot attack.
    let mut haste_engine = fresh_engine(202_037_003);
    let thermopod = cast_permanent(&mut haste_engine, "thermopod", mana_gift(0, 0, 0, 1, 0, 4));
    assert!(haste_engine.state.objects[&thermopod].summoning_sick);
    tap_snow_land(&mut haste_engine, 0, "snow-covered_forest");
    apply_ability(&mut haste_engine, pid(0), thermopod, 0, vec![]).expect("pay {S}: gains haste");
    resolve_entire_stack_two_player(&mut haste_engine);
    assert!(haste_engine.effective_has_keyword(thermopod, Keyword::Haste));
    reach_declare_attackers_from_main1(&mut haste_engine);
    haste_engine
        .apply_scenario_command(pid(0), &declare_attackers(vec![thermopod]))
        .expect("haste lets the summoning-sick Thermopod attack");

    // The haste grant expires at cleanup.
    let mut expiry = fresh_engine(202_037_004);
    let thermopod = cast_permanent(&mut expiry, "thermopod", mana_gift(0, 0, 0, 1, 0, 4));
    tap_snow_land(&mut expiry, 0, "snow-covered_forest");
    apply_ability(&mut expiry, pid(0), thermopod, 0, vec![]).expect("pay {S}: gains haste");
    resolve_entire_stack_two_player(&mut expiry);
    assert!(expiry.effective_has_keyword(thermopod, Keyword::Haste));
    end_active_turn(&mut expiry, pid(0));
    assert!(!expiry.effective_has_keyword(thermopod, Keyword::Haste));
}

#[test]
fn q202_diamond_faerie_pumps_only_controlled_snow_creatures() {
    let mut e = fresh_engine(202_038_001);
    let faerie = inject_permanent_on_battlefield(&mut e, 0, "diamond_faerie");
    let own_snow = inject_creature_with_stats(&mut e, 0, "boreal_centaur", 2, 2);
    let own_non_snow = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing_snow = inject_creature_with_stats(&mut e, 1, "boreal_centaur", 2, 2);
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 1));
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    apply_ability(&mut e, pid(0), faerie, 0, vec![]).expect("pay {1}{S}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(faerie), e.effective_toughness(faerie)),
        (Some(4), Some(4)),
        "Diamond Faerie is a snow creature you control and receives its own bonus"
    );
    assert_eq!(
        (e.effective_power(own_snow), e.effective_toughness(own_snow)),
        (Some(3), Some(3)),
        "another controlled snow creature receives +1/+1"
    );
    assert_eq!(
        (
            e.effective_power(own_non_snow),
            e.effective_toughness(own_non_snow)
        ),
        (Some(2), Some(2)),
        "a controlled nonsnow creature is unaffected"
    );
    assert_eq!(
        (
            e.effective_power(opposing_snow),
            e.effective_toughness(opposing_snow)
        ),
        (Some(2), Some(2)),
        "an opponent's snow creature is unaffected"
    );

    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 1));
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    apply_ability(&mut e, pid(0), faerie, 0, vec![]).expect("second activation");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(own_snow), e.effective_toughness(own_snow)),
        (Some(4), Some(4)),
        "two activations stack"
    );
    end_active_turn(&mut e, pid(0));
    assert_eq!(
        (e.effective_power(own_snow), e.effective_toughness(own_snow)),
        (Some(2), Some(2)),
        "the bonus expires at cleanup"
    );
    assert_eq!(
        (e.effective_power(faerie), e.effective_toughness(faerie)),
        (Some(3), Some(3))
    );
}

#[test]
fn q202_mouth_of_ronom_produces_snow_mana_and_pings_a_creature_at_sacrifice_cost() {
    // {T}: Add {C} produces snow-provenance mana because Mouth of Ronom is a Snow permanent.
    let mut e = fresh_engine(202_039_001);
    let mouth = inject_permanent_on_battlefield(&mut e, 0, "mouth_of_ronom");
    let shade = inject_permanent_on_battlefield(&mut e, 0, "chilling_shade");
    apply_ability(&mut e, pid(0), mouth, 0, vec![]).expect("tap Mouth of Ronom for {C}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 1));
    assert!(e.state.objects[&mouth].tapped);
    apply_ability(&mut e, pid(0), shade, 0, vec![]).expect("the colorless snow mana pays {S}");
    assert_eq!(player_mana(&e, 0), (0, 0, 0, 0, 0, 0));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(shade), e.effective_toughness(shade)),
        (Some(2), Some(2))
    );

    // {4}{S}, {T}, Sacrifice this land: It deals 4 damage to target creature.
    let mut ping = fresh_engine(202_039_002);
    let mouth = inject_permanent_on_battlefield(&mut ping, 0, "mouth_of_ronom");
    let target = inject_creature_with_stats(&mut ping, 1, "grizzly_bears", 2, 6);
    give_mana(&mut ping, pid(0), mana_gift(0, 0, 0, 0, 0, 4));
    tap_snow_land(&mut ping, 0, "snow-covered_forest");
    apply_ability(&mut ping, pid(0), mouth, 1, target_object(target))
        .expect("activate the damage ability");
    assert_eq!(player_mana(&ping, 0), (0, 0, 0, 0, 0, 0));
    assert_eq!(
        ping.state.objects[&mouth].zone,
        Zone::Graveyard,
        "sacrificing the land is part of the activation cost"
    );
    assert_eq!(ping.state.stack.len(), 1);
    resolve_entire_stack_two_player(&mut ping);
    assert_eq!(
        ping.state.objects[&target].damage, 4,
        "the ability deals 4 damage to the target creature"
    );
    assert_eq!(ping.state.objects[&target].zone, Zone::Battlefield);
    assert_eq!(ping.state.players[1].life, 20);

    // A player or noncreature permanent is not a legal target; nothing is paid.
    let mut illegal = fresh_engine(202_039_003);
    let mouth = inject_permanent_on_battlefield(&mut illegal, 0, "mouth_of_ronom");
    let land = inject_permanent_on_battlefield(&mut illegal, 0, "forest");
    give_mana(&mut illegal, pid(0), mana_gift(0, 0, 0, 0, 0, 4));
    tap_snow_land(&mut illegal, 0, "snow-covered_forest");
    let before = player_mana(&illegal, 0);
    assert!(
        apply_ability(&mut illegal, pid(0), mouth, 1, target_player(1)).is_err(),
        "the damage ability cannot target a player"
    );
    assert!(
        apply_ability(&mut illegal, pid(0), mouth, 1, target_object(land)).is_err(),
        "the damage ability cannot target a land"
    );
    assert_eq!(player_mana(&illegal, 0), before);
    assert_eq!(illegal.state.objects[&mouth].zone, Zone::Battlefield);
    assert!(!illegal.state.objects[&mouth].tapped);
    assert!(illegal.state.stack.is_empty());

    // Stale target fizzles; the land was already sacrificed as a cost.
    let mut stale = fresh_engine(202_039_004);
    let mouth = inject_permanent_on_battlefield(&mut stale, 0, "mouth_of_ronom");
    let target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 6);
    give_mana(&mut stale, pid(0), mana_gift(0, 0, 0, 0, 0, 4));
    tap_snow_land(&mut stale, 0, "snow-covered_forest");
    apply_ability(&mut stale, pid(0), mouth, 1, target_object(target))
        .expect("activate the damage ability");
    move_permanent_to_graveyard(&mut stale, 1, target);
    resolve_entire_stack_two_player(&mut stale);
    assert_eq!(stale.state.objects[&mouth].zone, Zone::Graveyard);
    assert_eq!(stale.state.objects[&target].zone, Zone::Graveyard);
    assert_eq!(stale.state.players[1].life, 20);
    assert!(stale.state.stack.is_empty());
}

#[test]
fn q202_snow_activated_costs_reject_nonsnow_and_missing_resources() {
    // Every {S} ability rejects ordinary mana without changing state.
    let mut e = fresh_engine(202_040_001);
    let raptor = inject_permanent_on_battlefield(&mut e, 0, "frost_raptor");
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 2, 0));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), raptor, 0, vec![]).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.effective_has_keyword(raptor, Keyword::Shroud));

    let mut e = fresh_engine(202_040_002);
    let yeti = inject_permanent_on_battlefield(&mut e, 0, "ohran_yeti");
    let snow_creature = inject_creature_with_stats(&mut e, 0, "boreal_centaur", 2, 2);
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 2));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), yeti, 0, target_object(snow_creature)).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.effective_has_keyword(snow_creature, Keyword::FirstStrike));

    let mut e = fresh_engine(202_040_003);
    let pillar = inject_permanent_on_battlefield(&mut e, 0, "icebind_pillar");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "fellwar_stone");
    give_mana(&mut e, pid(0), mana_gift(0, 1, 0, 0, 0, 0));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), pillar, 0, target_object(artifact)).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.state.objects[&pillar].tapped);
    assert!(!e.state.objects[&artifact].tapped);

    let mut e = fresh_engine(202_040_004);
    let crusher = inject_permanent_on_battlefield(&mut e, 0, "phyrexian_snowcrusher");
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 1));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), crusher, 0, vec![]).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert_eq!(
        (e.effective_power(crusher), e.effective_toughness(crusher)),
        (Some(6), Some(5))
    );

    let mut e = fresh_engine(202_040_005);
    let rimerunner = inject_permanent_on_battlefield(&mut e, 0, "goblin_rimerunner");
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 1, 0));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), rimerunner, 1, vec![]).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.effective_has_keyword(rimerunner, Keyword::Haste));

    let mut e = fresh_engine(202_040_006);
    let thermopod = inject_permanent_on_battlefield(&mut e, 0, "thermopod");
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 1, 0, 0));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), thermopod, 0, vec![]).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.effective_has_keyword(thermopod, Keyword::Haste));

    let mut e = fresh_engine(202_040_007);
    let faerie = inject_permanent_on_battlefield(&mut e, 0, "diamond_faerie");
    let snow = inject_creature_with_stats(&mut e, 0, "boreal_centaur", 2, 2);
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 1));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), faerie, 0, vec![]).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert_eq!(
        (e.effective_power(snow), e.effective_toughness(snow)),
        (Some(2), Some(2))
    );

    let mut e = fresh_engine(202_040_008);
    let troll = inject_permanent_on_battlefield(&mut e, 0, "icehide_troll");
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 2, 0));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), troll, 0, vec![]).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert_eq!(
        (e.effective_power(troll), e.effective_toughness(troll)),
        (Some(2), Some(3))
    );
    assert!(!e.state.objects[&troll].tapped);

    let mut e = fresh_engine(202_040_009);
    let mouth = inject_permanent_on_battlefield(&mut e, 0, "mouth_of_ronom");
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 6);
    give_mana(&mut e, pid(0), mana_gift(0, 0, 0, 0, 0, 4));
    let before = player_mana(&e, 0);
    assert!(apply_ability(&mut e, pid(0), mouth, 1, target_object(target)).is_err());
    assert_eq!(player_mana(&e, 0), before);
    assert_eq!(e.state.objects[&mouth].zone, Zone::Battlefield);
    assert!(!e.state.objects[&mouth].tapped);
    assert_eq!(e.state.objects[&target].damage, 0);

    // Insufficient resources are rejected without spending partial costs.
    let mut e = fresh_engine(202_040_010);
    let yeti = inject_permanent_on_battlefield(&mut e, 0, "ohran_yeti");
    let snow_creature = inject_creature_with_stats(&mut e, 0, "boreal_centaur", 2, 2);
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    let before = player_mana(&e, 0);
    assert!(
        apply_ability(&mut e, pid(0), yeti, 0, target_object(snow_creature)).is_err(),
        "{{2}}{{S}} requires two generic mana in addition to the snow mana"
    );
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.effective_has_keyword(snow_creature, Keyword::FirstStrike));

    let mut e = fresh_engine(202_040_011);
    let pillar = inject_permanent_on_battlefield(&mut e, 0, "icebind_pillar");
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "fellwar_stone");
    e.state.objects.get_mut(&pillar).unwrap().tapped = true;
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    let before = player_mana(&e, 0);
    assert!(
        apply_ability(&mut e, pid(0), pillar, 0, target_object(artifact)).is_err(),
        "a tapped Pillar cannot pay {{T}}"
    );
    assert_eq!(player_mana(&e, 0), before);
    assert!(!e.state.objects[&artifact].tapped);

    let mut e = fresh_engine(202_040_012);
    let rimerunner = inject_permanent_on_battlefield(&mut e, 0, "goblin_rimerunner");
    let bear = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state.objects.get_mut(&rimerunner).unwrap().tapped = true;
    assert!(
        apply_ability(&mut e, pid(0), rimerunner, 0, target_object(bear)).is_err(),
        "a tapped Rimerunner cannot pay {{T}}"
    );
    assert!(!zone_view_rules_annotation_labels(&mut e, 1, bear)
        .iter()
        .any(|label| label == "Can't block"));

    let mut e = fresh_engine(202_040_013);
    let mouth = inject_permanent_on_battlefield(&mut e, 0, "mouth_of_ronom");
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 6);
    tap_snow_land(&mut e, 0, "snow-covered_forest");
    let before = player_mana(&e, 0);
    assert!(
        apply_ability(&mut e, pid(0), mouth, 1, target_object(target)).is_err(),
        "the damage ability needs four generic mana plus {{S}}"
    );
    assert_eq!(player_mana(&e, 0), before);
    assert_eq!(e.state.objects[&mouth].zone, Zone::Battlefield);
    assert!(!e.state.objects[&mouth].tapped);
}
