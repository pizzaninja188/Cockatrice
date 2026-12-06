//! Actual-card scenarios for the queue-v104 "ETB choose one" cohort: Tormentor Exarch, Defiant
//! Ogre and Hooded Assassin.
//!
//! Every expectation is a printed Oracle value or a Comprehensive Rules citation, never a value
//! read back from the engine.
//!
//! CR 603.3c and 700.2b: a triggered "choose one —" mode is chosen as the ability is put on the
//! stack, after the creature has entered, and cannot be changed afterwards. CR 603.3d: a mode that
//! requires a target cannot be chosen when no legal target exists. CR 608.2 resolves the
//! chosen mode in printed order. CR 122.1 is the printed +1/+1 counter, CR 701.8 is destroy, and
//! CR 611.2a/613.4c make the printed pumps last until end of turn.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChooseTriggerTarget, RuledCommand, SelectedSpellMode,
};

struct Case {
    id: &'static str,
    /// Printed mana cost as an exact pool gift.
    cost: ManaGift,
    /// Printed mana value.
    mana_value: u32,
    /// Printed body.
    power: u32,
    toughness: u32,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "tormentor_exarch",
            // {3}{R}
            cost: ManaGift {
                r: 1,
                c: 3,
                ..Default::default()
            },
            mana_value: 4,
            power: 2,
            toughness: 2,
        },
        Case {
            id: "defiant_ogre",
            // {5}{R}
            cost: ManaGift {
                r: 1,
                c: 5,
                ..Default::default()
            },
            mana_value: 6,
            power: 3,
            toughness: 5,
        },
        Case {
            id: "hooded_assassin",
            // {2}{B}
            cost: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            mana_value: 3,
            power: 1,
            toughness: 2,
        },
    ]
}

fn case(id: &str) -> Case {
    cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![
        deck_with("mountain", &["shock", "flame_slash"]),
        deck_with("forest", &[]),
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

fn gift(cost: &ManaGift) -> ManaGift {
    *cost
}

/// Record real damage-this-turn history through the engine's damage path (Shock for 2).
fn deal_damage(e: &mut GameEngine, target: u32) {
    ensure_in_hand(e, 0, "shock");
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "shock");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Shock at the damaged-this-turn target");
    resolve_entire_stack_two_player(e);
}

/// Deal exactly lethal damage to a 4/4 through the engine's damage path.
fn deal_lethal_damage(e: &mut GameEngine, target: u32) {
    ensure_in_hand(e, 0, "flame_slash");
    give_mana(
        e,
        0,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, "flame_slash");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .expect("cast Flame Slash at the 4/4");
    resolve_entire_stack_two_player(e);
}

fn choose_mode(
    mode_index: u32,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: vec![SelectedSpellMode {
                mode_index,
                targets,
            }],
            targets: vec![],
        })),
    }
}

/// Cast the creature, resolve the spell, and return the published entry-trigger prompt.
fn cast_and_wait(
    e: &mut GameEngine,
    case: &Case,
) -> (u32, tricerules_proto::ruled::v1::TriggerNeedsTarget) {
    give_mana(e, 0, gift(&case.cost));
    let slot = inject_card_into_hand(e, 0, case.id);
    let card_slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(card_slot, vec![]))
        .unwrap_or_else(|error| panic!("{}: cast: {error:?}", case.id));
    // Resolve the creature spell, then stop at the printed entry trigger's mode prompt.
    let mut batch = pass_both_players_with_batch(e);
    for _ in 0..4 {
        if e.state.objects[&slot].zone == Zone::Battlefield
            && batch
                .events
                .iter()
                .any(|event| matches!(&event.ev, Some(Ev::TriggerNeedsTarget(_))))
        {
            break;
        }
        if e.state.stack.is_empty() {
            break;
        }
        batch = pass_both_players_with_batch(e);
    }
    assert_eq!(
        e.state.objects[&slot].zone,
        Zone::Battlefield,
        "{}: the creature resolves onto the battlefield",
        case.id
    );
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{}: the printed entry trigger waits for its mode",
        case.id
    );
    let prompt = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::TriggerNeedsTarget(prompt)) => Some(prompt.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{}: the entry trigger publishes its mode offer", case.id));
    (slot, prompt)
}

