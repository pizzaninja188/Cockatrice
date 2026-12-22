//! Issue #366: flashback, harmonize and embalm granted to cards in graveyards, with actual cards.
//!
//! CR 702.34a / 702.180a: flashback and harmonize cast the card from its owner's graveyard for an
//! alternative cost, then exile it. CR 702.128a: embalm is a sorcery-timed activated ability that
//! exiles the card as a cost. CR 702.1b: "equal to its mana cost" is read from the card. CR 400.7:
//! a card that changes zones loses the grant. Expected values are the printed Oracle values.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Color;
use tricerules_core::state::SpellCastMethod;
use tricerules_core::{EngineError, TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    cast_cost_group_selection::SelectedObject, ruled_command::Cmd, AbilitySourceZone,
    BeginSpellCast, CancelSpellCast, CastCostGroupSelection, ChooseTriggerTarget, CommitSpellCast,
    CostObjectRef, LegalZoneAbilityAction, LegalZoneCastAction, PaymentMana, PaymentSelection,
    PreviewPayment, SpellCastAnnouncement,
};

fn engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![vec!["island".into(); 30], vec!["forest".into(); 30]]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn mana(e: &mut GameEngine, gift: ManaGift) {
    give_mana(e, 0, gift);
}

fn red(amount: u32) -> ManaGift {
    ManaGift {
        r: amount,
        ..Default::default()
    }
}

fn generation(e: &GameEngine, oid: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&oid)
        .copied()
        .unwrap_or(0)
}

/// The graveyard casts the engine offers `player` for `oid`.
fn casts(e: &mut GameEngine, player: i32, oid: u32) -> Vec<LegalZoneCastAction> {
    e.initial_response_batch().legal_by_player[&player]
        .zone_cast_actions
        .iter()
        .filter(|action| action.object_id == oid)
        .cloned()
        .collect()
}

fn only_cast(e: &mut GameEngine, oid: u32) -> LegalZoneCastAction {
    let mut offers = casts(e, 0, oid);
    assert_eq!(offers.len(), 1, "one offer: {offers:?}");
    offers.remove(0)
}

fn embalms(e: &mut GameEngine, player: i32, oid: u32) -> Vec<LegalZoneAbilityAction> {
    e.initial_response_batch().legal_by_player[&player]
        .zone_ability_actions
        .iter()
        .filter(|action| action.object_id == oid)
        .cloned()
        .collect()
}

fn cast_command(action: &LegalZoneCastAction, targets: Vec<TargetRef>, x_value: u32) -> CastSpell {
    CastSpell {
        source: Some(graveyard_cast_source(
            action.object_id,
            action.zone_change_generation,
        )),
        cast_method: action.cast_method,
        casting_permission_id: action.casting_permission_id,
        face_index: action.face_index,
        targets,
        x_value,
        ..Default::default()
    }
}

fn cast(e: &mut GameEngine, command: CastSpell) -> Result<RuledEventBatch, EngineError> {
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CastSpell(command)),
        },
    )
}

/// Announce the graveyard Lightning Bolt `offer` at player 1 and stop at payment.
fn begin_bolt(e: &mut GameEngine, offer: &LegalZoneCastAction) -> u64 {
    let begin = RuledCommand {
        cmd: Some(Cmd::BeginSpellCast(BeginSpellCast {
            announcement: Some(SpellCastAnnouncement {
                source: Some(graveyard_cast_source(
                    offer.object_id,
                    offer.zone_change_generation,
                )),
                cast_method: offer.cast_method,
                casting_permission_id: offer.casting_permission_id,
                targets: target_player(1),
                ..Default::default()
            }),
        })),
    };
    e.apply_command(0, &begin).expect("announce");
    e.state.pending_spell_cast.as_ref().unwrap().transaction_id
}

