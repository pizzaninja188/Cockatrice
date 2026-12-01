//! Issue #409: actual-card scenarios for "Prevent all combat damage that would be dealt to this
//! creature" (Diamond Weapon's Immune line, Guard Gomazoa, Seraph of the Sword, Everdawn
//! Champion).
//!
//! CR 120.2a-b separate combat damage from damage dealt by spells and abilities; CR 615.1a makes
//! the static line a prevention effect. Combat damage to the creature is prevented whether it
//! attacks or blocks, it still deals its own combat damage, and noncombat damage (Lightning Bolt)
//! is dealt normally. Diamond Weapon also costs {1} less for each permanent card in its
//! controller's graveyard (CR 601.2f). Expected bodies are the printed Oracle values.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;

struct Case {
    id: &'static str,
    gift: ManaGift,
    power: u32,
    toughness: u32,
    defender: bool,
}

fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "diamond_weapon",
            gift: ManaGift {
                g: 2,
                c: 7,
                ..Default::default()
            },
            power: 8,
            toughness: 8,
            defender: false,
        },
        Case {
            id: "guard_gomazoa",
            gift: ManaGift {
                u: 1,
                c: 2,
                ..Default::default()
            },
            power: 1,
            toughness: 3,
            defender: true,
        },
        Case {
            id: "seraph_of_the_sword",
            gift: ManaGift {
                w: 1,
                c: 3,
                ..Default::default()
            },
            power: 3,
            toughness: 3,
            defender: false,
        },
        Case {
            id: "everdawn_champion",
            gift: ManaGift {
                w: 2,
                c: 1,
                ..Default::default()
            },
            power: 2,
            toughness: 2,
            defender: false,
        },
    ]
}

/// Craw Wurm (6/4) attacks into each cohort blocker; Serra Angel (4/4 flying) can block every
/// cohort attacker, fliers included. Both deal lethal combat damage to all but Diamond Weapon.
const WURM: (&str, u32) = ("craw_wurm", 4);
const ANGEL: (&str, u32) = ("serra_angel", 4);

fn put_fixture_creature(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    put_creature_on_battlefield(e, player, card)
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("island", &[])]);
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

fn cast_case(e: &mut GameEngine, case: &Case) -> u32 {
    let card = inject_card_into_hand(e, 0, case.id);
    let gift = &case.gift;
    give_mana(
        e,
        0,
        ManaGift {
            w: gift.w,
            u: gift.u,
            b: gift.b,
            r: gift.r,
            g: gift.g,
            c: gift.c,
        },
    );
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("{}: cast for its printed cost: {error:?}", case.id));
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Battlefield,
        "{}",
        case.id
    );
    assert_eq!(e.effective_power(card), Some(case.power), "{}", case.id);
    assert_eq!(
        e.effective_toughness(card),
        Some(case.toughness),
        "{}",
        case.id
    );
    card
}

fn to_declare_attackers(e: &mut GameEngine, active: i32) {
    e.apply_scenario_command(active, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
}

fn finish_combat_damage(e: &mut GameEngine, active: i32, defender: i32) {
    e.apply_scenario_command(active, &pass())
        .expect("active player passes declare blockers");
    e.apply_scenario_command(defender, &pass())
        .expect("defender passes to combat damage");
}

fn assert_opponent_took(e: &GameEngine, opponent: u32, toughness: u32, case: &Case) {
    if case.power >= toughness {
        assert_eq!(
            e.state.objects[&opponent].zone,
            Zone::Graveyard,
            "{}: its own combat damage still destroys the other creature",
            case.id
        );
    } else {
        assert_eq!(
            e.state.objects[&opponent].damage, case.power,
            "{}: it still deals its own combat damage",
            case.id
        );
    }
}

#[test]
fn issue_409_cohort_takes_no_combat_damage_while_blocking() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(4_090_100 + index as u64);
        let protected = cast_case(&mut e, &case);
        end_active_turn(&mut e, 0);
        advance_to_main1_from_game_start(&mut e);
        let wurm = put_fixture_creature(&mut e, 1, WURM.0);
        to_declare_attackers(&mut e, 1);
        e.apply_scenario_command(1, &declare_attackers(vec![wurm]))
            .expect("the wurm attacks");
        pass_both_players(&mut e);
        e.apply_scenario_command(
            0,
            &declare_blockers(vec![BlockPair {
                attacker_id: wurm,
                blocker_id: protected,
            }]),
        )
        .unwrap_or_else(|error| panic!("{}: blocks: {error:?}", case.id));
        finish_combat_damage(&mut e, 1, 0);

        assert_eq!(
            e.state.objects[&protected].zone,
            Zone::Battlefield,
            "{}: survives lethal combat damage",
            case.id
        );
        assert_eq!(
            e.state.objects[&protected].damage, 0,
            "{}: combat damage to it is prevented",
            case.id
        );
        assert_eq!(
            e.state.players[0].life, 20,
            "{}: no damage tramples over",
            case.id
        );
        assert_opponent_took(&e, wurm, WURM.1, &case);
    }
}

