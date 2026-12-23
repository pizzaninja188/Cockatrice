//! Object-backed payment requirements. Authoring vocabularies keep their rules context;
//! these requirements share candidate selection and generation-bound validation before
//! lowering to the transaction's resource debits.

use super::transaction::CostDebit;
use super::*;

/// Resolution filters use mass-effect matching; announced costs use the existing cost
/// predicate (including its source-relative exclusions). Neither is a targeting action.
#[derive(Clone)]
pub(in crate::engine) enum PermanentPaymentFilter {
    Controlled,
    Announced {
        source: Option<ObjectId>,
        filter: Box<ObjectFilter>,
    },
    Resolution {
        source: rv1::CostObjectRef,
        filter: Box<ObjectFilter>,
    },
}

/// How much a selected-object payment needs, and which keyword ability's cost it pays. A creature
/// may contribute something other than its power to a saddle or crew cost (CR 609.4), so the two
/// travel together through offering, validating and committing the payment.
#[derive(Clone, Copy)]
pub(in crate::engine) struct ObjectPaymentDemand {
    pub constraint: ObjectPaymentConstraint,
    pub keyword: Option<ActivatedKeyword>,
}

/// A payment that no keyword ability asks for: spell costs and resolution costs.
impl From<ObjectPaymentConstraint> for ObjectPaymentDemand {
    fn from(constraint: ObjectPaymentConstraint) -> Self {
        Self {
            constraint,
            keyword: None,
        }
    }
}

/// An activated ability's costs together with the keyword ability they belong to, if any.
#[derive(Clone, Copy)]
pub(in crate::engine) struct AbilityCosts<'a> {
    pub costs: &'a [AbilityCost],
    pub keyword: Option<ActivatedKeyword>,
}

impl<'a> From<&'a tricerules_card_model::ActivatedAbilityDef> for AbilityCosts<'a> {
    fn from(ability: &'a tricerules_card_model::ActivatedAbilityDef) -> Self {
        Self {
            costs: &ability.costs,
            keyword: ability.keyword,
        }
    }
}

/// Bare cost lists are a unit-test convenience. Production callers name the ability, so its
/// keyword can't be dropped by accident.
#[cfg(test)]
impl<'a> From<&'a [AbilityCost]> for AbilityCosts<'a> {
    fn from(costs: &'a [AbilityCost]) -> Self {
        Self {
            costs,
            keyword: None,
        }
    }
}

#[cfg(test)]
impl<'a, const N: usize> From<&'a [AbilityCost; N]> for AbilityCosts<'a> {
    fn from(costs: &'a [AbilityCost; N]) -> Self {
        costs.as_slice().into()
    }
}

#[cfg(test)]
impl<'a> From<&'a Vec<AbilityCost>> for AbilityCosts<'a> {
    fn from(costs: &'a Vec<AbilityCost>) -> Self {
        costs.as_slice().into()
    }
}

#[derive(Clone)]
pub(in crate::engine) enum ObjectPaymentComponent {
    Discard {
        filter: Option<CardTypeFilter>,
        excluded: Option<ObjectId>,
    },
    ExileGraveyardCards {
        count: u32,
        source: rv1::CostObjectRef,
        filter: Option<ZoneCardFilter>,
    },
    PutHandCardOnLibraryBottom {
        destination: Zone,
    },
    Sacrifice {
        count: u32,
        filter: PermanentPaymentFilter,
        only_source: Option<rv1::CostObjectRef>,
    },
    Tap {
        demand: ObjectPaymentDemand,
        filter: PermanentPaymentFilter,
        excluded: Option<rv1::CostObjectRef>,
        cast_cost_kind: Option<ObjectCastCostKind>,
    },
    /// The inverse of [`Self::Tap`]: tapped matching permanents, untapped together as one
    /// cost instruction. `excluded` is the source incarnation when it already pays `{Q}`.
    Untap {
        count: u32,
        filter: PermanentPaymentFilter,
        excluded: Option<rv1::CostObjectRef>,
    },
    Blight {
        count: u32,
    },
}

#[derive(Clone)]
pub(super) struct PlannedObjectPayment {
    pub component: ObjectPaymentComponent,
    pub objects: Vec<rv1::CostObjectRef>,
}

