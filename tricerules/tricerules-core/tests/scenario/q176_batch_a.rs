//! Actual-card scenarios for the queue-v176 three-family batch.
//!
//! * `q176-01-protection-choice-spells`: Gods Willing, Center Soul, Emerge Unscathed, Shelter.
//! * `q176-02-flashback-simple-spells`: Homestead Courage, Flaring Pain, Dreams of Laguna,
//!   Faithful Mending.
//! * `q176-03-cycling-two-spells`: Without Weakness, Stinging Shot, Fend Off, Rebuild.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules consequence, never a
//! value read back from the definition under test.
//!
//! CR 115.1/115.1d/601.2c (targets), 118.3 (mana costs), 119.3 (life gain), 121.1-121.2 (draws),
//! 402.2/514.1 (cleanup discard and hand size), 419.5/605.3a (cycling and mana abilities),
//! 601.2b/702.34a-d (flashback alternative cost and exile), 608.2b (stale targets), 608.2c
//! (printed order), 611.2a/514.2 (until-end-of-turn effects), 614.1a/615.1a/615.3 (prevention),
//! 701.9a-b (discard), 701.22 (scry), 701.25 (surveil), 702.16a-f (protection), 702.29a-b
//! (cycling), 702.88 (Rebound), 120.3 (damage), 122.1 (counters) and 514.2 (cleanup expiry).
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword, ProtectionQuality};
use tricerules_cards::Color;
use tricerules_core::state::ResolutionContinuation;
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{
    AbilitySourceZone, ActivateAbility, BlockPair, CastMethod, CastSpell, ChoiceKind,
    ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRef, TargetRefKind,
};

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pool(e: &GameEngine) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[0].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        None,
        true,
    )
    .expect("new game");
    advance_to_main1_from_game_start(&mut e);
    for player in 0..2 {
        let mut removed: Vec<u32> = Vec::new();
        removed.append(&mut e.state.players[player].hand);
        removed.extend(e.state.players[player].library.iter().copied());
        e.state.players[player].library.clear();
        removed.append(&mut e.state.players[player].graveyard);
        for oid in removed {
            if let Some(object) = e.state.objects.get_mut(&oid) {
                object.zone = Zone::Exile;
            }
        }
    }
    e
}

fn seat_on_top(e: &mut GameEngine, player: usize, card_ids: &[&str]) -> Vec<u32> {
    let object_ids: Vec<u32> = card_ids
        .iter()
        .map(|card_id| inject_library_card(e, player, card_id))
        .collect();
    e.state.players[player]
        .library
        .retain(|object_id| !object_ids.contains(object_id));
    for object_id in object_ids.iter().rev() {
        e.state.players[player].library.push_front(*object_id);
    }
    object_ids
}

fn permanent_target(object_id: u32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id,
        kind: TargetRefKind::Permanent as i32,
        ..Default::default()
    }]
}

fn player_target(player_id: i32) -> Vec<TargetRef> {
    vec![TargetRef {
        object_id: player_id as u32,
        kind: TargetRefKind::Player as i32,
        ..Default::default()
    }]
}

fn cast_from_hand(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, payment);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("{card_id}: cast: {error:?}"));
    card
}

fn flashback_cast(e: &GameEngine, object_id: u32, targets: Vec<TargetRef>) -> RuledCommand {
    let generation = e
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Flashback as i32,
            source: Some(graveyard_cast_source(object_id, generation)),
            targets,
            ..Default::default()
        })),
    }
}

fn hand_ability(e: &GameEngine, source: u32) -> RuledCommand {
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
            ability_index: 0,
            ..Default::default()
        })),
    }
}

fn choose_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn assert_protection_choice_pending(e: &GameEngine, player: i32) {
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("protection color choice is pending");
    assert_eq!(pending.deciding_player, player);
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );
    let ResolutionContinuation::AuthoredBranch { branch, .. } = &pending.continuation else {
        panic!("protection colors are authored resolution branches");
    };
    assert_eq!(branch.branches.len(), 5, "exactly five colors");
    for (index, label) in ["White", "Blue", "Black", "Red", "Green"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            branch.branches[index].fallback_label(),
            label,
            "color choice index {index}"
        );
    }
}

fn choose_protection(e: &mut GameEngine, player: i32, index: u32) {
    assert_protection_choice_pending(e, player);
    e.apply_scenario_command(player, &choose_branch(index))
        .expect("choose the protection color");
}

fn pass_until_choice(e: &mut GameEngine) -> tricerules_proto::ruled::v1::RuledEventBatch {
    let mut last = e.initial_response_batch();
    for _ in 0..24 {
        if e.state.pending_resolution.is_some() {
            return last;
        }
        let actor = e.state.priority_player_id();
        last = e
            .apply_scenario_command(actor, &pass())
            .expect("pass toward a resolution choice");
    }
    panic!("no resolution choice parked");
}

fn advance_to_next_own_upkeep(e: &mut GameEngine, controller: i32) {
    for player in 0..2 {
        for _ in 0..4 {
            inject_library_card(e, player, "forest");
        }
    }
    while e.state.turn_step != TurnStep::Main1 {
        pass_priority_round(e);
    }
    end_active_turn(e, controller);
    assert_eq!(e.state.active_player_id(), 1 - controller);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    pass_priority_round(e);
    pass_priority_round(e);
    assert_eq!(e.state.turn_step, TurnStep::Main1);
    end_active_turn(e, 1 - controller);
    assert_eq!(e.state.turn_step, TurnStep::Upkeep);
    assert_eq!(e.state.active_player_id(), controller);
}

