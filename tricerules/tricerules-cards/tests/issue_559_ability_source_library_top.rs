//! Issue #559: an ability Program may put its own source on top of (or elsewhere in) its owner's
//! library, and `ChooseAndSacrifice` has an optional "may sacrifice" form. Five complete cards:
//! Sensei's Divining Top, Wayward Soul, Fencer Clique, Shivan Wumpus and Argothian Wurm.
//! Thalakos Mistfolk, which also needs the Shadow keyword, is mapped in `issue_559_shadow`.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{
    EffectSubject, InstructionKind, LibraryPartitionKind, LibraryPlacement, PlayerRecipient,
    ProgramResultCondition, SpellEffectKind,
};
use tricerules_cards::{CardRegistry, Keyword, Layout};

type Card = (
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    Option<(i32, i32)>,
    &'static [Keyword],
    &'static str,
);

/// (id, name, mana cost, types, body, keywords, fingerprint)
const CARDS: &[Card] = &[
    (
        "senseis_divining_top",
        "Sensei's Divining Top",
        "{1}",
        &["Artifact"],
        None,
        &[],
        "3e5449eb60878e31d3c192f6975ab1fcdfcd92d020d467e797a509cb2c7dcb02",
    ),
    (
        "wayward_soul",
        "Wayward Soul",
        "{2}{U}{U}",
        &["Creature", "Spirit"],
        Some((3, 2)),
        &[Keyword::Flying],
        "10100eb15f5b36378a688fc32cf48df98590af7896bd38d9557c90b88e43a201",
    ),
    (
        "fencer_clique",
        "Fencer Clique",
        "{2}{U}{U}",
        &["Creature", "Faerie", "Soldier"],
        Some((3, 2)),
        &[Keyword::Flying],
        "10100eb15f5b36378a688fc32cf48df98590af7896bd38d9557c90b88e43a201",
    ),
    (
        "shivan_wumpus",
        "Shivan Wumpus",
        "{3}{R}",
        &["Creature", "Beast"],
        Some((6, 6)),
        &[Keyword::Trample],
        "eed8abb8e4fa9f4f7c12cd36105e941e1fdd81b37dcec4c88c37f11c928bb631",
    ),
    (
        "argothian_wurm",
        "Argothian Wurm",
        "{3}{G}",
        &["Creature", "Wurm"],
        Some((6, 6)),
        &[Keyword::Trample],
        "eed8abb8e4fa9f4f7c12cd36105e941e1fdd81b37dcec4c88c37f11c928bb631",
    ),
];

fn is_source_top(kind: &InstructionKind) -> bool {
    matches!(
        kind,
        InstructionKind::Perform(effect)
            if matches!(
                effect.as_ref(),
                SpellEffectKind::PutInOwnersLibrary {
                    subject: EffectSubject::Source,
                    placement: LibraryPlacement::Top,
                }
            )
    )
}

#[test]
fn issue_559_maps_definitions() {
    let registry = tricerules_cards::registry::global();
    for &(id, name, mana, types, body, keywords, _) in CARDS {
        let definition = registry.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(definition.layout, Layout::Normal, "{id}");
        assert_eq!(registry.id_for_name(name), Some(id), "{id}");
        let f = definition.primary_face();
        assert_eq!(f.face_id.as_str(), id, "{id} face id");
        assert_eq!(f.name, name, "{id} name");
        assert_eq!(f.mana_cost.to_string(), mana, "{id} mana cost");
        assert_eq!(
            f.types.iter().map(String::as_str).collect::<Vec<_>>(),
            types,
            "{id} types"
        );
        assert!(f.supertypes.is_empty(), "{id}");
        assert_eq!(
            f.power.zip(f.toughness),
            body,
            "{id} printed power/toughness"
        );
        assert_eq!(f.keywords, keywords, "{id} keywords");
        assert!(f.spell_effect.is_empty() && f.targeting.is_none(), "{id}");
        assert!(f.static_abilities.is_empty(), "{id}");
    }
}

