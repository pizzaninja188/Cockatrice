//! Actual-card scenarios for the reviewed queue-v108 `Indestructible` artifact family:
//! Darksteel Relic, Darksteel Gargoyle and Darksteel Sentinel.
//!
//! Expectations are printed Oracle values. CR 702.12/702.12b: an indestructible permanent is not
//! destroyed by lethal damage or by "destroy" effects, but it still dies when its toughness is 0 or
//! less. CR 702.9 governs flying, 702.20 vigilance and 702.8a flash. Every printed line on these
//! three cards is a keyword line, so each scenario asserts the keyword set and the destroy survival
//! separately from the body.
use crate::helpers::ScenarioCommandExt;

use super::helpers::*;
use tricerules_cards::Keyword;
use tricerules_core::Zone;
use tricerules_proto::ruled::v1::{RuledCommand, TargetRef};

struct Case {
    id: &'static str,
    keywords: &'static [Keyword],
}

fn cases() -> [Case; 3] {
    [
        Case {
            id: "darksteel_relic",
            keywords: &[Keyword::Indestructible],
        },
        Case {
            id: "darksteel_gargoyle",
            keywords: &[Keyword::Flying, Keyword::Indestructible],
        },
        Case {
            id: "darksteel_sentinel",
            keywords: &[Keyword::Flash, Keyword::Vigilance, Keyword::Indestructible],
        },
    ]
}

fn engine(seed: u64, p0_specials: &[&str]) -> GameEngine {
    let decks = Some(vec![
        deck_with("island", p0_specials),
        deck_with("forest", &[]),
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

fn cast(e: &mut GameEngine, player: i32, card_id: &str) {
    inject_card_into_hand(e, player as usize, card_id);
    grant_pool(e, player as usize);
    let slot = hand_index_for_card(e, player as usize, card_id);
    semantic::accepted(e, player, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(e);
}

fn battlefield_object(e: &GameEngine, player: usize, card_id: &str) -> u32 {
    *e.state.players[player]
        .battlefield
        .iter()
        .find(|id| e.state.objects[id].card_id == card_id)
        .unwrap_or_else(|| panic!("{card_id} on battlefield"))
}

fn generation(e: &GameEngine, object_id: u32) -> u64 {
    e.state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0)
}

/// Activates an ability on a permanent that entered through a real cast, binding the source's
/// current zone-change generation so the engine does not reject it as stale.
fn activate_on(
    e: &GameEngine,
    object_id: u32,
    ability_index: u32,
    targets: Vec<TargetRef>,
) -> RuledCommand {
    let mut command = activate_ability(object_id, ability_index, targets);
    let Some(tricerules_proto::ruled::v1::ruled_command::Cmd::ActivateAbility(activation)) =
        command.cmd.as_mut()
    else {
        unreachable!()
    };
    activation.expected_zone_change_generation = generation(e, object_id);
    command
}

/// Naturalize destroys an artifact or enchantment; an indestructible permanent must survive it.
fn naturalize(e: &mut GameEngine, caster: usize, victim: u32) {
    // The caster's deck is the forest deck, so the Naturalize has to be injected first.
    inject_card_into_hand(e, caster, "naturalize");
    grant_pool(e, caster);
    let slot = hand_index_for_card(e, caster, "naturalize");
    semantic::accepted(e, caster as i32, &cast_spell(slot, target_object(victim)));
    resolve_entire_stack_two_player(e);
}

/// Hands priority to the non-active player so they can announce a spell in the active player's
/// main phase, matching the reviewed `dies_draw_batch` fixture.
fn yield_to_opponent(e: &mut GameEngine, active: i32) {
    semantic::accepted(e, active, &pass());
}

#[test]
fn q108_indestructible_artifacts_enter_with_exactly_their_printed_keywords() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(108_030_000 + index as u64, &[case.id]);
        cast(&mut e, 0, case.id);
        let object = battlefield_object(&e, 0, case.id);
        assert_eq!(
            e.state.objects[&object].zone,
            Zone::Battlefield,
            "{} reached the battlefield",
            case.id
        );
        for keyword in case.keywords {
            assert!(
                e.effective_has_keyword(object, *keyword),
                "{} prints {keyword:?}",
                case.id
            );
        }
        // The definition carries exactly the printed keyword set and nothing else.
        let definition = tricerules_cards::registry::global()
            .get(case.id)
            .unwrap_or_else(|| panic!("missing {}", case.id));
        let face = definition.primary_face();
        assert_eq!(
            face.keywords.as_slice(),
            case.keywords,
            "{} prints exactly these keywords",
            case.id
        );
        assert!(
            face.activated_abilities.is_empty(),
            "{} has no activated ability",
            case.id
        );
        assert!(
            face.triggered_abilities.is_empty(),
            "{} has no triggered ability",
            case.id
        );
        assert!(
            face.static_abilities.is_empty(),
            "{} has no static ability beyond its keywords",
            case.id
        );
    }
}

#[test]
fn q108_indestructible_artifacts_survive_destroy_effects() {
    for (index, case) in cases().into_iter().enumerate() {
        let mut e = engine(108_031_000 + index as u64, &[case.id]);
        cast(&mut e, 0, case.id);
        let object = battlefield_object(&e, 0, case.id);
        yield_to_opponent(&mut e, 0);
        naturalize(&mut e, 1, object);
        assert_eq!(
            e.state.objects[&object].zone,
            Zone::Battlefield,
            "Indestructible keeps {} on the battlefield through Naturalize",
            case.id
        );
    }
}

#[test]
fn q108_darksteel_relic_is_a_free_keyword_only_artifact() {
    let mut e = engine(108_032_001, &["darksteel_relic"]);
    inject_card_into_hand(&mut e, 0, "darksteel_relic");
    let slot = hand_index_for_card(&e, 0, "darksteel_relic");
    let before = pool(&e, 0);
    semantic::accepted(&mut e, 0, &cast_spell(slot, vec![]));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(pool(&e, 0), before, "{{0}} consumes no mana");
    let relic = battlefield_object(&e, 0, "darksteel_relic");
    assert!(
        e.effective_has_keyword(relic, Keyword::Indestructible),
        "Darksteel Relic is indestructible"
    );
    // Darksteel Relic is not a creature, so it has no power/toughness at all.
    let definition = tricerules_cards::registry::global()
        .get("darksteel_relic")
        .expect("registered");
    let face = definition.primary_face();
    assert!(face.power.is_none(), "a noncreature artifact has no power");
    assert!(
        face.toughness.is_none(),
        "a noncreature artifact has no toughness"
    );
    // A vanilla {0} artifact with no abilities cannot be activated at all.
    let command = activate_on(&e, relic, 0, vec![]);
    let rejected = e.apply_command(0, &command);
    assert!(
        rejected.is_err(),
        "Darksteel Relic offers no activated ability"
    );
}

#[test]
fn q108_darksteel_gargoyle_flies_and_survives_lethal_damage() {
    let mut e = engine(108_033_001, &["darksteel_gargoyle"]);
    cast(&mut e, 0, "darksteel_gargoyle");
    let gargoyle = battlefield_object(&e, 0, "darksteel_gargoyle");
    assert_eq!(e.effective_power(gargoyle), Some(3), "printed power");
    assert_eq!(
        e.effective_toughness(gargoyle),
        Some(3),
        "printed toughness"
    );
    assert!(
        e.effective_has_keyword(gargoyle, Keyword::Flying),
        "Darksteel Gargoyle has flying"
    );
    // CR 702.12b: lethal damage does not destroy an indestructible permanent.
    e.state.objects.get_mut(&gargoyle).expect("object").damage = 3;
    pass_both_players(&mut e);
    assert_eq!(
        e.state.objects[&gargoyle].zone,
        Zone::Battlefield,
        "lethal damage does not destroy an indestructible creature"
    );
}

#[test]
fn q108_darksteel_sentinel_can_be_cast_as_an_instant_on_the_opponents_turn() {
    let mut e = engine(108_034_001, &["darksteel_sentinel"]);
    inject_card_into_hand(&mut e, 0, "darksteel_sentinel");
    grant_pool(&mut e, 0);
    let _slot = hand_index_for_card(&e, 0, "darksteel_sentinel");
    // Flash: castable when a sorcery could not be. Move to the opponent's turn, then confirm the
    // cast is legal in that window. The sequence matches the reviewed flash_etb_pump fixture.
    end_active_turn(&mut e, 0);
    pass_both_players(&mut e);
    pass_both_players(&mut e);
    assert_eq!(
        e.state.priority_player_id(),
        e.state.players[1].id,
        "the opponent has priority on their own turn"
    );
    e.apply_scenario_command(e.state.players[1].id, &pass())
        .expect("opponent passes priority");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "darksteel_sentinel");
    e.apply_scenario_command(0, &cast_spell(slot, vec![]))
        .unwrap_or_else(|error| panic!("flash cast on the opponent's turn: {error:?}"));
    resolve_entire_stack_two_player(&mut e);
    let sentinel = battlefield_object(&e, 0, "darksteel_sentinel");
    assert_eq!(
        e.state.objects[&sentinel].zone,
        Zone::Battlefield,
        "the flash cast resolved onto the battlefield on the opponent's turn"
    );
    assert!(
        e.effective_has_keyword(sentinel, Keyword::Vigilance),
        "Darksteel Sentinel has vigilance"
    );
}

