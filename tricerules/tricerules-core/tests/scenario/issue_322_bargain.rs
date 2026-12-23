//! Issue #322 — Bargain is an optional cast-time sacrifice whose receipt drives spell text.
//!
//! Oracle text is pinned in the matching card definitions. CR 601.2b/f and 118.8 govern the
//! optional additional cost, CR 607.2i links that choice to the resolution instructions, CR
//! 702.166 defines Bargain, and CR 707.2 preserves announced spell-copy choices.
use super::helpers::choose_trigger_object;
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{Keyword, ObjectCastCostKind};
use tricerules_core::state::CastCostObjectReceipt;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{self as rv1, CostObjectRef, CostObjectRefs};

fn bargain_selection(engine: &GameEngine, permanent: u32) -> CastCostGroupSelection {
    CastCostGroupSelection {
        group_index: 0,
        option_index: 0,
        battlefield_objects: Some(CostObjectRefs {
            objects: vec![CostObjectRef {
                object_id: permanent,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&permanent)
                    .copied()
                    .unwrap_or(0),
            }],
        }),
        ..Default::default()
    }
}

#[test]
fn archons_glory_applies_its_conditional_keywords_only_after_bargain() {
    for bargained in [false, true] {
        let mut engine = engine_at_main1(322_001, None);
        let target = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let treasure = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
        let spell = inject_card_into_hand(&mut engine, 0, "archons_glory");
        engine.state.players[0].mana_pool.ordinary_mut().white = 1;

        let costs = if bargained {
            vec![bargain_selection(&engine, treasure)]
        } else {
            vec![]
        };
        engine
            .apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(
                    hand_index_for_card(&engine, 0, "archons_glory"),
                    target_object(target),
                    costs,
                ),
            )
            .expect("Archon's Glory casts with or without Bargain");
        let receipt = engine
            .state
            .stack
            .last()
            .unwrap()
            .cast_cost_receipts
            .first();
        assert_eq!(receipt.is_some(), bargained);
        if let Some(receipt) = receipt {
            assert_eq!(receipt.object_cost_kind, Some(ObjectCastCostKind::Bargain));
            assert!(matches!(
                receipt.objects.as_slice(),
                [CastCostObjectReceipt::ChosenPermanent { object_id, .. }] if *object_id == treasure
            ));
        }
        resolve_entire_stack_two_player(&mut engine);

        assert_eq!(engine.effective_power(target), Some(4));
        assert_eq!(
            engine.effective_has_keyword(target, Keyword::Flying),
            bargained
        );
        assert_eq!(
            engine.effective_has_keyword(target, Keyword::Lifelink),
            bargained
        );
        assert_eq!(engine.state.objects[&spell].zone, Zone::Graveyard);
    }
}

#[test]
fn bargain_cost_rejects_ineligible_opponent_and_stale_objects_atomically() {
    let mut engine = engine_at_main1(322_008, None);
    let own_creature = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let own_treasure = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
    let opponent_treasure = inject_permanent_on_battlefield(&mut engine, 1, "treasure");
    let target = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    let spell = inject_card_into_hand(&mut engine, 0, "archons_glory");
    engine.state.players[0].mana_pool.ordinary_mut().white = 1;
    let hand_before = engine.state.players[0].hand.clone();
    let mana_before = (
        engine.state.players[0].mana_pool.unrestricted().white,
        engine.state.players[0].mana_pool.unrestricted().blue,
        engine.state.players[0].mana_pool.unrestricted().black,
        engine.state.players[0].mana_pool.unrestricted().red,
        engine.state.players[0].mana_pool.unrestricted().green,
        engine.state.players[0].mana_pool.unrestricted().colorless,
    );
    let mut stale = bargain_selection(&engine, own_treasure);
    stale.battlefield_objects.as_mut().unwrap().objects[0].zone_change_generation += 1;
    let invalid_costs = [
        bargain_selection(&engine, own_creature),
        bargain_selection(&engine, opponent_treasure),
        stale,
    ];

    for selection in invalid_costs {
        assert!(engine
            .apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(
                    hand_index_for_card(&engine, 0, "archons_glory"),
                    target_object(target),
                    vec![selection],
                ),
            )
            .is_err());
        assert_eq!(engine.state.players[0].hand, hand_before);
        assert_eq!(engine.state.objects[&spell].zone, Zone::Hand);
        assert_eq!(engine.state.objects[&own_creature].zone, Zone::Battlefield);
        assert_eq!(engine.state.objects[&own_treasure].zone, Zone::Battlefield);
        assert_eq!(
            engine.state.objects[&opponent_treasure].zone,
            Zone::Battlefield
        );
        assert_eq!(
            (
                engine.state.players[0].mana_pool.unrestricted().white,
                engine.state.players[0].mana_pool.unrestricted().blue,
                engine.state.players[0].mana_pool.unrestricted().black,
                engine.state.players[0].mana_pool.unrestricted().red,
                engine.state.players[0].mana_pool.unrestricted().green,
                engine.state.players[0].mana_pool.unrestricted().colorless,
            ),
            mana_before
        );
        assert!(engine.state.stack.is_empty());
    }
}

