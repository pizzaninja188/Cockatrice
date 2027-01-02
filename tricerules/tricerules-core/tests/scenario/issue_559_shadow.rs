//! Issue #559 (Thalakos Mistfolk): the Shadow keyword (CR 702.28) and its first complete cards.
//!
//! CR 702.28b: a creature with shadow can't be blocked by creatures without shadow, and a creature
//! without shadow can't be blocked by creatures with shadow. Unlike flying, fear or intimidate,
//! the restriction binds the blocker as well as the attacker. Expectations come from the printed
//! Oracle text and the 2021-03-19 rulings (a creature stays blocked if either creature later loses
//! shadow; every evasion ability must be satisfied), never from emitted effects.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::{CounterKind, Keyword};
use tricerules_core::{GameEngine, TurnStep, Zone};
use tricerules_proto::ruled::v1::ruled_event::Ev;
use tricerules_proto::ruled::v1::BattlefieldObject;

/// Every printed-shadow card admitted with this change.
const SHADOW_CARDS: [&str; 12] = [
    "soltari_foot_soldier",
    "thalakos_sentry",
    "dauthi_marauder",
    "soltari_monk",
    "soltari_priest",
    "dauthi_mercenary",
    "soltari_crusader",
    "dauthi_horror",
    "dauthi_cutthroat",
    "soltari_lancer",
    "dauthi_slayer",
    "thalakos_mistfolk",
];

/// A blue 1/2 with shadow: no color or protection of any card above stops it from blocking.
const SHADOW_BLOCKER: &str = "thalakos_sentry";

/// A game in player 0's first main phase whose libraries hold the actual cards under test, so
/// they can enter through the engine (registering their statics) rather than by injection.
fn engine(seed: u64, mine: &[&str], theirs: &[&str]) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("swamp", mine), deck_with("forest", theirs)]),
    )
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