#[test]
fn issue_559_activated_self_top_abilities_cost_u_and_move_only_the_source() {
    let registry = tricerules_cards::registry::global();
    for id in ["wayward_soul", "fencer_clique"] {
        let f = registry.get(id).expect(id).primary_face();
        assert!(f.triggered_abilities.is_empty(), "{id}");
        let [ability] = f.activated_abilities.as_slice() else {
            panic!("{id}: one activated ability");
        };
        assert_eq!(
            ron::to_string(&ability.costs).expect("costs"),
            r#"[Mana("{U}")]"#,
            "{id}"
        );
        assert!(ability.effect.is_empty(), "{id}: Program owner");
        let program = ability.program.as_ref().expect("program");
        let [step] = program.body.steps.as_slice() else {
            panic!("{id}: one instruction");
        };
        assert!(is_source_top(&step.kind), "{id}");
        assert!(ability.targeting.is_none(), "{id}: untargeted");
    }
}

#[test]
fn issue_559_divining_top_looks_then_draws_and_tops_itself() {
    let registry = tricerules_cards::registry::global();
    let f = registry
        .get("senseis_divining_top")
        .expect("top")
        .primary_face();
    let [look, draw] = f.activated_abilities.as_slice() else {
        panic!("two activated abilities");
    };
    assert_eq!(ron::to_string(&look.costs).unwrap(), r#"[Mana("{1}")]"#);
    assert!(matches!(
        look.effect.as_slice(),
        [SpellEffectKind::LibraryPartition {
            count: 3,
            top_min: 3,
            top_max: Some(3),
            kind: LibraryPartitionKind::Look,
        }]
    ));
    assert_eq!(ron::to_string(&draw.costs).unwrap(), "[Tap]");
    let steps = &draw.program.as_ref().expect("program").body.steps;
    let [first, second] = steps.as_slice() else {
        panic!("draw, then top");
    };
    assert!(matches!(
        &first.kind,
        InstructionKind::Perform(effect)
            if matches!(effect.as_ref(), SpellEffectKind::Draw { .. })
    ));
    assert_eq!(
        ron::to_string(&first.kind).unwrap(),
        "Perform(Draw(who:Controller,count:1))",
        "the controller draws one card"
    );
    assert!(is_source_top(&second.kind), "then this artifact on top");
}

#[test]
fn issue_559_wumpus_cohort_offers_every_player_an_optional_land_sacrifice() {
    let registry = tricerules_cards::registry::global();
    for id in ["shivan_wumpus", "argothian_wurm"] {
        let f = registry.get(id).expect(id).primary_face();
        assert!(f.activated_abilities.is_empty(), "{id}");
        let [trigger] = f.triggered_abilities.as_slice() else {
            panic!("{id}: one trigger");
        };
        assert_eq!(
            ron::to_string(&trigger.trigger).unwrap(),
            "WhenSelfEntersBattlefield",
            "{id}"
        );
        assert!(!trigger.may, "{id}: the choice belongs to each player");
        assert!(
            trigger.intervening_if.is_none() && trigger.targeting.is_none(),
            "{id}"
        );
        let steps = &trigger.program.as_ref().expect("program").body.steps;
        let [sacrifice, gate] = steps.as_slice() else {
            panic!("{id}: sacrifice, then the receipt gate");
        };
        let InstructionKind::Perform(effect) = &sacrifice.kind else {
            panic!("{id}: sacrifice leaf");
        };
        let SpellEffectKind::ChooseAndSacrifice {
            players,
            count,
            filter,
            optional,
            ..
        } = effect.as_ref()
        else {
            panic!("{id}: ChooseAndSacrifice");
        };
        assert_eq!(*players, PlayerRecipient::EachPlayer, "{id}: any player");
        assert_eq!(*count, 1, "{id}: a land");
        assert!(*optional, "{id}: may");
        assert_eq!(
            *filter,
            ron::from_str("(kind: AnyPermanent, permanent_types: [Land])").unwrap(),
            "{id}: a land of their choice"
        );
        assert_eq!(sacrifice.bind, ["sacrificed"], "{id}");
        let InstructionKind::IfResult { condition, yes, no } = &gate.kind else {
            panic!("{id}: if a player does");
        };
        assert_eq!(
            *condition,
            ProgramResultCondition::CardResultCount {
                result: "sacrificed".into(),
                card_type: None,
                min: Some(1),
                max: None,
            },
            "{id}"
        );
        let [top] = yes.steps.as_slice() else {
            panic!("{id}: one consequence");
        };
        assert!(is_source_top(&top.kind), "{id}");
        assert!(no.steps.is_empty(), "{id}: otherwise nothing happens");
    }
}

fn ability_fixture(placement: &str) -> String {
    format!(
        r#"(id: "self_library_fixture", name: "Self Library Fixture", face_id: "self_library_fixture",
            mana_cost: "{{1}}", types: ["Artifact"],
            activated_abilities: [(ability_id: "activated_01", presentation: OracleLines([1]),
                costs: [Mana("{{1}}")], effect: [],
                program: Some((body: (steps: [(id: "place",
                    kind: Perform(PutInOwnersLibrary(subject: Source, placement: {placement})))]))))])"#
    )
}

