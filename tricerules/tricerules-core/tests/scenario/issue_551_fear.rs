//! Issue #551: the Fear keyword (CR 702.36) and its first complete cards.
//!
//! CR 702.36b: a creature with fear can't be blocked except by artifact creatures and/or black
//! creatures. Unlike intimidate (CR 702.13b), sharing a color with the attacker never helps.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::state::AttachmentRecipient;
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::BattlefieldObject;

/// Every printed-Fear creature admitted with this issue.
const FEAR_CREATURES: [&str; 8] = [
    "severed_legion",
    "dross_prowler",
    "squirming_mass",
    "gluttonous_zombie",
    "razortooth_rats",
    "prickly_boggart",
    "nezumi_cutthroat",
    "undercity_shade",
];

/// Candidate blockers and whether fear permits each to block (CR 702.36b).
const BLOCKERS: [(&str, bool); 4] = [
    // Green, nonartifact.
    ("grizzly_bears", false),
    // Black, nonartifact.
    ("walking_corpse", true),
    // Colorless artifact creature.
    ("ornithopter", true),
    // Black artifact creature: both qualities at once.
    ("etched_familiar", true),
];

/// A game in player 0's first main phase whose libraries hold the actual cards under test, so
/// they can enter through the engine (registering their statics) rather than by injection.
fn engine(seed: u64, mine: &[&str], theirs: &[&str]) -> GameEngine {
    let decks = Some(vec![deck_with("swamp", mine), deck_with("forest", theirs)]);
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        decks,
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn published_object(engine: &mut GameEngine, player: usize, oid: u32) -> BattlefieldObject {
    engine
        .initial_response_batch()
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => view
                .per_player
                .get(player)
                .and_then(|view| {
                    view.battlefield_objects
                        .iter()
                        .find(|object| object.object_id == oid)
                })
                .cloned(),
            _ => None,
        })
        .expect("published battlefield object")
}

/// Declare `attacker` and pass the declare-attackers step so player 1 must declare blockers.
fn attack_with(e: &mut GameEngine, attacker: u32) {
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active pass declare attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender pass declare attackers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
}

fn block(e: &mut GameEngine, attacker: u32, blocker: u32) -> Result<(), String> {
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .map(|_| ())
    .map_err(|error| error.to_string())
}

/// From main phase 1 with priority, move to the declare-attackers step.
fn main1_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn cast_aura_on(e: &mut GameEngine, card: &str, target: u32, mana: ManaGift) {
    inject_card_into_hand(e, 0, card);
    give_mana(e, 0, mana);
    let slot = hand_index_for_card(e, 0, card);
    e.apply_scenario_command(0, &cast_spell(slot, target_object(target)))
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    resolve_entire_stack_two_player(e);
    let aura = battlefield_object_for_card(e, 0, card);
    assert_eq!(
        e.state.objects[&aura].attached_to,
        Some(AttachmentRecipient::Object(target)),
        "{card} attaches to its target"
    );
}

#[test]
fn issue_551_fear_creatures_are_blocked_only_by_artifact_or_black_creatures() {
    for (card_index, card) in FEAR_CREATURES.iter().enumerate() {
        for (blocker_index, (blocker_card, legal)) in BLOCKERS.iter().enumerate() {
            let mut e = engine(
                551_000 + (card_index * 10 + blocker_index) as u64,
                &[card],
                &[],
            );
            let attacker = move_ready_to_battlefield(&mut e, 0, card);
            assert!(
                e.characteristics(attacker)
                    .expect("attacker")
                    .has_keyword(Keyword::Fear),
                "{card} has printed fear"
            );
            let blocker = inject_creature_on_battlefield(&mut e, 1, blocker_card);
            // A legal blocker keeps the declaration open when the tested one is illegal.
            let _black = inject_creature_on_battlefield(&mut e, 1, "walking_corpse");
            main1_to_declare_attackers(&mut e);
            attack_with(&mut e, attacker);
            let result = block(&mut e, attacker, blocker);
            if *legal {
                result.unwrap_or_else(|error| panic!("{blocker_card} must block {card}: {error}"));
                assert!(e.state.combat.as_ref().unwrap().blockers_declared);
            } else {
                let error = result.expect_err("nonartifact nonblack blocker is rejected");
                assert!(error.contains("evasion"), "{card}: {error}");
                assert!(
                    !e.state.combat.as_ref().unwrap().blockers_declared,
                    "a rejected declaration leaves blockers undeclared"
                );
            }
        }
    }
}