/// Declare `attackers` and pass the declare-attackers step so player 1 must declare blockers.
fn attack_with(e: &mut GameEngine, attackers: Vec<u32>) {
    e.apply_scenario_command(0, &declare_attackers(attackers))
        .expect("declare attackers");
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

fn assert_rejected(e: &GameEngine, result: Result<(), String>, context: &str) {
    let error = result.expect_err(context);
    assert!(error.contains("evasion"), "{context}: {error}");
    assert!(
        !e.state.combat.as_ref().unwrap().blockers_declared,
        "{context}: a rejected declaration leaves blockers undeclared"
    );
}

fn pass_until(e: &mut GameEngine, step: TurnStep) {
    for _ in 0..12 {
        if e.state.turn_step == step {
            return;
        }
        pass_both_players(e);
    }
    panic!("did not reach {step:?}; at {:?}", e.state.turn_step);
}

/// Place a ready creature with its printed power and toughness (the injection helper forces 2/2).
fn printed_creature(e: &mut GameEngine, player: usize, card: &str) -> u32 {
    inject_card_into_hand(e, player, card);
    put_creature_on_battlefield(e, player, card)
}

fn add_shadow_counter(e: &mut GameEngine, oid: u32) {
    let timestamp = e.state.command_index;
    e.state.objects.get_mut(&oid).expect("object").add_counters(
        CounterKind::Keyword(Keyword::Shadow),
        1,
        timestamp,
    );
}

#[test]
fn issue_559_shadow_attackers_are_blocked_only_by_creatures_with_shadow() {
    for (card_index, card) in SHADOW_CARDS.iter().enumerate() {
        for (blocker_index, (blocker_card, legal)) in
            [("grizzly_bears", false), (SHADOW_BLOCKER, true)]
                .into_iter()
                .enumerate()
        {
            let mut e = engine(
                559_100 + (card_index * 10 + blocker_index) as u64,
                &[card],
                &[],
            );
            let attacker = move_ready_to_battlefield(&mut e, 0, card);
            assert!(
                e.effective_has_keyword(attacker, Keyword::Shadow),
                "{card} has printed shadow"
            );
            let row = published_object(&mut e, 0, attacker);
            assert_eq!(
                row.keywords.iter().filter(|k| *k == "Shadow").count(),
                1,
                "{card} publishes shadow once: {:?}",
                row.keywords
            );
            let blocker = inject_creature_on_battlefield(&mut e, 1, blocker_card);
            // Both candidates are present, so a rejected block is never the only option.
            let _bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
            let _shadow = inject_creature_on_battlefield(&mut e, 1, SHADOW_BLOCKER);
            main1_to_declare_attackers(&mut e);
            attack_with(&mut e, vec![attacker]);
            let result = block(&mut e, attacker, blocker);
            if legal {
                result.unwrap_or_else(|error| panic!("{blocker_card} must block {card}: {error}"));
                assert!(e.state.combat.as_ref().unwrap().blockers_declared);
            } else {
                assert_rejected(&e, result, &format!("{blocker_card} can't block {card}"));
            }
        }
    }
}

/// CR 702.28b's second half: a creature with shadow can block only creatures with shadow.
#[test]
fn issue_559_shadow_creatures_block_only_creatures_with_shadow() {
    for (card_index, card) in SHADOW_CARDS.iter().enumerate() {
        let mut e = engine(559_300 + card_index as u64, &[], &[]);
        let plain = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let shadow = inject_creature_on_battlefield(&mut e, 0, "soltari_foot_soldier");
        let blocker = inject_creature_on_battlefield(&mut e, 1, card);
        main1_to_declare_attackers(&mut e);
        attack_with(&mut e, vec![plain, shadow]);
        let result = block(&mut e, plain, blocker);
        assert_rejected(
            &e,
            result,
            &format!("{card} can't block a creature without shadow"),
        );
        // Soltari Monk and Soltari Priest have no protection from white; every card may block the
        // white Soltari Foot Soldier.
        block(&mut e, shadow, blocker)
            .unwrap_or_else(|error| panic!("{card} blocks a creature with shadow: {error}"));
    }
}

#[test]
fn issue_559_shadow_skips_blockers_when_no_pair_is_legal() {
    // A shadow attacker facing only creatures without shadow, and a plain attacker facing only
    // creatures with shadow: each side's half of CR 702.28b leaves no legal block.
    for (seed, attacker_card, blocker_card) in [
        (559_400, "dauthi_marauder", "grizzly_bears"),
        (559_401, "grizzly_bears", "dauthi_marauder"),
    ] {
        let mut e = engine(seed, &[], &[]);
        let attacker = inject_creature_on_battlefield(&mut e, 0, attacker_card);
        let _blocker = inject_creature_on_battlefield(&mut e, 1, blocker_card);
        main1_to_declare_attackers(&mut e);
        e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
            .expect("declare attacker");
        e.apply_scenario_command(0, &pass())
            .expect("active pass declare attackers");
        let batch = e
            .apply_scenario_command(1, &pass())
            .expect("defender pass declare attackers");
        let declared = blockers_declared_in(&batch);
        assert_eq!(
            declared.len(),
            1,
            "{attacker_card}: one automatic declaration"
        );
        assert!(declared[0].block_pairs.is_empty(), "{attacker_card}");
        assert!(e.state.combat.as_ref().unwrap().blockers_declared);
    }
}

/// CR 122.1b lists shadow among keyword counters; the counter grants the keyword on both sides of
/// the block, and its removal after blocks doesn't undo the block (2021-03-19 ruling, CR 509.1h).
#[test]
fn issue_559_shadow_counter_grants_shadow_and_a_later_loss_keeps_the_block() {
    let mut e = engine(559_500, &[], &[]);
    let shadow_attacker = printed_creature(&mut e, 0, "soltari_foot_soldier");
    let plain_attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    add_shadow_counter(&mut e, bears);
    assert!(e.effective_has_keyword(bears, Keyword::Shadow));
    assert_eq!(e.effective_power(shadow_attacker), Some(1), "printed 1/1");
    main1_to_declare_attackers(&mut e);
    attack_with(&mut e, vec![shadow_attacker, plain_attacker]);
    let result = block(&mut e, plain_attacker, bears);
    assert_rejected(
        &e,
        result,
        "a shadow counter stops the bears blocking a creature without shadow",
    );
    block(&mut e, shadow_attacker, bears).expect("the shadow counter lets the bears block");

    e.state
        .objects
        .get_mut(&bears)
        .expect("bears")
        .set_counter(CounterKind::Keyword(Keyword::Shadow), 0);
    assert!(!e.effective_has_keyword(bears, Keyword::Shadow));
    pass_until(&mut e, TurnStep::EndCombat);
    assert_eq!(
        e.state.objects[&shadow_attacker].zone,
        Zone::Graveyard,
        "the still-blocking 2/2 deals 2 damage to the 1/1"
    );
    assert_eq!(e.state.objects[&bears].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&bears].damage, 1, "and is dealt 1");
    assert_eq!(
        e.state.players[1].life, 18,
        "only the unblocked Grizzly Bears hits the defending player"
    );
}

