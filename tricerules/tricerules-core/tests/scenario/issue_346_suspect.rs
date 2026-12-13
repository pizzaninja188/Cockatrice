//! Issue #346: the suspected designation (CR 701.60) and its first complete cards.
//!
//! A suspected permanent has menace and "This creature can't block" for as long as it is
//! suspected (CR 701.60c). The designation is not an ability and not a copiable value
//! (CR 701.60b), a suspected permanent can't become suspected again (CR 701.60d), and it lasts
//! until the permanent leaves the battlefield or an effect ends it (CR 701.60a). The 2024-02-02
//! rulings add that losing all abilities removes menace and "can't block" without ending the
//! designation. Expected values come from printed Oracle text and these rules, not engine output.
use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::PermanentDesignation::Suspected;
use tricerules_cards::{ContinuousEffectKind, CounterKind, EffectDuration, Keyword};
use tricerules_core::{AffectedScope, ContinuousEffect, GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::{
    ruled_command::Cmd, ChooseTriggerTarget, ResolutionChoiceDecision, RuledCommand, TargetRef,
};

fn engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("mountain", &[]), deck_with("plains", &[])]);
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

fn suspected(e: &GameEngine, oid: u32) -> bool {
    e.state.has_designation(oid, Suspected)
}

fn has_menace(e: &GameEngine, oid: u32) -> bool {
    e.characteristics(oid)
        .is_some_and(|characteristics| characteristics.keywords.contains(&Keyword::Menace))
}

fn cant_block(e: &GameEngine, oid: u32) -> bool {
    e.effective_combat_restriction(oid).cant_block
}

/// Cast `card_id` from `player`'s hand and pass priority until the spell has resolved. Any
/// triggered ability it creates is left for the caller.
fn cast(
    e: &mut GameEngine,
    player: i32,
    card_id: &str,
    mana: ManaGift,
    targets: Vec<TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player as usize, card_id);
    give_mana(e, player, mana);
    let slot = hand_index_for_card(e, player as usize, card_id);
    e.apply_scenario_command(player, &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    pass_both_players(e);
    card
}

fn choose_trigger_target(object_id: Option<u32>) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: object_id.map(target_object).unwrap_or_default(),
        })),
    }
}

fn target_in_group(object_id: u32, group_index: u32) -> TargetRef {
    TargetRef {
        object_id,
        group_index,
        ..Default::default()
    }
}

/// Cast Rune-Brand Juggler and point its enters trigger at `target`, resolving everything.
fn cast_juggler_suspecting(e: &mut GameEngine, target: Option<u32>) -> u32 {
    let juggler = cast(
        e,
        0,
        "rune-brand_juggler",
        ManaGift {
            b: 1,
            r: 1,
            ..Default::default()
        },
        Vec::new(),
    );
    e.apply_scenario_command(
        0,
        &choose_trigger_target(target.map(|t| if t == u32::MAX { juggler } else { t })),
    )
    .expect("choose the Juggler's enters target");
    resolve_entire_stack_two_player(e);
    juggler
}

/// Activate Rune-Brand Juggler's sacrifice ability against the source's current generation.
fn juggler_activation(e: &GameEngine, juggler: u32, target: u32, sacrificed: u32) -> RuledCommand {
    let mut command = activate_ability_with_costs(
        juggler,
        0,
        target_object(target),
        vec![permanent_cost_selection(1, sacrificed)],
    );
    let Some(Cmd::ActivateAbility(ability)) = command.cmd.as_mut() else {
        unreachable!("activate_ability_with_costs builds an ActivateAbility command");
    };
    ability.expected_zone_change_generation = e
        .state
        .zone_change_generation
        .get(&juggler)
        .copied()
        .unwrap_or(0);
    command
}

fn remove_all_abilities(e: &mut GameEngine, oid: u32, timestamp: u64) {
    e.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(oid),
        kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp,
    });
}

fn advance_main1_to_declare_attackers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes in beginning of combat");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes in beginning of combat");
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn pass_to_declare_blockers(e: &mut GameEngine) {
    e.apply_scenario_command(0, &pass())
        .expect("active player passes after attackers");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes after attackers");
}