#[test]
fn q104_etb_modal_canary_tormentor_exarch_pumps_a_creature_by_the_printed_amount() {
    // Simplest member: two target-only pump modes. The +2/+0 is visible on a 2/2 exactly, and the
    // un-targeted bystander keeps its body.
    let case = case("tormentor_exarch");
    let mut e = engine(104_030_001);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    let (exarch, _prompt) = cast_and_wait(&mut e, &case);
    semantic::accepted(&mut e, 0, &choose_mode(0, target_object(target)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(4), Some(2)),
        "the printed +2/+0 pump is exactly applied"
    );
    assert_eq!(
        (
            e.effective_power(bystander),
            e.effective_toughness(bystander)
        ),
        (Some(2), Some(2)),
        "the unchosen target is untouched"
    );
    assert_eq!(
        (e.effective_power(exarch), e.effective_toughness(exarch)),
        (Some(case.power), Some(case.toughness)),
        "the source keeps its printed body"
    );
}

#[test]
fn q104_etb_modal_canary_hooded_assassin_destroys_a_creature_damaged_this_turn() {
    // Hardest member: the second mode reads the turn-scoped damaged-this-turn history. The same
    // creature one point of damage away from the predicate is a legal target only after damage.
    let case = case("hooded_assassin");
    let mut e = engine(104_030_002);
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let bystander = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    // Deal real damage through the engine's damage path so the turn history records it, then let a
    // regeneration shield consume the lethal result: the shield clears every marked point, so the
    // target has zero live damage while the pinned 2014-11-24 ruling still makes it legal because
    // the history record survives. A filter that read the live tally instead would reject it.
    e.state
        .objects
        .get_mut(&victim)
        .expect("victim")
        .regeneration_shields = 1;
    deal_lethal_damage(&mut e, victim);
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Battlefield,
        "the shield replaces the lethal destruction"
    );
    assert_eq!(
        e.state.objects[&victim].damage, 0,
        "regeneration removed every marked point of damage"
    );
    assert_eq!(
        e.state.objects[&victim].regeneration_shields, 0,
        "the shield was spent"
    );
    // The engine's predicate source is the committed turn history, not the live tally: assert the
    // history record survives the regeneration that cleared the marked damage.
    assert!(
        e.state.turn_history.current.damaged_objects.contains(&(
            victim,
            *e.state.zone_change_generation.get(&victim).unwrap_or(&0)
        )),
        "the damage history record survives even though the marked damage was cleared"
    );
    let (_assassin, _prompt) = cast_and_wait(&mut e, &case);
    semantic::accepted(&mut e, 0, &choose_mode(1, target_object(victim)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Graveyard,
        "the zero-marked-damage creature is still a legal target and is destroyed (CR 701.8)"
    );
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "an undamaged creature is untouched"
    );
    assert_eq!(
        e.state.objects[&bystander].damage, 0,
        "the bystander is not damaged either"
    );
}

#[test]
fn q104_etb_modal_each_card_offers_exactly_its_two_printed_modes() {
    let registry = tricerules_cards::registry::global();
    for case in cases() {
        let face = registry
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id))
            .primary_face();
        assert_eq!(
            face.mana_cost.mana_value(),
            case.mana_value,
            "{}: printed mana value",
            case.id
        );
        assert_eq!(
            face.power,
            Some(case.power as i32),
            "{}: printed power",
            case.id
        );
        assert_eq!(
            face.toughness,
            Some(case.toughness as i32),
            "{}: printed toughness",
            case.id
        );
        assert_eq!(
            face.triggered_abilities.len(),
            1,
            "{}: one printed entry trigger",
            case.id
        );
        let trigger = &face.triggered_abilities[0];
        let modal = trigger.modal.as_ref().expect("{}: printed choose one");
        assert_eq!(
            (modal.min_modes, modal.max_modes),
            (1, 1),
            "{}: CR 700.2b choose exactly one mode",
            case.id
        );
        assert_eq!(
            modal.modes.len(),
            2,
            "{}: exactly two printed bullets",
            case.id
        );
        assert!(
            modal.modes.iter().all(|mode| mode.program.is_none()),
            "{}: each mode is a legacy single-effect body",
            case.id
        );
        assert!(
            modal.modes.iter().all(|mode| mode.effects.len() == 1),
            "{}: each mode prints exactly one effect",
            case.id
        );
    }
}

