//! #330: the printed abilities of Leylines of Hope, Mutation, Resonance and Transformation. Their
//! shared opening-hand clause is covered by `issue_330_leylines`; Hope's life-gain arithmetic and
//! its threshold are in `card_rows/leylines.ron`.
//!
//! Oracle text and the 2024-09-20 rulings checked against Scryfall on 2026-12-24.
use super::helpers::*;
use crate::helpers::ScenarioCommandExt;
use tricerules_cards::{Color, CounterKind};
use tricerules_core::{EngineDeck, Zone};
use tricerules_proto::ruled::v1 as rv1;

const HOPE: &str = "leyline_of_hope";
const MUTATION: &str = "leyline_of_mutation";
const RESONANCE: &str = "leyline_of_resonance";
const TRANSFORMATION: &str = "leyline_of_transformation";

const WUBRG: ManaGift = ManaGift {
    w: 1,
    u: 1,
    b: 1,
    r: 1,
    g: 1,
    c: 0,
};

fn new_engine(seed: u64) -> GameEngine {
    engine_at_main1(seed, None)
}

fn cast_mut(command: &mut RuledCommand) -> &mut rv1::CastSpell {
    let Some(Cmd::CastSpell(cast)) = command.cmd.as_mut() else {
        panic!("a cast command");
    };
    cast
}

fn hand_slot(engine: &GameEngine, player: usize, object: u32) -> usize {
    engine.state.players[player]
        .hand
        .iter()
        .position(|id| *id == object)
        .expect("the card is in hand")
}

fn reference(engine: &GameEngine, object_id: u32) -> rv1::CostObjectRef {
    rv1::CostObjectRef {
        object_id,
        zone_change_generation: engine
            .state
            .zone_change_generation
            .get(&object_id)
            .copied()
            .unwrap_or(0),
    }
}

/// Cast a fresh copy of `card` from `player`'s hand with a full mana pool.
fn cast(engine: &mut GameEngine, player: i32, card: &str, targets: Vec<TargetRef>) -> u32 {
    let object = inject_card_into_hand(engine, player as usize, card);
    grant_pool(engine, player as usize);
    let command = cast_spell(hand_slot(engine, player as usize, object), targets);
    engine
        .apply_scenario_command(player, &command)
        .unwrap_or_else(|error| panic!("cast {card}: {error:?}"));
    object
}

fn choose_type(batch: &RuledEventBatch, creature_type: &str) -> RuledCommand {
    let choice = find_resolution_choice(batch).expect("a creature type choice");
    let branch = choice
        .resolution_branches
        .iter()
        .find(|branch| branch.label == creature_type)
        .expect("a creature type");
    RuledCommand {
        cmd: Some(Cmd::SubmitResolutionChoice(SubmitResolutionChoice {
            resolution_prompt_id: choice.resolution_prompt_id,
            decision: rv1::ResolutionChoiceDecision::SelectBranch as i32,
            selected_branch_index: branch.branch_index,
            ..Default::default()
        })),
    }
}

/// `player`'s Leyline of Transformation, cast and resolved with `creature_type` chosen.
fn transformation(engine: &mut GameEngine, creature_type: &str) -> u32 {
    let leyline = cast(engine, 0, TRANSFORMATION, vec![]);
    let batch = pass_both_players_with_batch(engine);
    let command = choose_type(&batch, creature_type);
    engine.apply_scenario_command(0, &command).unwrap();
    assert_eq!(engine.state.objects[&leyline].zone, Zone::Battlefield);
    leyline
}

fn has_type(engine: &GameEngine, object: u32, wanted: &str) -> bool {
    engine
        .characteristics(object)
        .unwrap()
        .types
        .iter()
        .any(|kind| kind == wanted)
}

#[test]
fn issue_330_leyline_of_hope_compares_life_with_the_actual_starting_total() {
    let mut engine = GameEngine::new(
        tricerules_cards::registry::global(),
        330_100,
        &[0, 1],
        40,
        None,
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut engine);
    cast(&mut engine, 0, HOPE, vec![]);
    pass_both_players(&mut engine);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    for (life, power) in [(40, 2), (46, 2), (47, 4), (60, 4), (46, 2)] {
        engine.state.players[0].life = life;
        assert_eq!(engine.effective_power(bears), Some(power), "at {life} life");
        assert_eq!(engine.effective_toughness(bears), Some(power));
        assert_eq!(engine.effective_power(theirs), Some(2));
    }
}

