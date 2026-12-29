//! The #339 cards whose investigate depends on another event or comes with a new kind of effect.
//! `card_rows/investigate.ron` has their two-player games; these need prompts, more players,
//! simultaneous damage or a target that becomes illegal.
use super::helpers::ScenarioCommandExt;
use super::helpers::*;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1 as rv1;

pub(super) fn game(seed: u64, players: &[i32]) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        Some(vec![forest_only_deck(); players.len()]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut e);
    e
}

pub(super) fn apply(e: &mut GameEngine, player: i32, command: &RuledCommand) -> RuledEventBatch {
    e.apply_scenario_command(player, command).unwrap()
}

fn clues(e: &GameEngine, player: usize) -> usize {
    battlefield_token_oids(e, player, "clue").len()
}

fn card_id(e: &GameEngine, oid: u32) -> &str {
    &e.state.objects[&oid].card_id
}

pub(super) fn zone(e: &GameEngine, oid: u32) -> Zone {
    e.state.objects[&oid].zone
}

pub(super) fn cast_from_hand(
    e: &mut GameEngine,
    player: usize,
    card: &str,
    targets: Vec<TargetRef>,
) -> u32 {
    let oid = inject_card_into_hand(e, player, card);
    grant_pool(e, player);
    let slot = hand_index_for_card(e, player, card);
    let id = e.state.players[player].id;
    apply(e, id, &cast_spell(slot, targets));
    oid
}

/// The top of the stack resolves, or stops at a choice.
pub(super) fn resolve_top(e: &mut GameEngine) -> RuledEventBatch {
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

// ---- Innocent Bystander ----

#[test]
fn innocent_bystander_adds_up_damage_dealt_by_two_blockers_at_once() {
    let mut e = game(339_101, &[0, 1]);
    let bystander = inject_creature_on_battlefield(&mut e, 0, "innocent_bystander");
    let blockers = [
        inject_creature_on_battlefield(&mut e, 1, "grizzly_bears"),
        inject_creature_on_battlefield(&mut e, 1, "savannah_lions"),
    ];
    enter_combat(&mut e);
    apply(&mut e, 0, &declare_attackers(vec![bystander]));
    pass_both_players(&mut e);
    let pairs = blockers
        .iter()
        .map(|blocker| BlockPair {
            attacker_id: bystander,
            blocker_id: *blocker,
        })
        .collect();
    apply(&mut e, 1, &declare_blockers(pairs));
    pass_both_players(&mut e);
    apply(
        &mut e,
        0,
        &assign_combat_damage_cmd(bystander, vec![(blockers[0], 2), (blockers[1], 0)]),
    );
    for _ in 0..4 {
        if zone(&e, bystander) == Zone::Graveyard && e.state.stack.is_empty() {
            break;
        }
        pass_both_players(&mut e);
    }
    assert_eq!(zone(&e, bystander), Zone::Graveyard);
    assert_eq!(clues(&e, 0), 1, "2 + 2 damage is one event");
}

// ---- Officious Interrogation ----

#[test]
fn officious_interrogation_ignores_the_creatures_of_a_player_who_became_an_illegal_target() {
    let mut e = game(339_102, &[0, 1, 2]);
    for (player, creatures) in [(0, 1), (1, 2), (2, 3)] {
        for _ in 0..creatures {
            inject_creature_on_battlefield(&mut e, player, "grizzly_bears");
        }
    }
    let targets = (0..3).flat_map(target_player).collect();
    cast_from_hand(&mut e, 0, "officious_interrogation", targets);
    let caster = e.state.priority_player_id();
    apply(&mut e, caster, &pass());
    // Dawn's Truce: "You and permanents you control gain hexproof until end of turn."
    cast_from_hand(&mut e, 1, "dawns_truce", vec![]);
    resolve_top(&mut e);
    // A creature that arrives in response counts.
    inject_creature_on_battlefield(&mut e, 2, "grizzly_bears");
    resolve_top(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(clues(&e, 0), 1 + 4);
    assert_eq!(clues(&e, 1) + clues(&e, 2), 0);
}

// ---- Lazav, Wearer of Faces ----

/// Lazav attacks and exiles `card` from player 1's graveyard, leaving one Clue.
fn lazav_exiles(e: &mut GameEngine, card: &str) -> (u32, u32) {
    let lazav = inject_creature_with_stats(e, 0, "lazav,_wearer_of_faces", 2, 3);
    let exiled = inject_graveyard_card(e, 1, card);
    enter_combat(e);
    apply(e, 0, &declare_attackers(vec![lazav]));
    choose_trigger_target(e, exiled);
    resolve_top(e);
    assert_eq!(zone(e, exiled), Zone::Exile);
    assert_eq!(clues(e, 0), 1);
    (lazav, exiled)
}

fn choose_trigger_target(e: &mut GameEngine, target: u32) {
    let mut chosen = target_object(target);
    chosen[0].expected_zone_change_generation = Some(
        e.state
            .zone_change_generation
            .get(&target)
            .copied()
            .unwrap_or(0),
    );
    apply(
        e,
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                targets: chosen,
                ..Default::default()
            })),
        },
    );
}