fn accept_rebound_cast(
    e: &mut GameEngine,
    controller: i32,
    card_id: &str,
    targets: Vec<TargetRef>,
) -> u32 {
    pass_until_choice(e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Rebound offer is pending");
    assert_eq!(pending.deciding_player, controller);
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::SpecialCast);
    let prompt_id = pending.resolution_prompt_id.get();
    let object_id = pending.presentation.candidates[0];
    let generation = e.state.zone_change_generation[&object_id];
    assert_eq!(
        e.state.objects[&object_id].card_id, card_id,
        "the exact exiled card is offered"
    );
    let legal = e.initial_response_batch();
    let action = legal.legal_by_player[&controller]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == object_id)
        .cloned()
        .expect("current free Rebound cast offer");
    assert_eq!(
        action.source_zone,
        tricerules_proto::ruled::v1::CastSourceZone::Exile as i32
    );
    assert_eq!(
        action.cast_method,
        tricerules_proto::ruled::v1::CastMethod::Permission as i32
    );
    assert_eq!(action.cost, "", "Rebound waives the mana cost");
    let announcement = rv1::SpellCastAnnouncement {
        source: Some(exile_cast_source(object_id, generation)),
        face_index: action.face_index,
        cast_method: action.cast_method,
        casting_permission_id: action.casting_permission_id,
        targets,
        ..Default::default()
    };
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: prompt_id,
                decision: rv1::ResolutionChoiceDecision::CastSpell as i32,
                spell_cast_announcement: Some(announcement),
                ..Default::default()
            })),
        },
    )
    .expect("accept the free Rebound offer");
    let pending_cast = e
        .state
        .pending_spell_cast
        .as_ref()
        .expect("accepted Rebound cast awaits payment commit");
    assert!(pending_cast.resolution_time_offer);
    let transaction_id = pending_cast.transaction_id;
    let revision = e.state.command_index;
    let preview = e.preview_payment_scenario(
        controller,
        &rv1::PreviewPayment {
            transaction_id,
            revision,
            commit_spell_cast: Some(rv1::CommitSpellCast {
                transaction_id,
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    assert!(preview.valid && preview.complete, "{preview:?}");
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::CommitSpellCast(rv1::CommitSpellCast {
                transaction_id,
                payment: preview.selection,
                restricted_mana: preview.restricted_mana,
            })),
        },
    )
    .expect("commit the free Rebound cast");
    assert!(e.state.pending_spell_cast.is_none());
    assert!(e.state.pending_resolution.is_none());
    object_id
}

fn decline_rebound_offer(e: &mut GameEngine, controller: i32) {
    pass_until_choice(e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Rebound offer is pending");
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::SpecialCast);
    let prompt_id = pending.resolution_prompt_id.get();
    e.apply_scenario_command(
        controller,
        &RuledCommand {
            cmd: Some(Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
                resolution_prompt_id: prompt_id,
                decision: rv1::ResolutionChoiceDecision::Decline as i32,
                ..Default::default()
            })),
        },
    )
    .expect("decline the optional Rebound cast");
    assert!(e.state.pending_resolution.is_none());
}

fn protection_contains(e: &GameEngine, creature: u32, color: Color) -> bool {
    e.characteristics(creature)
        .expect("creature characteristics")
        .protections
        .contains(&ProtectionQuality::Color(color))
}

const PROTECTION_CARDS: [(&str, ManaGift); 4] = [
    (
        "gods_willing",
        ManaGift {
            w: 1,
            u: 0,
            b: 0,
            r: 0,
            g: 0,
            c: 0,
        },
    ),
    (
        "center_soul",
        ManaGift {
            w: 1,
            u: 0,
            b: 0,
            r: 0,
            g: 0,
            c: 1,
        },
    ),
    (
        "emerge_unscathed",
        ManaGift {
            w: 1,
            u: 0,
            b: 0,
            r: 0,
            g: 0,
            c: 0,
        },
    ),
    (
        "shelter",
        ManaGift {
            w: 1,
            u: 0,
            b: 0,
            r: 0,
            g: 0,
            c: 1,
        },
    ),
];

// ============================================================================
// Family 01: protection-choice spells
// ============================================================================

#[test]
fn q176_canary_protection_simplest_shelter_grants_chosen_protection_and_draws() {
    let mut e = engine(176_010_001);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let top = seat_on_top(&mut e, 0, &["island", "mountain"]);
    let card = cast_from_hand(
        &mut e,
        0,
        "shelter",
        mana(1, 0, 0, 0, 0, 1),
        permanent_target(bear),
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{W}} cost"
    );
    pass_both_players(&mut e);
    choose_protection(&mut e, 0, 0);
    assert!(
        protection_contains(&e, bear, Color::White),
        "the chosen color is white"
    );
    assert_eq!(
        e.state.objects[&top[0]].zone,
        Zone::Hand,
        "Shelter draws one card after granting protection from white"
    );
    assert_eq!(e.state.objects[&top[1]].zone, Zone::Library);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q176_canary_protection_hardest_gods_willing_protects_and_scries() {
    let mut e = engine(176_010_002);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let top = seat_on_top(&mut e, 0, &["island", "mountain"]);
    let card = cast_from_hand(
        &mut e,
        0,
        "gods_willing",
        mana(1, 0, 0, 0, 0, 0),
        permanent_target(bear),
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{W}} cost");
    pass_both_players(&mut e);
    choose_protection(&mut e, 0, 1);
    assert!(protection_contains(&e, bear, Color::Blue));
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Scry 1 parks a library-top choice");
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::LibraryTop);
    assert_eq!((pending.presentation.min, pending.presentation.max), (0, 1));
    assert_eq!(pending.presentation.candidates, vec![top[0]]);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the scried card on the bottom");
    assert_eq!(
        e.state.players[0].library.back().copied(),
        Some(top[0]),
        "the chosen card moves to the bottom"
    );
    assert_eq!(e.state.players[0].library.front().copied(), Some(top[1]));
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.stack.is_empty());
}

