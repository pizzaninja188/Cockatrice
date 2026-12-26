use crate::format_catalog::Catalog;
use crate::format_validation::{validate, Deck, EngineCard, Format, Legality};
use serde_json::{json, Value};

const SUPPORTED: EngineCard<'static> = EngineCard::Supported { oracle_id: None };

fn card(name: &str, types: &str, identity: &[&str], text: &str) -> Value {
    json!({"oracle_id":name,"name":name,"type_line":types,"color_identity":identity,
        "oracle_text":text,"legalities":{"standard":"legal","commander":"legal"},"games":["paper"]})
}
fn records() -> Vec<Value> {
    vec![
        card("Forest", "Basic Land — Forest", &[], ""),
        card("Island", "Basic Land — Island", &[], ""),
        card("Green Commander", "Legendary Creature — Elf", &["G"], ""),
        card("Blue Commander", "Legendary Creature — Wizard", &["U"], ""),
        card("Bear", "Creature — Bear", &["G"], ""),
        card(
            "Rat Colony",
            "Creature — Rat",
            &["B"],
            "A deck can have any number of cards named Rat Colony.",
        ),
        card(
            "Nazgûl",
            "Creature — Wraith Knight",
            &["B"],
            "A deck can have up to nine cards named Nazgûl.",
        ),
    ]
}
fn catalog(records: Vec<Value>) -> Catalog {
    Catalog::from_records(records, "hash-one".into(), "2026-11-04".into()).unwrap()
}
fn standard() -> Deck {
    Deck {
        mainboard: vec!["Forest".into(); 60],
        ..Default::default()
    }
}
fn commander() -> Deck {
    Deck {
        mainboard: vec!["Forest".into(); 99],
        commanders: vec!["Green Commander".into()],
        ..Default::default()
    }
}

