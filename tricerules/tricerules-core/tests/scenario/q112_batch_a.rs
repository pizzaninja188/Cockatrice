//! Actual-card scenarios for the queue-v112 three-shape batch.
//!
//! * `01-cascade-creatures`: Bloodbraid Elf, Boarding Party, Annoyed Altisaur, Heralds of Tzeentch;
//! * `02-aura-trample`: Audacity, Setessan Training, Yavimaya's Embrace;
//! * `03-team-haste`: Emblem of the Warmind, Fires of Yavimaya, Samut, Hazoret's Champion.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
//!
//! CR 702.85a-c: cascade triggers on cast, exiles through the first cheaper nonland card, offers only
//! that card without paying its mana cost, and bottoms the rest. CR 702.9 (flying), 702.10a-b
//! (haste), 702.17a-c (reach) and 702.19a-b (trample). CR 303.4a (Aura attach), 603.6a (entry
//! trigger), 603.6c/700.4 (a battlefield-to-graveyard move), 613.1b (control), 613.1f (layer 6),
//! 613.4c (layer 7c), 611.2a/514.2 (until-end-of-turn expiry), 701.21a (sacrifice) and 704.5m.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use std::collections::HashSet;
use tricerules_cards::Keyword;
use tricerules_core::{AttachmentRecipient, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{ChoiceKind, ResolutionChoiceDecision, RuledCommand, TargetRef};

fn engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", own),
        deck_with("forest", opposing),
    ]);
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

fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let id = inject_card_into_hand(e, player, card);
    give_mana(e, player as i32, mana);
    let slot = hand_index_for_card(e, player, card);
    semantic::accepted(e, player as i32, &cast_spell(slot, targets));
    id
}

fn set_library_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect::<Vec<_>>();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn resolve_declining_offers(e: &mut GameEngine) {
    for _ in 0..32 {
        answer_simultaneous_entry_order_in_engine_order(e);
        answer_trigger_order_in_engine_order(e);
        if e.state.pending_resolution.is_some() {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(ResolutionChoiceDecision::Decline),
            )
            .expect("decline the optional offer");
            continue;
        }
        if e.state.stack.is_empty() {
            return;
        }
        pass_both_players(e);
    }
    panic!("the stack did not resolve");
}

fn cascade_trigger(e: &GameEngine) -> &tricerules_core::state::StackItem {
    e.state
        .stack
        .iter()
        .find(|item| item.ability_text.as_deref() == Some("Cascade"))
        .expect("Cascade trigger on the stack")
}

struct CascadeCase {
    id: &'static str,
    mana: ManaGift,
    mana_value: u32,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
}

fn cascade_cases() -> [CascadeCase; 4] {
    [
        // {2}{R}{G}
        CascadeCase {
            id: "bloodbraid_elf",
            mana: ManaGift {
                r: 1,
                g: 1,
                c: 2,
                ..Default::default()
            },
            mana_value: 4,
            power: 3,
            toughness: 2,
            keywords: &[Keyword::Haste],
        },
        // {5}{R}
        CascadeCase {
            id: "boarding_party",
            mana: ManaGift {
                r: 1,
                c: 5,
                ..Default::default()
            },
            mana_value: 6,
            power: 6,
            toughness: 3,
            keywords: &[Keyword::Haste],
        },
        // {5}{G}{G}
        CascadeCase {
            id: "annoyed_altisaur",
            mana: ManaGift {
                g: 2,
                c: 5,
                ..Default::default()
            },
            mana_value: 7,
            power: 6,
            toughness: 5,
            keywords: &[Keyword::Reach, Keyword::Trample],
        },
        // {4}{U}
        CascadeCase {
            id: "heralds_of_tzeentch",
            mana: ManaGift {
                u: 1,
                c: 4,
                ..Default::default()
            },
            mana_value: 5,
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Flying],
        },
    ]
}

// ============================================================================
// Family 01: cascade creatures
// ============================================================================

