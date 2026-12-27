//! CR 903.9b replacements for one frozen simultaneous owner-zone cohort.

use super::*;
use crate::state::{
    BattlefieldCohortMember, OwnerZoneDestination, PendingBattlefieldCohortMove,
    PendingBattlefieldCohortMoveStage, StackDeparture,
};

pub(super) enum CohortMoveProgress {
    Committed(Box<ParkedStackResolution>),
    Parked,
}

fn completion_result(
    stack: &ParkedStackResolution,
    completion: OperationResults,
) -> OperationResults {
    if stack.program().is_some() {
        // The parked run-level context is already stored on the stack and must remain separate
        // from this operation's own result, which most cohort moves do not have.
        completion
    } else {
        // Legacy effect lists publish the suspended operation's result on the parked stack when
        // the executor stamps the resume cursor. Preserve that generic result for the next effect.
        stack.previous_result().clone()
    }
}

impl OwnerZoneDestination {
    fn zone(self) -> Zone {
        match self {
            Self::Hand => Zone::Hand,
            Self::Library(_) => Zone::Library,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Hand => "hand",
            Self::Library(_) => "library",
        }
    }

    fn shuffles(self) -> bool {
        self == Self::Library(LibraryPlacement::Shuffle)
    }

    /// CR 401.4: the library edge whose same-owner cards that owner arranges privately when two
    /// or more of them are put there at the same time.
    fn arranged_placement(self) -> Option<LibraryPlacement> {
        match self {
            Self::Library(placement @ (LibraryPlacement::Top | LibraryPlacement::Bottom)) => {
                Some(placement)
            }
            _ => None,
        }
    }

    fn placement_choices(self) -> Option<[LibraryPlacement; 2]> {
        match self {
            Self::Library(LibraryPlacement::OwnerChoiceTopOrBottom) => {
                Some([LibraryPlacement::Top, LibraryPlacement::Bottom])
            }
            Self::Library(LibraryPlacement::OwnerChoiceSecondFromTopOrBottom) => {
                Some([LibraryPlacement::SecondFromTop, LibraryPlacement::Bottom])
            }
            _ => None,
        }
    }
}

pub(super) fn return_to_owners_hand(
    cx: &mut EffectCx<'_>,
    effect: SpellEffectKind,
) -> Result<EffectOutcome, EngineError> {
    let subjects = match effect {
        SpellEffectKind::ReturnAllToOwnersHand { kind } => {
            battlefield_objects_matching(cx.engine, &kind)
        }
        SpellEffectKind::ReturnToOwnersHand { subject } => {
            if matches!(subject, EffectSubject::Chosen(_)) {
                // One authored role may expand to optional slots for several opponents. Move
                // their legal incarnations in one cohort, including commander replacement choices.
                (0..cx.targets_by_role.len())
                    .flat_map(|role| cx.current_battlefield_targets(role))
                    .collect()
            } else if matches!(
                subject,
                EffectSubject::PreviousEffectObject | EffectSubject::PreviousEffectObjects
            ) {
                cx.resolve_battlefield_subjects(&subject)
            } else {
                resolve_zone_effect_subject(
                    cx.engine,
                    cx.top,
                    cx.targets,
                    cx.target_receipts,
                    cx.target_role_group_indices,
                    &subject,
                )
                .into_iter()
                .collect()
            }
        }
        _ => return Err(EngineError::Illegal("resolution dispatch mismatch")),
    };
    begin_battlefield_cohort_move(cx, subjects, OwnerZoneDestination::Hand, Vec::new())
}

/// Begin one simultaneous owner-zone instruction. Battlefield returns and Memory Jar's exact
/// Exile cohort use this same precommit choice transaction. Library-owner receipts are independent
/// of the moving cohort so a stale source can still name its owner's library under CR 701.24c;
/// live cohort owners are added automatically for library destinations.
pub(super) fn begin_battlefield_cohort_move(
    cx: &mut EffectCx<'_>,
    object_ids: Vec<ObjectId>,
    destination: OwnerZoneDestination,
    library_owners: Vec<PlayerId>,
) -> Result<EffectOutcome, EngineError> {
    begin_owner_zone_move(
        cx,
        object_ids,
        destination,
        library_owners,
        StackDeparture::Removed,
    )
}

/// The general owner-zone transaction. A Stack-origin member is a spell card leaving the stack
/// without resolving (Remand, Take It Back): it stays on the stack while its owner answers any
/// CR 903.9b commander choice, and leaves only as the batch commits, as `stack_departure` says.
pub(super) fn begin_owner_zone_move(
    cx: &mut EffectCx<'_>,
    object_ids: Vec<ObjectId>,
    destination: OwnerZoneDestination,
    library_owners: Vec<PlayerId>,
    stack_departure: StackDeparture,
) -> Result<EffectOutcome, EngineError> {
    let request = OwnerZoneMove {
        stack: cx.parked_stack(),
        completion: OperationResults::default(),
        spell_label: cx.spell_label.to_owned(),
        object_ids,
        destination,
        library_owners,
        stack_departure,
        battlefield_candidates: Vec::new(),
    };
    match start_owner_zone_move(cx.engine, request, cx.events)? {
        CohortMoveProgress::Committed(_) => Ok(EffectOutcome::Continue),
        CohortMoveProgress::Parked => Ok(EffectOutcome::Suspended),
    }
}

/// An owner-zone move whose controller may put one of `battlefield_candidates` onto the battlefield
/// instead, in the same event.
pub(super) fn begin_owner_zone_move_with_battlefield_choice(
    cx: &mut EffectCx<'_>,
    object_ids: Vec<ObjectId>,
    destination: OwnerZoneDestination,
    battlefield_candidates: Vec<ObjectId>,
) -> Result<EffectOutcome, EngineError> {
    let request = OwnerZoneMove {
        stack: cx.parked_stack(),
        completion: OperationResults::default(),
        spell_label: cx.spell_label.to_owned(),
        object_ids,
        destination,
        library_owners: Vec::new(),
        stack_departure: StackDeparture::Removed,
        battlefield_candidates,
    };
    match start_owner_zone_move(cx.engine, request, cx.events)? {
        CohortMoveProgress::Committed(_) => Ok(EffectOutcome::Continue),
        CohortMoveProgress::Parked => Ok(EffectOutcome::Suspended),
    }
}

/// One owner-zone move request, from a resolving instruction or from a parked one that has just
/// received its last answer.
pub(super) struct OwnerZoneMove {
    pub(super) stack: ParkedStackResolution,
    /// The instruction's own Program result, published when the batch commits after a choice.
    pub(super) completion: OperationResults,
    pub(super) spell_label: String,
    pub(super) object_ids: Vec<ObjectId>,
    pub(super) destination: OwnerZoneDestination,
    pub(super) library_owners: Vec<PlayerId>,
    pub(super) stack_departure: StackDeparture,
    pub(super) battlefield_candidates: Vec<ObjectId>,
}

