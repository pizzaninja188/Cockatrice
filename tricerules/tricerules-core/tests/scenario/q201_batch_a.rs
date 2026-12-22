//! Actual-card scenarios for the queue-v201 three-family batch.
//!
//! * `q201-01-subtype-anthem-lords`: Wizened Cenn; Chief of the Edge; Chief of the Scale;
//!   Gallows Warden; Veteran Armorsmith; Veteran Swordsmith; Kobold Taskmaster;
//!   Kobold Drill Sergeant; Rageblood Shaman; Sunrise Sovereign.
//! * `q201-02-aura-modifiers`: Crippling Blight; Cagemail; Maniacal Rage;
//!   Serra's Embrace; Zephid's Embrace.
//! * `q201-03-toughness-anthems`: Fortifying Provisions; Angelic Shield; Spidersilk Armor;
//!   Builder's Blessing; Castle.
//!
//! Expectations are printed Oracle values or Comprehensive Rules consequences, never values
//! read back from the definition under test.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::{registry, Keyword};
use tricerules_core::{AttachmentRecipient, TurnStep, Zone};
use tricerules_proto::ruled::v1::BlockPair;

fn mana(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn pid(e: &GameEngine, player: usize) -> i32 {
    e.state.players[player].id
}

fn pool_of(e: &GameEngine, player: usize) -> (u32, u32, u32, u32, u32, u32) {
    let p = &e.state.players[player].mana_pool.unrestricted();
    (p.white, p.blue, p.black, p.red, p.green, p.colorless)
}

fn fresh_engine(seed: u64) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[]), deck_with("island", &[])]);
    let mut e =
        GameEngine::new(registry::global(), seed, &[0, 1], 20, decks, true).expect("engine");
    advance_to_main1_from_game_start(&mut e);
    e
}

fn cast_from_hand_with_targets(
    e: &mut GameEngine,
    player: usize,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) -> u32 {
    let card = inject_card_into_hand(e, player, card_id);
    give_mana(e, pid(e, player), payment);
    let slot = hand_index_for_card(e, player, card_id);
    e.apply_scenario_command(pid(e, player), &cast_spell(slot, targets))
        .unwrap_or_else(|error| panic!("cast {card_id}: {error:?}"));
    assert_eq!(
        pool_of(e, player),
        (0, 0, 0, 0, 0, 0),
        "{card_id}: exact printed mana cost is spent"
    );
    card
}

fn cast_permanent(e: &mut GameEngine, card_id: &str, payment: ManaGift) -> u32 {
    let object = cast_from_hand_with_targets(e, 0, card_id, payment, vec![]);
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&object].zone,
        Zone::Battlefield,
        "{card_id}: resolves onto the battlefield"
    );
    object
}

fn cast_aura(e: &mut GameEngine, card_id: &str, payment: ManaGift, target: u32) -> u32 {
    let object = cast_from_hand_with_targets(e, 0, card_id, payment, target_object(target));
    resolve_entire_stack_two_player(e);
    assert_eq!(
        e.state.objects[&object].zone,
        Zone::Battlefield,
        "{card_id}: resolves onto the battlefield"
    );
    assert_eq!(
        e.state.objects[&object].attached_to,
        Some(AttachmentRecipient::Object(target)),
        "{card_id}: attaches to its target"
    );
    object
}

fn move_to_graveyard(e: &mut GameEngine, player: usize, object: u32) {
    e.state.players[player]
        .battlefield
        .retain(|oid| *oid != object);
    e.state.players[player].graveyard.push(object);
    e.state.objects.get_mut(&object).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(object).or_default() += 1;
}

fn underfunded(payment: &ManaGift) -> ManaGift {
    let mut m = *payment;
    if m.w > 0 {
        m.w -= 1;
    } else if m.u > 0 {
        m.u -= 1;
    } else if m.b > 0 {
        m.b -= 1;
    } else if m.r > 0 {
        m.r -= 1;
    } else if m.g > 0 {
        m.g -= 1;
    } else if m.c > 0 {
        m.c -= 1;
    } else {
        panic!("underfunded requires a nonzero printed mana cost");
    }
    m
}

fn assert_cast_rejected(
    e: &mut GameEngine,
    card_id: &str,
    payment: ManaGift,
    targets: Vec<tricerules_proto::ruled::v1::TargetRef>,
) {
    let card = inject_card_into_hand(e, 0, card_id);
    give_mana(e, pid(e, 0), payment);
    let slot = hand_index_for_card(e, 0, card_id);
    let before = pool_of(e, 0);
    assert!(
        e.apply_scenario_command(pid(e, 0), &cast_spell(slot, targets))
            .is_err(),
        "{card_id}: the illegal cast must be rejected"
    );
    assert_eq!(pool_of(e, 0), before, "{card_id}: no mana is spent");
    assert!(
        e.state.stack.is_empty(),
        "{card_id}: nothing reaches the stack"
    );
    assert!(
        e.state.players[0].hand.contains(&card),
        "{card_id}: the card stays in hand"
    );
}

