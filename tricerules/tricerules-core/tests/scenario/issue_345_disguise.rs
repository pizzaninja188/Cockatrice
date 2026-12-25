//! Issue #345: Disguise (CR 702.168) and the face-down spells and permanents it makes (CR 708).
//!
//! A disguise card is cast face down from hand for {3} as a colorless, nameless 2/2 with ward {2}
//! and mana value 0 (CR 702.168a, 708.4); the spell's identity is concealed on the stack, and its
//! own enters abilities and replacements do not apply because the permanent enters face down. Any
//! time its controller has priority it can be turned face up for the disguise cost as a special
//! action (CR 702.168c, 116.2b), which fires "when this is turned face up" (CR 708.8) but no enters
//! ability. Expected bodies are printed Oracle values from the 2024-02-02 rulings.

use crate::helpers::ScenarioCommandExt;
use crate::helpers::*;
use tricerules_cards::primitives::{ContinuousEffectKind, EffectDuration};
use tricerules_core::state::{AffectedScope, ContinuousEffect};
use tricerules_core::{GameEngine, Zone};
use tricerules_proto::ruled::v1::{FaceUpProcedure, HandActionKind};

fn engine(seed: u64) -> GameEngine {
    engine_at_main1(
        seed,
        Some([deck_with("mountain", &[]), deck_with("swamp", &[])]),
    )
}

fn disguise_cast(hand_index: usize) -> RuledCommand {
    RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Disguise as i32,
            source: Some(hand_cast_source(hand_index)),
            ..Default::default()
        })),
    }
}

/// Cast `card_id` face down from player 0's hand and return (object id, cast batch).
fn cast_face_down(e: &mut GameEngine, card_id: &str) -> (u32, RuledEventBatch) {
    let object_id = inject_card_into_hand(e, 0, card_id);
    give_mana(
        e,
        0,
        ManaGift {
            c: 3,
            ..Default::default()
        },
    );
    let slot = hand_index_for_card(e, 0, card_id);
    let batch = e
        .apply_scenario_command(0, &disguise_cast(slot))
        .unwrap_or_else(|error| panic!("cast {card_id} face down: {error}"));
    (object_id, batch)
}

/// Cast `card_id` face down and resolve it onto the battlefield.
fn face_down_creature(e: &mut GameEngine, card_id: &str) -> u32 {
    let (object_id, _) = cast_face_down(e, card_id);
    resolve_entire_stack_two_player(e);
    assert_eq!(e.state.objects[&object_id].zone, Zone::Battlefield);
    object_id
}

fn face_up_actions(e: &mut GameEngine, object_id: u32) -> Vec<(i32, String)> {
    let legal = e.initial_response_batch();
    legal.legal_by_player[&0]
        .permanent_actions
        .iter()
        .filter(|action| {
            action.object_id == object_id && action.kind == PermanentActionKind::TurnFaceUp as i32
        })
        .map(|action| (action.face_up_procedure, action.mana_cost.clone()))
        .collect()
}

/// Turn `object_id` face up with `procedure`, paying exactly the mana given for it.
fn turn_face_up(
    e: &mut GameEngine,
    object_id: u32,
    procedure: FaceUpProcedure,
    mana: ManaGift,
) -> Result<RuledEventBatch, tricerules_core::EngineError> {
    let payment = tricerules_proto::ruled::v1::PaymentMana {
        w: mana.w,
        u: mana.u,
        b: mana.b,
        r: mana.r,
        g: mana.g,
        c: mana.c,
    };
    give_mana(e, 0, mana);
    let generation = e
        .state
        .zone_change_generation
        .get(&object_id)
        .copied()
        .unwrap_or(0);
    let mut action = ExecutePermanentAction {
        kind: PermanentActionKind::TurnFaceUp as i32,
        object_id,
        expected_zone_change_generation: generation,
        face_up_procedure: procedure as i32,
        ..Default::default()
    };
    preview_permanent_action_payment(e, 0, &mut action);
    if let Some(selection) = action.payment.as_mut() {
        selection.mana = Some(payment);
    }
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ExecutePermanentAction(action)),
        },
    )
}

fn assert_face_down_body(e: &GameEngine, object_id: u32) {
    let characteristics = e.characteristics(object_id).expect("characteristics");
    assert!(
        characteristics.names.is_empty(),
        "face-down objects have no name"
    );
    assert!(
        characteristics.colors.is_empty(),
        "face-down objects are colorless"
    );
    assert_eq!(characteristics.types, vec!["Creature".to_string()]);
    assert_eq!(characteristics.mana_value, 0);
    assert_eq!(
        (characteristics.power, characteristics.toughness),
        (Some(2), Some(2))
    );
}

#[test]
fn issue_345_disguise_cards_offer_a_face_down_cast_for_three_from_hand() {
    let mut e = engine(345_001);
    inject_card_into_hand(&mut e, 0, "dog_walker");
    inject_card_into_hand(&mut e, 0, "grizzly_bears");
    let legal = e.initial_response_batch();
    let actions = &legal.legal_by_player[&0].hand_actions;
    let disguise: Vec<_> = actions
        .iter()
        .filter(|action| action.cast_method == CastMethod::Disguise as i32)
        .collect();
    assert_eq!(
        disguise.len(),
        1,
        "only the disguise card offers a face-down cast"
    );
    assert_eq!(disguise[0].kind, HandActionKind::HandActionCastSpell as i32);
    assert_eq!(disguise[0].card_name, "Dog Walker");
    assert_eq!(disguise[0].cost, "{3}");
    assert!(!disguise[0].needs_target);
}