#[test]
fn issue_551_fear_skips_blockers_when_no_creature_can_block() {
    let mut e = engine(551_100, &["severed_legion"], &[]);
    let attacker = move_ready_to_battlefield(&mut e, 0, "severed_legion");
    let _bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    e.apply_scenario_command(0, &pass())
        .expect("active pass declare attackers");
    let batch = e
        .apply_scenario_command(1, &pass())
        .expect("defender pass declare attackers");
    let declared = blockers_declared_in(&batch);
    assert_eq!(declared.len(), 1, "one automatic empty declaration");
    assert!(declared[0].block_pairs.is_empty());
    assert!(e.state.combat.as_ref().unwrap().blockers_declared);
}

/// Fear ignores the attacker's own color: a green creature with fear can't be blocked by another
/// green creature, where intimidate would allow it. The enchanted creature publishes "Fear".
#[test]
fn issue_551_fear_aura_grants_fear_that_shared_colors_do_not_bypass() {
    for (seed, blocker_card, legal) in [
        (551_200, "grizzly_bears", false),
        (551_201, "walking_corpse", true),
        (551_202, "ornithopter", true),
    ] {
        let mut e = engine(seed, &[], &[]);
        let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        cast_aura_on(
            &mut e,
            "fear",
            creature,
            ManaGift {
                b: 2,
                ..Default::default()
            },
        );
        let value = e.characteristics(creature).expect("enchanted creature");
        assert!(value.has_keyword(Keyword::Fear));
        assert_eq!((value.power, value.toughness), (Some(2), Some(2)));
        let row = published_object(&mut e, 0, creature);
        assert_eq!(
            row.keywords.iter().filter(|k| *k == "Fear").count(),
            1,
            "published keywords: {:?}",
            row.keywords
        );
        let blocker = inject_creature_on_battlefield(&mut e, 1, blocker_card);
        let _black = inject_creature_on_battlefield(&mut e, 1, "walking_corpse");
        main1_to_declare_attackers(&mut e);
        attack_with(&mut e, creature);
        let result = block(&mut e, creature, blocker);
        assert_eq!(result.is_ok(), legal, "{blocker_card}: {result:?}");
    }
}

