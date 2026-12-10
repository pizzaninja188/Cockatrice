//! Registry conformance for one-shot blink: "exile target ..., then return it (that card) to the
//! battlefield under its owner's (your) control." Each card binds a Program `Exile` result and
//! returns that exact incarnation with `ReturnTriggeredCard(reference: PreviousEffectObject)`.
//! Each fingerprint is SHA-256 of the exact pinned normalized Oracle text.
//!
//! The rejection tests cover the compiler boundary: the return needs an explicit `ExiledObject`
//! input, a legacy effect list cannot express it, and a Program trigger cannot carry the legacy
//! `may` gate (it would never be offered), so "you may" is an optional `Choose`.

use tricerules_cards::primitives::{CardProgram, SpellKeyword, TriggerCondition};
use tricerules_cards::{CardRegistry, Keyword, Layout, ModalDef};

const FINGERPRINTS: [(&str, &str, &str); 7] = [
    (
        "cloudshift",
        "Cloudshift",
        "ee5a66500a755dd86039a417fe325ffe44f9e019979bb1647ff170bc40cbe6de",
    ),
    (
        "ephemerate",
        "Ephemerate",
        "1c66b525722298357b8a576198db5abc24173215466dd8d3b4867fd763e48d4b",
    ),
    (
        "go_ninja_go",
        "Go Ninja Go",
        "e9b2ee67b55a0fda98926781274a73d88f9ae746b80e49b23dc5477f82949722",
    ),
    (
        "momentary_blink",
        "Momentary Blink",
        "f222b74d81d4d4d7f19d51f7ce81545159e1ec56faf8aa484917dc641fd740e7",
    ),
    (
        "restoration_angel",
        "Restoration Angel",
        "83999be5f52606b96290ae16b5056b3e72948398c43b955a39a8e363d758598a",
    ),
    (
        "settle_beyond_reality",
        "Settle Beyond Reality",
        "ce7134e5de9443617f61b3fcdac408030e5e18edbc0222993f7c20555db02c06",
    ),
    (
        "teleportation_circle",
        "Teleportation Circle",
        "ef317eab03b64127b9c2f3bc74d128f33d4ee052548f17e5c76375d2f34f7999",
    ),
];

fn program(source: &str) -> CardProgram {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(source)
        .unwrap_or_else(|error| panic!("expected program parses: {error}\n{source}"))
}

/// The shared blink body with the target filter and return controller spelled out.
fn blink(filter: &str, controller: &str) -> String {
    format!(
        r#"(body: (steps: [
            (id: "exile", bind: ["exiled"], kind: Perform(Exile(subject: Chosen({filter})))),
            (id: "return", input: Some("exiled"), kind: Perform(ReturnTriggeredCard(
                reference: PreviousEffectObject, from: [Exile], destination: Battlefield,
                tapped: false, controller: {controller}, entry_counters: [], set_types: None,
            ))),
        ]), target_bindings: [(instruction_id: "exile", role: Subject, target_group_index: 0)])"#
    )
}

const CREATURE_YOU_CONTROL: &str = "(kind: Creature, controller: You)";

fn assert_single_required_group(
    targeting: Option<&tricerules_cards::primitives::TargetingDef>,
    min: u32,
) {
    let groups = &targeting.expect("one target group").groups;
    assert_eq!(groups.len(), 1);
    assert_eq!((groups[0].min, groups[0].max), (min, 1));
}

#[test]
fn blink_spells_bind_the_exiled_object_and_return_it() {
    let registry = tricerules_cards::registry::global();
    for (id, name, cost, keywords, flashback, controller) in [
        (
            "momentary_blink",
            "Momentary Blink",
            "{1}{W}",
            vec![],
            Some("{3}{U}"),
            "Owner",
        ),
        (
            "ephemerate",
            "Ephemerate",
            "{W}",
            vec![SpellKeyword::Rebound],
            None,
            "Owner",
        ),
        (
            "cloudshift",
            "Cloudshift",
            "{W}",
            vec![],
            None,
            "AbilityController",
        ),
    ] {
        let definition = registry.get(id).expect("registered");
        assert_eq!(definition.layout, Layout::Normal);
        assert_eq!(registry.id_for_name(name), Some(id));
        let f = definition.primary_face();
        assert_eq!(f.mana_cost.to_string(), cost, "{id}");
        assert_eq!(f.types, ["Instant"], "{id}");
        assert_eq!(f.spell_keywords, keywords, "{id}");
        assert_eq!(
            f.flashback_cost
                .as_ref()
                .map(ToString::to_string)
                .as_deref(),
            flashback,
            "{id}"
        );
        assert!(f.spell_effect.is_empty(), "{id}: no legacy effect list");
        assert_eq!(
            f.spell_program.as_ref(),
            Some(&program(&blink(CREATURE_YOU_CONTROL, controller))),
            "{id}"
        );
        assert_single_required_group(f.targeting.as_ref(), 1);
    }
}

fn modal(id: &str) -> &'static ModalDef {
    tricerules_cards::registry::global()
        .get(id)
        .expect("registered")
        .primary_face()
        .modal_spell
        .as_ref()
        .expect("choose one or both")
}

