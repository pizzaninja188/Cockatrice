//! Registry and presentation conformance for issue #336.
//!
//! The eight generated Standard identities must register with their complete typed payloads:
//! CR 611.2a/514.2 the asymmetric -4/-0 pump on the Adventure face; CR 601.2f/118.7a the
//! Wizard-gated generic cost reduction; CR 602.2/601.2h the printed-cost activated draw; CR 404/701.13
//! the {2}, {T} graveyard exile; CR 603.6/701.14 the optional fight; CR 603.6/404.2 the optional
//! graveyard return; CR 603.6/701.8 the optional artifact-or-enchantment destroy; and
//! CR 111.10a/603.6 the Equipment entry Treasure alongside its +1/+1 and Equip.

use tricerules_cards::primitives::{
    BattlefieldCreatureCountFilter, CardTypeFilter, GameCondition, GraveyardDestination,
    GraveyardFilter, GraveyardOwner, ObjectFilter, PlayerRecipient, RelativePlayerSet,
    SpellCostModifier, StaticAbilityDef, TargetController, TargetKind, ZoneCardFilter,
};
use tricerules_cards::{
    AbilityCost, AbilityPresentation, Amount, CharacteristicDefiningAbility, Color, Keyword,
    ManaCost, SpellEffectKind, TriggerCondition,
};

#[test]
fn issue_336_arcane_epiphany_reduces_only_with_a_controlled_wizard() {
    let definition = tricerules_cards::registry::global()
        .get("arcane_epiphany")
        .expect("Arcane Epiphany");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{U}{U}");
    assert_eq!(face.types, ["Instant"]);
    assert_eq!(face.colors(), vec![Color::Blue]);
    assert_eq!(
        face.cost_modifiers,
        [SpellCostModifier::ConditionalGenericReduction {
            amount: 1,
            condition: GameCondition::Quantity {
                count: tricerules_cards::primitives::CountExpression::BattlefieldCreatures {
                    filter: BattlefieldCreatureCountFilter {
                        controllers: RelativePlayerSet::Controller,
                        matching: Box::new(tricerules_cards::primitives::ObjectFilter {
                            kind: tricerules_cards::primitives::TargetKind::Creature,
                            required_subtypes: vec!["Wizard".into()],
                            ..tricerules_cards::primitives::ObjectFilter::default()
                        }),
                        ..BattlefieldCreatureCountFilter::default()
                    }
                },
                min: Some(1),
                max: None
            },
        }]
    );
    assert_eq!(
        face.spell_effect,
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(3),
        }]
    );
}

#[test]
fn issue_336_spectral_sailor_keeps_flash_flying_and_the_printed_draw_cost() {
    let definition = tricerules_cards::registry::global()
        .get("spectral_sailor")
        .expect("Spectral Sailor");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{U}");
    assert_eq!(face.types, ["Creature", "Spirit", "Pirate"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(1)));
    assert_eq!(face.colors(), vec![Color::Blue]);
    assert_eq!(face.keywords, [Keyword::Flash, Keyword::Flying]);
    assert!(face.triggered_abilities.is_empty());
    assert!(face.static_abilities.is_empty());

    let [ability] = face.activated_abilities.as_slice() else {
        panic!("Spectral Sailor must have exactly one activated ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        ability.costs,
        [AbilityCost::Mana(
            ManaCost::parse("{3}{U}").expect("fixed mana cost")
        )]
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::Draw {
            who: PlayerRecipient::Controller,
            count: Amount::Fixed(1),
        }]
    );
    assert!(ability.targeting.is_none());
}

#[test]
fn issue_336_magic_pot_exiles_any_graveyard_card_and_keeps_its_dies_treasure() {
    let definition = tricerules_cards::registry::global()
        .get("magic_pot")
        .expect("Magic Pot");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}");
    assert_eq!(face.types, ["Artifact", "Creature", "Goblin", "Construct"]);
    assert_eq!((face.power, face.toughness), (Some(1), Some(4)));

    let [ability] = face.activated_abilities.as_slice() else {
        panic!("Magic Pot must have exactly one activated ability");
    };
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.costs,
        [
            AbilityCost::Mana(ManaCost::parse("{2}").expect("fixed mana cost")),
            AbilityCost::Tap,
        ]
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::MoveGraveyardCards {
            filter: GraveyardFilter {
                owner: GraveyardOwner::AnyPlayer,
                ..GraveyardFilter::default()
            },
            destination: GraveyardDestination::Exile,
            linked_exile_id: None,
            entry_modifiers: Vec::new(),
            modified_cards: None,
            one_to_battlefield: None,
            attached_to: None,
        }]
    );
    let targeting = ability.targeting.as_ref().expect("exile target group");
    let [group] = targeting.groups.as_slice() else {
        panic!("Magic Pot must own exactly one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(
        crate::common::compiled_legacy_target_prompt(&ability.effect, Some(targeting), 0),
        "Choose target card from a graveyard"
    );

    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("Magic Pot must keep exactly one dies trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfDies);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        trigger.effect,
        [SpellEffectKind::CreateTokens {
            token: "treasure".into(),
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }]
    );
    assert!(trigger.targeting.is_none());
    assert!(!trigger.may);
}

