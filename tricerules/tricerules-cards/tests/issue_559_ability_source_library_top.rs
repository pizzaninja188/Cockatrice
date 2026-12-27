//! Issue #559: an ability Program may put its own source on top of (or elsewhere in) its owner's
//! library, and `ChooseAndSacrifice` has an optional "may sacrifice" form. Five complete cards:
//! Sensei's Divining Top, Wayward Soul, Fencer Clique, Shivan Wumpus and Argothian Wurm.
//! Thalakos Mistfolk, which also needs the Shadow keyword, is mapped in `issue_559_shadow`.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.

use tricerules_cards::primitives::{
    EffectSubject, InstructionKind, LibraryPartitionKind, LibraryPlacement, PlayerRecipient,
    ProgramResultCondition, SpellEffectKind,
};
use tricerules_cards::CardRegistry;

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
        assert_eq!(
            *count,
            Some(tricerules_cards::Amount::Fixed(1)),
            "{id}: a land"
        );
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

/// Issue #532: abilities place a chosen permanent under the same binding contract as spells.
/// Nightscape Apprentice activates it; a triggered ability owns the same Program.
#[test]
fn issue_532_ability_programs_admit_one_bound_chosen_library_placement() {
    let ability = |placement: &str, bindings: &str| {
        format!(
            r#"ability_id: "a_01", presentation: OracleLines([1]), effect: [],
                program: Some((body: (steps: [(id: "place",
                    kind: Perform(PutInOwnersLibrary(
                        subject: Chosen((kind: Creature, controller: You)), placement: {placement})))]),
                    target_bindings: [{bindings}])),
                targeting: Some((groups: [(min: 1, max: 1, effect_indices: [])]))"#
        )
    };
    let load = |abilities: String| {
        let source = format!(
            r#"(id: "chosen_library_fixture", name: "Chosen Library Fixture",
                face_id: "chosen_library_fixture", mana_cost: "{{1}}", types: ["Artifact"], {abilities})"#
        );
        CardRegistry::from_chunks_and_tokens(&[&source], &[])
            .map(|_| ())
            .map_err(|error| error.to_string())
    };
    let bound = r#"(instruction_id: "place", role: Subject, target_group_index: 0)"#;
    for placement in ["Top", "Bottom", "OwnerChoiceTopOrBottom", "Shuffle"] {
        let ability = ability(placement, bound);
        load(format!(
            r#"activated_abilities: [({ability}, costs: [Tap])]"#
        ))
        .unwrap_or_else(|error| panic!("activated {placement}: {error}"));
        load(format!(
            "triggered_abilities: [({ability}, trigger: WhenSelfEntersBattlefield)]"
        ))
        .unwrap_or_else(|error| panic!("triggered {placement}: {error}"));
    }
    let unbound = ability("Top", "");
    load(format!("activated_abilities: [({unbound}, costs: [Tap])]"))
        .expect_err("the chosen target needs its Subject binding");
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
        ron::from_str("ChooseAndSacrifice(players: EachPlayer, count: Some(1))").expect("parse");
    let SpellEffectKind::ChooseAndSacrifice { optional, .. } = &mandatory else {
        panic!("ChooseAndSacrifice");
    };
    assert!(!optional, "mandatory by default");
    assert!(
        !ron::to_string(&mandatory).unwrap().contains("optional"),
        "existing mandatory definitions keep their serialized shape"
    );
    let optional: SpellEffectKind =
        ron::from_str("ChooseAndSacrifice(players: EachPlayer, count: Some(1), optional: true)")
            .expect("parse");
    let round_trip: SpellEffectKind =
        ron::from_str(&ron::to_string(&optional).unwrap()).expect("round trip");
    assert_eq!(round_trip, optional);
}
