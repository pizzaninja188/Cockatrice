//! Registry conformance for the queue-v156 reuse cohort.
//!
//! Equipment entry-attach, upkeep self-life/damage, and tap-or-untap cards. Expectations come
//! from the pinned bulk and printed Oracle text, not from the definitions under test.
use tricerules_cards::primitives::{PlayerRecipient, SpellEffectKind, TriggerCondition};
use tricerules_cards::{registry, CardDefinition, CardFace};

fn definition(id: &str) -> &'static CardDefinition {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id}: missing from the registry"))
}

fn face(id: &str) -> &'static CardFace {
    definition(id).primary_face()
}

#[test]
fn q156_upkeep_cards_use_the_printed_upkeep_instruction() {
    for (id, damage, amount, who) in [
        ("juzam_djinn", true, 1u32, PlayerRecipient::Controller),
        ("rumbling_slum", true, 1, PlayerRecipient::EachPlayer),
        ("moroii", false, 1, PlayerRecipient::Controller),
        ("benthic_djinn", false, 2, PlayerRecipient::Controller),
    ] {
        let f = face(id);
        assert_eq!(f.triggered_abilities.len(), 1, "{id}");
        let ability = &f.triggered_abilities[0];
        assert_eq!(
            ability.trigger,
            TriggerCondition::AtBeginningOfUpkeep {
                player: tricerules_cards::primitives::CastTriggerPlayer::Controller,
            },
            "{id}"
        );
        if damage {
            assert_eq!(
                ability.effect.as_slice(),
                [SpellEffectKind::DamagePlayer {
                    amount: tricerules_cards::primitives::Amount::Fixed(amount),
                    who,
                }],
                "{id}: printed damage recipient"
            );
        } else {
            assert_eq!(
                ability.effect.as_slice(),
                [SpellEffectKind::LoseLife {
                    amount: tricerules_cards::primitives::LifeAmount::Fixed(amount),
                    who,
                }],
                "{id}: printed life-loss recipient"
            );
        }
    }
    assert_eq!(face("moroii").keywords, [tricerules_cards::Keyword::Flying]);
    assert!(
        matches!(
            face("benthic_djinn").evasions.as_slice(),
            [tricerules_cards::primitives::Evasion::Landwalk { land_subtype }]
                if land_subtype == "Island"
        ),
        "Benthic Djinn has islandwalk"
    );
}