fn block(attacker_id: u32, blockers: &[u32]) -> RuledCommand {
    declare_blockers(
        blockers
            .iter()
            .map(|&blocker_id| BlockPair {
                attacker_id,
                blocker_id,
            })
            .collect(),
    )
}

#[test]
fn issue_346_person_of_interest_suspects_itself_and_creates_a_detective() {
    let mut e = engine(346_001);
    let person = cast(
        &mut e,
        0,
        "person_of_interest",
        ManaGift {
            r: 1,
            c: 3,
            ..Default::default()
        },
        Vec::new(),
    );
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(e.state.objects[&person].zone, Zone::Battlefield);
    assert!(suspected(&e, person));
    assert!(has_menace(&e, person), "CR 701.60c: menace");
    assert!(cant_block(&e, person), "CR 701.60c: can't block");
    let labels = zone_view_rules_annotation_labels(&mut e, 0, person);
    for label in ["Suspected", "Menace", "Can't block"] {
        assert!(labels.iter().any(|l| l == label), "{label} in {labels:?}");
    }
    let [detective] = battlefield_token_oids(&e, 0, "detective_wu_2_2")[..] else {
        panic!("exactly one Detective token");
    };
    assert!(
        !suspected(&e, detective),
        "only Person of Interest is suspected"
    );
    assert!(!has_menace(&e, detective) && !cant_block(&e, detective));
}

#[test]
fn issue_346_repeat_offender_suspects_then_grows_and_a_blink_ends_the_designation() {
    let mut e = engine(346_002);
    let offender = inject_creature_with_stats(&mut e, 0, "repeat_offender", 2, 1);
    let activate = |e: &mut GameEngine| {
        give_mana(
            e,
            0,
            ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
        );
        e.apply_scenario_command(0, &activate_ability(offender, 0, Vec::new()))
            .expect("activate Repeat Offender");
        resolve_entire_stack_two_player(e);
    };

    activate(&mut e);
    assert!(suspected(&e, offender), "not suspected: suspect it");
    assert_eq!(
        e.state.objects[&offender].counter_count(CounterKind::PlusOnePlusOne),
        0
    );

    activate(&mut e);
    assert!(suspected(&e, offender), "it stays suspected");
    assert_eq!(
        e.state.objects[&offender].counter_count(CounterKind::PlusOnePlusOne),
        1
    );
    assert_eq!(
        (e.effective_power(offender), e.effective_toughness(offender)),
        (Some(3), Some(2)),
        "printed 2/1 with one +1/+1 counter"
    );

    // CR 400.7 / 701.60a: Cloudshift returns a new object, which is not suspected.
    cast(
        &mut e,
        0,
        "cloudshift",
        ManaGift {
            w: 1,
            ..Default::default()
        },
        target_object(offender),
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&offender].zone, Zone::Battlefield);
    assert!(!suspected(&e, offender));
    assert!(!has_menace(&e, offender) && !cant_block(&e, offender));
}

#[test]
fn issue_346_caught_red_handed_suspects_a_stolen_creature_whose_menace_needs_two_blockers() {
    let mut e = engine(346_003);
    let stolen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    e.state.objects.get_mut(&stolen).unwrap().tapped = true;
    let first = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");

    cast(
        &mut e,
        0,
        "caught_red-handed",
        ManaGift {
            r: 1,
            c: 4,
            ..Default::default()
        },
        target_object(stolen),
    );
    resolve_entire_stack_two_player(&mut e);
    let characteristics = e.characteristics(stolen).expect("stolen creature");
    assert_eq!(
        characteristics.controller, 0,
        "gain control until end of turn"
    );
    assert!(characteristics.keywords.contains(&Keyword::Haste));
    assert!(!e.state.objects[&stolen].tapped, "untapped");
    assert!(suspected(&e, stolen) && has_menace(&e, stolen) && cant_block(&e, stolen));

    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![stolen]))
        .expect("the hasty stolen creature attacks");
    pass_to_declare_blockers(&mut e);
    let revision = e.state.command_index;
    assert!(
        e.apply_scenario_command(1, &block(stolen, &[first]))
            .is_err(),
        "CR 702.111b: menace forbids a single blocker"
    );
    assert_eq!(
        e.state.command_index, revision,
        "the rejected block changes nothing"
    );
    e.apply_scenario_command(1, &block(stolen, &[first, second]))
        .expect("two blockers satisfy menace");
}

