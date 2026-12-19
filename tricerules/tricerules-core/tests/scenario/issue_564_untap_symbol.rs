//! Issue #564: the untap symbol `{Q}` and announced untap costs.
//!
//! CR 107.6: `{Q}` in an activation cost means "Untap this permanent"; an untapped permanent
//! can't pay it. CR 302.6 / 602.5a: a creature's `{Q}` ability needs continuous control since its
//! controller's turn began unless it has haste. CR 122.1d: a stun counter replaces the untap event,
//! which still pays the cost. Crackleburr's "Untap two tapped blue creatures you control" is the
//! inverse of a tap-permanents cost. Expectations come from the printed Oracle text of each card.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::CounterKind;
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    cost_selection::Selection, CostObjectRef, CostObjectRefs, CostSelection, RuledEventBatch,
};

fn engine(seed: u64, mine: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("plains", mine), deck_with("island", theirs)]);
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

fn objects_selection(e: &GameEngine, cost_index: u32, objects: &[u32]) -> CostSelection {
    CostSelection {
        cost_index,
        selection: Some(Selection::BattlefieldObjects(CostObjectRefs {
            objects: objects
                .iter()
                .map(|object_id| CostObjectRef {
                    object_id: *object_id,
                    zone_change_generation: e
                        .state
                        .zone_change_generation
                        .get(object_id)
                        .copied()
                        .unwrap_or(0),
                })
                .collect(),
        })),
    }
}

fn untapped_edge(batch: &RuledEventBatch) -> Vec<u32> {
    batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::PermanentsUntapped(edge)) => Some(edge.object_ids.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// `(ability_index, activatable, cost_label)` for each ability the zone view offers on `oid`.
fn offered_abilities(e: &mut GameEngine, oid: u32) -> Vec<(u32, bool, String)> {
    e.initial_response_batch()
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(view.clone()),
            _ => None,
        })
        .into_iter()
        .flat_map(|view| view.per_player)
        .flat_map(|player| player.battlefield_objects)
        .filter(|object| object.object_id == oid)
        .flat_map(|object| object.activated_abilities)
        .map(|ability| {
            (
                ability.ability_index,
                ability.activatable,
                ability.cost_label,
            )
        })
        .collect()
}

fn pool_total(e: &GameEngine, player: usize) -> u32 {
    let p = e.state.players[player].mana_pool.unrestricted();
    p.white + p.blue + p.black + p.red + p.green + p.colorless
}

#[test]
fn issue_564_patrol_signaler_untaps_itself_as_a_cost_and_creates_a_kithkin_soldier() {
    let mut e = engine(564_001, &["patrol_signaler"], &[]);
    let signaler = relocate_to_battlefield(&mut e, 0, "patrol_signaler", true);
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );

    let batch = apply_ability(&mut e, 0, signaler, 0, vec![]).expect("tapped source pays {Q}");
    assert!(!e.state.objects[&signaler].tapped, "{{Q}} untapped it");
    assert_eq!(
        untapped_edge(&batch),
        vec![signaler],
        "the relay is told about exactly the paid untap"
    );
    assert_eq!(pool_total(&e, 0), 0, "{{1}}{{W}} was paid");
    assert_eq!(e.state.stack.len(), 1, "the ability uses the stack");

    resolve_entire_stack_two_player(&mut e);
    let tokens = battlefield_token_oids(&e, 0, "kithkin_soldier_w_1_1");
    assert_eq!(tokens.len(), 1, "one 1/1 white Kithkin Soldier");
    assert_eq!(
        (
            e.effective_power(tokens[0]),
            e.effective_toughness(tokens[0])
        ),
        (Some(1), Some(1))
    );
}

#[test]
fn issue_564_an_untapped_source_cannot_pay_the_untap_symbol() {
    let mut e = engine(564_002, &["patrol_signaler"], &[]);
    let signaler = relocate_to_battlefield(&mut e, 0, "patrol_signaler", false);
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(
        zone_view_ability_flags(&mut e, 0, signaler),
        vec![false],
        "the client is not offered the ability"
    );

    assert!(apply_ability(&mut e, 0, signaler, 0, vec![]).is_err());
    assert!(!e.state.objects[&signaler].tapped);
    assert_eq!(pool_total(&e, 0), 2, "a rejected activation spends nothing");
    assert!(e.state.stack.is_empty());
}

