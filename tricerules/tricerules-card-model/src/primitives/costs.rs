//! Costs paid to activate abilities.

use super::{
    BattlefieldPermanentFilter, BeholdCriterion, CraftMaterials, GameCondition, ObjectFilter,
    TargetController, TargetKind, ZoneCardFilter,
};
use crate::mana::ManaCost;
use crate::{choice_fallback, AbilityPresentation, ChoiceId, ChoicePresentation};
use serde::{Deserialize, Serialize};

/// Engine-computed quantity contributed by one public-zone object payment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectContributionKind {
    ManaValue,
    CurrentPower,
}

/// Typed cardinality for a selected-object cost. This deliberately models only the two
/// payment shapes used by object costs rather than a general constraint language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectPaymentConstraint {
    ExactCount(u32),
    AggregateMinimum {
        minimum: u32,
        contribution: ObjectContributionKind,
    },
}

impl ObjectPaymentConstraint {
    pub fn exact_count(self) -> Option<u32> {
        match self {
            Self::ExactCount(count) => Some(count),
            Self::AggregateMinimum { .. } => None,
        }
    }

    pub fn aggregate_minimum(self) -> Option<(u32, ObjectContributionKind)> {
        match self {
            Self::AggregateMinimum {
                minimum,
                contribution,
            } => Some((minimum, contribution)),
            Self::ExactCount(_) => None,
        }
    }

    /// A graveyard exile that asks for a total mana value is the collect evidence keyword action
    /// (CR 701.59a). It has its own typed costs, so that "whenever you collect evidence" sees it.
    pub(crate) fn validate_graveyard_exile(self) -> Result<(), String> {
        match self {
            Self::ExactCount(0) => {
                Err("graveyard-card exile cost requires a positive count".into())
            }
            Self::ExactCount(_) => Ok(()),
            Self::AggregateMinimum { .. } => Err(
                "graveyard-card exile cost requires an exact count; use CollectEvidence for a total mana value"
                    .into(),
            ),
        }
    }

    pub(crate) fn validate_for(
        self,
        expected: ObjectContributionKind,
        label: &str,
    ) -> Result<(), String> {
        match self {
            Self::ExactCount(0) | Self::AggregateMinimum { minimum: 0, .. } => {
                Err(format!("{label} cost requires a positive constraint"))
            }
            Self::AggregateMinimum { contribution, .. } if contribution != expected => Err(
                format!("{label} cost uses an incompatible aggregate contribution"),
            ),
            _ => Ok(()),
        }
    }
}

/// Which battlefield object supplies counters for an activated-ability cost. Source preserves
/// the historical Walking Ballista/Brambleback Brute shape; selected permanents are an
/// engine-authored, non-targeting choice such as Ray Fillet or Sage of Fables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CounterRemovalPaymentSource {
    #[default]
    Source,
    SelectedPermanent(Box<ObjectFilter>),
}

fn counter_payment_filter_is_permanent(filter: &ObjectFilter) -> bool {
    filter.any_of.as_ref().map_or_else(
        || matches!(filter.kind, TargetKind::Creature | TargetKind::AnyPermanent),
        |branches| branches.iter().all(counter_payment_filter_is_permanent),
    )
}

fn counter_payment_filter_has_context_free_controller(filter: &ObjectFilter) -> bool {
    filter.any_of.as_ref().map_or_else(
        || !filter.controller.requires_trigger_player(),
        |branches| {
            branches
                .iter()
                .all(counter_payment_filter_has_context_free_controller)
        },
    )
}

