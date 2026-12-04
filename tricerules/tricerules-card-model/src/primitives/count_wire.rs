//! RON/JSON spelling of [`super::CountExpression`] (#548).
//!
//! In Rust every battlefield and graveyard cohort count is one `CountExpression::Cohort`. The
//! serialized form keeps the established single-zone spellings as exact shorthands, so card RON,
//! review-map typed paths and serialized snapshots stay byte-for-byte stable:
//!
//! | Shorthand | Cohort | Aggregate |
//! |---|---|---|
//! | `BattlefieldPermanents(filter)` | `Battlefield(filter)` | `Count` |
//! | `BattlefieldMaximum(filter, characteristic)` | `Battlefield(filter)` | `Maximum(characteristic)` |
//! | `BattlefieldPowerSum(filter)` | `Battlefield(filter)` | `Sum(Power)` |
//! | `GraveyardCards(owners, filter, aggregate)` | `Graveyard { owners, filter }` | `Count` / `DistinctCardTypes` / `Maximum(c)` |
//!
//! Every other cohort count is written `Cohort(cohort: .., aggregate: ..)`.
//! [`count_expression_enum`] declares `CountExpression` once and derives a private wire twin
//! with these extra variants, so the two can never drift.

use super::{
    BattlefieldPermanentFilter, Cohort, CohortAggregate, ObjectCharacteristic, RelativePlayerSet,
    ZoneCardFilter,
};
use serde::{Deserialize, Serialize};

/// The aggregate spelled inside a `GraveyardCards` shorthand. Serialization only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub(crate) enum GraveyardAggregate {
    #[default]
    CardCount,
    DistinctCardTypes,
    Maximum {
        characteristic: ObjectCharacteristic,
    },
}

impl GraveyardAggregate {
    pub(crate) fn is_card_count(&self) -> bool {
        matches!(self, Self::CardCount)
    }
}

/// A shorthand-eligible cohort count, or the canonical cohort when none fits.
pub(crate) enum CohortSpelling {
    BattlefieldPermanents {
        filter: BattlefieldPermanentFilter,
    },
    BattlefieldMaximum {
        filter: BattlefieldPermanentFilter,
        characteristic: ObjectCharacteristic,
    },
    BattlefieldPowerSum {
        filter: BattlefieldPermanentFilter,
    },
    GraveyardCards {
        owners: RelativePlayerSet,
        filter: Option<ZoneCardFilter>,
        aggregate: GraveyardAggregate,
    },
    Cohort {
        cohort: Cohort,
        aggregate: CohortAggregate,
    },
}

/// Choose the serialized spelling: the shorthand when one expresses this exact pair.
pub(crate) fn cohort_spelling(cohort: Cohort, aggregate: CohortAggregate) -> CohortSpelling {
    match (cohort, aggregate) {
        (Cohort::Battlefield(filter), CohortAggregate::Count) => {
            CohortSpelling::BattlefieldPermanents { filter }
        }
        (Cohort::Battlefield(filter), CohortAggregate::Maximum(characteristic)) => {
            CohortSpelling::BattlefieldMaximum {
                filter,
                characteristic,
            }
        }
        (Cohort::Battlefield(filter), CohortAggregate::Sum(ObjectCharacteristic::Power)) => {
            CohortSpelling::BattlefieldPowerSum { filter }
        }
        (Cohort::Graveyard { owners, filter }, CohortAggregate::Count) => {
            CohortSpelling::GraveyardCards {
                owners,
                filter,
                aggregate: GraveyardAggregate::CardCount,
            }
        }
        (Cohort::Graveyard { owners, filter }, CohortAggregate::DistinctCardTypes) => {
            CohortSpelling::GraveyardCards {
                owners,
                filter,
                aggregate: GraveyardAggregate::DistinctCardTypes,
            }
        }
        (Cohort::Graveyard { owners, filter }, CohortAggregate::Maximum(characteristic)) => {
            CohortSpelling::GraveyardCards {
                owners,
                filter,
                aggregate: GraveyardAggregate::Maximum { characteristic },
            }
        }
        (cohort, aggregate) => CohortSpelling::Cohort { cohort, aggregate },
    }
}

/// The `CohortAggregate` a `GraveyardCards` shorthand spells.
pub(crate) fn graveyard_cohort_aggregate(aggregate: GraveyardAggregate) -> CohortAggregate {
    match aggregate {
        GraveyardAggregate::CardCount => CohortAggregate::Count,
        GraveyardAggregate::DistinctCardTypes => CohortAggregate::DistinctCardTypes,
        GraveyardAggregate::Maximum { characteristic } => CohortAggregate::Maximum(characteristic),
    }
}

