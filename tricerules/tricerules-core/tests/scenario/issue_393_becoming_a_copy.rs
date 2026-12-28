//! Issue #393: permanents that become a copy of a graveyard card (Likeness Looter) or of a card just
//! exiled (Kaya, Spirits' Justice), and token copies with a legend exception (Adagia; Ran and Shaw).
//! `card_rows/issue_393_becoming_a_copy.ron` has the one-ability games.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::primitives::Keyword;
use tricerules_cards::CounterKind;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, TargetRef, TargetRefKind};

const KAYA: &str = "kaya,_spirits_justice";
const LOOTER: &str = "likeness_looter";
const ADAGIA: &str = "adagia,_windswept_bastion";

fn game(players: &[i32]) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        393,
        players,
        20,
        Some(vec![deck_with("forest", &[]); players.len()]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut e);
    e
}

fn apply(e: &mut GameEngine, player: i32, command: &RuledCommand) -> RuledEventBatch {
    e.apply_scenario_command(player, command).unwrap()
}

/// The top of the stack resolves, or stops at a choice.
fn resolve_top(e: &mut GameEngine) -> RuledEventBatch {
    let depth = e.state.stack.len();
    let mut last = RuledEventBatch::default();
    for _ in 0..e.state.players.len() {
        if e.state.stack.len() != depth || e.state.pending_resolution.is_some() {
            break;
        }
        let actor = e.state.priority_player_id();
        last = apply(e, actor, &pass());
    }
    last
}

fn names(e: &GameEngine, oid: u32) -> Vec<String> {
    e.characteristics(oid).expect("on the battlefield").names
}

fn size(e: &GameEngine, oid: u32) -> (Option<u32>, Option<u32>) {
    let shown = e.characteristics(oid).expect("on the battlefield");
    (shown.power, shown.toughness)
}

fn flies(e: &GameEngine, oid: u32) -> bool {
    e.characteristics(oid)
        .unwrap()
        .keywords
        .contains(&Keyword::Flying)
}

fn exact(e: &GameEngine, oid: u32, group_index: u32) -> TargetRef {
    let graveyard = e.state.objects[&oid].zone == Zone::Graveyard;
    TargetRef {
        object_id: oid,
        group_index,
        kind: if graveyard {
            TargetRefKind::Graveyard as i32
        } else {
            TargetRefKind::Permanent as i32
        },
        expected_zone_change_generation: Some(generation_of(e, oid)),
        ..Default::default()
    }
}

// ---- Kaya, Spirits' Justice ----

fn kaya(e: &mut GameEngine) -> u32 {
    let kaya = inject_permanent_on_battlefield(e, 0, KAYA);
    let object = e.state.objects.get_mut(&kaya).unwrap();
    object.set_counter(CounterKind::Loyalty, 3);
    kaya
}

fn aim_trigger(e: &mut GameEngine, token: u32) {
    let targets = vec![exact(e, token, 0)];
    apply(
        e,
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                targets,
                ..Default::default()
            })),
        },
    );
}

fn cast(e: &mut GameEngine, player: usize, card: &str, targets: Vec<TargetRef>) {
    inject_card_into_hand(e, player, card);
    grant_pool(e, player);
    let slot = hand_index_for_card(e, player, card);
    let id = e.state.players[player].id;
    apply(e, id, &cast_spell(slot, targets));
}

