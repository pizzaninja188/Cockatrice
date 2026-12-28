//! Issue #394: "using mana produced by [this permanent]" and a permanent that becomes a copy of the
//! spell that triggered (The Myriad Pools). `card_rows/issue_394_everflowing_well.ron` has the front
//! face.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{CastMethod, ManaSpendSelection, UndoManaAbility};

const POOLS: &str = "the_everflowing_well_the_myriad_pools";

fn main_phase() -> GameEngine {
    engine_at_main1(394, Some([forest_only_deck(), forest_only_deck()]))
}

fn pools(e: &mut GameEngine, player: usize) -> u32 {
    let pools = inject_permanent_on_battlefield(e, player, POOLS);
    e.state.objects.get_mut(&pools).unwrap().face_up_index = 1;
    e.initial_response_batch();
    pools
}

/// Taps the Pools (slot 0 is kept for a basic land type's mana) and returns the pool group that holds its mana.
fn tap_pools(e: &mut GameEngine, pools: u32) -> u32 {
    let command = activate_ability_for(e, pools, 1, vec![]);
    e.apply_scenario_command(0, &command).unwrap();
    let made = *e.state.players[0]
        .mana_pool
        .restricted_contributions()
        .last()
        .expect("Pools mana has its own group");
    assert_eq!(made.amount.u, 1);
    made.restriction_group_id
}

/// Casts a card from hand, paying one blue from each of these groups and the rest from the pool.
fn cast_with(
    e: &mut GameEngine,
    card: &str,
    groups: &[u32],
    targets: Vec<TargetRef>,
    change: impl FnOnce(&mut CastSpell),
) -> u32 {
    let spell = inject_card_into_hand(e, 0, card);
    let mut command = cast_spell(hand_index_for_card(e, 0, card), targets);
    let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
        unreachable!()
    };
    cast.restricted_mana = groups
        .iter()
        .map(|group| ManaSpendSelection {
            restriction_group_id: *group,
            u: 1,
            ..Default::default()
        })
        .collect();
    change(cast);
    e.apply_scenario_command(0, &command)
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    spell
}

fn triggers(e: &GameEngine) -> usize {
    let on_stack = e.state.stack.iter().filter(|item| item.is_triggered);
    on_stack.count() + e.state.pending_triggers.len()
}

fn aim(e: &mut GameEngine, target: Option<u32>) {
    let targets = target.map(permanent_target).unwrap_or_default();
    e.apply_scenario_command(0, &choose_trigger_targets(targets))
        .unwrap();
}

fn size(e: &GameEngine, oid: u32) -> (Option<u32>, Option<u32>) {
    let shown = e.characteristics(oid).expect("on the battlefield");
    (shown.power, shown.toughness)
}

fn names(e: &GameEngine, oid: u32) -> Vec<String> {
    e.characteristics(oid).expect("on the battlefield").names
}

#[test]
fn pools_mana_makes_another_permanent_a_copy_of_the_spell_until_end_of_turn() {
    let mut e = main_phase();
    let source = pools(&mut e, 0);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let theirs = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let object = e.state.objects.get_mut(&bears).unwrap();
    object.set_counter(CounterKind::PlusOnePlusOne, 1);
    let group = tap_pools(&mut e, source);
    grant_pool(&mut e, 0);
    let visionary = cast_with(&mut e, "elvish_visionary", &[group], vec![], |_| {});
    // Neither the Pools itself nor an opponent's permanent can be the target.
    for illegal in [source, theirs] {
        reject_unchanged(
            &mut e,
            0,
            &choose_trigger_targets(permanent_target(illegal)),
        );
    }
    aim(&mut e, Some(bears));
    let hand = hand_size(&e, 0);
    resolve_top_stack(&mut e);
    assert_eq!(e.state.objects[&visionary].zone, Zone::Stack);
    assert_eq!(names(&e, bears), ["Elvish Visionary"]);
    assert_eq!(size(&e, bears), (Some(2), Some(2)), "the counter stays");
    assert_eq!(triggers(&e), 0, "it didn't enter, so it draws nothing");
    assert_eq!(hand_size(&e, 0), hand);
    resolve_top_stack(&mut e);
    assert_eq!(e.state.objects[&visionary].zone, Zone::Battlefield);
    resolve_top_stack(&mut e);
    advance_to_next_upkeep(&mut e);
    assert_eq!(names(&e, bears), ["Grizzly Bears"]);
    assert_eq!(size(&e, bears), (Some(3), Some(3)));
}