#[test]
fn tabletop_legality_is_independent_of_the_representative_printing() {
    let mut rows = records();
    for name in ["Lotus Petal", "Memory Jar"] {
        let mut row = card(name, "Artifact", &[], "");
        row["games"] = json!(["mtgo"]);
        row["legalities"]["standard"] = json!("not_legal");
        rows.push(row);
    }
    let mut digital_only = card("Digital-only card", "Artifact", &[], "");
    digital_only["games"] = json!(["arena"]);
    digital_only["legalities"] = json!({"standard":"not_legal", "commander":"not_legal"});
    rows.push(digital_only);
    let c = catalog(rows);

    let mut d = commander();
    d.mainboard[0] = "Lotus Petal".into();
    d.mainboard[1] = "Memory Jar".into();
    let report = validate(&c, Format::Commander, &d, |_| SUPPORTED);
    assert_eq!(report.legality, Legality::Legal, "{:?}", report.problems);
    assert!(report.engine_supported);

    d.mainboard[2] = "Digital-only card".into();
    assert_eq!(
        validate(&c, Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );

    let mut d = standard();
    d.mainboard[0] = "Lotus Petal".into();
    assert_eq!(
        validate(&c, Format::Standard, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );
}

#[test]
fn standard_counts_main_and_side_together_and_distinguishes_support() {
    let c = catalog(records());
    assert_eq!(
        validate(&c, Format::Standard, &standard(), |_| SUPPORTED).legality,
        Legality::Legal
    );
    let mut d = standard();
    d.mainboard.truncate(59);
    assert_eq!(
        validate(&c, Format::Standard, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );
    d = standard();
    d.mainboard[0..4].fill("Bear".into());
    d.sideboard.push("Bear".into());
    assert!(validate(&c, Format::Standard, &d, |_| SUPPORTED)
        .problems
        .iter()
        .any(|p| p.code == "copy_limit"));
    d = standard();
    d.sideboard = vec!["Island".into(); 16];
    assert_eq!(
        validate(&c, Format::Standard, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );
    let r = validate(&c, Format::Standard, &standard(), |_| {
        EngineCard::Unsupported
    });
    assert_eq!(r.legality, Legality::Legal);
    assert!(!r.engine_supported);
}
#[test]
fn banned_unknown_and_format_mismatch_are_not_successes() {
    let mut rows = records();
    rows[0]["legalities"]["standard"] = json!("banned");
    let c = catalog(rows);
    assert_eq!(
        validate(&c, Format::Standard, &standard(), |_| SUPPORTED).legality,
        Legality::Illegal
    );
    let c = catalog(records());
    let mut d = standard();
    d.mainboard[0] = "missing".into();
    assert_eq!(
        validate(&c, Format::Standard, &d, |_| SUPPORTED).legality,
        Legality::Unknown
    );
    d = standard();
    d.commanders.push("Green Commander".into());
    assert_eq!(
        validate(&c, Format::Standard, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );
}
#[test]
fn commander_counts_declarations_and_checks_singletons_identity_and_land_types() {
    let c = catalog(records());
    assert_eq!(
        validate(&c, Format::Commander, &commander(), |_| SUPPORTED).legality,
        Legality::Legal
    );
    let mut d = commander();
    d.mainboard[0] = "Island".into();
    assert!(validate(&c, Format::Commander, &d, |_| SUPPORTED)
        .problems
        .iter()
        .any(|p| p.code == "basic_land_identity"));
    d = commander();
    d.mainboard[0..2].fill("Bear".into());
    assert!(validate(&c, Format::Commander, &d, |_| SUPPORTED)
        .problems
        .iter()
        .any(|p| p.code == "copy_limit"));
    d = commander();
    d.mainboard[0] = "Blue Commander".into();
    assert!(validate(&c, Format::Commander, &d, |_| SUPPORTED)
        .problems
        .iter()
        .any(|p| p.code == "color_identity"));
    d = commander();
    d.sideboard.push("Forest".into());
    assert_eq!(
        validate(&c, Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );
    d = commander();
    d.commanders = vec!["Bear".into()];
    assert!(validate(&c, Format::Commander, &d, |_| SUPPORTED)
        .problems
        .iter()
        .any(|p| p.code == "commander_eligibility"));
}
#[test]
fn pair_permissions_are_typed_and_never_inferred_from_two_legendary_cards() {
    let mut d = commander();
    d.mainboard.pop();
    d.commanders.push("Blue Commander".into());
    let c = catalog(records());
    assert_eq!(
        validate(&c, Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );
    let mut rows = records();
    rows[2]["oracle_text"] = json!("Partner");
    rows[3]["oracle_text"] = json!("Partner");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Legal
    );
    let mut rows = records();
    rows[2]["oracle_text"] = json!("Partner—Friends forever");
    rows[3]["oracle_text"] = json!("Partner");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );
    let mut rows = records();
    rows[2]["oracle_text"] = json!("Partner with Blue Commander");
    rows[3]["oracle_text"] = json!("Partner with Green Commander");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Legal
    );
    let mut rows = records();
    rows[2]["oracle_text"] = json!("Choose a Background");
    rows[3]["type_line"] = json!("Legendary Enchantment — Background");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Legal
    );
}
#[test]
fn printed_commander_exceptions_and_unknown_pregame_choices_are_explicit() {
    let mut rows = records();
    rows[2]["type_line"] = json!("Legendary Planeswalker — Test");
    rows[2]["oracle_text"] = json!("Green Commander can be your commander.");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &commander(), |_| {
            SUPPORTED
        })
        .legality,
        Legality::Legal
    );
    let mut rows = records();
    rows[2]["oracle_text"] = json!("Choose a color before the game begins.");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &commander(), |_| {
            SUPPORTED
        })
        .legality,
        Legality::Unknown
    );
}
#[test]
fn printed_copy_exceptions_do_not_relax_other_cards() {
    let c = catalog(records());
    let mut d = standard();
    d.mainboard = vec!["Rat Colony".into(); 60];
    assert_eq!(
        validate(&c, Format::Standard, &d, |_| SUPPORTED).legality,
        Legality::Legal
    );
    d = standard();
    d.mainboard[0..9].fill("Nazgûl".into());
    assert_eq!(
        validate(&c, Format::Standard, &d, |_| SUPPORTED).legality,
        Legality::Legal
    );
    d.sideboard.push("Nazgûl".into());
    assert_eq!(
        validate(&c, Format::Standard, &d, |_| SUPPORTED).legality,
        Legality::Illegal
    );
}

#[test]
fn catalogue_provenance_and_unknown_status_fail_closed() {
    use sha2::{Digest, Sha256};
    use std::io::Write;
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    for record in records() {
        writeln!(encoder, "{}", record).unwrap();
    }
    let bytes = encoder.finish().unwrap();
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let parsed = Catalog::from_gzip(&bytes, &hash, "2026-11-04".into()).unwrap();
    assert_eq!(parsed.hash, hash);
    assert!(parsed.find(" forest ").is_some());
    assert!(Catalog::from_gzip(&bytes, "wrong", "2026-11-04".into()).is_err());
    let mut invalid = records();
    invalid[0]["legalities"]["standard"] = json!("unexpected");
    assert!(Catalog::from_records(invalid, "hash".into(), "date".into()).is_err());
}

