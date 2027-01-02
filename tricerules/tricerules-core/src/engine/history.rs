use super::*;
use crate::state::{AttackedPlayerFact, TurnPhase, TurnRecord};
use tricerules_card_model::primitives::AttackWindow;

/// Shared public-cohort matcher. The caller supplies the characteristic layer appropriate to
/// its consumer, so layer-7 static counts never recursively evaluate layer 7. Only the relations
/// (controllers, source exclusion, outer disjunction) are evaluated here; every descriptive
/// predicate is the shared object matcher's.
pub(super) fn battlefield_permanent_matches(
    state: &GameState,
    registry: &'static CardRegistry,
    filter: &BattlefieldPermanentFilter,
    oid: ObjectId,
    c: &Characteristics,
    context: ConditionContext<'_>,
) -> bool {
    relative_player_set_contains(state, filter.controllers, context.controller, c.controller)
        && !battlefield_source_is_excluded(state, filter.exclude_source, oid, context)
        && super::characteristics::permanent_matches_target_scope(
            state,
            registry,
            &filter.matching,
            context.controller,
            None,
            oid,
            c,
        )
        && filter.any_of.as_ref().is_none_or(|branches| {
            branches.iter().any(|branch| {
                battlefield_permanent_matches(state, registry, branch, oid, c, context)
            })
        })
}

/// "Another": exclude only the exact source object generation that created the condition.
fn battlefield_source_is_excluded(
    state: &GameState,
    exclude_source: bool,
    oid: ObjectId,
    context: ConditionContext<'_>,
) -> bool {
    exclude_source
        && oid == context.source_object_id
        && state.zone_change_generation.get(&oid).copied().unwrap_or(0)
            == context.source_zone_change
}

fn battlefield_creature_matches(
    state: &GameState,
    registry: &'static CardRegistry,
    filter: &tricerules_card_model::BattlefieldCreatureCountFilter,
    oid: ObjectId,
    c: &Characteristics,
    context: ConditionContext<'_>,
) -> bool {
    let controller_matches = match filter.controllers {
        // The players this stack object targets, any number of them.
        RelativePlayerSet::TargetedPlayer { group_index, .. } => {
            context.stack_item.is_some_and(|item| {
                item.targets.iter().any(|target| {
                    target.group_index == group_index
                        && target.object_id == c.controller as ObjectId
                })
            })
        }
        players => relative_player_set_contains(state, players, context.controller, c.controller),
    };
    controller_matches
        && !battlefield_source_is_excluded(state, filter.exclude_source, oid, context)
        && c.is_creature()
        && super::characteristics::permanent_matches_target_scope(
            state,
            registry,
            &filter.matching,
            context.controller,
            None,
            oid,
            c,
        )
}

pub(super) fn battlefield_quantity_value(
    state: &GameState,
    registry: &'static CardRegistry,
    expression: &CountExpression,
    context: ConditionContext<'_>,
    characteristics: impl Fn(ObjectId) -> Option<Characteristics>,
) -> Option<i64> {
    let CountExpression::BattlefieldCreatures { filter } = expression else {
        return None;
    };
    let count = state
        .players
        .iter()
        .flat_map(|player| player.battlefield.iter().copied())
        .filter_map(|oid| characteristics(oid).map(|c| (oid, c)))
        .filter(|(oid, c)| battlefield_creature_matches(state, registry, filter, *oid, c, context))
        .count();
    Some(count.try_into().unwrap_or(i64::MAX))
}

/// How [`cohort_value`] reads each member. Each consumer supplies its own layer view, so a static
/// count never recursively evaluates the layers it feeds.
pub(super) struct CohortReaders<B, G> {
    pub(super) battlefield: B,
    /// Characteristics through layer 5 of a card in a graveyard.
    pub(super) graveyard: G,
}

/// Readers for a count made outside the layer pipeline: `battlefield`, and each graveyard card's
/// derived characteristics.
fn live_cohort_readers<'a, B>(
    state: &'a GameState,
    registry: &'static CardRegistry,
    battlefield: B,
) -> CohortReaders<B, impl Fn(ObjectId) -> Option<Characteristics> + 'a> {
    CohortReaders {
        battlefield,
        graveyard: move |oid| {
            super::card_predicates::zone_card_characteristics_through_layer_5(state, registry, oid)
        },
    }
}

/// Reduce a public [`Cohort`] to one number (#548), reading its members through `readers`.
/// Graveyard members have their derived characteristics ([`graveyard_cohort_members`]): a split
/// card or Room has both halves (CR 709.4, 202.3d) and a `*` power or toughness comes from its
/// characteristic-defining ability (CR 604.3). A union reduces every member together.
///
/// `observed_object` is the trigger event's exact object generation (CR 603.4), which a
/// [`Cohort::BattlefieldExcept`] member leaves out. `None` when a member needs it and it is
/// unbound: a count of "other" permanents has no value without the one it excludes.
pub(super) fn cohort_value(
    state: &GameState,
    registry: &'static CardRegistry,
    cohort: &Cohort,
    aggregate: CohortAggregate,
    context: ConditionContext<'_>,
    observed_object: Option<TriggerObjectRef>,
    readers: CohortReaders<
        impl Fn(ObjectId) -> Option<Characteristics>,
        impl Fn(ObjectId) -> Option<Characteristics>,
    >,
) -> Option<i64> {
    let battlefield_members = |filter, except: Option<TriggerObjectRef>| {
        state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .filter(move |oid| {
                except.is_none_or(|except| {
                    *oid != except.object_id
                        || state.zone_change_generation.get(oid).copied().unwrap_or(0)
                            != except.zone_change_generation
                })
            })
            .filter_map(|oid| (readers.battlefield)(oid).map(|c| (oid, c)))
            .filter(move |(oid, c)| {
                battlefield_permanent_matches(state, registry, filter, *oid, c, context)
            })
            .collect::<Vec<_>>()
    };
    let mut members = Vec::new();
    for zone in cohort.zones() {
        match zone {
            Cohort::Battlefield(filter) => members.extend(battlefield_members(filter, None)),
            Cohort::BattlefieldExcept {
                filter,
                except: tricerules_card_model::CohortExcludedObject::ObservedObject,
            } => members.extend(battlefield_members(filter, Some(observed_object?))),
            Cohort::Graveyard { owners, filter } => members.extend(graveyard_cohort_members(
                state,
                registry,
                *owners,
                filter.as_ref(),
                aggregate,
                context,
                &readers.graveyard,
            )),
            // Validation keeps unions flat.
            Cohort::Union(_) => {}
        }
    }
    Some(aggregate_members(state, aggregate, members))
}

/// Reduce a cohort's members, each with the characteristics its zone's reader gave. Counts are
/// public and clamped to `u32`. A sum or greatest value stays signed until the consumer's final
/// amount (CR 107.1b clamps the result of the whole calculation, not each step); an empty cohort's
/// greatest value is 0. A member without the read characteristic contributes nothing.
fn aggregate_members(
    state: &GameState,
    aggregate: CohortAggregate,
    members: impl IntoIterator<Item = (ObjectId, Characteristics)>,
) -> i64 {
    // CR 122.1: counters are on the object, not among its characteristics.
    if let CohortAggregate::CounterSum(kind) = aggregate {
        return members
            .into_iter()
            .filter_map(|(oid, _)| state.objects.get(&oid))
            .map(|object| i64::from(object.counter_count(kind)))
            .fold(0_i64, i64::saturating_add);
    }
    let members = members.into_iter().map(|(_, c)| c);
    let value = |c: &Characteristics, characteristic| match characteristic {
        tricerules_card_model::ObjectCharacteristic::Power => c.signed_power(),
        tricerules_card_model::ObjectCharacteristic::Toughness => c.signed_toughness(),
        tricerules_card_model::ObjectCharacteristic::ManaValue => Some(i64::from(c.mana_value)),
    };
    match aggregate {
        CohortAggregate::Count => i64::from(clamp_public_count(members.count())),
        CohortAggregate::DistinctNames => i64::from(clamp_public_count(
            members
                .filter_map(|c| c.primary_name().map(str::to_string))
                .collect::<HashSet<_>>()
                .len(),
        )),
        CohortAggregate::DistinctCardTypes => i64::from(clamp_public_count(
            members
                .flat_map(|c| {
                    tricerules_card_model::CARD_TYPES
                        .into_iter()
                        .filter(move |card_type| c.has_type(card_type))
                })
                .collect::<HashSet<_>>()
                .len(),
        )),
        CohortAggregate::DistinctPermanentTypes => i64::from(clamp_public_count(
            members
                .flat_map(|c| {
                    PermanentTypeFilter::ALL
                        .into_iter()
                        .filter(move |kind| c.has_type(kind.as_str()))
                })
                .collect::<HashSet<_>>()
                .len(),
        )),
        CohortAggregate::DistinctColors => i64::from(clamp_public_count(
            members.flat_map(|c| c.colors).collect::<HashSet<_>>().len(),
        )),
        CohortAggregate::CounterSum(_) => unreachable!("reduced from the objects above"),
        CohortAggregate::Sum(characteristic) => members
            .filter_map(|c| value(&c, characteristic))
            .fold(0_i64, i64::saturating_add),
        CohortAggregate::Distinct(characteristic) => i64::from(clamp_public_count(
            members
                .filter_map(|c| value(&c, characteristic))
                .collect::<HashSet<_>>()
                .len(),
        )),
        CohortAggregate::Maximum(characteristic) => members
            .filter_map(|c| value(&c, characteristic))
            .max()
            .unwrap_or(0),
    }
}

/// Commit an already authorized life change. Star Charter and Flamecache Gecko need actual
/// gains/losses, including damage and payments, rather than the net change or emitted UI events.
/// Callers own prevention/prohibition and transaction validation; trigger dispatch never records
/// this again. Initialization does not pass through this boundary (CR 119.2-119.4).
pub(super) fn commit_life_change(state: &mut GameState, player_idx: usize, delta: i32) {
    if delta == 0 {
        return;
    }
    let player = &mut state.players[player_idx];
    player.life += delta;
    let player_id = player.id;
    let record = state.turn_history.current.player_mut(player_id);
    let total = if delta > 0 {
        &mut record.life_gained
    } else {
        &mut record.life_lost
    };
    *total = total.saturating_add(u64::from(delta.unsigned_abs()));
    if delta < 0 {
        super::speed::observe_life_loss(state, player_id);
    }
}

/// Fallible life-gain/damage boundary. Preflight both counters before either mutation; command
/// rejection restores earlier instructions through the life-numeric checkpoint.
pub(super) fn commit_life_change_checked(
    state: &mut GameState,
    player_idx: usize,
    delta: i32,
) -> Result<(), EngineError> {
    if delta == 0 {
        return Ok(());
    }
    let player = &state.players[player_idx];
    let new_total = player
        .life
        .checked_add(delta)
        .ok_or(EngineError::LifeNumericRange("life total"))?;
    let player_id = player.id;
    let record = state.turn_history.current.player(player_id);
    let prior = if delta > 0 {
        record.life_gained
    } else {
        record.life_lost
    };
    let history = prior
        .checked_add(u64::from(delta.unsigned_abs()))
        .ok_or(EngineError::LifeNumericRange("life history"))?;
    state.players[player_idx].life = new_total;
    let record = state.turn_history.current.player_mut(player_id);
    if delta > 0 {
        record.life_gained = history;
    } else {
        record.life_lost = history;
        super::speed::observe_life_loss(state, player_id);
    }
    Ok(())
}

pub(super) fn clamp_public_count(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Shared by live conditions and static characteristics; never re-query the departed object.
pub(super) fn permanent_history_count<'a>(
    state: &GameState,
    facts: impl IntoIterator<Item = &'a crate::state::ObjectHistoryFact>,
    players: RelativePlayerSet,
    permanent_type: Option<PermanentTypeFilter>,
    controller: PlayerId,
) -> u32 {
    clamp_public_count(
        facts
            .into_iter()
            .filter(|fact| {
                relative_player_set_contains(state, players, controller, fact.player)
                    && permanent_type
                        .is_none_or(|kind| fact.types.iter().any(|t| t == kind.as_str()))
            })
            .count(),
    )
}

/// Snapshot after replacement handling using the printed destination-zone card, not its
/// former animation, copied values, face-down status, or Adventure spell face (CR 700.11).
pub(super) fn graveyard_entry_fact(
    state: &GameState,
    registry: &'static CardRegistry,
    oid: ObjectId,
    origin: Zone,
) -> Option<crate::state::GraveyardEntryFact> {
    let object = state.objects.get(&oid)?;
    if object.zone != Zone::Graveyard || !state.is_card_object(oid) {
        return None;
    }
    Some(crate::state::GraveyardEntryFact {
        card: crate::state::ObjectHistoryFact {
            object_id: oid,
            zone_change_generation: state.zone_change_generation.get(&oid).copied().unwrap_or(0),
            player: object.owner,
            types: registry
                .get(&object.card_id)?
                .card_types_outside_stack()
                .into_iter()
                .map(str::to_owned)
                .collect(),
        },
        origin,
    })
}

/// CR 103.4 / 119.1: how far `player`'s life total is above their starting life total; negative
/// below it, and 0 for a player who has left the game.
pub(super) fn life_above_starting_total(state: &GameState, player: PlayerId) -> i64 {
    state
        .players
        .iter()
        .find(|candidate| candidate.id == player && !candidate.has_lost)
        .map_or(0, |candidate| {
            i64::from(candidate.life) - i64::from(state.starting_life)
        })
}

/// Whether a spell cast from `zone` satisfies an authored cast-origin predicate.
pub(super) fn cast_origin_matches(origin: SpellCastOrigin, zone: Zone) -> bool {
    matches!(
        (origin, zone),
        (SpellCastOrigin::Hand, Zone::Hand)
            | (SpellCastOrigin::Graveyard, Zone::Graveyard)
            | (SpellCastOrigin::Exile, Zone::Exile)
            | (SpellCastOrigin::Library, Zone::Library)
            | (SpellCastOrigin::Command, Zone::Command)
    )
}

/// Whether a committed cast matches `filter`, read by `reference` ("you" in the filter).
pub(super) fn spell_cast_matches(
    state: &GameState,
    filter: &SpellCastFilter,
    fact: &crate::state::SpellCastFact,
    reference: PlayerId,
) -> bool {
    // CR 607.2d: an unbound link has no recorded choice, so nothing has the chosen quality.
    filter.source_chosen_quality.is_none()
        // Only the trigger's own source can answer this; see `bind_mana_producer`.
        && !filter.mana_from_source
        && filter
            .card_type
            .is_none_or(|kind| fact.matched_card_types.contains(&kind))
        && filter
            .is_color
            .is_none_or(|color| fact.colors.contains(&color))
        && (!filter.is_multicolored
            || fact
                .colors
                .first()
                .is_some_and(|first| fact.colors.iter().any(|color| color != first)))
        && filter
            .targeted_permanent_type
            .is_none_or(|kind| fact.targeted_permanent_types.contains(&kind))
        && filter.targets_only.as_ref().is_none_or(|sole| {
            fact.sole_target.as_ref().is_some_and(|target| {
                relative_player_set_contains(state, sole.controllers, reference, target.controller)
                    && permanent_event_fact_matches(
                        state,
                        &sole.matching,
                        target,
                        // Validation keeps source-reading fields out of this filter.
                        ConditionContext {
                            controller: reference,
                            source_object_id: 0,
                            source_zone_change: 0,
                            resolving_spell_id: None,
                            stack_item: None,
                            previous_effect_result: None,
                        },
                    )
            })
        })
        && filter.required_subtypes.iter().all(|subtype| {
            fact.types.contains(subtype)
                || (fact.all_creature_types && tricerules_card_model::is_creature_type(subtype))
        })
        && filter
            .min_mana_value
            .is_none_or(|min| fact.mana_value >= min)
        && filter
            .max_mana_value
            .is_none_or(|max| fact.mana_value <= max)
        && filter
            .mana_value_parity
            .is_none_or(|parity| parity.matches(fact.mana_value))
        && filter
            .origin
            .is_none_or(|origin| cast_origin_matches(origin, fact.origin))
        && filter.any_of.as_ref().is_none_or(|branches| {
            branches
                .iter()
                .any(|branch| spell_cast_matches(state, branch, fact, reference))
        })
}

/// One count per committed occurrence, not per matching OR branch or live stack object.
pub(super) fn spell_cast_count(
    state: &GameState,
    players: ConditionPlayerSet,
    filter: &SpellCastFilter,
    controller: PlayerId,
    item: Option<&StackItem>,
    exclude_source: bool,
) -> u32 {
    spell_cast_count_in_record(
        state,
        &state.turn_history.current,
        players,
        filter,
        controller,
        item,
        exclude_source,
    )
}

pub(super) fn spell_cast_count_in_record(
    state: &GameState,
    record: &TurnRecord,
    players: ConditionPlayerSet,
    filter: &SpellCastFilter,
    controller: PlayerId,
    item: Option<&StackItem>,
    exclude_source: bool,
) -> u32 {
    let chosen = selected_condition_player(
        players,
        item.map(|item| item.targets.as_slice()),
        item.and_then(|item| item.trigger_context.affected_player),
    );
    let excluded = exclude_source
        .then(|| item.and_then(|item| item.cast_occurrence))
        .flatten();
    clamp_public_count(
        record
            .spell_casts
            .iter()
            .filter(|fact| {
                let selected = match players {
                    ConditionPlayerSet::Relative(set) => {
                        relative_player_set_contains(state, set, controller, fact.caster)
                    }
                    _ => chosen == Some(fact.caster),
                };
                selected
                    && excluded != Some(fact.occurrence)
                    && spell_cast_matches(state, filter, fact, controller)
            })
            .count(),
    )
}

/// Largest single selected player's committed casts in one record. A cast counts only when its
/// caster is selected and the spell filter matches, so the filter narrows each player's count
/// rather than being applied after players are combined.
fn max_player_spell_cast_count_in_record(
    state: &GameState,
    record: &TurnRecord,
    players: RelativePlayerSet,
    filter: &SpellCastFilter,
    controller: PlayerId,
) -> u32 {
    let mut per_caster: BTreeMap<PlayerId, usize> = BTreeMap::new();
    for fact in record.spell_casts.iter().filter(|fact| {
        relative_player_set_contains(state, players, controller, fact.caster)
            && spell_cast_matches(state, filter, fact, controller)
    }) {
        *per_caster.entry(fact.caster).or_default() += 1;
    }
    clamp_public_count(per_caster.values().copied().max().unwrap_or(0))
}

/// Last-turn spell count for a `SpellsCastLastTurn` condition under its explicit aggregate.
/// `Sum` keeps the aggregate counter fast path for the unfiltered all-players case; `Maximum`
/// reads per-caster facts.
pub(super) fn spells_cast_last_turn_count(
    state: &GameState,
    players: RelativePlayerSet,
    filter: &SpellCastFilter,
    aggregate: PlayerCountAggregate,
    controller: PlayerId,
) -> u32 {
    let record = &state.turn_history.previous;
    match aggregate {
        PlayerCountAggregate::Sum
            if players == RelativePlayerSet::All && *filter == SpellCastFilter::default() =>
        {
            record.spells_cast
        }
        PlayerCountAggregate::Sum => spell_cast_count_in_record(
            state,
            record,
            ConditionPlayerSet::Relative(players),
            filter,
            controller,
            None,
            false,
        ),
        PlayerCountAggregate::Maximum => {
            max_player_spell_cast_count_in_record(state, record, players, filter, controller)
        }
    }
}

fn selected_condition_player(
    players: ConditionPlayerSet,
    targets: Option<&[StackTarget]>,
    affected_player: Option<PlayerId>,
) -> Option<PlayerId> {
    match players {
        ConditionPlayerSet::Relative(_) => None,
        ConditionPlayerSet::AffectedPlayer => affected_player,
        ConditionPlayerSet::ChosenTarget {
            group_index,
            target_index,
        } => {
            let target = targets?
                .iter()
                .filter(|target| target.group_index == group_index)
                .nth(target_index as usize)?;
            // Unspecified presentation kinds may still identify an authoritative player,
            // but explicit object kinds and generation-bound objects never do.
            if !matches!(
                rv1::TargetRefKind::try_from(target.kind),
                Ok(rv1::TargetRefKind::Player | rv1::TargetRefKind::Unspecified)
            ) || target.zone_change_generation.is_some()
            {
                return None;
            }
            PlayerId::try_from(target.object_id).ok()
        }
    }
}

/// Read only the current count of one bound player's hand, without a `spell` still being cast from
/// it (CR 601.2a). An unbound selection fails closed.
fn selected_hand_size(
    state: &GameState,
    players: ConditionPlayerSet,
    controller: PlayerId,
    targets: Option<&[StackTarget]>,
    affected_player: Option<PlayerId>,
    spell: Option<ObjectId>,
) -> Option<u32> {
    let selected = match players {
        ConditionPlayerSet::Relative(RelativePlayerSet::Controller) => Some(controller),
        ConditionPlayerSet::Relative(_) => None,
        _ => selected_condition_player(players, targets, affected_player),
    }?;
    state
        .players
        .iter()
        .find(|player| player.id == selected && !player.has_lost)
        .map(|player| {
            clamp_public_count(
                player
                    .hand
                    .iter()
                    .filter(|card| Some(**card) != spell)
                    .count(),
            )
        })
}

/// Quantify `holds` over the selected players still in the game (CR 102.2-102.3, 800.4a).
/// Each player is checked on their own; an empty selection is false for both quantifiers.
pub(super) fn for_players_holds(
    state: &GameState,
    players: ConditionPlayerSet,
    quantifier: PlayerQuantifier,
    controller: PlayerId,
    targets: Option<&[StackTarget]>,
    affected_player: Option<PlayerId>,
    holds: impl FnMut(&PlayerState) -> bool,
) -> bool {
    let chosen = selected_condition_player(players, targets, affected_player);
    let mut selected = state
        .players
        .iter()
        .filter(|player| {
            !player.has_lost
                && match players {
                    ConditionPlayerSet::Relative(set) => {
                        relative_player_set_contains(state, set, controller, player.id)
                    }
                    ConditionPlayerSet::ChosenTarget { .. }
                    | ConditionPlayerSet::AffectedPlayer => chosen == Some(player.id),
                }
        })
        .peekable();
    if selected.peek().is_none() {
        return false;
    }
    match quantifier {
        PlayerQuantifier::Any => selected.any(holds),
        PlayerQuantifier::All => selected.all(holds),
    }
}

/// One player's fact for [`GameCondition::ForPlayers`]. `comparison_value` supplies the current
/// metric value for an in-game player, or `None` when the caller cannot evaluate it.
pub(super) fn player_predicate_holds(
    state: &GameState,
    predicate: PlayerPredicate,
    player: &PlayerState,
    controller: PlayerId,
    comparison_value: impl Fn(PlayerId, PlayerComparisonMetric) -> Option<i64>,
) -> bool {
    let record = state.turn_history.current.player(player.id);
    match predicate {
        PlayerPredicate::HasEnduringStory => player.has_enduring_story,
        PlayerPredicate::HasMaxSpeed => player.has_max_speed(),
        PlayerPredicate::LacksMaxSpeed => !player.has_max_speed(),
        PlayerPredicate::AttackedThisTurn => record.attacked,
        PlayerPredicate::PermanentLeftBattlefieldThisTurn => state
            .turn_history
            .current
            .permanent_left_battlefield(player.id),
        PlayerPredicate::BentAllElementsThisTurn => record.bends == [true; 4],
        PlayerPredicate::LifeChangedThisTurn { change } => match change {
            LifeChangeKind::Gain => record.life_gained > 0,
            LifeChangeKind::Loss => record.life_lost > 0,
            LifeChangeKind::Either => record.life_gained > 0 || record.life_lost > 0,
        },
        PlayerPredicate::HasMoreThanController { metric } => comparison_value(controller, metric)
            .zip(comparison_value(player.id, metric))
            .is_some_and(|(reference, value)| value > reference),
        PlayerPredicate::HasFewerThanController { metric } => comparison_value(controller, metric)
            .zip(comparison_value(player.id, metric))
            .is_some_and(|(reference, value)| value < reference),
        PlayerPredicate::HasMost { metric } => {
            holds_extreme_value(state, player, metric, &comparison_value, |value, other| {
                other > value
            })
        }
        PlayerPredicate::HasFewest { metric } => {
            holds_extreme_value(state, player, metric, &comparison_value, |value, other| {
                other < value
            })
        }
    }
}

/// Whether no other player still in the game `beats` this player's value; ties qualify. A player
/// whose own value cannot be read never qualifies.
fn holds_extreme_value(
    state: &GameState,
    player: &PlayerState,
    metric: PlayerComparisonMetric,
    comparison_value: &impl Fn(PlayerId, PlayerComparisonMetric) -> Option<i64>,
    beats: impl Fn(i64, i64) -> bool,
) -> bool {
    let Some(value) = comparison_value(player.id, metric) else {
        return false;
    };
    state
        .players
        .iter()
        .filter(|other| !other.has_lost)
        .filter_map(|other| comparison_value(other.id, metric))
        .all(|other| !beats(value, other))
}