/// Sacrifices a Clue and resolves Lazav's trigger, which is above the draw, to its choice.
fn sacrifice_clue(e: &mut GameEngine) -> Option<ResolutionChoiceRequired> {
    if clues(e, 0) == 0 {
        inject_permanent_on_battlefield(e, 0, "clue");
    }
    let clue = battlefield_token_oids(e, 0, "clue")[0];
    grant_pool(e, 0);
    let command = activate_ability_for(e, clue, 0, vec![]);
    apply(e, 0, &command);
    find_resolution_choice(&resolve_top(e))
}

fn finish_stack(e: &mut GameEngine) {
    while !e.state.stack.is_empty() {
        assert!(e.state.pending_resolution.is_none());
        resolve_top(e);
    }
}

fn power_toughness(e: &GameEngine, oid: u32) -> (Option<u32>, Option<u32>) {
    let shown = e.characteristics(oid).expect("on the battlefield");
    (shown.power, shown.toughness)
}

#[test]
fn lazav_becomes_the_exiled_creature_until_end_of_turn_and_keeps_its_link() {
    let mut e = game(339_103, &[0, 1]);
    let (lazav, spider) = lazav_exiles(&mut e, "giant_spider");
    let second = inject_graveyard_card(&mut e, 1, "colossal_dreadmaw");

    let choice = sacrifice_clue(&mut e).expect("Lazav's offer");
    assert_eq!((choice.min, choice.max), (0, 1), "you may");
    assert_eq!(choice.candidate_object_ids, [spider]);
    apply(&mut e, 0, &submit_resolution_choice(vec![spider]));
    finish_stack(&mut e);
    assert_eq!(e.characteristics(lazav).unwrap().names, ["Giant Spider"]);
    assert_eq!(power_toughness(&e, lazav), (Some(2), Some(4)));
    assert!(e.state.objects[&lazav].tapped, "still attacking");
    assert_eq!(zone(&e, spider), Zone::Exile);

    // As a Giant Spider it has no trigger of its own to offer.
    assert!(sacrifice_clue(&mut e).is_none());
    finish_stack(&mut e);

    advance_to_next_upkeep(&mut e);
    assert_eq!(
        e.characteristics(lazav).unwrap().names,
        ["Lazav, Wearer of Faces"]
    );
    assert_eq!(power_toughness(&e, lazav), (Some(2), Some(3)));

    // The same Lazav still remembers the card on a later turn, and may decline.
    let choice = sacrifice_clue_with_priority(&mut e).expect("a later offer");
    assert_eq!(choice.candidate_object_ids, [spider]);
    apply(&mut e, 0, &submit_resolution_choice(vec![]));
    finish_stack(&mut e);
    assert_eq!(
        e.characteristics(lazav).unwrap().names,
        ["Lazav, Wearer of Faces"]
    );
    assert_eq!(zone(&e, second), Zone::Graveyard);
}