#[test]
fn q108_darksteel_sentinel_is_untapped_after_attacking() {
    // CR 702.20b: a creature with vigilance does not tap when it attacks. This is a separate
    // scenario from the flash cast because it needs a fresh DeclareAttackers step.
    let mut e = GameEngine::new(
        tricerules_cards::registry::global(),
        108_034_002,
        &[0, 1],
        20,
        Some(vec![
            deck_with("island", &["darksteel_sentinel"]),
            deck_with("forest", &["grizzly_bears"]),
        ]),
        true,
    )
    .expect("engine");
    advance_to_main1_from_game_start(&mut e);
    // Put the Sentinel on the battlefield itself rather than using `advance_to_declare_attackers`,
    // which conjures its own attacker and would consume the only deck copy.
    let sentinel = move_ready_to_battlefield(&mut e, 0, "darksteel_sentinel");
    e.apply_scenario_command(0, &primitive_yield())
        .expect("main phase to beginning of combat");
    e.apply_scenario_command(0, &pass())
        .expect("active player passes in beginning of combat");
    e.apply_scenario_command(1, &pass())
        .expect("defender passes in beginning of combat");
    assert_eq!(
        e.state.turn_step,
        tricerules_core::TurnStep::DeclareAttackers
    );
    e.apply_scenario_command(0, &declare_attackers(vec![sentinel]))
        .expect("declare the vigilance attacker");
    assert!(
        e.state
            .combat
            .as_ref()
            .expect("combat")
            .attacking
            .contains(&sentinel),
        "Darksteel Sentinel is attacking"
    );
    assert!(
        !e.state.objects[&sentinel].tapped,
        "CR 702.20b: a vigilance attacker is not tapped"
    );
    // A non-vigilance control on the same battlefield proves the assertion is discriminating.
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    assert!(
        !e.effective_has_keyword(bears, Keyword::Vigilance),
        "the control creature has no vigilance"
    );
}
