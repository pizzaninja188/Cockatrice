//! Issue #399: a graveyard return whose entry modifiers apply only to some cards (Brilliance Unleashed).
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_core::Zone;

fn return_with_brilliance(card: &str) -> (GameEngine, u32) {
    let mut e = engine_at_main1(399, Some([forest_only_deck(), forest_only_deck()]));
    let artifact = inject_graveyard_card(&mut e, 0, card);
    inject_card_into_hand(&mut e, 0, "brilliance_unleashed");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "brilliance_unleashed");
    let target = TargetRef {
        kind: TargetRefKind::Graveyard as i32,
        object_id: artifact,
        ..Default::default()
    };
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, vec![target])]))
        .expect("cast Brilliance Unleashed");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&artifact].zone, Zone::Battlefield);
    (e, artifact)
}

/// CR 205.1b: a "Robot artifact creature" keeps its card types and other subtypes, and Robot replaces
/// its creature types, even those of a changeling. "Artifact creature card" asks for the creature
/// card type, which a Kindred card with creature types lacks.
#[test]
fn a_noncreature_artifact_keeps_every_type_but_its_creature_types() {
    for (card, kept, lost) in [
        ("firdoch_core", "Kindred", "Shapeshifter"),
        ("consulate_dreadnought", "Vehicle", "Construct"),
    ] {
        let (e, artifact) = return_with_brilliance(card);
        let result = e.characteristics(artifact).unwrap();
        for expected in ["Artifact", "Creature", "Robot", kept] {
            assert!(result.has_type(expected), "{card} is {expected}");
        }
        for absent in [lost, "Elf"] {
            assert!(!result.has_type(absent), "{card} is not {absent}");
        }
        assert_eq!((result.power, result.toughness), (Some(3), Some(3)));
    }
}

/// CR 611.2a: the change has no stated duration. An artifact creature card is never changed.
#[test]
fn the_change_outlasts_the_turn_and_skips_artifact_creature_cards() {
    let (mut e, artifact) = return_with_brilliance("mind_stone");
    end_active_turn(&mut e, 0);
    assert!(e.characteristics(artifact).unwrap().has_type("Robot"));

    let (e, frogmite) = return_with_brilliance("frogmite");
    let result = e.characteristics(frogmite).unwrap();
    assert!(result.has_type("Frog"));
    assert!(!result.has_type("Robot"));
}
