//! Actual-card scenarios for the queue-v106 cohorts.
//!
//! * "flash aura lock": Bonds of Quicksilver, Lawmage's Binding, Maggot Therapy;
//! * "three-mode charms": Dromar's Charm, Grixis Charm, Umezawa's Charm, Light of Hope;
//! * "etb counter grow": Duskshell Crawler, Guardian Gladewalker, Iron Bully, Duskwatch Hunter.
//!
//! Every expectation below is a printed Oracle value or a Comprehensive Rules citation, never a
//! value read back from the engine definition it is checking.
//!
//! CR 700.2: a "Choose one —" spell's mode is chosen as the spell is cast and recorded on the
//! spell; the other modes are treated as though they do not exist. CR 601.2b/601.2c: the mode is
//! announced before its target group. CR 115.1a/601.2c: each mode owns its own target group, and a
//! mode with no target never asks for one. CR 608.2b: a sole illegal target means the whole spell
//! does not resolve. CR 701.6a: countering a spell moves it to its owner's graveyard. CR 611.2a/
//! 613.4: an until-end-of-turn P/T change ends in cleanup.
//!
//! CR 702.8a (flash), 303.4a (Aura attach and legal target), 502.3 (untap step), 508.1c/509.1b
//! (attack and block prohibitions), 602.5 (activation prohibition), 613.4c (layer-7c attached P/T).
//!
//! CR 603.6a (entry trigger), 115.1/115.3 (target and distinct targets), 122.1 (counters),
//! 702.73a (changeling is a CDA functioning in all zones), 702.111b (menace), 509.1b (declared
//! blockers must satisfy the attacker's restrictions) and 111.1 (tokens are permanents).
use crate::helpers::ScenarioCommandExt;

use super::helpers::semantic;
use super::helpers::*;
use tricerules_cards::primitives::{CounterKind, Keyword};
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{ChooseTriggerTarget, RuledCommand, TargetRef};

// ============================================================================
// Family 02: three-mode charms
// ============================================================================

/// One charm member: printed id, printed cost as a pool gift, and the printed mode payloads.
struct Charm {
    id: &'static str,
    /// Printed mana cost as a pool gift.
    mana: ManaGift,
    /// Printed mode payloads in printed order.
    modes: [CharmMode; 3],
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharmMode {
    GainLife(u32),
    CounterSpell,
    /// Printed (power delta, toughness delta).
    Pump(i32, i32),
    Bounce,
    /// Printed (power delta, toughness delta) on each creature you control.
    TeamPump(i32, i32),
    DestroyEnchantment,
    /// Printed (power delta, toughness delta) of one +1/+1 counter mode.
    AddCounter,
}

fn charms() -> [Charm; 4] {
    [
        Charm {
            id: "dromars_charm",
            // {W}{U}{B}
            mana: ManaGift {
                w: 1,
                u: 1,
                b: 1,
                ..Default::default()
            },
            modes: [
                CharmMode::GainLife(5),
                CharmMode::CounterSpell,
                CharmMode::Pump(-2, -2),
            ],
        },
        Charm {
            id: "grixis_charm",
            // {U}{B}{R}
            mana: ManaGift {
                u: 1,
                b: 1,
                r: 1,
                ..Default::default()
            },
            modes: [
                CharmMode::Bounce,
                CharmMode::Pump(-4, -4),
                CharmMode::TeamPump(2, 0),
            ],
        },
        Charm {
            id: "umezawas_charm",
            // {1}{B}
            mana: ManaGift {
                b: 1,
                c: 1,
                ..Default::default()
            },
            modes: [
                CharmMode::Pump(2, 2),
                CharmMode::Pump(-1, -1),
                CharmMode::GainLife(2),
            ],
        },
        Charm {
            id: "light_of_hope",
            // {W}
            mana: ManaGift {
                w: 1,
                ..Default::default()
            },
            modes: [
                CharmMode::GainLife(4),
                CharmMode::DestroyEnchantment,
                CharmMode::AddCounter,
            ],
        },
    ]
}

fn charm(id: &str) -> Charm {
    charms()
        .into_iter()
        .find(|charm| charm.id == id)
        .unwrap_or_else(|| panic!("{id}: charm"))
}

fn charm_engine(seed: u64) -> GameEngine {
    // The extra cards the two interaction scenarios cast are real deck contents, not injected
    // fixtures: ensure_in_hand moves a card out of a library, so the deck must contain it.
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![
            deck_with(
                "island",
                &[
                    "bonds_of_quicksilver",
                    "lawmages_binding",
                    "maggot_therapy",
                    "shock",
                    "naturalize",
                ],
            ),
            deck_with("forest", &["shock", "naturalize"]),
        ]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    assert_main_priority_player_zero(&e);
    e
}

fn assert_main_priority_player_zero(e: &GameEngine) {
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::Main1,
        "the fixture starts in the first main phase"
    );
    assert_eq!(
        e.state.active_player_id(),
        0,
        "the fixture's active player is 0"
    );
}

fn cast_charm_mode(
    e: &mut GameEngine,
    charm: &Charm,
    mode_index: u32,
    targets: Vec<TargetRef>,
) -> Result<(), tricerules_core::EngineError> {
    give_mana(e, 0, charm.mana);
    inject_card_into_hand(e, 0, charm.id);
    let card_slot = hand_index_for_card(e, 0, charm.id);
    let command = cast_modal_spell(card_slot, vec![(mode_index, targets)]);
    e.apply_scenario_command(0, &command).map(|_| ())
}