#[test]
fn issue_346_suspicion_outlasts_the_control_effect_that_came_with_it() {
    let mut e = engine(346_004);
    let stolen = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast(
        &mut e,
        0,
        "caught_red-handed",
        ManaGift {
            r: 1,
            c: 4,
            ..Default::default()
        },
        target_object(stolen),
    );
    resolve_entire_stack_two_player(&mut e);
    end_active_turn(&mut e, 0);

    let characteristics = e.characteristics(stolen).expect("creature");
    assert_eq!(
        characteristics.controller, 1,
        "control returned at end of turn"
    );
    assert!(
        !characteristics.keywords.contains(&Keyword::Haste),
        "haste expired"
    );
    assert!(
        suspected(&e, stolen) && has_menace(&e, stolen) && cant_block(&e, stolen),
        "the designation is not tied to the control or haste effects"
    );
}

#[test]
fn issue_346_losing_all_abilities_removes_menace_and_cant_block_by_timestamp_not_the_designation() {
    let mut e = engine(346_005);
    let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    // An earlier remove-all effect does not stop a later suspicion's grants (CR 613.7).
    let before = e.state.command_index;
    remove_all_abilities(&mut e, bear, before);
    cast_juggler_suspecting(&mut e, Some(bear));
    assert!(suspected(&e, bear));
    assert!(
        has_menace(&e, bear) && cant_block(&e, bear),
        "granted after the removal"
    );

    // A later remove-all effect removes both granted abilities; the creature stays suspected.
    let after = e.state.command_index + 1;
    remove_all_abilities(&mut e, bear, after);
    assert!(
        suspected(&e, bear),
        "losing abilities doesn't end the designation"
    );
    assert!(!has_menace(&e, bear) && !cant_block(&e, bear));
    let labels = zone_view_rules_annotation_labels(&mut e, 0, bear);
    assert!(labels.iter().any(|l| l == "Suspected"), "{labels:?}");
    assert!(
        !labels.iter().any(|l| l == "Menace" || l == "Can't block"),
        "{labels:?}"
    );
}

#[test]
fn issue_346_rune_brand_juggler_sacrifices_only_a_suspected_creature_even_itself() {
    let mut e = engine(346_006);
    let bystander = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let victim = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    // u32::MAX asks the helper to target the Juggler itself.
    let juggler = cast_juggler_suspecting(&mut e, Some(u32::MAX));
    assert!(suspected(&e, juggler), "it may suspect itself");
    assert!(!suspected(&e, bystander));

    let mana = ManaGift {
        b: 1,
        r: 1,
        c: 3,
        ..Default::default()
    };
    give_mana(&mut e, 0, mana);
    let revision = e.state.command_index;
    let error = e
        .apply_scenario_command(0, &juggler_activation(&e, juggler, victim, bystander))
        .expect_err("an unsuspected creature can't pay the cost");
    assert!(
        error
            .to_string()
            .contains("illegal or stale object payment"),
        "rejected as a payment, not for a stale source: {error:?}"
    );
    assert_eq!(e.state.command_index, revision);
    assert_eq!(e.state.objects[&bystander].zone, Zone::Battlefield);

    e.apply_scenario_command(0, &juggler_activation(&e, juggler, victim, juggler))
        .expect("2024-02-02 ruling: a suspected Juggler pays for its own ability");
    assert_eq!(e.state.objects[&juggler].zone, Zone::Graveyard);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Graveyard,
        "-5/-5 is lethal"
    );
}