#[test]
fn issue_564_safehold_sentry_obeys_summoning_sickness_then_gets_plus_zero_plus_two() {
    let mut e = engine(564_003, &["safehold_sentry"], &[]);
    let sentry = relocate_to_battlefield(&mut e, 0, "safehold_sentry", true);
    e.state.objects.get_mut(&sentry).unwrap().summoning_sick = true;
    e.initial_response_batch();
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 2,
            ..Default::default()
        },
    );
    assert_eq!(zone_view_ability_flags(&mut e, 0, sentry), vec![false]);
    assert!(
        apply_ability(&mut e, 0, sentry, 0, vec![]).is_err(),
        "CR 302.6 applies to {{Q}} as it does to {{T}}"
    );
    assert!(e.state.objects[&sentry].tapped);
    assert_eq!(pool_total(&e, 0), 3);

    e.state.objects.get_mut(&sentry).unwrap().summoning_sick = false;
    e.initial_response_batch();
    assert_eq!(zone_view_ability_flags(&mut e, 0, sentry), vec![true]);
    apply_ability(&mut e, 0, sentry, 0, vec![]).expect("controlled since the turn began");
    assert!(!e.state.objects[&sentry].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(sentry), e.effective_toughness(sentry)),
        (Some(2), Some(4)),
        "printed 2/2 gets +0/+2"
    );
}

#[test]
fn issue_564_a_stun_counter_replaces_the_untap_but_the_cost_is_paid() {
    let mut e = engine(564_004, &[], &["merrow_wavebreakers"]);
    // Move to player 1's turn so the Wavebreakers' controller is active; the engine fixture
    // relocation clears summoning sickness.
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    let breakers = relocate_to_battlefield(&mut e, 1, "merrow_wavebreakers", true);
    e.state
        .objects
        .get_mut(&breakers)
        .unwrap()
        .set_counter(CounterKind::Stun, 1);
    e.initial_response_batch();
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    );

    let batch = apply_ability(&mut e, 1, breakers, 0, vec![]).expect("stun does not forbid {Q}");
    assert!(
        e.state.objects[&breakers].tapped,
        "CR 122.1d: the stun counter is removed instead of untapping"
    );
    assert_eq!(
        e.state.objects[&breakers].counter_count(CounterKind::Stun),
        0
    );
    assert!(untapped_edge(&batch).is_empty(), "nothing became untapped");
    assert_eq!(pool_total(&e, 1), 0);

    resolve_entire_stack_two_player(&mut e);
    assert!(e
        .characteristics(breakers)
        .unwrap()
        .has_keyword(tricerules_cards::Keyword::Flying));
}

#[test]
fn issue_564_pili_pala_is_a_mana_ability_that_untaps_for_mana() {
    for option in 0u32..5 {
        let mut e = engine(564_010 + u64::from(option), &["pili-pala"], &[]);
        let pala = relocate_to_battlefield(&mut e, 0, "pili-pala", true);
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 2,
                ..Default::default()
            },
        );
        let mut command = activate_ability_for(&e, pala, 0, vec![]);
        let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
            unreachable!()
        };
        ability.mana_option_index = option;
        let batch = e
            .apply_scenario_command(0, &command)
            .expect("{2}, {Q}: add one mana of any color");
        assert!(!e.state.objects[&pala].tapped, "option {option}");
        assert_eq!(untapped_edge(&batch), vec![pala], "option {option}");
        assert!(
            e.state.stack.is_empty(),
            "mana abilities don't use the stack"
        );
        let p = e.state.players[0].mana_pool.unrestricted();
        let mut colors = [p.white, p.blue, p.black, p.red, p.green];
        assert_eq!(colors[option as usize], 1, "option {option}");
        colors[option as usize] = 0;
        assert_eq!(colors, [0; 5], "option {option}");
        assert_eq!(p.colorless, 0, "{{2}} was paid");
    }

    let mut e = engine(564_020, &["pili-pala"], &[]);
    let pala = relocate_to_battlefield(&mut e, 0, "pili-pala", false);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    assert!(apply_ability(&mut e, 0, pala, 0, vec![]).is_err());
    assert_eq!(pool_total(&e, 0), 2);
}