/// Cast the Flashback instant on `target` and resolve it.
fn grant_flashback(e: &mut GameEngine, target: u32) {
    inject_card_into_hand(e, 0, "flashback");
    let index = hand_index_for_card(e, 0, "flashback");
    mana(e, red(1));
    e.apply_scenario_command(0, &cast_spell(index, target_object(target)))
        .expect("cast Flashback");
    resolve_entire_stack_two_player(e);
}

fn choose_trigger_target(e: &mut GameEngine, target: u32) -> Result<RuledEventBatch, EngineError> {
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets: target_object(target),
            })),
        },
    )
}

/// Advance to `player`'s next first main phase; both decks draw only lands.
fn pass_to(e: &mut GameEngine, player: i32) {
    let start = e.state.turn_instance;
    for _ in 0..120 {
        if e.state.turn_instance > start
            && e.state.turn_step == TurnStep::Main1
            && e.state.active_player_id() == player
        {
            return;
        }
        if e.state.cleanup_discard_player.is_some() {
            resolve_cleanup_discards_if_any(e);
        } else {
            pass_priority_round(e);
        }
    }
    panic!("game did not reach player {player}'s main phase");
}

fn iroh(e: &mut GameEngine, player: usize) -> u32 {
    inject_permanent_on_battlefield(e, player, "iroh,_grand_lotus")
}

#[test]
fn issue_366_flashback_grants_a_cast_for_the_cards_mana_cost_then_exiles_it() {
    let mut e = engine(366_001);
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    assert!(casts(&mut e, 0, bolt).is_empty(), "no grant yet");
    grant_flashback(&mut e, bolt);

    let offer = only_cast(&mut e, bolt);
    assert_eq!(offer.cast_method, CastMethod::Flashback as i32);
    assert_eq!(offer.cost, "{R}");
    assert!(offer.casting_permission_id.is_some(), "names its grant");

    // The cost must be paid, and a rejected cast changes nothing.
    assert!(cast(&mut e, cast_command(&offer, target_player(1), 0)).is_err());
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);

    mana(&mut e, red(1));
    cast(&mut e, cast_command(&offer, target_player(1), 0)).expect("cast with granted flashback");
    assert!(e.state.players[0].mana_pool.is_empty());
    let item = e.state.stack.last().expect("the spell");
    assert_eq!(item.cast_method, SpellCastMethod::Flashback);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Exile);
}

#[test]
fn issue_366_flashback_targets_only_your_own_instant_and_sorcery_cards() {
    let mut e = engine(366_002);
    let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let adventurer = inject_graveyard_card(&mut e, 0, "ardenvale_tactician_dizzying_swoop");
    let theirs = inject_graveyard_card(&mut e, 1, "lightning_bolt");
    let sorcery = inject_graveyard_card(&mut e, 0, "divination");
    inject_card_into_hand(&mut e, 0, "flashback");
    let index = hand_index_for_card(&e, 0, "flashback");
    mana(&mut e, red(1));
    for illegal in [creature, adventurer, theirs] {
        assert!(e
            .apply_scenario_command(0, &cast_spell(index, target_object(illegal)))
            .is_err());
    }
    e.apply_scenario_command(0, &cast_spell(index, target_object(sorcery)))
        .expect("a sorcery card is a legal target");
    // CR 702.34a rulings: a sorcery keeps its own timing, so not while Flashback is on the stack.
    assert!(casts(&mut e, 0, sorcery).is_empty());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(only_cast(&mut e, sorcery).cost, "{2}{U}");
}

