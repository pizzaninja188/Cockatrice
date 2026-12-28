//! Generic data-driven vocabulary used by card definitions.
//!
//! The submodules group effects, targeting, costs, abilities, and keywords while the
//! re-exports below preserve the established `primitives::X` API and RON serde shapes.

mod abilities;
mod amounts;
mod cohorts;
mod conditions;
mod costs;
mod count_wire;
mod craft;
mod effects;
mod graveyard_keywords;
mod keywords;
mod linked_choice;
mod mana_choice;
mod presentation;
mod program;
mod target_prompt;
mod targeting;

pub use abilities::*;
pub use amounts::*;
pub use cohorts::*;
pub use conditions::*;
pub use costs::*;
pub use craft::*;
pub use effects::*;
pub use graveyard_keywords::*;
pub use keywords::*;
pub use linked_choice::*;
pub use mana_choice::ManaChoice;
pub use program::*;
pub use targeting::*;
pub(crate) use targeting::{
    is_private_affected_player_discard_profile, program_effect_target_roles,
};

#[cfg(test)]
pub(crate) mod tests;