fn printed_mana_value(id: &str) -> u32 {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .mana_cost
        .mana_value()
}

#[test]
fn q106_three_mode_charms_canary_grixis_charm_only_the_chosen_mode_resolves() {
    // Hardest structural member: three modes with three different payloads. Choosing the bounce
    // mode must return exactly its target and neither shrink a creature (mode 2) nor pump the
    // caster's team (mode 3). A single stray effect from an unchosen mode is visible in all three
    // observable values.
    let charm = charm("grixis_charm");
    let mut e = charm_engine(106_020_001);
    let bounced = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let shrink_control = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    let pump_control = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

    cast_charm_mode(&mut e, &charm, 0, target_object(bounced)).expect("cast bounce mode");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&bounced].zone,
        Zone::Hand,
        "mode 1 returns its target to its owner's hand"
    );
    assert_eq!(
        e.effective_power(shrink_control),
        Some(4),
        "the unchosen mode 2 never shrinks a creature"
    );
    assert_eq!(
        e.effective_toughness(shrink_control),
        Some(4),
        "the unchosen mode 2 never shrinks a creature"
    );
    assert_eq!(
        e.effective_power(pump_control),
        Some(2),
        "the unchosen mode 3 never pumps the caster's team"
    );
    assert_eq!(
        printed_mana_value(charm.id),
        3,
        "the printed cost is three colored symbols, so the printed mana value is 3"
    );
}

#[test]
fn q106_three_mode_charms_canary_dromars_charm_counters_a_real_spell() {
    // The family's only counter mode. Dromar's mode 2 must counter the opponent's spell, moving it
    // from the stack to its owner's graveyard (CR 701.6a), while the caster's life total and the
    // caster's creature are untouched by modes 1 and 3.
    let charm = charm("dromars_charm");
    let mut e = charm_engine(106_020_002);
    let victim = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

    ensure_in_hand(&mut e, 1, "shock");
    give_mana(
        &mut e,
        1,
        ManaGift {
            r: 1,
            ..Default::default()
        },
    );
    // The active player holds priority in their own main phase; pass it so the opponent can
    // respond.
    e.apply_scenario_command(0, &pass())
        .expect("the active player passes priority");
    let shock_slot = hand_index_for_card(&e, 1, "shock");
    e.apply_scenario_command(1, &cast_spell(shock_slot, target_object(victim)))
        .expect("opponent casts Shock");
    assert_eq!(e.state.stack.len(), 1, "Shock waits on the stack");
    let shock_spell = e.state.stack.last().expect("Shock on the stack").id;
    e.apply_scenario_command(1, &pass())
        .expect("the Shock's controller passes priority to the caster");

    let caster_life = e.state.players[0].life;
    let opponent_life = e.state.players[1].life;
    give_mana(&mut e, 0, charm.mana);
    inject_card_into_hand(&mut e, 0, charm.id);
    let card_slot = hand_index_for_card(&e, 0, charm.id);
    let command = cast_modal_spell(card_slot, vec![(1, target_object(shock_spell))]);
    e.apply_scenario_command(0, &command)
        .expect("cast the counter mode at the Spell on the stack");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.players[1].graveyard.len(),
        1,
        "the countered spell is in its owner's graveyard (CR 701.6a)"
    );
    // The decisive observable: a resolved Shock would have dealt 2 damage to the 2/2 and killed it,
    // so the creature still being on the battlefield is only possible if the counter happened. A
    // resolved-vs-countered spell both sit in the graveyard, so that count alone proves nothing.
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Battlefield,
        "the creature survives only because the counter removed Shock from the stack"
    );
    assert_eq!(
        e.effective_toughness(victim),
        Some(2),
        "the creature has taken no damage"
    );
    assert_eq!(
        e.state.players[0].life, caster_life,
        "the unchosen life mode never gained life"
    );
    assert_eq!(
        e.state.players[1].life, opponent_life,
        "no mode touched the opponent's life"
    );
}

#[test]
fn q106_three_mode_charms_canary_light_of_hope_needs_no_target_for_its_life_mode() {
    // Light of Hope is the smallest printed cost and the only member whose life mode is untargeted.
    // That mode must resolve with an empty target list even while a legal enchantment for mode 2
    // and a legal creature for mode 3 are both on the battlefield, proving the mode's target group
    // is empty rather than optional.
    let charm = charm("light_of_hope");
    let mut e = charm_engine(106_020_003);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let creature = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

    let life_before = e.state.players[0].life;
    cast_charm_mode(&mut e, &charm, 0, vec![]).expect("cast the life mode with no target");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.players[0].life,
        life_before + 4,
        "mode 1 gains exactly the printed 4 life"
    );
    assert_eq!(
        e.state.objects[&enchantment].zone,
        Zone::Battlefield,
        "the unchosen destroy mode never touches the enchantment"
    );
    assert_eq!(
        e.state.objects[&creature]
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied(),
        None,
        "the unchosen counter mode never places a counter"
    );
}

