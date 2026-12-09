//! Actual-card scenarios for the queue-v110 `defender activations` family:
//! Shire Scarecrow, Suspicious Bookcase and Battle Rampart.
//!
//! Expectations are printed Oracle values. CR 702.3b is Defender (this creature can't attack).
//! CR 602.1/602.2 is activation and the printed costs, CR 701.26 is the tap cost, CR 611.2a/514.2 is
//! the until-end-of-turn restriction or grant, and CR 605.1a/605.3a-b says a targetless activated
//! mana ability resolves immediately without using the stack. CR 509.1b preserves a legal block that
//! was already declared.
//!
//! Each member's static Defender line and its one activated ability are asserted separately. A
//! definition that dropped Defender, or merged the activation into the keyword, fails here.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_core::TurnStep;
use tricerules_proto::ruled::v1::BlockPair;

struct Case {
    id: &'static str,
    mana: ManaGift,
    body: (u32, u32),
    /// The shape of the single printed activation.
    activation: Activation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Activation {
    /// `{1}: Add one mana of any color. Activate only once each turn.`
    AnyColorManaOncePerTurn,
    /// `{3}, {T}: Target creature can't be blocked this turn.`
    MakeTargetUnblockable,
    /// `{T}: Target creature gains haste until end of turn.`
    GrantHaste,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "shire_scarecrow",
            mana: ManaGift {
                c: 1,
                ..Default::default()
            },
            body: (0, 3),
            activation: Activation::AnyColorManaOncePerTurn,
        },
        Case {
            id: "suspicious_bookcase",
            mana: ManaGift {
                c: 3,
                ..Default::default()
            },
            body: (0, 4),
            activation: Activation::MakeTargetUnblockable,
        },
        Case {
            id: "battle_rampart",
            mana: ManaGift {
                c: 0,
                ..Default::default()
            },
            body: (1, 3),
            activation: Activation::GrantHaste,
        },
    ]
}

fn main1_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("mountain", &[]), deck_with("forest", &[])]);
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

fn advance_main1_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("advance to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

#[test]
fn q110_defender_activations_print_defender_and_one_activation() {
    for case in cases() {
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("{}: registered", case.id));
        let face = definition.primary_face();
        assert_eq!(
            face.keywords,
            [tricerules_cards::Keyword::Defender],
            "{}: the printed static keyword",
            case.id
        );
        assert_eq!(
            (face.power, face.toughness),
            (Some(case.body.0 as i32), Some(case.body.1 as i32)),
            "{}: printed body",
            case.id
        );
        let [ability] = face.activated_abilities.as_slice() else {
            panic!("{}: exactly one activated ability", case.id);
        };
        assert_eq!(
            ability.source_zone,
            tricerules_cards::primitives::AbilitySourceZone::Battlefield,
            "{}: the activation is a battlefield ability",
            case.id
        );
        assert!(
            face.static_abilities.is_empty(),
            "{}: Defender is a printed keyword, not an authored static",
            case.id
        );
    }
}

#[test]
fn q110_defender_activations_cannot_attack() {
    // CR 702.3b: Defender means this creature can't attack. A definition that dropped the keyword
    // would let the engine declare it, so this is the assertion the keyword itself owns.
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = main1_engine(110_030_000 + index as u64);
        let wall = inject_creature_on_battlefield(&mut e, 0, case.id);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        advance_main1_to_declare_attackers(&mut e);
        assert!(
            e.apply_scenario_command(0, &declare_attackers(vec![wall]))
                .is_err(),
            "{}: a defender cannot be declared as an attacker",
            case.id
        );
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("the nondefender may attack");
    }
}

#[test]
fn q110_defender_activations_shire_scarecrow_produces_one_any_color_mana_once_per_turn() {
    let case = &cases()[0];
    let mut e = main1_engine(110_031_000);
    let source = inject_creature_on_battlefield(&mut e, 0, case.id);
    give_mana(&mut e, 0, case.mana);
    let before = e.state.players[0].mana_pool.unrestricted().colorless;
    // A targetless activated mana ability resolves immediately and does not use the stack.
    apply_ability(&mut e, 0, source, 0, vec![])
        .unwrap_or_else(|error| panic!("activate the any-color mana ability: {error:?}"));
    assert!(
        e.state.stack.is_empty(),
        "a mana ability resolves without using the stack"
    );
    let after = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        before - after.colorless,
        1,
        "the printed {{1}} is debited from the generic slot"
    );
    let ordinary = after.white + after.blue + after.black + after.red + after.green;
    assert_eq!(
        ordinary, 1,
        "the ability added exactly one mana of an offered color"
    );
    assert!(
        !e.state.objects[&source].tapped,
        "the ability has no tap cost"
    );

    // The printed limit: a second activation in the same turn is rejected and spends nothing.
    let pool_after_first = (
        after.white,
        after.blue,
        after.black,
        after.red,
        after.green,
        after.colorless,
    );
    assert!(
        apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
        "the printed 'Activate only once each turn' limit rejects the second activation"
    );
    let now = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (
            now.white,
            now.blue,
            now.black,
            now.red,
            now.green,
            now.colorless,
        ),
        pool_after_first,
        "the rejected second activation spends nothing and adds nothing"
    );
}