/// From the declare attackers step, with no blocks.
fn advance_to_next_upkeep(e: &mut GameEngine) {
    pass_both_players(e);
    apply(e, 1, &declare_blockers(vec![]));
    let turn = e.state.turn_instance;
    while e.state.turn_instance == turn || e.state.turn_step != TurnStep::Upkeep {
        match e.state.cleanup_discard_player {
            Some(_) => resolve_cleanup_discards_if_any(e),
            None => {
                let actor = e.state.priority_player_id();
                apply(e, actor, &pass());
            }
        }
    }
}

#[test]
fn a_second_copy_effect_replaces_the_first_and_both_end_together() {
    let mut e = game(339_114, &[0, 1]);
    let (lazav, spider) = lazav_exiles(&mut e, "giant_spider");
    // On its next turn Lazav exiles a second creature card.
    let bears = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    advance_to_next_upkeep(&mut e);
    while e.state.active_player_id() != 0 || e.state.turn_step != TurnStep::Main1 {
        advance_once(&mut e);
    }
    enter_combat(&mut e);
    apply(&mut e, 0, &declare_attackers(vec![lazav]));
    choose_trigger_target(&mut e, bears);
    resolve_top(&mut e);
    assert_eq!(clues(&e, 0), 2);
    // Both Clues are sacrificed while it is still Lazav, so both abilities offer both cards.
    for clue in battlefield_token_oids(&e, 0, "clue") {
        grant_pool(&mut e, 0);
        let command = activate_ability_for(&e, clue, 0, vec![]);
        apply(&mut e, 0, &command);
    }
    for (card, name) in [(spider, "Giant Spider"), (bears, "Grizzly Bears")] {
        let choice = loop {
            if let Some(choice) = find_resolution_choice(&resolve_top(&mut e)) {
                break choice;
            }
        };
        assert_eq!(choice.candidate_object_ids.len(), 2);
        apply(&mut e, 0, &submit_resolution_choice(vec![card]));
        assert_eq!(e.characteristics(lazav).unwrap().names, [name]);
    }
    finish_stack(&mut e);
    advance_to_next_upkeep(&mut e);
    assert_eq!(
        e.characteristics(lazav).unwrap().names,
        ["Lazav, Wearer of Faces"]
    );
    assert_eq!(power_toughness(&e, lazav), (Some(2), Some(3)));
}

fn advance_once(e: &mut GameEngine) {
    match e.state.cleanup_discard_player {
        Some(_) => resolve_cleanup_discards_if_any(e),
        None => {
            let actor = e.state.priority_player_id();
            apply(e, actor, &pass());
        }
    }
}

fn sacrifice_clue_with_priority(e: &mut GameEngine) -> Option<ResolutionChoiceRequired> {
    while e.state.priority_player_id() != 0 {
        let actor = e.state.priority_player_id();
        apply(e, actor, &pass());
    }
    sacrifice_clue(e)
}

#[test]
fn lazav_offers_only_creature_cards_and_makes_no_clue_when_the_target_left() {
    let mut e = game(339_104, &[0, 1]);
    let (lazav, _) = lazav_exiles(&mut e, "divination");
    if let Some(choice) = sacrifice_clue(&mut e) {
        assert!(choice.candidate_object_ids.is_empty(), "no creature card");
        apply(&mut e, 0, &submit_resolution_choice(vec![]));
    }
    finish_stack(&mut e);
    assert_eq!(
        e.characteristics(lazav).unwrap().names,
        ["Lazav, Wearer of Faces"]
    );

    let mut e = game(339_105, &[0, 1]);
    let lazav = inject_creature_on_battlefield(&mut e, 0, "lazav,_wearer_of_faces");
    let target = inject_graveyard_card(&mut e, 1, "grizzly_bears");
    enter_combat(&mut e);
    apply(&mut e, 0, &declare_attackers(vec![lazav]));
    choose_trigger_target(&mut e, target);
    relocate_to_battlefield_from_graveyard(&mut e, 1, target);
    resolve_top(&mut e);
    assert!(e.state.stack.is_empty());
    assert_eq!(
        clues(&e, 0),
        0,
        "its only target is gone, so nothing happens"
    );
}