#[test]
fn kaya_exiles_up_to_one_creature_of_each_other_player_and_copies_her_own() {
    // The first opponent has no target chosen, so only the second one's slot is used.
    for chosen_opponents in [vec![2], vec![1, 2], vec![]] {
        let mut e = game(&[0, 1, 2]);
        let kaya = kaya(&mut e);
        let own = inject_creature_on_battlefield(&mut e, 0, "hill_giant");
        let theirs =
            [1, 2].map(|player| inject_creature_on_battlefield(&mut e, player, "grizzly_bears"));
        let clue = inject_permanent_on_battlefield(&mut e, 0, "clue");
        let key = (u64::from(kaya) << 32) | 2;
        let offer = e.initial_response_batch().legal_by_player[&0].valid_targets_by_ability[&key]
            .groups
            .clone();
        let offered: Vec<_> = offer
            .iter()
            .map(|group| {
                (
                    group.group_index,
                    group.min,
                    group.valid_permanent_ids.clone(),
                )
            })
            .collect();
        assert_eq!(
            offered,
            [
                (0, 1, vec![own]),
                (1, 0, vec![theirs[0]]),
                (2, 0, vec![theirs[1]])
            ]
        );
        assert!(offer[0].distinct_from_group_indices.is_empty());

        let mut targets = vec![exact(&e, own, 0)];
        for &player in &chosen_opponents {
            targets.push(exact(&e, theirs[player - 1], player as u32));
        }
        let command = activate_ability_for(&e, kaya, 2, targets);
        apply(&mut e, 0, &command);
        resolve_top(&mut e);
        assert_eq!(e.state.objects[&own].zone, Zone::Exile);
        for player in [1, 2] {
            let expected = if chosen_opponents.contains(&player) {
                Zone::Exile
            } else {
                Zone::Battlefield
            };
            assert_eq!(e.state.objects[&theirs[player - 1]].zone, expected);
        }

        aim_trigger(&mut e, clue);
        let batch = resolve_top(&mut e);
        let choice = find_resolution_choice(&batch).expect("which card to copy");
        assert_eq!((choice.min, choice.max), (0, 1), "you may");
        assert_eq!(choice.candidate_object_ids, [own], "only her controller's");
        apply(&mut e, 0, &submit_resolution_choice(vec![own]));
        assert!(e.state.stack.is_empty(), "one trigger");
        assert_eq!(names(&e, clue), ["Hill Giant"]);
        assert_eq!(size(&e, clue), (Some(3), Some(3)));
        assert!(flies(&e, clue));
    }
}

#[test]
fn kaya_triggers_once_for_a_mass_exile_and_offers_cards_but_not_tokens() {
    let mut e = game(&[0, 1]);
    kaya(&mut e);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let giant = inject_creature_on_battlefield(&mut e, 0, "hill_giant");
    inject_creature_on_battlefield(&mut e, 0, "spirit_wb_1_1_flying");
    inject_creature_on_battlefield(&mut e, 1, "serra_angel");
    let clue = inject_permanent_on_battlefield(&mut e, 0, "clue");
    cast(&mut e, 0, "final_judgment", vec![]);
    resolve_top(&mut e);
    aim_trigger(&mut e, clue);
    assert_eq!(e.state.stack.len(), 1, "one trigger for the whole event");
    let choice = find_resolution_choice(&resolve_top(&mut e)).unwrap();
    let mut candidates = choice.candidate_object_ids.clone();
    candidates.sort_unstable();
    assert_eq!(candidates, [bears, giant]);

    let e2 = &mut e.clone();
    apply(e2, 0, &submit_resolution_choice(vec![]));
    assert_eq!(names(e2, clue), ["Clue"], "declined");

    apply(&mut e, 0, &submit_resolution_choice(vec![bears]));
    assert_eq!(size(&e, clue), (Some(2), Some(2)));
    advance_to_next_upkeep(&mut e);
    assert_eq!(names(&e, clue), ["Clue"], "until end of turn");
    assert!(!flies(&e, clue));
}

#[test]
fn kaya_offers_nothing_for_an_exiled_token_or_a_card_that_left_exile() {
    let mut e = game(&[0, 1]);
    let kaya = kaya(&mut e);
    let spirit = inject_creature_on_battlefield(&mut e, 0, "spirit_wb_1_1_flying");
    let clue = inject_permanent_on_battlefield(&mut e, 0, "clue");
    let targets = vec![exact(&e, spirit, 0)];
    let command = activate_ability_for(&e, kaya, 2, targets);
    apply(&mut e, 0, &command);
    resolve_top(&mut e);
    aim_trigger(&mut e, clue);
    assert_eq!(e.state.stack.len(), 1, "a token is a creature you control");
    assert!(find_resolution_choice(&resolve_top(&mut e)).is_none());
    assert_eq!(names(&e, clue), ["Clue"]);

    // Cloudshift returns the exiled creature at once, so the exiled card is gone.
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let target = vec![exact(&e, bears, 0)];
    cast(&mut e, 0, "cloudshift", target);
    resolve_top(&mut e);
    assert_eq!(e.state.objects[&bears].zone, Zone::Battlefield);
    aim_trigger(&mut e, clue);
    assert!(find_resolution_choice(&resolve_top(&mut e)).is_none());
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(names(&e, clue), ["Clue"]);
}

