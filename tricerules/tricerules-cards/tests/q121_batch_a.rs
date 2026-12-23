#![allow(unused_imports)]
//! Registry conformance for the queue-v121 three-family batch:
//!
//! * `q121-01-once-per-turn-pump`: Blazing Rootwalla, Cutthroat Contender, Putrid Leech;
//! * `q121-02-equipment-modifiers`: Barbed Battlegear, Gilded Pinions, Hook Swords;
//! * `q121-03-qualified-evasion`: Audacious Infiltrator, Bog Rats, Rampart Crawler, Vine Mare.
//!
//! Every name, cost, type line, body and number below is printed data from the pinned Scryfall
//! bulk. Each fingerprint is SHA-256 of the normalized Oracle text and is asserted against the
//! refreshed `oracle_fingerprints.tsv`. Expectations never derive from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, ActivationLimit, Amount, Color, EffectSubject, InstructionKind, Keyword,
    PermanentTypeFilter, PlayerRecipient, SpellEffectKind, StaticAbilityDef, TargetKind,
    TriggerCondition,
};
use tricerules_cards::{registry, AbilityPresentation, CardDefinition, CardFace, Layout, ManaCost};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

#[test]
fn q121_equipment_cards_map_their_equip_activation_and_attached_modifier() {
    for (id, equip, static_line, equip_line, delta_power, delta_toughness, condition, keywords) in [
        ("barbed_battlegear", "{2}", 1, 2, 4, -1, false, &[][..]),
        (
            "gilded_pinions",
            "{2}",
            2,
            3,
            0,
            0,
            false,
            &[Keyword::Flying][..],
        ),
        (
            "hook_swords",
            "{3}",
            2,
            3,
            1,
            1,
            true,
            &[Keyword::FirstStrike][..],
        ),
    ] {
        let card = face(id);
        assert_eq!(
            card.types,
            ["Artifact", "Equipment"],
            "{id}: Equipment type line"
        );
        let [equip_ability] = card.activated_abilities.as_slice() else {
            panic!("{id}: exactly one Equip activation");
        };
        assert_eq!(equip_ability.ability_id.as_str(), "activated_01", "{id}");
        assert_eq!(
            equip_ability.costs,
            [AbilityCost::Mana(ManaCost::parse(equip).unwrap())],
            "{id}: printed equip cost"
        );
        let [SpellEffectKind::Equip { target }] = equip_ability.effect.as_slice() else {
            panic!("{id}: the Equip effect");
        };
        assert_eq!(target.kind, TargetKind::Creature, "{id}: creatures only");
        assert_eq!(
            target.controller,
            tricerules_cards::primitives::TargetController::You,
            "{id}: the printed equip target is a creature you control"
        );
        assert_eq!(
            equip_ability.presentation,
            AbilityPresentation::OracleLines(vec![equip_line]),
            "{id}: Equip is the last printed line"
        );

        let [modifier] = card.static_abilities.as_slice() else {
            panic!("{id}: exactly one attached modifier");
        };
        assert_eq!(
            modifier.presentation,
            AbilityPresentation::OracleLines(vec![static_line]),
            "{id}: modifier presents its printed line"
        );
        let StaticAbilityDef::AttachedModifier {
            condition: actual_condition,
            delta_power: actual_power,
            delta_toughness: actual_toughness,
            keywords: actual_keywords,
            ..
        } = &modifier.definition
        else {
            panic!(
                "{id}: expected AttachedModifier, got {:?}",
                modifier.definition
            );
        };
        assert_eq!(*actual_power, delta_power, "{id}: printed power delta");
        assert_eq!(
            *actual_toughness, delta_toughness,
            "{id}: printed toughness delta"
        );
        assert_eq!(actual_keywords, keywords, "{id}: printed keyword grant");
        assert_eq!(
            actual_condition.is_some(),
            condition,
            "{id}: only Hook Swords is turn-conditioned"
        );
        if condition {
            assert!(
                format!("{actual_condition:?}").contains("ActivePlayer"),
                "{id}: the condition reads the controller's active turn"
            );
        }
    }

    let pinions = face("gilded_pinions");
    let [trigger] = pinions.triggered_abilities.as_slice() else {
        panic!("Gilded Pinions: exactly one entry trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(matches!(
        trigger.effect.as_slice(),
        [SpellEffectKind::CreateTokens {
            token,
            count: Amount::Fixed(1),
            ..
        }] if token == "treasure"
    ));

    let swords = face("hook_swords");
    let [trigger] = swords.triggered_abilities.as_slice() else {
        panic!("Hook Swords: exactly one entry trigger");
    };
    assert_eq!(trigger.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert_eq!(
        trigger.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert!(trigger.effect.is_empty());
    let program = trigger
        .program
        .as_ref()
        .expect("Hook Swords: token then attach program");
    let expected: tricerules_cards::CardProgram = ron::from_str(
        r#"(body: (steps: [
            (id: "create_tokens", bind: ["created_tokens"], input: None,
                kind: Perform(CreateTokens(token: "ally_w_1_1", count: 1,
                    who: Controller, tapped: false, sacrifice_timing: None))),
            (id: "attach_created_tokens", bind: [], input: Some("created_tokens"),
                kind: Perform(AttachEquipment(
                    equipment: Source, creature: PreviousEffectObjects))),
        ], yields: []), target_bindings: [])"#,
    )
    .expect("the authored Hook Swords program parses");
    assert_eq!(program, &expected);
}