#[test]
fn q112_cascade_canary_simplest_bloodbraid_elf() {
    let mut e = engine(112_010_001, &["bloodbraid_elf"], &[]);
    let opt = set_library_top(&mut e, 0, &["opt"])[0];
    let library_before = e.state.players[0].library.len();
    cast_from_hand(
        &mut e,
        0,
        "bloodbraid_elf",
        ManaGift {
            r: 1,
            g: 1,
            c: 2,
            ..Default::default()
        },
        vec![],
    );
    assert_eq!(
        cascade_trigger(&e)
            .triggered_ability
            .as_ref()
            .expect("trigger")
            .effect,
        [tricerules_cards::primitives::SpellEffectKind::Cascade {
            source_mana_value: 4
        }],
        "CR 702.85a: cascade compares the printed mana value"
    );
    pass_both_players(&mut e);
    let offer = e
        .state
        .pending_resolution
        .as_ref()
        .expect("cascade offers the cheaper card");
    assert_eq!(offer.deciding_player, 0);
    assert_eq!(offer.presentation.choice_kind, ChoiceKind::SpecialCast);
    assert_eq!(offer.presentation.candidates, [opt]);
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the free cast");
    resolve_declining_offers(&mut e);

    assert_eq!(e.state.players[0].library.len(), library_before);
    let bottom: HashSet<u32> = e.state.players[0]
        .library
        .iter()
        .rev()
        .take(1)
        .copied()
        .collect();
    assert_eq!(
        bottom,
        HashSet::from([opt]),
        "the declined card is bottomed"
    );
    let elf = battlefield_object_for_card(&e, 0, "bloodbraid_elf");
    assert_eq!(e.state.objects[&elf].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(elf), e.effective_toughness(elf)),
        (Some(3), Some(2)),
        "printed 3/2"
    );
    assert!(
        e.effective_has_keyword(elf, Keyword::Haste),
        "printed Haste"
    );
}

#[test]
fn q112_cascade_hardest_annoyed_altisaur() {
    let mut e = engine(112_010_002, &["annoyed_altisaur"], &[]);
    let cohort = set_library_top(&mut e, 0, &["forest", "grizzly_bears", "opt"]);
    let library_before = e.state.players[0].library.len();
    let altisaur = cast_from_hand(
        &mut e,
        0,
        "annoyed_altisaur",
        ManaGift {
            g: 2,
            c: 5,
            ..Default::default()
        },
        vec![],
    );
    assert_eq!(
        cascade_trigger(&e)
            .triggered_ability
            .as_ref()
            .expect("trigger")
            .effect,
        [tricerules_cards::primitives::SpellEffectKind::Cascade {
            source_mana_value: 7
        }],
        "printed mana value seven"
    );
    pass_both_players(&mut e);
    let offer = e.state.pending_resolution.as_ref().expect("cascade offer");
    assert_eq!(
        offer.presentation.candidates,
        [cohort[1]],
        "the land is passed and the walk stops at the first cheaper nonland"
    );
    e.apply_scenario_command(
        0,
        &submit_resolution_decision(ResolutionChoiceDecision::Decline),
    )
    .expect("decline the free cast");
    resolve_declining_offers(&mut e);

    assert_eq!(e.state.players[0].library.len(), library_before);
    let bottom: HashSet<u32> = e.state.players[0]
        .library
        .iter()
        .rev()
        .take(2)
        .copied()
        .collect();
    assert_eq!(
        bottom,
        HashSet::from([cohort[0], cohort[1]]),
        "the passed land and the found card are bottomed"
    );
    assert_eq!(
        e.state.players[0].library.front().copied(),
        Some(cohort[2]),
        "the card after the cascade hit stays on top"
    );
    assert_eq!(e.state.objects[&altisaur].zone, Zone::Battlefield);
    assert_eq!(
        (e.effective_power(altisaur), e.effective_toughness(altisaur)),
        (Some(6), Some(5)),
        "printed 6/5"
    );
    assert!(
        e.effective_has_keyword(altisaur, Keyword::Reach),
        "printed Reach"
    );
    assert!(
        e.effective_has_keyword(altisaur, Keyword::Trample),
        "printed Trample"
    );
}

