//! Actual-card scenarios for the reviewed queue-v108 `attacks each combat if able` family:
//! Deathbellow Raider, Impetuous Sunchaser and Kuldotha Ringleader.
//!
//! Expectations are printed Oracle values. CR 508.1d requires an able must-attack creature to be
//! declared as an attacker; the requirement does not apply while the creature is summoning sick
//! (CR 302.6) or otherwise unable. CR 702.91 defines battle cry: whenever the creature attacks,
//! each *other* attacking creature gets +1/+0 until end of turn. CR 702.9 and 702.10 govern flying
//! and haste.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;

struct Case {
    id: &'static str,
    power: u32,
    toughness: u32,
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "deathbellow_raider",
            power: 2,
            toughness: 3,
        },
        Case {
            id: "impetuous_sunchaser",
            power: 1,
            toughness: 1,
        },
        Case {
            id: "kuldotha_ringleader",
            power: 4,
            toughness: 4,
        },
    ]
}

fn engine(seed: u64, p0_specials: &[&str], p1_specials: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("forest", p0_specials),
        deck_with("island", p1_specials),
    ]);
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
    grant_pool(&mut e, 0);
    grant_pool(&mut e, 1);
    e
}

fn pool(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn battlefield_object(e: &GameEngine, player: usize, card_id: &str) -> u32 {
    *e.state.players[player]
        .battlefield
        .iter()
        .find(|id| e.state.objects[id].card_id == card_id)
        .unwrap_or_else(|| panic!("{card_id} on battlefield"))
}

#[test]
fn q108_must_attack_cards_cast_with_exactly_their_printed_characteristics() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(108_020_000 + index as u64, &[case.id], &[]);
        // Use the deck-constructed copy: `new_object_from_card` seeds the runtime characteristic
        // from the printed face, so a plain cast exercises that seeding. `inject_card_into_hand`
        // builds a fresh GameObject with the flag hardcoded false and would hide a regression.
        ensure_card_in_hand(&mut e, 0, case.id);
        let slot = hand_index_for_card(&e, 0, case.id);
        grant_pool(&mut e, 0);
        semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
        resolve_entire_stack_two_player(&mut e);
        let object = battlefield_object(&e, 0, case.id);
        assert_eq!(
            e.state.objects[&object].zone,
            Zone::Battlefield,
            "{} reached the battlefield",
            case.id
        );
        assert_eq!(
            (e.effective_power(object), e.effective_toughness(object)),
            (Some(case.power), Some(case.toughness)),
            "{} prints the reviewed body",
            case.id
        );
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        let face = definition.primary_face();
        assert!(
            face.static_abilities.iter().any(|ability| matches!(
                &ability.definition,
                tricerules_cards::primitives::StaticAbilityDef::SelfCombatRestriction { restriction, .. }
                    if restriction.must_attack
            )),
            "{} keeps the must-attack static on the definition",
            case.id
        );
        // The runtime characteristic is seeded when the card object is constructed, so it is
        // present immediately after a normal cast; summoning sickness affects eligibility, not
        // storage.
        assert!(
            e.effective_combat_restriction(object).must_attack,
            "{}: the runtime must-attack characteristic is set by the cast",
            case.id
        );
        assert!(
            e.state.objects[&object].summoning_sick,
            "{} is summoning sick on the turn it was cast",
            case.id
        );
    }
}