/// Cost to activate an activated ability (CR 602). Shared by every activated ability,
/// including mana abilities: an ability is classified as a mana ability (CR 605.1a) by its
/// *effect* being [`SpellEffectKind::ProduceMana`], so a `{T}` land, a `{1}, {T}` filter land,
/// and a sacrifice-for-mana rock all use these same cost kinds. The one cost-side criterion is
/// [`AbilityCost::moves_library_card`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AbilityCost {
    /// CR 107.1b: announce X and remove exactly X Storage counters from this land as an
    /// activation cost. The engine binds the debit to the source object and its current
    /// zone-change generation; zero is a legal choice.
    RemoveXStorageCountersFromSource,
    /// Brambleback Brute removes any one kind; Walking Ballista removes fixed +1/+1 counters.
    /// None permits exactly one counter of any present kind and is valid only for source payment.
    RemoveCounters {
        counter: Option<super::CounterKind>,
        count: u32,
        #[serde(default)]
        payment_source: CounterRemovalPaymentSource,
    },
    /// Remove an exact fixed number of counters from matching battlefield permanents. `None`
    /// permits different counter kinds and objects to contribute to the total; `Some(kind)`
    /// requires every unit to be that kind. Tekuthal uses the any-kind form for its three-counter
    /// activation cost, which cannot be represented by the one-source or one-selected-permanent
    /// [`Self::RemoveCounters`] payment.
    RemoveCountersFromPermanents {
        count: u32,
        counter: Option<super::CounterKind>,
        filter: ObjectFilter,
    },
    /// CR 701.68: Gristle Glutton and Spiral into Solitude put all counters on one creature.
    Blight { count: u32 },
    /// CR 119.4 / 602.2b: pay a fixed amount of life as part of one atomic activation cost.
    /// Elven Passage and Champion of the Weird are the first data consumers.
    PayLife { amount: u32 },
    /// CR 107.3 / 119.4: pay life equal to the X announced for this activation's `{X}` mana
    /// cost (Krumar Initiate). X = 0 pays nothing; a positive X is payable only from a life total
    /// at least that large, together with every other life cost of the same activation.
    PayXLife,
    /// War Room's specialized life cost uses the activating player's frozen declared identity.
    /// A declared colorless commander costs zero; no declared commander is unpayable.
    PayCommanderColorIdentityLife,
    /// CR 702.49a: return one unblocked attacking creature you control to its owner's hand.
    /// Ninjutsu abilities use the existing generation-bound battlefield selection surface.
    ReturnUnblockedAttacker,
    /// Urban Retreat returns one tapped creature the activating player controls to its owner's
    /// hand as a non-target cost. Its exact battlefield incarnation is selected at payment.
    ReturnTappedCreature,
    /// CR 606.4: add (positive), remove (negative), or leave unchanged (zero) loyalty counters
    /// as the cost of activating a planeswalker's loyalty ability.
    Loyalty(i32),
    /// CR 107.3a / 606.4: choose X and pay a loyalty-counter cost of `-X`, after applying
    /// existing loyalty-cost modifiers. The announced X is also the effect value.
    LoyaltyX,
    /// {T}: tap the source permanent.
    Tap,
    /// CR 107.6: the untap symbol `{Q}` means "Untap this permanent." Payable only while the
    /// source is tapped and able to untap; a creature's `{Q}` ability obeys the same CR 302.6 /
    /// 602.5a control-since-turn-start rule as `{T}` (haste ignores it, CR 702.10c). Pili-Pala,
    /// Patrol Signaler and Umbral Mantle's granted ability are data consumers.
    Untap,
    /// Tap exactly `count` untapped permanents the activating player controls that match
    /// `filter`. This is a selection cost, not targeting, and summoning sickness does not apply
    /// unless the selected object is also paying a separate `{T}` source cost.
    TapPermanents {
        constraint: ObjectPaymentConstraint,
        filter: ObjectFilter,
        #[serde(default)]
        exclude_source: bool,
    },
    /// Untap exactly `count` tapped permanents the activating player controls that match
    /// `filter` (Crackleburr's "Untap two tapped blue creatures you control", Halo Fountain).
    /// The inverse of [`Self::TapPermanents`]: a selection cost, not targeting, with no
    /// summoning-sickness rule. When the same ability also has [`Self::Untap`], the source
    /// cannot pay both, so it is never offered for this group.
    UntapPermanents { count: u32, filter: ObjectFilter },
    /// Pay mana (e.g. `"{4}"`, `"{2}{R}"`). Same brace syntax as `CardDefinition.mana_cost`.
    Mana(ManaCost),
    /// CR 701.67: Foggy Swamp Vinebender and Watery Grasp permit untapped artifacts or
    /// creatures to pay the generic component. Shared with Waterbending Lesson at resolution.
    Waterbend(ManaCost),
    /// Discard one card chosen from the activating player's hand.
    Discard,
    /// Discard one card of the printed card type chosen from the activating player's hand
    /// ("Discard a land card:"). Lluwen, Imperfect Naturalist is the first data consumer; the
    /// same filtered-discard mechanic already ships as a resolution cost (Crypt Lurker's
    /// `ResolutionCost::DiscardCard`). Unfiltered discard remains `Discard`.
    DiscardCard { filter: super::CardTypeFilter },
    /// Discard the source object itself from its owner's hand (cycling and typecycling).
    DiscardSelf,
    /// Exile the source object itself from the battlefield or its owner's graveyard. Sapling
    /// Nursery and Brittle Effigy use the battlefield form; renew uses the graveyard form.
    ExileSelf,
    /// Sacrifice the source permanent as cost (e.g. Bottle Gnomes).
    SacrificeSelf,
    /// Sacrifice another or the source permanent when it matches the filter (e.g. Portcullis
    /// Vine's "Sacrifice a creature with defender"). This is selection, not targeting: shroud
    /// and hexproof do not apply.
    SacrificePermanent {
        filter: ObjectFilter,
        /// One authored instruction sacrifices this many permanents simultaneously.
        /// Kuldotha Forgemaster and Bolas's Citadel require three and ten respectively.
        #[serde(default = "default_one", skip_serializing_if = "is_one")]
        count: u32,
    },
    /// CR 702.167a: exile the materials of a craft ability "from among permanents you control
    /// and/or cards in your graveyard". Only the exact craft ability may use this cost.
    CraftMaterials(CraftMaterials),
    /// CR 701.59a: collect evidence `minimum`, exiling any number of cards from the activating
    /// player's graveyard with at least that total mana value (Forensic Researcher, Cryptex).
    CollectEvidence { minimum: u32 },
    /// Exile exactly `count` matching cards from the activating player's graveyard. This is a
    /// selection cost, not targeting. Say Its Name excludes its own source object; Bearscape and
    /// Grim Lavamancer reuse the same bounded graveyard-cohort payment without source exclusion.
    ExileGraveyardCards {
        constraint: ObjectPaymentConstraint,
        filter: ZoneCardFilter,
        #[serde(default)]
        exclude_source: bool,
    },
}

impl AbilityCost {
    /// CR 302.6 / 602.5a: the tap symbol and the untap symbol are the two source tap-state
    /// costs. A creature's ability with either can't be activated unless its controller has
    /// controlled it continuously since their most recent turn began (haste excepted).
    pub fn is_source_tap_symbol(&self) -> bool {
        matches!(self, Self::Tap | Self::Untap)
    }