#[test]
fn q112_cascade_each_member_enters_with_printed_body_and_keywords() {
    for (index, case) in cascade_cases().into_iter().enumerate() {
        let mut e = engine(112_011_000 + index as u64, &[case.id], &[]);
        let opt = set_library_top(&mut e, 0, &["opt"])[0];
        cast_from_hand(&mut e, 0, case.id, case.mana, vec![]);
        assert_eq!(
            cascade_trigger(&e)
                .triggered_ability
                .as_ref()
                .expect("trigger")
                .effect,
            [tricerules_cards::primitives::SpellEffectKind::Cascade {
                source_mana_value: case.mana_value
            }],
            "{}: printed mana value {}",
            case.id,
            case.mana_value
        );
        pass_both_players(&mut e);
        let offer = e.state.pending_resolution.as_ref().expect("cascade offer");
        assert_eq!(offer.presentation.candidates, [opt], "{}", case.id);
        e.apply_scenario_command(
            0,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline the free cast");
        resolve_declining_offers(&mut e);
        let source = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.power), Some(case.toughness)),
            "{}: printed body",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(source, *keyword),
                "{}: printed {keyword:?}",
                case.id
            );
        }
    }
}

#[test]
fn q112_cascade_heralds_accepts_the_free_cast() {
    let mut e = engine(112_012_001, &["heralds_of_tzeentch"], &[]);
    let cohort = set_library_top(&mut e, 0, &["grizzly_bears"]);
    cast_from_hand(
        &mut e,
        0,
        "heralds_of_tzeentch",
        ManaGift {
            u: 1,
            c: 4,
            ..Default::default()
        },
        vec![],
    );
    pass_both_players(&mut e);
    let pending = e.state.pending_resolution.as_ref().expect("cascade offer");
    let prompt = pending.resolution_prompt_id.get();
    let found = pending.presentation.candidates[0];
    assert_eq!(found, cohort[0]);
    let generation = e.state.zone_change_generation[&found];
    let action = e.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == found)
        .cloned()
        .expect("Cascade publishes the qualifying free cast");
    let announcement = rv1::CastSpell {
        source: Some(exile_cast_source(found, generation)),
        face_index: action.face_index,
        cast_method: action.cast_method,
        casting_permission_id: action.casting_permission_id,
        ..Default::default()
    };
    let command = RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
            resolution_prompt_id: prompt,
            decision: ResolutionChoiceDecision::CastSpell as i32,
            cast_spell: Some(announcement),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &command)
        .expect("cast the found card for free");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&found].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&found].card_id, "grizzly_bears",
        "the offered card is the found cheaper creature"
    );
    let herald = battlefield_object_for_card(&e, 0, "heralds_of_tzeentch");
    assert_eq!(
        (e.effective_power(herald), e.effective_toughness(herald)),
        (Some(3), Some(3)),
        "printed 3/3"
    );
    assert!(
        e.effective_has_keyword(herald, Keyword::Flying),
        "printed Flying"
    );
    let mana = &e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            mana.white,
            mana.blue,
            mana.black,
            mana.red,
            mana.green,
            mana.colorless
        ),
        (0, 0, 0, 0, 0, 0),
        "the cascade cast paid no mana"
    );
}

// ============================================================================
// Family 02: aura trample
// ============================================================================

fn init_aura_engine(seed: u64, card: &str) -> GameEngine {
    engine(seed, &[card], &[])
}

#[test]
fn q112_aura_trample_canary_simplest_setessan_training() {
    let mut e = init_aura_engine(112_020_001, "setessan_training");
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "setessan_training");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 2,
            ..Default::default()
        },
    );
    let before = e.state.players[0].hand.len();
    let slot = hand_index_for_card(&e, 0, "setessan_training");
    semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].hand.len(),
        before,
        "the Aura leaves the hand and its entry draw replaces it"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(2)),
        "printed +1/+0 on a 2/2"
    );
    assert!(
        e.effective_has_keyword(bear, Keyword::Trample),
        "printed trample"
    );
    let aura = battlefield_object_for_card(&e, 0, "setessan_training");
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bear))
    );
}

#[test]
fn q112_aura_trample_each_member_pumps_and_grants_trample() {
    for (index, (id, power, toughness, mana)) in [
        (
            "audacity",
            2,
            0,
            ManaGift {
                g: 1,
                ..Default::default()
            },
        ),
        (
            "setessan_training",
            1,
            0,
            ManaGift {
                g: 2,
                ..Default::default()
            },
        ),
        (
            "yavimayas_embrace",
            2,
            2,
            ManaGift {
                g: 1,
                u: 2,
                c: 5,
                ..Default::default()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = init_aura_engine(112_021_000 + index as u64, id);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        cast_from_hand(&mut e, 0, id, mana, target_object(bear));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(2 + power), Some(2 + toughness)),
            "{}: printed pump",
            id
        );
        assert!(
            e.effective_has_keyword(bear, Keyword::Trample),
            "{}: printed trample",
            id
        );
        let aura = battlefield_object_for_card(&e, 0, id);
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(bear)),
            "{}: attached after resolution",
            id
        );
    }
}