#[test]
fn issue_336_graveshifter_keeps_changeling_and_the_optional_return() {
    let definition = tricerules_cards::registry::global()
        .get("graveshifter")
        .expect("Graveshifter");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{3}{B}");
    assert_eq!(face.types, ["Creature", "Shapeshifter"]);
    assert_eq!((face.power, face.toughness), (Some(2), Some(2)));
    assert_eq!(face.colors(), vec![Color::Black]);
    assert!(face.activated_abilities.is_empty());
    assert!(face.static_abilities.is_empty());

    let [changing] = face.characteristic_defining_abilities.as_slice() else {
        panic!("Graveshifter must keep exactly its Changeling CDA");
    };
    assert_eq!(changing.ability_id.as_str(), "characteristic_01");
    assert_eq!(
        changing.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        changing.definition,
        CharacteristicDefiningAbility::Changeling
    );

    let [ability] = face.triggered_abilities.as_slice() else {
        panic!("Graveshifter must have exactly one triggered ability");
    };
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(ability.may);
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert_eq!(
        ability.effect,
        [SpellEffectKind::MoveGraveyardCards {
            filter: GraveyardFilter {
                owner: GraveyardOwner::Controller,
                card: Some(ZoneCardFilter {
                    card_type: Some(CardTypeFilter::Creature),
                    ..ZoneCardFilter::default()
                }),
                ..GraveyardFilter::default()
            },
            destination: GraveyardDestination::Hand,
            linked_exile_id: None,
            entry_modifiers: Vec::new(),
            modified_cards: None,
            one_to_battlefield: None,
            attached_to: None,
        }]
    );
    let targeting = ability.targeting.as_ref().expect("return target group");
    let [group] = targeting.groups.as_slice() else {
        panic!("Graveshifter must own exactly one target group");
    };
    assert_eq!((group.min, group.max), (1, 1));
    assert_eq!(
        crate::common::compiled_legacy_target_prompt(&ability.effect, Some(targeting), 0),
        "Choose target creature card from your graveyard"
    );
}

#[test]
fn issue_336_gold_pan_keeps_treasure_anthem_and_equip() {
    let definition = tricerules_cards::registry::global()
        .get("gold_pan")
        .expect("Gold Pan");
    let face = definition.primary_face();
    assert_eq!(face.mana_cost.to_string(), "{2}");
    assert_eq!(face.types, ["Artifact", "Equipment"]);
    assert!(face.triggered_abilities.len() == 1);
    assert!(face.static_abilities.len() == 1);
    assert!(face.activated_abilities.len() == 1);

    let [trigger] = face.triggered_abilities.as_slice() else {
        panic!("Gold Pan must have exactly one ETB trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(!trigger.may);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        trigger.effect,
        [SpellEffectKind::CreateTokens {
            token: "treasure".into(),
            count: Amount::Fixed(1),
            who: PlayerRecipient::Controller,
            tapped: false,
            sacrifice_timing: None,
            power_toughness: None,
        }]
    );
    assert!(trigger.targeting.is_none());

    let [static_ability] = face.static_abilities.as_slice() else {
        panic!("Gold Pan must keep exactly one attached modifier");
    };
    assert_eq!(
        static_ability.presentation,
        AbilityPresentation::OracleLines(vec![2])
    );
    assert!(matches!(
        static_ability.definition,
        StaticAbilityDef::AttachedModifier {
            delta_power: 1,
            delta_toughness: 1,
            ..
        }
    ));

    let [equip] = face.activated_abilities.as_slice() else {
        panic!("Gold Pan must keep exactly one Equip activation");
    };
    assert_eq!(
        equip.presentation,
        AbilityPresentation::OracleLines(vec![3])
    );
    assert_eq!(
        equip.costs,
        [AbilityCost::Mana(
            ManaCost::parse("{1}").expect("fixed mana cost")
        )]
    );
    assert_eq!(
        equip.effect,
        [SpellEffectKind::Equip {
            target: ObjectFilter {
                kind: TargetKind::Creature,
                controller: TargetController::You,
                ..ObjectFilter::default()
            },
        }]
    );
}