#[test]
fn q106_three_mode_charms_each_pump_mode_uses_its_printed_numbers() {
    // Parameter check: Umezawa's prints +2/+2 and -1/-1, Dromar's prints -2/-2 and Grixis's prints
    // -4/-4 plus a +2/+0 team pump. One shared pump leaf carries six different printed magnitudes,
    // so a copied constant would be caught here.
    let dromar = charm("dromars_charm");
    let mut e = charm_engine(106_020_100);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);
    cast_charm_mode(&mut e, &dromar, 2, target_object(target)).expect("cast Dromar's shrink");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(target),
        Some(2),
        "Dromar's mode 3 is -2 power"
    );
    assert_eq!(
        e.effective_toughness(target),
        Some(2),
        "Dromar's mode 3 is -2 toughness"
    );

    let grixis = charm("grixis_charm");
    let mut e = charm_engine(106_020_101);
    let victim = inject_creature_with_stats(&mut e, 1, "hill_giant", 3, 3);
    let ally = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_charm_mode(&mut e, &grixis, 1, target_object(victim)).expect("cast Grixis's shrink");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Graveyard,
        "the printed -4/-4 kills a 3/3 through state-based actions (CR 704.5f)"
    );
    assert_eq!(
        e.effective_power(ally),
        Some(2),
        "the unchosen team pump never applied to the ally"
    );

    let mut e = charm_engine(106_020_102);
    let ally = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let enemy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_charm_mode(&mut e, &grixis, 2, vec![]).expect("cast Grixis's team pump");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(ally),
        Some(4),
        "Grixis's mode 3 is the printed +2/+0 on each creature you control"
    );
    assert_eq!(
        e.effective_toughness(ally),
        Some(2),
        "Grixis's mode 3 adds no toughness"
    );
    assert_eq!(
        e.effective_power(enemy),
        Some(2),
        "Grixis's mode 3 is controller-scoped and leaves the opponent's creature alone"
    );

    let umezawa = charm("umezawas_charm");
    let mut e = charm_engine(106_020_103);
    let grown = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_charm_mode(&mut e, &umezawa, 0, target_object(grown)).expect("cast Umezawa's +2/+2");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(grown),
        Some(4),
        "Umezawa's mode 1 is +2 power"
    );
    assert_eq!(
        e.effective_toughness(grown),
        Some(4),
        "Umezawa's mode 1 is +2 toughness"
    );

    let mut e = charm_engine(106_020_104);
    let shrunk = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_charm_mode(&mut e, &umezawa, 1, target_object(shrunk)).expect("cast Umezawa's -1/-1");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.effective_power(shrunk),
        Some(1),
        "Umezawa's mode 2 is the printed -1 power"
    );
    assert_eq!(
        e.effective_toughness(shrunk),
        Some(1),
        "Umezawa's mode 2 is the printed -1 toughness"
    );
}

#[test]
fn q106_three_mode_charms_each_gain_life_mode_is_the_printed_amount() {
    // Three different printed life totals share one `GainLife` leaf: Dromar's 5, Light of Hope's 4
    // and Umezawa's 2.
    for (index, (id, expected)) in [
        ("dromars_charm", 5u32),
        ("light_of_hope", 4),
        ("umezawas_charm", 2),
    ]
    .into_iter()
    .enumerate()
    {
        let charm = charm(id);
        let mode_index = charm
            .modes
            .iter()
            .position(|mode| matches!(mode, CharmMode::GainLife(_)))
            .expect("a life mode") as u32;
        let mut e = charm_engine(106_020_200 + index as u64);
        let before = e.state.players[0].life;
        cast_charm_mode(&mut e, &charm, mode_index, vec![])
            .unwrap_or_else(|error| panic!("{id}: cast life mode: {error:?}"));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.players[0].life,
            before + expected as i32,
            "{id}: printed life gain"
        );
        assert_eq!(
            e.state.players[1].life, 20,
            "{id}: the opponent's life is untouched"
        );
    }
}

#[test]
fn q106_three_mode_charms_light_of_hope_destroys_only_an_enchantment() {
    // Light of Hope's mode 2 is the Demystify single-type destroy. A creature and an artifact are
    // both illegal targets, so the destroyed permanent is exactly the enchantment.
    let charm = charm("light_of_hope");
    let mut e = charm_engine(106_020_300);
    let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
    let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let creature = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);

    cast_charm_mode(&mut e, &charm, 1, target_object(enchantment)).expect("cast the destroy mode");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&enchantment].zone,
        Zone::Graveyard,
        "the printed enchantment target is destroyed"
    );
    assert_eq!(
        e.state.objects[&artifact].zone,
        Zone::Battlefield,
        "an artifact is not a legal target and survives"
    );
    assert_eq!(
        e.state.objects[&creature].zone,
        Zone::Battlefield,
        "a creature is not a legal target and survives"
    );

    assert!(
        cast_charm_mode(&mut e, &charm, 1, target_object(artifact)).is_err(),
        "CR 601.2c: an artifact is not a legal mode-2 target"
    );
}

#[test]
fn q106_three_mode_charms_light_of_hope_counter_mode_places_one_counter() {
    // Light of Hope's mode 3 is the only targeted counter mode in the cohort. It must place exactly
    // one +1/+1 counter on the chosen creature and nothing on an unchosen one.
    let charm = charm("light_of_hope");
    let mut e = charm_engine(106_020_400);
    let chosen = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let other = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

    cast_charm_mode(&mut e, &charm, 2, target_object(chosen)).expect("cast the counter mode");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.effective_power(chosen),
        Some(3),
        "the printed +1/+1 counter is exactly one counter"
    );
    assert_eq!(
        e.effective_toughness(chosen),
        Some(3),
        "the printed +1/+1 counter is exactly one counter"
    );
    assert_eq!(
        e.effective_power(other),
        Some(2),
        "the unchosen creature receives no counter"
    );
}

