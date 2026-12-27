//! Reflexive triggered abilities created by resolving spells (CR 603.12).
//!
//! A reflexive ability follows the delayed-trigger source rules: when a spell creates it, its
//! source is that spell and its controller is the player who controlled the spell as it resolved
//! (CR 603.7d). It triggers only if its action was taken during the creating resolution and is
//! targeted as it goes on the stack (CR 603.3d). Expectations come from the printed Oracle text
//! and Scryfall rulings of Lithobraking, Hypothesizzle, Faebloom Trick and Earth Rumble.
use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_core::Zone;

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("island", &[]), deck_with("plains", &[])]),
    )
}

fn cast_from_hand(e: &mut GameEngine, card: &str, targets: Vec<TargetRef>) -> u32 {
    let oid = inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    oid
}

fn select_branch(index: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            decision: ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: index,
            ..Default::default()
        })),
    }
}

fn decline() -> RuledCommand {
    submit_resolution_decision(ResolutionChoiceDecision::Decline)
}

fn choose_reflexive_targets(e: &mut GameEngine, targets: Vec<TargetRef>) {
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the reflexive ability waits for its targets"
    );
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                decline: false,
                selected_modes: Vec::new(),
                targets,
            })),
        },
    )
    .expect("choose the reflexive ability's targets");
}

fn grouped(object_id: u32, group_index: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index,
        ..Default::default()
    }
}

fn reflexive_on_stack(e: &GameEngine) -> bool {
    e.state.stack.iter().any(|item| item.is_triggered)
}

#[test]
fn lithobraking_sacrifice_creates_a_reflexive_sweep_dealt_by_the_red_spell() {
    let mut e = engine(603_120);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let dreadmaw = inject_permanent_on_battlefield(&mut e, 1, "colossal_dreadmaw");
    // Protection from red prevents the damage only if the source is the red spell (CR 603.7d,
    // 702.16e). A colorless or absent source would deal it.
    let disciple = inject_permanent_on_battlefield(&mut e, 1, "disciple_of_law");

    let spell = cast_from_hand(&mut e, "lithobraking", Vec::new());
    pass_both_players(&mut e);
    assert_eq!(
        battlefield_token_oids(&e, 0, "lander").len(),
        1,
        "the Lander is created before the sacrifice choice"
    );
    e.apply_scenario_command(0, &select_branch(0))
        .expect("choose to sacrifice an artifact");
    e.apply_scenario_command(0, &submit_resolution_choice(vec![artifact]))
        .expect("sacrifice Sol Ring");
    assert_eq!(e.state.objects[&artifact].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&spell].zone,
        Zone::Graveyard,
        "the spell finishes resolving before its reflexive ability resolves"
    );
    assert!(
        reflexive_on_stack(&e),
        "sacrificing creates the reflexive ability"
    );
    let stack_item = e.state.stack.last().expect("reflexive ability");
    assert_eq!(stack_item.controller, 0);
    assert_eq!(stack_item.card_id, "lithobraking");

    pass_both_players(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Graveyard,
        "2 damage kills a 2/2"
    );
    assert_eq!(
        e.state.objects[&dreadmaw].damage, 2,
        "each creature is dealt 2"
    );
    assert_eq!(e.state.objects[&disciple].zone, Zone::Battlefield);
    assert_eq!(
        e.state.objects[&disciple].damage, 0,
        "protection from red prevents damage from the red spell"
    );
}

#[test]
fn lithobraking_declining_the_sacrifice_creates_no_reflexive_ability() {
    let mut e = engine(603_121);
    let artifact = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");

    cast_from_hand(&mut e, "lithobraking", Vec::new());
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &decline())
        .expect("decline the sacrifice");

    assert!(e.state.stack.is_empty(), "no reflexive ability");
    assert!(e.state.pending_triggers.is_empty());
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bears].damage, 0);
}