impl GameEngine {
    /// Move the cards one parked choice selected to their owners' hands or libraries together,
    /// then resume it with the choice's own receipt.
    pub(in crate::engine) fn begin_chosen_cards_owner_zone_move(
        &mut self,
        stack: ParkedStackResolution,
        receipt: OperationResults,
        spell_label: String,
        object_ids: Vec<ObjectId>,
        destination: OwnerZoneDestination,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        let request = OwnerZoneMove {
            stack,
            completion: receipt.clone(),
            spell_label,
            object_ids,
            destination,
            library_owners: Vec::new(),
            stack_departure: StackDeparture::Removed,
            battlefield_candidates: Vec::new(),
        };
        match start_owner_zone_move(self, request, &mut events)? {
            CohortMoveProgress::Committed(stack) => {
                self.resume_parked_stack_with_completion(*stack, receipt, events)
            }
            CohortMoveProgress::Parked => {
                Ok(super::super::events::finish_with_events(self, events))
            }
        }
    }
}

pub(super) fn start_owner_zone_move(
    engine: &mut GameEngine,
    request: OwnerZoneMove,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<CohortMoveProgress, EngineError> {
    let OwnerZoneMove {
        stack,
        completion,
        spell_label,
        object_ids,
        destination,
        mut library_owners,
        stack_departure,
        battlefield_candidates,
    } = request;
    // Top and bottom cohorts are arranged by each owner under CR 401.4 before they commit. The
    // second-from-top and owner-choice placements still name one object per instruction.
    if matches!(destination, OwnerZoneDestination::Library(_))
        && !destination.shuffles()
        && destination.arranged_placement().is_none()
        && object_ids.len() > 1
    {
        return Err(EngineError::ProgramInvariant(
            "multiple second-from-top or owner-choice library moves have no ordering contract",
        ));
    }
    if !destination.shuffles() && !library_owners.is_empty() {
        return Err(EngineError::ProgramInvariant(
            "only a library cohort move may retain shuffle-owner receipts",
        ));
    }
    if destination.shuffles() {
        let mut seen_owners = HashSet::new();
        library_owners.retain(|owner| seen_owners.insert(*owner));
        for &owner in &library_owners {
            if engine.state.player_idx(owner).is_none() {
                return Err(EngineError::ProgramInvariant(
                    "library shuffle owner receipt has no player",
                ));
            }
        }
    }

    let mut seen = HashSet::new();
    let cohort = object_ids
        .into_iter()
        .map(|object_id| {
            if !seen.insert(object_id) {
                return Err(EngineError::ProgramInvariant(
                    "battlefield cohort move contains a duplicate physical object",
                ));
            }
            let object = engine
                .state
                .objects
                .get(&object_id)
                .ok_or(EngineError::Illegal("no battlefield cohort object"))?;
            if destination.shuffles() && !library_owners.contains(&object.owner) {
                library_owners.push(object.owner);
            }
            Ok(BattlefieldCohortMember {
                object_id,
                zone_change_generation: engine
                    .state
                    .zone_change_generation
                    .get(&object_id)
                    .copied()
                    .unwrap_or(0),
                owner: object.owner,
                origin: object.zone,
            })
        })
        .collect::<Result<Vec<_>, EngineError>>()?;

    if cohort.is_empty() && library_owners.is_empty() {
        return Ok(CohortMoveProgress::Committed(Box::new(stack)));
    }

    let mut groups = BTreeMap::<usize, (PlayerId, Vec<ObjectId>)>::new();
    for card in &cohort {
        let Some(owner_index) = engine.state.player_idx(card.owner) else {
            return Err(EngineError::ProgramInvariant(
                "battlefield cohort move has no live owner",
            ));
        };
        let player = &engine.state.players[owner_index];
        if player.has_lost
            || !player
                .declared_commander_object_ids
                .contains(&card.object_id)
        {
            continue;
        }
        groups
            .entry(engine.state.apnap_rank(card.owner))
            .or_insert_with(|| (card.owner, Vec::new()))
            .1
            .push(card.object_id);
    }
    let commander_groups = groups.into_values().collect::<Vec<_>>();
    let mut plan = PendingBattlefieldCohortMove {
        stack,
        spell_label,
        destination,
        library_owners,
        cohort,
        commander_groups,
        next_commander_group: 0,
        ordered_commanders: Vec::new(),
        next_commander_destination: 0,
        commander_destinations: Vec::new(),
        library_orders: Vec::new(),
        removed_cohort_ids: Vec::new(),
        stack_departure,
        battlefield_candidates,
        battlefield_card: None,
        stage: None,
        completion,
    };

    advance_cohort_move(engine, &mut plan, events)
}

fn ref_is_current(engine: &GameEngine, card: &BattlefieldCohortMember) -> bool {
    engine
        .state
        .zone_change_generation
        .get(&card.object_id)
        .copied()
        .unwrap_or(0)
        == card.zone_change_generation
        && engine
            .state
            .objects
            .get(&card.object_id)
            .is_some_and(|object| object.owner == card.owner && object.zone == card.origin)
        && (card.origin != Zone::Stack
            || engine
                .state
                .stack
                .iter()
                .any(|item| item.id == card.object_id))
}

fn cohort_is_current(engine: &GameEngine, cohort: &[BattlefieldCohortMember]) -> bool {
    let mut seen = HashSet::new();
    cohort
        .iter()
        .all(|card| seen.insert(card.object_id) && ref_is_current(engine, card))
}

fn publish_order_choice(
    engine: &mut GameEngine,
    mut plan: PendingBattlefieldCohortMove,
    owner: PlayerId,
    candidates: Vec<ObjectId>,
    events: &mut Vec<rv1::RuledEvent>,
) {
    let destination = plan.destination.label();
    let prompt = format!(
        "P{owner}: order your commanders before their simultaneous move to their owners' {destination}."
    );
    plan.stage = Some(PendingBattlefieldCohortMoveStage::OrderingCommanders {
        owner,
        candidates: candidates.clone(),
    });
    let (candidate_card_ids, candidate_names) = super::candidate_identities(engine, &candidates);
    let count = candidates.len() as u32;
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                deciding_player_id: owner,
                source_object_id: plan.stack.item.id,
                prompt_text: prompt.clone(),
                choice_kind: rv1::ChoiceKind::SimultaneousEntryOrder as i32,
                candidate_object_ids: candidates,
                candidate_card_ids,
                candidate_names,
                min: count,
                max: count,
                ordered: true,
                ..Default::default()
            },
        )),
    });
    events.push(super::super::events::ev_log_private(prompt.clone(), owner));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        owner,
        PendingResolutionPresentation {
            source_object_id: plan.stack.item.id,
            candidates: match &plan.stage {
                Some(PendingBattlefieldCohortMoveStage::OrderingCommanders {
                    candidates, ..
                }) => candidates.clone(),
                _ => unreachable!(),
            },
            min: count,
            max: count,
            ordered: true,
            unique_names: false,
            prompt,
            choice_kind: rv1::ChoiceKind::SimultaneousEntryOrder,
        },
        ResolutionContinuation::BattlefieldCohortMove {
            pending: Box::new(plan),
        },
    ));
}