fn reach_declare_attackers_from_main1(e: &mut GameEngine) {
    e.apply_scenario_command(pid(e, 0), &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(e);
    assert_eq!(e.state.turn_step, TurnStep::DeclareAttackers);
}

fn attack_with(e: &mut GameEngine, attacker: u32) {
    reach_declare_attackers_from_main1(e);
    e.apply_scenario_command(pid(e, 0), &declare_attackers(vec![attacker]))
        .expect("declare the attacker");
    pass_both_players(e);
}

fn try_block(e: &mut GameEngine, attacker: u32, blocker: u32) -> bool {
    e.apply_scenario_command(
        pid(e, 1),
        &declare_blockers(vec![BlockPair {
            attacker_id: attacker,
            blocker_id: blocker,
        }]),
    )
    .is_ok()
}

// ============================================================================
// Family 01: subtype-anthem creature lords
// ============================================================================

struct LordCase {
    id: &'static str,
    subtype: &'static str,
    buddy: &'static str,
    printed_power: u32,
    printed_toughness: u32,
    delta_power: u32,
    delta_toughness: u32,
    printed_keyword: Option<Keyword>,
    granted_keyword: Option<Keyword>,
    payment: ManaGift,
}

fn lord_cases() -> Vec<LordCase> {
    vec![
        LordCase {
            id: "wizened_cenn",
            subtype: "Kithkin",
            buddy: "amrou_kithkin",
            printed_power: 2,
            printed_toughness: 2,
            delta_power: 1,
            delta_toughness: 1,
            printed_keyword: None,
            granted_keyword: None,
            payment: mana(2, 0, 0, 0, 0, 0),
        },
        LordCase {
            id: "chief_of_the_edge",
            subtype: "Warrior",
            buddy: "crazed_goblin",
            printed_power: 3,
            printed_toughness: 2,
            delta_power: 1,
            delta_toughness: 0,
            printed_keyword: None,
            granted_keyword: None,
            payment: mana(1, 0, 1, 0, 0, 0),
        },
        LordCase {
            id: "chief_of_the_scale",
            subtype: "Warrior",
            buddy: "crazed_goblin",
            printed_power: 2,
            printed_toughness: 3,
            delta_power: 0,
            delta_toughness: 1,
            printed_keyword: None,
            granted_keyword: None,
            payment: mana(1, 0, 1, 0, 0, 0),
        },
        LordCase {
            id: "gallows_warden",
            subtype: "Spirit",
            buddy: "cloud_spirit",
            printed_power: 3,
            printed_toughness: 3,
            delta_power: 0,
            delta_toughness: 1,
            printed_keyword: Some(Keyword::Flying),
            granted_keyword: None,
            payment: mana(1, 0, 0, 0, 0, 4),
        },
        LordCase {
            id: "veteran_armorsmith",
            subtype: "Soldier",
            buddy: "ardent_recruit",
            printed_power: 2,
            printed_toughness: 3,
            delta_power: 0,
            delta_toughness: 1,
            printed_keyword: None,
            granted_keyword: None,
            payment: mana(2, 0, 0, 0, 0, 0),
        },
        LordCase {
            id: "veteran_swordsmith",
            subtype: "Soldier",
            buddy: "ardent_recruit",
            printed_power: 3,
            printed_toughness: 2,
            delta_power: 1,
            delta_toughness: 0,
            printed_keyword: None,
            granted_keyword: None,
            payment: mana(1, 0, 0, 0, 0, 2),
        },
        LordCase {
            id: "kobold_taskmaster",
            subtype: "Kobold",
            buddy: "kobolds_of_kher_keep",
            printed_power: 1,
            printed_toughness: 2,
            delta_power: 1,
            delta_toughness: 0,
            printed_keyword: None,
            granted_keyword: None,
            payment: mana(0, 0, 0, 1, 0, 1),
        },
        LordCase {
            id: "kobold_drill_sergeant",
            subtype: "Kobold",
            buddy: "kobolds_of_kher_keep",
            printed_power: 1,
            printed_toughness: 2,
            delta_power: 0,
            delta_toughness: 1,
            printed_keyword: None,
            granted_keyword: Some(Keyword::Trample),
            payment: mana(0, 0, 0, 1, 0, 1),
        },
        LordCase {
            id: "rageblood_shaman",
            subtype: "Minotaur",
            buddy: "minotaur_warrior",
            printed_power: 2,
            printed_toughness: 3,
            delta_power: 1,
            delta_toughness: 1,
            printed_keyword: Some(Keyword::Trample),
            granted_keyword: Some(Keyword::Trample),
            payment: mana(0, 0, 0, 2, 0, 1),
        },
        LordCase {
            id: "sunrise_sovereign",
            subtype: "Giant",
            buddy: "craven_giant",
            printed_power: 5,
            printed_toughness: 5,
            delta_power: 2,
            delta_toughness: 2,
            printed_keyword: None,
            granted_keyword: Some(Keyword::Trample),
            payment: mana(0, 0, 0, 1, 0, 5),
        },
    ]
}

#[test]
fn q201_canary_lords_simplest_wizened_cenn_pumps_only_another_kithkin() {
    let mut e = fresh_engine(201_010_001);
    let source = cast_permanent(&mut e, "wizened_cenn", mana(2, 0, 0, 0, 0, 0));
    let kithkin = inject_creature_with_stats(&mut e, 0, "amrou_kithkin", 1, 1);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing_kithkin = inject_creature_with_stats(&mut e, 1, "amrou_kithkin", 1, 1);

    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(2)),
        "the printed other excludes the source itself"
    );
    assert_eq!(
        (e.effective_power(kithkin), e.effective_toughness(kithkin)),
        (Some(2), Some(2)),
        "another Kithkin you control receives the printed +1/+1"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "a non-Kithkin creature you control is unaffected"
    );
    assert_eq!(
        (
            e.effective_power(opposing_kithkin),
            e.effective_toughness(opposing_kithkin)
        ),
        (Some(1), Some(1)),
        "an opponent's Kithkin is not affected"
    );
    assert!(e.state.objects[&source].zone == Zone::Battlefield);
}