#[test]
fn issue_409_cohort_takes_no_combat_damage_while_attacking_and_defender_cannot_attack() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(4_090_200 + index as u64);
        let protected = cast_case(&mut e, &case);
        // Fixture shortcut: summoning sickness is not under test here.
        e.state.objects.get_mut(&protected).unwrap().summoning_sick = false;
        let angel = put_fixture_creature(&mut e, 1, ANGEL.0);
        to_declare_attackers(&mut e, 0);
        let declared = e.apply_scenario_command(0, &declare_attackers(vec![protected]));
        if case.defender {
            assert!(declared.is_err(), "{}: defender cannot attack", case.id);
            assert_eq!(e.state.objects[&protected].damage, 0, "{}", case.id);
            continue;
        }
        declared.unwrap_or_else(|error| panic!("{}: attacks: {error:?}", case.id));
        pass_both_players(&mut e);
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: protected,
                blocker_id: angel,
            }]),
        )
        .expect("Serra Angel blocks");
        finish_combat_damage(&mut e, 0, 1);

        assert_eq!(
            e.state.objects[&protected].zone,
            Zone::Battlefield,
            "{}: survives the blocker's combat damage",
            case.id
        );
        assert_eq!(
            e.state.objects[&protected].damage, 0,
            "{}: combat damage to it is prevented",
            case.id
        );
        assert_opponent_took(&e, angel, ANGEL.1, &case);
    }
}

#[test]
fn issue_409_cohort_still_takes_noncombat_damage_and_its_prevention_leaves_with_it() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(4_090_300 + index as u64);
        let protected = cast_case(&mut e, &case);
        assert!(
            e.state
                .damage_prevention_effects
                .iter()
                .any(|effect| effect.source_id == Some(protected)),
            "{}: its static prevention is active on the battlefield",
            case.id
        );
        inject_card_into_hand(&mut e, 0, "lightning_bolt");
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&e, 0, "lightning_bolt");
        e.apply_scenario_command(0, &cast_spell(slot, target_object(protected)))
            .unwrap_or_else(|error| panic!("{}: Bolt targets it: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);

        if case.toughness > 3 {
            assert_eq!(
                e.state.objects[&protected].damage, 3,
                "{}: Bolt's noncombat damage is dealt",
                case.id
            );
            assert_eq!(e.state.objects[&protected].zone, Zone::Battlefield);
        } else {
            assert_eq!(
                e.state.objects[&protected].zone,
                Zone::Graveyard,
                "{}: lethal noncombat damage destroys it",
                case.id
            );
            assert!(
                !e.state
                    .damage_prevention_effects
                    .iter()
                    .any(|effect| effect.source_id == Some(protected)),
                "{}: the static prevention ends when it leaves the battlefield",
                case.id
            );
        }
    }
}

#[test]
fn issue_409_diamond_weapon_costs_one_less_for_each_permanent_card_in_your_graveyard() {
    let mut e = engine(4_090_400);
    // Three permanent cards and one instant in its controller's graveyard; the opponent's
    // permanent cards do not count. Expected cost: {7}{G}{G} - {3} = {4}{G}{G}.
    for card in ["forest", "grizzly_bears", "craw_wurm", "lightning_bolt"] {
        inject_graveyard_card(&mut e, 0, card);
    }
    for card in ["grizzly_bears", "hill_giant"] {
        inject_graveyard_card(&mut e, 1, card);
    }
    let weapon = inject_card_into_hand(&mut e, 0, "diamond_weapon");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 2,
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "diamond_weapon");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .is_err(),
        "{{3}}{{G}}{{G}} is one short: the instant and the opponent's cards do not count"
    );
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&weapon].zone, Zone::Hand);

    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(&e, 0, "diamond_weapon");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("{4}{G}{G} casts Diamond Weapon");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&weapon].zone, Zone::Battlefield);
    assert_eq!(
        {
            let pool = &e.state.players[0].mana_pool.unrestricted();
            pool.green + pool.colorless
        },
        0,
        "exactly six mana was spent"
    );
}