/// 2021-03-19 ruling: an attacker with shadow and flying can be blocked only by a creature that
/// satisfies both, so a creature with shadow alone can't block it.
#[test]
fn issue_559_shadow_and_flying_must_both_be_satisfied() {
    for (seed, blocker_flies, legal) in [(559_550, false, false), (559_551, true, true)] {
        let mut e = engine(seed, &[], &[]);
        let attacker = inject_creature_on_battlefield(&mut e, 0, "soltari_foot_soldier");
        let blocker = inject_creature_on_battlefield(&mut e, 1, SHADOW_BLOCKER);
        // A flying shadow creature keeps a legal block available, so the declaration stays open.
        let alternative = inject_creature_on_battlefield(&mut e, 1, SHADOW_BLOCKER);
        let timestamp = e.state.command_index;
        for flier in [attacker, alternative] {
            e.state
                .objects
                .get_mut(&flier)
                .expect("flier")
                .add_counters(CounterKind::Keyword(Keyword::Flying), 1, timestamp);
        }
        if blocker_flies {
            e.state
                .objects
                .get_mut(&blocker)
                .expect("blocker")
                .add_counters(CounterKind::Keyword(Keyword::Flying), 1, timestamp);
        }
        main1_to_declare_attackers(&mut e);
        attack_with(&mut e, vec![attacker]);
        let result = block(&mut e, attacker, blocker);
        if legal {
            result.expect("a flying shadow creature blocks a flying shadow attacker");
        } else {
            assert_rejected(&e, result, "shadow alone doesn't satisfy flying");
        }
    }
}

/// Dauthi Horror: shadow and "can't be blocked by white creatures" both apply (CR 509.1b).
#[test]
fn issue_559_dauthi_horror_cant_be_blocked_by_white_shadow_creatures() {
    for (seed, blocker_card, legal) in [
        (559_600, "soltari_foot_soldier", false),
        (559_601, "soltari_monk", false),
        (559_602, "thalakos_sentry", true),
        (559_603, "grizzly_bears", false),
    ] {
        let mut e = engine(seed, &["dauthi_horror"], &[]);
        let horror = move_ready_to_battlefield(&mut e, 0, "dauthi_horror");
        let blocker = inject_creature_on_battlefield(&mut e, 1, blocker_card);
        let _legal = inject_creature_on_battlefield(&mut e, 1, SHADOW_BLOCKER);
        main1_to_declare_attackers(&mut e);
        attack_with(&mut e, vec![horror]);
        let result = block(&mut e, horror, blocker);
        if legal {
            result.unwrap_or_else(|error| panic!("{blocker_card} blocks: {error}"));
        } else {
            assert_rejected(&e, result, &format!("{blocker_card} can't block"));
        }
    }
}

/// Soltari Monk: protection from black also stops a black creature with shadow from blocking.
#[test]
fn issue_559_soltari_monk_protection_from_black_applies_to_shadow_blockers() {
    for (seed, blocker_card, legal) in [
        (559_700, "dauthi_marauder", false),
        (559_701, "thalakos_sentry", true),
    ] {
        let mut e = engine(seed, &["soltari_monk"], &[]);
        let monk = move_ready_to_battlefield(&mut e, 0, "soltari_monk");
        let blocker = inject_creature_on_battlefield(&mut e, 1, blocker_card);
        let _legal = inject_creature_on_battlefield(&mut e, 1, SHADOW_BLOCKER);
        main1_to_declare_attackers(&mut e);
        attack_with(&mut e, vec![monk]);
        let result = block(&mut e, monk, blocker);
        if legal {
            result.unwrap_or_else(|error| panic!("{blocker_card} blocks: {error}"));
        } else {
            assert_rejected(&e, result, &format!("{blocker_card} can't block"));
        }
    }
}