#[test]
fn go_ninja_go_blinks_then_deals_the_greatest_power() {
    let f = tricerules_cards::registry::global()
        .get("go_ninja_go")
        .unwrap()
        .primary_face();
    assert_eq!(f.mana_cost.to_string(), "{R}{W}");
    assert_eq!(f.types, ["Sorcery"]);
    let modal = modal("go_ninja_go");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 2));
    let [blink_mode, damage_mode] = modal.modes.as_slice() else {
        panic!("two modes in printed order");
    };
    assert_eq!(
        blink_mode.program.as_ref(),
        Some(&program(&blink(CREATURE_YOU_CONTROL, "Owner")))
    );
    assert_eq!(
        damage_mode.program.as_ref(),
        Some(&program(
            r#"(body: (steps: [(id: "damage", kind: Perform(DamageTarget(
                amount: Count(BattlefieldMaximum(
                    filter: (controllers: Controller, matching: (kind: Creature)),
                    characteristic: Power,
                )),
                target: (kind: Creature, controller: Opponent),
            )))]), target_bindings: [(instruction_id: "damage", role: Target, target_group_index: 0)])"#
        ))
    );
    for mode in &modal.modes {
        assert!(mode.effects.is_empty());
        assert_single_required_group(mode.targeting.as_ref(), 1);
    }
}

#[test]
fn settle_beyond_reality_exiles_theirs_and_blinks_yours() {
    let f = tricerules_cards::registry::global()
        .get("settle_beyond_reality")
        .unwrap()
        .primary_face();
    assert_eq!(f.mana_cost.to_string(), "{4}{W}");
    assert_eq!(f.types, ["Sorcery"]);
    let modal = modal("settle_beyond_reality");
    assert_eq!((modal.min_modes, modal.max_modes), (1, 2));
    let [exile_mode, blink_mode] = modal.modes.as_slice() else {
        panic!("two modes in printed order");
    };
    assert_eq!(
        exile_mode.program.as_ref(),
        Some(&program(
            r#"(body: (steps: [(id: "exile",
                kind: Perform(Exile(subject: Chosen((kind: Creature, controller: NotYou)))))]),
              target_bindings: [(instruction_id: "exile", role: Subject, target_group_index: 0)])"#
        ))
    );
    assert_eq!(
        blink_mode.program.as_ref(),
        Some(&program(&blink(CREATURE_YOU_CONTROL, "Owner")))
    );
    for mode in &modal.modes {
        assert_single_required_group(mode.targeting.as_ref(), 1);
    }
}

#[test]
fn teleportation_circle_blinks_up_to_one_artifact_or_creature_at_your_end_step() {
    let f = tricerules_cards::registry::global()
        .get("teleportation_circle")
        .unwrap()
        .primary_face();
    assert_eq!(f.mana_cost.to_string(), "{3}{W}");
    assert_eq!(f.types, ["Enchantment"]);
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("one end-step trigger");
    };
    assert!(matches!(
        ability.trigger,
        TriggerCondition::AtBeginningOfEndStep { .. }
    ));
    assert_eq!(
        ability.trigger,
        TriggerCondition::AtBeginningOfEndStep {
            player: Default::default()
        },
        "your end step"
    );
    assert!(!ability.may && ability.effect.is_empty());
    assert_eq!(
        ability.program.as_ref(),
        Some(&program(&blink(
            "(kind: AnyPermanent, controller: You, permanent_types: [Artifact, Creature])",
            "Owner",
        )))
    );
    assert_single_required_group(ability.targeting.as_ref(), 0);
}

#[test]
fn restoration_angel_may_blink_a_non_angel_creature_under_your_control() {
    let f = tricerules_cards::registry::global()
        .get("restoration_angel")
        .unwrap()
        .primary_face();
    assert_eq!(f.mana_cost.to_string(), "{3}{W}");
    assert_eq!(f.types, ["Creature", "Angel"]);
    assert_eq!((f.power, f.toughness), (Some(3), Some(4)));
    assert_eq!(f.keywords, [Keyword::Flash, Keyword::Flying]);
    let [ability] = f.triggered_abilities.as_slice() else {
        panic!("one enters trigger");
    };
    assert_eq!(ability.trigger, TriggerCondition::WhenSelfEntersBattlefield);
    assert!(
        !ability.may,
        "the optional choice is the Program's own Choose"
    );
    let inner = blink(
        r#"(kind: Creature, controller: You, excluded_subtypes: ["Angel"])"#,
        "AbilityController",
    );
    let steps = &inner[inner.find("[").unwrap()..inner.find("]), target_bindings").unwrap() + 1];
    assert_eq!(
        ability.program.as_ref(),
        Some(&program(&format!(
            r#"(body: (steps: [(id: "blink_choice", kind: Choose(
                choice: "blink", chooser: Controller, optional: true,
                branches: [(branch_id: "exile_then_return", cost: None, body: (steps: {steps}))],
                otherwise: (),
            ))]), target_bindings: [(instruction_id: "exile", role: Subject, target_group_index: 0)])"#
        )))
    );
    assert_single_required_group(ability.targeting.as_ref(), 1);
}