#[test]
fn q112_aura_trample_audacity_pumps_and_draws_when_it_leaves() {
    let mut e = init_aura_engine(112_022_001, "audacity");
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_from_hand(
        &mut e,
        0,
        "audacity",
        ManaGift {
            g: 1,
            ..Default::default()
        },
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(2)),
        "printed +2/+0"
    );
    assert!(
        e.effective_has_keyword(bear, Keyword::Trample),
        "printed trample"
    );

    let hand_before = e.state.players[0].hand.len();
    cast_from_hand(
        &mut e,
        0,
        "murder",
        ManaGift {
            b: 2,
            c: 1,
            ..Default::default()
        },
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    assert_eq!(
        e.state.players[0].hand.len(),
        hand_before + 1,
        "the self-graveyard trigger draws exactly one card"
    );
}

#[test]
fn q112_aura_trample_fizzled_auras_do_not_trigger() {
    for (index, id) in ["audacity", "setessan_training"].into_iter().enumerate() {
        let mut e = init_aura_engine(112_023_000 + index as u64, id);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        inject_card_into_hand(&mut e, 0, id);
        give_mana(
            &mut e,
            0,
            ManaGift {
                g: 2,
                ..Default::default()
            },
        );
        let before = e.state.players[0].hand.len();
        let slot = hand_index_for_card(&e, 0, id);
        semantic::accepted(&mut e, 0, &cast_spell(slot, target_object(bear)));

        // Respond while the Aura is on the stack: the only target leaves, so the Aura is put into
        // its owner's graveyard from the stack and neither the entry draw nor the self-graveyard
        // draw may trigger.
        inject_card_into_hand(&mut e, 0, "murder");
        give_mana(
            &mut e,
            0,
            ManaGift {
                b: 2,
                c: 1,
                ..Default::default()
            },
        );
        let murder = hand_index_for_card(&e, 0, "murder");
        semantic::accepted(&mut e, 0, &cast_spell(murder, target_object(bear)));
        resolve_entire_stack_two_player(&mut e);

        assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard, "{}", id);
        let aura = e.state.players[0]
            .graveyard
            .iter()
            .find(|oid| e.state.objects[oid].card_id == id)
            .copied();
        assert!(
            aura.is_some(),
            "{}: the fizzled Aura is in the graveyard",
            id
        );
        assert_eq!(
            e.state.players[0].hand.len(),
            before - 1,
            "{}: the Aura and Murder leave the hand with no draw",
            id
        );
    }
}

#[test]
fn q112_aura_trample_yavimayas_embrace_controls_and_restores() {
    let mut e = init_aura_engine(112_024_001, "yavimayas_embrace");
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let aura = cast_from_hand(
        &mut e,
        0,
        "yavimayas_embrace",
        ManaGift {
            g: 1,
            u: 2,
            c: 5,
            ..Default::default()
        },
        target_object(bear),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bear].owner, 1, "ownership never changes");
    assert_eq!(e.state.objects[&bear].controller, 0, "the Aura controls it");
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4)),
        "printed +2/+2 on a 2/2"
    );
    assert!(
        e.effective_has_keyword(bear, Keyword::Trample),
        "printed trample"
    );
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(bear))
    );

    // Bounce the Aura; the owner regains control and the pump ends.
    inject_card_into_hand(&mut e, 0, "boomerang");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let boomerang = hand_index_for_card(&e, 0, "boomerang");
    semantic::accepted(&mut e, 0, &cast_spell(boomerang, target_object(aura)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&aura].zone, Zone::Hand);
    assert_eq!(e.state.objects[&bear].controller, 1);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "the pump ends with the Aura"
    );
    assert!(
        !e.effective_has_keyword(bear, Keyword::Trample),
        "trample ends with the Aura"
    );
}

// ============================================================================
// Family 03: team haste
// ============================================================================

fn advance_main1_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
}