/// "+2: Surveil 2, then exile a card from a graveyard."
#[test]
fn kaya_surveils_then_exiles_any_graveyard_card_and_watches_only_her_own_graveyard() {
    for own_graveyard in [true, false] {
        let mut e = game(&[0, 1]);
        let kaya = kaya(&mut e);
        let clue = inject_permanent_on_battlefield(&mut e, 0, "clue");
        let owner = usize::from(!own_graveyard);
        let bears = inject_graveyard_card(&mut e, owner, "grizzly_bears");
        let shock = inject_graveyard_card(&mut e, 1, "shock");
        let giant = inject_library_card(&mut e, 0, "hill_giant");
        let library = &mut e.state.players[0].library;
        library.retain(|oid| *oid != giant);
        library.push_front(giant);

        let command = activate_ability_for(&e, kaya, 0, vec![]);
        apply(&mut e, 0, &command);
        let mut batch = resolve_top(&mut e);
        // Surveil: the Hill Giant goes to the graveyard, and can then be the exiled card.
        while find_resolution_choice(&batch)
            .is_some_and(|choice| choice.choice_kind() != ChoiceKind::ZoneSearch)
        {
            let choice = find_resolution_choice(&batch).unwrap();
            let chosen = if choice.candidate_object_ids.contains(&giant)
                && e.state.objects[&giant].zone == Zone::Library
                && choice.min == 0
            {
                vec![giant]
            } else {
                choice.candidate_object_ids.clone()
            };
            batch = apply(&mut e, 0, &submit_resolution_choice(chosen));
        }
        let choice = find_resolution_choice(&batch).expect("which card to exile");
        assert_eq!((choice.min, choice.max), (1, 1), "not optional");
        let mut candidates = choice.candidate_object_ids.clone();
        candidates.sort_unstable();
        let mut expected = vec![bears, shock, giant];
        expected.sort_unstable();
        assert_eq!(candidates, expected, "either graveyard, any card");
        apply(&mut e, 0, &submit_resolution_choice(vec![bears]));
        assert_eq!(e.state.objects[&bears].zone, Zone::Exile);
        assert_eq!(
            e.state.objects[&kaya].counter_count(CounterKind::Loyalty),
            5
        );
        if own_graveyard {
            aim_trigger(&mut e, clue);
            assert!(find_resolution_choice(&resolve_top(&mut e)).is_some());
            apply(&mut e, 0, &submit_resolution_choice(vec![bears]));
            assert_eq!(names(&e, clue), ["Grizzly Bears"]);
        } else {
            assert!(e.state.stack.is_empty(), "not your graveyard");
        }
    }
}

// ---- Likeness Looter ----

fn ability_slot(e: &mut GameEngine, source: u32, x_bound: bool) -> u32 {
    let legal = e.initial_response_batch().legal_by_player[&0].clone();
    let mut slots: Vec<_> = legal
        .valid_targets_by_ability
        .iter()
        .filter(|(key, _)| (**key >> 32) as u32 == source)
        .filter(|(_, targets)| {
            targets
                .groups
                .iter()
                .any(|group| group.x_target_choices.is_some())
                == x_bound
        })
        .map(|(key, _)| *key as u32)
        .collect();
    slots.sort_unstable();
    assert_eq!(slots.len(), 1, "one such ability");
    slots[0]
}

/// Activates the looter's last ability, wherever the copied card's abilities put it.
fn copy_card(e: &mut GameEngine, looter: u32, card: u32, x: u32) {
    let slot = ability_slot(e, looter, true);
    grant_pool(e, 0);
    let targets = vec![exact(e, card, 0)];
    let mut command = activate_ability_for(e, looter, slot, targets);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.x_value = x;
    apply(e, 0, &command);
}