/// Selected players still in the game for whom `holds` is true, each checked on their own
/// (CR 102.2-102.3, 800.4a). [`CountExpression::PlayersMatching`] counts what
/// [`for_players_holds`] quantifies.
pub(super) fn matching_player_count(
    state: &GameState,
    players: RelativePlayerSet,
    reference: PlayerId,
    mut holds: impl FnMut(&PlayerState) -> bool,
) -> u32 {
    let count = state
        .players
        .iter()
        .filter(|player| !player.has_lost)
        .filter(|player| relative_player_set_contains(state, players, reference, player.id))
        .filter(|player| holds(player))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

pub(super) fn relative_player_set_contains(
    state: &GameState,
    set: RelativePlayerSet,
    reference: PlayerId,
    candidate: PlayerId,
) -> bool {
    match set {
        RelativePlayerSet::Controller => candidate == reference,
        RelativePlayerSet::Opponents => state.are_opponents(candidate, reference),
        RelativePlayerSet::All => true,
        RelativePlayerSet::TargetedPlayer { .. } => false,
    }
}

/// Players in `set` relative to `reference` who are still in the game. CR 102.2-102.3 define
/// opponents; under CR 800.4 a player who has left the game is no longer counted.
pub(super) fn live_player_count(
    state: &GameState,
    set: RelativePlayerSet,
    reference: PlayerId,
) -> u32 {
    let count = state
        .players
        .iter()
        .filter(|player| !player.has_lost)
        .filter(|player| relative_player_set_contains(state, set, reference, player.id))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Committed crimes by the selected players this turn, kept after the crime's stack object left.
pub(super) fn crimes_committed_count(
    state: &GameState,
    players: RelativePlayerSet,
    reference: PlayerId,
) -> u32 {
    state
        .players
        .iter()
        .filter(|player| relative_player_set_contains(state, players, reference, player.id))
        .fold(0u32, |total, player| {
            total.saturating_add(
                state
                    .turn_history
                    .current
                    .player(player.id)
                    .crimes_committed,
            )
        })
}

/// Permanent facts from this turn's entries or departures whose event-time controller and
/// characteristics match.
pub(super) fn permanent_facts_count(
    state: &GameState,
    facts: &[TurnObjectFact],
    controllers: RelativePlayerSet,
    filter: &PermanentEventFilter,
    context: ConditionContext<'_>,
) -> u32 {
    clamp_public_count(
        facts
            .iter()
            .filter(|fact| {
                relative_player_set_contains(
                    state,
                    controllers,
                    context.controller,
                    fact.controller,
                ) && permanent_event_fact_matches(state, filter, fact, context)
            })
            .count(),
    )
}

/// Distinct creatures tapped this turn to pay the source incarnation's `keyword` cost, each
/// matched as it was when it was tapped (CR 702.122b, 702.171c).
pub(super) fn tapped_for_source_keyword_count(
    state: &GameState,
    keyword: tricerules_card_model::ActivatedKeyword,
    filter: &PermanentEventFilter,
    context: ConditionContext<'_>,
) -> u32 {
    let source = (context.source_object_id, context.source_zone_change);
    clamp_public_count(
        state
            .turn_history
            .current
            .keyword_cost_taps
            .iter()
            .filter(|fact| {
                fact.keyword == keyword
                    && (
                        fact.permanent.object_id,
                        fact.permanent.zone_change_generation,
                    ) == source
                    && permanent_event_fact_matches(state, filter, &fact.tapped, context)
            })
            .map(|fact| (fact.tapped.object_id, fact.tapped.zone_change_generation))
            .collect::<HashSet<_>>()
            .len(),
    )
}

/// Public unlocked door designations on battlefield Rooms the selected players control; a fully
/// unlocked Room contributes two.
pub(super) fn unlocked_room_door_count(
    state: &GameState,
    controllers: RelativePlayerSet,
    reference: PlayerId,
) -> u32 {
    clamp_public_count(
        state
            .room_states
            .iter()
            .filter_map(|(object_id, room)| {
                let object = state.objects.get(object_id)?;
                (object.zone == Zone::Battlefield
                    && relative_player_set_contains(
                        state,
                        controllers,
                        reference,
                        object.controller,
                    ))
                .then_some(
                    room.unlocked
                        .into_iter()
                        .filter(|unlocked| *unlocked)
                        .count(),
                )
            })
            .sum::<usize>(),
    )
}

/// CR 800.4a: a player who has left the game no longer has a life total that is compared.
pub(super) fn live_player_life_aggregate(
    state: &GameState,
    players: RelativePlayerSet,
    aggregate: PlayerLifeAggregate,
    reference: PlayerId,
) -> Option<i32> {
    player_life_aggregate_value(state, players, aggregate, reference, |player_id| {
        state
            .players
            .iter()
            .find(|player| player.id == player_id && !player.has_lost)
            .map(|player| player.life)
    })
}

pub(super) fn player_life_aggregate_value(
    state: &GameState,
    players: RelativePlayerSet,
    aggregate: PlayerLifeAggregate,
    reference: PlayerId,
    mut life_of: impl FnMut(PlayerId) -> Option<i32>,
) -> Option<i32> {
    let values = state
        .players
        .iter()
        .filter(|player| relative_player_set_contains(state, players, reference, player.id))
        .filter_map(|player| life_of(player.id));
    match aggregate {
        PlayerLifeAggregate::Minimum => values.min(),
        PlayerLifeAggregate::Maximum => values.max(),
    }
}

/// The cards in the selected owners' graveyards matching `filter`, with their derived
/// characteristics in the graveyard. A resolving spell is never its own graveyard member.
///
/// Membership, counts, names and card types read each card `through_layer_5`; only an aggregate of
/// power or toughness evaluates the whole pipeline, CDAs included. So a power/toughness-defining
/// ability that counts its owner's graveyard terminates while its card is in that graveyard
/// (CR 604.3, 613.8), and registry validation keeps a CDA from reading graveyard power or
/// toughness (`LayeredReads::validate_for`), which would make the two readings circular.
fn graveyard_cohort_members<'a>(
    state: &'a GameState,
    registry: &'static CardRegistry,
    owners: RelativePlayerSet,
    filter: Option<&'a ZoneCardFilter>,
    aggregate: CohortAggregate,
    context: ConditionContext<'_>,
    through_layer_5: &'a impl Fn(ObjectId) -> Option<Characteristics>,
) -> impl Iterator<Item = (ObjectId, Characteristics)> + 'a {
    let controller = context.controller;
    let resolving_spell_id = context.resolving_spell_id;
    let reads_power_or_toughness = aggregate.reads_power_or_toughness();
    state
        .players
        .iter()
        .filter(move |player| relative_player_set_contains(state, owners, controller, player.id))
        .flat_map(|player| player.graveyard.iter().copied())
        .filter(move |oid| Some(*oid) != resolving_spell_id)
        .filter(|oid| {
            state
                .objects
                .get(oid)
                .is_some_and(|object| object.zone == Zone::Graveyard)
        })
        .filter_map(move |oid| {
            let early = through_layer_5(oid)?;
            if let Some(filter) = filter {
                let definition = registry.get(&state.objects.get(&oid)?.card_id)?;
                if !super::card_predicates::zone_card_filter_matches(filter, &early, definition) {
                    return None;
                }
            }
            let characteristics = if reads_power_or_toughness {
                super::card_predicates::zone_card_characteristics(state, registry, oid)?
            } else {
                early
            };
            Some((oid, characteristics))
        })
}

/// How many times this battlefield incarnation was declared as an attacker this turn.
pub(super) fn times_attacked_this_turn(state: &GameState, object_id: ObjectId) -> usize {
    let generation = state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    state
        .turn_history
        .current
        .declared_attackers
        .iter()
        .filter(|fact| (fact.object_id, fact.zone_change_generation) == (object_id, generation))
        .count()
}

/// How many creatures block one exact battlefield incarnation: zero once that incarnation has left
/// combat or the battlefield.
pub(super) fn creatures_blocking_count(
    state: &GameState,
    object_id: ObjectId,
    generation: u64,
) -> i64 {
    let current = state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    state
        .combat
        .as_ref()
        .filter(|_| current == generation)
        .map_or(0, |combat| combat.blockers_of(object_id).len() as i64)
}

/// The distinct players `controller` attacked in `window`, including any who have since left.
pub(super) fn opponents_attacked_count(
    state: &GameState,
    window: AttackWindow,
    controller: PlayerId,
) -> u32 {
    let current_combat = state
        .phase_schedule
        .ordinal_of_current(state.current_phase());
    clamp_public_count(
        state
            .turn_history
            .current
            .attacked_players
            .iter()
            .filter(|fact| {
                fact.attacking_player == controller
                    && match window {
                        AttackWindow::ThisTurn => true,
                        AttackWindow::ThisCombat => {
                            state.current_phase() == TurnPhase::Combat
                                && Some(fact.combat_phase) == current_combat
                        }
                    }
            })
            .map(|fact| fact.attacked_player)
            .collect::<HashSet<_>>()
            .len(),
    )
}

/// Creatures declared as attackers this turn by the selected players whose event-time
/// characteristics matched `filter` (CR 508.1). A creature that attacked in more than one combat
/// is still one creature that attacked: declarations are counted once per object generation.
pub(super) fn declared_attackers_count(
    state: &GameState,
    players: RelativePlayerSet,
    filter: &PermanentEventFilter,
    context: ConditionContext<'_>,
) -> u32 {
    clamp_public_count(
        state
            .turn_history
            .current
            .declared_attackers
            .iter()
            .filter(|fact| {
                relative_player_set_contains(state, players, context.controller, fact.controller)
                    && permanent_event_fact_matches(state, filter, fact, context)
            })
            .map(|fact| (fact.object_id, fact.zone_change_generation))
            .collect::<HashSet<_>>()
            .len(),
    )
}

pub(super) fn permanent_event_fact_matches(
    state: &GameState,
    filter: &PermanentEventFilter,
    fact: &TurnObjectFact,
    context: ConditionContext<'_>,
) -> bool {
    let type_matches = filter
        .permanent_type
        .is_none_or(|permanent_type| fact.has_type(permanent_type.as_str()));
    // CR 607.2d: an unbound link has no recorded choice, so nothing has the chosen quality.
    filter.source_chosen_quality.is_none()
        && type_matches
        && filter
            .excluded_types
            .iter()
            .all(|kind| !fact.has_type(kind.as_str()))
        && (filter.any_subtypes.is_empty()
            || filter.any_subtypes.iter().any(|kind| fact.has_type(kind)))
        && filter
            .required_supertypes
            .iter()
            .all(|supertype| fact.supertypes.contains(supertype))
        && filter.token.is_none_or(|token| token == fact.is_token)
        && filter
            .required_counter
            .is_none_or(|kind| fact.has_counter(kind))
        && (!filter.requires_any_counter || fact.has_any_counter())
        && (!filter.power_above_base || fact.power_above_base)
        && filter.power.is_none_or(|comparison| {
            fact.power
                .is_some_and(|power| comparison.matches_signed(i64::from(power)))
        })
        && filter
            .required_keywords
            .iter()
            .all(|keyword| fact.keywords.contains(keyword))
        && filter
            .required_designations
            .iter()
            .all(|designation| fact.designations.contains(designation))
        && filter
            .is_color
            .is_none_or(|color| fact.colors.contains(&color))
        && filter.owner.is_none_or(|owner| match owner {
            CastTriggerPlayer::Controller => fact.owner == context.controller,
            CastTriggerPlayer::Opponent => state.are_opponents(fact.owner, context.controller),
            CastTriggerPlayer::AnyPlayer => true,
        })
        && (!filter.source_only
            || (fact.object_id == context.source_object_id
                && fact.zone_change_generation == context.source_zone_change))
        && filter
            .required_subtypes
            .iter()
            .all(|subtype| fact.has_type(subtype))
        && (!filter.exclude_source
            || fact.object_id != context.source_object_id
            || fact.zone_change_generation != context.source_zone_change)
        && (!filter.crewed_by_source_this_turn
            || state.turn_history.current.tapped_for_keyword_cost(
                tricerules_card_model::ActivatedKeyword::Crew,
                (fact.object_id, fact.zone_change_generation),
                (context.source_object_id, context.source_zone_change),
            ))
        && filter.any_of.as_ref().is_none_or(|branches| {
            branches
                .iter()
                .any(|branch| permanent_event_fact_matches(state, branch, fact, context))
        })
}

/// Creatures that died this turn, counted for the player who controlled each as it died.
pub(super) fn creature_deaths_under_control(
    state: &GameState,
    players: RelativePlayerSet,
    controller: PlayerId,
) -> i64 {
    state
        .players
        .iter()
        .filter(|player| relative_player_set_contains(state, players, controller, player.id))
        .map(|player| i64::from(state.turn_history.current.player(player.id).creatures_died))
        .sum()
}

impl GameEngine {
    fn cards_drawn_this_turn_count(&self, players: RelativePlayerSet, controller: PlayerId) -> u32 {
        self.state
            .players
            .iter()
            .filter(|player| {
                relative_player_set_contains(&self.state, players, controller, player.id)
            })
            .fold(0u32, |total, player| {
                total.saturating_add(
                    self.state
                        .turn_history
                        .current
                        .player(player.id)
                        .cards_drawn,
                )
            })
    }

    /// Classify the initial legal targets without committing anything. Callers retain this
    /// snapshot across payment, then record it only when the original action completes. Copies,
    /// retargeting, and untargeted references (including Ward) do not call this boundary.
    pub(super) fn crime_event(
        &self,
        player: PlayerId,
        targets: &[rv1::TargetRef],
    ) -> Option<GameEvent> {
        targets
            .iter()
            .any(|target| {
                let oid = target.object_id;
                let Ok(kind) = rv1::TargetRefKind::try_from(target.kind) else {
                    return false;
                };
                let opponent = match kind {
                    rv1::TargetRefKind::Player => self
                        .state
                        .players
                        .iter()
                        .find(|candidate| candidate.id as ObjectId == oid)
                        .map(|p| p.id),
                    rv1::TargetRefKind::Stack => self
                        .state
                        .stack
                        .iter()
                        .find(|item| item.id == oid)
                        .map(|item| item.controller),
                    rv1::TargetRefKind::Permanent => self
                        .state
                        .objects
                        .get(&oid)
                        .filter(|object| object.zone == Zone::Battlefield)
                        .and_then(|_| self.characteristics(oid))
                        .map(|c| c.controller),
                    rv1::TargetRefKind::Graveyard => self
                        .state
                        .objects
                        .get(&oid)
                        .filter(|object| object.zone == Zone::Graveyard)
                        .map(|object| object.owner),
                    // CR 700.13 names opponents, their permanents, spells and abilities, and cards
                    // in their graveyards. A card in exile is none of those.
                    rv1::TargetRefKind::Exile => None,
                    rv1::TargetRefKind::Unspecified => {
                        // Legacy callers omit the kind; infer it only from authoritative live state.
                        if let Some(p) = self.state.players.iter().find(|p| p.id as ObjectId == oid)
                        {
                            Some(p.id)
                        } else if let Some(item) =
                            self.state.stack.iter().find(|item| item.id == oid)
                        {
                            Some(item.controller)
                        } else {
                            self.state
                                .objects
                                .get(&oid)
                                .and_then(|object| match object.zone {
                                    Zone::Battlefield => {
                                        self.characteristics(oid).map(|c| c.controller)
                                    }
                                    Zone::Graveyard => Some(object.owner),
                                    _ => None,
                                })
                        }
                    }
                };
                opponent.is_some_and(|opponent| self.state.are_opponents(player, opponent))
            })
            .then_some(GameEvent::CrimeCommitted { player })
    }

