//! Issue #292: the reviewed mappings of the chosen-color permanents, and the registry's checks on
//! the link between the choice and what reads it.
use tricerules_cards::primitives::{LinkedChoiceQuality, SpellEffectKind, StaticAbilityDef};
use tricerules_cards::{AbilityCost, AbilitySourceZone, CardFace, CardRegistry, Keyword};

type Row = (
    &'static str,
    &'static str,
    &'static [&'static str],
    &'static [Keyword],
);

const LANDS: [Row; 8] = [
    (
        "crossroads_village",
        "Crossroads Village",
        &["Land", "Town"],
        &[],
    ),
    ("uncharted_haven", "Uncharted Haven", &["Land"], &[]),
    ("mirage_mesa", "Mirage Mesa", &["Land", "Desert"], &[]),
    ("night_market", "Night Market", &["Land"], &[]),
    (
        "valgavoths_lair",
        "Valgavoth's Lair",
        &["Enchantment", "Land"],
        &[Keyword::Hexproof],
    ),
    ("edgewall_inn", "Edgewall Inn", &["Land"], &[]),
    ("sunken_citadel", "Sunken Citadel", &["Land", "Cave"], &[]),
    ("tarnation_vista", "Tarnation Vista", &["Land"], &[]),
];

fn face(id: &str) -> &'static CardFace {
    tricerules_cards::registry::global()
        .get(id)
        .unwrap_or_else(|| panic!("{id} is implemented"))
        .primary_face()
}

#[test]
fn issue_292_lands_map_their_printed_identity() {
    let registry = tricerules_cards::registry::global();
    for (id, name, types, keywords) in LANDS {
        assert_eq!(registry.id_for_name(name), Some(id));
        let definition = registry.get(id).unwrap();
        assert_eq!(definition.faces.len(), 1, "{id}");
        assert!(
            definition.color_identity().is_empty(),
            "{id}: \"the chosen color\" prints no mana symbol (CR 903.4)"
        );
        let face = face(id);
        assert_eq!(face.types, types, "{id}");
        assert_eq!(face.keywords, keywords, "{id}");
        assert_eq!(face.mana_cost.to_string(), "", "{id}");
        assert!(
            matches!(
                face.static_abilities
                    .iter()
                    .map(|ability| &ability.definition)
                    .collect::<Vec<_>>()
                    .as_slice(),
                [
                    StaticAbilityDef::EntersTapped { .. },
                    StaticAbilityDef::AsEntersChoose {
                        quality: LinkedChoiceQuality::Color,
                        ..
                    }
                ]
            ),
            "{id}"
        );
        let mana = &face.activated_abilities[0];
        assert!(mana.is_mana_ability(), "{id}");
        assert_eq!(mana.costs, [AbilityCost::Tap], "{id}");
        assert!(
            matches!(
                mana.effect.as_slice(),
                [SpellEffectKind::ProduceManaOfChosenColor {
                    amount: 1,
                    restriction: None,
                    ..
                }]
            ),
            "{id}"
        );
        let others = match id {
            "night_market" | "edgewall_inn" | "sunken_citadel" | "tarnation_vista" => 1,
            _ => 0,
        };
        assert_eq!(face.activated_abilities.len(), 1 + others, "{id}");
    }
}

#[test]
fn issue_292_second_abilities_keep_their_printed_shape() {
    let cycling = &face("night_market").activated_abilities[1];
    assert_eq!(cycling.source_zone, AbilitySourceZone::Hand);
    assert!(
        matches!(cycling.costs.as_slice(), [AbilityCost::Mana(cost), AbilityCost::DiscardSelf]
        if cost.to_string() == "{3}")
    );
    let inn = &face("edgewall_inn").activated_abilities[1];
    assert!(
        matches!(inn.costs.as_slice(), [AbilityCost::Mana(cost), AbilityCost::Tap,
        AbilityCost::SacrificeSelf] if cost.to_string() == "{3}")
    );
    assert!(!inn.is_mana_ability());
    let citadel = &face("sunken_citadel").activated_abilities[1];
    assert!(citadel.is_mana_ability());
    assert_eq!(citadel.costs, [AbilityCost::Tap]);
    assert!(citadel
        .mana_restriction()
        .is_some_and(|restriction| restriction.cast_spell.is_empty()
            && !restriction.activate_any_ability
            && !restriction.all_nonspell_costs
            && restriction.activate_ability.len() == 1));
    let vista = &face("tarnation_vista").activated_abilities[1];
    assert!(vista.is_mana_ability());
    assert!(matches!(vista.costs.as_slice(),
        [AbilityCost::Mana(cost), AbilityCost::Tap] if cost.to_string() == "{1}"));
}

#[test]
fn issue_292_heraldic_banner_links_both_readers_to_its_choice() {
    let face = face("heraldic_banner");
    assert_eq!(face.mana_cost.to_string(), "{3}");
    assert_eq!(face.types, ["Artifact"]);
    let [choice, anthem] = face.static_abilities.as_slice() else {
        panic!("two static abilities");
    };
    let StaticAbilityDef::AsEntersChoose {
        quality: LinkedChoiceQuality::Color,
        link_id,
    } = &choice.definition
    else {
        panic!("a color choice");
    };
    assert!(matches!(&anthem.definition, StaticAbilityDef::AnthemPt {
        filter, condition: None, delta_power: 1, delta_toughness: 0 }
            if filter.matching.source_chosen_quality.as_ref() == Some(link_id)));
    assert!(matches!(
        face.activated_abilities[0].effect.as_slice(),
        [SpellEffectKind::ProduceManaOfChosenColor { link_id: reader, amount: 1, .. }]
            if reader == link_id
    ));
}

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

#[test]
fn issue_292_fingerprints_match_the_pinned_oracle_text() {
    let fingerprints = include_str!("../presentation/oracle_fingerprints.tsv");
    for (id, name) in LANDS
        .iter()
        .map(|(id, name, ..)| (*id, *name))
        .chain([("heraldic_banner", "Heraldic Banner")])
    {
        let row = fingerprints
            .lines()
            .find(|line| line.starts_with(&format!("{id}\t")))
            .unwrap_or_else(|| panic!("missing fingerprint row for {id}"));
        let fields: Vec<&str> = row.split('\t').collect();
        assert_eq!(fields.len(), 5, "{id}");
        assert_eq!(fields[1], name, "{id}");
        assert_eq!(fields[2], id, "{id}");
        assert_eq!(fields[4].len(), 64, "{id}");
    }
}