#[test]
fn only_a_permanent_spell_paid_with_that_pools_mana_triggers() {
    let mut e = main_phase();
    let source = pools(&mut e, 0);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let group = tap_pools(&mut e, source);
    // Other blue mana, while the Pools' own mana stays in its group.
    grant_pool(&mut e, 0);
    cast_with(&mut e, "hill_giant", &[], vec![], |_| {});
    assert_eq!(triggers(&e), 0);
    assert_eq!(
        e.state.players[0]
            .mana_pool
            .restricted_contributions()
            .len(),
        1
    );
    resolve_top_stack(&mut e);
    // An instant isn't a permanent spell.
    cast_with(&mut e, "giant_growth", &[], permanent_target(bears), |_| {});
    cast_with(&mut e, "opt", &[group], vec![], |_| {});
    assert_eq!(triggers(&e), 0);
}

/// A second permanent that is a copy of the Pools, "except it isn't legendary", tracks its own mana.
#[test]
fn each_pools_answers_for_its_own_mana() {
    let mut e = main_phase();
    let original = pools(&mut e, 0);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let ring = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let mut face = tricerules_cards::registry::global()
        .get(POOLS)
        .unwrap()
        .faces[1]
        .clone();
    face.supertypes.clear();
    e.state.objects.get_mut(&ring).unwrap().copiable_values =
        Some(tricerules_core::state::CopiableValues {
            source_card_id: POOLS.into(),
            source_face_index: 1,
            display_name: face.name.clone(),
            face,
            prototyped: false,
            room_faces: None,
        });
    e.initial_response_batch();
    tap_pools(&mut e, original);
    // Sol Ring's own ability keeps slot 0, and slot 1 is a basic land type's.
    let command = activate_ability_for(&e, ring, 2, vec![]);
    e.apply_scenario_command(0, &command).unwrap();
    let made = e.state.players[0].mana_pool.restricted_contributions();
    assert_eq!(made.len(), 2);
    grant_pool(&mut e, 0);
    let group = made[1].restriction_group_id;
    cast_with(&mut e, "hill_giant", &[group], vec![], |_| {});
    let fact = e.state.turn_history.current.spell_casts.last().unwrap();
    assert_eq!(fact.mana_producers, [(ring, generation_of(&e, ring))]);
    assert_eq!(triggers(&e), 1);
    aim(&mut e, Some(bears));
    let trigger = e.state.stack.last().unwrap();
    assert_eq!(trigger.source_permanent_id, Some(ring));
}

#[test]
fn declining_the_target_copies_nothing_and_keeps_no_record() {
    let mut e = main_phase();
    let source = pools(&mut e, 0);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let group = tap_pools(&mut e, source);
    grant_pool(&mut e, 0);
    cast_with(&mut e, "hill_giant", &[group], vec![], |_| {});
    aim(&mut e, None);
    assert_eq!(e.state.captured_spell_copies.len(), 1);
    resolve_top_stack(&mut e);
    assert_eq!(names(&e, bears), ["Grizzly Bears"]);
    assert!(e.state.captured_spell_copies.is_empty());
}

#[test]
fn a_countered_spell_is_copied_as_it_last_was() {
    let mut e = main_phase();
    let source = pools(&mut e, 0);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let group = tap_pools(&mut e, source);
    grant_pool(&mut e, 0);
    let giant = cast_with(&mut e, "hill_giant", &[group], vec![], |_| {});
    aim(&mut e, Some(bears));
    cast_with(&mut e, "counterspell", &[], stack_target(giant), |_| {});
    resolve_top_stack(&mut e);
    assert_eq!(e.state.objects[&giant].zone, Zone::Graveyard);
    resolve_top_stack(&mut e);
    assert_eq!(names(&e, bears), ["Hill Giant"]);
}

