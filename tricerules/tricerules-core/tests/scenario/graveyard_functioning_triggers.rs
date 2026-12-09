//! Actual-card scenarios for triggered abilities that function from their owner's graveyard:
//! Flamewake Phoenix (#349, Oracle 9e43805d-3576-47d4-9331-524869ab99d0), Darklight Phoenix
//! (Oracle e4b51c2d-7e56-435b-89d6-85e33df65879) and Forsaken Miner (Oracle
//! d37e0127-6f68-438e-8b9e-a71bb3c34733).
//!
//! Expectations are printed values and rules, not emitted effects. CR 113.6k / 113.6m: an
//! ability that returns "this card from your graveyard" functions only there, so it neither
//! triggers from the battlefield nor returns a card that has since changed zones (CR 400.7).
//! CR 603.4: the intervening-if is checked when the ability would trigger and again on
//! resolution; Flamewake's 2024-11-08 ruling: a failed recheck offers no {R} payment.
//! CR 108.4a / 603.3a: a graveyard card's owner controls its triggered ability. Forsaken
//! Miner's 2024-04-12 rulings: it must be in the graveyard as the crime is committed, and {B}
//! is chosen on resolution.
//!
//! Persistent Marshstalker (#396, Oracle 77eb76cf-a361-44e0-aeee-e8ef4b695799): threshold is an
//! unfiltered count of its owner's graveyard, itself included. Its 2024-07-26 rulings: as it
//! returns its controller chooses which player, planeswalker or battle it attacks (CR 508.4),
//! and it was never declared as an attacker.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::primitives::Keyword;
use tricerules_core::state::CombatDefenderTarget;
use tricerules_core::{TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChoiceKind, CombatDefenderOption, DeclareAttackers,
    ResolutionChoiceDecision, RuledCommand, SubmitResolutionChoice, TargetRefKind,
};

const FLAMEWAKE: &str = "flamewake_phoenix";
const DARKLIGHT: &str = "darklight_phoenix";
const MINER: &str = "forsaken_miner";
const MARSHSTALKER: &str = "persistent_marshstalker";

fn engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![deck_with("mountain", &[]), deck_with("forest", &[])]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn decision(decision: ResolutionChoiceDecision) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            decision: decision as i32,
            selected_branch_index: 0,
            ..Default::default()
        })),
    }
}

fn generation(e: &GameEngine, object: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object)
        .copied()
        .unwrap_or(0)
}

/// Move from the first main phase into the active player's beginning of combat (CR 506.1).
fn enter_beginning_of_combat(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("enter beginning of combat");
    assert_eq!(e.state.turn_step, TurnStep::BeginCombat);
}

/// The single trigger on the stack comes from `source` in the graveyard and is controlled by
/// its owner.
fn assert_graveyard_trigger_on_stack(e: &GameEngine, source: u32, owner: i32) {
    assert_eq!(e.state.stack.len(), 1, "exactly one triggered ability");
    let item = e.state.stack.last().expect("trigger");
    assert!(item.is_triggered);
    assert_eq!(item.source_permanent_id, Some(source));
    assert_eq!(item.source_zone_change, generation(e, source));
    assert_eq!(item.controller, owner, "CR 108.4a / 603.3a: its owner");
    assert_eq!(e.state.objects[&source].zone, Zone::Graveyard);
}

fn pass_until_resolution_choice(e: &mut GameEngine) {
    for _ in 0..4 {
        if e.state.pending_resolution.is_some() {
            return;
        }
        pass_priority_round(e);
    }
    panic!("the optional payment must be offered on resolution");
}

/// Choose the optional payment branch, then pay its mana while the ability resolves.
fn pay_branch(e: &mut GameEngine) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    e.apply_scenario_command(0, &decision(ResolutionChoiceDecision::SelectBranch))
        .expect("choose to pay");
    submit_mana_resolution_decision(e, 0, ResolutionChoiceDecision::PayMana)
}

fn red_mana(e: &mut GameEngine, red: u32) {
    give_mana(
        e,
        0,
        ManaGift {
            r: red,
            ..Default::default()
        },
    );
}