#[test]
fn q110_defender_activations_suspicious_bookcase_makes_a_target_unblockable() {
    let case = &cases()[1];
    let mut e = main1_engine(110_032_000);
    let bookcase = inject_creature_on_battlefield(&mut e, 0, case.id);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    // Positive control: an unrestricted second attacker that the same blocker can block.
    let control = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(&mut e, 0, case.mana);
    apply_ability(&mut e, 0, bookcase, 0, target_object(attacker))
        .expect("activate the unblockable ability");
    assert!(
        e.state.objects[&bookcase].tapped,
        "the tap is an activation cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().colorless,
        0,
        "exactly the printed {{3}} was debited"
    );

    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker, control]))
        .expect("attack with the restricted creature and the control");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
    let legal = &e.initial_response_batch().legal_by_player[&1];
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == control && pair.blocker_id == blocker),
        "positive control: the unchosen attacker is an offered blocker target"
    );
    assert!(
        legal
            .legal_block_pairs
            .iter()
            .all(|pair| pair.attacker_id != attacker),
        "the target is unblockable"
    );
    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .is_err(),
        "the engine rejects the block"
    );
}

#[test]
fn q110_defender_activations_suspicious_bookcase_does_not_unblock_a_declared_blocker() {
    // The pinned 2018-07-13 ruling: "Activating Suspicious Bookcase's ability after a creature has
    // become blocked won't cause that creature to become unblocked."
    let case = &cases()[1];
    let mut e = main1_engine(110_033_000);
    let bookcase = inject_creature_on_battlefield(&mut e, 0, case.id);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");

    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("attack first");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare a legal block before the ability resolves");
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&attacker],
        [blocker],
        "the block is recorded"
    );

    // Now activate the ability. CR 500.4 emptied the pool at the step change, so fund it first. The
    // reviewed Manifold Key fixture activates here too: after a legal block is recorded the active
    // player holds priority again.
    give_mana(&mut e, 0, case.mana);
    apply_ability(&mut e, 0, bookcase, 0, target_object(attacker))
        .expect("activate after the block");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.combat.as_ref().expect("combat").blockers[&attacker],
        [blocker],
        "the pinned ruling: an already-declared block is unaffected"
    );
}

#[test]
fn q110_defender_activations_battle_rampart_grants_haste_until_end_of_turn() {
    let case = &cases()[2];
    let mut e = main1_engine(110_034_000);
    let rampart = inject_creature_on_battlefield(&mut e, 0, case.id);
    let target = inject_creature_on_battlefield(&mut e, 0, "hill_giant");
    // Make the target summoning sick so the granted haste is the only reason it can attack.
    e.state
        .objects
        .get_mut(&target)
        .expect("target")
        .summoning_sick = true;
    apply_ability(&mut e, 0, rampart, 0, target_object(target))
        .expect("activate the printed haste grant");
    assert!(
        e.state.objects[&rampart].tapped,
        "the printed {{T}} cost is paid"
    );
    // The printed ability is target-bound, so it uses the stack; resolve it and read the target.
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.characteristics(target)
            .expect("characteristics")
            .keywords
            .contains(&tricerules_cards::Keyword::Haste),
        "the target really has haste"
    );
    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![target]))
        .expect("haste lets the summoning-sick creature attack");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defending player passes to declare blockers");
    assert_eq!(e.state.turn_step, TurnStep::DeclareBlockers);
}

#[test]
fn q110_defender_activations_targeted_abilities_reject_a_noncreature() {
    // Both targeted activations print "Target creature", so a noncreature permanent is illegal.
    for (index, case_id) in ["suspicious_bookcase", "battle_rampart"]
        .into_iter()
        .enumerate()
    {
        // A missing definition would make the rejection trivially true, so require the printed
        // activation to exist first.
        let definition = tricerules_cards::registry::global()
            .get(case_id)
            .unwrap_or_else(|| {
                panic!("{case_id}: registered, so the rejection is about the target")
            });
        assert!(
            !definition.primary_face().activated_abilities.is_empty(),
            "{case_id}: the activation the target legality belongs to exists"
        );
        let mut e = main1_engine(110_035_000 + index as u64);
        let source = inject_creature_on_battlefield(&mut e, 0, case_id);
        let artifact = inject_permanent_on_battlefield(&mut e, 0, "manalith");
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 3,
                ..Default::default()
            },
        );
        assert!(
            apply_ability(&mut e, 0, source, 0, target_object(artifact)).is_err(),
            "{case_id}: a noncreature permanent is not a legal target"
        );
        assert!(
            !e.state.objects[&source].tapped,
            "{case_id}: the rejected activation pays no tap cost"
        );
        assert_eq!(
            e.state.players[0].mana_pool.unrestricted().colorless,
            3,
            "{case_id}: the rejected activation pays no mana cost"
        );
    }
}

