//! CR 401.4 arrangements for several owners at once, at the bottom of their libraries, and when
//! an arranging owner leaves the game (CR 800.4a). No printed card yet moves cards from several
//! graveyards to the bottom together, so a capability fixture drives the shared transaction.
use super::*;

// Capability fixture: an any-number, any-graveyard move to the bottom of each owner's library.
// It registers no printed card and establishes no card admission.
const BOTTOM_FIXTURE: &str = r#"(
    id: "synthetic_graveyard_bottom", name: "Synthetic Graveyard Bottom",
    face_id: "synthetic_graveyard_bottom", types: ["Sorcery"], mana_cost: "{0}",
    spell_effect: [MoveGraveyardCards(filter: (owner: AnyPlayer), destination: LibraryBottom)],
    targeting: Some((groups: [(min: 0, max: 4294967295,
        prompt: "Choose any number of target cards in graveyards", effect_indices: [0])])),
)"#;

const ACTIVE: PlayerId = 17;
const SECOND: PlayerId = 29;
const THIRD: PlayerId = 41;

fn fixture() -> GameEngine {
    let registry = CardRegistry::from_chunks_and_tokens(
        &[
            include_str!("../../../../tricerules-cards/data/forest.ron"),
            include_str!("../../../../tricerules-cards/data/grizzly_bears.ron"),
            BOTTOM_FIXTURE,
        ],
        &[],
    )
    .expect("fixture registry");
    let mut engine = GameEngine::new_with_registry(
        4_010_553,
        &[ACTIVE, SECOND, THIRD],
        20,
        Some(
            (0..3)
                .map(|_| EngineDeck {
                    mainboard: vec!["forest".into(); 40],
                    commanders: Vec::new(),
                })
                .collect(),
        ),
        true,
        Box::leak(Box::new(registry)),
    )
    .expect("three-player fixture");
    engine.state.turn_step = TurnStep::Main1;
    engine.state.active_player_idx = 0;
    engine.state.priority_idx = 0;
    engine
}

fn put(engine: &mut GameEngine, player: PlayerId, name: &str, zone: rv1::DevZone) -> ObjectId {
    engine
        .apply_dev_command(
            player,
            &rv1::DevCommand {
                target_player_id: player,
                dev: Some(rv1::dev_command::Dev::PutCardInZone(
                    rv1::DevPutCardInZone {
                        card_name: name.into(),
                        zone: zone as i32,
                        ready: false,
                    },
                )),
            },
        )
        .expect("dev put card");
    engine.state.next_object_id - 1
}

fn bear(engine: &mut GameEngine, owner: PlayerId) -> ObjectId {
    let id = put(engine, owner, "Grizzly Bears", rv1::DevZone::Hand);
    move_object_to_zone(
        &mut engine.state,
        engine.registry,
        id,
        Zone::Graveyard,
        None,
    )
    .expect("fixture card reaches its owner's graveyard");
    id
}

fn command(
    engine: &mut GameEngine,
    player: PlayerId,
    cmd: rv1::ruled_command::Cmd,
) -> Result<rv1::RuledEventBatch, EngineError> {
    engine.apply_command(player, &RuledCommand { cmd: Some(cmd) })
}

/// Cast the fixture at `targets`, then pass priority around once so it starts resolving.
fn cast_and_resolve(engine: &mut GameEngine, targets: &[ObjectId]) {
    let spell = put(
        engine,
        ACTIVE,
        "Synthetic Graveyard Bottom",
        rv1::DevZone::Hand,
    );
    let hand_index = engine.state.players[0]
        .hand
        .iter()
        .position(|id| *id == spell)
        .expect("fixture in hand");
    command(
        engine,
        ACTIVE,
        rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
            cast_method: rv1::CastMethod::Normal as i32,
            source: Some(rv1::CastSource {
                expected_zone_change_generation: None,
                location: Some(rv1::cast_source::Location::HandIndex(hand_index as u32)),
            }),
            targets: targets
                .iter()
                .map(|&object_id| rv1::TargetRef {
                    object_id,
                    group_index: 0,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }),
    )
    .expect("cast fixture");
    for player in [ACTIVE, SECOND, THIRD] {
        command(
            engine,
            player,
            rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {}),
        )
        .expect("pass priority");
    }
}