fn with_leyline_cost(engine: &GameEngine, leyline: u32, object: u32) -> RuledCommand {
    let mut command = cast_spell(hand_slot(engine, 0, object), vec![]);
    cast_mut(&mut command).alternative_cost_source = Some(reference(engine, leyline));
    command
}

#[test]
fn issue_330_leyline_of_mutation_pays_five_colors_for_any_number_of_your_spells() {
    let mut engine = new_engine(330_101);
    let leyline = inject_permanent_on_battlefield(&mut engine, 0, MUTATION);
    let first = inject_card_into_hand(&mut engine, 0, "colossal_dreadmaw");
    let second = inject_card_into_hand(&mut engine, 0, "colossal_dreadmaw");

    // One color short of {W}{U}{B}{R}{G}, then exactly enough.
    give_mana(&mut engine, 0, ManaGift { g: 0, ..WUBRG });
    let command = with_leyline_cost(&engine, leyline, first);
    reject_unchanged(&mut engine, 0, &command);
    give_mana(
        &mut engine,
        0,
        ManaGift {
            g: 1,
            ..Default::default()
        },
    );
    let slot = hand_slot(&engine, 0, first) as u32;
    let batch = engine.initial_response_batch();
    let offer = batch.legal_by_player[&0]
        .hand_actions
        .iter()
        .find(|action| action.hand_index == slot)
        .expect("Colossal Dreadmaw is castable for the alternative cost");
    let [option] = offer.alternative_costs.as_slice() else {
        panic!("one alternative cost: {:?}", offer.alternative_costs);
    };
    assert_eq!(option.source, Some(reference(&engine, leyline)));
    assert_eq!(
        (option.label.as_str(), option.cost.as_str()),
        ("Leyline of Mutation", "{W}{U}{B}{R}{G}")
    );
    // The mana cost itself is still {4}{G}{G}.
    let printed = cast_spell(slot as usize, vec![]);
    reject_unchanged(&mut engine, 0, &printed);
    let mut stale = command.clone();
    cast_mut(&mut stale)
        .alternative_cost_source
        .as_mut()
        .unwrap()
        .zone_change_generation += 1;
    reject_unchanged(&mut engine, 0, &stale);
    engine.apply_scenario_command(0, &command).unwrap();
    assert_eq!(engine.characteristics(first).unwrap().mana_value, 6);
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&first].zone, Zone::Battlefield);

    // Nothing limits it to one spell each turn.
    give_mana(&mut engine, 0, WUBRG);
    let command = with_leyline_cost(&engine, leyline, second);
    engine.apply_scenario_command(0, &command).unwrap();
    pass_both_players(&mut engine);

    // It is "you may pay ... for spells you cast": an opponent gets no such option.
    let theirs = inject_card_into_hand(&mut engine, 1, "shock");
    grant_pool(&mut engine, 1);
    engine.apply_scenario_command(0, &pass()).unwrap();
    let mut command = cast_spell(hand_slot(&engine, 1, theirs), target_player(0));
    cast_mut(&mut command).alternative_cost_source = Some(reference(&engine, leyline));
    reject_unchanged(&mut engine, 1, &command);
}

#[test]
fn issue_330_leyline_of_mutation_keeps_additional_costs_and_fixes_x_at_zero() {
    let mut engine = new_engine(330_102);
    let leyline = inject_permanent_on_battlefield(&mut engine, 0, MUTATION);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");

    let splinters = inject_card_into_hand(&mut engine, 0, "bone_splinters");
    give_mana(&mut engine, 0, WUBRG);
    let mut command = with_leyline_cost(&engine, leyline, splinters);
    cast_mut(&mut command).targets = target_object(theirs);
    reject_unchanged(&mut engine, 0, &command);
    cast_mut(&mut command).cost_selections = vec![permanent_cost_selection(0, bears)];
    engine.apply_scenario_command(0, &command).unwrap();
    assert_eq!(engine.state.objects[&bears].zone, Zone::Graveyard);
    pass_both_players(&mut engine);
    assert_eq!(engine.state.objects[&theirs].zone, Zone::Graveyard);

    let blaze = inject_card_into_hand(&mut engine, 0, "blaze");
    grant_pool(&mut engine, 0);
    let mut command = with_leyline_cost(&engine, leyline, blaze);
    cast_mut(&mut command).targets = target_player(1);
    cast_mut(&mut command).x_value = 1;
    reject_unchanged(&mut engine, 0, &command);
    cast_mut(&mut command).x_value = 0;
    engine.apply_scenario_command(0, &command).unwrap();
}