#[test]
fn q176_protection_choice_cards_cast_at_exact_costs_and_apply_each_color() {
    let colors = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ];
    for (card_index, (card_id, payment)) in PROTECTION_CARDS.into_iter().enumerate() {
        for (color_index, color) in colors.into_iter().enumerate() {
            let mut e = engine(176_011_000 + (card_index * 10 + color_index) as u64);
            let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
            let top = seat_on_top(&mut e, 0, &["island", "mountain"]);
            let card = cast_from_hand(&mut e, 0, card_id, payment, permanent_target(bear));
            assert_eq!(
                pool(&e),
                (0, 0, 0, 0, 0, 0),
                "{card_id}: exact printed cost"
            );
            pass_both_players(&mut e);
            choose_protection(&mut e, 0, color_index as u32);
            assert!(
                protection_contains(&e, bear, color),
                "{card_id}: chosen color {color:?}"
            );
            match card_id {
                "gods_willing" => {
                    let pending = e
                        .state
                        .pending_resolution
                        .as_ref()
                        .expect("Gods Willing scry stays pending");
                    assert_eq!(pending.presentation.choice_kind, ChoiceKind::LibraryTop);
                    e.apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
                        .expect("keep the scried card on top");
                    assert_eq!(
                        e.state.objects[&top[0]].zone,
                        Zone::Library,
                        "keeping the scried card does not draw it"
                    );
                    assert_eq!(
                        e.state.players[0].library.front().copied(),
                        Some(top[0]),
                        "the kept card stays on top"
                    );
                    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
                }
                "shelter" => {
                    assert_eq!(
                        e.state.objects[&top[0]].zone,
                        Zone::Hand,
                        "Shelter draws one card"
                    );
                    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
                }
                "center_soul" | "emerge_unscathed" => {
                    assert_eq!(
                        e.state.objects[&card].zone,
                        Zone::Exile,
                        "{card_id}: a resolving hand-cast Rebound spell is exiled"
                    );
                }
                other => panic!("unknown card {other}"),
            }
            assert!(e.state.pending_resolution.is_none(), "{card_id}");
            assert!(e.state.stack.is_empty(), "{card_id}");
            end_active_turn(&mut e, 0);
            assert!(
                !protection_contains(&e, bear, color),
                "{card_id}: protection from {color:?} expires at cleanup"
            );
        }
    }
}

#[test]
fn q176_protection_choice_cards_reject_wrong_targets_costs_and_stale_targets() {
    for (index, (card_id, payment)) in PROTECTION_CARDS.into_iter().enumerate() {
        // Opponent-owned creatures and players are not legal targets.
        for invalid in [false, true] {
            let mut e = engine(176_012_000 + (index * 10) as u64 + u64::from(invalid));
            let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
            let card = inject_card_into_hand(&mut e, 0, card_id);
            give_mana(&mut e, 0, payment);
            let slot = hand_index_for_card(&e, 0, card_id);
            let targets = if invalid {
                player_target(1)
            } else {
                permanent_target(opponent)
            };
            assert!(
                e.apply_scenario_command(0, &cast_spell(slot, targets))
                    .is_err(),
                "{card_id}: illegal target must be rejected"
            );
            assert_eq!(e.state.objects[&card].zone, Zone::Hand);
            assert_eq!(
                pool(&e),
                (payment.w, payment.u, payment.b, payment.r, payment.g, payment.c)
            );
            assert!(e.state.stack.is_empty());
        }

        // Underfunded casts are rejected atomically.
        let mut e = engine(176_012_100 + index as u64);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let card = inject_card_into_hand(&mut e, 0, card_id);
        let short = if payment.c > 0 {
            ManaGift {
                w: payment.w,
                ..Default::default()
            }
        } else {
            ManaGift::default()
        };
        give_mana(&mut e, 0, short);
        let slot = hand_index_for_card(&e, 0, card_id);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, permanent_target(bear)))
                .is_err(),
            "{card_id}: underfunded cast must be rejected"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert_eq!(
            pool(&e),
            (short.w, short.u, short.b, short.r, short.g, short.c)
        );
        assert!(e.state.stack.is_empty());

        // A stale sole target fizzles the whole spell, including Scry/Draw/Rebound.
        let mut e = engine(176_012_200 + index as u64);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let library = seat_on_top(&mut e, 0, &["island", "mountain"]);
        let card = cast_from_hand(&mut e, 0, card_id, payment, permanent_target(bear));
        move_permanent_to_graveyard(&mut e, 0, bear);
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Graveyard,
            "{card_id}: failed resolution never rebounds"
        );
        assert!(e.state.pending_resolution.is_none(), "{card_id}");
        assert!(e.state.players[0].hand.is_empty(), "{card_id}: no draw");
        assert_eq!(
            e.state.players[0].library.len(),
            2,
            "{card_id}: no scry or draw occurred"
        );
        for top in &library {
            assert_eq!(
                e.state.objects[top].zone,
                Zone::Library,
                "{card_id}: library cards remain in place"
            );
        }
        if matches!(card_id, "center_soul" | "emerge_unscathed") {
            advance_to_next_own_upkeep(&mut e, 0);
            assert!(
                e.state.stack.iter().all(|item| !item.is_triggered),
                "{card_id}: failed resolution schedules no Rebound trigger"
            );
            assert!(e.state.pending_resolution.is_none(), "{card_id}");
        }
    }
}