#[test]
fn issue_345_face_down_spell_is_a_concealed_colorless_two_two_and_costs_three() {
    let mut e = engine(345_002);
    let (spell, batch) = cast_face_down(&mut e, "riftburst_hellion");
    assert_eq!(
        e.state.players[0].mana_pool.unrestricted().total(),
        0,
        "{{3}} was paid"
    );
    let pushed = batch
        .events
        .iter()
        .find_map(|event| match &event.ev {
            Some(Ev::StackPushed(pushed)) if pushed.object_id == spell => Some(pushed.clone()),
            _ => None,
        })
        .expect("StackPushed for the face-down spell");
    assert!(pushed.face_down);
    assert!(
        pushed.card_id.is_empty(),
        "the card's identity is concealed"
    );
    assert!(pushed.card_display_name.is_empty());
    assert!(!pushed.description.contains("Riftburst"));
    assert!(batch.events.iter().all(|event| {
        !format!("{:?}", event.ev).contains("Riftburst")
            && !format!("{:?}", event.ev).contains("riftburst")
    }));
    assert!(e.state.objects[&spell].face_down);
    assert_face_down_body(&e, spell);

    let resolved = pass_both_players_with_batch(&mut e);
    assert!(
        resolved
            .events
            .iter()
            .filter_map(|event| match &event.ev {
                // Face-down battlefield identities are redacted per participant by the relay.
                Some(Ev::ZoneView(_)) => None,
                other => Some(format!("{other:?}").to_lowercase()),
            })
            .all(|text| !text.contains("riftburst")),
        "resolving the face-down spell does not reveal it: {:?}",
        resolved
            .events
            .iter()
            .filter(|event| format!("{:?}", event.ev)
                .to_lowercase()
                .contains("riftburst"))
            .collect::<Vec<_>>()
    );
    let object = &e.state.objects[&spell];
    assert_eq!(object.zone, Zone::Battlefield);
    assert!(
        object.face_down,
        "the spell becomes a face-down permanent (CR 708.4)"
    );
    assert_face_down_body(&e, spell);
    assert!(
        !e.characteristics(spell)
            .unwrap()
            .has_keyword(tricerules_cards::primitives::Keyword::Reach),
        "the hidden card's keywords do not apply"
    );
}

#[test]
fn issue_345_face_down_permanent_skips_enters_abilities_and_enters_tapped() {
    let mut e = engine(345_003);
    let moroii = face_down_creature(&mut e, "nightdrinker_moroii");
    assert_eq!(
        e.state.players[0].life, 20,
        "no enters trigger while face down"
    );
    let assailant = face_down_creature(&mut e, "alley_assailant");
    assert!(
        !e.state.objects[&assailant].tapped,
        "the enters-tapped replacement is a face-up ability"
    );

    turn_face_up(
        &mut e,
        moroii,
        FaceUpProcedure::Disguise,
        ManaGift {
            b: 2,
            ..Default::default()
        },
    )
    .expect("turn Moroii face up for {B}{B}");
    resolve_entire_stack_two_player(&mut e);
    assert!(!e.state.objects[&moroii].face_down);
    assert_eq!(
        (e.effective_power(moroii), e.effective_toughness(moroii)),
        (Some(4), Some(2))
    );
    assert_eq!(
        e.state.players[0].life, 20,
        "turning face up is not entering"
    );
}

#[test]
fn issue_345_disguise_offers_only_the_disguise_procedure_and_fires_turned_face_up() {
    let mut e = engine(345_004);
    let walker = face_down_creature(&mut e, "dog_walker");
    assert_eq!(
        face_up_actions(&mut e, walker),
        vec![(FaceUpProcedure::Disguise as i32, "{R/W}{R/W}".to_string())],
        "a disguised permanent has no manifest mana-cost procedure"
    );
    {
        let object = e.state.objects.get_mut(&walker).unwrap();
        object.tapped = true;
    }
    let mana_cost = turn_face_up(
        &mut e,
        walker,
        FaceUpProcedure::ManaCost,
        ManaGift {
            r: 1,
            w: 1,
            ..Default::default()
        },
    );
    assert!(
        mana_cost.is_err(),
        "the mana-cost procedure is not available"
    );
    assert!(e.state.objects[&walker].face_down);

    let batch = turn_face_up(
        &mut e,
        walker,
        FaceUpProcedure::Disguise,
        ManaGift {
            r: 1,
            w: 1,
            ..Default::default()
        },
    )
    .expect("turn Dog Walker face up for {R/W}{R/W}");
    assert!(batch.events.iter().any(|event| matches!(&event.ev,
        Some(Ev::FaceChanged(changed)) if changed.object_id == walker && !changed.face_down)));
    let object = &e.state.objects[&walker];
    assert!(!object.face_down);
    assert!(object.tapped, "turning face up keeps the tapped state");
    assert_eq!(e.state.stack.len(), 1, "the turned-face-up trigger");

    resolve_entire_stack_two_player(&mut e);
    let dogs: Vec<_> = e
        .state
        .objects
        .values()
        .filter(|object| object.card_id == "dog_w_1_1" && object.zone == Zone::Battlefield)
        .collect();
    assert_eq!(dogs.len(), 2);
    assert!(dogs.iter().all(|dog| dog.tapped && dog.controller == 0));
    assert_eq!(
        (e.effective_power(walker), e.effective_toughness(walker)),
        (Some(3), Some(1))
    );
}

