//! Issue #332: looking at, casting, playing and plotting the top card of a library (CR 401.5).
//!
//! Expected values come from the cards' Oracle text and rulings.
use super::helpers::*;
use super::issue_320_plot::{advance_to_player_main1, cast_plotted, engine, exile_cast_action};
use super::q166_batch_a::granted_slot;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::{EngineError, TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, CastMethod, ExecutePermanentAction, LegalZoneCastAction,
    PermanentActionKind,
};

const ASSEMBLE: &str = "assemble_the_players";
const VIZIER: &str = "vizier_of_the_menagerie";
const MIKEY_AND_DON: &str = "mikey_&_don,_party_planners";
const FBLTHP: &str = "fblthp,_lost_on_the_range";

fn with_permanents(seed: u64, permanents: &[&str]) -> GameEngine {
    let mut e = engine(seed);
    for card in permanents {
        inject_permanent_on_battlefield(&mut e, 0, card);
    }
    e
}

fn on_top(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    let id = inject_library_card(e, player, card);
    e.state.players[player].library.retain(|&other| other != id);
    e.state.players[player].library.push_front(id);
    id
}

fn offers(e: &mut GameEngine, top: u32) -> Vec<LegalZoneCastAction> {
    e.initial_response_batch().legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .filter(|action| action.object_id == top)
        .cloned()
        .collect()
}

fn cast(offer: &LegalZoneCastAction, x_value: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            source: Some(rv1::CastSource {
                location: Some(rv1::cast_source::Location::LibraryObjectId(offer.object_id)),
                expected_zone_change_generation: Some(offer.zone_change_generation),
            }),
            face_index: offer.face_index,
            cast_method: offer.cast_method,
            prototyped: offer.prototyped,
            casting_permission_id: offer.casting_permission_id,
            x_value,
            ..Default::default()
        })),
    }
}

fn five_of_each(e: &mut GameEngine) {
    give_mana(
        e,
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
}

fn cast_and_resolve(e: &mut GameEngine, offer: &LegalZoneCastAction, x_value: u32) {
    e.apply_scenario_command(0, &cast(offer, x_value))
        .expect("cast from the library");
    resolve_entire_stack_two_player(e);
}

#[test]
fn assemble_the_players_is_one_small_creature_spell_a_turn_for_each_object() {
    let mut e = with_permanents(332_001, &[ASSEMBLE, ASSEMBLE]);
    let mut spare = Vec::new();
    for card in [
        "ornithopter",
        "grizzly_bears",
        "grizzly_bears",
        "hill_giant",
    ] {
        spare.push(on_top(&mut e, 0, card));
    }
    five_of_each(&mut e);
    let giant = spare[3];
    assert!(offers(&mut e, giant).is_empty(), "power 3");
    e.state.players[0].library.pop_front();
    e.state.players[0].library.push_back(giant);

    // Two of them give two uses, but identical ones are a single offer at a time.
    for bear in [spare[2], spare[1]] {
        let [offer] = offers(&mut e, bear).try_into().expect("one offer");
        assert_eq!(offer.casting_permission_label, "Assemble the Players");
        cast_and_resolve(&mut e, &offer, 0);
        assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);
        // The spent permission can't be named again.
        let next = e.state.players[0].library[0];
        let mut again = offer.clone();
        again.object_id = next;
        again.zone_change_generation = 0;
        let before = e.diagnostic_snapshot().unwrap();
        assert!(matches!(
            e.apply_scenario_command(0, &cast(&again, 0)),
            Err(EngineError::Illegal(_))
        ));
        assert_eq!(e.diagnostic_snapshot().unwrap(), before);
    }
    let thopter = spare[0];
    assert!(offers(&mut e, thopter).is_empty(), "both uses are spent");

    // A new object has its own permission in the same turn.
    inject_permanent_on_battlefield(&mut e, 0, ASSEMBLE);
    assert_eq!(offers(&mut e, thopter).len(), 1);
    advance_to_player_main1(&mut e, 0);
    let top = on_top(&mut e, 0, "grizzly_bears");
    assert_eq!(offers(&mut e, top).len(), 1, "a new turn, a new use");
}

