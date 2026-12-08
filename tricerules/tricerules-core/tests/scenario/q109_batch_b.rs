//! Actual-card scenarios for the reviewed queue-v109 `single ETB create-token` family:
//! Wakandan Shield Guard, Attended Knight, Voice of the Provinces, Aspiring Aeronaut and
//! Broodmate Dragon.
//!
//! Expectations are printed Oracle values. CR 603.6a puts the enters-the-battlefield trigger on the
//! stack after the permanent is on the battlefield; CR 111.1 makes the token a separate object; CR
//! 608.2c has the controller follow the instruction. The created tokens are the registered
//! `soldier_w_1_1`, `human_w_1_1`, `thopter_c_1_1_flying` and `dragon_r_4_4_flying` definitions, so
//! each scenario asserts the token's own name, types, color and power/toughness rather than only the
//! count.
use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;

struct Case {
    id: &'static str,
    mana: ManaGift,
    power: u32,
    toughness: u32,
    keywords: &'static [Keyword],
    token_card: &'static str,
    token_name: &'static str,
    token_types: &'static [&'static str],
    token_color: Option<tricerules_cards::Color>,
    token_power: u32,
    token_toughness: u32,
    token_keywords: &'static [Keyword],
}

const fn gift(w: u32, u: u32, b: u32, r: u32, g: u32, c: u32) -> ManaGift {
    ManaGift { w, u, b, r, g, c }
}

fn cases() -> [Case; 5] {
    [
        Case {
            id: "wakandan_shield_guard",
            mana: gift(1, 0, 0, 0, 0, 1),
            power: 1,
            toughness: 1,
            keywords: &[],
            token_card: "soldier_w_1_1",
            token_name: "Soldier",
            token_types: &["Creature", "Soldier"],
            token_color: Some(tricerules_cards::Color::White),
            token_power: 1,
            token_toughness: 1,
            token_keywords: &[],
        },
        Case {
            id: "attended_knight",
            mana: gift(1, 0, 0, 0, 0, 2),
            power: 2,
            toughness: 2,
            keywords: &[Keyword::FirstStrike],
            token_card: "soldier_w_1_1",
            token_name: "Soldier",
            token_types: &["Creature", "Soldier"],
            token_color: Some(tricerules_cards::Color::White),
            token_power: 1,
            token_toughness: 1,
            token_keywords: &[],
        },
        Case {
            id: "voice_of_the_provinces",
            mana: gift(2, 0, 0, 0, 0, 4),
            power: 3,
            toughness: 3,
            keywords: &[Keyword::Flying],
            token_card: "human_w_1_1",
            token_name: "Human",
            token_types: &["Creature", "Human"],
            token_color: Some(tricerules_cards::Color::White),
            token_power: 1,
            token_toughness: 1,
            token_keywords: &[],
        },
        Case {
            id: "aspiring_aeronaut",
            mana: gift(0, 1, 0, 0, 0, 3),
            power: 1,
            toughness: 2,
            keywords: &[Keyword::Flying],
            token_card: "thopter_c_1_1_flying",
            token_name: "Thopter",
            token_types: &["Artifact", "Creature", "Thopter"],
            token_color: None,
            token_power: 1,
            token_toughness: 1,
            token_keywords: &[Keyword::Flying],
        },
        Case {
            id: "broodmate_dragon",
            mana: gift(0, 0, 1, 1, 1, 3),
            power: 4,
            toughness: 4,
            keywords: &[Keyword::Flying],
            token_card: "dragon_r_4_4_flying",
            token_name: "Dragon",
            token_types: &["Creature", "Dragon"],
            token_color: Some(tricerules_cards::Color::Red),
            token_power: 4,
            token_toughness: 4,
            token_keywords: &[Keyword::Flying],
        },
    ]
}

fn engine(seed: u64) -> GameEngine {
    engine_with(seed, &[])
}

fn engine_with(seed: u64, p0_specials: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("plains", p0_specials),
        deck_with("island", &[]),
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

fn battlefield_card_ids(e: &GameEngine, player: usize) -> Vec<String> {
    e.state.players[player]
        .battlefield
        .iter()
        .map(|oid| e.state.objects[oid].card_id.clone())
        .collect()
}

#[test]
fn q109_etb_token_riders_cast_with_exact_printed_characteristics() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(109_020_000 + index as u64);
        let slot = inject_card_into_hand(&mut e, 0, case.id);
        let hand_slot = hand_index_for_card(&e, 0, case.id);
        let before = pool(&e, 0);
        semantic::accepted(&mut e, 0, &cast_spell(hand_slot, vec![]));
        let after = pool(&e, 0);
        assert_eq!(
            (
                before.0 - after.0,
                before.1 - after.1,
                before.2 - after.2,
                before.3 - after.3,
                before.4 - after.4,
                before.5 - after.5,
            ),
            (
                case.mana.w,
                case.mana.u,
                case.mana.b,
                case.mana.r,
                case.mana.g,
                case.mana.c
            ),
            "{}: the printed cost is debited exactly",
            case.id
        );
        resolve_entire_stack_two_player(&mut e);
        assert_eq!(
            e.state.objects[&slot].zone,
            Zone::Battlefield,
            "{}",
            case.id
        );
        assert_eq!(
            e.effective_power(slot),
            Some(case.power),
            "{}: printed power",
            case.id
        );
        assert_eq!(
            e.effective_toughness(slot),
            Some(case.toughness),
            "{}: printed toughness",
            case.id
        );
        assert_eq!(
            e.characteristics(slot).expect("characteristics").keywords,
            case.keywords,
            "{}: printed keyword set",
            case.id
        );
    }
}