    /// CR 605.1a: an ability whose cost moves a card to or from a library is not a mana
    /// ability. No current cost does; the exhaustive match makes each new cost kind decide.
    pub fn moves_library_card(&self) -> bool {
        match self {
            Self::RemoveXStorageCountersFromSource
            | Self::RemoveCounters { .. }
            | Self::RemoveCountersFromPermanents { .. }
            | Self::Blight { .. }
            | Self::PayLife { .. }
            | Self::PayXLife
            | Self::PayCommanderColorIdentityLife
            | Self::ReturnUnblockedAttacker
            | Self::ReturnTappedCreature
            | Self::Loyalty(_)
            | Self::LoyaltyX
            | Self::Tap
            | Self::Untap
            | Self::TapPermanents { .. }
            | Self::UntapPermanents { .. }
            | Self::Mana(_)
            | Self::Waterbend(_)
            | Self::Discard
            | Self::DiscardCard { .. }
            | Self::DiscardSelf
            | Self::ExileSelf
            | Self::SacrificeSelf
            | Self::SacrificePermanent { .. }
            | Self::CraftMaterials(_)
            | Self::CollectEvidence { .. }
            | Self::ExileGraveyardCards { .. } => false,
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::RemoveXStorageCountersFromSource => Ok(()),
            Self::Waterbend(cost)
                if cost.pips.iter().any(|p| matches!(p, crate::ManaSymbol::X)) =>
            {
                Err("Waterbend activation cost cannot contain unbound X".into())
            }
            Self::RemoveCounters {
                counter,
                count,
                payment_source,
            } => {
                if *count == 0 || (counter.is_none() && *count != 1) {
                    return Err(
                        "counter cost requires a positive fixed count or any one counter".into(),
                    );
                }
                if let CounterRemovalPaymentSource::SelectedPermanent(filter) = payment_source {
                    if counter.is_none() {
                        return Err(
                            "selected-permanent counter removal requires a fixed counter kind"
                                .into(),
                        );
                    }
                    if !counter_payment_filter_is_permanent(filter) {
                        return Err(
                            "selected counter payment requires Creature or AnyPermanent filters"
                                .into(),
                        );
                    }
                    if !counter_payment_filter_has_context_free_controller(filter) {
                        return Err(
                            "selected counter payment cannot use defending-player context".into(),
                        );
                    }
                    filter.validate_characteristic_constraints()?;
                }
                if let Some(counter) = counter {
                    counter.validate()?;
                }
                Ok(())
            }
            Self::RemoveCountersFromPermanents {
                count,
                counter,
                filter,
            } => {
                if *count == 0 {
                    return Err("aggregate counter cost requires a positive count".into());
                }
                if let Some(counter) = counter {
                    counter.validate()?;
                }
                if !counter_payment_filter_is_permanent(filter) {
                    return Err(
                        "aggregate counter payment requires Creature or AnyPermanent filters"
                            .into(),
                    );
                }
                if !counter_payment_filter_has_context_free_controller(filter) {
                    return Err(
                        "aggregate counter payment cannot use defending-player context".into(),
                    );
                }
                filter.validate_characteristic_constraints()
            }
            Self::SacrificePermanent { count: 0, .. } => {
                Err("sacrifice cost requires a positive count".into())
            }
            Self::Blight { count: 0 } => Err("blight cost requires a positive count".into()),
            Self::PayLife { amount: 0 } => {
                Err("activation life payment requires a positive amount".into())
            }
            Self::TapPermanents {
                constraint, filter, ..
            } => {
                constraint.validate_for(ObjectContributionKind::CurrentPower, "permanent tap")?;
                filter.validate_characteristic_constraints()
            }
            Self::UntapPermanents { count: 0, .. } => {
                Err("permanent untap cost requires a positive count".into())
            }
            Self::UntapPermanents { filter, .. } => filter.validate_characteristic_constraints(),
            Self::CraftMaterials(materials) => materials.validate(),
            Self::CollectEvidence { minimum: 0 } => {
                Err("collect evidence cost requires a positive amount".into())
            }
            Self::ExileGraveyardCards {
                constraint, filter, ..
            } => {
                constraint.validate_graveyard_exile()?;
                filter.validate()
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod waterbend_tests {
    #[test]
    fn waterbend_resolution_cost_is_data_authored() {
        let cost = ron::from_str::<super::super::ResolutionCost>(r#"Waterbend("{2}")"#);
        assert!(
            cost.is_ok(),
            "Waterbending Lesson needs a typed resolution cost: {cost:?}"
        );
    }
}

/// Mandatory additional costs paid while casting a spell (CR 118.8, 601.2f-h).
///
/// These components deliberately exclude mana: the face's normal or alternate mana cost remains
/// the single mana component, while this ordered list supplies authored nonmana choices.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AdditionalCost {
    /// Mandatory Blight payment, sharing the cast-option and activated-cost operation.
    Blight { count: u32 },
    /// Discard one other card chosen from the caster's hand.
    DiscardCard,
    /// Discard one other card of this type: retrace's land card (CR 702.81a).
    DiscardMatchingCard { card_type: super::CardTypeFilter },
    /// Exile one other matching card from the caster's hand. "Exile two red cards from your hand"
    /// is two of these, and one card never pays both (Fury of the Horde).
    ExileHandCard { filter: ZoneCardFilter },
    /// Sacrifice one permanent the caster controls that matches `filter`.
    SacrificePermanent { filter: ObjectFilter },
    /// Tap exactly `count` matching untapped permanents the caster controls.
    TapPermanents {
        constraint: ObjectPaymentConstraint,
        filter: ObjectFilter,
        #[serde(default)]
        exclude_source: bool,
    },
    /// Exile an exact number of cards from the caster's graveyard. A mandatory collect evidence
    /// cost is a one-option `CastCostOptionDef::CollectEvidence` group (Urgent Necropsy).
    ExileGraveyardCards {
        constraint: ObjectPaymentConstraint,
        filter: ZoneCardFilter,
        #[serde(default)]
        exclude_source: bool,
    },
}

/// CR 118.9: a cost this face's own text lets its caster pay rather than its mana cost, whatever
/// zone it is cast from. Its additional costs are still paid (CR 118.9d).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrintedAlternativeCost {
    /// The mana part. Omitted when the cost has none (Fury of the Horde).
    #[serde(default)]
    pub mana_cost: ManaCost,
    /// The rest, announced after the face's own additional costs.
    #[serde(default)]
    pub costs: Vec<AdditionalCost>,
    /// The alternative is available only while this holds (freerunning).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<super::GameCondition>,
}

/// One announced cast-time cost choice group (CR 601.2b). Kicker and behold share this
/// vocabulary: both record an option before targets are chosen, then let later rules text query
/// the stable receipt instead of re-examining the paid object.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastCostGroupDef {
    pub group_id: ChoiceId,
    pub presentation: AbilityPresentation,
    #[serde(default)]
    pub min: u32,
    #[serde(default = "default_one")]
    pub max: u32,
    pub options: Vec<CastCostOptionDef>,
}

pub(super) fn default_one() -> u32 {
    1
}

fn is_false(value: &bool) -> bool {
    !*value
}

pub(super) fn is_one(count: &u32) -> bool {
    *count == 1
}

#[cfg(test)]
mod sacrifice_count_tests {
    use super::*;

    #[test]
    fn sacrifice_count_defaults_preserve_singleton_data_and_reject_zero() {
        let default: AbilityCost =
            ron::from_str("SacrificePermanent(filter: (kind: AnyPermanent, controller: You))")
                .unwrap();
        assert!(matches!(
            default,
            AbilityCost::SacrificePermanent { count: 1, .. }
        ));
        assert!(!ron::to_string(&default).unwrap().contains("count:"));
        for count in [3, 10] {
            let plural: AbilityCost = ron::from_str(&format!(
                "SacrificePermanent(filter: (kind: AnyPermanent, controller: You), count: {count})"
            ))
            .unwrap();
            plural.validate().unwrap();
            assert_eq!(
                ron::from_str::<AbilityCost>(&ron::to_string(&plural).unwrap()).unwrap(),
                plural
            );
        }
        let zero: AbilityCost = ron::from_str(
            "SacrificePermanent(filter: (kind: AnyPermanent, controller: You), count: 0)",
        )
        .unwrap();
        assert!(zero.validate().is_err());
    }
}

#[cfg(test)]
mod aggregate_counter_cost_tests {
    use super::AbilityCost;
    use ron::extensions::Extensions;
    use ron::Options;

    const OLD_SINGLETON_SOURCE_ENCODING: &str =
        "RemoveCounters(counter:Some(Charge),count:1,payment_source:Source)";
    const OLD_SINGLETON_SELECTED_ENCODING: &str = "RemoveCounters(counter:Some(Night),count:3,payment_source:SelectedPermanent((any_of:None,kind:AnyPermanent,tapped:None,combat_role:None,not_color:None,is_color:None,controller:You,owner:Any,excluded_objects:[],permanent_types:[],required_subtypes:[],excluded_subtypes:[],required_supertypes:[],excluded_supertypes:[],power:None,required_keywords:[],excluded_keywords:[],token:None,excluded_permanent_types:[],min_mana_value:None,max_mana_value:None,was_dealt_damage_this_turn:None,required_counter:None)))";

    fn ron_options() -> Options {
        Options::default().with_default_extension(Extensions::IMPLICIT_SOME)
    }

    fn assert_valid_round_trip(source: &str) {
        let options = ron_options();
        let cost: AbilityCost = options
            .from_str(source)
            .expect("the positive aggregate cost fixture parses");
        cost.validate()
            .expect("the positive aggregate cost fixture validates");
        let serialized = ron::ser::to_string(&cost).expect("the cost serializes");
        let reparsed: AbilityCost = options
            .from_str(&serialized)
            .expect("the serialized cost parses again");
        assert_eq!(reparsed, cost, "the cost round-trips through RON");
    }

    #[test]
    fn aggregate_cost_round_trips_any_and_fixed_kinds() {
        assert_valid_round_trip(
            "RemoveCountersFromPermanents(count: 3, counter: None, filter: (kind: AnyPermanent, controller: You, permanent_types: [Artifact, Creature, Planeswalker], excluded_objects: [Source]))",
        );
        assert_valid_round_trip(
            "RemoveCountersFromPermanents(count: 10, counter: Some(Charge), filter: (kind: AnyPermanent, controller: You))",
        );
    }

    fn expect_validation_error(source: &str, case: &str) {
        let cost: AbilityCost = ron_options()
            .from_str(source)
            .unwrap_or_else(|error| panic!("{case} fixture should parse: {error:?}"));
        assert!(cost.validate().is_err(), "cost validation accepted {case}");
    }

    fn expect_enum_parse_error(source: &str, case: &str) {
        let error = ron_options()
            .from_str::<AbilityCost>(source)
            .expect_err("unsupported filter kind must fail during RON parsing");
        assert!(
            format!("{error:?}").contains("NoSuchEnumVariant"),
            "{case} is a schema parse error, not a validation error: {error:?}"
        );
    }

    #[test]
    fn aggregate_cost_rejects_zero_invalid_kind_and_contextual_or_nonpermanent_filters() {
        expect_validation_error(
            "RemoveCountersFromPermanents(count: 0, counter: None, filter: (kind: AnyPermanent, controller: You))",
            "zero count",
        );
        expect_validation_error(
            "RemoveCountersFromPermanents(count: 1, counter: Some(Keyword(Wither)), filter: (kind: AnyPermanent, controller: You))",
            "illegal keyword counter",
        );
        for kind in ["AnyTarget", "AnyPlayer", "OpponentPlayer"] {
            expect_validation_error(
                &format!(
                    "RemoveCountersFromPermanents(count: 1, counter: None, filter: (kind: {kind}))"
                ),
                &format!("nonpermanent filter kind {kind}"),
            );
        }
        expect_enum_parse_error(
            "RemoveCountersFromPermanents(count: 1, counter: None, filter: (kind: GraveyardCard))",
            "zone-card filter kind",
        );
        expect_validation_error(
            "RemoveCountersFromPermanents(count: 1, counter: None, filter: (any_of: [(kind: Creature, controller: You), (kind: AnyPermanent, controller: DefendingPlayer)]))",
            "nested defending-player controller",
        );
        expect_validation_error(
            "RemoveCountersFromPermanents(count: 1, counter: None, filter: (any_of: [(kind: Creature), (kind: AnyPermanent)], controller: You))",
            "impure any_of node",
        );
        expect_validation_error(
            "RemoveCountersFromPermanents(count: 1, counter: None, filter: (kind: AnyPermanent, is_color: Black, not_color: Black))",
            "contradictory color constraints",
        );
        expect_validation_error(
            "RemoveCountersFromPermanents(count: 1, counter: None, filter: (kind: AnyPermanent, requires_any_counter: true, required_counter: Some(PlusOnePlusOne)))",
            "conflicting required-counter constraints",
        );
    }

    #[test]
    fn singleton_counter_cost_encoding_is_unchanged() {
        let options = ron_options();
        for (source, expected) in [
            (
                "RemoveCounters(counter: Some(Charge), count: 1, payment_source: Source)",
                OLD_SINGLETON_SOURCE_ENCODING,
            ),
            (
                "RemoveCounters(counter: Some(Night), count: 3, payment_source: SelectedPermanent((kind: AnyPermanent, controller: You)))",
                OLD_SINGLETON_SELECTED_ENCODING,
            ),
        ] {
            let cost: AbilityCost = options
                .from_str(source)
                .expect("the existing singleton counter-cost form parses");
            cost.validate()
                .expect("the existing singleton counter-cost form remains valid");
            let serialized = ron::ser::to_string(&cost).expect("the cost serializes");
            assert_eq!(serialized, expected, "canonical singleton encoding changed");
            let reparsed: AbilityCost = options
                .from_str(&serialized)
                .expect("the canonical singleton cost parses again");
            assert_eq!(reparsed, cost, "the singleton cost round-trips");
        }
    }
}

/// One mutually distinguishable option in a cast-cost group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ManaCostChoiceKind {
    AdditionalPayment,
    Kicker,
    /// CR 702.33: announce any number of repetitions of a positive fixed-type fee, generic for
    /// Everflowing Chalice and generic-plus-colored for Skitter of Lizards.
    Multikicker,
    /// CR 702.175a: "You may pay an additional [cost] as you cast this spell." The linked entry
    /// trigger reads the receipt through `GameCondition::SelfCastCostPaid`. Each instance is paid
    /// at most once and separately (CR 702.175b); Manifold Mouse and Warren Warleader share it.
    Offspring,
}

/// Rules identity of an object paid as an announced optional or additional cast cost. The
/// distinction is observable by cards such as Agent Maria Hill and by kicker-conditioned text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectCastCostKind {
    AdditionalPayment,
    Kicker,
    Teamwork,
    /// Wilds of Eldraine's optional sacrifice of an artifact, enchantment, or token. Reuses the
    /// existing `SacrificePermanent` payment and receipt contract; Archon's Glory, Candy Grapple,
    /// and Kellan's Lightblades need the distinct identity only for their linked spell text.
    Bargain,
}

