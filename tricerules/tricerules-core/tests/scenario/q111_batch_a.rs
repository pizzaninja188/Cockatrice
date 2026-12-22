//! Actual-card scenarios for the queue-v111 keyword-rider cohorts.
//!
//! Family 01 "lifelink riders": Baleful Ammit, Beloved Princess, Rhox Faithmender.
//! Family 02 "deathtouch riders": Moopsy, Toxic Scorpion, Venomous Hierophant.
//! Family 03 "reach riders": Gloomwidow, Haradrim Spearmaster, Silicate Surveyor.
//!
//! Every expected count, cost, body and keyword below is a printed Oracle value or a Comprehensive
//! Rules citation, never a value read back from the engine definition it is checking. Two assertions
//! are rule-derived rather than printed: the engine's own published block-restriction label, and the
//! cleanup-instance arithmetic for a permission that lasts through the recipient's next turn.
//!
//! CR 702.15a-b: damage dealt by a source with lifelink causes that source's controller to gain that
//! much life. CR 702.2a-f: deathtouch. CR 702.17a-c: reach; a creature with flying can be blocked
//! by flying and/or reach. CR 603.6a: an enters-the-battlefield trigger; CR 506.1/603.2b: a
//! beginning-of-combat trigger. CR 509.1b: a declared
//! blocker must satisfy the attacker's restrictions reading current power. CR 611.2a/514.2: an
//! until-end-of-turn effect expires at cleanup. CR 701.17a-b: mill as many as possible.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::state::ExilePlayPermissionScope;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, BlockPair, ChooseTriggerTarget, RuledCommand, TargetRef,
};

fn choose_trigger_targets(ids: &[u32], decline: bool) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline,
            selected_modes: Vec::new(),
            targets: ids
                .iter()
                .map(|id| TargetRef {
                    object_id: *id,
                    ..Default::default()
                })
                .collect(),
        })),
    }
}

fn main1_engine(seed: u64, own: &[&str], opposing: &[&str]) -> GameEngine {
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

fn advance_main1_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn advance_main1_to_declare_blockers(e: &mut GameEngine) {
    advance_main1_to_declare_attackers(e);
}

fn attack_unblocked(e: &mut GameEngine, attacker: u32) {
    advance_main1_to_declare_attackers(e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    // No eligible blocker, so the engine auto-advances past blockers; pass both players through
    // the combat damage step.
    e.apply_scenario_command(0, &pass())
        .expect("active player passes in blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes in blockers");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes in combat damage");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes in combat damage");
}

// ============================================================================
// Family 01: lifelink riders
// ============================================================================

struct LifelinkCase {
    id: &'static str,
    power: u32,
    toughness: u32,
}

fn lifelink_cases() -> [LifelinkCase; 3] {
    [
        LifelinkCase {
            id: "baleful_ammit",
            power: 4,
            toughness: 3,
        },
        LifelinkCase {
            id: "beloved_princess",
            power: 1,
            toughness: 1,
        },
        LifelinkCase {
            id: "rhox_faithmender",
            power: 1,
            toughness: 5,
        },
    ]
}

#[test]
fn q111_lifelink_riders_print_lifelink_and_their_bodies() {
    for case in lifelink_cases() {
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("{}: registered", case.id));
        let face = definition.primary_face();
        assert_eq!(
            face.keywords,
            [Keyword::Lifelink],
            "{}: the printed Lifelink keyword, exactly",
            case.id
        );
        assert_eq!(
            (face.power, face.toughness),
            (Some(case.power as i32), Some(case.toughness as i32)),
            "{}: printed body",
            case.id
        );
    }
}

#[test]
fn q111_lifelink_baleful_ammit_places_its_printed_counter_on_a_creature_you_control() {
    // Simplest canary for family 01: the printed entry trigger plus the Lifelink keyword.
    let mut e = main1_engine(111_010_000, &["baleful_ammit"], &[]);
    let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let ammit = move_ready_to_battlefield(&mut e, 0, "baleful_ammit");
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the entry trigger needs its one target"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(&[target], false))
        .expect("choose a creature you control");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&target].counter_count(tricerules_cards::CounterKind::MinusOneMinusOne),
        1,
        "one printed -1/-1 counter"
    );
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(1), Some(1)),
        "the counter shrinks the 2/2"
    );
    assert!(
        e.effective_has_keyword(ammit, Keyword::Lifelink),
        "the printed Lifelink is active"
    );
    assert_eq!(
        e.state.objects[&ammit].counter_count(tricerules_cards::CounterKind::MinusOneMinusOne),
        0,
        "the source is not a target of its own trigger"
    );
}