/// The 2023-11-10 rulings: choices made while casting are copied, but X is 0. The copying Sol Ring
/// has a +1/+1 counter.
#[test]
fn the_copy_has_the_choices_made_while_casting() {
    let copied = |card: &str, change: fn(&mut CastSpell)| {
        let mut e = main_phase();
        let source = pools(&mut e, 0);
        let ring = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
        let object = e.state.objects.get_mut(&ring).unwrap();
        object.set_counter(CounterKind::PlusOnePlusOne, 1);
        let group = tap_pools(&mut e, source);
        grant_pool(&mut e, 0);
        cast_with(&mut e, card, &[group], vec![], change);
        aim(&mut e, Some(ring));
        let batch = resolve_top_stack(&mut e);
        (e, ring, format!("{:?}", batch.events))
    };
    let (e, ring, _) = copied("blitz_automaton", |cast| cast.prototyped = true);
    assert_eq!(names(&e, ring), ["Blitz Automaton"]);
    assert_eq!(size(&e, ring), (Some(4), Some(3)));
    assert_eq!(e.characteristics(ring).unwrap().mana_value, 3);

    let (e, ring, _) = copied("shivan_devastator", |cast| cast.x_value = 3);
    assert_eq!(names(&e, ring), ["Shivan Devastator"]);
    assert_eq!(size(&e, ring), (Some(1), Some(1)));
    assert_eq!(e.characteristics(ring).unwrap().mana_value, 1);

    // CR 708.2, 702.168a: a face-down spell is only a 2/2 with ward {2}, and nothing names the card.
    let (mut e, ring, events) = copied("basilica_stalker", |cast| {
        cast.cast_method = CastMethod::Disguise as i32;
    });
    assert!(names(&e, ring).iter().all(String::is_empty));
    assert_eq!(size(&e, ring), (Some(3), Some(3)));
    assert!(!events.to_lowercase().contains("stalker"), "{events}");
    inject_card_into_hand(&mut e, 1, "shock");
    grant_pool(&mut e, 1);
    e.apply_scenario_command(0, &pass()).unwrap();
    let shock = hand_index_for_card(&e, 1, "shock");
    e.apply_scenario_command(1, &cast_spell(shock, target_object(ring)))
        .unwrap();
    assert_eq!(triggers(&e), 1, "ward {{2}} triggers");
}

#[test]
fn undo_removes_the_tracked_mana_and_untaps_the_pools() {
    let mut e = main_phase();
    let source = pools(&mut e, 0);
    tap_pools(&mut e, source);
    e.apply_scenario_command(0, &undo_mana_ability()).unwrap();
    assert!(e.state.players[0].mana_pool.is_empty());
    assert!(!e.state.objects[&source].tapped);
}

/// An attack payment replays the later activations when an earlier one is undone; the replayed Pools
/// mana must stay in the group it was published under.
#[test]
fn tracked_mana_survives_undoing_an_earlier_attack_payment_activation() {
    let mut e = main_phase();
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let island = inject_permanent_on_battlefield(&mut e, 0, "island");
    let source = pools(&mut e, 0);
    inject_permanent_on_battlefield(&mut e, 1, "propaganda");
    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .unwrap();
    let command = activate_ability_for(&e, island, 0, vec![]);
    let batch = e.apply_scenario_command(0, &command).unwrap();
    let pending = batch.legal_by_player[&0]
        .pending_attack_declaration
        .clone()
        .unwrap();
    let group = tap_pools(&mut e, source);
    let undo = RuledCommand {
        cmd: Some(Cmd::UndoManaAbility(UndoManaAbility {
            attack_transaction_id: pending.transaction_id,
            activation_command_index: pending.mana_ability_undo_options[0].activation_command_index,
        })),
    };
    e.apply_scenario_command(0, &undo).unwrap();
    assert!(!e.state.objects[&island].tapped);
    let left = e.state.players[0].mana_pool.restricted_contributions();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].restriction_group_id, group);
    assert!(e.state.players[0].mana_pool.unrestricted().is_empty());
}
