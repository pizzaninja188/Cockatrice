//! Offline tools only. Similarity, drafts and research freshness never confer admission.
use crate::{card_def::RawCardDefinition, CardFaceId, CardRegistry, Color, Layout, ManaCost};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

pub mod batch;
pub mod identity;
pub mod presentation_audit;
pub mod scaffold;
pub mod source;

pub use source::{bucket, hash_file};

const SUPERTYPES: &[&str] = &["Basic", "Legendary", "Snow", "World", "Ongoing", "Host"];

pub fn str_field<'a>(card: &'a Value, key: &str) -> &'a str {
    card.get(key).and_then(Value::as_str).unwrap_or("")
}

pub fn normalize_name(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Splits an MTG type line into (supertypes, card types, subtypes).
pub fn parse_type_line(type_line: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
    let (left, right) = match type_line.split_once('—') {
        Some((left, right)) => (left, right),
        None => (type_line, ""),
    };
    let mut supertypes = Vec::new();
    let mut types = Vec::new();
    for token in left.split_whitespace() {
        if SUPERTYPES.contains(&token) {
            supertypes.push(token.to_string());
        } else {
            types.push(token.to_string());
        }
    }
    let subtypes = right.split_whitespace().map(str::to_string).collect();
    (supertypes, types, subtypes)
}

/// One printed face of an Oracle bulk record: its `card_faces` entry, or the record itself for a
/// single-face card.
pub(crate) struct SourceFace<'a> {
    pub(crate) value: &'a Value,
    pub(crate) name: &'a str,
}

pub(crate) fn source_faces(card: &Value) -> Vec<SourceFace<'_>> {
    match card.get("card_faces").and_then(Value::as_array) {
        Some(faces) if !faces.is_empty() => faces
            .iter()
            .map(|face| SourceFace {
                value: face,
                name: str_field(face, "name"),
            })
            .collect(),
        _ => vec![SourceFace {
            value: card,
            name: str_field(card, "name"),
        }],
    }
}

/// A single-face Scryfall layout whose rules treatment lives in face fields rather than in
/// [`Layout`]: the definition is authored with the [`Layout::Normal`] model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleFaceTreatment {
    /// CR 720: Case enchantments.
    Case,
    /// CR 717: Class enchantments.
    Class,
    /// CR 719: the alternative cost and P/T live in `CardFace::prototype`.
    Prototype,
    /// CR 715: Saga chapter abilities.
    Saga,
}

/// The authored definition model an Oracle bulk record requires. Every authoring tool classifies
/// Scryfall's `layout` string through [`source_layout`], so review, scaffold and clone cannot
/// disagree about which [`Layout`] a source needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceLayout {
    pub layout: Layout,
    pub treatment: Option<SingleFaceTreatment>,
}

/// Classifies an Oracle bulk record's Scryfall `layout`, failing closed for display-only layouts,
/// layouts the definition model does not represent, and malformed Adventure/Omen face data.
pub fn source_layout(card: &Value) -> Result<SourceLayout, String> {
    let plain = |layout| {
        Ok(SourceLayout {
            layout,
            treatment: None,
        })
    };
    let treated = |treatment| {
        Ok(SourceLayout {
            layout: Layout::Normal,
            treatment: Some(treatment),
        })
    };
    match str_field(card, "layout") {
        "normal" => plain(Layout::Normal),
        "case" => treated(SingleFaceTreatment::Case),
        "class" => treated(SingleFaceTreatment::Class),
        "prototype" => treated(SingleFaceTreatment::Prototype),
        "saga" => treated(SingleFaceTreatment::Saga),
        // Scryfall transports Rooms (CR 709.5) with layout "split"; their subtype tells them apart.
        "split" => {
            let is_room = card
                .get("card_faces")
                .and_then(Value::as_array)
                .is_some_and(|faces| {
                    !faces.is_empty()
                        && faces.iter().all(|face| {
                            parse_type_line(str_field(face, "type_line"))
                                .2
                                .iter()
                                .any(|subtype| subtype == "Room")
                        })
                });
            plain(if is_room { Layout::Room } else { Layout::Split })
        }
        "modal_dfc" => plain(Layout::ModalDfc),
        "transform" => plain(Layout::Transform),
        "flip" => plain(Layout::Flip),
        "prepare" => plain(Layout::Preparation),
        // Scryfall transports Omen cards (CR 721) with layout "adventure". Classify by the exact
        // back-face subtype and fail closed when the face data is absent or malformed.
        "adventure" => {
            let faces = card
                .get("card_faces")
                .and_then(Value::as_array)
                .filter(|faces| faces.len() == 2)
                .ok_or("adventure layout requires exactly two card_faces")?;
            let back_type_line = str_field(&faces[1], "type_line").trim();
            if back_type_line.is_empty() {
                return Err("adventure layout back face is missing type_line".into());
            }
            let is_omen = parse_type_line(back_type_line)
                .2
                .iter()
                .any(|subtype| subtype == "Omen");
            plain(if is_omen {
                Layout::Omen
            } else {
                Layout::Adventure
            })
        }
        other => Err(format!("unsupported source layout {other:?}")),
    }
}

