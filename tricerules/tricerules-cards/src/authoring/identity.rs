//! Printed-identity check: every shipped card against its pinned Oracle bulk record.
//!
//! This compares the printed characteristics a definition copies from its source: card and face
//! names, layout, mana cost, type line, power, toughness, loyalty, defense and color indicator.
//! It says nothing about whether the authored abilities implement the card's text.
//!
//! Card RON stays complete on its own. Only this offline tool reads the bulk file.

use super::{parse_type_line, source_faces, source_layout, str_field};
use crate::{slugify, CardDefinition, CardRegistry, Color};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// One printed field whose authored value differs from the pinned source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Mismatch {
    pub card_id: String,
    /// `name`, `id`, `oracle_id`, `source`, `layout` or `faces` for the whole card, otherwise
    /// `face N <field>`.
    pub field: String,
    pub authored: String,
    pub source: String,
}

impl std::fmt::Display for Mismatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}: {}: authored {}, source {}",
            self.card_id, self.field, self.authored, self.source
        )
    }
}

#[derive(Debug, Default, Serialize)]
pub struct IdentityReport {
    /// Card definitions compared. Token templates have no pinned card record and are not counted.
    pub checked: usize,
    pub mismatches: Vec<Mismatch>,
}

/// Bulk records that can be a shipped card's source, grouped by exact printed name.
#[derive(Debug, Default)]
pub struct IdentitySources {
    by_name: HashMap<String, Vec<Value>>,
}

impl IdentitySources {
    /// Keep a record only when a shipped card has its name. Tokens, art cards and other
    /// display-only records are never a card's source.
    pub fn add(&mut self, registry: &CardRegistry, card: Value) {
        let name = str_field(&card, "name").trim();
        if crate::is_non_game_layout(str_field(&card, "layout"))
            || registry
                .get(&slugify(name))
                .is_none_or(|definition| definition.name != name)
        {
            return;
        }
        self.by_name.entry(name.to_string()).or_default().push(card);
    }