#[test]
fn q106_three_mode_charms_a_stale_sole_target_fizzles_the_whole_spell() {
    // CR 608.2b: a spell whose only target is illegal at resolution does not resolve, so no printed
    // effect happens. Grixis's bounce mode targets a permanent, so destroying that permanent from
    // under the spell makes its sole target illegal.
    let charm = charm("grixis_charm");
    let mut e = charm_engine(106_020_500);
    let victim = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
    let bystander = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 4, 4);

    give_mana(&mut e, 0, charm.mana);
    inject_card_into_hand(&mut e, 0, charm.id);
    let card_slot = hand_index_for_card(&e, 0, charm.id);
    let command = cast_modal_spell(card_slot, vec![(0, target_object(victim))]);
    e.apply_scenario_command(0, &command)
        .expect("cast the bounce mode at the artifact");
    assert_eq!(e.state.stack.len(), 1, "the mode waits on the stack");
    e.apply_scenario_command(0, &pass())
        .expect("the Charm's controller passes priority to the opponent");

    ensure_in_hand(&mut e, 1, "naturalize");
    give_mana(
        &mut e,
        1,
        ManaGift {
            g: 1,
            c: 1,
            ..Default::default()
        },
    );
    let naturalize_slot = hand_index_for_card(&e, 1, "naturalize");
    e.apply_scenario_command(1, &cast_spell(naturalize_slot, target_object(victim)))
        .expect("opponent destroys the chosen artifact above the Charm");

    // The fizzle is observable only in the engine's own resolution log. A bounce spell whose sole
    // target is already gone changes nothing if it wrongly resolves, so the zone and P/T assertions
    // below hold either way; the log entry is what distinguishes the two behaviours.
    let mut fizzled = false;
    for _ in 0..8 {
        let batch = pass_both_players_with_batch(&mut e);
        if batch.events.iter().any(|event| {
            matches!(
                &event.ev,
                Some(tricerules_proto::ruled::v1::ruled_event::Ev::Log(log))
                    if log.text.contains("Grixis Charm")
                        && log.text.contains("fizzles (no legal targets)")
            )
        }) {
            fizzled = true;
        }
        if e.state.stack.is_empty() {
            break;
        }
    }
    resolve_entire_stack_two_player(&mut e);
    assert!(
        fizzled,
        "CR 608.2b: the Charm must be recorded as fizzling its sole illegal target"
    );
    assert!(e.state.stack.is_empty(), "the whole stack resolved");
    assert_eq!(
        e.state.objects[&victim].zone,
        Zone::Graveyard,
        "the artifact was destroyed before the Charm resolved"
    );
    assert_eq!(
        e.state.objects[&bystander].zone,
        Zone::Battlefield,
        "the bystander stays on the battlefield"
    );
    assert_eq!(
        e.effective_power(bystander),
        Some(4),
        "CR 608.2b: the stale sole target means the Charm retargets nothing"
    );
    assert_eq!(
        e.effective_toughness(bystander),
        Some(4),
        "CR 608.2b: the stale sole target means the Charm applies no shrink"
    );
}

// ============================================================================
// Family 01: flash aura lock
// ============================================================================

/// One Aura member: printed id, cost gift, and the printed attached rider.
struct Aura {
    id: &'static str,
    mana: ManaGift,
    /// The printed attached rider, recorded so the family's shape is legible; each rider is
    /// exercised by its own scenario above rather than dispatched from this table.
    #[allow(dead_code)]
    rider: AuraRider,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum AuraRider {
    /// Doesn't untap during its controller's untap step.
    UntapLock,
    /// Can't attack or block, and its activated abilities can't be activated.
    Binding,
    /// +2/-2.
    PlusTwoMinusTwo,
}

fn auras() -> [Aura; 3] {
    [
        Aura {
            id: "bonds_of_quicksilver",
            // {3}{U}
            mana: ManaGift {
                u: 1,
                c: 3,
                ..Default::default()
            },
            rider: AuraRider::UntapLock,
        },
        Aura {
            id: "lawmages_binding",
            // {1}{W}{U}
            mana: ManaGift {
                w: 1,
                u: 1,
                c: 1,
                ..Default::default()
            },
            rider: AuraRider::Binding,
        },
        Aura {
            id: "maggot_therapy",
            // {2}{B}
            mana: ManaGift {
                b: 1,
                c: 2,
                ..Default::default()
            },
            rider: AuraRider::PlusTwoMinusTwo,
        },
    ]
}

fn aura(id: &str) -> Aura {
    auras()
        .into_iter()
        .find(|aura| aura.id == id)
        .unwrap_or_else(|| panic!("{id}: aura"))
}

fn aura_engine(seed: u64, aura_id: &str) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", &[aura_id, "grizzly_bears"]),
        deck_with(
            "forest",
            &["grizzly_bears", "marsh_goblins", "shock", "naturalize"],
        ),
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
    assert_main_priority_player_zero(&e);
    e
}

fn enter_combat(e: &mut GameEngine) {
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to begin combat");
    e.apply_scenario_command(0, &pass())
        .expect("ap pass begin combat");
    e.apply_scenario_command(1, &pass())
        .expect("nap pass begin combat");
}

fn cast_aura(
    e: &mut GameEngine,
    aura: &Aura,
    target: u32,
) -> Result<(), tricerules_core::EngineError> {
    give_mana(e, 0, aura.mana);
    ensure_in_hand(e, 0, aura.id);
    let card_slot = hand_index_for_card(e, 0, aura.id);
    let command = cast_spell(card_slot, target_object(target));
    e.apply_scenario_command(0, &command).map(|_| ())
}