#[test]
fn issue_559_ability_programs_admit_single_object_source_placements() {
    for placement in ["Top", "SecondFromTop", "Bottom", "OwnerChoiceTopOrBottom"] {
        CardRegistry::from_chunks_and_tokens(&[&ability_fixture(placement)], &[])
            .unwrap_or_else(|error| panic!("{placement}: {error}"));
    }
    let error = match CardRegistry::from_chunks_and_tokens(&[&ability_fixture("Shuffle")], &[]) {
        Ok(_) => panic!("a source shuffle must be rejected"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("PutInOwnersLibrary"), "{error}");
}

#[test]
fn issue_559_spell_programs_reject_a_source_library_placement() {
    let source = r#"(id: "self_library_spell_fixture", name: "Self Library Spell Fixture",
        face_id: "self_library_spell_fixture", mana_cost: "{1}", types: ["Sorcery"],
        spell_program: Some((body: (steps: [(id: "place",
            kind: Perform(PutInOwnersLibrary(subject: Source, placement: Top)))]))))"#;
    let error = match CardRegistry::from_chunks_and_tokens(&[source], &[]) {
        Ok(_) => panic!("a spell has no battlefield source to move"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("PutInOwnersLibrary"), "{error}");
}

#[test]
fn issue_559_legacy_effect_lists_still_reject_a_source_library_placement() {
    let source = r#"(id: "self_library_flat_fixture", name: "Self Library Flat Fixture",
        face_id: "self_library_flat_fixture", mana_cost: "{1}", types: ["Artifact"],
        activated_abilities: [(ability_id: "activated_01", presentation: OracleLines([1]),
            costs: [Mana("{1}")],
            effect: [PutInOwnersLibrary(subject: Source, placement: Top)])])"#;
    let error = match CardRegistry::from_chunks_and_tokens(&[source], &[]) {
        Ok(_) => panic!("the flat path stays retired"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("authored Program"), "{error}");
}

#[test]
fn issue_559_choose_and_sacrifice_serializes_optional_only_when_set() {
    let mandatory: SpellEffectKind =
        ron::from_str("ChooseAndSacrifice(players: EachPlayer, count: 1)").expect("parse");
    let SpellEffectKind::ChooseAndSacrifice { optional, .. } = &mandatory else {
        panic!("ChooseAndSacrifice");
    };
    assert!(!optional, "mandatory by default");
    assert!(
        !ron::to_string(&mandatory).unwrap().contains("optional"),
        "existing mandatory definitions keep their serialized shape"
    );
    let optional: SpellEffectKind =
        ron::from_str("ChooseAndSacrifice(players: EachPlayer, count: 1, optional: true)")
            .expect("parse");
    let round_trip: SpellEffectKind =
        ron::from_str(&ron::to_string(&optional).unwrap()).expect("round trip");
    assert_eq!(round_trip, optional);
}

#[test]
fn issue_559_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for &(id, name, _, _, _, _, expected) in CARDS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!(fields[0], id);
        assert_eq!(fields[1], name);
        assert_eq!(fields[2], id);
        assert_eq!(fields[4], expected, "fingerprint drift for {id}");
    }
}