#[test]
fn issue_551_cursed_flesh_gives_minus_one_minus_one_and_fear() {
    let mut e = engine(551_300, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_aura_on(
        &mut e,
        "cursed_flesh",
        creature,
        ManaGift {
            b: 1,
            ..Default::default()
        },
    );
    let value = e.characteristics(creature).expect("enchanted creature");
    assert!(value.has_keyword(Keyword::Fear));
    assert_eq!((value.power, value.toughness), (Some(1), Some(1)));
    let untouched = e.characteristics(bystander).expect("bystander");
    assert!(!untouched.has_keyword(Keyword::Fear));
    assert_eq!((untouched.power, untouched.toughness), (Some(2), Some(2)));

    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let _black = inject_creature_on_battlefield(&mut e, 1, "walking_corpse");
    main1_to_declare_attackers(&mut e);
    attack_with(&mut e, creature);
    assert!(block(&mut e, creature, blocker).is_err());
}

#[test]
fn issue_551_fear_aura_stops_granting_when_it_leaves() {
    let mut e = engine(551_400, &[], &[]);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast_aura_on(
        &mut e,
        "fear",
        creature,
        ManaGift {
            b: 2,
            ..Default::default()
        },
    );
    assert!(e
        .characteristics(creature)
        .expect("creature")
        .has_keyword(Keyword::Fear));
    let aura = battlefield_object_for_card(&e, 0, "fear");
    e.state.players[0].battlefield.retain(|oid| *oid != aura);
    e.state.players[0].graveyard.push(aura);
    e.state.objects.get_mut(&aura).expect("Aura").zone = Zone::Graveyard;
    let row = published_object(&mut e, 0, creature);
    assert!(!e
        .characteristics(creature)
        .expect("creature")
        .has_keyword(Keyword::Fear));
    assert!(!row.keywords.contains(&"Fear".to_string()));
}

#[test]
fn issue_551_fear_auras_require_a_creature_target() {
    for (card, mana) in [
        (
            "fear",
            ManaGift {
                b: 2,
                ..Default::default()
            },
        ),
        (
            "cursed_flesh",
            ManaGift {
                b: 1,
                ..Default::default()
            },
        ),
    ] {
        let mut e = engine(551_500, &[], &[]);
        let land = inject_permanent_on_battlefield(&mut e, 0, "swamp");
        inject_card_into_hand(&mut e, 0, card);
        give_mana(&mut e, 0, mana);
        let slot = hand_index_for_card(&e, 0, card);
        assert!(
            e.apply_scenario_command(0, &cast_spell(slot, target_object(land)))
                .is_err(),
            "{card} can't enchant a land"
        );
        assert_eq!(e.state.objects[&land].zone, Zone::Battlefield);
        assert!(e.state.stack.is_empty(), "{card}: nothing was cast");
    }
}

/// Repeated fear is redundant (CR 702.36c): a printed-fear creature enchanted with Fear still
/// publishes the keyword once.
#[test]
fn issue_551_redundant_fear_publishes_once() {
    let mut e = engine(551_600, &["severed_legion"], &[]);
    let creature = move_ready_to_battlefield(&mut e, 0, "severed_legion");
    let row = published_object(&mut e, 0, creature);
    assert_eq!(row.keywords, vec!["Fear".to_string()]);
    cast_aura_on(
        &mut e,
        "fear",
        creature,
        ManaGift {
            b: 2,
            ..Default::default()
        },
    );
    let row = published_object(&mut e, 0, creature);
    assert_eq!(row.keywords, vec!["Fear".to_string()]);
}

#[test]
fn issue_551_nezumi_cutthroat_cannot_block() {
    let mut e = engine(551_700, &[], &["nezumi_cutthroat"]);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let cutthroat = move_ready_to_battlefield(&mut e, 1, "nezumi_cutthroat");
    let corpse = inject_creature_on_battlefield(&mut e, 1, "walking_corpse");
    main1_to_declare_attackers(&mut e);
    attack_with(&mut e, attacker);
    assert!(block(&mut e, attacker, cutthroat).is_err());
    block(&mut e, attacker, corpse).expect("another creature still blocks");
}

#[test]
fn issue_551_undercity_shade_pumps_itself_for_black_mana() {
    let mut e = engine(551_800, &["undercity_shade"], &[]);
    let shade = move_ready_to_battlefield(&mut e, 0, "undercity_shade");
    let other = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    assert!(
        apply_ability(&mut e, 0, shade, 0, vec![]).is_err(),
        "green mana can't pay {{B}}"
    );
    for (pumps, expected) in [(1, 2), (2, 3)] {
        give_mana(
            &mut e,
            0,
            ManaGift {
                b: 1,
                ..Default::default()
            },
        );
        apply_ability(&mut e, 0, shade, 0, vec![]).expect("activate Undercity Shade");
        resolve_entire_stack_two_player(&mut e);
        let value = e.characteristics(shade).expect("shade");
        assert_eq!(
            (value.power, value.toughness),
            (Some(expected), Some(expected)),
            "after {pumps} activations"
        );
    }
    let untouched = e.characteristics(other).expect("bystander");
    assert_eq!((untouched.power, untouched.toughness), (Some(2), Some(2)));
    end_active_turn(&mut e, 0);
    let value = e.characteristics(shade).expect("shade");
    assert_eq!((value.power, value.toughness), (Some(1), Some(1)));
}