#[test]
fn q111_lifelink_baleful_ammit_rejects_a_creature_you_do_not_control() {
    let mut e = main1_engine(111_011_000, &["baleful_ammit"], &[]);
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _ammit = move_ready_to_battlefield(&mut e, 0, "baleful_ammit");
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(&[opponent], false))
            .is_err(),
        "the trigger prints 'target creature you control'"
    );
    assert_eq!(
        e.state.objects[&opponent].counter_count(tricerules_cards::CounterKind::MinusOneMinusOne),
        0,
        "the rejected target gets no counter"
    );
}

#[test]
fn q111_lifelink_baleful_ammit_lifelink_gains_its_printed_damage() {
    // CR 702.15b: damage dealt by this source causes its controller to gain that much life.
    let mut e = main1_engine(111_012_000, &["baleful_ammit"], &[]);
    let ammit = move_ready_to_battlefield(&mut e, 0, "baleful_ammit");
    let ally = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    e.apply_scenario_command(0, &choose_trigger_targets(&[ally], false))
        .expect("resolve the entry trigger");
    resolve_entire_stack_two_player(&mut e);
    attack_unblocked(&mut e, ammit);
    assert_eq!(
        e.state.players[1].life, 16,
        "the 4-power lifelink attacker deals its printed 4"
    );
    assert_eq!(
        e.state.players[0].life, 24,
        "CR 702.15b: its controller gains the same 4"
    );
}

#[test]
fn q111_lifelink_beloved_princess_blocks_only_below_the_printed_threshold() {
    let mut e = main1_engine(111_013_000, &["beloved_princess"], &[]);
    let princess = move_ready_to_battlefield(&mut e, 0, "beloved_princess");
    let small = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 4);
    let large = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 4);
    advance_main1_to_declare_blockers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![princess]))
        .expect("attack with the princess");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == princess && pair.blocker_id == small),
        "a 2-power creature may block"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .all(|pair| pair.attacker_id != princess || pair.blocker_id != large),
        "a 3-power creature may not block"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: princess,
                blocker_id: large,
            }]),
        )
        .is_err(),
        "the engine rejects the 3-power block"
    );
}

#[test]
fn q111_lifelink_beloved_princess_a_legal_block_survives_a_later_power_change() {
    // Pinned 2019-10-04: "Once a creature with power 2 or less has blocked this creature, changing
    // the power of the blocking creature won't cause this creature to become unblocked."
    let mut e = main1_engine(111_014_000, &["beloved_princess", "giant_growth"], &[]);
    let princess = move_ready_to_battlefield(&mut e, 0, "beloved_princess");
    let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 4);
    advance_main1_to_declare_blockers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![princess]))
        .expect("attack with the princess");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: princess,
            blocker_id: blocker,
        }]),
    )
    .expect("the 2-power creature legally blocks");
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&princess],
        [blocker],
        "the block is recorded"
    );
    // The active player holds priority again after a legal block, so grow the blocker.
    ensure_in_hand(&mut e, 0, "giant_growth");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let growth = hand_index_for_card(&e, 0, "giant_growth");
    e.apply_scenario_command(0, &cast_spell(growth, target_object(blocker)))
        .expect("pump the blocker above the threshold");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.effective_power(blocker), Some(5), "the blocker grew");
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&princess],
        [blocker],
        "the pinned ruling: a power change after the block does not undo it"
    );
}

#[test]
fn q111_lifelink_rhox_faithmender_doubles_its_lifelink_gain() {
    // Hardest canary for family 01: the printed keyword and the replacement interact.
    let mut e = main1_engine(111_015_000, &["rhox_faithmender"], &[]);
    let rhox = move_ready_to_battlefield(&mut e, 0, "rhox_faithmender");
    attack_unblocked(&mut e, rhox);
    assert_eq!(
        e.state.players[1].life, 19,
        "the 1-power lifelink attacker deals its printed 1"
    );
    assert_eq!(
        e.state.players[0].life, 22,
        "the printed 1 life gain is doubled to 2"
    );
    assert_eq!(
        e.state.turn_history.current.player(0).life_gained,
        2,
        "the doubled amount is the committed life-gain event"
    );
}