/// Offer the public cards one of which may enter the battlefield instead of moving as the
/// instruction says. The controller may choose none.
fn publish_battlefield_card_choice(
    engine: &mut GameEngine,
    mut plan: PendingBattlefieldCohortMove,
    candidates: Vec<ObjectId>,
    events: &mut Vec<rv1::RuledEvent>,
) {
    let chooser = plan.stack.item.controller;
    let prompt = format!(
        "P{chooser}: you may put one of these cards onto the battlefield instead of into your {} ({}).",
        plan.destination.label(),
        plan.spell_label
    );
    plan.stage = Some(PendingBattlefieldCohortMoveStage::ChoosingBattlefieldCard {
        chooser,
        candidates: candidates.clone(),
    });
    let (candidate_card_ids, candidate_names) = super::candidate_identities(engine, &candidates);
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                deciding_player_id: chooser,
                source_object_id: plan.stack.item.id,
                prompt_text: prompt.clone(),
                choice_kind: rv1::ChoiceKind::GraveyardCards as i32,
                candidate_object_ids: candidates.clone(),
                candidate_card_ids,
                candidate_names,
                min: 0,
                max: 1,
                candidate_source_zones: vec![
                    rv1::ChoiceCandidateSourceZone::Graveyard as i32;
                    candidates.len()
                ],
                ..Default::default()
            },
        )),
    });
    events.push(super::super::events::ev_log(prompt.clone()));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        chooser,
        PendingResolutionPresentation {
            source_object_id: plan.stack.item.id,
            candidates,
            min: 0,
            max: 1,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind: rv1::ChoiceKind::GraveyardCards,
        },
        ResolutionContinuation::BattlefieldCohortMove {
            pending: Box::new(plan),
        },
    ));
}

/// Each owner's library-bound members, in APNAP order, after their CR 903.9b destinations.
fn library_bound_groups(
    engine: &GameEngine,
    cohort: &[BattlefieldCohortMember],
    commander_destinations: &[(ObjectId, Zone)],
) -> Vec<(PlayerId, Vec<ObjectId>)> {
    let mut groups = BTreeMap::<usize, (PlayerId, Vec<ObjectId>)>::new();
    for card in cohort {
        if commander_destinations.contains(&(card.object_id, Zone::Command)) {
            continue;
        }
        groups
            .entry(engine.state.apnap_rank(card.owner))
            .or_insert_with(|| (card.owner, Vec::new()))
            .1
            .push(card.object_id);
    }
    groups.into_values().collect()
}

/// CR 401.4: the next owner, in APNAP order, who has not yet arranged the two or more of their
/// cards going to the same edge of their library.
fn next_library_order_group(
    engine: &GameEngine,
    plan: &PendingBattlefieldCohortMove,
) -> Option<(PlayerId, Vec<ObjectId>)> {
    plan.destination.arranged_placement()?;
    library_bound_groups(engine, &plan.cohort, &plan.commander_destinations)
        .into_iter()
        .find(|(owner, members)| {
            members.len() > 1
                && !plan
                    .library_orders
                    .iter()
                    .any(|(ordered_owner, _)| ordered_owner == owner)
        })
}

/// Park the owner's private arrangement. The candidate snapshot and the answer use the
/// decider-only private card-order wire form, so no opponent learns the order (CR 401.4).
fn publish_library_order_choice(
    engine: &mut GameEngine,
    mut plan: PendingBattlefieldCohortMove,
    owner: PlayerId,
    candidates: Vec<ObjectId>,
    events: &mut Vec<rv1::RuledEvent>,
) {
    let edge = match plan.destination.arranged_placement() {
        Some(LibraryPlacement::Bottom) => "the bottom",
        _ => "the top",
    };
    let prompt = format!(
        "P{owner}: order the cards going on {edge} of your library, top card first (CR 401.4)."
    );
    plan.stage = Some(
        PendingBattlefieldCohortMoveStage::OrderingLibraryPlacement {
            owner,
            candidates: candidates.clone(),
        },
    );
    let (candidate_card_ids, candidate_names) = super::candidate_identities(engine, &candidates);
    let count = candidates.len() as u32;
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                deciding_player_id: owner,
                source_object_id: plan.stack.item.id,
                prompt_text: prompt.clone(),
                choice_kind: rv1::ChoiceKind::PrivateReplacement as i32,
                candidate_object_ids: candidates.clone(),
                candidate_card_ids,
                candidate_names,
                min: count,
                max: count,
                ordered: true,
                ..Default::default()
            },
        )),
    });
    events.push(super::super::events::ev_log_private(prompt.clone(), owner));
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        owner,
        PendingResolutionPresentation {
            source_object_id: plan.stack.item.id,
            candidates,
            min: count,
            max: count,
            ordered: true,
            unique_names: false,
            prompt,
            choice_kind: rv1::ChoiceKind::PrivateReplacement,
        },
        ResolutionContinuation::BattlefieldCohortMove {
            pending: Box::new(plan),
        },
    ));
}

/// A card leaving a hand for a library is never revealed. Prompts and logs that would name it, or
/// say what its owner did with it, go only to that owner.
fn leaves_hand_for_library(plan: &PendingBattlefieldCohortMove, object_id: ObjectId) -> bool {
    plan.destination.zone() == Zone::Library
        && plan
            .cohort
            .iter()
            .any(|card| card.object_id == object_id && card.origin == Zone::Hand)
}

fn publish_destination_choice(
    engine: &mut GameEngine,
    plan: PendingBattlefieldCohortMove,
    owner: PlayerId,
    object_id: ObjectId,
    events: &mut Vec<rv1::RuledEvent>,
) {
    let label = object_display_name(&engine.state, engine.registry, object_id);
    let destination = plan.destination.label();
    let prompt = format!(
        "P{owner}: put {label} into the command zone instead of their {destination} (CR 903.9b)?"
    );
    let ordinary_label = if plan.destination.zone() == Zone::Library {
        "Library"
    } else {
        "Hand"
    };
    publish_branch_choice(
        engine,
        plan,
        owner,
        PendingBattlefieldCohortMoveStage::ChoosingCommanderDestination { owner, object_id },
        prompt,
        ["Command zone", ordinary_label],
        events,
    );
}

