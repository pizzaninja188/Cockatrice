const RINGS: &str = include_str!("../data/rings_of_brighthearth.ron");

#[test]
fn rings_copy_program_is_admitted_only_with_the_supplying_trigger() {
    let wrong_trigger = RINGS.replace(
        "WheneverControllerActivatesNonManaAbility",
        "AtBeginningOfEndStep()",
    );
    let error = tricerules_cards::CardRegistry::from_chunks_and_tokens(&[&wrong_trigger], &[])
        .expect_err("an unrelated trigger cannot supply the observed activation");
    assert!(
        error.to_string().contains("TriggerActivatedStackObject"),
        "{error}"
    );

    let legacy = r#"(
        id: "bad_rings_legacy", name: "Bad Rings Legacy", face_id: "bad_rings_legacy",
        types: ["Artifact"], triggered_abilities: [(ability_id: "triggered_01", presentation: Fallback,
            trigger: WheneverControllerActivatesNonManaAbility,
            effect: [CopyTriggeringActivatedAbility],
        )],
    )"#;
    let error = tricerules_cards::CardRegistry::from_chunks_and_tokens(&[legacy], &[])
        .expect_err("the legacy effect path cannot bypass Program input admission");
    assert!(
        error
            .to_string()
            .contains("requires an authored trigger Program"),
        "{error}"
    );

    let wrong_owner = r#"(
        id: "bad_rings_spell", name: "Bad Rings Spell", face_id: "bad_rings_spell",
        types: ["Sorcery"], spell_program: Some((body: (steps: [
            (id: "copy", kind: Perform(CopyTriggeringActivatedAbility)),
        ]))),
    )"#;
    let error = tricerules_cards::CardRegistry::from_chunks_and_tokens(&[wrong_owner], &[])
        .expect_err("a spell cannot supply a trigger's activation receipt");
    assert!(
        error.to_string().contains("ability-owned trigger Program"),
        "{error}"
    );
}
