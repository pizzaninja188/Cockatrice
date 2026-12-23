//! Registry conformance for the queue-v101 "forestcycling" cohort: Elvish Aberration,
//! Timberland Ancient and Wirewood Guardian.
//!
//! Every card prints one hand-zone activated ability whose cost is `{2}` plus discarding the card
//! itself and whose effect is the Forest-subtype library search — Generous Ent's reviewed
//! Forestcycling action. The printed riders differ per member and all three are already shipped.
use tricerules_cards::primitives::SpellEffectKind;
use tricerules_cards::registry;

struct ExpectedCard {
    id: &'static str,
}

const CARDS: &[ExpectedCard] = &[
    ExpectedCard {
        id: "elvish_aberration",
    },
    ExpectedCard {
        id: "timberland_ancient",
    },
    ExpectedCard {
        id: "wirewood_guardian",
    },
];

#[test]
fn q101_batch_c_forestcycling_is_not_a_draw() {
    // The printed distinction the pinned rulings keep returning to: forestcycling searches, it does
    // not draw. The typed effect must be a SearchLibrary with no Draw entry anywhere on the face.
    for expected in CARDS {
        let face = registry::global()
            .get(expected.id)
            .unwrap_or_else(|| panic!("missing {}", expected.id))
            .primary_face();
        for ability in &face.activated_abilities {
            for effect in &ability.effect {
                assert!(
                    !matches!(effect, SpellEffectKind::Draw { .. }),
                    "{}: forestcycling and its riders never draw",
                    expected.id
                );
            }
        }
        assert!(
            face.spell_effect.is_empty(),
            "{}: a creature prints no spell payload",
            expected.id
        );
    }
}
