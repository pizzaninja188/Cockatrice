//! Issue #515 — combat roles outlive the creature or player on the other side of them, and the
//! ten "deals N damage to target attacking or blocking creature" instants that depend on it.
//!
//! CR 509.1g: a blocker remains a blocking creature until it is removed from combat or the combat
//! phase ends; CR 506.4 lists what removes a permanent from combat, and its attacker leaving is
//! not one of them. CR 510.1c: a blocking creature blocking no attackers assigns no combat damage.
//! CR 508.1k / 800.4a / 800.4e: when the attacked player leaves a multiplayer game, its attackers
//! are not removed from combat; combat damage that would be assigned to that player isn't
//! assigned. Arrows of Justice's ruling applies the first rule to exactly this kind of spell.
use super::helpers::*;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{ruled_event::Ev, TargetRefKind};

/// (card id, printed damage, mana that pays its cost).
const CARDS: [(&str, u32, ManaGift); 10] = [
    ("arrows_of_justice", 4, mana(0, 1, 2)),
    ("divine_arrow", 4, mana(1, 0, 1)),
    ("dragons_presence", 5, mana(1, 0, 2)),
    ("gideons_reproach", 4, mana(1, 0, 1)),
    ("hamato_ninpō", 4, mana(1, 0, 1)),
    ("impeccable_timing", 3, mana(1, 0, 1)),
    ("righteous_blow", 2, mana(1, 0, 0)),
    ("sandblast", 5, mana(1, 0, 2)),
    ("slash_of_talons", 2, mana(1, 0, 0)),
    ("wanderers_intervention", 4, mana(1, 0, 1)),
];

const fn mana(w: u32, r: u32, c: u32) -> ManaGift {
    ManaGift {
        w,
        u: 0,
        b: 0,
        r,
        g: 0,
        c,
    }
}

fn cost_of(card: &str) -> ManaGift {
    CARDS
        .iter()
        .find(|(id, _, _)| *id == card)
        .map(|(_, _, cost)| *cost)
        .expect("one of the #515 cards")
}

fn engine(seed: u64, players: &[i32]) -> GameEngine {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        players,
        20,
        Some(
            players
                .iter()
                .map(|_| deck_with("forest", &["grizzly_bears", "grizzly_bears"]))
                .collect(),
        ),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut engine);
    engine
}

fn to_declare_attackers(engine: &mut GameEngine) {
    let active = engine.state.active_player_id();
    engine
        .apply_scenario_command(active, &primitive_yield())
        .expect("main phase to beginning of combat");
    pass_priority_round(engine);
    assert_eq!(engine.state.turn_step, TurnStep::DeclareAttackers);
}

fn advance_to(engine: &mut GameEngine, step: TurnStep) {
    for _ in 0..8 {
        if engine.state.turn_step == step {
            return;
        }
        pass_priority_round(engine);
    }
    assert_eq!(engine.state.turn_step, step);
}

/// Put `card` in `caster`'s hand, pay `cost` and cast it at `target`.
fn cast_paid(
    engine: &mut GameEngine,
    caster: usize,
    card: &str,
    cost: ManaGift,
    target: u32,
) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    inject_card_into_hand(engine, caster, card);
    give_mana(engine, caster as i32, cost);
    let slot = hand_index_for_card(engine, caster, card);
    engine.apply_scenario_command(caster as i32, &cast_spell(slot, target_object(target)))
}

/// Cast one of the #515 cards with its printed cost and resolve it.
fn cast_and_resolve(engine: &mut GameEngine, caster: usize, card: &str, target: u32) {
    cast_paid(engine, caster, card, cost_of(card), target)
        .unwrap_or_else(|error| panic!("{card} at {target}: {error:?}"));
    pass_priority_round(engine);
    assert!(engine.state.stack.is_empty(), "{card} resolved");
}