#[test]
fn q201_canary_lords_hardest_rageblood_shaman_grants_trample_and_pumps_minotaurs() {
    let mut e = fresh_engine(201_010_002);
    let source = cast_permanent(&mut e, "rageblood_shaman", mana(0, 0, 0, 2, 0, 1));
    let minotaur = inject_creature_with_stats(&mut e, 0, "minotaur_warrior", 2, 2);
    let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing_minotaur = inject_creature_with_stats(&mut e, 1, "minotaur_warrior", 2, 2);

    assert_eq!(
        (e.effective_power(source), e.effective_toughness(source)),
        (Some(2), Some(3)),
        "the printed body excludes its own anthem"
    );
    assert!(
        e.effective_has_keyword(source, Keyword::Trample),
        "the printed Trample keyword stays on the source"
    );
    assert_eq!(
        (e.effective_power(minotaur), e.effective_toughness(minotaur)),
        (Some(3), Some(3)),
        "another Minotaur you control gets +1/+1"
    );
    assert!(
        e.effective_has_keyword(minotaur, Keyword::Trample),
        "another Minotaur you control gains trample"
    );
    assert_eq!(
        (e.effective_power(bear), e.effective_toughness(bear)),
        (Some(2), Some(2)),
        "a non-Minotaur is not pumped"
    );
    assert!(
        !e.effective_has_keyword(bear, Keyword::Trample),
        "a non-Minotaur does not gain trample"
    );
    assert_eq!(
        (
            e.effective_power(opposing_minotaur),
            e.effective_toughness(opposing_minotaur)
        ),
        (Some(2), Some(2)),
        "an opponent's Minotaur is not pumped"
    );
    assert!(
        !e.effective_has_keyword(opposing_minotaur, Keyword::Trample),
        "an opponent's Minotaur does not gain trample"
    );
}

#[test]
fn q201_lords_each_card_pumps_only_matching_other_controlled_creatures() {
    for (index, case) in lord_cases().iter().enumerate() {
        let mut e = fresh_engine(201_011_000 + index as u64);
        let source = cast_permanent(&mut e, case.id, case.payment);
        let buddy = inject_creature_with_stats(&mut e, 0, case.buddy, 2, 2);
        let bear = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let opposing = inject_creature_with_stats(&mut e, 1, case.buddy, 2, 2);

        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.printed_power), Some(case.printed_toughness)),
            "{}: printed body and self-exclusion",
            case.id
        );
        assert_eq!(
            (e.effective_power(buddy), e.effective_toughness(buddy)),
            (Some(2 + case.delta_power), Some(2 + case.delta_toughness)),
            "{}: matching other creature receives its printed subtype bonus",
            case.id
        );
        assert_eq!(
            (e.effective_power(bear), e.effective_toughness(bear)),
            (Some(2), Some(2)),
            "{}: nonmatching creature is unaffected",
            case.id
        );
        assert_eq!(
            (e.effective_power(opposing), e.effective_toughness(opposing)),
            (Some(2), Some(2)),
            "{}: opponent's matching creature is unaffected",
            case.id
        );
        for keyword in [Keyword::Flying, Keyword::Trample] {
            assert_eq!(
                e.effective_has_keyword(source, keyword),
                case.printed_keyword == Some(keyword),
                "{}: printed keyword {:?}",
                case.id,
                keyword
            );
        }
        if let Some(keyword) = case.granted_keyword {
            assert!(
                e.effective_has_keyword(buddy, keyword),
                "{}: matching buddy gains {:?}",
                case.id,
                keyword
            );
            assert!(
                !e.effective_has_keyword(bear, keyword),
                "{}: nonmatching buddy does not gain {:?}",
                case.id,
                keyword
            );
            assert!(
                !e.effective_has_keyword(opposing, keyword),
                "{}: opponent does not gain {:?}",
                case.id,
                keyword
            );
        }
        if case.printed_keyword != Some(Keyword::Trample)
            && case.granted_keyword != Some(Keyword::Trample)
        {
            assert!(
                !e.effective_has_keyword(buddy, Keyword::Trample),
                "{}: no unintended trample grant",
                case.id
            );
        }
        assert!(!case.subtype.is_empty());
    }
}

