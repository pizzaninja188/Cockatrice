//! Issue #460 registry and presentation conformance for the fixed negative pump, ETB team pump,
//! activated each-opponent damage, and second-spell cost-reduction generator families.
//!
//! Fleeting Distraction prints `Target creature gets -1/-0 until end of turn.` then `Draw a card.`;
//! Overkill prints `Target creature gets -0/-9999 until end of turn.`; Malamet War Scribe prints
//! `When this creature enters, creatures you control get +2/+1 until end of turn.`; Panicked
//! Altisaur prints `Reach` then `{T}: This creature deals 2 damage to each opponent.`; and Uthros
//! Psionicist prints `The second spell you cast each turn costs {2} less to cast.` in the pinned
//! Scryfall snapshot `27bf3214-1271-490b-bdfe-c0be6c23d02e`. Exact-name records and `rulings_uri`
//! responses were fetched 2026-09-20 with zero failures. The Fleeting Distraction ruling confirms
//! the spell fizzles with no draw when its only target is illegal; the Uthros Psionicist ruling
//! confirms any spell cast this turn is counted (including itself, one that was countered, or one
//! still on the stack) and that the reduction never changes the spell's mana value. The
//! expectations below are the reviewed printed Oracle behavior and the shipped typed vocabulary,
//! not a copy of generator output. CR 611.2a / 613.4c (until-end-of-turn P/T modification),
//! CR 608.2b (target revalidation), CR 514.2 (end-of-turn duration), CR 118.3 (life loss),
//! CR 601.2f (static cost reductions) and CR 601.2a (spells cast this turn) govern them.

use tricerules_cards::primitives::{
    CreatureScopeController, CreatureScopeFilter, GameCondition, PlayerRecipient,
    RelativePlayerSet, SpellCastFilter, SpellEffectKind, StaticAbilityDef,
};
use tricerules_cards::{AbilityCost, AbilityPresentation, Amount, CardFace, ManaCost};

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing reviewed card {id}"))
        .primary_face()
}

fn creatures_you_control() -> CreatureScopeFilter {
    CreatureScopeFilter {
        controller: Some(CreatureScopeController::YouControl),
        ..CreatureScopeFilter::default()
    }
}

#[test]
fn issue_460_uthros_psionicist_reduces_only_the_second_spell() {
    let face = face("uthros_psionicist");
    assert!(
        face.spell_effect.is_empty()
            && face.triggered_abilities.is_empty()
            && face.activated_abilities.is_empty()
    );
    let [ability] = face.static_abilities.as_slice() else {
        panic!("Uthros Psionicist must own exactly one static ability");
    };
    assert_eq!(ability.ability_id.as_str(), "static_01");
    assert_eq!(
        ability.presentation,
        AbilityPresentation::OracleLines(vec![1])
    );
    assert_eq!(
        ability.condition,
        Some(GameCondition::Quantity {
            count: tricerules_cards::primitives::CountExpression::SpellsCastThisTurn {
                players: tricerules_cards::primitives::ConditionPlayerSet::Relative(
                    RelativePlayerSet::Controller
                ),
                filter: SpellCastFilter::default(),
                exclude_source: false
            },
            min: Some(1),
            max: Some(1)
        })
    );
    assert_eq!(
        ability.definition,
        StaticAbilityDef::SpellGenericReduction {
            casters: RelativePlayerSet::Controller,
            spell_filter: None,
            cast_from: Vec::new(),
            amount: Amount::Fixed(2),
        }
    );
}

#[test]
fn issue_460_handwritten_anchors_keep_the_recipe_shapes() {
    let registry = tricerules_cards::registry::global();
    for (id, name) in [
        ("inspiring_captain", "Inspiring Captain"),
        ("vindictive_warden", "Vindictive Warden"),
        ("highspire_bell-ringer", "Highspire Bell-Ringer"),
    ] {
        assert_eq!(
            registry.id_for_name(name),
            Some(id),
            "{id} stays unambiguous"
        );
    }

    let captain = face("inspiring_captain");
    let [pump] = captain.triggered_abilities.as_slice() else {
        panic!("Inspiring Captain must keep one triggered ability");
    };
    assert_eq!(
        pump.effect,
        [SpellEffectKind::PumpAll {
            filter: creatures_you_control(),
            power: 1,
            toughness: 1,
            scale: None,
        }]
    );

    let warden = face("vindictive_warden");
    let damage = warden
        .activated_abilities
        .iter()
        .find(|ability| {
            ability.costs
                == [AbilityCost::Mana(
                    ManaCost::parse("{3}").expect("reviewed ability cost"),
                )]
        })
        .unwrap_or_else(|| panic!("Vindictive Warden must keep its {{3}} ability"));
    assert_eq!(
        damage.effect,
        [SpellEffectKind::DamagePlayer {
            amount: Amount::Fixed(1),
            who: PlayerRecipient::EachOpponent,
        }]
    );

    let bell_ringer = face("highspire_bell-ringer");
    let [reduction] = bell_ringer.static_abilities.as_slice() else {
        panic!("Highspire Bell-Ringer must keep one static ability");
    };
    assert_eq!(
        reduction.condition,
        Some(GameCondition::Quantity {
            count: tricerules_cards::primitives::CountExpression::SpellsCastThisTurn {
                players: tricerules_cards::primitives::ConditionPlayerSet::Relative(
                    RelativePlayerSet::Controller
                ),
                filter: SpellCastFilter::default(),
                exclude_source: false
            },
            min: Some(1),
            max: Some(1)
        })
    );
    assert_eq!(
        reduction.definition,
        StaticAbilityDef::SpellGenericReduction {
            casters: RelativePlayerSet::Controller,
            spell_filter: None,
            cast_from: Vec::new(),
            amount: Amount::Fixed(1),
        }
    );
}