fn stack_len_after_cast(
    seed: u64,
    card: &str,
    targets: impl Fn(u32, u32, u32) -> Vec<TargetRef>,
) -> usize {
    let mut engine = new_engine(seed);
    inject_permanent_on_battlefield(&mut engine, 0, RESONANCE);
    let first = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut engine, 0, "colossal_dreadmaw");
    let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
    cast(&mut engine, 0, card, targets(first, second, theirs));
    engine.state.stack.len()
}

fn grouped(objects: [u32; 3]) -> Vec<TargetRef> {
    objects
        .into_iter()
        .enumerate()
        .map(|(group, object)| TargetRef {
            group_index: group as u32,
            ..target_object(object).remove(0)
        })
        .collect()
}

#[test]
fn issue_330_leyline_of_resonance_triggers_only_for_a_single_creature_you_control() {
    // The spell alone is one stack object; with the trigger there are two.
    assert_eq!(
        stack_len_after_cast(330_110, "giant_growth", |mine, _, _| target_object(mine)),
        2
    );
    assert_eq!(
        stack_len_after_cast(330_111, "giant_growth", |_, _, theirs| target_object(
            theirs
        )),
        1
    );
    assert_eq!(
        stack_len_after_cast(330_112, "lightning_bolt", |_, _, _| target_player(1)),
        1
    );
    // Three targets that are all the same creature are a single creature.
    assert_eq!(
        stack_len_after_cast(330_113, "seeds_of_strength", |mine, _, _| grouped(
            [mine; 3]
        )),
        2
    );
    assert_eq!(
        stack_len_after_cast(330_114, "seeds_of_strength", |mine, other, _| grouped([
            mine, mine, other
        ])),
        1
    );
    assert_eq!(
        stack_len_after_cast(330_115, "electrolyze", |mine, _, _| vec![
            targets_with_damage(vec![(mine, 1)]).remove(0),
            target_player_damage(1, 1).remove(0),
        ]),
        1
    );
    // No target at all, and a permanent spell that targets one creature you control.
    assert_eq!(
        stack_len_after_cast(330_116, "divination", |_, _, _| vec![]),
        1
    );
    assert_eq!(
        stack_len_after_cast(330_117, "rancor", |mine, _, _| target_object(mine)),
        1
    );
}

#[test]
fn issue_330_leyline_of_resonance_copy_takes_a_new_target_and_outlives_a_countered_original() {
    for countered in [false, true] {
        let mut engine = new_engine(330_120);
        inject_permanent_on_battlefield(&mut engine, 0, RESONANCE);
        let mine = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
        let theirs = inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears");
        let growth = cast(&mut engine, 0, "giant_growth", target_object(mine));
        if countered {
            engine.apply_scenario_command(0, &pass()).unwrap();
            cast(&mut engine, 1, "counterspell", target_object(growth));
            pass_both_players(&mut engine);
            assert_eq!(engine.state.objects[&growth].zone, Zone::Graveyard);
        }
        let spells_cast = engine.state.turn_history.current.spells_cast;
        let batch = pass_both_players_with_batch(&mut engine);
        let choice = find_resolution_choice(&batch).expect("new targets for the copy");
        assert_eq!(choice.deciding_player_id, 0);
        engine
            .apply_scenario_command(0, &submit_resolution_choice(vec![theirs]))
            .unwrap();
        assert_eq!(
            engine.state.turn_history.current.spells_cast, spells_cast,
            "the copy isn't cast"
        );
        resolve_entire_stack_two_player(&mut engine);
        let original = if countered { 2 } else { 5 };
        assert_eq!(engine.effective_power(mine), Some(original));
        assert_eq!(engine.effective_power(theirs), Some(5), "the copy");
    }
}