/// CR 604.3: a characteristic-defining ability sets the power in the library too.
#[test]
fn assemble_the_players_reads_a_power_that_counts() {
    let mut e = with_permanents(332_013, &[ASSEMBLE, "ornithopter", "grizzly_bears"]);
    let scion = on_top(&mut e, 0, "scion_of_the_wild");
    five_of_each(&mut e);
    let [offer] = offers(&mut e, scion).try_into().expect("power 2");
    inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(offers(&mut e, scion).is_empty(), "power 3");
    assert!(e.apply_scenario_command(0, &cast(&offer, 0)).is_err());
}

/// The ruling: a disguise card may be cast face down whatever its printed power.
#[test]
fn assemble_the_players_casts_a_big_disguise_creature_face_down_without_showing_it() {
    let mut e = with_permanents(332_002, &[ASSEMBLE]);
    let walker = on_top(&mut e, 0, "dog_walker");
    five_of_each(&mut e);
    let [offer] = offers(&mut e, walker).try_into().expect("one offer");
    assert_eq!(offer.cast_method, CastMethod::Disguise as i32);
    assert_eq!(offer.cost, "{3}");
    let batch = e.apply_scenario_command(0, &cast(&offer, 0)).unwrap();
    let pushed = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(rv1::ruled_event::Ev::StackPushed(pushed)) => Some(pushed),
            _ => None,
        })
        .expect("the spell is announced");
    assert!(pushed.face_down);
    assert_eq!(
        (pushed.card_id.as_str(), pushed.card_display_name.as_str()),
        ("", "")
    );
    let log = batch.events.iter().filter_map(|event| match &event.ev {
        Some(rv1::ruled_event::Ev::Log(log)) => Some(log.text.as_str()),
        _ => None,
    });
    assert!(log.into_iter().all(|line| !line.contains("Dog Walker")));
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.objects[&walker].face_down);
    assert_eq!(e.state.objects[&walker].zone, Zone::Battlefield);
}

#[test]
fn glarb_counts_x_in_the_mana_value() {
    let mut e = with_permanents(332_003, &["glarb,_calamitys_augur"]);
    let turtle = on_top(&mut e, 0, "horned_turtle");
    assert!(offers(&mut e, turtle).is_empty(), "mana value 3");
    let ivy = on_top(&mut e, 0, "ivy_elemental");
    five_of_each(&mut e);
    let [offer] = offers(&mut e, ivy).try_into().expect("one offer");
    assert_eq!(offer.min_x_value, 3, "{{X}}{{G}} with X=3 has mana value 4");
    let before = e.diagnostic_snapshot().unwrap();
    assert!(e.apply_scenario_command(0, &cast(&offer, 2)).is_err());
    assert_eq!(e.diagnostic_snapshot().unwrap(), before);
    cast_and_resolve(&mut e, &offer, 3);
    assert_eq!(
        e.state.objects[&ivy].counter_count(CounterKind::PlusOnePlusOne),
        3
    );

    // With an unlimited permission that takes any X, the other is still worth offering, and
    // each keeps its own lower bound.
    inject_permanent_on_battlefield(&mut e, 0, VIZIER);
    let ivy = on_top(&mut e, 0, "ivy_elemental");
    let mut minimums: Vec<_> = offers(&mut e, ivy)
        .iter()
        .map(|offer| (offer.casting_permission_label.clone(), offer.min_x_value))
        .collect();
    minimums.sort();
    assert_eq!(
        minimums,
        [
            ("Glarb, Calamity's Augur".to_owned(), 3),
            ("Vizier of the Menagerie".to_owned(), 0)
        ]
    );
}