    /// Record a committed simultaneous event set. This is deliberately separate from trigger
    /// matching: transactional cast/activation checks may collect prospective triggers, but turn
    /// history must only observe changes that actually reached game state.
    pub(super) fn record_committed_events(&mut self, events: &[GameEvent]) {
        // Record the whole committed cohort before inspecting any characteristics or triggers.
        // Pre-move derived types distinguish animated lands from actual nonland permanents.
        for event in events {
            let GameEvent::ZoneChanges(batch) = event else {
                continue;
            };
            for movement in batch.moves.iter().filter(|movement| {
                movement.origin == Zone::Battlefield && movement.destination != Zone::Battlefield
            }) {
                self.state
                    .turn_history
                    .current
                    .record_battlefield_departure(movement.before.clone());
            }
        }
        let deaths = events
            .iter()
            .filter(|event| {
                matches!(
                    event,
                    GameEvent::Dies {
                        was_creature: true,
                        ..
                    }
                )
            })
            .count() as u32;
        self.state.turn_history.current.creatures_died = self
            .state
            .turn_history
            .current
            .creatures_died
            .saturating_add(deaths);
        for event in events {
            if let GameEvent::Dies {
                source,
                was_creature: true,
            } = event
            {
                let record = self
                    .state
                    .turn_history
                    .current
                    .player_mut(source.controller);
                record.creatures_died = record.creatures_died.saturating_add(1);
            }
        }

        for event in events {
            match event {
                GameEvent::Sacrificed { source, player } => {
                    self.state.turn_history.current.permanents_sacrificed.push(
                        crate::state::ObjectHistoryFact {
                            object_id: source.object_id,
                            zone_change_generation: source.zone_change_generation,
                            player: *player,
                            types: source.types.clone(),
                        },
                    );
                }
                GameEvent::LeavesBattlefield { source } => {
                    if let Some(snapshot) = &source.copy_snapshot {
                        self.state.last_known_information.record_copy_snapshot(
                            (source.object_id, source.zone_change_generation),
                            snapshot.as_ref().clone(),
                        );
                    }
                    // All members of a simultaneous departure set were captured before any move.
                    // Restore that snapshot over the individual move's sequential bookkeeping.
                    self.state.last_known_information.record_power_toughness(
                        (source.object_id, source.zone_change_generation),
                        source.power_toughness,
                    );
                }
                GameEvent::TargetsChosen {
                    controller,
                    source,
                    targets,
                    ..
                } => {
                    let facts = self
                        .targeted_permanents(targets)
                        .into_iter()
                        .map(|permanent| crate::state::TargetedPermanentFact {
                            permanent,
                            controller: *controller,
                            source: *source,
                        })
                        .collect::<Vec<_>>();
                    self.state
                        .turn_history
                        .current
                        .targeted_permanents
                        .extend(facts);
                }
                GameEvent::CrimeCommitted { player } => {
                    let record = self.state.turn_history.current.player_mut(*player);
                    record.crimes_committed = record.crimes_committed.saturating_add(1);
                }
                GameEvent::EntersBattlefield { object_id, .. } => {
                    if let Some(fact) = self.event_object_fact(*object_id) {
                        self.state
                            .turn_history
                            .current
                            .permanents_entered
                            .push(fact);
                    }
                }
                GameEvent::CardDrawn { drawer, .. } => {
                    let record = self.state.turn_history.current.player_mut(*drawer);
                    record.cards_drawn = record.cards_drawn.saturating_add(1);
                }
                GameEvent::AttackersDeclared {
                    attacking_player,
                    attacks,
                } if !attacks.is_empty() => {
                    self.state
                        .turn_history
                        .current
                        .player_mut(*attacking_player)
                        .attacked = true;
                    let facts = attacks
                        .iter()
                        .filter_map(|attack| {
                            Some(TurnObjectFact {
                                zone_change_generation: attack.attacker.zone_change_generation,
                                controller: *attacking_player,
                                ..self.event_object_fact(attack.attacker.object_id)?
                            })
                        })
                        .collect::<Vec<_>>();
                    self.state
                        .turn_history
                        .current
                        .declared_attackers
                        .extend(facts);
                    let combat_phase = self
                        .state
                        .phase_schedule
                        .ordinal_of_current(TurnPhase::Combat)
                        .unwrap_or(1);
                    for attack in attacks {
                        let CombatDefenderTarget::Player(attacked_player) = attack.defender else {
                            continue;
                        };
                        let fact = AttackedPlayerFact {
                            attacking_player: *attacking_player,
                            attacked_player,
                            combat_phase,
                        };
                        let attacked = &mut self.state.turn_history.current.attacked_players;
                        if !attacked.contains(&fact) {
                            attacked.push(fact);
                        }
                    }
                }
                GameEvent::DamageDealt { event } if event.amount > 0 => {
                    if let Some(generation) = event.source.zone_change_generation {
                        let source_identity = (event.source.object_id, generation);
                        let dealt = &mut self.state.turn_history.current.dealt_damage_objects;
                        if !dealt.contains(&source_identity) {
                            dealt.push(source_identity);
                        }
                    }
                    if event.classification == damage::DamageClassification::Combat
                        && matches!(event.recipient, damage::DamageRecipient::Player(_))
                        && self.source_enables_freerunning(&event.source)
                    {
                        self.state
                            .turn_history
                            .current
                            .player_mut(event.source.controller)
                            .freerunning = true;
                    }
                    if let damage::DamageRecipient::Permanent(object_id) = event.recipient {
                        let identity = (
                            object_id,
                            self.state
                                .zone_change_generation
                                .get(&object_id)
                                .copied()
                                .unwrap_or(0),
                        );
                        let received = &mut self.state.turn_history.current.damaged_objects;
                        if !received.contains(&identity) {
                            received.push(identity);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// CR 702.173a: an Assassin creature or a commander, as it dealt the damage.
    fn source_enables_freerunning(&self, source: &damage::DamageSourceSnapshot) -> bool {
        source.all_creature_types
            || source.types.iter().any(|kind| kind == "Assassin")
            || self.state.players.iter().any(|player| {
                player
                    .declared_commander_object_ids
                    .contains(&source.object_id)
            })
    }

    /// Only actual casts enter this path, including a copy that is actually cast (CR 707.12).
    /// Directly created stack copies never call it. Origin is captured before stack entry.
    pub(super) fn record_spell_cast(
        &mut self,
        caster: PlayerId,
        object_id: ObjectId,
        origin: Zone,
        mana_value: u32,
        mana_spent: u64,
        mana_producers: Vec<(ObjectId, u64)>,
    ) -> crate::state::SpellCastFact {
        let item_index = self
            .state
            .stack
            .iter()
            .position(|item| item.id == object_id)
            .expect("committed cast has a stack item");
        let targets = self.state.stack[item_index].targets.clone();
        let targeted_characteristics = targets
            .iter()
            .filter_map(|target| {
                let expected_generation = target.zone_change_generation?;
                let object = self.state.objects.get(&target.object_id)?;
                let current_generation = self
                    .state
                    .zone_change_generation
                    .get(&target.object_id)
                    .copied()
                    .unwrap_or(0);
                (object.zone == Zone::Battlefield && current_generation == expected_generation)
                    .then(|| self.characteristics(target.object_id))
                    .flatten()
            })
            .collect::<Vec<_>>();
        // CR 115.9c counts the different objects and players chosen, not the targets.
        let sole_target = targets
            .split_first()
            .filter(|(first, rest)| {
                rest.iter()
                    .all(|target| target.kind == first.kind && target.object_id == first.object_id)
            })
            .filter(|(first, _)| {
                first.zone_change_generation.is_some_and(|expected| {
                    self.state
                        .objects
                        .get(&first.object_id)
                        .is_some_and(|object| object.zone == Zone::Battlefield)
                        && self
                            .state
                            .zone_change_generation
                            .get(&first.object_id)
                            .copied()
                            .unwrap_or(0)
                            == expected
                })
            })
            .and_then(|(first, _)| self.event_object_fact(first.object_id))
            .map(Box::new);
        let targeted_permanent_types = [
            PermanentTypeFilter::Creature,
            PermanentTypeFilter::Artifact,
            PermanentTypeFilter::Enchantment,
            PermanentTypeFilter::Land,
            PermanentTypeFilter::Planeswalker,
            PermanentTypeFilter::Battle,
        ]
        .into_iter()
        .filter(|kind| {
            targeted_characteristics
                .iter()
                .any(|characteristics| characteristics.has_type(kind.as_str()))
        })
        .collect();
        // CR 708.4: cast triggers and history see only a face-down spell's 2/2 characteristics.
        let characteristics = super::characteristics::stack_spell_characteristics(
            &self.state,
            self.registry,
            &self.state.stack[item_index],
        )
        .expect("committed cast has a validated face");
        let item = &mut self.state.stack[item_index];
        let occurrence = StackObjectRef {
            object_id,
            zone_change_generation: self.state.objects.contains_key(&object_id).then(|| {
                self.state
                    .zone_change_generation
                    .get(&object_id)
                    .copied()
                    .unwrap_or(0)
            }),
        };
        item.cast_occurrence = Some(occurrence);
        item.cast_by = Some(caster);
        let definition = self
            .registry
            .get(&item.card_id)
            .expect("committed cast has a validated definition");
        let mut types = characteristics.types.clone();
        // CR 715.3b: existing Adventure data encodes the alternative face through layout,
        // even when its type list omits the Adventure spell subtype (e.g. Stomp).
        if definition.layout == tricerules_card_model::Layout::Adventure
            && item.face_index == 1
            && !types.iter().any(|kind| kind == "Adventure")
        {
            types.push("Adventure".into());
        }
        let mut fact = crate::state::SpellCastFact {
            cast_method: item.cast_method,
            occurrence,
            caster,
            origin,
            face_index: item.face_index,
            types,
            colors: characteristics.colors.clone(),
            all_creature_types: characteristics.all_creature_types,
            mana_value,
            mana_spent,
            mana_colors_spent: item.mana_spent_to_cast.colors,
            mana_producers,
            matched_card_types: CardTypeFilter::ALL
                .into_iter()
                .filter(|filter| characteristics.matches_card_type(*filter))
                .collect(),
            targeted_permanent_types,
            sole_target,
            ordinal: 0,
        };
        self.state.turn_history.current.spells_cast = self
            .state
            .turn_history
            .current
            .spells_cast
            .saturating_add(1);
        let record = self.state.turn_history.current.player_mut(caster);
        record.spells_cast = record.spells_cast.saturating_add(1);
        fact.ordinal = record.spells_cast;
        self.state
            .turn_history
            .current
            .spell_casts
            .push(fact.clone());
        fact
    }

    /// CR 700.14: record only committed mana payments for spells. Independent of watcher presence.
    pub(super) fn record_spell_mana_spent(&mut self, player: PlayerId, amount: u64) -> GameEvent {
        let record = self.state.turn_history.current.player_mut(player);
        let before = record.mana_spent_casting_spells;
        let after = before.saturating_add(amount);
        record.mana_spent_casting_spells = after;
        GameEvent::ManaSpentCastingSpell {
            player,
            before,
            after,
        }
    }

    pub(super) fn fire_card_drawn(&mut self, drawer: PlayerId, out: &mut Vec<rv1::RuledEvent>) {
        let ordinal = self
            .state
            .turn_history
            .current
            .player(drawer)
            .cards_drawn
            .saturating_add(1);
        self.fire_triggers(&[GameEvent::CardDrawn { drawer, ordinal }], out);
    }

    /// Read the original battlefield incarnation, including pre-departure/pre-SBA LKI.
    fn source_counter_count(&self, source: u32, generation: u64, counter: CounterKind) -> u32 {
        let live = self
            .state
            .objects
            .get(&source)
            .filter(|object| object.zone == Zone::Battlefield)
            .filter(|_| {
                self.state
                    .zone_change_generation
                    .get(&source)
                    .copied()
                    .unwrap_or(0)
                    == generation
            })
            .map(|object| &object.counters);
        live.or_else(|| {
            self.state
                .last_known_information
                .counters(&(source, generation))
        })
        .and_then(|bag| bag.get(&counter))
        .copied()
        .unwrap_or(0)
    }

    pub(super) fn condition_holds(
        &self,
        condition: &GameCondition,
        context: ConditionContext,
    ) -> bool {
        self.condition_holds_with_trigger_context(condition, context, None)
    }

    pub(super) fn condition_holds_with_trigger_context(
        &self,
        condition: &GameCondition,
        context: ConditionContext,
        trigger_context: Option<&TriggerContext>,
    ) -> bool {
        match condition {
            GameCondition::CaseSolved { solved } => {
                let same_battlefield_incarnation = self
                    .state
                    .zone_change_generation
                    .get(&context.source_object_id)
                    .copied()
                    .unwrap_or(0)
                    == context.source_zone_change
                    && self
                        .state
                        .objects
                        .get(&context.source_object_id)
                        .is_some_and(|object| object.zone == Zone::Battlefield);
                same_battlefield_incarnation
                    && self.state.is_case_solved(context.source_object_id) == *solved
            }
            GameCondition::ControllerLibraryEmpty => {
                super::draw::controller_library_empty(&self.state, context.controller)
            }
            GameCondition::ControlsCreatureTiedForGreatestPower => {
                let mut greatest_power = None;
                let mut controller_controls_greatest = false;
                for object_id in self
                    .state
                    .players
                    .iter()
                    .flat_map(|player| player.battlefield.iter().copied())
                {
                    let Some(characteristics) = self.characteristics(object_id) else {
                        continue;
                    };
                    if !characteristics.is_creature() {
                        continue;
                    }
                    let power = characteristics.signed_power.unwrap_or(0);
                    match greatest_power {
                        None => {
                            greatest_power = Some(power);
                            controller_controls_greatest =
                                characteristics.controller == context.controller;
                        }
                        Some(greatest) if power > greatest => {
                            greatest_power = Some(power);
                            controller_controls_greatest =
                                characteristics.controller == context.controller;
                        }
                        Some(greatest) if power == greatest => {
                            controller_controls_greatest |=
                                characteristics.controller == context.controller;
                        }
                        Some(_) => {}
                    }
                }
                controller_controls_greatest
            }
            GameCondition::AllOf(branches) => branches.iter().all(|branch| {
                self.condition_holds_with_trigger_context(branch, context, trigger_context)
            }),
            GameCondition::AnyOf(branches) => branches.iter().any(|branch| {
                self.condition_holds_with_trigger_context(branch, context, trigger_context)
            }),
            GameCondition::ForPlayers {
                players,
                quantifier,
                predicate,
            } => for_players_holds(
                &self.state,
                *players,
                *quantifier,
                context.controller,
                context.stack_item.map(|item| item.targets.as_slice()),
                trigger_context
                    .or_else(|| context.stack_item.map(|item| &item.trigger_context))
                    .and_then(|trigger| trigger.affected_player),
                |player| {
                    player_predicate_holds(
                        &self.state,
                        *predicate,
                        player,
                        context.controller,
                        |player_id, metric| self.player_comparison_value(player_id, metric),
                    )
                },
            ),
            GameCondition::Void => self.state.turn_history.current.void_holds(),
            GameCondition::Freerunning => {
                self.state
                    .turn_history
                    .current
                    .player(context.controller)
                    .freerunning
            }
            GameCondition::ControllerHasNotActivatedPlaneswalkerLoyaltyThisTurn => {
                !self
                    .state
                    .turn_history
                    .current
                    .player(context.controller)
                    .activated_planeswalker_loyalty
            }
            GameCondition::CastSnapshot { index } => context
                .stack_item
                .filter(|item| item.ability_text.is_none() && !item.is_copy)
                .and_then(|item| item.cast_condition_results.get(*index as usize))
                .copied()
                .unwrap_or(false),
            GameCondition::CastOrigin { origin } => context
                .stack_item
                .filter(|item| item.ability_text.is_none() && !item.is_copy)
                .and_then(|item| item.cast_occurrence)
                .and_then(|occurrence| {
                    self.state
                        .turn_history
                        .current
                        .spell_casts
                        .iter()
                        .find(|fact| fact.occurrence == occurrence)
                })
                .is_some_and(|fact| {
                    spell_cast_matches(
                        &self.state,
                        &SpellCastFilter {
                            origin: Some(*origin),
                            ..SpellCastFilter::default()
                        },
                        fact,
                        fact.caster,
                    )
                }),
            GameCondition::AbilityResolvedThisTurn { times } => context
                .stack_item
                .and_then(super::resolution::ability_resolution_key)
                .and_then(|key| self.state.activation_uses_this_turn.get(&key))
                .is_some_and(|count| count == times),
            GameCondition::SelfWasCast => trigger_context
                .or_else(|| context.stack_item.map(|item| &item.trigger_context))
                .and_then(|trigger| trigger.entering_spell)
                .or_else(|| {
                    self.state
                        .spell_entry_facts
                        .get(&context.source_object_id)
                        .copied()
                })
                .is_some_and(|fact| {
                    fact.object_id == context.source_object_id
                        && fact.zone_change_generation == context.source_zone_change
                        && fact.caster == Some(context.controller)
                }),
            GameCondition::SelfCastCostPaid(condition) => {
                self.entered_spell_cast_receipt(
                    context.source_object_id,
                    context.source_zone_change,
                )
                .is_some_and(|receipt| {
                    receipt.cost_options.iter().any(|option| {
                        option.group_id == condition.group_id
                            && option.option_id == condition.option_id
                    })
                }) == condition.expected_selected
            }
            GameCondition::TriggerObjectWasCastByController => trigger_context
                .or_else(|| context.stack_item.map(|item| &item.trigger_context))
                .is_some_and(|trigger| {
                    trigger
                        .observed_object
                        .zip(trigger.entering_spell)
                        .is_some_and(|(object, spell)| {
                            spell.object_id == object.object_id
                                && spell.zone_change_generation == object.zone_change_generation
                                && spell.caster == Some(context.controller)
                        })
                }),
            GameCondition::TriggerObjectWasNotPutWithThisAbility => trigger_context
                .or_else(|| context.stack_item.map(|item| &item.trigger_context))
                .and_then(|trigger| trigger.entry_cause_matches_trigger_ability)
                .is_some_and(|matches| !matches),
            // The cast's committed facts outlast the spell itself, which may have left the stack.
            GameCondition::TriggeringSpellMatches { filter } => trigger_context
                .or_else(|| context.stack_item.map(|item| &item.trigger_context))
                .and_then(|trigger| trigger.triggering_spell)
                .and_then(|occurrence| {
                    let casts = &self.state.turn_history.current.spell_casts;
                    casts.iter().find(|fact| fact.occurrence == occurrence)
                })
                .is_some_and(|fact| {
                    spell_cast_matches(&self.state, filter, fact, context.controller)
                }),
            GameCondition::TriggeringSpellManaSpent { comparison } => {
                let spent = trigger_context
                    .or_else(|| context.stack_item.map(|item| &item.trigger_context))
                    .and_then(|trigger| trigger.triggering_spell_mana_spent);
                match (spent, comparison) {
                    (Some(spent), SpellManaSpentComparison::AtLeast(minimum)) => spent >= *minimum,
                    (Some(spent), SpellManaSpentComparison::GreaterThanSourcePowerOrToughness) => {
                        let source_is_current_creature = self
                            .state
                            .objects
                            .get(&context.source_object_id)
                            .is_some_and(|object| object.zone == Zone::Battlefield)
                            && self
                                .state
                                .zone_change_generation
                                .get(&context.source_object_id)
                                .copied()
                                .unwrap_or(0)
                                == context.source_zone_change;
                        source_is_current_creature
                            && self
                                .characteristics(context.source_object_id)
                                .filter(|characteristics| characteristics.is_creature())
                                .is_some_and(|characteristics| {
                                    let spent = i128::from(spent);
                                    spent > i128::from(characteristics.signed_power.unwrap_or(0))
                                        || spent
                                            > i128::from(
                                                characteristics.signed_toughness.unwrap_or(0),
                                            )
                                })
                    }
                    (None, _) => false,
                }
            }
            GameCondition::CurrentPhase { phase } => self.state.current_phase_matches(*phase),
            GameCondition::ActivePlayer { players } => relative_player_set_contains(
                &self.state,
                *players,
                context.controller,
                self.state.active_player_id(),
            ),
            GameCondition::ObjectWasDealtDamageThisTurn { object } => self
                .condition_object_identity(object.clone(), context)
                .is_some_and(|identity| {
                    self.state
                        .turn_history
                        .current
                        .damaged_objects
                        .contains(&identity)
                }),
            GameCondition::ObjectTapped { object, tapped } => {
                let Some((object_id, expected_generation)) =
                    self.condition_object_identity(object.clone(), context)
                else {
                    return false;
                };
                let live_tapped = self
                    .state
                    .objects
                    .get(&object_id)
                    .filter(|candidate| candidate.zone == Zone::Battlefield)
                    .filter(|_| {
                        self.state
                            .zone_change_generation
                            .get(&object_id)
                            .copied()
                            .unwrap_or(0)
                            == expected_generation
                    })
                    .map(|candidate| candidate.tapped);
                let observed_tapped = live_tapped.or_else(|| {
                    matches!(object, ConditionObjectRef::Source)
                        .then(|| {
                            self.state
                                .last_known_information
                                .tapped(&(object_id, expected_generation))
                                .copied()
                                .or_else(|| {
                                    self.state
                                        .last_known_information
                                        .latest_tapped(&object_id)
                                        .copied()
                                })
                        })
                        .flatten()
                });
                observed_tapped == Some(*tapped)
            }
            // CR 506.4 / 400.7: only the bound incarnation, still on the battlefield, can hold a
            // combat role; a source that left is in no combat and has no last-known role.
            GameCondition::ObjectInCombat { object, role } => self
                .condition_object_identity(object.clone(), context)
                .is_some_and(|(object_id, expected_generation)| {
                    self.state
                        .objects
                        .get(&object_id)
                        .is_some_and(|candidate| candidate.zone == Zone::Battlefield)
                        && self
                            .state
                            .zone_change_generation
                            .get(&object_id)
                            .copied()
                            .unwrap_or(0)
                            == expected_generation
                        && super::combat::has_combat_role(&self.state, object_id, *role)
                }),
            // The declaration record names an exact incarnation, so it still answers when the
            // intervening-if is checked again after that object left (CR 603.4, 608.2h).
            GameCondition::ObjectAttackedOrBlockedThisCombat { object } => self
                .condition_object_identity(object.clone(), context)
                .is_some_and(|declared| {
                    self.state
                        .combat
                        .as_ref()
                        .is_some_and(|combat| combat.declared_creatures.contains(&declared))
                }),
            GameCondition::ObjectMatches {
                object: ConditionObjectRef::CastCostObject,
                filter,
            } => self
                .condition_object_identity(ConditionObjectRef::CastCostObject, context)
                .is_some_and(|key| {
                    let lki = &self.state.last_known_information;
                    if self.object_is_current_battlefield_generation(key.0, key.1) {
                        return super::targeting::object_matches_scoped_mass_filter(
                            self,
                            key.0,
                            filter.as_ref(),
                            context.controller,
                        );
                    }
                    lki.types(&key).is_some_and(|types| {
                        filter.required_subtypes.iter().all(|subtype| {
                            types.contains(subtype)
                                || (lki.all_creature_types(&key).unwrap_or(false)
                                    && tricerules_card_model::is_creature_type(subtype))
                        })
                    })
                }),
            GameCondition::ObjectMatches { object, filter } => self
                .condition_object_identity(object.clone(), context)
                .is_some_and(|(object_id, expected_generation)| {
                    // CR 608.2h: "if this creature is suspected" still has an answer once the
                    // source has left (Frantic Scapegoat).
                    if *object == ConditionObjectRef::Source
                        && !self.object_is_current_battlefield_generation(
                            object_id,
                            expected_generation,
                        )
                    {
                        let key = (object_id, expected_generation);
                        if let Some((required, had)) = filter
                            .only_designations()
                            .zip(self.state.last_known_information.designations(&key))
                        {
                            return required.iter().all(|designation| had.contains(designation));
                        }
                    }
                    self.state
                        .zone_change_generation
                        .get(&object_id)
                        .copied()
                        .unwrap_or(0)
                        == expected_generation
                        && super::targeting::object_matches_scoped_mass_filter(
                            self,
                            object_id,
                            filter.as_ref(),
                            context.controller,
                        )
                }),
            GameCondition::ObjectControlledBy { object, players } => self
                .condition_object_identity(object.clone(), context)
                .and_then(|(object_id, generation)| {
                    self.controller_at_generation(object_id, generation)
                })
                .is_some_and(|controller| {
                    relative_player_set_contains(
                        &self.state,
                        *players,
                        context.controller,
                        controller,
                    )
                }),
            GameCondition::ObservedObjectNameIsUnique => {
                let Some(observed) = trigger_context.and_then(|trigger| trigger.observed_object)
                else {
                    return false;
                };
                let current_generation = self
                    .state
                    .zone_change_generation
                    .get(&observed.object_id)
                    .copied()
                    .unwrap_or(0);
                let observed_is_current = current_generation == observed.zone_change_generation
                    && self
                        .state
                        .objects
                        .get(&observed.object_id)
                        .is_some_and(|object| object.zone == Zone::Battlefield);
                let observed_names = if observed_is_current {
                    self.characteristics(observed.object_id)
                        .map(|characteristics| characteristics.names)
                } else {
                    self.state
                        .last_known_information
                        .names(&(observed.object_id, observed.zone_change_generation))
                        .cloned()
                };
                let Some(observed_names) = observed_names else {
                    return false;
                };
                let observed_names: Vec<_> = observed_names
                    .into_iter()
                    .filter(|name| !name.is_empty())
                    .collect();
                if observed_names.is_empty() {
                    return true;
                }

                let shares_name = |candidate_names: &[String]| {
                    candidate_names.iter().any(|candidate_name| {
                        !candidate_name.is_empty() && observed_names.contains(candidate_name)
                    })
                };
                let battlefield_duplicate = self
                    .state
                    .players
                    .iter()
                    .flat_map(|player| player.battlefield.iter().copied())
                    .any(|candidate_oid| {
                        let candidate_generation = self
                            .state
                            .zone_change_generation
                            .get(&candidate_oid)
                            .copied()
                            .unwrap_or(0);
                        if candidate_oid == observed.object_id
                            && candidate_generation == observed.zone_change_generation
                        {
                            return false;
                        }
                        self.state
                            .objects
                            .get(&candidate_oid)
                            .filter(|object| object.zone == Zone::Battlefield)
                            .and_then(|_| self.characteristics(candidate_oid))
                            .is_some_and(|characteristics| {
                                characteristics.controller == context.controller
                                    && characteristics.is_creature()
                                    && shares_name(&characteristics.names)
                            })
                    });
                let graveyard_duplicate = self
                    .state
                    .players
                    .iter()
                    .find(|player| player.id == context.controller)
                    .into_iter()
                    .flat_map(|player| player.graveyard.iter().copied())
                    .filter_map(|oid| self.state.objects.get(&oid))
                    .filter(|object| {
                        object.zone == Zone::Graveyard && self.state.is_card_object(object.id)
                    })
                    .filter_map(|object| self.registry.get(&object.card_id))
                    .any(|definition| {
                        definition.card_types_outside_stack().contains(&"Creature")
                            && observed_names
                                .iter()
                                .any(|name| definition.has_name_outside_stack(name))
                    });
                !battlefield_duplicate && !graveyard_duplicate
            }
            GameCondition::Quantity { count, .. } => self
                .condition_quantity(count, context, trigger_context)
                .is_some_and(|value| condition.matches_quantity(value)),
        }
    }

    /// Evaluate a condition's quantity with the same evaluator as amounts. A predicate differs
    /// only where the selected player can be missing: "that player has N or more cards" or a life
    /// comparison is false, not zero, when no live player is selected. A trigger's event player is
    /// available before its stack item exists (CR 603.4). Continuous player rules such as a
    /// computed maximum hand size read the same public value.
    pub(super) fn condition_quantity(
        &self,
        count: &CountExpression,
        context: ConditionContext,
        trigger_context: Option<&TriggerContext>,
    ) -> Option<i64> {
        match count {
            CountExpression::CardsInHand { players } => selected_hand_size(
                &self.state,
                *players,
                context.controller,
                context.stack_item.map(|item| item.targets.as_slice()),
                trigger_context
                    .or_else(|| context.stack_item.map(|item| &item.trigger_context))
                    .and_then(|trigger| trigger.affected_player),
                context.resolving_spell_id,
            )
            .map(i64::from),
            CountExpression::PlayerLifeAggregate { players, aggregate } => {
                live_player_life_aggregate(&self.state, *players, *aggregate, context.controller)
                    .map(i64::from)
            }
            CountExpression::ObjectCharacteristic {
                object,
                characteristic,
            } => self.condition_object_characteristic(
                object,
                *characteristic,
                context,
                trigger_context,
            ),
            CountExpression::CreaturesBlocking { object } => {
                self.condition_creatures_blocking(object, context, trigger_context)
            }
            // CR 603.4: a comparison with the entering object holds only while every value it
            // reads is defined, so a noncreature's missing power never compares as zero.
            CountExpression::Affine { constant, terms } if count.reads_trigger_object() => {
                terms.iter().try_fold(i64::from(*constant), |total, term| {
                    self.condition_quantity(&term.quantity, context, trigger_context)
                        .map(|value| {
                            total.saturating_add(value.saturating_mul(i64::from(term.coefficient)))
                        })
                })
            }
            // CR 603.4: an intervening-if is first checked before the trigger's stack item exists,
            // so the event's observed object comes from the trigger itself.
            CountExpression::Cohort { cohort, aggregate } => cohort_value(
                &self.state,
                self.registry,
                cohort,
                *aggregate,
                context,
                trigger_context
                    .or_else(|| context.stack_item.map(|item| &item.trigger_context))
                    .and_then(|trigger| trigger.observed_object),
                live_cohort_readers(&self.state, self.registry, |oid| self.characteristics(oid)),
            ),
            _ => Some(self.resolve_quantity(count, AmountContext::from_condition(context))),
        }
    }

    pub(super) fn condition_object_identity(
        &self,
        object: ConditionObjectRef,
        context: ConditionContext<'_>,
    ) -> Option<(ObjectId, u64)> {
        match object {
            ConditionObjectRef::Source => {
                Some((context.source_object_id, context.source_zone_change))
            }
            ConditionObjectRef::ChosenTarget {
                group_index,
                target_index,
            } => context
                .stack_item?
                .targets
                .iter()
                .filter(|target| target.group_index == group_index)
                .nth(target_index as usize)
                .and_then(|target| {
                    target
                        .zone_change_generation
                        .map(|generation| (target.object_id, generation))
                }),
            ConditionObjectRef::PreviousEffectObject => context
                .previous_effect_result?
                .object_refs()
                .first()
                .map(|object| (object.object_id, object.zone_change_generation)),
            // CR 603.10a: the exact battlefield incarnation the resolving trigger observed.
            ConditionObjectRef::TriggerObject => context
                .stack_item?
                .trigger_context
                .observed_object
                .map(|object| (object.object_id, object.zone_change_generation)),
            ConditionObjectRef::CastCostObject => {
                Self::chosen_cast_cost_object(context).and_then(|object| match object {
                    crate::state::CastCostObjectReceipt::ChosenPermanent {
                        object_id,
                        zone_change_generation,
                        ..
                    } => Some((*object_id, *zone_change_generation)),
                    _ => None,
                })
            }
            ConditionObjectRef::AttachedObject => {
                if !self.object_is_current_battlefield_generation(
                    context.source_object_id,
                    context.source_zone_change,
                ) {
                    return None;
                }
                match self.state.objects[&context.source_object_id].attached_to? {
                    crate::state::AttachmentRecipient::Object(host) => Some((
                        host,
                        self.state
                            .zone_change_generation
                            .get(&host)
                            .copied()
                            .unwrap_or(0),
                    )),
                    _ => None,
                }
            }
            ConditionObjectRef::TargetAlias(_) => None,
        }
    }

    fn chosen_cast_cost_object(
        context: ConditionContext<'_>,
    ) -> Option<&crate::state::CastCostObjectReceipt> {
        context
            .stack_item?
            .cast_cost_receipts
            .iter()
            .flat_map(|receipt| &receipt.objects)
            .next()
    }

    /// An exact bound object's characteristic (see [`Self::object_characteristic_at_generation`]).
    /// `None` when the reference binds nothing or the value is undefined.
    fn condition_object_characteristic(
        &self,
        object: &ConditionObjectRef,
        characteristic: ObjectCharacteristic,
        context: ConditionContext<'_>,
        trigger_context: Option<&TriggerContext>,
    ) -> Option<i64> {
        // A revealed hand card or a card in exile: its characteristics off the battlefield, where
        // a `*` power is still defined (CR 604.3).
        if *object == ConditionObjectRef::CastCostObject {
            if let Some(
                crate::state::CastCostObjectReceipt::RevealedHand {
                    object_id,
                    zone_change_generation,
                    values,
                    ..
                }
                | crate::state::CastCostObjectReceipt::ChosenExileCard {
                    object_id,
                    zone_change_generation,
                    values,
                    ..
                },
            ) = Self::chosen_cast_cost_object(context)
            {
                // Once that incarnation left its zone, the receipt holds its last-known values.
                let current = self.payment_object_ref(*object_id).zone_change_generation
                    == *zone_change_generation;
                let values = if current {
                    self.chosen_card_values(*object_id)
                } else {
                    *values
                };
                return match characteristic {
                    ObjectCharacteristic::Power => values.power,
                    ObjectCharacteristic::Toughness => values.toughness,
                    ObjectCharacteristic::ManaValue => Some(values.mana_value),
                };
            }
        }
        let (object_id, generation) =
            self.bound_object_identity(object, context, trigger_context)?;
        self.object_characteristic_at_generation(object_id, generation, characteristic)
    }

    /// [`Self::condition_object_identity`], also for a trigger whose stack item does not exist yet
    /// at the first CR 603.4 check.
    fn bound_object_identity(
        &self,
        object: &ConditionObjectRef,
        context: ConditionContext<'_>,
        trigger_context: Option<&TriggerContext>,
    ) -> Option<(ObjectId, u64)> {
        match (object, trigger_context) {
            (ConditionObjectRef::TriggerObject, Some(trigger)) => trigger
                .observed_object
                .map(|observed| (observed.object_id, observed.zone_change_generation)),
            _ => self.condition_object_identity(object.clone(), context),
        }
    }

    /// How many creatures block one exact bound permanent. `None` when the reference binds nothing.
    fn condition_creatures_blocking(
        &self,
        object: &ConditionObjectRef,
        context: ConditionContext<'_>,
        trigger_context: Option<&TriggerContext>,
    ) -> Option<i64> {
        let (object_id, generation) =
            self.bound_object_identity(object, context, trigger_context)?;
        Some(creatures_blocking_count(&self.state, object_id, generation))
    }

    /// CR 608.2h: one exact battlefield incarnation's derived characteristic while it remains on
    /// the battlefield, or that generation's last-known value after it left. This is the single
    /// evaluator for every exact-object characteristic read, so a later permanent reusing the
    /// ObjectId never stands in for the departed one. `None` when the value is undefined
    /// (a noncreature's power) or no last-known information was recorded.
    pub(super) fn object_characteristic_at_generation(
        &self,
        object_id: ObjectId,
        generation: u64,
        characteristic: ObjectCharacteristic,
    ) -> Option<i64> {
        if self.object_is_current_battlefield_generation(object_id, generation) {
            let characteristics = self.characteristics(object_id)?;
            return match characteristic {
                ObjectCharacteristic::Power => characteristics.signed_power,
                ObjectCharacteristic::Toughness => characteristics.signed_toughness,
                ObjectCharacteristic::ManaValue => Some(i64::from(characteristics.mana_value)),
            };
        }
        let lki = &self.state.last_known_information;
        let key = (object_id, generation);
        match characteristic {
            ObjectCharacteristic::Power => lki.power_toughness(&key)?.0,
            ObjectCharacteristic::Toughness => lki.power_toughness(&key)?.1,
            ObjectCharacteristic::ManaValue => lki.mana_value(&key).copied().map(i64::from),
        }
    }

    /// CR 608.2h: who controls one exact battlefield incarnation, or who last controlled it once it
    /// left the battlefield or phased out. `None` when no last-known information was recorded.
    pub(super) fn controller_at_generation(
        &self,
        object_id: ObjectId,
        generation: u64,
    ) -> Option<PlayerId> {
        if self.object_is_current_battlefield_generation(object_id, generation) {
            self.controller_of(object_id)
        } else {
            self.state
                .last_known_information
                .controller(&(object_id, generation))
                .copied()
        }
    }

    /// Every counter on the original source incarnation, using its generation-keyed LKI once it
    /// has left the battlefield.
    fn source_total_counter_count(&self, source: ObjectId, generation: u64) -> u32 {
        let live = self
            .state
            .objects
            .get(&source)
            .filter(|_| self.object_is_current_battlefield_generation(source, generation))
            .map(|object| &object.counters);
        live.or_else(|| {
            self.state
                .last_known_information
                .counters(&(source, generation))
        })
        .map_or(0, |bag| bag.values().copied().fold(0, u32::saturating_add))
    }

    /// Whether one permanent matches a battlefield filter now, relative to `context`'s source.
    pub(super) fn battlefield_permanent_matches_now(
        &self,
        filter: &BattlefieldPermanentFilter,
        object_id: ObjectId,
        context: ConditionContext<'_>,
    ) -> bool {
        self.characteristics(object_id).is_some_and(|c| {
            battlefield_permanent_matches(
                &self.state,
                self.registry,
                filter,
                object_id,
                &c,
                context,
            )
        })
    }

    fn battlefield_matching_characteristics(
        &self,
        filter: &BattlefieldPermanentFilter,
        context: ConditionContext,
    ) -> Vec<(ObjectId, Characteristics)> {
        self.state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .filter(|oid| {
                !filter.exclude_source
                    || *oid != context.source_object_id
                    || self
                        .state
                        .zone_change_generation
                        .get(oid)
                        .copied()
                        .unwrap_or(0)
                        != context.source_zone_change
            })
            .filter_map(|oid| {
                self.characteristics(oid)
                    .map(|characteristics| (oid, characteristics))
            })
            .filter(|(oid, characteristics)| {
                battlefield_permanent_matches(
                    &self.state,
                    self.registry,
                    filter,
                    *oid,
                    characteristics,
                    context,
                )
            })
            .collect()
    }

    /// Every color among the matching permanents (CR 105.2).
    pub(super) fn battlefield_colors(
        &self,
        filter: &BattlefieldPermanentFilter,
        context: ConditionContext,
    ) -> std::collections::HashSet<tricerules_card_model::Color> {
        self.battlefield_matching_characteristics(filter, context)
            .into_iter()
            .flat_map(|(_, characteristics)| characteristics.colors)
            .collect()
    }

    /// One player's [`PlayerPredicate`] fact against the live game state, relative to
    /// `controller`. Resolving recipients and counts share this with `ForPlayers` conditions.
    pub(in crate::engine) fn player_predicate_holds_now(
        &self,
        predicate: PlayerPredicate,
        player: &PlayerState,
        controller: PlayerId,
    ) -> bool {
        player_predicate_holds(
            &self.state,
            predicate,
            player,
            controller,
            |player_id, metric| self.player_comparison_value(player_id, metric),
        )
    }

    fn player_comparison_value(
        &self,
        player_id: PlayerId,
        metric: PlayerComparisonMetric,
    ) -> Option<i64> {
        let player = self
            .state
            .players
            .iter()
            .find(|player| player.id == player_id && !player.has_lost)?;
        Some(match metric {
            PlayerComparisonMetric::LifeTotal => i64::from(player.life),
            PlayerComparisonMetric::HandSize => i64::from(clamp_public_count(player.hand.len())),
            PlayerComparisonMetric::LandCount => {
                self.player_battlefield_type_count(player_id, "Land")
            }
            PlayerComparisonMetric::CreatureCount => {
                self.player_battlefield_type_count(player_id, "Creature")
            }
        })
    }

    fn player_battlefield_type_count(&self, player_id: PlayerId, card_type: &str) -> i64 {
        let count = self
            .state
            .players
            .iter()
            .flat_map(|player| player.battlefield.iter().copied())
            .filter_map(|object_id| self.characteristics(object_id))
            .filter(|characteristics| {
                characteristics.controller == player_id && characteristics.has_type(card_type)
            })
            .count();
        i64::from(clamp_public_count(count))
    }

    /// A battlefield cohort's aggregate as a nonnegative public number, for consumers that
    /// multiply or compare it without signed arithmetic (cost reductions, observed-object counts).
    pub(super) fn battlefield_aggregate_value(
        &self,
        filter: &BattlefieldPermanentFilter,
        aggregate: CohortAggregate,
        context: ConditionContext,
    ) -> u32 {
        let matching = self.battlefield_matching_characteristics(filter, context);
        aggregate_members(&self.state, aggregate, matching).clamp(0, i64::from(u32::MAX)) as u32
    }

    #[cfg(test)]
    fn battlefield_creature_count(
        &self,
        filter: &tricerules_card_model::BattlefieldCreatureCountFilter,
        context: ConditionContext<'_>,
    ) -> u32 {
        self.resolve_quantity(
            &CountExpression::BattlefieldCreatures {
                filter: filter.clone(),
            },
            AmountContext::from_condition(context),
        ) as u32
    }

    pub(super) fn resolve_amount(&self, amount: &Amount, context: AmountContext<'_>) -> u32 {
        match amount {
            Amount::CastCost(value) => {
                if context
                    .stack_item
                    .is_some_and(|item| item.cast_cost_condition_matches(&value.condition))
                {
                    value.if_selected
                } else {
                    value.otherwise
                }
            }
            Amount::Fixed(value) => *value,
            Amount::X => context.chosen_x,
            // CR 608.2h: the trigger event's committed cardinality, captured at collection.
            Amount::EventCount => context
                .stack_item
                .and_then(|item| item.trigger_context.event_count)
                .unwrap_or(0),
            Amount::DivideRoundedDown { amount, divisor } => self
                .resolve_amount(amount, context)
                .checked_div(*divisor)
                .unwrap_or(0),
            Amount::Conditional {
                condition,
                when_true,
                otherwise,
            } => {
                let holds = match condition.own_cast_mana_quantity() {
                    Some(count) => {
                        condition.matches_quantity(self.resolve_quantity(count, context))
                    }
                    None => self.condition_holds(
                        condition,
                        ConditionContext {
                            controller: context.controller,
                            source_object_id: context.source_object_id,
                            source_zone_change: context.source_zone_change,
                            resolving_spell_id: context.resolving_spell_id,
                            stack_item: context.stack_item,
                            previous_effect_result: context.previous_effect_result,
                        },
                    ),
                };
                if holds {
                    *when_true
                } else {
                    *otherwise
                }
            }
            Amount::Count(expression) => self
                .resolve_quantity(expression, context)
                .clamp(0, u32::MAX as i64) as u32,
        }
    }

    /// The cast receipt of one exact permanent incarnation, if a spell became it.
    pub(super) fn entered_spell_cast_receipt(
        &self,
        object_id: ObjectId,
        zone_change_generation: u64,
    ) -> Option<&crate::state::EnteredSpellCastReceipt> {
        self.state
            .entered_spell_cast_receipts
            .get(&object_id)
            .and_then(|by_generation| by_generation.get(&zone_change_generation))
    }

    /// The mana spent to cast the amount's own object (CR 601.2h). The entering
    /// object's intrinsic replacement reads its proposed entry; a resolving spell reads its own
    /// stack receipt; any other reader is an ability of a permanent and reads the receipt of
    /// that exact incarnation. An object that was not cast this way reads no mana.
    fn own_cast_mana_spent(&self, context: AmountContext<'_>) -> crate::state::ManaSpent {
        if let Some(spent) = context.entry_mana_spent {
            return spent;
        }
        if let Some(spell) = context
            .stack_item
            .filter(|item| item.ability_text.is_none() && item.id == context.source_object_id)
        {
            return spell.mana_spent_to_cast;
        }
        self.entered_spell_cast_receipt(context.source_object_id, context.source_zone_change)
            .map(|receipt| receipt.mana_spent)
            .unwrap_or_default()
    }

    /// Signed intermediates are retained until the final nonnegative Amount conversion (CR 107.1b).
    fn resolve_quantity(&self, expression: &CountExpression, context: AmountContext<'_>) -> i64 {
        let condition_context = ConditionContext {
            controller: context.controller,
            source_object_id: context.source_object_id,
            source_zone_change: context.source_zone_change,
            resolving_spell_id: context.resolving_spell_id,
            stack_item: context.stack_item,
            previous_effect_result: context.previous_effect_result,
        };
        match expression {
            // Counted for each affected creature by the layer 7 anthem that uses it.
            CountExpression::AffectedCreatureAttacksThisTurn => 0,
            CountExpression::CastCostPaymentCount { cost } => context
                .entry_cast_cost_receipts
                .iter()
                .find(|receipt| {
                    receipt.group_id.as_ref() == Some(&cost.group_id)
                        && receipt.option_id.as_ref() == Some(&cost.option_id)
                })
                .and_then(|receipt| receipt.multikicker.as_ref())
                .filter(|receipt| context.entry_cast_cost_origin == Some(&receipt.origin))
                .map_or(0, |receipt| i64::from(receipt.repetitions)),
            CountExpression::ManaColorsSpentToCast => {
                i64::from(self.own_cast_mana_spent(context).colors.count())
            }
            CountExpression::ManaSpentToCast => {
                i64::try_from(self.own_cast_mana_spent(context).total).unwrap_or(i64::MAX)
            }
            CountExpression::TriggeringSpellManaColorsSpent => context
                .stack_item
                .and_then(|item| item.trigger_context.triggering_spell_mana_colors_spent)
                .map_or(0, |colors| i64::from(colors.count())),
            CountExpression::PlayersWhoLostLifeThisTurn { players } => self
                .state
                .players
                .iter()
                .filter(|player| {
                    relative_player_set_contains(
                        &self.state,
                        *players,
                        context.controller,
                        player.id,
                    ) && self.state.turn_history.current.player(player.id).life_lost > 0
                })
                .count()
                .try_into()
                .unwrap_or(i64::MAX),
            CountExpression::SpellsCastThisTurn {
                players,
                filter,
                exclude_source,
            } => spell_cast_count(
                &self.state,
                *players,
                filter,
                context.controller,
                context.stack_item,
                *exclude_source,
            ) as i64,
            CountExpression::CardsInHand { players } => selected_hand_size(
                &self.state,
                *players,
                context.controller,
                context.stack_item.map(|item| item.targets.as_slice()),
                context
                    .stack_item
                    .and_then(|item| item.trigger_context.affected_player),
                context.resolving_spell_id,
            )
            .map_or(0, i64::from),
            CountExpression::CardsInHandForRecipient => selected_hand_size(
                &self.state,
                ConditionPlayerSet::AffectedPlayer,
                context.controller,
                None,
                context.affected_player,
                context.resolving_spell_id,
            )
            .map_or(0, i64::from),
            CountExpression::BattlefieldCreatures { .. } => battlefield_quantity_value(
                &self.state,
                self.registry,
                expression,
                condition_context,
                |oid| self.characteristics(oid),
            )
            .unwrap_or(0),
            // A resolving triggered ability keeps the object its event observed.
            CountExpression::Cohort { cohort, aggregate } => cohort_value(
                &self.state,
                self.registry,
                cohort,
                *aggregate,
                condition_context,
                context
                    .stack_item
                    .and_then(|item| item.trigger_context.observed_object),
                live_cohort_readers(&self.state, self.registry, |oid| self.characteristics(oid)),
            )
            .unwrap_or(0),
            CountExpression::ControlledNoncreatureArtifactManaValueSum => i64::from(
                self.state
                    .players
                    .iter()
                    .flat_map(|player| player.battlefield.iter().copied())
                    .filter_map(|oid| self.characteristics(oid))
                    .filter(|c| {
                        c.controller == context.controller && c.is_artifact() && !c.is_creature()
                    })
                    .fold(0_u32, |total, c| total.saturating_add(c.mana_value)),
            ),
            // An amount reads a missing or undefined characteristic as 0.
            CountExpression::ObjectCharacteristic {
                object,
                characteristic,
            } => self
                .condition_object_characteristic(object, *characteristic, condition_context, None)
                .unwrap_or(0),
            CountExpression::CreaturesBlocking { object } => self
                .condition_creatures_blocking(object, condition_context, None)
                .unwrap_or(0),
            CountExpression::SourceCounterCount { counter } => {
                i64::from(self.source_counter_count(
                    context.source_object_id,
                    context.source_zone_change,
                    *counter,
                ))
            }
            CountExpression::AttachedObjectCounterKindCount { counter } => {
                super::targeting::attached_object_identity(
                    &self.state,
                    context.source_object_id,
                    context.source_zone_change,
                )
                .map_or(0, |(object_id, generation)| {
                    i64::from(self.source_counter_count(object_id, generation, *counter))
                })
            }
            CountExpression::DamagePreventedThisWay => context
                .stack_item
                .and_then(|item| item.trigger_context.damage_prevention_shield)
                .and_then(|shield| self.state.prevented_damage_tallies.get(&shield))
                .map_or(0, |prevented| i64::from(*prevented)),
            CountExpression::AttachedObjectCounterCount => {
                unreachable!("registry rejects attached-object counter counts outside attached static modifiers")
            }
            CountExpression::DeclaredAttackers { players, filter } => i64::from(
                declared_attackers_count(&self.state, *players, filter, condition_context),
            ),
            CountExpression::Affine { constant, terms } => {
                terms.iter().fold(*constant as i64, |value, term| {
                    value.saturating_add(
                        (term.coefficient as i64)
                            .saturating_mul(self.resolve_quantity(&term.quantity, context)),
                    )
                })
            }
            CountExpression::CreatureDeathsThisTurn => {
                self.state.turn_history.current.creatures_died as i64
            }
            CountExpression::CreatureDeathsUnderControlThisTurn { players } => {
                creature_deaths_under_control(&self.state, *players, context.controller)
            }
            CountExpression::CardsDrawnThisTurn { players } => {
                self.cards_drawn_this_turn_count(*players, context.controller) as i64
            }
            CountExpression::PlayerLifeAggregate {
                players: RelativePlayerSet::TargetedPlayer { group_index, .. },
                ..
            } => selected_condition_player(
                ConditionPlayerSet::ChosenTarget {
                    group_index: *group_index,
                    target_index: 0,
                },
                context.stack_item.map(|item| item.targets.as_slice()),
                None,
            )
            .and_then(|target| {
                self.state
                    .players
                    .iter()
                    .find(|player| player.id == target && !player.has_lost)
            })
            .map_or(0, |player| i64::from(player.life)),
            CountExpression::PlayerLifeAggregate { players, aggregate } => {
                live_player_life_aggregate(&self.state, *players, *aggregate, context.controller)
                    .map_or(0, i64::from)
            }
            CountExpression::CardsMatchingResult { filter } => context
                .previous_effect_result
                .zip(context.stack_item)
                .map_or(0, |(previous, top)| {
                    super::resolution::card_result_count(self, top, previous, filter)
                }) as i64,
            CountExpression::CardsMatchingResultForAffectedPlayer { filter } => context
                .previous_effect_result
                .zip(context.stack_item)
                .zip(context.affected_player)
                .map_or(0, |((previous, top), player)| {
                    super::resolution::card_result_count_for_player(
                        self, top, previous, filter, player,
                    )
                })
                as i64,
            CountExpression::CardResultCharacteristicSum {
                filter,
                characteristic,
            } => context
                .previous_effect_result
                .zip(context.stack_item)
                .map_or(0, |(previous, top)| {
                    super::resolution::card_result_characteristic_sum(
                        self,
                        top,
                        previous,
                        filter,
                        *characteristic,
                    )
                }),
            CountExpression::PlayersInGame { players } => {
                i64::from(live_player_count(&self.state, *players, context.controller))
            }
            CountExpression::PlayersMatching { players, predicate } => i64::from(
                matching_player_count(&self.state, *players, context.controller, |player| {
                    self.player_predicate_holds_now(*predicate, player, context.controller)
                }),
            ),
            CountExpression::PermanentCardsEnteredGraveyardThisTurn {
                players,
                permanent_type,
            } => i64::from(permanent_history_count(
                &self.state,
                self.state
                    .turn_history
                    .current
                    .permanent_cards_entered_graveyard(),
                *players,
                *permanent_type,
                context.controller,
            )),
            CountExpression::PermanentsSacrificedThisTurn {
                players,
                permanent_type,
            } => i64::from(permanent_history_count(
                &self.state,
                &self.state.turn_history.current.permanents_sacrificed,
                *players,
                *permanent_type,
                context.controller,
            )),
            CountExpression::SpellsCastLastTurn {
                players,
                aggregate,
                filter,
            } => i64::from(spells_cast_last_turn_count(
                &self.state,
                *players,
                filter,
                *aggregate,
                context.controller,
            )),
            CountExpression::ControllerSpeed => {
                super::speed::speed_value(&self.state, context.controller)
            }
            CountExpression::ControllerLifeAboveStartingTotal => {
                life_above_starting_total(&self.state, context.controller)
            }
            CountExpression::CrimesCommittedThisTurn { players } => i64::from(
                crimes_committed_count(&self.state, *players, context.controller),
            ),
            CountExpression::PermanentsEnteredThisTurn {
                controllers,
                filter,
            } => i64::from(permanent_facts_count(
                &self.state,
                &self.state.turn_history.current.permanents_entered,
                *controllers,
                filter,
                condition_context,
            )),
            CountExpression::PermanentsLeftBattlefieldThisTurn {
                controllers,
                filter,
            } => i64::from(permanent_facts_count(
                &self.state,
                &self.state.turn_history.current.permanents_left_battlefield,
                *controllers,
                filter,
                condition_context,
            )),
            CountExpression::OpponentsAttacked { window } => i64::from(opponents_attacked_count(
                &self.state,
                *window,
                condition_context.controller,
            )),
            CountExpression::TappedForSourceKeywordThisTurn { keyword, filter } => i64::from(
                tapped_for_source_keyword_count(&self.state, *keyword, filter, condition_context),
            ),
            CountExpression::SourceTotalCounterCount => {
                i64::from(self.source_total_counter_count(
                    context.source_object_id,
                    context.source_zone_change,
                ))
            }
            CountExpression::Devotion { color } => {
                i64::from(super::characteristics::devotion_value(
                    &self.state,
                    self.registry,
                    context.controller,
                    *color,
                    None,
                ))
            }
            CountExpression::UnlockedRoomDoorCount { controllers } => i64::from(
                unlocked_room_door_count(&self.state, *controllers, context.controller),
            ),
            CountExpression::PermanentsGainedThisWay => context
                .previous_effect_result
                .and_then(|previous| {
                    previous.published_count(
                        tricerules_card_model::primitives::CountResultKind::PermanentsGained,
                    )
                })
                .map_or(0, i64::from),
            CountExpression::ProgramInputCount => context
                .previous_effect_result
                .and_then(|previous| {
                    match previous
                        .value(|value| matches!(value, crate::state::ProgramValue::Count(_)))
                    {
                        Some(crate::state::ProgramValue::Count(value)) => Some(*value),
                        _ => None,
                    }
                })
                .map_or(0, i64::from),
            // CR 800.4i: a player who has left still took, or did not take, the action.
            CountExpression::ProgramInputPlayerCount { outcome: filter } => context
                .previous_effect_result
                .and_then(|previous| {
                    match previous.value(|value| {
                        matches!(value, crate::state::ProgramValue::PlayerOutcomes(_))
                    }) {
                        Some(crate::state::ProgramValue::PlayerOutcomes(outcomes)) => Some(
                            outcomes
                                .iter()
                                .filter(|outcome| outcome.matches(*filter))
                                .count() as i64,
                        ),
                        _ => None,
                    }
                })
                .unwrap_or(0),
            CountExpression::BoundCardResultCount { .. } => {
                unreachable!("BoundCardResultCount must be lowered before runtime evaluation")
            }
            CountExpression::MaximumCardsMatchingResult { filter } => context
                .previous_effect_result
                .zip(context.stack_item)
                .map_or(0, |(previous, top)| {
                    super::resolution::card_result_maximum(self, top, previous, filter)
                }) as i64,
        }
    }

    /// Read one exact object's current public characteristics, or generation-keyed LKI after it
    /// leaves the battlefield. Missing numerical information is 0 under CR 107.2.
    pub(super) fn object_power_toughness(
        &self,
        oid: u32,
        zone_change_generation: u64,
    ) -> (i64, i64) {
        if self.object_is_current_battlefield_generation(oid, zone_change_generation) {
            return self
                .characteristics(oid)
                .map(|c| (c.signed_power.unwrap_or(0), c.signed_toughness.unwrap_or(0)))
                .unwrap_or((0, 0));
        }
        self.state
            .last_known_information
            .power_toughness(&(oid, zone_change_generation))
            .map(|(power, toughness)| (power.unwrap_or(0), toughness.unwrap_or(0)))
            .unwrap_or((0, 0))
    }

    /// Read a keyword from one exact battlefield incarnation, using generation-keyed LKI after
    /// it leaves. Callers that consume a chosen object's characteristics must not fall through
    /// to a later permanent that reuses the same ObjectId.
    pub(super) fn object_has_keyword_at_generation(
        &self,
        oid: u32,
        zone_change_generation: u64,
        keyword: Keyword,
    ) -> bool {
        let is_same_battlefield_object =
            self.object_is_current_battlefield_generation(oid, zone_change_generation);
        if is_same_battlefield_object {
            return self.effective_has_keyword(oid, keyword);
        }

        self.state
            .last_known_information
            .keywords(&(oid, zone_change_generation))
            .is_some_and(|keywords| keywords.contains(&keyword))
    }

    /// CR 608.2h: read the exact source incarnation's current public characteristics, or its
    /// generation-keyed LKI after it leaves. Missing numerical information is 0 under CR 107.2.
    pub(super) fn source_power_toughness(&self, context: AmountContext<'_>) -> (i64, i64) {
        self.object_power_toughness(context.source_object_id, context.source_zone_change)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn life_changed_this_turn(
        state: &GameState,
        players: ConditionPlayerSet,
        change: LifeChangeKind,
        quantifier: PlayerQuantifier,
        controller: PlayerId,
        targets: Option<&[StackTarget]>,
        affected_player: Option<PlayerId>,
    ) -> bool {
        for_players_holds(
            state,
            players,
            quantifier,
            controller,
            targets,
            affected_player,
            |player| {
                player_predicate_holds(
                    state,
                    PlayerPredicate::LifeChangedThisTurn { change },
                    player,
                    controller,
                    |_, _| None,
                )
            },
        )
    }

    #[test]
    fn zenith_multicolor_filter_counts_distinct_colors_and_conjoins_predicates() {
        let engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            330_001,
            &[0, 1],
            20,
        )
        .unwrap();
        let state = &engine.state;
        let mut fact = crate::state::SpellCastFact {
            cast_method: SpellCastMethod::Normal,
            occurrence: StackObjectRef {
                object_id: 99,
                zone_change_generation: Some(1),
            },
            caster: 20,
            origin: Zone::Hand,
            face_index: 0,
            types: vec!["Instant".into()],
            colors: vec![],
            all_creature_types: false,
            mana_value: 2,
            mana_spent: 2,
            mana_colors_spent: Default::default(),
            mana_producers: vec![],
            matched_card_types: vec![CardTypeFilter::Instant],
            targeted_permanent_types: vec![],
            sole_target: None,
            ordinal: 1,
        };
        let mut filter = SpellCastFilter {
            is_multicolored: true,
            ..Default::default()
        };
        for (colors, expected) in [
            (vec![], false),
            (vec![Color::Red], false),
            (vec![Color::Red, Color::Red], false),
            (vec![Color::Red, Color::Blue, Color::Red], true),
        ] {
            fact.colors = colors;
            assert_eq!(spell_cast_matches(state, &filter, &fact, 20), expected);
            assert!(spell_cast_matches(
                state,
                &SpellCastFilter::default(),
                &fact,
                20
            ));
        }
        filter.is_color = Some(Color::Green);
        assert!(!spell_cast_matches(state, &filter, &fact, 20));
        filter.is_color = Some(Color::Blue);
        filter.card_type = Some(CardTypeFilter::Creature);
        assert!(!spell_cast_matches(state, &filter, &fact, 20));
        filter.card_type = Some(CardTypeFilter::Instant);
        filter.any_of = Some(vec![SpellCastFilter {
            origin: Some(SpellCastOrigin::Exile),
            ..Default::default()
        }]);
        assert!(!spell_cast_matches(state, &filter, &fact, 20));
        fact.origin = Zone::Exile;
        assert!(spell_cast_matches(state, &filter, &fact, 20));
    }

    #[test]
    fn issue_189_controller_relative_departure_condition_is_available() {
        let data = r#"(id: "departure_probe", name: "Departure Probe", face_id: "departure_probe", types: ["Instant"],
            cast_conditions: [ForPlayers(players: Relative(Controller), quantifier: Any, predicate: PermanentLeftBattlefieldThisTurn)],
            spell_effect: [GainLife(amount: 1)])"#;
        let registry = CardRegistry::from_chunks_and_tokens(&[data], &[])
            .expect("controller-relative permanent departure condition");
        assert!(matches!(
            registry
                .get("departure_probe")
                .unwrap()
                .primary_face()
                .cast_conditions[0],
            GameCondition::ForPlayers {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
                quantifier: PlayerQuantifier::Any,
                predicate: PlayerPredicate::PermanentLeftBattlefieldThisTurn
            }
        ));
    }

    #[test]
    fn issue_561_object_in_combat_reads_the_bound_live_incarnation() {
        use tricerules_card_model::CombatRole;
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            561_001,
            &[0, 1],
            20,
        )
        .unwrap();
        let creature = engine.state.players[0].library.pop_back().unwrap();
        engine.state.objects.get_mut(&creature).unwrap().zone = Zone::Battlefield;
        engine.state.players[0].battlefield.push(creature);
        let generation = engine
            .state
            .zone_change_generation
            .get(&creature)
            .copied()
            .unwrap_or(0);
        let context = ConditionContext {
            controller: 0,
            source_object_id: creature,
            source_zone_change: generation,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let holds = |engine: &GameEngine, role| {
            engine.condition_holds(
                &GameCondition::ObjectInCombat {
                    object: ConditionObjectRef::Source,
                    role,
                },
                context,
            )
        };
        assert!(!holds(&engine, CombatRole::Attacking), "no combat yet");
        engine.state.combat = Some(CombatState {
            attacking: vec![creature],
            attackers_declared: true,
            ..Default::default()
        });
        assert!(holds(&engine, CombatRole::Attacking));
        assert!(holds(&engine, CombatRole::AttackingOrBlocking));
        assert!(!holds(&engine, CombatRole::Blocking));
        // CR 400.7: a later incarnation of the same object is not the bound attacker.
        engine
            .state
            .zone_change_generation
            .insert(creature, generation + 1);
        assert!(!holds(&engine, CombatRole::Attacking));
        engine
            .state
            .zone_change_generation
            .insert(creature, generation);
        // CR 506.4: an object off the battlefield holds no combat role.
        engine.state.objects.get_mut(&creature).unwrap().zone = Zone::Graveyard;
        assert!(!holds(&engine, CombatRole::Attacking));
    }

    #[test]
    fn issue_543_for_players_quantifies_each_in_game_player() {
        let mut engine = GameEngine::new_with_default_decks(
            tricerules_cards::registry::global(),
            543_001,
            &[0, 1],
            20,
        )
        .unwrap();
        engine.state.players.push(PlayerState::new(2, 20));
        let context = ConditionContext {
            controller: 0,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let holds = |engine: &GameEngine, quantifier, predicate| {
            engine.condition_holds(
                &GameCondition::ForPlayers {
                    players: ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
                    quantifier,
                    predicate,
                },
                context,
            )
        };
        let attacked = PlayerPredicate::AttackedThisTurn;
        let more_life = PlayerPredicate::HasMoreThanController {
            metric: PlayerComparisonMetric::LifeTotal,
        };

        assert!(!holds(&engine, PlayerQuantifier::Any, attacked));
        engine.state.turn_history.current.player_mut(1).attacked = true;
        assert!(holds(&engine, PlayerQuantifier::Any, attacked));
        assert!(!holds(&engine, PlayerQuantifier::All, attacked));

        engine.state.players[1].life = 21;
        assert!(holds(&engine, PlayerQuantifier::Any, more_life));
        assert!(!holds(&engine, PlayerQuantifier::All, more_life));

        // CR 800.4a: a player who left the game is no longer one of the selected opponents.
        engine.state.players[2].has_lost = true;
        assert!(holds(&engine, PlayerQuantifier::All, attacked));
        assert!(holds(&engine, PlayerQuantifier::All, more_life));
        engine.state.players[1].has_lost = true;
        for quantifier in [PlayerQuantifier::Any, PlayerQuantifier::All] {
            assert!(!holds(&engine, quantifier, attacked));
            assert!(!holds(&engine, quantifier, more_life));
        }
    }

    #[test]
    fn issue_189_departures_are_committed_controller_relative_and_reset_per_turn() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            189_001,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&["grizzly_bears", "serra_angel"], "forest"),
                deck_with_cards(&[], "island"),
            ]),
            true,
        )
        .unwrap();
        engine.state.players.push(PlayerState::new(2, 20));
        let context = ConditionContext {
            controller: 0,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let holds = |engine: &GameEngine, controllers| {
            engine.condition_holds(
                &GameCondition::ForPlayers {
                    players: ConditionPlayerSet::Relative(controllers),
                    quantifier: PlayerQuantifier::Any,
                    predicate: PlayerPredicate::PermanentLeftBattlefieldThisTurn,
                },
                context,
            )
        };

        assert!(!holds(&engine, RelativePlayerSet::All));
        let land = move_to_battlefield(&mut engine, 0, "forest");
        engine
            .commit_observed_zone_move(land, Zone::Hand, None, &mut Vec::new())
            .unwrap();
        assert!(holds(&engine, RelativePlayerSet::Controller));
        assert!(!holds(&engine, RelativePlayerSet::Opponents));

        engine.state.turn_history.finish_turn();
        assert!(!holds(&engine, RelativePlayerSet::All));
        assert!(engine
            .state
            .turn_history
            .previous
            .permanent_left_battlefield(0));

        let token = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let token_face = engine
            .registry
            .get("grizzly_bears")
            .unwrap()
            .primary_face()
            .clone();
        let token_object = engine.state.objects.get_mut(&token).unwrap();
        token_object.base_controller = 1;
        token_object.controller = 1;
        token_object.token_origin = Some(CopiableValues {
            prototyped: false,
            source_card_id: "grizzly_bears".into(),
            source_face_index: 0,
            face: token_face,
            room_faces: None,
            display_name: "Grizzly Bears".into(),
        });
        engine
            .state
            .death_replacement_effects
            .push(ActiveDeathReplacement {
                source: Default::default(),
                object_id: token,
                zone_change_generation: 0,
            });
        engine
            .commit_observed_zone_move(token, Zone::Graveyard, None, &mut Vec::new())
            .unwrap();
        assert_eq!(engine.state.objects[&token].zone, Zone::Exile);
        assert!(!holds(&engine, RelativePlayerSet::Controller));
        assert!(holds(&engine, RelativePlayerSet::Opponents));

        let nontoken = move_to_battlefield(&mut engine, 0, "serra_angel");
        let nontoken_object = engine.state.objects.get_mut(&nontoken).unwrap();
        nontoken_object.base_controller = 2;
        nontoken_object.controller = 2;
        engine
            .commit_observed_zone_move(nontoken, Zone::Graveyard, None, &mut Vec::new())
            .unwrap();
        assert!(engine
            .state
            .turn_history
            .current
            .permanent_left_battlefield(2));
        assert!(holds(&engine, RelativePlayerSet::Opponents));
        assert!(holds(&engine, RelativePlayerSet::All));
    }

    #[test]
    fn issue_168_celebration_excludes_land_entries() {
        let data = r#"(id: "entry_probe", name: "Entry Probe", face_id: "entry_probe", types: ["Instant"],
            cast_conditions: [Quantity(
              count: PermanentsEnteredThisTurn(
                controllers: Controller,
                filter: (excluded_types: [Land]),
              ),
              min: Some(2),
            )],
            spell_effect: [GainLife(amount: 1)])"#;
        let registry = CardRegistry::from_chunks_and_tokens(&[data], &[]).unwrap();
        let condition = &registry
            .get("entry_probe")
            .unwrap()
            .primary_face()
            .cast_conditions[0];
        let decks = Some(vec![
            deck_with_cards(&[], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            168001,
            &[0, 1],
            20,
            decks,
            true,
        )
        .unwrap();
        let land = move_to_battlefield(&mut engine, 0, "forest");
        engine.record_committed_events(&[GameEvent::EntersBattlefield {
            object_id: land,
            chosen_x: 0,
            entry_cause: None,
        }]);
        engine.record_committed_events(&[GameEvent::EntersBattlefield {
            object_id: land,
            chosen_x: 0,
            entry_cause: None,
        }]);
        let context = ConditionContext {
            controller: 0,
            source_object_id: land,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        assert!(
            !engine.condition_holds(condition, context),
            "lands must not enable Celebration"
        );
    }

    fn issue_167_condition(
        kind: &str,
        players: &str,
        card_type: &str,
        count: u32,
    ) -> GameCondition {
        let data = format!(
            r#"(id: "history_probe", name: "History Probe", face_id: "history_probe", types: ["Instant"],
            cast_conditions: [Quantity(count: {kind}(players: {players}, permanent_type: {card_type}), min: Some({count}), max: Some({count}))],
            spell_effect: [GainLife(amount: 1)])"#
        );
        let registry =
            CardRegistry::from_chunks_and_tokens(&[&data], &[]).expect("history vocabulary");
        registry
            .get("history_probe")
            .unwrap()
            .primary_face()
            .cast_conditions[0]
            .clone()
    }

    fn issue_167_holds(
        engine: &GameEngine,
        kind: &str,
        players: &str,
        card_type: &str,
        count: u32,
    ) -> bool {
        engine.condition_holds(
            &issue_167_condition(kind, players, card_type, count),
            ConditionContext {
                controller: 0,
                source_object_id: 0,
                source_zone_change: 0,
                resolving_spell_id: None,
                stack_item: None,
                previous_effect_result: None,
            },
        )
    }

    #[test]
    fn issue_167_graveyard_entries_remember_occurrences_and_destination_card_types() {
        let mut engine = quantity_engine();
        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let land = move_to_battlefield(&mut engine, 0, "island");
        let kind = "PermanentCardsEnteredGraveyardThisTurn";
        assert!(issue_167_holds(&engine, kind, "Controller", "None", 0));
        for oid in [bear, land] {
            super::super::resolution::move_object_to_zone(
                &mut engine.state,
                engine.registry,
                oid,
                Zone::Graveyard,
                None,
            )
            .unwrap();
        }
        assert!(issue_167_holds(&engine, kind, "Controller", "None", 2));
        assert!(issue_167_holds(
            &engine,
            kind,
            "Controller",
            "Some(Creature)",
            1
        ));
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            bear,
            Zone::Hand,
            None,
        )
        .unwrap();
        assert!(issue_167_holds(&engine, kind, "Controller", "None", 2));
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            bear,
            Zone::Graveyard,
            None,
        )
        .unwrap();
        assert!(issue_167_holds(
            &engine,
            kind,
            "Controller",
            "Some(Creature)",
            2
        ));
        assert_eq!(
            engine.state.turn_history.current.creatures_died, 0,
            "entries do not manufacture death events"
        );
        engine.state.turn_history.finish_turn();
        assert!(issue_167_holds(&engine, kind, "Controller", "None", 0));
    }

    #[test]
    fn issue_167_sacrifice_history_is_actor_relative_and_uses_event_types() {
        let mut engine = quantity_engine();
        engine.state.players.push(PlayerState::new(2, 20));
        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            bear,
            Zone::Battlefield,
            Some(2),
        )
        .unwrap();
        let source = engine.trigger_source_snapshot(bear).unwrap();
        let died =
            super::super::resolution::sacrifice_permanent(&mut engine.state, engine.registry, bear)
                .unwrap();
        engine.fire_triggers(&sacrifice_events(source, true, 2, died), &mut Vec::new());
        let kind = "PermanentsSacrificedThisTurn";
        assert!(issue_167_holds(&engine, kind, "Controller", "None", 0));
        assert!(issue_167_holds(
            &engine,
            kind,
            "Opponents",
            "Some(Creature)",
            1
        ));
        assert!(issue_167_holds(&engine, kind, "All", "Some(Artifact)", 0));
        assert!(issue_167_holds(
            &engine,
            "PermanentCardsEnteredGraveyardThisTurn",
            "Controller",
            "Some(Creature)",
            1
        ));
        assert_eq!(engine.state.turn_history.current.creatures_died, 1);
        engine.state.turn_history.finish_turn();
        assert!(issue_167_holds(&engine, kind, "All", "None", 0));
    }