impl ObjectPaymentComponent {
    pub(in crate::engine) fn discard(excluded: Option<ObjectId>) -> Self {
        Self::Discard {
            filter: None,
            excluded,
        }
    }

    /// Discard cost restricted to one printed card type (Lluwen, Imperfect Naturalist's
    /// "Discard a land card:"). Shares the resolution cost's filtered hand-discard matching.
    pub(in crate::engine) fn discard_filtered(filter: CardTypeFilter) -> Self {
        Self::Discard {
            filter: Some(filter),
            excluded: None,
        }
    }

    pub(in crate::engine) fn announced_sacrifice(
        source: Option<ObjectId>,
        filter: &ObjectFilter,
        count: u32,
    ) -> Self {
        Self::Sacrifice {
            count,
            filter: PermanentPaymentFilter::Announced {
                source,
                filter: Box::new(filter.clone()),
            },
            only_source: None,
        }
    }

    pub(in crate::engine) fn announced_tap(
        source: Option<ObjectId>,
        filter: &ObjectFilter,
        demand: impl Into<ObjectPaymentDemand>,
        excluded: Option<rv1::CostObjectRef>,
        cast_cost_kind: Option<ObjectCastCostKind>,
    ) -> Self {
        Self::Tap {
            filter: PermanentPaymentFilter::Announced {
                source,
                filter: Box::new(filter.clone()),
            },
            demand: demand.into(),
            excluded,
            cast_cost_kind,
        }
    }

    /// An announced untap cost. A source that also pays its own `{Q}` cannot be untapped a
    /// second time by the same activation, so it is excluded from the selectable cohort.
    pub(in crate::engine) fn announced_untap(
        engine: &GameEngine,
        source: ObjectId,
        filter: &ObjectFilter,
        count: u32,
        source_pays_untap_symbol: bool,
    ) -> Self {
        Self::Untap {
            count,
            filter: PermanentPaymentFilter::Announced {
                source: Some(source),
                filter: Box::new(filter.clone()),
            },
            excluded: source_pays_untap_symbol.then(|| engine.payment_object_ref(source)),
        }
    }

    pub(in crate::engine) fn resolution(
        source: rv1::CostObjectRef,
        cost: &ResolutionCost,
    ) -> Option<Self> {
        Some(match cost {
            ResolutionCost::DiscardCard { filter } => Self::Discard {
                filter: *filter,
                excluded: None,
            },
            ResolutionCost::ExileGraveyardCards { count, filter } => Self::ExileGraveyardCards {
                count: *count,
                source,
                filter: filter.clone(),
            },
            ResolutionCost::PutHandCardOnLibraryBottom => Self::PutHandCardOnLibraryBottom {
                destination: Zone::Library,
            },
            ResolutionCost::SacrificePermanent {
                filter,
                source_only,
            } => Self::Sacrifice {
                count: 1,
                filter: PermanentPaymentFilter::Resolution {
                    source,
                    filter: Box::new(filter.clone()),
                },
                only_source: source_only.then_some(source),
            },
            ResolutionCost::TapPermanents {
                count,
                filter,
                exclude_source,
            } => Self::Tap {
                demand: ObjectPaymentConstraint::ExactCount(*count).into(),
                filter: PermanentPaymentFilter::Resolution {
                    source,
                    filter: Box::new(filter.clone()),
                },
                excluded: (*exclude_source).then_some(source),
                cast_cost_kind: None,
            },
            ResolutionCost::Blight { count } => Self::Blight { count: *count },
            ResolutionCost::None
            | ResolutionCost::Mana(_)
            | ResolutionCost::Waterbend(_)
            | ResolutionCost::PayLife { .. } => return None,
        })
    }