#[test]
fn candy_grapple_uses_three_or_five_minus_five_from_the_committed_choice() {
    for (bargained, expected_toughness) in [(false, 3), (true, 1)] {
        let mut engine = engine_at_main1(
            322_002,
            Some([
                deck_with("swamp", &[]),
                deck_with("forest", &["colossal_dreadmaw"]),
            ]),
        );
        let target = relocate_to_battlefield(&mut engine, 1, "colossal_dreadmaw", false);
        let treasure = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
        inject_card_into_hand(&mut engine, 0, "candy_grapple");
        engine.state.players[0].mana_pool.ordinary_mut().black = 1;
        engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;

        let costs = if bargained {
            vec![bargain_selection(&engine, treasure)]
        } else {
            vec![]
        };
        engine
            .apply_scenario_command(
                0,
                &cast_spell_with_cast_cost_groups(
                    hand_index_for_card(&engine, 0, "candy_grapple"),
                    target_object(target),
                    costs,
                ),
            )
            .expect("Candy Grapple casts with or without Bargain");
        assert_eq!(
            engine
                .state
                .stack
                .last()
                .unwrap()
                .cast_cost_receipts
                .is_empty(),
            !bargained
        );
        resolve_entire_stack_two_player(&mut engine);
        assert_eq!(engine.effective_toughness(target), Some(expected_toughness));
    }
}

#[test]
fn copied_bargained_kellans_lightblades_keeps_the_choice_and_destroys_its_attacker() {
    let mut engine = engine_at_main1(322_003, None);
    let attacker = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let treasure = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active player passes");
    engine
        .apply_scenario_command(1, &pass())
        .expect("defending player passes");
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("bear attacks");

    inject_card_into_hand(&mut engine, 0, "kellans_lightblades");
    inject_card_into_hand(&mut engine, 1, "twincast");
    engine.state.players[0].mana_pool.ordinary_mut().white = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    engine.state.players[1].mana_pool.ordinary_mut().blue = 2;
    let spell_slot = hand_index_for_card(&engine, 0, "kellans_lightblades");
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                spell_slot,
                target_object(attacker),
                vec![bargain_selection(&engine, treasure)],
            ),
        )
        .expect("bargained Kellan's Lightblades targets the attacker");
    let original = engine.state.stack.last().unwrap().clone();
    assert_eq!(
        original.cast_cost_receipts[0].object_cost_kind,
        Some(ObjectCastCostKind::Bargain)
    );

    engine
        .apply_scenario_command(0, &pass())
        .expect("pass to Twincast");
    engine
        .apply_scenario_command(
            1,
            &cast_spell(
                hand_index_for_card(&engine, 1, "twincast"),
                target_object(original.id),
            ),
        )
        .expect("Twincast copies the Bargained spell");
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(1, &submit_resolution_choice(vec![attacker]))
        .expect("retarget the spell copy to the same attacker");

    let copy = engine.state.stack.iter().find(|item| item.is_copy).unwrap();
    assert_eq!(copy.cast_cost_receipts, original.cast_cost_receipts);
    assert_eq!(
        copy.cast_cost_receipts[0].object_cost_kind,
        Some(ObjectCastCostKind::Bargain)
    );
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&attacker].zone, Zone::Graveyard);
    assert_eq!(engine.state.objects[&attacker].damage, 0);
}

