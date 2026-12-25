//! CR 702.179: speed is a value a player can have. A player with 1 or more speed has one
//! inherent triggered ability that the rules define (CR 702.179d). It has no source and is
//! controlled by that player, so no card authors it: this module owns its only definition.
//!
//! The registry loads [`SPEED_RULE_RON`] into its definition namespace beside the CR 708.2
//! face-down definition (see [`crate::face_down`]), so the ability is validated and presented
//! exactly like an authored one. It is never a deck card, and no effect creates it.

use crate::{CardDefinition, TokenDefinition, TriggeredAbilityDef};
use std::sync::OnceLock;

/// CR 702.179e: a player whose speed is 4 has max speed.
pub const MAX_SPEED: u32 = 4;

/// Definition id of the rules' own speed ability.
pub const SPEED_RULE_ID: &str = "speed_rule";

/// The name shown on the stack for an ability that has no source.
pub const SPEED_RULE_NAME: &str = "Speed";

/// Why the registry rejects this trigger on a card or token.
pub(crate) const INHERENT_SPEED_IS_RULES_OWNED: &str =
    "the inherent speed trigger belongs to a player (CR 702.179d); a card has StartYourEngines";

/// "Whenever one or more opponents lose life during your turn, if your speed is less than 4,
/// your speed increases by 1. This ability triggers only once each turn."
pub(crate) const SPEED_RULE_RON: &str = r#"(
  id: "speed_rule",
  name: "Speed",
  face_id: "speed_rule",
  types: ["Enchantment"],
  triggered_abilities: [(
    ability_id: "speed",
    presentation: Fallback,
    trigger: InherentSpeed,
    intervening_if: Some(Quantity(count: ControllerSpeed, max: Some(3))),
    max_triggers_per_turn: Some(1),
    once_each_turn_action: false,
    effect: [IncreaseSpeed(amount: 1)],
  )],
)"#;

/// The inherent speed ability (CR 702.179d).
pub fn inherent_speed_ability() -> &'static TriggeredAbilityDef {
    static DEFINITION: OnceLock<CardDefinition> = OnceLock::new();
    &DEFINITION
        .get_or_init(|| {
            crate::registry::RON_OPTS
                .from_str::<TokenDefinition>(SPEED_RULE_RON)
                .expect("embedded speed rule parses")
                .to_card_def()
        })
        .primary_face()
        .triggered_abilities[0]
}