    #[test]
    fn issue_167_tokens_replacements_and_nonsacrifice_moves_remain_distinct() {
        for token in [false, true] {
            for replaced in [false, true] {
                let mut engine = quantity_engine();
                let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
                if token {
                    let face = engine
                        .registry
                        .get("grizzly_bears")
                        .unwrap()
                        .primary_face()
                        .clone();
                    engine.state.objects.get_mut(&bear).unwrap().token_origin =
                        Some(CopiableValues {
                            prototyped: false,
                            source_card_id: "grizzly_bears".into(),
                            source_face_index: 0,
                            face,
                            room_faces: None,
                            display_name: "Grizzly Bears".into(),
                        });
                }
                if replaced {
                    engine.state.death_replacement_effects.push(
                        crate::state::ActiveDeathReplacement {
                            source: Default::default(),
                            object_id: bear,
                            zone_change_generation: 0,
                        },
                    );
                }
                let source = engine.trigger_source_snapshot(bear).unwrap();
                // Prospective trigger collection must not record history.
                engine.collect_event_triggers(&sacrifice_events(
                    source.clone(),
                    true,
                    0,
                    !replaced,
                ));
                assert!(issue_167_holds(
                    &engine,
                    "PermanentsSacrificedThisTurn",
                    "Controller",
                    "None",
                    0
                ));
                let died = super::super::resolution::sacrifice_permanent(
                    &mut engine.state,
                    engine.registry,
                    bear,
                )
                .unwrap();
                engine.fire_triggers(&sacrifice_events(source, true, 0, died), &mut Vec::new());
                assert!(issue_167_holds(
                    &engine,
                    "PermanentsSacrificedThisTurn",
                    "Controller",
                    "Some(Creature)",
                    1
                ));
                assert!(issue_167_holds(
                    &engine,
                    "PermanentCardsEnteredGraveyardThisTurn",
                    "Controller",
                    "None",
                    u32::from(!token && !replaced)
                ));
                assert_eq!(
                    engine.state.turn_history.current.creatures_died,
                    u32::from(!replaced)
                );
                let land = move_to_battlefield(&mut engine, 0, "island");
                super::super::resolution::put_permanent_in_graveyard(
                    &mut engine.state,
                    engine.registry,
                    land,
                )
                .unwrap();
                assert!(
                    issue_167_holds(
                        &engine,
                        "PermanentsSacrificedThisTurn",
                        "Controller",
                        "None",
                        1
                    ),
                    "legend/direct moves are not sacrifices"
                );
            }
        }
    }