/// The card half of [`CastCostOptionDef::ChooseObject`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChosenCostCard {
    /// Reveal a matching card from the caster's hand.
    RevealFromHand(ZoneCardFilter),
    /// Choose a matching warped card the caster owns in exile: one exiled by its warp ability
    /// (CR 702.185).
    OwnedWarpedInExile(ZoneCardFilter),
}

impl ChosenCostCard {
    pub fn filter(&self) -> &ZoneCardFilter {
        match self {
            Self::RevealFromHand(filter) | Self::OwnedWarpedInExile(filter) => filter,
        }
    }
}

/// How much evidence a cast cost collects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceMinimum {
    Fixed(u32),
    /// "Collect evidence X, where X is the total mana value of the permanents this spell targets"
    /// (Urgent Necropsy).
    TargetsManaValue,
}

/// One mutually distinguishable option in a cast-cost group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CastCostOptionDef {
    /// Cinder Strike's optional payment and Wild Unraveling's Blight-or-mana group.
    Blight {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        count: u32,
    },
    /// Pay this additional mana as part of the spell's single total cost. Grow from the Ashes and
    /// Gnarlid Colony use this for kicker.
    Mana {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        kind: ManaCostChoiceKind,
        cost: ManaCost,
    },
    /// CR 701.4: reveal one matching hand card or choose one matching permanent you control.
    /// Caustic Exhale and Osseous Exhale use the same typed selection.
    Behold {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        criterion: BeholdCriterion,
        /// "Behold a Kithkin and exile it": the chosen permanent or hand card is exiled as part of
        /// the same cost and linked to the permanent this spell becomes (the Champion cycle).
        #[serde(default, skip_serializing_if = "is_false")]
        exile: bool,
    },
    /// "Choose a creature you control or reveal a creature card from your hand" (Monstrous
    /// Emergence) and "... or a warped creature card you own in exile" (Close Encounter). Not
    /// targeting; `ConditionObjectRef::CastCostObject` reads the chosen object.
    ChooseObject {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        permanent: Box<ObjectFilter>,
        card: ChosenCostCard,
    },
    /// Exile an exact number of cards from the caster's graveyard: Soaring Stoneglider's two, and
    /// the three cards of a forage (CR 701.61), whose other half is a Food sacrifice option.
    ExileGraveyardCards {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        count: u32,
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
    },
    /// CR 701.59: exile cards from the caster's graveyard with at least this total mana value.
    CollectEvidence {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        minimum: EvidenceMinimum,
    },
    /// Return one matching permanent to its owner's hand (Fear of Isolation).
    ReturnPermanent {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        filter: Box<ObjectFilter>,
    },
    /// Exile one matching permanent, linked to the permanent this spell becomes (Fear of
    /// Abduction's "each card exiled with it" includes the creature exiled to cast it).
    ExilePermanent {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        filter: Box<ObjectFilter>,
    },
    /// CR 701.67: this cost joins the spell's total, and each generic mana of it may be paid by
    /// tapping an untapped artifact or creature. `{X}` announces the spell's X (Crashing Wave).
    Waterbend {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        cost: ManaCost,
    },
    /// "Pay X life" (Vicious Rivalry, Fix What's Broken): announces the spell's X.
    PayXLife {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
    },
    /// "Blight X. X can't be greater than the greatest toughness among creatures you control"
    /// (Soul Immolation): announces the spell's X.
    BlightX {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
    },
    /// Discard one other card chosen from the caster's hand. Bone Shards and Bitter Triumph use
    /// this as one announced cost option.
    DiscardCard {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
    },
    /// Pay a fixed amount of life as an announced cost option. Bitter Triumph and Final Payment
    /// use this alongside a different nonmana payment.
    PayLife {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        amount: u32,
    },
    /// Tap a generation-bound cohort of untapped permanents as an announced cast cost. Teamwork
    /// uses an aggregate CurrentPower constraint; exact-count variants support future mechanics.
    TapPermanents {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        kind: ObjectCastCostKind,
        constraint: ObjectPaymentConstraint,
        filter: Box<ObjectFilter>,
    },
    /// Sacrifice one matching permanent as an announced cost, including kicker costs.
    SacrificePermanent {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        kind: ObjectCastCostKind,
        filter: Box<ObjectFilter>,
    },
    /// "You may sacrifice any number of nonland permanents" (Rottenmouth Viper;
    /// Torgaar, Famine Incarnate prints the same cost for creatures).
    /// Choosing the option sacrifices at least one; declining the group sacrifices none.
    SacrificeAnyNumber {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
        filter: Box<ObjectFilter>,
    },
    /// CR 702.174a: "As an additional cost to cast this spell, you may choose an opponent." The
    /// announcement names one current opponent and pays nothing else; the receipt keeps that
    /// player so the face's `GiveGift` instruction can deliver the gift (CR 702.174b) and its
    /// linked text can ask whether the gift was promised (CR 702.174k). Every gift card shares
    /// this option, whatever it gives: Blooming Blast (a Treasure) and Scrapshooter (a card).
    Gift {
        option_id: ChoiceId,
        #[serde(default)]
        presentation: ChoicePresentation,
    },
}

