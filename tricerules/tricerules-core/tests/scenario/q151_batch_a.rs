//! Actual-card scenarios for the queue-v151 flash-Equipment cohort.
//!
//! Twin Blades, Bladed Battle-Fan, Stolen Stark Tech, Celestial Armor and Silver Shroud Costume
//! share the printed Flash + entry-attach + until-end-of-turn keyword grant + attached modifier +
//! Equip shape. Expectations are printed Oracle values.
//!
//! CR 301.5/702.6 (Equipment and equip), 603.6a (entry trigger), 701.3 (attach), 611.2a-b/514.2
//! (until-end-of-turn grants), 613.1f (keyword grants), 613.4c (attached P/T), 702.8a (flash),
//! 702.4 (double strike), 702.12 (indestructible), 702.16 (shroud), 702.18 (hexproof) and 509.1b
//! (the attached creature cannot be blocked). Celestial Armor (2024-11-08), Bladed Battle-Fan
//! (2023-04-14) and Silver Shroud Costume (2024-03-08) have pinned rulings; the tests exercise the
//! printed grant, unattach and blocking behavior, while the after-blocks rulings rely on the shared
//! attach and combat path.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::ruled_command::Cmd;
use tricerules_proto::ruled::v1::{BlockPair, ChooseTriggerTarget, RuledCommand};

struct EquipmentCase {
    id: &'static str,
    mana: ManaGift,
    equip: ManaGift,
    power: u32,
    toughness: u32,
    static_keywords: &'static [Keyword],
    grant_keywords: &'static [Keyword],
}

const fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn equipment_cases() -> [EquipmentCase; 5] {
    [
        EquipmentCase {
            id: "twin_blades",
            mana: gift(0, 0, 0, 1, 0, 2),
            equip: gift(0, 0, 0, 0, 0, 2),
            power: 1,
            toughness: 1,
            static_keywords: &[],
            grant_keywords: &[Keyword::DoubleStrike],
        },
        EquipmentCase {
            id: "bladed_battle-fan",
            mana: gift(0, 0, 1, 0, 0, 1),
            equip: gift(0, 0, 0, 0, 0, 1),
            power: 1,
            toughness: 0,
            static_keywords: &[],
            grant_keywords: &[Keyword::Indestructible],
        },
        EquipmentCase {
            id: "stolen_stark_tech",
            mana: gift(0, 0, 1, 0, 0, 1),
            equip: gift(0, 0, 0, 0, 0, 1),
            power: 1,
            toughness: 0,
            static_keywords: &[],
            grant_keywords: &[Keyword::Indestructible],
        },
        EquipmentCase {
            id: "celestial_armor",
            mana: gift(1, 0, 0, 0, 0, 2),
            equip: gift(1, 0, 0, 0, 0, 3),
            power: 2,
            toughness: 0,
            static_keywords: &[Keyword::Flying],
            grant_keywords: &[Keyword::Hexproof, Keyword::Indestructible],
        },
        EquipmentCase {
            id: "silver_shroud_costume",
            mana: gift(0, 0, 0, 0, 0, 2),
            equip: gift(0, 0, 0, 0, 0, 3),
            power: 0,
            toughness: 0,
            static_keywords: &[],
            grant_keywords: &[Keyword::Shroud],
        },
    ]
}

fn case(id: &str) -> EquipmentCase {
    equipment_cases()
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("{id}: case"))
}

fn choose_trigger_target(object_id: u32) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(object_id),
        })),
    }
}