    fn matches(&self, engine: &GameEngine, player: PlayerId, oid: ObjectId) -> bool {
        let Some(object) = engine.state.objects.get(&oid) else {
            return false;
        };
        match self {
            Self::Discard { filter, excluded } => {
                object.zone == Zone::Hand
                    && object.owner == player
                    && *excluded != Some(oid)
                    && resolution::card_matches_type_filter(
                        &engine.state,
                        engine.registry,
                        oid,
                        filter.as_ref(),
                    )
            }
            Self::PutHandCardOnLibraryBottom { .. } => {
                object.zone == Zone::Hand
                    && object.owner == player
                    && engine
                        .state
                        .player_idx(player)
                        .is_some_and(|index| engine.state.players[index].hand.contains(&oid))
            }
            Self::ExileGraveyardCards { filter, .. } => {
                object.zone == Zone::Graveyard
                    && object.owner == player
                    && engine
                        .state
                        .player_idx(player)
                        .is_some_and(|index| engine.state.players[index].graveyard.contains(&oid))
                    && super::super::card_predicates::zone_card_matches_filter(
                        &engine.state,
                        engine.registry,
                        oid,
                        filter.as_ref(),
                    )
            }
            Self::Sacrifice {
                filter,
                only_source,
                ..
            } => {
                only_source.is_none_or(|source| {
                    source.object_id == oid && engine.payment_object_ref(oid) == source
                }) && filter.matches(engine, player, oid)
            }
            Self::Tap {
                filter, excluded, ..
            } => {
                let excluded_incarnation = excluded.as_ref().is_some_and(|excluded| {
                    excluded.object_id == oid && engine.payment_object_ref(oid) == *excluded
                });
                !object.tapped && !excluded_incarnation && filter.matches(engine, player, oid)
            }
            Self::Untap {
                filter, excluded, ..
            } => {
                let excluded_incarnation = excluded.as_ref().is_some_and(|excluded| {
                    excluded.object_id == oid && engine.payment_object_ref(oid) == *excluded
                });
                object.tapped
                    && !excluded_incarnation
                    && super::super::prepare_untap(engine, oid).is_some()
                    && filter.matches(engine, player, oid)
            }
            Self::Blight { .. } => engine.can_blight_creature(player, oid),
        }
    }

    pub(in crate::engine) fn candidates(
        &self,
        engine: &GameEngine,
        player: PlayerId,
    ) -> Vec<ObjectId> {
        let Some(index) = engine.state.player_idx(player) else {
            return Vec::new();
        };
        if matches!(self, Self::Blight { .. }) {
            // Blight publishes ascending object IDs, independently of battlefield vector order.
            return engine.blight_candidates(player);
        }
        if matches!(
            self,
            Self::Discard { .. } | Self::PutHandCardOnLibraryBottom { .. }
        ) {
            engine.state.players[index]
                .hand
                .iter()
                .copied()
                .filter(|oid| self.matches(engine, player, *oid))
                .collect()
        } else if matches!(self, Self::ExileGraveyardCards { .. }) {
            engine.state.players[index]
                .graveyard
                .iter()
                .copied()
                .filter(|oid| self.matches(engine, player, *oid))
                .collect()
        } else {
            engine
                .state
                .players
                .iter()
                .flat_map(|p| p.battlefield.iter().copied())
                .filter(|oid| self.matches(engine, player, *oid))
                .collect()
        }
    }

    pub(super) fn validate(
        &self,
        engine: &GameEngine,
        player: PlayerId,
        objects: &[rv1::CostObjectRef],
    ) -> Result<(), EngineError> {
        let count_valid = match self {
            Self::Tap { demand, .. } => engine.object_payment_selection_satisfies(*demand, objects),
            Self::Sacrifice { count, .. }
            | Self::Untap { count, .. }
            | Self::ExileGraveyardCards { count, .. } => {
                *count > 0 && objects.len() == *count as usize
            }
            _ => objects.len() == 1,
        };
        let candidates = self.candidates(engine, player);
        let mut distinct = HashSet::new();
        if !count_valid
            || !objects.iter().all(|object| {
                distinct.insert(object.object_id)
                    && candidates.contains(&object.object_id)
                    && engine.payment_object_ref(object.object_id) == *object
            })
        {
            return Err(EngineError::Illegal("illegal or stale object payment"));
        }
        if let Self::Blight { count } = self {
            engine.validate_blight(player, *count, &objects[0])?;
        }
        Ok(())
    }
}