fn relocate_to_battlefield_from_graveyard(e: &mut GameEngine, player: usize, oid: u32) {
    e.state.players[player].graveyard.retain(|id| *id != oid);
    e.state.players[player].battlefield.push(oid);
    e.state.objects.get_mut(&oid).unwrap().zone = Zone::Battlefield;
    *e.state.zone_change_generation.entry(oid).or_insert(0) += 1;
}

// ---- Flotsam // Jetsam ----

#[test]
fn flotsam_mills_three_and_investigates() {
    let mut e = game(339_106, &[0, 1]);
    inject_card_into_hand(&mut e, 0, "flotsam_jetsam");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "flotsam_jetsam");
    apply(&mut e, 0, &cast_spell_face(slot, vec![], 0));
    resolve_top(&mut e);
    assert_eq!(
        e.state.players[0].graveyard.len(),
        4,
        "three milled and itself"
    );
    assert_eq!(clues(&e, 0), 1);
}

fn cast_jetsam(e: &mut GameEngine) -> (u32, Option<ResolutionChoiceRequired>) {
    let jetsam = inject_card_into_hand(e, 0, "flotsam_jetsam");
    grant_pool(e, 0);
    let slot = hand_index_for_card(e, 0, "flotsam_jetsam");
    apply(e, 0, &cast_spell_face(slot, vec![], 1));
    let choice = find_resolution_choice(&resolve_top(e));
    (jetsam, choice)
}

fn offered(choice: &ResolutionChoiceRequired) -> Vec<(u32, i32)> {
    assert_eq!(choice.choice_kind(), ChoiceKind::SpecialCast);
    let mut offered: Vec<_> = choice
        .candidate_object_ids
        .iter()
        .copied()
        .zip(choice.candidate_holder_player_ids.iter().copied())
        .collect();
    assert_eq!(offered.len(), choice.candidate_object_ids.len());
    offered.sort_unstable();
    offered
}

pub(super) fn begin_free_cast(
    e: &GameEngine,
    oid: u32,
    face_index: u32,
    targets: Vec<TargetRef>,
) -> RuledCommand {
    let generation = e
        .state
        .zone_change_generation
        .get(&oid)
        .copied()
        .unwrap_or(0);
    let mut command = submit_resolution_choice(vec![]);
    let Some(Cmd::SubmitResolutionChoice(answer)) = command.cmd.as_mut() else {
        unreachable!()
    };
    answer.decision = ResolutionChoiceDecision::CastSpell as i32;
    answer.spell_cast_announcement = Some(rv1::SpellCastAnnouncement {
        cast_method: CastMethod::WithoutManaCost as i32,
        source: Some(graveyard_cast_source(oid, generation)),
        face_index,
        targets,
        ..Default::default()
    });
    command
}

/// Casts `oid` for the current offer and returns the offer that follows, if any.
pub(super) fn free_cast(
    e: &mut GameEngine,
    oid: u32,
    face_index: u32,
    targets: Vec<TargetRef>,
) -> Option<ResolutionChoiceRequired> {
    let begin = begin_free_cast(e, oid, face_index, targets);
    apply(e, 0, &begin);
    let transaction_id = e.state.pending_spell_cast.as_ref().unwrap().transaction_id;
    let batch = apply(
        e,
        0,
        &RuledCommand {
            cmd: Some(Cmd::CommitSpellCast(rv1::CommitSpellCast {
                transaction_id,
                ..Default::default()
            })),
        },
    );
    find_resolution_choice(&batch)
}

pub(super) fn decline() -> RuledCommand {
    submit_resolution_decision(ResolutionChoiceDecision::Decline)
}