#[test]
fn q109_etb_token_riders_create_exactly_one_printed_token() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(109_021_000 + index as u64);
        let before = battlefield_card_ids(&e, 0);
        inject_card_into_hand(&mut e, 0, case.id);
        let hand_slot = hand_index_for_card(&e, 0, case.id);
        semantic::accepted(&mut e, 0, &cast_spell(hand_slot, vec![]));
        resolve_entire_stack_two_player(&mut e);

        let after = battlefield_card_ids(&e, 0);
        assert_eq!(
            after.len(),
            before.len() + 2,
            "{}: the cast permanent and exactly one token arrive",
            case.id
        );
        let tokens: Vec<u32> = e.state.players[0]
            .battlefield
            .iter()
            .copied()
            .filter(|oid| e.state.objects[oid].card_id == case.token_card)
            .collect();
        assert_eq!(
            tokens.len(),
            1,
            "{}: exactly one {} token is created",
            case.id,
            case.token_name
        );
        let token = tokens[0];
        let token_characteristics = e.characteristics(token).expect("token characteristics");
        assert_eq!(
            token_characteristics.names,
            [case.token_name],
            "{}: token printed name",
            case.id
        );
        assert_eq!(
            token_characteristics.types, case.token_types,
            "{}: token printed types",
            case.id
        );
        assert_eq!(
            token_characteristics.colors,
            case.token_color.into_iter().collect::<Vec<_>>(),
            "{}: token printed color (None means colorless)",
            case.id
        );
        assert_eq!(
            token_characteristics.power,
            Some(case.token_power),
            "{}: token printed power",
            case.id
        );
        assert_eq!(
            token_characteristics.toughness,
            Some(case.token_toughness),
            "{}: token printed toughness",
            case.id
        );
        assert_eq!(
            token_characteristics.keywords, case.token_keywords,
            "{}: token printed keyword set",
            case.id
        );
    }
}

#[test]
fn q109_etb_token_riders_trigger_once_per_entry_and_not_on_a_nonentry_zone_change() {
    // A second copy of the same card must create a second token, so the trigger cannot be a
    // one-shot global flag. A card that is destroyed produces no token, so the trigger cannot fire
    // on leaving the battlefield either.
    let mut e = engine_with(
        109_022_000,
        &["wakandan_shield_guard", "wakandan_shield_guard"],
    );
    for _ in 0..2 {
        ensure_card_in_hand(&mut e, 0, "wakandan_shield_guard");
        let slot = hand_index_for_card(&e, 0, "wakandan_shield_guard");
        semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
        resolve_entire_stack_two_player(&mut e);
    }
    let tokens = e.state.players[0]
        .battlefield
        .iter()
        .filter(|oid| e.state.objects[oid].card_id == "soldier_w_1_1")
        .count();
    assert_eq!(tokens, 2, "each entry creates its own token");

    let guard = battlefield_object_for_card(&e, 0, "wakandan_shield_guard");
    inject_card_into_hand(&mut e, 1, "murder");
    give_mana(&mut e, 1, gift(0, 0, 2, 0, 0, 1));
    // The active player holds priority after the second resolution; pass it so the defending
    // player may announce the removal spell during the same main phase.
    semantic::accepted(&mut e, 0, &pass());
    let slot = hand_index_for_card(&e, 1, "murder");
    semantic::accepted(&mut e, 1, &cast_spell(slot, target_object(guard)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        e.state.objects[&guard].zone,
        Zone::Graveyard,
        "the guard is destroyed"
    );
    let tokens_after = e.state.players[0]
        .battlefield
        .iter()
        .filter(|oid| e.state.objects[oid].card_id == "soldier_w_1_1")
        .count();
    assert_eq!(
        tokens_after, 2,
        "leaving the battlefield creates no further token"
    );
}

#[test]
fn q109_etb_token_riders_are_the_controllers_tokens() {
    // The controller of the entering creature owns and controls the token (CR 110.2a/111.2).
    let mut e = engine(109_023_000);
    inject_card_into_hand(&mut e, 0, "wakandan_shield_guard");
    let slot = hand_index_for_card(&e, 0, "wakandan_shield_guard");
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    let token = e.state.players[0]
        .battlefield
        .iter()
        .copied()
        .find(|oid| e.state.objects[oid].card_id == "soldier_w_1_1")
        .expect("the Soldier token");
    assert_eq!(
        e.state.objects[&token].owner, e.state.players[0].id,
        "the token's owner is the entering creature's controller"
    );
    assert_eq!(
        e.state.objects[&token].controller, e.state.players[0].id,
        "the token's controller is the entering creature's controller"
    );
    assert!(
        !e.state.players[1]
            .battlefield
            .iter()
            .any(|oid| e.state.objects[oid].card_id == "soldier_w_1_1"),
        "no token reaches the opponent's battlefield"
    );
}