#[test]
fn issue_564_crackleburr_untaps_two_other_tapped_blue_creatures_to_bounce_a_creature() {
    let mut e = engine(
        564_030,
        &[
            "crackleburr",
            "merrow_wavebreakers",
            "merrow_grimeblotter",
            "patrol_signaler",
        ],
        &["safehold_sentry"],
    );
    let burr = relocate_to_battlefield(&mut e, 0, "crackleburr", true);
    let blue_one = relocate_to_battlefield(&mut e, 0, "merrow_wavebreakers", true);
    let blue_two = relocate_to_battlefield(&mut e, 0, "merrow_grimeblotter", true);
    let white = relocate_to_battlefield(&mut e, 0, "patrol_signaler", true);
    let victim = relocate_to_battlefield(&mut e, 1, "safehold_sentry", false);
    let mana = || ManaGift {
        u: 2,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana());

    // Crackleburr pays {Q} itself, so it can't also be one of the two blue creatures.
    let with_source = objects_selection(&e, 2, &[burr, blue_one]);
    assert!(e
        .apply_scenario_command(
            0,
            &activate_ability_with_costs(burr, 1, target_object(victim), vec![with_source]),
        )
        .is_err());
    // A nonblue creature does not match.
    let with_white = objects_selection(&e, 2, &[blue_one, white]);
    assert!(e
        .apply_scenario_command(
            0,
            &activate_ability_with_costs(burr, 1, target_object(victim), vec![with_white]),
        )
        .is_err());
    assert!(e.state.objects[&burr].tapped && e.state.objects[&blue_one].tapped);
    assert_eq!(pool_total(&e, 0), 2, "rejected activations pay nothing");

    let blues = objects_selection(&e, 2, &[blue_one, blue_two]);
    let batch = e
        .apply_scenario_command(
            0,
            &activate_ability_with_costs(burr, 1, target_object(victim), vec![blues]),
        )
        .expect("{U/R}{U/R}, {Q}, untap two tapped blue creatures");
    let mut edge = untapped_edge(&batch);
    edge.sort_unstable();
    let mut expected = vec![burr, blue_one, blue_two];
    expected.sort_unstable();
    assert_eq!(edge, expected);
    assert!(e.state.objects[&white].tapped);

    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&victim].zone, Zone::Hand);
    assert!(e.state.players[1].hand.contains(&victim));
}

#[test]
fn issue_564_crackleburr_untap_cost_rejects_an_untapped_blue_creature() {
    let mut e = engine(
        564_031,
        &["crackleburr", "merrow_wavebreakers", "merrow_grimeblotter"],
        &["safehold_sentry"],
    );
    let burr = relocate_to_battlefield(&mut e, 0, "crackleburr", true);
    let tapped_blue = relocate_to_battlefield(&mut e, 0, "merrow_wavebreakers", true);
    let untapped_blue = relocate_to_battlefield(&mut e, 0, "merrow_grimeblotter", false);
    let victim = relocate_to_battlefield(&mut e, 1, "safehold_sentry", false);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let selection = objects_selection(&e, 2, &[tapped_blue, untapped_blue]);
    assert!(e
        .apply_scenario_command(
            0,
            &activate_ability_with_costs(burr, 1, target_object(victim), vec![selection]),
        )
        .is_err());
    assert!(e.state.objects[&burr].tapped, "the {{Q}} cost is atomic");
    assert!(e.state.objects[&tapped_blue].tapped);
    assert_eq!(e.state.objects[&victim].zone, Zone::Battlefield);
}

#[test]
fn issue_564_crackleburr_taps_two_other_untapped_red_creatures_to_deal_three_damage() {
    let mut e = engine(
        564_032,
        &["crackleburr", "hateflayer", "duergar_mine-captain"],
        &[],
    );
    let burr = relocate_to_battlefield(&mut e, 0, "crackleburr", false);
    let red_one = relocate_to_battlefield(&mut e, 0, "hateflayer", false);
    let red_two = relocate_to_battlefield(&mut e, 0, "duergar_mine-captain", false);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 2,
            ..Default::default()
        },
    );
    let with_source = objects_selection(&e, 2, &[burr, red_one]);
    assert!(e
        .apply_scenario_command(
            0,
            &activate_ability_with_costs(burr, 0, target_player(1), vec![with_source]),
        )
        .is_err());

    let reds = objects_selection(&e, 2, &[red_one, red_two]);
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(burr, 0, target_player(1), vec![reds]),
    )
    .expect("{U/R}{U/R}, {T}, tap two untapped red creatures");
    assert!(e.state.objects[&burr].tapped);
    assert!(e.state.objects[&red_one].tapped && e.state.objects[&red_two].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
}

