//! Activated, triggered, and static ability definitions.

use super::{
    AbilityCost, ActivatedCostModifier, Amount, CardTypeFilter, CastCostReceiptCondition, Color,
    CounterKind, EffectContext, EffectSubject, GameCondition, Keyword, ManaSpendingRestriction,
    ObjectCastCostKind, ObjectContributionKind, ObjectFilter, ObjectPaymentConstraint,
    PermanentEventFilter, PlayerRecipient, PowerComparison, RelativePlayerSet,
    SpecialActionManaPurpose, SpellCostFilter, SpellEffectKind, SpellKeyword, StackSpellFilter,
    TargetController, TargetKind, TargetingDef, ZoneCardFilter,
};
use crate::{AbilityId, AbilityLinkId, AbilityPresentation, ManaAmount, ManaCost, ModalDef};
use serde::{Deserialize, Serialize};

/// Mana abilities whose output is derived from live state print no enumerated options.
static NO_AUTHORED_OPTIONS: Vec<ManaAmount> = Vec::new();

/// One instruction that follows a mana ability's production (CR 605.1a). A mana ability has no
/// stack item (CR 605.3b), so the engine resolves these typed riders directly, in printed order,
/// immediately after adding the mana. The vocabulary is closed: any other trailing instruction
/// makes the ability an ordinary stack ability. A rider must never move a card to or from a
/// library: since the November 2026 CR 605.1a update, "Draw a card" (Chromatic Sphere, the
/// Odyssey Eggs) makes the ability a stack ability that adds mana with `AddMana`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ManaAbilityRider {
    /// Painlands such as Adarkar Wastes and Shivan Reef: "This land deals 1 damage to you."
    /// It is admitted only as the sole rider, through the shared damage pipeline.
    DamageController { amount: u32 },
    /// Veldt and the other Mercadian recharging depletion lands: "Put a depletion counter on
    /// this land." Placement uses the ordinary counter replacement and trigger path.
    PutSourceCounters { counter: CounterKind, count: u32 },
    /// Hickory Woodlot and the other two-counter depletion lands (and Gemstone Mine's mining
    /// shape): "If there are no <counter> counters on this land, sacrifice it."
    SacrificeSourceWithoutCounters { counter: CounterKind },
}

impl ManaAbilityRider {
    fn parse(effect: &SpellEffectKind) -> Option<Self> {
        use super::{EffectSubject, PlayerRecipient};
        match effect {
            SpellEffectKind::DamagePlayer {
                amount: Amount::Fixed(1),
                who: PlayerRecipient::Controller,
            } => Some(Self::DamageController { amount: 1 }),
            SpellEffectKind::PutCounters {
                counter,
                count: Amount::Fixed(count),
                subject: EffectSubject::Source,
            } if *count > 0 => Some(Self::PutSourceCounters {
                counter: *counter,
                count: *count,
            }),
            SpellEffectKind::Conditional { condition, effect } => {
                match (condition, effect.as_ref()) {
                    (
                        GameCondition::Quantity {
                            count: super::CountExpression::SourceCounterCount { counter },
                            min: None,
                            max: Some(0),
                        },
                        SpellEffectKind::Sacrifice {
                            subject: EffectSubject::Source,
                        },
                    ) => Some(Self::SacrificeSourceWithoutCounters { counter: *counter }),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Parse a non-empty trailing rider list. Damage stays the sole rider so the existing
    /// prepared damage pipeline and its attack-payment receipts keep their single-step shape.
    fn parse_all(effects: &[SpellEffectKind]) -> Option<Vec<Self>> {
        if effects.is_empty() {
            return None;
        }
        let riders = effects
            .iter()
            .map(Self::parse)
            .collect::<Option<Vec<_>>>()?;
        if riders.len() > 1
            && riders
                .iter()
                .any(|rider| matches!(rider, Self::DamageController { .. }))
        {
            return None;
        }
        Some(riders)
    }
}

/// The rules zones used by Three Tree Scribe and Slagstone Refinery's departure predicates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventZone {
    Battlefield,
    Graveyard,
    Hand,
    Library,
    Exile,
    Stack,
    Command,
}

/// Which zones satisfy one end of a zone change: a departure trigger's destination, or the origin a
/// [`GraveyardFilter`](super::GraveyardFilter) asks of a card that reached a graveyard this turn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EventZoneSet {
    #[default]
    Any,
    OneOf(Vec<EventZone>),
    Except(Vec<EventZone>),
}

impl EventZoneSet {
    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::OneOf(zones) | Self::Except(zones) if zones.is_empty() => {
                Err("event zone list cannot be empty".into())
            }
            _ => Ok(()),
        }
    }
}

/// CR 603.2c: Three Tree Scribe counts objects, Rot Farm Mortipede counts simultaneous batches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ZoneEventCardinality {
    #[default]
    EachObject,
    OneOrMore,
}

impl ZoneEventCardinality {
    fn is_each_object(&self) -> bool {
        *self == Self::EachObject
    }
}

/// Where an object was as it was put into exile, for
/// [`TriggerCondition::WheneverOneOrMorePutIntoExile`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExileDeparture {
    /// "creatures you control ... are put into exile": a permanent, token or not.
    Battlefield {
        #[serde(default)]
        controller: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
    },
    /// "creature cards in your graveyard are put into exile": never a token.
    Graveyard {
        #[serde(default)]
        owner: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
    },
}

/// One activated ability on a permanent (RON data tier). Cost + effect compose freely.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivatedAbilityDef {
    pub ability_id: AbilityId,
    pub presentation: AbilityPresentation,
    /// The keyword ability this activated ability is, when the rules give the creatures tapped
    /// to pay its cost a meaning of their own: CR 702.171c (they "saddle" the permanent) and
    /// CR 702.122b-c (they "crew" it). The ability is still authored in its expanded form; the
    /// marker is validated against that form and makes the engine record who paid the cost.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyword: Option<ActivatedKeyword>,
    /// CR 305.6 provenance for an authored bundle of subtype-derived mana abilities.
    /// This is distinct from a printed or independently granted ProduceMana ability.
    #[serde(default, skip_serializing_if = "is_false")]
    pub intrinsic_land_mana: bool,
    /// Zone in which this printed activated ability functions.
    #[serde(default)]
    pub source_zone: AbilitySourceZone,
    /// Costs in authored order. Every component is validated before any component is paid.
    pub costs: Vec<AbilityCost>,
    /// Cost modifiers evaluated from live public state during activation preflight.
    #[serde(default)]
    pub cost_modifiers: Vec<ActivatedCostModifier>,
    /// CR 608.2: the ability's effects, resolved in the order written — the same shape and the
    /// same semantics as a spell's `spell_effect`. A single-effect ability is a one-element list.
    pub effect: Vec<SpellEffectKind>,
    /// Authored result-bearing resolution body for this exact ability. Mutually exclusive with
    /// the legacy effect list; target roles bind through the owner's authored target groups.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<crate::CardProgram>,
    /// CR 602.2b / 700.2: a modal activated ability chooses one mode as it is activated.
    /// The initial activated-modal subset accepts one-of-N legacy effect modes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modal: Option<ModalDef>,
    #[serde(default)]
    pub targeting: Option<TargetingDef>,
    /// Additional timing instruction printed after the ability's effect (CR 602.1b). Normal
    /// activated abilities already require priority; this dimension records stricter timing.
    #[serde(default)]
    pub timing: ActivationTiming,
    /// Public conditions that must all hold when activation begins. They are activation
    /// instructions, not intervening-if clauses, and are not checked again on resolution.
    #[serde(default)]
    pub conditions: Vec<GameCondition>,
    /// Maximum successful activations allowed for this object identity in a turn.
    #[serde(default)]
    pub activation_limit: Option<ActivationLimit>,
}

/// An activated keyword ability whose cost is paid by tapping other creatures, and whose payers
/// the rules name. Each is authored as one `TapPermanents` cost (other untapped creatures you
/// control with total power N or greater) plus its effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ActivatedKeyword {
    /// CR 702.171a: "This permanent becomes saddled until end of turn. Activate only as a
    /// sorcery." A creature tapped to pay the cost saddles the permanent (CR 702.171c).
    Saddle,
    /// CR 702.122a: "This permanent becomes an artifact creature until end of turn." A creature
    /// tapped to pay the cost crews the Vehicle (CR 702.122b-c).
    Crew,
}

impl ActivatedKeyword {
    pub fn label(self) -> &'static str {
        match self {
            Self::Saddle => "Saddle",
            Self::Crew => "Crew",
        }
    }

    /// Whether `ability` is exactly the expanded form of this keyword ability. Registry tests use
    /// this to require the marker on every such ability, so a payer record is never missed.
    pub fn matches_expanded_form(self, ability: &ActivatedAbilityDef) -> bool {
        let tap_cost_matches = matches!(
            ability.costs.as_slice(),
            [AbilityCost::TapPermanents {
                constraint: ObjectPaymentConstraint::AggregateMinimum {
                    contribution: ObjectContributionKind::CurrentPower,
                    ..
                },
                filter,
                exclude_source: true,
            }] if *filter
                == ObjectFilter {
                    kind: TargetKind::Creature,
                    controller: TargetController::You,
                    ..ObjectFilter::default()
                }
        );
        let effect_matches = match self {
            Self::Saddle => {
                ability.timing == ActivationTiming::SorcerySpeed
                    && matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::BecomeSaddled {
                            subject: EffectSubject::Source
                        }]
                    )
            }
            Self::Crew => {
                ability.timing == ActivationTiming::Normal
                    && matches!(
                        ability.effect.as_slice(),
                        [SpellEffectKind::AddTypes {
                            subject: EffectSubject::Source,
                            addition,
                        }] if addition.card_types == [PermanentTypeFilter::Creature]
                            && !addition.adds_creature_types()
                            && addition.land_types.is_empty()
                            && addition.artifact_types.is_empty()
                    )
            }
        };
        tap_cost_matches
            && effect_matches
            && ability.source_zone == AbilitySourceZone::Battlefield
            && ability.program.is_none()
            && ability.modal.is_none()
            && ability.targeting.is_none()
            && ability.conditions.is_empty()
            && ability.cost_modifiers.is_empty()
            && ability.activation_limit.is_none()
    }
}

/// A public CR 602.5 activation restriction attached to one activated ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivationLimit {
    /// The count resets only when the current turn actually ends.
    PerTurn { max_activations: u32 },
    /// The count remains spent for this permanent object until a zone change creates a new
    /// object under CR 400.7, or a copy effect gives it new printed abilities. Exhaust is the
    /// first consumer (CR 702.177).
    PerObject { max_activations: u32 },
}

impl ActivationLimit {
    pub fn max_activations(self) -> u32 {
        match self {
            Self::PerTurn { max_activations } | Self::PerObject { max_activations } => {
                max_activations
            }
        }
    }

    fn validate(self) -> Result<(), String> {
        if self.max_activations() == 0 {
            return Err("activation limit must allow at least one activation".into());
        }
        Ok(())
    }
}

/// Extra timing imposed by an activated ability's instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ActivationTiming {
    /// The ordinary CR 117.1b timing: activate while the player has priority.
    #[default]
    Normal,
    /// CR 307.5 / 602.5d: controller's main phase, with priority and an empty stack.
    SorcerySpeed,
}

impl ActivatedAbilityDef {
    /// CR 602.3: these target groups need the engine's multi-actor announcement procedure.
    pub fn requires_opponent_target_choice(&self) -> bool {
        self.targeting
            .as_ref()
            .is_some_and(TargetingDef::requires_opponent_choice)
    }

    pub fn fallback_text(&self, face_name: &str) -> String {
        self.fallback_text_with_path(face_name, std::slice::from_ref(&self.ability_id))
    }