#[test]
fn hypothesizzle_discarding_a_nonland_card_targets_a_creature_as_the_ability_triggers() {
    let mut e = engine(603_122);
    let dreadmaw = inject_permanent_on_battlefield(&mut e, 1, "colossal_dreadmaw");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let bolt = inject_card_into_hand(&mut e, 0, "lightning_bolt");

    cast_from_hand(&mut e, "hypothesizzle", Vec::new());
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &select_branch(0))
        .expect("choose to discard a nonland card");
    let offered = &e
        .state
        .pending_resolution
        .as_ref()
        .expect("discard payment prompt")
        .presentation;
    assert!(offered.candidates.contains(&bolt));
    assert!(
        offered
            .candidates
            .iter()
            .all(|oid| e.state.objects[oid].card_id != "island"),
        "land cards are not offered"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![bolt]))
        .expect("discard Lightning Bolt");
    assert_eq!(e.state.objects[&bolt].zone, Zone::Graveyard);

    choose_reflexive_targets(&mut e, target_object(bears));
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&bears].zone, Zone::Graveyard, "4 damage");
    assert_eq!(
        e.state.objects[&dreadmaw].damage, 0,
        "only the target is dealt damage"
    );
}

#[test]
fn hypothesizzle_with_only_lands_in_hand_draws_and_creates_no_reflexive_ability() {
    let mut e = engine(603_123);
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let hand: Vec<u32> = e.state.players[0].hand.drain(..).collect();
    for oid in hand {
        e.state.objects.remove(&oid);
    }
    let library: Vec<u32> = e.state.players[0].library.iter().take(2).copied().collect();

    cast_from_hand(&mut e, "hypothesizzle", Vec::new());
    pass_both_players(&mut e);
    for oid in &library {
        assert_eq!(e.state.objects[oid].zone, Zone::Hand, "draws two");
    }
    if e.state.pending_resolution.is_some() {
        e.apply_scenario_command(0, &decline())
            .expect("decline the unpayable discard");
    }
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert_eq!(e.state.objects[&bears].damage, 0);
}

#[test]
fn faebloom_trick_creates_two_faeries_then_taps_an_opponents_creature() {
    let mut e = engine(603_124);
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");
    let mine = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");

    cast_from_hand(&mut e, "faebloom_trick", Vec::new());
    pass_both_players(&mut e);
    let faeries = battlefield_token_oids(&e, 0, "faerie_u_1_1_flying");
    assert_eq!(faeries.len(), 2, "two Faeries");
    for faerie in &faeries {
        assert_eq!(e.effective_power(*faerie), Some(1));
        assert_eq!(e.effective_toughness(*faerie), Some(1));
    }
    let offer = e.state.pending_triggers[0].clone();
    assert!(
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                    decline: false,
                    selected_modes: Vec::new(),
                    targets: target_object(mine),
                })),
            },
        )
        .is_err(),
        "only a creature an opponent controls is a legal target"
    );
    assert_eq!(e.state.pending_triggers[0].object_id, offer.object_id);
    choose_reflexive_targets(&mut e, target_object(bears));
    pass_both_players(&mut e);
    assert!(e.state.objects[&bears].tapped);
    assert!(!e.state.objects[&mine].tapped);
}

#[test]
fn earth_rumble_earthbends_then_up_to_one_creature_you_control_fights() {
    let mut e = engine(603_125);
    let forest = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let dreadmaw = inject_permanent_on_battlefield(&mut e, 0, "colossal_dreadmaw");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");

    cast_from_hand(&mut e, "earth_rumble", target_object(forest));
    pass_both_players(&mut e);
    assert_eq!(
        (e.effective_power(forest), e.effective_toughness(forest)),
        (Some(2), Some(2)),
        "earthbend 2 makes a 0/0 land creature with two +1/+1 counters"
    );
    choose_reflexive_targets(&mut e, vec![grouped(dreadmaw, 0), grouped(bears, 1)]);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Graveyard,
        "6 damage from the fight"
    );
    assert_eq!(e.state.objects[&dreadmaw].damage, 2, "the 2/2 deals 2 back");
}

#[test]
fn earth_rumble_with_no_creature_you_control_chosen_deals_no_fight_damage() {
    let mut e = engine(603_126);
    let forest = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let bears = inject_permanent_on_battlefield(&mut e, 1, "grizzly_bears");

    cast_from_hand(&mut e, "earth_rumble", target_object(forest));
    pass_both_players(&mut e);
    choose_reflexive_targets(&mut e, vec![grouped(bears, 1)]);
    pass_both_players(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&bears].damage, 0);
    assert_eq!(e.state.objects[&forest].damage, 0);
}