#[test]
fn issue_366_a_card_with_two_flashback_costs_offers_both_and_takes_only_exact_grants() {
    let mut e = engine(366_003);
    let play = inject_graveyard_card(&mut e, 0, "devils_play");
    grant_flashback(&mut e, play);
    let offers = casts(&mut e, 0, play);
    let costs: Vec<_> = offers.iter().map(|offer| offer.cost.as_str()).collect();
    assert_eq!(costs, ["{X}{R}{R}{R}", "{X}{R}"]);
    assert_eq!(offers[0].casting_permission_id, None, "printed flashback");
    let granted = offers[1].clone();

    // Three red pays X=2 only through the granted cost; the printed one is still {X}{R}{R}{R}.
    mana(&mut e, red(3));
    assert!(cast(&mut e, cast_command(&offers[0], target_player(1), 2)).is_err());
    let forged = LegalZoneCastAction {
        casting_permission_id: granted.casting_permission_id.map(|id| id + 1),
        ..granted.clone()
    };
    assert!(cast(&mut e, cast_command(&forged, target_player(1), 2)).is_err());
    let wrong_method = LegalZoneCastAction {
        cast_method: CastMethod::Harmonize as i32,
        ..granted.clone()
    };
    assert!(cast(&mut e, cast_command(&wrong_method, target_player(1), 2)).is_err());
    cast(&mut e, cast_command(&granted, target_player(1), 2)).expect("the granted {X}{R}");
    assert!(e.state.players[0].mana_pool.is_empty());
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 18);
    assert_eq!(e.state.objects[&play].zone, Zone::Exile);
}

#[test]
fn issue_366_a_grant_ends_at_cleanup_and_with_the_card_object() {
    let mut e = engine(366_004);
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let shock = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    grant_flashback(&mut e, bolt);
    grant_flashback(&mut e, shock);
    let stale = only_cast(&mut e, bolt);

    // CR 400.7: out of the graveyard and back is a new object with no flashback.
    *e.state.zone_change_generation.entry(bolt).or_default() += 2;
    assert!(casts(&mut e, 0, bolt).is_empty());
    mana(&mut e, red(1));
    assert!(cast(&mut e, cast_command(&stale, target_player(1), 0)).is_err());
    let relabeled = LegalZoneCastAction {
        zone_change_generation: generation(&e, bolt),
        ..stale
    };
    assert!(cast(&mut e, cast_command(&relabeled, target_player(1), 0)).is_err());

    // CR 514.2: the other grant lasts for the turn and no longer.
    let expired = only_cast(&mut e, shock);
    pass_to(&mut e, 1);
    assert!(e.state.graveyard_keyword_grants.is_empty());
    assert!(casts(&mut e, 0, shock).is_empty());
    pass_to(&mut e, 0);
    assert!(casts(&mut e, 0, shock).is_empty());
    mana(&mut e, red(1));
    assert!(cast(&mut e, cast_command(&expired, target_player(1), 0)).is_err());
}

#[test]
fn issue_366_a_cancelled_cast_keeps_the_grant() {
    let mut e = engine(366_005);
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    grant_flashback(&mut e, bolt);
    let offer = only_cast(&mut e, bolt);
    let transaction_id = begin_bolt(&mut e, &offer);
    e.apply_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CancelSpellCast(CancelSpellCast { transaction_id })),
        },
    )
    .expect("cancel");
    // CR 733.1: the reversed cast left the same object in the graveyard.
    assert_eq!(only_cast(&mut e, bolt), offer);
}

#[test]
fn issue_366_each_half_of_a_split_card_uses_its_own_mana_cost_and_lands_are_never_cast() {
    let mut e = engine(366_006);
    let split = inject_graveyard_card(&mut e, 0, "assault_battery");
    grant_flashback(&mut e, split);
    let mut halves: Vec<_> = casts(&mut e, 0, split)
        .into_iter()
        .map(|offer| (offer.card_name, offer.cost))
        .collect();
    halves.sort();
    assert_eq!(
        halves,
        [
            ("Assault".to_string(), "{R}".to_string()),
            ("Battery".to_string(), "{3}{G}".to_string())
        ]
    );

    let mdfc = inject_graveyard_card(&mut e, 0, "sundering_eruption_volcanic_fissure");
    grant_flashback(&mut e, mdfc);
    let offer = only_cast(&mut e, mdfc);
    assert_eq!((offer.face_index, offer.cost.as_str()), (0, "{2}{R}"));
}