    pub fn fallback_text_with_path(
        &self,
        face_name: &str,
        ability_path: &[crate::AbilityId],
    ) -> String {
        if let Some(cost) = self.embalm_cost() {
            return format!("Embalm {cost}");
        }
        if let Some((materials, cost)) = self.craft_parts() {
            return format!("Craft with {} {cost}.", materials.label());
        }
        if self.modal.is_none()
            && self.conditions.is_empty()
            && self.cost_modifiers.is_empty()
            && self.targeting.is_none()
        {
            if let (Some(costs), Some(effects)) = (
                super::presentation::simple_costs(&self.costs, face_name),
                super::presentation::simple_effects(&self.effect),
            ) {
                let mut text = format!(
                    "{}: {effects}",
                    if costs.is_empty() { "{0}" } else { &costs }
                );
                if self.timing == ActivationTiming::SorcerySpeed {
                    text.push_str(" Activate only as a sorcery.");
                }
                if let Some(limit) = self.activation_limit {
                    text.push_str(&match limit {
                        ActivationLimit::PerTurn { max_activations } => {
                            format!(" Activate at most {max_activations} time(s) each turn.")
                        }
                        ActivationLimit::PerObject { max_activations } => format!(
                            " Activate at most {max_activations} time(s) for this permanent."
                        ),
                    });
                }
                return text;
            }
        }
        crate::ability_fallback(face_name, "activated ability", ability_path)
    }
    /// CR 605.1a: supported mana abilities produce mana, don't target, aren't loyalty
    /// abilities, and neither their cost nor their effect moves a card to or from a library.
    /// The only composite effect admitted is unrestricted mana followed by the typed
    /// [`ManaAbilityRider`] list, which the engine resolves immediately after adding the mana.
    pub fn mana_options(&self) -> Option<&Vec<ManaAmount>> {
        if self.costs.iter().any(AbilityCost::moves_library_card) {
            return None;
        }
        if let Some(options) = self.commander_color_identity_mana_output() {
            return Some(options);
        }
        if self.is_loyalty_ability() || self.targeting.is_some() {
            return None;
        }
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceMana {
                options,
                commander_color_identity: false,
                ..
            }] => Some(options),
            [SpellEffectKind::ProduceManaFromOpponentLands { options }] => Some(options),
            [SpellEffectKind::ProduceManaForEach { options, .. }] => Some(options),
            // The engine derives these outputs from live state; the abilities print no options.
            [SpellEffectKind::ProduceManaOfChosenColor { .. }
            | SpellEffectKind::ProduceManaForEachColorAmong { .. }] => Some(&NO_AUTHORED_OPTIONS),
            [SpellEffectKind::ProduceMana {
                options,
                commander_color_identity: false,
                restriction: None,
                conditional: None,
            }, riders @ ..]
                if ManaAbilityRider::parse_all(riders).is_some() =>
            {
                Some(options)
            }
            _ => None,
        }
    }

    /// The typed instructions that follow this mana ability's production, in printed order.
    /// Empty for every ability that is not a composite mana ability.
    pub fn mana_ability_riders(&self) -> Vec<ManaAbilityRider> {
        if self.is_loyalty_ability() || self.targeting.is_some() {
            return Vec::new();
        }
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceMana {
                commander_color_identity: false,
                restriction: None,
                conditional: None,
                ..
            }, riders @ ..] => ManaAbilityRider::parse_all(riders).unwrap_or_default(),
            _ => Vec::new(),
        }
    }

    /// Arcane Signet and Command Tower use the activating player's frozen Commander identity
    /// rather than a card-authored list of colors. Keep this to the demonstrated printed shape.
    pub fn commander_color_identity_mana_output(&self) -> Option<&Vec<ManaAmount>> {
        if self.source_zone != AbilitySourceZone::Battlefield
            || self.costs.as_slice() != [AbilityCost::Tap]
            || self.is_loyalty_ability()
            || self.targeting.is_some()
        {
            return None;
        }
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceMana {
                options,
                commander_color_identity: true,
                restriction,
                conditional: None,
            }] if restriction
                .as_ref()
                .is_none_or(ManaSpendingRestriction::supports_commander_color_identity_mana) =>
            {
                Some(options)
            }
            _ => None,
        }
    }

    /// Exotic Orchard and Fellwar Stone's shared output rule. The printed abilities are tap
    /// mana abilities on the battlefield; the engine supplies their possible color options.
    pub fn opponent_land_mana_output(&self) -> bool {
        self.source_zone == AbilitySourceZone::Battlefield
            && self.costs.as_slice() == [AbilityCost::Tap]
            && !self.is_loyalty_ability()
            && self.targeting.is_none()
            && matches!(
                self.effect.as_slice(),
                [SpellEffectKind::ProduceManaFromOpponentLands { options }] if options.is_empty()
            )
    }

    /// The supported fixed damage that follows mana production, if this is the bounded
    /// controller-damage mana ability shape. Consumers use this to keep the immediate no-stack
    /// path and its consequential float-undo handling aligned with [`Self::mana_options`].
    pub fn mana_ability_damage_to_controller(&self) -> Option<u32> {
        match self.mana_ability_riders().as_slice() {
            [ManaAbilityRider::DamageController { amount }] => Some(*amount),
            _ => None,
        }
    }

    /// The storage-land output choice, if this ability has the supported source-bound X cost.
    /// The generic `{1}` component is paid in addition to removing exactly X counters.
    pub fn storage_counter_split_mana(&self) -> Option<(Color, Color)> {
        let has_printed_generic_one = matches!(
            self.costs.as_slice(),
            [AbilityCost::Mana(cost), AbilityCost::RemoveXStorageCountersFromSource]
                if cost.to_string() == "{1}"
        );
        if self.source_zone != AbilitySourceZone::Battlefield
            || self.targeting.is_some()
            || !has_printed_generic_one
        {
            return None;
        }
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceSplitManaFromRemovedStorageCounters {
                first_color,
                second_color,
            }] if first_color != second_color => Some((*first_color, *second_color)),
            _ => None,
        }
    }

    /// CR 605.1a classification for all supported mana abilities, including an output selected
    /// by a bounded X/split prompt instead of the enumerated `mana_options` list.
    pub fn is_mana_ability(&self) -> bool {
        self.mana_options().is_some() || self.storage_counter_split_mana().is_some()
    }

    /// The link and amount of a mana ability that makes the permanent's chosen color.
    pub fn chosen_color_mana_output(&self) -> Option<(&AbilityLinkId, u32)> {
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceManaOfChosenColor {
                link_id, amount, ..
            }] => Some((link_id, *amount)),
            _ => None,
        }
    }

    /// The cohort whose colors a "for each color among" mana ability reads.
    pub fn each_color_mana_output(&self) -> Option<&super::BattlefieldPermanentFilter> {
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceManaForEachColorAmong { permanents }] => Some(permanents),
            _ => None,
        }
    }

    /// Whether the costs cannot change what a mana ability that reads the game counts. The engine
    /// reads it before the costs are paid, so mana from the pool and tapping the source fit
    /// (Evendo, Waking Haven; Tarnation Vista), and a sacrifice or removed counter does not.
    fn costs_keep_counted_mana(&self) -> bool {
        match self.costs.as_slice() {
            [AbilityCost::Tap] => true,
            [AbilityCost::Mana(mana), AbilityCost::Tap] => !mana.has_x(),
            _ => false,
        }
    }

    /// The count that multiplies each option of a "for each" mana ability.
    pub fn mana_multiplier_count(&self) -> Option<&super::CountExpression> {
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceManaForEach { count, .. }] => Some(count),
            _ => None,
        }
    }

    pub fn mana_restriction(&self) -> Option<&super::ManaSpendingRestriction> {
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceMana { restriction, .. }
            | SpellEffectKind::ProduceManaOfChosenColor { restriction, .. }] => {
                restriction.as_ref()
            }
            _ => None,
        }
    }

    pub fn conditional_mana_output(&self) -> Option<&super::ConditionalManaOutput> {
        match self.effect.as_slice() {
            [SpellEffectKind::ProduceMana { conditional, .. }] => conditional.as_ref(),
            _ => None,
        }
    }

    /// CR 702.6a: equip has "Activate only as a sorcery" built in.
    pub fn is_equip(&self) -> bool {
        self.effect.iter().any(|effect| {
            matches!(
                effect,
                SpellEffectKind::Equip { .. } | SpellEffectKind::EquipPlaneswalker { .. }
            )
        })
    }

    /// CR 702.29a, 702.29e-f: "Cycling [cost]" means "[Cost], Discard this card: Draw a card", and
    /// typecycling, which is also cycling, searches for a card of the type instead. Cards author
    /// that meaning, so the meaning identifies the ability. Other abilities that discard their own
    /// card (channel, bloodrush, transmute's sorcery timing) differ in effect or restrictions.
    pub fn is_cycling(&self) -> bool {
        let draws_or_searches = match self.effect.as_slice() {
            [SpellEffectKind::Draw { who, count }] => {
                *who == PlayerRecipient::Controller && *count == Amount::Fixed(1)
            }
            [SpellEffectKind::SearchLibrary {
                who: PlayerRecipient::Controller,
                optional: false,
                count: Amount::Fixed(1),
                filter: Some(_),
                mana_value_x: None,
                selection_constraint: None,
                slots,
                zones,
                destination: super::SearchDestination::Hand,
                conditional_destination: None,
                shuffle: true,
                reveal: true,
                selection_bounds: None,
            }] => slots.is_empty() && *zones == super::SearchZoneSelection::default(),
            _ => false,
        };
        draws_or_searches
            && self.source_zone == AbilitySourceZone::Hand
            && self.costs.contains(&AbilityCost::DiscardSelf)
            && self.timing == ActivationTiming::Normal
            && self.program.is_none()
            && self.modal.is_none()
            && self.targeting.is_none()
            && self.conditions.is_empty()
            && self.activation_limit.is_none()
    }

    pub fn is_loyalty_ability(&self) -> bool {
        self.costs
            .iter()
            .any(|cost| matches!(cost, AbilityCost::Loyalty(_) | AbilityCost::LoyaltyX))
    }

    /// Equip carries the same timing instruction intrinsically (CR 702.6a), so callers use this
    /// one query instead of maintaining separate explicit/keyword timing paths.
    pub fn requires_sorcery_speed(&self) -> bool {
        self.timing == ActivationTiming::SorcerySpeed
            || self.is_equip()
            || self.is_loyalty_ability()
    }

    /// A resolving grant has no stable ability-definition owner in the registry, so it cannot
    /// refer to an authored program that needs an exact compiled owner.
    pub(crate) fn reject_unowned_authored_program(&self) -> Result<(), String> {
        if self
            .targeting
            .as_ref()
            .is_some_and(TargetingDef::requires_per_opponent_targets)
        {
            return Err("resolving-created abilities cannot use per-opponent targeting".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_copy_keeping_this_ability)
        {
            return Err("resolving-created abilities cannot use keeps_this_ability".into());
        }
        if self.program.is_some() {
            return Err("resolving-created abilities cannot use authored programs".into());
        }
        Ok(())
    }

    fn validate_modal_shape(&self, modal: &ModalDef) -> Result<(), String> {
        if !self.effect.is_empty() || self.program.is_some() || self.targeting.is_some() {
            return Err(
                "activated ability modal is mutually exclusive with flat effects, program, and targeting".into(),
            );
        }
        if self.source_zone != AbilitySourceZone::Battlefield {
            return Err("activated modal abilities currently require a battlefield source".into());
        }
        if modal.min_modes != 1
            || modal.max_modes != 1
            || modal.mode_limit.is_some()
            || modal.modes.len() < 2
        {
            return Err(
                "activated modal abilities require at least two modes and exactly one selected mode".into(),
            );
        }
        if modal.all_modes_cast_cost.is_some() {
            return Err("activated ability modes cannot use all-modes cast costs".into());
        }
        for mode in &modal.modes {
            if mode.effects.iter().any(|effect| {
                effect.contains_copy_with_mana_value_x()
                    || effect.contains_copy_keeping_this_ability()
                    || effect.contains_copy_of_trigger_exiled_card()
            }) {
                return Err(
                    "BecomeCopy ability and trigger bindings require an unmodal ability".into(),
                );
            }
            if mode
                .targeting
                .as_ref()
                .is_some_and(TargetingDef::requires_per_opponent_targets)
            {
                return Err("activated ability modes cannot use per-opponent targeting".into());
            }
            if mode.linked_cast_cost.is_some() {
                return Err("activated ability modes cannot have linked cast costs".into());
            }
            if mode.program.is_some() {
                return Err("activated ability modes currently require legacy effect lists".into());
            }
            if mode
                .targeting
                .as_ref()
                .is_some_and(TargetingDef::requires_opponent_choice)
            {
                return Err(
                    "activated ability modes cannot use opponent-chosen target groups".into(),
                );
            }
            if mode.targeting.as_ref().is_some_and(|targeting| {
                targeting
                    .groups
                    .iter()
                    .any(|group| group.cast_cost_expansion.is_some())
            }) {
                return Err(
                    "activated ability modes cannot use spell cast-cost target expansions".into(),
                );
            }
        }

        modal.validate_for_activated_modal_owner()?;
        for mode in &modal.modes {
            // Validate each selected body exactly like an ordinary activation, while removing
            // the modal owner before recursing so nested modal definitions cannot bypass shape
            // validation.
            let mut mode_ability = self.clone();
            mode_ability.effect.clone_from(&mode.effects);
            mode_ability.program = None;
            mode_ability.modal = None;
            mode_ability.targeting.clone_from(&mode.targeting);
            if mode_ability
                .effect
                .iter()
                .any(SpellEffectKind::could_add_mana_to_pool)
            {
                return Err("activated modal abilities cannot be mana abilities".into());
            }
            mode_ability.validate_activated_modal_mode_shape()?;
        }
        Ok(())
    }

    pub(crate) fn validate_shape(&self) -> Result<(), String> {
        self.validate_shape_inner(false)
    }

    fn validate_activated_modal_mode_shape(&self) -> Result<(), String> {
        if self.modal.is_some() || self.program.is_some() {
            return Err(
                "activated modal modes require a direct legacy effect list without a nested modal or program"
                    .into(),
            );
        }
        self.validate_shape_inner(true)
    }

    fn validate_shape_inner(&self, allow_activated_modal_mode_effect: bool) -> Result<(), String> {
        self.ability_id.validate()?;
        self.presentation.validate()?;
        if self.source_zone == AbilitySourceZone::Exile {
            return Err("activated abilities do not yet function from exile".into());
        }
        if let Some(keyword) = self.keyword {
            if allow_activated_modal_mode_effect || !keyword.matches_expanded_form(self) {
                return Err(format!(
                    "{} keyword ability must be exactly one sorcery-timed (Saddle) or ordinary (Crew) \
                     battlefield ability that taps other untapped creatures you control by total \
                     power and makes its source saddled or a creature",
                    keyword.label()
                ));
            }
        }
        self.validate_craft()?;
        SpellEffectKind::validate_distribution_owner(
            &self.effect,
            self.targeting.as_ref(),
            !allow_activated_modal_mode_effect
                && self.modal.is_none()
                && self.program.is_none()
                && self.source_zone == AbilitySourceZone::Battlefield
                && !self.requires_opponent_target_choice(),
        )?;
        if let Some(modal) = &self.modal {
            return self.validate_modal_shape(modal);
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_delayed_planeswalker_phase_out)
        {
            let group = self
                .targeting
                .as_ref()
                .and_then(|targeting| (targeting.groups.len() == 1).then(|| &targeting.groups[0]));
            if allow_activated_modal_mode_effect
                || self.program.is_some()
                || self.source_zone != AbilitySourceZone::Battlefield
                || !matches!(self.costs.as_slice(), [AbilityCost::Loyalty(1)])
                || self.effect.len() != 1
                || !self.effect[0].is_delayed_planeswalker_phase_out()
                || !group.is_some_and(|group| {
                    group.min == 0
                        && group.max == 2
                        && group.effect_indices == [0]
                        && group.chooser == super::TargetChooser::Controller
                        && group.distinct_from.is_empty()
                        && group.relation.is_none()
                        && group.cast_cost_expansion.is_none()
                })
            {
                return Err("delayed planeswalker phasing requires one direct +1 battlefield activation and one controller-chosen 0..2 target group".into());
            }
        }
        if self.source_zone != AbilitySourceZone::Battlefield
            && self
                .effect
                .iter()
                .any(|effect| matches!(effect, SpellEffectKind::EquipPlaneswalker { .. }))
        {
            return Err("EquipPlaneswalker requires a battlefield activated-ability source".into());
        }
        if self.effect.is_empty() && self.program.is_none() {
            return Err("activated ability must contain at least one effect".into());
        }
        let has_x_mana_cost = self
            .costs
            .iter()
            .any(|cost| matches!(cost, AbilityCost::Mana(mana) if mana.has_x()));
        if !has_x_mana_cost
            && self
                .effect
                .iter()
                .any(SpellEffectKind::contains_copy_with_mana_value_x)
        {
            return Err("BecomeCopy mana_value_is_x requires an {X} mana cost".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_copy_of_trigger_exiled_card)
        {
            return Err("BecomeCopy TriggerExiledCard requires a trigger".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_chain_veil_permission)
            && (self.effect.as_slice() != [SpellEffectKind::GrantChainVeilLoyaltyPermission]
                || self.source_zone != AbilitySourceZone::Battlefield
                || self.targeting.is_some()
                || self.program.is_some())
        {
            return Err(
                "Chain Veil permission requires a direct untargeted battlefield activation".into(),
            );
        }
        if !self.effect.is_empty() && self.program.is_some() {
            return Err("activated ability cannot combine a program with legacy effects".into());
        }
        if self.program.is_some()
            && self.source_zone != super::AbilitySourceZone::Battlefield
            && self
                .targeting
                .as_ref()
                .is_some_and(TargetingDef::requires_opponent_choice)
        {
            return Err("authored opponent-choice groups require a battlefield source".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_unscoped_exile_observed_objects)
        {
            return Err(
                "ExileObservedObjects is only valid in the approved token-copy delayed ability, not a direct activated effect"
                    .into(),
            );
        }
        let has_count_scaled_mana = self
            .effect
            .iter()
            .any(SpellEffectKind::contains_count_scaled_mana);
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_unscoped_phase_out_observed_objects)
        {
            return Err("PhaseOutObservedObjects requires its exact delayed child".into());
        }
        let is_supported_count_scaled_mana_ability = matches!(
            self.effect.as_slice(),
            [SpellEffectKind::ProduceManaForEach { .. }]
        ) && self.source_zone
            == AbilitySourceZone::Battlefield
            && self.costs_keep_counted_mana();
        if has_count_scaled_mana && !is_supported_count_scaled_mana_ability {
            return Err(
                "ProduceManaForEach must be the sole direct effect of a battlefield activated ability that costs only tap, or mana without X and tap"
                    .into(),
            );
        }
        let has_commander_color_identity_mana = self.effect.iter().any(|effect| {
            matches!(
                effect,
                SpellEffectKind::ProduceMana {
                    commander_color_identity: true,
                    ..
                }
            )
        });
        if has_commander_color_identity_mana
            && self.commander_color_identity_mana_output().is_none()
        {
            return Err(
                "commander color identity mana must be the sole direct effect of a battlefield activated ability whose only cost is tap"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_opponent_land_mana_output)
            && !self.opponent_land_mana_output()
        {
            return Err(
                "ProduceManaFromOpponentLands must be the sole effect of a battlefield activated ability whose only cost is tap"
                    .into(),
            );
        }
        if self.each_color_mana_output().is_some() && !self.costs_keep_counted_mana() {
            return Err(
                "ProduceManaForEachColorAmong supports only tap, or mana without X and tap".into(),
            );
        }
        let has_storage_counter_split_mana = self
            .effect
            .iter()
            .any(SpellEffectKind::contains_storage_counter_split_mana);
        let has_x_storage_counter_cost = self
            .costs
            .iter()
            .any(|cost| matches!(cost, AbilityCost::RemoveXStorageCountersFromSource));
        let loyalty_cost_count = self
            .costs
            .iter()
            .filter(|cost| matches!(cost, AbilityCost::Loyalty(_) | AbilityCost::LoyaltyX))
            .count();
        if loyalty_cost_count > 1 {
            return Err("activated ability may have only one loyalty cost".into());
        }
        let has_mana_x_cost = self.costs.iter().any(|cost| match cost {
            AbilityCost::Mana(mana) | AbilityCost::Waterbend(mana) => mana.has_x(),
            _ => false,
        });
        let pay_x_life_count = self
            .costs
            .iter()
            .filter(|cost| matches!(cost, AbilityCost::PayXLife))
            .count();
        if pay_x_life_count > 1 || (pay_x_life_count == 1 && !has_mana_x_cost) {
            return Err(
                "PayXLife must appear once, on an activated ability whose mana cost announces X"
                    .into(),
            );
        }
        if self.costs.contains(&AbilityCost::LoyaltyX)
            && (has_mana_x_cost || has_storage_counter_split_mana || has_x_storage_counter_cost)
        {
            return Err(
                "LoyaltyX cannot share the activated-ability X choice with mana or storage-counter X"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_activated_ability_x_mana_value_limit)
            && self
                .costs
                .iter()
                .filter(|cost| matches!(cost, AbilityCost::LoyaltyX))
                .count()
                != 1
        {
            return Err(
                "ExileAll ActivatedAbilityX requires exactly one activated LoyaltyX cost".into(),
            );
        }
        if (has_storage_counter_split_mana || has_x_storage_counter_cost)
            && self.storage_counter_split_mana().is_none()
        {
            return Err(
                "RemoveXStorageCountersFromSource and storage-counter split mana must appear together as the sole direct output of a battlefield ability with a {1} cost"
                    .into(),
            );
        }
        if !self.is_mana_ability()
            && (self
                .effect
                .iter()
                .any(SpellEffectKind::contains_mana_ability_output)
                || self.program.as_ref().is_some_and(|program| {
                    program_performs_any(program, &SpellEffectKind::contains_mana_ability_output)
                }))
        {
            return Err(
                "this activated ability is not a mana ability (CR 605.1a), so it resolves on the stack and must add mana with AddMana instead of a ProduceMana output"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::requires_triggering_spell_context)
        {
            return Err("activated abilities cannot reference triggering-spell context".into());
        }
        if self.is_loyalty_ability() && self.source_zone != AbilitySourceZone::Battlefield {
            return Err("loyalty abilities require a battlefield source".into());
        }
        let return_unblocked_count = self
            .costs
            .iter()
            .filter(|cost| matches!(cost, AbilityCost::ReturnUnblockedAttacker))
            .count();
        if return_unblocked_count > 1 {
            return Err("activated ability may return only one unblocked attacker".into());
        }
        if return_unblocked_count == 1 && self.source_zone != AbilitySourceZone::Hand {
            return Err("return-unblocked-attacker cost requires a hand source".into());
        }
        let ninjutsu_entry_count = self
            .effect
            .iter()
            .filter(|effect| {
                matches!(
                    effect,
                    SpellEffectKind::PutAbilitySourceOntoBattlefieldTappedAndAttacking
                )
            })
            .count();
        if return_unblocked_count != ninjutsu_entry_count || ninjutsu_entry_count > 1 {
            return Err(
                "return-unblocked-attacker cost and tapped-attacking source entry must occur together exactly once"
                    .into(),
            );
        }
        let return_tapped_creature_count = self
            .costs
            .iter()
            .filter(|cost| matches!(cost, AbilityCost::ReturnTappedCreature))
            .count();
        let source_entry_count = self
            .effect
            .iter()
            .filter(|effect| {
                matches!(
                    effect,
                    SpellEffectKind::PutAbilitySourceOntoBattlefield { .. }
                )
            })
            .count();
        if self.program.as_ref().is_some_and(|program| {
            program_performs_any(program, &|effect| {
                matches!(
                    effect,
                    SpellEffectKind::PutAbilitySourceOntoBattlefield { .. }
                        | SpellEffectKind::PutAbilitySourceOntoBattlefieldTappedAndAttacking
                )
            })
        }) {
            return Err("activated ability-source battlefield entry must be a flat effect".into());
        }
        if return_tapped_creature_count > 1 {
            return Err("activated ability may return only one tapped creature".into());
        }
        if return_tapped_creature_count == 1 && self.source_zone != AbilitySourceZone::Hand {
            return Err("return-tapped-creature cost requires a hand source".into());
        }
        // CR 113.6m: a graveyard ability may simply return its own source (Balustrade Wurm). A
        // hand ability's entry is the Web-slinging-style pairing with its returned creature.
        if source_entry_count > 1
            || (self.source_zone != AbilitySourceZone::Graveyard
                && return_tapped_creature_count != source_entry_count)
        {
            return Err(
                "ability-source entry must occur once, from a graveyard source or together with a return-tapped-creature cost"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_trigger_object_reference)
        {
            return Err("activated abilities cannot reference a trigger object".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::requires_unblocked_opponent_attack_group)
        {
            return Err(
                "GiveControlOfSourceToAttackingPlayer requires a post-blocker player attack-group trigger"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_defending_player_reference)
        {
            return Err("activated abilities cannot reference a trigger's defending player".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::targets_affected_player)
        {
            return Err("activated abilities cannot target a trigger's affected player".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_trigger_event_count)
        {
            return Err("activated abilities cannot reference a trigger event's count".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::reads_damage_prevented_this_way)
        {
            return Err("DamagePreventedThisWay is read only by a delayed trigger".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::reads_trigger_object)
        {
            return Err("activated abilities cannot read a trigger event's object".into());
        }
        for condition in &self.conditions {
            condition.validate_unbound()?;
        }
        for modifier in &self.cost_modifiers {
            modifier.validate()?;
        }
        if let Some(limit) = self.activation_limit {
            limit.validate()?;
        }
        if self
            .costs
            .iter()
            .filter(|cost| matches!(cost, AbilityCost::Mana(_)))
            .count()
            > 1
        {
            return Err("activated ability may have at most one mana cost component".into());
        }
        if self
            .costs
            .iter()
            .filter(|c| matches!(c, AbilityCost::Waterbend(_)))
            .count()
            > 1
        {
            return Err("activated ability may have at most one Waterbend component".into());
        }
        for cost in &self.costs {
            cost.validate()?;
            if let AbilityCost::SacrificePermanent { filter, .. }
            | AbilityCost::TapPermanents { filter, .. }
            | AbilityCost::UntapPermanents { filter, .. } = cost
            {
                filter.validate_characteristic_constraints()?;
                if !filter.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                        && leaf.controller == TargetController::You
                }) {
                    return Err(
                        "selected permanent cost filter requires Creature or AnyPermanent and controller: You"
                            .into(),
                    );
                }
            }
        }
        if self.costs.iter().any(|cost| {
            matches!(
                cost,
                AbilityCost::Tap
                    | AbilityCost::Untap
                    | AbilityCost::TapPermanents { .. }
                    | AbilityCost::UntapPermanents { .. }
                    | AbilityCost::SacrificeSelf
            )
        }) && self.source_zone != AbilitySourceZone::Battlefield
        {
            return Err("tap, untap and sacrifice-self costs require a battlefield source".into());
        }
        if self.costs.contains(&AbilityCost::DiscardSelf)
            && self.source_zone != AbilitySourceZone::Hand
        {
            return Err("discard-self cost requires a hand source".into());
        }
        if self.costs.contains(&AbilityCost::ExileSelf)
            && !matches!(
                self.source_zone,
                AbilitySourceZone::Battlefield | AbilitySourceZone::Graveyard
            )
        {
            return Err("exile-self cost requires a battlefield or graveyard source".into());
        }
        if self.source_zone != AbilitySourceZone::Battlefield
            && self.effect.iter().any(|effect| {
                matches!(
                    effect,
                    SpellEffectKind::CreateTokenCopies {
                        source: super::TokenCopySource::Source,
                        ..
                    }
                )
            })
        {
            return Err("source token copies require a battlefield ability source".into());
        }
        if self.effect.iter().any(|effect| {
            matches!(
                effect,
                SpellEffectKind::CreateTokenCopies {
                    source: super::TokenCopySource::SourceCard,
                    ..
                }
            )
        }) && (self.source_zone != AbilitySourceZone::Graveyard
            || !self.costs.contains(&AbilityCost::ExileSelf))
        {
            return Err(
                "source-card token copies require a graveyard ability that exiles its card".into(),
            );
        }
        if self.source_zone != AbilitySourceZone::Battlefield
            && self
                .effect
                .iter()
                .any(SpellEffectKind::requires_source_counters)
        {
            return Err("source counter quantities require a battlefield ability source".into());
        }
        if self
            .effect
            .iter()
            .any(|effect| matches!(effect, SpellEffectKind::MemoryJarExileHands))
            && (self.costs.as_slice() != [AbilityCost::Tap, AbilityCost::SacrificeSelf]
                || self.source_zone != AbilitySourceZone::Battlefield
                || self.targeting.is_some()
                || self.program.is_some())
        {
            return Err("Memory Jar hand exile requires its exact activated-ability shape".into());
        }
        if self
            .effect
            .iter()
            .any(|effect| matches!(effect, SpellEffectKind::ReturnMemoryJarHands))
        {
            return Err("Memory Jar hand return requires its delayed trigger".into());
        }
        for effect in &self.effect {
            if allow_activated_modal_mode_effect {
                effect.validate_activated_modal_mode_effect()?;
            } else {
                effect.validate_direct_activated_legacy_effect()?;
            }
        }
        SpellEffectKind::validate_list(&self.effect)?;
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_triggering_attacking_player)
        {
            return Err("TriggeringAttackingPlayer requires a triggered ability".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::requires_attack_trigger)
            || self
                .program
                .as_ref()
                .is_some_and(program_requires_attack_trigger)
        {
            return Err("attack-recipient effects require an attack trigger".into());
        }
        if self.program.is_some() {
            Ok(())
        } else {
            TargetingDef::validate_activation(
                self.targeting.as_ref(),
                &self.effect,
                self.source_zone,
                &self.costs,
            )
        }
    }
}

// ---------------------------------------------------------------------------
// Triggered abilities
// ---------------------------------------------------------------------------

/// Condition that causes a triggered ability to fire (CR 603).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TriggerCondition {
    /// Megrim and Waste Not observe semantic discards, including replaced destinations.
    WheneverPlayerDiscardsCard {
        #[serde(default)]
        player: CastTriggerPlayer,
        #[serde(default)]
        filter: Option<super::ZoneCardFilter>,
    },
    /// CR 603.2c: one occurrence per committed discard action. Scrounging Skyray and Marauding
    /// Mako group every card one instruction or cost made a player discard into one trigger and
    /// read the committed cardinality as `Amount::EventCount` ("that many").
    WheneverPlayerDiscardsOneOrMoreCards {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// CR 502.3 / 603.2c: one trigger for the active player's untap action when this ability's
    /// controller is that active player and at least one of their permanents actually untapped.
    /// The completed action's successful untap count is available as `Amount::EventCount`.
    WheneverControllerUntapsOneOrMorePermanents,
    /// Rings of Brighthearth and Locus of Enlightenment observe a completed activation controlled
    /// by this ability's controller. Mana abilities do not use this event (CR 605.1a).
    WheneverControllerActivatesNonManaAbility,
    /// The Millennium Calendar's CR 603.8 state trigger. This is checked from current rules state,
    /// not collected from a discrete counter-placement event, and its original ability is
    /// suppressed until it resolves, is countered, or otherwise leaves the stack.
    WhenSourceHasAtLeast1000TimeCounters,
    /// When this permanent enters the battlefield.
    WhenSelfEntersBattlefield,
    /// CR 708.8: this permanent was turned face up, by the morph/disguise/manifest/cloak special
    /// action (CR 116.2b) or by an effect. The ability exists only on the face-up permanent, so
    /// it is matched after the change. CR 701.40g/701.58g: a manifested or cloaked instant or
    /// sorcery card that is revealed and left face down does not trigger it. Dog Walker and
    /// Exit Specialist trigger on their own disguise cost; Skirk Alarmist's effect counts too.
    WhenSelfTurnedFaceUp,
    /// CR 708.8, observer form: each matching permanent turned face up, matched as it is once face
    /// up. The event binds that permanent as the trigger object: Pyrotechnic Performer, Secret
    /// Plans, Trail of Mystery. The source sees its own turning face up unless the filter excludes
    /// it.
    WheneverPermanentTurnedFaceUp {
        #[serde(default)]
        controller: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
    },
    /// CR 701.27f: this permanent transformed into the face that prints this ability ("Whenever
    /// this creature transforms into Trystan, Penitent Culler", "When this creature transforms into
    /// Awoken Horror"). It is matched after the change, so only the ability of the face now up can
    /// fire. Entering with that face up isn't transforming, and neither is flipping (CR 710) or
    /// turning face up. Pair it with `WhenSelfEntersBattlefield` for "enters or transforms into".
    WhenSelfTransformsIntoThisFace,
    /// CR 702.170a / 702.170c: this card became plotted, by its own plot special action or by
    /// an effect. The card is in exile by then, so the ability functions from exile and must
    /// declare `source_zone: Exile`. Aloe Alchemist and Longhorn Sharpshooter.
    WhenSelfBecomesPlotted,
    /// CR 702.29c: "When you cycle this card", that is, when it is discarded to pay the cost of
    /// one of its own cycling or typecycling abilities. Declare `source_zone: Graveyard`, where the
    /// card normally ends up; the engine matches it in whatever zone the discard put it (exile,
    /// under Leyline of the Void). `"X"` reads the X paid in that cycling cost. Valor's Flagship,
    /// Shark Typhoon and Magmakin Artillerist.
    WhenSelfCycled,
    /// CR 702.179d: "Whenever one or more opponents lose life during your turn", the event of the
    /// rules' own sourceless speed ability ([`crate::speed`]). The engine matches it where life
    /// changes are committed, so it has no permanent source; the registry rejects it on cards.
    InherentSpeed,
    /// When this permanent enters or is put into a graveyard from the battlefield. Ichor
    /// Wellspring uses one printed ability for both the entry event (CR 603.6a) and the
    /// battlefield-to-graveyard event (CR 603.6c / 603.10a).
    WhenSelfEntersOrIsPutIntoGraveyardFromBattlefield,
    /// CR 714.2b: a printed Saga chapter triggers whenever lore counters cross one of these
    /// chapter numerals. A single definition may carry multiple numerals for "III, IV" text.
    SagaChapter { chapters: Vec<u32> },
    /// CR 716.2a: this Class became the named level. The ability must be in that level's bar.
    WhenThisClassBecomesLevel { level: u32 },
    /// Whenever this permanent changes from untapped to tapped. Entering the battlefield tapped
    /// is an entry status, not this event (CR 603.6d / 701.26).
    WheneverSelfBecomesTapped,
    /// This permanent was one of the objects tapped while paying the named cast-cost kind.
    WheneverSelfTappedForCastCost { kind: ObjectCastCostKind },
    /// CR 702.171c / 702.122b: this creature was tapped to pay the cost of another permanent's
    /// keyword ability among `keywords`: "whenever this creature saddles a Mount or crews a
    /// Vehicle" (Reckless Velocitaur, Canyon Vaulter). That Mount or Vehicle, as it existed when
    /// the cost was paid, is the `TriggerObject`. One occurrence per payment.
    WheneverSelfTappedForKeywordCost { keywords: Vec<ActivatedKeyword> },
    /// CR 702.171b: an effect made this permanent saddled, whether by its saddle ability or by
    /// another effect (Kolodin, Guidelight Matrix). An effect that saddles a permanent that is
    /// already saddled is still such an event. `first_time_each_turn` is Stubborn Burrowfiend's
    /// "for the first time each turn": an event-time fact about this incarnation, so becoming
    /// saddled again later in the turn never qualifies.
    WheneverSelfBecomesSaddled {
        #[serde(default)]
        first_time_each_turn: bool,
    },
    /// Whenever the object this Aura or Equipment is attached to changes from untapped to
    /// tapped. The attached object's event-time identity is supplied as `TriggerObject`.
    WheneverAttachedObjectBecomesTapped,
    /// Solitary Sanctuary and Icewrought Sentry observe each creature; Sharae observes one or
    /// more per tap action (CR 603.2c, 701.26). Both relationships are relative to this source.
    WheneverPlayerTapsCreature {
        player: CastTriggerPlayer,
        controllers: RelativePlayerSet,
        cardinality: TapTriggerCardinality,
    },
    /// When this permanent moves from the battlefield to any other zone. Uses the source's
    /// immediately-prior characteristics and controller under CR 603.10a.
    WhenSelfLeavesBattlefield,
    /// When this permanent is put into a graveyard from the battlefield.
    WhenSelfDies,
    /// CR 709.5c: this ability belongs to one Room door and triggers only when that exact door's
    /// designation changes from locked to unlocked.
    WhenThisDoorUnlocked,
    /// Eerie's Room event. Fires on the transition where a player controls a Room with both doors
    /// unlocked; `player` is relative to this ability's controller.
    WheneverPlayerFullyUnlocksRoom {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// Delayed-trigger-only condition: the next end step that begins after creation.
    AtBeginningOfNextEndStep,
    /// Delayed-trigger-only condition (CR 511.2): the next end of combat step. A combat whose end
    /// of combat step is skipped does not use it up (CR 603.7b). Fortune, Loyal Steed.
    AtEndOfCombat,
    /// Delayed-trigger-only condition: "at the beginning of that combat", the combat phase that the
    /// instruction right before the delayed trigger added (CR 603.7a). No other combat phase counts.
    /// Moraug, Fury of Akoum; World at War.
    AtBeginningOfThatCombat,
    /// Delayed-trigger-only condition: "at the beginning of your next end step", the first end step
    /// that begins on any turn of the creating controller. Foggy Swamp Visions.
    AtBeginningOfControllerNextEndStep,
    /// Delayed-trigger-only condition: the end step of the creating controller's next actual
    /// turn. Extra turns count; a skipped turn does not. If that turn has no end step, the
    /// delayed trigger expires without waiting for a later turn.
    AtBeginningOfControllerNextTurnEndStep,
    /// Delayed-trigger-only condition: the upkeep of the first actual turn that begins after
    /// creation. If that turn's upkeep is skipped, the delayed trigger expires at that turn's end.
    AtBeginningOfNextTurnUpkeep,
    /// Delayed-trigger-only condition: the controller that created the delayed trigger stops
    /// controlling the observed permanent.
    WhenControllerLosesControlOf,
    /// Delayed-trigger-only condition: the exact observed battlefield object dies during the
    /// current turn. The stored zone-change generation prevents a leave-and-return object from
    /// satisfying the old watch (Turn Inside Out).
    WhenWatchedObjectDiesThisTurn,
    /// Earthbend's one-shot observer (Badgermole, Rebellious Captives), without a turn expiry.
    WhenWatchedObjectDiesOrIsExiled,
    /// Tamiyo's delayed-only watch: any positive combat damage by an exact captured object,
    /// independent of recipient and the object's later characteristics or controller.
    WheneverWatchedObjectDealsCombatDamage,
    /// CR 508.1m / 508.3a: whenever this creature attacks, optionally requiring a minimum number
    /// of *other* creatures in the same declaration group. Zero is an ordinary self-attack
    /// trigger; two is Battalion (Makeshift Battalion, Firefist Striker, Haazda Marshal).
    ///
    /// `first_time_each_turn` is the "attacks for the first time each turn" template (Fear of
    /// Missing Out, Aurelia, the Warleader). It is an event-time fact about this incarnation's
    /// attack declarations in the current turn, not a trigger-count cap: a first attack whose
    /// intervening-if fails still makes every later attack that turn ineligible (CR 603.4).
    ///
    /// `others_have_greater_power` counts only the other attackers whose power is greater than
    /// this creature's as attackers are declared. With a minimum of one it is training (CR
    /// 702.149a: Vikya, Scorching Stalwart; Hopeful Initiate).
    WheneverSelfAttacks {
        minimum_other_attackers: u32,
        #[serde(default, skip_serializing_if = "is_false")]
        first_time_each_turn: bool,
        #[serde(default, skip_serializing_if = "is_false")]
        others_have_greater_power: bool,
    },
    /// One trigger for the controller's complete declared-attacker cohort. If exactly one
    /// creature attacked, it is exposed as `TriggerObject` (Widow's Walk); broader cohorts support
    /// Tunnel of Hate and future attack-count templates.
    WheneverControllerAttacks {
        #[serde(default)]
        min_attackers: Option<u32>,
        #[serde(default)]
        max_attackers: Option<u32>,
        /// "Whenever you attack with one or more Rats": the minimum counts only the declared
        /// attackers matching this filter (Persistent Marshstalker; Rat and Ninja "attack with one
        /// or more" templates). The maximum always counts every attacker, so a minimum and maximum
        /// of one is "a Samurai or Warrior you control attacks alone" (Raiyuu, Storm's Edge; CR
        /// 506.5). Omitted when every attacker counts.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attacker_filter: Option<super::PermanentEventFilter>,
        /// CR 508.3e: "whenever you attack a player [with ...]". One trigger for each player
        /// attacked, with the bounds counting only the creatures attacking that player; attacks on
        /// planeswalkers and battles don't count. Bitter Work, Akiri, Horizon Explorer.
        #[serde(default, skip_serializing_if = "is_false")]
        each_attacked_player: bool,
    },
    /// CR 508.1m / 508.3a: whenever a matching creature attacks, once for each such creature,
    /// matched as it was declared. The attacker is the `TriggerObject`. J. Jonah Jameson asks for
    /// menace; Gleam of Battle asks for nothing.
    WheneverCreatureAttacks {
        /// Whose creatures trigger this, relative to the source's controller.
        #[serde(default)]
        controller: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
    },
    /// One trigger for an opponent's complete attack group against this source's controller.
    /// Ever-Watching Threshold checks at declaration and also includes that player's
    /// planeswalkers; Coveted Jewel checks after blockers and includes only attacks against the
    /// player. The timing encodes whether unblocked attackers are required.
    WheneverOpponentAttackGroup {
        timing: AttackGroupTriggerTiming,
        destination: AttackGroupDestination,
    },
    /// CR 508.1m / 508.3a: whenever the object this Aura or Equipment is attached to attacks.
    /// Heart-Piercer Bow and Battle Mastery establish Equipment/Aura reuse of the event-time
    /// attachment relation; the observed attacker is available as `TriggerObject`.
    WheneverAttachedObjectAttacks,
    /// CR 603.6e / 603.10a: when the creature this Aura is attached to dies. The attachment and
    /// creature identity are captured immediately before the zone change. Unholy Indenture and
    /// Fool's Demise use this shape.
    WheneverAttachedObjectDies,
    /// CR 510.2 / 603.2: whenever the creature this Aura or Equipment is attached to deals
    /// combat damage to a player. Goldvein Pick and Snake Umbra share the event-time attachment
    /// identity; the damage source is available as `TriggerObject`.
    WheneverAttachedObjectDealsCombatDamageToPlayer,
    /// CR 120.4b / 603.2: whenever the creature this Aura or Equipment is attached to is dealt
    /// damage. Cracked Skull and Guilty Conscience share the event-time attachment identity; the
    /// damaged permanent is available as `TriggerObject`.
    WheneverAttachedObjectIsDealtDamage,
    /// CR 120.3 / 603.2c: whenever this permanent is dealt `minimum` or more damage at once.
    /// Damage dealt to it simultaneously by several sources is one event whose amounts add up;
    /// separate events never combine. Enrage (Ripjaw Raptor) uses 1, Innocent Bystander 3.
    WheneverSelfIsDealtDamage { minimum: u32 },
    /// CR 120.3 / 603.2c: whenever a permanent matching `controller` and `filter` is dealt damage:
    /// "a creature you control" (The Sensational She-Hulk), "a Dragon you control" (Wrathful Red
    /// Dragon). It triggers once for each damaged permanent, supplies that permanent as
    /// `TriggerObject`, and supplies all the damage dealt to it at once as `Amount::EventCount`.
    WheneverPermanentIsDealtDamage {
        #[serde(default)]
        controller: CastTriggerPlayer,
        filter: super::PermanentEventFilter,
    },
    /// CR 122.6: whenever `player` puts one or more counters of this kind on a permanent matching
    /// `controller` and `filter`, including as it enters (CR 122.6a names who puts those).
    /// It triggers once for each permanent, supplies that permanent as `TriggerObject`, and supplies
    /// the number put on it at once as `Amount::EventCount`. Earth Kingdom General watches any
    /// creature; Terrasymbiosis and Casey Jones, Back Alley Brute watch creatures you control.
    WheneverPlayerPutsCounters {
        /// Who puts the counters, relative to this ability's controller.
        #[serde(default)]
        player: CastTriggerPlayer,
        counter: super::CounterKind,
        /// Whose permanent receives them, relative to this ability's controller.
        #[serde(default = "any_player_trigger")]
        controller: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
    },
    /// CR 508.3b: whenever the player this Aura is attached to is attacked. This fires once for
    /// the declaration event regardless of the number of creatures attacking that player.
    /// Curse of Opulence and Curse of Disturbance use this shape.
    WheneverAttachedPlayerIsAttacked,
    /// CR 509.3a: whenever this creature blocks. One occurrence per combat, however many
    /// creatures it blocks: a creature that blocks one member of a band blocks them all
    /// (CR 702.22h). It supplies no `TriggerObject` (Royal Trooper, Sustainer of the Realm).
    WheneverSelfBlocks,
    /// CR 509.3b: whenever this creature blocks a creature matching `attacker`. One occurrence
    /// is created for each attacker-blocker edge, which also supports creatures that may block
    /// more than one creature (Palace Guard, Guardian of the Gateless).
    WheneverSelfBlocksCreature {
        #[serde(default)]
        attacker: CreatureEventFilter,
    },
    /// CR 509.3c: whenever this creature becomes blocked. One occurrence per combat, when this
    /// attacking creature changes from unblocked to blocked, however many creatures block it
    /// (Deeproot Warrior, Slashing Tiger). It supplies no `TriggerObject`: no single blocker is
    /// the event's object. Distinct from `WheneverSelfBecomesBlockedByCreature` because the
    /// trigger event itself differs (an effect that blocks the creature would trigger only this).
    WheneverSelfBecomesBlocked,
    /// CR 509.3d: whenever this creature becomes blocked by a creature matching `blocker`. One
    /// occurrence is created for each blocking creature (Gloom Sower, Engulfing Slagwurm).
    WheneverSelfBecomesBlockedByCreature {
        #[serde(default)]
        blocker: CreatureEventFilter,
    },
    /// Whenever this creature deals combat damage to a player (e.g. Scroll Thief).
    WheneverSelfDealsCombatDamageToPlayer,
    /// CR 510.2 / 603.2c: whenever a creature whose event-time controller matches
    /// `source_controller` deals combat damage to a player matching `damaged_player`.
    /// Enduring Curiosity and Bident of Thassa share this controller-relative observer shape;
    /// the damaging creature is available as `TriggerObject`.
    WheneverCreatureDealsCombatDamageToPlayer {
        #[serde(default)]
        source_controller: CastTriggerPlayer,
        #[serde(default = "any_player_trigger")]
        damaged_player: CastTriggerPlayer,
        /// The damaging creature as it is right after the damage is dealt: "with power greater
        /// than its base power" (Kutzil, Malamet Exemplar).
        #[serde(default)]
        filter: super::PermanentEventFilter,
        /// Whether this observer triggers for each combat-damage creature event or once per
        /// damaged player across one simultaneous damage-step batch. Enduring Curiosity uses the
        /// default; Nature's Will uses the grouped form.
        #[serde(default)]
        cardinality: CombatDamageTriggerCardinality,
    },
    /// Whenever this creature deals damage to an opponent, combat or non-combat (e.g. Thieving Magpie).
    WheneverSelfDealsDamageToOpponent,
    /// CR 120.2 / 603.2c: whenever a source whose event-time controller matches `source_controller`
    /// deals `damage` to a player matching `damaged_player`. The source is any object: a spell, a
    /// permanent, or the source of an ability (Fear of Burning Alive, Chandra's Incinerator,
    /// Virtue of Courage). It triggers once for each source and damaged player, supplies that
    /// player as the affected player, and supplies the damage dealt as `Amount::EventCount`.
    WheneverSourceDealsDamageToPlayer {
        #[serde(default)]
        source_controller: CastTriggerPlayer,
        damaged_player: CastTriggerPlayer,
        #[serde(default)]
        damage: DamageClass,
    },
    /// CR 503.1a: at the beginning of an upkeep step. `player` filters whose upkeep qualifies,
    /// relative to the source's controller — `Controller` = "at the beginning of your upkeep"
    /// (Phyrexian Arena, Serendib Efreet, Bitterblossom), `AnyPlayer` = "at the beginning of
    /// each player's upkeep" (Sulfuric Vortex, Tangle Wire), `Opponent` for "each opponent's
    /// upkeep" (Ebony Owl Netsuke).
    ///
    /// The player whose upkeep it is becomes the trigger's *affected* player (via
    /// `StackItem::trigger_context.affected_player`), which is what makes "**that player**" work when the
    /// source's controller is somebody else. Note the corollary, shared with
    /// [`Self::AtBeginningOfDrawStep`]: for an `Opponent`-scoped trigger whose effect is meant
    /// to benefit the *controller*, `affected_player` is the wrong player — such a card needs an
    /// explicit recipient on the effect. No shipped card hits it.
    /// CR 607.2d: the player designated by this face's linked as-entry producer.
    AtBeginningOfChosenPlayerUpkeep { link_id: AbilityLinkId },
    AtBeginningOfUpkeep {
        /// Whose upkeep fires this, relative to the source permanent's controller. Defaults to
        /// `Controller` — the printed template on the overwhelming majority of upkeep triggers,
        /// and the meaning of the unit variant this replaced.
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// CR 504.2: at the beginning of a draw step. `player` filters whose draw step qualifies,
    /// relative to the source's controller — `AnyPlayer` = "at the beginning of each player's
    /// draw step" (Howling Mine, Kami of the Crescent Moon, Rites of Flourishing), `Controller`
    /// = "at the beginning of your draw step" (Sylvan Library, Phyrexian Arena's draw-step
    /// analogues), `Opponent` for the opponents-only reading.
    ///
    /// The player whose draw step it is becomes the trigger's *affected* player
    /// ([`crate::TriggeredAbilityDef`] effects resolve against it via
    /// `StackItem::trigger_context.affected_player`), which is what makes "**that player** draws" work when the
    /// source's controller is somebody else.
    AtBeginningOfDrawStep {
        /// Whose draw step fires this, relative to the source permanent's controller.
        /// Defaults to `AnyPlayer` (the Howling Mine "each player's draw step" reading).
        #[serde(default = "any_player_trigger")]
        player: CastTriggerPlayer,
    },
    /// CR 506.1 / 603.2b: at the beginning of a combat phase. `Controller` is the common
    /// "at the beginning of combat on your turn" template used by Riling Dawnbreaker and
    /// Aethershield Artificer; the relative player keeps the vocabulary multiplayer-safe.
    AtBeginningOfCombat {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// CR 505.1 / 603.2b: at the beginning of a turn's first (precombat) main phase. Paradigm's
    /// delayed trigger and "at the beginning of your first main phase" permanents use it.
    AtBeginningOfFirstMainPhase {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// CR 505.1-1b / 603.2b: at the beginning of the second main phase of a turn. Survival
    /// cards such as Acrobatic Cheerleader and Cautious Survivor use this boundary. It counts the
    /// main phases that have occurred this turn (CR 505.1b), so an additional main phase can be
    /// the second one, after which the ordinary postcombat main phase matches no longer.
    AtBeginningOfSecondMainPhase {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// CR 513.1-2: at the beginning of an end step. `player` filters whose end step qualifies,
    /// relative to the source's controller. Defaults to `Controller`, the common "your end step"
    /// template used by Sabertooth Mauler and Twinblade Assassins.
    AtBeginningOfEndStep {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// CR 511.2: "at end of combat" printed on a permanent, as each end of combat step begins,
    /// whoever's turn it is (Clockwork Beast, Kjeldoran Home Guard). An instruction's one-shot
    /// "at end of combat" is [`Self::AtEndOfCombat`].
    AtEachEndOfCombat,
    /// Whenever a player casts a spell (optionally filtered by type). Parameters control
    /// whose casts qualify and which spell types count. Covers enchantress triggers
    /// (Argothian Enchantress), prowess-style draw/damage (Talrand, Young Pyromancer,
    /// Guttersnipe), and any-spell-cast watchers.
    WheneverPlayerCastsSpell {
        /// Whose casts trigger this ability relative to the source permanent's controller.
        /// Defaults to `Controller` ("whenever you cast").
        #[serde(default)]
        caster: CastTriggerPlayer,
        /// Shared event-time predicate; overlapping OR branches match once.
        #[serde(default)]
        filter: SpellCastFilter,
        /// If present, only that player's Nth committed cast of the turn triggers. This is the
        /// shared flurry vocabulary used by Poised Practitioner and Jeskai Devotee.
        #[serde(default)]
        ordinal: Option<u32>,
        /// Existing flurry cards count all spells; filtered ordinals opt in explicitly.
        #[serde(default)]
        ordinal_scope: CastOrdinalScope,
    },
    /// Professor Onyx and Archmage Emeritus observe each committed cast or spell copy.
    /// Copies have no cast ordinal, origin, spending receipt or cast-only spell context.
    WheneverPlayerCastsOrCopiesSpell {
        #[serde(default)]
        player: CastTriggerPlayer,
        card_type: CardTypeFilter,
    },
    /// CR 700.14: the selected player's actual spell spending crosses this threshold once a turn.
    /// Covers Bark-Knuckle Boxer, Teapot Slinger, and Wandertale Mentor; not a trigger-use cap.
    WheneverPlayerExpendsMana {
        #[serde(default)]
        player: CastTriggerPlayer,
        amount: u32,
    },
    /// CR 700.13: Raven of Fell Omens and Hardbristle Bandit observe completed crimes.
    WheneverPlayerCommitsCrime {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// Whenever a selected player draws their Nth card in a turn. Each successfully drawn card
    /// is a distinct CR 121.2 event; opening hands and mulligans are not draws.
    WheneverPlayerDrawsNthCard {
        #[serde(default)]
        drawer: CastTriggerPlayer,
        ordinal: u32,
    },
    /// Each successful CR 121.2 card draw is a separate event, regardless of its turn ordinal.
    /// Kept distinct from the Nth-card contract for cards such as Erudite Wizard.
    WheneverPlayerDrawsCard {
        #[serde(default)]
        drawer: CastTriggerPlayer,
    },
    /// Whenever this permanent becomes the target of the selected kind of stack object. The
    /// targeting object has already been legally cast, activated, copied, or put on the stack;
    /// changing or copying targets can reuse the same event vocabulary when those actions exist.
    /// Covers Bonecrusher Giant (spells only) and Altanak, the Thrice-Called (opponent-controlled
    /// spells or abilities).
    WheneverSelfBecomesTarget {
        /// Whether casts, all spells (including copies), abilities, or either kind qualify.
        source: TargetingSourceFilter,
        /// Who controls the targeting spell or ability, relative to this permanent's controller.
        source_controller: CastTriggerPlayer,
        /// "For the first time each turn": every Valiant ability (Flowerfoot Swordmaster) and
        /// Kira, Great Glass-Spinner's granted ability. An event-time fact about this incarnation:
        /// an earlier event this turn that fits both filters above makes later ones ineligible,
        /// even if this ability did not exist yet or its trigger was countered.
        #[serde(default, skip_serializing_if = "is_false")]
        first_time_each_turn: bool,
    },
    /// Whenever a qualifying permanent becomes the target of a selected kind of stack object.
    /// One trigger is created for each distinct matching permanent, even when the same spell or
    /// ability names that permanent more than once. Covers Monk Gyatso's "another creature you
    /// control" watcher and similar heroic-support permanents.
    WheneverPermanentBecomesTarget {
        /// Whether casts, all spells (including copies), abilities, or either kind qualify.
        source: TargetingSourceFilter,
        /// Who controls the targeting spell or ability, relative to this permanent's controller.
        source_controller: CastTriggerPlayer,
        /// Who controls the targeted permanent, relative to this permanent's controller.
        target_controller: CastTriggerPlayer,
        /// If present, only targeted permanents of this type qualify.
        permanent_type: Option<PermanentTypeFilter>,
        /// The "another" clause: suppress this source permanent as the watched object.
        #[serde(default)]
        exclude_self: bool,
    },
    /// Whenever a qualifying spell on the stack becomes the target of a selected kind of stack
    /// object. One trigger is created for each distinct matching spell. Physical spells retain
    /// their zone-change generation while spell copies use their globally unique stack ID.
    /// Covers Surrak, Elusive Hunter and future spell-watcher permanents.
    WheneverSpellBecomesTarget {
        /// Whether casts, all spells (including copies), abilities, or either kind qualify.
        source: TargetingSourceFilter,
        /// Who controls the targeting spell or ability, relative to this permanent's controller.
        source_controller: CastTriggerPlayer,
        /// Who controls the targeted spell, relative to this permanent's controller.
        target_controller: CastTriggerPlayer,
        /// Which spells on the stack qualify.
        #[serde(default)]
        spell_filter: StackSpellFilter,
    },
    /// Whenever a permanent enters the battlefield (CR 603.6). The ETB-watcher analog of
    /// [`Self::WheneverPlayerCastsSpell`]: parameters control whose permanents and which type
    /// qualify. Covers Soul Warden (`controller: AnyPlayer`, `Creature`, `exclude_self`),
    /// landfall (`Controller`, `Land`), and constellation (`Controller`, `Enchantment`).
    WheneverPermanentEntersBattlefield {
        /// Whose permanents trigger this, relative to the source's controller. Defaults to
        /// `AnyPlayer` (the Soul Warden "whenever a creature enters" reading).
        #[serde(default = "any_player_trigger")]
        controller: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
        /// Optional event-time filter for creature characteristics. This is evaluated from the
        /// entrant's derived characteristics after entry replacements and continuous effects.
        #[serde(default)]
        creature_filter: Option<CreatureEventFilter>,
        /// `OneOrMore` is "whenever one or more other creatures you control enter" (Frantic
        /// Scapegoat, Welcoming Vampire): one trigger for everything that entered at the same
        /// time. It supplies those permanents as a group, not one `TriggerObject`.
        #[serde(default, skip_serializing_if = "ZoneEventCardinality::is_each_object")]
        cardinality: ZoneEventCardinality,
    },
    /// Whenever a creature is put into a graveyard from the battlefield (CR 603.6). Observer
    /// variant of `WhenSelfDies` that watches *any* creature die. Covers Blood Artist, Falkenrath
    /// Noble ("whenever a creature dies, target player loses 1 life…"), Grim Haruspex
    /// ("whenever another nontoken creature you control dies, draw a card"), and similar
    /// "death matters" triggers. `controller` filters whose creatures dying count (relative to
    /// the source permanent's controller); `exclude_self` suppresses the source's own death.
    WheneverCreatureDies {
        /// Whose creatures dying trigger this, relative to the source permanent's controller.
        /// Defaults to `AnyPlayer` ("whenever a creature dies").
        #[serde(default = "any_player_trigger")]
        controller: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
    },
    /// Whenever the selected player sacrifices a permanent. Sacrifice is a semantic action, not
    /// an inference from a graveyard move; `filter.exclude_source` implements the common "another"
    /// wording. The sacrificed permanent is supplied as `TriggerObject`.
    WheneverPlayerSacrificesPermanent {
        #[serde(default)]
        player: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
    },
    /// CR 603.6c / 603.10a: Three Tree Scribe and Slagstone Refinery look back at
    /// each departing permanent, filtered by its actual replacement-adjusted destination.
    WheneverPermanentLeavesBattlefield {
        #[serde(default = "any_player_trigger")]
        controller: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
        #[serde(default)]
        destination: EventZoneSet,
        #[serde(default)]
        cardinality: ZoneEventCardinality,
    },
    /// Rot Farm Mortipede and Desecrated Tomb observe cards (never tokens) in the
    /// graveyard immediately before departure, not their former battlefield appearance.
    WheneverCardsLeaveGraveyard {
        #[serde(default)]
        owner: CastTriggerPlayer,
        #[serde(default)]
        filter: super::PermanentEventFilter,
        #[serde(default)]
        cardinality: ZoneEventCardinality,
    },
    /// "Whenever one or more creatures you control and/or creature cards in your graveyard are put
    /// into exile" (Kaya, Spirits' Justice; CR 603.2c, 603.10a): one trigger for everything put
    /// into exile at the same time that matches any listed departure. It supplies those objects,
    /// as they are in exile, to `CopiedObject::TriggerExiledCard`.
    WheneverOneOrMorePutIntoExile { from: Vec<ExileDeparture> },
    /// Whenever a player gains life (CR 118.3). The lifegain-payoff analog of
    /// [`Self::WheneverPlayerCastsSpell`]: `player` filters whose life gain counts, relative to
    /// the source permanent's controller. Covers "whenever you gain life" (Ajani's Pridemate,
    /// Bloodthirsty Aerialist, Marauding Blight-Priest) and opponent-watching payoffs
    /// (`Opponent`). Fires once per life-gain event regardless of the amount, so a single
    /// 3-life gain triggers it once.
    WheneverPlayerGainsLife {
        /// Whose life gain triggers this, relative to the source permanent's controller.
        /// Defaults to `Controller` ("whenever you gain life").
        #[serde(default)]
        player: CastTriggerPlayer,
        /// Match only the first positive life-gain event on that player's own turn, including
        /// gains before this source entered. Cat Collector's exact ruling requires event history,
        /// rather than this ability's per-source trigger count.
        #[serde(default, skip_serializing_if = "is_false")]
        first_during_your_turn: bool,
    },
    /// Whenever a player completes a surveil action (CR 701.25d). The event is emitted only
    /// after both the graveyard selection and retained-card ordering are complete. Dimir Spybug
    /// and Thoughtbound Phantasm share this observer vocabulary.
    WheneverPlayerSurveils {
        /// Whose surveil triggers this, relative to the source permanent's controller.
        /// Defaults to `Controller` ("whenever you surveil").
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// Avatar Aang: whenever a player waterbends, earthbends, firebends or airbends. Specialised:
    /// it is the only printed observer of the bending actions, and it watches all four.
    WheneverPlayerBends {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// "Whenever you collect evidence", once per collect evidence action for any reason: a spell
    /// cost, an activation cost or a resolving effect (CR 701.59a). Evidence Examiner and
    /// Surveillance Monitor.
    WheneverYouCollectEvidence,
    /// Whenever a player searches their own library. The searcher and library owner are distinct
    /// event facts so effects that search another player's library do not satisfy this condition.
    /// Wan Shi Tong, Librarian and Ob Nixilis, Unshackled share the event seam.
    WheneverPlayerSearchesOwnLibrary {
        #[serde(default)]
        player: CastTriggerPlayer,
    },
    /// Ezuri, Stalker of Spheres: one trigger when its controller completes a Proliferate action.
    /// This event is distinct from counter-placement events because choosing zero recipients still
    /// counts as proliferating.
    WheneverYouProliferate,
}

impl TriggerCondition {
    /// These event shapes can match the tap used while activating an activated mana ability.
    /// The rule model does not carry mana-activation provenance into trigger collection, so a
    /// targetless trigger that could add mana with one of these conditions cannot be admitted
    /// until CR 605.1b/605.4a immediate resolution is modeled.
    pub(crate) fn may_trigger_from_mana_ability_tap(&self) -> bool {
        matches!(
            self,
            Self::WheneverSelfBecomesTapped
                | Self::WheneverAttachedObjectBecomesTapped
                | Self::WheneverPlayerTapsCreature { .. }
        )
    }

    /// "Whenever you attack" with any creatures (CR 508.3d).
    pub const ANY_CONTROLLER_ATTACK: Self = Self::WheneverControllerAttacks {
        min_attackers: None,
        max_attackers: None,
        attacker_filter: None,
        each_attacked_player: false,
    };

    pub(crate) fn is_delayed_only(&self) -> bool {
        matches!(
            self,
            Self::AtBeginningOfNextEndStep
                | Self::AtEndOfCombat
                | Self::AtBeginningOfThatCombat
                | Self::AtBeginningOfControllerNextEndStep
                | Self::AtBeginningOfControllerNextTurnEndStep
                | Self::AtBeginningOfNextTurnUpkeep
                | Self::WhenControllerLosesControlOf
                | Self::WhenWatchedObjectDiesThisTurn
                | Self::WhenWatchedObjectDiesOrIsExiled
                | Self::WheneverWatchedObjectDealsCombatDamage
        )
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::WheneverSelfTappedForKeywordCost { keywords } => {
                validate_distinct_keywords(keywords, "WheneverSelfTappedForKeywordCost")
            }
            Self::AtBeginningOfChosenPlayerUpkeep { link_id } => link_id.validate(),
            Self::SagaChapter { chapters } => {
                if chapters.is_empty() {
                    return Err("Saga chapter trigger requires at least one chapter".into());
                }
                if chapters.contains(&0) {
                    return Err("Saga chapter numerals must be positive".into());
                }
                if chapters.windows(2).any(|pair| pair[0] >= pair[1]) {
                    return Err("Saga chapter numerals must be strictly increasing".into());
                }
                Ok(())
            }
            Self::WhenThisClassBecomesLevel { level } if !(2..=3).contains(level) => {
                Err("Class level trigger must name level 2 or 3".into())
            }
            Self::WheneverSelfBlocksCreature { attacker } => attacker.validate(),
            Self::WheneverSelfBecomesBlockedByCreature { blocker } => blocker.validate(),
            Self::WheneverPermanentEntersBattlefield {
                filter: event_filter,
                creature_filter: Some(filter),
                ..
            } => {
                if event_filter.permanent_type != Some(PermanentTypeFilter::Creature) {
                    return Err(
                        "permanent-entry creature filter requires permanent_type Creature".into(),
                    );
                }
                if filter.is_empty() {
                    return Err("permanent-entry creature filter cannot be empty".into());
                }
                event_filter.validate_linked()?;
                filter.validate()
            }
            Self::WheneverPermanentEntersBattlefield { filter, .. } => {
                filter.reject_entering_designations()?;
                filter.validate_linked()
            }
            Self::WheneverCardsLeaveGraveyard { filter, .. } if filter.reads_keywords() => {
                Err("WheneverCardsLeaveGraveyard cannot read keywords".into())
            }
            Self::WheneverCreatureAttacks { filter, .. }
            | Self::WheneverCreatureDealsCombatDamageToPlayer { filter, .. }
            | Self::WheneverPermanentIsDealtDamage { filter, .. } => filter.validate(),
            Self::WheneverPlayerPutsCounters {
                counter, filter, ..
            } => {
                counter.validate()?;
                filter.validate()
            }
            Self::WheneverPermanentTurnedFaceUp { filter, .. }
            | Self::WheneverCreatureDies { filter, .. }
            | Self::WheneverPlayerSacrificesPermanent { filter, .. } => filter.validate(),
            Self::WheneverPermanentLeavesBattlefield {
                filter,
                destination,
                ..
            } => {
                filter.validate()?;
                destination.validate()
            }
            // CR 122.2, 400.7: a permanent's counters and designations are gone once it is a card
            // in a graveyard.
            Self::WheneverCardsLeaveGraveyard { filter, .. } if filter.reads_permanent_status() => {
                Err("WheneverCardsLeaveGraveyard cannot read counters or designations, nor power".into())
            }
            Self::WheneverCardsLeaveGraveyard { filter, .. } => filter.validate(),
            Self::WheneverOneOrMorePutIntoExile { from } => {
                if from.is_empty() {
                    return Err("WheneverOneOrMorePutIntoExile requires a departure".into());
                }
                from.iter().try_for_each(|departure| match departure {
                    ExileDeparture::Battlefield { filter, .. } => filter.validate(),
                    ExileDeparture::Graveyard { filter, .. }
                        if filter.reads_keywords() || filter.reads_permanent_status() =>
                    {
                        Err("a graveyard ExileDeparture cannot read keywords, counters or designations, nor power"
                            .into())
                    }
                    ExileDeparture::Graveyard { filter, .. } => filter.validate(),
                })
            }
            Self::WheneverControllerAttacks {
                attacker_filter: Some(filter),
                ..
            } if filter.reads_source() => Err(
                "WheneverControllerAttacks attacker_filter cannot read its source object".into(),
            ),
            Self::WheneverControllerAttacks {
                min_attackers,
                max_attackers,
                ..
            } if min_attackers
                .as_ref()
                .zip(max_attackers.as_ref())
                .is_some_and(|(minimum, maximum)| minimum > maximum) =>
            {
                Err("WheneverControllerAttacks min_attackers cannot exceed max_attackers".into())
            }
            // CR 508.3e: a player attacked only by creatures the bounds don't count isn't attacked
            // "with" any.
            Self::WheneverControllerAttacks {
                min_attackers: None | Some(0),
                each_attacked_player: true,
                ..
            } => Err("WheneverControllerAttacks each_attacked_player requires a positive min_attackers".into()),
            Self::WheneverControllerAttacks {
                attacker_filter: Some(filter),
                ..
            } => filter.validate(),
            Self::WheneverOpponentAttackGroup {
                timing: AttackGroupTriggerTiming::AttackersDeclared,
                destination: AttackGroupDestination::Controller,
            }
            | Self::WheneverOpponentAttackGroup {
                timing: AttackGroupTriggerTiming::AfterBlockersDeclared,
                destination: AttackGroupDestination::ControllerOrPlaneswalker,
            } => Err(
                "opponent attack-group trigger supports declaration-time player-or-planeswalker groups and post-blocker player groups only"
                    .into(),
            ),
            Self::WheneverSelfIsDealtDamage { minimum: 0 } => {
                Err("a dealt-damage threshold must be at least one".into())
            }
            Self::WheneverPlayerExpendsMana { amount: 0, .. } => {
                Err("Expend threshold must be at least one".into())
            }
            Self::WheneverPlayerCastsSpell {
                ordinal: Some(0), ..
            }
            | Self::WheneverPlayerDrawsNthCard { ordinal: 0, .. } => {
                Err("turn-history trigger ordinal must be at least one".into())
            }
            Self::WheneverPlayerDiscardsCard {
                filter: Some(filter),
                ..
            } => filter.validate(),
            Self::WheneverPlayerCastsSpell {
                filter, ordinal, ..
            } => {
                if ordinal.is_some() && filter.reads_mana_from_source() {
                    return Err("mana_from_source cannot count casts for an ordinal".into());
                }
                filter.validate_linked()
            }
            Self::WheneverSpellBecomesTarget { spell_filter, .. } => spell_filter.validate(),
            _ => Ok(()),
        }
    }

    /// Whether this trigger asks which casts used mana its own source produced.
    pub fn reads_mana_from_source(&self) -> bool {
        matches!(self, Self::WheneverPlayerCastsSpell { filter, .. }
            if filter.reads_mana_from_source())
    }

    /// Whether a matching event supplies the distinct object referenced by
    /// `EffectSubject::TriggerObject` and `PlayerRecipient::TriggerObjectController`.
    pub(crate) fn supplies_trigger_object(&self) -> bool {
        matches!(
            self,
            Self::WhenSelfDies
                | Self::WheneverCreatureDies { .. }
                | Self::WheneverSelfBlocksCreature { .. }
                | Self::WheneverPermanentEntersBattlefield {
                    cardinality: ZoneEventCardinality::EachObject,
                    ..
                }
                | Self::WheneverPermanentTurnedFaceUp { .. }
                | Self::WheneverSelfBecomesBlockedByCreature { .. }
                | Self::WheneverCreatureAttacks { .. }
                | Self::WheneverAttachedObjectAttacks
                | Self::WheneverSelfTappedForKeywordCost { .. }
                | Self::WheneverAttachedObjectBecomesTapped
                | Self::WheneverPlayerTapsCreature {
                    cardinality: TapTriggerCardinality::EachObject,
                    ..
                }
                | Self::WheneverAttachedObjectDies
                | Self::WheneverAttachedObjectDealsCombatDamageToPlayer
                | Self::WheneverCreatureDealsCombatDamageToPlayer {
                    cardinality: CombatDamageTriggerCardinality::EachCreature,
                    ..
                }
                | Self::WheneverAttachedObjectIsDealtDamage
                | Self::WheneverPermanentIsDealtDamage { .. }
                | Self::WheneverPlayerPutsCounters { .. }
                | Self::WheneverControllerAttacks {
                    min_attackers: Some(1),
                    max_attackers: Some(1),
                    attacker_filter: _,
                    each_attacked_player: false,
                }
                | Self::WheneverSelfBecomesTarget { .. }
                | Self::WheneverPermanentBecomesTarget { .. }
                | Self::WheneverPlayerSacrificesPermanent { .. }
                | Self::WheneverPlayerDiscardsCard { .. }
                | Self::WheneverPermanentLeavesBattlefield {
                    cardinality: ZoneEventCardinality::EachObject,
                    ..
                }
                | Self::WheneverCardsLeaveGraveyard {
                    cardinality: ZoneEventCardinality::EachObject,
                    ..
                }
                | Self::AtBeginningOfNextEndStep
                | Self::AtEndOfCombat
                | Self::AtBeginningOfControllerNextEndStep
                | Self::AtBeginningOfControllerNextTurnEndStep
                | Self::AtBeginningOfNextTurnUpkeep
                | Self::WhenControllerLosesControlOf
                | Self::WhenWatchedObjectDiesThisTurn
                | Self::WhenWatchedObjectDiesOrIsExiled
        )
    }

    /// Whether this event observes one departing battlefield incarnation, whose exact
    /// last-known characteristics (CR 603.10a, 608.2h) its effects may read: its mana value
    /// for a graveyard filter, or any numeric characteristic through
    /// `ConditionObjectRef::TriggerObject` (Avatar Destiny's enchanted creature).
    /// Entry events admit the second read too: the entered permanent's value is read live, or from
    /// last-known information once it left (Railway Brawler).
    pub fn supplies_battlefield_event_object(&self) -> bool {
        matches!(
            self,
            Self::WhenSelfDies
                | Self::WheneverCreatureDies { .. }
                | Self::WheneverAttachedObjectDies
                | Self::WheneverPermanentLeavesBattlefield {
                    cardinality: ZoneEventCardinality::EachObject,
                    ..
                }
        )
    }

    /// Whether a matching event binds its entering permanent before the first intervening-if
    /// check. This is narrower than `supplies_trigger_object`, which also covers departure and
    /// other observers whose event object is captured only after that check.
    pub(crate) fn observes_permanent_entry(&self) -> bool {
        matches!(
            self,
            Self::WheneverPermanentEntersBattlefield {
                cardinality: ZoneEventCardinality::EachObject,
                ..
            }
        )
    }

    /// Whether a matching event supplies the group of permanents read by
    /// `PermanentChoiceConstraint::AmongTriggerObjects`.
    pub(crate) fn supplies_trigger_object_group(&self) -> bool {
        matches!(
            self,
            Self::WheneverPermanentEntersBattlefield {
                cardinality: ZoneEventCardinality::OneOrMore,
                ..
            }
        )
    }

    /// Whether a matching event supplies the objects read by `CopiedObject::TriggerExiledCard`.
    pub(crate) fn supplies_exiled_object_group(&self) -> bool {
        matches!(self, Self::WheneverOneOrMorePutIntoExile { .. })
    }

    /// Whether a matching event supplies the committed number read by `Amount::EventCount`.
    pub(crate) fn supplies_event_count(&self) -> bool {
        matches!(
            self,
            Self::WheneverPlayerDiscardsOneOrMoreCards { .. }
                | Self::WheneverControllerUntapsOneOrMorePermanents
                | Self::WheneverSelfIsDealtDamage { .. }
                | Self::WheneverAttachedObjectIsDealtDamage
                | Self::WheneverPermanentIsDealtDamage { .. }
                | Self::WheneverPlayerPutsCounters { .. }
                | Self::WheneverSourceDealsDamageToPlayer { .. }
        )
    }

    /// Whether this condition can be observed by a card in its owner's graveyard (CR 113.6k).
    /// These are the event families the engine matches against graveyard trigger sources:
    /// phase and step beginnings (CR 603.2b; Flamewake and Darklight Phoenix), committed
    /// crimes (CR 700.13; Forsaken Miner) and the controller's attack declaration (CR 508.1m;
    /// Persistent Marshstalker). A cycled card's own trigger (CR 702.29c) is matched against that
    /// card alone. Other self, attachment and zone-change conditions describe a permanent, so
    /// they never function from a graveyard.
    pub(crate) fn observable_from_graveyard(&self) -> bool {
        matches!(
            self,
            Self::AtBeginningOfUpkeep { .. }
                | Self::AtBeginningOfDrawStep { .. }
                | Self::AtBeginningOfCombat { .. }
                | Self::AtBeginningOfFirstMainPhase { .. }
                | Self::AtBeginningOfSecondMainPhase { .. }
                | Self::AtBeginningOfEndStep { .. }
                | Self::WheneverPlayerCommitsCrime { .. }
                | Self::WheneverControllerAttacks { .. }
                | Self::WhenSelfCycled
        )
    }

    /// Whether a matching attack event supplies an event-time defending player.
    pub(crate) fn supplies_defending_player(&self) -> bool {
        matches!(
            self,
            Self::WheneverSelfAttacks { .. }
                | Self::WheneverCreatureAttacks { .. }
                | Self::WheneverAttachedObjectAttacks
                | Self::WheneverAttachedPlayerIsAttacked
                | Self::WheneverOpponentAttackGroup { .. }
                | Self::WheneverControllerAttacks {
                    each_attacked_player: true,
                    ..
                }
        )
    }

    /// Whether this trigger contract captures the event player for a compiled ability input or a
    /// `TargetController::AffectedPlayer` target.
    /// Draw-step, upkeep, spell-cast, and becomes-target abilities capture the player associated
    /// with their event.
    pub(crate) fn supplies_affected_player(&self) -> bool {
        matches!(
            self,
            Self::AtBeginningOfDrawStep { .. }
                | Self::AtBeginningOfUpkeep { .. }
                | Self::WheneverPlayerCastsSpell { .. }
                | Self::WheneverPlayerCastsOrCopiesSpell { .. }
                | Self::WheneverSelfBecomesTarget { .. }
                | Self::WheneverPermanentBecomesTarget { .. }
                | Self::WheneverSpellBecomesTarget { .. }
                // "That player" is the player who was dealt the damage.
                | Self::WheneverSelfDealsCombatDamageToPlayer
                | Self::WheneverSelfDealsDamageToOpponent
                | Self::WheneverAttachedObjectDealsCombatDamageToPlayer
                | Self::WheneverCreatureDealsCombatDamageToPlayer { .. }
                | Self::WheneverSourceDealsDamageToPlayer { .. }
        )
    }

    pub(crate) fn supplies_targeting_stack_object(&self) -> bool {
        matches!(
            self,
            Self::WheneverSelfBecomesTarget { .. }
                | Self::WheneverPermanentBecomesTarget { .. }
                | Self::WheneverSpellBecomesTarget { .. }
        )
    }
}

/// Combat boundary at which an opponent attack-group trigger is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackGroupTriggerTiming {
    /// CR 508.1m: after the complete attacker declaration group is chosen.
    AttackersDeclared,
    /// CR 509.3g: after blockers are declared, for groups with at least one unblocked attacker.
    AfterBlockersDeclared,
}

/// Attacked destination recognized by an opponent attack-group trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackGroupDestination {
    /// Attacks against this source's controller as a player.
    Controller,
    /// Attacks against this source's controller as a player or a planeswalker they control.
    ControllerOrPlaneswalker,
}

/// Trigger cardinality for "one or more creatures you control deal combat damage to a player"
/// abilities. The grouped form is deduplicated by damaged player within one damage-step event
/// batch; a later first-strike or regular-damage batch can trigger again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CombatDamageTriggerCardinality {
    /// One trigger for each qualifying creature damage event (Enduring Curiosity, Ohran Frostfang).
    #[default]
    EachCreature,
    /// One trigger for each damaged player per simultaneous damage batch (Nature's Will).
    OneOrMorePerDamagedPlayer,
}

/// Derived creature characteristics captured by a discrete trigger event. Keyword and power
/// predicates compose, supporting Snarespinner (requires flying), flanking (excludes flanking),
/// Vicious Clown, and Mentor of the Meek without putting card-specific rules into the engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct CreatureEventFilter {
    /// Every listed event-time subtype must be present.
    #[serde(default)]
    pub required_subtypes: Vec<String>,
    #[serde(default)]
    pub required_keywords: Vec<Keyword>,
    #[serde(default)]
    pub excluded_keywords: Vec<Keyword>,
    #[serde(default)]
    pub power: Option<PowerComparison>,
}

impl CreatureEventFilter {
    pub(crate) fn is_empty(&self) -> bool {
        self.required_keywords.is_empty()
            && self.required_subtypes.is_empty()
            && self.excluded_keywords.is_empty()
            && self.power.is_none()
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self
            .required_subtypes
            .iter()
            .any(|subtype| subtype.trim().is_empty())
        {
            return Err("creature event subtype cannot be empty".into());
        }
        if self
            .required_keywords
            .iter()
            .any(|keyword| self.excluded_keywords.contains(keyword))
        {
            return Err("creature event filter cannot require and exclude the same keyword".into());
        }
        Ok(())
    }
}

fn any_player_trigger() -> CastTriggerPlayer {
    CastTriggerPlayer::AnyPlayer
}

/// Permanent card-type filter for [`TriggerCondition::WheneverPermanentEntersBattlefield`].
/// Only types that can exist on the battlefield (CR 110.4) — instants/sorceries are excluded
/// by construction, unlike [`CardTypeFilter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PermanentTypeFilter {
    Creature,
    Artifact,
    Enchantment,
    Land,
    Planeswalker,
    Battle,
}

impl PermanentTypeFilter {
    /// The six permanent types (CR 110.4).
    pub const ALL: [Self; 6] = [
        Self::Artifact,
        Self::Battle,
        Self::Creature,
        Self::Enchantment,
        Self::Land,
        Self::Planeswalker,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Creature => "Creature",
            Self::Artifact => "Artifact",
            Self::Enchantment => "Enchantment",
            Self::Land => "Land",
            Self::Planeswalker => "Planeswalker",
            Self::Battle => "Battle",
        }
    }
}

/// An additive CR 205.1b type-line change. Card types and creature subtypes stay distinct in the
/// authored vocabulary even though the current characteristics snapshot stores their canonical
/// names in one ordered list. Dub exercises `creature_types`; Liquimetal Coating exercises
/// `card_types`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TypeLineAddition {
    #[serde(default)]
    pub card_types: Vec<PermanentTypeFilter>,
    /// "Other creatures are Food artifacts in addition to their other types" (Ygra).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub artifact_types: Vec<TypeLineArtifactSubtype>,
    #[serde(default)]
    pub creature_types: Vec<String>,
    /// CR 205.3m: "is all creature types" / "is every creature type" (Undercover Skrull,
    /// Stalactite Dagger). Sets the shared all-creature-types characteristic instead of listing
    /// every subtype.
    #[serde(default, skip_serializing_if = "is_false")]
    pub all_creature_types: bool,
    #[serde(default)]
    pub land_types: Vec<BasicLandType>,
}

impl TypeLineAddition {
    pub fn is_empty(&self) -> bool {
        self.card_types.is_empty()
            && self.artifact_types.is_empty()
            && !self.adds_creature_types()
            && self.land_types.is_empty()
    }

    pub(crate) fn adds_creature_types(&self) -> bool {
        self.all_creature_types || !self.creature_types.is_empty()
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.is_empty() {
            return Err("type-line addition must add a card type or subtype".into());
        }
        let unique_card_types: std::collections::HashSet<_> =
            self.card_types.iter().copied().collect();
        if unique_card_types.len() != self.card_types.len() {
            return Err("type-line addition repeats a card type".into());
        }
        if self
            .creature_types
            .iter()
            .any(|creature_type| creature_type.trim().is_empty())
        {
            return Err("type-line addition creature type cannot be empty".into());
        }
        let unique_creature_types: std::collections::HashSet<_> =
            self.creature_types.iter().collect();
        if unique_creature_types.len() != self.creature_types.len() {
            return Err("type-line addition repeats a creature type".into());
        }
        if self.all_creature_types && !self.creature_types.is_empty() {
            return Err("type-line addition of all creature types lists none".into());
        }
        if self
            .land_types
            .iter()
            .enumerate()
            .any(|(index, value)| self.land_types[..index].contains(value))
        {
            return Err("type-line addition repeats a land type".into());
        }
        if self
            .artifact_types
            .iter()
            .enumerate()
            .any(|(index, value)| self.artifact_types[..index].contains(value))
        {
            return Err("type-line addition repeats an artifact type".into());
        }
        Ok(())
    }
}

/// Artifact subtypes a type change can set or add: Treasure for Vraska and Minimus Containment,
/// Food for Ygra, Eater of All.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TypeLineArtifactSubtype {
    Treasure,
    Food,
}

impl TypeLineArtifactSubtype {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Treasure => "Treasure",
            Self::Food => "Food",
        }
    }
}

/// A replacement CR 205.1a type-line change. Supertypes remain separate and are preserved;
/// every card type and subtype in the ordinary `types` snapshot is replaced by these values.
/// Witness Protection and Frogify exercise this shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypeLineReplacement {
    pub card_types: Vec<PermanentTypeFilter>,
    #[serde(default)]
    pub artifact_types: Vec<TypeLineArtifactSubtype>,
    #[serde(default)]
    pub creature_types: Vec<String>,
    #[serde(default)]
    pub land_types: Vec<BasicLandType>,
}

impl TypeLineReplacement {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.card_types.is_empty() {
            return Err("type-line replacement must set at least one card type".into());
        }
        TypeLineAddition {
            all_creature_types: false,
            card_types: self.card_types.clone(),
            artifact_types: self.artifact_types.clone(),
            creature_types: self.creature_types.clone(),
            land_types: self.land_types.clone(),
        }
        .validate()?;
        if !self.creature_types.is_empty()
            && !self.card_types.contains(&PermanentTypeFilter::Creature)
        {
            return Err(
                "type-line replacement creature types require the Creature card type".into(),
            );
        }
        if !self.land_types.is_empty() && !self.card_types.contains(&PermanentTypeFilter::Land) {
            return Err("type-line replacement land types require the Land card type".into());
        }
        if !self.artifact_types.is_empty()
            && !self.card_types.contains(&PermanentTypeFilter::Artifact)
        {
            return Err(
                "type-line replacement artifact types require the Artifact card type".into(),
            );
        }
        Ok(())
    }
}

/// Distinguishes all-spell ordinals (flurry) from ordinals within an authored spell cohort.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CastOrdinalScope {
    /// Flurry counts all spells, independently of the event filter.
    #[default]
    AllSpells,
    /// The Nth qualifying spell, rather than the Nth spell of any kind.
    MatchingFilter,
}

/// Cast-origin predicates for Emergent Haunting and graveyard/exile cast-history mechanics.
/// This describes the actual source zone, not an alternative cost or permission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellCastOrigin {
    Hand,
    Graveyard,
    Exile,
    /// The top of the caster's library (Case of the Locked Hothouse, Johann).
    Library,
    /// The command zone, as a commander (CR 903.8).
    Command,
}

/// CR 101.2 / 601.3: a rule that the selected players can't begin to cast spells matching
/// `spell_type`, relative to the player who controls the prohibition. One prohibition type
/// serves three providers: a permanent's static ability ([`StaticAbilityDef::ProhibitSpellCasts`];
/// Voice of Victory and Dragonlord Dromoka limit opponents during their controller's turn
/// through the wrapper condition, Steel Golem limits its controller's creature spells), an
/// emblem ([`super::StaticEmblemEffect::ProhibitSpellCasts`]; Narset Transcendent limits
/// opponents' noncreature spells), and a resolved instruction that lasts for the turn
/// ([`super::SpellEffectKind::ProhibitSpellCastsThisTurn`]; Silence, Bilbo's Gambit).
///
/// The spell type is read from the face that would be cast, so CR 601.3a/601.3e choices such as
/// a modal face, a Prototype or a face-down cast are each judged by their own characteristics.
/// A prohibition doesn't stop permanents from being put onto the battlefield without casting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellCastProhibition {
    pub players: RelativePlayerSet,
    /// `None` prohibits every spell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell_type: Option<CardTypeFilter>,
}

impl SpellCastProhibition {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if matches!(self.players, RelativePlayerSet::TargetedPlayer { .. }) {
            return Err("a spell-cast prohibition cannot name an unbound target player".into());
        }
        Ok(())
    }
}

/// Event-time spell predicates shared by Magebane Lizard, Harnesser of Storms and
/// Chancellor of Tales. Fields combine with AND; any_of is a deduplicated OR.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct SpellCastFilter {
    #[serde(default)]
    pub any_of: Option<Vec<Self>>,
    #[serde(default)]
    pub card_type: Option<CardTypeFilter>,
    /// The spell has this derived color as it becomes cast. Multicolor spells match every
    /// color they have; directly created spell copies are not casts and never enter this path.
    #[serde(default)]
    pub is_color: Option<Color>,
    /// At least two distinct derived colors at the completed cast event. Zenith Chronicler
    /// and Hero of Precinct One use this predicate, independent of color identity.
    #[serde(default, skip_serializing_if = "is_false")]
    pub is_multicolored: bool,
    /// CR 115.9b: at least one target is currently a battlefield permanent of this derived type
    /// when the spell becomes cast. Forum Necroscribe and Graduation Day use `Creature`.
    #[serde(default)]
    pub targeted_permanent_type: Option<PermanentTypeFilter>,
    /// CR 115.9c: "targets only a single creature you control".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets_only: Option<Box<SoleTargetFilter>>,
    #[serde(default)]
    pub required_subtypes: Vec<String>,
    #[serde(default)]
    pub min_mana_value: Option<u32>,
    #[serde(default)]
    pub max_mana_value: Option<u32>,
    /// The spell's mana value is odd or even. Gollum, Riddle Master binds the one it chose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mana_value_parity: Option<super::Parity>,
    #[serde(default)]
    pub origin: Option<SpellCastOrigin>,
    /// CR 607.2d: the spell must have the quality (color, creature type or parity) chosen by this
    /// source's linked [`StaticAbilityDef::AsEntersChoose`] ability: Diamond Mare's "a spell of
    /// the chosen color", Chronicle of Victory's "of the chosen type". The engine narrows the
    /// filter to the choice recorded at event time; with none it matches nothing. Only a printed
    /// `WheneverPlayerCastsSpell` trigger accepts it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_chosen_quality: Option<AbilityLinkId>,
    /// "using mana produced by [this permanent]" (The Myriad Pools): at least one mana spent on
    /// the cast came from the permanent that has this trigger. The engine keeps mana such a
    /// permanent makes in its own pool group, so the player chooses whether to spend it. Only a
    /// `WheneverPlayerCastsSpell` trigger without an ordinal accepts it.
    #[serde(default, skip_serializing_if = "is_false")]
    pub mana_from_source: bool,
}

/// CR 115.9c: exactly one permanent was chosen as the spell's targets, however many targets it has,
/// and that permanent matches as the spell becomes cast. Leyline of Resonance reads a creature you
/// control, Exterminator Magmarch a nonland permanent an opponent controls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SoleTargetFilter {
    /// The permanent's controller, relative to the player reading the filter.
    pub controllers: RelativePlayerSet,
    #[serde(default)]
    pub matching: PermanentEventFilter,
}