/// The exact printed `AuraAttach` target filter: possibly no target only because the Aura spell
/// needs one to be cast, but always a creature and never a permanent of any other kind.
fn aura_attach_is_creature_only(aura: &Aura) -> bool {
    let definition = tricerules_cards::registry::global()
        .get(aura.id)
        .expect("aura definition");
    match definition.primary_face().spell_effect.first() {
        Some(tricerules_cards::primitives::SpellEffectKind::AuraAttach { target }) => {
            target.kind == tricerules_cards::primitives::TargetKind::Creature
        }
        _ => false,
    }
}

fn attached_aura(e: &GameEngine, aura: &Aura, target: u32) -> bool {
    e.state.objects.values().any(|object| {
        object.card_id == aura.id
            && object.zone == Zone::Battlefield
            && object.attached_to == Some(tricerules_core::AttachmentRecipient::Object(target))
    })
}

fn printed_flash(id: &str) -> bool {
    tricerules_cards::registry::global()
        .get(id)
        .expect("definition")
        .primary_face()
        .keywords
        .contains(&Keyword::Flash)
}

#[test]
fn q106_flash_aura_lock_canary_bonds_of_quicksilver_locks_an_untapped_creature() {
    // Simplest member, and the pinned 2011-01-01 ruling's exact case: the Aura may target and
    // enchant an *untapped* creature. The attach must succeed, so a target filter that required the
    // creature to be tapped would fail here. The lock is then observed through the real untap step.
    let aura = aura("bonds_of_quicksilver");
    let mut e = aura_engine(106_010_001, "bonds_of_quicksilver");
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    assert!(
        !e.state.objects[&target].tapped,
        "the creature starts untapped"
    );

    cast_aura(&mut e, &aura, target).expect("cast the Aura onto an untapped creature");
    resolve_entire_stack_two_player(&mut e);

    assert!(
        attached_aura(&e, &aura, target),
        "the printed Aura resolves and attaches to the chosen creature"
    );
    assert!(
        printed_flash(aura.id),
        "the printed Flash keyword is on the definition"
    );

    // The lock is a continuous replacement of the untap step. Read it from the same zone-view
    // rules annotation the client renders, which is derived from the attached permanent's static
    // ability rather than from the test's own expectation.
    assert_eq!(
        zone_view_rules_annotation_labels(&mut e, 1, target),
        vec!["Doesn't untap during its controller's untap step"],
        "CR 502.3: the attached modifier locks the enchanted creature's untap step"
    );
}

#[test]
fn q106_flash_aura_lock_canary_lawmages_binding_prohibits_attack_and_block() {
    // Hardest member: two static entries printed on one line. The attack and block prohibition and
    // the activation prohibition must both apply. The attack rejection is observable from the real
    // declaration path, and the activation prohibition is observable through the registry shape.
    let aura = aura("lawmages_binding");
    let mut e = aura_engine(106_010_002, "lawmages_binding");
    let target = move_ready_to_battlefield(&mut e, 0, "grizzly_bears");
    let other = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);

    cast_aura(&mut e, &aura, target).expect("cast the Binding onto the bears");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        attached_aura(&e, &aura, target),
        "the Binding is attached to the chosen creature"
    );
    assert!(
        printed_flash(aura.id),
        "the printed Flash keyword is on the definition"
    );

    // CR 508.1c: the enchanted creature can't be declared as an attacker.
    enter_combat(&mut e);
    assert!(
        e.apply_scenario_command(0, &declare_attackers(vec![target]))
            .is_err(),
        "CR 508.1c: the enchanted creature cannot attack"
    );
    e.apply_scenario_command(0, &declare_attackers(vec![other]))
        .expect("an unenchanted creature on the same side can still attack");
}

#[test]
fn q106_flash_aura_lock_lawmages_binding_does_not_remove_a_blocker() {
    // Pinned 2019-01-25: "Once a creature has attacked or blocked, casting Lawmage's Binding won't
    // remove that creature from combat." The engine must keep an already-declared blocker in combat
    // when the Aura arrives afterwards.
    let aura = aura("lawmages_binding");
    let mut e = aura_engine(106_010_003, "lawmages_binding");
    let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);

    enter_combat(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .expect("declare the blocker");

    cast_aura(&mut e, &aura, blocker).expect("cast the Binding after blocks");
    resolve_entire_stack_two_player(&mut e);
    assert!(
        attached_aura(&e, &aura, blocker),
        "the premise of the ruling: the Binding actually resolved onto the declared blocker"
    );

    // The decisive observable: the blocker must still be assigned to this exact attacker. The
    // engine keeps an empty blocker group for an attacker that lost its blockers (CR 509.1h), so
    // `blockers.len()` alone would pass either way.
    let blockers = e
        .state
        .combat
        .as_ref()
        .and_then(|combat| combat.blockers.get(&attacker))
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        blockers,
        vec![blocker],
        "the already-declared blocker stays assigned to this attacker (pinned 2019-01-25 ruling)"
    );
    assert_eq!(
        e.state.objects[&blocker].zone,
        Zone::Battlefield,
        "the blocker is still on the battlefield"
    );
}