impl CastCostGroupDef {
    pub(crate) fn validate(&self) -> Result<(), String> {
        self.group_id.validate()?;
        self.presentation.validate()?;
        if self.options.is_empty()
            || self.min > self.max
            || self.max == 0
            || self.max as usize > self.options.len()
        {
            return Err(
                "cast cost group requires min <= max <= distinct option count and max > 0".into(),
            );
        }
        if self.options.iter().any(|option| {
            matches!(
                option,
                CastCostOptionDef::TapPermanents {
                    kind: ObjectCastCostKind::Bargain,
                    ..
                } | CastCostOptionDef::SacrificePermanent {
                    kind: ObjectCastCostKind::Bargain,
                    ..
                }
            )
        }) && (self.min != 0 || self.max != 1 || self.options.len() != 1)
        {
            return Err("Bargain must be one optional cast-cost option".into());
        }
        if self.options.iter().any(|option| {
            matches!(
                option,
                CastCostOptionDef::Mana {
                    kind: ManaCostChoiceKind::Multikicker,
                    ..
                }
            )
        }) && (self.min != 0 || self.max != 1 || self.options.len() != 1)
        {
            return Err("Multikicker must be one optional cast-cost option".into());
        }
        if self.options.iter().any(|option| {
            matches!(
                option,
                CastCostOptionDef::Mana {
                    kind: ManaCostChoiceKind::Offspring,
                    ..
                }
            )
        }) && (self.min != 0 || self.max != 1 || self.options.len() != 1)
        {
            return Err("Offspring must be one optional cast-cost option".into());
        }
        // CR 702.174a: the gift cost is optional and can't be paid more than once.
        if self
            .options
            .iter()
            .any(|option| matches!(option, CastCostOptionDef::Gift { .. }))
            && (self.min != 0 || self.max != 1 || self.options.len() != 1)
        {
            return Err("Gift must be one optional cast-cost option".into());
        }
        // One announced X per spell, always chosen with its option.
        if self.options.iter().any(CastCostOptionDef::announces_x)
            && (self.max != 1 || self.options.len() != 1)
        {
            return Err("an X-announcing cast cost must be its group's only option".into());
        }
        if self
            .options
            .iter()
            .any(|option| matches!(option, CastCostOptionDef::SacrificeAnyNumber { .. }))
            && (self.min != 0 || self.max != 1 || self.options.len() != 1)
        {
            return Err("sacrificing any number must be one optional cast-cost option".into());
        }
        let mut option_ids = std::collections::HashSet::new();
        for option in &self.options {
            let option_id = option.option_id();
            option_id.validate()?;
            option.presentation().validate()?;
            if !option_ids.insert(option_id.as_str()) {
                return Err(format!("duplicate cast cost option id '{option_id}'"));
            }
            match option {
                CastCostOptionDef::Blight { count, .. } => {
                    if *count == 0 {
                        return Err("blight option requires a positive count".into());
                    }
                }
                CastCostOptionDef::Mana { kind, cost, .. } => {
                    if cost.is_empty() {
                        return Err("cast mana option requires a nonempty cost".into());
                    }
                    if *kind == ManaCostChoiceKind::Multikicker
                        && option.multikicker_unit().is_none()
                    {
                        return Err(
                            "Multikicker requires a positive signed-representable fixed-type fee"
                                .into(),
                        );
                    }
                }
                CastCostOptionDef::Behold { criterion, .. } => criterion.validate()?,
                CastCostOptionDef::DiscardCard { .. }
                | CastCostOptionDef::Gift { .. }
                | CastCostOptionDef::PayXLife { .. }
                | CastCostOptionDef::BlightX { .. } => {}
                CastCostOptionDef::ChooseObject {
                    permanent, card, ..
                } => {
                    permanent.validate_target_constraints()?;
                    permanent.reject_ability_target_constraints()?;
                    card.filter().validate()?;
                }
                CastCostOptionDef::ExileGraveyardCards { count, filter, .. } => {
                    if *count == 0 {
                        return Err("graveyard-card exile option requires a positive count".into());
                    }
                    if let Some(filter) = filter {
                        filter.validate()?;
                    }
                }
                CastCostOptionDef::CollectEvidence { minimum, .. } => {
                    if *minimum == EvidenceMinimum::Fixed(0) {
                        return Err("collect evidence option requires a positive amount".into());
                    }
                }
                CastCostOptionDef::ReturnPermanent { filter, .. }
                | CastCostOptionDef::ExilePermanent { filter, .. }
                | CastCostOptionDef::SacrificeAnyNumber { filter, .. } => {
                    filter.validate_target_constraints()?;
                    filter.reject_ability_target_constraints()?;
                }
                CastCostOptionDef::Waterbend { cost, .. } => {
                    if cost.is_empty() {
                        return Err("waterbend option requires a nonempty cost".into());
                    }
                }
                CastCostOptionDef::PayLife { amount, .. } => {
                    if *amount == 0 || *amount > i32::MAX as u32 {
                        return Err("life payment option requires a positive i32 amount".into());
                    }
                }
                CastCostOptionDef::TapPermanents {
                    kind,
                    constraint,
                    filter,
                    ..
                } => {
                    if *kind == ObjectCastCostKind::Bargain {
                        return Err(
                            "Bargain must sacrifice an artifact, enchantment, or token".into()
                        );
                    }
                    constraint.validate_for(ObjectContributionKind::CurrentPower, "cast tap")?;
                    filter.validate_target_constraints()?;
                    filter.reject_ability_target_constraints()?;
                }
                CastCostOptionDef::SacrificePermanent { kind, filter, .. } => {
                    filter.validate_target_constraints()?;
                    filter.reject_ability_target_constraints()?;
                    if *kind == ObjectCastCostKind::Bargain && !is_bargain_filter(filter) {
                        return Err(
                            "Bargain filter must be a permanent you control that is an artifact, an enchantment, or a token".into(),
                        );
                    }
                }
            }
        }
        Ok(())
    }