#[test]
fn q104_etb_modal_target_only_modes_are_not_selectable_without_a_legal_target() {
    // Pinned 2014-11-24 for both Defiant Ogre and Hooded Assassin: a mode that requires a target
    // cannot be chosen when no legal target exists, so the counter mode is the only legal mode.
    for (index, id) in ["defiant_ogre", "hooded_assassin"].into_iter().enumerate() {
        let case = case(id);
        let mut e = engine(104_031_000 + index as u64);
        let (_source, offer) = cast_and_wait(&mut e, &case);
        let selectable: Vec<(u32, bool)> = offer
            .modes
            .iter()
            .map(|mode| (mode.mode_index, mode.selectable))
            .collect();
        assert_eq!(
            selectable,
            vec![(0, true), (1, false)],
            "{id}: only the counter mode is legal with no battlefield legal target"
        );
        // Selecting the illegal target mode is rejected.
        assert!(
            e.apply_scenario_command(0, &choose_mode(1, vec![]))
                .is_err(),
            "{id}: the engine rejects the unselectable mode"
        );
        semantic::accepted(&mut e, 0, &choose_mode(0, vec![]));
        resolve_entire_stack_two_player(&mut e);
        let source = e.state.players[0]
            .battlefield
            .iter()
            .copied()
            .find(|oid| e.state.objects[oid].card_id == id)
            .expect("{id}: stays on the battlefield");
        assert_eq!(
            e.state.objects[&source].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
            1,
            "{id}: the printed counter mode resolves"
        );
    }
}

#[test]
fn q104_etb_modal_defiant_ogre_second_mode_is_legal_when_an_artifact_exists() {
    // The mirror of the previous test: with a legal target the second mode is selectable and is the
    // one that resolves. This proves the mode offer is live rather than always restricted.
    let mut e = engine(104_032_001);
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "short_sword");
    let ogre = case("defiant_ogre");
    let (_ogre, offer) = cast_and_wait(&mut e, &ogre);
    assert!(
        offer.modes.iter().all(|mode| mode.selectable),
        "with an artifact present both modes are legal"
    );
    semantic::accepted(&mut e, 0, &choose_mode(1, target_object(artifact)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Graveyard,
        "the printed artifact mode destroys the artifact"
    );
    let source = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == "defiant_ogre")
        .expect("the Ogre stays on the battlefield");
    assert_eq!(
        e.state.objects[&source].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
        0,
        "the unchosen counter mode does not resolve"
    );
}

#[test]
fn q104_etb_modal_hooded_assassin_rejects_an_undamaged_creature() {
    // CR 115.1 plus the printed predicate: the destroy mode targets only a creature that was dealt
    // damage this turn, so an undamaged creature is an illegal target even when the mode is legal
    // because some other creature is damaged.
    let case = case("hooded_assassin");
    let mut e = engine(104_033_001);
    let damaged = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let undamaged = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    deal_damage(&mut e, damaged);
    let (_assassin, _prompt) = cast_and_wait(&mut e, &case);
    assert!(
        e.apply_scenario_command(0, &choose_mode(1, target_object(undamaged)))
            .is_err(),
        "an undamaged creature is not a legal target"
    );
    semantic::accepted(&mut e, 0, &choose_mode(1, target_object(damaged)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&damaged].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&undamaged].zone,
        Zone::Battlefield,
        "the undamaged bystander survives"
    );
}