#[test]
fn looter_offers_each_graveyard_creature_card_under_its_mana_value() {
    let mut e = game(&[0, 1]);
    let looter = inject_creature_on_battlefield(&mut e, 0, LOOTER);
    let bears = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    // {X}{G}: X is 0 there, so its mana value is 1.
    let elemental = inject_graveyard_card(&mut e, 0, "ivy_elemental");
    inject_graveyard_card(&mut e, 0, "sol_ring");
    inject_graveyard_card(&mut e, 1, "hill_giant");
    let slot = ability_slot(&mut e, looter, true);
    let key = (u64::from(looter) << 32) | u64::from(slot);
    let batch = e.initial_response_batch();
    let group = &batch.legal_by_player[&0].valid_targets_by_ability[&key].groups[0];
    assert!(group.valid_permanent_ids.is_empty());
    let pairs: Vec<_> = group
        .x_target_choices
        .as_ref()
        .unwrap()
        .choices
        .iter()
        .flat_map(|choice| {
            choice
                .candidates
                .iter()
                .map(|card| (choice.x_value, card.object_id, card.zone_change_generation))
        })
        .collect();
    assert_eq!(
        pairs,
        [
            (1, elemental, generation_of(&e, elemental)),
            (2, bears, generation_of(&e, bears))
        ]
    );
}

#[test]
fn looter_keeps_its_ability_through_copies_and_a_recopied_limited_ability_is_new() {
    let mut e = game(&[0, 1]);
    let looter = inject_creature_on_battlefield(&mut e, 0, LOOTER);
    let object = e.state.objects.get_mut(&looter).unwrap();
    object.set_counter(CounterKind::PlusOnePlusOne, 1);
    let rootwalla = inject_graveyard_card(&mut e, 0, "basking_rootwalla");
    let other_looter = inject_graveyard_card(&mut e, 0, LOOTER);
    let bears = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    copy_card(&mut e, looter, rootwalla, 1);
    resolve_top(&mut e);
    assert_eq!(names(&e, looter), ["Basking Rootwalla"]);
    assert_eq!(size(&e, looter), (Some(2), Some(2)), "it keeps its counter");
    assert!(flies(&e, looter));

    // Slots 0 and 1 are the Looter's own, and 2 is kept for a basic land type's mana ability.
    let rootwalla_slot = 3;
    let boost = |e: &mut GameEngine| {
        grant_pool(e, 0);
        let command = activate_ability_for(e, looter, rootwalla_slot, vec![]);
        e.apply_scenario_command(0, &command)
    };
    boost(&mut e).unwrap();
    resolve_top(&mut e);
    assert_eq!(size(&e, looter), (Some(4), Some(4)));
    assert!(boost(&mut e).is_err(), "once each turn");

    // Copying the same card again gives a new ability (ruling 2024-06-07), and the +2/+2 stays.
    copy_card(&mut e, looter, rootwalla, 1);
    resolve_top(&mut e);
    boost(&mut e).unwrap();
    resolve_top(&mut e);
    assert_eq!(size(&e, looter), (Some(6), Some(6)));
    assert!(boost(&mut e).is_err());

    // Another Likeness Looter card has the ability itself: still one, and it works.
    copy_card(&mut e, looter, other_looter, 2);
    resolve_top(&mut e);
    copy_card(&mut e, looter, bears, 2);
    resolve_top(&mut e);
    assert_eq!(names(&e, looter), ["Grizzly Bears"]);

    // A copy of the changed creature copies "and this ability" too (CR 707.9a).
    cast(&mut e, 0, "clone", vec![]);
    resolve_top(&mut e);
    apply(&mut e, 0, &submit_resolution_choice(vec![looter]));
    let clone = battlefield_object_for_card(&e, 0, "clone");
    assert_eq!(names(&e, clone), ["Grizzly Bears"]);
    assert_eq!(size(&e, clone), (Some(2), Some(2)));
    assert!(flies(&e, clone));
    copy_card(&mut e, clone, rootwalla, 1);
    resolve_top(&mut e);
    assert_eq!(names(&e, clone), ["Basking Rootwalla"]);
    assert_eq!(names(&e, looter), ["Grizzly Bears"]);
}