    pub fn fallback_prompt(&self) -> String {
        choice_fallback("Choose cast cost", &self.group_id)
    }
}

fn is_bargain_filter(filter: &ObjectFilter) -> bool {
    let mut root = filter.clone();
    let Some(branches) = root.any_of.take() else {
        return false;
    };
    if root != ObjectFilter::default() || branches.len() != 2 {
        return false;
    }

    let artifact_or_enchantment = ObjectFilter {
        kind: TargetKind::AnyPermanent,
        controller: TargetController::You,
        permanent_types: vec![
            super::PermanentTypeFilter::Artifact,
            super::PermanentTypeFilter::Enchantment,
        ],
        ..ObjectFilter::default()
    };
    let token = ObjectFilter {
        kind: TargetKind::AnyPermanent,
        controller: TargetController::You,
        token: Some(true),
        ..ObjectFilter::default()
    };
    branches.contains(&artifact_or_enchantment) && branches.contains(&token)
}

impl CastCostOptionDef {
    /// The bounded fixed-type fee one Multikicker repetition pays. Payment multiplies these
    /// counts rather than allocating a repeated symbol vector from an untrusted quantity, so
    /// variable or choice-bearing symbols (X, hybrid, Phyrexian, snow) are rejected.
    pub fn multikicker_unit(&self) -> Option<crate::FixedMana> {
        let Self::Mana {
            kind: ManaCostChoiceKind::Multikicker,
            cost,
            ..
        } = self
        else {
            return None;
        };
        let unit = cost.fixed_mana()?;
        (unit.total() > 0 && unit.total() <= i32::MAX as u64).then_some(unit)
    }

