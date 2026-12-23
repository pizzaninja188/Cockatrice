//! Issue #292: the reviewed mappings of the chosen-color permanents, and the registry's checks on
//! the link between the choice and what reads it.
use tricerules_cards::CardRegistry;

const CHOICE: &str = r#"(ability_id: "choice", presentation: Fallback, definition: AsEntersChoose(quality: Color, link_id: "color"))"#;
const MANA: &str = r#"(ability_id: "mana", presentation: Fallback, costs: [Tap], effect: [ProduceManaOfChosenColor(link_id: "color")])"#;

fn load(statics: &str, activated: &str) -> Result<CardRegistry, String> {
    let card = format!(
        r#"(id: "test_rock", name: "Test Rock", face_id: "test_rock", mana_cost: "{{1}}",
            types: ["Artifact"], static_abilities: [{statics}], activated_abilities: [{activated}])"#
    );
    CardRegistry::from_chunks_and_tokens(&[&card], &[]).map_err(|error| error.to_string())
}

#[test]
fn issue_292_the_registry_requires_one_matching_printed_link() {
    load(CHOICE, MANA).expect("a complete pair loads");
    for (reason, statics, activated) in [
        ("no reader", CHOICE.to_string(), String::new()),
        ("no choice", String::new(), MANA.to_string()),
        (
            "two choices",
            format!("{CHOICE}, {}", CHOICE.replace("\"choice\"", "\"other\"")),
            MANA.to_string(),
        ),
        (
            "another link",
            CHOICE.replace("\"color\"", "\"other\""),
            MANA.to_string(),
        ),
        (
            "no mana",
            CHOICE.to_string(),
            MANA.replace("link_id: \"color\")", "link_id: \"color\", amount: 0)"),
        ),
        (
            "a granted reader",
            format!(
                "{CHOICE}, (ability_id: \"grant\", presentation: Fallback, definition: \
                 GrantActivatedAbilityToPermanents(filter: (kind: AnyPermanent), \
                 activated_abilities: [{}]))",
                MANA.replace("\"mana\"", "\"granted\"")
            ),
            MANA.to_string(),
        ),
        (
            "a trailing instruction",
            CHOICE.to_string(),
            MANA.replace("\")])", "\"), Draw(count: 1)])"),
        ),
    ] {
        assert!(
            load(&statics, &activated).is_err(),
            "{reason} must not load"
        );
    }
}

#[test]
fn issue_292_a_class_level_bar_cannot_read_a_chosen_color() {
    let class = |mana: &str| {
        let card = format!(
            r#"(id: "test_class", name: "Test Class", face_id: "test_class", mana_cost: "{{U}}",
                types: ["Enchantment", "Class"], static_abilities: [{CHOICE}],
                activated_abilities: [{MANA}],
                class_level_bars: [
                    (level: 2, level_ability: (ability_id: "level_2", presentation: Fallback,
                        costs: [Mana("{{U}}")], effect: [SetClassLevel(level: 2)],
                        timing: SorcerySpeed), activated_abilities: [{mana}]),
                    (level: 3, level_ability: (ability_id: "level_3", presentation: Fallback,
                        costs: [Mana("{{U}}")], effect: [SetClassLevel(level: 3)],
                        timing: SorcerySpeed)),
                ])"#
        );
        CardRegistry::from_chunks_and_tokens(&[&card], &[]).map_err(|error| error.to_string())
    };
    let bar_mana = MANA.replace("\"mana\"", "\"bar_mana\"");
    let fixed = bar_mana.replace(
        "ProduceManaOfChosenColor(link_id: \"color\")",
        "ProduceMana(options: [(c: 1)])",
    );
    class(&fixed).expect("a fixed mana ability in a level bar loads");
    let error = class(&bar_mana).expect_err("a level bar cannot read the choice");
    assert!(error.contains("printed directly"), "{error}");
}