#[test]
fn q201_lords_apply_dynamically_stack_and_stop_when_source_leaves() {
    for (index, case) in lord_cases().iter().enumerate() {
        let mut e = fresh_engine(201_012_000 + index as u64);
        let first = cast_permanent(&mut e, case.id, case.payment);
        let late = inject_creature_with_stats(&mut e, 0, case.buddy, 2, 2);
        assert_eq!(
            (e.effective_power(late), e.effective_toughness(late)),
            (Some(2 + case.delta_power), Some(2 + case.delta_toughness)),
            "{}: a later entry gains the anthem dynamically",
            case.id
        );

        move_to_graveyard(&mut e, 0, first);
        assert_eq!(
            (e.effective_power(late), e.effective_toughness(late)),
            (Some(2), Some(2)),
            "{}: the bonus ends when the source leaves",
            case.id
        );
        if let Some(keyword) = case.granted_keyword {
            assert!(
                !e.effective_has_keyword(late, keyword),
                "{}: granted keyword ends with the source",
                case.id
            );
        }

        let mut stacked = fresh_engine(201_013_000 + index as u64);
        let second_copy = cast_permanent(&mut stacked, case.id, case.payment);
        let third_copy = cast_permanent(&mut stacked, case.id, case.payment);
        let buddy = inject_creature_with_stats(&mut stacked, 0, case.buddy, 2, 2);
        assert_eq!(
            (
                stacked.effective_power(buddy),
                stacked.effective_toughness(buddy)
            ),
            (
                Some(2 + 2 * case.delta_power),
                Some(2 + 2 * case.delta_toughness)
            ),
            "{}: two anthem copies stack",
            case.id
        );
        assert_eq!(
            (
                stacked.effective_power(second_copy),
                stacked.effective_toughness(second_copy)
            ),
            (
                Some(case.printed_power + case.delta_power),
                Some(case.printed_toughness + case.delta_toughness)
            ),
            "{}: each copy is affected only by the other copy",
            case.id
        );
        assert_eq!(
            (
                stacked.effective_power(third_copy),
                stacked.effective_toughness(third_copy)
            ),
            (
                Some(case.printed_power + case.delta_power),
                Some(case.printed_toughness + case.delta_toughness)
            ),
            "{}: both copies exclude themselves",
            case.id
        );
    }
}

#[test]
fn q201_lords_cast_costs_and_underfunded_rejections() {
    for (index, case) in lord_cases().iter().enumerate() {
        let mut rejected = fresh_engine(201_014_000 + index as u64);
        let partial = underfunded(&case.payment);
        assert_cast_rejected(&mut rejected, case.id, partial, vec![]);

        let mut e = fresh_engine(201_014_500 + index as u64);
        let source = cast_permanent(&mut e, case.id, case.payment);
        assert_eq!(
            (e.effective_power(source), e.effective_toughness(source)),
            (Some(case.printed_power), Some(case.printed_toughness)),
            "{}: exact cost cast",
            case.id
        );
    }
}

// ============================================================================
// Family 02: Aura P/T modifiers with keywords or combat restrictions
// ============================================================================

struct AuraCase {
    id: &'static str,
    payment: ManaGift,
    delta_power: i32,
    delta_toughness: i32,
    keywords: &'static [Keyword],
    cant_attack: bool,
    cant_block: bool,
}

fn aura_cases() -> Vec<AuraCase> {
    vec![
        AuraCase {
            id: "crippling_blight",
            payment: mana(0, 0, 1, 0, 0, 0),
            delta_power: -1,
            delta_toughness: -1,
            keywords: &[],
            cant_attack: false,
            cant_block: true,
        },
        AuraCase {
            id: "cagemail",
            payment: mana(1, 0, 0, 0, 0, 1),
            delta_power: 2,
            delta_toughness: 2,
            keywords: &[],
            cant_attack: true,
            cant_block: false,
        },
        AuraCase {
            id: "maniacal_rage",
            payment: mana(0, 0, 0, 1, 0, 1),
            delta_power: 2,
            delta_toughness: 2,
            keywords: &[],
            cant_attack: false,
            cant_block: true,
        },
        AuraCase {
            id: "serras_embrace",
            payment: mana(2, 0, 0, 0, 0, 2),
            delta_power: 2,
            delta_toughness: 2,
            keywords: &[Keyword::Flying, Keyword::Vigilance],
            cant_attack: false,
            cant_block: false,
        },
        AuraCase {
            id: "zephids_embrace",
            payment: mana(0, 2, 0, 0, 0, 2),
            delta_power: 2,
            delta_toughness: 2,
            keywords: &[Keyword::Flying, Keyword::Shroud],
            cant_attack: false,
            cant_block: false,
        },
    ]
}

#[test]
fn q201_canary_auras_simplest_crippling_blight_shrinks_and_blocks_blocking() {
    let mut e = fresh_engine(201_020_001);
    let target = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    cast_aura(&mut e, "crippling_blight", mana(0, 0, 1, 0, 0, 0), target);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(1), Some(1)),
        "the printed -1/-1 applies in layer 7c"
    );
    assert!(
        zone_view_rules_annotation_labels(&mut e, 1, target)
            .iter()
            .any(|label| label == "Can't block"),
        "the printed can't block restriction is published"
    );
    let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    attack_with(&mut e, attacker);
    assert!(
        !try_block(&mut e, attacker, target),
        "the enchanted creature cannot block"
    );
}