impl SoleTargetFilter {
    fn validate(&self) -> Result<(), String> {
        if matches!(self.controllers, RelativePlayerSet::TargetedPlayer { .. }) {
            return Err("targets_only cannot name an unbound target player".into());
        }
        if self.matching.reads_source() {
            return Err("targets_only cannot read the filter's source".into());
        }
        self.matching.validate()
    }
}

impl SpellCastFilter {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.has_linked_choice() {
            return Err("source_chosen_quality is only read by a printed cast trigger".into());
        }
        if self.reads_mana_from_source() {
            return Err("mana_from_source is only read by a cast trigger".into());
        }
        self.validate_linked()
    }

    /// Whether this filter asks if the trigger's source produced mana spent on the cast.
    pub fn reads_mana_from_source(&self) -> bool {
        self.mana_from_source
            || self
                .any_of
                .iter()
                .flatten()
                .any(Self::reads_mana_from_source)
    }

    fn has_linked_choice(&self) -> bool {
        self.source_chosen_quality.is_some()
            || self.any_of.iter().flatten().any(Self::has_linked_choice)
    }

    /// As [`Self::validate`], for a trigger whose source's linked choice the engine binds.
    pub(crate) fn validate_linked(&self) -> Result<(), String> {
        if self
            .min_mana_value
            .zip(self.max_mana_value)
            .is_some_and(|(min, max)| min > max)
        {
            return Err("cast filter mana-value minimum cannot exceed maximum".into());
        }
        if let Some(sole_target) = &self.targets_only {
            sole_target.validate()?;
        }
        if self
            .required_subtypes
            .iter()
            .any(|subtype| subtype.trim().is_empty())
        {
            return Err("cast filter subtype cannot be empty".into());
        }
        if let Some(branches) = &self.any_of {
            if branches.len() < 2 {
                return Err("cast filter any_of requires at least two branches".into());
            }
            for branch in branches {
                branch.validate_linked()?;
            }
        }
        Ok(())
    }
}

