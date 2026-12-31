//! Cohort × aggregate counts: one shape for "count / distinct / sum / greatest among" a public
//! group of objects, on the battlefield, in graveyards, or both (#548).
//!
//! A cohort selects objects and reads each one's derived characteristics in its zone: the
//! battlefield through the layer pipeline, a graveyard through each card's characteristics there
//! (CR 604.3 characteristic-defining abilities included). An aggregate reduces those
//! characteristics to one public number. RON keeps the established single-zone spellings
//! (`BattlefieldPermanents`, `BattlefieldMaximum`, `BattlefieldPowerSum`, `GraveyardCards`) as
//! exact shorthands; `Cohort(..)` is written only for shapes no shorthand covers, such as a union.

use super::*;
use serde::{Deserialize, Serialize};

/// A public group of objects read by a [`CountExpression::Cohort`] count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cohort {
    /// Permanents matching a battlefield filter, with fully derived characteristics.
    Battlefield(BattlefieldPermanentFilter),
    /// Cards in the selected players' graveyards, with their derived graveyard characteristics.
    Graveyard {
        owners: RelativePlayerSet,
        #[serde(default)]
        filter: Option<ZoneCardFilter>,
    },
    /// Every member of two or more single-zone cohorts, reduced together: "creatures you control
    /// and creature cards in your graveyard" (Ambitious Dragonborn, Skanos Dragonheart, Dragon
    /// Man, Reformed Robot).
    Union(Vec<Cohort>),
    /// Permanents matching a battlefield filter other than one bound object: Valakut, the Molten
    /// Pinnacle's "five other Mountains" leaves out the Mountain whose entry triggered it. Only the
    /// exact bound object generation is left out; an unbound reference makes a predicate false
    /// rather than counting every match.
    BattlefieldExcept {
        filter: BattlefieldPermanentFilter,
        except: CohortExcludedObject,
    },
}

/// The one object a [`Cohort::BattlefieldExcept`] leaves out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CohortExcludedObject {
    /// The exact object generation observed by the trigger event (CR 603.4): available to an
    /// intervening-if check and to the triggered ability's resolution, and nowhere else.
    ObservedObject,
}

/// The one public number a [`Cohort`] reduces to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CohortAggregate {
    /// How many objects the cohort holds.
    #[default]
    Count,
    /// How many different names among them (Fungal Colossus).
    DistinctNames,
    /// How many different card types among them (delirium; Broodspinner, Peer Past the Veil).
    DistinctCardTypes,
    /// How many different permanent types among them (CR 110.4), so never instant, sorcery or
    /// kindred (Matzalantli, the Great Door; Korvold, Gleeful Glutton).
    DistinctPermanentTypes,
    /// How many of the five colors appear among them; colorless isn't one (CR 105.2; Earthen Ally,
    /// Faeburrow Elder).
    DistinctColors,
    /// How many counters of one kind are on them together. Counters aren't characteristics, so this
    /// reads no layer (Toph, the Blind Bandit; Fungal Behemoth).
    CounterSum(super::CounterKind),
    /// The signed total of one characteristic (Ghalta, Primal Hunger; Volcanic Salvo). Negative
    /// values subtract; a consumer clamps the final amount (CR 107.1b).
    Sum(ObjectCharacteristic),
    /// How many different values of one characteristic: "three or more creatures with different
    /// powers" is at least 3 (every coven ability, Candletrap), and Celebrate the Harvest counts
    /// them. Signed values stay distinct, and an object without the characteristic adds none.
    Distinct(ObjectCharacteristic),
    /// The greatest value of one characteristic, signed until the consumer's final amount
    /// (CR 107.1b). An empty cohort is 0, and an object without the characteristic contributes
    /// nothing.
    Maximum(ObjectCharacteristic),
}