#[test]
fn q201_canary_auras_hardest_zephids_embrace_grants_flying_shroud_and_pump() {
    let mut e = fresh_engine(201_020_002);
    let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    cast_aura(&mut e, "zephids_embrace", mana(0, 2, 0, 0, 0, 2), target);
    assert_eq!(
        (e.effective_power(target), e.effective_toughness(target)),
        (Some(4), Some(4)),
        "the printed +2/+2 applies"
    );
    assert!(e.effective_has_keyword(target, Keyword::Flying));
    assert!(e.effective_has_keyword(target, Keyword::Shroud));

    for (caster, label) in [(1usize, "opponent"), (0usize, "controller")] {
        let bounce = inject_card_into_hand(&mut e, caster, "unsummon");
        let actor = pid(&e, caster);
        give_mana(&mut e, actor, mana(0, 1, 0, 0, 0, 0));
        let slot = hand_index_for_card(&e, caster, "unsummon");
        let before = pool_of(&e, caster);
        assert!(
            e.apply_scenario_command(actor, &cast_spell(slot, target_object(target)))
                .is_err(),
            "{label}: shroud prevents targeting the enchanted creature"
        );
        assert_eq!(pool_of(&e, caster), before);
        assert!(e.state.players[caster].hand.contains(&bounce));
        assert!(e.state.stack.is_empty());
    }
}

#[test]
fn q201_aura_modifiers_each_card_applies_printed_stats_keywords_and_restrictions() {
    for (index, case) in aura_cases().iter().enumerate() {
        let mut e = fresh_engine(201_021_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let bystander = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 2);
        let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        let aura = cast_aura(&mut e, case.id, case.payment, target);
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            (
                Some((2 + case.delta_power) as u32),
                Some((2 + case.delta_toughness) as u32)
            ),
            "{}: printed P/T modifier",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(bystander),
                e.effective_toughness(bystander)
            ),
            (Some(2), Some(2)),
            "{}: bystander unaffected",
            case.id
        );
        assert_eq!(
            (e.effective_power(opposing), e.effective_toughness(opposing)),
            (Some(2), Some(2)),
            "{}: opponent creature unaffected",
            case.id
        );
        for keyword in [Keyword::Flying, Keyword::Vigilance, Keyword::Shroud] {
            assert_eq!(
                e.effective_has_keyword(target, keyword),
                case.keywords.contains(&keyword),
                "{}: target keyword {:?}",
                case.id,
                keyword
            );
            assert!(
                !e.effective_has_keyword(bystander, keyword),
                "{}: bystander lacks {:?}",
                case.id,
                keyword
            );
        }
        let labels = zone_view_rules_annotation_labels(&mut e, 0, target);
        assert_eq!(
            labels.iter().any(|label| label == "Can't attack"),
            case.cant_attack,
            "{}: can't attack label",
            case.id
        );
        assert_eq!(
            labels.iter().any(|label| label == "Can't block"),
            case.cant_block,
            "{}: can't block label",
            case.id
        );
        assert_eq!(
            e.state.objects[&aura].attached_to,
            Some(AttachmentRecipient::Object(target)),
            "{}: attachment",
            case.id
        );
        assert_eq!(e.state.objects[&target].zone, Zone::Battlefield);
    }
}

#[test]
fn q201_aura_modifiers_reject_noncreature_targets_and_fizzle_stale_targets() {
    for (index, case) in aura_cases().iter().enumerate() {
        let mut e = fresh_engine(201_022_000 + index as u64);
        let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
        assert_cast_rejected(&mut e, case.id, case.payment, target_object(land));

        let mut stale = fresh_engine(201_023_000 + index as u64);
        let target = inject_creature_with_stats(&mut stale, 1, "grizzly_bears", 2, 2);
        let aura = cast_from_hand_with_targets(
            &mut stale,
            0,
            case.id,
            case.payment,
            target_object(target),
        );
        move_to_graveyard(&mut stale, 1, target);
        resolve_entire_stack_two_player(&mut stale);
        assert_eq!(
            stale.state.objects[&aura].zone,
            Zone::Graveyard,
            "{}: a fizzled Aura goes to the graveyard",
            case.id
        );
        assert!(
            stale.state.players[0].graveyard.contains(&aura),
            "{}: the Aura spell is in its owner's graveyard",
            case.id
        );
        assert!(
            !stale.state.players[1].graveyard.contains(&aura),
            "{}: it is not in the target controller's graveyard",
            case.id
        );
    }
}

#[test]
fn q201_aura_modifiers_cast_costs_and_underfunded_rejections() {
    for (index, case) in aura_cases().iter().enumerate() {
        let mut rejected = fresh_engine(201_024_000 + index as u64);
        let target = inject_creature_with_stats(&mut rejected, 0, "grizzly_bears", 2, 2);
        assert_cast_rejected(
            &mut rejected,
            case.id,
            underfunded(&case.payment),
            target_object(target),
        );

        let mut e = fresh_engine(201_024_500 + index as u64);
        let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        cast_aura(&mut e, case.id, case.payment, target);
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    }
}