/// A temporary copy only hides the permanent's own abilities, so a spent exhaust ability is still
/// spent when the copy ends (CR 702.177a).
#[test]
fn a_spent_exhaust_ability_stays_spent_after_a_temporary_copy_ends() {
    let mut e = game(&[0, 1]);
    let drone = inject_permanent_on_battlefield(&mut e, 0, "ultron_drone");
    let ring = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let shuri = inject_creature_on_battlefield(&mut e, 0, "shuri,_wakandan_inventor");
    let exhaust = |e: &mut GameEngine| {
        grant_pool(e, 0);
        let command = activate_ability_for(e, drone, 0, vec![]);
        e.apply_scenario_command(0, &command)
    };
    exhaust(&mut e).unwrap();
    resolve_top(&mut e);
    assert!(exhaust(&mut e).is_err());

    grant_pool(&mut e, 0);
    let targets = vec![exact(&e, drone, 0), exact(&e, ring, 1)];
    let command = activate_ability_for(&e, shuri, 0, targets);
    apply(&mut e, 0, &command);
    resolve_top(&mut e);
    assert_eq!(names(&e, drone), ["Sol Ring"]);

    advance_to_next_own_main1(&mut e);
    assert_eq!(names(&e, drone), ["Ultron Drone"]);
    assert!(exhaust(&mut e).is_err(), "still exhausted");
}

#[test]
fn looter_copies_nothing_once_the_card_left_and_is_only_a_sorcery() {
    let mut e = game(&[0, 1]);
    let looter = inject_creature_on_battlefield(&mut e, 0, LOOTER);
    let bears = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    copy_card(&mut e, looter, bears, 2);
    // It leaves and comes back: a new object (CR 400.7).
    let generation = generation_of(&e, bears);
    e.state.zone_change_generation.insert(bears, generation + 2);
    resolve_top(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(names(&e, looter), ["Likeness Looter"]);

    advance_to_main1_for(&mut e, 1);
    apply(&mut e, 1, &pass());
    grant_pool(&mut e, 0);
    let targets = vec![exact(&e, bears, 0)];
    let mut command = activate_ability_for(&e, looter, 1, targets);
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!()
    };
    ability.x_value = 2;
    assert!(e.apply_scenario_command(0, &command).is_err());
}

// ---- Adagia, Windswept Bastion ----

fn adagia(e: &mut GameEngine, counters: u32) -> u32 {
    // It enters through the engine, so its static abilities apply.
    inject_card_into_hand(e, 0, ADAGIA);
    let adagia = move_ready_to_battlefield(e, 0, ADAGIA);
    let object = e.state.objects.get_mut(&adagia).unwrap();
    object.set_counter(CounterKind::Charge, counters);
    object.tapped = false;
    e.initial_response_batch();
    adagia
}

/// The tokens copied from `card`; the original has the same card ID.
fn token_of(e: &GameEngine, card: &str) -> Vec<u32> {
    let mut tokens = battlefield_token_oids(e, 0, card);
    tokens.retain(|oid| e.state.objects[oid].is_token());
    tokens
}

#[test]
fn adagia_needs_twelve_counters_and_copies_with_the_legendary_supertype() {
    let mut e = game(&[0, 1]);
    let adagia = adagia(&mut e, 11);
    let lions = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
    let ring = inject_permanent_on_battlefield(&mut e, 0, "sol_ring");
    let theirs = inject_permanent_on_battlefield(&mut e, 1, "sol_ring");
    let copy = |e: &GameEngine, target: u32| {
        let targets = vec![exact(e, target, 0)];
        activate_ability_for(e, adagia, 3, targets)
    };
    grant_pool(&mut e, 0);
    let command = copy(&e, ring);
    assert!(e.apply_scenario_command(0, &command).is_err(), "11 of 12");

    let object = e.state.objects.get_mut(&adagia).unwrap();
    object.set_counter(CounterKind::Charge, 12);
    e.initial_response_batch();

    grant_pool(&mut e, 0);
    for illegal in [theirs, lions] {
        let command = copy(&e, illegal);
        assert!(e.apply_scenario_command(0, &command).is_err());
    }
    let command = copy(&e, ring);
    apply(&mut e, 0, &command);
    resolve_top(&mut e);
    let [token] = token_of(&e, "sol_ring")[..] else {
        panic!("one token")
    };
    let supertypes = |oid| e.characteristics(oid).unwrap().supertypes;
    assert!(supertypes(token).iter().any(|name| name == "Legendary"));
    assert!(supertypes(ring).is_empty());
    assert_eq!(e.state.objects[&ring].zone, Zone::Battlefield);

    // A second one is another legendary permanent with that name (CR 704.5j).
    e.state.objects.get_mut(&adagia).unwrap().tapped = false;
    grant_pool(&mut e, 0);
    let command = copy(&e, ring);
    apply(&mut e, 0, &command);
    resolve_top(&mut e);
    if e.state.pending_resolution.is_some() {
        apply(&mut e, 0, &submit_resolution_choice(vec![token]));
    }
    assert_eq!(token_of(&e, "sol_ring").len(), 1, "the legend rule");
    assert_eq!(e.state.objects[&ring].zone, Zone::Battlefield);
}