fn cast_killmonger_to_its_choice(e: &mut GameEngine) -> u32 {
    let killmonger = cast_from_hand(e, "killmonger,_scourge_of_wakanda", Vec::new());
    pass_both_players(e);
    assert_eq!(e.state.objects[&killmonger].zone, Zone::Battlefield);
    pass_both_players(e);
    killmonger
}

#[test]
fn killmonger_sacrificing_another_creature_destroys_an_opponents_nonland_permanent() {
    let mut e = engine(603_127);
    let fodder = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let ring = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let their_land = inject_permanent_on_battlefield(&mut e, 1, "plains");
    let my_ring = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");

    let killmonger = cast_killmonger_to_its_choice(&mut e);
    e.apply_scenario_command(0, &select_branch(0))
        .expect("choose to sacrifice another creature");
    let offered = &e
        .state
        .pending_resolution
        .as_ref()
        .expect("sacrifice payment prompt")
        .presentation;
    assert!(offered.candidates.contains(&fodder));
    assert!(
        !offered.candidates.contains(&killmonger),
        "Killmonger can't sacrifice itself"
    );
    e.apply_scenario_command(0, &submit_resolution_choice(vec![fodder]))
        .expect("sacrifice Grizzly Bears");
    assert_eq!(e.state.objects[&fodder].zone, Zone::Graveyard);

    for illegal in [their_land, my_ring] {
        assert!(
            e.apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                        decline: false,
                        selected_modes: Vec::new(),
                        targets: target_object(illegal),
                    })),
                },
            )
            .is_err(),
            "a land or a permanent you control is not a legal target"
        );
    }
    choose_reflexive_targets(&mut e, target_object(ring));
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&ring].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&my_ring].zone, Zone::Battlefield);
}

#[test]
fn killmonger_declining_the_sacrifice_destroys_nothing() {
    let mut e = engine(603_128);
    let fodder = inject_permanent_on_battlefield(&mut e, 0, "grizzly_bears");
    let ring = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");

    cast_killmonger_to_its_choice(&mut e);
    e.apply_scenario_command(0, &decline())
        .expect("decline the sacrifice");
    assert!(e.state.stack.is_empty());
    assert!(e.state.pending_triggers.is_empty());
    assert_eq!(e.state.objects[&fodder].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&ring].zone, Zone::Battlefield);
}

#[test]
fn killmonger_gets_plus_two_plus_one_with_two_creature_cards_in_your_graveyard() {
    let mut e = engine(603_129);
    // Cast it so its static ability is registered as it enters; nothing to sacrifice.
    let killmonger = cast_killmonger_to_its_choice(&mut e);
    if e.state.pending_resolution.is_some() {
        e.apply_scenario_command(0, &decline())
            .expect("decline the sacrifice");
    }
    inject_graveyard_card(&mut e, 0, "grizzly_bears");
    inject_graveyard_card(&mut e, 0, "lightning_bolt");
    assert_eq!(
        (
            e.effective_power(killmonger),
            e.effective_toughness(killmonger)
        ),
        (Some(3), Some(3)),
        "one creature card is not enough"
    );
    inject_graveyard_card(&mut e, 1, "grizzly_bears");
    assert_eq!(
        (
            e.effective_power(killmonger),
            e.effective_toughness(killmonger)
        ),
        (Some(3), Some(3)),
        "only your graveyard counts"
    );
    inject_graveyard_card(&mut e, 0, "colossal_dreadmaw");
    assert_eq!(
        (
            e.effective_power(killmonger),
            e.effective_toughness(killmonger)
        ),
        (Some(5), Some(4))
    );
}

/// Activate The Ancient One and discard `card`, stopping once the discard is chosen.
fn ancient_one_discards(e: &mut GameEngine, card: &str) -> u32 {
    let source = inject_permanent_on_battlefield(e, 0, "the_ancient_one");
    let discarded = inject_card_into_hand(e, 0, card);
    grant_pool(e, 0);
    e.apply_scenario_command(0, &activate_ability(source, 0, Vec::new()))
        .expect("activate The Ancient One");
    pass_both_players(e);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![discarded]))
        .expect("discard");
    discarded
}