/// The printed color indicator (CR 204), or `None` when the source has none.
fn source_color_indicator(face: &Value) -> Result<Option<Vec<Color>>, String> {
    let Some(colors) = face.get("color_indicator").filter(|value| !value.is_null()) else {
        return Ok(None);
    };
    colors
        .as_array()
        .ok_or("invalid source color_indicator")?
        .iter()
        .map(|color| match color.as_str() {
            Some("W") => Ok(Color::White),
            Some("U") => Ok(Color::Blue),
            Some("B") => Ok(Color::Black),
            Some("R") => Ok(Color::Red),
            Some("G") => Ok(Color::Green),
            _ => Err(format!("invalid source color {color}")),
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn canonical_face_id(name: &str) -> Result<CardFaceId, String> {
    let mut id = String::new();
    let mut separator_pending = false;
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            if separator_pending && !id.is_empty() {
                id.push('_');
            }
            id.push(character.to_ascii_lowercase());
            separator_pending = false;
        } else {
            separator_pending = true;
        }
    }
    CardFaceId::new(id)
}

pub fn ron_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for entry in fs::read_dir(root).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_symlink() {
            return Err("authoring inputs must not contain symlinks".into());
        }
        if kind.is_dir() {
            files.extend(ron_files(&entry.path())?);
        } else if entry.path().extension().is_some_and(|x| x == "ron") {
            files.push(entry.path());
        }
    }
    files.sort();
    Ok(files)
}

pub fn raw_card(text: &str) -> Result<RawCardDefinition, String> {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
        .from_str(text)
        .map_err(|e| e.to_string())
}

/// Read current files, never the binary's embedded snapshot. Draft collisions fail closed.
pub fn load_registry(data: &Path, drafts: &[PathBuf]) -> Result<CardRegistry, String> {
    let mut cards = Vec::new();
    let mut tokens = Vec::new();
    for path in ron_files(data)? {
        let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        if path.strip_prefix(data).unwrap().starts_with("tokens") {
            tokens.push(text);
        } else {
            cards.push(text);
        }
    }
    for path in drafts {
        cards.push(fs::read_to_string(path).map_err(|e| e.to_string())?);
    }
    let registry = CardRegistry::from_chunks_and_tokens(
        &cards.iter().map(String::as_str).collect::<Vec<_>>(),
        &tokens.iter().map(String::as_str).collect::<Vec<_>>(),
    )
    .map_err(|e| e.to_string())?;
    for card in registry.definitions() {
        if card.id != crate::slugify(&card.name) {
            return Err(format!("noncanonical card id: {}", card.id));
        }
    }
    Ok(registry)
}

/// Structural feature paths preserve variant, subject, target and cost distinctions.
/// Numeric magnitudes are omitted for ranking; reviewers inspect their actual values.
pub fn features(value: &Value) -> BTreeSet<String> {
    fn walk(value: &Value, path: &str, out: &mut BTreeSet<String>) {
        match value {
            Value::Object(map) => {
                for (key, value) in map {
                    if [
                        "name",
                        "face_id",
                        "presentation",
                        "power",
                        "toughness",
                        "loyalty",
                        "defense",
                    ]
                    .contains(&key.as_str())
                    {
                        continue;
                    }
                    walk(value, &format!("{path}/{key}"), out);
                }
            }
            Value::Array(values) => {
                for value in values {
                    walk(value, &format!("{path}/*"), out);
                }
            }
            Value::String(s) => {
                out.insert(format!("{path}={s}"));
            }
            Value::Number(_) => {
                out.insert(path.to_string());
            }
            Value::Bool(true) => {
                out.insert(path.to_string());
            }
            _ => {}
        }
    }
    let mut result = BTreeSet::new();
    walk(value, "", &mut result);
    result
}