#[test]
fn q110_defender_activations_shire_scarecrow_limit_resets_on_the_next_turn() {
    // "Activate only once each turn" resets with the turn, so this distinguishes PerTurn from
    // PerObject: the second activation this turn is rejected, and the first activation next turn is
    // accepted.
    let case = &cases()[0];
    let mut e = main1_engine(110_036_000);
    let source = inject_creature_on_battlefield(&mut e, 0, case.id);
    // Fund two activations, so the rejection of the second is the printed limit rather than an
    // empty mana pool.
    give_mana(
        &mut e,
        0,
        ManaGift {
            c: 2 * case.mana.c,
            ..Default::default()
        },
    );
    apply_ability(&mut e, 0, source, 0, vec![]).expect("first activation this turn");
    assert!(
        apply_ability(&mut e, 0, source, 0, vec![]).is_err(),
        "the second activation this turn is rejected"
    );

    // `end_active_turn` stops at the next turn's upkeep, so advance that turn to its main phase
    // before ending it. Do that twice to return to the controller's own turn.
    for _ in 0..2 {
        let active = e.state.active_player_id();
        end_active_turn(&mut e, active);
        assert_eq!(e.state.turn_step, TurnStep::Upkeep);
        pass_priority_round(&mut e);
        pass_priority_round(&mut e);
        assert_eq!(e.state.turn_step, TurnStep::Main1);
    }
    assert_eq!(
        e.state.active_player_id(),
        e.state.players[0].id,
        "back on the controller's turn"
    );
    give_mana(&mut e, 0, case.mana);
    apply_ability(&mut e, 0, source, 0, vec![])
        .unwrap_or_else(|error| panic!("the printed limit resets on the next turn: {error:?}"));
}

#[test]
fn q110_defender_activations_shapes_are_three_distinct_printed_abilities() {
    // The three activations are deliberately three shapes; a future change that collapsed them into
    // "three cards with an ability" must fail.
    let expected = [
        (Activation::AnyColorManaOncePerTurn, "activated_01"),
        (Activation::MakeTargetUnblockable, "activated_01"),
        (Activation::GrantHaste, "activated_01"),
    ];
    let mut mana_abilities = 0;
    let mut restrictions = 0;
    let mut grants = 0;
    for (case, (shape, ability_id)) in cases().iter().zip(expected) {
        assert_eq!(case.activation, shape, "{}", case.id);
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("{}: registered", case.id));
        let ability = definition
            .primary_face()
            .activated_abilities
            .first()
            .expect("one activation");
        assert_eq!(ability.ability_id.as_str(), ability_id, "{}", case.id);
        match shape {
            Activation::AnyColorManaOncePerTurn => {
                mana_abilities += 1;
                assert!(matches!(
                    ability.effect.as_slice(),
                    [tricerules_cards::SpellEffectKind::ProduceMana { .. }]
                ));
                assert!(
                    ability.activation_limit.is_some(),
                    "{}: the printed once-per-turn limit",
                    case.id
                );
                assert!(
                    ability.targeting.is_none(),
                    "{}: the mana ability takes no target",
                    case.id
                );
            }
            Activation::MakeTargetUnblockable => {
                restrictions += 1;
                assert!(matches!(
                    ability.effect.as_slice(),
                    [tricerules_cards::SpellEffectKind::ApplyCombatRestriction { .. }]
                ));
                assert!(ability.activation_limit.is_none(), "{}", case.id);
                assert!(ability.targeting.is_some(), "{}", case.id);
            }
            Activation::GrantHaste => {
                grants += 1;
                assert!(matches!(
                    ability.effect.as_slice(),
                    [tricerules_cards::SpellEffectKind::GrantKeywords { .. }]
                ));
                assert!(ability.activation_limit.is_none(), "{}", case.id);
                assert!(ability.targeting.is_some(), "{}", case.id);
            }
        }
    }
    assert_eq!(
        (mana_abilities, restrictions, grants),
        (1, 1, 1),
        "one mana ability, one combat restriction and one keyword grant"
    );
    // The Bookcase's restriction is the same one Manifold Key ships; the Rampart's activation is a
    // tap-only cost, so its two cards must not be interchangeable.
    let rampart_costs = &tricerules_cards::registry::global()
        .get("battle_rampart")
        .expect("registered")
        .primary_face()
        .activated_abilities[0]
        .costs;
    assert_eq!(
        rampart_costs,
        &[tricerules_cards::primitives::AbilityCost::Tap]
    );
    let bookcase_costs = &tricerules_cards::registry::global()
        .get("suspicious_bookcase")
        .expect("registered")
        .primary_face()
        .activated_abilities[0]
        .costs;
    assert_eq!(
        bookcase_costs.len(),
        2,
        "the Bookcase prints both a mana cost and a tap cost"
    );
}