#[test]
fn q111_lifelink_rhox_faithmender_two_copies_multiply_gain_by_four() {
    // Pinned 2012-07-01: "If you control two Rhox Faithmenders, life you gain will be multiplied by
    // four." CR 614.5: each active replacement applies once.
    let mut e = main1_engine(111_016_000, &["rhox_faithmender", "rhox_faithmender"], &[]);
    let first = move_ready_to_battlefield(&mut e, 0, "rhox_faithmender");
    let second = move_ready_to_battlefield(&mut e, 0, "rhox_faithmender");
    assert_ne!(first, second, "two distinct permanents");
    // Only one may attack without a second attacker declaration; declare both.
    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![first, second]))
        .expect("attack with both copies");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes in blockers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes in blockers");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes in combat damage");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes in combat damage");
    assert_eq!(
        e.state.players[1].life, 18,
        "two 1-power lifelink attackers deal 2"
    );
    assert_eq!(
        e.state.players[0].life, 28,
        "each active replacement doubles once: 2 x 2 x 2 = 8"
    );
}

// ============================================================================
// Family 02: deathtouch riders
// ============================================================================

struct DeathtouchCase {
    id: &'static str,
    power: u32,
    toughness: u32,
}

fn deathtouch_cases() -> [DeathtouchCase; 3] {
    [
        DeathtouchCase {
            id: "moopsy",
            power: 1,
            toughness: 1,
        },
        DeathtouchCase {
            id: "toxic_scorpion",
            power: 1,
            toughness: 1,
        },
        DeathtouchCase {
            id: "venomous_hierophant",
            power: 3,
            toughness: 3,
        },
    ]
}

#[test]
fn q111_deathtouch_riders_print_deathtouch_and_their_bodies() {
    for case in deathtouch_cases() {
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("{}: registered", case.id));
        let face = definition.primary_face();
        assert_eq!(
            face.keywords,
            [Keyword::Deathtouch],
            "{}: the printed Deathtouch keyword, exactly",
            case.id
        );
        assert_eq!(
            (face.power, face.toughness),
            (Some(case.power as i32), Some(case.toughness as i32)),
            "{}: printed body",
            case.id
        );
    }
}

#[test]
fn q111_deathtouch_moopsy_activation_grants_reach_until_cleanup() {
    // Simplest canary for family 02: the printed keyword plus the {2} self grant.
    let mut e = main1_engine(111_020_000, &["moopsy"], &[]);
    let moopsy = inject_creature_on_battlefield(&mut e, 0, "moopsy");
    assert!(
        !e.effective_has_keyword(moopsy, Keyword::Reach),
        "Moopsy prints no reach"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, moopsy, 0, vec![]).expect("activate the printed {2} grant");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().colorless,
        0,
        "exactly the printed {{2}} was debited"
    );
    assert!(
        e.effective_has_keyword(moopsy, Keyword::Reach),
        "the grant applies on resolution"
    );
    assert!(
        e.effective_has_keyword(moopsy, Keyword::Deathtouch),
        "the printed deathtouch survives the grant"
    );
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(moopsy, Keyword::Reach),
        "CR 514.2: the grant expires at cleanup"
    );
}

#[test]
fn q111_deathtouch_moopsy_rejects_the_activation_without_mana() {
    let mut e = main1_engine(111_021_000, &["moopsy"], &[]);
    let moopsy = inject_creature_on_battlefield(&mut e, 0, "moopsy");
    assert!(
        apply_ability(&mut e, 0, moopsy, 0, vec![]).is_err(),
        "CR 118.3: the printed {{2}} cannot be paid from an empty pool"
    );
    assert!(
        !e.effective_has_keyword(moopsy, Keyword::Reach),
        "the rejected activation grants nothing"
    );
}