/// Glarb reads each way to cast a prototype card by that spell's own mana value.
#[test]
fn a_prototyped_spell_is_checked_by_its_own_mana_value() {
    let mut e = with_permanents(332_004, &["glarb,_calamitys_augur"]);
    let thresher = on_top(&mut e, 0, "combat_thresher");
    let [offer] = offers(&mut e, thresher).try_into().expect("one offer");
    assert!(!offer.prototyped, "{{2}}{{W}} has mana value 3");
    inject_permanent_on_battlefield(&mut e, 0, VIZIER);
    let prototyped: Vec<_> = offers(&mut e, thresher)
        .into_iter()
        .filter(|offer| offer.prototyped)
        .map(|offer| offer.casting_permission_label)
        .collect();
    assert_eq!(prototyped, ["Vizier of the Menagerie"]);
}

#[test]
fn mikey_and_don_give_a_counter_only_to_a_creature_cast_with_their_permission() {
    let mut e = with_permanents(332_005, &[MIKEY_AND_DON, VIZIER]);
    let party = battlefield_object_for_card(&e, 0, MIKEY_AND_DON);
    five_of_each(&mut e);
    for (label, counters) in [
        ("Mikey & Don, Party Planners", 1),
        ("Vizier of the Menagerie", 0),
    ] {
        let turtle = on_top(&mut e, 0, "horned_turtle");
        let choices = offers(&mut e, turtle);
        assert_eq!(choices.len(), 2, "the two permissions differ");
        let offer = choices
            .iter()
            .find(|offer| offer.casting_permission_label == label)
            .unwrap();
        cast_and_resolve(&mut e, offer, 0);
        assert_eq!(
            e.state.objects[&turtle].counter_count(CounterKind::PlusOnePlusOne),
            counters
        );
    }

    // The counter goes with the spell even if Mikey & Don leave before it resolves.
    let turtle = on_top(&mut e, 0, "horned_turtle");
    let offer = offers(&mut e, turtle)
        .into_iter()
        .find(|offer| offer.casting_permission_label.starts_with("Mikey"))
        .unwrap();
    e.apply_scenario_command(0, &cast(&offer, 0)).unwrap();
    move_permanent_to_graveyard(&mut e, 0, party);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&turtle].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(e.state.objects[&party].zone, Zone::Graveyard);
}

#[test]
fn vizier_spends_any_mana_on_creature_spells_from_any_zone_only() {
    let mut e = with_permanents(332_006, &[VIZIER]);
    let vizier = battlefield_object_for_card(&e, 0, VIZIER);
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    inject_card_into_hand(&mut e, 0, "spatial_contortion");
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let contortion = hand_index_for_card(&e, 0, "spatial_contortion");
    assert!(
        e.apply_scenario_command(0, &cast_spell(contortion, target_object(vizier)))
            .is_err(),
        "{{C}} in an instant's cost still needs colorless mana"
    );
    let bears = hand_index_for_card(&e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &cast_spell(bears, vec![]))
        .expect("blue mana pays {1}{G}");
    resolve_entire_stack_two_player(&mut e);

    // The permission is read again when the spell is paid for.
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let bears = hand_index_for_card(&e, 0, "grizzly_bears");
    let Some(Cmd::CastSpell(command)) = cast_spell(bears, vec![]).cmd else {
        unreachable!()
    };
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::BeginSpellCast(rv1::BeginSpellCast {
                announcement: Some(rv1::SpellCastAnnouncement {
                    source: command.source,
                    cast_method: command.cast_method,
                    ..Default::default()
                }),
            })),
        },
    )
    .unwrap();
    move_permanent_to_graveyard(&mut e, 0, vizier);
    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    let transaction_id = e.state.pending_spell_cast.as_ref().unwrap().transaction_id;
    let commit = RuledCommand {
        cmd: Some(Cmd::CommitSpellCast(rv1::CommitSpellCast {
            transaction_id,
            ..Default::default()
        })),
    };
    assert!(e.apply_scenario_command(0, &commit).is_err());
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &commit).unwrap();
}

/// An off-color creature in hand must be reported as castable, so priority isn't passed for it.
#[test]
fn vizier_keeps_an_off_color_hand_creature_from_being_passed_over() {
    let ready = |permanents: &[&str]| {
        let mut e = with_permanents(332_007, permanents);
        for player in &mut e.state.players {
            player.hand.clear();
            player.library.clear();
        }
        inject_permanent_on_battlefield(&mut e, 0, "island");
        inject_permanent_on_battlefield(&mut e, 0, "island");
        inject_card_into_hand(&mut e, 0, "grizzly_bears");
        let batch = e.initial_response_batch();
        batch.legal_by_player[&0]
            .affordable_hand_indices
            .contains(&0)
    };
    assert!(!ready(&[]));
    assert!(ready(&[VIZIER]));
}