    #[test]
    fn issue_167_animation_and_copy_types_do_not_leak_into_destination_history() {
        let mut engine = quantity_engine();
        let land = move_to_battlefield(&mut engine, 0, "island");
        engine.state.continuous_effects.push(ContinuousEffect {
            source_id: None,
            affected: AffectedScope::Single(land),
            kind: ContinuousEffectKind::Layer4AddTypes(tricerules_card_model::TypeLineAddition {
                all_creature_types: false,
                artifact_types: Vec::new(),
                land_types: Vec::new(),
                card_types: vec![PermanentTypeFilter::Artifact, PermanentTypeFilter::Creature],
                creature_types: vec![],
            }),
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
            trigger_grant_origin: None,
        });
        let source = engine.trigger_source_snapshot(land).unwrap();
        let died =
            super::super::resolution::sacrifice_permanent(&mut engine.state, engine.registry, land)
                .unwrap();
        engine.fire_triggers(&sacrifice_events(source, true, 0, died), &mut Vec::new());
        assert!(issue_167_holds(
            &engine,
            "PermanentsSacrificedThisTurn",
            "Controller",
            "Some(Artifact)",
            1
        ));
        assert!(issue_167_holds(
            &engine,
            "PermanentCardsEnteredGraveyardThisTurn",
            "Controller",
            "Some(Creature)",
            0
        ));
        assert!(issue_167_holds(
            &engine,
            "PermanentCardsEnteredGraveyardThisTurn",
            "Controller",
            "Some(Land)",
            1
        ));

        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        engine.state.objects.get_mut(&bear).unwrap().copiable_values = Some(CopiableValues {
            prototyped: false,
            source_card_id: "island".into(),
            source_face_index: 0,
            face: engine
                .registry
                .get("island")
                .unwrap()
                .primary_face()
                .clone(),
            room_faces: None,
            display_name: "Island".into(),
        });
        let source = engine.trigger_source_snapshot(bear).unwrap();
        let died =
            super::super::resolution::sacrifice_permanent(&mut engine.state, engine.registry, bear)
                .unwrap();
        engine.fire_triggers(&sacrifice_events(source, false, 0, died), &mut Vec::new());
        assert!(issue_167_holds(
            &engine,
            "PermanentsSacrificedThisTurn",
            "Controller",
            "Some(Land)",
            2
        ));
        assert!(issue_167_holds(
            &engine,
            "PermanentCardsEnteredGraveyardThisTurn",
            "Controller",
            "Some(Creature)",
            1
        ));
        assert_eq!(engine.state.turn_history.current.creatures_died, 1);
    }

    #[test]
    fn issue_167_static_conditions_share_live_history_queries() {
        let mut engine = quantity_engine();
        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let land = move_to_battlefield(&mut engine, 0, "island");
        for kind in [
            "PermanentCardsEnteredGraveyardThisTurn",
            "PermanentsSacrificedThisTurn",
        ] {
            engine.state.continuous_effects.push(ContinuousEffect {
                source_id: Some(bear),
                affected: AffectedScope::Single(bear),
                kind: ContinuousEffectKind::PtModify {
                    delta_power: 1,
                    delta_toughness: 0,
                },
                condition: Some(issue_167_condition(kind, "Controller", "None", 1)),
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 1,
                trigger_grant_origin: None,
            });
        }
        assert_eq!(engine.effective_power(bear), Some(2));
        let source = engine.trigger_source_snapshot(land).unwrap();
        let died =
            super::super::resolution::sacrifice_permanent(&mut engine.state, engine.registry, land)
                .unwrap();
        engine.fire_triggers(&sacrifice_events(source, false, 0, died), &mut Vec::new());
        assert_eq!(engine.effective_power(bear), Some(4));
        engine.state.turn_history.finish_turn();
        assert_eq!(engine.effective_power(bear), Some(2));
    }