#[test]
fn q111_deathtouch_toxic_scorpion_grants_deathtouch_to_another_creature_until_cleanup() {
    let mut e = main1_engine(111_022_000, &["toxic_scorpion"], &[]);
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let scorpion = move_ready_to_battlefield(&mut e, 0, "toxic_scorpion");
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "the entry trigger needs its one target"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(&[scorpion], false))
            .is_err(),
        "the trigger prints 'another target creature you control'"
    );
    assert!(
        e.apply_scenario_command(0, &choose_trigger_targets(&[opponent], false))
            .is_err(),
        "an opponent's creature is not a legal target"
    );
    e.apply_scenario_command(0, &choose_trigger_targets(&[other], false))
        .expect("choose another creature you control");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.effective_has_keyword(other, Keyword::Deathtouch),
        "the grant applies on resolution"
    );
    assert!(
        !e.effective_has_keyword(opponent, Keyword::Deathtouch),
        "the opponent's creature is untouched"
    );
    end_active_turn(&mut e, 0);
    assert!(
        !e.effective_has_keyword(other, Keyword::Deathtouch),
        "CR 514.2: the grant expires at cleanup"
    );
}

#[test]
fn q111_deathtouch_venomous_hierophant_mills_the_printed_three() {
    // Hardest canary for family 02: the printed keyword plus the entry mill.
    let mut e = main1_engine(111_023_000, &["venomous_hierophant"], &[]);
    let top: Vec<u32> = ["storm_crow", "hill_giant", "forest", "island"]
        .iter()
        .map(|card| inject_library_card(&mut e, 0, card))
        .collect();
    e.state.players[0]
        .library
        .retain(|object_id| !top.contains(object_id));
    for object_id in top.iter().rev() {
        e.state.players[0].library.push_front(*object_id);
    }
    let hierophant = move_ready_to_battlefield(&mut e, 0, "venomous_hierophant");
    let library_before = e.state.players[0].library.len();
    assert_eq!(
        e.state.stack.len(),
        1,
        "the entry trigger goes on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    for object in &top[..3] {
        assert_eq!(
            e.state.objects[object].zone,
            Zone::Graveyard,
            "CR 701.17a: the top three cards are milled"
        );
    }
    assert_eq!(
        e.state.objects[&top[3]].zone,
        Zone::Library,
        "the fourth card stays in the library"
    );
    assert_eq!(
        e.state.players[0].library.len(),
        library_before - 3,
        "exactly three cards left the library"
    );
    assert!(
        e.effective_has_keyword(hierophant, Keyword::Deathtouch),
        "the printed deathtouch is active"
    );
}

// ============================================================================
// Family 03: reach riders
// ============================================================================

struct ReachCase {
    id: &'static str,
    power: u32,
    toughness: u32,
}

fn reach_cases() -> [ReachCase; 3] {
    [
        ReachCase {
            id: "gloomwidow",
            power: 3,
            toughness: 3,
        },
        ReachCase {
            id: "haradrim_spearmaster",
            power: 2,
            toughness: 3,
        },
        ReachCase {
            id: "silicate_surveyor",
            power: 4,
            toughness: 4,
        },
    ]
}

#[test]
fn q111_reach_riders_print_reach_and_their_bodies() {
    for case in reach_cases() {
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("{}: registered", case.id));
        let face = definition.primary_face();
        assert_eq!(
            face.keywords,
            [Keyword::Reach],
            "{}: the printed Reach keyword, exactly",
            case.id
        );
        assert_eq!(
            (face.power, face.toughness),
            (Some(case.power as i32), Some(case.toughness as i32)),
            "{}: printed body",
            case.id
        );
    }
}