impl PermanentPaymentFilter {
    fn matches(&self, engine: &GameEngine, player: PlayerId, oid: ObjectId) -> bool {
        if !engine
            .state
            .objects
            .get(&oid)
            .is_some_and(|object| object.zone == Zone::Battlefield && object.controller == player)
        {
            return false;
        }
        match self {
            Self::Controlled => true,
            Self::Announced { source, filter } => {
                engine.ability_cost_permanent_matches(player, *source, oid, filter)
            }
            Self::Resolution { source, filter } => {
                // CR 115.1 / 400.7: "another creature" is a source-relative exclusion, not a
                // target. The announced-cost path already honors it through
                // `ability_cost_permanent_matches`; resolution branches must share that check so
                // the resolving source's own incarnation is never a legal payment.
                !super::super::targeting::object_fails_source_relations(
                    &engine.state,
                    filter,
                    oid,
                    &super::super::targeting::TargetSourceIdentity::captured(
                        source.object_id,
                        source.zone_change_generation,
                    ),
                    TriggerContext::default(),
                ) && super::super::targeting::object_matches_scoped_mass_filter(
                    engine, oid, filter, player,
                )
            }
        }
    }
}

impl GameEngine {
    pub(super) fn plan_object_payment(
        &self,
        player: PlayerId,
        component: ObjectPaymentComponent,
        objects: &[rv1::CostObjectRef],
    ) -> Result<CostDebit, EngineError> {
        component.validate(self, player, objects)?;
        Ok(CostDebit::Objects(PlannedObjectPayment {
            component,
            objects: objects.to_vec(),
        }))
    }

    /// Lower only after revalidation, before any mutation. Keeping resource debits separate
    /// lets mana, Convoke/Waterbend taps, and other non-object requirements retain their own
    /// planning windows while sharing the same ordered commit.
    pub(super) fn object_payment_debit(
        &self,
        payment: PlannedObjectPayment,
    ) -> Result<CostDebit, EngineError> {
        let objects = payment.objects;
        Ok(match payment.component {
            ObjectPaymentComponent::Discard { .. } => CostDebit::Discard {
                object_id: objects[0].object_id,
                generation: objects[0].zone_change_generation,
                owner: self.state.objects[&objects[0].object_id].owner,
            },
            ObjectPaymentComponent::ExileGraveyardCards {
                count,
                source,
                filter,
            } => CostDebit::ExileGroup {
                objects: objects
                    .into_iter()
                    .map(|object| {
                        let owner = self.state.objects[&object.object_id].owner;
                        (object.object_id, object.zone_change_generation, owner)
                    })
                    .collect(),
                constraint: ObjectPaymentConstraint::ExactCount(count),
                filter,
                source: source.object_id,
                exclude_source: false,
            },
            ObjectPaymentComponent::PutHandCardOnLibraryBottom { destination } => {
                CostDebit::PutHandCardOnLibraryBottom {
                    object_id: objects[0].object_id,
                    generation: objects[0].zone_change_generation,
                    owner: self.state.objects[&objects[0].object_id].owner,
                    destination,
                }
            }
            ObjectPaymentComponent::Sacrifice { .. } => CostDebit::SacrificeGroup {
                objects: objects
                    .into_iter()
                    .map(|object| {
                        let snapshot = self
                            .sacrifice_snapshot(object.object_id)
                            .ok_or(EngineError::Illegal("sacrifice permanent missing"))?;
                        Ok((snapshot, self.state.objects[&object.object_id].owner))
                    })
                    .collect::<Result<_, EngineError>>()?,
            },
            ObjectPaymentComponent::Tap {
                demand,
                cast_cost_kind,
                ..
            } => CostDebit::TapGroup {
                objects: objects
                    .into_iter()
                    .map(|object| (object.object_id, object.zone_change_generation))
                    .collect(),
                demand: Some(demand),
                cast_cost_kind,
            },
            ObjectPaymentComponent::Untap { .. } => CostDebit::UntapGroup {
                objects: objects
                    .into_iter()
                    .map(|object| (object.object_id, object.zone_change_generation))
                    .collect(),
            },
            ObjectPaymentComponent::Blight { count } => CostDebit::Blight {
                object: objects[0],
                count,
            },
        })
    }
}