/// Which player's spell casts trigger a `WheneverPlayerCastsSpell` ability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CastTriggerPlayer {
    /// "Whenever you cast" — only the controller of this permanent.
    #[default]
    Controller,
    /// "Whenever an opponent casts" — any player who is not the controller.
    Opponent,
    /// "Whenever a player casts" — any player including the controller.
    AnyPlayer,
}

/// Multiplicity within one committed tap instruction, independent of a printed per-turn cap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TapTriggerCardinality {
    EachObject,
    OneOrMorePerAction,
}

/// Which kind of object choosing targets can satisfy a becomes-the-target trigger.
///
/// `SpellCast` is deliberately narrower than `Spell`: heroic-style "whenever you cast a spell
/// that targets" abilities do not fire for spell copies, while Bonecrusher Giant's "target of a
/// spell" ability does (CR 707.10). `Ability` includes activated and triggered abilities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetingSourceFilter {
    SpellCast,
    Spell,
    Ability,
    SpellOrAbility,
}

/// One triggered ability on a permanent (RON data tier). The effects are plain
/// [`SpellEffectKind`]s — the same effect type spells and activated abilities use. A
/// self-referencing effect (e.g. an upkeep self-pump) uses [`EffectSubject::Source`] rather than
/// a dedicated effect variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TriggeredAbilityDef {
    pub ability_id: AbilityId,
    pub presentation: AbilityPresentation,
    pub trigger: TriggerCondition,
    /// CR 608.2: the ability's effects, resolved in the order written — the same shape and the
    /// same semantics as a spell's `spell_effect`. Phyrexian Arena's "you draw a card and you
    /// lose 1 life" is `[Draw(count: 1), LoseLife(amount: Fixed(1))]`.
    #[serde(default)]
    pub effect: Vec<SpellEffectKind>,
    /// Authored result-bearing resolution body for this exact ability. Mutually exclusive with
    /// the legacy effect list and modal owner.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<crate::CardProgram>,
    /// CR 603.3c / 700.2b: modes selected as this triggered ability is put on the stack.
    /// Mutually exclusive with `effect`; each mode owns its own effects and targeting.
    #[serde(default)]
    pub modal: Option<ModalDef>,
    #[serde(default)]
    pub targeting: Option<TargetingDef>,
    /// CR 603.5: true when the triggered ability says "you may" and its controller may decline
    /// it while choosing targets.
    #[serde(default)]
    pub may: bool,
    /// CR 603.4: optional intervening-"if" clause, checked both when the trigger would be put
    /// on the stack and again on resolution. `None` for the overwhelming majority of triggers.
    #[serde(default)]
    pub intervening_if: Option<GameCondition>,
    /// CR 603.2: a "while" qualifier that is part of the trigger event itself, as in "whenever
    /// this creature attacks while saddled" (CR 702.171) or Brazen Blademaster's "attacks while
    /// you control two or more artifacts". It is checked once, as the event occurs, and never
    /// again: unlike [`Self::intervening_if`] (CR 603.4) a later change cannot stop an ability
    /// that already triggered (2024-04-12 Caustic Bronco and 2023-11-10 Brazen Blademaster
    /// rulings). Only conditions that read the source and public game state are accepted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub while_condition: Option<GameCondition>,
    /// Printed "This ability triggers only once." Persistent for this ability on this exact
    /// battlefield object, not merely once per turn. Acrobatic Cheerleader and Sleuth Instructor
    /// establish reuse across phase and event triggers. A CR 400.7 zone change creates a new
    /// object incarnation and therefore a fresh allowance.
    #[serde(default)]
    pub triggers_only_once: bool,
    /// Printed trigger cap, as on Sharae of Numbing Depths and Raven of Fell Omens.
    /// Consumed when the ability triggers (CR 603.2), not when its effect resolves.
    /// This is distinct from Valiant, Expend, and CR 603.2h action-based limits.
    /// None is unlimited; zero is invalid. If a lifetime limit is also present, both apply.
    #[serde(default)]
    pub max_triggers_per_turn: Option<u32>,
    /// CR 603.2h: "Do this only once each turn" (Baron Strucker, Irreverent Gremlin). The limit is
    /// spent when the ability's controller takes the optional action, not when it triggers. Until
    /// then it can trigger any number of times; afterwards it neither triggers nor offers the
    /// action again this turn while that player controls its source.
    #[serde(default, skip_serializing_if = "is_false")]
    pub once_each_turn_action: bool,
    /// CR 113.6 / 113.6k / 113.6m: the zone this triggered ability functions from. An ability
    /// that returns "this card from your graveyard" functions only while its card is in its
    /// owner's graveyard; Flamewake Phoenix, Darklight Phoenix and Forsaken Miner observe
    /// their trigger events from there. Omitted for the battlefield, so existing definitions
    /// keep their serialized shape.
    #[serde(default, skip_serializing_if = "AbilitySourceZone::is_battlefield")]
    pub source_zone: AbilitySourceZone,
}

impl TriggeredAbilityDef {
    /// A delayed ability that watches casts, once or for a stated time. It has no source object, so
    /// its filter cannot read one.
    pub(crate) fn validate_delayed_event_trigger(&self) -> Result<(), String> {
        self.trigger.validate()?;
        if let TriggerCondition::WheneverPlayerCastsSpell { filter, .. } = &self.trigger {
            filter.validate()?;
        }
        if self.program.is_some()
            || self.modal.is_some()
            || self.may
            || self.intervening_if.is_some()
            || self.while_condition.is_some()
            || self.has_trigger_limit()
        {
            return Err(
                "a delayed event trigger cannot have a Program, modes, optionality, conditions or a trigger limit"
                    .into(),
            );
        }
        self.validate_shape()
    }

    /// Whether any effect of this ability, modal or not, reads the damage a shield prevented.
    pub fn reads_damage_prevented_this_way(&self) -> bool {
        self.effect
            .iter()
            .chain(
                self.modal
                    .iter()
                    .flat_map(|modal| &modal.modes)
                    .flat_map(|mode| &mode.effects),
            )
            .any(SpellEffectKind::reads_damage_prevented_this_way)
    }

    /// Validate one of this ability's own effects. CR 607.2i: a permanent's own cast is known only
    /// to its self-entry trigger, whose resolution may read it too (Kitnap: "If the gift wasn't
    /// promised, ...").
    pub(crate) fn validate_effect(&self, effect: &SpellEffectKind) -> Result<(), String> {
        if matches!(effect, SpellEffectKind::DistributeCounters { .. }) {
            effect.validate_counter_distribution()
        } else if self.trigger == TriggerCondition::WhenSelfEntersBattlefield {
            effect.validate_in_self_entry_trigger()
        } else {
            effect.validate(EffectContext::Ability)
        }
    }

    pub fn fallback_text(&self, face_name: &str) -> String {
        self.fallback_text_with_path(face_name, std::slice::from_ref(&self.ability_id))
    }

    pub fn fallback_text_with_path(
        &self,
        face_name: &str,
        ability_path: &[crate::AbilityId],
    ) -> String {
        if self.trigger == TriggerCondition::InherentSpeed {
            return "Whenever one or more opponents lose life during your turn, if your speed is \
                    less than 4, your speed increases by 1. This ability triggers only once each \
                    turn."
                .into();
        }
        if self.targeting.is_none()
            && self.modal.is_none()
            && self.intervening_if.is_none()
            && self.while_condition.is_none()
            && !self.may
            && !self.triggers_only_once
            && self.max_triggers_per_turn.is_none()
            && !self.once_each_turn_action
        {
            if self.is_earthbend_return() {
                // CR 701.66 reminder text; the engine creates this trigger, so no Oracle line
                // of the earthbending card describes it.
                return "When it dies or is exiled, return it to the battlefield tapped.".into();
            }
            if let Some(text) = self.engine_keyword_text(face_name) {
                return text;
            }
            let trigger = match self.trigger {
                TriggerCondition::WhenSelfEntersBattlefield => {
                    Some(format!("When {face_name} enters"))
                }
                TriggerCondition::WhenSelfEntersOrIsPutIntoGraveyardFromBattlefield => {
                    Some(format!(
                        "When {face_name} enters or is put into a graveyard from the battlefield"
                    ))
                }
                TriggerCondition::WhenSelfTurnedFaceUp => {
                    Some(format!("When {face_name} is turned face up"))
                }
                TriggerCondition::WhenSelfTransformsIntoThisFace => {
                    Some(format!("When this permanent transforms into {face_name}"))
                }
                TriggerCondition::WhenSelfBecomesPlotted => {
                    Some(format!("When {face_name} becomes plotted"))
                }
                TriggerCondition::WhenSelfCycled => Some(format!("When you cycle {face_name}")),
                TriggerCondition::WhenSelfDies => Some(format!("When {face_name} dies")),
                TriggerCondition::WheneverWatchedObjectDealsCombatDamage => {
                    Some("Whenever that creature deals combat damage".into())
                }
                TriggerCondition::WhenSelfLeavesBattlefield => {
                    Some(format!("When {face_name} leaves the battlefield"))
                }
                TriggerCondition::WheneverSelfBecomesTapped => {
                    Some(format!("Whenever {face_name} becomes tapped"))
                }
                TriggerCondition::WheneverSelfBecomesSaddled {
                    first_time_each_turn,
                } => Some(format!(
                    "Whenever {face_name} becomes saddled{}",
                    if first_time_each_turn {
                        " for the first time each turn"
                    } else {
                        ""
                    }
                )),
                TriggerCondition::WheneverSelfTappedForKeywordCost { ref keywords } => {
                    let phrases = keywords
                        .iter()
                        .map(|keyword| match keyword {
                            ActivatedKeyword::Saddle => "saddles a Mount",
                            ActivatedKeyword::Crew => "crews a Vehicle",
                        })
                        .collect::<Vec<_>>();
                    Some(format!("Whenever {face_name} {}", phrases.join(" or ")))
                }
                TriggerCondition::WheneverSelfAttacks {
                    minimum_other_attackers: 0,
                    first_time_each_turn: false,
                    others_have_greater_power: false,
                } => Some(format!("Whenever {face_name} attacks")),
                TriggerCondition::WheneverSelfAttacks {
                    minimum_other_attackers: 0,
                    first_time_each_turn: true,
                    others_have_greater_power: false,
                } => Some(format!(
                    "Whenever {face_name} attacks for the first time each turn"
                )),
                TriggerCondition::AtBeginningOfNextEndStep => {
                    Some("At the beginning of the next end step".into())
                }
                TriggerCondition::AtEndOfCombat | TriggerCondition::AtEachEndOfCombat => {
                    Some("At end of combat".into())
                }
                TriggerCondition::AtBeginningOfThatCombat => {
                    Some("At the beginning of that combat".into())
                }
                TriggerCondition::AtBeginningOfCombat {
                    player: CastTriggerPlayer::AnyPlayer,
                } => Some("At the beginning of each combat".into()),
                TriggerCondition::WheneverControllerAttacks { .. }
                    if self.trigger == TriggerCondition::ANY_CONTROLLER_ATTACK =>
                {
                    Some("When you attack".into())
                }
                _ => None,
            };
            if let (Some(trigger), Some(mut effects)) =
                (trigger, super::presentation::simple_effects(&self.effect))
            {
                // The supported instructions begin with an ASCII imperative, never a proper name.
                effects[..1].make_ascii_lowercase();
                return format!("{trigger}, {effects}");
            }
        }
        crate::ability_fallback(face_name, "triggered ability", ability_path)
    }

    /// The exact delayed trigger Earthbend creates: return the watched land tapped under the
    /// ability controller's control when it dies or is exiled.
    fn is_earthbend_return(&self) -> bool {
        matches!(
            self.trigger,
            TriggerCondition::WhenWatchedObjectDiesOrIsExiled
        ) && matches!(
            self.effect.as_slice(),
            [SpellEffectKind::ReturnTriggeredCard {
                reference: super::TriggeredCardReference::TriggerObject,
                from,
                destination: super::TriggeredCardDestination::Battlefield,
                tapped: true,
                controller: super::ReturnController::AbilityController,
                entry_counters,
                set_types: None,
                suspected: false,
            }] if from.as_slice() == [EventZone::Graveyard, EventZone::Exile]
                && entry_counters.is_empty()
        )
    }

    /// Rules text for the other engine-synthesized keyword triggers, whose single runtime effect
    /// no card's Oracle line describes. Each is matched with its exact engine trigger condition.
    fn engine_keyword_text(&self, face_name: &str) -> Option<String> {
        match (&self.trigger, self.effect.as_slice()) {
            // CR 310.12b: the intrinsic Siege ability.
            (TriggerCondition::WhenSelfDies, [SpellEffectKind::SiegeDefeat]) => Some(format!(
                "When the last defense counter is removed from {face_name}, exile it, then you \
                 may cast it transformed without paying its mana cost."
            )),
            // CR 702.185a: Warp's delayed exile and its owner's later-turn cast permission.
            (TriggerCondition::AtBeginningOfNextEndStep, [SpellEffectKind::ExileWarpedObject]) => {
                Some(format!(
                    "At the beginning of the next end step, exile {face_name}. Its owner may \
                     cast it from exile on a later turn."
                ))
            }
            // CR 702.181a (Mobilize) and created-token riders. The creating site knows the cohort
            // size and supplies singular wording; this definition-only text stays plural.
            (
                TriggerCondition::AtBeginningOfNextEndStep,
                [SpellEffectKind::SacrificeObservedObjects],
            ) => Some("At the beginning of the next end step, sacrifice those tokens.".into()),
            (
                TriggerCondition::AtBeginningOfControllerNextEndStep,
                [SpellEffectKind::SacrificeObservedObjects],
            ) => Some("At the beginning of your next end step, sacrifice those tokens.".into()),
            (
                TriggerCondition::AtBeginningOfControllerNextTurnEndStep,
                [SpellEffectKind::SacrificeObservedObjects],
            ) => Some(
                "At the beginning of the end step on your next turn, sacrifice those tokens."
                    .into(),
            ),
            _ => None,
        }
    }

    pub(crate) fn validate_trigger_limit(&self) -> Result<(), String> {
        if self.max_triggers_per_turn == Some(0) {
            return Err("max_triggers_per_turn must be positive".into());
        }
        if self.once_each_turn_action && !self.has_single_optional_action() {
            return Err(
                "once_each_turn_action requires one optional action: a `may` whose targets, if any, are required, or a Program with one optional Choose"
                    .into(),
            );
        }
        Ok(())
    }

    pub(crate) fn has_trigger_limit(&self) -> bool {
        self.triggers_only_once
            || self.max_triggers_per_turn.is_some()
            || self.once_each_turn_action
    }

    /// Whether resolving this ability offers exactly one action the controller may take.
    fn has_single_optional_action(&self) -> bool {
        if self.modal.is_some() {
            return false;
        }
        let Some(program) = &self.program else {
            // CR 603.5: a targeted `may` is offered on resolution, but only once a target was
            // chosen, so an ability whose every target is optional could skip the offer.
            return self.may
                && !self.effect.is_empty()
                && (self
                    .effect
                    .iter()
                    .all(|effect| effect.target_roles().is_empty())
                    || self.targeting.as_ref().is_none_or(|targeting| {
                        targeting.groups.iter().any(|group| group.min > 0)
                    }));
        };
        // The engine closes every later choice once the action is taken, so nested ones count too.
        fn choices(block: &super::AuthoredBlock) -> usize {
            block
                .steps
                .iter()
                .map(|step| {
                    let own = matches!(
                        step.kind,
                        super::InstructionKind::Choose { .. }
                            | super::InstructionKind::DrawCountChoice { .. }
                            | super::InstructionKind::Endure { .. }
                    );
                    let nested = step.kind.child_blocks().into_iter().map(choices);
                    usize::from(own) + nested.sum::<usize>()
                })
                .sum()
        }
        !self.may
            && choices(&program.body) == 1
            && program.body.steps.iter().any(|step| {
                matches!(
                    &step.kind,
                    super::InstructionKind::Choose {
                        chooser: super::PlayerRecipient::Controller,
                        optional: true,
                        ..
                    }
                )
            })
    }