#[test]
fn issue_330_leyline_of_transformation_types_your_creature_cards_in_every_zone() {
    let mut engine = new_engine(330_130);
    let bears = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let mut yours = vec![bears];
    let mut others = vec![];
    for player in [0, 1] {
        let hand = inject_card_into_hand(&mut engine, player, "grizzly_bears");
        let library = inject_library_card(&mut engine, player, "grizzly_bears");
        let graveyard = inject_graveyard_card(&mut engine, player, "grizzly_bears");
        let exile = exiled(&mut engine, player, "grizzly_bears");
        let cards = [hand, library, graveyard, exile];
        if player == 0 {
            yours.extend(cards);
        } else {
            others.extend(cards);
        }
    }
    // A Kindred sorcery can have creature types but is not a creature card.
    let kindred = inject_card_into_hand(&mut engine, 0, "boggart_birth_rite");
    let land = inject_card_into_hand(&mut engine, 0, "forest");
    let face_down = exiled(&mut engine, 0, "grizzly_bears");
    engine.state.objects.get_mut(&face_down).unwrap().face_down = true;
    others.extend([
        kindred,
        land,
        face_down,
        inject_creature_on_battlefield(&mut engine, 1, "grizzly_bears"),
    ]);

    let leyline = transformation(&mut engine, "Dragon");
    for &card in &yours {
        let zone = engine.state.objects[&card].zone;
        assert!(has_type(&engine, card, "Dragon"), "{zone:?}");
        assert!(has_type(&engine, card, "Bear"), "in addition, {zone:?}");
    }
    for &card in &others {
        assert!(
            !has_type(&engine, card, "Dragon"),
            "{:?}",
            engine.state.objects[&card]
        );
    }
    assert!(!has_type(&engine, leyline, "Dragon"));

    move_permanent_to_graveyard(&mut engine, 0, leyline);
    for card in yours {
        assert!(!has_type(&engine, card, "Dragon"));
    }
}

fn exiled(engine: &mut GameEngine, player: usize, card: &str) -> u32 {
    let object = inject_graveyard_card(engine, player, card);
    engine.state.players[player]
        .graveyard
        .retain(|id| *id != object);
    engine.state.players[player].exile.push(object);
    engine.state.objects.get_mut(&object).unwrap().zone = Zone::Exile;
    object
}

#[test]
fn issue_330_leyline_of_transformation_types_the_spells_you_control() {
    // Dragonlord's Servant: "Dragon spells you cast cost {1} less to cast."
    let one_green = ManaGift {
        g: 1,
        ..Default::default()
    };
    let mut engine = new_engine(330_131);
    inject_creature_on_battlefield(&mut engine, 0, "dragonlords_servant");
    let bears = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    give_mana(&mut engine, 0, one_green);
    let command = cast_spell(hand_slot(&engine, 0, bears), vec![]);
    reject_unchanged(&mut engine, 0, &command);

    let mut engine = new_engine(330_131);
    inject_creature_on_battlefield(&mut engine, 0, "dragonlords_servant");
    transformation(&mut engine, "Dragon");
    engine.state.players[0].mana_pool = Default::default();
    // The spell is yours whoever owns the card; the card in hand is typed only for its owner.
    let foreign = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
    engine.state.objects.get_mut(&foreign).unwrap().owner = 1;
    assert!(!has_type(&engine, foreign, "Dragon"));
    give_mana(&mut engine, 0, one_green);
    let command = cast_spell(hand_slot(&engine, 0, foreign), vec![]);
    engine.apply_scenario_command(0, &command).unwrap();
    assert_eq!(engine.state.stack.len(), 1);
    assert!(has_type(&engine, foreign, "Dragon"));
    let fact = engine
        .state
        .turn_history
        .current
        .spell_casts
        .last()
        .unwrap();
    assert!(
        fact.types.iter().any(|kind| kind == "Dragon"),
        "cast triggers and history see the chosen type: {:?}",
        fact.types
    );
}