/// Soltari Priest: protection from red stops Shock targeting it; Soltari Monk's protection from
/// black doesn't.
#[test]
fn issue_559_soltari_priest_cant_be_targeted_by_red_spells() {
    for (seed, card, protected) in [
        (559_710, "soltari_priest", true),
        (559_711, "soltari_monk", false),
    ] {
        let mut e = engine(seed, &[], &[card]);
        let creature = move_ready_to_battlefield(&mut e, 1, card);
        inject_card_into_hand(&mut e, 0, "shock");
        give_mana(
            &mut e,
            0,
            ManaGift {
                r: 1,
                ..Default::default()
            },
        );
        let slot = hand_index_for_card(&e, 0, "shock");
        let result = e.apply_scenario_command(0, &cast_spell(slot, target_object(creature)));
        if protected {
            assert!(result.is_err(), "{card}: red Shock can't target it");
            assert!(e.state.stack.is_empty());
        } else {
            result.expect("Shock targets the creature");
            resolve_entire_stack_two_player(&mut e);
            assert_eq!(e.state.objects[&creature].zone, Zone::Graveyard, "{card}");
        }
    }
}

/// Dauthi Mercenary `{1}{B}` and Soltari Crusader `{1}{W}`: this creature gets +1/+0 until end of
/// turn (only power changes; the shared `PumpTarget` duration is covered by its own scenarios).
#[test]
fn issue_559_shadow_pumps_add_one_power() {
    for (seed, card, mana) in [
        (
            559_800,
            "dauthi_mercenary",
            ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
        ),
        (
            559_801,
            "soltari_crusader",
            ManaGift {
                w: 1,
                c: 1,
                ..Default::default()
            },
        ),
    ] {
        let mut e = engine(seed, &[card], &[]);
        let creature = move_ready_to_battlefield(&mut e, 0, card);
        assert!(
            apply_ability(&mut e, 0, creature, 0, vec![]).is_err(),
            "{card}: activation needs its mana"
        );
        give_mana(&mut e, 0, mana);
        apply_ability(&mut e, 0, creature, 0, vec![]).expect("activate");
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            (e.effective_power(creature), e.effective_toughness(creature)),
            (Some(3), Some(1)),
            "{card}: +1/+0"
        );
    }
}

/// Dauthi Cutthroat: `{1}{B}, {T}: Destroy target creature with shadow.`
#[test]
fn issue_559_dauthi_cutthroat_destroys_only_creatures_with_shadow() {
    let mana = ManaGift {
        b: 1,
        c: 1,
        ..Default::default()
    };
    let mut e = engine(559_900, &["dauthi_cutthroat"], &[]);
    let cutthroat = move_ready_to_battlefield(&mut e, 0, "dauthi_cutthroat");
    let plain = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let shadow = inject_creature_on_battlefield(&mut e, 1, SHADOW_BLOCKER);
    give_mana(&mut e, 0, mana);
    assert!(
        apply_ability(&mut e, 0, cutthroat, 0, target_object(plain)).is_err(),
        "a creature without shadow is not a legal target"
    );
    assert!(e.state.stack.is_empty());
    assert!(!e.state.objects[&cutthroat].tapped, "nothing was paid");
    apply_ability(&mut e, 0, cutthroat, 0, target_object(shadow)).expect("activate");
    assert!(e.state.objects[&cutthroat].tapped, "{{T}} is paid");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&shadow].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&plain].zone, Zone::Battlefield);

    // A shadow counter makes a creature a legal target too, and losing shadow before resolution
    // makes the target illegal (CR 608.2b).
    let mut e = engine(559_901, &["dauthi_cutthroat"], &[]);
    let cutthroat = move_ready_to_battlefield(&mut e, 0, "dauthi_cutthroat");
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    add_shadow_counter(&mut e, bears);
    give_mana(&mut e, 0, mana);
    apply_ability(&mut e, 0, cutthroat, 0, target_object(bears)).expect("counter-granted shadow");
    e.state
        .objects
        .get_mut(&bears)
        .expect("bears")
        .set_counter(CounterKind::Keyword(Keyword::Shadow), 0);
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&bears].zone,
        Zone::Battlefield,
        "a target that lost shadow is illegal on resolution"
    );
}