    /// A resolving grant has no stable ability-definition owner in the registry. Reject both a
    /// direct program and a program attached to any exact modal sibling. Created, granted and
    /// delayed abilities also have no printed card zone to function from (CR 113.6), so they
    /// keep the battlefield default.
    pub(crate) fn reject_unowned_authored_program(&self) -> Result<(), String> {
        if self.program.is_some()
            || self
                .modal
                .as_ref()
                .is_some_and(|modal| modal.modes.iter().any(|mode| mode.program.is_some()))
        {
            return Err("resolving-created abilities cannot use authored programs".into());
        }
        self.require_printed_battlefield_zone()
    }

    /// Only a printed ability names the zone it functions from.
    pub(crate) fn require_printed_battlefield_zone(&self) -> Result<(), String> {
        if !self.source_zone.is_battlefield() {
            return Err(
                "only a printed triggered ability can function outside the battlefield".into(),
            );
        }
        Ok(())
    }

    pub(crate) fn validate_shape(&self) -> Result<(), String> {
        if self.any_resolution_effect(&|effect| *effect == SpellEffectKind::ReturnCraftedSource) {
            return Err("only a craft ability returns its crafted source".into());
        }
        self.validate_shape_with_token_copy_cohort_exile(false)
    }

    /// Whether any resolution path of this ability satisfies `predicate`: its flat effects,
    /// each modal mode's effects and Program, and its own Program.
    fn any_resolution_effect(&self, predicate: &dyn Fn(&SpellEffectKind) -> bool) -> bool {
        self.effect.iter().any(predicate)
            || self
                .program
                .as_ref()
                .is_some_and(|program| program_performs_any(program, predicate))
            || self.modal.as_ref().is_some_and(|modal| {
                modal.modes.iter().any(|mode| {
                    mode.effects.iter().any(predicate)
                        || mode
                            .program
                            .as_ref()
                            .is_some_and(|program| program_performs_any(program, predicate))
                })
            })
    }

    /// CR 113.6 / 113.6k / 113.6m: where this ability functions. A graveyard ability observes
    /// only event families the engine matches against graveyard sources, and only a
    /// non-battlefield ability can put its own source onto the battlefield.
    fn validate_source_zone(&self) -> Result<(), String> {
        let enters_source = self.any_resolution_effect(&|effect| {
            matches!(
                effect,
                SpellEffectKind::PutAbilitySourceOntoBattlefield { .. }
                    | SpellEffectKind::PutAbilitySourceOntoBattlefieldTappedAndAttacking
            )
        });
        match self.source_zone {
            AbilitySourceZone::Battlefield if enters_source => Err(
                "ability-source battlefield entry requires a graveyard triggered ability".into(),
            ),
            AbilitySourceZone::Battlefield | AbilitySourceZone::Graveyard
                if self.trigger == TriggerCondition::WhenSelfBecomesPlotted =>
            {
                Err("a becomes-plotted trigger functions from exile".into())
            }
            AbilitySourceZone::Battlefield if self.trigger == TriggerCondition::WhenSelfCycled => {
                Err("a when-you-cycle-this trigger declares source_zone Graveyard".into())
            }
            AbilitySourceZone::Battlefield => Ok(()),
            AbilitySourceZone::Exile => {
                // CR 702.170: the plotted card is the only exiled source the engine matches.
                if self.trigger != TriggerCondition::WhenSelfBecomesPlotted || enters_source {
                    return Err(
                        "an exile triggered ability requires the becomes-plotted trigger".into(),
                    );
                }
                if self.has_trigger_limit() {
                    return Err(
                        "trigger limits are tracked per battlefield object, not per exiled card"
                            .into(),
                    );
                }
                Ok(())
            }
            AbilitySourceZone::Hand => {
                Err("triggered abilities do not yet function from a hand source".into())
            }
            AbilitySourceZone::Graveyard => {
                if !self.trigger.observable_from_graveyard() {
                    return Err(
                        "a graveyard triggered ability requires a phase-beginning, crime or controller-attack trigger, or WhenSelfCycled"
                            .into(),
                    );
                }
                if self.has_trigger_limit() {
                    return Err(
                        "trigger limits are tracked per battlefield object, not per graveyard card"
                            .into(),
                    );
                }
                Ok(())
            }
        }
    }

    pub(crate) fn is_delayed_phase_out_child(&self) -> bool {
        self.trigger == TriggerCondition::AtBeginningOfNextEndStep
            && self.effect.as_slice() == [SpellEffectKind::PhaseOutObservedObjects]
            && self.program.is_none()
            && self.modal.is_none()
            && self.targeting.is_none()
            && !self.may
            && self.intervening_if.is_none()
            && self.while_condition.is_none()
            && !self.triggers_only_once
            && self.max_triggers_per_turn.is_none()
            && !self.once_each_turn_action
    }

    pub(crate) fn validate_delayed_phase_out_child(&self) -> Result<(), String> {
        if !self.is_delayed_phase_out_child() {
            return Err("PhaseOutObservedObjects requires one untargeted unconditional next-end-step delayed child".into());
        }
        self.ability_id.validate()?;
        self.presentation.validate()?;
        self.trigger.validate()
    }

    pub(crate) fn validate_token_copy_cohort_shape(&self) -> Result<(), String> {
        self.validate_shape_with_token_copy_cohort_exile(true)
    }

    fn validate_shape_with_token_copy_cohort_exile(
        &self,
        allow_token_copy_cohort_exile: bool,
    ) -> Result<(), String> {
        if self.effect.iter().any(|effect| {
            effect.contains_unscoped_phase_out_observed_objects()
                || effect.contains_delayed_planeswalker_phase_out()
        }) {
            return Err("delayed planeswalker phasing requires a direct activated parent and its exact delayed child".into());
        }
        // One instruction takes the trigger's single captured spell, and its count makes the copies.
        let copies = self
            .effect
            .iter()
            .filter_map(|effect| match effect {
                SpellEffectKind::CopyTriggeringSpell { count } => Some(*count),
                _ => None,
            })
            .collect::<Vec<_>>();
        if copies.len() > 1 || copies.contains(&0) {
            return Err("an ability needs one CopyTriggeringSpell with a positive count".into());
        }
        if self.modal.as_ref().is_some_and(|modal| {
            modal
                .modes
                .iter()
                .flat_map(|mode| &mode.effects)
                .any(SpellEffectKind::contains_flat_triggering_spell_instruction)
        }) {
            return Err("an instruction about the triggering spell itself requires a flat cast-triggered ability".into());
        }
        if self.modal.as_ref().is_some_and(|modal| {
            modal
                .modes
                .iter()
                .flat_map(|mode| &mode.effects)
                .any(SpellEffectKind::contains_memory_jar_leaf)
        }) {
            return Err("Memory Jar hand cohorts do not support modal triggers".into());
        }
        self.trigger.validate()?;
        self.validate_trigger_limit()?;
        self.validate_source_zone()?;
        self.ability_id.validate()?;
        self.presentation.validate()?;
        // CR 603.5: `may` is the legacy effect-list gate. Resolution never offers it for an
        // authored Program, which would otherwise always apply; a Program says "you may" with
        // its own optional `Choose`.
        if self.may
            && (self.program.is_some()
                || self
                    .modal
                    .as_ref()
                    .is_some_and(|modal| modal.modes.iter().any(|mode| mode.program.is_some())))
        {
            return Err(
                "may: true applies only to a legacy effect list; an authored Program expresses \"you may\" with an optional Choose"
                    .into(),
            );
        }
        let resolution_owners = usize::from(!self.effect.is_empty())
            + usize::from(self.modal.is_some())
            + usize::from(self.program.is_some());
        if resolution_owners != 1 {
            return Err(
                "triggered ability requires exactly one of effect, program, or modal".into(),
            );
        }
        if allow_token_copy_cohort_exile
            && (!matches!(self.trigger, TriggerCondition::AtBeginningOfNextEndStep)
                || self.effect.as_slice() != [SpellEffectKind::ExileObservedObjects]
                || self.modal.is_some()
                || self.targeting.is_some()
                || self.may)
        {
            return Err(
                "cohort exile ability requires one untargeted next-end-step ExileObservedObjects effect"
                    .into(),
            );
        }
        let effects = self
            .effect
            .iter()
            .chain(
                self.modal
                    .iter()
                    .flat_map(|modal| &modal.modes)
                    .flat_map(|mode| &mode.effects),
            )
            .collect::<Vec<_>>();
        if effects
            .iter()
            .any(|effect| effect.uses_activated_ability_x_mana_value_limit())
        {
            return Err(
                "ExileAll ActivatedAbilityX requires an activated LoyaltyX ability owner".into(),
            );
        }
        if effects
            .iter()
            .any(|effect| effect.contains_chain_veil_permission())
        {
            return Err("Chain Veil permission requires an activated ability".into());
        }
        if !allow_token_copy_cohort_exile {
            if let Some(_effect) = effects
                .iter()
                .copied()
                .find(|effect| effect.contains_unscoped_exile_observed_objects())
            {
                return Err(
                    "ExileObservedObjects is only valid in the approved token-copy delayed ability, not a direct triggered effect"
                        .to_string(),
                );
            }
        }
        if effects
            .iter()
            .any(|effect| effect.contains_count_scaled_mana())
        {
            return Err(
                "count-scaled mana is supported only for tapped activated abilities".into(),
            );
        }
        if effects
            .iter()
            .any(|effect| effect.contains_opponent_land_mana_output())
        {
            return Err(
                "opponent-land mana output is supported only for tapped activated abilities".into(),
            );
        }
        if effects
            .iter()
            .any(|effect| effect.contains_storage_counter_split_mana())
        {
            return Err(
                "storage-counter split mana is supported only by its exact battlefield activated ability"
                .into(),
            );
        }
        if effects
            .iter()
            .any(|effect| effect.contains_mana_ability_output())
            || self.program.as_ref().is_some_and(|program| {
                program_performs_any(program, &SpellEffectKind::contains_mana_ability_output)
            })
        {
            return Err(
                "triggered abilities resolve on the stack and add mana with AddMana; ProduceMana outputs belong to activated mana abilities (CR 605.1a, 605.3b)"
                    .into(),
            );
        }
        let has_target = self.targeting.is_some()
            || effects.iter().any(|effect| effect.needs_target())
            || self.modal.as_ref().is_some_and(|modal| {
                modal.modes.iter().any(|mode| {
                    mode.targeting.is_some()
                        || mode.effects.iter().any(SpellEffectKind::needs_target)
                })
            });
        if !has_target
            && self.trigger.may_trigger_from_mana_ability_tap()
            && (effects.iter().any(|effect| effect.could_add_mana_to_pool())
                || self.program.as_ref().is_some_and(|program| {
                    program_performs_any(program, &SpellEffectKind::could_add_mana_to_pool)
                }))
        {
            return Err(
                "targetless triggered mana abilities from mana-ability tap events require CR 605.4a immediate resolution"
                    .into(),
            );
        }
        let is_spell_cast_trigger = matches!(
            self.trigger,
            TriggerCondition::WheneverPlayerCastsSpell { .. }
        );
        let uses_captured_spell_rebound_grant = effects
            .iter()
            .copied()
            .any(SpellEffectKind::contains_captured_spell_rebound_grant);
        if uses_captured_spell_rebound_grant {
            let expected_filter = SpellCastFilter {
                card_type: Some(CardTypeFilter::InstantOrSorcery),
                ..Default::default()
            };
            let expected_trigger = matches!(
                &self.trigger,
                TriggerCondition::WheneverPlayerCastsSpell {
                    caster: CastTriggerPlayer::Controller,
                    filter,
                    ordinal: None,
                    ordinal_scope: CastOrdinalScope::AllSpells,
                } if filter == &expected_filter
            );
            if self.effect.as_slice() != [SpellEffectKind::GrantCapturedSpellRebound]
                || !expected_trigger
                || self.modal.is_some()
                || self.program.is_some()
                || self.targeting.is_some()
                || self.may
            {
                return Err(
                    "GrantCapturedSpellRebound requires one flat, untargeted, nonoptional controller instant-or-sorcery cast trigger".into(),
                );
            }
        }
        let uses_spell_context = matches!(
            self.intervening_if.as_ref(),
            Some(condition) if condition.requires_triggering_spell_context()
        ) || effects
            .iter()
            .copied()
            .any(SpellEffectKind::requires_triggering_spell_context);
        if uses_spell_context && !is_spell_cast_trigger {
            return Err("triggering-spell context requires WheneverPlayerCastsSpell".into());
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::uses_trigger_object_reference)
            && !self.trigger.supplies_trigger_object()
        {
            return Err(
                "trigger-object effect requires a trigger that supplies an observed object".into(),
            );
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::contains_copy_of_trigger_exiled_card)
            && !self.trigger.supplies_exiled_object_group()
        {
            return Err(
                "BecomeCopy TriggerExiledCard requires WheneverOneOrMorePutIntoExile".into(),
            );
        }
        if effects.iter().any(|effect| {
            effect.contains_copy_with_mana_value_x() || effect.contains_copy_keeping_this_ability()
        }) {
            return Err(
                "BecomeCopy mana_value_is_x and keeps_this_ability require an activated ability"
                    .into(),
            );
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::uses_trigger_object_mana_value_graveyard_filter)
            && !self.trigger.supplies_battlefield_event_object()
        {
            return Err(
                "trigger-object graveyard mana value requires a trigger that observes a departing battlefield object"
                    .into(),
            );
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::reads_trigger_object)
            && !self.trigger.supplies_battlefield_event_object()
            && !self.trigger.observes_permanent_entry()
            && !matches!(
                self.trigger,
                TriggerCondition::WheneverPermanentTurnedFaceUp { .. }
            )
        {
            return Err(
                "a trigger object's characteristic requires a trigger that observes an entering, turned-face-up or departing battlefield object"
                    .into(),
            );
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::reads_damage_prevented_this_way)
            && !self.trigger.is_delayed_only()
        {
            return Err("DamagePreventedThisWay is read only by a delayed trigger".into());
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::uses_trigger_event_count)
            && !self.trigger.supplies_event_count()
        {
            return Err(
                "trigger-event count requires a trigger that supplies a committed cardinality"
                    .into(),
            );
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::uses_defending_player_reference)
            && !self.trigger.supplies_defending_player()
        {
            return Err(
                "defending-player target requires an attack trigger that supplies a defender"
                    .into(),
            );
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::targets_affected_player)
            && !self.trigger.supplies_affected_player()
        {
            return Err(
                "affected-player target requires a trigger that supplies its event's player".into(),
            );
        }
        let uses_triggering_attacking_player = effects
            .iter()
            .copied()
            .any(SpellEffectKind::uses_triggering_attacking_player)
            || self.modal.as_ref().is_some_and(|modal| {
                modal.modes.iter().any(|mode| {
                    mode.effects
                        .iter()
                        .any(SpellEffectKind::uses_triggering_attacking_player)
                })
            });
        if uses_triggering_attacking_player
            && !matches!(
                self.trigger,
                TriggerCondition::WheneverOpponentAttackGroup {
                    timing: AttackGroupTriggerTiming::AfterBlockersDeclared,
                    destination: AttackGroupDestination::Controller,
                }
            )
        {
            return Err(
                "TriggeringAttackingPlayer requires a post-blocker player attack-group trigger"
                    .into(),
            );
        }
        if effects
            .iter()
            .copied()
            .any(SpellEffectKind::uses_targeting_stack_reference)
            && !self.trigger.supplies_targeting_stack_object()
        {
            return Err(
                "counter-triggering-stack-object effect requires a becomes-target trigger".into(),
            );
        }
        if let Some(condition) = self.intervening_if.as_ref() {
            if condition.requires_self_entry_spell_context()
                && self.trigger != TriggerCondition::WhenSelfEntersBattlefield
            {
                return Err("self-entry spell conditions require WhenSelfEntersBattlefield".into());
            }
            condition.validate_trigger_condition()?;
            if condition.requires_observed_object_context()
                && !self.trigger.observes_permanent_entry()
            {
                return Err("event-observed condition requires a permanent-entry observer".into());
            }
        }
        if let Some(condition) = self.while_condition.as_ref() {
            condition.validate_unbound()?;
        }
        if matches!(
            self.trigger,
            TriggerCondition::WheneverSelfAttacks {
                minimum_other_attackers: 0,
                others_have_greater_power: true,
                ..
            }
        ) {
            return Err("others_have_greater_power requires at least one other attacker".into());
        }
        let requires_attack = self
            .effect
            .iter()
            .any(SpellEffectKind::requires_attack_trigger)
            || self
                .program
                .as_ref()
                .is_some_and(program_requires_attack_trigger)
            || self.modal.as_ref().is_some_and(|modal| {
                modal.modes.iter().any(|mode| {
                    mode.effects
                        .iter()
                        .any(SpellEffectKind::requires_attack_trigger)
                        || mode
                            .program
                            .as_ref()
                            .is_some_and(program_requires_attack_trigger)
                })
            });
        if requires_attack && !matches!(self.trigger, TriggerCondition::WheneverSelfAttacks { .. })
        {
            return Err("DamageAttackedPlayerOrPlaneswalker requires WheneverSelfAttacks".into());
        }
        let requires_unblocked_opponent_attack_group = self
            .effect
            .iter()
            .any(SpellEffectKind::requires_unblocked_opponent_attack_group)
            || self.modal.as_ref().is_some_and(|modal| {
                modal.modes.iter().any(|mode| {
                    mode.effects
                        .iter()
                        .any(SpellEffectKind::requires_unblocked_opponent_attack_group)
                })
            });
        if requires_unblocked_opponent_attack_group
            && !matches!(
                self.trigger,
                TriggerCondition::WheneverOpponentAttackGroup {
                    timing: AttackGroupTriggerTiming::AfterBlockersDeclared,
                    destination: AttackGroupDestination::Controller,
                }
            )
        {
            return Err(
                "GiveControlOfSourceToAttackingPlayer requires a post-blocker player attack-group trigger"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(|effect| matches!(effect, SpellEffectKind::MemoryJarExileHands))
            || (self
                .effect
                .iter()
                .any(|effect| matches!(effect, SpellEffectKind::ReturnMemoryJarHands))
                && !SpellEffectKind::is_memory_jar_delayed(self))
        {
            return Err("Memory Jar hand cohorts require their exact delayed trigger".into());
        }
        SpellEffectKind::validate_distribution_owner(
            &self.effect,
            self.targeting.as_ref(),
            self.modal.is_none()
                && self.program.is_none()
                && self.source_zone == AbilitySourceZone::Battlefield,
        )?;
        for effect in &self.effect {
            self.validate_effect(effect)?;
        }
        SpellEffectKind::validate_list(&self.effect)?;
        if let Some(modal) = &self.modal {
            if self.targeting.is_some() {
                return Err("modal triggered ability uses per-mode targeting".into());
            }
            modal.validate(EffectContext::Ability)
        } else if self.program.is_some() {
            Ok(())
        } else {
            TargetingDef::validate_optional(self.targeting.as_ref(), &self.effect)
        }
    }
}

fn program_requires_attack_trigger(program: &crate::CardProgram) -> bool {
    program_performs_any(program, &SpellEffectKind::requires_attack_trigger)
}

/// Whether any instruction the Program can perform, in any branch, satisfies `predicate`.
fn program_performs_any(
    program: &crate::CardProgram,
    predicate: &dyn Fn(&SpellEffectKind) -> bool,
) -> bool {
    fn block_performs_any(
        block: &crate::primitives::AuthoredBlock,
        predicate: &dyn Fn(&SpellEffectKind) -> bool,
    ) -> bool {
        block
            .steps
            .iter()
            .any(|instruction| match &instruction.kind {
                crate::primitives::InstructionKind::Perform(effect) => predicate(effect),
                crate::primitives::InstructionKind::If { yes, no, .. }
                | crate::primitives::InstructionKind::IfResult { yes, no, .. } => {
                    block_performs_any(yes, predicate) || block_performs_any(no, predicate)
                }
                crate::primitives::InstructionKind::Choose {
                    branches,
                    otherwise,
                    ..
                } => {
                    block_performs_any(otherwise, predicate)
                        || branches
                            .iter()
                            .any(|branch| block_performs_any(&branch.body, predicate))
                }
                crate::primitives::InstructionKind::DrawCountChoice { .. } => false,
                crate::primitives::InstructionKind::Endure { subject, amount } => {
                    subject.alternatives(amount).iter().any(predicate)
                }
                crate::primitives::InstructionKind::ImportCastPayment => false,
            })
    }
    block_performs_any(&program.body, predicate)
}

/// A triggered ability created by an action taken during resolution (CR 603.12). It has no
/// independent trigger condition: the creating effect stages it immediately after the qualifying
/// payment, then normal target selection and stack placement apply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReflexiveTriggeredAbilityDef {
    pub ability_id: AbilityId,
    pub presentation: AbilityPresentation,
    pub effect: Vec<SpellEffectKind>,
    #[serde(default)]
    pub targeting: Option<TargetingDef>,
    /// CR 603.4 condition checked when the reflexive ability would trigger and again when it
    /// resolves. Earthbender Ascension and Sigil of Myrkul use this shape.
    #[serde(default)]
    pub intervening_if: Option<GameCondition>,
}

impl ReflexiveTriggeredAbilityDef {
    pub fn fallback_text(&self, face_name: &str) -> String {
        crate::ability_fallback(
            face_name,
            "reflexive triggered ability",
            std::slice::from_ref(&self.ability_id),
        )
    }
    pub(crate) fn validate_shape(&self) -> Result<(), String> {
        self.ability_id.validate()?;
        self.presentation.validate()?;
        if self.effect.contains(&SpellEffectKind::ReturnCraftedSource) {
            return Err("only a craft ability returns its crafted source".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_activated_ability_x_mana_value_limit)
        {
            return Err(
                "ExileAll ActivatedAbilityX requires an activated LoyaltyX ability owner".into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_chain_veil_permission)
        {
            return Err("Chain Veil permission requires an activated ability".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_memory_jar_leaf)
        {
            return Err("Memory Jar hand cohorts do not support reflexive triggers".into());
        }
        if self.effect.is_empty() {
            return Err("reflexive triggered ability requires effects".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_unscoped_exile_observed_objects)
        {
            return Err(
                "ExileObservedObjects is only valid in the approved token-copy delayed ability, not a reflexive effect"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::requires_attack_trigger)
        {
            return Err("reflexive triggered abilities cannot reference attack context".into());
        }
        // The staged reflexive trigger carries no trigger event, so no defending player exists
        // for a target filter or recipient to read (it would never match any object).
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_defending_player_reference)
        {
            return Err(
                "reflexive triggered abilities cannot reference a trigger's defending player"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_count_scaled_mana)
        {
            return Err(
                "count-scaled mana is supported only for tapped activated abilities".into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_opponent_land_mana_output)
        {
            return Err(
                "opponent-land mana output is supported only for tapped activated abilities".into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_storage_counter_split_mana)
        {
            return Err(
                "storage-counter split mana is supported only by its exact battlefield activated ability"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::contains_mana_ability_output)
        {
            return Err(
                "triggered abilities resolve on the stack and add mana with AddMana; ProduceMana outputs belong to activated mana abilities (CR 605.1a, 605.3b)"
                    .into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::requires_triggering_spell_context)
        {
            return Err(
                "reflexive triggered abilities cannot reference triggering-spell context".into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_trigger_object_reference)
        {
            return Err("reflexive triggered abilities cannot reference a trigger object".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::uses_trigger_event_count)
        {
            return Err(
                "reflexive triggered abilities cannot reference a trigger event's count".into(),
            );
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::reads_damage_prevented_this_way)
        {
            return Err("DamagePreventedThisWay is read only by a delayed trigger".into());
        }
        if self
            .effect
            .iter()
            .any(SpellEffectKind::reads_trigger_object)
        {
            return Err("reflexive triggered abilities cannot read a trigger object".into());
        }
        if let Some(condition) = self.intervening_if.as_ref() {
            condition.validate_without_self_entry_spell()?;
            condition.validate_trigger_condition()?;
        }
        for effect in &self.effect {
            effect.validate(EffectContext::Ability)?;
        }
        SpellEffectKind::validate_reflexive_list(&self.effect)?;
        TargetingDef::validate_optional(self.targeting.as_ref(), &self.effect)
    }

    /// The amounts that read the action this ability triggered on (CR 603.12).
    pub(crate) fn performed_action_amounts(&self) -> impl Iterator<Item = &super::Amount> {
        self.effect
            .iter()
            .flat_map(SpellEffectKind::performed_action_amounts)
    }

    /// Whether this ability reads the action it triggered on, so the engine must keep it.
    pub fn reads_performed_action(&self) -> bool {
        self.performed_action_amounts().next().is_some()
    }
}

// ---------------------------------------------------------------------------
// Static abilities (CR 604) and shared creature scopes
// ---------------------------------------------------------------------------

/// Controller restriction for a [`CreatureScopeFilter`]. `None` on the field means "every creature in
/// play" (Crusade, Bad Moon — symmetrical anthems); `Some(YouControl)` means only the source's
/// controller's creatures (Glorious Anthem, Goblin King); `Some(Opponents)` means creatures
/// controlled by an opponent of the source's controller (Uncomfortable Chill, Make Obsolete).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CreatureScopeController {
    /// Only creatures controlled by the effect's reference player ("creatures you control").
    YouControl,
    /// Only creatures controlled by opponents of the source's controller ("creatures your
    /// opponents control"). Untargeted and player-set-generic.
    Opponents,
    /// Only for resolving one-shot effects, bound to a player target group.
    TargetedPlayer {
        group_index: u32,
        kind: super::TargetKind,
    },
}

/// Which creatures a static ability or resolving one-shot effect applies to (CR 611/613).
///
/// A scope is not a target (CR 115) and not a choice: nothing is chosen, hexproof/shroud/ward
/// never apply, and the set is re-evaluated continuously for static abilities (CR 611.3a) or
/// fixed as a one-shot effect resolves (CR 611.2c). This wrapper owns only the scope-relative
/// parts; every descriptive object predicate lives in the shared [`ObjectFilter`] vocabulary in
/// `matching`, so scopes, targets and untargeted selections all describe objects the same way
/// and are evaluated by the same engine matcher.
///
/// - `controller` relates each creature to the source's current controller (Glorious Anthem,
///   Goblin King; `Opponents` for Uncomfortable Chill; `TargetedPlayer` for one-shots only).
/// - `exclude_self` is "other ... creatures" (every "Other ..." lord).
/// - `matching` narrows by characteristics and status, e.g. `required_subtypes` (Lord of
///   Atlantis, Goblin Chieftain), `is_color` (Crusade, Bad Moon), `combat_role` (Trumpet Blast,
///   Warded Battlements), `tapped` (Adept Watershaper, The Wandering Rescuer) and
///   `required_supertypes` (The Seriema). It must use `kind: Creature` and may not carry the
///   target-only controller, owner or object-exclusion relations.
///
/// Example RON: `(controller: Some(YouControl), exclude_self: true, matching: (kind: Creature,
/// tapped: Some(true), required_supertypes: ["Legendary"]))`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatureScopeFilter {
    /// `None` = every creature in play; otherwise use the listed relationship to the source's
    /// controller.
    #[serde(default)]
    pub controller: Option<CreatureScopeController>,
    /// CR "other ... creatures": exclude the effect's physical source permanent when it is on
    /// the battlefield. A resolving instant or sorcery source cannot itself match this filter.
    #[serde(default)]
    pub exclude_self: bool,
    /// Shared descriptive predicate. Omitted means every creature. Boxed so every enum carrying a
    /// scope stays small.
    #[serde(
        default = "creature_scope_matching",
        skip_serializing_if = "is_creature_scope_matching"
    )]
    pub matching: Box<ObjectFilter>,
}

impl Default for CreatureScopeFilter {
    fn default() -> Self {
        Self {
            controller: None,
            exclude_self: false,
            matching: creature_scope_matching(),
        }
    }
}

fn creature_scope_matching() -> Box<ObjectFilter> {
    Box::new(ObjectFilter {
        kind: TargetKind::Creature,
        ..ObjectFilter::default()
    })
}

fn is_creature_scope_matching(filter: &ObjectFilter) -> bool {
    *filter == *creature_scope_matching()
}

impl CreatureScopeFilter {
    pub fn validate(&self) -> Result<(), String> {
        self.matching.validate_characteristic_constraints()?;
        self.validate_wrapper()
    }

    /// As [`Self::validate`], for a static scope that may read its source's linked choice.
    pub(crate) fn validate_linked(&self) -> Result<(), String> {
        self.matching.validate_linked_characteristic_constraints()?;
        self.validate_wrapper()
    }

    fn validate_wrapper(&self) -> Result<(), String> {
        if !self
            .matching
            .all_terminal_filters_match(|leaf| leaf.kind == TargetKind::Creature)
            || !self.matching.leaves_relations_to_wrapper()
        {
            return Err(
                "creature scope matching must use kind: Creature and leave target-relative controller, owner and object exclusions to the scope"
                    .into(),
            );
        }
        Ok(())
    }

    /// Admits this scope for a continuous effect applied in `writes`. Every creature scope
    /// reads types (it selects creatures), and a controller relation reads layer 2; both are
    /// earlier than any effect a creature scope feeds, so only `matching` can be refused.
    pub(crate) fn validate_layered_scope(
        &self,
        writes: super::CharacteristicLayer,
    ) -> Result<(), String> {
        self.matching.validate_layered_scope(writes)
    }

    /// True when membership depends on current keywords.
    pub fn reads_keywords(&self) -> bool {
        self.matching.reads_keywords()
    }

    /// True when membership depends on current power or toughness, which are only final after
    /// layer 7. Continuous layer-6/7 consumers must reject this.
    pub fn reads_power_or_toughness(&self) -> bool {
        self.matching.reads_power_or_toughness()
    }
}

/// Which permanent(s) a static damage-prevention ability is about. The engine resolves the
/// subject against current state at each damage event (CR 611.3a), so a moved attachment, a
/// control change or a creature that stops attacking changes what is covered immediately.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamagePreventionSubject {
    /// This permanent: Anti-Venom, Seraph of the Sword, Fog Bank, Armored Transport.
    Source,
    /// The permanent this Aura or Equipment is currently attached to (CR 303.4, 301.5):
    /// Sandskin and Gaseous Form ("enchanted creature"), General's Kabuto ("equipped creature").
    AttachedObject,
    /// Every creature matching a scope relative to the source's current controller. Statecraft
    /// is `(controller: Some(YouControl))`; Dolmen Gate adds `combat_role: Attacking`; "other
    /// creatures you control" sets `exclude_self`.
    Creatures(CreatureScopeFilter),
}

impl DamagePreventionSubject {
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Source | Self::AttachedObject => Ok(()),
            Self::Creatures(scope) => {
                if matches!(
                    scope.controller,
                    Some(CreatureScopeController::TargetedPlayer { .. })
                ) {
                    return Err(
                        "a static prevention creature scope has no targets to bind a player from"
                            .into(),
                    );
                }
                scope.validate()
            }
        }
    }
}

/// Which side of a damage event a static prevention subject is matched against. "Dealt to" is
/// the recipient (Seraph of the Sword); "dealt by" is the source (Demonic Torment); Fog Bank and
/// Sandskin print both on one line, which is one prevention effect applying to either side.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamagePreventionDirection {
    #[default]
    DealtTo,
    DealtBy,
    DealtToAndBy,
}

impl DamagePreventionDirection {
    pub fn covers_recipient(self) -> bool {
        matches!(self, Self::DealtTo | Self::DealtToAndBy)
    }

    pub fn covers_source(self) -> bool {
        matches!(self, Self::DealtBy | Self::DealtToAndBy)
    }
}

fn is_default_prevention_direction(direction: &DamagePreventionDirection) -> bool {
    *direction == DamagePreventionDirection::DealtTo
}

/// A restriction on which sources' damage a "dealt to" static prevention covers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreventedDamageSourceFilter {
    /// CR 509.1h: the source is a creature currently blocking the protected recipient. Armored
    /// Transport: "dealt to this creature by creatures blocking it".
    BlockingRecipient,
    /// The source is a permanent matching this description when the damage would be dealt: "by
    /// Walls" (Marble Priest), "by enchanted creatures" (Enchanted Being). Admitted only for
    /// combat damage, whose source is always on the battlefield (CR 510.1): the source of
    /// noncombat damage may have left, and its description would need last-known information.
    Matching(Box<ObjectFilter>),
}

impl PreventedDamageSourceFilter {
    pub(crate) fn validate(&self, damage: DamageClass) -> Result<(), String> {
        let Self::Matching(filter) = self else {
            return Ok(());
        };
        if damage != DamageClass::Combat {
            return Err("a described prevention source requires combat damage".into());
        }
        filter.validate_characteristic_constraints()?;
        if !filter.is_permanent_only() || !filter.leaves_relations_to_wrapper() {
            return Err(
                "a described prevention source is a permanent without controller, owner or source relations"
                    .into(),
            );
        }
        Ok(())
    }
}

/// Which damage sources a static damage-modifying effect replaces, relative to its controller.
/// `AnySource` covers Furnace of Rath and Dictate of the Twin Gods; `CreatureYouControl` covers
/// Gratuitous Violence; `SourceYouControl` covers Far Fortune, End Boss. A spell or ability on the stack is a source its controller controls (CR 113.8, 609.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageSourceScope {
    AnySource,
    SourceYouControl,
    CreatureYouControl,
}

/// Which recipients a static damage-modifying effect covers, relative to its controller.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageRecipientScope {
    /// Furnace of Rath: "a permanent or player".
    #[default]
    Any,
    /// Far Fortune, End Boss: "an opponent or a permanent an opponent controls".
    OpponentOrTheirPermanent,
}

/// What a static damage-modifying effect does to one would-be damage amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageModification {
    /// "It deals double that damage instead."
    Double,
    /// "It deals that much damage plus N instead."
    Plus(u32),
}