#[test]
fn q108_must_attack_cards_must_be_declared_when_able() {
    for (index, case) in cases().into_iter().enumerate() {
        // The reviewed must-attack fixture enters the step through `advance_to_declare_attackers`.
        // The characteristic itself is seeded at object construction; the dev-move path is used
        // because it clears summoning sickness, which is what makes the requirement enforceable.
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            108_021_000 + index as u64,
            &[0, 1],
            20,
            Some(vec![
                deck_with("forest", &[case.id]),
                deck_with("island", &[]),
            ]),
            true,
        )
        .expect("engine");
        advance_to_declare_attackers(&mut e);
        let card = move_ready_to_battlefield(&mut e, 0, case.id);
        assert!(
            e.effective_combat_restriction(card).must_attack,
            "{}: the printed must-attack characteristic is loaded",
            case.id
        );
        // Declaring no attackers while an able must-attack creature is present is illegal.
        let rejected = e.apply_scenario_command(0, &declare_attackers(vec![]));
        assert!(
            rejected.is_err(),
            "{}: omitting an able must-attack creature is rejected",
            case.id
        );
        // Declaring it is the legal line.
        e.apply_scenario_command(0, &declare_attackers(vec![card]))
            .unwrap_or_else(|error| panic!("{}: attacking must be legal: {error:?}", case.id));
        assert!(
            e.state
                .combat
                .as_ref()
                .expect("combat")
                .attacking
                .contains(&card),
            "{}: the creature is attacking",
            case.id
        );
    }
}

#[test]
fn q108_must_attack_cards_may_be_skipped_while_unable() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = GameEngine::new(
            tricerules_cards::registry::global(),
            108_022_000 + index as u64,
            &[0, 1],
            20,
            Some(vec![
                deck_with("forest", &[case.id]),
                deck_with("island", &[]),
            ]),
            true,
        )
        .expect("engine");
        advance_to_declare_attackers(&mut e);
        let card = move_ready_to_battlefield(&mut e, 0, case.id);
        // The engine's DeclareAttackers window does not offer a must-attack creature that is
        // unable. Tapping it makes it unable (CR 508.1d enumerates tapped as unable).
        e.state.objects.get_mut(&card).expect("object").tapped = true;
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .unwrap_or_else(|error| {
                panic!("{}: a tapped creature need not attack: {error:?}", case.id)
            });
        assert!(
            e.state
                .combat
                .as_ref()
                .map(|combat| combat.attacking.is_empty())
                .unwrap_or(true),
            "{}: the tapped creature is not attacking",
            case.id
        );
    }
}

#[test]
fn q108_deathbellow_raider_regenerates_for_two_black() {
    let mut e = engine(108_023_001, &["deathbellow_raider"], &[]);
    inject_card_into_hand(&mut e, 0, "deathbellow_raider");
    let slot = hand_index_for_card(&e, 0, "deathbellow_raider");
    grant_pool(&mut e, 0);
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    let raider = battlefield_object(&e, 0, "deathbellow_raider");
    // The {2}{B} cost is real: with the pool emptied the activation is rejected.
    {
        let pool = e.state.players[0].mana_pool.ordinary_mut();
        pool.white = 0;
        pool.blue = 0;
        pool.black = 0;
        pool.red = 0;
        pool.green = 0;
        pool.colorless = 0;
    }
    let generation = e
        .state
        .zone_change_generation
        .get(&raider)
        .copied()
        .unwrap_or(0);
    let stale = e.apply_command(0, &activate_ability(raider, 0, vec![]));
    assert!(
        stale.is_err(),
        "the fixture binds the current generation below"
    );
    let mut command = activate_ability(raider, 0, vec![]);
    if let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(activation)) =
        command.cmd.as_mut()
    {
        activation.expected_zone_change_generation = generation;
    }
    let without_mana = e.apply_command(0, &command);
    assert!(without_mana.is_err(), "regeneration needs {{2}}{{B}}");
    // Fund it and regenerate, then destroy it: the shield replaces the destruction.
    grant_pool(&mut e, 0);
    let before = pool(&e, 0);
    let mut command = activate_ability(raider, 0, vec![]);
    if let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(activation)) =
        command.cmd.as_mut()
    {
        activation.expected_zone_change_generation = generation;
    }
    semantic::accepted(&mut e, 0, &command);
    assert_eq!(
        pool(&e, 0),
        (
            before.0,
            before.1,
            before.2 - 1,
            before.3,
            before.4,
            before.5 - 2
        ),
        "regeneration spends exactly two generic and one black"
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        e.state.objects[&raider].regeneration_shields > 0,
        "the activated ability installs a regeneration shield"
    );
    // Destroy it; the shield saves it and taps it instead.
    inject_card_into_hand(&mut e, 1, "murder");
    grant_pool(&mut e, 1);
    // The active player must pass priority before the other player may announce a spell.
    semantic::accepted(&mut e, 0, &pass());
    let victim = raider;
    let slot = hand_index_for_card(&e, 1, "murder");
    semantic::accepted(&mut e, 1, &cast_spell(slot, target_object(victim)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&raider].zone,
        Zone::Battlefield,
        "the regeneration shield replaces the destroy"
    );
    assert!(
        e.state.objects[&raider].tapped,
        "regeneration taps the creature"
    );
    assert_eq!(
        e.state.objects[&raider].regeneration_shields, 0,
        "the shield is consumed"
    );
}