#[test]
fn issue_345_alley_assailant_drains_the_opponent_when_turned_face_up() {
    let mut e = engine(345_005);
    let assailant = face_down_creature(&mut e, "alley_assailant");
    turn_face_up(
        &mut e,
        assailant,
        FaceUpProcedure::Disguise,
        ManaGift {
            b: 2,
            c: 4,
            ..Default::default()
        },
    )
    .expect("turn Alley Assailant face up");
    if e.state.pending_triggers.front().is_some() {
        e.apply_scenario_command(
            0,
            &RuledCommand {
                cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                    decline: false,
                    selected_modes: Vec::new(),
                    targets: target_player(1),
                })),
            },
        )
        .expect("target the opponent");
    }
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.players[1].life, 17);
    assert_eq!(e.state.players[0].life, 23);
    assert!(!e.state.objects[&assailant].tapped);
}

#[test]
fn issue_345_exit_specialist_returns_another_target_creature() {
    let mut e = engine(345_006);
    inject_card_into_hand(&mut e, 1, "grizzly_bears");
    let bears = put_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    let specialist = face_down_creature(&mut e, "exit_specialist");
    turn_face_up(
        &mut e,
        specialist,
        FaceUpProcedure::Disguise,
        ManaGift {
            u: 1,
            c: 1,
            ..Default::default()
        },
    )
    .expect("turn Exit Specialist face up");
    let choose = |target: u32| RuledCommand {
        cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
            decline: false,
            selected_modes: Vec::new(),
            targets: target_object(target),
        })),
    };
    assert!(
        e.apply_scenario_command(0, &choose(specialist)).is_err(),
        "the trigger needs another creature"
    );
    e.apply_scenario_command(0, &choose(bears))
        .expect("target the opponent's creature");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&bears].zone, Zone::Hand);
    assert_eq!(e.state.objects[&specialist].zone, Zone::Battlefield);
}

#[test]
fn issue_345_face_down_permanent_has_ward_two_against_opponents() {
    let mut e = engine(345_007);
    let hellion = face_down_creature(&mut e, "riftburst_hellion");
    // Hand priority to the opponent with an empty stack in our main phase.
    inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    let slot = hand_index_for_card(&e, 1, "unsummon");
    let unsummon = e.state.players[1].hand[slot];
    e.apply_scenario_command(1, &cast_spell(slot, target_object(hellion)))
        .expect("opponent casts Unsummon at the face-down creature");
    assert_eq!(e.state.stack.len(), 2, "ward {{2}} triggers above Unsummon");
    assert!(e.state.stack.last().unwrap().is_triggered);

    pass_both_players(&mut e);
    let batch = e
        .apply_scenario_command(
            1,
            &submit_resolution_decision(ResolutionChoiceDecision::Decline),
        )
        .expect("decline to pay ward");
    assert!(batch.events.iter().any(|event| matches!(&event.ev,
        Some(Ev::StackObjectCountered(countered)) if countered.object_id == unsummon)));
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&hellion].zone, Zone::Battlefield);
    assert!(e.state.objects[&hellion].face_down);

    // Once face up, the Hellion no longer has ward.
    turn_face_up(
        &mut e,
        hellion,
        FaceUpProcedure::Disguise,
        ManaGift {
            r: 2,
            c: 4,
            ..Default::default()
        },
    )
    .expect("turn Riftburst Hellion face up");
    assert_eq!(
        (e.effective_power(hellion), e.effective_toughness(hellion)),
        (Some(6), Some(7))
    );
    inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    let slot = hand_index_for_card(&e, 1, "unsummon");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(hellion)))
        .expect("opponent casts Unsummon at the face-up Hellion");
    assert_eq!(e.state.stack.len(), 1, "no ward once face up");
}

#[test]
fn issue_345_face_down_creature_that_dies_is_revealed_without_its_dies_trigger() {
    let mut e = engine(345_008);
    let nightwatch = face_down_creature(&mut e, "museum_nightwatch");
    e.state.objects.get_mut(&nightwatch).unwrap().damage = 2;
    resolve_entire_stack_two_player(&mut e);
    pass_both_players(&mut e);
    let object = &e.state.objects[&nightwatch];
    assert_eq!(object.zone, Zone::Graveyard);
    assert!(
        !object.face_down,
        "revealed as it leaves the battlefield (CR 708.9)"
    );
    assert!(
        !e.state
            .objects
            .values()
            .any(|object| object.card_id == "detective_wu_2_2"),
        "a face-down permanent has no dies ability to look back at"
    );
}

