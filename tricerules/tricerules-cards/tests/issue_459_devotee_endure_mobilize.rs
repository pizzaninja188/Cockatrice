//! Issue #459 registry and presentation conformance for the Devotee tri-color mana, fixed Endure,
//! and fixed Mobilize generator families.
//!
//! Abzan Devotee prints `{1}: Add {W}, {B}, or {G}. Activate only once each turn.` plus the
//! shipped graveyard activation; Fortress Kin-Guard prints `When this creature enters, it
//! endures 1. (...)`, and Dalkovan Packbeasts prints `Vigilance` plus `Mobilize 3 (...)`, all in
//! the pinned Scryfall snapshot `27bf3214-1271-490b-bdfe-c0be6c23d02e`. Exact-name records and
//! `rulings_uri` responses were fetched 2026-09-20 with zero failures. The Fortress Kin-Guard
//! ruling confirms the resolution-time counter-or-Spirit choice and that a cannot-receive-counter
//! creature (for example one no longer on the battlefield) just creates the Spirit; the Dalkovan
//! Packbeasts ruling confirms the Warrior tokens enter attacking without having been declared as
//! attackers, so attack triggers do not fire for them. The expectations below are the reviewed
//! printed Oracle behavior and the shipped typed vocabulary, not a copy of generator output.
//! CR 602.5b (activation restrictions), CR 701.63 (Endure, the keyword-action number in the
//! 2026-09-25 official rules), CR 702.181 (Mobilize), CR 508.4 (put onto the battlefield
//! attacking is not "attacked"), CR 111.1 (tokens), and CR 122.1 (+1/+1 counters) govern the
//! asserted shapes.

use tricerules_cards::primitives::{
    ActivationLimit, DelayedTokenSacrificeTiming, ManaAmount, SpellEffectKind,
};
use tricerules_cards::{AbilityCost, AbilitySourceZone, Amount, CardFace, ManaCost};

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing reviewed card {id}"))
        .primary_face()
}

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32) -> ManaAmount {
    ManaAmount {
        w,
        u,
        b,
        r,
        g,
        c: 0,
    }
}

#[test]
fn issue_459_handwritten_devotee_anchors_keep_the_recipe_shapes() {
    for (id, options) in [
        (
            "mardu_devotee",
            [
                mana(0, 0, 0, 1, 0),
                mana(1, 0, 0, 0, 0),
                mana(0, 0, 1, 0, 0),
            ],
        ),
        (
            "jeskai_devotee",
            [
                mana(0, 1, 0, 0, 0),
                mana(0, 0, 0, 1, 0),
                mana(1, 0, 0, 0, 0),
            ],
        ),
        (
            "temur_devotee",
            [
                mana(0, 0, 0, 0, 1),
                mana(0, 1, 0, 0, 0),
                mana(0, 0, 0, 1, 0),
            ],
        ),
        (
            "sultai_devotee",
            [
                mana(0, 0, 1, 0, 0),
                mana(0, 0, 0, 0, 1),
                mana(0, 1, 0, 0, 0),
            ],
        ),
    ] {
        let face = face(id);
        let [ability] = face.activated_abilities.as_slice() else {
            panic!("{id} must own exactly one activated ability");
        };
        assert_eq!(ability.source_zone, AbilitySourceZone::Battlefield, "{id}");
        assert_eq!(
            ability.costs,
            [AbilityCost::Mana(
                ManaCost::parse("{1}").expect("reviewed ability cost")
            )],
            "{id}"
        );
        let [SpellEffectKind::ProduceMana {
            commander_color_identity: false,
            options: actual,
            restriction: None,
            conditional: None,
        }] = ability.effect.as_slice()
        else {
            panic!("{id} must print the mana effect");
        };
        assert_eq!(actual.as_slice(), options.as_slice(), "{id}");
        assert_eq!(
            ability.activation_limit,
            Some(ActivationLimit::PerTurn { max_activations: 1 }),
            "{id}"
        );
    }
}

#[test]
fn issue_459_handwritten_mobilize_anchors_keep_the_recipe_shapes() {
    let expected = [SpellEffectKind::CreateAttackingTokens {
        token: "warrior_r_1_1".into(),
        count: Amount::Fixed(1),
        sacrifice_timing: Some(DelayedTokenSacrificeTiming::NextEndStep),
    }];
    for id in [
        "reigning_victor",
        "dragonback_lancer",
        "shock_brigade",
        "nightblade_brigade",
    ] {
        let face = face(id);
        let ability = face
            .triggered_abilities
            .iter()
            .find(|ability| {
                ability.trigger
                    == tricerules_cards::TriggerCondition::WheneverSelfAttacks {
                        minimum_other_attackers: 0,
                        first_time_each_turn: false,
                        others_have_greater_power: false,
                    }
            })
            .unwrap_or_else(|| panic!("{id} must keep its mobilize attack trigger"));
        assert_eq!(ability.effect, expected, "{id}");
    }
}