#[test]
fn q108_impetuous_sunchaser_pairs_flying_and_haste_on_one_printed_line() {
    let mut e = engine(108_024_001, &["impetuous_sunchaser"], &[]);
    inject_card_into_hand(&mut e, 0, "impetuous_sunchaser");
    let slot = hand_index_for_card(&e, 0, "impetuous_sunchaser");
    grant_pool(&mut e, 0);
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    let sunchaser = battlefield_object(&e, 0, "impetuous_sunchaser");
    assert!(
        e.effective_has_keyword(sunchaser, Keyword::Flying),
        "the comma-joined first line grants flying"
    );
    assert!(
        e.effective_has_keyword(sunchaser, Keyword::Haste),
        "the comma-joined first line grants haste"
    );
    let definition = tricerules_cards::registry::global()
        .get("impetuous_sunchaser")
        .expect("registered");
    let face = definition.primary_face();
    assert_eq!(
        face.keywords.as_slice(),
        &[Keyword::Flying, Keyword::Haste],
        "the printed line holds exactly flying and haste"
    );
}

#[test]
fn q108_kuldotha_ringleader_battle_cry_pumps_only_other_attackers() {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        108_025_001,
        &[0, 1],
        20,
        Some(vec![
            deck_with("forest", &["kuldotha_ringleader"]),
            deck_with("island", &[]),
        ]),
        true,
    )
    .expect("engine");
    advance_to_declare_attackers(&mut e);
    // A 2/2 ally joins the attack; battle cry must pump it and leave the Ringleader alone.
    let ally = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    // `advance_to_declare_attackers` injects its own attacker, so put the Ringleader in place
    // afterwards from the seeded deck.
    let ringleader = move_ready_to_battlefield(&mut e, 0, "kuldotha_ringleader");
    e.apply_scenario_command(0, &declare_attackers(vec![ringleader, ally]))
        .expect("declare both attackers");
    // Resolve the attack trigger.
    for _ in 0..8 {
        if e.state.pending_triggers.is_empty() {
            break;
        }
        answer_trigger_order_in_engine_order(&mut e);
        let priority = e.state.priority_player_id();
        semantic::accepted(&mut e, priority, &pass());
    }
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(ally),
        Some(3),
        "battle cry pumps each other attacking creature by +1/+0"
    );
    assert_eq!(
        e.effective_toughness(ally),
        Some(2),
        "battle cry does not change toughness"
    );
    assert_eq!(
        e.effective_power(ringleader),
        Some(4),
        "battle cry excludes the source"
    );
    // `advance_to_declare_attackers` injects a non-attacking bystander; it must stay 2/2, which is
    // what proves the trigger's `combat_role: Attacking` filter is load-bearing.
    let bystander = *e.state.players[0]
        .battlefield
        .iter()
        .find(|id| e.state.objects[id].card_id == "grizzly_bears" && **id != ally)
        .expect("the injected non-attacking bystander");
    assert_eq!(
        e.effective_power(bystander),
        Some(2),
        "battle cry leaves non-attacking creatures alone"
    );
}