/// Soltari Lancer: first strike only while attacking, so it kills a 1/2 shadow blocker first.
#[test]
fn issue_559_soltari_lancer_has_first_strike_while_attacking() {
    let mut e = engine(559_950, &["soltari_lancer"], &[]);
    let lancer = move_ready_to_battlefield(&mut e, 0, "soltari_lancer");
    assert!(!e.effective_has_keyword(lancer, Keyword::FirstStrike));
    let sentry = printed_creature(&mut e, 1, SHADOW_BLOCKER);
    assert_eq!(e.effective_toughness(sentry), Some(2));
    main1_to_declare_attackers(&mut e);
    attack_with(&mut e, vec![lancer]);
    assert!(e.effective_has_keyword(lancer, Keyword::FirstStrike));
    block(&mut e, lancer, sentry).expect("a shadow creature blocks");
    pass_until(&mut e, TurnStep::EndCombat);
    assert_eq!(e.state.objects[&sentry].zone, Zone::Graveyard);
    assert_eq!(
        e.state.objects[&lancer].damage, 0,
        "the blocker died before regular damage"
    );
    pass_until(&mut e, TurnStep::Main2);
    assert!(!e.effective_has_keyword(lancer, Keyword::FirstStrike));
}

/// Dauthi Slayer: attacks each combat if able (CR 508.1d).
#[test]
fn issue_559_dauthi_slayer_attacks_each_combat_if_able() {
    let mut e = engine(559_960, &["dauthi_slayer"], &[]);
    let slayer = move_ready_to_battlefield(&mut e, 0, "dauthi_slayer");
    main1_to_declare_attackers(&mut e);
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![]))
            .is_err(),
        "omitting the able Slayer is illegal"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![slayer]))
        .expect("declaring the Slayer is legal");
    assert!(e
        .state
        .combat
        .as_ref()
        .expect("combat")
        .attacking
        .contains(&slayer));
}

/// Dauthi Warlord (#577): its power counts creatures with shadow under every player's control, as
/// layer 6 leaves them (CR 613.1f, 613.4a). Granted shadow counts, lost shadow doesn't, and the
/// ability works in every zone (CR 604.3), where the card itself isn't on the battlefield to count.
#[test]
fn issue_577_dauthi_warlord_counts_current_shadow_in_every_zone() {
    let mut e = engine(577_000, &["dauthi_warlord"], &[]);
    let in_hand = inject_card_into_hand(&mut e, 0, "dauthi_warlord");
    printed_creature(&mut e, 0, "dauthi_marauder");
    printed_creature(&mut e, 1, SHADOW_BLOCKER);
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    assert_eq!(e.effective_power(in_hand), Some(2), "the two with shadow");

    let warlord = move_ready_to_battlefield(&mut e, 0, "dauthi_warlord");
    assert_eq!(e.effective_power(warlord), Some(3), "it counts itself");
    assert_eq!(e.effective_toughness(warlord), Some(1));
    assert_eq!(e.effective_power(in_hand), Some(3));

    add_shadow_counter(&mut e, bears);
    assert_eq!(e.effective_power(warlord), Some(4), "granted shadow counts");
    assert_eq!(
        published_object(&mut e, 0, warlord).power,
        4,
        "clients are sent the same value"
    );

    e.state
        .objects
        .get_mut(&bears)
        .expect("bears")
        .set_counter(CounterKind::Keyword(Keyword::Shadow), 0);
    assert_eq!(e.effective_power(warlord), Some(3));
}