#[test]
fn issue_366_sphinx_of_forgotten_lore_grants_flashback_as_it_attacks() {
    let mut e = engine(366_007);
    let sphinx = inject_creature_on_battlefield(&mut e, 0, "sphinx_of_forgotten_lore");
    e.state.objects.get_mut(&sphinx).unwrap().summoning_sick = false;
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let other = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &primitive_yield()).unwrap();
    pass_priority_round(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![sphinx]))
        .expect("attack");
    assert!(choose_trigger_target(&mut e, creature).is_err());
    choose_trigger_target(&mut e, bolt).expect("target an instant card");
    assert!(casts(&mut e, 0, bolt).is_empty(), "not until it resolves");
    resolve_entire_stack_two_player(&mut e);

    let offer = only_cast(&mut e, bolt);
    assert_eq!(offer.cost, "{R}");
    assert!(casts(&mut e, 0, other).is_empty(), "only the target");
    mana(&mut e, red(1));
    cast(&mut e, cast_command(&offer, target_player(1), 0)).expect("instant during combat");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Exile);
}

#[test]
fn issue_366_songcrafter_mage_grants_harmonize_with_its_tap_reduction() {
    let mut e = engine(366_008);
    let spell = inject_graveyard_card(&mut e, 0, "divination");
    inject_graveyard_card(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "songcrafter_mage");
    let index = hand_index_for_card(&e, 0, "songcrafter_mage");
    mana(
        &mut e,
        ManaGift {
            g: 1,
            u: 1,
            r: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &cast_spell(index, vec![]))
        .expect("cast Songcrafter Mage");
    pass_both_players(&mut e);
    if e.state.objects[&spell].zone == Zone::Graveyard && casts(&mut e, 0, spell).is_empty() {
        // A sole legal target may already have been chosen for the trigger.
        let _ = choose_trigger_target(&mut e, spell);
    }
    resolve_entire_stack_two_player(&mut e);
    let mage = battlefield_object_for_card(&e, 0, "songcrafter_mage");

    let offer = only_cast(&mut e, spell);
    assert_eq!(offer.cast_method, CastMethod::Harmonize as i32);
    assert_eq!(offer.cost, "{2}{U}");
    let group = &offer.cost_choices.as_ref().unwrap().cast_cost_groups[0];
    assert_eq!(group.options[0].valid_permanent_ids, [mage]);
    assert_eq!(group.options[0].valid_permanent_generic_reductions, [3]);

    // Power 3 removes only the {2}; the {U} is still paid.
    let mut command = cast_command(&offer, vec![], 0);
    command.cast_cost_group_selections = vec![CastCostGroupSelection {
        repetitions: None,
        group_index: 0,
        option_index: 0,
        selected_object: Some(SelectedObject::PermanentId(mage)),
        expected_zone_change_generation: generation(&e, mage),
        battlefield_objects: None,
    }];
    assert!(cast(&mut e, command.clone()).is_err());
    mana(
        &mut e,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    let hand = e.state.players[0].hand.len();
    cast(&mut e, command).expect("harmonize for {U}");
    assert!(e.state.objects[&mage].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand + 2);
    assert_eq!(e.state.objects[&spell].zone, Zone::Exile);
}

/// Cast Cursecloth Wrappings, then resolve its ability on `target`.
fn grant_embalm(e: &mut GameEngine, target: u32) -> u32 {
    inject_card_into_hand(e, 0, "cursecloth_wrappings");
    let index = hand_index_for_card(e, 0, "cursecloth_wrappings");
    mana(
        e,
        ManaGift {
            b: 2,
            c: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &cast_spell(index, vec![]))
        .expect("cast Cursecloth Wrappings");
    resolve_entire_stack_two_player(e);
    let wrappings = battlefield_object_for_card(e, 0, "cursecloth_wrappings");
    apply_ability(e, 0, wrappings, 0, target_object(target)).expect("activate Wrappings");
    resolve_entire_stack_two_player(e);
    assert!(e.state.objects[&wrappings].tapped);
    wrappings
}

#[test]
fn issue_366_cursecloth_wrappings_grants_embalm_as_an_activated_ability() {
    let mut e = engine(366_009);
    let visionary = inject_graveyard_card(&mut e, 0, "elvish_visionary");
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    assert!(embalms(&mut e, 0, visionary).is_empty());
    let wrappings = grant_embalm(&mut e, visionary);
    e.state.objects.get_mut(&wrappings).unwrap().tapped = false;
    assert!(apply_ability(&mut e, 0, wrappings, 0, target_object(bolt)).is_err());

    assert!(casts(&mut e, 0, visionary).is_empty(), "embalm never casts");
    assert!(embalms(&mut e, 1, visionary).is_empty());
    let offers = embalms(&mut e, 0, visionary);
    let [offer] = offers.as_slice() else {
        panic!("one embalm ability: {offers:?}");
    };
    assert_eq!(offer.source_zone, AbilitySourceZone::Graveyard as i32);
    let info = offer.ability.as_ref().unwrap();
    assert_eq!(info.text, "Embalm {1}{G}");
    assert_eq!(info.mana_cost, "{1}{G}");
    assert!(info.activatable);

    let mut command = activate_ability_for(&e, visionary, offer.ability_index, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.source_zone = AbilitySourceZone::Graveyard as i32;
    assert!(e.apply_scenario_command(0, &command).is_err(), "unpaid");
    mana(
        &mut e,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let hand = e.state.players[0].hand.len();
    e.apply_scenario_command(0, &command).expect("embalm");
    // The card is exiled as a cost, before anyone can respond.
    assert_eq!(e.state.objects[&visionary].zone, Zone::Exile);
    assert_eq!(
        e.state.stack.last().unwrap().ability_text.as_deref(),
        Some("Embalm {1}{G}")
    );
    // CR 113.7a / 707.2: the ability is independent of what happens to the card afterward.
    *e.state.zone_change_generation.entry(visionary).or_default() += 1;
    resolve_entire_stack_two_player(&mut e);

    let tokens: Vec<_> = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .filter(|oid| e.state.objects[oid].is_token())
        .collect();
    let [token] = tokens.as_slice() else {
        panic!("one token: {tokens:?}");
    };
    let token = e.characteristics(*token).expect("token");
    assert_eq!(token.colors, [Color::White]);
    assert_eq!(token.mana_value, 0);
    for subtype in ["Zombie", "Elf", "Shaman"] {
        assert!(token.has_type(subtype), "{subtype}");
    }
    // Printed 1/1, plus Cursecloth Wrappings' +1/+1 for Zombies you control.
    assert_eq!((token.power, token.toughness), (Some(2), Some(2)));
    assert_eq!(
        e.state.players[0].hand.len(),
        hand + 1,
        "the copied enters ability"
    );
}

#[test]
fn issue_366_granted_embalm_is_sorcery_timed_and_ends_at_cleanup() {
    let mut e = engine(366_010);
    let bear = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    grant_embalm(&mut e, bear);
    let slot = embalms(&mut e, 0, bear)[0].ability_index;
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    let index = hand_index_for_card(&e, 0, "lightning_bolt");
    mana(&mut e, red(1));
    e.apply_scenario_command(0, &cast_spell(index, target_player(1)))
        .unwrap();
    grant_pool(&mut e, 0);
    let offered = embalms(&mut e, 0, bear);
    assert!(!offered[0].ability.as_ref().unwrap().activatable);
    let mut command = activate_ability_for(&e, bear, slot, vec![]);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.source_zone = AbilitySourceZone::Graveyard as i32;
    assert!(e.apply_scenario_command(0, &command).is_err());
    resolve_entire_stack_two_player(&mut e);
    pass_to(&mut e, 1);
    pass_to(&mut e, 0);
    assert!(embalms(&mut e, 0, bear).is_empty());
    grant_pool(&mut e, 0);
    assert!(e.apply_scenario_command(0, &command).is_err());
    assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
}

#[test]
fn issue_366_granted_embalm_sits_beside_a_printed_graveyard_ability() {
    for (seed, slot) in [(366_015, 0), (366_016, 1)] {
        let mut e = engine(seed);
        let cat = inject_graveyard_card(&mut e, 0, "sacred_cat");
        grant_embalm(&mut e, cat);
        let slots: Vec<_> = embalms(&mut e, 0, cat)
            .iter()
            .map(|offer| offer.ability_index)
            .collect();
        assert_eq!(slots, [0, 1], "printed ability first, then the grant");
        give_mana(
            &mut e,
            0,
            ManaGift {
                w: 1,
                ..Default::default()
            },
        );
        let mut command = activate_ability_for(&e, cat, slot, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
            unreachable!()
        };
        ability.source_zone = AbilitySourceZone::Graveyard as i32;
        e.apply_scenario_command(0, &command).expect("embalm");
        assert_eq!(e.state.objects[&cat].zone, Zone::Exile);
        resolve_entire_stack_two_player(&mut e);
        let token = e.state.players[0]
            .battlefield
            .iter()
            .copied()
            .find(|oid| e.state.objects[oid].is_token())
            .expect("the embalmed token");
        let token = e.characteristics(token).unwrap();
        assert_eq!(token.colors, [Color::White]);
        assert_eq!((token.power, token.toughness), (Some(2), Some(2)));
    }
}

#[test]
fn issue_366_iroh_gives_your_graveyard_flashback_during_your_turn_only() {
    let mut e = engine(366_011);
    let source = iroh(&mut e, 0);
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let lesson = inject_graveyard_card(&mut e, 0, "true_ancestry");
    let creature = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let adventurer = inject_graveyard_card(&mut e, 0, "ardenvale_tactician_dizzying_swoop");
    let theirs = inject_graveyard_card(&mut e, 1, "lightning_bolt");

    assert_eq!(only_cast(&mut e, bolt).cost, "{R}");
    // A Lesson costs {1}, not its mana cost of {1}{G}.
    assert_eq!(only_cast(&mut e, lesson).cost, "{1}");
    for other in [creature, adventurer] {
        assert!(casts(&mut e, 0, other).is_empty());
    }
    // The opponent holds priority during your turn, with an instant in their own graveyard.
    e.apply_scenario_command(0, &pass()).unwrap();
    assert_eq!(e.state.priority_player_id(), 1);
    for card in [theirs, bolt] {
        assert!(casts(&mut e, 1, card).is_empty(), "only your graveyard");
    }
    e.state.priority_idx = 0;

    // CR 611.3a: never locked in. A card that arrives later has it too, and Flashback's equal
    // cost adds no second choice on the instant but does on the Lesson.
    let late = inject_graveyard_card(&mut e, 0, "divination");
    assert_eq!(only_cast(&mut e, late).cost, "{2}{U}");
    grant_flashback(&mut e, bolt);
    grant_flashback(&mut e, lesson);
    assert_eq!(casts(&mut e, 0, bolt).len(), 1);
    let costs: Vec<_> = casts(&mut e, 0, lesson)
        .into_iter()
        .map(|offer| offer.cost)
        .collect();
    assert_eq!(costs, ["{1}{G}", "{1}"]);
    let cheap = casts(&mut e, 0, lesson).remove(1);
    mana(
        &mut e,
        ManaGift {
            c: 1,
            ..Default::default()
        },
    );
    cast(&mut e, cast_command(&cheap, vec![], 0)).expect("Lesson for {1}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&lesson].zone, Zone::Exile);

    pass_to(&mut e, 1);
    e.apply_scenario_command(1, &pass()).unwrap();
    assert_eq!(e.state.priority_player_id(), 0);
    assert!(casts(&mut e, 0, bolt).is_empty(), "not on their turn");
    pass_to(&mut e, 0);
    let offer = only_cast(&mut e, bolt);

    // And only while Iroh is on the battlefield.
    move_permanent_to_graveyard(&mut e, 0, source);
    assert!(casts(&mut e, 0, bolt).is_empty());
    mana(&mut e, red(1));
    assert!(cast(&mut e, cast_command(&offer, target_player(1), 0)).is_err());
}

#[test]
fn issue_366_iroh_leaving_during_payment_does_not_undo_the_cast() {
    let mut e = engine(366_012);
    let source = iroh(&mut e, 0);
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let offer = only_cast(&mut e, bolt);
    mana(&mut e, red(1));
    let transaction_id = begin_bolt(&mut e, &offer);
    // CR 601.2f: the cost is locked in, so losing the source while paying changes nothing.
    move_permanent_to_graveyard(&mut e, 0, source);
    let pending = e.state.pending_spell_cast.as_ref().expect("still paying");
    assert_eq!(pending.locked_total_cost, "{R}");
    let preview = e.preview_payment_scenario(
        0,
        &PreviewPayment {
            transaction_id,
            revision: e.state.command_index,
            commit_spell_cast: Some(CommitSpellCast {
                transaction_id,
                payment: Some(PaymentSelection {
                    expected_state_revision: e.state.command_index,
                    source: Some(CostObjectRef {
                        object_id: bolt,
                        zone_change_generation: generation(&e, bolt),
                    }),
                    mana: Some(PaymentMana {
                        r: 1,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                ..Default::default()
            }),
            ..Default::default()
        },
    );
    assert!(preview.valid && preview.complete, "{preview:?}");
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::CommitSpellCast(CommitSpellCast {
                transaction_id,
                payment: preview.selection,
                restricted_mana: preview.restricted_mana,
            })),
        },
    )
    .expect("commit");
    // CR 702.34a: the exile replacement follows how the spell was cast.
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
    assert_eq!(e.state.objects[&bolt].zone, Zone::Exile);
}

#[test]
fn issue_366_iroh_firebends_two_when_it_attacks() {
    let mut e = engine(366_013);
    let source = iroh(&mut e, 0);
    e.apply_scenario_command(0, &primitive_yield()).unwrap();
    pass_priority_round(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![source]))
        .expect("attack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].mana_pool.total().red, 2);
}

#[test]
fn issue_366_tokens_and_copies_never_have_a_graveyard_grant() {
    let mut e = engine(366_014);
    iroh(&mut e, 0);
    let wrappings = inject_permanent_on_battlefield(&mut e, 0, "cursecloth_wrappings");
    let token = inject_graveyard_card(&mut e, 0, "human_soldier_w_1_1");
    assert!(e.state.objects[&token].is_token());
    assert!(apply_ability(&mut e, 0, wrappings, 0, target_object(token)).is_err());
    assert!(embalms(&mut e, 0, token).is_empty());

    // CR 707.10a: a copied flashback spell leaves no card behind to cast again.
    let bolt = inject_graveyard_card(&mut e, 0, "lightning_bolt");
    let offer = only_cast(&mut e, bolt);
    mana(&mut e, red(1));
    cast(&mut e, cast_command(&offer, target_player(1), 0)).expect("cast");
    let mut copy = e.state.stack.last().unwrap().clone();
    copy.id = e.state.next_object_id;
    e.state.next_object_id += 1;
    copy.is_copy = true;
    let copy_id = copy.id;
    e.state.stack.push(copy);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 14);
    assert!(!e.state.players[0].graveyard.contains(&copy_id));
    assert!(!e.state.players[0].graveyard.contains(&bolt));
    assert!(casts(&mut e, 0, copy_id).is_empty());
}