#[test]
fn q112_team_haste_canary_simplest_samut() {
    let mut e = engine(112_030_001, &["samut,_hazorets_champion"], &[]);
    cast_from_hand(
        &mut e,
        0,
        "samut,_hazorets_champion",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let samut = battlefield_object_for_card(&e, 0, "samut,_hazorets_champion");
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.state
        .objects
        .get_mut(&samut)
        .expect("samut")
        .summoning_sick = true;
    e.state.objects.get_mut(&own).expect("own").summoning_sick = true;
    assert!(
        e.effective_has_keyword(samut, Keyword::Haste),
        "Samut grants haste to itself"
    );
    assert!(
        e.effective_has_keyword(own, Keyword::Haste),
        "Samut grants haste to another creature you control"
    );

    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![samut]))
        .expect("a haste creature can attack while summoning sick");
    assert!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .attacking
            .contains(&samut),
        "Samut is an attacker"
    );
}

#[test]
fn q112_team_haste_each_member_grants_haste() {
    for (index, id) in [
        "emblem_of_the_warmind",
        "fires_of_yavimaya",
        "samut,_hazorets_champion",
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(112_031_000 + index as u64, &[id], &[]);
        let own_a = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let own_b = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        let target = if id == "emblem_of_the_warmind" {
            target_object(own_a)
        } else {
            vec![]
        };
        let mana = match id {
            "emblem_of_the_warmind" => ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
            "fires_of_yavimaya" => ManaGift {
                r: 1,
                g: 1,
                c: 1,
                ..Default::default()
            },
            _ => ManaGift {
                r: 1,
                c: 1,
                ..Default::default()
            },
        };
        let _source = cast_from_hand(&mut e, 0, id, mana, target);
        resolve_entire_stack_two_player(&mut e);
        for creature in [own_a, own_b] {
            assert!(
                e.effective_has_keyword(creature, Keyword::Haste),
                "{}: controlled creature has haste",
                id
            );
        }
        assert!(
            !e.effective_has_keyword(opponent, Keyword::Haste),
            "{}: an opponent's creature does not have haste",
            id
        );
        if id == "samut,_hazorets_champion" {
            let source = battlefield_object_for_card(&e, 0, id);
            assert!(
                e.effective_has_keyword(source, Keyword::Haste),
                "Samut grants haste to itself"
            );
        }
    }
}

#[test]
fn q112_team_haste_emblem_haste_is_independent_of_the_enchanted_creature() {
    let mut e = engine(112_032_001, &["emblem_of_the_warmind"], &[]);
    let enchanted = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let other = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _emblem = cast_from_hand(
        &mut e,
        0,
        "emblem_of_the_warmind",
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
        target_object(enchanted),
    );
    resolve_entire_stack_two_player(&mut e);
    let emblem = battlefield_object_for_card(&e, 0, "emblem_of_the_warmind");
    assert_eq!(
        e.state.objects[&emblem].attached_to,
        Some(AttachmentRecipient::Object(enchanted))
    );
    assert!(
        e.effective_has_keyword(other, Keyword::Haste),
        "the anthem does not reference the enchanted creature"
    );
    assert!(
        e.effective_has_keyword(enchanted, Keyword::Haste),
        "the enchanted creature is also controlled"
    );
    assert!(
        !e.effective_has_keyword(opponent, Keyword::Haste),
        "an opponent's creature is outside the anthem"
    );
}

#[test]
fn q112_team_haste_fires_sacrifice_pump() {
    let mut e = engine(112_033_001, &["fires_of_yavimaya"], &[]);
    let _fires = cast_from_hand(
        &mut e,
        0,
        "fires_of_yavimaya",
        ManaGift {
            r: 1,
            g: 1,
            c: 1,
            ..Default::default()
        },
        vec![],
    );
    resolve_entire_stack_two_player(&mut e);
    let fires = battlefield_object_for_card(&e, 0, "fires_of_yavimaya");
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        e.effective_has_keyword(bear, Keyword::Haste),
        "the static anthem is active"
    );

    let activation = activate_ability_for(&e, fires, 0, target_object(bear));
    semantic::accepted(&mut e, 0, &activation);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&fires].zone, Zone::Graveyard);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4)),
        "printed +2/+2"
    );
    assert!(
        !e.effective_has_keyword(bear, Keyword::Haste),
        "the sacrificed anthem stops granting haste"
    );

    end_active_turn(&mut e, 0);
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "the until-end-of-turn pump expires during cleanup"
    );
}