fn removed_from_combat(batch: &RuledEventBatch) -> Vec<u32> {
    batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::RemovedFromCombat(removed)) => Some(removed.object_ids.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// CR 509.1g and the Arrows of Justice ruling: the blocker stays a blocking creature after the
/// attacker it blocked dies, through the end-of-combat step; it deals and receives no combat damage
/// (CR 510.1c), and the role ends with the combat phase.
#[test]
fn issue_515_blocker_remains_blocking_after_its_attacker_leaves_combat() {
    let mut engine = engine(515_001, &[0, 1]);
    let attacker = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    let blocker = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 7, 7);
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    advance_to(&mut engine, TurnStep::DeclareBlockers);
    engine
        .apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: attacker,
                blocker_id: blocker,
            }]),
        )
        .expect("block");
    assert_eq!(engine.state.priority_player_id(), 0);

    cast_and_resolve(&mut engine, 0, "righteous_blow", attacker);
    assert_eq!(engine.state.objects[&attacker].zone, Zone::Graveyard);

    let batch = cast_paid(&mut engine, 0, "arrows_of_justice", mana(0, 1, 2), blocker)
        .expect("the blocker is still blocking; {2}{R} pays the hybrid with red");
    assert!(removed_from_combat(&batch).is_empty());
    pass_priority_round(&mut engine);
    assert_eq!(engine.state.objects[&blocker].damage, 4);

    advance_to(&mut engine, TurnStep::EndCombat);
    assert_eq!(
        engine.state.objects[&blocker].damage, 4,
        "a blocker blocking no attacker deals and is dealt no combat damage"
    );
    assert_eq!(engine.state.players[0].life, 20);
    assert_eq!(engine.state.players[1].life, 20);
    cast_and_resolve(&mut engine, 0, "slash_of_talons", blocker);
    assert_eq!(
        engine.state.objects[&blocker].damage, 6,
        "the blocker is still blocking in the end-of-combat step"
    );

    advance_to(&mut engine, TurnStep::Main2);
    let error = cast_paid(
        &mut engine,
        0,
        "divine_arrow",
        cost_of("divine_arrow"),
        blocker,
    )
    .expect_err("the blocking role ends with the combat phase");
    assert!(format!("{error:?}").contains("Illegal"));
}

/// CR 800.4a/800.4e: an attacker whose attacked player leaves stays attacking — still a legal
/// "attacking creature" target and never reported removed from combat — and assigns no combat
/// damage, while the other defender's attacker is unaffected.
#[test]
fn issue_515_attacker_remains_attacking_after_the_attacked_player_leaves() {
    let mut engine = engine(515_002, &[0, 1, 2]);
    let orphaned = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 9, 9);
    let other = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    to_declare_attackers(&mut engine);
    let options = engine.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .clone();
    let edge = |attacker: u32, player: u32| {
        options
            .iter()
            .find(|edge| {
                edge.attacker_object_id == attacker
                    && edge.defender.as_ref().is_some_and(|defender| {
                        defender.kind == TargetRefKind::Player as i32
                            && defender.object_id == player
                    })
            })
            .cloned()
            .expect("engine-published attack edge")
    };
    engine
        .apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::DeclareAttackers(DeclareAttackers {
                    assignments: vec![edge(orphaned, 1), edge(other, 2)],
                })),
            },
        )
        .expect("split the attack");

    let departure = engine
        .apply_scenario_command(1, &concede())
        .expect("the attacked player leaves");
    assert!(
        !removed_from_combat(&departure).contains(&orphaned),
        "leaving the game does not remove the other player's attacker from combat"
    );
    let combat = engine.state.combat.as_ref().unwrap();
    assert!(combat.attacking.contains(&orphaned));
    assert!(combat.attacking.contains(&other));

    cast_and_resolve(&mut engine, 0, "divine_arrow", orphaned);
    assert_eq!(engine.state.objects[&orphaned].damage, 4);

    advance_to(&mut engine, TurnStep::EndCombat);
    assert!(engine
        .state
        .combat
        .as_ref()
        .unwrap()
        .attacking
        .contains(&orphaned));
    assert_eq!(engine.state.players[0].life, 20);
    assert_eq!(
        engine.state.players[1].life, 20,
        "no combat damage is assigned to a departed player"
    );
    assert_eq!(engine.state.players[2].life, 18);
    cast_and_resolve(&mut engine, 0, "impeccable_timing", orphaned);
    assert_eq!(
        engine.state.objects[&orphaned].damage, 7,
        "the creature remains attacking through end of combat"
    );
}