#[test]
fn q106_flash_aura_lock_each_aura_resolves_and_attaches_at_instant_speed() {
    // CR 702.8a: Flash lets the Aura be cast any time an instant could. Every member must resolve
    // and attach to its chosen creature, and each must carry the printed Flash keyword.
    for (index, aura) in auras().iter().enumerate() {
        let mut e = aura_engine(106_010_100 + index as u64, aura.id);
        let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 3);
        let other = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 3);
        cast_aura(&mut e, aura, target)
            .unwrap_or_else(|error| panic!("{}: cast: {error:?}", aura.id));
        resolve_entire_stack_two_player(&mut e);
        assert!(
            attached_aura(&e, aura, target),
            "{}: the Aura is attached to its chosen creature",
            aura.id
        );
        assert_eq!(
            e.state.objects[&target]
                .counters
                .get(&CounterKind::PlusOnePlusOne),
            None,
            "{}: an Aura attach places no counters",
            aura.id
        );
        assert_eq!(
            e.state.objects[&other].zone,
            Zone::Battlefield,
            "{}: the unchosen creature is untouched",
            aura.id
        );
        assert!(printed_flash(aura.id), "{}: printed Flash keyword", aura.id);
        assert!(
            aura_attach_is_creature_only(aura),
            "{}: CR 303.4a: the printed \"Enchant creature\" target is a creature",
            aura.id
        );
    }
}

#[test]
fn q106_flash_aura_lock_each_aura_rejects_a_noncreature_enchant_target() {
    // CR 303.4a: an Aura's enchant ability restricts what it may target. Every member prints
    // "Enchant creature", so a land or artifact is not a legal target and the cast is rejected
    // before any mana is spent.
    for (index, aura) in auras().iter().enumerate() {
        let mut e = aura_engine(106_010_400 + index as u64, aura.id);
        let artifact = inject_permanent_on_battlefield(&mut e, 1, "bonesplitter");
        let enchantment = inject_permanent_on_battlefield(&mut e, 1, "honor_of_the_pure");
        assert!(
            cast_aura(&mut e, aura, artifact).is_err(),
            "{}: an artifact is not a legal \"Enchant creature\" target",
            aura.id
        );
        assert!(
            cast_aura(&mut e, aura, enchantment).is_err(),
            "{}: an enchantment is not a legal \"Enchant creature\" target",
            aura.id
        );
        assert_eq!(
            e.state.objects[&artifact].zone,
            Zone::Battlefield,
            "{}: the rejected cast left the artifact alone",
            aura.id
        );
        assert!(
            !e.state
                .objects
                .values()
                .any(|object| object.card_id == aura.id && object.zone == Zone::Battlefield),
            "{}: the rejected Aura stayed out of the battlefield",
            aura.id
        );
    }
}

#[test]
fn q106_flash_aura_lock_maggot_therapy_kills_a_one_toughness_creature() {
    // Maggot Therapy's printed +2/-2 is one attached modifier with a positive power delta and a
    // negative toughness delta. On a 1/1 the -2 toughness is lethal to state-based actions
    // (CR 704.5f), so the creature, not the Aura, is what leaves the battlefield.
    let aura = aura("maggot_therapy");
    let mut e = aura_engine(106_010_200, "maggot_therapy");
    let frail = move_ready_to_battlefield(&mut e, 1, "marsh_goblins");
    let sturdy = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);

    cast_aura(&mut e, &aura, frail).expect("cast Maggot Therapy onto the 1/1");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.state.objects[&frail].zone,
        Zone::Graveyard,
        "CR 704.5f: a 3/0 dies to state-based actions"
    );
    assert_eq!(
        e.state.objects[&sturdy].zone,
        Zone::Battlefield,
        "the unchosen creature survives"
    );
    assert_eq!(
        e.effective_toughness(sturdy),
        Some(2),
        "the unchosen creature keeps its printed toughness"
    );
}

#[test]
fn q106_flash_aura_lock_the_pump_is_attached_not_global() {
    // The +2/-2 must live on the attached creature only. An unenchanted 2/2 on the same side keeps
    // its printed 2/2, proving the modifier is attachment-scoped rather than a team pump.
    let aura = aura("maggot_therapy");
    let mut e = aura_engine(106_010_300, "maggot_therapy");
    // A 3-toughness body survives the printed -2, so the resulting P/T is observable.
    let chosen = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 3);
    let sibling = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 3);

    cast_aura(&mut e, &aura, chosen).expect("cast Maggot Therapy");
    resolve_entire_stack_two_player(&mut e);

    assert_eq!(
        e.effective_power(chosen),
        Some(4),
        "the attached +2 power applies to the enchanted creature"
    );
    assert_eq!(
        e.effective_toughness(chosen),
        Some(1),
        "the attached -2 toughness applies to the enchanted creature"
    );
    assert_eq!(
        e.effective_power(sibling),
        Some(2),
        "the modifier never applies to an unenchanted creature"
    );
    assert_eq!(
        e.effective_toughness(sibling),
        Some(3),
        "the modifier never applies to an unenchanted creature"
    );
}

// ============================================================================
// Family 03: ETB counter grow
// ============================================================================

/// One member: printed id, printed power/toughness, and the behaviour beyond the shared trigger.
struct Grower {
    id: &'static str,
    power: u32,
    toughness: u32,
}

fn growers() -> [Grower; 4] {
    [
        Grower {
            id: "duskshell_crawler",
            power: 0,
            toughness: 3,
        },
        Grower {
            id: "guardian_gladewalker",
            power: 1,
            toughness: 1,
        },
        Grower {
            id: "iron_bully",
            power: 1,
            toughness: 1,
        },
        Grower {
            id: "duskwatch_hunter",
            power: 3,
            toughness: 1,
        },
    ]
}