#[test]
fn q111_reach_gloomwidow_blocks_only_flying_attackers() {
    // Simplest canary for family 03: the printed keyword and the restriction read together.
    let mut e = main1_engine(111_030_000, &[], &["gloomwidow"]);
    let gloomwidow = move_ready_to_battlefield(&mut e, 1, "gloomwidow");
    assert!(
        e.effective_has_keyword(gloomwidow, Keyword::Reach),
        "the printed reach is active"
    );
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 1, gloomwidow),
        vec!["Can't block creatures without flying"],
        "the block restriction is published to its controller"
    );
    // The ground and reach legs are the reason this restriction is not "reach can block everything":
    // CR 702.17b gives reach the ability to block a flier, and the printed restriction then narrows
    // it back to fliers only. Gloomwidow itself has reach, so a definition that mistook "can block
    // creatures with flying" for "is a creature with reach" would pass a naive test.
    for (index, (attacker_id, blockable)) in [
        ("storm_crow", true),
        ("grizzly_bears", false),
        ("giant_spider", false),
    ]
    .into_iter()
    .enumerate()
    {
        // The gloomwidow belongs to the defending player so `move_ready_to_battlefield` can take
        // it from that deck; the attacker is injected directly.
        let mut e = main1_engine(111_031_000 + index as u64, &[], &["gloomwidow"]);
        let attacker = inject_creature_on_battlefield(&mut e, 0, attacker_id);
        let blocker = move_ready_to_battlefield(&mut e, 1, "gloomwidow");
        advance_main1_to_declare_blockers(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare the attacker");
        e.apply_scenario_command(0, &pass())
            .expect("active player passes");
        e.apply_scenario_command(1, &pass())
            .expect("defending player passes to declare blockers");
        let legal = &e.initial_response_batch().legal_by_player[&1];
        let offered = legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker);
        if blockable {
            assert!(
                offered,
                "CR 702.17b: {attacker_id} is a flier and the printed restriction allows it"
            );
            e.apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: blocker,
                }]),
            )
            .expect("the flier block is legal, not merely offered");
            assert_eq!(
                e.state.combat.as_ref().expect("combat").blockers[&attacker],
                [blocker],
                "the flier block is recorded"
            );
        } else {
            assert!(
                !offered,
                "{attacker_id} is not a flier, so the printed restriction rejects it"
            );
            assert!(
                e.apply_scenario_command(
                    1,
                    &declare_blockers(vec![BlockPair {
                        attacker_id: attacker,
                        blocker_id: blocker,
                    }]),
                )
                .is_err(),
                "the engine rejects blocking {attacker_id}"
            );
        }
    }
}

#[test]
fn q111_reach_haradrim_spearmaster_pumps_another_creature_at_the_beginning_of_combat() {
    let mut e = main1_engine(111_032_000, &["haradrim_spearmaster"], &[]);
    let spearmaster = move_ready_to_battlefield(&mut e, 0, "haradrim_spearmaster");
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let batch = e
        .apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    assert_eq!(e.state.turn_step, TurnStep::BeginCombat);
    let prompt = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(tricerules_proto::ruled::v1::ruled_event::Ev::TriggerNeedsTarget(prompt)) => {
                Some(prompt)
            }
            _ => None,
        })
        .expect("the beginning-of-combat target prompt");
    assert_eq!(
        prompt.targets.as_ref().expect("target schema").groups[0].valid_permanent_ids,
        [other],
        "only another creature controlled by the ability controller is legal"
    );
    for illegal in [spearmaster, opponent] {
        assert!(
            e.apply_scenario_command(0, &choose_trigger_targets(&[illegal], false))
                .is_err(),
            "the printed 'another' and controller restriction reject this target"
        );
    }
    e.apply_scenario_command(0, &choose_trigger_targets(&[other], false))
        .expect("choose another creature you control");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(other),
        Some(3),
        "the printed +1/+0 applies on resolution"
    );
    assert_eq!(
        e.effective_toughness(other),
        Some(2),
        "the printed pump leaves toughness alone"
    );
    assert_eq!(
        e.effective_power(spearmaster),
        Some(2),
        "the source is not pumped"
    );
    end_active_turn(&mut e, 0);
    assert_eq!(
        e.effective_power(other),
        Some(2),
        "CR 514.2: the pump expires at cleanup"
    );
}