    /// The one record for `definition`: its pinned Oracle id, or its unambiguous printed name.
    fn select(&self, definition: &CardDefinition) -> Result<&Value, Box<Mismatch>> {
        let records = self
            .by_name
            .get(&definition.name)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let selected = records
            .iter()
            .filter(|card| {
                definition
                    .oracle_id
                    .as_ref()
                    .is_none_or(|pin| pin.as_str() == str_field(card, "oracle_id"))
            })
            .collect::<Vec<_>>();
        match selected.as_slice() {
            [card] => Ok(card),
            [] => Err(Box::new(mismatch(
                definition,
                "source",
                match &definition.oracle_id {
                    Some(pin) => format!("{:?} pinned to {pin}", definition.name),
                    None => format!("{:?}", definition.name),
                },
                "no such record".into(),
            ))),
            several => Err(Box::new(mismatch(
                definition,
                "source",
                format!("{:?} with no oracle_id pin", definition.name),
                format!(
                    "{} records: {}",
                    several.len(),
                    several
                        .iter()
                        .map(|card| str_field(card, "oracle_id"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ))),
        }
    }
}

pub fn load_sources(input: &Path, registry: &CardRegistry) -> Result<IdentitySources, String> {
    let mut sources = IdentitySources::default();
    super::source::for_each_gzipped_jsonl(input, |card| {
        sources.add(registry, card);
        true
    })?;
    Ok(sources)
}

/// Compare every card definition. Nothing is exempt: a card whose record is missing, ambiguous
/// or has an unsupported layout is itself a mismatch.
pub fn check(registry: &CardRegistry, sources: &IdentitySources) -> IdentityReport {
    let mut report = IdentityReport::default();
    let mut definitions = registry
        .definitions()
        .filter(|definition| !registry.is_token(&definition.id))
        .collect::<Vec<_>>();
    definitions.sort_by(|left, right| left.id.cmp(&right.id));
    for definition in definitions {
        report.checked += 1;
        match sources.select(definition) {
            Ok(source) => report.mismatches.extend(compare(definition, source)),
            Err(problem) => report.mismatches.push(*problem),
        }
    }
    report
}

fn mismatch(
    definition: &CardDefinition,
    field: &str,
    authored: String,
    source: String,
) -> Mismatch {
    Mismatch {
        card_id: definition.id.clone(),
        field: field.to_string(),
        authored,
        source,
    }
}

fn shown(value: Option<i64>) -> String {
    value.map_or_else(|| "none".into(), |value| value.to_string())
}

/// WUBRG order, so a different spelling order is not a mismatch.
fn source_colors(value: &Value) -> Option<Vec<String>> {
    let mut colors = value
        .get("color_indicator")?
        .as_array()?
        .iter()
        .map(|color| color.as_str().unwrap_or("invalid").to_string())
        .collect::<Vec<_>>();
    colors.sort_by_key(|color| "WUBRG".find(color.as_str()));
    Some(colors)
}

fn authored_colors(colors: &[Color]) -> Vec<String> {
    let mut colors = colors.to_vec();
    colors.sort_by_key(|color| *color as u8);
    colors
        .into_iter()
        .map(|color| {
            match color {
                Color::White => "W",
                Color::Blue => "U",
                Color::Black => "B",
                Color::Red => "R",
                Color::Green => "G",
            }
            .to_string()
        })
        .collect()
}

/// Every printed field of `definition` that differs from `source`.
///
/// A source power, toughness, loyalty or defense that is not an integer (`*`, `1+*`, `X`) has no
/// printed number to copy, so the authored field must be absent. For power and toughness the face
/// must also define the value with a characteristic-defining ability (CR 604.3); otherwise the
/// card would silently have no power or toughness.
pub fn compare(definition: &CardDefinition, source: &Value) -> Vec<Mismatch> {
    let mut found = Vec::new();
    let mut differ = |field: &str, authored: String, expected: String| {
        if authored != expected {
            found.push(mismatch(definition, field, authored, expected));
        }
    };
    let name = str_field(source, "name").trim();
    differ("name", definition.name.clone(), name.to_string());
    differ("id", definition.id.clone(), slugify(name));
    if let Some(pin) = &definition.oracle_id {
        let id = str_field(source, "oracle_id").trim();
        differ("oracle_id", pin.to_string(), id.to_string());
    }
    differ(
        "layout",
        format!("{:?}", definition.layout),
        match source_layout(source) {
            Ok(expected) => format!("{:?}", expected.layout),
            Err(error) => error,
        },
    );
    let faces = source_faces(source);
    differ(
        "faces",
        definition.faces.len().to_string(),
        faces.len().to_string(),
    );
    for (index, (authored, source)) in definition.faces.iter().zip(&faces).enumerate() {
        let mut face = |field: &str, authored: String, expected: String| {
            differ(&format!("face {index} {field}"), authored, expected);
        };
        face("name", authored.name.clone(), source.name.to_string());
        face(
            "mana_cost",
            authored.mana_cost.to_string(),
            str_field(source.value, "mana_cost").to_string(),
        );
        let (supertypes, mut types, subtypes) =
            parse_type_line(str_field(source.value, "type_line"));
        types.extend(subtypes);
        face(
            "supertypes",
            authored.supertypes.join(" "),
            supertypes.join(" "),
        );
        face("types", authored.types.join(" "), types.join(" "));
        for (field, value) in [
            ("power", authored.power.map(i64::from)),
            ("toughness", authored.toughness.map(i64::from)),
            ("loyalty", authored.loyalty.map(i64::from)),
            ("defense", authored.defense.map(i64::from)),
        ] {
            let printed = source.value.get(field).and_then(Value::as_str);
            let number = printed.and_then(|text| text.parse::<i64>().ok());
            match (printed, number) {
                (Some(text), None) => {
                    let defined = !matches!(field, "power" | "toughness")
                        || !authored.characteristic_defining_abilities.is_empty();
                    if value.is_some() || !defined {
                        face(
                            field,
                            match value {
                                Some(value) => value.to_string(),
                                None => "none, with no characteristic-defining ability".into(),
                            },
                            format!("{text} (no printed number)"),
                        );
                    }
                }
                _ => face(field, shown(value), shown(number)),
            }
        }
        let show = |colors: Option<Vec<String>>| {
            colors.map_or_else(|| "none".to_string(), |colors| colors.concat())
        };
        face(
            "color_indicator",
            show(authored.color_indicator.as_deref().map(authored_colors)),
            show(source_colors(source.value)),
        );
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const PIN: &str = "0b5a6c8e-0d1f-4b8f-9b9a-2d0c4c2f1a11";

    fn registry(ron: &str) -> CardRegistry {
        crate::registry::from_authoring_draft(ron).expect("fixture card loads")
    }

    fn creature() -> (CardRegistry, Value) {
        let ron = format!(
            r#"(id: "identity_beast", name: "Identity Beast", face_id: "identity_beast",
                oracle_id: "{PIN}", mana_cost: "{{1}}{{G}}", supertypes: ["Legendary"],
                types: ["Creature", "Beast"], power: 2, toughness: -1,
                color_indicator: [Red, Green])"#
        );
        let source = json!({
            "name": "Identity Beast", "oracle_id": PIN, "layout": "normal",
            "mana_cost": "{1}{G}", "type_line": "Legendary Creature — Beast",
            "power": "2", "toughness": "-1", "color_indicator": ["G", "R"]
        });
        (registry(&ron), source)
    }

    fn fields(registry: &CardRegistry, id: &str, source: &Value) -> Vec<String> {
        compare(registry.get(id).expect("fixture"), source)
            .into_iter()
            .map(|mismatch| mismatch.field)
            .collect()
    }

    #[test]
    fn a_matching_card_has_no_mismatch_and_color_order_does_not_matter() {
        let (registry, source) = creature();
        assert_eq!(
            fields(&registry, "identity_beast", &source),
            Vec::<String>::new()
        );
    }

    /// One wrong source value per field must be reported as exactly that field.
    #[test]
    fn a_wrong_value_is_caught_in_each_creature_field() {
        let (registry, source) = creature();
        for (key, wrong, expected) in [
            ("oracle_id", json!("other"), "oracle_id"),
            ("layout", json!("split"), "layout"),
            ("mana_cost", json!("{2}{G}"), "face 0 mana_cost"),
            ("type_line", json!("Creature — Beast"), "face 0 supertypes"),
            (
                "type_line",
                json!("Legendary Creature — Bear"),
                "face 0 types",
            ),
            (
                "type_line",
                json!("Legendary Artifact Creature — Beast"),
                "face 0 types",
            ),
            ("power", json!("3"), "face 0 power"),
            ("toughness", json!("1"), "face 0 toughness"),
            ("loyalty", json!("3"), "face 0 loyalty"),
            ("defense", json!("3"), "face 0 defense"),
            ("color_indicator", json!(["G"]), "face 0 color_indicator"),
            ("color_indicator", json!(null), "face 0 color_indicator"),
        ] {
            let mut changed = source.clone();
            changed[key] = wrong.clone();
            assert_eq!(
                fields(&registry, "identity_beast", &changed),
                [expected],
                "{key} = {wrong}"
            );
        }
        let mut renamed = source.clone();
        renamed["name"] = json!("Identity Bear");
        assert_eq!(
            fields(&registry, "identity_beast", &renamed),
            ["name", "id", "face 0 name"]
        );
    }

    #[test]
    fn authored_loyalty_and_defense_are_compared() {
        for (types, type_line, field) in [
            (
                r#"["Planeswalker", "Jace"]"#,
                "Planeswalker — Jace",
                "loyalty",
            ),
            (r#"["Battle", "Siege"]"#, "Battle — Siege", "defense"),
        ] {
            let registry = registry(&format!(
                r#"(id: "identity_probe", name: "Identity Probe", face_id: "identity_probe",
                    mana_cost: "{{2}}", types: {types}, {field}: 4)"#
            ));
            let mut source = json!({
                "name": "Identity Probe", "layout": "normal", "mana_cost": "{2}",
                "type_line": type_line
            });
            source[field] = json!("4");
            assert!(fields(&registry, "identity_probe", &source).is_empty());
            source[field] = json!("5");
            assert_eq!(
                fields(&registry, "identity_probe", &source),
                [format!("face 0 {field}")]
            );
        }
    }

    #[test]
    fn a_wrong_back_face_or_face_count_is_caught() {
        let registry = registry(
            r#"(id: "delta_echo", name: "Delta // Echo", layout: Split, faces: [
                (name: "Delta", face_id: "delta", mana_cost: "{1}{U}", types: ["Instant"]),
                (name: "Echo", face_id: "echo", mana_cost: "{2}{U}", types: ["Sorcery"])])"#,
        );
        let id = slugify("Delta // Echo");
        let source = json!({"name": "Delta // Echo", "layout": "split", "card_faces": [
            {"name": "Delta", "mana_cost": "{1}{U}", "type_line": "Instant"},
            {"name": "Echo", "mana_cost": "{2}{U}", "type_line": "Sorcery"}]});
        assert!(fields(&registry, &id, &source).is_empty());
        let mut back = source.clone();
        back["card_faces"][1]["mana_cost"] = json!("{3}{U}");
        assert_eq!(fields(&registry, &id, &back), ["face 1 mana_cost"]);
        let mut one_face = source;
        one_face["card_faces"].as_array_mut().unwrap().pop();
        assert_eq!(fields(&registry, &id, &one_face), ["faces"]);
    }

    #[test]
    fn a_non_numeric_value_needs_an_absent_field_and_a_defining_ability() {
        let source = json!({"name": "Identity Probe", "layout": "normal", "mana_cost": "{2}",
            "type_line": "Creature — Beast", "power": "*", "toughness": "2"});
        let probe = |fields: &str| {
            registry(&format!(
                r#"(id: "identity_probe", name: "Identity Probe", face_id: "identity_probe",
                    mana_cost: "{{2}}", types: ["Creature", "Beast"], toughness: 2, {fields})"#
            ))
        };
        for wrong in ["power: 0", ""] {
            assert_eq!(
                fields(&probe(wrong), "identity_probe", &source),
                ["face 0 power"],
                "{wrong:?}"
            );
        }
    }