#[test]
fn q176_protection_choice_spells_enforce_the_chosen_color() {
    for (index, (card_id, payment)) in PROTECTION_CARDS.into_iter().enumerate() {
        // Chosen red prevents red damage and rejects red target selection.
        let mut e = engine(176_014_000 + (index * 10) as u64);
        let protected = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 3, 3);
        let bystander = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 3, 3);
        seat_on_top(&mut e, 0, &["island"]);
        cast_from_hand(&mut e, 0, card_id, payment, permanent_target(protected));
        pass_both_players(&mut e);
        choose_protection(&mut e, 0, 3);
        if card_id == "gods_willing" {
            let pending = e
                .state
                .pending_resolution
                .as_ref()
                .expect("Gods Willing scry stays pending");
            assert_eq!(pending.presentation.choice_kind, ChoiceKind::LibraryTop);
            e.apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
                .expect("keep the scried card on top");
        }
        assert!(protection_contains(&e, protected, Color::Red));

        let pyroclasm = inject_card_into_hand(&mut e, 0, "pyroclasm");
        give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 1));
        let slot = hand_index_for_card(&e, 0, "pyroclasm");
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast Pyroclasm");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&protected].damage, 0,
            "{card_id}: protection from red prevents Pyroclasm's red damage"
        );
        assert_eq!(
            e.state.objects[&bystander].damage, 2,
            "{card_id}: an unprotected creature still takes the red damage"
        );
        assert_eq!(e.state.objects[&pyroclasm].zone, Zone::Graveyard);

        let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
        give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
        let slot = hand_index_for_card(&e, 0, "lightning_bolt");
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, permanent_target(protected)))
                .is_err(),
            "{card_id}: protection from red rejects red spell targeting"
        );
        assert_eq!(e.state.objects[&bolt].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());

        // Chosen blue rejects blue spell targeting as well.
        let mut e = engine(176_014_500 + index as u64);
        let protected = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        seat_on_top(&mut e, 0, &["island"]);
        cast_from_hand(&mut e, 0, card_id, payment, permanent_target(protected));
        pass_both_players(&mut e);
        choose_protection(&mut e, 0, 1);
        if card_id == "gods_willing" {
            let pending = e
                .state
                .pending_resolution
                .as_ref()
                .expect("Gods Willing scry stays pending");
            assert_eq!(pending.presentation.choice_kind, ChoiceKind::LibraryTop);
            e.apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
                .expect("keep the scried card on top");
        }
        assert!(protection_contains(&e, protected, Color::Blue));
        let unsummon = inject_card_into_hand(&mut e, 0, "unsummon");
        give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 0));
        let slot = hand_index_for_card(&e, 0, "unsummon");
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, permanent_target(protected)))
                .is_err(),
            "{card_id}: protection from the chosen color rejects targeting by that color"
        );
        assert_eq!(e.state.objects[&unsummon].zone, Zone::Hand);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q176_protection_rebound_cards_offer_free_recast_at_next_upkeep() {
    for (index, (card_id, payment)) in PROTECTION_CARDS
        .into_iter()
        .filter(|(id, _)| matches!(*id, "center_soul" | "emerge_unscathed"))
        .enumerate()
    {
        let mut e = engine(176_013_000 + index as u64);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let card = cast_from_hand(&mut e, 0, card_id, payment, permanent_target(bear));
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{card_id}: exact cost");
        pass_both_players(&mut e);
        choose_protection(&mut e, 0, 3);
        assert!(protection_contains(&e, bear, Color::Red));
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Exile,
            "{card_id}: hand cast resolves to exile"
        );

        advance_to_next_own_upkeep(&mut e, 0);
        assert_eq!(e.state.stack.len(), 1, "{card_id}: Rebound trigger");
        let recast = accept_rebound_cast(&mut e, 0, card_id, permanent_target(bear));
        assert_eq!(recast, card, "{card_id}: the same card is recast");
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{card_id}: free recast");
        pass_both_players(&mut e);
        choose_protection(&mut e, 0, 4);
        assert!(
            !protection_contains(&e, bear, Color::Red),
            "{card_id}: the first turn's protection expired at cleanup"
        );
        assert!(protection_contains(&e, bear, Color::Green));
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Graveyard,
            "{card_id}: a spell cast from exile goes to its owner's graveyard"
        );
        assert!(e.state.pending_resolution.is_none());
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q176_protection_rebound_declined_offer_stays_exiled() {
    for (index, (card_id, payment)) in [
        ("center_soul", mana(1, 0, 0, 0, 0, 1)),
        ("emerge_unscathed", mana(1, 0, 0, 0, 0, 0)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = engine(176_013_100 + index as u64);
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let card = cast_from_hand(&mut e, 0, card_id, payment, permanent_target(bear));
        pass_both_players(&mut e);
        choose_protection(&mut e, 0, 2);
        assert_eq!(e.state.objects[&card].zone, Zone::Exile);
        advance_to_next_own_upkeep(&mut e, 0);
        assert_eq!(e.state.stack.len(), 1, "{card_id}: Rebound trigger");
        decline_rebound_offer(&mut e, 0);
        assert_eq!(e.state.objects[&card].zone, Zone::Exile);
        while e.state.turn_step != TurnStep::Main1 {
            pass_priority_round(&mut e);
        }
        end_active_turn(&mut e, 0);
        pass_priority_round(&mut e);
        pass_priority_round(&mut e);
        end_active_turn(&mut e, 1);
        assert_eq!(e.state.turn_step, TurnStep::Upkeep);
        assert!(e.state.stack.iter().all(|item| !item.is_triggered));
        assert!(e.state.pending_resolution.is_none());
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Exile,
            "{card_id}: declined Rebound stays exiled with no retry"
        );
    }
}

// ============================================================================
// Family 02: flashback simple spells
// ============================================================================