#[test]
fn issue_346_rubblebelt_braggart_may_suspect_itself_only_while_unsuspected() {
    for accept in [true, false] {
        let mut e = engine(346_007);
        let braggart = inject_creature_on_battlefield(&mut e, 0, "rubblebelt_braggart");
        advance_main1_to_declare_attackers(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![braggart]))
            .expect("attack");
        assert_eq!(e.state.stack.len(), 1, "the attack trigger");
        pass_both_players(&mut e);
        answer_optional_triggered_ability_choice(
            &mut e,
            if accept {
                ResolutionChoiceDecision::SelectBranch
            } else {
                ResolutionChoiceDecision::Decline
            },
        );
        assert_eq!(suspected(&e, braggart), accept, "accept = {accept}");
        assert_eq!(has_menace(&e, braggart), accept);
    }

    // CR 603.4: an already suspected Braggart's attack doesn't trigger at all.
    let mut e = engine(346_008);
    let braggart = inject_creature_on_battlefield(&mut e, 0, "rubblebelt_braggart");
    cast_juggler_suspecting(&mut e, Some(braggart));
    assert!(suspected(&e, braggart));
    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![braggart]))
        .expect("attack");
    assert!(e.state.stack.is_empty(), "the intervening if is false");
    assert!(e.state.pending_triggers.is_empty());
}

#[test]
fn issue_346_reasonable_doubt_suspects_its_creature_target_whether_or_not_the_tax_is_paid() {
    for pay in [false, true] {
        let mut e = engine(346_009 + u64::from(pay));
        let bear = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        inject_card_into_hand(&mut e, 0, "lightning_bolt");
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        let bolt_slot = hand_index_for_card(&e, 0, "lightning_bolt");
        e.apply_scenario_command(0, &cast_spell(bolt_slot, target_player(1)))
            .expect("cast Lightning Bolt");
        let bolt = e.state.stack.last().expect("Bolt on the stack").id;
        e.apply_scenario_command(0, &pass()).expect("caster passes");

        inject_card_into_hand(&mut e, 1, "reasonable_doubt");
        give_mana(
            &mut e,
            1,
            ManaGift {
                u: 1,
                c: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&e, 1, "reasonable_doubt");
        e.apply_scenario_command(
            1,
            &cast_spell(
                slot,
                vec![target_in_group(bolt, 0), target_in_group(bear, 1)],
            ),
        )
        .expect("target the Bolt and the bear");
        e.apply_scenario_command(1, &pass())
            .expect("Doubt's caster passes");
        let parked = e
            .apply_scenario_command(0, &pass())
            .expect("the Bolt's controller passes");
        let choice = find_resolution_choice(&parked).expect("the {2} payment choice");
        assert_eq!(choice.generic_mana_cost, 2);
        if pay {
            give_mana(
                &mut e,
                0,
                ManaGift {
                    c: 2,
                    ..Default::default()
                },
            );
            submit_mana_resolution_decision(&mut e, 0, ResolutionChoiceDecision::PayMana)
                .expect("pay {2}");
        } else {
            e.apply_scenario_command(
                0,
                &submit_resolution_decision(ResolutionChoiceDecision::Decline),
            )
            .expect("decline to pay");
        }
        assert!(
            suspected(&e, bear),
            "pay = {pay}: the creature is suspected either way"
        );
        assert_eq!(
            e.state.stack.iter().any(|item| item.id == bolt),
            pay,
            "pay = {pay}: the Bolt survives only if the tax is paid"
        );
    }
}

#[test]
fn issue_346_agrus_kos_suspects_an_unsuspected_target_and_exiles_a_suspected_one() {
    let mut e = engine(346_011);
    let bear = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let agrus = cast(
        &mut e,
        0,
        "agrus_kos,_spirit_of_justice",
        ManaGift {
            r: 1,
            w: 1,
            c: 2,
            ..Default::default()
        },
        Vec::new(),
    );
    e.apply_scenario_command(0, &choose_trigger_target(Some(bear)))
        .expect("enters: target the bear");
    resolve_entire_stack_two_player(&mut e);
    assert!(suspected(&e, bear), "otherwise, suspect it");
    assert_eq!(e.state.objects[&bear].zone, Zone::Battlefield);

    e.state.objects.get_mut(&agrus).unwrap().summoning_sick = false;
    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![agrus]))
        .expect("Agrus attacks");
    e.apply_scenario_command(0, &choose_trigger_target(Some(bear)))
        .expect("attacks: target the suspected bear");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bear].zone,
        Zone::Exile,
        "if it's suspected, exile it"
    );
}

