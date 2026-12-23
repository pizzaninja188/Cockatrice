//! Registry and presentation conformance for issue #323.
//!
//! The eight exact generator templates must register the eight reviewed Standard identities with
//! their complete typed payloads: CR 701.7 mass destruction, CR 701.6/118.12a the {2} unless-pays
//! counter, CR 702.4 double strike, CR 111.10a the predefined Treasure, CR 701.23/614.1d the
//! basic-land search onto the battlefield tapped, CR 611.3 the trample anthem excluding the
//! source, CR 509.1b the unblockable grant, and CR 509.1b the single-blocker maximum.

use tricerules_cards::primitives::{
    CombatRestriction, PlayerRecipient, SpellEffectKind, StaticAbilityDef,
};
use tricerules_cards::{AbilityPresentation, Amount, Color, TriggerCondition};

fn treasure_effect() -> SpellEffectKind {
    SpellEffectKind::CreateTokens {
        token: "treasure".into(),
        count: Amount::Fixed(1),
        who: PlayerRecipient::Controller,
        tapped: false,
        sacrifice_timing: None,
        power_toughness: None,
    }
}

#[test]
fn issue_323_professional_wrestler_keeps_treasure_and_max_one_blocker() {
    let definition = tricerules_cards::registry::global()
        .get("professional_wrestler")
        .expect("Professional Wrestler");
    let face = definition.primary_face();
    assert_eq!(face.face_id.as_str(), "professional_wrestler");
    assert_eq!(face.mana_cost.to_string(), "{3}{G}");
    assert_eq!(face.types, ["Creature", "Human", "Warrior", "Performer"]);
    assert_eq!((face.power, face.toughness), (Some(4), Some(4)));
    assert_eq!(face.colors(), vec![Color::Green]);
    assert!(face.spell_effect.is_empty());

    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Professional Wrestler must have exactly one ETB ability");
    };
    assert_eq!(ability.ability_id.as_str(), "triggered_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!ability.may);
    assert!(ability.intervening_if.is_none());
    assert!(ability.targeting.is_none());
    assert_eq!(ability.effect, [treasure_effect()]);

    let [restriction] = face.static_abilities.as_slice() else {
        panic!("Professional Wrestler must have exactly one static ability");
    };
    assert_eq!(restriction.ability_id.as_str(), "static_01");
    assert_eq!(
        restriction.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        restriction.definition,
        StaticAbilityDef::SelfCombatRestriction {
            restriction: CombatRestriction {
                maximum_blockers: Some(1),
                ..CombatRestriction::default()
            },
            condition: None,
        }
    );
}