#[test]
fn flamewake_pays_red_to_return_from_the_graveyard_then_must_attack() {
    let mut e = engine(349_100_001);
    inject_permanent_on_battlefield(&mut e, 0, "colossal_dreadmaw");
    let phoenix = inject_graveyard_card(&mut e, 0, FLAMEWAKE);
    let old_generation = generation(&e, phoenix);

    enter_beginning_of_combat(&mut e);
    assert_graveyard_trigger_on_stack(&e, phoenix, 0);
    pass_until_resolution_choice(&mut e);
    let pending = e.state.pending_resolution.as_ref().expect("payment prompt");
    assert_eq!(pending.deciding_player, 0);
    assert_eq!(
        pending.presentation.choice_kind,
        ChoiceKind::ResolutionBranch
    );

    red_mana(&mut e, 1);
    pay_branch(&mut e).expect("pay {R}");
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&phoenix].zone, Zone::Battlefield);
    assert!(e.state.players[0].battlefield.contains(&phoenix));
    assert!(!e.state.players[0].graveyard.contains(&phoenix));
    assert_eq!(
        generation(&e, phoenix),
        old_generation + 1,
        "CR 400.7: one zone change"
    );
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().red,
        0,
        "exactly the printed {{R}} was spent"
    );

    // Haste lets the returned Phoenix attack this turn, so it must (CR 508.1d).
    assert!(e.effective_has_keyword(phoenix, Keyword::Haste));
    assert!(e.effective_has_keyword(phoenix, Keyword::Flying));
    assert!(e.effective_combat_restriction(phoenix).must_attack);
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("beginning of combat ends");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .is_err(),
        "the able returned Phoenix must attack"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![phoenix]))
        .expect("it attacks");
}

#[test]
fn flamewake_declining_or_lacking_red_leaves_it_in_the_graveyard() {
    let mut e = engine(349_100_002);
    inject_permanent_on_battlefield(&mut e, 0, "colossal_dreadmaw");
    let phoenix = inject_graveyard_card(&mut e, 0, FLAMEWAKE);
    enter_beginning_of_combat(&mut e);
    pass_until_resolution_choice(&mut e);
    red_mana(&mut e, 1);
    e.apply_scenario_command(0, &decision(ResolutionChoiceDecision::Decline))
        .expect("decline the optional {R}");
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&phoenix].zone, Zone::Graveyard);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().red, 1);

    let mut broke = engine(349_100_003);
    inject_permanent_on_battlefield(&mut broke, 0, "colossal_dreadmaw");
    let phoenix = inject_graveyard_card(&mut broke, 0, FLAMEWAKE);
    enter_beginning_of_combat(&mut broke);
    pass_until_resolution_choice(&mut broke);
    assert!(
        pay_branch(&mut broke).is_err(),
        "{{R}} can't be paid without red mana"
    );
    assert_eq!(broke.state.objects[&phoenix].zone, Zone::Graveyard);
    assert!(
        broke.state.pending_resolution.is_some(),
        "still awaiting a legal answer"
    );
}

#[test]
fn flamewake_ferocious_is_checked_when_it_triggers_and_on_resolution() {
    // No creature with power 4 or greater: it doesn't trigger at all.
    let mut none = engine(349_100_004);
    inject_creature_on_battlefield(&mut none, 0, "grizzly_bears");
    let phoenix = inject_graveyard_card(&mut none, 0, FLAMEWAKE);
    enter_beginning_of_combat(&mut none);
    assert!(none.state.stack.is_empty() && none.state.pending_triggers.is_empty());
    assert_eq!(none.state.objects[&phoenix].zone, Zone::Graveyard);

    // An opponent's 4-power creature doesn't satisfy "you control".
    let mut theirs = engine(349_100_005);
    inject_permanent_on_battlefield(&mut theirs, 1, "colossal_dreadmaw");
    inject_graveyard_card(&mut theirs, 0, FLAMEWAKE);
    enter_beginning_of_combat(&mut theirs);
    assert!(theirs.state.stack.is_empty());

    // The 2024-11-08 ruling: the creature is gone on resolution, so no {R} is offered.
    let mut lost = engine(349_100_006);
    let big = inject_permanent_on_battlefield(&mut lost, 0, "colossal_dreadmaw");
    let phoenix = inject_graveyard_card(&mut lost, 0, FLAMEWAKE);
    enter_beginning_of_combat(&mut lost);
    assert_graveyard_trigger_on_stack(&lost, phoenix, 0);
    move_permanent_to_graveyard(&mut lost, 0, big);
    red_mana(&mut lost, 1);
    pass_priority_round(&mut lost);
    assert!(lost.state.pending_resolution.is_none(), "no payment prompt");
    assert!(lost.state.stack.is_empty());
    assert_eq!(lost.state.objects[&phoenix].zone, Zone::Graveyard);
    assert_eq!(lost.state.players[0].mana_pool.unrestricted().red, 1);
}