#[test]
fn display_only_records_do_not_make_a_real_card_name_ambiguous() {
    let mut rows = records();
    let mut drowned = card(
        "Drowned",
        "Creature — Zombie",
        &["U", "B"],
        "{B}: Regenerate this creature.",
    );
    drowned["oracle_id"] = json!("3da87e58-6a4b-48c3-873c-bc654277d4df");
    let mut front = card("Drowned", "Card", &[], "(Theme color: {U}.)");
    front["oracle_id"] = json!("4808e39c-213b-4034-bbc4-f8450b82817d");
    front["layout"] = json!("front_card");
    let mut token = card("Bear", "Token Creature — Bear", &["G"], "");
    token["oracle_id"] = json!("bear-token");
    token["layout"] = json!("token");
    rows.extend([front.clone(), drowned.clone(), token]);
    let c = catalog(rows);
    let (id, found) = c.find("Drowned").expect("real Drowned resolves");
    assert_eq!(id, "3da87e58-6a4b-48c3-873c-bc654277d4df");
    assert_eq!(found.name, "Drowned");
    assert!(!c.cards.contains_key("4808e39c-213b-4034-bbc4-f8450b82817d"));
    assert_eq!(c.find("Bear").map(|(id, _)| id), Some("Bear"));
    assert!(!c.cards.contains_key("bear-token"));
    // Two real game cards sharing a name still fail closed.
    let mut other = drowned;
    other["oracle_id"] = json!("other-drowned");
    let c = catalog(vec![front, other, card("Drowned", "Creature", &[], "")]);
    assert!(c.find("Drowned").is_none());
}

#[test]
fn multi_face_aliases_share_copy_limits_and_all_face_identity() {
    let mut rows = records();
    let mut modal = card("Green Face // Blue Face", "", &["G", "U"], "");
    modal["layout"] = json!("modal_dfc");
    modal["card_faces"] = json!([
        {"name":"Green Face","type_line":"Creature — Elf","oracle_text":""},
        {"name":"Blue Face","type_line":"Land","oracle_text":""}
    ]);
    rows.push(modal);
    let c = catalog(rows);
    let mut d = standard();
    d.mainboard[0..4].fill("Green Face".into());
    d.sideboard.push("Blue Face".into());
    assert!(validate(&c, Format::Standard, &d, |_| SUPPORTED)
        .problems
        .iter()
        .any(|p| p.code == "copy_limit"));
    d = commander();
    d.mainboard[0] = "Green Face".into();
    assert!(validate(&c, Format::Commander, &d, |_| SUPPORTED)
        .problems
        .iter()
        .any(|p| p.code == "color_identity"));
}

#[test]
fn doctor_pair_and_spacecraft_eligibility_follow_construction_characteristics() {
    let mut d = commander();
    d.mainboard.pop();
    d.commanders.push("Blue Commander".into());
    let mut rows = records();
    rows[2]["type_line"] = json!("Legendary Creature — Time Lord Doctor");
    rows[3]["oracle_text"] = json!("Doctor's companion");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Legal
    );
    let mut rows = records();
    rows[2]["type_line"] = json!("Legendary Artifact — Spacecraft");
    assert_eq!(
        validate(
            &catalog(rows.clone()),
            Format::Commander,
            &commander(),
            |_| SUPPORTED
        )
        .legality,
        Legality::Illegal
    );
    rows[2]["power"] = json!("6");
    rows[2]["toughness"] = json!("6");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &commander(), |_| {
            SUPPORTED
        })
        .legality,
        Legality::Legal
    );
}

#[test]
fn legendary_vehicles_and_partner_permissions_have_distinct_eligibility_rules() {
    let mut rows = records();
    rows[2]["type_line"] = json!("Legendary Artifact — Vehicle");
    assert_eq!(
        validate(&catalog(rows), Format::Commander, &commander(), |_| {
            SUPPORTED
        })
        .legality,
        Legality::Legal
    );
    let mut rows = records();
    rows[2]["type_line"] = json!("Legendary Artifact");
    rows[2]["oracle_text"] = json!("Partner");
    rows[3]["type_line"] = json!("Legendary Enchantment");
    rows[3]["oracle_text"] = json!("Partner");
    let c = catalog(rows);
    assert_eq!(
        validate(&c, Format::Commander, &commander(), |_| SUPPORTED).legality,
        Legality::Illegal
    );
    let mut d = commander();
    d.mainboard.pop();
    d.commanders.push("Blue Commander".into());
    assert_eq!(
        validate(&c, Format::Commander, &d, |_| SUPPORTED).legality,
        Legality::Legal
    );
}