#[test]
fn q176_canary_flashback_simplest_homestead_courage_counters_and_vigilance() {
    let mut e = engine(176_020_001);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "homestead_courage",
        mana(1, 0, 0, 0, 0, 0),
        permanent_target(bear),
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{W}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(3), Some(3)),
        "the +1/+1 counter applies"
    );
    assert!(e.effective_has_keyword(bear, Keyword::Vigilance));
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    e.apply_scenario_command(0, &flashback_cast(&e, card, permanent_target(bear)))
        .expect("cast Homestead Courage with flashback");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{W}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(4), Some(4))
    );
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "CR 702.34d: flashback exiles the spell"
    );
    end_active_turn(&mut e, 0);
    assert!(!e.effective_has_keyword(bear, Keyword::Vigilance));
    assert_eq!(
        e.state.objects[&bear].counter_count(CounterKind::PlusOnePlusOne),
        2
    );
}

#[test]
fn q176_canary_flashback_hardest_dreams_of_laguna_surveils_and_flashbacks() {
    let mut e = engine(176_020_002);
    let top = seat_on_top(&mut e, 0, &["storm_crow", "grizzly_bears", "island"]);
    let card = cast_from_hand(
        &mut e,
        0,
        "dreams_of_laguna",
        mana(0, 1, 0, 0, 0, 1),
        vec![],
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{U}} cost"
    );
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("Surveil 1 parks a choice");
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::LibraryLook);
    assert_eq!((pending.presentation.min, pending.presentation.max), (0, 1));
    assert_eq!(pending.presentation.candidates, vec![top[0]]);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![top[0]]))
        .expect("put the surveyed card into the graveyard");
    assert_eq!(e.state.objects[&top[0]].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&top[1]].zone,
        Zone::Hand,
        "then draw one card"
    );
    assert_eq!(e.state.objects[&top[2]].zone, Zone::Library);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    let flashback_top = seat_on_top(&mut e, 0, &["forest", "plains"]);
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 3));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("cast Dreams of Laguna with flashback");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{3}}{{U}}"
    );
    pass_both_players(&mut e);
    let pending = e
        .state
        .pending_resolution
        .as_ref()
        .expect("flashback surveil parks a choice");
    assert_eq!(pending.presentation.choice_kind, ChoiceKind::LibraryLook);
    e.apply_scenario_command(0, &submit_resolution_choice(Vec::new()))
        .expect("keep the surveyed card on top");
    assert_eq!(
        e.state.objects[&flashback_top[0]].zone,
        Zone::Hand,
        "the kept card is then drawn"
    );
    assert_eq!(
        e.state.objects[&card].zone,
        Zone::Exile,
        "the flashback spell is exiled"
    );
    assert!(
        e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
            .is_err(),
        "an exiled flashback card cannot be recast"
    );
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q176_flaring_pain_stops_prevention_and_flashbacks() {
    let mut e = engine(176_021_001);
    e.state.add_damage_prevention_shield(1, 3);
    let card = cast_from_hand(&mut e, 0, "flaring_pain", mana(0, 0, 0, 1, 0, 1), vec![]);
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{R}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(
        !e.state.damage_prevention_prohibitions.is_empty(),
        "damage cannot be prevented this turn"
    );

    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("cast Flaring Pain with flashback");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{R}}"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(!e.state.damage_prevention_prohibitions.is_empty());

    let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, player_target(1)))
        .expect("cast Lightning Bolt");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "full three damage");
    assert_eq!(
        e.state.remaining_damage_prevention(1),
        3,
        "unpreventable damage does not consume the prevention shield"
    );
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);
    end_active_turn(&mut e, 0);
    assert!(
        e.state.damage_prevention_prohibitions.is_empty(),
        "the prohibition expires at cleanup"
    );
}

#[test]
fn q176_faithful_mending_gains_draws_discards_and_flashbacks() {
    let mut e = engine(176_022_001);
    let drawn = seat_on_top(&mut e, 0, &["grizzly_bears", "storm_crow", "island"]);
    let known_a = inject_card_into_hand(&mut e, 0, "forest");
    let known_b = inject_card_into_hand(&mut e, 0, "plains");
    let card = inject_card_into_hand(&mut e, 0, "faithful_mending");
    give_mana(&mut e, 0, mana(1, 1, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "faithful_mending");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast Faithful Mending");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{W}}{{U}} cost"
    );
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("discard two choice");
    assert_eq!(choice.deciding_player_id, 0);
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!((choice.min, choice.max), (2, 2));
    assert!(choice.public_reveal.is_none(), "the hand stays private");
    assert!(choice.candidate_object_ids.contains(&known_a));
    assert!(choice.candidate_object_ids.contains(&drawn[0]));
    assert_eq!(e.state.players[0].life, 22, "gain 2 life first");
    assert_eq!(e.state.objects[&card].zone, Zone::Stack);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![known_a, drawn[0]]))
        .expect("discard two cards");
    assert_eq!(e.state.objects[&known_a].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&drawn[0]].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&drawn[1]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&known_b].zone, Zone::Hand);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    let second_drawn = seat_on_top(&mut e, 0, &["grizzly_bears", "storm_crow"]);
    give_mana(&mut e, 0, mana(1, 1, 0, 0, 0, 1));
    e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
        .expect("cast Faithful Mending with flashback");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed flashback {{1}}{{W}}{{U}}"
    );
    let batch = pass_both_players_with_batch(&mut e);
    let choice = find_resolution_choice(&batch).expect("flashback discard two choice");
    assert_eq!(choice.choice_kind(), ChoiceKind::HandCards);
    assert_eq!((choice.min, choice.max), (2, 2));
    assert_eq!(e.state.players[0].life, 24);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![known_b, drawn[1]]))
        .expect("discard two cards after flashback");
    assert_eq!(e.state.objects[&known_b].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&drawn[1]].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&second_drawn[0]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&second_drawn[1]].zone, Zone::Hand);
    assert_eq!(e.state.objects[&card].zone, Zone::Exile);
    assert!(
        e.apply_scenario_command(0, &flashback_cast(&e, card, vec![]))
            .is_err(),
        "the exiled spell cannot be flashed back again"
    );
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