impl CohortAggregate {
    /// The characteristic this aggregate reads beyond membership, if any.
    pub fn characteristic(self) -> Option<ObjectCharacteristic> {
        match self {
            Self::Sum(characteristic)
            | Self::Distinct(characteristic)
            | Self::Maximum(characteristic) => Some(characteristic),
            Self::Count
            | Self::DistinctNames
            | Self::DistinctCardTypes
            | Self::DistinctPermanentTypes
            | Self::DistinctColors
            | Self::CounterSum(_) => None,
        }
    }

    /// Whether this aggregate reads power or toughness, which outside the battlefield needs each
    /// card's whole layer pipeline, power/toughness-defining abilities included (CR 604.3).
    pub fn reads_power_or_toughness(self) -> bool {
        matches!(
            self.characteristic(),
            Some(ObjectCharacteristic::Power | ObjectCharacteristic::Toughness)
        )
    }

    /// The CR 613.1 layer this aggregate reads beyond membership.
    fn read_layer(self) -> Option<CharacteristicLayer> {
        match self {
            Self::Count | Self::CounterSum(_) => None,
            Self::DistinctColors => Some(CharacteristicLayer::Color),
            Self::DistinctNames => Some(CharacteristicLayer::Text),
            Self::DistinctCardTypes | Self::DistinctPermanentTypes => {
                Some(CharacteristicLayer::Type)
            }
            Self::Sum(characteristic)
            | Self::Distinct(characteristic)
            | Self::Maximum(characteristic) => Some(match characteristic {
                ObjectCharacteristic::Power | ObjectCharacteristic::Toughness => {
                    CharacteristicLayer::PowerToughness
                }
                ObjectCharacteristic::ManaValue => CharacteristicLayer::Copy,
            }),
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Count => "Count",
            Self::DistinctNames => "DistinctNames",
            Self::DistinctCardTypes => "DistinctCardTypes",
            Self::DistinctPermanentTypes => "DistinctPermanentTypes",
            Self::DistinctColors => "DistinctColors",
            Self::CounterSum(_) => "CounterSum",
            Self::Sum(ObjectCharacteristic::Power) => "Sum(Power)",
            Self::Sum(ObjectCharacteristic::Toughness) => "Sum(Toughness)",
            Self::Sum(ObjectCharacteristic::ManaValue) => "Sum(ManaValue)",
            Self::Distinct(_) => "Distinct",
            Self::Maximum(_) => "Maximum",
        }
    }
}

impl Cohort {
    /// The single-zone cohorts this cohort reads: itself, or each member of a union.
    pub fn zones(&self) -> &[Cohort] {
        match self {
            Self::Union(members) => members,
            single => std::slice::from_ref(single),
        }
    }

    /// Whether any member reads the battlefield.
    pub fn reads_battlefield(&self) -> bool {
        self.zones().iter().any(|member| {
            matches!(
                member,
                Self::Battlefield(_) | Self::BattlefieldExcept { .. }
            )
        })
    }

    /// Whether any member reads graveyards.
    pub fn reads_graveyard(&self) -> bool {
        self.zones()
            .iter()
            .any(|member| matches!(member, Self::Graveyard { .. }))
    }

    /// Whether this cohort needs the trigger's event-observed object.
    pub fn references_observed_object(&self) -> bool {
        self.zones().iter().any(|member| {
            matches!(
                member,
                Self::BattlefieldExcept {
                    except: CohortExcludedObject::ObservedObject,
                    ..
                }
            )
        })
    }

    /// The battlefield filter of a single-zone battlefield member.
    fn battlefield_filter(&self) -> Option<&BattlefieldPermanentFilter> {
        match self {
            Self::Battlefield(filter) | Self::BattlefieldExcept { filter, .. } => Some(filter),
            Self::Graveyard { .. } | Self::Union(_) => None,
        }
    }