#[test]
fn issue_346_eliminate_the_impossible_clears_only_opponents_creatures_and_lammasu_clears_all() {
    let mut e = engine(346_012);
    let theirs = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let mine = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    cast(
        &mut e,
        0,
        "agrus_kos,_spirit_of_justice",
        ManaGift {
            r: 1,
            w: 1,
            c: 2,
            ..Default::default()
        },
        Vec::new(),
    );
    e.apply_scenario_command(0, &choose_trigger_target(Some(theirs)))
        .expect("suspect their bear");
    resolve_entire_stack_two_player(&mut e);
    cast_juggler_suspecting(&mut e, Some(mine));
    assert!(suspected(&e, theirs) && suspected(&e, mine));

    cast(
        &mut e,
        0,
        "eliminate_the_impossible",
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
        Vec::new(),
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(
        !suspected(&e, theirs),
        "an opponent's creature is no longer suspected"
    );
    assert!(!has_menace(&e, theirs) && !cant_block(&e, theirs));
    assert_eq!(e.effective_power(theirs), Some(0), "2/2 gets -2/-0");
    assert!(suspected(&e, mine), "your own creature keeps its suspicion");
    assert_eq!(e.effective_power(mine), Some(2));
    assert_eq!(
        battlefield_token_oids(&e, 0, "clue").len(),
        1,
        "investigate"
    );

    // Absolving Lammasu: all suspected creatures, any controller, are no longer suspected.
    let lammasu = cast(
        &mut e,
        0,
        "absolving_lammasu",
        ManaGift {
            w: 1,
            c: 4,
            ..Default::default()
        },
        Vec::new(),
    );
    resolve_entire_stack_two_player(&mut e);
    assert!(!suspected(&e, mine));

    // When it dies: gain 3 life and suspect up to one target creature an opponent controls.
    let life = e.state.players[0].life;
    cast(
        &mut e,
        0,
        "lightning_bolt",
        ManaGift {
            r: 1,
            ..Default::default()
        },
        target_object(lammasu),
    );
    assert_eq!(e.state.objects[&lammasu].zone, Zone::Graveyard);
    let revision = e.state.command_index;
    assert!(
        e.apply_scenario_command(0, &choose_trigger_target(Some(mine)))
            .is_err(),
        "your own creature is not a legal target"
    );
    assert_eq!(e.state.command_index, revision);
    e.apply_scenario_command(0, &choose_trigger_target(Some(theirs)))
        .expect("target their bear");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, life + 3);
    assert!(suspected(&e, theirs));
}

#[test]
fn issue_346_a_suspected_creature_cant_be_declared_as_a_blocker() {
    let mut e = engine(346_013);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let suspect = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let bystander = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    cast(
        &mut e,
        0,
        "agrus_kos,_spirit_of_justice",
        ManaGift {
            r: 1,
            w: 1,
            c: 2,
            ..Default::default()
        },
        Vec::new(),
    );
    e.apply_scenario_command(0, &choose_trigger_target(Some(suspect)))
        .expect("suspect the defender's bear");
    resolve_entire_stack_two_player(&mut e);
    assert!(suspected(&e, suspect) && !suspected(&e, bystander));

    advance_main1_to_declare_attackers(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("attack with the bear");
    pass_to_declare_blockers(&mut e);
    let revision = e.state.command_index;
    let error = e
        .apply_scenario_command(1, &block(attacker, &[suspect]))
        .expect_err("CR 701.60c: a suspected creature can't block");
    assert_eq!(e.state.command_index, revision, "{error:?}");
    e.apply_scenario_command(1, &block(attacker, &[bystander]))
        .expect("an unsuspected creature still blocks");
}