    #[test]
    fn a_missing_or_ambiguous_record_is_reported_and_a_pin_selects_one() {
        let ron = |pin: &str| {
            registry(&format!(
                r#"(id: "identity_probe", name: "Identity Probe", face_id: "identity_probe",
                    {pin} mana_cost: "{{2}}", types: ["Artifact"])"#
            ))
        };
        let record = |oracle_id: &str, layout: &str| {
            json!({"name": "Identity Probe", "oracle_id": oracle_id, "layout": layout,
                "mana_cost": "{2}", "type_line": "Artifact"})
        };
        let run = |registry: &CardRegistry, records: &[Value]| {
            let mut sources = IdentitySources::default();
            for record in records {
                sources.add(registry, record.clone());
            }
            let report = check(registry, &sources);
            assert_eq!(report.checked, 1);
            report
                .mismatches
                .into_iter()
                .map(|mismatch| mismatch.field)
                .collect::<Vec<_>>()
        };
        let unpinned = ron("");
        assert_eq!(run(&unpinned, &[]), ["source"]);
        // A same-name token is never the card's source.
        assert_eq!(run(&unpinned, &[record(PIN, "token")]), ["source"]);
        let both = [record(PIN, "normal"), record("other", "normal")];
        assert_eq!(run(&unpinned, &both), ["source"]);
        assert!(run(&ron(&format!("oracle_id: {PIN:?},")), &both).is_empty());
    }
}