/// Ruling: a copied Aura's recipient is chosen as it enters; with none, no token is created.
#[test]
fn adagia_attaches_a_copied_aura_to_a_chosen_recipient() {
    let mut e = game(&[0, 1]);
    let adagia = adagia(&mut e, 12);
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let target = target_object(bears);
    cast(&mut e, 0, "holy_strength", target);
    resolve_top(&mut e);
    let aura = battlefield_object_for_card(&e, 0, "holy_strength");
    let giant = inject_creature_on_battlefield(&mut e, 1, "hill_giant");
    grant_pool(&mut e, 0);
    let targets = vec![exact(&e, aura, 0)];
    let command = activate_ability_for(&e, adagia, 3, targets);
    apply(&mut e, 0, &command);
    resolve_top(&mut e);
    apply(&mut e, 0, &submit_resolution_choice(vec![giant]));
    // The helper makes every creature 2/2.
    assert_eq!(size(&e, giant), (Some(3), Some(4)));
    assert_eq!(size(&e, bears), (Some(3), Some(4)));
    assert_eq!(token_of(&e, "holy_strength").len(), 1);
}

// ---- Ran and Shaw ----

#[test]
fn ran_and_shaw_need_to_be_cast_and_recheck_the_graveyard() {
    let ready = |e: &mut GameEngine| {
        ["white_dragon", "waterbending_lesson", "sokkas_haiku"]
            .map(|card| inject_graveyard_card(e, 0, card))
    };
    // Put onto the battlefield, not cast.
    let mut e = game(&[0, 1]);
    ready(&mut e);
    let ran = inject_graveyard_card(&mut e, 0, "ran_and_shaw");
    let target = vec![exact(&e, ran, 0)];
    cast(&mut e, 0, "zombify", target);
    resolve_top(&mut e);
    assert_eq!(e.state.objects[&ran].zone, Zone::Battlefield);
    assert!(e.state.stack.is_empty());

    // A Lesson card leaves in response.
    let mut e = game(&[0, 1]);
    let [_, lesson, _] = ready(&mut e);
    cast(&mut e, 0, "ran_and_shaw", vec![]);
    resolve_top(&mut e);
    assert_eq!(e.state.stack.len(), 1, "triggered");
    e.state.players[0].graveyard.retain(|oid| *oid != lesson);
    e.state.players[0].exile.push(lesson);
    e.state.objects.get_mut(&lesson).unwrap().zone = Zone::Exile;
    resolve_top(&mut e);
    assert!(e.state.stack.is_empty());
    assert!(token_of(&e, "ran_and_shaw").is_empty());

    // The token isn't legendary, and copies of it aren't either.
    let mut e = game(&[0, 1]);
    ready(&mut e);
    cast(&mut e, 0, "ran_and_shaw", vec![]);
    resolve_top(&mut e);
    resolve_top(&mut e);
    let [token] = token_of(&e, "ran_and_shaw")[..] else {
        panic!("one token")
    };
    assert!(e.state.stack.is_empty(), "the token wasn't cast");
    let shown = e.characteristics(token).unwrap();
    assert!(shown.supertypes.is_empty());
    assert_eq!(size(&e, token), (Some(4), Some(4)));
}