    /// Whether choosing this option announces the spell's X (CR 107.3a, 601.2b), for a spell whose
    /// mana cost has none.
    pub fn announces_x(&self) -> bool {
        match self {
            Self::Waterbend { cost, .. } => cost.has_x(),
            Self::PayXLife { .. } | Self::BlightX { .. } => true,
            _ => false,
        }
    }

    /// The most repetitions whose combined fee stays signed-representable. This is numeric
    /// representability only; affordability is validated against the complete proposal.
    pub fn multikicker_maximum_repetitions(&self) -> Option<u32> {
        self.multikicker_unit()
            .map(|unit| (i32::MAX as u64 / unit.total()) as u32)
    }

    pub fn option_id(&self) -> &ChoiceId {
        match self {
            Self::Blight { option_id, .. }
            | Self::Mana { option_id, .. }
            | Self::Behold { option_id, .. }
            | Self::DiscardCard { option_id, .. }
            | Self::PayLife { option_id, .. }
            | Self::TapPermanents { option_id, .. }
            | Self::SacrificePermanent { option_id, .. }
            | Self::ChooseObject { option_id, .. }
            | Self::ExileGraveyardCards { option_id, .. }
            | Self::CollectEvidence { option_id, .. }
            | Self::ReturnPermanent { option_id, .. }
            | Self::ExilePermanent { option_id, .. }
            | Self::SacrificeAnyNumber { option_id, .. }
            | Self::Waterbend { option_id, .. }
            | Self::PayXLife { option_id, .. }
            | Self::BlightX { option_id, .. }
            | Self::Gift { option_id, .. } => option_id,
        }
    }

    pub fn presentation(&self) -> &ChoicePresentation {
        match self {
            Self::Blight { presentation, .. }
            | Self::Mana { presentation, .. }
            | Self::Behold { presentation, .. }
            | Self::DiscardCard { presentation, .. }
            | Self::PayLife { presentation, .. }
            | Self::TapPermanents { presentation, .. }
            | Self::SacrificePermanent { presentation, .. }
            | Self::ChooseObject { presentation, .. }
            | Self::ExileGraveyardCards { presentation, .. }
            | Self::CollectEvidence { presentation, .. }
            | Self::ReturnPermanent { presentation, .. }
            | Self::ExilePermanent { presentation, .. }
            | Self::SacrificeAnyNumber { presentation, .. }
            | Self::Waterbend { presentation, .. }
            | Self::PayXLife { presentation, .. }
            | Self::BlightX { presentation, .. }
            | Self::Gift { presentation, .. } => presentation,
        }
    }

    /// Return the semantic identity of an object-paid cast cost, if this option pays with
    /// battlefield objects. The committed receipt carries this through spell-copy creation.
    pub fn object_cost_kind(&self) -> Option<ObjectCastCostKind> {
        match self {
            Self::TapPermanents { kind, .. } | Self::SacrificePermanent { kind, .. } => Some(*kind),
            Self::Blight { .. }
            | Self::Mana { .. }
            | Self::Behold { .. }
            | Self::DiscardCard { .. }
            | Self::PayLife { .. }
            | Self::ChooseObject { .. }
            | Self::ExileGraveyardCards { .. }
            | Self::CollectEvidence { .. }
            | Self::ReturnPermanent { .. }
            | Self::ExilePermanent { .. }
            | Self::SacrificeAnyNumber { .. }
            | Self::Waterbend { .. }
            | Self::PayXLife { .. }
            | Self::BlightX { .. }
            | Self::Gift { .. } => None,
        }
    }

    pub fn fallback_label(&self) -> String {
        match self {
            Self::Blight { count, .. } => format!("Blight {count}"),
            Self::Mana { kind, cost, .. } => match kind {
                ManaCostChoiceKind::AdditionalPayment => format!("Pay {cost}"),
                ManaCostChoiceKind::Kicker => format!("Kicker {cost}"),
                ManaCostChoiceKind::Multikicker => format!("Multikicker {cost}"),
                ManaCostChoiceKind::Offspring => format!("Offspring {cost}"),
            },
            Self::Behold { option_id, .. } => choice_fallback("Behold", option_id),
            Self::ChooseObject { option_id, .. } => choice_fallback("Choose", option_id),
            Self::ExileGraveyardCards { count, .. } => {
                format!("Exile {count} cards from your graveyard")
            }
            Self::CollectEvidence { minimum, .. } => match minimum {
                EvidenceMinimum::Fixed(amount) => format!("Collect evidence {amount}"),
                EvidenceMinimum::TargetsManaValue => "Collect evidence X".into(),
            },
            Self::ReturnPermanent { .. } => "Return a permanent to its owner's hand".into(),
            Self::ExilePermanent { .. } => "Exile a permanent".into(),
            Self::SacrificeAnyNumber { .. } => "Sacrifice any number of permanents".into(),
            Self::Waterbend { cost, .. } => format!("Waterbend {cost}"),
            Self::PayXLife { .. } => "Pay X life".into(),
            Self::BlightX { .. } => "Blight X".into(),
            Self::DiscardCard { .. } => "Discard a card".into(),
            Self::PayLife { amount, .. } => format!("Pay {amount} life"),
            Self::Gift { .. } => "Promise a gift to an opponent".into(),
            Self::TapPermanents { kind, .. } => match kind {
                ObjectCastCostKind::Teamwork => "Pay teamwork cost".into(),
                ObjectCastCostKind::Kicker => "Pay tap kicker cost".into(),
                ObjectCastCostKind::AdditionalPayment => "Tap permanents".into(),
                ObjectCastCostKind::Bargain => "Bargain".into(),
            },
            Self::SacrificePermanent { kind, .. } => match kind {
                ObjectCastCostKind::Kicker => "Kicker - sacrifice a permanent".into(),
                ObjectCastCostKind::Teamwork => "Pay teamwork cost".into(),
                ObjectCastCostKind::AdditionalPayment => "Sacrifice a permanent".into(),
                ObjectCastCostKind::Bargain => {
                    "Bargain (sacrifice an artifact, enchantment, or token)".into()
                }
            },
        }
    }
}