#[test]
fn q201_aura_modifiers_apply_combat_restrictions_and_remove_when_aura_leaves() {
    // Cagemail: the enchanted creature cannot be declared as an attacker.
    let mut attack_engine = fresh_engine(201_025_001);
    let attacker = inject_creature_with_stats(&mut attack_engine, 0, "grizzly_bears", 2, 2);
    cast_aura(
        &mut attack_engine,
        "cagemail",
        mana(1, 0, 0, 0, 0, 1),
        attacker,
    );
    let eligible_attacker =
        inject_creature_with_stats(&mut attack_engine, 0, "savannah_lions", 2, 1);
    reach_declare_attackers_from_main1(&mut attack_engine);
    let attack_actor = pid(&attack_engine, 0);
    assert!(
        attack_engine
            .apply_scenario_command(attack_actor, &declare_attackers(vec![attacker]))
            .is_err(),
        "Cagemail prevents declaring the enchanted creature as an attacker"
    );
    attack_engine
        .apply_scenario_command(attack_actor, &declare_attackers(vec![eligible_attacker]))
        .expect("an unrestricted creature can still attack");

    // Crippling Blight and Maniacal Rage: the enchanted blocker cannot block.
    for (index, (aura, payment)) in [
        ("crippling_blight", mana(0, 0, 1, 0, 0, 0)),
        ("maniacal_rage", mana(0, 0, 0, 1, 0, 1)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut e = fresh_engine(201_025_010 + index as u64);
        let blocker = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        cast_aura(&mut e, aura, payment, blocker);
        let attacker = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        attack_with(&mut e, attacker);
        assert!(
            !try_block(&mut e, attacker, blocker),
            "{aura}: the enchanted creature cannot block"
        );
    }

    // Remove each Aura from the battlefield: modifier, keywords and restrictions disappear.
    for (index, case) in aura_cases().iter().enumerate() {
        let mut e = fresh_engine(201_026_000 + index as u64);
        let target = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let aura = cast_aura(&mut e, case.id, case.payment, target);
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            (
                Some((2 + case.delta_power) as u32),
                Some((2 + case.delta_toughness) as u32)
            ),
            "{}: modifier applied before removal",
            case.id
        );
        inject_card_into_hand(&mut e, 0, "revoke_existence");
        let actor = pid(&e, 0);
        give_mana(&mut e, actor, mana(1, 0, 0, 0, 0, 1));
        let slot = hand_index_for_card(&e, 0, "revoke_existence");
        e.apply_scenario_command(actor, &cast_spell(slot, target_object(aura)))
            .unwrap_or_else(|error| panic!("exile {}: {error:?}", case.id));
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&aura].zone,
            Zone::Exile,
            "{}: Aura exiled",
            case.id
        );
        assert_eq!(
            (e.effective_power(target), e.effective_toughness(target)),
            (Some(2), Some(2)),
            "{}: P/T modifier removed with the Aura",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                !e.effective_has_keyword(target, *keyword),
                "{}: granted keyword {:?} removed with the Aura",
                case.id,
                keyword
            );
        }
        let labels = zone_view_rules_annotation_labels(&mut e, 0, target);
        assert!(!labels.iter().any(|label| label == "Can't attack"));
        assert!(!labels.iter().any(|label| label == "Can't block"));
    }
}

// ============================================================================
// Family 03: global toughness anthem enchantments
// ============================================================================

struct AnthemCase {
    id: &'static str,
    payment: ManaGift,
    untapped_only: bool,
    delta_toughness: u32,
    grants_reach: bool,
    creates_food: bool,
}

fn anthem_cases() -> Vec<AnthemCase> {
    vec![
        AnthemCase {
            id: "fortifying_provisions",
            payment: mana(1, 0, 0, 0, 0, 2),
            untapped_only: false,
            delta_toughness: 1,
            grants_reach: false,
            creates_food: true,
        },
        AnthemCase {
            id: "angelic_shield",
            payment: mana(1, 1, 0, 0, 0, 0),
            untapped_only: false,
            delta_toughness: 1,
            grants_reach: false,
            creates_food: false,
        },
        AnthemCase {
            id: "spidersilk_armor",
            payment: mana(0, 0, 0, 0, 1, 2),
            untapped_only: false,
            delta_toughness: 1,
            grants_reach: true,
            creates_food: false,
        },
        AnthemCase {
            id: "builders_blessing",
            payment: mana(1, 0, 0, 0, 0, 3),
            untapped_only: true,
            delta_toughness: 2,
            grants_reach: false,
            creates_food: false,
        },
        AnthemCase {
            id: "castle",
            payment: mana(1, 0, 0, 0, 0, 3),
            untapped_only: true,
            delta_toughness: 2,
            grants_reach: false,
            creates_food: false,
        },
    ]
}

#[test]
fn q201_canary_anthems_simplest_builders_blessing_pumps_untapped_controlled() {
    let mut e = fresh_engine(201_030_001);
    let source = cast_permanent(&mut e, "builders_blessing", mana(1, 0, 0, 0, 0, 3));
    let untapped = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let tapped = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
    e.state.objects.get_mut(&tapped).unwrap().tapped = true;

    assert_eq!(
        (e.effective_power(untapped), e.effective_toughness(untapped)),
        (Some(2), Some(4)),
        "an untapped creature you control gets the printed +0/+2"
    );
    assert_eq!(
        (e.effective_power(tapped), e.effective_toughness(tapped)),
        (Some(2), Some(2)),
        "a tapped creature you control does not get the bonus"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(2)),
        "an opponent's untapped creature does not get the bonus"
    );

    let late = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(2), Some(3)),
        "a later untapped entry receives the static bonus"
    );
    e.state.objects.get_mut(&untapped).unwrap().tapped = true;
    assert_eq!(
        (e.effective_power(untapped), e.effective_toughness(untapped)),
        (Some(2), Some(2)),
        "tapping removes the bonus"
    );
    e.state.objects.get_mut(&untapped).unwrap().tapped = false;
    assert_eq!(
        (e.effective_power(untapped), e.effective_toughness(untapped)),
        (Some(2), Some(4)),
        "untapping restores the bonus"
    );
    move_to_graveyard(&mut e, 0, source);
    assert_eq!(
        (e.effective_power(late), e.effective_toughness(late)),
        (Some(2), Some(1)),
        "the bonus ends when the source leaves"
    );
}