#[test]
fn q176_flashback_spells_reject_opponent_targets_underfunded_casts_and_stale_targets() {
    let cases = [
        ("homestead_courage", mana(1, 0, 0, 0, 0, 0)),
        ("flaring_pain", mana(0, 0, 0, 1, 0, 1)),
        ("dreams_of_laguna", mana(0, 1, 0, 0, 0, 1)),
        ("faithful_mending", mana(1, 1, 0, 0, 0, 0)),
    ];
    for (index, (card_id, payment)) in cases.into_iter().enumerate() {
        // Underfunded normal cast.
        let mut e = engine(176_023_000 + index as u64);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let card = inject_card_into_hand(&mut e, 0, card_id);
        give_mana(&mut e, 0, ManaGift::default());
        let slot = hand_index_for_card(&e, 0, card_id);
        let targets = if card_id == "homestead_courage" {
            permanent_target(own)
        } else {
            vec![]
        };
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, targets))
                .is_err(),
            "{card_id}: underfunded normal cast must be rejected"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
        assert!(e.state.stack.is_empty());

        // Underfunded flashback cast (Homestead Courage supplies its legal target so
        // rejection is isolated to the unpaid flashback cost).
        let mut e = engine(176_023_100 + index as u64);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let gy = inject_graveyard_card(&mut e, 0, card_id);
        let targets = if card_id == "homestead_courage" {
            permanent_target(own)
        } else {
            vec![]
        };
        give_mana(&mut e, 0, ManaGift::default());
        assert!(
            e.apply_scenario_command(0, &flashback_cast(&e, gy, targets))
                .is_err(),
            "{card_id}: underfunded flashback must be rejected"
        );
        assert_eq!(e.state.objects[&gy].zone, Zone::Graveyard);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0));
        assert!(e.state.stack.is_empty());
        let _ = payment;
    }

    // Homestead Courage targets only a creature you control.
    let mut e = engine(176_023_200);
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "homestead_courage");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 0));
    let slot = hand_index_for_card(&e, 0, "homestead_courage");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, permanent_target(opponent)))
            .is_err(),
        "opponent creature is not a legal target"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e), (1, 0, 0, 0, 0, 0));

    // A stale sole target fizzles Homestead Courage before the counter or vigilance.
    let mut e = engine(176_023_201);
    let doomed = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "homestead_courage",
        mana(1, 0, 0, 0, 0, 0),
        permanent_target(doomed),
    );
    move_permanent_to_graveyard(&mut e, 0, doomed);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&bystander].counter_count(CounterKind::PlusOnePlusOne),
        0
    );
    assert!(!e.effective_has_keyword(bystander, Keyword::Vigilance));
    assert!(e.state.pending_resolution.is_none());
    assert!(e.state.stack.is_empty());
}

// ============================================================================
// Family 03: cycling {2} spells
// ============================================================================

const CYCLING_CARDS: [(&str, ManaGift); 4] = [
    (
        "without_weakness",
        ManaGift {
            w: 0,
            u: 0,
            b: 1,
            r: 0,
            g: 0,
            c: 1,
        },
    ),
    (
        "stinging_shot",
        ManaGift {
            w: 0,
            u: 0,
            b: 0,
            r: 0,
            g: 1,
            c: 0,
        },
    ),
    (
        "fend_off",
        ManaGift {
            w: 1,
            u: 0,
            b: 0,
            r: 0,
            g: 0,
            c: 1,
        },
    ),
    (
        "rebuild",
        ManaGift {
            w: 0,
            u: 1,
            b: 0,
            r: 0,
            g: 0,
            c: 2,
        },
    ),
];

#[test]
fn q176_canary_cycling_simplest_rebuild_returns_all_artifacts() {
    let mut e = engine(176_030_001);
    let own_artifact = inject_permanent_on_battlefield(&mut e, 0, "bone_saw");
    let foreign_artifact = inject_creature_under_foreign_control(&mut e, 1, 0, "ornithopter");
    let opponent_artifact = inject_permanent_on_battlefield(&mut e, 1, "trusty_machete");
    let graveyard_artifact = inject_graveyard_card(&mut e, 0, "bone_saw");
    let hand_artifact = inject_card_into_hand(&mut e, 0, "trusty_machete");
    let own_creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent_creature = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = cast_from_hand(&mut e, 0, "rebuild", mana(0, 1, 0, 0, 0, 2), vec![]);
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{2}}{{U}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own_artifact].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own_artifact));
    assert_eq!(e.state.objects[&opponent_artifact].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&opponent_artifact));
    assert_eq!(
        e.state.objects[&foreign_artifact].zone,
        Zone::Hand,
        "owned by player 1 even though controlled by player 0"
    );
    assert!(
        e.state.players[1].hand.contains(&foreign_artifact),
        "artifact returns to its owner's hand, not its controller's"
    );
    assert_eq!(
        e.state.objects[&graveyard_artifact].zone,
        Zone::Graveyard,
        "the 2019-06-14 ruling confirms artifacts outside the battlefield stay put"
    );
    assert_eq!(e.state.objects[&hand_artifact].zone, Zone::Hand);
    assert_eq!(e.state.objects[&own_creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&opponent_creature].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    let cycler = inject_card_into_hand(&mut e, 0, "rebuild");
    let drawn = seat_on_top(&mut e, 0, &["grizzly_bears"]);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability(&e, cycler))
        .expect("activate Cycling {2}");
    assert_eq!(e.state.objects[&cycler].zone, Zone::Graveyard);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact Cycling {{2}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&drawn[0]].zone, Zone::Hand);
}