#[test]
fn issue_345_manifested_disguise_card_can_use_either_procedure() {
    let mut e = engine(345_009);
    let walker = inject_card_into_hand(&mut e, 0, "dog_walker");
    let walker = put_creature_on_battlefield(&mut e, 0, "dog_walker").max(walker);
    {
        let object = e.state.objects.get_mut(&walker).unwrap();
        object.face_down = true;
        object.face_down_effect = Some(tricerules_core::state::FaceDownEffect::Manifest);
    }
    let mut actions = face_up_actions(&mut e, walker);
    actions.sort();
    assert_eq!(
        actions,
        vec![
            (FaceUpProcedure::ManaCost as i32, "{R}{W}".to_string()),
            (FaceUpProcedure::Disguise as i32, "{R/W}{R/W}".to_string()),
        ],
        "CR 701.40d: a manifested disguise card can be turned up either way"
    );
    assert!(e
        .characteristics(walker)
        .map(|c| c.names.is_empty())
        .unwrap_or(false));
    // A manifested card has no ward: the ward {2} belongs to the disguise/cloak face-down effect.
    inject_card_into_hand(&mut e, 1, "unsummon");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 1,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &pass())
        .expect("active player passes");
    let slot = hand_index_for_card(&e, 1, "unsummon");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(walker)))
        .expect("opponent casts Unsummon at the manifested creature");
    assert_eq!(e.state.stack.len(), 1);
}

#[test]
fn issue_345_countered_face_down_spell_is_revealed_in_the_graveyard() {
    let mut e = engine(345_010);
    let (spell, _) = cast_face_down(&mut e, "defenestrated_phantom");
    inject_card_into_hand(&mut e, 1, "counterspell");
    inject_card_into_hand(&mut e, 1, "disdainful_stroke");
    give_mana(
        &mut e,
        1,
        ManaGift {
            u: 2,
            ..Default::default()
        },
    );
    e.apply_scenario_command(0, &pass()).expect("caster passes");
    let slot = hand_index_for_card(&e, 1, "disdainful_stroke");
    assert!(
        e.apply_scenario_command(1, &cast_spell(slot, target_object(spell)))
            .is_err(),
        "a face-down spell has mana value 0, whatever its card costs (CR 708.4)"
    );
    let slot = hand_index_for_card(&e, 1, "counterspell");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(spell)))
        .expect("counter the face-down spell");
    resolve_entire_stack_two_player(&mut e);
    let object = &e.state.objects[&spell];
    assert_eq!(object.zone, Zone::Graveyard);
    assert!(
        !object.face_down,
        "revealed as it leaves the stack (CR 708.9)"
    );
    assert_eq!(object.face_down_effect, None);
}

#[test]
fn issue_345_bolrac_clan_basher_gains_its_printed_keywords_only_once_face_up() {
    use tricerules_cards::primitives::Keyword;
    let mut e = engine(345_011);
    let basher = face_down_creature(&mut e, "bolrac-clan_basher");
    let hidden = e
        .characteristics(basher)
        .expect("face-down characteristics");
    assert!(!hidden.has_keyword(Keyword::DoubleStrike) && !hidden.has_keyword(Keyword::Trample));
    turn_face_up(
        &mut e,
        basher,
        FaceUpProcedure::Disguise,
        ManaGift {
            r: 2,
            c: 3,
            ..Default::default()
        },
    )
    .expect("turn Bolrac-Clan Basher face up for {3}{R}{R}");
    let shown = e.characteristics(basher).expect("face-up characteristics");
    assert!(shown.has_keyword(Keyword::DoubleStrike) && shown.has_keyword(Keyword::Trample));
    assert_eq!((shown.power, shown.toughness), (Some(3), Some(2)));
    assert!(shown.has_name("Bolrac-Clan Basher"));
    assert_eq!(
        e.state.stack.len(),
        0,
        "no turned-face-up ability to trigger"
    );
}

/// Issue #320: `SpecialActionGenericReduction` covers turning a permanent face up as well.
#[test]
fn issue_320_face_up_costs_offer_and_charge_the_same_reduced_generic_mana() {
    use tricerules_cards::primitives::{SpecialActionManaPurpose, StaticAbilityDef};
    let mut e = engine(345_320);
    let hellion = face_down_creature(&mut e, "riftburst_hellion");
    let reducer = inject_permanent_on_battlefield(&mut e, 0, "doc_aurlock,_grizzled_genius");
    assert_eq!(face_up_actions(&mut e, hellion)[0].1, "{4}{R/G}{R/G}");
    let mut face = tricerules_cards::registry::global()
        .get("doc_aurlock,_grizzled_genius")
        .expect("Doc Aurlock")
        .primary_face()
        .clone();
    face.static_abilities = vec![tricerules_cards::IdentifiedStaticAbility::fallback(
        "static_01",
        StaticAbilityDef::SpecialActionGenericReduction {
            action: SpecialActionManaPurpose::TurnFaceUp,
            amount: 2,
        },
    )
    .expect("ability")];
    e.state
        .objects
        .get_mut(&reducer)
        .expect("reducer")
        .copiable_values = Some(tricerules_core::state::CopiableValues {
        prototyped: false,
        source_card_id: String::new(),
        source_face_index: 0,
        display_name: face.name.clone(),
        face,
        room_faces: None,
    });
    assert_eq!(face_up_actions(&mut e, hellion)[0].1, "{2}{R/G}{R/G}");
}

/// The creatures `viewer`'s private view lets them look at.
fn private_looks(e: &mut GameEngine, viewer: i32) -> Vec<(u32, String)> {
    let batch = e.initial_response_batch();
    let view = batch
        .events
        .iter()
        .rev()
        .find_map(|event| match &event.ev {
            Some(Ev::ZoneView(view)) => Some(view),
            _ => None,
        })
        .expect("zone view");
    view.per_player
        .iter()
        .find(|player| player.player_id == viewer)
        .expect("viewer")
        .private_face_down_creatures
        .iter()
        .map(|card| (card.object_id, card.card_id.clone()))
        .collect()
}