#[test]
fn issue_564_umbral_mantle_grants_the_equipped_creature_a_plus_two_plus_two_untap_ability() {
    let mut e = engine(564_040, &["umbral_mantle", "safehold_sentry"], &[]);
    // Enter through the engine so the Equipment's static ability is registered.
    let mantle = move_ready_to_battlefield(&mut e, 0, "umbral_mantle");
    let sentry = relocate_to_battlefield(&mut e, 0, "safehold_sentry", false);
    apply_ability(&mut e, 0, mantle, 0, target_object(sentry)).expect("Equip {0}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&mantle].attached_to,
        Some(tricerules_core::AttachmentRecipient::Object(sentry))
    );
    let offered = offered_abilities(&mut e, sentry);
    let printed = offered
        .iter()
        .find(|(_, _, cost)| cost == "{2}{W}, {Q}")
        .expect("the Sentry's own ability");
    let (slot, activatable, _) = offered
        .iter()
        .find(|(_, _, cost)| cost == "{3}, {Q}")
        .cloned()
        .expect("the equipped creature has the granted {3}, {Q} ability");
    assert!(
        !printed.1 && !activatable,
        "neither is payable while untapped"
    );

    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 3,
            ..Default::default()
        },
    );
    assert!(
        apply_ability(&mut e, 0, sentry, slot, vec![]).is_err(),
        "the untapped creature can't pay {{Q}}"
    );
    e.state.objects.get_mut(&sentry).unwrap().tapped = true;
    e.initial_response_batch();
    apply_ability(&mut e, 0, sentry, slot, vec![]).expect("the equipped creature untaps itself");
    assert!(!e.state.objects[&sentry].tapped);
    assert!(
        !e.state.objects[&mantle].tapped,
        "the Equipment is not the source"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(sentry), e.effective_toughness(sentry)),
        (Some(4), Some(4))
    );
}

#[test]
fn issue_564_farmstead_gleaner_stays_tapped_through_its_untap_step_but_pays_its_own_untap() {
    let mut e = engine(564_050, &["farmstead_gleaner"], &[]);
    // Enter through the engine so its static untap-step exclusion is registered.
    let gleaner = move_ready_to_battlefield(&mut e, 0, "farmstead_gleaner");
    e.state.objects.get_mut(&gleaner).unwrap().tapped = true;
    end_active_turn(&mut e, 0);
    advance_to_main1_from_game_start(&mut e);
    end_active_turn(&mut e, 1);
    assert_eq!(e.state.active_player_id(), 0);
    assert_eq!(
        e.state.turn_step,
        TurnStep::Upkeep,
        "past its controller's untap step"
    );
    assert!(
        e.state.objects[&gleaner].tapped,
        "it doesn't untap during its controller's untap step"
    );
    advance_to_main1_from_game_start(&mut e);
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, gleaner, 0, vec![]).expect("{2}, {Q}");
    assert!(!e.state.objects[&gleaner].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&gleaner].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(gleaner), e.effective_toughness(gleaner)),
        (Some(3), Some(3))
    );
}

#[test]
fn issue_564_hateflayer_deals_damage_equal_to_its_power_with_wither() {
    let mut e = engine(564_060, &["hateflayer"], &["merrow_wavebreakers"]);
    let flayer = relocate_to_battlefield(&mut e, 0, "hateflayer", true);
    let target = relocate_to_battlefield(&mut e, 1, "merrow_wavebreakers", false);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, flayer, 0, target_object(target)).expect("{2}{R}, {Q}");
    resolve_entire_stack_two_player(&mut e);
    // Five damage from a source with wither is five -1/-1 counters on the 3/3, not damage.
    assert_eq!(e.state.objects[&target].zone, Zone::Graveyard);

    let mut e = engine(564_061, &["hateflayer"], &[]);
    let flayer = relocate_to_battlefield(&mut e, 0, "hateflayer", true);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, flayer, 0, target_player(1)).expect("{2}{R}, {Q} at a player");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 15, "damage equals its power, 5");
}

#[test]
fn issue_564_hateflayer_wither_damage_becomes_minus_one_counters() {
    let mut e = engine(564_062, &["hateflayer"], &[]);
    let flayer = relocate_to_battlefield(&mut e, 0, "hateflayer", true);
    // The opponent's 5/5 Hateflayer with one +1/+1 counter survives five wither damage.
    inject_card_into_hand(&mut e, 1, "hateflayer");
    let big = put_creature_on_battlefield(&mut e, 1, "hateflayer");
    e.state
        .objects
        .get_mut(&big)
        .unwrap()
        .set_counter(CounterKind::PlusOnePlusOne, 1);
    e.initial_response_batch();
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, flayer, 0, target_object(big)).expect("{2}{R}, {Q}");
    resolve_entire_stack_two_player(&mut e);
    let object = &e.state.objects[&big];
    assert_eq!(object.zone, Zone::Battlefield);
    assert_eq!(object.damage, 0, "wither damage is dealt as counters");
    // Five -1/-1 counters annihilate with the one +1/+1 counter (CR 704.5q): four remain.
    assert_eq!(object.counter_count(CounterKind::MinusOneMinusOne), 4);
    assert_eq!(object.counter_count(CounterKind::PlusOnePlusOne), 0);
    assert_eq!(
        (e.effective_power(big), e.effective_toughness(big)),
        (Some(1), Some(1))
    );
}