#[test]
fn q111_reach_silicate_surveyor_exiles_the_top_card_with_a_play_permission() {
    // Hardest canary for family 03, and the family's only pinned ruling: "You pay all costs and
    // follow all timing rules for cards played this way. For example, if the exiled card is a land
    // card, you may play it only during your main phase while the stack is empty and only if you
    // have an available land play remaining." Each leg below is one clause of that ruling, and the
    // instant leg is the control that distinguishes per-card timing from a blanket main-phase sink.
    let mut e = main1_engine(111_033_000, &["silicate_surveyor"], &[]);
    let top = inject_library_card(&mut e, 0, "forest");
    e.state.players[0]
        .library
        .retain(|candidate| *candidate != top);
    e.state.players[0].library.push_front(top);
    let surveyor = move_ready_to_battlefield(&mut e, 0, "silicate_surveyor");
    assert_eq!(
        e.state.stack.len(),
        1,
        "the entry trigger goes on the stack"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&top].zone,
        Zone::Exile,
        "the trigger exiles the top card"
    );
    let permission = e
        .state
        .active_exile_play_permissions
        .iter()
        .find(|permission| permission.object_id == top)
        .expect("the play permission is published")
        .clone();
    assert_eq!(permission.player_id, 0, "only the controller may play it");
    assert_eq!(
        permission.scope,
        ExilePlayPermissionScope::PlayCard,
        "the permission plays the card"
    );
    assert_eq!(
        permission.zone_change_generation, e.state.zone_change_generation[&top],
        "the permission names the exact incarnation"
    );
    assert_eq!(
        permission.expires_at_cleanup_turn_instance,
        Some(e.state.turn_instance + 2),
        "the permission lasts until the end of the controller's next turn"
    );
    assert!(
        e.effective_has_keyword(surveyor, Keyword::Reach),
        "the printed reach is active"
    );

    // The offer names the exact exiled object in the exile zone, and only that seat sees it.
    let legal = e.initial_response_batch().legal_by_player[&0].clone();
    assert_eq!(
        legal.exile_play_permission_groups[0].object_ids,
        [top],
        "the exiled card is offered"
    );
    let [land_action] = legal.zone_land_actions.as_slice() else {
        panic!(
            "exactly one offered land play, got {:?}",
            legal.zone_land_actions
        );
    };
    assert_eq!(land_action.object_id, top, "the offer is the exiled card");
    assert_eq!(
        land_action.source_zone,
        tricerules_proto::ruled::v1::CastSourceZone::Exile as i32,
        "the offer plays it from exile"
    );
    assert_eq!(
        land_action.zone_change_generation, permission.zone_change_generation,
        "the offer names the same incarnation the permission does (CR 400.7)"
    );
    assert!(
        e.initial_response_batch().legal_by_player[&1]
            .exile_play_permission_groups
            .is_empty(),
        "the opponent is not granted the permission"
    );

    // Leg 1 (positive): in the controller's main phase with an available land play, the play is
    // legal and the card really enters the battlefield.
    assert_eq!(
        e.state.lands_played_this_turn, 0,
        "the fixture has not played a land"
    );
    e.apply_scenario_command(
        0,
        &play_land_from_exile(top, permission.zone_change_generation),
    )
    .expect("play the exiled land in a main phase");
    assert_eq!(
        e.state.objects[&top].zone,
        Zone::Battlefield,
        "the played card entered the battlefield"
    );
    assert!(
        e.state.active_exile_play_permissions.is_empty(),
        "using the permission consumes it"
    );
    assert_eq!(
        e.state.lands_played_this_turn, 1,
        "the play consumed the land drop"
    );

    // Leg 2 (negative): the same offer is not published outside a main phase.
    let (top, generation, mut e) = surveyor_engine_with_exiled(111_034_000, "forest");
    e.state.turn_step = TurnStep::Upkeep;
    assert!(
        e.initial_response_batch().legal_by_player[&0]
            .zone_land_actions
            .is_empty(),
        "CR 701.18a: outside a main phase the land is not offered"
    );
    assert!(
        e.apply_scenario_command(0, &play_land_from_exile(top, generation))
            .is_err(),
        "and the play is rejected, not merely unoffered"
    );
    assert_eq!(
        e.state.objects[&top].zone,
        Zone::Exile,
        "the rejected play left the card in exile"
    );

    // Leg 3 (negative): with the land drop already used, the play is illegal.
    let (top, generation, mut e) = surveyor_engine_with_exiled(111_035_000, "forest");
    e.state.lands_played_this_turn = 1;
    assert!(
        e.initial_response_batch().legal_by_player[&0]
            .zone_land_actions
            .is_empty(),
        "an exhausted land drop suppresses the offer"
    );
    assert!(
        e.apply_scenario_command(0, &play_land_from_exile(top, generation))
            .is_err(),
        "and rejects the play"
    );

    // Leg 4 (the distinguishing control): the ruling restricts *land* plays by their own timing
    // rules. A nonland exiled by the same trigger keeps normal instant timing, so the permission is
    // not a blanket main-phase-only sink. Without this leg the land assertions above would also
    // pass for a permission with no timing model at all.
    let (instant, generation, mut e) = surveyor_engine_with_exiled(111_036_000, "shock");
    e.state.turn_step = TurnStep::Upkeep;
    let legal = e.initial_response_batch().legal_by_player[&0].clone();
    let offered = legal
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == instant)
        .unwrap_or_else(|| {
            panic!(
                "an exiled instant is offered at upkeep, so the permission honours per-card timing"
            )
        });
    assert_eq!(
        offered.source_zone,
        tricerules_proto::ruled::v1::CastSourceZone::Exile as i32,
        "the offer casts it from exile"
    );
    let permission_id = offered.casting_permission_id;
    // And the offer is real: cast it and let it resolve. Without this the leg would only prove that
    // the offer list and the command validator agree, not that the permission enables the cast.
    assert_eq!(
        e.state.players[1].life, 20,
        "the Shock has not resolved yet"
    );
    give_mana(
        &mut e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let cast = tricerules_proto::ruled::v1::RuledCommand {
        cmd: Some(Cmd::CastSpell(tricerules_proto::ruled::v1::CastSpell {
            cast_method: tricerules_proto::ruled::v1::CastMethod::Normal as i32,
            source: Some(exile_cast_source(instant, generation)),
            casting_permission_id: permission_id,
            targets: target_player(1),
            ..Default::default()
        })),
    };
    e.apply_scenario_command(0, &cast)
        .expect("cast the exiled instant at upkeep");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[1].life, 18,
        "CR 120.3: the exiled Shock resolved for its printed 2 at upkeep"
    );

    // Leg 5: the opponent may not play a land granted to the controller. Use a land, not the
    // instant, so the rejection is the missing permission rather than the card type or priority.
    let (land, land_generation, mut e) = surveyor_engine_with_exiled(111_037_000, "forest");
    let permission_expiry = e
        .state
        .active_exile_play_permissions
        .iter()
        .find(|permission| permission.object_id == land)
        .and_then(|permission| permission.expires_at_cleanup_turn_instance)
        .expect("the land permission has an expiry");
    assert!(
        e.apply_scenario_command(1, &play_land_from_exile(land, land_generation))
            .is_err(),
        "a seat without the permission cannot play the land"
    );
    assert_eq!(
        e.state.objects[&land].zone,
        Zone::Exile,
        "the rejected opponent play left the card in exile"
    );

    // Leg 6: the permission survives to its last turn and is gone after it.
    advance_past_turn_instance(&mut e, permission_expiry);
    assert!(
        e.state
            .active_exile_play_permissions
            .iter()
            .any(|permission| permission.object_id == land),
        "the permission is still live on its last turn ({permission_expiry})"
    );
    advance_past_turn_instance(&mut e, permission_expiry + 1);
    assert!(
        e.state.active_exile_play_permissions.is_empty(),
        "the permission is removed after its last turn"
    );
    assert_eq!(
        e.state.objects[&land].zone,
        Zone::Exile,
        "expiry does not move the card"
    );
}

