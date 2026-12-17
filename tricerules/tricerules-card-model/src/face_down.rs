//! CR 708.2: a face-down spell or permanent has only the characteristics listed by the ability
//! or rule that made it face down. Most of those lists are a nameless, colorless 2/2 creature
//! with no text (manifest, morph; CR 708.2a). Disguise (CR 702.168a) and cloak (CR 701.58a)
//! list the same 2/2 *with ward {2}*, and ward is a triggered ability (CR 702.21a), so it needs
//! an authored definition and compiled Program like any printed ward.
//!
//! The registry loads [`FACE_DOWN_WARD_2_RON`] into its definition namespace beside tokens:
//! like a token it is a characteristic definition that is never a deck card, but no effect
//! creates it. The engine reads only its triggered abilities, and only while an object is face
//! down under a disguise (or, later, cloak) effect.

/// Definition id of the face-down 2/2 with ward {2}.
pub const FACE_DOWN_WARD_2_ID: &str = "face_down_ward_2";

/// Embedded rules definition. `name` is never displayed: face-down objects have no name.
pub(crate) const FACE_DOWN_WARD_2_RON: &str = r#"(
  id: "face_down_ward_2",
  name: "Face-Down Ward 2",
  face_id: "face_down_ward_2",
  types: ["Creature"],
  power: 2,
  toughness: 2,
  triggered_abilities: [(
    ability_id: "ward",
    presentation: Fallback,
    trigger: WheneverSelfBecomesTarget(source: SpellOrAbility, source_controller: Opponent),
    program: Some((body: (steps: [
      (id: "ward", kind: Perform(CounterTriggeringStackObjectUnlessPays(cost: Mana("{2}")))),
    ]))),
  )],
)"#;