pub fn similarity(a: &BTreeSet<String>, b: &BTreeSet<String>) -> f64 {
    let union = a.union(b).count();
    if union == 0 {
        0.0
    } else {
        a.intersection(b).count() as f64 / union as f64
    }
}

pub fn oracle_cards(path: &Path) -> Result<Vec<Value>, String> {
    let metadata = source::default_metadata_path(path);
    source::load_provenance(path, &metadata)?;
    let mut cards = Vec::new();
    source::for_each_gzipped_jsonl(path, |card| {
        cards.push(card);
        true
    })?;
    Ok(cards)
}

/// The one card with this name. A same-name token or other non-game object, such as the printed
/// copy of an offspring creature, is never the card's source.
pub fn exact_source<'a>(cards: &'a [Value], name: &str) -> Result<&'a Value, String> {
    let selected: Vec<_> = cards
        .iter()
        .filter(|c| c["name"].as_str() == Some(name))
        .filter(|c| !crate::is_non_game_layout(str_field(c, "layout")))
        .collect();
    if selected.len() != 1 {
        return Err(format!(
            "expected one exact Oracle identity for {name}, got {}",
            selected.len()
        ));
    }
    Ok(selected[0])
}

pub fn clone_draft(text: &str, source: &Value) -> Result<String, String> {
    let mut raw = raw_card(text)?;
    if raw.layout != Layout::Normal || source_layout(source)?.layout != Layout::Normal {
        return Err("clone supports single-face cards only; use scaffold for other layouts".into());
    }
    let name = source["name"].as_str().ok_or("missing source name")?;
    if name.trim().is_empty() || source["oracle_id"].as_str().is_none_or(str::is_empty) {
        return Err("missing source identity".into());
    }
    raw.name = name.into();
    raw.id = crate::slugify(name);
    let face_id = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("_")
        .to_ascii_lowercase();
    raw.face_id = CardFaceId::new(face_id)?;
    raw.mana_cost = ManaCost::parse(
        source["mana_cost"]
            .as_str()
            .ok_or("missing source mana cost")?,
    )
    .map_err(|e| e.to_string())?;
    let type_line = source["type_line"]
        .as_str()
        .ok_or("missing source type line")?;
    raw.supertypes.clear();
    raw.types.clear();
    for word in type_line.split_whitespace().filter(|s| *s != "—") {
        if ["Basic", "Legendary", "Snow", "World", "Ongoing", "Host"].contains(&word) {
            raw.supertypes.push(word.into());
        } else {
            raw.types.push(word.into());
        }
    }
    // A value such as `*` has no number to copy: the field stays absent and a comment says why.
    let mut undefined = String::new();
    let mut stat = |name: &str| -> Option<i32> {
        let text = source[name].as_str()?;
        let number = text.parse().ok();
        if number.is_none() {
            undefined.push_str(&format!(
                "// Source {name}: {text:?}. Leave {name} out and author the ability that defines it.\n"
            ));
        }
        number
    };
    raw.power = stat("power");
    raw.toughness = stat("toughness");
    let loyalty = stat("loyalty");
    let defense = stat("defense");
    // Printed power/toughness may be negative (Char-Rumbler -1/3); loyalty/defense may not.
    let unsigned = |name: &str, value: Option<i32>| {
        value
            .map(|value| u32::try_from(value).map_err(|_| format!("negative source {name}")))
            .transpose()
    };
    raw.loyalty = unsigned("loyalty", loyalty)?;
    raw.defense = unsigned("defense", defense)?;
    raw.color_indicator = source_color_indicator(source)?;
    raw.commander_setup_only = false;
    let serialized = ron::ser::to_string_pretty(&raw, ron::ser::PrettyConfig::default())
        .map_err(|e| e.to_string())?;
    let serialized = serialized
        .strip_suffix(')')
        .ok_or("unexpected RON serialization")?;
    Ok(format!("// AUTHORING_SCAFFOLD: copied mechanics are NOT reviewed.\n// MECHANICS UNRESOLVED: review every source difference, self-reference and presentation line.\n{undefined}{serialized}    __mechanics_unresolved: true,\n    __presentation_review_unresolved: true,\n)\n"))
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchEntry {
    pub version: u32,
    pub name: String,
    pub note: String,
    pub dependencies: BTreeMap<PathBuf, String>,
}

/// Directories fingerprint membership too: additions and deletions invalidate freshness.
pub fn fingerprint(path: &Path) -> Result<String, String> {
    if !path.is_dir() {
        return hash_file(path);
    }
    fn visit(path: &Path, root: &Path, hash: &mut Sha256) -> Result<(), String> {
        let mut entries = fs::read_dir(path)
            .map_err(|e| e.to_string())?
            .map(|e| e.map(|x| x.path()).map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>, _>>()?;
        entries.sort();
        for entry in entries {
            if fs::symlink_metadata(&entry)
                .map_err(|e| e.to_string())?
                .file_type()
                .is_symlink()
            {
                return Err("dependency symlink rejected".into());
            }
            hash.update(
                entry
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .as_bytes(),
            );
            hash.update([0]);
            if entry.is_dir() {
                visit(&entry, root, hash)?;
            } else {
                hash.update(hash_file(&entry)?.as_bytes());
            }
        }
        Ok(())
    }
    let mut hash = Sha256::new();
    visit(path, path, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}

impl ResearchEntry {
    pub fn capture(name: String, note: String, paths: &[PathBuf]) -> Result<Self, String> {
        if name.trim().is_empty() || note.trim().is_empty() || paths.is_empty() {
            return Err("research entry needs name, notes and dependencies".into());
        }
        let dependencies = paths
            .iter()
            .map(|p| {
                let p = p.canonicalize().map_err(|e| e.to_string())?;
                Ok((p.clone(), fingerprint(&p)?))
            })
            .collect::<Result<_, String>>()?;
        Ok(Self {
            version: 1,
            name,
            note,
            dependencies,
        })
    }
    pub fn stale(&self) -> Result<Vec<PathBuf>, String> {
        if self.version != 1 || self.dependencies.is_empty() {
            return Err("invalid research entry".into());
        }
        Ok(self
            .dependencies
            .iter()
            .filter(|(p, h)| fingerprint(p).as_ref() != Ok(h))
            .map(|(p, _)| p.clone())
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout_source(layout: &str, back_type_line: Option<&str>) -> Value {
        let mut card = json!({"name": "Fixture", "layout": layout});
        if let Some(back) = back_type_line {
            card["card_faces"] = json!([
                {"name": "Front", "type_line": if layout == "split" { back } else { "Creature — Beast" }},
                {"name": "Back", "type_line": back}
            ]);
        }
        card
    }

    #[test]
    fn exact_source_skips_the_same_name_token_but_not_a_second_card() {
        let token = layout_source("token", None);
        let card = layout_source("normal", None);
        let both = [token.clone(), card.clone()];
        assert_eq!(exact_source(&both, "Fixture").unwrap()["layout"], "normal");
        assert!(exact_source(&[token], "Fixture").is_err());
        assert!(exact_source(&[card.clone(), card], "Fixture").is_err());
    }

    /// The Scryfall spelling that carries each [`Layout`]. The exhaustive match fails to compile
    /// when a new layout is added, forcing a classification arm (issue #557: `prepare` was
    /// missed when `Layout::Preparation` shipped).
    fn scryfall_spelling(layout: Layout) -> (&'static str, Option<&'static str>) {
        match layout {
            Layout::Normal => ("normal", None),
            Layout::Split => ("split", None),
            Layout::Room => ("split", Some("Enchantment — Room")),
            Layout::ModalDfc => ("modal_dfc", None),
            Layout::Transform => ("transform", None),
            Layout::Adventure => ("adventure", Some("Instant — Adventure")),
            Layout::Omen => ("adventure", Some("Sorcery — Omen")),
            Layout::Preparation => ("prepare", None),
            Layout::Flip => ("flip", None),
        }
    }

    #[test]
    fn every_definition_layout_is_reachable_from_its_scryfall_layout() {
        for layout in [
            Layout::Normal,
            Layout::Split,
            Layout::Room,
            Layout::ModalDfc,
            Layout::Transform,
            Layout::Adventure,
            Layout::Omen,
            Layout::Preparation,
            Layout::Flip,
        ] {
            let (spelling, back) = scryfall_spelling(layout);
            assert_eq!(
                source_layout(&layout_source(spelling, back)),
                Ok(SourceLayout {
                    layout,
                    treatment: None
                }),
                "{spelling}"
            );
        }
    }

    #[test]
    fn single_face_treatments_use_the_normal_definition_model() {
        for (spelling, treatment) in [
            ("case", SingleFaceTreatment::Case),
            ("class", SingleFaceTreatment::Class),
            ("prototype", SingleFaceTreatment::Prototype),
            ("saga", SingleFaceTreatment::Saga),
        ] {
            assert_eq!(
                source_layout(&layout_source(spelling, None)),
                Ok(SourceLayout {
                    layout: Layout::Normal,
                    treatment: Some(treatment)
                }),
                "{spelling}"
            );
        }
    }

    #[test]
    fn adventure_transport_uses_exact_back_face_omen_subtype_and_fails_closed() {
        let classify = |back| source_layout(&layout_source("adventure", back)).map(|s| s.layout);
        assert_eq!(classify(Some("Creature — Omenwolf")), Ok(Layout::Adventure));
        assert!(classify(None).is_err());
        assert!(classify(Some("")).is_err());
        let mut one_face = layout_source("adventure", None);
        one_face["card_faces"] = json!([{"name": "Only", "type_line": "Instant — Adventure"}]);
        assert!(source_layout(&one_face).is_err());
    }

    #[test]
    fn a_split_card_is_a_room_only_when_both_halves_are_rooms() {
        let mut card = layout_source("split", Some("Enchantment — Room"));
        assert_eq!(source_layout(&card).unwrap().layout, Layout::Room);
        card["card_faces"][0]["type_line"] = json!("Instant");
        assert_eq!(source_layout(&card).unwrap().layout, Layout::Split);
        card["card_faces"][1]["type_line"] = json!("Instant");
        assert_eq!(source_layout(&card).unwrap().layout, Layout::Split);
    }

    #[test]
    fn display_only_and_unknown_layouts_are_rejected() {
        for spelling in [
            "token",
            "emblem",
            "art_series",
            "meld",
            "leveler",
            "future",
            "",
        ] {
            assert!(
                source_layout(&layout_source(spelling, None)).is_err(),
                "{spelling:?}"
            );
        }
    }

    #[test]
    fn queue_freshness_tracks_content_membership_and_missing_dependencies() {
        let root = std::env::temp_dir().join(format!(
            "card-author-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let dep = root.join("dependencies");
        fs::create_dir(&dep).unwrap();
        let file = dep.join("source.json");
        fs::write(&file, "reviewed source").unwrap();
        let entry = ResearchEntry::capture(
            "Test".into(),
            "copied from analogue; rulings reviewed".into(),
            std::slice::from_ref(&dep),
        )
        .unwrap();
        fs::write(root.join("unrelated-head"), "different commit").unwrap();
        assert!(entry.stale().unwrap().is_empty());
        fs::write(&file, "changed source").unwrap();
        assert!(!entry.stale().unwrap().is_empty());
        fs::write(&file, "reviewed source").unwrap();
        assert!(entry.stale().unwrap().is_empty());
        let added = dep.join("new.txt");
        fs::write(&added, "new dependency").unwrap();
        assert!(!entry.stale().unwrap().is_empty());
        fs::remove_file(added).unwrap();
        assert!(entry.stale().unwrap().is_empty());
        fs::remove_file(file).unwrap();
        assert!(!entry.stale().unwrap().is_empty());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn clone_rejects_unsupported_layout_and_leaves_variable_stats_out() {
        let raw =
            r#"(id:"bears",name:"Bears",face_id:"bears",types:["Creature"],power:2,toughness:2)"#;
        let mut source = json!({"name":"Target", "oracle_id":"target", "layout":"transform", "mana_cost":"{G}", "type_line":"Creature", "power":"*","toughness":"2"});
        assert!(clone_draft(raw, &source)
            .unwrap_err()
            .contains("single-face"));
        source["layout"] = json!("normal");
        source["color_indicator"] = json!(["U", "R"]);
        let draft = clone_draft(raw, &source).unwrap();
        assert!(draft.contains("// Source power: \"*\""), "{draft}");
        assert!(draft.contains("power: None"), "{draft}");
        assert!(draft.contains("toughness: Some(2)"), "{draft}");
        assert!(!draft.contains("color_indicator: None"), "{draft}");
    }

    #[test]
    fn typed_features_preserve_cost_target_and_effect_distinctions() {
        let a = serde_json::json!({"spell_effect":[{"Draw":{"count":2}}],"targeting":{"kind":"Creature"}});
        let b = serde_json::json!({"spell_effect":[{"Draw":{"count":3}}],"targeting":{"kind":"Player"}});
        let af = features(&a);
        let bf = features(&b);
        assert!(similarity(&af, &bf) > 0.0);
        assert_ne!(af, bf);
        assert!(!af.iter().any(|s| s.contains("count=2")));
    }

    #[test]
    fn clone_resets_review_and_preserves_copied_mechanics() {
        let raw = r#"(id:"divination",name:"Divination",face_id:"divination",mana_cost:"{2}{U}",types:["Sorcery"],spell_effect:[Draw(count:2)])"#;
        let source = serde_json::json!({"name":"Test Draw", "oracle_id":"test-id", "layout":"normal", "mana_cost":"{3}{U}", "type_line":"Sorcery", "oracle_text":"Draw three cards."});
        let draft = clone_draft(raw, &source).unwrap();
        assert!(draft.contains("MECHANICS UNRESOLVED"));
        assert!(crate::registry::from_authoring_draft(&draft).is_err());
        let reviewed = draft
            .lines()
            .filter(|l| {
                !l.contains("__mechanics_unresolved")
                    && !l.contains("__presentation_review_unresolved")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let registry = crate::registry::from_authoring_draft(&reviewed).unwrap();
        let def = registry.get("test_draw").unwrap();
        assert_eq!(
            def.primary_face().spell_effect,
            crate::registry::from_authoring_draft(raw)
                .unwrap()
                .get("divination")
                .unwrap()
                .primary_face()
                .spell_effect
        );
        assert_eq!(def.primary_face().mana_cost.to_string(), "{3}{U}");
    }

    #[test]
    fn clone_draft_roundtrips_typed_defaults_and_keeps_review_sentinels() {
        let raw = r#"(id:"divination",name:"Divination",face_id:"divination",mana_cost:"{2}{U}",types:["Sorcery"],spell_effect:[Draw(count:2)])"#;
        let source = serde_json::json!({"name":"Test Draw", "oracle_id":"test-id", "layout":"normal", "mana_cost":"{3}{U}", "type_line":"Sorcery", "oracle_text":"Draw three cards."});
        let original = raw_card(raw).unwrap();
        let draft = clone_draft(raw, &source).unwrap();

        assert!(draft.contains("// MECHANICS UNRESOLVED"));
        assert!(draft.contains("// AUTHORING_SCAFFOLD"));
        assert!(draft.contains("__mechanics_unresolved: true"));
        assert!(draft.contains("__presentation_review_unresolved: true"));
        assert!(draft.contains("flashback_cost: None"));
        assert!(draft.contains("targeting: None"));
        assert!(draft.contains("modal_spell: None"));

        let reviewed = draft
            .lines()
            .filter(|line| {
                !line.contains("__mechanics_unresolved")
                    && !line.contains("__presentation_review_unresolved")
            })
            .collect::<Vec<_>>()
            .join("\n");
        let roundtripped = raw_card(&reviewed).unwrap();
        assert_eq!(roundtripped.id, "test_draw");
        assert_eq!(roundtripped.name, "Test Draw");
        assert_eq!(roundtripped.mana_cost.to_string(), "{3}{U}");
        assert_eq!(roundtripped.spell_effect, original.spell_effect);
        assert_eq!(roundtripped.flashback_cost, original.flashback_cost);
        assert_eq!(roundtripped.targeting, original.targeting);
        assert_eq!(roundtripped.modal_spell, original.modal_spell);
    }
}