#[test]
fn issue_330_leyline_of_transformation_lets_restricted_mana_pay_for_the_chosen_type() {
    // Chandra's Embercat: "Spend this mana only to cast an Elemental spell or ..."
    for chosen in ["Elemental", "Dragon"] {
        let mut engine = new_engine(330_132);
        let embercat = inject_creature_on_battlefield(&mut engine, 0, "chandras_embercat");
        transformation(&mut engine, chosen);
        engine.state.players[0].mana_pool = Default::default();
        let bears = inject_card_into_hand(&mut engine, 0, "grizzly_bears");
        let tap = activate_ability_for(&engine, embercat, 0, vec![]);
        engine.apply_scenario_command(0, &tap).unwrap();
        give_mana(
            &mut engine,
            0,
            ManaGift {
                g: 1,
                ..Default::default()
            },
        );
        let group =
            engine.state.players[0].mana_pool.restricted_contributions()[0].restriction_group_id;
        let slot = hand_slot(&engine, 0, bears);
        let mut command = cast_spell(slot, vec![]);
        cast_mut(&mut command)
            .restricted_mana
            .push(rv1::ManaSpendSelection {
                restriction_group_id: group,
                r: 1,
                ..Default::default()
            });
        if chosen == "Elemental" {
            engine.apply_scenario_command(0, &command).unwrap();
            assert_eq!(engine.state.objects[&bears].zone, Zone::Stack);
        } else {
            assert!(engine.apply_scenario_command(0, &command).is_err());
            assert_eq!(engine.state.objects[&bears].zone, Zone::Hand);
        }
    }
}

#[test]
fn issue_330_leyline_of_transformation_applies_to_a_creature_as_it_enters() {
    // Dragonstorm Globe: "Each Dragon you control enters with an additional +1/+1 counter on it."
    let counters = |engine: &GameEngine, object: u32| {
        engine.state.objects[&object].counter_count(CounterKind::PlusOnePlusOne)
    };
    let mut engine = new_engine(330_133);
    inject_permanent_on_battlefield(&mut engine, 0, "dragonstorm_globe");
    inject_permanent_on_battlefield(&mut engine, 1, "dragonstorm_globe");
    let plain = cast(&mut engine, 0, "grizzly_bears", vec![]);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(counters(&engine, plain), 0);

    transformation(&mut engine, "Dragon");
    let bears = cast(&mut engine, 0, "grizzly_bears", vec![]);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(counters(&engine, bears), 1);

    // A permanent is typed for its controller, so an opponent's card entering under your control
    // is a Dragon as it enters.
    let stolen = inject_graveyard_card(&mut engine, 1, "grizzly_bears");
    cast(&mut engine, 0, "reanimate", target_object(stolen));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.characteristics(stolen).unwrap().controller, 0);
    assert_eq!(counters(&engine, stolen), 1);

    // Your card entering under an opponent's control is not, although it was one in the graveyard.
    let lost = inject_graveyard_card(&mut engine, 0, "grizzly_bears");
    assert!(has_type(&engine, lost, "Dragon"));
    end_active_turn(&mut engine, 0);
    advance_to_main1_from_game_start(&mut engine);
    assert_eq!(engine.state.active_player_id(), 1);
    cast(&mut engine, 1, "reanimate", target_object(lost));
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(engine.characteristics(lost).unwrap().controller, 1);
    assert_eq!(counters(&engine, lost), 0);
    assert!(!has_type(&engine, lost, "Dragon"));
}

#[test]
fn issue_330_leyline_of_transformation_keeps_a_colorless_lattice_spell_colorless() {
    // The type effect and Mycosynth Lattice both reach a spell and act in their own layers.
    let mut engine = new_engine(330_134);
    cast(&mut engine, 0, "mycosynth_lattice", vec![]);
    pass_both_players(&mut engine);
    transformation(&mut engine, "Dragon");
    let bears = cast(&mut engine, 0, "grizzly_bears", vec![]);
    let spell = engine.characteristics(bears).unwrap();
    assert_eq!(spell.colors, Vec::<Color>::new());
    assert!(spell.types.iter().any(|kind| kind == "Dragon"));
}