#[test]
fn flamewake_does_nothing_once_the_card_has_left_its_graveyard() {
    let mut e = engine(349_100_007);
    inject_permanent_on_battlefield(&mut e, 0, "colossal_dreadmaw");
    let phoenix = inject_graveyard_card(&mut e, 0, FLAMEWAKE);
    enter_beginning_of_combat(&mut e);
    assert_graveyard_trigger_on_stack(&e, phoenix, 0);
    // It leaves and comes back: CR 400.7 makes it a new object the ability doesn't know.
    e.state.players[0].graveyard.retain(|id| *id != phoenix);
    e.state.players[0].exile.push(phoenix);
    e.state.objects.get_mut(&phoenix).unwrap().zone = Zone::Exile;
    *e.state.zone_change_generation.entry(phoenix).or_default() += 1;
    e.state.players[0].exile.retain(|id| *id != phoenix);
    e.state.players[0].graveyard.push(phoenix);
    e.state.objects.get_mut(&phoenix).unwrap().zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(phoenix).or_default() += 1;

    pass_until_resolution_choice(&mut e);
    red_mana(&mut e, 1);
    pay_branch(&mut e).expect("{R} may still be paid");
    assert!(e.state.stack.is_empty());
    assert_eq!(
        e.state.objects[&phoenix].zone,
        Zone::Graveyard,
        "the new object stays put"
    );
}

#[test]
fn flamewake_triggers_only_from_its_graveyard_on_its_owners_turn() {
    // On the battlefield, the graveyard ability doesn't function (CR 113.6m).
    let mut on_battlefield = engine(349_100_008);
    inject_permanent_on_battlefield(&mut on_battlefield, 0, "colossal_dreadmaw");
    inject_creature_on_battlefield(&mut on_battlefield, 0, FLAMEWAKE);
    enter_beginning_of_combat(&mut on_battlefield);
    assert!(on_battlefield.state.stack.is_empty());
    assert!(on_battlefield.state.pending_triggers.is_empty());

    // In hand or exile it doesn't function either.
    let mut elsewhere = engine(349_100_009);
    inject_permanent_on_battlefield(&mut elsewhere, 0, "colossal_dreadmaw");
    inject_card_into_hand(&mut elsewhere, 0, FLAMEWAKE);
    enter_beginning_of_combat(&mut elsewhere);
    assert!(elsewhere.state.stack.is_empty());

    // "On your turn": an opponent's Phoenix in its owner's graveyard stays quiet.
    let mut opponents = engine(349_100_010);
    inject_permanent_on_battlefield(&mut opponents, 1, "colossal_dreadmaw");
    let phoenix = inject_graveyard_card(&mut opponents, 1, FLAMEWAKE);
    enter_beginning_of_combat(&mut opponents);
    assert!(opponents.state.stack.is_empty());
    assert_eq!(opponents.state.objects[&phoenix].zone, Zone::Graveyard);
}