/// Declare `CountExpression` and its private serde twin `CountExpressionWire` from one variant
/// list. Every listed variant is mirrored 1:1; the macro adds the canonical `Cohort` variant to
/// both and the four legacy cohort shorthands to the twin only. Variants are unit or struct-like.
macro_rules! count_expression_enum {
    (
        $(#[$enum_meta:meta])*
        pub enum CountExpression {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident $({
                    $(
                        $(#[$field_meta:meta])*
                        $field:ident : $field_ty:ty
                    ),* $(,)?
                })?
            ),* $(,)?
        }
    ) => {
        $(#[$enum_meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(from = "CountExpressionWire", into = "CountExpressionWire")]
        pub enum CountExpression {
            $(
                $(#[$variant_meta])*
                $variant $({ $( $(#[$field_meta])* $field: $field_ty ),* })?,
            )*
            /// Count, or aggregate a characteristic of, a public battlefield and/or graveyard
            /// [`Cohort`]. Serialized through the single-zone shorthands where one fits
            /// (see `count_wire`).
            Cohort {
                cohort: Cohort,
                aggregate: CohortAggregate,
            },
        }

        #[derive(Serialize, Deserialize)]
        enum CountExpressionWire {
            $(
                $variant $({ $( $(#[$field_meta])* $field: $field_ty ),* })?,
            )*
            Cohort {
                cohort: Cohort,
                aggregate: CohortAggregate,
            },
            BattlefieldPermanents {
                filter: BattlefieldPermanentFilter,
            },
            BattlefieldMaximum {
                filter: BattlefieldPermanentFilter,
                characteristic: ObjectCharacteristic,
            },
            BattlefieldPowerSum {
                filter: BattlefieldPermanentFilter,
            },
            GraveyardCards {
                owners: RelativePlayerSet,
                #[serde(default)]
                filter: Option<ZoneCardFilter>,
                #[serde(
                    default,
                    skip_serializing_if = "super::count_wire::GraveyardAggregate::is_card_count"
                )]
                aggregate: super::count_wire::GraveyardAggregate,
            },
        }

        impl From<CountExpressionWire> for CountExpression {
            fn from(wire: CountExpressionWire) -> Self {
                match wire {
                    $(
                        CountExpressionWire::$variant $({ $($field),* })? => {
                            Self::$variant $({ $($field),* })?
                        }
                    )*
                    CountExpressionWire::Cohort { cohort, aggregate } => {
                        Self::Cohort { cohort, aggregate }
                    }
                    CountExpressionWire::BattlefieldPermanents { filter } => Self::Cohort {
                        cohort: Cohort::Battlefield(filter),
                        aggregate: CohortAggregate::Count,
                    },
                    CountExpressionWire::BattlefieldMaximum {
                        filter,
                        characteristic,
                    } => Self::Cohort {
                        cohort: Cohort::Battlefield(filter),
                        aggregate: CohortAggregate::Maximum(characteristic),
                    },
                    CountExpressionWire::BattlefieldPowerSum { filter } => Self::Cohort {
                        cohort: Cohort::Battlefield(filter),
                        aggregate: CohortAggregate::Sum(ObjectCharacteristic::Power),
                    },
                    CountExpressionWire::GraveyardCards {
                        owners,
                        filter,
                        aggregate,
                    } => Self::Cohort {
                        cohort: Cohort::Graveyard { owners, filter },
                        aggregate: super::count_wire::graveyard_cohort_aggregate(aggregate),
                    },
                }
            }
        }

        impl From<CountExpression> for CountExpressionWire {
            fn from(expression: CountExpression) -> Self {
                use super::count_wire::CohortSpelling;
                match expression {
                    $(
                        CountExpression::$variant $({ $($field),* })? => {
                            Self::$variant $({ $($field),* })?
                        }
                    )*
                    CountExpression::Cohort { cohort, aggregate } => {
                        match super::count_wire::cohort_spelling(cohort, aggregate) {
                            CohortSpelling::BattlefieldPermanents { filter } => {
                                Self::BattlefieldPermanents { filter }
                            }
                            CohortSpelling::BattlefieldMaximum {
                                filter,
                                characteristic,
                            } => Self::BattlefieldMaximum {
                                filter,
                                characteristic,
                            },
                            CohortSpelling::BattlefieldPowerSum { filter } => {
                                Self::BattlefieldPowerSum { filter }
                            }
                            CohortSpelling::GraveyardCards {
                                owners,
                                filter,
                                aggregate,
                            } => Self::GraveyardCards {
                                owners,
                                filter,
                                aggregate,
                            },
                            CohortSpelling::Cohort { cohort, aggregate } => {
                                Self::Cohort { cohort, aggregate }
                            }
                        }
                    }
                }
            }
        }
    };
}
pub(crate) use count_expression_enum;