/// Build an engine whose Silicate Surveyor entry has exiled `card_id`, returning the exiled object,
/// its generation, and the engine.
fn surveyor_engine_with_exiled(seed: u64, card_id: &str) -> (u32, u64, GameEngine) {
    let mut e = main1_engine(seed, &["silicate_surveyor"], &[]);
    let top = inject_library_card(&mut e, 0, card_id);
    e.state.players[0]
        .library
        .retain(|candidate| *candidate != top);
    e.state.players[0].library.push_front(top);
    move_ready_to_battlefield(&mut e, 0, "silicate_surveyor");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&top].zone, Zone::Exile, "{card_id}: exiled");
    let generation = e.state.zone_change_generation[&top];
    (top, generation, e)
}

/// CR 514.2 / 514.3a: advance whole turn instances so a cleanup-scoped permission can expire.
fn advance_past_turn_instance(e: &mut GameEngine, target: u64) {
    let mut commands = 0;
    while e.state.turn_instance < target {
        resolve_cleanup_discards_if_any(e);
        let priority = e.state.priority_player_id();
        e.apply_scenario_command(priority, &pass())
            .expect("advance the turn");
        commands += 1;
        assert!(commands < 200, "turn advancement stalled");
    }
}

/// CR 701.18a: a land is played from the zone it is in. CR 400.7: a zone change makes a new
/// object, so the command names the exact incarnation it expects.
fn play_land_from_exile(object_id: u32, generation: u64) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::PlayLand(tricerules_proto::ruled::v1::PlayLand {
            resolution_prompt_id: 0,
            source: Some(tricerules_proto::ruled::v1::LandSource {
                location: Some(
                    tricerules_proto::ruled::v1::land_source::Location::ExileObjectId(object_id),
                ),
                expected_zone_change_generation: Some(generation),
            }),
            face_index: 0,
        })),
    }
}