#[test]
fn darklight_returns_without_payment_after_two_creature_deaths() {
    let mut e = engine(349_100_011);
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let phoenixes = [
        inject_graveyard_card(&mut e, 0, DARKLIGHT),
        inject_graveyard_card(&mut e, 0, DARKLIGHT),
    ];
    for bear in [first, second] {
        inject_card_into_hand(&mut e, 0, "lightning_bolt");
        grant_pool(&mut e, 0);
        e.apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&e, 0, "lightning_bolt"),
                target_object(bear),
            ),
        )
        .expect("bolt a bear");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(e.state.objects[&bear].zone, Zone::Graveyard);
    }

    enter_beginning_of_combat(&mut e);
    // Each card in the graveyard has its own trigger.
    resolve_entire_stack_two_player(&mut e);
    assert!(e.state.pending_resolution.is_none(), "nothing to pay");
    for phoenix in phoenixes {
        assert_eq!(e.state.objects[&phoenix].zone, Zone::Battlefield);
        assert!(e.effective_has_keyword(phoenix, Keyword::Flying));
        assert!(e.effective_has_keyword(phoenix, Keyword::Haste));
        assert_eq!(e.effective_power(phoenix), Some(3));
        assert_eq!(e.effective_toughness(phoenix), Some(2));
    }
}

#[test]
fn darklight_needs_two_deaths_this_turn() {
    let mut e = engine(349_100_012);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let phoenix = inject_graveyard_card(&mut e, 0, DARKLIGHT);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    grant_pool(&mut e, 0);
    e.apply_scenario_command(
        0,
        &cast_spell(
            hand_index_for_card(&e, 0, "lightning_bolt"),
            target_object(bear),
        ),
    )
    .expect("bolt the bear");
    resolve_entire_stack_two_player(&mut e);
    enter_beginning_of_combat(&mut e);
    assert!(e.state.stack.is_empty(), "one death is below the threshold");
    assert_eq!(e.state.objects[&phoenix].zone, Zone::Graveyard);
}

#[test]
fn forsaken_miner_returns_for_black_when_its_owner_commits_a_crime() {
    let mut e = engine(349_100_013);
    let miner = inject_graveyard_card(&mut e, 0, MINER);
    inject_card_into_hand(&mut e, 0, "lightning_bolt");
    grant_pool(&mut e, 0);
    e.apply_scenario_command(
        0,
        &cast_spell(
            hand_index_for_card(&e, 0, "lightning_bolt"),
            target_player(1),
        ),
    )
    .expect("targeting an opponent is a crime");
    assert_eq!(e.state.stack.len(), 2, "the crime trigger above the spell");
    assert_eq!(
        e.state.stack.last().unwrap().source_permanent_id,
        Some(miner)
    );
    assert_eq!(e.state.stack.last().unwrap().controller, 0);
    pass_until_resolution_choice(&mut e);
    let black_before = e.state.players[0].mana_pool.unrestricted().black;
    pay_branch(&mut e).expect("pay {B}");
    assert_eq!(e.state.objects[&miner].zone, Zone::Battlefield);
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().black,
        black_before - 1
    );
    assert!(e.effective_combat_restriction(miner).cant_block);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17, "the bolt still resolves");
}

#[test]
fn forsaken_miner_ignores_non_crimes_opponents_and_other_zones() {
    // Targeting only your own things isn't a crime.
    let mut own = engine(349_100_014);
    inject_graveyard_card(&mut own, 0, MINER);
    inject_card_into_hand(&mut own, 0, "lightning_bolt");
    grant_pool(&mut own, 0);
    own.apply_scenario_command(
        0,
        &cast_spell(
            hand_index_for_card(&own, 0, "lightning_bolt"),
            target_player(0),
        ),
    )
    .expect("bolt yourself");
    assert_eq!(own.state.stack.len(), 1, "no trigger");

    // "Whenever you commit": the opponent's crime doesn't count.
    let mut theirs = engine(349_100_015);
    inject_graveyard_card(&mut theirs, 1, MINER);
    inject_card_into_hand(&mut theirs, 0, "lightning_bolt");
    grant_pool(&mut theirs, 0);
    theirs
        .apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&theirs, 0, "lightning_bolt"),
                target_player(1),
            ),
        )
        .expect("player 0 commits the crime");
    assert_eq!(theirs.state.stack.len(), 1, "the Miner's owner didn't");

    // The 2024-04-12 ruling: it must be in the graveyard as the crime is committed.
    let mut battlefield = engine(349_100_016);
    inject_creature_on_battlefield(&mut battlefield, 0, MINER);
    inject_card_into_hand(&mut battlefield, 0, "lightning_bolt");
    grant_pool(&mut battlefield, 0);
    battlefield
        .apply_scenario_command(
            0,
            &cast_spell(
                hand_index_for_card(&battlefield, 0, "lightning_bolt"),
                target_player(1),
            ),
        )
        .expect("crime with the Miner on the battlefield");
    assert_eq!(battlefield.state.stack.len(), 1);
}