#[test]
fn q176_canary_cycling_hardest_fend_off_prevents_combat_damage_and_cycles() {
    let mut e = engine(176_030_002);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    pass_both_players(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare blocker");

    let card = inject_card_into_hand(&mut e, 0, "fend_off");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "fend_off");
    e.apply_scenario_command(0, &cast_spell(slot, permanent_target(attacker)))
        .expect("cast Fend Off");
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{W}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(!e.state.damage_prevention_effects.is_empty());
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&blocker].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&blocker].damage, 0,
        "attacker's damage prevented"
    );
    assert_eq!(
        e.state.objects[&attacker].zone,
        Zone::Graveyard,
        "the blocker's 2 combat damage is still dealt to the attacker"
    );
    assert_eq!(e.state.players[1].life, 20);

    let cycler = inject_card_into_hand(&mut e, 0, "fend_off");
    let drawn = seat_on_top(&mut e, 0, &["grizzly_bears"]);
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
    e.apply_scenario_command(0, &hand_ability(&e, cycler))
        .expect("activate Cycling {2}");
    assert_eq!(e.state.objects[&cycler].zone, Zone::Graveyard);
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact Cycling {{2}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&drawn[0]].zone, Zone::Hand);
}

#[test]
fn q176_cycling_two_cards_cycle_for_exact_cost_and_draw_one() {
    for (index, (card_id, _)) in CYCLING_CARDS.into_iter().enumerate() {
        let mut e = engine(176_031_000 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, card_id);
        let drawn = seat_on_top(&mut e, 0, &["grizzly_bears"]);
        let hand_before = e.state.players[0].hand.len();
        let library_before = e.state.players[0].library.len();
        let opponent_hand_before = e.state.players[1].hand.clone();
        let opponent_library_before = e.state.players[1].library.clone();
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
        e.apply_scenario_command(0, &hand_ability(&e, card))
            .unwrap_or_else(|error| panic!("{card_id}: cycle: {error:?}"));
        assert_eq!(
            e.state.objects[&card].zone,
            Zone::Graveyard,
            "{card_id}: cycling discards itself as a cost"
        );
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "{card_id}: exact {{2}} cost");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&drawn[0]].zone,
            Zone::Hand,
            "{card_id}: cycling draws exactly one card"
        );
        assert_eq!(e.state.players[0].hand.len(), hand_before);
        assert_eq!(e.state.players[0].library.len(), library_before - 1);
        assert!(!e.state.players[0].hand.contains(&card));
        assert_eq!(e.state.players[1].hand, opponent_hand_before);
        assert_eq!(e.state.players[1].library, opponent_library_before);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q176_cycling_two_cards_reject_underfunded_cycling_and_reuse() {
    for (index, (card_id, _)) in CYCLING_CARDS.into_iter().enumerate() {
        let mut e = engine(176_031_100 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, card_id);
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 1));
        assert!(
            e.apply_scenario_command(0, &hand_ability(&e, card))
                .is_err(),
            "{card_id}: one mana cannot pay Cycling {{2}}"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert_eq!(pool(&e), (0, 0, 0, 0, 0, 1));
        assert!(e.state.stack.is_empty());

        let mut e = engine(176_031_200 + index as u64);
        let card = inject_card_into_hand(&mut e, 0, card_id);
        seat_on_top(&mut e, 0, &["grizzly_bears"]);
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
        e.apply_scenario_command(0, &hand_ability(&e, card))
            .expect("activate Cycling {2}");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert!(e.state.stack.is_empty());
        give_mana(&mut e, 0, mana(0, 0, 0, 0, 0, 2));
        assert!(
            e.apply_scenario_command(0, &hand_ability(&e, card))
                .is_err(),
            "{card_id}: a discarded card cannot cycle again from hand even when funded"
        );
        assert_eq!(
            pool(&e),
            (0, 0, 0, 0, 0, 2),
            "{card_id}: rejected reuse spends nothing"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q176_cycling_two_without_weakness_grants_indestructible_and_rejects_opponents() {
    let mut e = engine(176_032_001);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "without_weakness",
        mana(0, 0, 1, 0, 0, 1),
        permanent_target(bear),
    );
    assert_eq!(
        pool(&e),
        (0, 0, 0, 0, 0, 0),
        "exact printed {{1}}{{B}} cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(e.effective_has_keyword(bear, Keyword::Indestructible));
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    let murder = inject_card_into_hand(&mut e, 0, "murder");
    give_mana(&mut e, 0, mana(0, 0, 2, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, permanent_target(bear)))
        .expect("cast Murder on the indestructible creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Battlefield,
        "indestructible prevents destroy"
    );
    assert_eq!(e.state.objects[&murder].zone, Zone::Graveyard);
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(bear, Keyword::Indestructible),
        "the grant expires at cleanup"
    );
}

#[test]
fn q176_cycling_two_stinging_shot_puts_three_minus_counters_on_flying_creature() {
    let mut e = engine(176_032_101);
    let flyer = inject_creature_with_stats(&mut e, 1, "storm_crow", 5, 5);
    let nonflyer = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "stinging_shot",
        mana(0, 0, 0, 0, 1, 0),
        permanent_target(flyer),
    );
    assert_eq!(pool(&e), (0, 0, 0, 0, 0, 0), "exact printed {{G}} cost");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&flyer].counter_count(CounterKind::MinusOneMinusOne),
        3
    );
    assert_eq!(
        (e.effective_power(flyer), e.effective_toughness(flyer)),
        (Some(2), Some(2))
    );
    assert_eq!(
        e.state.objects[&nonflyer].counter_count(CounterKind::MinusOneMinusOne),
        0
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
}