fn publish_library_placement_choice(
    engine: &mut GameEngine,
    plan: PendingBattlefieldCohortMove,
    owner: PlayerId,
    object_id: ObjectId,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<(), EngineError> {
    let choices = plan
        .destination
        .placement_choices()
        .ok_or(EngineError::ProgramInvariant(
            "library placement offer has no owner-choice destination",
        ))?;
    let (position, label) = if choices[0] == LibraryPlacement::SecondFromTop {
        ("second from the top", "Second from top")
    } else {
        ("the top", "Top")
    };
    let name = object_display_name(&engine.state, engine.registry, object_id);
    let prompt =
        format!("P{owner}: put {name} on {position} or the bottom of its owner's library.");
    publish_branch_choice(
        engine,
        plan,
        owner,
        PendingBattlefieldCohortMoveStage::ChoosingLibraryPlacement { owner, object_id },
        prompt,
        [label, "Bottom"],
        events,
    );
    Ok(())
}

fn publish_branch_choice(
    engine: &mut GameEngine,
    mut plan: PendingBattlefieldCohortMove,
    owner: PlayerId,
    stage: PendingBattlefieldCohortMoveStage,
    prompt: String,
    labels: [&str; 2],
    events: &mut Vec<rv1::RuledEvent>,
) {
    let private = match &stage {
        PendingBattlefieldCohortMoveStage::ChoosingCommanderDestination { object_id, .. } => {
            leaves_hand_for_library(&plan, *object_id)
        }
        _ => false,
    };
    plan.stage = Some(stage);
    let branches = labels
        .into_iter()
        .enumerate()
        .map(|(branch_index, label)| rv1::ResolutionBranchOption {
            branch_index: branch_index as u32,
            label: label.into(),
            selectable: true,
            ..Default::default()
        })
        .collect();
    events.push(rv1::RuledEvent {
        ev: Some(rv1::ruled_event::Ev::ResolutionChoiceRequired(
            rv1::ResolutionChoiceRequired {
                resolution_prompt_id: 0,
                deciding_player_id: owner,
                source_object_id: plan.stack.item.id,
                prompt_text: prompt.clone(),
                choice_kind: rv1::ChoiceKind::ResolutionBranch as i32,
                resolution_branches: branches,
                min: 1,
                max: 1,
                ..Default::default()
            },
        )),
    });
    events.push(if private {
        super::super::events::ev_log_private(prompt.clone(), owner)
    } else {
        super::super::events::ev_log(prompt.clone())
    });
    engine.state.pending_resolution = Some(PendingResolution::new_choice(
        owner,
        PendingResolutionPresentation {
            source_object_id: plan.stack.item.id,
            candidates: Vec::new(),
            min: 1,
            max: 1,
            ordered: false,
            unique_names: false,
            prompt,
            choice_kind: rv1::ChoiceKind::ResolutionBranch,
        },
        ResolutionContinuation::BattlefieldCohortMove {
            pending: Box::new(plan),
        },
    ));
}

fn advance_cohort_move(
    engine: &mut GameEngine,
    plan: &mut PendingBattlefieldCohortMove,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<CohortMoveProgress, EngineError> {
    if !cohort_is_current(engine, &plan.cohort) {
        return Err(EngineError::ProgramInvariant(
            "battlefield cohort move changed before its choice or move batch",
        ));
    }
    plan.stage = None;
    if !plan.battlefield_candidates.is_empty() {
        let candidates = std::mem::take(&mut plan.battlefield_candidates);
        publish_battlefield_card_choice(engine, plan.clone(), candidates, events);
        return Ok(CohortMoveProgress::Parked);
    }
    loop {
        while plan
            .ordered_commanders
            .get(plan.next_commander_destination)
            .is_some_and(|(_, object_id)| plan.removed_cohort_ids.contains(object_id))
        {
            plan.next_commander_destination += 1;
        }

        let Some((owner, candidates)) = plan.commander_groups.get(plan.next_commander_group) else {
            break;
        };
        if candidates.is_empty() {
            plan.next_commander_group += 1;
            continue;
        }

        let ordered_count = plan
            .ordered_commanders
            .iter()
            .filter(|(ordered_owner, _)| ordered_owner == owner)
            .count();
        if ordered_count == 0 {
            if candidates.len() == 1 {
                plan.ordered_commanders.push((*owner, candidates[0]));
            } else {
                publish_order_choice(engine, plan.clone(), *owner, candidates.clone(), events);
                return Ok(CohortMoveProgress::Parked);
            }
        } else if ordered_count != candidates.len() {
            return Err(EngineError::ProgramInvariant(
                "commander return order does not cover the active owner's complete group",
            ));
        }

        if let Some((ordered_owner, object_id)) = plan
            .ordered_commanders
            .get(plan.next_commander_destination)
            .copied()
        {
            if ordered_owner == *owner {
                let Some(card) = plan.cohort.iter().find(|card| card.object_id == object_id) else {
                    if plan.removed_cohort_ids.contains(&object_id) {
                        plan.next_commander_destination += 1;
                        continue;
                    }
                    return Err(EngineError::ProgramInvariant(
                        "commander return choice lost its exact cohort member",
                    ));
                };
                if card.owner != *owner {
                    return Err(EngineError::ProgramInvariant(
                        "commander return order changed its card owner",
                    ));
                }
                let owner_is_live = engine
                    .state
                    .player_idx(*owner)
                    .is_some_and(|index| !engine.state.players[index].has_lost);
                let declared = engine.state.player_idx(*owner).is_some_and(|index| {
                    engine.state.players[index]
                        .declared_commander_object_ids
                        .contains(&object_id)
                });
                if !owner_is_live || !declared {
                    return Err(EngineError::ProgramInvariant(
                        "live owner lost a declared commander during return replacement",
                    ));
                }
                publish_destination_choice(engine, plan.clone(), *owner, object_id, events);
                return Ok(CohortMoveProgress::Parked);
            }
        }

        // Finish this owner's order and all of their individual CR 903.9b choices before
        // showing any choice to the next APNAP owner.
        plan.next_commander_group += 1;
    }

    if let Some((_, object_id)) = plan
        .ordered_commanders
        .get(plan.next_commander_destination)
        .copied()
    {
        if !plan.removed_cohort_ids.contains(&object_id) {
            return Err(EngineError::ProgramInvariant(
                "battlefield cohort move has an unprocessed owner group",
            ));
        }
    }
    if plan.destination.placement_choices().is_some() {
        if let Some(card) = plan.cohort.first().filter(|card| {
            !plan
                .commander_destinations
                .contains(&(card.object_id, Zone::Command))
        }) {
            publish_library_placement_choice(
                engine,
                plan.clone(),
                card.owner,
                card.object_id,
                events,
            )?;
            return Ok(CohortMoveProgress::Parked);
        }
    }
    if let Some((owner, candidates)) = next_library_order_group(engine, plan) {
        publish_library_order_choice(engine, plan.clone(), owner, candidates, events);
        return Ok(CohortMoveProgress::Parked);
    }
    if let Some(card) = plan.battlefield_card {
        return commit_with_battlefield_card(engine, plan, card, events);
    }
    commit_owner_zone_cohort(
        engine,
        events,
        OwnerZoneCommit {
            cohort: &plan.cohort,
            destination: plan.destination,
            commander_destinations: &plan.commander_destinations,
            library_orders: &plan.library_orders,
            library_owners: &plan.library_owners,
            spell_label: &plan.spell_label,
            stack_departure: plan.stack_departure,
        },
    )?;
    Ok(CohortMoveProgress::Committed(Box::new(plan.stack.clone())))
}

/// The chosen card enters the battlefield and the rest of the cohort moves in one event. Entry
/// choices such as copying or a counter order may park the batch before anything moves.
fn commit_with_battlefield_card(
    engine: &mut GameEngine,
    plan: &PendingBattlefieldCohortMove,
    card: BattlefieldCohortMember,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<CohortMoveProgress, EngineError> {
    if !ref_is_current(engine, &card) {
        return Err(EngineError::ProgramInvariant(
            "the card chosen for the battlefield changed before its move",
        ));
    }
    let moves = plan
        .cohort
        .iter()
        .map(|member| {
            let zone = plan
                .commander_destinations
                .iter()
                .find_map(|(object_id, zone)| (*object_id == member.object_id).then_some(*zone))
                .unwrap_or(plan.destination.zone());
            (*member, zone)
        })
        .collect();
    let entry = BattlefieldEntryEvent {
        deciding_player: card.owner,
        ..BattlefieldEntryEvent::new(
            card.object_id,
            plan.stack.item.controller,
            engine.player_life_snapshot(),
        )
    };
    Ok(
        match engine.begin_zone_entry_batch(
            plan.stack.clone(),
            vec![entry],
            card.origin,
            &plan.spell_label,
            Some(crate::state::ZoneEntryCompletion::OwnerZoneMoves { moves }),
            events,
        )? {
            Some(stack) => CohortMoveProgress::Committed(Box::new(stack)),
            None => CohortMoveProgress::Parked,
        },
    )
}

/// The settled inputs of one owner-zone move batch.
pub(super) struct OwnerZoneCommit<'a> {
    pub(super) cohort: &'a [BattlefieldCohortMember],
    pub(super) destination: OwnerZoneDestination,
    /// Exact CR 903.9b destinations chosen before the batch.
    pub(super) commander_destinations: &'a [(ObjectId, Zone)],
    /// CR 401.4 top-first arrangements; required for every owner with two or more cards going to
    /// the top or bottom of their library.
    pub(super) library_orders: &'a [(PlayerId, Vec<ObjectId>)],
    pub(super) library_owners: &'a [PlayerId],
    pub(super) spell_label: &'a str,
    pub(super) stack_departure: StackDeparture,
}

/// Commit only after all destination/position choices have completed. Chaos Warp reuses this
/// exact movement boundary while retaining its own coupled reveal/entry continuation.
pub(super) fn commit_owner_zone_cohort(
    engine: &mut GameEngine,
    events: &mut Vec<rv1::RuledEvent>,
    commit: OwnerZoneCommit<'_>,
) -> Result<(), EngineError> {
    let OwnerZoneCommit {
        cohort,
        destination,
        commander_destinations,
        library_orders,
        library_owners,
        spell_label,
        stack_departure,
    } = commit;
    if !cohort_is_current(engine, cohort) {
        return Err(EngineError::ProgramInvariant(
            "owner-zone cohort changed before commitment",
        ));
    }
    // A spell card leaves the stack as part of this same move (CR 400.7): retire its stack item
    // and bookkeeping first, so the batch moves only the card object.
    for card in cohort.iter().filter(|card| card.origin == Zone::Stack) {
        let name = object_display_name(&engine.state, engine.registry, card.object_id);
        super::stack_ops::detach_stack_item(engine, card.object_id).ok_or(
            EngineError::ProgramInvariant("a Stack-origin cohort member has no stack item"),
        )?;
        if stack_departure == StackDeparture::Countered {
            events.push(rv1::RuledEvent {
                ev: Some(rv1::ruled_event::Ev::StackObjectCountered(
                    rv1::StackObjectCountered {
                        object_id: card.object_id,
                    },
                )),
            });
            events.push(super::super::events::ev_log(format!(
                "{spell_label} counters {name}"
            )));
        }
    }
    let command_destinations = commander_destinations
        .iter()
        .copied()
        .collect::<HashMap<_, _>>();
    let planned = cohort
        .iter()
        .map(|card| {
            let target_zone = command_destinations
                .get(&card.object_id)
                .copied()
                .unwrap_or(destination.zone());
            let label = object_display_name(&engine.state, engine.registry, card.object_id);
            (card, target_zone, label)
        })
        .collect::<Vec<_>>();
    if destination.placement_choices().is_some()
        && planned.iter().any(|(_, zone, _)| *zone == Zone::Library)
    {
        return Err(EngineError::ProgramInvariant(
            "library position must be chosen before movement",
        ));
    }
    // CR 401.4: every owner putting two or more cards on one library edge has arranged exactly
    // those cards. The arrangement is applied after the batch and never published.
    let library_groups = if destination.arranged_placement().is_some() {
        library_bound_groups(engine, cohort, commander_destinations)
    } else {
        Vec::new()
    };
    for (owner, order) in library_orders {
        let matches_group = library_groups
            .iter()
            .find(|(group_owner, _)| group_owner == owner)
            .is_some_and(|(_, members)| {
                members.len() == order.len() && members.iter().all(|member| order.contains(member))
            });
        if !matches_group {
            return Err(EngineError::ProgramInvariant(
                "library arrangement does not match its owner's moving cards",
            ));
        }
    }
    let arranged_groups = library_groups
        .iter()
        .filter(|(_, members)| members.len() > 1)
        .collect::<Vec<_>>();
    if arranged_groups.iter().any(|(owner, _)| {
        !library_orders
            .iter()
            .any(|(ordered_owner, _)| ordered_owner == owner)
    }) {
        return Err(EngineError::ProgramInvariant(
            "library arrangement must be chosen before movement",
        ));
    }
    let moves = planned
        .iter()
        .map(|(card, zone, _)| (card.object_id, *zone, None))
        .collect::<Vec<_>>();
    if !moves.is_empty() {
        let receipts = engine.commit_observed_zone_move_batch(&moves, events)?;
        if receipts.len() != planned.len()
            || planned.iter().any(|(card, zone, _)| {
                !receipts.iter().any(|receipt| {
                    receipt.object_id == card.object_id
                        && receipt.owner == card.owner
                        && receipt.origin == card.origin
                        && receipt.before_zone_change_generation == card.zone_change_generation
                        && receipt.destination == *zone
                        && receipt.destination_generation == card.zone_change_generation + 1
                })
            })
        {
            return Err(EngineError::ProgramInvariant(
                "battlefield cohort move did not produce every exact incarnation receipt",
            ));
        }
        let mut hidden_hand_cards = BTreeMap::<PlayerId, usize>::new();
        for (card, zone, _) in &planned {
            if *zone == Zone::Library && card.origin == Zone::Hand {
                *hidden_hand_cards.entry(card.owner).or_default() += 1;
            }
        }
        for (owner, count) in hidden_hand_cards {
            events.push(super::super::events::ev_log(format!(
                "P{owner} puts {count} card{} from their hand into their library.",
                if count == 1 { "" } else { "s" }
            )));
        }
        for (card, zone, label) in planned {
            let (proto_destination, message) = match zone {
                Zone::Command => (
                    rv1::permanent_moved::Destination::Command,
                    Some(format!(
                        "P{} puts {label} into the command zone instead of their {}.",
                        card.owner,
                        destination.label()
                    )),
                ),
                Zone::Hand => (
                    rv1::permanent_moved::Destination::Hand,
                    Some(format!("{spell_label} returns {label} to its owner's hand")),
                ),
                Zone::Library => {
                    let owner_index = engine
                        .state
                        .player_idx(card.owner)
                        .ok_or(EngineError::UnknownPlayer(card.owner))?;
                    let library = &mut engine.state.players[owner_index].library;
                    let position = match destination {
                        OwnerZoneDestination::Library(LibraryPlacement::Top) => {
                            library.retain(|id| *id != card.object_id);
                            library.push_front(card.object_id);
                            "on top of"
                        }
                        OwnerZoneDestination::Library(LibraryPlacement::SecondFromTop) => {
                            library.retain(|id| *id != card.object_id);
                            library.insert(usize::min(1, library.len()), card.object_id);
                            "second from the top of"
                        }
                        OwnerZoneDestination::Library(LibraryPlacement::Bottom) => {
                            "on the bottom of"
                        }
                        OwnerZoneDestination::Library(LibraryPlacement::Shuffle) => "into",
                        _ => {
                            return Err(EngineError::ProgramInvariant(
                                "unresolved library position at commitment",
                            ))
                        }
                    };
                    let arranged = arranged_groups
                        .iter()
                        .any(|(owner, _)| *owner == card.owner);
                    (
                        rv1::permanent_moved::Destination::Library,
                        // An arranged group is announced once below, without its order.
                        // A card from a hand stays hidden; its owner's count is logged below.
                        (!arranged && card.origin != Zone::Hand).then(|| {
                            format!("{spell_label} puts {label} {position} its owner's library.")
                        }),
                    )
                }
                _ => {
                    return Err(EngineError::ProgramInvariant(
                        "owner-zone cohort has an unsupported destination",
                    ))
                }
            };
            events.push(permanent_moved_event(
                &engine.state,
                card.object_id,
                card.owner,
                proto_destination,
            ));
            if let Some(message) = message {
                events.push(super::super::events::ev_log(message));
            }
        }
        for (owner, members) in arranged_groups {
            let order = library_orders
                .iter()
                .find_map(|(ordered_owner, order)| (ordered_owner == owner).then_some(order))
                .ok_or(EngineError::ProgramInvariant(
                    "library arrangement disappeared during movement",
                ))?;
            let owner_index = engine
                .state
                .player_idx(*owner)
                .ok_or(EngineError::UnknownPlayer(*owner))?;
            let library = &mut engine.state.players[owner_index].library;
            library.retain(|id| !order.contains(id));
            let edge = if destination.arranged_placement() == Some(LibraryPlacement::Bottom) {
                library.extend(order.iter().copied());
                "on the bottom of"
            } else {
                for id in order.iter().rev() {
                    library.push_front(*id);
                }
                "on top of"
            };
            // Names follow the public cohort order, which is independent of the arrangement.
            let names = members
                .iter()
                .map(|id| object_display_name(&engine.state, engine.registry, *id))
                .collect::<Vec<_>>()
                .join(", ");
            events.push(super::super::events::ev_log(format!(
                "{spell_label} puts {names} {edge} P{owner}'s library in an order P{owner} chose."
            )));
        }
    }
    if destination.shuffles() {
        let shuffle_owners = engine
            .state
            .players
            .iter()
            .filter(|player| !player.has_lost && library_owners.contains(&player.id))
            .map(|player| player.id)
            .collect::<Vec<_>>();
        for owner in shuffle_owners {
            crate::engine::shuffle_player_library_for_current_command(&mut engine.state, owner);
            events.push(super::super::events::ev_log(format!(
                "P{owner} shuffles their library."
            )));
        }
    }
    Ok(())
}

impl GameEngine {
    pub(in crate::engine) fn finish_battlefield_cohort_move_order(
        &mut self,
        pending: PendingResolution,
        chosen: &[ObjectId],
    ) -> Result<RuledEventBatch, EngineError> {
        let backup = pending.clone();
        let mut plan = match &pending.continuation {
            ResolutionContinuation::BattlefieldCohortMove { pending } => pending.as_ref().clone(),
            _ => unreachable!("battlefield cohort move order continuation"),
        };
        if let Some(PendingBattlefieldCohortMoveStage::OrderingLibraryPlacement {
            owner,
            candidates,
        }) = plan.stage.clone()
        {
            let complete_permutation = chosen.len() == candidates.len()
                && candidates
                    .iter()
                    .all(|object_id| chosen.contains(object_id));
            if owner != pending.deciding_player
                || candidates != pending.presentation.candidates
                || !complete_permutation
                || !cohort_is_current(self, &plan.cohort)
                || next_library_order_group(self, &plan) != Some((owner, candidates))
            {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "library arrangement is stale or invalid",
                ));
            }
            plan.library_orders.push((owner, chosen.to_vec()));
            plan.stage = None;
            let names = chosen
                .iter()
                .map(|object_id| object_display_name(&self.state, self.registry, *object_id))
                .collect::<Vec<_>>();
            let events = vec![super::super::events::ev_log_private(
                format!(
                    "P{owner} arranges their library cards, top first: {}.",
                    names.join(", ")
                ),
                owner,
            )];
            return self.continue_owner_zone_move(plan, backup, events);
        }
        if let Some(PendingBattlefieldCohortMoveStage::ChoosingBattlefieldCard {
            chooser,
            candidates,
        }) = plan.stage.clone()
        {
            if chooser != pending.deciding_player
                || chosen.len() > 1
                || chosen
                    .iter()
                    .any(|object_id| !candidates.contains(object_id))
                || !cohort_is_current(self, &plan.cohort)
            {
                self.state.pending_resolution = Some(pending);
                return Err(EngineError::Illegal(
                    "the choice of a card for the battlefield is stale or invalid",
                ));
            }
            if let Some(&object_id) = chosen.first() {
                let index = plan
                    .cohort
                    .iter()
                    .position(|card| card.object_id == object_id)
                    .ok_or(EngineError::ProgramInvariant(
                        "the card chosen for the battlefield is not in its cohort",
                    ))?;
                plan.battlefield_card = Some(plan.cohort.remove(index));
                // CR 903.9b replaces only a move to a hand or library.
                for (_, commanders) in &mut plan.commander_groups {
                    commanders.retain(|id| *id != object_id);
                }
            }
            return self.continue_owner_zone_move(plan, backup, Vec::new());
        }
        let Some(PendingBattlefieldCohortMoveStage::OrderingCommanders { owner, candidates }) =
            plan.stage.clone()
        else {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "battlefield cohort move is not waiting for a commander order",
            ));
        };
        if owner != pending.deciding_player
            || candidates != pending.presentation.candidates
            || chosen.len() != candidates.len()
            || chosen
                .iter()
                .any(|object_id| !candidates.contains(object_id))
            || !cohort_is_current(self, &plan.cohort)
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "battlefield cohort move commander order is stale or invalid",
            ));
        }
        let group = plan
            .commander_groups
            .get(plan.next_commander_group)
            .filter(|(group_owner, ids)| *group_owner == owner && ids == &candidates);
        if group.is_none() {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::ProgramInvariant(
                "battlefield cohort move order does not match its APNAP owner group",
            ));
        }
        plan.ordered_commanders
            .extend(chosen.iter().copied().map(|object_id| (owner, object_id)));
        plan.stage = None;
        let ordered_names = chosen
            .iter()
            .map(|object_id| object_display_name(&self.state, self.registry, *object_id))
            .collect::<Vec<_>>();
        let message = format!(
            "P{owner} orders their simultaneous commander returns: {}.",
            ordered_names.join(", ")
        );
        let private = chosen
            .iter()
            .any(|object_id| leaves_hand_for_library(&plan, *object_id));
        let events = vec![if private {
            super::super::events::ev_log_private(message, owner)
        } else {
            super::super::events::ev_log(message)
        }];
        self.continue_owner_zone_move(plan, backup, events)
    }

    /// Advance an answered owner-zone plan to its next choice or its commit, restoring the
    /// answered prompt if advancing fails.
    fn continue_owner_zone_move(
        &mut self,
        mut plan: PendingBattlefieldCohortMove,
        backup: PendingResolution,
        mut events: Vec<rv1::RuledEvent>,
    ) -> Result<RuledEventBatch, EngineError> {
        match advance_cohort_move(self, &mut plan, &mut events) {
            Ok(CohortMoveProgress::Parked) => {
                Ok(super::super::events::finish_with_events(self, events))
            }
            Ok(CohortMoveProgress::Committed(stack)) => {
                let result = completion_result(&stack, plan.completion);
                self.resume_parked_stack_with_completion(*stack, result, events)
            }
            Err(error) => {
                self.state.pending_resolution = Some(backup);
                Err(error)
            }
        }
    }

    pub(in crate::engine) fn finish_battlefield_cohort_move_branch(
        &mut self,
        pending: PendingResolution,
        answer: &rv1::SubmitResolutionChoice,
        decision: rv1::ResolutionChoiceDecision,
    ) -> Result<RuledEventBatch, EngineError> {
        let backup = pending.clone();
        let mut plan = match &pending.continuation {
            ResolutionContinuation::BattlefieldCohortMove { pending } => pending.as_ref().clone(),
            _ => unreachable!("battlefield cohort move branch continuation"),
        };
        let stage = plan.stage.clone();
        let branch_member = match &stage {
            Some(PendingBattlefieldCohortMoveStage::ChoosingCommanderDestination {
                owner,
                object_id,
            })
            | Some(PendingBattlefieldCohortMoveStage::ChoosingLibraryPlacement {
                owner,
                object_id,
            }) => Some((*owner, *object_id)),
            _ => None,
        };
        let clean = answer.chosen_object_ids.is_empty()
            && answer.chosen_player_ids.is_empty()
            && answer.cast_spell.is_none()
            && answer.chosen_combat_defender.is_none()
            && answer.payment.is_none()
            && answer.restricted_mana.is_empty()
            && answer.spell_cast_announcement.is_none();
        if !clean
            || decision != rv1::ResolutionChoiceDecision::SelectBranch
            || answer.selected_branch_index > 1
            || !cohort_is_current(self, &plan.cohort)
            || !branch_member.is_some_and(|(owner, object_id)| {
                owner == pending.deciding_player
                    && plan
                        .cohort
                        .iter()
                        .any(|card| card.owner == owner && card.object_id == object_id)
            })
        {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::Illegal(
                "owner-zone cohort answer is stale or invalid",
            ));
        }
        let (owner, object_id) = branch_member.expect("validated owner-zone branch member");
        let mut events = Vec::new();
        match stage {
            Some(PendingBattlefieldCohortMoveStage::ChoosingCommanderDestination { .. }) => {
                if plan.ordered_commanders.get(plan.next_commander_destination)
                    != Some(&(owner, object_id))
                {
                    self.state.pending_resolution = Some(pending);
                    return Err(EngineError::Illegal(
                        "commander destination is not the current cohort choice",
                    ));
                }
                let target_zone = if answer.selected_branch_index == 0 {
                    Zone::Command
                } else {
                    plan.destination.zone()
                };
                plan.commander_destinations.push((object_id, target_zone));
                plan.next_commander_destination += 1;
                let message = format!(
                    "P{owner} chooses {} for their commander.",
                    if target_zone == Zone::Command {
                        "the command zone"
                    } else if target_zone == Zone::Library {
                        "their library"
                    } else {
                        "their hand"
                    }
                );
                events.push(
                    if target_zone == Zone::Library && leaves_hand_for_library(&plan, object_id) {
                        super::super::events::ev_log_private(message, owner)
                    } else {
                        super::super::events::ev_log(message)
                    },
                );
            }
            Some(PendingBattlefieldCohortMoveStage::ChoosingLibraryPlacement { .. }) => {
                let Some(choices) = plan.destination.placement_choices() else {
                    self.state.pending_resolution = Some(pending);
                    return Err(EngineError::Illegal(
                        "owner-zone cohort has no library position choice",
                    ));
                };
                if plan.cohort.len() != 1
                    || plan
                        .commander_destinations
                        .contains(&(object_id, Zone::Command))
                {
                    self.state.pending_resolution = Some(pending);
                    return Err(EngineError::Illegal(
                        "library position choice no longer matches its moving object",
                    ));
                }
                plan.destination =
                    OwnerZoneDestination::Library(choices[answer.selected_branch_index as usize]);
            }
            _ => unreachable!("validated owner-zone branch stage"),
        }
        plan.stage = None;
        match advance_cohort_move(self, &mut plan, &mut events) {
            Ok(CohortMoveProgress::Parked) => {
                Ok(super::super::events::finish_with_events(self, events))
            }
            Ok(CohortMoveProgress::Committed(stack)) => {
                let result = completion_result(&stack, plan.completion);
                self.resume_parked_stack_with_completion(*stack, result, events)
            }
            Err(error) => {
                self.state.pending_resolution = Some(backup);
                Err(error)
            }
        }
    }

    /// Remove exact objects that leave under either CR 800.4a cleanup category. A borrowed
    /// permanent whose control reverted remains the same generation and stays in the cohort.
    pub(in crate::engine) fn refresh_battlefield_cohort_move_departure(
        &mut self,
        departed_objects: &HashSet<ObjectId>,
        stranded_objects: &HashSet<ObjectId>,
        events: &mut Vec<rv1::RuledEvent>,
    ) -> Result<(), EngineError> {
        let Some(pending) = self.state.pending_resolution.take() else {
            return Ok(());
        };
        let ResolutionContinuation::BattlefieldCohortMove { pending: boxed } =
            &pending.continuation
        else {
            self.state.pending_resolution = Some(pending);
            return Ok(());
        };
        let mut plan = boxed.as_ref().clone();
        let old_stage = plan.stage.clone().ok_or(EngineError::ProgramInvariant(
            "parked battlefield cohort move has no active choice stage",
        ))?;
        let mut removed_objects = departed_objects.clone();
        removed_objects.extend(stranded_objects.iter().copied());
        plan.battlefield_card = plan
            .battlefield_card
            .filter(|card| !removed_objects.contains(&card.object_id));
        let before = plan.cohort.len();
        let removed_refs = plan
            .cohort
            .iter()
            .filter(|card| removed_objects.contains(&card.object_id))
            .map(|card| card.object_id)
            .collect::<Vec<_>>();
        plan.cohort
            .retain(|card| !removed_objects.contains(&card.object_id));
        for object_id in removed_refs {
            if !plan.removed_cohort_ids.contains(&object_id) {
                plan.removed_cohort_ids.push(object_id);
            }
        }
        if plan.cohort.len() != before {
            for (_, candidates) in &mut plan.commander_groups {
                candidates.retain(|object_id| !removed_objects.contains(object_id));
            }
            for (_, order) in &mut plan.library_orders {
                order.retain(|object_id| !removed_objects.contains(object_id));
            }
            plan.library_orders.retain(|(_, order)| !order.is_empty());
        }
        if !cohort_is_current(self, &plan.cohort) {
            self.state.pending_resolution = Some(pending);
            return Err(EngineError::ProgramInvariant(
                "surviving battlefield cohort move changed during departure cleanup",
            ));
        }
        plan.stage = match old_stage {
            PendingBattlefieldCohortMoveStage::OrderingCommanders { owner, candidates } => {
                let updated = candidates
                    .into_iter()
                    .filter(|object_id| plan.cohort.iter().any(|card| card.object_id == *object_id))
                    .collect::<Vec<_>>();
                let group = plan
                    .commander_groups
                    .get(plan.next_commander_group)
                    .map(|(_, candidates)| candidates.clone())
                    .unwrap_or_default();
                // A singleton no longer needs an order prompt. Let advance_cohort_move
                // automatically order it and publish the owner's destination choice.
                if updated == group && updated.len() > 1 {
                    Some(PendingBattlefieldCohortMoveStage::OrderingCommanders {
                        owner,
                        candidates: updated,
                    })
                } else {
                    None
                }
            }
            PendingBattlefieldCohortMoveStage::ChoosingCommanderDestination {
                owner,
                object_id,
            } if plan.cohort.iter().any(|card| card.object_id == object_id) => Some(
                PendingBattlefieldCohortMoveStage::ChoosingCommanderDestination {
                    owner,
                    object_id,
                },
            ),
            PendingBattlefieldCohortMoveStage::ChoosingLibraryPlacement { owner, object_id }
                if plan
                    .cohort
                    .iter()
                    .any(|card| card.object_id == object_id && card.owner == owner) =>
            {
                Some(
                    PendingBattlefieldCohortMoveStage::ChoosingLibraryPlacement {
                        owner,
                        object_id,
                    },
                )
            }
            PendingBattlefieldCohortMoveStage::ChoosingCommanderDestination { .. }
            | PendingBattlefieldCohortMoveStage::ChoosingLibraryPlacement { .. } => None,
            // Offer the surviving candidates again; the commit no longer names a departed card.
            PendingBattlefieldCohortMoveStage::ChoosingBattlefieldCard { candidates, .. } => {
                plan.battlefield_candidates = candidates
                    .into_iter()
                    .filter(|object_id| plan.cohort.iter().any(|card| card.object_id == *object_id))
                    .collect();
                None
            }
            // advance_cohort_move recomputes the owner's surviving group: it reprompts for two or
            // more cards and otherwise continues to the next owner or the commit.
            PendingBattlefieldCohortMoveStage::OrderingLibraryPlacement { .. } => None,
        };
        let mut refresh_events = Vec::new();
        let completion = plan.completion.clone();
        let progress = if plan.stage.is_some() {
            republish_current_choice(self, plan, &mut refresh_events)?;
            CohortMoveProgress::Parked
        } else {
            advance_cohort_move(self, &mut plan, &mut refresh_events)?
        };
        match progress {
            CohortMoveProgress::Parked => events.extend(refresh_events),
            CohortMoveProgress::Committed(stack) => {
                let result = completion_result(&stack, completion);
                let completed =
                    self.resume_parked_stack_with_completion(*stack, result, refresh_events)?;
                events.extend(completed.events);
            }
        }
        Ok(())
    }
}