#[test]
fn issue_564_gilder_bairn_doubles_each_kind_of_counter_on_target_permanent() {
    let mut e = engine(564_070, &["gilder_bairn", "farmstead_gleaner"], &[]);
    let bairn = relocate_to_battlefield(&mut e, 0, "gilder_bairn", true);
    let gleaner = relocate_to_battlefield(&mut e, 0, "farmstead_gleaner", false);
    {
        let object = e.state.objects.get_mut(&gleaner).unwrap();
        object.set_counter(CounterKind::PlusOnePlusOne, 2);
        object.set_counter(CounterKind::Stun, 1);
    }
    e.initial_response_batch();
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, bairn, 0, target_object(gleaner)).expect("{2}{G/U}, {Q}");
    resolve_entire_stack_two_player(&mut e);
    let object = &e.state.objects[&gleaner];
    assert_eq!(object.counter_count(CounterKind::PlusOnePlusOne), 4);
    assert_eq!(object.counter_count(CounterKind::Stun), 2);
}

#[test]
fn issue_564_order_of_whiteclay_returns_a_mana_value_three_or_less_creature_card() {
    let mut e = engine(564_080, &["order_of_whiteclay"], &[]);
    let order = relocate_to_battlefield(&mut e, 0, "order_of_whiteclay", true);
    let small = inject_graveyard_card(&mut e, 0, "safehold_sentry");
    let large = inject_graveyard_card(&mut e, 0, "hateflayer");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 2,
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        apply_ability(&mut e, 0, order, 0, target_object(large)).is_err(),
        "mana value 7 is not a legal target"
    );
    apply_ability(&mut e, 0, order, 0, target_object(small)).expect("{1}{W}{W}, {Q}");
    resolve_entire_stack_two_player(&mut e);
    let returned = battlefield_object_for_card(&e, 0, "safehold_sentry");
    assert!(!e.state.objects[&returned].tapped, "it returns untapped");
    assert_eq!(count_card_id_in_graveyard(&e, 0, "hateflayer"), 1);
}

#[test]
fn issue_564_merrow_grimeblotter_and_silkbind_faerie_affect_their_targets() {
    let mut e = engine(
        564_090,
        &["merrow_grimeblotter", "silkbind_faerie"],
        &["safehold_sentry"],
    );
    let blotter = relocate_to_battlefield(&mut e, 0, "merrow_grimeblotter", true);
    let faerie = relocate_to_battlefield(&mut e, 0, "silkbind_faerie", true);
    let target = relocate_to_battlefield(&mut e, 1, "safehold_sentry", false);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, blotter, 0, target_object(target)).expect("{1}{U/B}, {Q}");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(0), Some(2)),
        "printed 2/2 gets -2/-0"
    );
    apply_ability(&mut e, 0, faerie, 0, target_object(target)).expect("{1}{W/U}, {Q}");
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&target].tapped, "tap target creature");
    assert!(!e.state.objects[&faerie].tapped && !e.state.objects[&blotter].tapped);
}

#[test]
fn issue_564_duergar_mine_captain_untaps_while_attacking_and_pumps_attackers() {
    let mut e = engine(
        564_100,
        &["duergar_mine-captain", "safehold_sentry", "patrol_signaler"],
        &[],
    );
    let captain = relocate_to_battlefield(&mut e, 0, "duergar_mine-captain", false);
    let sentry = relocate_to_battlefield(&mut e, 0, "safehold_sentry", false);
    let home = relocate_to_battlefield(&mut e, 0, "patrol_signaler", false);
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    pass_priority_round(&mut e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    e.apply_scenario_command(0, &declare_attackers(vec![captain, sentry]))
        .expect("attack with the captain and the sentry");
    assert!(e.state.objects[&captain].tapped);
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            c: 1,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, captain, 0, vec![]).expect("{1}{R/W}, {Q} on an attacker");
    assert!(!e.state.objects[&captain].tapped);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(captain),
        Some(3),
        "still attacking: 2 + 1"
    );
    assert_eq!(e.effective_power(sentry), Some(3), "attacking: 2 + 1");
    assert_eq!(e.effective_power(home), Some(1), "not attacking");
}
