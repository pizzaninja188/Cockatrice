//! `MoveExiledCards` to a hand and by owner, the shape of Sentinel of Lost Lore's first two modes.
//! Blade of the Swarm covers the library destination for any owner.
use super::*;

// Capability fixture: it registers no printed card and establishes no card admission.
const FIXTURE: &str = r#"(
    id: "synthetic_exile_mover", name: "Synthetic Exile Mover", face_id: "synthetic_exile_mover",
    types: ["Sorcery"], mana_cost: "{0}",
    spell_effect: [
        MoveExiledCards(filter: (owner: You, card: (has_warp: true)), destination: Hand),
        MoveExiledCards(filter: (owner: NotYou, card: (has_warp: true)), destination: LibraryBottom),
    ],
    targeting: Some((groups: [
        (min: 1, max: 1, effect_indices: [0]), (min: 1, max: 1, effect_indices: [1]),
    ])),
)"#;

fn add(engine: &mut GameEngine, player: usize, card: &str, zone: Zone) -> ObjectId {
    let oid = engine.state.next_object_id;
    engine.state.next_object_id += 1;
    let owner = engine.state.players[player].id;
    let face = engine.registry.get(card).unwrap().primary_face();
    let object = new_object_from_card(oid, owner, card, Zone::Hand, face);
    engine.state.objects.insert(oid, object);
    engine.state.players[player].hand.push(oid);
    if zone != Zone::Hand {
        move_object_to_zone(&mut engine.state, engine.registry, oid, zone, None).unwrap();
    }
    oid
}

#[test]
fn issue_436_exiled_cards_are_targeted_by_owner_and_go_to_their_owners_zones() {
    let registry = CardRegistry::from_chunks_and_tokens(
        &[
            include_str!("../../../../tricerules-cards/data/forest.ron"),
            include_str!("../../../../tricerules-cards/data/mechanozoa.ron"),
            FIXTURE,
        ],
        &[],
    )
    .unwrap();
    let deck = || EngineDeck {
        mainboard: vec!["forest".into(); 20],
        commanders: Vec::new(),
    };
    let mut engine = GameEngine::new_with_registry(
        436,
        &[0, 1],
        20,
        Some(vec![deck(), deck()]),
        true,
        Box::leak(Box::new(registry)),
    )
    .unwrap();
    engine.state.turn_step = TurnStep::Main1;
    engine.state.active_player_idx = 0;
    engine.state.priority_idx = 0;
    let mine = add(&mut engine, 0, "mechanozoa", Zone::Exile);
    let theirs = add(&mut engine, 1, "mechanozoa", Zone::Exile);
    add(&mut engine, 0, "synthetic_exile_mover", Zone::Hand);
    let slot = engine.state.players[0].hand.len() as u32 - 1;

    let batch = engine.initial_response_batch();
    let groups = &batch.legal_by_player[&0]
        .valid_targets_by_hand_slot
        .values()
        .find(|targets| targets.groups.len() == 2)
        .expect("published targets")
        .groups;
    assert_eq!(groups[0].valid_exile_ids, [mine]);
    assert_eq!(groups[1].valid_exile_ids, [theirs]);
    assert_eq!(
        groups
            .iter()
            .map(|group| group.prompt_text.as_str())
            .collect::<Vec<_>>(),
        [
            "Choose target card with warp you own in exile",
            "Choose target card with warp you don't own in exile"
        ]
    );

    let cast = |targets: [ObjectId; 2]| RuledCommand {
        cmd: Some(rv1::ruled_command::Cmd::CastSpell(rv1::CastSpell {
            cast_method: rv1::CastMethod::Normal as i32,
            source: Some(rv1::CastSource {
                expected_zone_change_generation: None,
                location: Some(rv1::cast_source::Location::HandIndex(slot)),
            }),
            targets: targets
                .iter()
                .zip(0..)
                .map(|(&object_id, group_index)| rv1::TargetRef {
                    object_id,
                    group_index,
                    kind: rv1::TargetRefKind::Exile as i32,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        })),
    };
    assert!(engine.apply_command(0, &cast([theirs, mine])).is_err());
    engine.apply_command(0, &cast([mine, theirs])).unwrap();
    for player in [0, 1] {
        let pass = rv1::ruled_command::Cmd::PassPriority(rv1::PassPriority {});
        engine
            .apply_command(player, &RuledCommand { cmd: Some(pass) })
            .unwrap();
    }
    assert!(engine.state.players[0].hand.contains(&mine));
    assert_eq!(engine.state.players[1].library.back(), Some(&theirs));
}