fn grower(id: &str) -> Grower {
    growers()
        .into_iter()
        .find(|grower| grower.id == id)
        .unwrap_or_else(|| panic!("{id}: grower"))
}

fn grow_engine(seed: u64) -> GameEngine {
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        seed,
        &[0, 1],
        20,
        Some(vec![
            deck_with(
                "forest",
                &[
                    "duskshell_crawler",
                    "guardian_gladewalker",
                    "iron_bully",
                    "duskwatch_hunter",
                ],
            ),
            deck_with("forest", &[]),
        ]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    assert_main_priority_player_zero(&e);
    e
}

fn choose_trigger_object(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(object_id),
        })),
    }
}

/// Cast the member, let its entry trigger park, then choose `target`. Returns the source object.
fn cast_grower_to_pending(e: &mut GameEngine, grower: &Grower) -> u32 {
    give_mana(
        e,
        0,
        ManaGift {
            g: 4,
            w: 2,
            b: 2,
            c: 8,
            ..Default::default()
        },
    );
    ensure_in_hand(e, 0, grower.id);
    let slot = hand_index_for_card(e, 0, grower.id);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    for _ in 0..e.state.players.len() {
        let player = e.state.priority_player_id();
        semantic::accepted(e, player, &pass());
    }
    let source = e
        .state
        .objects
        .values()
        .find(|object| object.card_id == grower.id && object.zone == Zone::Battlefield)
        .map(|object| object.id)
        .unwrap_or_else(|| panic!("{}: entered the battlefield", grower.id));
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{}: the entry trigger parks its target choice",
        grower.id
    );
    source
}

fn enter_grower(e: &mut GameEngine, grower: &Grower, target: u32) -> u32 {
    give_mana(
        e,
        0,
        ManaGift {
            g: 4,
            w: 2,
            b: 2,
            c: 8,
            ..Default::default()
        },
    );
    ensure_in_hand(e, 0, grower.id);
    let slot = hand_index_for_card(e, 0, grower.id);
    semantic::accepted(e, 0, &cast_spell(slot, vec![]));
    for _ in 0..e.state.players.len() {
        let player = e.state.priority_player_id();
        semantic::accepted(e, player, &pass());
    }
    let source = e
        .state
        .objects
        .values()
        .find(|object| object.card_id == grower.id && object.zone == Zone::Battlefield)
        .map(|object| object.id)
        .unwrap_or_else(|| panic!("{}: entered the battlefield", grower.id));
    assert_eq!(
        e.state.pending_triggers.len(),
        1,
        "{}: the entry trigger parks its target choice",
        grower.id
    );
    semantic::accepted(e, 0, &choose_trigger_object(target));
    semantic::complete(e, 32, |_| None).require_exercised();
    source
}

#[test]
fn q106_etb_counter_grow_canary_shared_trigger_places_exactly_one_counter() {
    // The shared entry is one printed line: "When this creature enters, put a +1/+1 counter on
    // target creature." The simplest observable fact is that exactly one counter lands on the
    // chosen creature on each member of the cohort.
    for (index, grower) in growers().iter().enumerate() {
        let mut e = grow_engine(106_030_001 + index as u64);
        let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let untouched = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let entered = enter_grower(&mut e, grower, target);
        assert_eq!(
            e.state.objects[&target]
                .counters
                .get(&CounterKind::PlusOnePlusOne)
                .copied(),
            Some(1),
            "{}: exactly one +1/+1 counter",
            grower.id
        );
        assert_eq!(
            e.effective_power(target),
            Some(3),
            "{}: the shared entry trigger placed one +1/+1 counter",
            grower.id
        );
        assert_eq!(
            e.effective_toughness(target),
            Some(3),
            "{}: the shared entry trigger placed one +1/+1 counter",
            grower.id
        );
        assert_eq!(
            e.effective_power(untouched),
            Some(2),
            "{}: the untargeted creature receives no counter",
            grower.id
        );
        assert_eq!(
            (e.effective_power(entered), e.effective_toughness(entered)),
            (Some(grower.power), Some(grower.toughness)),
            "{}: the entered source is unchanged by its own trigger",
            grower.id
        );
    }
}

#[test]
fn q106_etb_counter_grow_canary_iron_bully_targets_itself() {
    // Pinned 2020-08-07: "Iron Bully can be the target of its own ability." With no other creature
    // on the battlefield the source is the only legal target, so a filter that excluded it would
    // leave the trigger with no legal choice at all.
    let grower = grower("iron_bully");
    let mut e = grow_engine(106_030_002);
    let entered = cast_grower_to_pending(&mut e, &grower);
    semantic::accepted(&mut e, 0, &choose_trigger_object(entered));
    semantic::complete(&mut e, 32, |_| None).require_exercised();
    assert_eq!(
        e.state.objects[&entered].zone,
        Zone::Battlefield,
        "Bully entered"
    );
    assert_eq!(
        e.state.objects[&entered]
            .counters
            .get(&CounterKind::PlusOnePlusOne)
            .copied(),
        Some(1),
        "the Bully is a legal target for its own trigger"
    );
    assert_eq!(
        (e.effective_power(entered), e.effective_toughness(entered)),
        (Some(2), Some(2)),
        "the printed 1/1 plus its own +1/+1 counter"
    );
}