#[test]
fn jetsam_casts_one_spell_from_each_opponents_graveyard_in_any_order() {
    let mut e = game(339_107, &[0, 1, 2]);
    let mine = inject_graveyard_card(&mut e, 0, "grizzly_bears");
    let divination = inject_graveyard_card(&mut e, 1, "divination");
    let opt = inject_graveyard_card(&mut e, 1, "opt");
    let bears = inject_graveyard_card(&mut e, 2, "grizzly_bears");
    let (jetsam, choice) = cast_jetsam(&mut e);
    for player in 1..3 {
        assert_eq!(
            e.state.players[player]
                .graveyard
                .iter()
                .filter(|oid| card_id(&e, **oid) == "forest")
                .count(),
            3,
            "each opponent mills three"
        );
    }
    // Your own graveyard, and the milled lands, are not offered.
    let choice = choice.expect("Jetsam's offer");
    let mut expected = vec![(divination, 1), (opt, 1), (bears, 2)];
    expected.sort_unstable();
    assert_eq!(offered(&choice), expected);
    let wrong = begin_free_cast(&e, mine, 0, vec![]);
    assert!(e.apply_scenario_command(0, &wrong).is_err());

    // Cancelling the payment puts the card back and keeps the whole offer.
    let begin = begin_free_cast(&e, bears, 0, vec![]);
    apply(&mut e, 0, &begin);
    let transaction_id = e.state.pending_spell_cast.as_ref().unwrap().transaction_id;
    let batch = apply(
        &mut e,
        0,
        &RuledCommand {
            cmd: Some(Cmd::CancelSpellCast(rv1::CancelSpellCast {
                transaction_id,
            })),
        },
    );
    assert_eq!(offered(&find_resolution_choice(&batch).unwrap()), expected);
    assert!(e.state.players[2].graveyard.contains(&bears));

    let next = free_cast(&mut e, bears, 0, vec![]).expect("the other opponent's graveyard");
    let mut expected = vec![(divination, 1), (opt, 1)];
    expected.sort_unstable();
    assert_eq!(offered(&next), expected);
    assert_eq!(zone(&e, jetsam), Zone::Stack, "Jetsam is still resolving");
    assert!(free_cast(&mut e, divination, 0, vec![]).is_none());
    assert_eq!(zone(&e, jetsam), Zone::Graveyard);
    assert_eq!(zone(&e, opt), Zone::Graveyard);
    assert_eq!(
        e.state.stack.iter().map(|item| item.id).collect::<Vec<_>>(),
        [bears, divination]
    );

    let hand = e.state.players[0].hand.len();
    resolve_top(&mut e);
    assert_eq!(e.state.players[0].hand.len(), hand + 2);
    assert_eq!(zone(&e, divination), Zone::Exile);
    assert!(e.state.players[1].exile.contains(&divination));
    resolve_top(&mut e);
    assert_eq!(zone(&e, bears), Zone::Battlefield);
    assert_eq!(e.state.objects[&bears].controller, 0);
    // "If a spell cast this way": the creature it became dies as usual.
    cast_from_hand(&mut e, 0, "lightning_bolt", target_object(bears));
    resolve_top(&mut e);
    assert!(e.state.players[2].graveyard.contains(&bears));
}

#[test]
fn jetsam_may_be_declined_and_asks_nothing_without_a_castable_card() {
    let mut e = game(339_108, &[0, 1, 2]);
    let opt = inject_graveyard_card(&mut e, 1, "opt");
    let bears = inject_graveyard_card(&mut e, 2, "grizzly_bears");
    let (jetsam, choice) = cast_jetsam(&mut e);
    assert_eq!(choice.unwrap().candidate_object_ids.len(), 2);
    apply(&mut e, 0, &decline());
    assert!(e.state.pending_resolution.is_none());
    assert_eq!(zone(&e, jetsam), Zone::Graveyard);
    assert_eq!(
        (zone(&e, opt), zone(&e, bears)),
        (Zone::Graveyard, Zone::Graveyard)
    );

    let mut e = game(339_109, &[0, 1]);
    let (jetsam, choice) = cast_jetsam(&mut e);
    assert!(choice.is_none(), "only lands were milled");
    assert_eq!(zone(&e, jetsam), Zone::Graveyard);
}