    /// Validate the cohort's shape and filters, and that a named card needs this aggregate over
    /// this cohort. Each admitted pair below has shipped or named users; any other pair needs
    /// its own name-two evidence before it is admitted.
    pub(crate) fn validate(&self, aggregate: CohortAggregate) -> Result<(), String> {
        match self {
            Self::Battlefield(filter) => {
                filter.validate()?;
                match aggregate {
                    CohortAggregate::Count
                    | CohortAggregate::DistinctNames
                    | CohortAggregate::DistinctColors
                    | CohortAggregate::Sum(ObjectCharacteristic::Power)
                    | CohortAggregate::Distinct(ObjectCharacteristic::Power)
                    | CohortAggregate::Maximum(_) => Ok(()),
                    CohortAggregate::CounterSum(counter) => counter.validate(),
                    other => Err(unadmitted(other, "a battlefield cohort")),
                }
            }
            Self::BattlefieldExcept { filter, .. } => {
                filter.validate()?;
                match aggregate {
                    CohortAggregate::Count => Ok(()),
                    other => Err(unadmitted(other, "a battlefield cohort except one object")),
                }
            }
            Self::Graveyard { filter, .. } => {
                filter.as_ref().map_or(Ok(()), ZoneCardFilter::validate)?;
                match aggregate {
                    CohortAggregate::Count
                    | CohortAggregate::DistinctCardTypes
                    | CohortAggregate::DistinctPermanentTypes
                    | CohortAggregate::Maximum(_) => Ok(()),
                    other => Err(unadmitted(other, "a graveyard cohort")),
                }
            }
            Self::Union(members) => {
                if members.len() < 2 {
                    return Err("a Union cohort requires at least two member cohorts".into());
                }
                if members
                    .iter()
                    .any(|member| matches!(member, Self::Union(_)))
                {
                    return Err("a Union cohort's members must be single-zone cohorts".into());
                }
                if members
                    .iter()
                    .any(|member| matches!(member, Self::BattlefieldExcept { .. }))
                {
                    return Err(
                        "a BattlefieldExcept member of a Union cohort needs a named card before it is admitted"
                            .into(),
                    );
                }
                if !matches!(aggregate, CohortAggregate::Maximum(_)) {
                    return Err(unadmitted(aggregate, "a Union cohort"));
                }
                members
                    .iter()
                    .try_for_each(|member| member.validate(aggregate))
            }
        }
    }

    /// The deepest characteristic layer `aggregate` over this cohort reads in each zone. A
    /// battlefield member reads its filter's layer ([`BattlefieldPermanentFilter::read_layer`])
    /// and what the aggregate reads: power or toughness (layer 7), names (layer 3) or mana value
    /// (layer 1). A graveyard power or toughness reads layer 7 of the graveyard cards and,
    /// through their characteristic-defining abilities (CR 604.3), the battlefield through
    /// layer 5, which is as far as a CDA's own count may read; other graveyard readings are
    /// reported as layer 5, since only graveyard P/T is policed. A union reads what each member
    /// reads.
    pub(crate) fn layered_reads(&self, aggregate: CohortAggregate) -> LayeredReads {
        self.zones()
            .iter()
            .map(|member| match member {
                Self::Battlefield(filter) | Self::BattlefieldExcept { filter, .. } => {
                    LayeredReads::battlefield(filter.read_layer().max(aggregate.read_layer()))
                }
                Self::Graveyard { .. } if aggregate.reads_power_or_toughness() => LayeredReads {
                    battlefield: Some(CharacteristicLayer::Color),
                    graveyard: Some(CharacteristicLayer::PowerToughness),
                },
                Self::Graveyard { .. } => LayeredReads {
                    battlefield: None,
                    graveyard: Some(CharacteristicLayer::Color),
                },
                Self::Union(_) => LayeredReads::default(),
            })
            .fold(LayeredReads::default(), LayeredReads::union)
    }