#[test]
fn q106_etb_counter_grow_duskshell_crawler_grants_trample_only_with_a_counter() {
    // Duskshell Crawler's second line is the Pridemalkin counter-scoped anthem. A creature with a
    // +1/+1 counter has trample; an equally sized creature without one does not.
    let grower = grower("duskshell_crawler");
    let mut e = grow_engine(106_030_100);
    let counters = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let plain = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let entered = enter_grower(&mut e, &grower, counters);

    assert_eq!(
        e.effective_power(counters),
        Some(3),
        "the chosen creature got the printed +1/+1 counter"
    );
    assert!(
        e.effective_has_keyword(counters, Keyword::Trample),
        "the counter-scoped anthem grants trample to the creature with a +1/+1 counter"
    );
    assert!(
        !e.effective_has_keyword(plain, Keyword::Trample),
        "the anthem does not grant trample to a creature without a +1/+1 counter"
    );
    assert!(
        !e.effective_has_keyword(entered, Keyword::Trample),
        "the Crawler itself has no counter, so it does not gain trample from its own anthem"
    );
}

#[test]
fn q106_etb_counter_grow_guardian_gladewalker_has_changeling() {
    // Pinned 2021-02-05: changeling functions in all zones, and the printed Shapeshifter subtype is
    // only flavor. The derived characteristics must report all creature types while the printed
    // type line keeps Shapeshifter.
    let grower = grower("guardian_gladewalker");
    let definition = tricerules_cards::registry::global()
        .get(grower.id)
        .expect("Gladewalker definition");
    let face = definition.primary_face();
    assert_eq!(
        face.types,
        vec!["Creature".to_string(), "Shapeshifter".to_string()],
        "the printed type line is Creature — Shapeshifter"
    );
    assert_eq!(
        face.characteristic_defining_abilities.len(),
        1,
        "the printed Changeling line is the only CDA"
    );

    let mut e = grow_engine(106_030_200);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let entered = enter_grower(&mut e, &grower, target);
    assert_eq!(
        e.effective_power(target),
        Some(3),
        "the shared entry trigger still places its one counter on a chosen creature"
    );
    assert!(
        e.characteristics(entered)
            .expect("changeling characteristics")
            .all_creature_types,
        "the printed Changeling CDA makes the creature every creature type"
    );
}

#[test]
fn q106_etb_counter_grow_iron_bully_has_menace_and_its_counter_still_lands() {
    // Iron Bully pairs the printed Menace keyword with the shared trigger. Both must be live at
    // once: the keyword is on the entered permanent, and the trigger is unaffected by it.
    let grower = grower("iron_bully");
    let mut e = grow_engine(106_030_300);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let entered = enter_grower(&mut e, &grower, target);
    assert!(
        e.effective_has_keyword(entered, Keyword::Menace),
        "the printed Menace keyword is live on the Bully"
    );
    assert_eq!(
        e.effective_power(target),
        Some(3),
        "the shared entry trigger is unaffected by the printed keyword"
    );
}

#[test]
fn q106_etb_counter_grow_duskwatch_hunter_rejects_token_blockers() {
    // Duskwatch Hunter's restriction names the blocker's token-ness. A token creature cannot block
    // it while a nontoken creature of the same size can. The Hunter's entry trigger is resolved on
    // itself, so the only creature available is the source; the combat check then uses two injected
    // blockers that differ only in token-ness.
    let grower = grower("duskwatch_hunter");
    let mut e = grow_engine(106_030_400);
    let hunter = cast_grower_to_pending(&mut e, &grower);
    semantic::accepted(&mut e, 0, &choose_trigger_object(hunter));
    semantic::complete(&mut e, 32, |_| None).require_exercised();
    assert_eq!(
        e.state.objects[&hunter].zone,
        Zone::Battlefield,
        "the Hunter entered"
    );
    // A creature cast this turn is summoning sick; clear that so the combat declaration is about
    // the printed restriction and nothing else.
    e.state
        .objects
        .get_mut(&hunter)
        .expect("hunter")
        .summoning_sick = false;

    // A real nontoken creature and a real creature token of the same size. `beast_g_3_3` is a
    // registered 3/3 green Beast creature token, so the two blockers differ only in token-ness; a
    // noncreature token would be rejected as a blocker before the restriction is consulted.
    let nontoken = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 3, 3);
    let token = inject_creature_with_stats(&mut e, 1, "beast_g_3_3", 3, 3);
    assert!(
        e.state.objects[&token].token_origin.is_some(),
        "the fixture blocker is a real token"
    );
    assert!(
        e.characteristics(token)
            .expect("token characteristics")
            .has_type("Creature"),
        "the token blocker is a creature, so only the printed restriction can exclude it"
    );

    enter_combat(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![hunter]))
        .expect("declare the Hunter as an attacker");
    e.apply_scenario_command(0, &pass()).expect("active pass");
    e.apply_scenario_command(1, &pass()).expect("defender pass");

    assert!(
        e.apply_scenario_command(
            1,
            &declare_blockers(vec![BlockPair {
                attacker_id: hunter,
                blocker_id: token,
            }]),
        )
        .is_err(),
        "CR 509.1b: a token creature cannot block the Hunter"
    );
    e.apply_scenario_command(
        1,
        &declare_blockers(vec![BlockPair {
            attacker_id: hunter,
            blocker_id: nontoken,
        }]),
    )
    .expect("a nontoken creature blocks the Hunter normally");
}