#[test]
fn q201_canary_anthems_hardest_angelic_shield_sacrifices_and_bounces_with_ruling() {
    let mut e = fresh_engine(201_030_002);
    let shield = cast_permanent(&mut e, "angelic_shield", mana(1, 1, 0, 0, 0, 0));
    let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
    let opposing = inject_creature_with_stats(&mut e, 1, "savannah_lions", 2, 1);
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(3)),
        "creatures you control get the printed +0/+1"
    );
    assert_eq!(
        (e.effective_power(opposing), e.effective_toughness(opposing)),
        (Some(2), Some(1)),
        "opponent creatures are unaffected"
    );
    let land = inject_permanent_on_battlefield(&mut e, 0, "forest");
    let actor = pid(&e, 0);
    assert!(
        apply_ability(&mut e, actor, shield, 0, target_object(land)).is_err(),
        "a land is not a legal creature target for the activated ability"
    );
    assert_eq!(
        e.state.objects[&shield].zone,
        Zone::Battlefield,
        "a rejected activation does not pay the sacrifice cost"
    );

    // Successful activation and return: own creature returns to its owner's hand.
    apply_ability(&mut e, actor, shield, 0, target_object(own)).expect("activate Angelic Shield");
    assert_eq!(
        e.state.objects[&shield].zone,
        Zone::Graveyard,
        "sacrificing the source is part of the activation cost"
    );
    assert_eq!(
        (e.effective_power(own), e.effective_toughness(own)),
        (Some(2), Some(2)),
        "all creatures lose the bonus while the ability is on the stack"
    );
    let pending = e.state.stack.len();
    assert_eq!(pending, 1, "the bounce ability is on the stack");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&own].zone, Zone::Hand);
    assert!(e.state.players[0].hand.contains(&own));

    // Pinned 2009-10-01 ruling: a 1/1 creature with one marked damage survives while the
    // +0/+1 is present, but once the Shield is sacrificed it has lethal damage and is destroyed
    // by state-based actions before the return ability can resolve.
    let mut lethal = fresh_engine(201_030_003);
    let fragile_shield = cast_permanent(&mut lethal, "angelic_shield", mana(1, 1, 0, 0, 0, 0));
    let frail = inject_creature_with_stats(&mut lethal, 0, "grizzly_bears", 1, 1);
    lethal.state.objects.get_mut(&frail).unwrap().damage = 1;
    assert_eq!(
        lethal.effective_toughness(frail),
        Some(2),
        "the anthem's +0/+1 keeps the damaged 1/1 alive before activation"
    );
    let lethal_actor = pid(&lethal, 0);
    apply_ability(
        &mut lethal,
        lethal_actor,
        fragile_shield,
        0,
        target_object(frail),
    )
    .expect("activate Angelic Shield on the damaged 1/1");
    resolve_entire_stack_two_player(&mut lethal);
    assert_eq!(
        lethal.state.objects[&frail].zone,
        Zone::Graveyard,
        "the damaged creature dies once the anthem leaves play"
    );
    assert!(
        !lethal.state.players[0].hand.contains(&frail),
        "the stale targeted creature is not returned to hand"
    );

    // The target may be any creature, not only one the Shield's controller controls.
    let mut opposing_target = fresh_engine(201_030_004);
    let opposing_shield = cast_permanent(
        &mut opposing_target,
        "angelic_shield",
        mana(1, 1, 0, 0, 0, 0),
    );
    let enemy = inject_creature_with_stats(&mut opposing_target, 1, "grizzly_bears", 2, 2);
    let opposing_actor = pid(&opposing_target, 0);
    apply_ability(
        &mut opposing_target,
        opposing_actor,
        opposing_shield,
        0,
        target_object(enemy),
    )
    .expect("activate Angelic Shield targeting an opponent's creature");
    resolve_entire_stack_two_player(&mut opposing_target);
    assert_eq!(
        opposing_target.state.objects[&enemy].zone,
        Zone::Hand,
        "the opponent's creature returns to its owner's hand"
    );
    assert!(opposing_target.state.players[1].hand.contains(&enemy));
}

