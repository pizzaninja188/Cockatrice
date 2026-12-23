#![allow(unused_imports)]
//! Registry conformance for the queue-v191 three-family batch:
//!
//! * `q191-01-spell-effect-compositions`: Common Bond, Gone Missing, Hearts on Fire,
//!   Rain of Thorns, Reverberate.
//! * `q191-02-keyword-compositions`: Dig Site Inventory, Expunge, Radstorm, Timeless Dragon.
//! * `q191-03-permanent-ability-compositions`: Kor Firewalker, Maro, Skyclave Pick-Axe,
//!   Sonic Screwdriver.
//!
//! Every name, cost, type line, color, mana value, body and fingerprint below is printed data
//! from the pinned Scryfall bulk or printed Oracle text, never a value read back from the
//! definition under test.
use tricerules_cards::primitives::{
    AbilityCost, AbilitySourceZone, ActivationTiming, Amount, CardTypeFilter, CastTriggerPlayer,
    CombatRestrictionScope, CompiledInstructionKind, ConditionPlayerSet, CountExpression,
    CounterKind, EffectSubject, InstructionKind, LibraryPlacement, ManaAmount, ObjectFilter,
    PermanentEventFilter, PermanentTypeFilter, ProtectionQuality, RelativePlayerSet,
    ResolutionCost, SpellCastFilter, SpellEffectKind, SpellKeyword, TargetKind,
    TargetObjectExclusion, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, CharacteristicDefiningAbility, Color,
    Keyword, Layout, ManaCost, ProgramOwnerId,
};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn cost(text: &str) -> ManaCost {
    ManaCost::parse(text).expect("printed mana cost")
}

#[test]
fn q191_timeless_dragon_token_carries_exact_modified_copy_values() {
    let token_id = "timeless_dragon_b_4_4_zombie_eternalized";
    assert!(registry::global().is_token(token_id));
    let token = definition(token_id);
    assert_eq!(token.name, "Timeless Dragon");
    assert_eq!(token.face_count(), 1);
    let f = token.primary_face();
    assert_eq!(f.mana_cost.to_string(), "", "token has no mana cost");
    assert_eq!(f.mana_cost.mana_value(), 0, "token mana value 0");
    assert_eq!(f.colors(), [Color::Black], "token is black");
    assert_eq!(
        f.types.iter().map(String::as_str).collect::<Vec<_>>(),
        ["Creature", "Dragon", "Zombie"]
    );
    assert_eq!(f.power, Some(4));
    assert_eq!(f.toughness, Some(4));
    assert_eq!(f.keywords, [Keyword::Flying]);
    let [plainscycling, eternalize] = f.activated_abilities.as_slice() else {
        panic!("token retains both printed activated abilities");
    };
    assert_eq!(plainscycling.source_zone, AbilitySourceZone::Hand);
    assert_eq!(plainscycling.presentation, AbilityPresentation::Fallback);
    assert_eq!(eternalize.source_zone, AbilitySourceZone::Graveyard);
    assert_eq!(eternalize.presentation, AbilityPresentation::Fallback);
    assert_eq!(
        eternalize.costs,
        [AbilityCost::Mana(cost("{2}{W}{W}")), AbilityCost::ExileSelf]
    );
    assert_eq!(eternalize.timing, ActivationTiming::SorcerySpeed);
    assert!(matches!(
        eternalize.effect.as_slice(),
        [SpellEffectKind::CreateTokens { token, count, .. }]
            if token == token_id && *count == Amount::Fixed(1)
    ));
}