/// Player 0 owns a Rat on the battlefield and a Marshstalker plus `others` more cards in the
/// graveyard. Returns (engine, Rat, Marshstalker).
fn marshstalker_setup(seed: u64, attacker: &str, others: usize) -> (GameEngine, u32, u32) {
    let mut e = engine(seed);
    let rat = inject_creature_on_battlefield(&mut e, 0, attacker);
    let stalker = inject_graveyard_card(&mut e, 0, MARSHSTALKER);
    for _ in 0..others {
        inject_graveyard_card(&mut e, 0, "mountain");
    }
    (e, rat, stalker)
}

fn enter_declare_attackers(e: &mut GameEngine) {
    enter_beginning_of_combat(e);
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    e.apply_scenario_command(1, &pass())
        .expect("beginning of combat ends");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

/// Declare `attackers`, each attacking player 1 directly.
fn attack_player(e: &mut GameEngine, attackers: &[u32]) -> RuledEventBatch {
    let legal = e.initial_response_batch().legal_by_player[&0]
        .legal_attack_assignments
        .clone();
    let assignments = attackers
        .iter()
        .map(|attacker| {
            legal
                .iter()
                .find(|assignment| {
                    assignment.attacker_object_id == *attacker
                        && assignment
                            .defender
                            .as_ref()
                            .is_some_and(|defender| defender.kind == TargetRefKind::Player as i32)
                })
                .cloned()
                .expect("may attack player 1")
        })
        .collect();
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::DeclareAttackers(DeclareAttackers { assignments })),
        },
    )
    .expect("declare attackers")
}

fn black_and_two(e: &mut GameEngine) {
    give_mana(
        e,
        0,
        ManaGift {
            b: 1,
            c: 2,
            ..Default::default()
        },
    );
}

fn assert_attacking(e: &GameEngine, object: u32, defender: CombatDefenderTarget) {
    let combat = e.state.combat.as_ref().expect("combat");
    assert!(combat.attacking.contains(&object), "it is attacking");
    let assignment = combat.attack_assignments[&object];
    assert_eq!(assignment.defender, defender);
    assert_eq!(assignment.defending_player, 1);
    assert_eq!(assignment.attacker.object_id, object);
    assert_eq!(
        assignment.attacker.zone_change_generation,
        generation(e, object)
    );
}