fn republish_current_choice(
    engine: &mut GameEngine,
    plan: PendingBattlefieldCohortMove,
    events: &mut Vec<rv1::RuledEvent>,
) -> Result<(), EngineError> {
    match plan.stage.clone() {
        Some(PendingBattlefieldCohortMoveStage::OrderingCommanders { owner, candidates }) => {
            if !cohort_is_current(engine, &plan.cohort)
                || candidates.len() < 2
                || candidates
                    .iter()
                    .any(|object_id| !plan.cohort.iter().any(|card| card.object_id == *object_id))
            {
                return Err(EngineError::ProgramInvariant(
                    "battlefield cohort move order became stale during departure refresh",
                ));
            }
            publish_order_choice(engine, plan, owner, candidates, events);
        }
        Some(PendingBattlefieldCohortMoveStage::ChoosingCommanderDestination {
            owner,
            object_id,
        }) => {
            if !cohort_is_current(engine, &plan.cohort)
                || !plan
                    .ordered_commanders
                    .get(plan.next_commander_destination)
                    .is_some_and(|(expected_owner, expected_id)| {
                        *expected_owner == owner && *expected_id == object_id
                    })
            {
                return Err(EngineError::ProgramInvariant(
                    "battlefield cohort move destination became stale during departure refresh",
                ));
            }
            publish_destination_choice(engine, plan, owner, object_id, events);
        }
        Some(PendingBattlefieldCohortMoveStage::ChoosingLibraryPlacement { owner, object_id }) => {
            if !cohort_is_current(engine, &plan.cohort)
                || plan.cohort.len() != 1
                || plan.cohort[0].object_id != object_id
                || plan.cohort[0].owner != owner
                || plan
                    .commander_destinations
                    .contains(&(object_id, Zone::Command))
            {
                return Err(EngineError::ProgramInvariant(
                    "library position choice changed during departure refresh",
                ));
            }
            publish_library_placement_choice(engine, plan, owner, object_id, events)?;
        }
        Some(PendingBattlefieldCohortMoveStage::OrderingLibraryPlacement { owner, candidates }) => {
            if !cohort_is_current(engine, &plan.cohort)
                || next_library_order_group(engine, &plan) != Some((owner, candidates.clone()))
            {
                return Err(EngineError::ProgramInvariant(
                    "library arrangement changed during departure refresh",
                ));
            }
            publish_library_order_choice(engine, plan, owner, candidates, events);
        }
        Some(PendingBattlefieldCohortMoveStage::ChoosingBattlefieldCard { .. }) | None => {
            return Err(EngineError::ProgramInvariant(
                "battlefield cohort move cannot republish an advancing plan",
            ));
        }
    }
    Ok(())
}