/// Capacity of a static prevention application. Static abilities do not have a total pool: the
/// amount resets for each damage event while the source remains on the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StaticDamagePreventionAmount {
    All,
    FixedPerEvent(u32),
}

/// Which damage events a prevention effect or a damage trigger applies to, independent of the
/// source and the recipient.
/// CR 120.2a defines combat damage (dealt in the combat damage step, CR 510.2); CR 120.2b covers
/// damage from spells and abilities, which is noncombat damage. `Combat` covers Diamond Weapon
/// and Seraph of the Sword ("Prevent all combat damage that would be dealt to this creature");
/// `Noncombat` covers Tajic, Legion's Edge and Crystal Barricade, and the damage Fear of Burning
/// Alive observes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamageClass {
    #[default]
    Any,
    Combat,
    Noncombat,
}

impl DamageClass {
    /// True when an event with the given classification falls within this class.
    pub fn includes(self, is_combat: bool) -> bool {
        match self {
            Self::Any => true,
            Self::Combat => is_combat,
            Self::Noncombat => !is_combat,
        }
    }
}

/// Which quantity an additional prevention effect uses. `Attempted` is the damage still present
/// when this application begins (Anti-Venom); `Prevented` supports wording such as Vigor's
/// "for each 1 damage prevented this way".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PreventionAmountBasis {
    Attempted,
    Prevented,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DamagePreventionAdditionalEffect {
    PutCounters {
        counter: CounterKind,
        basis: PreventionAmountBasis,
    },
}

/// Which permanents an enters-tapped replacement ability affects. `Self_` abilities are the
/// CR 614.12 exception that function on the card before it reaches the battlefield; `Permanents`
/// abilities function only from an existing battlefield source (Orb of Dreams).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntersTappedAffected {
    Self_,
    Permanents,
}

/// A cost offered while applying a battlefield-entry replacement. Entry costs are deliberately
/// distinct from cast, activation, and resolution costs because no spell or ability is resolving
/// while the proposed entrant is still outside the battlefield (CR 614.12).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntryCost {
    /// Watery Grave and Steam Vents use the same optional life-payment operation.
    PayLife { amount: u32 },
    /// Game Trail and Murmuring Bosk reveal a qualifying printed card without moving it.
    RevealFromHand { filter: super::ZoneCardFilter },
}

/// The five basic land types in color-wheel order. This is a closed rules vocabulary rather
/// than an arbitrary subtype string because each value carries the corresponding intrinsic
/// mana ability under CR 305.6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BasicLandType {
    Plains,
    Island,
    Swamp,
    Mountain,
    Forest,
}

impl BasicLandType {
    pub const ALL: [Self; 5] = [
        Self::Plains,
        Self::Island,
        Self::Swamp,
        Self::Mountain,
        Self::Forest,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Plains => "Plains",
            Self::Island => "Island",
            Self::Swamp => "Swamp",
            Self::Mountain => "Mountain",
            Self::Forest => "Forest",
        }
    }

    pub const fn mana(self) -> ManaAmount {
        match self {
            Self::Plains => ManaAmount {
                w: 1,
                u: 0,
                b: 0,
                r: 0,
                g: 0,
                c: 0,
            },
            Self::Island => ManaAmount {
                w: 0,
                u: 1,
                b: 0,
                r: 0,
                g: 0,
                c: 0,
            },
            Self::Swamp => ManaAmount {
                w: 0,
                u: 0,
                b: 1,
                r: 0,
                g: 0,
                c: 0,
            },
            Self::Mountain => ManaAmount {
                w: 0,
                u: 0,
                b: 0,
                r: 1,
                g: 0,
                c: 0,
            },
            Self::Forest => ManaAmount {
                w: 0,
                u: 0,
                b: 0,
                r: 0,
                g: 1,
                c: 0,
            },
        }
    }
}

/// One further counter placement of an [`StaticAbilityDef::EntersWithCounters`] ability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryCounters {
    pub counter: CounterKind,
    pub amount: Amount,
}

/// Which proposed entrant receives counters from an enters-with-counters replacement. Intrinsic
/// abilities default to `Self_`; battlefield sources use a derived-characteristic creature scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EntersWithCountersAffected {
    #[default]
    Self_,
    Creatures(#[serde(default)] CreatureScopeFilter),
}

/// The object or player protected by a targeting cost increase. `Creatures` is evaluated from
/// current derived characteristics, so Kopala follows control, copy, and type-changing effects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetingCostProtected {
    Source,
    Creatures(#[serde(default)] CreatureScopeFilter),
    Players(RelativePlayerSet),
}

/// Which announced game actions a targeting cost increase taxes (CR 601.2f / 602.2b).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetingCostAction {
    Spells,
    ActivatedAbilities,
    SpellsAndActivatedAbilities,
}

/// Zone an object's printed activated or triggered ability functions from (CR 113.6). An
/// activated ability is activated from this zone; a triggered ability observes its trigger
/// events only while its source is here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AbilitySourceZone {
    #[default]
    Battlefield,
    Hand,
    Graveyard,
    /// CR 113.6: an ability that functions while its card is in exile. Only the
    /// becomes-plotted trigger uses it so far.
    Exile,
}

impl AbilitySourceZone {
    pub fn is_battlefield(&self) -> bool {
        *self == Self::Battlefield
    }
}

/// A change to a permanent that a static "can't" ability forbids (CR 101.2). The prohibition
/// governs the change itself, whatever instructs it: turning face up is forbidden both as the
/// morph/disguise/manifest/cloak special action (CR 116.2b) and as a spell or ability effect
/// (Break Open, Ixidor). Unable to Scream and Karlov Watchdog prohibit `TurnFaceUp`; the
/// 2024-02-02 Showstopping Surprise ruling confirms a face-down creature that "can't be turned
/// face up for any reason" stays face down under an effect. "Can't transform" (Immerwolf) is
/// the next change of this family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProhibitedPermanentChange {
    TurnFaceUp,
    /// "Can't become suspected" (Airtight Alibi). A permanent that is already suspected stays so.
    BecomeSuspected,
}

/// Permanent cohort affected by a permanent-change prohibition. The target-filter form supports
/// Karlov Watchdog-style controller and turn conditions without hard-coding a second card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProhibitedPermanentScope {
    AttachedPermanent,
    Permanents(#[serde(default)] Box<ObjectFilter>),
}

/// Counter prohibitions on Tatterkite itself and the permanent enchanted by Blossombind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CounterPlacementAffected {
    #[default]
    Self_,
    AttachedPermanent,
}

/// CR 614.1a / 616: one counter-placement replacement. Every axis is read relative to the
/// ability's current controller at the proposed event, and the replacement applies at most once
/// to each event (CR 614.5). Examples by axis:
///
/// - `placer`: Vorinclex and Innkeeper's Talent replace their controller's placements ("if you
///   would put"); Halving Season and Vorinclex's second ability replace opponents'; Hardened
///   Scales replaces anyone's.
/// - `effects_only`: Doubling Season and Selesnya Loft Gardens ("if an effect would") leave paid
///   costs alone unless an earlier replacement already made the counters effect-created.
/// - `permanents` / `players`: Loading Zone (creatures, Spacecraft and Planets you control),
///   Winding Constrictor (artifacts or creatures you control, and you), Lae'zel (creatures or
///   planeswalkers you control, and you), Mowu (itself only).
/// - `counter_kind`: Hardened Scales and Corpsejack Menace modify only +1/+1 counters;
///   Optimization Annex only charge counters. `None` modifies each kind in the event.
/// - `modification`: double (Doubling Season), halve rounded down (Vorinclex) or plus one
///   (Hardened Scales).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterPlacementReplacementDef {
    /// The player performing the placement, relative to this ability's controller.
    #[serde(default)]
    pub placer: RelativePlayerSet,
    /// Only placements made by an effect (CR 614.16); costs are excluded.
    #[serde(default)]
    pub effects_only: bool,
    /// Permanent recipients, or `None` when no permanent recipient is replaced.
    #[serde(default)]
    pub permanents: Option<CounterReplacementPermanents>,
    /// Player recipients, relative to this ability's controller, or `None` for no player.
    #[serde(default)]
    pub players: Option<RelativePlayerSet>,
    /// The single counter kind this replacement reads and modifies; `None` means every kind.
    #[serde(default)]
    pub counter_kind: Option<CounterKind>,
    pub modification: CounterCountModification,
}

/// Permanent recipients of a counter-placement replacement. `filter` is matched against the
/// recipient's current characteristics, or an entering permanent's projected ones (CR 614.12).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CounterReplacementPermanents {
    /// The recipient's controller relative to this ability's controller.
    #[serde(default)]
    pub controllers: RelativePlayerSet,
    #[serde(default)]
    pub filter: PermanentEventFilter,
}

impl EnteringTriggerCause {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if matches!(self.controllers, RelativePlayerSet::TargetedPlayer { .. }) {
            return Err("caused_by_entering cannot select a targeted player".into());
        }
        self.filter.validate_entering()
    }
}

/// How a counter-placement replacement changes each modified kind's count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CounterCountModification {
    /// "twice that many": Doubling Season, Loading Zone, Corpsejack Menace.
    Double,
    /// "half that many ..., rounded down": Vorinclex, Monstrous Raider and Halving Season.
    HalveRoundedDown,
    /// "that many plus one": Hardened Scales, Winding Constrictor, Lae'zel.
    PlusOne,
}

/// How [`StaticAbilityDef::ReplaceControllerLifeGain`] changes one life gain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifeGainModification {
    /// "you gain twice that much life instead": Boon Reflection, Rhox Faithmender.
    Double,
    /// "you gain that much life plus N instead": Leyline of Hope, Heron of Hope.
    Plus(u32),
}

/// How [`StaticAbilityDef::ReplaceMill`] changes the number of cards one player mills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MillModification {
    /// "they mill twice that many cards instead": Bruvac the Grandiloquent.
    Double,
    /// "they mill that many cards plus N instead": The Water Crystal.
    Plus(u32),
}

impl CounterPlacementReplacementDef {
    /// Card-data contract: player scopes are relative sets, not targets, and the replacement
    /// must name at least one recipient domain.
    pub fn validate(&self) -> Result<(), String> {
        let targeted = |players: &RelativePlayerSet| {
            matches!(players, RelativePlayerSet::TargetedPlayer { .. })
        };
        if targeted(&self.placer)
            || self.players.as_ref().is_some_and(targeted)
            || self
                .permanents
                .as_ref()
                .is_some_and(|permanents| targeted(&permanents.controllers))
        {
            return Err("ReplaceCounterPlacement player scopes cannot select a target".into());
        }
        if self.permanents.is_none() && self.players.is_none() {
            return Err("ReplaceCounterPlacement must name permanent or player recipients".into());
        }
        if let Some(permanents) = &self.permanents {
            permanents.filter.validate()?;
        }
        Ok(())
    }

    /// Whether a counter of `kind` is read and modified by this replacement.
    pub fn modifies_kind(&self, kind: CounterKind) -> bool {
        self.counter_kind.is_none_or(|modified| modified == kind)
    }

    /// Apply the modification to one kind's proposed count.
    pub fn modified_count(&self, kind: CounterKind, count: u32) -> u32 {
        if count == 0 || !self.modifies_kind(kind) {
            return count;
        }
        match self.modification {
            CounterCountModification::Double => count.saturating_mul(2),
            CounterCountModification::HalveRoundedDown => count / 2,
            CounterCountModification::PlusOne => count.saturating_add(1),
        }
    }

    /// The replacement-order prompt's description of what this replacement does.
    pub fn summary(&self) -> String {
        let origin = if self.effects_only { "effect " } else { "" };
        let counters = match self.counter_kind {
            Some(kind) => format!("{origin}{} counters", kind.label()),
            None => format!("{origin}counters"),
        };
        let placer = match self.placer {
            RelativePlayerSet::Controller => " this player would put",
            RelativePlayerSet::Opponents => " opponents would put",
            _ => "",
        };
        match self.modification {
            CounterCountModification::Double => format!("doubles {counters}{placer}"),
            CounterCountModification::HalveRoundedDown => {
                format!("halves {counters}{placer}, rounded down")
            }
            CounterCountModification::PlusOne => match self.counter_kind {
                Some(kind) => format!("adds one {} counter", kind.label()),
                None => "adds one of each counter kind".to_owned(),
            },
        }
    }
}

/// CR 508.1c / 802.3a: count the complete declaration, or only creatures attacking
/// the source's controller as a player. Planeswalker and Battle attacks are distinct.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttackLimitAffected {
    All,
    AttackingController,
}

/// Defender scope for a per-attacker tax: Propaganda applies to its controller as a player,
/// while Onakke Oathkeeper applies to planeswalkers that controller currently controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AttackTaxDefender {
    #[default]
    ControllerPlayer,
    ControllerPlaneswalkers,
}

/// CR 614.1a / 614.6: "If [an object] would be put into a graveyard, exile it instead." The
/// replaced event never happens, so the object does not die (CR 700.4) and "dies" or
/// "put into a graveyard" abilities don't trigger. Player scopes are relative to the source's
/// current controller. When several apply to one event and one has a further consequence, the
/// object's controller (its owner outside the battlefield and stack) chooses one (CR 616.1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExileInsteadOfGraveyard {
    /// "If a card [or token] would be put into [a / an opponent's / your] graveyard from
    /// anywhere": every origin zone, keyed by the graveyard's owner. Leyline of the Void covers
    /// opponents' cards, Rest in Peace every card and token, and Dryad Militant instant and
    /// sorcery cards (`filter`, read from the object's characteristics in its current zone).
    FromAnywhere {
        graveyards: RelativePlayerSet,
        /// Tokens are not cards: only "card or token" wording includes them (CR 111.1, 108.2).
        #[serde(default, skip_serializing_if = "is_false")]
        include_tokens: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        filter: Option<ZoneCardFilter>,
    },
    /// "If a creature an opponent controls would die" (CR 700.4): a battlefield permanent
    /// matching `filter` as it last existed there. Misery's Shadow and Stone of Erech use
    /// `controller: Opponent`; Void Maw's "another creature" excludes the source.
    Dies {
        filter: Box<ObjectFilter>,
        /// CR 607.2a: the exiled cards are linked to this ability, for a later ability that names
        /// them "exiled with" the source (The Darkness Crystal).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        linked_exile_id: Option<AbilityLinkId>,
        /// "... and you gain N life", part of the same replacement (The Darkness Crystal). The
        /// source's controller gains it once for each object exiled.
        #[serde(default, skip_serializing_if = "is_zero_u32")]
        controller_gains_life: u32,
    },
    /// "If this creature would die": the source itself. Possessed Skaab, Gloomshrieker and
    /// Wildwood Escort.
    SelfDies,
}

impl ExileInsteadOfGraveyard {
    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::FromAnywhere {
                graveyards, filter, ..
            } => {
                if matches!(graveyards, RelativePlayerSet::TargetedPlayer { .. }) {
                    return Err("ExileInsteadOfGraveyard graveyards cannot select a target".into());
                }
                if let Some(filter) = filter {
                    filter.validate()?;
                }
                Ok(())
            }
            Self::Dies {
                filter,
                linked_exile_id,
                ..
            } => {
                if let Some(link) = linked_exile_id {
                    link.validate()?;
                    // CR 406.6: only a card can be "exiled with" the source and found again.
                    if !filter.all_terminal_filters_match(|leaf| leaf.token == Some(false)) {
                        return Err(
                            "a linked ExileInsteadOfGraveyard Dies filter must exclude tokens"
                                .into(),
                        );
                    }
                }
                filter.validate_target_constraints()?;
                if filter.bounds_mana_value_by_count() {
                    return Err(super::targeting::COUNTED_LIMIT_NEEDS_TARGET.into());
                }
                if !filter.all_terminal_filters_match(|leaf| {
                    matches!(leaf.kind, TargetKind::Creature | TargetKind::AnyPermanent)
                        && leaf.tapped_for_source_keyword.is_none()
                        && leaf
                            .excluded_objects
                            .iter()
                            .all(|excluded| *excluded == crate::TargetObjectExclusion::Source)
                }) {
                    return Err(
                        "ExileInsteadOfGraveyard Dies needs a permanent filter whose only source \
                         relation is excluding the source"
                            .into(),
                    );
                }
                Ok(())
            }
            Self::SelfDies => Ok(()),
        }
    }
}

/// CR 609.4: "This creature saddles Mounts and crews Vehicles as though its power were 2 greater"
/// or "... using its toughness rather than its power". Changes only what the creature contributes
/// when it is tapped to pay the cost of one of `keywords`; its power never changes, and any other
/// total-power cost (Teamwork, for example) reads its actual power.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeywordCostContribution {
    /// Dynamite Diver names both keywords; Hotshot Mechanic and Giant Ox only `Crew`.
    pub keywords: Vec<ActivatedKeyword>,
    pub contribution: KeywordCostPower,
}

/// What a creature contributes to a saddle or crew cost in place of its current power.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeywordCostPower {
    /// "as though its power were N greater" (Dynamite Diver, the Pilot tokens).
    PowerPlus(u32),
    /// "using its toughness rather than its power" (Interface Ace, Giant Ox). The creature's
    /// power is not used at all, so a power bonus on the same creature adds nothing.
    Toughness,
}

impl KeywordCostContribution {
    pub(crate) fn validate(&self) -> Result<(), String> {
        validate_distinct_keywords(&self.keywords, "ContributesToKeywordCosts")?;
        if self.contribution == KeywordCostPower::PowerPlus(0) {
            return Err("ContributesToKeywordCosts needs a positive power bonus".into());
        }
        Ok(())
    }
}

fn validate_distinct_keywords(keywords: &[ActivatedKeyword], label: &str) -> Result<(), String> {
    let mut sorted = keywords.to_vec();
    sorted.sort();
    sorted.dedup();
    if keywords.is_empty() || sorted.len() != keywords.len() {
        return Err(format!("{label} needs distinct keywords"));
    }
    Ok(())
}

/// The two mandatory draw-doubling applicability rules (CR 121, 614.11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrawReplacementCondition {
    Always,
    ExceptFirstSuccessfulDrawInOwnDrawStep,
}

/// Bounded library actions replacing a draw. These are distinct from draw instructions:
/// Abundance reveals until the selected kind; Tomorrow privately selects from its top three.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LibraryDrawReplacement {
    RevealUntilLandOrNonland,
    LookAtTopThree,
}