fn hide(e: &mut GameEngine, object: u32) {
    let object = e.state.objects.get_mut(&object).unwrap();
    object.face_down = true;
    object.face_down_effect = Some(tricerules_core::state::FaceDownEffect::Disguise);
}

/// Strip every ability from `object`, as Merfolk Trickster does.
fn lose_all_abilities(e: &mut GameEngine, object: u32) {
    e.state.continuous_effects.push(ContinuousEffect {
        trigger_grant_origin: None,
        source_id: None,
        affected: AffectedScope::Single(object),
        kind: ContinuousEffectKind::Layer6RemoveAllAbilities,
        condition: None,
        duration: EffectDuration::UntilEndOfTurn,
        timestamp: 10_000,
    });
}

/// Make `object` a token with its printed values.
fn make_token(e: &mut GameEngine, object: u32) {
    let card_id = e.state.objects[&object].card_id.clone();
    let face = tricerules_cards::registry::global()
        .get(&card_id)
        .expect("card")
        .primary_face()
        .clone();
    e.state.objects.get_mut(&object).unwrap().token_origin =
        Some(tricerules_core::state::CopiableValues {
            prototyped: false,
            source_card_id: card_id,
            source_face_index: 0,
            display_name: face.name.clone(),
            face,
            room_faces: None,
        });
}

/// Hardened Scales and Doubling Season give the controller an order to choose.
fn add_counter_replacements(e: &mut GameEngine) {
    inject_permanent_on_battlefield(e, 0, "hardened_scales");
    inject_permanent_on_battlefield(e, 0, "doubling_season");
}

#[test]
fn issue_345_lumbering_laundry_shows_its_controller_other_face_down_creatures_until_end_of_turn() {
    let mut e = engine(345_020);
    let laundry = inject_creature_on_battlefield(&mut e, 0, "lumbering_laundry");
    let theirs = inject_creature_on_battlefield(&mut e, 1, "dog_walker");
    let face_up = inject_creature_on_battlefield(&mut e, 1, "granite_witness");
    let mine = inject_creature_on_battlefield(&mut e, 0, "faerie_snoop");
    hide(&mut e, theirs);
    hide(&mut e, mine);
    assert!(private_looks(&mut e, 0).is_empty());

    grant_pool(&mut e, 0);
    e.apply_scenario_command(0, &activate_ability(laundry, 0, Vec::new()))
        .expect("activate Lumbering Laundry");
    assert!(
        private_looks(&mut e, 0).is_empty(),
        "not before it resolves"
    );
    let resolved = pass_both_players_with_batch(&mut e);
    assert!(resolved.events.iter().all(|event| match &event.ev {
        Some(Ev::ZoneView(_)) => true,
        other => !format!("{other:?}").to_lowercase().contains("walker"),
    }));
    assert_eq!(private_looks(&mut e, 0), [(theirs, "dog_walker".into())]);
    assert!(
        private_looks(&mut e, 1).is_empty(),
        "the opponent may not look at the controller's creature"
    );

    // Ruling: it covers creatures that become face down later, on the battlefield only.
    hide(&mut e, face_up);
    assert_eq!(private_looks(&mut e, 0).len(), 2);
    e.state.objects.get_mut(&face_up).unwrap().phase_status = None;
    end_active_turn(&mut e, 0);
    assert!(private_looks(&mut e, 0).is_empty(), "the turn ended");
}

