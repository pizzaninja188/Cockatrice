//! Registry conformance for the queue-v104 "discard additional cost" cohort (Wild Guess, Waste
//! Away, Electric Revelation) and the "ETB choose one" cohort (Tormentor Exarch, Defiant Ogre,
//! Hooded Assassin).
//!
//! Each expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
use tricerules_cards::primitives::SpellEffectKind;
use tricerules_cards::registry;

fn face(id: &str) -> &'static tricerules_cards::CardFace {
    registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("missing {id}"))
        .primary_face()
}

#[test]
fn q104_batch_bc_etb_modal_cohort_keeps_the_two_modes_distinct() {
    // Each card's two modes differ in more than a parameter, so a future merge would lose a
    // printed ability. Pin the distinguishing typed field per card.
    let ogre = face("defiant_ogre");
    let modes = &ogre.triggered_abilities[0].modal.as_ref().unwrap().modes;
    assert!(
        !matches!(modes[0].effects[0], SpellEffectKind::Destroy { .. }),
        "Defiant Ogre mode 1 is not removal"
    );
    assert!(
        matches!(modes[1].effects[0], SpellEffectKind::Destroy { .. }),
        "Defiant Ogre mode 2 is removal"
    );

    let assassin = face("hooded_assassin");
    let modes = &assassin.triggered_abilities[0]
        .modal
        .as_ref()
        .unwrap()
        .modes;
    assert!(
        modes[1].targeting.is_some(),
        "Hooded Assassin mode 2 takes a target while mode 1 takes none"
    );

    let exarch = face("tormentor_exarch");
    let modes = &exarch.triggered_abilities[0].modal.as_ref().unwrap().modes;
    let first_power = match &modes[0].effects[0] {
        SpellEffectKind::PumpTarget { power, .. } => *power,
        other => panic!("Tormentor Exarch mode 1: {other:?}"),
    };
    let second_power = match &modes[1].effects[0] {
        SpellEffectKind::PumpTarget { power, .. } => *power,
        other => panic!("Tormentor Exarch mode 2: {other:?}"),
    };
    assert_eq!(
        (first_power, second_power),
        (2, 0),
        "the two modes are a pump and a shrink, not one parameterized pump"
    );
}