/// Stable authored identity of one option in one cast-cost group. Wire commands continue to use
/// positional indices as batch coordinates, while card definitions and durable receipts use this
/// identity so reordering unrelated options cannot change rules behavior.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastCostOptionRef {
    pub group_id: ChoiceId,
    pub option_id: ChoiceId,
}

impl CastCostOptionRef {
    pub(crate) fn validate(&self) -> Result<(), String> {
        self.group_id.validate()?;
        self.option_id.validate()
    }
}

/// A typed linked condition over an announced cast-cost option. `expected_selected = false`
/// supports the inverse branch without requiring clients or effects to infer a default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CastCostReceiptCondition {
    pub group_id: ChoiceId,
    pub option_id: ChoiceId,
    #[serde(default = "default_true")]
    pub expected_selected: bool,
}

fn default_true() -> bool {
    true
}

/// A face-authored modifier applied while determining that spell's total cost (CR 601.2f).
///
/// The condition vocabulary is shared with triggers, activated abilities, and conditional
/// effects so card data never reimplements public game-state queries. Winged Words uses a
/// controller-owned flying-creature condition; Purple Worm and Bone Picker can reuse the same
/// modifier with the existing creature-deaths-this-turn condition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpellCostModifier {
    /// Automatic public quantities, e.g. Witchstalker Frenzy's attackers and affinity cohorts.
    GenericReduction { amount: super::Amount },
    /// Reduce only the generic component of the selected normal or alternative mana cost.
    ConditionalGenericReduction {
        amount: u32,
        condition: GameCondition,
    },
    /// Reduce this spell's generic cost once when an announced target matches `filter`.
    /// Luminous Rebuke inspects battlefield creatures; No One Left Behind inspects graveyard cards.
    TargetMatchGenericReduction {
        amount: u32,
        filter: super::TargetMatchFilter,
    },
    /// Reduce this spell's generic cost for each matching battlefield permanent. Affinity for
    /// creatures and future affinity-style cohorts share this counted form.
    BattlefieldCountGenericReduction {
        amount_per_match: u32,
        filter: BattlefieldPermanentFilter,
        #[serde(default)]
        aggregate: super::CohortAggregate,
    },
    /// "This spell costs {N} less to cast if it's bargained" (Hamlet Glutton, Ice Out): reduce the
    /// generic cost when the caster announced this cast-cost option (CR 601.2b, 601.2f).
    CastCostGenericReduction {
        amount: u32,
        option: CastCostOptionRef,
    },
    /// "This spell costs {1} less to cast for each permanent sacrificed this way" (Rottenmouth
    /// Viper): the generic reduction repeats for each object that paid the option.
    CastCostObjectGenericReduction {
        amount_per_object: u32,
        option: CastCostOptionRef,
    },
    /// "This spell costs {W}{U} more to cast for each target beyond the first" (CR 601.2f;
    /// Officious Interrogation, Fireball with {1}). The increase is part of the total cost, so it
    /// applies to an alternative or free cast too and never changes the spell's mana value.
    IncreasePerTargetBeyondFirst { cost: ManaCost },
}

/// One modifier applied while determining an activated ability's mana cost (CR 602.2b).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActivatedCostModifier {
    /// Boseiju and Otawara reduce activation costs by a public quantity at cost determination.
    GenericReduction { amount: super::Amount },
    ConditionalGenericReduction {
        amount: u32,
        condition: GameCondition,
    },
    /// Power-up (Ninja of the Hand, Ultron Drone): while the condition holds, reduce the
    /// ability's mana cost by the source permanent's fixed generic, colored, and colorless
    /// mana symbols. Flexible source symbols remain unsupported until the payment contract can
    /// publish the reduction choices required by CR 118.7e-f.
    ConditionalSourceManaCostReduction { condition: GameCondition },
}

impl ActivatedCostModifier {
    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::GenericReduction { amount } => amount.validate_cost(false),
            Self::ConditionalGenericReduction { amount, condition } => {
                if *amount == 0 {
                    return Err("activated generic cost reduction must be nonzero".into());
                }
                condition.validate_live()
            }
            Self::ConditionalSourceManaCostReduction { condition } => condition.validate_live(),
        }
    }
}

impl SpellCostModifier {
    pub(crate) fn validate(&self) -> Result<(), String> {
        match self {
            Self::IncreasePerTargetBeyondFirst { cost } => {
                if cost.fixed_mana().is_none_or(|mana| mana.is_empty()) {
                    return Err(
                        "a per-target cost increase requires nonzero fixed mana symbols".into(),
                    );
                }
                Ok(())
            }
            Self::GenericReduction { amount } => amount.validate_cost(false),
            Self::ConditionalGenericReduction { amount, condition } => {
                if *amount == 0 {
                    return Err("conditional generic cost reduction must be nonzero".into());
                }
                condition.validate_live()
            }
            Self::TargetMatchGenericReduction { amount, filter } => {
                if *amount == 0 {
                    return Err("target-matching generic cost reduction must be nonzero".into());
                }
                filter.validate()
            }
            Self::BattlefieldCountGenericReduction {
                amount_per_match,
                filter,
                aggregate,
            } => {
                if *amount_per_match == 0 {
                    return Err("battlefield-count generic cost reduction must be nonzero".into());
                }
                if !matches!(
                    aggregate,
                    super::CohortAggregate::Count | super::CohortAggregate::DistinctNames
                ) {
                    return Err("battlefield-count generic cost reduction counts permanents or their distinct names".into());
                }
                filter.validate()
            }
            Self::CastCostGenericReduction { amount, option }
            | Self::CastCostObjectGenericReduction {
                amount_per_object: amount,
                option,
            } => {
                if *amount == 0 {
                    return Err("cast-cost generic cost reduction must be nonzero".into());
                }
                option.validate()
            }
        }
    }
}