#[test]
fn mm_menon_mana_pays_only_for_spells_cast_from_outside_the_hand() {
    let mut e = engine(332_008);
    inject_card_into_hand(&mut e, 0, "mmmenon,_the_right_hand");
    move_ready_to_battlefield(&mut e, 0, "mmmenon,_the_right_hand");
    let sword = inject_permanent_on_battlefield(&mut e, 0, "short_sword");
    inject_card_into_hand(&mut e, 0, "short_sword");
    let top = on_top(&mut e, 0, "short_sword");
    let mana = granted_slot(&mut e, sword, "mmmenon,_the_right_hand");
    apply_ability(&mut e, 0, sword, mana, vec![]).expect("an artifact taps for mana");
    assert!(e.state.objects[&sword].tapped);

    let [offer] = offers(&mut e, top).try_into().expect("an artifact spell");
    assert_eq!(offer.eligible_restricted_mana_group_ids.len(), 1);
    let batch = e.initial_response_batch();
    let in_hand = batch.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.card_name == "Short Sword")
        .unwrap();
    assert!(in_hand.eligible_restricted_mana_group_ids.is_empty());

    let group = offer.eligible_restricted_mana_group_ids[0];
    let restricted = vec![rv1::ManaSpendSelection {
        restriction_group_id: group,
        u: 1,
        ..Default::default()
    }];
    let hand = hand_index_for_card(&e, 0, "short_sword");
    let mut from_hand = cast_spell(hand, vec![]);
    let mut from_library = cast(&offer, 0);
    for command in [&mut from_hand, &mut from_library] {
        let Some(Cmd::CastSpell(command)) = command.cmd.as_mut() else {
            unreachable!()
        };
        command.restricted_mana = restricted.clone();
    }
    assert!(e.apply_scenario_command(0, &from_hand).is_err());
    e.apply_scenario_command(0, &from_library)
        .expect("from the library");
}

#[test]
fn traveling_chocobo_repeats_only_triggers_its_lands_and_birds_cause() {
    let mut e = with_permanents(
        332_009,
        &["traveling_chocobo", "soul_warden", "plated_geopede"],
    );
    let life = |e: &GameEngine| e.state.players[0].life;
    five_of_each(&mut e);
    let start = life(&e);
    for (card, gained) in [("grizzly_bears", 1), ("birds_of_paradise", 2)] {
        let before = life(&e);
        inject_card_into_hand(&mut e, 0, card);
        let index = hand_index_for_card(&e, 0, card);
        e.apply_scenario_command(0, &cast_spell(index, vec![]))
            .unwrap();
        resolve_all(&mut e);
        assert_eq!(life(&e), before + gained, "{card}");
    }
    assert_eq!(life(&e), start + 3);

    // Landfall, from the library: the land's own controller has both permissions.
    let geopede = battlefield_object_for_card(&e, 0, "plated_geopede");
    play_top_forest(&mut e);
    let geopede = e.characteristics(geopede).unwrap();
    assert_eq!((geopede.power, geopede.toughness), (Some(5), Some(5)));

    // A second Chocobo sees itself enter, and the first sees it too: three triggers.
    inject_card_into_hand(&mut e, 0, "traveling_chocobo");
    let index = hand_index_for_card(&e, 0, "traveling_chocobo");
    e.apply_scenario_command(0, &cast_spell(index, vec![]))
        .unwrap();
    resolve_all(&mut e);
    assert_eq!(life(&e), start + 6);

    // Soul Warden also sees an opponent's Bird, which neither Chocobo doubles.
    deploy_opponent_bird(&mut e);
    resolve_all(&mut e);
    assert_eq!(life(&e), start + 7);
}