#[test]
fn nonbargained_kellans_lightblades_deals_three_damage() {
    let mut engine = engine_at_main1(
        322_004,
        Some([
            deck_with("forest", &["colossal_dreadmaw"]),
            deck_with("plains", &[]),
        ]),
    );
    let attacker = relocate_to_battlefield(&mut engine, 0, "colossal_dreadmaw", false);
    engine
        .apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    engine
        .apply_scenario_command(0, &pass())
        .expect("active player passes");
    engine
        .apply_scenario_command(1, &pass())
        .expect("defending player passes");
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("Dreadmaw attacks");

    inject_card_into_hand(&mut engine, 1, "kellans_lightblades");
    engine.state.players[1].mana_pool.ordinary_mut().white = 1;
    engine.state.players[1].mana_pool.ordinary_mut().colorless = 1;
    engine
        .apply_scenario_command(0, &pass())
        .expect("pass priority to the defender");
    engine
        .apply_scenario_command(
            1,
            &cast_spell(
                hand_index_for_card(&engine, 1, "kellans_lightblades"),
                target_object(attacker),
            ),
        )
        .expect("nonbargained Kellan's Lightblades casts");
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&attacker].zone, Zone::Battlefield);
    assert_eq!(engine.state.objects[&attacker].damage, 3);
}

#[test]
fn bargained_ouphe_exiles_a_targeted_opponent_artifact() {
    let mut engine = engine_at_main1(322_005, None);
    let payment = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
    let target = inject_permanent_on_battlefield(&mut engine, 1, "treasure");
    inject_card_into_hand(&mut engine, 0, "troublemaker_ouphe");
    engine.state.players[0].mana_pool.ordinary_mut().green = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                hand_index_for_card(&engine, 0, "troublemaker_ouphe"),
                Vec::new(),
                vec![bargain_selection(&engine, payment)],
            ),
        )
        .expect("cast Troublemaker Ouphe with Bargain");
    assert_eq!(
        engine.state.stack.last().unwrap().cast_cost_receipts[0].object_cost_kind,
        Some(ObjectCastCostKind::Bargain)
    );
    pass_both_players(&mut engine);
    assert_eq!(engine.state.pending_triggers.len(), 1);
    engine
        .apply_scenario_command(0, &choose_trigger_object(target))
        .expect("choose an opponent's artifact");
    pass_both_players(&mut engine);
    assert!(!engine.state.players[1].battlefield.contains(&target));
    assert!(engine.state.pending_triggers.is_empty());
}

#[test]
fn unbargained_ouphe_and_a_permanent_copy_have_no_bargain_trigger() {
    let mut unbargained = engine_at_main1(322_006, None);
    let target = inject_permanent_on_battlefield(&mut unbargained, 1, "treasure");
    inject_card_into_hand(&mut unbargained, 0, "troublemaker_ouphe");
    unbargained.state.players[0].mana_pool.ordinary_mut().green = 1;
    unbargained.state.players[0]
        .mana_pool
        .ordinary_mut()
        .colorless = 1;
    unbargained
        .apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&unbargained, 0, "troublemaker_ouphe"),
                Vec::new(),
            ),
        )
        .expect("cast Troublemaker Ouphe without Bargain");
    pass_both_players(&mut unbargained);
    assert!(unbargained.state.pending_triggers.is_empty());
    assert!(unbargained.state.players[1].battlefield.contains(&target));

    let mut copy_game = engine_at_main1(322_007, None);
    let payment = inject_permanent_on_battlefield(&mut copy_game, 0, "treasure");
    inject_card_into_hand(&mut copy_game, 0, "troublemaker_ouphe");
    copy_game.state.players[0].mana_pool.ordinary_mut().green = 1;
    copy_game.state.players[0]
        .mana_pool
        .ordinary_mut()
        .colorless = 1;
    copy_game
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                hand_index_for_card(&copy_game, 0, "troublemaker_ouphe"),
                Vec::new(),
                vec![bargain_selection(&copy_game, payment)],
            ),
        )
        .expect("cast a Bargained source to copy");
    pass_both_players(&mut copy_game);
    assert!(copy_game.state.pending_triggers.is_empty());

    let opponent_artifact = inject_permanent_on_battlefield(&mut copy_game, 1, "treasure");
    inject_card_into_hand(&mut copy_game, 0, "clone");
    copy_game.state.players[0].mana_pool.ordinary_mut().blue = 1;
    copy_game.state.players[0]
        .mana_pool
        .ordinary_mut()
        .colorless = 3;
    copy_game
        .apply_scenario_command(
            0,
            &cast_spell(hand_index_for_card(&copy_game, 0, "clone"), Vec::new()),
        )
        .expect("cast Clone without a Bargain cost");
    pass_both_players(&mut copy_game);
    let source = battlefield_object_for_card(&copy_game, 0, "troublemaker_ouphe");
    copy_game
        .apply_scenario_command(0, &submit_resolution_choice(vec![source]))
        .expect("Clone enters as a copy of the Bargained Ouphe");
    assert_eq!(copy_game.state.players[0].battlefield.len(), 2);
    assert!(copy_game.state.pending_triggers.is_empty());
    assert!(copy_game.state.players[1]
        .battlefield
        .contains(&opponent_artifact));
}

