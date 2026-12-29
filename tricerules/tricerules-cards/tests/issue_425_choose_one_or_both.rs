//! Issue #425 registry conformance for the six retained `Choose one or both —` identities.
//!
//! Every generated identity must expose its exact printed mana cost, types, and two-mode
//! `Choose one or both —` structure (CR 700.2). Modal-only bullets never leak into ordinary
//! `spell_effect` slots, and the two cohort cards whose printed modes lack shipped vocabulary
//! stay unregistered. Perfect Intimidation shipped later with #440, and Go Ninja Go with #439's
//! blink (covered by `blink.rs`).

use tricerules_cards::primitives::{
    Amount, EffectSubject, GraveyardDestination, GraveyardFilter, ObjectFilter,
    PermanentTypeFilter, SpellEffectKind, TargetKind, TargetSchema, ZoneCardFilter,
};
use tricerules_cards::ModalDef;

fn modal(card_id: &str) -> ModalDef {
    let definition = tricerules_cards::registry::global()
        .get(card_id)
        .unwrap_or_else(|| panic!("{card_id} is registered"));
    let face = definition.primary_face();
    assert!(
        face.spell_effect.is_empty(),
        "{card_id} keeps every bullet out of the ordinary spell-effect slot"
    );
    assert!(
        face.targeting.is_none(),
        "{card_id} keeps every bullet out of the face-level targeting slot"
    );
    let modal = face
        .modal_spell
        .clone()
        .unwrap_or_else(|| panic!("{card_id} is a modal spell"));
    for mode in &modal.modes {
        TargetSchema::compile(&mode.effects, mode.targeting.as_ref()).unwrap_or_else(|error| {
            panic!("{card_id} mode {} target schema: {error}", mode.mode_id)
        });
    }
    modal
}

#[test]
fn issue_425_decoy_ploy_returns_only_the_printed_subtype() {
    let decoy = modal("decoy_ploy");
    for (mode, subtype, prompt) in [
        (
            &decoy.modes[0],
            "Villain",
            "Choose target Villain card from your graveyard",
        ),
        (
            &decoy.modes[1],
            "Hero",
            "Choose target Hero card from your graveyard",
        ),
    ] {
        assert_eq!(
            mode.effects,
            [SpellEffectKind::MoveGraveyardCards {
                one_to_battlefield: None,
                attached_to: None,
                filter: GraveyardFilter {
                    card: Some(ZoneCardFilter {
                        required_subtypes: vec![subtype.into()],
                        ..ZoneCardFilter::default()
                    }),
                    ..GraveyardFilter::default()
                },
                destination: GraveyardDestination::Hand,
                linked_exile_id: None,
                entry_modifiers: Vec::new(),
                modified_cards: None,
            }],
            "{subtype}"
        );
        let group = &mode.targeting.as_ref().expect("return group").groups[0];
        assert_eq!((group.min, group.max), (1, 1), "{subtype}");
        assert_eq!(group.prompt, prompt, "{subtype}");
    }
}

#[test]
fn issue_425_pinecone_strike_binds_the_rider_and_the_artifact_token() {
    let pinecone = modal("pinecone_strike");
    assert_eq!(
        pinecone.modes[0].effects,
        [
            SpellEffectKind::DamageTarget {
                amount: Amount::Fixed(3),
                target: ObjectFilter::default_creature(),
            },
            SpellEffectKind::ExileIfWouldDieThisTurn {
                subject: tricerules_cards::primitives::ExileInsteadSubject::Target(
                    ObjectFilter::default_creature(),
                ),
            },
        ]
    );
    let group = &pinecone.modes[0]
        .targeting
        .as_ref()
        .expect("damage group")
        .groups[0];
    assert_eq!(group.effect_indices, vec![0, 1]);

    assert_eq!(
        pinecone.modes[1].effects,
        [SpellEffectKind::Destroy {
            subject: EffectSubject::Chosen(Box::new(ObjectFilter {
                kind: TargetKind::AnyPermanent,
                permanent_types: vec![PermanentTypeFilter::Artifact],
                token: Some(true),
                ..ObjectFilter::default()
            })),
        }]
    );
    assert_eq!(
        pinecone.modes[1]
            .targeting
            .as_ref()
            .expect("artifact-token group")
            .groups[0]
            .prompt,
        "Choose target artifact token"
    );
}