/// One static ability on a permanent (CR 604). Most entries generate a continuous effect while
/// its source is on the battlefield. An ability that modifies how its own object enters is the
/// CR 113.6h/614.12 exception and is inspected during the proposed entry event. Static abilities
/// do not use the stack, unlike triggered and activated abilities. Unknown variant fields are
/// rejected so a retired field, such as an inline "as long as" condition, is never dropped silently.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum StaticAbilityDef {
    /// CR 103.6a: "If this card is in your opening hand, you may begin the game with it on the
    /// battlefield." The Leyline cycle (Leyline of the Void, Leyline Axe) uses the bare form.
    /// Gemstone Caverns adds its own restriction, a luck counter and a hand exile; see
    /// [`OpeningBattlefieldEntry`]. The action is taken in the CR 103.6 window after mulligans,
    /// so this ability does nothing once the card is anywhere other than an opening hand.
    /// CR 103.6b opening-hand reveals (the Chancellor cycle) are a different action.
    BeginGameOnBattlefield(OpeningBattlefieldEntry),
    /// Ashiok, Dream Render: an opponent's spell or ability cannot cause that same opponent
    /// to search their own library. Searching another player's library is unaffected.
    OpponentsCannotCauseOwnLibrarySearch,
    /// Oath of Teferi changes the ordinary loyalty activation allowance for its controller's
    /// planeswalkers to two. Multiple sources do not accumulate. This does not represent the
    /// separate, consumable as-though permissions created by The Chain Veil.
    ControllerMayActivatePlaneswalkerLoyaltyTwicePerTurn,
    /// Teferi, Master of Time permits only its own loyalty abilities to be activated as though
    /// they had instant timing (CR 606.3). This source-bound rule differs from the player-wide
    /// emblem permission of Teferi, Temporal Archmage and Teferi's Talent.
    SourceLoyaltyAbilitiesAtInstantTiming,
    /// Carth the Lion adds one to the signed loyalty cost of each planeswalker loyalty
    /// ability its controller activates. Multiple active instances accumulate. This specialized
    /// rule combines with the printed cost before payment rather than placing a separate counter.
    ControllerPlaneswalkerLoyaltyCostsAdditionalOne,
    /// CR 119.10 / 614.5: replaces each life gain of this permanent's controller. Alhammarret's
    /// Archive, Rhox Faithmender and Boon Reflection double it; Leyline of Hope adds 1.
    ReplaceControllerLifeGain(LifeGainModification),
    /// CR 614.1a, 701.17: "If [players] would mill one or more cards, they mill ... instead."
    /// The Water Crystal adds four; Bruvac the Grandiloquent doubles.
    ReplaceMill {
        players: RelativePlayerSet,
        modification: MillModification,
    },
    /// Thought Reflection and Teferi's Ageless Insight replace individual draw events.
    DoubleControllerDraws {
        condition: DrawReplacementCondition,
    },
    /// Tekuthal, Inquiry Dominus replaces each Proliferate action its controller performs with
    /// two successive proliferations. This is a specialized action-time replacement, not a
    /// counter-placement replacement or a materialized continuous-layer effect.
    DoubleControllerProliferations,
    /// CR 121.2: each selected player's successful draws are limited per turn. Narset, Parter
    /// of Veils limits opponents; Spirit of the Labyrinth applies the same limit to all players.
    LimitDrawsPerTurn {
        players: RelativePlayerSet,
        maximum: u32,
    },
    /// Laboratory Maniac and Jace, Wielder of Mysteries replace an empty-library draw.
    WinControllerInsteadOfEmptyLibraryDraw,
    ReplaceControllerDrawWithLibraryChoice {
        kind: LibraryDrawReplacement,
    },
    /// Zur's Weirding combines a public-hand continuous effect with a global draw replacement:
    /// every player's draw is revealed and may be replaced by other players paying life.
    ZurWeirding,
    /// CR 722.3: Infirmary Healer and Elite Interceptor enter with a prepared designation.
    EntersPrepared,
    /// Hand-active replacement and exile trigger, used by Fiery Temper and Arrogant Wurm.
    Madness {
        cost: super::super::ManaCost,
    },
    /// Library of Leng: optional replacement for effect-caused discards only.
    DiscardToLibrary,
    /// CR 402.2 / 613.11: a rule that changes the selected players' maximum hand size while this
    /// static ability and its optional wrapper condition apply. Effects apply in timestamp order
    /// (CR 613.7a: the source's timestamp, even when the condition turns on later) and are checked
    /// at cleanup (CR 514.1). Reliquary Tower and Spellbook remove their controller's maximum, Anvil
    /// of Bogardan removes every player's, Twenty-Toed Toad fixes its controller's at twenty, and
    /// Winter, Misanthropic Guide computes each opponent's from its graveyard under Delirium.
    MaximumHandSize {
        players: RelativePlayerSet,
        maximum: MaximumHandSizeRule,
    },

    /// CR 113.6g / 701.6: this spell cannot be countered while it is on the stack. Countering
    /// spells and abilities can still legally target it and any optional payment still occurs.
    /// Surrak, Elusive Hunter and Abrupt Decay share this intrinsic stack-active prohibition.
    SpellCannotBeCountered,
    /// CR 113.6g / 707.10: this spell can't be copied while it is on the stack. It is still a legal
    /// target, and the rest of the copying effect still happens. Choreographed Sparks, See Double.
    SpellCannotBeCopied,
    /// CR 610.5: qualifying spells gain the selected keyword as they're put on the stack. This
    /// covers Wildsear's hand-enchantment Cascade grant and Imoti's creature-spell Cascade grant.
    GrantSpellKeyword {
        #[serde(default)]
        filter: SpellCastFilter,
        keyword: SpellKeyword,
    },
    /// Chimil, the Inner Sun and Rhythm of the Wild prevent matching spells their controller
    /// controls from being countered. Chimil and Rhythm of the Wild share this controller-scoped
    /// rule with optional stack-face filtering. The restriction is checked when the countering
    /// effect resolves, while protected spells remain legal targets.
    ControllerSpellsCannotBeCountered {
        #[serde(default)]
        spell_filter: StackSpellFilter,
    },
    /// Spider-Punk's global clause protects spells and activated/triggered abilities from
    /// countering (CR 101.2, 701.6), including Counterspell and Tidebinder's distinct mechanics.
    /// Checked at the counter attempt; protected stack objects remain legal targets.
    SpellsAndAbilitiesCannotBeCountered,
    /// CR 702.195: continuously watches this permanent's controller and irreversibly grants the
    /// enduring-story designation when three qualifying permanents are controlled.
    Storied,
    /// CR 603.2c / 603.2d: matching triggered abilities controlled by the selected players
    /// trigger additional times. The source filter is evaluated from the ability source's
    /// event-time characteristics so leaves-the-battlefield abilities retain correct LKI.
    /// Bifur, Melodic Rider doubles Dwarf abilities; Roaming Throne is the broader chosen-type
    /// precedent for this reusable trigger-instance operation. `caused_by_entering` limits it to
    /// abilities one matching permanent's entering caused to trigger: Traveling Chocobo reads a
    /// land or Bird its controller controls, Panharmonicon an artifact or creature of any player.
    AdditionalTriggeredAbilityInstances {
        controllers: RelativePlayerSet,
        #[serde(default)]
        source_filter: PermanentEventFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        caused_by_entering: Option<EnteringTriggerCause>,
        additional_count: u32,
    },
    /// CR 603.2 / 603.6a: a permanent entering that matches `entering` doesn't cause triggered
    /// abilities controlled by `ability_controllers` (relative to this static's controller) to
    /// trigger. This is applied where enters-the-battlefield triggers are created, so it covers
    /// the entrant's own abilities and every observer alike. The entrant is matched as it exists
    /// on the battlefield, after continuous effects; the post-entry battlefield supplies the
    /// active statics, so a permanent entering simultaneously with the source is also covered.
    /// Replacement effects and "as enters" choices (CR 603.6d, 614.1c) are not triggers and are
    /// unaffected, as are triggers caused by a different event in the same instruction, such as
    /// a Saga's lore counter (CR 714.2b). Torpor Orb stops creatures and Doorkeeper Thrull
    /// artifacts or creatures for all players; Elesh Norn, Mother of Machines stops every
    /// permanent for opponents' abilities.
    EnteringDoesntCauseTriggers {
        entering: PermanentEventFilter,
        #[serde(default)]
        ability_controllers: RelativePlayerSet,
    },
    /// CR 122: a prohibition, not a replacement; existing counters are unaffected.
    ProhibitCounters {
        #[serde(default)]
        affected: CounterPlacementAffected,
    },
    /// CR 614.1a / 616: replace a proposed counter placement. One closed vocabulary covers the
    /// counter replacements printed across the corpus; see [`CounterPlacementReplacementDef`].
    ReplaceCounterPlacement(CounterPlacementReplacementDef),
    /// CR 614.1a / 614.6: exile an object instead of putting it into a graveyard. Applied where
    /// every zone change is prepared, before departure facts are captured; see
    /// [`ExileInsteadOfGraveyard`].
    ExileInsteadOfGraveyard(ExileInsteadOfGraveyard),
    /// CR 609.4 / 702.122a / 702.171a: this creature pays saddle or crew costs with something
    /// other than its power; see [`KeywordCostContribution`]. Read wherever such a payment is
    /// offered, validated or committed; it is not a layer effect.
    ContributesToKeywordCosts(KeywordCostContribution),
    /// CR 614.1a / 616.1: twice as many tokens are created under this permanent's controller.
    /// Covers both printed templates: "if an effect would create" (Doubling Season, Parallel
    /// Lives) and "if one or more tokens would be created" (Elspeth, Storm Slayer, Bard, King of
    /// Dale). They differ only for tokens created to pay a cost (CR 614.16), and no supported cost
    /// creates tokens. A cost that does must bring the "effect only" scope with it, as
    /// [`CounterPlacementReplacementDef::effects_only`] does for counters.
    DoubleTokensCreatedUnderYourControl,
    /// CR 106.12: modify mana from a permanent tapped to activate a mana ability. The multiplier
    /// covers Mana Reflection and Nyxbloom Ancient's corresponding two- and three-fold effects.
    MultiplyManaFromTappedPermanents {
        multiplier: u32,
    },
    /// CR 119.7 / 614.17: selected players cannot gain life while this ability is active.
    /// Giant Cindermaw and Rampaging Ferocidon affect all players. This is a prohibition,
    /// not damage prevention or a replacement effect, and is queried at each attempted gain.
    ProhibitLifeGain {
        players: RelativePlayerSet,
    },
    /// CR 101.2 / 601.3: selected players can't cast matching spells while this ability applies.
    /// "During your turn" is the wrapper condition `ActivePlayer(players: Controller)`. Queried
    /// whenever a cast is offered or begun, never materialized as a layer effect.
    ProhibitSpellCasts(SpellCastProhibition),
    /// CR 614.12 / 707.5: as this permanent enters, its controller may replace its copiable
    /// values with those of a live battlefield permanent matching `filter`. This is a selection,
    /// not a target; Clone and Stunt Double therefore ignore hexproof and shroud.
    EntersAsCopy {
        #[serde(default = "ObjectFilter::default_creature")]
        filter: ObjectFilter,
        /// CR 707.9b: types the copy has "in addition to its other types" are part of its
        /// copiable values, rather than an independent layer-4 type-changing effect. Phyrexian
        /// Metamorph is also an Artifact; Visage Bandit is also a Shapeshifter Rogue.
        #[serde(default, skip_serializing_if = "TypeLineAddition::is_empty")]
        add_types: TypeLineAddition,
    },
    /// CR 614.12 / 707.9a: Cursed Mirror's specialized entry copy effect. The selected
    /// creature's copiable values gain haste, and this copy effect expires during cleanup.
    EntersAsCopyWithHasteUntilEndOfTurn {
        #[serde(default = "ObjectFilter::default_creature")]
        filter: ObjectFilter,
    },
    /// Duplicant's static ability derives its creature subtypes and power/toughness from the
    /// exact creature card exiled by its paired optional enters trigger. The dedicated form keeps
    /// that linked Exile-zone characteristic relationship explicit and generation-bound.
    DuplicantImprint {
        producer_ability_id: AbilityId,
        linked_exile_id: AbilityLinkId,
    },
    /// CR 614.12 / 305.6-305.7: choose one basic land type as this land enters, then offer the
    /// linked optional cost. The type choice and cost are one replacement-effect application;
    /// no unrelated replacement effect may be interposed between them.
    EntersWithChosenBasicLandType {
        untapped_cost: EntryCost,
    },
    /// CR 614.12 / 607.2d: "As this permanent enters, choose a [quality]." The choice is made
    /// before the entry commits and belongs to this exact ability occurrence and incarnation.
    /// Every other printed ability of the face that names `link_id` reads it.
    AsEntersChoose {
        quality: super::LinkedChoiceQuality,
        link_id: AbilityLinkId,
    },
    /// CR 702.150a: Vraska, Betrayal's Sting and Nissa, Ascended Animist share this entry ability.
    /// The number of Phyrexian symbols paid with life comes from committed cast history, not an
    /// authored parameter.
    Compleated,
    /// CR 614.1d: modify a proposed battlefield-entry event rather than tapping the permanent
    /// after it enters. Intrinsic examples include Diregraf Ghoul and the gainland cycle;
    /// `Permanents` is the global Orb of Dreams form.
    EntersTapped {
        affected: EntersTappedAffected,
        #[serde(default)]
        condition: Option<GameCondition>,
        /// When present, paying this cost prevents this replacement from setting the entrant's
        /// tapped flag. It does not clear a tapped flag set by another replacement effect.
        #[serde(default)]
        unless_cost: Option<EntryCost>,
    },
    /// CR 614.1c / 122.6: modify the proposed battlefield-entry event so this permanent starts
    /// with `amount` counters of `counter`. `Amount` keeps fixed, X, conditional, and counted
    /// values on the same numeric vocabulary used by resolving effects. Endless One, Squad
    /// Captain, and Bloodcrazed Paladin exercise three distinct amount sources.
    ///
    /// `also` lists the further counters one ability places ("two +1/+1 counters and a lifelink
    /// counter": Dust Animus, Voidpouncer), so the whole placement stays one replacement effect.
    EntersWithCounters {
        #[serde(default)]
        affected: EntersWithCountersAffected,
        counter: CounterKind,
        amount: Amount,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        also: Vec<EntryCounters>,
        /// For permanent spells such as Gnarlid Colony, apply the intrinsic replacement only
        /// when the linked cast-cost option was selected.
        #[serde(default)]
        cast_cost_condition: Option<CastCostReceiptCondition>,
    },
    /// CR 614.1e / 708.11: "As this permanent is turned face up, put counters on it." The counters
    /// are placed as part of turning face up, before anything can see or respond to the face-up
    /// permanent, whether the special action or an effect turned it up. `amount` is read once the
    /// permanent is face up. Bubble Smuggler puts four; Crowd-Control Warden counts your other
    /// creatures and pairs this with [`Self::EntersWithCounters`] for "as this enters or is
    /// turned face up".
    TurnedFaceUpWithCounters {
        counter: CounterKind,
        amount: Amount,
    },
    /// CR 615: a prevention effect generated continuously while this permanent is on the
    /// battlefield. Anti-Venom protects itself and counts attempted damage; Vigor protects other
    /// creatures its controller controls and counts damage actually prevented. `damage` limits
    /// the effect to combat or noncombat damage (Diamond Weapon, Tajic); omitted means any.
    /// `direction` says whether damage dealt to, by, or to and by the subject is prevented
    /// (default to). `dealt_by` narrows a "dealt to" effect to particular sources.
    PreventDamage {
        subject: DamagePreventionSubject,
        amount: StaticDamagePreventionAmount,
        #[serde(default)]
        damage: DamageClass,
        #[serde(default, skip_serializing_if = "is_default_prevention_direction")]
        direction: DamagePreventionDirection,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dealt_by: Option<PreventedDamageSourceFilter>,
        #[serde(default)]
        additional_effect: Option<DamagePreventionAdditionalEffect>,
    },
    /// CR 614.1a / 614.5: replace the amount one source would deal to one recipient. It applies
    /// once to each such event, after any division of the damage (CR 601.2d, 510.1c), and the
    /// affected player orders it with other replacement and prevention effects (CR 616.1). Damage
    /// already reduced to 0 is no event to replace. Furnace of Rath and Gratuitous Violence
    /// double; Far Fortune, End Boss adds 1.
    ModifyDamage {
        sources: DamageSourceScope,
        #[serde(default)]
        recipients: DamageRecipientScope,
        modification: DamageModification,
    },
    /// CR 601.2f / 602.2b: one generic cost increase is applied once for this static ability if
    /// an affected opponent's spell or activated ability targets at least one protected subject.
    /// Boreal Elemental and Kopala exercise source-only and creature-cohort protection.
    TargetingCostIncrease {
        protected: TargetingCostProtected,
        actors: RelativePlayerSet,
        actions: TargetingCostAction,
        amount: u32,
    },
    /// CR 118.7 / 602.2b: activated abilities of matching permanents cost `amount` generic mana
    /// less to activate, whoever activates them. "This effect can't reduce the mana in that cost
    /// to less than one mana" is part of every printed use (Forensic Gadgeteer's artifacts you
    /// control, Training Grounds' and Heartstone's creatures).
    ActivatedAbilityGenericReduction {
        filter: crate::BattlefieldPermanentFilter,
        amount: u32,
    },
    /// CR 118.9 / 702.6: the controller may pay `cost` rather than the equip cost of the first
    /// equip ability they activate each turn. The engine offers it beside the printed cost, so
    /// choosing it stays optional. Kíli the Resourceful needs an enduring story; Forge Anew works
    /// only during its controller's turns. Both are the wrapper condition.
    ControllerFirstEquipAlternativeCost {
        cost: ManaCost,
    },
    /// CR 601.2f: spells cast by the selected players receive a fixed generic reduction while
    /// this permanent remains on the battlefield. Mocking Sprite filters by spell type;
    /// Ballyrush Banneret and Dragonlord's Servant filter by subtype; Highspire Bell-Ringer
    /// additionally gates the reduction on committed turn history. `cast_from` limits it to spells
    /// cast from the listed zones (Doc Aurlock, Patrician Geist); empty means any zone.
    SpellGenericReduction {
        casters: RelativePlayerSet,
        #[serde(default)]
        spell_filter: Option<SpellCostFilter>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        cast_from: Vec<SpellCastOrigin>,
        amount: Amount,
    },
    /// CR 118.7c: matching spells cost these typed mana symbols less. Each reduces mana of its own
    /// type in the cost first, then generic mana. Specialised: Aang, Master of Elements is the only
    /// permanent whose reduction for other spells carries over to generic mana. Edgewalker and
    /// Ragemonger reduce "only the amount of colored mana", which this doesn't express.
    SpellManaReduction {
        casters: RelativePlayerSet,
        #[serde(default)]
        spell_filter: Option<SpellCostFilter>,
        mana: ManaCost,
    },
    /// CR 116.2 / 118.7: one kind of special action costs this permanent's controller less generic
    /// mana. Doc Aurlock reduces plotting a card from hand; Inquisitive Glimmer reduces unlocking a door.
    SpecialActionGenericReduction {
        action: SpecialActionManaPurpose,
        amount: u32,
    },
    /// Forbid a permanent change (see [`ProhibitedPermanentChange`]) for a dynamically
    /// evaluated permanent scope. Unable to Scream uses `AttachedPermanent`; Karlov Watchdog uses
    /// a controller-filtered scope plus an active-player wrapper condition.
    ProhibitPermanentChange {
        change: ProhibitedPermanentChange,
        affected: ProhibitedPermanentScope,
    },
    /// CR 602.5: while this Aura is attached to a permanent, players can't begin to activate
    /// abilities of that permanent. The abilities remain present; Stuck in Summoner's
    /// Sanctum and Petrify use this rule prohibition, which is distinct from layer-6 ability loss.
    ProhibitActivatedAbilitiesOfAttachedPermanent,
    /// CR 613.4 layer 7c: every creature matching `filter` gets +`delta_power`/+`delta_toughness`
    /// (negative values for a debuff anthem). Anthems (Glorious Anthem) and lords (Crusade, Bad Moon).
    AnthemPt {
        #[serde(default)]
        filter: CreatureScopeFilter,
        /// Optional public condition, reevaluated with the modifier in layer 7c. Supports
        /// turn-sensitive anthems such as Glory of Warfare and Street Riot.
        #[serde(default)]
        condition: Option<GameCondition>,
        delta_power: i32,
        delta_toughness: i32,
        /// "... for each" and "+X/+0, where X is": the deltas apply once per element of this
        /// public count, reevaluated in layer 7c for the source's current controller. Omitted
        /// means once. Cid, Timeless Artificer counts Artificers; Samut, the Driving Force uses
        /// its controller's speed. [`Self::CountScaledSelfPt`] is the source-only counterpart.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<super::CountExpression>,
    },
    /// Continuous modifiers supplied to the permanent currently attached to this Aura or
    /// Equipment. Type additions apply in layer 4, keywords in layer 6, P/T changes in layer 7c,
    /// and combat prohibitions as rule restrictions. The dynamic attachment scope moves every
    /// modifier together when an Equipment is re-equipped. Dub, Holy Strength/Oakenform,
    /// Flight/Swiftfoot Boots, and Pacifism.
    AttachedModifier {
        /// Optional public game-state predicate for the attached object's characteristic
        /// modifiers. Quick-Draw Katana uses the Equipment controller's active turn.
        #[serde(default)]
        condition: Option<GameCondition>,
        #[serde(default)]
        add_types: TypeLineAddition,
        /// CR 205.1a: replace all card types and subtypes while preserving supertypes.
        #[serde(default)]
        set_types: Option<Box<TypeLineReplacement>>,
        /// CR 205.1a: remove only the Planeswalker card type while retaining other card types.
        #[serde(default, skip_serializing_if = "is_false")]
        remove_planeswalker: bool,
        /// CR 612.8: replace every name the attached object has.
        #[serde(default)]
        set_name: Option<String>,
        /// CR 613 layer 5: replace every color. `Some([])` means colorless.
        #[serde(default)]
        set_colors: Option<Vec<Color>>,
        #[serde(default)]
        delta_power: i32,
        #[serde(default)]
        delta_toughness: i32,
        /// CR 613.4c: the attached object gets `power_per_match`/`toughness_per_match` for each
        /// element of a dependency-free public count (graveyard cards, battlefield permanents).
        /// Avatar Destiny and Song of Stupefaction use the attached-scope counterpart of
        /// [`Self::CountScaledSelfPt`].
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count: Option<super::CountExpression>,
        #[serde(default, skip_serializing_if = "is_zero_i32")]
        power_per_match: i32,
        #[serde(default, skip_serializing_if = "is_zero_i32")]
        toughness_per_match: i32,
        #[serde(default)]
        set_power: Option<u32>,
        #[serde(default)]
        set_toughness: Option<u32>,
        #[serde(default)]
        remove_all_abilities: bool,
        /// CR 613.1f: "loses [keyword]". Later grants and later keyword counters still apply
        /// (CR 613.7). Starforged Sword and Grounded remove flying.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        remove_keywords: Vec<Keyword>,
        #[serde(default)]
        keywords: Vec<Keyword>,
        /// CR 702.16 / 613.1f: attached protection for Sword of War and Peace and
        /// Shield of Duty and Reason; moves with the same attachment scope as P/T.
        #[serde(default)]
        protections: Box<[super::ProtectionQuality]>,
        /// Triggered abilities the attached permanent has while this static ability applies.
        /// Infernal Scarring and similar Auras use the enchanted permanent's controller and
        /// last-known identity when the granted ability triggers.
        #[serde(default)]
        triggered_abilities: Vec<TriggeredAbilityDef>,
        /// Activated abilities the attached permanent has while this static ability applies.
        /// Gift of Paradise and Hermetic Study exercise mana and targeted nonmana abilities.
        #[serde(default)]
        activated_abilities: Vec<ActivatedAbilityDef>,
        /// Combat restrictions contributed to the attached permanent. Meltstrider's Resolve
        /// supplies a maximum blocker count; Pacifism-style Auras use the attack/block flags.
        #[serde(default)]
        restriction: super::CombatRestriction,
        /// The attached permanent does not untap during its controller's untap step. Other
        /// untap effects remain legal.
        #[serde(default)]
        doesnt_untap_during_untap_step: bool,
        /// Blossombind / Frozen in Ice: prohibits every untap event, not just the turn action.
        #[serde(default)]
        cant_untap: bool,
    },
    /// CR 508.1c / 509.1b: cumulative combat restrictions, optionally conditioned on live state.
    /// Vampire Soulcaller prohibits blocking; Argothian Sprite filters blockers; Rampaging
    /// Ceratops constrains their number; Nightwhorl Hermit checks its controller's graveyard.
    SelfCombatRestriction {
        #[serde(default)]
        restriction: super::CombatRestriction,
        #[serde(default)]
        condition: Option<GameCondition>,
    },
    /// CR 509.1b / 611.3: every creature in a dynamically reevaluated scope receives the
    /// cumulative combat restriction while this source remains on the battlefield. Michelangelo,
    /// Mutant BFF uses an any-counter scope with a maximum blocker count; Herald of Secret
    /// Streams uses a named-counter scope with an absolute blocking prohibition.
    CreatureScopeCombatRestriction {
        #[serde(default)]
        filter: CreatureScopeFilter,
        #[serde(default)]
        restriction: super::CombatRestriction,
    },
    /// Crawlspace caps attacks on its controller; Silent Arbiter's attacker clause
    /// caps the complete declaration. Duplicate restrictions combine by minimum.
    LimitAttackers {
        maximum: u32,
        affected: AttackLimitAffected,
    },
    /// CR 508.1h: the attacking player pays this mana cost for each creature assigned to the
    /// indicated defender. Propaganda taxes its controller as a player; Onakke Oathkeeper taxes
    /// planeswalkers that controller controls. Non-planeswalker Battles are not included. Dáin,
    /// Lord of the Iron Hills gates it with the wrapper condition.
    AttackTax {
        generic_per_attacker: u32,
        #[serde(default)]
        defender: AttackTaxDefender,
    },
    /// CR 502.3: this permanent untaps during every other player's untap step, at the same
    /// turn-based boundary as that player's permanents. Bender's Waterskin supplies the printed
    /// use, while Clone/Phyrexian Metamorph-style copy effects preserve it through copiable
    /// values; layer-6 ability removal suppresses either form.
    UntapsDuringOtherPlayersUntapSteps,
    /// Unwinding Clock untaps controlled artifacts; Seedborn Muse untaps every controlled
    /// permanent. These are mandatory parts of each other player's simultaneous untap action.
    UntapControlledPermanentsDuringOtherPlayersUntapSteps {
        /// Empty selects all permanents; otherwise any listed current card type matches.
        #[serde(default)]
        permanent_types: Vec<PermanentTypeFilter>,
    },
    /// CR 502.3: this permanent never untaps during its controller's untap step; other untap
    /// effects, including paying its own `{Q}` cost, still untap it. Farmstead Gleaner is the
    /// first consumer; the conditional form below covers "unless" exceptions.
    SelfDoesntUntapDuringUntapStep,
    /// CR 502.3: exclude this permanent from the ordinary untap-step action while `condition`
    /// is false. Bombur, Gentle Dreamer and Deep-Slumber Titan exercise conditional exceptions
    /// to the same turn-based untap restriction.
    SelfDoesntUntapDuringUntapStepUnless {
        condition: GameCondition,
    },
    /// CR 613.1b: the controller of this Aura controls the permanent it is attached to.
    /// Mind Control and Confiscate share this source-relative layer-2 ability.
    ControlsAttached,
    /// CR 613 layer 6: every creature matching `filter` gains `keyword` while the source is on the
    /// battlefield. Covers lords (Goblin Chieftain, Captain of the Watch) and keyword-granting
    /// enchantments. Pairs with `AnthemPt` on the same card for combined "+1/+1 and haste" effects.
    AnthemKeyword {
        #[serde(default)]
        filter: CreatureScopeFilter,
        /// Optional public condition, reevaluated with the modifier in layer 6. Supports
        /// turn-sensitive grants such as Inspiring Paladin and Bayek of Siwa.
        #[serde(default)]
        condition: Option<GameCondition>,
        keyword: Keyword,
    },
    /// CR 611.3 / 613.1f: a live static keyword grant to permanent scopes. Darksteel Forge
    /// grants indestructible to artifacts; Avacyn grants it to other permanents you control.
    /// Filters read earlier-layer characteristics and supported physical facts, never keywords/P/T.
    GrantKeywordToPermanents {
        filter: ObjectFilter,
        keyword: Keyword,
    },
    /// CR 305.6 / 613.1d: Yavimaya adds Forest to all lands; Urborg adds Swamp.
    /// The evolving permanent scope includes the source unless explicitly excluded by filter.
    AddTypesToPermanents {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "TypeLineAddition::is_empty")]
        addition: TypeLineAddition,
        /// CR 607.2d: also the creature type chosen by this source's linked
        /// [`Self::AsEntersChoose`] ability (Leyline of Transformation, Arcane Adaptation).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        chosen_creature_type: Option<AbilityLinkId>,
        /// "The same is true for creature spells you control and creature cards you own that aren't
        /// on the battlefield." `filter` describes only the permanents. Adds creature types only:
        /// Leyline of Transformation a chosen one, Roshan, Hidden Magister a printed one.
        #[serde(default, skip_serializing_if = "is_false")]
        also_spells_and_owned_cards: bool,
    },
    /// CR 105.3 / 613.1e: matching permanents are exactly `colors`, replacing their other colors.
    /// Leyline of the Guildpact makes nonland permanents its controller controls all five colors,
    /// Darkest Hour makes all creatures black, and Thran Lens (an empty list) makes all
    /// permanents colorless. The evolving scope reads layers before color, as for type grants.
    SetColorsOfPermanents {
        filter: ObjectFilter,
        colors: Vec<Color>,
    },
    /// CR 613.4b: matching permanents have these base values, set in layer 7b. With no `power`
    /// they keep their base power: Maha, Its Feathers Night gives opponents' creatures base
    /// toughness 1, while Godhead of Awe and Harmonious Archon set both values. The scope reads
    /// finished layer 6. An effect that also adds types is [`Self::PermanentTransformation`].
    SetBasePowerToughnessOfPermanents {
        filter: ObjectFilter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        power: Option<i64>,
        toughness: i64,
    },
    /// CR 105.2 / 613.1e: Mycosynth Lattice makes cards in the game, spells, and permanents
    /// colorless. This exact unconditional scope is separate from its type and spending abilities.
    AllCardsSpellsAndPermanentsAreColorless,
    /// CR 609.4b: Mycosynth Lattice lets every player spend mana as though it were mana of
    /// any color. This does not change the actual mana, true colorless costs, or restrictions.
    AllPlayersMaySpendManaAsThoughAnyColor,
    /// CR 609.4b: this permanent's controller may spend mana of any type to cast matching spells,
    /// from any zone, so `{C}` in their costs is covered too. Vizier of the Menagerie names
    /// creature spells. Costs other than casting a matching spell keep their own requirements.
    ControllerMaySpendManaAsThoughAnyTypeOnSpells {
        spell_filter: SpellCostFilter,
    },
    /// CR 113.6b / 611.3 / 613.1f: while this card is in its owner's graveyard,
    /// their creatures gain the keyword if they control a land of the required subtype.
    /// Anger (Mountain/haste), Brawn (Forest/trample), and Wonder (Island/flying)
    /// share this zone-specific static ability and its graveyard-entry timestamp.
    GraveyardAnthemKeyword {
        required_land_type: BasicLandType,
        keyword: Keyword,
    },
    /// CR 113.10 / 613.1f: live earlier-layer permanent characteristics select recipients.
    /// Chromatic Lantern grants land mana abilities; Cryptolith Rite grants creature mana
    /// abilities. Each child retains this static parent's definition and source incarnation.
    GrantActivatedAbilityToPermanents {
        filter: ObjectFilter,
        activated_abilities: Vec<ActivatedAbilityDef>,
    },
    /// CR 113.10 / 613.1f: this permanent has every activated ability of the matching cards in the
    /// graveyards of `players`. Thranduil, the Elvenking reads Elf cards in its controller's
    /// graveyard; Necrotic Ooze reads creature cards in all graveyards. Each ability works as if
    /// printed on this permanent, so its source is this permanent. One that functions only in a
    /// hand or graveyard (cycling) does nothing here (CR 113.6).
    HasActivatedAbilitiesOfGraveyardCards {
        players: RelativePlayerSet,
        filter: ZoneCardFilter,
    },
    /// CR 113.10 / 613.1f: permanents matching `filter` have the listed triggered abilities
    /// while this static ability and its optional condition apply. Thorin Oakenshield grants
    /// ward to artifacts and creatures; Infernal Scarring supplies the attached-object version
    /// of the same triggered-ability grant.
    GrantTriggeredAbilityToPermanents {
        filter: ObjectFilter,
        #[serde(default)]
        condition: Option<GameCondition>,
        triggered_abilities: Vec<TriggeredAbilityDef>,
    },
    /// One static ability that changes matching permanents in several layers: Bello, Bard of the
    /// Brambles on its controller's turn, and Ygra, Eater of All ("Other creatures are Food
    /// artifacts ... and have ..."). One origin and recipient set spans layer 4, layer 6, and
    /// layer 7b (CR 613.6); independent AddTypes, keyword, ability, and P/T statics would not
    /// preserve that shared start boundary when later layer-4 effects change recipient
    /// eligibility or the source loses abilities.
    PermanentTransformation {
        filter: ObjectFilter,
        #[serde(default)]
        condition: Option<GameCondition>,
        add_types: TypeLineAddition,
        #[serde(default)]
        base_power: Option<i64>,
        #[serde(default)]
        base_toughness: Option<i64>,
        #[serde(default)]
        keywords: Vec<Keyword>,
        #[serde(default)]
        activated_abilities: Vec<ActivatedAbilityDef>,
        #[serde(default)]
        triggered_abilities: Vec<TriggeredAbilityDef>,
    },
    /// A self-scoped static effect whose condition is continuously reevaluated. Characteristic
    /// changes apply in their normal layers; the defender exception changes only attack legality.
    /// Daggersail Aeronaut and Gearsmith Guardian exercise modifiers, while Wurmwall Sweeper and
    /// Tapestry Warden exercise threshold types, base P/T, keywords, and granted abilities.
    ConditionalSelfModifier {
        condition: GameCondition,
        /// CR 205.1a: Nylea and Purphoros lose only Creature below their devotion threshold.
        /// Unrelated card types remain; creature subtypes remain only when Kindred remains.
        #[serde(default, skip_serializing_if = "is_false")]
        remove_creature: bool,
        /// CR 205.1a: replace the ordinary type line while the condition holds. Kaito and
        /// Gideon Blackblade use this instead of layering an additive Creature type over their
        /// planeswalker type.
        #[serde(default)]
        set_types: Option<TypeLineReplacement>,
        /// CR 721.2a: some threshold abilities add a card type while their condition holds.
        #[serde(default)]
        add_types: TypeLineAddition,
        /// CR 721.2a: threshold P/T is a layer-7b base characteristic, not a modifier.
        #[serde(default)]
        base_power: Option<i64>,
        #[serde(default)]
        base_toughness: Option<i64>,
        #[serde(default)]
        delta_power: i32,
        #[serde(default)]
        delta_toughness: i32,
        #[serde(default)]
        keywords: Vec<Keyword>,
        /// Activated abilities granted while `condition` holds. Tapestry Warden is the Station
        /// characteristic-replacement example; this field also supports non-Station grants.
        #[serde(default)]
        activated_abilities: Vec<ActivatedAbilityDef>,
        /// Triggered abilities granted while `condition` holds. This uses the same continuous
        /// grant path as copy and attachment effects, so attack-trigger collection sees the live
        /// ability set without card-specific logic.
        #[serde(default)]
        triggered_abilities: Vec<TriggeredAbilityDef>,
        #[serde(default)]
        can_attack_as_though_without_defender: bool,
    },
    /// CR 613 layer 7c: this permanent gets a signed amount for each element of a dependency-free
    /// public count. Battlefield counts use pre-layer-7 characteristics, current keywords included;
    /// graveyard card counts read derived graveyard characteristics, including CDA-defined power
    /// (Carrion Grub; CR 604.3).
    CountScaledSelfPt {
        count: super::CountExpression,
        power_per_match: i32,
        toughness_per_match: i32,
    },
    /// CR 305.2: controller may play `count` additional lands on each of their turns while this
    /// permanent is on the battlefield. Exploration, Oracle of Mul Daya. The one-turn form
    /// created by a resolving spell or ability is `SpellEffectKind::ExtraLandPlaysThisTurn`.
    ExtraLandPlays {
        count: u32,
    },
    /// CR 305.1 / 601.3b: what this permanent's controller may play from their own graveyard.
    /// Crucible of Worlds and Hades, Sorcerer of Eld differ only in these fields; "during your
    /// turn" is the wrapper condition.
    GraveyardPlayPermission(GraveyardPlayPermission),
    /// CR 601.3b / 607.2a: this permanent's controller may cast the cards its linked ability exiled,
    /// whoever owns them. "During your turn" is the wrapper condition. Azula, Cunning Usurper adds
    /// flash timing and mana of any type; Rona, Disciple of Gix has neither.
    LinkedExileCastPermission(LinkedExileCastPermission),
    /// CR 611.3a / 702.1b: every card in the controller's graveyard matching `filter` has the
    /// keyword while this ability applies. Iroh, Grand Lotus grants flashback during your turn
    /// through the wrapper condition; Green Goblin grants mayhem to nonland cards.
    GrantGraveyardKeyword {
        filter: ZoneCardFilter,
        keyword: super::GraveyardKeyword,
        cost: super::GraveyardKeywordCost,
    },
    /// CR 601.3b: "You may cast this card from your graveyard", for its mana cost and at its
    /// ordinary timing. It functions only in its owner's graveyard, where the owner is "you"
    /// (Lightwheel Enhancements, under its max speed wrapper condition). The spell keeps every
    /// ordinary stack exit: nothing exiles it.
    MayCastSelfFromGraveyard,
    /// CR 113.6e / 601.3d: "You may cast this spell as though it had flash", usually under a
    /// wrapper condition (Serpent of the Pass: three Lesson cards in your graveyard).
    /// It functions in every zone the card can be cast from and is read from the face being cast,
    /// so a face-down spell doesn't have it. A permission bought with a cost is
    /// `CardFace::instant_speed_cast_cost` instead.
    MayCastSelfAsThoughFlash,
    /// CR 601.3b / 609.4: this permanent's controller may cast spells of `spell_type` (`None` is
    /// any spell), from any zone, as though they had flash. High Fae Trickster has it always,
    /// Captain Mar-Vell, Space-Born under a wrapper condition; Shimmer Myr names artifact spells.
    /// It changes only when a spell may be cast: the spell doesn't gain flash, and lands,
    /// "activate only as a sorcery" abilities, and permissions with their own timing (plot,
    /// CR 702.170d) are unaffected.
    ControllerMayCastSpellsAsThoughFlash {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spell_type: Option<CardTypeFilter>,
    },
    /// As Foretold's live Time-counter threshold and once-per-turn alternative base cost.
    /// Specialized: grants no origin/timing permission and shares usage across controllers.
    AsForetoldAlternativeCost,
    /// CR 118.9: this permanent's controller may pay `cost` rather than the mana cost of a spell
    /// they cast that matches `spell_filter` (`None` is any spell). It grants no zone or timing
    /// permission, and additional costs still apply. Leyline of Mutation and Fist of Suns apply to
    /// every spell, Rooftop Storm to Zombie creature spells.
    ControllerSpellAlternativeCost {
        cost: ManaCost,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spell_filter: Option<SpellCostFilter>,
    },
    /// CR 401.5 / 601: what this permanent's controller may do with the top card of their library.
    /// Case of the Locked Hothouse and Vizier of the Menagerie differ only in these fields.
    LibraryTopPermission(LibraryTopPermission),
}