#[test]
fn issue_345_cloaked_pile_is_shuffled_and_enters_as_new_concealed_objects() {
    let mut e = engine(345_021);
    let names = [
        "dog_walker",
        "granite_witness",
        "faerie_snoop",
        "riftburst_hellion",
        "museum_nightwatch",
        "basilica_stalker",
    ];
    let pile = names.map(|card| inject_creature_on_battlefield(&mut e, 0, card));
    let silenced = inject_creature_on_battlefield(&mut e, 0, "forum_familiar");
    let hidden = inject_creature_on_battlefield(&mut e, 0, "sanguine_savior");
    let bears = inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    let theirs = inject_creature_on_battlefield(&mut e, 1, "shady_informant");
    hide(&mut e, hidden);
    lose_all_abilities(&mut e, silenced);
    let old_generations = pile.map(|id| generation_of(&e, id));

    inject_card_into_hand(&mut e, 0, "expose_the_culprit");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "expose_the_culprit");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, Vec::new())]))
        .expect("cast Expose the Culprit for its second mode");
    let choice = find_resolution_choice(&pass_both_players_with_batch(&mut e))
        .expect("choose creatures to cloak");
    let mut candidates = choice.candidate_object_ids.clone();
    candidates.sort_unstable();
    let mut expected = pile.to_vec();
    expected.sort_unstable();
    assert_eq!(
        candidates, expected,
        "not {silenced}, {hidden}, {bears} or {theirs}: no abilities, face down, no disguise, not yours"
    );
    assert_eq!((choice.min, choice.max), (0, 6));

    let batch = e
        .apply_scenario_command(0, &submit_resolution_choice(pile.to_vec()))
        .expect("cloak them all");
    assert!(
        find_resolution_choice(&batch).is_none(),
        "the shuffled pile offers no order to choose"
    );
    // Every card is exiled before any returns, and each move starts a new public identity.
    let steps: Vec<_> = batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::PresentationIdentityBreak(boundary)) => {
                Some((boundary.object_id, boundary.zone_change_generation, None))
            }
            Some(Ev::PermanentMoved(moved)) if pile.contains(&moved.object_id) => {
                assert!(moved.face_down, "{moved:?}");
                Some((moved.object_id, 0, Some(moved.destination)))
            }
            _ => None,
        })
        .collect();
    let exile = tricerules_proto::ruled::v1::permanent_moved::Destination::Exile as i32;
    let battlefield = tricerules_proto::ruled::v1::permanent_moved::Destination::Battlefield as i32;
    let order = |destination| -> Vec<u32> {
        steps
            .iter()
            .filter(|step| step.2 == Some(destination))
            .map(|step| step.0)
            .collect()
    };
    assert_eq!(order(exile), pile);
    let entered = order(battlefield);
    assert_ne!(entered, pile, "this seed shuffles the pile");
    assert!(
        steps.iter().rposition(|step| step.2 == Some(exile))
            < steps.iter().position(|step| step.2 == Some(battlefield))
    );
    for (index, id) in pile.iter().enumerate() {
        let breaks: Vec<_> = steps
            .iter()
            .filter(|step| step.0 == *id && step.2.is_none())
            .map(|step| step.1)
            .collect();
        assert_eq!(
            breaks,
            [old_generations[index] + 1, old_generations[index] + 2]
        );
        let entry = steps
            .iter()
            .position(|step| step.0 == *id && step.2 == Some(battlefield));
        let second = steps
            .iter()
            .position(|step| step.0 == *id && step.1 == old_generations[index] + 2);
        assert!(second < entry, "the new identity starts before the entry");
        assert_face_down_body(&e, *id);
        assert_eq!(
            e.state.objects[id].face_down_effect,
            Some(tricerules_core::state::FaceDownEffect::Cloak)
        );
    }
    // The choice itself is public; what became of each card is not.
    let exiled = batch
        .events
        .iter()
        .position(|event| matches!(event.ev, Some(Ev::PresentationIdentityBreak(_))))
        .expect("an identity break");
    for event in &batch.events[exiled..] {
        // Both carry identities only the relay reads.
        if matches!(event.ev, Some(Ev::ZoneView(_) | Ev::PermanentMoved(_))) {
            continue;
        }
        let text = format!("{:?}", event.ev).to_lowercase();
        for name in [
            "walker",
            "witness",
            "snoop",
            "hellion",
            "nightwatch",
            "stalker",
        ] {
            assert!(!text.contains(name), "{name} is revealed by {text}");
        }
    }
    assert!(
        e.state.stack.is_empty(),
        "nothing entered or left with a trigger"
    );

    // CR 701.58b-c: its mana cost or its disguise cost turns it face up.
    let mut actions = face_up_actions(&mut e, pile[0]);
    actions.sort();
    assert_eq!(
        actions,
        [
            (FaceUpProcedure::ManaCost as i32, "{R}{W}".to_string()),
            (FaceUpProcedure::Disguise as i32, "{R/W}{R/W}".to_string()),
        ]
    );
}

#[test]
fn issue_345_cloaked_permanent_has_ward_and_a_stolen_creature_returns_under_your_control() {
    let mut e = engine(345_022);
    let stolen = inject_creature_under_foreign_control(&mut e, 1, 0, "dog_walker");
    let token = inject_creature_on_battlefield(&mut e, 0, "granite_witness");
    make_token(&mut e, token);
    inject_card_into_hand(&mut e, 0, "expose_the_culprit");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "expose_the_culprit");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, Vec::new())]))
        .expect("cast Expose the Culprit");
    pass_both_players(&mut e);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![stolen, token]))
        .expect("cloak both");
    let cloaked = &e.state.objects[&stolen];
    assert_eq!((cloaked.zone, cloaked.controller), (Zone::Battlefield, 0));
    assert!(e.state.players[0].battlefield.contains(&stolen));
    assert!(
        !e.state.players[0].battlefield.contains(&token),
        "a token can't return from exile (CR 111.8)"
    );

    inject_card_into_hand(&mut e, 1, "unsummon");
    grant_pool(&mut e, 1);
    e.apply_scenario_command(0, &pass()).expect("pass");
    let slot = hand_index_for_card(&e, 1, "unsummon");
    e.apply_scenario_command(1, &cast_spell(slot, target_object(stolen)))
        .expect("target the cloaked creature");
    assert_eq!(e.state.stack.len(), 2, "ward {{2}} triggers");
}

#[test]
fn issue_345_cloaked_creature_s_leave_trigger_names_only_the_object_that_left() {
    let mut e = engine(345_026);
    let vindicator = inject_creature_on_battlefield(&mut e, 0, "aurelias_vindicator");
    let old_generation = generation_of(&e, vindicator);
    inject_card_into_hand(&mut e, 0, "expose_the_culprit");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "expose_the_culprit");
    e.apply_scenario_command(0, &cast_modal_spell(slot, vec![(1, Vec::new())]))
        .expect("cast Expose the Culprit");
    pass_both_players(&mut e);
    let batch = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![vindicator]))
        .expect("cloak it");
    assert_face_down_body(&e, vindicator);
    let sources: Vec<_> = batch
        .events
        .iter()
        .filter_map(|event| match &event.ev {
            Some(Ev::StackPushed(pushed)) => Some(pushed.ability_source),
            _ => None,
        })
        .collect();
    assert_eq!(sources.len(), 1, "it left the battlefield");
    assert!(
        sources
            .iter()
            .flatten()
            .all(|source| source.zone_change_generation == old_generation),
        "the trigger must not point at the cloaked object: {sources:?}"
    );
}