#[test]
fn marshstalker_pays_to_return_tapped_and_attacking_at_exactly_seven_cards() {
    // Itself plus six others: seven, the inclusive threshold.
    let (mut e, rat, stalker) = marshstalker_setup(396_000_001, "innocuous_rat", 6);
    let old_generation = generation(&e, stalker);
    enter_declare_attackers(&mut e);
    attack_player(&mut e, &[rat]);
    assert_graveyard_trigger_on_stack(&e, stalker, 0);
    pass_until_resolution_choice(&mut e);
    assert_eq!(
        e.state
            .pending_resolution
            .as_ref()
            .unwrap()
            .presentation
            .choice_kind,
        ChoiceKind::ResolutionBranch
    );

    black_and_two(&mut e);
    let batch = pay_branch(&mut e).expect("pay {2}{B}");
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    let pool = e.state.players[0].mana_pool.unrestricted();
    assert_eq!(
        (pool.black, pool.colorless),
        (0, 0),
        "exactly {{2}}{{B}} was spent"
    );
    assert_eq!(e.state.objects[&stalker].zone, Zone::Battlefield);
    assert!(e.state.players[0].battlefield.contains(&stalker));
    assert_eq!(generation(&e, stalker), old_generation + 1, "CR 400.7");
    assert!(e.state.objects[&stalker].tapped, "enters tapped");
    // With one player to attack, that is the only choice (CR 508.4).
    assert_attacking(&e, stalker, CombatDefenderTarget::Player(1));
    assert!(batch.events.iter().any(|event| matches!(
        &event.ev,
        Some(Ev::AttackersAdded(added))
            if added.assignments.iter().any(|a| a.attacker_object_id == stalker)
    )));
    // The Rat is still attacking, and the returned Marshstalker counts it (+1/+0).
    assert!(e.state.combat.as_ref().unwrap().attacking.contains(&rat));
    assert_eq!(e.effective_power(stalker), Some(4));
    assert_eq!(e.effective_toughness(stalker), Some(1));
}

#[test]
fn marshstalker_declined_or_unpaid_stays_in_the_graveyard() {
    let (mut e, rat, stalker) = marshstalker_setup(396_000_002, "innocuous_rat", 6);
    enter_declare_attackers(&mut e);
    attack_player(&mut e, &[rat]);
    pass_until_resolution_choice(&mut e);
    black_and_two(&mut e);
    e.apply_scenario_command(0, &decision(ResolutionChoiceDecision::Decline))
        .expect("decline the optional {2}{B}");
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&stalker].zone, Zone::Graveyard);
    assert!(!e
        .state
        .combat
        .as_ref()
        .unwrap()
        .attacking
        .contains(&stalker));
    assert_eq!(e.state.players[0].mana_pool.unrestricted().black, 1);

    let (mut broke, rat, stalker) = marshstalker_setup(396_000_003, "innocuous_rat", 6);
    enter_declare_attackers(&mut broke);
    attack_player(&mut broke, &[rat]);
    pass_until_resolution_choice(&mut broke);
    give_mana(
        &mut broke,
        0,
        ManaGift {
            b: 1,
            c: 1,
            ..Default::default()
        },
    );
    assert!(
        pay_branch(&mut broke).is_err(),
        "{{2}}{{B}} needs three mana"
    );
    assert_eq!(broke.state.objects[&stalker].zone, Zone::Graveyard);
    assert!(broke.state.pending_resolution.is_some());
}

#[test]
fn marshstalker_needs_threshold_a_rat_attack_and_to_be_in_the_graveyard() {
    // Six cards, itself included: below threshold, so it never triggers (CR 603.4).
    let (mut six, rat, stalker) = marshstalker_setup(396_000_004, "innocuous_rat", 5);
    enter_declare_attackers(&mut six);
    attack_player(&mut six, &[rat]);
    assert!(six.state.stack.is_empty() && six.state.pending_triggers.is_empty());
    assert_eq!(six.state.objects[&stalker].zone, Zone::Graveyard);

    // A non-Rat attack doesn't count.
    let (mut bear, attacker, _) = marshstalker_setup(396_000_005, "grizzly_bears", 6);
    enter_declare_attackers(&mut bear);
    attack_player(&mut bear, &[attacker]);
    assert!(bear.state.stack.is_empty() && bear.state.pending_triggers.is_empty());

    // A Bear and a Rat together are "one or more Rats": one trigger.
    let (mut mixed, rat, stalker) = marshstalker_setup(396_000_006, "innocuous_rat", 6);
    let bear = inject_creature_on_battlefield(&mut mixed, 0, "grizzly_bears");
    enter_declare_attackers(&mut mixed);
    attack_player(&mut mixed, &[bear, rat]);
    assert_graveyard_trigger_on_stack(&mixed, stalker, 0);

    // On the battlefield, its graveyard ability doesn't function, even as an attacking Rat.
    let mut e = engine(396_000_007);
    let on_battlefield = inject_creature_on_battlefield(&mut e, 0, MARSHSTALKER);
    for _ in 0..7 {
        inject_graveyard_card(&mut e, 0, "mountain");
    }
    enter_declare_attackers(&mut e);
    attack_player(&mut e, &[on_battlefield]);
    assert!(e.state.stack.is_empty() && e.state.pending_triggers.is_empty());

    // The intervening-if is rechecked on resolution: no payment is offered at six cards.
    let (mut lost, rat, stalker) = marshstalker_setup(396_000_008, "innocuous_rat", 6);
    enter_declare_attackers(&mut lost);
    attack_player(&mut lost, &[rat]);
    assert_graveyard_trigger_on_stack(&lost, stalker, 0);
    let milled = *lost.state.players[0]
        .graveyard
        .iter()
        .find(|id| **id != stalker)
        .unwrap();
    lost.state.players[0].graveyard.retain(|id| *id != milled);
    lost.state.players[0].exile.push(milled);
    lost.state.objects.get_mut(&milled).unwrap().zone = Zone::Exile;
    black_and_two(&mut lost);
    pass_priority_round(&mut lost);
    assert!(lost.state.pending_resolution.is_none(), "no payment prompt");
    assert!(lost.state.stack.is_empty());
    assert_eq!(lost.state.objects[&stalker].zone, Zone::Graveyard);
}