#[test]
fn issue_330_leyline_of_mutation_shows_and_charges_commander_tax() {
    let deck = |commander: &str| EngineDeck {
        mainboard: vec!["forest".into(); 10],
        commanders: vec![commander.into()],
    };
    let mut engine = GameEngine::new_with_commander_decks(
        tricerules_cards::registry::global(),
        330_103,
        &[0, 1],
        40,
        Some(vec![
            deck("atraxa,_praetors_voice"),
            deck("kami_of_the_crescent_moon"),
        ]),
        true,
    )
    .unwrap();
    advance_to_main1_from_game_start(&mut engine);
    let leyline = inject_permanent_on_battlefield(&mut engine, 0, MUTATION);
    let commander = engine.state.players[0].command_zone[0];
    // One earlier cast from the command zone.
    engine.state.players[0]
        .commander_cast_counts
        .insert(commander, 1);
    let generation = reference(&engine, commander).zone_change_generation;
    let command = RuledCommand {
        cmd: Some(Cmd::CastSpell(CastSpell {
            cast_method: CastMethod::Normal as i32,
            source: Some(CastSource {
                location: Some(rv1::cast_source::Location::CommandZoneObjectId(commander)),
                expected_zone_change_generation: Some(generation),
            }),
            alternative_cost_source: Some(reference(&engine, leyline)),
            ..Default::default()
        })),
    };
    give_mana(&mut engine, 0, WUBRG);
    reject_unchanged(&mut engine, 0, &command);
    give_mana(
        &mut engine,
        0,
        ManaGift {
            c: 2,
            ..Default::default()
        },
    );
    let batch = engine.initial_response_batch();
    let offer = batch.legal_by_player[&0]
        .zone_cast_actions
        .iter()
        .find(|action| action.object_id == commander)
        .expect("the commander is castable for the alternative cost");
    assert_eq!(offer.alternative_costs[0].cost, "{2}{W}{U}{B}{R}{G}");
    engine.apply_scenario_command(0, &command).unwrap();
    let pool = engine.state.players[0].mana_pool.unrestricted();
    assert_eq!((pool.colorless, pool.white), (0, 0));
}

#[test]
fn issue_330_leyline_of_resonance_copies_a_modal_spell_with_its_current_target() {
    let mut engine = new_engine(330_121);
    inject_permanent_on_battlefield(&mut engine, 0, RESONANCE);
    let first = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let second = inject_creature_on_battlefield(&mut engine, 0, "grizzly_bears");
    let charm = inject_card_into_hand(&mut engine, 0, "boros_charm");
    grant_pool(&mut engine, 0);
    let command = cast_modal_spell(
        hand_slot(&engine, 0, charm),
        vec![(2, target_object(first))],
    );
    engine.apply_scenario_command(0, &command).unwrap();
    assert_eq!(engine.state.stack.len(), 2);
    let batch = pass_both_players_with_batch(&mut engine);
    find_resolution_choice(&batch).expect("new targets for the copy");
    engine
        .apply_scenario_command(0, &submit_resolution_choice(vec![second]))
        .unwrap();
    // The copy keeps the chosen mode, and only it has resolved.
    pass_both_players(&mut engine);
    let double_strike = tricerules_cards::Keyword::DoubleStrike;
    assert!(engine.effective_has_keyword(second, double_strike));
    assert!(!engine.effective_has_keyword(first, double_strike));
    pass_both_players(&mut engine);
    assert!(engine.effective_has_keyword(first, double_strike));
}

#[test]
fn issue_330_leyline_of_transformation_types_a_face_down_spell_without_revealing_it() {
    let mut engine = new_engine(330_135);
    transformation(&mut engine, "Dragon");
    let walker = inject_card_into_hand(&mut engine, 0, "dog_walker");
    grant_pool(&mut engine, 0);
    let mut command = cast_spell(hand_slot(&engine, 0, walker), vec![]);
    cast_mut(&mut command).cast_method = CastMethod::Disguise as i32;
    engine.apply_scenario_command(0, &command).unwrap();
    let fact = engine
        .state
        .turn_history
        .current
        .spell_casts
        .last()
        .unwrap();
    assert_eq!(fact.types, ["Creature", "Dragon"]);
    resolve_entire_stack_two_player(&mut engine);
    assert_eq!(
        engine.characteristics(walker).unwrap().types,
        ["Creature", "Dragon"]
    );
}