fn equipment_engine(seed: u64, card: &str) -> GameEngine {
    let decks = Some(vec![deck_with("plains", &[card]), deck_with("island", &[])]);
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

fn cast_and_attach(e: &mut GameEngine, case: &EquipmentCase, creature: u32) -> u32 {
    inject_card_into_hand(e, 0, case.id);
    give_mana(e, 0, case.mana);
    let slot = hand_index_for_card(e, 0, case.id);
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .expect("cast the Equipment");
    pass_both_players(e);
    e.apply_scenario_command(0, &choose_trigger_target(creature))
        .expect("choose the entry attachment target");
    pass_both_players(e);
    battlefield_object_for_card(e, 0, case.id)
}

fn move_battlefield_object_to_graveyard(e: &mut GameEngine, player: usize, object_id: u32) {
    e.state.players[player]
        .battlefield
        .retain(|candidate| *candidate != object_id);
    e.state.players[player].graveyard.push(object_id);
    e.state.objects.get_mut(&object_id).expect("object").zone = Zone::Graveyard;
    *e.state.zone_change_generation.entry(object_id).or_default() += 1;
}

fn assert_granted_keywords(e: &GameEngine, object: u32, case: &EquipmentCase) {
    for keyword in case.grant_keywords {
        assert!(
            e.effective_has_keyword(object, *keyword),
            "{}: {keyword:?} is granted until end of turn",
            case.id
        );
    }
}

fn assert_static_keywords(e: &GameEngine, object: u32, case: &EquipmentCase, expected: bool) {
    for keyword in case.static_keywords {
        assert_eq!(
            e.effective_has_keyword(object, *keyword),
            expected,
            "{}: {keyword:?}",
            case.id
        );
    }
}

#[test]
fn q151_flash_equipment_canary_simplest_bladed_battle_fan_attaches_and_grants_indestructible() {
    let case = case("bladed_battle-fan");
    let mut e = equipment_engine(151_010_001, case.id);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let equipment = cast_and_attach(&mut e, &case, creature);

    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(AttachmentRecipient::Object(creature)),
        "the entry trigger attaches to the chosen creature"
    );
    assert_eq!(e.effective_power(creature), Some(3), "+1/+0");
    assert_eq!(e.effective_toughness(creature), Some(2), "+1/+0");
    assert_granted_keywords(&e, creature, &case);
    assert_eq!(e.state.players[0].mana_pool.unrestricted().colorless, 0);
    assert_eq!(e.state.objects[&equipment].zone, Zone::Battlefield);
}

#[test]
fn q151_flash_equipment_canary_hardest_celestial_armor_grants_two_keywords_and_flying() {
    let case = case("celestial_armor");
    let mut e = equipment_engine(151_010_002, case.id);
    let creature = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let equipment = cast_and_attach(&mut e, &case, creature);

    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(AttachmentRecipient::Object(creature))
    );
    assert_eq!(e.effective_power(creature), Some(4), "+2/+0");
    assert_eq!(e.effective_toughness(creature), Some(2), "+2/+0");
    assert_static_keywords(&e, creature, &case, true);
    assert_granted_keywords(&e, creature, &case);
    assert!(
        !e.effective_has_keyword(creature, Keyword::FirstStrike),
        "the grant is exactly hexproof and indestructible"
    );

    inject_card_into_hand(&mut e, 1, "lightning_bolt");
    give_mana(&mut e, 1, gift(0, 0, 0, 1, 0, 0));
    let slot = hand_index_for_card(&e, 1, "lightning_bolt");
    e.apply_scenario_command(0, &pass())
        .expect("pass priority to the opponent");
    assert!(
        e.apply_scenario_command(1, &cast_spell(slot, target_object(creature)))
            .is_err(),
        "hexproof rejects an opponent's targeted spell while the grant is active"
    );
    assert!(e.state.stack.is_empty());
    assert_eq!(e.state.objects[&creature].zone, Zone::Battlefield);
}

#[test]
fn q151_flash_equipment_cards_attach_with_the_exact_printed_modifier_and_grants() {
    for (index, case) in equipment_cases().iter().enumerate() {
        let mut e = equipment_engine(151_011_000 + index as u64, case.id);
        let first = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let equipment = cast_and_attach(&mut e, case, first);
        assert_eq!(
            e.state.objects[&equipment].attached_to,
            Some(AttachmentRecipient::Object(first)),
            "{}",
            case.id
        );
        assert_eq!(
            e.effective_power(first),
            Some(2 + case.power),
            "{}",
            case.id
        );
        assert_eq!(
            e.effective_toughness(first),
            Some(2 + case.toughness),
            "{}",
            case.id
        );
        assert_static_keywords(&e, first, case, true);
        assert_granted_keywords(&e, first, case);

        let second = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        give_mana(&mut e, 0, case.equip);
        apply_ability(&mut e, 0, equipment, 0, target_object(second))
            .expect("move the Equipment with its printed Equip ability");
        pass_both_players(&mut e);
        assert_eq!(
            e.state.objects[&equipment].attached_to,
            Some(AttachmentRecipient::Object(second)),
            "{}",
            case.id
        );
        assert_eq!(e.effective_power(first), Some(2), "{}", case.id);
        assert_eq!(e.effective_toughness(first), Some(2), "{}", case.id);
        assert_static_keywords(&e, first, case, false);
        assert_eq!(
            e.effective_power(second),
            Some(2 + case.power),
            "{}",
            case.id
        );
        assert_eq!(
            e.effective_toughness(second),
            Some(2 + case.toughness),
            "{}",
            case.id
        );
        assert_static_keywords(&e, second, case, true);
        assert_granted_keywords(&e, first, case);
    }
}