#[test]
fn marshstalker_chooses_what_it_attacks_as_it_returns() {
    let (mut e, rat, stalker) = marshstalker_setup(396_000_009, "innocuous_rat", 6);
    let jace = inject_permanent_on_battlefield(&mut e, 1, "jace_beleren");
    e.state
        .objects
        .get_mut(&jace)
        .unwrap()
        .set_counter(tricerules_cards::CounterKind::Loyalty, 3);
    enter_declare_attackers(&mut e);
    attack_player(&mut e, &[rat]);
    pass_until_resolution_choice(&mut e);
    black_and_two(&mut e);
    let batch = pay_branch(&mut e).expect("pay {2}{B}");
    let options = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::ResolutionChoiceRequired(choice)) => {
                assert_eq!(
                    choice.choice_kind,
                    ChoiceKind::AttackingTokenDefender as i32
                );
                assert_eq!(choice.deciding_player_id, 0);
                assert_eq!((choice.min, choice.max), (1, 1));
                Some(choice.combat_defender_options.clone())
            }
            _ => None,
        })
        .expect("CR 508.4 defender choice");
    assert_eq!(options.len(), 2, "player 1 or Jace");
    assert_eq!(e.state.objects[&stalker].zone, Zone::Graveyard, "not yet");
    let jace_option = options
        .iter()
        .find(|option| {
            option
                .defender
                .as_ref()
                .is_some_and(|d| d.object_id == jace)
        })
        .cloned()
        .expect("Jace option");

    let submit = |option: CombatDefenderOption| RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: 0,
            chosen_combat_defender: Some(option),
            ..Default::default()
        })),
    };
    let mut stale = jace_option;
    stale.defender_zone_change_generation += 1;
    assert!(e.apply_scenario_command(0, &submit(stale)).is_err());
    assert!(
        e.state.pending_resolution.is_some(),
        "rejection keeps the prompt"
    );
    assert_eq!(e.state.objects[&stalker].zone, Zone::Graveyard);

    // The 2024-07-26 ruling: it needn't attack what the Rat attacks.
    e.apply_scenario_command(0, &submit(jace_option))
        .expect("attack Jace");
    assert!(e.state.stack.is_empty() && e.state.pending_resolution.is_none());
    assert_eq!(e.state.objects[&stalker].zone, Zone::Battlefield);
    assert!(e.state.objects[&stalker].tapped);
    let combat = e.state.combat.as_ref().unwrap();
    assert!(matches!(
        combat.attack_assignments[&stalker].defender,
        CombatDefenderTarget::Permanent(defender) if defender.object_id == jace
    ));
    assert!(matches!(
        combat.attack_assignments[&rat].defender,
        CombatDefenderTarget::Player(1)
    ));
}