#[test]
fn jetsam_offer_drops_the_graveyard_of_an_opponent_who_leaves() {
    let mut e = game(339_110, &[0, 1, 2]);
    inject_graveyard_card(&mut e, 1, "opt");
    let bears = inject_graveyard_card(&mut e, 2, "grizzly_bears");
    let (_, choice) = cast_jetsam(&mut e);
    assert_eq!(offered(&choice.unwrap()).len(), 2);
    let batch = apply(&mut e, 1, &concede());
    assert_eq!(
        offered(&find_resolution_choice(&batch).unwrap()),
        [(bears, 2)]
    );
    assert!(free_cast(&mut e, bears, 0, vec![]).is_none());
    assert_eq!(e.state.stack.len(), 1);
}

#[test]
fn a_spell_cast_with_jetsam_is_exiled_when_countered_or_left_without_a_target() {
    let mut e = game(339_111, &[0, 1]);
    let divination = inject_graveyard_card(&mut e, 1, "divination");
    cast_jetsam(&mut e);
    free_cast(&mut e, divination, 0, vec![]);
    apply(&mut e, 0, &pass());
    cast_from_hand(&mut e, 1, "counterspell", target_object(divination));
    resolve_top(&mut e);
    assert_eq!(zone(&e, divination), Zone::Exile);

    let mut e = game(339_112, &[0, 1]);
    let bolt = inject_graveyard_card(&mut e, 1, "lightning_bolt");
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast_jetsam(&mut e);
    free_cast(&mut e, bolt, 0, target_object(bears));
    apply(&mut e, 0, &pass());
    cast_from_hand(&mut e, 1, "unsummon", target_object(bears));
    resolve_top(&mut e);
    resolve_top(&mut e);
    assert_eq!(zone(&e, bears), Zone::Hand);
    assert_eq!(zone(&e, bolt), Zone::Exile);
}

#[test]
fn an_adventure_cast_with_jetsam_offers_both_exile_replacements() {
    for keep_adventure in [true, false] {
        let mut e = game(339_113, &[0, 1]);
        let card = "kellan,_inquisitive_prodigy_tail_the_suspect";
        let kellan = inject_graveyard_card(&mut e, 1, card);
        cast_jetsam(&mut e);
        free_cast(&mut e, kellan, 1, vec![]);
        let choice = find_resolution_choice(&resolve_top(&mut e)).expect("two replacements");
        assert_eq!(choice.choice_kind(), ChoiceKind::ReplacementEffect);
        let index = choice
            .candidate_names
            .iter()
            .position(|name| name.contains("Adventure") == keep_adventure)
            .unwrap();
        let chosen = choice.candidate_object_ids[index];
        apply(&mut e, 0, &submit_resolution_choice(vec![chosen]));
        assert_eq!(zone(&e, kellan), Zone::Exile);
        assert_eq!(
            e.state.active_exile_play_permissions.len(),
            usize::from(keep_adventure)
        );
    }
}

#[test]
fn jetsam_ends_cleanly_when_its_caster_leaves() {
    for paying in [false, true] {
        let mut e = game(339_115, &[0, 1, 2]);
        let opt = inject_graveyard_card(&mut e, 1, "opt");
        cast_jetsam(&mut e);
        if paying {
            let begin = begin_free_cast(&e, opt, 0, vec![]);
            apply(&mut e, 0, &begin);
            assert_eq!(zone(&e, opt), Zone::Stack);
        }
        apply(&mut e, 0, &concede());
        assert!(e.state.pending_resolution.is_none());
        assert!(e.state.pending_spell_cast.is_none());
        assert!(e.state.stack.is_empty());
        assert!(e.state.players[1].graveyard.contains(&opt));
        let actor = e.state.priority_player_id();
        apply(&mut e, actor, &pass());
    }
}