#[test]
fn issue_345_gatekeeper_keeps_a_permanent_you_controlled_but_do_not_own() {
    let mut e = engine(345_027);
    let stolen = inject_creature_under_foreign_control(&mut e, 1, 0, "hill_giant");
    let gatekeeper = face_down_creature(&mut e, "unyielding_gatekeeper");
    turn_face_up(
        &mut e,
        gatekeeper,
        FaceUpProcedure::Disguise,
        ManaGift {
            w: 1,
            c: 1,
            ..Default::default()
        },
    )
    .expect("turn Unyielding Gatekeeper face up");
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ChooseTriggerTarget(ChooseTriggerTarget {
                targets: target_object(stolen),
                ..Default::default()
            })),
        },
    )
    .expect("target the creature you control");
    resolve_entire_stack_two_player(&mut e);
    let returned = &e.state.objects[&stolen];
    assert_eq!((returned.zone, returned.controller), (Zone::Battlefield, 0));
    assert!(returned.tapped);
}

#[test]
fn issue_345_turned_up_counters_wait_for_a_replacement_order_by_either_route() {
    // Special action.
    let mut e = engine(345_023);
    let smuggler = face_down_creature(&mut e, "bubble_smuggler");
    let performer = inject_creature_on_battlefield(&mut e, 0, "pyrotechnic_performer");
    add_counter_replacements(&mut e);
    let batch = turn_face_up(
        &mut e,
        smuggler,
        FaceUpProcedure::Disguise,
        ManaGift {
            u: 1,
            c: 5,
            ..Default::default()
        },
    )
    .expect("turn Bubble Smuggler face up");
    let choice = find_resolution_choice(&batch).expect("choose the replacement order");
    assert_eq!(plus_one_counters(&e, smuggler), 0);
    assert!(
        e.state.stack.is_empty(),
        "it triggers only once the counters are on"
    );
    let first = choice.candidate_object_ids[0];
    e.apply_scenario_command(0, &submit_resolution_choice(vec![first]))
        .expect("order the replacements");
    let special = plus_one_counters(&e, smuggler);
    assert!([9, 10].contains(&special), "{special}: 4*2+1 or (4+1)*2");
    assert_eq!(e.state.stack.len(), 1, "Pyrotechnic Performer saw it");
    assert_eq!(e.state.priority_player_id(), 0);
    let life = e.state.players[1].life;
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(
        life - e.state.players[1].life,
        2 + special as i32,
        "its power as the ability resolves"
    );
    assert!(e.state.objects.contains_key(&performer));

    // A resolving spell: the choice waits inside the spell, whose later mode still happens.
    let mut e = engine(345_024);
    let warden = inject_creature_on_battlefield(&mut e, 0, "crowd-control_warden");
    let walker = inject_creature_on_battlefield(&mut e, 0, "dog_walker");
    hide(&mut e, warden);
    add_counter_replacements(&mut e);
    inject_card_into_hand(&mut e, 0, "expose_the_culprit");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "expose_the_culprit");
    e.apply_scenario_command(
        0,
        &cast_modal_spell(slot, vec![(0, target_object(warden)), (1, Vec::new())]),
    )
    .expect("cast both modes");
    let choice = find_resolution_choice(&pass_both_players_with_batch(&mut e))
        .expect("choose the replacement order");
    assert!(!e.state.objects[&warden].face_down);
    let first = choice.candidate_object_ids[0];
    let batch = e
        .apply_scenario_command(0, &submit_resolution_choice(vec![first]))
        .expect("order the replacements");
    // One other creature: one counter, then 1*2+1 or (1+1)*2.
    assert!([3, 4].contains(&plus_one_counters(&e, warden)));
    let choice = find_resolution_choice(&batch).expect("the second mode follows");
    assert_eq!(choice.candidate_object_ids.len(), 2);
    e.apply_scenario_command(0, &submit_resolution_choice(vec![walker]))
        .expect("cloak Dog Walker");
    assert!(e.state.objects[&walker].face_down);
    assert!(e.state.stack.is_empty());
}