    /// Whether any player selector names a chosen target.
    pub(crate) fn references_targeted_player(&self) -> bool {
        fn battlefield(filter: &BattlefieldPermanentFilter) -> bool {
            matches!(filter.controllers, RelativePlayerSet::TargetedPlayer { .. })
                || filter
                    .any_of
                    .as_ref()
                    .is_some_and(|branches| branches.iter().any(battlefield))
        }
        self.zones().iter().any(|member| match member {
            Self::Graveyard { owners, .. } => {
                matches!(owners, RelativePlayerSet::TargetedPlayer { .. })
            }
            other => other.battlefield_filter().is_some_and(battlefield),
        })
    }
}

fn unadmitted(aggregate: CohortAggregate, cohort: &str) -> String {
    format!(
        "{} over {cohort} needs a named card before it is admitted",
        aggregate.description()
    )
}

impl CountExpression {
    /// `aggregate` over permanents matching a battlefield filter.
    pub fn battlefield(filter: BattlefieldPermanentFilter, aggregate: CohortAggregate) -> Self {
        Self::Cohort {
            cohort: Cohort::Battlefield(filter),
            aggregate,
        }
    }

    /// `aggregate` over the selected owners' graveyard cards matching `filter`.
    pub fn graveyard(
        owners: RelativePlayerSet,
        filter: Option<ZoneCardFilter>,
        aggregate: CohortAggregate,
    ) -> Self {
        Self::Cohort {
            cohort: Cohort::Graveyard { owners, filter },
            aggregate,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ambitious Dragonborn: "creatures you control and creature cards in your graveyard".
    const DRAGONBORN: &str = "Cohort(cohort: Union([\
        Battlefield((controllers: Controller, matching: (kind: Creature))), \
        Graveyard(owners: Controller, filter: Some((card_type: Some(Creature))))]), \
        aggregate: Maximum(Power))";
    /// Dragon Man, Reformed Robot: "noncreature permanents you control and noncreature cards in
    /// your graveyard", by mana value.
    const DRAGON_MAN: &str = "Cohort(cohort: Union([\
        Battlefield((controllers: Controller, matching: (kind: AnyPermanent, excluded_permanent_types: [Creature]))), \
        Graveyard(owners: Controller, filter: Some((excluded_card_types: [Creature])))]), \
        aggregate: Maximum(ManaValue))";

    fn count(ron_text: &str) -> CountExpression {
        ron::from_str(ron_text).unwrap_or_else(|error| panic!("{ron_text}: {error}"))
    }

    fn union(members: Vec<Cohort>, aggregate: CohortAggregate) -> CountExpression {
        CountExpression::Cohort {
            cohort: Cohort::Union(members),
            aggregate,
        }
    }

    fn creatures_you_control() -> Cohort {
        let CountExpression::Cohort { cohort, .. } = count(
            "BattlefieldPermanents(filter: (controllers: Controller, matching: (kind: Creature)))",
        ) else {
            unreachable!("a shorthand loads as a cohort");
        };
        cohort
    }

    fn creature_cards_in_your_graveyard() -> Cohort {
        Cohort::Graveyard {
            owners: RelativePlayerSet::Controller,
            filter: Some(ZoneCardFilter {
                card_type: Some(CardTypeFilter::Creature),
                ..Default::default()
            }),
        }
    }

    #[test]
    fn union_round_trips_as_a_cohort_and_single_zones_keep_their_shorthands() {
        let dragonborn = count(DRAGONBORN);
        assert_eq!(
            dragonborn,
            union(
                vec![creatures_you_control(), creature_cards_in_your_graveyard()],
                CohortAggregate::Maximum(ObjectCharacteristic::Power),
            )
        );
        let serialized = ron::to_string(&dragonborn).expect("serialize");
        assert!(serialized.starts_with("Cohort("), "{serialized}");
        assert_eq!(count(&serialized), dragonborn);

        for (written, shorthand) in [
            (
                "Cohort(cohort: Graveyard(owners: Controller), aggregate: Count)",
                "GraveyardCards(owners:Controller,filter:None)",
            ),
            (
                "Cohort(cohort: Battlefield((controllers: Controller)), aggregate: Sum(Power))",
                "BattlefieldPowerSum(filter:(controllers:Controller,any_of:None,exclude_source:false))",
            ),
        ] {
            let expression = count(written);
            assert_eq!(ron::to_string(&expression).expect("serialize"), shorthand);
            assert_eq!(count(shorthand), expression);
        }
    }

    #[test]
    fn validation_admits_only_named_cohort_aggregate_pairs() {
        assert_eq!(count(DRAGONBORN).validate(), Ok(()));
        assert_eq!(count(DRAGON_MAN).validate(), Ok(()));

        let maximum = CohortAggregate::Maximum(ObjectCharacteristic::Power);
        let rejected = [
            (union(vec![], maximum), "at least two"),
            (
                union(vec![creatures_you_control()], maximum),
                "at least two",
            ),
            (
                union(
                    vec![
                        creatures_you_control(),
                        Cohort::Union(vec![
                            creatures_you_control(),
                            creature_cards_in_your_graveyard(),
                        ]),
                    ],
                    maximum,
                ),
                "single-zone",
            ),
            (
                union(
                    vec![creatures_you_control(), creature_cards_in_your_graveyard()],
                    CohortAggregate::Count,
                ),
                "Count over a Union cohort needs a named card",
            ),
            (
                CountExpression::Cohort {
                    cohort: creature_cards_in_your_graveyard(),
                    aggregate: CohortAggregate::Sum(ObjectCharacteristic::Power),
                },
                "Sum(Power) over a graveyard cohort",
            ),
            (
                CountExpression::Cohort {
                    cohort: creatures_you_control(),
                    aggregate: CohortAggregate::Sum(ObjectCharacteristic::ManaValue),
                },
                "Sum(ManaValue) over a battlefield cohort",
            ),
            (
                CountExpression::Cohort {
                    cohort: creatures_you_control(),
                    aggregate: CohortAggregate::DistinctCardTypes,
                },
                "DistinctCardTypes over a battlefield cohort",
            ),
        ];
        for (expression, expected) in rejected {
            let error = expression.validate().expect_err("unadmitted cohort");
            assert!(error.contains(expected), "{error}");
        }
    }

    #[test]
    fn a_union_reads_what_each_member_reads() {
        assert_eq!(
            count(DRAGONBORN).layered_reads(),
            LayeredReads {
                battlefield: Some(CharacteristicLayer::PowerToughness),
                graveyard: Some(CharacteristicLayer::PowerToughness),
            }
        );
        assert_eq!(
            count(DRAGON_MAN).layered_reads(),
            LayeredReads {
                battlefield: Some(CharacteristicLayer::Type),
                graveyard: Some(CharacteristicLayer::Color),
            }
        );
    }

    #[test]
    fn static_consumers_check_a_union_against_every_member() {
        // Dragon Man's power is a CDA (CR 604.3) over mana values only: no CR 613.8 dependency.
        assert_eq!(
            count(DRAGON_MAN).validate_static_count(StaticReadConsumer::CharacteristicDefining),
            Ok(())
        );
        let dragonborn = count(DRAGONBORN);
        for consumer in [
            StaticReadConsumer::CharacteristicDefining,
            StaticReadConsumer::BattlefieldPtModifier,
            StaticReadConsumer::LayeredEffectCondition {
                writes: CharacteristicLayer::Type,
            },
        ] {
            let error = dragonborn
                .validate_static_count(consumer)
                .expect_err("battlefield power has no CR 613.8 ordering yet");
            assert!(error.contains("battlefield"), "{error}");
        }
    }

    #[test]
    fn a_greatest_value_condition_needs_a_positive_lower_bound() {
        let condition = |min| GameCondition::Quantity {
            count: count(DRAGONBORN),
            min,
            max: None,
        };
        assert_eq!(condition(Some(4)).validate(), Ok(()));
        assert!(condition(None)
            .validate()
            .expect_err("an empty cohort has no greatest value")
            .contains("positive min"));
    }
}