    fn quantity_context(source: ObjectId) -> AmountContext<'static> {
        AmountContext {
            affected_player: None,
            entry_cast_cost_receipts: &[],
            entry_cast_cost_origin: None,
            entry_mana_spent: None,
            stack_item: None,
            controller: 0,
            source_object_id: source,
            source_zone_change: 0,
            resolving_spell_id: None,
            chosen_x: 0,
            previous_effect_result: None,
        }
    }

    #[test]
    fn multikicker_entry_query_matches_definition_face_revision_and_semantic_kind() {
        use crate::state::{CastCostAbilityOrigin, CastCostReceipt, MultikickerPaymentReceipt};
        let engine = quantity_engine();
        let group_id = tricerules_card_model::ChoiceId::new("multikicker").unwrap();
        let option_id = tricerules_card_model::ChoiceId::new("kick").unwrap();
        let origin = CastCostAbilityOrigin {
            original_card_id: "paid_definition".into(),
            face_id: tricerules_card_model::CardFaceId::new("paid_face").unwrap(),
            copy_revision: 0,
        };
        let receipt = CastCostReceipt {
            group_index: 0,
            option_index: 0,
            group_id: Some(group_id.clone()),
            option_id: Some(option_id.clone()),
            object_cost_kind: None,
            multikicker: Some(MultikickerPaymentReceipt {
                repetitions: 3,
                origin: origin.clone(),
            }),
            label: "private linked receipt".into(),
            objects: vec![],
            gift_recipient: None,
        };
        let expression = CountExpression::CastCostPaymentCount {
            cost: tricerules_card_model::CastCostOptionRef {
                group_id,
                option_id,
            },
        };
        for (effective_origin, expected) in [
            (origin.clone(), 3),
            (
                CastCostAbilityOrigin {
                    original_card_id: "foreign_definition".into(),
                    ..origin.clone()
                },
                0,
            ),
            (
                CastCostAbilityOrigin {
                    face_id: tricerules_card_model::CardFaceId::new("foreign_face").unwrap(),
                    ..origin.clone()
                },
                0,
            ),
            (
                CastCostAbilityOrigin {
                    copy_revision: 1,
                    ..origin.clone()
                },
                0,
            ),
        ] {
            let receipts = [receipt.clone()];
            let context = AmountContext {
                affected_player: None,
                entry_cast_cost_receipts: &receipts,
                entry_cast_cost_origin: Some(&effective_origin),
                ..quantity_context(1)
            };
            assert_eq!(engine.resolve_quantity(&expression, context), expected);
        }
        let ordinary = [CastCostReceipt {
            multikicker: None,
            ..receipt
        }];
        let context = AmountContext {
            affected_player: None,
            entry_cast_cost_receipts: &ordinary,
            entry_cast_cost_origin: Some(&origin),
            ..quantity_context(1)
        };
        assert_eq!(
            engine.resolve_quantity(&expression, context),
            0,
            "ordinary kicker/bargain local ID collisions are not Multikicker history"
        );
    }

    fn quantity_engine() -> GameEngine {
        GameEngine::new(
            tricerules_cards::registry::global(),
            165_001,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&["grizzly_bears", "serra_angel"], "island"),
                deck_with_cards(&[], "forest"),
            ]),
            true,
        )
        .unwrap()
    }

    #[test]
    fn player_life_aggregate_count_uses_live_signed_totals_and_clamps_only_the_amount() {
        let mut engine = quantity_engine();
        let all_maximum = CountExpression::PlayerLifeAggregate {
            players: RelativePlayerSet::All,
            aggregate: PlayerLifeAggregate::Maximum,
        };
        let opponents_maximum = CountExpression::PlayerLifeAggregate {
            players: RelativePlayerSet::Opponents,
            aggregate: PlayerLifeAggregate::Maximum,
        };

        engine.state.players[0].life = 13;
        engine.state.players[1].life = 7;
        assert_eq!(
            engine.resolve_quantity(&all_maximum, quantity_context(0)),
            13
        );
        assert_eq!(
            engine.resolve_amount(
                &Amount::Count(opponents_maximum.clone()),
                quantity_context(0)
            ),
            7
        );

        engine.state.players[0].life = -2;
        engine.state.players[1].life = -7;
        assert_eq!(
            engine.resolve_quantity(&all_maximum, quantity_context(0)),
            -2
        );
        assert_eq!(
            engine.resolve_amount(&Amount::Count(all_maximum.clone()), quantity_context(0)),
            0,
            "negative live totals remain signed until Amount's final clamp"
        );

        engine.state.players[1].life = 20;
        engine.state.players[1].has_lost = true;
        assert_eq!(
            engine.resolve_quantity(&all_maximum, quantity_context(0)),
            -2,
            "a departed player's stale life total is excluded"
        );

        engine.state.players[0].has_lost = true;
        assert_eq!(
            engine.resolve_amount(&Amount::Count(all_maximum), quantity_context(0)),
            0,
            "an empty live player set yields the zero count"
        );
    }

    /// #543: a retired bounded predicate and its new count leaf share one evaluator, so the
    /// amount and the `Quantity` condition over the same history cannot drift apart.
    #[test]
    fn history_count_leaves_agree_as_amounts_and_bounded_conditions() {
        let mut engine = quantity_engine();
        let condition_context = ConditionContext {
            controller: 0,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let crimes = CountExpression::CrimesCommittedThisTurn {
            players: RelativePlayerSet::Opponents,
        };
        let opponents = CountExpression::PlayersInGame {
            players: RelativePlayerSet::Opponents,
        };
        let at_least_one = |count: &CountExpression| GameCondition::Quantity {
            count: count.clone(),
            min: Some(1),
            max: None,
        };

        assert_eq!(engine.resolve_quantity(&crimes, quantity_context(0)), 0);
        assert!(!engine.condition_holds(&at_least_one(&crimes), condition_context));
        for _ in 0..2 {
            let record = engine.state.turn_history.current.player_mut(1);
            record.crimes_committed = record.crimes_committed.saturating_add(1);
        }
        assert_eq!(
            engine.resolve_amount(&Amount::Count(crimes.clone()), quantity_context(0)),
            2,
            "an opponent's committed crimes are an amount"
        );
        assert!(engine.condition_holds(&at_least_one(&crimes), condition_context));
        assert_eq!(
            engine.resolve_quantity(
                &CountExpression::CrimesCommittedThisTurn {
                    players: RelativePlayerSet::Controller,
                },
                quantity_context(0)
            ),
            0,
            "the controller committed none"
        );

        assert_eq!(engine.resolve_quantity(&opponents, quantity_context(0)), 1);
        assert!(engine.condition_holds(&at_least_one(&opponents), condition_context));
        engine.state.players[1].has_lost = true;
        assert_eq!(
            engine.resolve_quantity(&opponents, quantity_context(0)),
            0,
            "CR 800.4a: a player who left the game is not counted"
        );
        assert!(!engine.condition_holds(&at_least_one(&opponents), condition_context));
    }

    #[test]
    fn ghalta_power_sum_preserves_signed_affine_intermediates_and_final_clamp() {
        let mut engine = quantity_engine();
        let quantity = CountExpression::Cohort {
            cohort: Cohort::Battlefield(BattlefieldPermanentFilter {
                any_of: None,
                controllers: RelativePlayerSet::Controller,
                exclude_source: false,
                matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                    kind: tricerules_card_model::primitives::TargetKind::Creature,
                    ..tricerules_card_model::primitives::ObjectFilter::default()
                }),
            }),
            aggregate: CohortAggregate::Sum(ObjectCharacteristic::Power),
        };
        assert_eq!(
            engine.resolve_amount(&Amount::Count(quantity.clone()), quantity_context(0)),
            0
        );
        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        engine.state.continuous_effects.push(ContinuousEffect {
            source_id: None,
            trigger_grant_origin: None,
            affected: AffectedScope::Single(bear),
            kind: ContinuousEffectKind::PtModify {
                delta_power: -5,
                delta_toughness: 0,
            },
            condition: None,
            duration: EffectDuration::Indefinite,
            timestamp: 1,
        });
        assert_eq!(engine.characteristics(bear).unwrap().signed_power, Some(-3));
        assert_eq!(
            engine.resolve_amount(&Amount::Count(quantity.clone()), quantity_context(bear)),
            0
        );
        let affine = Amount::Count(CountExpression::Affine {
            constant: 6,
            terms: vec![tricerules_card_model::QuantityTerm {
                coefficient: 1,
                quantity: quantity.clone(),
            }],
        });
        assert_eq!(
            engine.resolve_amount(&affine, quantity_context(bear)),
            3,
            "negative three must subtract before the final amount clamp"
        );
        let angel = move_to_battlefield(&mut engine, 0, "serra_angel");
        assert_eq!(engine.characteristics(angel).unwrap().signed_power, Some(4));
        assert_eq!(
            engine.resolve_amount(&Amount::Count(quantity), quantity_context(bear)),
            1
        );
    }

    #[test]
    fn issue_203_players_who_lost_life_counts_players_even_after_they_lose() {
        let mut engine = quantity_engine();
        engine.state.turn_history.current.player_mut(1).life_lost = 3;
        engine.state.players[1].has_lost = true;
        let amount = Amount::Count(CountExpression::PlayersWhoLostLifeThisTurn {
            players: RelativePlayerSet::Opponents,
        });
        assert_eq!(engine.resolve_amount(&amount, quantity_context(0)), 1);
        engine.state.turn_history.finish_turn();
        assert_eq!(engine.resolve_amount(&amount, quantity_context(0)), 0);
    }

    #[test]
    fn issue_165_maxima_use_derived_signed_values_and_all_opponents() {
        let mut engine = quantity_engine();
        let mut filter = BattlefieldPermanentFilter {
            any_of: None,
            controllers: RelativePlayerSet::Controller,
            exclude_source: false,
            matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::Creature,
                ..tricerules_card_model::primitives::ObjectFilter::default()
            }),
        };
        let maximum = |filter, characteristic| {
            Amount::Count(CountExpression::Cohort {
                cohort: Cohort::Battlefield(filter),
                aggregate: CohortAggregate::Maximum(characteristic),
            })
        };
        use tricerules_card_model::ObjectCharacteristic::{Power, Toughness};
        assert_eq!(
            engine.resolve_amount(&maximum(filter.clone(), Power), quantity_context(0)),
            0
        );
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let other = move_to_battlefield(&mut engine, 0, "serra_angel");
        engine.state.objects.get_mut(&source).unwrap().toughness = Some(7);
        assert_eq!(
            engine.resolve_amount(&maximum(filter.clone(), Power), quantity_context(source)),
            4
        );
        assert_eq!(
            engine.resolve_amount(
                &maximum(filter.clone(), Toughness),
                quantity_context(source)
            ),
            7
        );
        for oid in [source, other] {
            engine.state.continuous_effects.push(ContinuousEffect {
                source_id: None,
                affected: AffectedScope::Single(oid),
                kind: ContinuousEffectKind::PtModify {
                    delta_power: -5,
                    delta_toughness: 0,
                },
                condition: None,
                duration: EffectDuration::UntilEndOfTurn,
                timestamp: 1,
                trigger_grant_origin: None,
            });
        }
        let quantity = CountExpression::Cohort {
            cohort: Cohort::Battlefield(filter.clone()),
            aggregate: CohortAggregate::Maximum(Power),
        };
        assert_eq!(
            engine.resolve_amount(&Amount::Count(quantity.clone()), quantity_context(source)),
            0
        );
        assert_eq!(
            engine.resolve_amount(
                &Amount::Count(CountExpression::Affine {
                    constant: 2,
                    terms: vec![tricerules_card_model::QuantityTerm {
                        coefficient: -1,
                        quantity
                    }]
                }),
                quantity_context(source)
            ),
            3,
            "max(-3, -1) remains signed until the final amount"
        );
        engine.state.players.push(PlayerState::new(19, 20));
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            other,
            Zone::Hand,
            None,
        )
        .unwrap();
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            other,
            Zone::Battlefield,
            Some(19),
        )
        .unwrap();
        filter.controllers = RelativePlayerSet::Opponents;
        assert_eq!(
            engine.resolve_amount(&maximum(filter, Toughness), quantity_context(source)),
            4
        );
    }

    #[test]
    fn issue_229_maximum_mana_value_uses_derived_noncreature_elementals_and_zero_x() {
        let mut engine = quantity_engine();
        let registry = CardRegistry::from_chunks_and_tokens(
            &[r#"(
            id: "test", name: "Test", face_id: "test", types: ["Sorcery"],
            spell_effect: [GainLife(amount: Count(BattlefieldMaximum(
                filter: (controllers: Controller, matching: (kind: AnyPermanent, required_subtypes: ["Elemental"])),
                characteristic: ManaValue)))])"#],
            &[],
        )
        .expect("mana-value maximum vocabulary");
        let SpellEffectKind::GainLife { amount, .. } =
            &registry.get("test").unwrap().primary_face().spell_effect[0]
        else {
            panic!("quantity fixture");
        };
        assert_eq!(engine.resolve_amount(amount, quantity_context(0)), 0);
        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let angel = move_to_battlefield(&mut engine, 0, "serra_angel");
        let mut face = engine
            .registry
            .get("serra_angel")
            .unwrap()
            .primary_face()
            .clone();
        face.types = vec!["Enchantment".into(), "Elemental".into()];
        face.power = None;
        face.toughness = None;
        engine
            .state
            .objects
            .get_mut(&angel)
            .unwrap()
            .copiable_values = Some(CopiableValues {
            prototyped: false,
            source_card_id: "serra_angel".into(),
            source_face_index: 0,
            face,
            room_faces: None,
            display_name: "Elemental enchantment".into(),
        });
        assert_eq!(engine.resolve_amount(amount, quantity_context(bear)), 5);
        engine
            .state
            .objects
            .get_mut(&angel)
            .unwrap()
            .copiable_values
            .as_mut()
            .unwrap()
            .face
            .mana_cost = ManaCost::parse("{X}{U}").unwrap();
        assert_eq!(engine.resolve_amount(amount, quantity_context(bear)), 1);
        engine.state.objects.get_mut(&angel).unwrap().controller = 1;
        engine
            .state
            .objects
            .get_mut(&angel)
            .unwrap()
            .base_controller = 1;
        assert_eq!(engine.resolve_amount(amount, quantity_context(bear)), 0);
    }

    #[test]
    fn issue_165_cave_and_permanent_graveyard_counts_use_printed_cards_once() {
        let mut engine = quantity_engine();
        let source = move_to_graveyard(&mut engine, 0, "grizzly_bears");
        let cave = move_to_graveyard(&mut engine, 0, "island");
        let artifact = move_to_graveyard(&mut engine, 0, "island");
        let copied = move_to_graveyard(&mut engine, 0, "island");
        let token = move_to_graveyard(&mut engine, 0, "island");
        let instant = move_to_graveyard(&mut engine, 0, "island");
        let opponent = move_to_graveyard(&mut engine, 1, "forest");
        let registry = Box::leak(Box::new(CardRegistry::from_chunks_and_tokens(&[
            r#"(id: "test_cave", name: "Test Cave", face_id: "test_cave", types: ["Land", "Cave"])"#,
            r#"(id: "test_artifact", name: "Test Artifact", face_id: "test_artifact", types: ["Artifact", "Creature"], power: 1, toughness: 1)"#,
            r#"(id: "test_instant", name: "Test Instant", face_id: "test_instant", types: ["Instant"] , spell_effect: [GainLife(amount: 1)])"#,
            include_str!("../../../tricerules-cards/data/island.ron"),
            include_str!("../../../tricerules-cards/data/grizzly_bears.ron"),
        ], &[]).unwrap()));
        let values = CopiableValues {
            prototyped: false,
            source_card_id: "test_cave".into(),
            source_face_index: 0,
            face: registry.get("test_cave").unwrap().primary_face().clone(),
            room_faces: None,
            display_name: "Test Cave".into(),
        };
        for oid in [cave, opponent] {
            engine.state.objects.get_mut(&oid).unwrap().card_id = "test_cave".into();
        }
        engine.state.objects.get_mut(&artifact).unwrap().card_id = "test_artifact".into();
        engine.state.objects.get_mut(&instant).unwrap().card_id = "test_instant".into();
        engine
            .state
            .objects
            .get_mut(&copied)
            .unwrap()
            .copiable_values = Some(values.clone());
        engine.state.objects.get_mut(&token).unwrap().token_origin = Some(values);
        engine.registry = registry;
        let global = tricerules_cards::registry::global();
        let SpellEffectKind::DamageAll { amount, .. } = &global
            .get("calamitous_cave-in")
            .unwrap()
            .primary_face()
            .spell_effect[0]
        else {
            panic!("Cave-In amount");
        };
        assert_eq!(
            engine.resolve_amount(amount, quantity_context(source)),
            1,
            "only the printed Cave in our graveyard counts"
        );
        let SpellEffectKind::PumpTarget {
            scale: Some(scale), ..
        } = &global
            .get("chupacabra_echo")
            .unwrap()
            .primary_face()
            .triggered_abilities[0]
            .effect[0]
        else {
            panic!("Echo amount");
        };
        let PtScaleBasis::Amount(amount) = &scale.basis else {
            panic!("Echo uses an ordinary amount basis");
        };
        assert_eq!(
            engine.resolve_amount(amount, quantity_context(source)),
            4,
            "artifact creature counts once, tokens and instants never count"
        );
    }

    #[test]
    fn issue_165_source_quantity_retains_signed_intermediates() {
        let mut engine = quantity_engine();
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        engine.state.continuous_effects.push(ContinuousEffect {
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::PtModify {
                delta_power: -5,
                delta_toughness: 0,
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
            trigger_grant_origin: None,
        });
        let amount = Amount::Count(CountExpression::Affine {
            constant: 2,
            terms: vec![tricerules_card_model::QuantityTerm {
                coefficient: -1,
                quantity: CountExpression::ObjectCharacteristic {
                    object: ConditionObjectRef::Source,
                    characteristic: ObjectCharacteristic::Power,
                },
            }],
        });
        assert_eq!(engine.resolve_amount(&amount, quantity_context(source)), 5);
        assert_eq!(
            engine.resolve_amount(
                &Amount::Count(CountExpression::ObjectCharacteristic {
                    object: ConditionObjectRef::Source,
                    characteristic: ObjectCharacteristic::Power
                }),
                quantity_context(source)
            ),
            0
        );
    }

    /// #572: blockers are counted live for the exact permanent a reference binds, whether it is
    /// the source or the object the trigger observed.
    #[test]
    fn creatures_blocking_counts_live_blockers_of_the_bound_permanent() {
        let mut engine = quantity_engine();
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let other = move_to_battlefield(&mut engine, 0, "serra_angel");
        // Only the block relation is read, so any permanents of this deck stand in for blockers.
        let blockers: Vec<_> = (0..3)
            .map(|_| move_to_battlefield(&mut engine, 1, "forest"))
            .collect();
        let blocking_source = CountExpression::CreaturesBlocking {
            object: ConditionObjectRef::Source,
        };
        let amount = Amount::Count(blocking_source.clone());
        // Rampage's "for each creature blocking it beyond the first" (CR 702.23a).
        let beyond_first = Amount::Count(CountExpression::Affine {
            constant: -1,
            terms: vec![tricerules_card_model::QuantityTerm {
                coefficient: 1,
                quantity: blocking_source,
            }],
        });
        let context = quantity_context(source);
        assert_eq!(engine.resolve_amount(&amount, context), 0, "no combat");

        let mut combat = crate::state::CombatState {
            attacking: vec![source, other],
            ..Default::default()
        };
        combat.record_block(source, blockers[0]);
        combat.record_block(source, blockers[1]);
        combat.record_block(other, blockers[2]);
        engine.state.combat = Some(combat);
        assert_eq!(engine.resolve_amount(&amount, context), 2);
        assert_eq!(engine.resolve_amount(&beyond_first, context), 1);
        // "As long as two or more creatures are blocking it" follows the same live count.
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(source),
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::PtModify {
                delta_power: 5,
                delta_toughness: 0,
            },
            condition: Some(GameCondition::Quantity {
                count: CountExpression::CreaturesBlocking {
                    object: ConditionObjectRef::Source,
                },
                min: Some(2),
                max: None,
            }),
            duration: EffectDuration::WhileSourceOnBattlefield,
            timestamp: 1,
        });
        assert_eq!(engine.effective_power(source), Some(7));

        let observed = TriggerContext {
            observed_object: engine.trigger_object_ref(other),
            ..Default::default()
        };
        assert_eq!(
            engine.condition_quantity(
                &CountExpression::CreaturesBlocking {
                    object: ConditionObjectRef::TriggerObject,
                },
                ConditionContext {
                    controller: context.controller,
                    source_object_id: context.source_object_id,
                    source_zone_change: context.source_zone_change,
                    resolving_spell_id: None,
                    stack_item: None,
                    previous_effect_result: None,
                },
                Some(&observed),
            ),
            Some(1),
            "the observed creature's blockers, not the source's"
        );

        engine.remove_combat_participants(&blockers[..1], &mut Vec::new());
        assert_eq!(engine.resolve_amount(&amount, context), 1);
        assert_eq!(engine.effective_power(source), Some(2));
        *engine
            .state
            .zone_change_generation
            .entry(source)
            .or_default() += 1;
        assert_eq!(
            engine.resolve_amount(&amount, context),
            0,
            "a later permanent with the same ObjectId is not the one that was blocked"
        );
    }

    #[test]
    fn issue_165_source_quantity_uses_departure_not_returned_generation() {
        let mut engine = quantity_engine();
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        engine.state.continuous_effects.push(ContinuousEffect {
            source_id: None,
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::PtModify {
                delta_power: 3,
                delta_toughness: 0,
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
            trigger_grant_origin: None,
        });
        let amount = Amount::Count(CountExpression::ObjectCharacteristic {
            object: ConditionObjectRef::Source,
            characteristic: ObjectCharacteristic::Power,
        });
        let context = quantity_context(source);
        assert_eq!(engine.resolve_amount(&amount, context), 5);
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Hand,
            None,
        )
        .unwrap();
        assert_eq!(
            engine.resolve_amount(&amount, context),
            5,
            "departure snapshots include modifiers"
        );
        super::super::resolution::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            source,
            Zone::Battlefield,
            Some(1),
        )
        .unwrap();
        engine.state.objects.get_mut(&source).unwrap().power = Some(9);
        assert_eq!(
            engine.resolve_amount(&amount, context),
            5,
            "a new generation cannot supply the old trigger's power"
        );
    }

    #[test]
    fn issue_165_simultaneous_departures_retain_pre_move_power() {
        let mut engine = quantity_engine();
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let grantor = move_to_battlefield(&mut engine, 0, "serra_angel");
        engine.state.continuous_effects.push(ContinuousEffect {
            source_id: Some(grantor),
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::PtModify {
                delta_power: 3,
                delta_toughness: 0,
            },
            condition: None,
            duration: EffectDuration::WhileSourceOnBattlefield,
            timestamp: 1,
            trigger_grant_origin: None,
        });
        let events: Vec<_> = [grantor, source]
            .into_iter()
            .map(|oid| engine.battlefield_leave_event(oid).unwrap())
            .collect();
        for oid in [grantor, source] {
            super::super::resolution::move_object_to_zone(
                &mut engine.state,
                engine.registry,
                oid,
                Zone::Graveyard,
                None,
            )
            .unwrap();
        }
        engine.record_committed_events(&events);
        assert_eq!(
            engine.resolve_amount(
                &Amount::Count(CountExpression::ObjectCharacteristic {
                    object: ConditionObjectRef::Source,
                    characteristic: ObjectCharacteristic::Power
                }),
                quantity_context(source)
            ),
            5
        );
    }

    #[test]
    fn issue_165_public_cohorts_sum_deduplicate_and_exclude_resolving_card() {
        let mut engine = quantity_engine();
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        move_to_battlefield(&mut engine, 0, "island");
        move_to_battlefield(&mut engine, 1, "forest");
        let graveyard_card = move_to_graveyard(&mut engine, 0, "island");
        let filter = BattlefieldPermanentFilter {
            any_of: None,
            controllers: RelativePlayerSet::Controller,
            exclude_source: false,
            matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::AnyPermanent,
                permanent_types: vec![tricerules_card_model::primitives::PermanentTypeFilter::Land],
                ..tricerules_card_model::primitives::ObjectFilter::default()
            }),
        };
        let mut union = filter.clone();
        union.any_of = Some(vec![filter.clone(), filter]);
        let battlefield = CountExpression::Cohort {
            cohort: Cohort::Battlefield(union),
            aggregate: CohortAggregate::Count,
        };
        let graveyard = CountExpression::Cohort {
            cohort: Cohort::Graveyard {
                owners: RelativePlayerSet::Controller,
                filter: None,
            },
            aggregate: CohortAggregate::Count,
        };
        let amount = Amount::Count(CountExpression::Affine {
            constant: 0,
            terms: vec![
                tricerules_card_model::QuantityTerm {
                    coefficient: 1,
                    quantity: battlefield,
                },
                tricerules_card_model::QuantityTerm {
                    coefficient: 1,
                    quantity: graveyard,
                },
            ],
        });
        let mut context = quantity_context(source);
        assert_eq!(engine.resolve_amount(&amount, context), 2);
        context.resolving_spell_id = Some(graveyard_card);
        assert_eq!(engine.resolve_amount(&amount, context), 1);
        engine.state.turn_history.current.declared_attackers = vec![
            TurnObjectFact {
                object_id: source,
                zone_change_generation: 0,
                controller: 0,
                types: vec!["Creature".into()],
                owner: 0,
                is_token: false,
                supertypes: vec![],
                all_creature_types: false,
                colors: vec![],
                keywords: vec![],
                power: Some(2),
                power_above_base: false,
                counters: Default::default(),

                designations: Vec::new(),
            };
            2
        ];
        let attackers = Amount::Count(CountExpression::DeclaredAttackers {
            players: RelativePlayerSet::All,
            filter: Default::default(),
        });
        assert_eq!(
            engine.resolve_amount(&attackers, context),
            1,
            "repeat combat does not duplicate one creature"
        );
        // A condition reads the same quantity: one creature that attacked twice is not two.
        let condition_context = ConditionContext {
            controller: context.controller,
            source_object_id: context.source_object_id,
            source_zone_change: context.source_zone_change,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let at_least = |min| GameCondition::Quantity {
            count: CountExpression::DeclaredAttackers {
                players: RelativePlayerSet::All,
                filter: Default::default(),
            },
            min: Some(min),
            max: None,
        };
        assert!(engine.condition_holds(&at_least(1), condition_context));
        assert!(!engine.condition_holds(&at_least(2), condition_context));
        engine.state.turn_history.finish_turn();
        assert_eq!(engine.resolve_amount(&attackers, context), 0);
    }

    #[test]
    fn issue_172_new_turn_record_resets_spending_even_for_the_same_active_player() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            172030,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        let player = engine.state.active_player_id();
        engine.record_spell_mana_spent(player, 8);
        // Exercise the shared rollover with a consecutive turn for the same seat. This does not
        // implement extra-turn scheduling; it proves the ledger has no player-change dependency.
        engine.state.turn_history.finish_turn();
        engine.state.turn_instance += 1;
        assert_eq!(
            engine
                .state
                .turn_history
                .previous
                .player(player)
                .mana_spent_casting_spells,
            8
        );
        assert!(matches!(
            engine.record_spell_mana_spent(player, 4),
            GameEvent::ManaSpentCastingSpell {
                before: 0,
                after: 4,
                ..
            }
        ));
    }

    fn deck_with_cards(cards: &[&str], basic: &str) -> Vec<String> {
        let mut deck: Vec<_> = cards.iter().map(|card| (*card).to_string()).collect();
        while deck.len() < 20 {
            deck.push(basic.to_string());
        }
        deck
    }

    fn move_to_battlefield(engine: &mut GameEngine, player: usize, card_id: &str) -> ObjectId {
        let player_id = engine.state.players[player].id;
        let oid = engine
            .state
            .objects
            .values()
            .find(|object| {
                object.owner == player_id
                    && object.card_id == card_id
                    && object.zone != Zone::Battlefield
            })
            .expect("deck object")
            .id;
        engine.state.players[player]
            .hand
            .retain(|candidate| *candidate != oid);
        engine.state.players[player]
            .library
            .retain(|candidate| *candidate != oid);
        engine.state.players[player].battlefield.push(oid);
        let object = engine.state.objects.get_mut(&oid).expect("object");
        object.zone = Zone::Battlefield;
        object.summoning_sick = false;
        oid
    }

    fn move_to_graveyard(engine: &mut GameEngine, player: usize, card_id: &str) -> ObjectId {
        let player_id = engine.state.players[player].id;
        let oid = engine
            .state
            .objects
            .values()
            .find(|object| {
                object.owner == player_id
                    && object.card_id == card_id
                    && object.zone != Zone::Graveyard
            })
            .expect("deck object")
            .id;
        engine.state.players[player]
            .hand
            .retain(|candidate| *candidate != oid);
        engine.state.players[player]
            .library
            .retain(|candidate| *candidate != oid);
        engine.state.players[player].graveyard.push(oid);
        engine.state.objects.get_mut(&oid).expect("object").zone = Zone::Graveyard;
        oid
    }

    #[test]
    fn public_counts_saturate_at_the_wire_sized_amount_limit() {
        assert_eq!(clamp_public_count(7), 7);
        if usize::BITS > u32::BITS {
            assert_eq!(clamp_public_count(usize::MAX), u32::MAX);
        }
    }

    #[test]
    fn issue_171_resolution_sacrifice_can_require_the_exact_source() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            171_002,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&["grizzly_bears", "hill_giant"], "forest"),
                deck_with_cards(&[], "island"),
            ]),
            true,
        )
        .unwrap();
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        move_to_battlefield(&mut engine, 0, "hill_giant");
        let cost = tricerules_card_model::primitives::ResolutionCost::SacrificePermanent {
            filter: tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::AnyPermanent,
                controller: tricerules_card_model::primitives::TargetController::You,
                ..Default::default()
            },
            source_only: true,
        };
        assert_eq!(
            engine.resolution_cost_candidates(0, source, 0, &cost),
            vec![source]
        );
        engine.state.zone_change_generation.insert(source, 1);
        assert!(
            engine
                .resolution_cost_candidates(0, source, 0, &cost)
                .is_empty(),
            "a returned source is a different object"
        );
    }

    #[test]
    fn issue_424_resolution_sacrifice_honors_another_creature_exclusion() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            424_100,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&["grizzly_bears", "hill_giant"], "forest"),
                deck_with_cards(&[], "island"),
            ]),
            true,
        )
        .unwrap();
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let other = move_to_battlefield(&mut engine, 0, "hill_giant");
        let cost = tricerules_card_model::primitives::ResolutionCost::SacrificePermanent {
            filter: tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::Creature,
                controller: tricerules_card_model::primitives::TargetController::You,
                excluded_objects: vec![
                    tricerules_card_model::primitives::TargetObjectExclusion::Source,
                ],
                ..Default::default()
            },
            source_only: false,
        };
        assert_eq!(
            engine.resolution_cost_candidates(0, source, 0, &cost),
            vec![other],
            "another creature excludes the resolving source incarnation"
        );
    }

    #[test]
    fn issue_171_classification_uses_target_kind_controller_and_graveyard_owner() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            171_020,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&["grizzly_bears"], "forest"),
                deck_with_cards(&["hill_giant", "storm_crow"], "mountain"),
            ]),
            true,
        )
        .unwrap();
        // Lobby creation is two-seat-only; exercise the engine's player-set contract directly.
        e.state.players.push(crate::state::PlayerState::new(2, 20));
        let ours = move_to_battlefield(&mut e, 0, "grizzly_bears");
        let theirs = move_to_battlefield(&mut e, 1, "hill_giant");
        let grave = move_to_graveyard(&mut e, 1, "storm_crow");
        e.state.players[1].graveyard.retain(|id| *id != grave);
        e.state.players[2].graveyard.push(grave);
        e.state.objects.get_mut(&grave).unwrap().owner = 2;
        // Printed ownership is irrelevant on the battlefield; control is irrelevant in a graveyard.
        e.state.objects.get_mut(&ours).unwrap().owner = 2;
        e.state.objects.get_mut(&theirs).unwrap().owner = 0;
        e.state.objects.get_mut(&grave).unwrap().controller = 0;
        let virtual_id = e.state.next_object_id;
        e.state.stack.push(StackItem {
            phyrexian_symbols_paid_with_life: 0,
            prototyped: false,
            mana_spent_to_cast: Default::default(),
            id: virtual_id,
            controller: 2,
            card_id: "prodigal_pyromancer".into(),
            targets: vec![],
            ability_text: Some("Test ability".into()),
            source_permanent_id: Some(ours),
            source_owner: Some(0),
            source_zone_change: 0,
            trigger_use_key: None,
            source_face_change: 0,
            ability_index: Some(0),
            activated_ability: None,
            activated_ability_occurrence: None,
            triggered_ability: None,
            is_triggered: false,
            is_copy: false,
            face_index: 0,
            cast_method: SpellCastMethod::Normal,
            returned_attacker_assignment: None,
            chosen_x: 0,
            chosen_modes: vec![],
            cast_cost_receipts: vec![],
            cast_condition_results: vec![],
            cast_occurrence: None,
            cast_by: None,
            payment_result: CardResultCohort::default(),
            exiled_cohorts: Default::default(),
            copy_exceptions: Vec::new(),
            chaos_warp_owner_instructions: Default::default(),
            resolution_branch_choices: Default::default(),
            blight_receipts: Vec::new(),
            trigger_context: TriggerContext::default(),
        });
        for (kind, oid, expected) in [
            (rv1::TargetRefKind::Player, 0, false),
            (rv1::TargetRefKind::Player, 1, true),
            (rv1::TargetRefKind::Player, 2, true),
            (rv1::TargetRefKind::Permanent, ours, false),
            (rv1::TargetRefKind::Permanent, theirs, true),
            (rv1::TargetRefKind::Graveyard, grave, true),
            (rv1::TargetRefKind::Stack, virtual_id, true),
            (rv1::TargetRefKind::Permanent, virtual_id, false),
            (rv1::TargetRefKind::Graveyard, theirs, false),
            (rv1::TargetRefKind::Player, theirs, false),
            (rv1::TargetRefKind::Unspecified, virtual_id, true),
        ] {
            let targets = vec![
                rv1::TargetRef {
                    object_id: oid,
                    kind: kind as i32,
                    ..Default::default()
                };
                3
            ];
            assert_eq!(
                e.crime_event(0, &targets).is_some(),
                expected,
                "{kind:?} {oid}"
            );
        }
        assert_eq!(
            e.state.turn_history.current.player(0).crimes_committed,
            0,
            "classification is read-only"
        );
        assert!(e.crime_event(0, &[]).is_none());
        assert!(e
            .crime_event(
                0,
                &[rv1::TargetRef {
                    object_id: 1,
                    kind: 999,
                    ..Default::default()
                }]
            )
            .is_none());
        e.state.stack[0].controller = 0;
        assert!(e
            .crime_event(
                0,
                &[rv1::TargetRef {
                    object_id: virtual_id,
                    kind: rv1::TargetRefKind::Stack as i32,
                    ..Default::default()
                }]
            )
            .is_none());
    }

    #[test]
    fn issue_170_life_conditions_keep_each_players_gain_and_loss_separate() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            170003,
            &[10, 20],
            20,
            None,
            true,
        )
        .unwrap();
        e.state.players.push(PlayerState::new(30, 20));
        commit_life_change(&mut e.state, 0, 2);
        commit_life_change(&mut e.state, 0, -2);
        commit_life_change(&mut e.state, 1, 2);
        commit_life_change(&mut e.state, 1, -1);
        let context = ConditionContext {
            controller: 10,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        for (players, change, quantifier, expected) in [
            (
                RelativePlayerSet::Controller,
                LifeChangeKind::Gain,
                PlayerQuantifier::Any,
                true,
            ),
            (
                RelativePlayerSet::Controller,
                LifeChangeKind::Loss,
                PlayerQuantifier::All,
                true,
            ),
            (
                RelativePlayerSet::Controller,
                LifeChangeKind::Either,
                PlayerQuantifier::Any,
                true,
            ),
            (
                RelativePlayerSet::Opponents,
                LifeChangeKind::Loss,
                PlayerQuantifier::Any,
                true,
            ),
            (
                RelativePlayerSet::Opponents,
                LifeChangeKind::Loss,
                PlayerQuantifier::All,
                false,
            ),
            (
                RelativePlayerSet::All,
                LifeChangeKind::Either,
                PlayerQuantifier::All,
                false,
            ),
        ] {
            assert_eq!(
                e.condition_holds(
                    &GameCondition::ForPlayers {
                        players: ConditionPlayerSet::Relative(players),
                        quantifier,
                        predicate: PlayerPredicate::LifeChangedThisTurn { change }
                    },
                    context
                ),
                expected,
                "{players:?} {change:?} {quantifier:?}"
            );
        }
        assert_eq!(e.state.players[0].life, 20);
        assert_eq!(e.state.players[1].life, 21);
        assert_eq!(e.state.turn_history.current.player(10).life_gained, 2);
        assert_eq!(e.state.turn_history.current.player(10).life_lost, 2);
        e.state.turn_history.finish_turn();
        assert!(!e.condition_holds(
            &GameCondition::ForPlayers {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::All),
                quantifier: PlayerQuantifier::Any,
                predicate: PlayerPredicate::LifeChangedThisTurn {
                    change: LifeChangeKind::Either
                }
            },
            context
        ));
    }

    #[test]
    fn issue_170_chosen_player_and_empty_sets_fail_closed() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            170004,
            &[10, 20],
            20,
            None,
            true,
        )
        .unwrap();
        e.state.players.push(PlayerState::new(30, 20));
        commit_life_change(&mut e.state, 1, -1);
        let selector = ConditionPlayerSet::ChosenTarget {
            group_index: 2,
            target_index: 0,
        };
        let valid = StackTarget {
            counter_amount: 0,
            object_id: 20,
            required_controller: None,
            group_index: 2,
            damage_amount: 0,
            kind: rv1::TargetRefKind::Player as i32,
            zone_change_generation: None,
        };
        for (target, expected) in [
            (valid, true),
            (
                StackTarget {
                    kind: rv1::TargetRefKind::Unspecified as i32,
                    ..valid
                },
                true,
            ),
            (
                StackTarget {
                    object_id: 30,
                    required_controller: None,
                    ..valid
                },
                false,
            ),
            (
                StackTarget {
                    object_id: 999,
                    required_controller: None,
                    ..valid
                },
                false,
            ),
            (
                StackTarget {
                    group_index: 1,
                    ..valid
                },
                false,
            ),
            (
                StackTarget {
                    kind: rv1::TargetRefKind::Permanent as i32,
                    ..valid
                },
                false,
            ),
            (
                StackTarget {
                    zone_change_generation: Some(0),
                    ..valid
                },
                false,
            ),
        ] {
            assert_eq!(
                life_changed_this_turn(
                    &e.state,
                    selector,
                    LifeChangeKind::Loss,
                    PlayerQuantifier::Any,
                    10,
                    Some(&[target]),
                    None,
                ),
                expected
            );
        }
        for targets in [None, Some([].as_slice())] {
            assert!(!life_changed_this_turn(
                &e.state,
                selector,
                LifeChangeKind::Loss,
                PlayerQuantifier::All,
                10,
                targets,
                None,
            ));
        }
        e.state.players[1].has_lost = true;
        assert!(!life_changed_this_turn(
            &e.state,
            selector,
            LifeChangeKind::Loss,
            PlayerQuantifier::Any,
            10,
            Some(&[valid]),
            None,
        ));
        e.state.players.truncate(1);
        for quantifier in [PlayerQuantifier::Any, PlayerQuantifier::All] {
            assert!(!life_changed_this_turn(
                &e.state,
                ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
                LifeChangeKind::Either,
                quantifier,
                10,
                None,
                None,
            ));
        }
    }

    #[test]
    fn issue_170_gecko_rechecks_opponents_but_keeps_its_trigger_controller() {
        for departure in ["none", "source", "control", "opponent"] {
            let mut e = GameEngine::new(
                tricerules_cards::registry::global(),
                170005,
                &[0, 1],
                20,
                Some(vec![
                    deck_with_cards(&["flamecache_gecko"], "mountain"),
                    deck_with_cards(&[], "island"),
                ]),
                true,
            )
            .unwrap();
            e.state.players.push(PlayerState::new(2, 20));
            // Gain two / lose one remains loss, even though this opponent is above starting life.
            commit_life_change(&mut e.state, 1, 2);
            commit_life_change(&mut e.state, 1, -1);
            let source = move_to_battlefield(&mut e, 0, "flamecache_gecko");
            e.fire_triggers(
                &[GameEvent::EntersBattlefield {
                    object_id: source,
                    chosen_x: 0,
                    entry_cause: None,
                }],
                &mut Vec::new(),
            );
            let mut events = Vec::new();
            e.flush_staged_triggers(&mut events);
            assert_eq!(e.state.stack.len(), 1);
            assert_eq!(e.state.stack[0].controller, 0);
            match departure {
                "source" => {
                    super::super::resolution::move_object_to_zone(
                        &mut e.state,
                        e.registry,
                        source,
                        Zone::Graveyard,
                        None,
                    )
                    .unwrap();
                }
                "control" => {
                    let object = e.state.objects.get_mut(&source).unwrap();
                    object.base_controller = 1;
                    object.controller = 1;
                    e.state.players[0].battlefield.retain(|oid| *oid != source);
                    e.state.players[1].battlefield.push(source);
                }
                "opponent" => e.state.players[1].has_lost = true,
                _ => {}
            }
            e.resolve_top_of_stack(&mut events).unwrap();
            let expected = u32::from(departure != "opponent");
            assert_eq!(
                e.state.players[0].mana_pool.unrestricted().black,
                expected,
                "{departure}"
            );
            assert_eq!(
                e.state.players[0].mana_pool.unrestricted().red,
                expected,
                "{departure}"
            );
            assert_eq!(e.state.players[1].mana_pool.unrestricted().red, 0);
            assert_eq!(e.state.turn_history.current.player(1).life_lost, 1);
        }
    }

    #[test]
    fn issue_170_continuous_conditions_share_life_history_and_live_controller() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            170006,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&["grizzly_bears"], "forest"),
                deck_with_cards(&[], "island"),
            ]),
            true,
        )
        .unwrap();
        let source = move_to_battlefield(&mut e, 0, "grizzly_bears");
        e.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: Some(source),
            affected: AffectedScope::Single(source),
            kind: ContinuousEffectKind::Layer6AddKeyword(Keyword::Flying),
            condition: Some(GameCondition::ForPlayers {
                players: ConditionPlayerSet::Relative(RelativePlayerSet::Controller),
                quantifier: PlayerQuantifier::Any,
                predicate: PlayerPredicate::LifeChangedThisTurn {
                    change: LifeChangeKind::Either,
                },
            }),
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 0,
        });
        assert!(!e
            .characteristics(source)
            .unwrap()
            .keywords
            .contains(&Keyword::Flying));
        commit_life_change(&mut e.state, 0, -1);
        assert!(e
            .characteristics(source)
            .unwrap()
            .keywords
            .contains(&Keyword::Flying));
        e.state.objects.get_mut(&source).unwrap().base_controller = 1;
        assert!(!e
            .characteristics(source)
            .unwrap()
            .keywords
            .contains(&Keyword::Flying));
        commit_life_change(&mut e.state, 1, 1);
        assert!(e
            .characteristics(source)
            .unwrap()
            .keywords
            .contains(&Keyword::Flying));
        e.state.turn_history.finish_turn();
        assert!(!e
            .characteristics(source)
            .unwrap()
            .keywords
            .contains(&Keyword::Flying));
    }

    #[test]
    fn issue_171_history_conditions_count_each_commit_and_reset_at_turn_boundary() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            171_021,
            &[0, 1],
            20,
            None,
            true,
        )
        .unwrap();
        e.state.players.push(crate::state::PlayerState::new(2, 20));
        e.record_committed_events(&[
            GameEvent::CrimeCommitted { player: 0 },
            GameEvent::CrimeCommitted { player: 1 },
            GameEvent::CrimeCommitted { player: 2 },
        ]);
        let context = ConditionContext {
            controller: 0,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        for (players, count) in [
            (RelativePlayerSet::Controller, 1),
            (RelativePlayerSet::Opponents, 2),
            (RelativePlayerSet::All, 3),
        ] {
            assert!(e.condition_holds(
                &GameCondition::Quantity {
                    count: CountExpression::CrimesCommittedThisTurn { players },
                    min: Some(count),
                    max: Some(count)
                },
                context
            ));
        }
        let condition = GameCondition::Quantity {
            count: CountExpression::CrimesCommittedThisTurn {
                players: RelativePlayerSet::Controller,
            },
            min: Some(1),
            max: None,
        };
        e.state.turn_history.finish_turn();
        e.state.turn_instance += 1; // same active player is also how an extra turn starts
        assert!(!e.condition_holds(&condition, context));
        assert_eq!(e.state.turn_history.previous.player(0).crimes_committed, 1);
        e.record_committed_events(&[GameEvent::CrimeCommitted { player: 0 }]);
        assert!(e.condition_holds(&condition, context));
    }

    #[test]
    fn issue_158_committed_entry_draw_and_damage_facts_are_generation_aware() {
        let decks = Some(vec![
            deck_with_cards(&["ornithopter"], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            158_001,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let artifact = move_to_battlefield(&mut engine, 0, "ornithopter");
        let generation = engine
            .state
            .zone_change_generation
            .get(&artifact)
            .copied()
            .unwrap_or(0);
        engine.record_committed_events(&[
            GameEvent::EntersBattlefield {
                object_id: artifact,
                chosen_x: 0,
                entry_cause: None,
            },
            GameEvent::CardDrawn {
                drawer: 0,
                ordinal: 1,
            },
            GameEvent::DamageDealt {
                event: damage::DamageEvent::noncombat(
                    artifact,
                    0,
                    "Ornithopter",
                    damage::DamageRecipient::Permanent(artifact),
                    1,
                ),
            },
            GameEvent::AttackersDeclared {
                attacking_player: 0,
                attacks: vec![AttackEdgeSnapshot {
                    attacker: TriggerObjectRef {
                        object_id: artifact,
                        zone_change_generation: generation,
                        controller_at_event: 0,
                    },
                    defender: CombatDefenderTarget::Player(1),
                    defending_player: 1,
                }],
            },
        ]);
        let context = ConditionContext {
            controller: 0,
            source_object_id: artifact,
            source_zone_change: generation,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        assert!(engine.condition_holds(
            &GameCondition::Quantity {
                count: CountExpression::CardsDrawnThisTurn {
                    players: RelativePlayerSet::Controller
                },
                min: Some(1),
                max: None
            },
            context,
        ));
        assert!(engine.condition_holds(
            &GameCondition::Quantity {
                count: CountExpression::PermanentsEnteredThisTurn {
                    controllers: RelativePlayerSet::Controller,
                    filter: Box::new(PermanentEventFilter {
                        permanent_type: Some(PermanentTypeFilter::Artifact),
                        required_subtypes: vec![],
                        exclude_source: false,
                        ..Default::default()
                    })
                },
                min: Some(1),
                max: None
            },
            context,
        ));
        assert!(engine.condition_holds(
            &GameCondition::Quantity {
                count: CountExpression::DeclaredAttackers {
                    players: RelativePlayerSet::Controller,
                    filter: Box::new(PermanentEventFilter {
                        required_subtypes: vec!["Thopter".into()],
                        ..Default::default()
                    }),
                },
                min: Some(1),
                max: None,
            },
            context,
        ));
        engine
            .state
            .objects
            .get_mut(&artifact)
            .expect("Ornithopter")
            .add_counters(CounterKind::PlusOnePlusOne, 2, 1);
        assert!(engine.condition_holds(
            &GameCondition::Quantity {
                count: CountExpression::SourceCounterCount {
                    counter: CounterKind::PlusOnePlusOne
                },
                min: Some(2),
                max: Some(2)
            },
            context,
        ));
        assert!(engine.condition_holds(
            &GameCondition::ObjectWasDealtDamageThisTurn {
                object: ConditionObjectRef::Source,
            },
            context,
        ));

        engine
            .state
            .zone_change_generation
            .insert(artifact, generation + 1);
        let returned_context = ConditionContext {
            source_zone_change: generation + 1,
            ..context
        };
        assert!(!engine.condition_holds(
            &GameCondition::ObjectWasDealtDamageThisTurn {
                object: ConditionObjectRef::Source,
            },
            returned_context,
        ));

        engine.state.turn_history.finish_turn();
        assert!(!engine.condition_holds(
            &GameCondition::Quantity {
                count: CountExpression::CardsDrawnThisTurn {
                    players: RelativePlayerSet::Controller
                },
                min: Some(1),
                max: None
            },
            returned_context,
        ));
    }

    #[test]
    fn issue_464_positive_damage_records_the_source_incarnation_only() {
        let decks = Some(vec![
            deck_with_cards(&["grizzly_bears"], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            464_002,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let source = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let mut positive = damage::DamageEvent::noncombat(
            source,
            0,
            "Grizzly Bears",
            damage::DamageRecipient::Player(1),
            1,
        );
        positive.source.zone_change_generation = Some(generation);
        let mut prevented = damage::DamageEvent::combat(
            source,
            0,
            "Grizzly Bears",
            damage::DamageRecipient::Permanent(source),
            0,
        );
        prevented.source.zone_change_generation = Some(generation);

        // The event keeps the old source incarnation even if the same ObjectId has since changed
        // zones. Only positive actual damage creates a fact.
        engine
            .state
            .zone_change_generation
            .insert(source, generation + 1);
        engine.record_committed_events(&[
            GameEvent::DamageDealt { event: positive },
            GameEvent::DamageDealt { event: prevented },
        ]);

        assert_eq!(
            engine.state.turn_history.current.dealt_damage_objects,
            vec![(source, generation)]
        );
        assert!(engine.state.turn_history.current.damaged_objects.is_empty());
        engine.state.turn_history.finish_turn();
        assert!(engine
            .state
            .turn_history
            .current
            .dealt_damage_objects
            .is_empty());
    }

    #[test]
    fn issue_158_filtered_aggregates_deduplicate_unions_and_names() {
        let decks = Some(vec![
            deck_with_cards(
                &["forest", "forest", "island", "azula_always_lies", "shock"],
                "plains",
            ),
            deck_with_cards(&[], "mountain"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            158_002,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        move_to_battlefield(&mut engine, 0, "forest");
        move_to_battlefield(&mut engine, 0, "forest");
        move_to_battlefield(&mut engine, 0, "island");
        move_to_graveyard(&mut engine, 0, "azula_always_lies");
        move_to_graveyard(&mut engine, 0, "shock");
        let context = ConditionContext {
            controller: 0,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };

        let union = BattlefieldPermanentFilter {
            any_of: Some(vec![
                BattlefieldPermanentFilter {
                    any_of: None,
                    controllers: RelativePlayerSet::Controller,
                    exclude_source: false,
                    matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                        kind: tricerules_card_model::primitives::TargetKind::AnyPermanent,
                        permanent_types: vec![
                            tricerules_card_model::primitives::PermanentTypeFilter::Land,
                        ],
                        ..tricerules_card_model::primitives::ObjectFilter::default()
                    }),
                },
                BattlefieldPermanentFilter {
                    any_of: None,
                    controllers: RelativePlayerSet::Controller,
                    exclude_source: false,
                    matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                        kind: tricerules_card_model::primitives::TargetKind::AnyPermanent,
                        permanent_types: vec![
                            tricerules_card_model::primitives::PermanentTypeFilter::Land,
                        ],
                        required_supertypes: vec!["Basic".into()],
                        ..tricerules_card_model::primitives::ObjectFilter::default()
                    }),
                },
            ]),
            controllers: RelativePlayerSet::Controller,
            exclude_source: false,
            matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::AnyPermanent,
                ..tricerules_card_model::primitives::ObjectFilter::default()
            }),
        };
        assert_eq!(
            engine.battlefield_aggregate_value(&union, CohortAggregate::Count, context),
            3,
            "each basic land matches both branches but contributes only once"
        );
        assert_eq!(
            engine.battlefield_aggregate_value(&union, CohortAggregate::DistinctNames, context,),
            2
        );

        assert_eq!(
            graveyard_aggregate_value(
                &engine.state,
                engine.registry,
                RelativePlayerSet::Controller,
                CohortAggregate::Count,
                Some(&ZoneCardFilter {
                    required_subtypes: vec!["Lesson".into()],
                    ..Default::default()
                }),
                0,
                None,
            ),
            1
        );
    }

    #[test]
    fn issue_479_opponent_land_counts_use_each_opponent_and_live_controller_context() {
        let decks = Some(vec![
            deck_with_cards(&[], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            479_001,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        for _ in 0..2 {
            move_to_battlefield(&mut engine, 0, "forest");
        }
        for _ in 0..3 {
            move_to_battlefield(&mut engine, 1, "island");
        }

        let condition = GameCondition::ForPlayers {
            players: ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
            quantifier: PlayerQuantifier::Any,
            predicate: PlayerPredicate::HasMoreThanController {
                metric: PlayerComparisonMetric::LandCount,
            },
        };
        let context = |controller| ConditionContext {
            controller,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        assert!(engine.condition_holds(&condition, context(0)));
        assert!(!engine.condition_holds(&condition, context(1)));

        for _ in 0..2 {
            move_to_battlefield(&mut engine, 0, "forest");
        }
        assert!(!engine.condition_holds(&condition, context(0)));
        assert!(
            engine.condition_holds(&condition, context(1)),
            "the condition uses its stable ability-controller context, not the source id"
        );
        move_to_battlefield(&mut engine, 1, "island");
        assert!(!engine.condition_holds(&condition, context(0)));
        assert!(!engine.condition_holds(&condition, context(1)));
    }

    #[test]
    fn issue_490_player_comparisons_use_each_live_opponent_and_current_value() {
        fn add_card_for(
            engine: &mut GameEngine,
            player: usize,
            card_id: &str,
            zone: Zone,
        ) -> ObjectId {
            let owner = engine.state.players[player].id;
            let mut object = engine
                .state
                .objects
                .values()
                .find(|object| object.card_id == card_id)
                .expect("template card")
                .clone();
            let object_id = engine.state.next_object_id;
            engine.state.next_object_id += 1;
            object.id = object_id;
            object.owner = owner;
            object.base_controller = owner;
            object.controller = owner;
            object.zone = zone;
            let player_state = &mut engine.state.players[player];
            match zone {
                Zone::Battlefield => player_state.battlefield.push(object_id),
                Zone::Hand => player_state.hand.push(object_id),
                _ => panic!("test helper only adds battlefield or hand cards"),
            }
            engine.state.objects.insert(object_id, object);
            engine.state.zone_change_generation.insert(object_id, 0);
            object_id
        }

        fn set_hand_size(engine: &mut GameEngine, player: usize, size: usize) {
            while engine.state.players[player].hand.len() > size {
                let object_id = engine.state.players[player].hand.pop().unwrap();
                engine.state.objects.get_mut(&object_id).unwrap().zone = Zone::Library;
                engine.state.players[player].library.push_back(object_id);
            }
            while engine.state.players[player].hand.len() < size {
                if engine.state.players[player].library.is_empty() {
                    add_card_for(engine, player, "island", Zone::Hand);
                    continue;
                }
                let object_id = engine.state.players[player]
                    .library
                    .pop_front()
                    .expect("checked test library");
                engine.state.players[player].hand.push(object_id);
                engine.state.objects.get_mut(&object_id).unwrap().zone = Zone::Hand;
            }
        }

        let decks = Some(vec![
            deck_with_cards(&["forest", "grizzly_bears", "grizzly_bears"], "plains"),
            deck_with_cards(&["forest", "grizzly_bears", "grizzly_bears"], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            490_001,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        engine.state.players.push(PlayerState::new(2, 20));
        for player in 0..2 {
            move_to_battlefield(&mut engine, player, "forest");
            move_to_battlefield(&mut engine, player, "grizzly_bears");
        }
        add_card_for(&mut engine, 2, "forest", Zone::Battlefield);
        add_card_for(&mut engine, 2, "grizzly_bears", Zone::Battlefield);

        let context = ConditionContext {
            controller: 0,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let holds = |engine: &GameEngine, metric| {
            engine.condition_holds(
                &GameCondition::ForPlayers {
                    players: ConditionPlayerSet::Relative(RelativePlayerSet::Opponents),
                    quantifier: PlayerQuantifier::Any,
                    predicate: PlayerPredicate::HasMoreThanController { metric },
                },
                context,
            )
        };

        engine.state.players[1].life = 21;
        assert!(
            holds(&engine, PlayerComparisonMetric::LifeTotal),
            "one opponent's larger current life total qualifies"
        );
        engine.state.players[1].life = 20;
        assert!(
            !holds(&engine, PlayerComparisonMetric::LifeTotal),
            "equal life totals do not qualify"
        );

        assert!(
            !holds(&engine, PlayerComparisonMetric::LandCount),
            "two opponents with one land each are not combined"
        );
        add_card_for(&mut engine, 2, "forest", Zone::Battlefield);
        assert!(holds(&engine, PlayerComparisonMetric::LandCount));

        assert!(
            !holds(&engine, PlayerComparisonMetric::CreatureCount),
            "two opponents with one creature each are not combined"
        );
        add_card_for(&mut engine, 2, "grizzly_bears", Zone::Battlefield);
        assert!(holds(&engine, PlayerComparisonMetric::CreatureCount));

        for player in 0..3 {
            set_hand_size(&mut engine, player, 2);
        }
        assert!(
            !holds(&engine, PlayerComparisonMetric::HandSize),
            "equal hand sizes do not qualify"
        );
        set_hand_size(&mut engine, 2, 3);
        assert!(holds(&engine, PlayerComparisonMetric::HandSize));

        engine.state.players[2].has_lost = true;
        assert!(
            !holds(&engine, PlayerComparisonMetric::LandCount),
            "a player who has lost is no longer an opponent for the comparison"
        );
    }

    #[test]
    fn battlefield_creature_count_requires_any_live_counter_kind() {
        let decks = Some(vec![
            deck_with_cards(&["grizzly_bears", "serra_angel"], "forest"),
            deck_with_cards(&["grizzly_bears"], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            124_001,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let _angel = move_to_battlefield(&mut engine, 0, "serra_angel");
        let opposing_bear = move_to_battlefield(&mut engine, 1, "grizzly_bears");
        let filter = tricerules_card_model::BattlefieldCreatureCountFilter {
            controllers: RelativePlayerSet::Controller,
            exclude_source: false,
            matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::Creature,
                requires_any_counter: true,
                ..tricerules_card_model::primitives::ObjectFilter::default()
            }),
        };
        let condition = GameCondition::Quantity {
            count: CountExpression::BattlefieldCreatures {
                filter: filter.clone(),
            },
            min: Some(1),
            max: None,
        };
        let context = ConditionContext {
            controller: 0,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let amount_count = |engine: &GameEngine| {
            battlefield_quantity_value(
                &engine.state,
                engine.registry,
                &CountExpression::BattlefieldCreatures {
                    filter: filter.clone(),
                },
                context,
                |oid| engine.characteristics(oid),
            )
            .expect("battlefield creature amount")
        };

        assert_eq!(engine.battlefield_creature_count(&filter, context), 0);
        assert_eq!(amount_count(&engine), 0);
        assert!(!engine.condition_holds(&condition, context));

        for counter in [
            CounterKind::PlusOnePlusOne,
            CounterKind::MinusOneMinusOne,
            CounterKind::Keyword(Keyword::Flying),
            CounterKind::Stun,
        ] {
            engine
                .state
                .objects
                .get_mut(&bear)
                .expect("bear")
                .set_counter(counter, 1);
            assert_eq!(engine.battlefield_creature_count(&filter, context), 1);
            assert_eq!(amount_count(&engine), 1);
            assert!(engine.condition_holds(&condition, context));
            engine
                .state
                .objects
                .get_mut(&bear)
                .expect("bear")
                .set_counter(counter, 0);
            assert_eq!(engine.battlefield_creature_count(&filter, context), 0);
            assert_eq!(amount_count(&engine), 0);
            assert!(!engine.condition_holds(&condition, context));
        }

        engine
            .state
            .objects
            .get_mut(&opposing_bear)
            .expect("opposing bear")
            .set_counter(CounterKind::Stun, 1);
        assert_eq!(engine.battlefield_creature_count(&filter, context), 0);
        assert_eq!(
            amount_count(&engine),
            0,
            "controller-relative counts must not include an opponent's countered creature"
        );
    }

    #[test]
    fn battlefield_creature_count_excludes_only_the_captured_source_incarnation() {
        let decks = Some(vec![
            deck_with_cards(&["dwynens_elite"], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            124_002,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let source = move_to_battlefield(&mut engine, 0, "dwynens_elite");
        let generation = engine
            .state
            .zone_change_generation
            .get(&source)
            .copied()
            .unwrap_or(0);
        let filter = tricerules_card_model::BattlefieldCreatureCountFilter {
            controllers: RelativePlayerSet::Controller,
            exclude_source: true,
            matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::Creature,
                required_subtypes: vec!["Elf".into()],
                tapped: Some(false),
                ..tricerules_card_model::primitives::ObjectFilter::default()
            }),
        };
        let condition = GameCondition::Quantity {
            count: CountExpression::BattlefieldCreatures {
                filter: filter.clone(),
            },
            min: Some(1),
            max: Some(1),
        };
        let context = ConditionContext {
            controller: 0,
            source_object_id: source,
            source_zone_change: generation,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let amount_count = |engine: &GameEngine| {
            battlefield_quantity_value(
                &engine.state,
                engine.registry,
                &CountExpression::BattlefieldCreatures {
                    filter: filter.clone(),
                },
                context,
                |oid| engine.characteristics(oid),
            )
            .expect("battlefield creature amount")
        };

        assert_eq!(engine.battlefield_creature_count(&filter, context), 0);
        assert_eq!(amount_count(&engine), 0);
        assert!(!engine.condition_holds(&condition, context));

        engine
            .state
            .zone_change_generation
            .insert(source, generation + 1);

        assert_eq!(engine.battlefield_creature_count(&filter, context), 1);
        assert_eq!(amount_count(&engine), 1);
        assert!(engine.condition_holds(&condition, context));
    }

    #[test]
    fn graveyard_aggregate_excludes_the_spell_that_is_still_resolving() {
        let decks = Some(vec![
            deck_with_cards(&["growth_cycle"], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            108_010,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let resolving_spell = move_to_graveyard(&mut engine, 0, "growth_cycle");

        assert_eq!(
            graveyard_aggregate_value(
                &engine.state,
                engine.registry,
                RelativePlayerSet::Controller,
                CohortAggregate::Count,
                None,
                0,
                None,
            ),
            1
        );
        assert_eq!(
            graveyard_aggregate_value(
                &engine.state,
                engine.registry,
                RelativePlayerSet::Controller,
                CohortAggregate::Count,
                None,
                0,
                Some(resolving_spell),
            ),
            0,
            "CR 608.2n does not count the resolving spell as already in its graveyard"
        );
    }

    #[test]
    fn issue_367_graveyard_maximum_reads_outside_stack_mana_value_per_owner_scope() {
        let decks = Some(vec![
            deck_with_cards(
                &[
                    "grizzly_bears",
                    "fire_ice",
                    "khalni_ambush_khalni_territory",
                ],
                "forest",
            ),
            deck_with_cards(&["colossal_dreadmaw"], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            367_001,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let maximum = |engine: &GameEngine, owners, filter: Option<&ZoneCardFilter>| {
            graveyard_aggregate_value(
                &engine.state,
                engine.registry,
                owners,
                CohortAggregate::Maximum(tricerules_card_model::ObjectCharacteristic::ManaValue),
                filter,
                0,
                None,
            )
        };

        assert_eq!(
            maximum(&engine, RelativePlayerSet::Controller, None),
            0,
            "an empty cohort is zero"
        );
        move_to_graveyard(&mut engine, 0, "forest");
        assert_eq!(maximum(&engine, RelativePlayerSet::Controller, None), 0);
        move_to_graveyard(&mut engine, 0, "grizzly_bears");
        move_to_graveyard(&mut engine, 0, "khalni_ambush_khalni_territory");
        assert_eq!(
            maximum(&engine, RelativePlayerSet::Controller, None),
            3,
            "a modal double-faced card uses its front face (CR 712.8a)"
        );
        move_to_graveyard(&mut engine, 0, "fire_ice");
        assert_eq!(
            maximum(&engine, RelativePlayerSet::Controller, None),
            4,
            "a split card's halves are summed outside the stack (CR 709.4)"
        );
        move_to_graveyard(&mut engine, 1, "colossal_dreadmaw");
        assert_eq!(maximum(&engine, RelativePlayerSet::Controller, None), 4);
        assert_eq!(maximum(&engine, RelativePlayerSet::Opponents, None), 6);
        assert_eq!(maximum(&engine, RelativePlayerSet::All, None), 6);
        let creatures = ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..Default::default()
        };
        assert_eq!(
            maximum(&engine, RelativePlayerSet::Controller, Some(&creatures)),
            2,
            "the filter selects the cohort before the maximum"
        );
    }

    /// One graveyard cohort through the shared cohort evaluator.
    fn graveyard_aggregate_value(
        state: &GameState,
        registry: &'static CardRegistry,
        owners: RelativePlayerSet,
        aggregate: CohortAggregate,
        filter: Option<&ZoneCardFilter>,
        controller: PlayerId,
        resolving_spell_id: Option<ObjectId>,
    ) -> u32 {
        let context = ConditionContext {
            controller,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id,
            stack_item: None,
            previous_effect_result: None,
        };
        let cohort = Cohort::Graveyard {
            owners,
            filter: filter.cloned(),
        };
        let value = cohort_value(
            state,
            registry,
            &cohort,
            aggregate,
            context,
            None,
            live_cohort_readers(state, registry, |_| None),
        )
        .expect("a graveyard cohort binds no observed object");
        u32::try_from(value).expect("graveyard aggregates are nonnegative")
    }

    fn graveyard_maximum(
        engine: &GameEngine,
        owners: RelativePlayerSet,
        characteristic: tricerules_card_model::ObjectCharacteristic,
        filter: Option<&ZoneCardFilter>,
    ) -> u32 {
        graveyard_aggregate_value(
            &engine.state,
            engine.registry,
            owners,
            CohortAggregate::Maximum(characteristic),
            filter,
            0,
            None,
        )
    }

    #[test]
    fn issue_546_graveyard_power_and_toughness_maxima_read_fixed_and_cda_values() {
        use tricerules_card_model::ObjectCharacteristic::{Power, Toughness};
        let decks = Some(vec![
            deck_with_cards(
                &["grizzly_bears", "psychosis_crawler", "fire_ice"],
                "forest",
            ),
            deck_with_cards(&["colossal_dreadmaw"], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            546_001,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let creatures = ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..Default::default()
        };
        let mine = RelativePlayerSet::Controller;
        assert_eq!(
            graveyard_maximum(&engine, mine, Power, Some(&creatures)),
            0,
            "an empty cohort is zero"
        );
        move_to_graveyard(&mut engine, 0, "forest");
        move_to_graveyard(&mut engine, 0, "fire_ice");
        assert_eq!(
            graveyard_maximum(&engine, mine, Power, None),
            0,
            "a card without power contributes nothing"
        );
        move_to_graveyard(&mut engine, 0, "grizzly_bears");
        assert_eq!(graveyard_maximum(&engine, mine, Power, Some(&creatures)), 2);
        assert_eq!(
            graveyard_maximum(&engine, mine, Toughness, Some(&creatures)),
            2
        );

        // CR 604.3: Psychosis Crawler's CDA defines its P/T in the graveyard too, from its owner's
        // hand (CR 109.5), so the maximum follows that hand size.
        move_to_graveyard(&mut engine, 0, "psychosis_crawler");
        engine.state.players[0].hand.clear();
        assert_eq!(graveyard_maximum(&engine, mine, Power, Some(&creatures)), 2);
        let library: Vec<_> = engine.state.players[0]
            .library
            .iter()
            .copied()
            .take(5)
            .collect();
        for oid in library {
            engine.state.players[0]
                .library
                .retain(|candidate| *candidate != oid);
            engine.state.players[0].hand.push(oid);
            engine.state.objects.get_mut(&oid).expect("object").zone = Zone::Hand;
        }
        assert_eq!(graveyard_maximum(&engine, mine, Power, Some(&creatures)), 5);
        assert_eq!(
            graveyard_maximum(&engine, mine, Toughness, Some(&creatures)),
            5
        );

        move_to_graveyard(&mut engine, 1, "colossal_dreadmaw");
        assert_eq!(graveyard_maximum(&engine, mine, Power, Some(&creatures)), 5);
        assert_eq!(
            graveyard_maximum(
                &engine,
                RelativePlayerSet::Opponents,
                Power,
                Some(&creatures)
            ),
            6
        );
    }

    #[test]
    fn issue_546_a_creature_that_dies_reads_its_graveyard_power_without_battlefield_pumps() {
        let decks = Some(vec![
            deck_with_cards(&["grizzly_bears"], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            546_002,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        engine.state.continuous_effects.push(ContinuousEffect {
            trigger_grant_origin: None,
            source_id: None,
            affected: AffectedScope::Single(bear),
            kind: ContinuousEffectKind::PtModify {
                delta_power: 3,
                delta_toughness: 3,
            },
            condition: None,
            duration: EffectDuration::UntilEndOfTurn,
            timestamp: 1,
        });
        assert_eq!(engine.effective_power(bear), Some(5));
        crate::engine::move_object_to_zone(
            &mut engine.state,
            engine.registry,
            bear,
            Zone::Graveyard,
            None,
        )
        .expect("the bear dies");
        assert_eq!(
            graveyard_maximum(
                &engine,
                RelativePlayerSet::Controller,
                tricerules_card_model::ObjectCharacteristic::Power,
                None,
            ),
            2,
            "CR 400.7: the card in the graveyard is a new object without the battlefield pump"
        );
    }

    /// Enigma Drake's power counts instant and sorcery cards in its owner's graveyard in every
    /// zone (CR 604.3), including while it is in that graveyard itself. The count's card filter
    /// reads layers 1-5 of each candidate, so the Drake's own layer-7a ability is not re-entered
    /// (CR 613.8), and a P/T aggregate over the same graveyard still reads that ability's value.
    #[test]
    fn issue_555_a_graveyard_count_cda_reads_its_own_graveyard_without_recursing() {
        let decks = Some(vec![
            deck_with_cards(
                &[
                    "enigma_drake",
                    "enigma_drake",
                    "lightning_bolt",
                    "divination",
                    "fire_ice",
                    "grizzly_bears",
                ],
                "island",
            ),
            deck_with_cards(&["opt", "shock"], "mountain"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            555_001,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let power_in_graveyard = |engine: &GameEngine, oid| {
            let derived = super::super::card_predicates::zone_card_characteristics(
                &engine.state,
                engine.registry,
                oid,
            )
            .expect("a graveyard card has derived characteristics");
            (derived.signed_power(), derived.signed_toughness())
        };

        // A second Drake on the battlefield reads the same graveyard, whose filter evaluates the
        // first Drake there.
        let battlefield_drake = move_to_battlefield(&mut engine, 0, "enigma_drake");
        let drake = move_to_graveyard(&mut engine, 0, "enigma_drake");
        assert_eq!(engine.effective_power(battlefield_drake), Some(0));
        assert_eq!(
            power_in_graveyard(&engine, drake),
            (Some(0), Some(4)),
            "the Drake is a creature card, so it does not count itself"
        );
        move_to_graveyard(&mut engine, 0, "lightning_bolt");
        move_to_graveyard(&mut engine, 0, "grizzly_bears");
        assert_eq!(power_in_graveyard(&engine, drake), (Some(1), Some(4)));
        move_to_graveyard(&mut engine, 0, "fire_ice");
        assert_eq!(
            power_in_graveyard(&engine, drake),
            (Some(2), Some(4)),
            "a split card is one card (CR 709.4)"
        );
        move_to_graveyard(&mut engine, 1, "opt");
        move_to_graveyard(&mut engine, 1, "shock");
        assert_eq!(
            power_in_graveyard(&engine, drake),
            (Some(2), Some(4)),
            "only its owner's graveyard counts (CR 109.5)"
        );

        assert_eq!(engine.effective_power(battlefield_drake), Some(2));
        assert_eq!(engine.effective_toughness(battlefield_drake), Some(4));

        move_to_graveyard(&mut engine, 0, "divination");
        assert_eq!(power_in_graveyard(&engine, drake), (Some(3), Some(4)));
        assert_eq!(engine.effective_power(battlefield_drake), Some(3));

        // A graveyard power maximum reads each card's full derived characteristics, the
        // graveyard Drake's CDA value included.
        let creatures = ZoneCardFilter {
            card_type: Some(CardTypeFilter::Creature),
            ..Default::default()
        };
        assert_eq!(
            graveyard_maximum(
                &engine,
                RelativePlayerSet::Controller,
                tricerules_card_model::ObjectCharacteristic::Power,
                Some(&creatures),
            ),
            3
        );
    }

    /// The derived graveyard reader agrees with the printed outside-stack reading for every
    /// registered card when no effect applies (CR 709.4, 202.3, 712.8a), so moving graveyard
    /// quantities and zone filters onto it changes no answer except through a CDA (CR 604.3).
    #[test]
    fn issue_546_derived_graveyard_characteristics_match_printed_data_for_every_card() {
        use tricerules_card_model::{
            CharacteristicDefiningAbility, PrintedOutsideStack, ZoneCardCharacteristics,
        };
        let decks = Some(vec![
            deck_with_cards(&["grizzly_bears"], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            546_003,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let oid = move_to_graveyard(&mut engine, 0, "grizzly_bears");
        let registry = engine.registry;
        let mut mismatches = Vec::new();
        for definition in registry.definitions() {
            let object = engine.state.objects.get_mut(&oid).expect("object");
            object.card_id = definition.id.clone();
            object.face_up_index = 0;
            object.power = None;
            object.toughness = None;
            let Some(derived) = super::super::card_predicates::zone_card_characteristics(
                &engine.state,
                registry,
                oid,
            ) else {
                mismatches.push(format!("{}: no derived characteristics", definition.id));
                continue;
            };
            let printed = PrintedOutsideStack(definition);
            let mut check = |what: &str, same: bool| {
                if !same {
                    mismatches.push(format!("{}: {what}", definition.id));
                }
            };
            let mut names: Vec<_> = derived.names.iter().map(String::as_str).collect();
            let mut printed_names = definition.names_outside_stack();
            names.sort_unstable();
            printed_names.sort_unstable();
            check("names", names == printed_names);
            check("mana value", derived.mana_value == printed.mana_value());
            for filter in CardTypeFilter::ALL {
                check(
                    &format!("{filter:?}"),
                    derived.matches_card_type(filter) == printed.matches_card_type(filter),
                );
            }
            let mut colors = derived.colors.clone();
            let mut printed_colors = printed.colors();
            colors.sort_by_key(|color| format!("{color:?}"));
            printed_colors.sort_by_key(|color| format!("{color:?}"));
            check("colors", colors == printed_colors);
            let outside_stack_faces: Vec<_> =
                if matches!(definition.layout, Layout::Split | Layout::Room) {
                    definition.faces_iter().collect()
                } else {
                    vec![definition.primary_face()]
                };
            for face in outside_stack_faces {
                for value in &face.types {
                    check(&format!("subtype {value}"), derived.has_type(value));
                }
                for value in &face.supertypes {
                    check(&format!("supertype {value}"), derived.has_supertype(value));
                }
            }
            check(
                "changeling",
                derived.has_type("Elf") == printed.has_subtype("Elf"),
            );
            let face = definition.primary_face();
            let pt_cda = face
                .characteristic_defining_abilities
                .iter()
                .any(|ability| {
                    matches!(
                        ability.definition,
                        CharacteristicDefiningAbility::CountScaledPowerToughness { .. }
                    )
                });
            if !pt_cda && !matches!(definition.layout, Layout::Split | Layout::Room) {
                check("power", derived.signed_power() == face.power.map(i64::from));
                check(
                    "toughness",
                    derived.signed_toughness() == face.toughness.map(i64::from),
                );
            }
        }
        assert!(
            mismatches.is_empty(),
            "{} mismatches:\n{}",
            mismatches.len(),
            mismatches.join("\n")
        );
    }

    #[test]
    fn battlefield_total_power_uses_derived_values_and_generation_aware_source_exclusion() {
        let decks = Some(vec![
            deck_with_cards(&["grizzly_bears", "serra_angel"], "forest"),
            deck_with_cards(&[], "island"),
        ]);
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            67_010,
            &[0, 1],
            20,
            decks,
            true,
        )
        .expect("engine");
        let bear = move_to_battlefield(&mut engine, 0, "grizzly_bears");
        let angel = move_to_battlefield(&mut engine, 0, "serra_angel");
        let filter = BattlefieldPermanentFilter {
            any_of: None,
            controllers: RelativePlayerSet::Controller,
            exclude_source: true,
            matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::Creature,
                ..tricerules_card_model::primitives::ObjectFilter::default()
            }),
        };
        let context = ConditionContext {
            controller: 0,
            source_object_id: angel,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };

        assert_eq!(engine.effective_power(bear), Some(2));
        assert_eq!(engine.effective_power(angel), Some(4));
        assert_eq!(
            engine.battlefield_aggregate_value(
                &filter,
                CohortAggregate::Sum(ObjectCharacteristic::Power),
                context,
            ),
            2,
            "the original source generation is excluded"
        );

        engine.state.zone_change_generation.insert(angel, 1);
        assert_eq!(
            engine.battlefield_aggregate_value(
                &filter,
                CohortAggregate::Sum(ObjectCharacteristic::Power),
                context,
            ),
            6,
            "the same physical id after a zone change is a new object and counts as another"
        );
    }

    #[test]
    fn battlefield_total_power_includes_negative_creature_power_in_thresholds() {
        let deck = deck_with_cards(
            &[
                "grizzly_bears",
                "grizzly_bears",
                "grizzly_bears",
                "grizzly_bears",
                "grizzly_bears",
                "grizzly_bears",
            ],
            "forest",
        );
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            67_012,
            &[0, 1],
            20,
            Some(vec![deck, deck_with_cards(&[], "island")]),
            true,
        )
        .expect("engine");
        let bears: Vec<_> = (0..6)
            .map(|_| move_to_battlefield(&mut engine, 0, "grizzly_bears"))
            .collect();
        let negative = bears[5];
        engine.state.continuous_effects.push(ContinuousEffect {
            source_id: None,
            trigger_grant_origin: None,
            affected: AffectedScope::Single(negative),
            kind: ContinuousEffectKind::PtModify {
                delta_power: -3,
                delta_toughness: 0,
            },
            condition: None,
            duration: EffectDuration::Indefinite,
            timestamp: 1,
        });
        assert_eq!(
            engine.characteristics(negative).unwrap().signed_power,
            Some(-1)
        );

        let filter = BattlefieldPermanentFilter {
            any_of: None,
            controllers: RelativePlayerSet::Controller,
            exclude_source: false,
            matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::Creature,
                ..tricerules_card_model::primitives::ObjectFilter::default()
            }),
        };
        let condition = GameCondition::Quantity {
            count: CountExpression::Cohort {
                cohort: Cohort::Battlefield(filter.clone()),
                aggregate: CohortAggregate::Sum(ObjectCharacteristic::Power),
            },
            min: Some(10),
            max: None,
        };
        let condition_context = ConditionContext {
            controller: 0,
            source_object_id: bears[0],
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };

        assert_eq!(
            engine.battlefield_aggregate_value(
                &filter,
                CohortAggregate::Sum(ObjectCharacteristic::Power),
                condition_context,
            ),
            9
        );
        assert!(!engine.condition_holds(&condition, condition_context));

        // The condition reads the same signed sum as the amount: a lone -1/2 is below zero.
        let lone_negative = BattlefieldPermanentFilter {
            matching: Box::new(tricerules_card_model::primitives::ObjectFilter {
                kind: tricerules_card_model::primitives::TargetKind::Creature,
                name: Some("Grizzly Bears".into()),
                ..tricerules_card_model::primitives::ObjectFilter::default()
            }),
            ..filter
        };
        engine.state.players[0]
            .battlefield
            .retain(|oid| !bears[..5].contains(oid));
        let below_zero = GameCondition::Quantity {
            count: CountExpression::Cohort {
                cohort: Cohort::Battlefield(lone_negative),
                aggregate: CohortAggregate::Sum(ObjectCharacteristic::Power),
            },
            min: None,
            max: Some(-1),
        };
        assert!(
            engine.condition_holds(&below_zero, condition_context),
            "a negative total power is compared signed, not clamped to zero"
        );
    }

    /// CR 800.4a: a player who has left the game has no life total to compare, so a life
    /// condition over that player selects nobody and is false rather than reading a stale total.
    #[test]
    fn quantity_life_condition_ignores_players_who_left_the_game() {
        use tricerules_card_model::primitives::PlayerLifeAggregate;

        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            67_801,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&[], "forest"),
                deck_with_cards(&[], "island"),
            ]),
            true,
        )
        .expect("engine");
        let context = ConditionContext {
            controller: 0,
            source_object_id: 0,
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let opponent_low = GameCondition::Quantity {
            count: CountExpression::PlayerLifeAggregate {
                players: RelativePlayerSet::Opponents,
                aggregate: PlayerLifeAggregate::Minimum,
            },
            min: None,
            max: Some(5),
        };
        engine.state.players[1].life = 3;
        assert!(engine.condition_holds(&opponent_low, context));
        engine.state.players[1].has_lost = true;
        assert!(
            !engine.condition_holds(&opponent_low, context),
            "the departed opponent's last life total is not compared"
        );
    }

    /// Issue #534: battlefield counts evaluate the shared object predicate against live derived
    /// characteristics, so predicates that only targets could express before (current power,
    /// tapped status) now narrow counts and creature-count conditions too.
    #[test]
    fn issue_534_battlefield_counts_use_the_shared_object_predicate() {
        use tricerules_card_model::primitives::{ObjectFilter, PowerComparison, TargetKind};

        let deck = deck_with_cards(
            &["grizzly_bears", "grizzly_bears", "grizzly_bears"],
            "forest",
        );
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            67_534,
            &[0, 1],
            20,
            Some(vec![deck, deck_with_cards(&[], "island")]),
            true,
        )
        .expect("engine");
        let bears: Vec<_> = (0..3)
            .map(|_| move_to_battlefield(&mut engine, 0, "grizzly_bears"))
            .collect();
        engine.state.continuous_effects.push(ContinuousEffect {
            source_id: None,
            trigger_grant_origin: None,
            affected: AffectedScope::Single(bears[0]),
            kind: ContinuousEffectKind::PtModify {
                delta_power: 2,
                delta_toughness: 0,
            },
            condition: None,
            duration: EffectDuration::Indefinite,
            timestamp: 1,
        });
        engine.state.objects.get_mut(&bears[1]).unwrap().tapped = true;
        let context = ConditionContext {
            controller: 0,
            source_object_id: bears[2],
            source_zone_change: 0,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };

        let big = BattlefieldPermanentFilter::matching(
            RelativePlayerSet::Controller,
            ObjectFilter {
                kind: TargetKind::Creature,
                power: Some(PowerComparison::AtLeast(4)),
                ..ObjectFilter::default()
            },
        );
        assert_eq!(
            engine.battlefield_aggregate_value(&big, CohortAggregate::Count, context),
            1
        );
        let lands = BattlefieldPermanentFilter::matching(
            RelativePlayerSet::Controller,
            ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![tricerules_card_model::PermanentTypeFilter::Land],
                ..ObjectFilter::default()
            },
        );
        assert_eq!(
            engine.battlefield_aggregate_value(&lands, CohortAggregate::Count, context),
            0
        );

        let untapped_others = tricerules_card_model::BattlefieldCreatureCountFilter {
            controllers: RelativePlayerSet::Controller,
            exclude_source: true,
            matching: Box::new(ObjectFilter {
                tapped: Some(false),
                ..ObjectFilter::default_creature()
            }),
        };
        assert_eq!(
            engine.battlefield_creature_count(&untapped_others, context),
            1
        );
        let opponents_creatures = tricerules_card_model::BattlefieldCreatureCountFilter {
            controllers: RelativePlayerSet::Opponents,
            ..Default::default()
        };
        assert_eq!(
            engine.battlefield_creature_count(&opponents_creatures, context),
            0
        );
    }

    #[test]
    fn self_cast_cost_paid_reads_only_the_matching_incarnation_and_option() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            67_011,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&["grizzly_bears"], "forest"),
                deck_with_cards(&[], "island"),
            ]),
            true,
        )
        .expect("engine");
        let context = ConditionContext {
            controller: 0,
            source_object_id: 77,
            source_zone_change: 4,
            resolving_spell_id: None,
            stack_item: None,
            previous_effect_result: None,
        };
        let option = |group: &str, option: &str| tricerules_card_model::CastCostOptionRef {
            group_id: tricerules_card_model::ChoiceId::new(group).unwrap(),
            option_id: tricerules_card_model::ChoiceId::new(option).unwrap(),
        };
        let paid = |expected_selected| {
            GameCondition::SelfCastCostPaid(tricerules_card_model::CastCostReceiptCondition {
                group_id: tricerules_card_model::ChoiceId::new("offspring").unwrap(),
                option_id: tricerules_card_model::ChoiceId::new("offspring").unwrap(),
                expected_selected,
            })
        };

        // No record: a permanent that was never a spell, or a permanent copy effect.
        assert!(!engine.condition_holds(&paid(true), context));
        assert!(engine.condition_holds(&paid(false), context));

        let receipt = |cost_options| crate::state::EnteredSpellCastReceipt {
            cost_options,
            mana_spent: Default::default(),
            gift_recipient: None,
        };
        engine.state.entered_spell_cast_receipts.insert(
            77,
            [
                (3, receipt(vec![option("offspring", "offspring")])),
                (4, receipt(vec![option("kicker", "kicker")])),
            ]
            .into(),
        );
        assert!(
            !engine.condition_holds(&paid(true), context),
            "an earlier incarnation's payment and another option do not count"
        );

        engine
            .state
            .entered_spell_cast_receipts
            .get_mut(&77)
            .unwrap()
            .get_mut(&4)
            .unwrap()
            .cost_options
            .push(option("offspring", "offspring"));
        assert!(engine.condition_holds(&paid(true), context));
        assert!(!engine.condition_holds(&paid(false), context));
        assert!(
            engine.condition_holds_with_trigger_context(
                &paid(true),
                context,
                Some(&TriggerContext::default())
            ),
            "the incarnation key, not the live entry fact, carries the payment"
        );
    }

    #[test]
    fn own_cast_colors_read_the_entry_receipt_or_the_matching_permanent_incarnation() {
        let mut engine = GameEngine::new(
            tricerules_cards::registry::global(),
            67_012,
            &[0, 1],
            20,
            Some(vec![
                deck_with_cards(&[], "forest"),
                deck_with_cards(&[], "island"),
            ]),
            true,
        )
        .expect("engine");
        let converge = Amount::Count(CountExpression::ManaColorsSpentToCast);
        let ability_context = |generation| AmountContext {
            source_object_id: 77,
            source_zone_change: generation,
            ..AmountContext::from_condition(ConditionContext {
                controller: 0,
                source_object_id: 77,
                source_zone_change: generation,
                resolving_spell_id: None,
                stack_item: None,
                previous_effect_result: None,
            })
        };
        // A permanent that was never cast reads no colors.
        assert_eq!(engine.resolve_amount(&converge, ability_context(4)), 0);

        let three = crate::state::ManaColorsSpent::from_presence([true, true, false, true, false]);
        engine.state.entered_spell_cast_receipts.insert(
            77,
            [(
                4,
                crate::state::EnteredSpellCastReceipt {
                    cost_options: Vec::new(),
                    mana_spent: crate::state::ManaSpent {
                        colors: three,
                        total: 5,
                    },
                    gift_recipient: None,
                },
            )]
            .into(),
        );
        assert_eq!(
            engine.resolve_amount(&converge, ability_context(4)),
            3,
            "the permanent's ability reads the receipt of the incarnation it belongs to"
        );
        let total = Amount::Count(CountExpression::ManaSpentToCast);
        assert_eq!(engine.resolve_amount(&total, ability_context(4)), 5);
        assert_eq!(engine.resolve_amount(&total, ability_context(5)), 0);
        assert_eq!(
            engine.resolve_amount(&converge, ability_context(5)),
            0,
            "a later incarnation of the same card was not that cast"
        );
        let entry = AmountContext {
            entry_mana_spent: Some(Default::default()),
            ..ability_context(4)
        };
        assert_eq!(
            engine.resolve_amount(&converge, entry),
            0,
            "the entering object's own proposed receipt is authoritative while it enters"
        );
    }
}