#[test]
fn q176_fend_off_targets_opponent_creature_and_does_not_prevent_noncombat_damage() {
    let mut e = engine(176_032_201);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 5, 5);
    let card = cast_from_hand(
        &mut e,
        0,
        "fend_off",
        mana(1, 0, 0, 0, 0, 1),
        permanent_target(target),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(!e.state.damage_prevention_effects.is_empty());

    let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");
    give_mana(&mut e, 0, mana(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 0, "lightning_bolt");
    e.apply_scenario_command(0, &cast_spell(slot, permanent_target(target)))
        .expect("cast Lightning Bolt");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].zone,
        Zone::Battlefield,
        "the 5/5 survives the noncombat 3 damage that combat-only prevention did not stop"
    );
    assert_eq!(e.state.objects[&target].damage, 3);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);
    assert!(
        !e.state.damage_prevention_effects.is_empty(),
        "the combat-only prevention still remains while its creature is on the battlefield"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
    assert!(
        e.state.damage_prevention_effects.is_empty(),
        "the prevention expires at cleanup while its target is still on the battlefield"
    );
}

#[test]
fn q176_cycling_two_spells_reject_underfunded_casts_wrong_targets_and_stale_targets() {
    // Underfunded normal casts: only the generic component is paid where printed.
    let underfunded = [
        (
            "without_weakness",
            ManaGift {
                b: 1,
                ..Default::default()
            },
        ),
        ("stinging_shot", ManaGift::default()),
        (
            "fend_off",
            ManaGift {
                w: 1,
                ..Default::default()
            },
        ),
        (
            "rebuild",
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        ),
    ];
    for (index, (card_id, short)) in underfunded.into_iter().enumerate() {
        let mut e = engine(176_033_000 + index as u64);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let card = inject_card_into_hand(&mut e, 0, card_id);
        give_mana(&mut e, 0, short);
        let slot = hand_index_for_card(&e, 0, card_id);
        let targets = if card_id == "rebuild" {
            vec![]
        } else {
            permanent_target(own)
        };
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, targets))
                .is_err(),
            "{card_id}: underfunded cast must be rejected"
        );
        assert_eq!(e.state.objects[&card].zone, Zone::Hand);
        assert_eq!(
            pool(&e),
            (short.w, short.u, short.b, short.r, short.g, short.c),
            "{card_id}: rejected cast spends nothing"
        );
        assert!(e.state.stack.is_empty());
    }

    // Wrong-target scope checks.
    let mut e = engine(176_033_100);
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "without_weakness");
    give_mana(&mut e, 0, mana(0, 0, 1, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "without_weakness");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, permanent_target(opponent)))
            .is_err(),
        "Without Weakness requires a creature you control"
    );
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, player_target(1)))
            .is_err(),
        "Without Weakness does not target players"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e), (0, 0, 1, 0, 0, 1));

    let mut e = engine(176_033_101);
    let nonflyer = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "stinging_shot");
    give_mana(&mut e, 0, mana(0, 0, 0, 0, 1, 0));
    let slot = hand_index_for_card(&e, 0, "stinging_shot");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, permanent_target(nonflyer)))
            .is_err(),
        "Stinging Shot requires a creature with flying"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e), (0, 0, 0, 0, 1, 0));

    let mut e = engine(176_033_102);
    let card = inject_card_into_hand(&mut e, 0, "fend_off");
    give_mana(&mut e, 0, mana(1, 0, 0, 0, 0, 1));
    let slot = hand_index_for_card(&e, 0, "fend_off");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, player_target(1)))
            .is_err(),
        "Fend Off targets only a creature"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);

    let mut e = engine(176_033_103);
    let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = inject_card_into_hand(&mut e, 0, "rebuild");
    give_mana(&mut e, 0, mana(0, 1, 0, 0, 0, 2));
    let slot = hand_index_for_card(&e, 0, "rebuild");
    assert!(
        e.apply_scenario_command(0, &cast_spell(slot, permanent_target(own)))
            .is_err(),
        "Rebuild is untargeted and rejects a supplied target"
    );
    assert_eq!(e.state.objects[&card].zone, Zone::Hand);
    assert_eq!(pool(&e), (0, 1, 0, 0, 0, 2));

    // Stale-target fizzles for each targeted cycling spell.
    let mut e = engine(176_033_200);
    let doomed = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "without_weakness",
        mana(0, 0, 1, 0, 0, 1),
        permanent_target(doomed),
    );
    move_permanent_to_graveyard(&mut e, 0, doomed);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(!e.effective_has_keyword(bystander, Keyword::Indestructible));

    let mut e = engine(176_033_201);
    let flyer = inject_creature_with_stats(&mut e, 1, "storm_crow", 3, 3);
    let card = cast_from_hand(
        &mut e,
        0,
        "stinging_shot",
        mana(0, 0, 0, 0, 1, 0),
        permanent_target(flyer),
    );
    move_permanent_to_graveyard(&mut e, 1, flyer);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);

    let mut e = engine(176_033_202);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let card = cast_from_hand(
        &mut e,
        0,
        "fend_off",
        mana(1, 0, 0, 0, 0, 1),
        permanent_target(target),
    );
    move_permanent_to_graveyard(&mut e, 0, target);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&card].zone, Zone::Graveyard);
    assert!(e.state.damage_prevention_effects.is_empty());
    assert!(e.state.pending_resolution.is_none());
}