#[test]
fn q151_flash_equipment_cards_reject_an_opponents_creature_as_an_equip_target() {
    for (index, case) in equipment_cases().iter().enumerate() {
        let mut e = equipment_engine(151_012_000 + index as u64, case.id);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let equipment = cast_and_attach(&mut e, case, own);
        let opponent = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
        give_mana(&mut e, 0, case.equip);
        let before = e.state.players[0].mana_pool.unrestricted().colorless;
        assert!(
            apply_ability(&mut e, 0, equipment, 0, target_object(opponent)).is_err(),
            "{}: an opponent's creature is not a legal equip target",
            case.id
        );
        assert_eq!(
            e.state.objects[&equipment].attached_to,
            Some(AttachmentRecipient::Object(own)),
            "{}",
            case.id
        );
        assert_eq!(
            e.state.players[0].mana_pool.unrestricted().colorless,
            before,
            "{}: the rejected activation spends no mana",
            case.id
        );
    }
}

#[test]
fn q151_flash_equipment_cards_fizzle_entry_attach_when_the_target_leaves() {
    for (index, case) in equipment_cases().iter().enumerate() {
        let mut e = equipment_engine(151_013_000 + index as u64, case.id);
        let target = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        let bystander = inject_creature_on_battlefield(&mut e, 0, "savannah_lions");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.mana);
        let slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast the Equipment");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &choose_trigger_target(target))
            .expect("choose the entry attachment target");
        e.state
            .objects
            .get_mut(&bystander)
            .expect("bystander")
            .tapped = true;
        move_battlefield_object_to_graveyard(&mut e, 0, target);
        pass_both_players(&mut e);
        let equipment = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            e.state.objects[&equipment].attached_to, None,
            "{}: a stale entry target leaves the Equipment unattached",
            case.id
        );
        assert_eq!(e.state.objects[&equipment].zone, Zone::Battlefield);
        assert!(
            e.state.objects[&bystander].tapped,
            "{}: the fizzled trigger grants nothing to another creature",
            case.id
        );
    }
}

#[test]
fn q151_flash_equipment_cards_flash_on_an_opponents_turn() {
    for (index, case) in equipment_cases().iter().enumerate() {
        let mut e = equipment_engine(151_014_000 + index as u64, case.id);
        let own = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
        end_active_turn(&mut e, 0);
        assert_eq!(e.state.active_player_id(), 1, "{}", case.id);
        e.apply_scenario_command(1, &pass())
            .expect("opponent passes in upkeep");
        inject_card_into_hand(&mut e, 0, case.id);
        give_mana(&mut e, 0, case.mana);
        let slot = hand_index_for_card(&e, 0, case.id);
        e.apply_scenario_command(0, &cast_spell(slot, vec![]))
            .expect("cast the flash Equipment on the opponent's turn");
        pass_both_players(&mut e);
        e.apply_scenario_command(0, &choose_trigger_target(own))
            .expect("choose the entry attachment target");
        pass_both_players(&mut e);
        let equipment = battlefield_object_for_card(&e, 0, case.id);
        assert_eq!(
            e.state.objects[&equipment].attached_to,
            Some(AttachmentRecipient::Object(own)),
            "{}",
            case.id
        );
    }
}

#[test]
fn q151_silver_shroud_costume_attached_creature_cannot_be_blocked() {
    let case = case("silver_shroud_costume");
    let mut e = equipment_engine(151_015_000, case.id);
    let attacker = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let blocker = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let equipment = cast_and_attach(&mut e, &case, attacker);
    assert_eq!(
        e.state.objects[&equipment].attached_to,
        Some(AttachmentRecipient::Object(attacker))
    );
    e.state
        .objects
        .get_mut(&attacker)
        .expect("attacker")
        .summoning_sick = false;
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main1 to beginning of combat");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &declare_attackers(vec![attacker]))
        .expect("declare the equipped attacker");
    pass_both_players(&mut e);
    assert!(
        !e.initial_response_batch().legal_by_player[&1]
            .legal_block_pairs
            .iter()
            .any(|pair| pair.attacker_id == attacker && pair.blocker_id == blocker),
        "the attached creature is never offered as blockable"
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
        "the engine rejects a declared block against the attached creature"
    );
}