impl StaticAbilityDef {
    /// The whole activated and triggered abilities this static ability grants to permanents.
    pub fn granted_abilities(&self) -> (&[ActivatedAbilityDef], &[TriggeredAbilityDef]) {
        match self {
            Self::AttachedModifier {
                activated_abilities,
                triggered_abilities,
                ..
            }
            | Self::ConditionalSelfModifier {
                activated_abilities,
                triggered_abilities,
                ..
            }
            | Self::PermanentTransformation {
                activated_abilities,
                triggered_abilities,
                ..
            } => (activated_abilities, triggered_abilities),
            Self::GrantActivatedAbilityToPermanents {
                activated_abilities,
                ..
            } => (activated_abilities, &[]),
            Self::GrantTriggeredAbilityToPermanents {
                triggered_abilities,
                ..
            } => (&[], triggered_abilities),
            _ => (&[], &[]),
        }
    }
}

/// The permissions one static ability gives for the top card of its controller's library.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LibraryTopPermission {
    /// CR 401.5: look at that card any time.
    #[serde(default, skip_serializing_if = "is_false")]
    pub look_at_top: bool,
    /// Cast a spell matching this filter from there. It reads the spell as it would be cast
    /// (CR 601.3e): the chosen face, a prototyped or face-down one, with {X} at its chosen value.
    /// An empty filter is any spell (The Lunar Whale).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_filter: Option<ZoneCardFilter>,
    /// "Once each turn, you may cast": each source object has its own use (Assemble the Players,
    /// Johann, Apprentice Sorcerer).
    #[serde(default, skip_serializing_if = "is_false")]
    pub once_each_turn: bool,
    /// "If you cast a creature spell this way, that creature enters with" these additional
    /// counters (Mikey & Don, Party Planners). It follows the spell, not this permanent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creature_spells_enter_with: Option<(CounterKind, u32)>,
    /// Play a land from there, counted and timed as any land play.
    #[serde(default, skip_serializing_if = "is_false")]
    pub play_lands: bool,
    /// CR 702.170f: a nonland top card has plot, its plot cost equal to its mana cost, and may be
    /// plotted from there, also for a plot cost of its own (Fblthp, Lost on the Range).
    #[serde(default, skip_serializing_if = "is_false")]
    pub plot_nonland_cards: bool,
}

impl LibraryTopPermission {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let Self {
            look_at_top,
            cast_filter,
            once_each_turn,
            creature_spells_enter_with,
            play_lands,
            plot_nonland_cards,
        } = self;
        if !look_at_top && cast_filter.is_none() && !play_lands && !plot_nonland_cards {
            return Err("library-top permission must grant at least one action".into());
        }
        if cast_filter.is_none() && (*once_each_turn || creature_spells_enter_with.is_some()) {
            return Err("a library-top cast limit or rider requires a cast_filter".into());
        }
        if *once_each_turn && (*play_lands || *plot_nonland_cards) {
            return Err("once_each_turn limits only library-top casts".into());
        }
        if let Some((counter, count)) = creature_spells_enter_with {
            counter.validate()?;
            if *count == 0 {
                return Err("creature_spells_enter_with needs a positive count".into());
            }
        }
        validate_cast_filter(cast_filter.as_ref())
    }
}

/// The cards one static ability lets its controller play from their graveyard. Costs, timing and the
/// land limit are the ordinary ones, and nothing here exiles the spell afterwards.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraveyardPlayPermission {
    /// Cast a spell matching this filter from there. It reads the spell as it would be cast
    /// (CR 601.3e), like [`LibraryTopPermission::cast_filter`]. An empty filter is any spell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cast_filter: Option<ZoneCardFilter>,
    /// Play a land from there, counted and timed as any land play. "Play cards" is this and an
    /// empty `cast_filter`.
    #[serde(default, skip_serializing_if = "is_false")]
    pub play_lands: bool,
}

impl GraveyardPlayPermission {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let Self {
            cast_filter,
            play_lands,
        } = self;
        if cast_filter.is_none() && !play_lands {
            return Err("graveyard permission must allow lands or spells".into());
        }
        validate_cast_filter(cast_filter.as_ref())
    }
}

/// The cards exiled with a permanent that one static ability lets its controller cast. Costs are the
/// ordinary ones, and nothing here lets a land be played.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedExileCastPermission {
    pub producer_ability_id: crate::AbilityId,
    pub linked_exile_id: crate::AbilityLinkId,
    /// "You may cast them as though they had flash."
    #[serde(default, skip_serializing_if = "is_false")]
    pub as_though_flash: bool,
    /// CR 609.4b: "Mana of any type can be spent to cast those spells."
    #[serde(default, skip_serializing_if = "super::ManaSpendPermission::is_none")]
    pub mana: super::ManaSpendPermission,
}

impl LinkedExileCastPermission {
    pub(crate) fn validate(&self) -> Result<(), String> {
        self.producer_ability_id.validate()?;
        self.linked_exile_id.validate()
    }
}

/// A casting permission's filter: the empty one accepts any spell.
fn validate_cast_filter(filter: Option<&ZoneCardFilter>) -> Result<(), String> {
    filter
        .filter(|filter| **filter != ZoneCardFilter::default())
        .map_or(Ok(()), ZoneCardFilter::validate)
}

/// The entering permanent that must have caused a triggered ability to trigger
/// ([`StaticAbilityDef::AdditionalTriggeredAbilityInstances`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnteringTriggerCause {
    /// Who must control the entering permanent, relative to the static ability's controller.
    pub controllers: RelativePlayerSet,
    #[serde(default)]
    pub filter: PermanentEventFilter,
}

impl StaticAbilityDef {
    /// The CR 613.1 layers this ability's condition gates, for the variants that carry their own
    /// layered condition ([`GameCondition::validate_layered_effect_reads`]). Rule restrictions,
    /// untap prohibitions and attack permissions change no characteristic, so a modifier made
    /// only of those gates nothing. Fields are named exhaustively so a new modifier field cannot
    /// compile without a layer decision.
    pub(crate) fn condition_gated_layers(&self) -> Vec<super::CharacteristicLayer> {
        use super::CharacteristicLayer::{Ability, Color, PowerToughness, Text, Type};
        let written: &[(bool, super::CharacteristicLayer)] = &match self {
            Self::AnthemPt { .. } => [(true, PowerToughness)].to_vec(),
            Self::AnthemKeyword { .. } => [(true, Ability)].to_vec(),
            Self::ConditionalSelfModifier {
                condition: _,
                remove_creature,
                set_types,
                add_types,
                base_power,
                base_toughness,
                delta_power,
                delta_toughness,
                keywords,
                activated_abilities,
                triggered_abilities,
                can_attack_as_though_without_defender: _,
            } => [
                (
                    *remove_creature || set_types.is_some() || !add_types.is_empty(),
                    Type,
                ),
                (
                    !keywords.is_empty()
                        || !activated_abilities.is_empty()
                        || !triggered_abilities.is_empty(),
                    Ability,
                ),
                (
                    base_power.is_some()
                        || base_toughness.is_some()
                        || *delta_power != 0
                        || *delta_toughness != 0,
                    PowerToughness,
                ),
            ]
            .to_vec(),
            Self::AttachedModifier {
                condition: _,
                add_types,
                set_types,
                remove_planeswalker,
                set_name,
                set_colors,
                delta_power,
                delta_toughness,
                count,
                power_per_match: _,
                toughness_per_match: _,
                set_power,
                set_toughness,
                remove_all_abilities,
                remove_keywords,
                keywords,
                protections,
                triggered_abilities,
                activated_abilities,
                restriction: _,
                doesnt_untap_during_untap_step: _,
                cant_untap: _,
            } => [
                (set_name.is_some(), Text),
                (
                    !add_types.is_empty() || set_types.is_some() || *remove_planeswalker,
                    Type,
                ),
                (set_colors.is_some(), Color),
                (
                    *remove_all_abilities
                        || !remove_keywords.is_empty()
                        || !keywords.is_empty()
                        || !protections.is_empty()
                        || !triggered_abilities.is_empty()
                        || !activated_abilities.is_empty(),
                    Ability,
                ),
                (
                    *delta_power != 0
                        || *delta_toughness != 0
                        || count.is_some()
                        || set_power.is_some()
                        || set_toughness.is_some(),
                    PowerToughness,
                ),
            ]
            .to_vec(),
            _ => Vec::new(),
        };
        written
            .iter()
            .filter_map(|(writes, layer)| writes.then_some(*layer))
            .collect()
    }

    /// CR 604.1 / 611.3a: whether this static ability may take an "as long as" condition on its
    /// [`crate::IdentifiedStaticAbility`] wrapper. These are layer-free rules, cost, permission,
    /// draw- and damage-replacement and trigger-multiplier effects, so the condition is checked once where the active statics are
    /// collected. Layer-dependent conditions (P/T, keyword, type and transformation effects) stay
    /// on their variants so the layer pipeline evaluates them in CR 613.8 dependency order; entry,
    /// "unless" and restriction predicates are not "as long as" conditions at all.
    pub fn accepts_ability_condition(&self) -> bool {
        matches!(
            self,
            Self::MaximumHandSize { .. }
                | Self::AdditionalTriggeredAbilityInstances { .. }
                | Self::SpellGenericReduction { .. }
                | Self::SpellManaReduction { .. }
                | Self::SpecialActionGenericReduction { .. }
                | Self::ActivatedAbilityGenericReduction { .. }
                | Self::ControllerFirstEquipAlternativeCost { .. }
                | Self::AttackTax { .. }
                | Self::ProhibitPermanentChange { .. }
                | Self::LibraryTopPermission { .. }
                | Self::GraveyardPlayPermission { .. }
                | Self::LinkedExileCastPermission(_)
                | Self::GrantGraveyardKeyword { .. }
                | Self::MayCastSelfFromGraveyard
                | Self::MayCastSelfAsThoughFlash
                | Self::ControllerMayCastSpellsAsThoughFlash { .. }
                | Self::ProhibitSpellCasts(_)
                | Self::DoubleControllerDraws { .. }
                | Self::ModifyDamage { .. }
        )
    }
}

/// How a [`StaticAbilityDef::BeginGameOnBattlefield`] card begins the game on the battlefield
/// (CR 103.6a). Every field defaults to the plain Leyline wording.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpeningBattlefieldEntry {
    /// Gemstone Caverns: "If this card is in your opening hand and you're not the starting
    /// player". This is the player chosen to play first, kept even if that player later leaves
    /// a multiplayer game before the first turn.
    #[serde(default, skip_serializing_if = "is_false")]
    pub only_if_not_starting_player: bool,
    /// Counters it begins the game with, as part of its entry (CR 122.6; Gemstone Caverns'
    /// luck counter). Each kind appears once with a positive amount.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counters: Vec<(CounterKind, u32)>,
    /// Gemstone Caverns: "If you do, exile a card from your hand." The player chooses another
    /// card that remains in their hand. With no other card there is nothing to exile.
    #[serde(default, skip_serializing_if = "is_false")]
    pub exile_card_from_hand: bool,
}

impl OpeningBattlefieldEntry {
    pub(crate) fn validate(&self) -> Result<(), String> {
        let mut seen = Vec::new();
        for (counter, amount) in &self.counters {
            counter.validate()?;
            if *amount == 0 {
                return Err("BeginGameOnBattlefield counters need a positive amount".into());
            }
            if seen.contains(counter) {
                return Err("BeginGameOnBattlefield repeats a counter kind".into());
            }
            seen.push(*counter);
        }
        Ok(())
    }
}

/// The maximum hand size a [`StaticAbilityDef::MaximumHandSize`] rule sets (CR 402.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaximumHandSizeRule {
    /// "You have no maximum hand size" (Reliquary Tower, Anvil of Bogardan).
    Unlimited,
    /// A printed maximum (Twenty-Toed Toad's twenty).
    Fixed(u32),
    /// A public quantity read whenever the maximum is checked; a negative result is zero
    /// (CR 107.1b). Winter, Misanthropic Guide uses seven minus its graveyard's card types.
    Count(super::CountExpression),
}

fn is_false(value: &bool) -> bool {
    !*value
}

fn is_zero_u32(value: &u32) -> bool {
    *value == 0
}

fn is_zero_i32(value: &i32) -> bool {
    *value == 0
}

#[cfg(test)]
mod source_copy_tests {
    use super::*;
    #[test]
    fn issue_237_source_copy_rejects_nonbattlefield_activated_sources() {
        for source_zone in ["Hand", "Graveyard"] {
            let ability: ActivatedAbilityDef = ron::from_str(&format!(
                r#"(ability_id: "copy", presentation: Fallback, costs: [], source_zone: {source_zone}, effect: [CreateTokenCopies(count: 1, source: Source)])"#
            )).unwrap();
            assert!(
                ability.validate_shape().is_err(),
                "source copy needs battlefield identity"
            );
        }
    }
}

#[cfg(test)]
mod prevented_damage_class_tests {
    use super::*;

    #[test]
    fn issue_409_static_prevention_damage_class_defaults_to_any_and_filters_by_class() {
        let parse = |fields: &str| -> DamageClass {
            match ron::from_str::<StaticAbilityDef>(&format!(
                "PreventDamage(subject: Source, amount: All{fields})"
            ))
            .expect("static prevention parses")
            {
                StaticAbilityDef::PreventDamage { damage, .. } => damage,
                other => panic!("unexpected static ability {other:?}"),
            }
        };
        assert_eq!(parse(""), DamageClass::Any);
        assert_eq!(parse(", damage: Combat"), DamageClass::Combat);
        assert_eq!(parse(", damage: Noncombat"), DamageClass::Noncombat);

        for (class, combat, noncombat) in [
            (DamageClass::Any, true, true),
            (DamageClass::Combat, true, false),
            (DamageClass::Noncombat, false, true),
        ] {
            assert_eq!(class.includes(true), combat, "{class:?} combat");
            assert_eq!(class.includes(false), noncombat, "{class:?} noncombat");
        }
    }
}

#[cfg(test)]
mod combat_damage_trigger_cardinality_tests {
    use super::*;
    use crate::primitives::EffectSubject;

    #[test]
    fn grouped_combat_damage_trigger_does_not_supply_a_singular_trigger_object() {
        let grouped = TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
            source_controller: CastTriggerPlayer::Controller,
            damaged_player: CastTriggerPlayer::AnyPlayer,
            filter: Default::default(),
            cardinality: CombatDamageTriggerCardinality::OneOrMorePerDamagedPlayer,
        };
        assert!(!grouped.supplies_trigger_object());

        let each_creature = TriggerCondition::WheneverCreatureDealsCombatDamageToPlayer {
            source_controller: CastTriggerPlayer::Controller,
            damaged_player: CastTriggerPlayer::AnyPlayer,
            filter: Default::default(),
            cardinality: CombatDamageTriggerCardinality::EachCreature,
        };
        assert!(each_creature.supplies_trigger_object());

        let ability = TriggeredAbilityDef {
            ability_id: AbilityId::new("triggered_probe").unwrap(),
            presentation: AbilityPresentation::Fallback,
            trigger: grouped,
            effect: vec![SpellEffectKind::Destroy {
                subject: EffectSubject::TriggerObject,
            }],
            program: None,
            modal: None,
            targeting: None,
            may: false,
            while_condition: None,
            intervening_if: None,
            triggers_only_once: false,
            max_triggers_per_turn: None,
            once_each_turn_action: false,
            source_zone: Default::default(),
        };
        assert!(ability
            .validate_shape()
            .unwrap_err()
            .contains("trigger-object effect"));
    }
}

#[cfg(test)]
mod triggered_program_receipt_context_tests {
    use super::*;
    use crate::primitives::{
        AuthoredBlock, Instruction, InstructionKind, LifeAmount, PlayerRecipient,
    };

    fn triggered_program(effect: SpellEffectKind) -> TriggeredAbilityDef {
        TriggeredAbilityDef {
            ability_id: AbilityId::new("triggered_receipt_probe").expect("valid ability ID"),
            presentation: AbilityPresentation::Fallback,
            trigger: TriggerCondition::WhenSelfEntersBattlefield,
            effect: Vec::new(),
            program: Some(crate::CardProgram {
                body: AuthoredBlock {
                    steps: vec![Instruction {
                        id: "receipt_operation".into(),
                        bind: Vec::new(),
                        input: None,
                        kind: InstructionKind::Perform(Box::new(effect)),
                    }],
                    yields: Vec::new(),
                },
                target_bindings: Vec::new(),
                target_aliases: Vec::new(),
            }),
            modal: None,
            targeting: None,
            may: false,
            while_condition: None,
            intervening_if: None,
            triggers_only_once: false,
            max_triggers_per_turn: None,
            once_each_turn_action: false,
            source_zone: Default::default(),
        }
    }

    #[test]
    fn triggered_program_can_use_reveal_receipt_operations() {
        for effect in [
            SpellEffectKind::RevealTopCardToHand,
            SpellEffectKind::LoseLife {
                amount: LifeAmount::RevealedCardManaValue,
                who: PlayerRecipient::Controller,
            },
        ] {
            assert_eq!(triggered_program(effect).validate_shape(), Ok(()));
        }
    }
}

#[cfg(test)]
mod activated_x_exile_all_owner_tests {
    use super::{
        AbilityCost, ActivatedAbilityDef, ReflexiveTriggeredAbilityDef, SpellEffectKind,
        TriggerCondition, TriggeredAbilityDef,
    };
    use crate::card_def::{ModalDef, ModeDef};
    use crate::primitives::{
        BeholdCriterion, CastCostReceiptCondition, EffectContext, EffectSubject, GameCondition,
        ManaValueLimit, ObjectFilter, PlayerRecipient,
    };
    use crate::{AbilityId, AbilityPresentation, ChoiceId, ModeId};

    fn activated_x_ability() -> ActivatedAbilityDef {
        ron::from_str(
            r#"(ability_id: "minus_x", presentation: Fallback,
                costs: [LoyaltyX], effect: [ExileAll(
                    kind: (kind: AnyPermanent),
                    max_mana_value_limit: Some(ActivatedAbilityX)
                )])"#,
        )
        .expect("the approved LoyaltyX mass-exile contract parses")
    }

    fn exile_all_x() -> SpellEffectKind {
        SpellEffectKind::ExileAll {
            kind: ObjectFilter::default_creature(),
            max_mana_value_limit: Some(ManaValueLimit::ActivatedAbilityX),
            until_source_leaves: false,
        }
    }

    fn same_owner_wrappers(
        effect: &SpellEffectKind,
    ) -> Vec<(&'static str, SpellEffectKind, &'static str)> {
        vec![
            (
                "Conditional.effect",
                SpellEffectKind::Conditional {
                    condition: GameCondition::Void,
                    effect: Box::new(effect.clone()),
                },
                "Conditional currently supports",
            ),
            (
                "ConditionalCastCost.effect",
                SpellEffectKind::ConditionalCastCost {
                    condition: CastCostReceiptCondition {
                        group_id: ChoiceId::new("bargain").unwrap(),
                        option_id: ChoiceId::new("bargain").unwrap(),
                        expected_selected: true,
                    },
                    effect: Box::new(effect.clone()),
                },
                "ConditionalCastCost currently supports",
            ),
            (
                "MayBehold.if_beheld",
                SpellEffectKind::MayBehold {
                    who: PlayerRecipient::Controller,
                    choice_id: ChoiceId::new("behold_probe").unwrap(),
                    criterion: BeholdCriterion {
                        required_subtype: "Elf".into(),
                    },
                    if_beheld: vec![effect.clone()],
                },
                "resolution MayBehold requires an authored Program",
            ),
        ]
    }

    fn modal_with(effect: SpellEffectKind) -> ModalDef {
        let mode = |mode_id: &str, effects| ModeDef {
            mode_id: ModeId::new(mode_id).expect("valid mode ID"),
            presentation: AbilityPresentation::Fallback,
            linked_cast_cost: None,
            budget_cost: 0,
            effects,
            program: None,
            targeting: None,
        };
        ModalDef {
            min_modes: 1,
            max_modes: 1,
            all_modes_cast_cost: None,
            mode_limit: None,
            mode_budget: None,
            repeatable_modes: false,
            unchosen_modes: None,
            modes: vec![
                mode("exile", vec![effect]),
                mode("proliferate", vec![SpellEffectKind::Proliferate]),
            ],
        }
    }

    fn triggered(effect: Vec<SpellEffectKind>, modal: Option<ModalDef>) -> TriggeredAbilityDef {
        TriggeredAbilityDef {
            ability_id: AbilityId::new("triggered_probe").expect("valid ability ID"),
            presentation: AbilityPresentation::Fallback,
            trigger: TriggerCondition::WhenSelfEntersBattlefield,
            effect,
            program: None,
            modal,
            targeting: None,
            may: false,
            while_condition: None,
            intervening_if: None,
            triggers_only_once: false,
            max_triggers_per_turn: None,
            once_each_turn_action: false,
            source_zone: Default::default(),
        }
    }

    fn reflexive(effect: Vec<SpellEffectKind>) -> ReflexiveTriggeredAbilityDef {
        ReflexiveTriggeredAbilityDef {
            ability_id: AbilityId::new("reflexive_probe").expect("valid ability ID"),
            presentation: AbilityPresentation::Fallback,
            effect,
            targeting: None,
            intervening_if: None,
        }
    }

    #[test]
    fn activated_loyalty_x_exile_all_accepts_the_announced_x_mana_value_limit() {
        let ability = activated_x_ability();
        let round_trip = ron::to_string(&ability).expect("the parsed ability serializes");
        assert!(
            round_trip.contains("max_mana_value_limit")
                && round_trip.contains("ActivatedAbilityX"),
            "the parsed model must retain the dynamic limit instead of silently discarding it: {round_trip}"
        );
        ability
            .validate_shape()
            .expect("one LoyaltyX owner authorizes the ExileAll dynamic ceiling");
    }

    #[test]
    fn activated_loyalty_x_exile_all_is_valid_in_a_supported_legacy_modal_mode() {
        let mut ability = activated_x_ability();
        ability.effect.clear();
        ability.modal = Some(modal_with(exile_all_x()));
        ability
            .validate_shape()
            .expect("the legacy modal mode inherits exactly its activated LoyaltyX owner");
    }

    #[test]
    fn activated_modal_programs_remain_rejected_with_a_loyalty_x_cost() {
        let mut ability = activated_x_ability();
        ability.effect.clear();
        let mut modal = modal_with(SpellEffectKind::Proliferate);
        modal.modes[0].effects.clear();
        modal.modes[0].program = Some(crate::CardProgram {
            body: crate::primitives::AuthoredBlock {
                steps: Vec::new(),
                yields: Vec::new(),
            },
            target_bindings: Vec::new(),
            target_aliases: Vec::new(),
        });
        ability.modal = Some(modal);
        assert!(ability
            .validate_shape()
            .unwrap_err()
            .contains("activated ability modes currently require legacy effect lists"));
    }

    #[test]
    fn activated_exile_all_x_rejects_missing_multiple_or_mixed_x_costs() {
        let mut missing = activated_x_ability();
        missing.costs = vec![AbilityCost::Loyalty(-3)];
        assert!(missing
            .validate_shape()
            .unwrap_err()
            .contains("exactly one activated LoyaltyX"));

        let mut multiple = activated_x_ability();
        multiple.costs.push(AbilityCost::LoyaltyX);
        assert!(multiple
            .validate_shape()
            .unwrap_err()
            .contains("only one loyalty cost"));

        let mut mixed = activated_x_ability();
        mixed
            .costs
            .push(AbilityCost::Mana(crate::ManaCost::parse("{X}").unwrap()));
        assert!(mixed
            .validate_shape()
            .unwrap_err()
            .contains("cannot share the activated-ability X choice"));
    }

    #[test]
    fn exile_all_activated_x_is_rejected_for_triggered_spell_and_reflexive_owners() {
        for ability in [
            triggered(vec![exile_all_x()], None),
            triggered(Vec::new(), Some(modal_with(exile_all_x()))),
        ] {
            assert!(ability
                .validate_shape()
                .unwrap_err()
                .contains("activated LoyaltyX ability owner"));
        }

        let spell_effect = exile_all_x();
        assert!(spell_effect
            .validate(EffectContext::Spell)
            .unwrap_err()
            .contains("activated ability owner"));
        assert!(modal_with(exile_all_x())
            .validate(EffectContext::Spell)
            .unwrap_err()
            .contains("activated ability owner"));

        assert!(reflexive(vec![exile_all_x()])
            .validate_shape()
            .unwrap_err()
            .contains("activated LoyaltyX ability owner"));
    }

    #[test]
    fn activated_loyalty_x_does_not_authorize_nested_triggered_or_reflexive_children() {
        let triggered_child = triggered(vec![exile_all_x()], None);
        let mut activated_parent = activated_x_ability();
        activated_parent.effect = vec![SpellEffectKind::GrantTriggeredAbility {
            subject: EffectSubject::Source,
            ability: Box::new(triggered_child),
            duration: crate::primitives::ResolvingEffectDuration::UntilEndOfTurn,
        }];
        assert!(activated_parent
            .validate_shape()
            .unwrap_err()
            .contains("activated LoyaltyX ability owner"));

        let reflexive_child = reflexive(vec![exile_all_x()]);
        let mut activated_parent = activated_x_ability();
        activated_parent.effect = vec![SpellEffectKind::CreateReflexiveTrigger {
            when: None,
            ability: Box::new(reflexive_child),
        }];
        assert!(activated_parent
            .validate_shape()
            .unwrap_err()
            .contains("activated LoyaltyX ability owner"));
    }

    #[test]
    fn activated_x_limit_cannot_be_hidden_in_same_owner_effect_wrappers() {
        for (label, wrapper, supported_wrapper_error) in same_owner_wrappers(&exile_all_x()) {
            let mut activated_without_x = activated_x_ability();
            activated_without_x.costs.clear();
            activated_without_x.effect = vec![wrapper.clone()];
            let error = activated_without_x.validate_shape().unwrap_err();
            assert!(
                error.contains("exactly one activated LoyaltyX cost"),
                "missing-X {label} wrapper must fail at the activated owner boundary: {error}"
            );

            let error = triggered(vec![wrapper.clone()], None)
                .validate_shape()
                .unwrap_err();
            assert!(
                error.contains("activated LoyaltyX ability owner"),
                "triggered {label} wrapper must keep its own owner: {error}"
            );

            let error = reflexive(vec![wrapper.clone()])
                .validate_shape()
                .unwrap_err();
            assert!(
                error.contains("activated LoyaltyX ability owner"),
                "reflexive {label} wrapper must keep its own owner: {error}"
            );

            let mut activated_with_x = activated_x_ability();
            activated_with_x.effect = vec![wrapper.clone()];
            let error = activated_with_x.validate_shape().unwrap_err();
            assert!(
                error.contains(supported_wrapper_error),
                "a valid LoyaltyX owner must not widen the existing {label} admission boundary: {error}"
            );
        }
    }
}

#[cfg(test)]
mod once_each_turn_action_tests {
    use super::*;

    #[test]
    fn the_limited_action_is_the_only_choice_the_ability_offers() {
        const ABILITY: &str = r#"(ability_id: "limited", presentation: Fallback,
            trigger: WhenSelfEntersBattlefield, once_each_turn_action: true,
            program: Some((body: (steps: [OUTER]))))"#;
        let choose = |id: &str, body: &str| {
            format!(
                r#"(id: "{id}", kind: Choose(choice: "{id}", chooser: Controller, optional: true,
                    branches: [(branch_id: "act", presentation: Generated, cost: None,
                        requirement: EffectsApplicable, body: (steps: [{body}]))],
                    otherwise: ()))"#
            )
        };
        let draw = r#"(id: "draw", kind: Perform(Draw(count: 1)))"#;
        let single = |steps: &str| {
            ron::from_str::<TriggeredAbilityDef>(&ABILITY.replace("OUTER", steps))
                .unwrap()
                .has_single_optional_action()
        };
        assert!(single(&choose("outer", draw)));
        assert!(!single(draw));
        assert!(!single(&choose("outer", &choose("inner", draw))));
    }

    /// CR 603.5: a targeted `may` is offered on resolution once a target was chosen, so at least
    /// one target must be required.
    #[test]
    fn a_limited_targeted_action_requires_a_target() {
        let limited = |fields: &str| {
            ron::from_str::<TriggeredAbilityDef>(&format!(
                r#"(ability_id: "limited", presentation: Fallback, once_each_turn_action: true,
                    trigger: WhenSelfEntersBattlefield, {fields}
                    effect: [DamageTarget(amount: 1, target: (kind: AnyTarget))])"#
            ))
            .unwrap()
            .validate_trigger_limit()
            .is_ok()
        };
        let group = |min: u32| {
            format!("targeting: Some((groups: [(min: {min}, max: 1, effect_indices: [0])])),")
        };
        assert!(limited("may: true,"));
        assert!(limited(&format!("may: true, {}", group(1))));
        assert!(!limited(&format!("may: true, {}", group(0))));
        assert!(!limited(""));
    }
}
