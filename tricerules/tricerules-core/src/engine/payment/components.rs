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
        constraint: ObjectPaymentConstraint,
        source: rv1::CostObjectRef,
        filter: Option<ZoneCardFilter>,
        /// A spell cast from the graveyard isn't one of the cards that pay for it.
        exclude_source: bool,
    },
    /// CR 701.59a: any number of cards from the player's graveyard with total mana value `minimum`
    /// or greater. Spell costs, activation costs and resolving effects all collect evidence through
    /// this one component, whose commit reports the completed action to its observers.
    CollectEvidence {
        minimum: u32,
        /// A spell cast from the graveyard isn't one of the cards that pay for it.
        excluded: Option<ObjectId>,
    },
    /// CR 702.167a: craft materials among permanents the player controls and cards in their
    /// graveyard, exiled together. The source is exiled by its own cost, so it is never one.
    ExileCraftMaterials {
        materials: tricerules_card_model::CraftMaterials,
        source: rv1::CostObjectRef,
    },
    /// Return one permanent to its owner's hand or exile it.
    MovePermanent {
        filter: PermanentPaymentFilter,
        destination: Zone,
    },
    PutHandCardOnLibraryBottom {
        destination: Zone,
    },
    /// Exile one matching card from hand. The spell being cast is never one.
    ExileHandCard {
        filter: ZoneCardFilter,
        excluded: ObjectId,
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

    /// The hand card an announced spell cost discards or exiles, for the spell `source`.
    pub(in crate::engine) fn announced_hand_card(
        cost: &AdditionalCost,
        source: ObjectId,
    ) -> Option<Self> {
        Some(match cost {
            AdditionalCost::DiscardCard => Self::discard(Some(source)),
            AdditionalCost::DiscardMatchingCard { card_type } => Self::Discard {
                filter: Some(*card_type),
                excluded: Some(source),
            },
            AdditionalCost::ExileHandCard { filter } => Self::ExileHandCard {
                filter: filter.clone(),
                excluded: source,
            },
            _ => return None,
        })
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

    pub(in crate::engine) fn announced_move(filter: &ObjectFilter, destination: Zone) -> Self {
        Self::MovePermanent {
            filter: PermanentPaymentFilter::Announced {
                source: None,
                filter: Box::new(filter.clone()),
            },
            destination,
        }
    }

    /// The graveyard cohort an announced cast-cost option exiles, for the spell `source`.
    /// "Total mana value of the targets" is lowered to a fixed minimum before payment.
    pub(in crate::engine) fn cast_graveyard_exile(
        option: &CastCostOptionDef,
        source: rv1::CostObjectRef,
    ) -> Option<Self> {
        Some(match option {
            CastCostOptionDef::ExileGraveyardCards { count, filter, .. } => {
                Self::ExileGraveyardCards {
                    constraint: ObjectPaymentConstraint::ExactCount(*count),
                    source,
                    filter: filter.clone(),
                    exclude_source: true,
                }
            }
            CastCostOptionDef::CollectEvidence { minimum, .. } => Self::CollectEvidence {
                minimum: match minimum {
                    EvidenceMinimum::Fixed(minimum) => *minimum,
                    EvidenceMinimum::TargetsManaValue => 0,
                },
                excluded: Some(source.object_id),
            },
            _ => return None,
        })
    }

    /// How many objects, or how much of them, this payment asks for. The offer, the affordability
    /// check, the prompt and the submitted selection all read the same demand.
    pub(in crate::engine) fn demand(&self) -> ObjectPaymentDemand {
        match self {
            Self::Tap { demand, .. } => *demand,
            Self::ExileGraveyardCards { constraint, .. } => (*constraint).into(),
            Self::CollectEvidence { minimum, .. } => ObjectPaymentConstraint::AggregateMinimum {
                minimum: *minimum,
                contribution: ObjectContributionKind::ManaValue,
            }
            .into(),
            Self::Sacrifice { count, .. } | Self::Untap { count, .. } => {
                ObjectPaymentConstraint::ExactCount(*count).into()
            }
            Self::ExileCraftMaterials { materials, .. } => {
                ObjectPaymentConstraint::ExactCount(materials.count).into()
            }
            Self::Discard { .. }
            | Self::MovePermanent { .. }
            | Self::PutHandCardOnLibraryBottom { .. }
            | Self::ExileHandCard { .. }
            | Self::Blight { .. } => ObjectPaymentConstraint::ExactCount(1).into(),
        }
    }

    /// The graveyard cohort an authored spell or ability cost exiles.
    pub(in crate::engine) fn announced_graveyard_exile(
        source: rv1::CostObjectRef,
        constraint: ObjectPaymentConstraint,
        filter: &ZoneCardFilter,
        exclude_source: bool,
    ) -> Self {
        Self::ExileGraveyardCards {
            constraint,
            source,
            filter: Some(filter.clone()),
            exclude_source,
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
                constraint: ObjectPaymentConstraint::ExactCount(*count),
                source,
                filter: filter.clone(),
                exclude_source: false,
            },
            ResolutionCost::CollectEvidence { minimum } => Self::CollectEvidence {
                minimum: *minimum,
                excluded: None,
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
            Self::ExileHandCard { filter, excluded } => {
                object.zone == Zone::Hand
                    && object.owner == player
                    && *excluded != oid
                    && super::super::card_predicates::zone_card_matches_filter(
                        &engine.state,
                        engine.registry,
                        oid,
                        Some(filter),
                    )
            }
            Self::ExileGraveyardCards {
                filter,
                source,
                exclude_source,
                ..
            } => {
                (!exclude_source || source.object_id != oid)
                    && own_graveyard_card_matches(engine, player, oid, filter.as_ref())
            }
            Self::CollectEvidence { excluded, .. } => {
                *excluded != Some(oid) && own_graveyard_card_matches(engine, player, oid, None)
            }
            Self::ExileCraftMaterials { materials, source } => {
                source.object_id != oid
                    && match object.zone {
                        Zone::Battlefield => PermanentPaymentFilter::Announced {
                            source: Some(source.object_id),
                            filter: Box::new(materials.permanent_filter()),
                        }
                        .matches(engine, player, oid),
                        _ => own_graveyard_card_matches(
                            engine,
                            player,
                            oid,
                            Some(&materials.graveyard_filter()),
                        ),
                    }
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
            Self::MovePermanent { filter, .. } => filter.matches(engine, player, oid),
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
            Self::Discard { .. }
                | Self::PutHandCardOnLibraryBottom { .. }
                | Self::ExileHandCard { .. }
        ) {
            engine.state.players[index]
                .hand
                .iter()
                .copied()
                .filter(|oid| self.matches(engine, player, *oid))
                .collect()
        } else if matches!(
            self,
            Self::ExileGraveyardCards { .. } | Self::CollectEvidence { .. }
        ) {
            engine.state.players[index]
                .graveyard
                .iter()
                .copied()
                .filter(|oid| self.matches(engine, player, *oid))
                .collect()
        } else {
            let graveyard: &[ObjectId] = match self {
                Self::ExileCraftMaterials { .. } => &engine.state.players[index].graveyard,
                _ => &[],
            };
            engine
                .state
                .players
                .iter()
                .flat_map(|p| p.battlefield.iter())
                .chain(graveyard)
                .copied()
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
        let count_valid = !matches!(
            self,
            Self::Sacrifice { count: 0, .. } | Self::Untap { count: 0, .. }
        ) && engine.object_payment_selection_satisfies(self.demand(), objects);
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

fn own_graveyard_card_matches(
    engine: &GameEngine,
    player: PlayerId,
    oid: ObjectId,
    filter: Option<&ZoneCardFilter>,
) -> bool {
    engine
        .state
        .objects
        .get(&oid)
        .is_some_and(|object| object.zone == Zone::Graveyard && object.owner == player)
        && engine
            .state
            .player_idx(player)
            .is_some_and(|index| engine.state.players[index].graveyard.contains(&oid))
        && super::super::card_predicates::zone_card_matches_filter(
            &engine.state,
            engine.registry,
            oid,
            filter,
        )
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

    /// The largest X "greatest toughness among creatures you control" allows.
    pub(in crate::engine) fn greatest_controlled_toughness(&self, player: PlayerId) -> u32 {
        self.state
            .players
            .iter()
            .flat_map(|state| state.battlefield.iter())
            .filter_map(|oid| self.characteristics(*oid))
            .filter(|c| c.controller == player && c.is_creature())
            .filter_map(|c| c.toughness)
            .max()
            .unwrap_or(0)
    }

    /// The current generation of a card `owner` owns that its warp ability exiled (CR 702.185).
    pub(in crate::engine) fn warped_exile_card(
        &self,
        owner: PlayerId,
        oid: ObjectId,
    ) -> Option<u64> {
        let object = self.state.objects.get(&oid)?;
        let generation = self.payment_object_ref(oid).zone_change_generation;
        (object.zone == Zone::Exile
            && object.owner == owner
            && self
                .state
                .warped_exile_incarnations
                .contains(&(oid, generation)))
        .then_some(generation)
    }

    /// The values a receipt keeps for a card chosen off the battlefield.
    pub(in crate::engine) fn chosen_card_values(
        &self,
        oid: ObjectId,
    ) -> crate::state::ChosenCardValues {
        super::super::card_predicates::zone_card_characteristics(&self.state, self.registry, oid)
            .map(|card| crate::state::ChosenCardValues {
                power: card.signed_power,
                toughness: card.signed_toughness,
                mana_value: i64::from(card.mana_value),
            })
            .unwrap_or_default()
    }

    /// Cards that may be chosen for the card half of a "choose a creature you control or ..." cost.
    pub(in crate::engine) fn chosen_cost_card_candidates(
        &self,
        player: PlayerId,
        source: ObjectId,
        card: &ChosenCostCard,
    ) -> Vec<ObjectId> {
        let Some(state) = self
            .state
            .player_idx(player)
            .map(|index| &self.state.players[index])
        else {
            return Vec::new();
        };
        let matches = |oid: &ObjectId| {
            super::super::card_predicates::zone_card_matches_filter(
                &self.state,
                self.registry,
                *oid,
                Some(card.filter()),
            )
        };
        match card {
            ChosenCostCard::RevealFromHand(_) => state
                .hand
                .iter()
                .copied()
                .filter(|oid| *oid != source && matches(oid))
                .collect(),
            ChosenCostCard::OwnedWarpedInExile(_) => {
                let mut cards = self
                    .state
                    .warped_exile_incarnations
                    .iter()
                    .map(|(oid, _)| *oid)
                    .filter(|oid| {
                        *oid != source
                            && self.warped_exile_card(player, *oid).is_some()
                            && matches(oid)
                    })
                    .collect::<Vec<_>>();
                cards.sort_unstable();
                cards.dedup();
                cards
            }
        }
    }

    /// Validate one "choose a creature you control or ..." selection.
    pub(super) fn plan_chosen_cost_object(
        &self,
        player: PlayerId,
        player_idx: usize,
        source: ObjectId,
        permanent: &ObjectFilter,
        card: &ChosenCostCard,
        selection: &rv1::CastCostGroupSelection,
    ) -> Result<(CostDebit, CastCostObjectReceipt), EngineError> {
        use rv1::cast_cost_group_selection::SelectedObject;
        let illegal = || EngineError::Illegal("illegal or stale chosen cast-cost object");
        let describe = |oid: ObjectId| {
            (
                self.state.objects[&oid].card_id.clone(),
                super::super::events::object_display_name(&self.state, self.registry, oid),
            )
        };
        match (&selection.selected_object, &selection.exile_object) {
            (Some(SelectedObject::PermanentId(object_id)), None) => {
                let object_id = *object_id;
                let generation = self.payment_object_ref(object_id).zone_change_generation;
                if generation != selection.expected_zone_change_generation
                    || !self.ability_cost_permanent_matches(player, None, object_id, permanent)
                {
                    return Err(illegal());
                }
                let (card_id, card_name) = describe(object_id);
                Ok((
                    CostDebit::ObservePermanent {
                        object_id,
                        generation,
                        controller: player,
                    },
                    CastCostObjectReceipt::ChosenPermanent {
                        object_id,
                        zone_change_generation: generation,
                        card_id,
                        card_name,
                    },
                ))
            }
            (Some(SelectedObject::HandIndex(slot)), None)
                if matches!(card, ChosenCostCard::RevealFromHand(_)) =>
            {
                let object_id = self.state.players[player_idx]
                    .hand
                    .get(*slot as usize)
                    .copied()
                    .filter(|oid| {
                        self.chosen_cost_card_candidates(player, source, card)
                            .contains(oid)
                    })
                    .ok_or_else(illegal)?;
                let generation = self.payment_object_ref(object_id).zone_change_generation;
                let (card_id, card_name) = describe(object_id);
                Ok((
                    CostDebit::ObserveHand {
                        object_id,
                        generation,
                        owner: player,
                    },
                    CastCostObjectReceipt::RevealedHand {
                        object_id,
                        zone_change_generation: generation,
                        card_id,
                        card_name,
                        values: self.chosen_card_values(object_id),
                    },
                ))
            }
            (None, Some(object))
                if matches!(card, ChosenCostCard::OwnedWarpedInExile(_))
                    && self.payment_object_ref(object.object_id) == *object
                    && self
                        .chosen_cost_card_candidates(player, source, card)
                        .contains(&object.object_id) =>
            {
                let (card_id, card_name) = describe(object.object_id);
                Ok((
                    CostDebit::ObserveExile {
                        object_id: object.object_id,
                        generation: object.zone_change_generation,
                        owner: player,
                    },
                    CastCostObjectReceipt::ChosenExileCard {
                        object_id: object.object_id,
                        zone_change_generation: object.zone_change_generation,
                        card_id,
                        card_name,
                        values: self.chosen_card_values(object.object_id),
                    },
                ))
            }
            _ => Err(illegal()),
        }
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
            ObjectPaymentComponent::ExileHandCard { .. } => CostDebit::ExileHandCard {
                object_id: objects[0].object_id,
                generation: objects[0].zone_change_generation,
                owner: self.state.objects[&objects[0].object_id].owner,
            },
            ObjectPaymentComponent::MovePermanent { destination, .. } => CostDebit::MovePermanent {
                object: objects[0],
                owner: self.state.objects[&objects[0].object_id].owner,
                destination,
            },
            component @ (ObjectPaymentComponent::ExileGraveyardCards { .. }
            | ObjectPaymentComponent::CollectEvidence { .. }
            | ObjectPaymentComponent::ExileCraftMaterials { .. }) => CostDebit::ExileGroup {
                objects: objects
                    .into_iter()
                    .map(|object| (object, self.state.objects[&object.object_id].owner))
                    .collect(),
                component: Box::new(component),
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