#[test]
fn a_name_shared_by_two_game_cards_resolves_only_through_the_engine_pin() {
    // Red Herring (Oracle f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29, Standard-legal) shares its name
    // with a Mystery Booster 2 playtest card (Oracle 0e99efaf-6402-44c5-ae8b-1f5bb1b68333).
    const REAL: &str = "f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29";
    const PLAYTEST: &str = "0e99efaf-6402-44c5-ae8b-1f5bb1b68333";
    let mut real = card(
        "Red Herring",
        "Artifact Creature — Clue Fish",
        &["R"],
        "Haste",
    );
    real["oracle_id"] = json!(REAL);
    let mut playtest = card(
        "Red Herring",
        "Creature — Fish",
        &["R"],
        "{1}{U}: Exchange.",
    );
    playtest["oracle_id"] = json!(PLAYTEST);
    playtest["legalities"] = json!({"standard":"not_legal","commander":"not_legal"});
    let mut rows = records();
    rows.extend([playtest, real]);
    let c = catalog(rows);
    assert!(
        c.find("Red Herring").is_none(),
        "an unpinned shared name fails closed"
    );
    assert_eq!(
        c.find_pinned("red herring", REAL).map(|(id, _)| id),
        Some(REAL)
    );
    assert!(
        c.find_pinned("Forest", REAL).is_none(),
        "a pin never crosses names"
    );

    let mut d = standard();
    d.mainboard.truncate(56);
    d.mainboard.extend(vec!["Red Herring".to_string(); 4]);
    let unpinned = validate(&c, Format::Standard, &d, |_| SUPPORTED);
    assert_eq!(unpinned.legality, Legality::Unknown);
    assert!(unpinned
        .problems
        .iter()
        .any(|p| p.code == "unknown_card" && p.card_name == "Red Herring"));
    let pinned = |pin: &'static str| {
        move |name: &str| EngineCard::Supported {
            oracle_id: (name == "Red Herring").then_some(pin),
        }
    };
    let report = validate(&c, Format::Standard, &d, pinned(REAL));
    assert_eq!(report.legality, Legality::Legal, "{:?}", report.problems);
    let playtest = validate(&c, Format::Standard, &d, pinned(PLAYTEST));
    assert_eq!(
        playtest.legality,
        Legality::Illegal,
        "the pinned playtest identity is judged by its own legality"
    );
}

fn two_faced(layout: &str, name: &str) -> Value {
    let mut row = card(name, "", &["U"], "");
    row["layout"] = json!(layout);
    row["card_faces"] = name
        .split(" // ")
        .map(|face| json!({"name":face,"type_line":"Instant","oracle_text":""}))
        .collect();
    row
}

#[test]
fn a_full_card_name_outranks_face_aliases_in_any_record_order() {
    let brainstorm = card("Brainstorm", "Instant", &["U"], "");
    let bind = card("Bind", "Instant", &["G"], "");
    let mut rows = vec![
        brainstorm,
        two_faced("prepare", "Harmonized Trio // Brainstorm"),
        bind,
        two_faced("split", "Bind // Liberate"),
        two_faced("split", "Start // Fire"),
        two_faced("split", "Fire // Ice"),
        two_faced("prepare", "Theorix Metamage // Omit Variables"),
    ];
    for _ in 0..2 {
        let c = catalog(rows.clone());
        let found = |name: &str| c.find(name).map(|(id, _)| id);
        assert_eq!(found("Brainstorm"), Some("Brainstorm"));
        assert_eq!(
            found("Harmonized Trio"),
            Some("Harmonized Trio // Brainstorm")
        );
        assert_eq!(found("Bind"), Some("Bind"));
        assert_eq!(found("Liberate"), Some("Bind // Liberate"), "unique alias");
        assert_eq!(found("Fire"), None, "an alias of two records is ambiguous");
        assert_eq!(
            found("Omit Variables"),
            None,
            "an inset spell name never denotes its card"
        );
        assert_eq!(
            c.find_pinned("Fire", "Fire // Ice").map(|(id, _)| id),
            Some("Fire // Ice"),
            "a pin selects among shared aliases"
        );
        rows.reverse();
    }
}

#[test]
fn a_commander_deck_with_names_reused_by_inset_spells_is_legal() {
    let mut rows = records();
    for name in ["Brainstorm", "Careful Study"] {
        rows.push(card(name, "Instant", &["U"], ""));
    }
    rows.push(two_faced("prepare", "Harmonized Trio // Brainstorm"));
    rows.push(two_faced("prepare", "Spellbook Seeker // Careful Study"));
    let mut d = Deck {
        mainboard: vec!["Island".into(); 99],
        commanders: vec!["Blue Commander".into()],
        ..Default::default()
    };
    d.mainboard[0] = "Brainstorm".into();
    d.mainboard[1] = "Careful Study".into();
    let report = validate(&catalog(rows), Format::Commander, &d, |_| SUPPORTED);
    assert_eq!(report.legality, Legality::Legal, "{:?}", report.problems);
}