fn resolve_all(e: &mut GameEngine) {
    for _ in 0..20 {
        if !answer_trigger_order_in_engine_order(e) && e.state.stack.is_empty() {
            return;
        }
        if !e.state.stack.is_empty() {
            pass_priority_round(e);
        }
    }
}

fn deploy_opponent_bird(e: &mut GameEngine) {
    inject_card_into_hand(e, 1, "birds_of_paradise");
    move_ready_to_battlefield(e, 1, "birds_of_paradise");
}

#[test]
fn the_lunar_whale_opens_the_library_only_once_it_has_attacked() {
    let mut e = with_permanents(332_010, &["the_lunar_whale"]);
    let whale = battlefield_object_for_card(&e, 0, "the_lunar_whale");
    let pilot = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let shock = on_top(&mut e, 0, "shock");
    five_of_each(&mut e);
    assert!(offers(&mut e, shock).is_empty());
    e.apply_scenario_command(
        0,
        &activate_ability_with_costs(whale, 0, vec![], vec![crew_with(&e, pilot)]),
    )
    .expect("crew 1");
    resolve_entire_stack_two_player(&mut e);
    while e.state.turn_step != TurnStep::DeclareAttackers {
        pass_priority_round(&mut e);
    }
    e.apply_scenario_command(0, &declare_attackers(vec![whale]))
        .unwrap();
    let [offer] = offers(&mut e, shock).try_into().expect("any top card");
    assert_eq!(offer.casting_permission_label, "The Lunar Whale");

    // A Whale that leaves and returns hasn't attacked.
    *e.state.zone_change_generation.entry(whale).or_default() += 2;
    assert!(offers(&mut e, shock).is_empty());
}

fn crew_with(e: &GameEngine, creature: u32) -> CostSelection {
    CostSelection {
        cost_index: 0,
        selection: Some(rv1::cost_selection::Selection::BattlefieldObjects(
            rv1::CostObjectRefs {
                objects: vec![rv1::CostObjectRef {
                    object_id: creature,
                    zone_change_generation: e
                        .state
                        .zone_change_generation
                        .get(&creature)
                        .copied()
                        .unwrap_or(0),
                }],
            },
        )),
    }
}

fn plot_offers(e: &mut GameEngine, card: u32) -> Vec<(bool, String)> {
    e.initial_response_batch().legal_by_player[&0]
        .permanent_actions
        .iter()
        .filter(|action| {
            action.kind == PermanentActionKind::Plot as i32 && action.object_id == card
        })
        .map(|action| (action.plot_for_mana_cost, action.mana_cost.clone()))
        .collect()
}

fn plot(
    e: &mut GameEngine,
    card: u32,
    for_mana_cost: bool,
) -> Result<RuledEventBatch, EngineError> {
    execute_permanent_action_with_payment(
        e,
        0,
        RuledCommand {
            cmd: Some(Cmd::ExecutePermanentAction(ExecutePermanentAction {
                kind: PermanentActionKind::Plot as i32,
                object_id: card,
                face_index: Some(0),
                plot_for_mana_cost: for_mana_cost,
                ..Default::default()
            })),
        },
    )
}