#[test]
fn copied_bargained_ouphe_spell_keeps_bargain_for_its_battlefield_entry() {
    let mut engine = engine_at_main1(322_009, None);
    let payment = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
    let opponent_artifact = inject_permanent_on_battlefield(&mut engine, 1, "treasure");
    inject_card_into_hand(&mut engine, 0, "troublemaker_ouphe");
    engine.state.players[0].mana_pool.ordinary_mut().green = 1;
    engine.state.players[0].mana_pool.ordinary_mut().colorless = 1;
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                hand_index_for_card(&engine, 0, "troublemaker_ouphe"),
                Vec::new(),
                vec![bargain_selection(&engine, payment)],
            ),
        )
        .expect("cast a Bargained Troublemaker Ouphe");

    // Represent the CR 707 spell copy exactly at its downstream entry boundary: it is not cast,
    // so caster identity is absent, while the original cost choices and receipt are copied.
    let mut copy = engine
        .state
        .stack
        .last()
        .expect("Ouphe spell on stack")
        .clone();
    copy.id = engine.state.next_object_id;
    engine.state.next_object_id += 1;
    copy.is_copy = true;
    copy.cast_by = None;
    copy.cast_occurrence = None;
    engine.state.stack.push(copy);

    pass_both_players(&mut engine);
    assert_eq!(engine.state.pending_triggers.len(), 1);
    engine
        .apply_scenario_command(0, &choose_trigger_object(opponent_artifact))
        .expect("copied Bargain choice enables the Ouphe trigger");
    pass_both_players(&mut engine);
    assert!(!engine.state.players[1]
        .battlefield
        .contains(&opponent_artifact));
}

/// Casts a hand card with every color of mana, bargaining away a Treasure if asked, and passes
/// priority once around.
fn resolve_with_bargain(
    engine: &mut GameEngine,
    card_id: &str,
    targets: Vec<TargetRef>,
    bargained: bool,
) {
    let treasure = inject_permanent_on_battlefield(engine, 0, "treasure");
    inject_card_into_hand(engine, 0, card_id);
    give_mana(
        engine,
        0,
        ManaGift {
            w: 5,
            u: 5,
            b: 5,
            r: 5,
            g: 5,
            c: 5,
        },
    );
    let costs = if bargained {
        vec![bargain_selection(engine, treasure)]
    } else {
        vec![]
    };
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                hand_index_for_card(engine, 0, card_id),
                targets,
                costs,
            ),
        )
        .expect("the spell casts");
    pass_both_players(engine);
}

fn logs_seen_by(batch: &RuledEventBatch, player: i32) -> Vec<&str> {
    batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::Log(log))
                if log.visible_to_player_id.is_none_or(|id| id == player)
                    && log.hidden_from_player_id != Some(player) =>
            {
                Some(log.text.as_str())
            }
            _ => None,
        })
        .collect()
}

fn face_down_cards_seen_by(engine: &mut GameEngine, player: i32) -> Vec<u32> {
    engine
        .initial_response_batch()
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(
                view.per_player
                    .iter()
                    .find(|view| view.player_id == player)
                    .expect("each player has a view")
                    .hideaway_exile_cards
                    .iter()
                    .map(|card| card.object_id)
                    .collect(),
            ),
            _ => None,
        })
        .expect("the initial response has a zone view")
}

/// Resolves Beseech the Mirror up to its search, finds `found`, and returns that batch.
fn beseech_finds(engine: &mut GameEngine, found: &str, bargained: bool) -> (u32, RuledEventBatch) {
    let card = put_on_library_top(engine, 0, found);
    resolve_with_bargain(engine, "beseech_the_mirror", vec![], bargained);
    let batch = engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![card]))
        .expect("the search finds any card");
    (card, batch)
}