#[test]
fn blink_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name, fingerprint) in FINGERPRINTS {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "fingerprint row shape: {row}");
        assert_eq!((fields[0], fields[1], fields[2]), (id, name, id));
        assert_eq!(fields[4], fingerprint, "fingerprint drift for {id}");
    }
}

fn instant(body: &str) -> String {
    format!(
        r#"(id: "blink_fixture", name: "Blink Fixture", face_id: "blink_fixture",
            mana_cost: "{{W}}", types: ["Instant"],
            targeting: Some((groups: [(min: 1, max: 1, effect_indices: [])])),
            {body})"#
    )
}

fn rejection(source: &str) -> String {
    match CardRegistry::from_chunks_and_tokens(&[source], &[]) {
        Ok(_) => panic!("fixture must be rejected:\n{source}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn the_shared_blink_fixture_is_accepted() {
    let source = instant(&format!(
        "spell_program: Some({})",
        blink(CREATURE_YOU_CONTROL, "Owner")
    ));
    CardRegistry::from_chunks_and_tokens(&[&source], &[]).expect("the blink body registers");
}

#[test]
fn a_previous_effect_object_return_requires_a_bound_exiled_object() {
    // A legacy effect list has no result slot to read.
    let error = rejection(&instant(
        r#"spell_effect: [
            Exile(subject: Chosen((kind: Creature))),
            ReturnTriggeredCard(reference: PreviousEffectObject, from: [Exile]),
        ]"#,
    ));
    assert!(error.contains("require an authored Program"), "{error}");

    // A Program return without an explicit input.
    let error = rejection(&instant(
        r#"spell_program: Some((body: (steps: [
            (id: "exile", bind: ["exiled"], kind: Perform(Exile(subject: Chosen((kind: Creature))))),
            (id: "return", kind: Perform(ReturnTriggeredCard(reference: PreviousEffectObject, from: [Exile]))),
        ]), target_bindings: [(instruction_id: "exile", role: Subject, target_group_index: 0)]))"#,
    ));
    assert!(error.contains("explicitly bound input"), "{error}");

    // An input of another result type (a typed Exile cohort, not the exiled object).
    let error = rejection(&instant(
        r#"spell_program: Some((body: (steps: [
            (id: "exile", bind: ["exiled", "receipt"], kind: Perform(Exile(subject: Chosen((kind: Creature))))),
            (id: "return", input: Some("receipt"),
                kind: Perform(ReturnTriggeredCard(reference: PreviousEffectObject, from: [Exile]))),
        ]), target_bindings: [(instruction_id: "exile", role: Subject, target_group_index: 0)]))"#,
    ));
    assert!(error.contains("wrong type"), "{error}");

    // Only an exact return from Exile, untapped and without entry modifications, is admitted.
    for extra in [
        "from: [Graveyard]",
        "from: [Exile], tapped: true",
        "from: [Exile], destination: Hand",
        "from: [Exile], entry_counters: [(counter: PlusOnePlusOne, count: 1)]",
    ] {
        rejection(&instant(&format!(
            r#"spell_program: Some((body: (steps: [
                (id: "exile", bind: ["exiled"], kind: Perform(Exile(subject: Chosen((kind: Creature))))),
                (id: "return", input: Some("exiled"),
                    kind: Perform(ReturnTriggeredCard(reference: PreviousEffectObject, {extra}))),
            ]), target_bindings: [(instruction_id: "exile", role: Subject, target_group_index: 0)]))"#
        )));
    }
}

#[test]
fn a_program_trigger_cannot_use_the_legacy_may_gate() {
    let error = rejection(&format!(
        r#"(id: "may_fixture", name: "May Fixture", face_id: "may_fixture",
            mana_cost: "{{3}}{{W}}", types: ["Creature", "Angel"], power: 3, toughness: 4,
            triggered_abilities: [(
                ability_id: "triggered_01", presentation: Fallback,
                trigger: WhenSelfEntersBattlefield, may: true,
                targeting: Some((groups: [(min: 1, max: 1, effect_indices: [])])),
                program: Some({}),
            )])"#,
        blink(CREATURE_YOU_CONTROL, "AbilityController")
    ));
    assert!(error.contains("optional Choose"), "{error}");
}

#[test]
fn program_damage_accepts_a_live_count_but_not_an_unbound_program_count() {
    let damage = |amount: &str| {
        instant(&format!(
            r#"spell_program: Some((body: (steps: [(id: "damage", kind: Perform(DamageTarget(
                amount: {amount}, target: (kind: Creature))))]),
              target_bindings: [(instruction_id: "damage", role: Target, target_group_index: 0)]))"#
        ))
    };
    CardRegistry::from_chunks_and_tokens(
        &[&damage(
            "Count(BattlefieldMaximum(filter: (controllers: Controller, matching: (kind: Creature)), characteristic: Power))",
        )],
        &[],
    )
    .expect("a live board count is read when the damage instruction runs");
    rejection(&damage("Count(ProgramInputCount)"));
}