#[test]
fn q201_toughness_anthems_each_card_applies_printed_static_bonus() {
    for (index, case) in anthem_cases().iter().enumerate() {
        let mut e = fresh_engine(201_031_000 + index as u64);
        let source = cast_permanent(&mut e, case.id, case.payment);
        let own = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let own_tapped = inject_creature_with_stats(&mut e, 0, "grizzly_bears", 2, 2);
        let opposing = inject_creature_with_stats(&mut e, 1, "grizzly_bears", 2, 2);
        e.state.objects.get_mut(&own_tapped).unwrap().tapped = true;

        let expected_untapped = 2 + case.delta_toughness;
        let expected_tapped = if case.untapped_only {
            2
        } else {
            2 + case.delta_toughness
        };
        assert_eq!(
            (e.effective_power(own), e.effective_toughness(own)),
            (Some(2), Some(expected_untapped)),
            "{}: untapped controlled creature",
            case.id
        );
        assert_eq!(
            (
                e.effective_power(own_tapped),
                e.effective_toughness(own_tapped)
            ),
            (Some(2), Some(expected_tapped)),
            "{}: tapped controlled creature",
            case.id
        );
        assert_eq!(
            (e.effective_power(opposing), e.effective_toughness(opposing)),
            (Some(2), Some(2)),
            "{}: opponent creature unaffected",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(own, Keyword::Reach),
            case.grants_reach,
            "{}: untapped creature reach keyword",
            case.id
        );
        assert_eq!(
            e.effective_has_keyword(own_tapped, Keyword::Reach),
            case.grants_reach,
            "{}: tapped creature reach keyword",
            case.id
        );
        assert!(
            !e.effective_has_keyword(opposing, Keyword::Reach),
            "{}: opponent lacks reach",
            case.id
        );
        assert_eq!(
            battlefield_token_oids(&e, 0, "food").len(),
            usize::from(case.creates_food),
            "{}: Food token creation",
            case.id
        );
        assert!(battlefield_token_oids(&e, 1, "food").is_empty());
        assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    }
}

#[test]
fn q201_toughness_anthems_cast_costs_and_underfunded_rejections() {
    for (index, case) in anthem_cases().iter().enumerate() {
        let mut rejected = fresh_engine(201_032_000 + index as u64);
        assert_cast_rejected(&mut rejected, case.id, underfunded(&case.payment), vec![]);

        let mut e = fresh_engine(201_032_500 + index as u64);
        cast_permanent(&mut e, case.id, case.payment);
        assert_eq!(pool_of(&e, 0), (0, 0, 0, 0, 0, 0));
    }
}

#[test]
fn q201_toughness_anthems_apply_dynamically_and_end_when_source_leaves() {
    for (index, case) in anthem_cases().iter().enumerate() {
        let mut e = fresh_engine(201_033_000 + index as u64);
        let source = cast_permanent(&mut e, case.id, case.payment);
        let late = inject_creature_with_stats(&mut e, 0, "savannah_lions", 2, 1);
        let expected = 1 + case.delta_toughness;
        assert_eq!(
            (e.effective_power(late), e.effective_toughness(late)),
            (Some(2), Some(expected)),
            "{}: later untapped entry receives the static bonus",
            case.id
        );
        if case.grants_reach {
            assert!(e.effective_has_keyword(late, Keyword::Reach));
        }
        move_to_graveyard(&mut e, 0, source);
        assert_eq!(
            (e.effective_power(late), e.effective_toughness(late)),
            (Some(2), Some(1)),
            "{}: bonus ends with the source",
            case.id
        );
        assert!(
            !e.effective_has_keyword(late, Keyword::Reach),
            "{}: granted reach ends with the source",
            case.id
        );
    }
}

#[test]
fn q201_toughness_anthems_fortifying_provisions_creates_food_and_honors_rulings() {
    let mut e = fresh_engine(201_034_001);
    let source = cast_permanent(&mut e, "fortifying_provisions", mana(1, 0, 0, 0, 0, 2));
    assert_eq!(e.state.objects[&source].zone, Zone::Battlefield);
    let foods = battlefield_token_oids(&e, 0, "food");
    assert_eq!(foods.len(), 1, "exactly one Food token is created");
    assert!(
        battlefield_token_oids(&e, 1, "food").is_empty(),
        "the opponent creates no Food token"
    );
    let food = foods[0];
    let food_def = registry::global()
        .get("food")
        .expect("registered Food token definition");
    assert_eq!(
        food_def.primary_face().types,
        ["Artifact", "Food"],
        "pinned 2024-11-08 ruling: Food is an artifact type and never a creature type"
    );
    assert_eq!(e.state.objects[&food].zone, Zone::Battlefield);
    assert_eq!(e.state.objects[&food].controller, pid(&e, 0));

    let food_actor = pid(&e, 0);
    give_mana(&mut e, food_actor, mana(0, 0, 0, 0, 0, 2));
    apply_ability(&mut e, food_actor, food, 0, vec![])
        .expect("activate the Food token's printed mana-value ability");
    assert!(
        !e.state.objects.contains_key(&food) && !e.state.players[0].battlefield.contains(&food),
        "sacrificing the Food removes the consumed token from the battlefield"
    );
    assert!(
        apply_ability(&mut e, food_actor, food, 0, vec![]).is_err(),
        "one Food cannot be used again for a second cost"
    );
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[0].life, 23, "the ability gains 3 life");
    assert_eq!(
        e.state.players[1].life, 20,
        "the opponent's life is unchanged"
    );
    assert!(battlefield_token_oids(&e, 0, "food").is_empty());
}