/// Every card deals exactly its printed damage to an attacking creature (and to a blocking one)
/// and cannot target a creature that is neither; the rejected cast changes nothing.
#[test]
fn issue_515_cards_damage_attacking_or_blocking_creatures() {
    for (index, (card, amount, cost)) in CARDS.into_iter().enumerate() {
        let mut engine = engine(515_100 + index as u64, &[0, 1]);
        let attacker = inject_creature_with_stats(&mut engine, 0, "grizzly_bears", 9, 9);
        let blocker = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 9, 9);
        let idle = inject_creature_with_stats(&mut engine, 1, "grizzly_bears", 9, 9);
        to_declare_attackers(&mut engine);
        engine
            .apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare attacker");

        inject_card_into_hand(&mut engine, 0, card);
        give_mana(&mut engine, 0, cost);
        let slot = hand_index_for_card(&engine, 0, card);
        let before = engine.diagnostic_snapshot().unwrap();
        let error = engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(idle)))
            .expect_err("an idle creature is neither attacking nor blocking");
        assert!(format!("{error:?}").contains("Illegal"), "{card}");
        assert_eq!(
            engine.diagnostic_snapshot().unwrap(),
            before,
            "{card}: rejection is atomic"
        );

        engine
            .apply_scenario_command(0, &cast_spell(slot, target_object(attacker)))
            .unwrap_or_else(|error| panic!("{card} at the attacker: {error:?}"));
        pass_priority_round(&mut engine);
        assert!(engine.state.stack.is_empty(), "{card} resolved");
        assert_eq!(engine.state.objects[&attacker].damage, amount, "{card}");
        assert!(engine.state.players[0]
            .graveyard
            .iter()
            .any(|oid| engine.state.objects[oid].card_id == card));

        advance_to(&mut engine, TurnStep::DeclareBlockers);
        engine
            .apply_scenario_command(
                1,
                &declare_blockers(vec![BlockPair {
                    attacker_id: attacker,
                    blocker_id: blocker,
                }]),
            )
            .expect("block");
        cast_and_resolve(&mut engine, 0, card, blocker);
        assert_eq!(engine.state.objects[&blocker].damage, amount, "{card}");
        assert_eq!(engine.state.objects[&idle].damage, 0, "{card}");
    }
}

/// Arrows of Justice's {R/W} hybrid symbol is payable with white as well as red; and a spell whose
/// sole target leaves before resolution fizzles to its owner's graveyard without dealing damage.
#[test]
fn issue_515_arrows_white_hybrid_and_fizzle() {
    let mut engine = engine(515_200, &[0, 1]);
    let attacker = move_ready_to_battlefield(&mut engine, 0, "grizzly_bears");
    to_declare_attackers(&mut engine);
    engine
        .apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare attacker");
    cast_paid(&mut engine, 0, "arrows_of_justice", mana(1, 0, 2), attacker)
        .expect("{2}{W} pays the hybrid with white");
    let arrows = engine.state.stack.last().expect("Arrows on the stack").id;
    cast_and_resolve_in_response(&mut engine, attacker);
    assert_eq!(engine.state.objects[&attacker].zone, Zone::Graveyard);
    pass_priority_round(&mut engine);
    assert!(engine.state.stack.is_empty());
    assert_eq!(
        engine.state.objects[&arrows].zone,
        Zone::Graveyard,
        "the fizzled Arrows of Justice is in its owner's graveyard"
    );
    assert_eq!(engine.state.players[1].life, 20);
}

/// Righteous Blow cast in response kills the 2/2 attacker before the first spell resolves.
fn cast_and_resolve_in_response(engine: &mut GameEngine, target: u32) {
    cast_paid(
        engine,
        0,
        "righteous_blow",
        cost_of("righteous_blow"),
        target,
    )
    .expect("respond with Righteous Blow");
    pass_priority_round(engine);
}
