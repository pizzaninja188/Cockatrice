//! Registry conformance for the queue-v171 cohorts.
//!
//! * `q171-01-delirium-self-modifiers`: Moldgraf Scavenger, Gnarlwood Dryad, Foul Watcher.
//! * `q171-02-powerstone-etb-tokens`: Koilos Roc, Stone Retrieval Unit, Argothian Opportunist.
//! * `q171-03-aura-regenerate-grants`: Regeneration, Gaea's Embrace, Serpent Skin.
//!
//! Every expected value is printed data from the pinned bulk or the printed Oracle text, never a
//! value read back from the definition under test.
use tricerules_cards::primitives::{
    AbilityCost, Amount, CardTypeFilter, PlayerRecipient, SpellEffectKind, TriggerCondition,
};
use tricerules_cards::{
    registry, AbilityPresentation, CardDefinition, CardFace, Keyword, ManaAmount,
    ManaSpendingRestriction,
};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

fn mana_restriction(face: &CardFace, expected: ManaAmount) -> &ManaSpendingRestriction {
    let ability = &face.activated_abilities[0];
    assert_eq!(ability.costs, [AbilityCost::Tap]);
    let [SpellEffectKind::ProduceMana {
        commander_color_identity: false,
        options,
        restriction: Some(restriction),
        conditional: None,
    }] = ability.effect.as_slice()
    else {
        panic!("expected one restricted mana effect")
    };
    assert_eq!(options, &[expected]);
    restriction
}

#[test]
fn q171_powerstone_etb_tokens_match_printed_shape() {
    let cases = [
        ("koilos_roc", 3u16, vec![Keyword::Flash, Keyword::Flying]),
        ("stone_retrieval_unit", 1, vec![]),
        ("argothian_opportunist", 1, vec![]),
    ];
    for (id, line, keywords) in cases {
        let f = face(id);
        assert!(f.spell_effect.is_empty(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
        assert!(f.activated_abilities.is_empty(), "{id}");
        assert!(f.targeting.is_none(), "{id}");
        assert!(f.spell_program.is_none(), "{id}");
        assert_eq!(f.keywords, keywords, "{id}: printed keywords");
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one entry trigger");
        };
        assert_eq!(trigger.ability_id.as_str(), "triggered_01", "{id}");
        assert_eq!(
            trigger.presentation,
            AbilityPresentation::OracleLines(vec![line]),
            "{id}: printed token line"
        );
        assert_eq!(
            trigger.trigger,
            TriggerCondition::WhenSelfEntersBattlefield,
            "{id}"
        );
        assert!(
            matches!(
                trigger.effect.as_slice(),
                [SpellEffectKind::CreateTokens {
                    token,
                    count,
                    who,
                    tapped,
                    ..
                }] if token == "powerstone"
                    && *count == Amount::Fixed(1)
                    && *who == PlayerRecipient::Controller
                    && *tapped
            ),
            "{id}: creates one tapped Powerstone token for the controller: {:?}",
            trigger.effect
        );
        assert!(trigger.targeting.is_none(), "{id}");
    }

    let registry = registry::global();
    assert!(registry.is_token("powerstone"));
    let token = registry.get("powerstone").expect("Powerstone token");
    assert_eq!(token.name, "Powerstone");
    let token_face = token.primary_face();
    assert_eq!(token_face.face_id.as_str(), "powerstone");
    assert_eq!(
        token_face
            .types
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Artifact", "Powerstone"]
    );
    assert!(token_face.colors().is_empty(), "Powerstone is colorless");
    assert_eq!((token_face.power, token_face.toughness), (None, None));
    assert!(token_face.static_abilities.is_empty());
    assert!(token_face.triggered_abilities.is_empty());
    let [ability] = token_face.activated_abilities.as_slice() else {
        panic!("Powerstone: one activated mana ability");
    };
    assert_eq!(ability.ability_id.as_str(), "activated_01");
    assert_eq!(ability.presentation, AbilityPresentation::Fallback);
    assert_eq!(ability.costs, [AbilityCost::Tap]);
    assert!(ability.targeting.is_none());
    let restriction = mana_restriction(
        token_face,
        ManaAmount {
            c: 1,
            ..Default::default()
        },
    );
    assert_eq!(restriction.cast_spell.len(), 1);
    assert_eq!(
        restriction.cast_spell[0].card_type,
        Some(CardTypeFilter::Artifact)
    );
    assert!(!restriction.activate_any_ability);
    assert!(restriction.all_nonspell_costs);
    assert!(restriction.activate_ability.is_empty());
    assert!(restriction.special_actions.is_empty());
}