#[test]
fn bargained_beseech_casts_its_hidden_card_for_free() {
    let mut engine = engine_at_main1(322_020, None);
    let (bolt, batch) = beseech_finds(&mut engine, "lightning_bolt", true);
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Exile);
    assert!(engine.state.objects[&bolt].face_down);
    assert_eq!(face_down_cards_seen_by(&mut engine, 0), [bolt]);
    assert!(face_down_cards_seen_by(&mut engine, 1).is_empty());
    assert!(logs_seen_by(&batch, 0)
        .iter()
        .any(|text| text.contains("Lightning Bolt")));
    assert!(!logs_seen_by(&batch, 1)
        .iter()
        .any(|text| text.contains("Lightning Bolt")));
    let choice = find_resolution_choice(&batch).expect("the free cast is offered");
    assert_eq!(choice.candidate_selectable, [true]);
    assert!(!choice.prompt_text.contains("Lightning Bolt"));

    let action = engine.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == bolt)
        .cloned()
        .expect("the exiled card can be cast");
    assert_eq!(action.cost, "");
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                    decision: rv1::ResolutionChoiceDecision::CastSpell as i32,
                    cast_spell: Some(CastSpell {
                        source: Some(exile_cast_source(
                            bolt,
                            engine.state.zone_change_generation[&bolt],
                        )),
                        face_index: action.face_index,
                        cast_method: action.cast_method,
                        casting_permission_id: action.casting_permission_id,
                        targets: target_player(1),
                        ..Default::default()
                    }),
                    ..Default::default()
                })),
            },
        )
        .expect("the exiled card is cast without paying its mana cost");
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Stack);
    assert!(!engine.state.objects[&bolt].face_down);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.state.players[1].life, 17);
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Graveyard);
}

/// The other player must not learn whether the card could have been cast.
#[test]
fn beseech_offers_and_hides_a_card_that_cannot_be_cast() {
    for found in ["agathas_champion", "island"] {
        let mut engine = engine_at_main1(322_021, None);
        let name = tricerules_cards::registry::global()
            .get(found)
            .unwrap()
            .name
            .clone();
        let (card, batch) = beseech_finds(&mut engine, found, true);
        let choice = find_resolution_choice(&batch).expect("the offer is made anyway");
        assert_eq!(choice.candidate_selectable, [false], "{found}");
        assert!(!logs_seen_by(&batch, 1)
            .iter()
            .any(|text| text.contains(&name)));
        let declined = engine
            .apply_scenario_command(
                0,
                &submit_resolution_decision(rv1::ResolutionChoiceDecision::Decline),
            )
            .expect("the cast can be declined");
        assert_eq!(engine.state.objects[&card].zone, Zone::Hand);
        assert!(!engine.state.objects[&card].face_down);
        assert!(engine.state.stack.is_empty());
        assert!(logs_seen_by(&declined, 0)
            .iter()
            .any(|text| text.contains(&name)));
        assert!(!logs_seen_by(&declined, 1)
            .iter()
            .any(|text| text.contains(&name)));
    }
}

#[test]
fn unbargained_beseech_puts_its_card_into_hand_and_an_empty_library_finds_none() {
    let mut engine = engine_at_main1(322_022, None);
    let (bolt, batch) = beseech_finds(&mut engine, "lightning_bolt", false);
    assert_eq!(engine.state.objects[&bolt].zone, Zone::Hand);
    assert!(engine.state.pending_resolution.is_none());
    assert!(!logs_seen_by(&batch, 1)
        .iter()
        .any(|text| text.contains("Lightning Bolt")));

    let mut engine = engine_at_main1(322_023, None);
    for card in std::mem::take(&mut engine.state.players[0].library) {
        engine.state.objects.get_mut(&card).unwrap().zone = Zone::Exile;
        engine.state.players[0].exile.push(card);
    }
    resolve_with_bargain(&mut engine, "beseech_the_mirror", vec![], true);
    if engine.state.pending_resolution.is_some() {
        engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![]))
            .expect("an empty library finds nothing");
    }
    assert!(engine.state.pending_resolution.is_none());
    assert!(engine.state.stack.is_empty());
}