#[test]
fn q104_etb_modal_tormentor_exarch_shrink_mode_matches_the_printed_exchange() {
    // The second mode is `-0/-2`, not `-2/-2`: the toughness is the only changed characteristic.
    let case = case("tormentor_exarch");
    let mut e = engine(104_034_001);
    let target = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
    let (_exarch, _prompt) = cast_and_wait(&mut e, &case);
    semantic::accepted(&mut e, 0, &choose_mode(1, target_object(target)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(4), Some(2)),
        "the printed -0/-2 leaves power alone"
    );
}

#[test]
fn q104_etb_modal_the_mode_choice_is_fixed_once_the_trigger_is_on_the_stack() {
    // Pinned 2014-11-24: "You choose which mode you're using as you put the ability on the stack ...
    // Once you've chosen a mode, you can't change that mode." A second mode selection must fail and
    // the first choice must still resolve.
    let case = case("tormentor_exarch");
    let mut e = engine(104_035_001);
    let first = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let second = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let (_exarch, _prompt) = cast_and_wait(&mut e, &case);
    semantic::accepted(&mut e, 0, &choose_mode(0, target_object(first)));
    assert!(
        e.apply_scenario_command(0, &choose_mode(1, target_object(second)))
            .is_err(),
        "the chosen mode cannot be replaced"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(first),
        Some(4),
        "the first chosen mode still resolves"
    );
    assert_eq!(
        e.effective_toughness(second),
        Some(2),
        "the rejected second choice never applies"
    );
}

#[test]
fn q104_etb_modal_defiant_ogre_and_hooded_assassin_cannot_replace_their_mode() {
    // Pinned 2014-11-24 for both cards: "Once you've chosen a mode, you can't change that mode."
    // Choose each card's targetless counter mode first, then try to replace it with the other mode
    // and require the counter mode to still resolve.
    for (index, id) in ["defiant_ogre", "hooded_assassin"].into_iter().enumerate() {
        let case = case(id);
        let mut e = engine(104_037_000 + index as u64);
        // A legal target for the printed second mode exists, so the rejection cannot be blamed on
        // an empty target group.
        let legal_second_target = if id == "defiant_ogre" {
            inject_permanent_on_battlefield(&mut e, 1, "short_sword")
        } else {
            let damaged = inject_creature_with_stats(&mut e, 1, "hill_giant", 4, 4);
            deal_damage(&mut e, damaged);
            damaged
        };
        let (_source, offer) = cast_and_wait(&mut e, &case);
        assert!(
            offer.modes.iter().all(|mode| mode.selectable),
            "{id}: both modes are legal before the choice"
        );
        semantic::accepted(&mut e, 0, &choose_mode(0, vec![]));
        assert!(
            e.apply_scenario_command(0, &choose_mode(1, target_object(legal_second_target)))
                .is_err(),
            "{id}: the chosen mode cannot be replaced"
        );
        resolve_entire_stack_two_player(&mut e);
        let source = e.state.players[0]
            .battlefield
            .iter()
            .copied()
            .find(|oid| e.state.objects[oid].card_id == id)
            .unwrap_or_else(|| panic!("{id}: stays on the battlefield"));
        assert_eq!(
            e.state.objects[&source].counter_count(tricerules_cards::CounterKind::PlusOnePlusOne),
            1,
            "{id}: the first chosen counter mode still resolves"
        );
    }
}

#[test]
fn q104_etb_modal_each_card_pays_its_printed_mana_cost() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(104_036_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let (slot, _prompt) = cast_and_wait(&mut e, &case);
        let pool = &e.state.players[0].mana_pool.unrestricted();
        assert_eq!(
            (
                pool.white,
                pool.blue,
                pool.black,
                pool.red,
                pool.green,
                pool.colorless
            ),
            (0, 0, 0, 0, 0, 0),
            "{}: the printed mana cost is consumed",
            case.id
        );
        // Tormentor Exarch's first mode is a targeted pump; the other two first modes take no
        // target. Choose the first mode so the trigger resolves.
        let first_mode_targets = if case.id == "tormentor_exarch" {
            target_object(target)
        } else {
            vec![]
        };
        semantic::accepted(&mut e, 0, &choose_mode(0, first_mode_targets));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Battlefield,
            "{}: the creature resolves",
            case.id
        );
    }
}