#[test]
fn issue_345_vindicator_x_is_zero_when_an_effect_turns_it_up_and_its_link_needs_it_in_play() {
    let vindicator_trigger = |e: &GameEngine| e.state.stack.last().map(|item| item.chosen_x);

    // Break Open's controller pays nothing, so X is 0 and nothing can be exiled.
    let mut e = engine(345_025);
    let vindicator = inject_creature_on_battlefield(&mut e, 1, "aurelias_vindicator");
    inject_creature_on_battlefield(&mut e, 0, "grizzly_bears");
    manifest_face_down(&mut e, vindicator);
    inject_card_into_hand(&mut e, 0, "break_open");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "break_open");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(vindicator)))
        .expect("cast Break Open");
    let batch = pass_both_players_with_batch(&mut e);
    assert!(!e.state.objects[&vindicator].face_down);
    assert!(
        !batch
            .events
            .iter()
            .any(|event| matches!(event.ev, Some(Ev::TriggerNeedsTarget(_)))),
        "up to zero targets asks nothing"
    );
    assert!(matches!(vindicator_trigger(&e), None | Some(0)));
    resolve_entire_stack_two_player(&mut e);

    // Ruling: if it leaves before its ability resolves, the cards stay exiled for good.
    let mut e = engine(345_026);
    let vindicator = face_down_creature(&mut e, "aurelias_vindicator");
    let bears = inject_creature_on_battlefield(&mut e, 1, "grizzly_bears");
    give_mana(
        &mut e,
        0,
        ManaGift {
            w: 1,
            c: 4,
            ..Default::default()
        },
    );
    let mut action = ExecutePermanentAction {
        kind: PermanentActionKind::TurnFaceUp as i32,
        object_id: vindicator,
        expected_zone_change_generation: generation_of(&e, vindicator),
        face_up_procedure: FaceUpProcedure::Disguise as i32,
        x_value: 1,
        ..Default::default()
    };
    preview_permanent_action_payment(&e, 0, &mut action);
    e.apply_scenario_command(
        0,
        &RuledCommand {
            cmd: Some(Cmd::ExecutePermanentAction(action)),
        },
    )
    .expect("turn it face up for X = 1");
    e.apply_scenario_command(0, &choose_trigger_permanent(bears))
        .expect("target Grizzly Bears");
    assert_eq!(vindicator_trigger(&e), Some(1));
    inject_card_into_hand(&mut e, 0, "murder");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "murder");
    e.apply_scenario_command(0, &cast_spell(slot, target_object(vindicator)))
        .expect("destroy it in response");
    resolve_entire_stack_two_player(&mut e);
    assert_eq!(e.state.objects[&vindicator].zone, Zone::Graveyard);
    assert_eq!(e.state.objects[&bears].zone, Zone::Exile);
    assert!(e.state.stack.is_empty());
}

#[test]
fn issue_345_creature_without_abilities_cannot_use_its_disguise_cost() {
    let mut e = engine(345_027);
    let walker = face_down_creature(&mut e, "dog_walker");
    assert_eq!(face_up_actions(&mut e, walker).len(), 1);
    lose_all_abilities(&mut e, walker);
    assert!(face_up_actions(&mut e, walker).is_empty());
    turn_face_up(
        &mut e,
        walker,
        FaceUpProcedure::Disguise,
        ManaGift {
            r: 2,
            ..Default::default()
        },
    )
    .expect_err("no disguise ability once face up");
    // Its printed mana cost needs no ability (CR 701.58b).
    e.state.objects.get_mut(&walker).unwrap().face_down_effect =
        Some(tricerules_core::state::FaceDownEffect::Cloak);
    assert_eq!(
        face_up_actions(&mut e, walker),
        [(FaceUpProcedure::ManaCost as i32, "{R}{W}".to_string())]
    );
}

#[test]
fn issue_345_exile_play_permission_covers_a_face_down_cast() {
    let mut e = engine(345_028);
    // A land card with disguise can be cast face down, and a creature card too.
    let land = put_on_library_top(&mut e, 0, "branch_of_vitu-ghazi");
    let walker = put_on_library_top(&mut e, 0, "dog_walker");
    inject_card_into_hand(&mut e, 0, "burning_curiosity");
    grant_pool(&mut e, 0);
    let slot = hand_index_for_card(&e, 0, "burning_curiosity");
    e.apply_scenario_command(0, &cast_spell(slot, Vec::new()))
        .expect("cast Burning Curiosity");
    resolve_entire_stack_two_player(&mut e);
    for card in [land, walker] {
        assert_eq!(e.state.objects[&card].zone, Zone::Exile);
        give_mana(
            &mut e,
            0,
            ManaGift {
                c: 3,
                ..Default::default()
            },
        );
        let offer = e.initial_response_batch().legal_by_player[&0]
            .zone_cast_actions
            .iter()
            .find(|action| {
                action.object_id == card && action.cast_method == CastMethod::Disguise as i32
            })
            .expect("a face-down offer from exile")
            .clone();
        let batch = e
            .apply_scenario_command(
                0,
                &RuledCommand {
                    cmd: Some(Cmd::CastSpell(CastSpell {
                        cast_method: CastMethod::Disguise as i32,
                        source: Some(exile_cast_source(card, offer.zone_change_generation)),
                        casting_permission_id: offer.casting_permission_id,
                        ..Default::default()
                    })),
                },
            )
            .expect("cast it face down from exile");
        let pushed = batch
            .events
            .iter()
            .position(
                |event| matches!(&event.ev, Some(Ev::StackPushed(pushed)) if pushed.face_down),
            )
            .expect("a face-down spell");
        assert!(
            matches!(&batch.events[pushed - 1].ev,
                Some(Ev::PresentationIdentityBreak(boundary)) if boundary.object_id == card),
            "the spell shares no public identity with the exiled card"
        );
        let resolved = pass_both_players_with_batch(&mut e);
        assert!(resolved.events.iter().any(|event| matches!(&event.ev,
            Some(Ev::PresentationIdentityBreak(boundary))
                if boundary.object_id == card
                    && boundary.zone_change_generation == generation_of(&e, card))));
        assert_eq!(e.state.objects[&card].zone, Zone::Battlefield);
        assert_face_down_body(&e, card);
    }
}