/// CR 903.9b: the owner may send a commander to the command zone instead of their hand. Until it
/// arrives there, only they know what was exiled.
#[test]
fn beseech_keeps_a_commander_hidden_until_it_reaches_the_command_zone() {
    let mut engine = engine_at_main1(322_024, None);
    let commander = put_on_library_top(&mut engine, 0, "agathas_champion");
    engine.state.players[0]
        .declared_commander_object_ids
        .push(commander);
    resolve_with_bargain(&mut engine, "beseech_the_mirror", vec![], false);
    let batch = engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![commander]))
        .expect("the search finds the commander");
    assert_eq!(engine.state.objects[&commander].zone, Zone::Exile);
    assert!(engine.state.pending_resolution.is_some());
    assert!(!logs_seen_by(&batch, 1)
        .iter()
        .any(|text| text.contains("Agatha")));
    let moved = engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
                    decision: rv1::ResolutionChoiceDecision::SelectBranch as i32,
                    selected_branch_index: 0,
                    ..Default::default()
                })),
            },
        )
        .expect("the owner chooses the command zone");
    assert_eq!(engine.state.objects[&commander].zone, Zone::Command);
    assert!(logs_seen_by(&moved, 1)
        .iter()
        .any(|text| text.contains("Agatha")));
}

fn bargain_offer(
    engine: &mut GameEngine,
    card_id: &str,
) -> (rv1::LegalCastCostOption, rv1::SpellTargets) {
    let slot = hand_index_for_card(engine, 0, card_id) as u32;
    let legal = engine.initial_response_batch().legal_by_player[&0].clone();
    let action = legal
        .hand_actions
        .iter()
        .find(|action| {
            action.hand_index == slot
                && action.kind == rv1::HandActionKind::HandActionCastSpell as i32
        })
        .expect("the spell can be cast");
    let option = action.cost_choices.as_ref().unwrap().cast_cost_groups[0].options[0].clone();
    let targets = legal
        .valid_targets_by_hand_slot
        .get(&(slot << 8))
        .cloned()
        .unwrap_or_default();
    (option, targets)
}

#[test]
fn bargain_publishes_its_cost_reduction_and_its_conditional_target() {
    let mut engine = engine_at_main1(322_025, None);
    let treasure = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
    inject_card_into_hand(&mut engine, 0, "hamlet_glutton");
    inject_card_into_hand(&mut engine, 0, "brave_the_wilds");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 0,
            u: 0,
            b: 0,
            r: 0,
            g: 9,
            c: 0,
        },
    );
    assert_eq!(
        bargain_offer(&mut engine, "hamlet_glutton")
            .0
            .generic_cost_reduction,
        2
    );
    let (option, targets) = bargain_offer(&mut engine, "brave_the_wilds");
    assert_eq!(option.generic_cost_reduction, 0);
    assert!(!option.selectable, "no land can be the target");
    let group = &targets.groups[0];
    assert_eq!(group.min, 0);
    let required = group.required_cast_cost.as_ref().unwrap();
    assert_eq!(required.min, 1);
    let linked = required.option.as_ref().unwrap();
    assert_eq!((linked.group_index, linked.option_index), (0, 0));

    let forest = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    let (option, targets) = bargain_offer(&mut engine, "brave_the_wilds");
    assert!(option.selectable);
    assert_eq!(targets.groups[0].valid_permanent_ids, [forest]);
    assert_eq!(engine.state.objects[&treasure].zone, Zone::Battlefield);
}

/// A copy keeps both the bargain choice and the target it added (CR 707.10).
#[test]
fn a_copied_bargained_brave_the_wilds_animates_its_new_target() {
    let mut engine = engine_at_main1(322_026, None);
    let treasure = inject_permanent_on_battlefield(&mut engine, 0, "treasure");
    let first = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    let second = inject_permanent_on_battlefield(&mut engine, 0, "forest");
    inject_card_into_hand(&mut engine, 0, "brave_the_wilds");
    inject_card_into_hand(&mut engine, 0, "twincast");
    give_mana(
        &mut engine,
        0,
        ManaGift {
            w: 0,
            u: 2,
            b: 0,
            r: 0,
            g: 1,
            c: 0,
        },
    );
    engine
        .apply_scenario_command(
            0,
            &cast_spell_with_cast_cost_groups(
                hand_index_for_card(&engine, 0, "brave_the_wilds"),
                target_object(first),
                vec![bargain_selection(&engine, treasure)],
            ),
        )
        .expect("cast a bargained Brave the Wilds");
    let original = engine.state.stack.last().unwrap().id;
    engine
        .apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&engine, 0, "twincast"),
                target_object(original),
            ),
        )
        .expect("cast Twincast");
    pass_both_players(&mut engine);
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![second]))
        .expect("the copy takes a new target");
    pass_both_players(&mut engine);
    assert_eq!(engine.effective_power(second), Some(3));
    assert_eq!(engine.effective_power(first), None);
}