#[test]
fn fblthp_plots_the_nonland_top_card_for_its_mana_cost_or_its_own_plot_cost() {
    let mut e = with_permanents(332_011, &[FBLTHP]);
    let forest = on_top(&mut e, 0, "forest");
    assert!(plot_offers(&mut e, forest).is_empty(), "a land");
    // Both halves of a split card make up its mana cost (CR 709.4b).
    let split = on_top(&mut e, 0, "assault_battery");
    assert_eq!(plot_offers(&mut e, split), [(true, "{R}{3}{G}".to_owned())]);
    // X is 0.
    let ivy = on_top(&mut e, 0, "ivy_elemental");
    assert_eq!(plot_offers(&mut e, ivy), [(true, "{G}".to_owned())]);

    let djinn = on_top(&mut e, 0, "djinn_of_fools_fall");
    let both = [(true, "{4}{U}".to_owned()), (false, "{3}{U}".to_owned())];
    assert_eq!(plot_offers(&mut e, djinn), both);
    assert!(
        plot_offers(&mut e, ivy).is_empty(),
        "only the top card has plot"
    );
    // "Plotting cards from your hand costs {2} less" doesn't reach the library.
    inject_permanent_on_battlefield(&mut e, 0, "doc_aurlock,_grizzled_genius");
    assert_eq!(plot_offers(&mut e, djinn), both);
    let in_hand = inject_card_into_hand(&mut e, 0, "djinn_of_fools_fall");
    assert_eq!(plot_offers(&mut e, in_hand), [(false, "{1}{U}".to_owned())]);

    give_mana(
        &mut e,
        0,
        ManaGift {
            u: 4,
            ..Default::default()
        },
    );
    assert!(plot(&mut e, djinn, true).is_err(), "{{4}}{{U}} needs five");
    plot(&mut e, djinn, false).expect("its own plot cost");
    assert!(e.state.players[0].mana_pool.is_empty());
    assert_eq!(e.state.objects[&djinn].zone, Zone::Exile);
    assert_eq!(e.state.players[0].library[0], ivy);
    assert!(
        exile_cast_action(&mut e, 0, djinn).is_none(),
        "not this turn"
    );

    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    plot(&mut e, ivy, true).expect("plotted for its mana cost");
    advance_to_player_main1(&mut e, 0);
    cast_plotted(&mut e, djinn, vec![]);
    assert_eq!(e.state.objects[&djinn].zone, Zone::Stack);
}

fn drawn_this_turn(e: &GameEngine) -> u32 {
    e.state.turn_history.current.player(0).cards_drawn
}

#[test]
fn iron_lad_draws_a_revealed_artifact_card_and_leaves_any_other() {
    let mut e = with_permanents(332_012, &["iron_lad,_diverging_destiny"]);
    let lad = battlefield_object_for_card(&e, 0, "iron_lad,_diverging_destiny");
    for (card, zone, drawn) in [
        ("short_sword", Zone::Hand, 1),
        ("grizzly_bears", Zone::Library, 0),
    ] {
        let top = on_top(&mut e, 0, card);
        e.state.objects.get_mut(&lad).unwrap().tapped = false;
        let before = drawn_this_turn(&e);
        apply_ability(&mut e, 0, lad, 0, vec![]).unwrap();
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&top].zone, zone, "{card}");
        assert_eq!(drawn_this_turn(&e), before + drawn);
    }
}

#[test]
fn johann_casts_an_adventure_half_but_not_the_creature() {
    let mut e = with_permanents(332_013, &["johann,_apprentice_sorcerer"]);
    let giant = on_top(&mut e, 0, "bonecrusher_giant_stomp");
    let [offer] = offers(&mut e, giant).try_into().expect("one offer");
    assert_eq!(offer.card_name, "Stomp");
}

#[test]
fn ka_zar_brings_zabu_who_grows_with_a_land_from_the_library() {
    let mut e = engine(332_014);
    inject_card_into_hand(&mut e, 0, "ka-zar_of_the_savage_land");
    five_of_each(&mut e);
    let index = hand_index_for_card(&e, 0, "ka-zar_of_the_savage_land");
    e.apply_scenario_command(0, &cast_spell(index, vec![]))
        .unwrap();
    resolve_all(&mut e);
    let [zabu] = battlefield_token_oids(&e, 0, "zabu_g_2_2_landfall")
        .try_into()
        .expect("one Zabu");
    play_top_forest(&mut e);
    let zabu = e.characteristics(zabu).unwrap();
    assert_eq!((zabu.power, zabu.toughness), (Some(3), Some(3)));
    assert!(zabu.has_supertype("Legendary") && zabu.has_type("Cat"));
}

fn play_top_forest(e: &mut GameEngine) {
    let forest = on_top(e, 0, "forest");
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::PlayLand(PlayLand {
                source: Some(rv1::LandSource {
                    location: Some(rv1::land_source::Location::LibraryObjectId(forest)),
                    expected_zone_change_generation: Some(0),
                }),
                ..Default::default()
            })),
        },
    )
    .expect("play the top land");
    resolve_all(e);
}