fn pending_arrangement(engine: &GameEngine) -> (PlayerId, Vec<ObjectId>) {
    let pending = engine
        .state
        .pending_resolution
        .as_ref()
        .expect("an owner is arranging cards");
    assert_eq!(
        pending.presentation.choice_kind,
        rv1::ChoiceKind::PrivateReplacement
    );
    assert!(pending.presentation.ordered);
    let mut candidates = pending.presentation.candidates.clone();
    candidates.sort_unstable();
    (pending.deciding_player, candidates)
}

fn arrange(
    engine: &mut GameEngine,
    player: PlayerId,
    top_first: &[ObjectId],
) -> Result<rv1::RuledEventBatch, EngineError> {
    let prompt_id = engine
        .state
        .pending_resolution
        .as_ref()
        .map_or(0, |pending| pending.resolution_prompt_id.get());
    command(
        engine,
        player,
        rv1::ruled_command::Cmd::SubmitResolutionChoice(rv1::SubmitResolutionChoice {
            resolution_prompt_id: prompt_id,
            chosen_object_ids: top_first.to_vec(),
            ..Default::default()
        }),
    )
}

fn library_bottom(engine: &GameEngine, player: PlayerId, count: usize) -> Vec<ObjectId> {
    let library = &engine.state.players[engine.state.player_idx(player).unwrap()].library;
    library
        .iter()
        .skip(library.len() - count)
        .copied()
        .collect()
}

fn sorted(mut ids: Vec<ObjectId>) -> Vec<ObjectId> {
    ids.sort_unstable();
    ids
}

#[test]
fn each_owner_arranges_their_own_cards_at_the_bottom_in_apnap_order() {
    let mut engine = fixture();
    let mine = bear(&mut engine, ACTIVE);
    let [a1, a2] = [bear(&mut engine, SECOND), bear(&mut engine, SECOND)];
    let [b1, b2, b3] = [
        bear(&mut engine, THIRD),
        bear(&mut engine, THIRD),
        bear(&mut engine, THIRD),
    ];
    cast_and_resolve(&mut engine, &[b1, a1, mine, b2, a2, b3]);

    // The active player's single card needs no arrangement; the next owner in turn order is asked
    // first (CR 101.4), and only about their own cards.
    assert_eq!(pending_arrangement(&engine), (SECOND, sorted(vec![a1, a2])));
    assert!(arrange(&mut engine, THIRD, &[b1, b2, b3]).is_err());
    arrange(&mut engine, SECOND, &[a2, a1]).expect("second owner arranges");
    assert_eq!(
        pending_arrangement(&engine),
        (THIRD, sorted(vec![b1, b2, b3]))
    );
    assert!(
        [mine, a1, a2, b1, b2, b3]
            .iter()
            .all(|id| engine.state.objects[id].zone == Zone::Graveyard),
        "the cards move together only after every arrangement"
    );
    arrange(&mut engine, THIRD, &[b3, b1, b2]).expect("third owner arranges");

    assert!(engine.state.pending_resolution.is_none());
    assert!(engine.state.stack.is_empty());
    assert_eq!(library_bottom(&engine, ACTIVE, 1), vec![mine]);
    assert_eq!(library_bottom(&engine, SECOND, 2), vec![a2, a1]);
    assert_eq!(library_bottom(&engine, THIRD, 3), vec![b3, b1, b2]);
}

#[test]
fn an_arranging_owner_who_leaves_passes_the_arrangement_to_the_next_owner() {
    let mut engine = fixture();
    let [a1, a2] = [bear(&mut engine, SECOND), bear(&mut engine, SECOND)];
    let [b1, b2] = [bear(&mut engine, THIRD), bear(&mut engine, THIRD)];
    cast_and_resolve(&mut engine, &[a1, b1, a2, b2]);
    assert_eq!(pending_arrangement(&engine), (SECOND, sorted(vec![a1, a2])));

    command(
        &mut engine,
        SECOND,
        rv1::ruled_command::Cmd::Concede(rv1::Concede {}),
    )
    .expect("the arranging owner concedes");
    // Their cards left the game with them (CR 800.4a); the remaining owner still arranges.
    assert!(!engine.state.objects.contains_key(&a1));
    assert!(!engine.state.objects.contains_key(&a2));
    assert_eq!(pending_arrangement(&engine), (THIRD, sorted(vec![b1, b2])));
    arrange(&mut engine, THIRD, &[b2, b1]).expect("third owner arranges");
    assert!(engine.state.pending_resolution.is_none());
    assert_eq!(library_bottom(&engine, THIRD, 2), vec![b2, b1]);
}