/// CR 701.9c: a card discarded to a hidden zone has no known mana value, but it was discarded, so
/// the reflexive ability still triggers and mills nothing.
#[test]
fn the_ancient_one_mills_nothing_for_a_card_discarded_to_the_library() {
    for (destination, milled) in [(1, 0), (0, 4)] {
        let mut e = engine(392_001);
        inject_permanent_on_battlefield(&mut e, 0, "library_of_leng");
        let giant = ancient_one_discards(&mut e, "hill_giant");
        assert!(
            e.state.pending_triggers.is_empty() && e.state.stack.is_empty(),
            "the discard is unfinished until its destination is chosen"
        );
        e.apply_scenario_command(0, &submit_resolution_choice(vec![destination]))
            .expect("choose where the discarded card goes");
        let zone = [Zone::Graveyard, Zone::Library][destination as usize];
        assert_eq!(e.state.objects[&giant].zone, zone);
        let library = e.state.players[1].library.len();
        choose_reflexive_targets(&mut e, target_player(1));
        pass_both_players(&mut e);
        assert!(e.state.stack.is_empty());
        assert_eq!(library - e.state.players[1].library.len(), milled);
    }
}

#[test]
fn the_ancient_one_mills_only_what_a_short_library_has() {
    let mut e = engine(392_002);
    ancient_one_discards(&mut e, "hill_giant");
    let removed: Vec<u32> = e.state.players[1].library.drain(2..).collect();
    for card in removed {
        e.state.objects.remove(&card);
    }
    choose_reflexive_targets(&mut e, target_player(1));
    pass_both_players(&mut e);
    assert!(e.state.players[1].library.is_empty());
    assert_eq!(e.state.players[1].graveyard.len(), 2);
    assert!(!e.state.players[1].has_lost, "milling isn't drawing");
}

/// CR 608.2h: the reflexive ability reads the sacrificed creature as it last existed on the
/// battlefield, as Tip the Scales does.
#[test]
fn a_reflexive_ability_reads_the_toughness_of_the_creature_its_action_sacrificed() {
    let fixture = r#"(
        id: "scales_fixture", name: "Scales Fixture", face_id: "scales_fixture",
        mana_cost: "{0}", types: ["Creature", "Wall"], power: 2, toughness: 5,
        activated_abilities: [(
            ability_id: "activated_01", presentation: Fallback, costs: [Mana("{0}")], effect: [],
            program: Some((body: (steps: [
                (id: "sacrifice", bind: ["sacrificed"], kind: Perform(Sacrifice(subject: Source))),
                (id: "when_you_do", input: Some("sacrificed"), kind: Perform(CreateReflexiveTrigger(
                    when: Some(Performed),
                    ability: (
                        ability_id: "reflexive_01", presentation: Fallback,
                        effect: [GainLife(amount: Count(CardResultCharacteristicSum(
                            filter: (source: PerformedAction, action: Sacrifice, players: Controller),
                            characteristic: Toughness,
                        )))],
                    ),
                ))),
            ]))),
        )],
    )"#;
    let registry = Box::leak(Box::new(
        tricerules_card_model::CardRegistry::from_chunks_and_tokens(
            &[
                fixture,
                include_str!("../../../tricerules-cards/data/island.ron"),
            ],
            &[],
        )
        .expect("the fixture registry validates"),
    ));
    let decks = Some(vec![vec!["island".into(); 30]; 2]);
    let mut e = GameEngine::new(registry, 392_003, &[0, 1], 20, decks, true).expect("engine");
    advance_to_main1_from_game_start(&mut e);
    let wall = inject_permanent_on_battlefield(&mut e, 0, "scales_fixture");
    e.apply_scenario_command(0, &activate_ability(wall, 0, Vec::new()))
        .expect("activate");
    pass_both_players(&mut e);
    assert_eq!(e.state.objects[&wall].zone, Zone::Graveyard);
    assert!(reflexive_on_stack(&e));
    pass_both_players(&mut e);
    assert_eq!(e.state.players[0].life, 25);
}
