use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use super::{
    canonical_face_id, is_oracle_id, normalize_name, parse_type_line, source_faces, source_layout,
    str_field, SourceFace, SourceLayout,
};
use crate::{
    external_oracle_lines, portable_file_stem, slugify, Layout, OracleId, OracleNameIndex,
};

/// Each selector is an exact card or face name, or an Oracle ID. Only an Oracle ID can select a
/// card that shares its name or card ID with another.
#[derive(Debug, Clone, Copy)]
pub enum Selection<'a> {
    Single(&'a str),
    Batch(&'a str),
}

impl Selection<'_> {
    fn is_single(self) -> bool {
        matches!(self, Self::Single(_))
    }

    fn requested_names(self) -> Result<Vec<String>, String> {
        let source = match self {
            Self::Single(name) => name,
            Self::Batch(names) => names,
        };
        let requested = source
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(str::to_string)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if requested.is_empty() {
            return Err("scaffold selection contains no exact name or Oracle ID".into());
        }
        if self.is_single() && requested.len() != 1 {
            return Err("--name accepts exactly one name or Oracle ID".into());
        }
        Ok(requested)
    }
}

#[derive(Debug, Default)]
pub struct ExistingCards {
    /// By card ID.
    pub cards: HashMap<String, ExistingCard>,
    /// Normalized card and face names.
    pub names: HashSet<String>,
}

#[derive(Debug)]
pub struct ExistingCard {
    pub name: String,
    pub oracle_id: Option<OracleId>,
}

impl ExistingCard {
    fn is(&self, name: &str, oracle_id: &str) -> bool {
        self.oracle_id.as_ref().map_or_else(
            || normalize_name(&self.name) == normalize_name(name),
            |pin| pin.as_str() == oracle_id,
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScaffoldFile {
    pub file_name: String,
    pub contents: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ScaffoldOutput {
    pub manifest_json: String,
    pub files: Vec<ScaffoldFile>,
}

#[derive(Debug, Serialize)]
struct Manifest {
    format_version: u32,
    source: String,
    requested: Vec<String>,
    scaffolded: Vec<ScaffoldedEntry>,
    rejected: Vec<RejectedEntry>,
    already_implemented: Vec<ExistingEntry>,
    ambiguous: Vec<AmbiguousEntry>,
}

#[derive(Debug, Serialize)]
struct ScaffoldedEntry {
    name: String,
    oracle_id: String,
    file: String,
}

#[derive(Debug, Serialize)]
struct RejectedEntry {
    requested_name: String,
    reason: String,
}

#[derive(Debug, Serialize)]
struct ExistingEntry {
    requested_name: String,
    name: String,
    oracle_id: String,
    inspect_only: bool,
}

#[derive(Debug, Serialize)]
struct AmbiguousEntry {
    requested_name: String,
    oracle_ids: Vec<String>,
}

fn normalized_lines(value: &Value) -> Vec<String> {
    external_oracle_lines(str_field(value, "oracle_text"))
}

fn identity_signature(card: &Value) -> String {
    let mut fields = vec![
        normalize_name(str_field(card, "name")),
        str_field(card, "layout").to_string(),
    ];
    for face in source_faces(card) {
        fields.extend([
            normalize_name(face.name),
            str_field(face.value, "mana_cost").to_string(),
            str_field(face.value, "type_line").to_string(),
            str_field(face.value, "power").to_string(),
            str_field(face.value, "toughness").to_string(),
            str_field(face.value, "loyalty").to_string(),
            str_field(face.value, "defense").to_string(),
            normalized_lines(face.value).join("\n"),
        ]);
    }
    fields.join("\u{1f}")
}

fn representative_key(card: &Value) -> String {
    format!(
        "{}\u{1f}{}\u{1f}{}",
        str_field(card, "scryfall_uri"),
        str_field(card, "id"),
        serde_json::to_string(card).unwrap_or_default()
    )
}

fn deduplicate(cards: Vec<Value>) -> Result<BTreeMap<String, Value>, String> {
    let mut result = BTreeMap::new();
    // Art-series and similar records share a card's name but are not game cards.
    for card in cards
        .into_iter()
        .filter(|card| !crate::is_non_game_layout(str_field(card, "layout")))
    {
        let oracle_id = str_field(&card, "oracle_id").trim();
        if oracle_id.is_empty() {
            return Err(format!(
                "card {:?} is missing oracle_id; cannot establish printing-independent identity",
                str_field(&card, "name")
            ));
        }
        match result.get(oracle_id) {
            Some(existing) if identity_signature(existing) != identity_signature(&card) => {
                return Err(format!(
                    "oracle_id {oracle_id} has conflicting printing-independent card data"
                ));
            }
            Some(existing) if representative_key(&card) < representative_key(existing) => {
                result.insert(oracle_id.to_string(), card);
            }
            Some(_) => {}
            None => {
                result.insert(oracle_id.to_string(), card);
            }
        }
    }
    Ok(result)
}

/// The face names the registry will accept for the card besides its full name; see
/// [`crate::CardDefinition::deck_input_names`].
fn face_aliases(card: &Value) -> Vec<&str> {
    let full = normalize_name(str_field(card, "name"));
    let mut names: Vec<_> = source_faces(card).iter().map(|face| face.name).collect();
    if str_field(card, "layout") == "prepare" {
        names.truncate(1);
    }
    names.retain(|name| normalize_name(name) != full);
    names
}

fn name_index(cards: &BTreeMap<String, Value>) -> OracleNameIndex {
    let mut index = OracleNameIndex::default();
    for (oracle_id, card) in cards {
        index.insert_full_name(str_field(card, "name"), oracle_id);
        for name in face_aliases(card) {
            index.insert_face_alias(name, oracle_id);
        }
    }
    index
}

fn source_slug_index(cards: &BTreeMap<String, Value>) -> BTreeMap<String, BTreeSet<String>> {
    let mut index: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (oracle_id, card) in cards {
        index
            .entry(slugify(str_field(card, "name")))
            .or_default()
            .insert(oracle_id.clone());
    }
    index
}

/// Scaffolds emit face skeletons only, so every supported source layout works generically: the
/// printed fields come from the source, and everything else stays unresolved.
fn validate_layout(card: &Value) -> Result<SourceLayout, String> {
    let source = source_layout(card)?;
    let faces = source_faces(card);
    match source.layout {
        Layout::Normal if faces.len() == 1 => {}
        Layout::Normal => return Err("normal layout must contain exactly one face".into()),
        _ if faces.len() == 2 => {}
        _ => return Err("supported multiface layouts require exactly two faces".into()),
    }
    Ok(source)
}

/// A face's own colors, or the whole card's: split, flip, Adventure and preparation records list
/// `colors` once, beside `card_faces`. The label keeps the two apart in the draft.
fn printed_colors<'a>(
    card: &'a Value,
    face: &SourceFace<'a>,
) -> Option<(&'static str, &'a Vec<Value>)> {
    let colors = |value: &'a Value| value.get("colors").and_then(Value::as_array);
    colors(face.value)
        .map(|own| ("colors", own))
        .or_else(|| colors(card).map(|shared| ("whole-card colors", shared)))
}

fn validate_face(card: &Value, face: &SourceFace<'_>) -> Result<(), String> {
    if face.name.trim().is_empty() {
        return Err("face is missing a name".into());
    }
    if face
        .value
        .get("mana_cost")
        .and_then(Value::as_str)
        .is_none()
    {
        return Err(format!("face {:?} is missing mana_cost", face.name));
    }
    if str_field(face.value, "type_line").trim().is_empty() {
        return Err(format!("face {:?} is missing type_line", face.name));
    }
    let (_, colors) = printed_colors(card, face)
        .ok_or_else(|| format!("face {:?} is missing colors", face.name))?;
    validate_colors(face.name, "colors", colors)?;
    if let Some(indicator) = face
        .value
        .get("color_indicator")
        .filter(|value| !value.is_null())
    {
        let indicator = indicator
            .as_array()
            .ok_or_else(|| format!("face {:?} has an invalid color_indicator", face.name))?;
        validate_colors(face.name, "color_indicator", indicator)?;
    }
    Ok(())
}

fn validate_colors(face_name: &str, field: &str, colors: &[Value]) -> Result<(), String> {
    let mut seen = HashSet::new();
    for color in colors {
        let color = color
            .as_str()
            .filter(|color| matches!(*color, "W" | "U" | "B" | "R" | "G"))
            .ok_or_else(|| format!("face {face_name:?} has an invalid {field} value"))?;
        if !seen.insert(color) {
            return Err(format!("face {face_name:?} repeats a {field} value"));
        }
    }
    Ok(())
}

fn quoted_list(values: &[String]) -> String {
    values
        .iter()
        .map(|value| format!("{value:?}"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn color_name(value: &str) -> &'static str {
    match value {
        "W" => "White",
        "U" => "Blue",
        "B" => "Black",
        "R" => "Red",
        "G" => "Green",
        _ => unreachable!("colors were validated before rendering"),
    }
}

fn push_optional_number(output: &mut String, face: &Value, field: &str, indent: &str) {
    let Some(value) = face.get(field).filter(|value| !value.is_null()) else {
        return;
    };
    let parsed = value.as_str().and_then(|value| match field {
        "power" | "toughness" => value.parse::<i32>().ok().map(i64::from),
        _ => value.parse::<u32>().ok().map(i64::from),
    });
    match parsed {
        Some(value) => output.push_str(&format!("{indent}{field}: {value},\n")),
        None => output.push_str(&format!(
            "{indent}// Source {field}: {value}. Leave {field} out and author the ability that defines it.\n"
        )),
    }
}

fn push_source_review(output: &mut String, card: &Value, face: &SourceFace<'_>, indent: &str) {
    let (label, colors) = printed_colors(card, face).expect("colors were validated");
    let colors = colors
        .iter()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect::<Vec<_>>();
    output.push_str(&format!(
        "{indent}// Source {label}: [{}]. Confirm derived colors and any color indicator.\n",
        quoted_list(&colors)
    ));
    for (index, line) in normalized_lines(face.value).iter().enumerate() {
        let number = index + 1;
        output.push_str(&format!("{indent}// Oracle line {number}: {line:?}\n"));
        output.push_str(&format!(
            "{indent}// Candidate IDs for author confirmation: ability_{number:02}, choice_{number:02}. Split, merge, rename, or remove as mechanics require.\n"
        ));
        output.push_str(&format!(
            "{indent}// Presentation review: OracleLines([{number}]), OracleFragment(line: {number}, part: Quote/Sentence/Keyword(n)) for a sub-line ability, or an explicitly justified Fallback. Choice labels default to generated text.\n"
        ));
    }
}

/// Printed fields come only from the pinned source. Authors never type or edit them; the
/// `identity` check rejects a card whose values differ from its source.
fn push_face_fields(
    output: &mut String,
    card: &Value,
    face: &SourceFace<'_>,
    indent: &str,
    include_name: bool,
) {
    let (supertypes, card_types, subtypes) = parse_type_line(str_field(face.value, "type_line"));
    let mut types = card_types;
    types.extend(subtypes);
    if include_name {
        output.push_str(&format!("{indent}name: {:?},\n", face.name));
    }
    let face_id = canonical_face_id(face.name).expect("validated face name has a stable id");
    output.push_str(&format!("{indent}face_id: {:?},\n", face_id.as_str()));
    output.push_str(&format!(
        "{indent}mana_cost: {:?},\n",
        str_field(face.value, "mana_cost")
    ));
    output.push_str(&format!("{indent}types: [{}],\n", quoted_list(&types)));
    if !supertypes.is_empty() {
        output.push_str(&format!(
            "{indent}supertypes: [{}],\n",
            quoted_list(&supertypes)
        ));
    }
    for field in ["power", "toughness", "loyalty", "defense"] {
        push_optional_number(output, face.value, field, indent);
    }
    if let Some(indicator) = face.value.get("color_indicator").and_then(Value::as_array) {
        let indicator = indicator
            .iter()
            .filter_map(Value::as_str)
            .map(color_name)
            .collect::<Vec<_>>();
        output.push_str(&format!(
            "{indent}color_indicator: Some([{}]),\n",
            indicator.join(", ")
        ));
    }
    push_source_review(output, card, face, indent);
    output.push_str(&format!(
        "{indent}// MECHANICS UNRESOLVED: author typed costs, targets, conditions, abilities, effects, and legality.\n"
    ));
}

/// `pinned` writes the Oracle ID as a field, for a card that shares its name or card ID.
fn render(card: &Value, provenance: &str, pinned: bool) -> Result<ScaffoldFile, String> {
    let SourceLayout { layout, treatment } = validate_layout(card)?;
    let faces = source_faces(card);
    for face in &faces {
        validate_face(card, face)?;
    }
    let face_ids = faces
        .iter()
        .map(|face| {
            canonical_face_id(face.name)
                .map(|id| id.as_str().to_string())
                .map_err(|_| format!("face {:?} cannot produce a stable face_id", face.name))
        })
        .collect::<Result<HashSet<_>, _>>()?;
    if face_ids.len() != faces.len() {
        return Err("two faces produce the same stable face_id".into());
    }
    let name = str_field(card, "name").trim();
    if name.is_empty() {
        return Err("card is missing a name".into());
    }
    let id = slugify(name);
    if id.is_empty() {
        return Err("card name cannot produce a stable card id".into());
    }
    let oracle_id = str_field(card, "oracle_id");
    let scryfall_id = str_field(card, "id");
    let scryfall_uri = str_field(card, "scryfall_uri");
    let rulings_uri = str_field(card, "rulings_uri");
    if scryfall_uri.is_empty() || rulings_uri.is_empty() {
        return Err("card is missing scryfall_uri or rulings_uri".into());
    }

    let mut output = format!(
        "// INCOMPLETE AUTHORING SCAFFOLD; not registry-loadable until every TODO and sentinel is resolved.\n// Source: {provenance}\n// Oracle ID: {oracle_id:?}\n// Scryfall ID: {scryfall_id:?}\n// Scryfall: {scryfall_uri:?}\n// Rulings: {rulings_uri:?}\n(\n  id: {id:?},\n  name: {name:?},\n"
    );
    if pinned {
        output.push_str(&format!("  oracle_id: {oracle_id:?},\n"));
    }
    if let Some(treatment) = treatment {
        output.push_str(&format!(
            "  // {treatment:?} frame: author its chapters, levels, conditions or alternative characteristics as typed face fields.\n"
        ));
    }
    match layout {
        Layout::Normal => push_face_fields(&mut output, card, &faces[0], "  ", false),
        layout => {
            output.push_str(&format!("  layout: {layout:?},\n  faces: [\n"));
            for face in &faces {
                output.push_str("    (\n");
                push_face_fields(&mut output, card, face, "      ", true);
                output.push_str("    ),\n");
            }
            output.push_str("  ],\n");
        }
    }
    output.push_str(
        "  __mechanics_unresolved: true,\n  __presentation_review_unresolved: true,\n)\n\n// Per-card completion checklist:\n// [ ] Re-fetch and review exact Oracle card and every ruling.\n// [ ] Identify governing Comprehensive Rules concepts and verify current CR text.\n// [ ] Choose and record the lowest complete implementation tier.\n// [ ] Confirm token, emblem, linked-state, delayed-effect, and other state prerequisites.\n// [ ] Replace candidate IDs with confirmed stable IDs; preserve them through later edits.\n// [ ] Resolve every mechanics and presentation TODO without copying Oracle prose into rules fields.\n// [ ] Record and track any intentional partial support; otherwise prove complete support.\n// [ ] Remove both unresolved sentinels, rename to .ron under data/, and run all mandatory checks.\n",
    );
    Ok(ScaffoldFile {
        file_name: format!("{}.ron.scaffold", portable_file_stem(&id)),
        contents: output,
    })
}

pub fn build(
    cards: Vec<Value>,
    selection: Selection<'_>,
    existing: &ExistingCards,
    provenance: &str,
    inspect_existing: bool,
) -> Result<ScaffoldOutput, String> {
    let cards = deduplicate(cards)?;
    let index = name_index(&cards);
    let slug_index = source_slug_index(&cards);
    let requested = selection.requested_names()?;
    let mut manifest = Manifest {
        format_version: 1,
        source: provenance.to_string(),
        requested: requested.clone(),
        scaffolded: Vec::new(),
        rejected: Vec::new(),
        already_implemented: Vec::new(),
        ambiguous: Vec::new(),
    };
    let mut files = Vec::new();
    // Card ID to the Oracle ID it was scaffolded for.
    let mut emitted = HashMap::new();

    for requested_name in &requested {
        let by_oracle_id = is_oracle_id(requested_name);
        let matches = if by_oracle_id {
            cards
                .get_key_value(requested_name)
                .map(|(id, _)| id.as_str())
                .into_iter()
                .collect()
        } else {
            index.candidates(requested_name).collect::<Vec<_>>()
        };
        if matches.is_empty() {
            manifest.rejected.push(RejectedEntry {
                requested_name: requested_name.clone(),
                reason: if by_oracle_id {
                    "unknown Oracle ID".into()
                } else {
                    "unknown exact name".into()
                },
            });
            continue;
        }
        if matches.len() != 1 {
            manifest.ambiguous.push(AmbiguousEntry {
                requested_name: requested_name.clone(),
                oracle_ids: matches.iter().map(|id| id.to_string()).collect(),
            });
            continue;
        }
        let oracle_id = matches[0];
        let card = &cards[oracle_id];
        let name = str_field(card, "name").to_string();
        let id = slugify(&name);
        let aliases = face_aliases(card);
        // Cards that can only replace this one, never join it in the registry. Choosing an Oracle
        // ID settles that; it cannot settle a name shared with any other card.
        let rivals = index
            .candidates(&name)
            .chain(slug_index[&id].iter().map(String::as_str))
            .filter(|rival| *rival != oracle_id)
            .collect::<BTreeSet<_>>();
        if let Some(colliding_name) = std::iter::once(name.as_str())
            .chain(aliases.iter().copied())
            .find(|name| {
                index
                    .candidates(name)
                    .any(|other| other != oracle_id && !rivals.contains(other))
            })
        {
            manifest.rejected.push(RejectedEntry {
                requested_name: requested_name.clone(),
                reason: format!(
                    "card or face name {colliding_name:?} collides with another Oracle identity"
                ),
            });
            continue;
        }
        if !by_oracle_id && !rivals.is_empty() {
            manifest.rejected.push(RejectedEntry {
                requested_name: requested_name.clone(),
                reason: format!(
                    "card id {id:?} collides with another Oracle identity; select {oracle_id} or {}",
                    rivals.into_iter().collect::<Vec<_>>().join(", ")
                ),
            });
            continue;
        }
        let implemented = existing.cards.get(&id);
        if let Some(other) = implemented.filter(|card| !card.is(&name, oracle_id)) {
            manifest.rejected.push(RejectedEntry {
                requested_name: requested_name.clone(),
                reason: format!(
                    "card id {id:?} is implemented as another Oracle identity: {:?} {}",
                    other.name,
                    other.oracle_id.as_ref().map_or("", |pin| pin.as_str())
                ),
            });
            continue;
        }
        if implemented.is_some()
            || std::iter::once(name.as_str())
                .chain(aliases)
                .any(|name| existing.names.contains(&normalize_name(name)))
        {
            manifest.already_implemented.push(ExistingEntry {
                requested_name: requested_name.clone(),
                name,
                oracle_id: oracle_id.to_string(),
                inspect_only: inspect_existing,
            });
            continue;
        }
        match emitted.get(&id) {
            Some(emitted) if *emitted == oracle_id => continue,
            Some(emitted) => {
                manifest.rejected.push(RejectedEntry {
                    requested_name: requested_name.clone(),
                    reason: format!("card id {id:?} is already scaffolded for {emitted}"),
                });
                continue;
            }
            None => {}
        }
        match render(card, provenance, !rivals.is_empty()) {
            Ok(file) => {
                emitted.insert(id, oracle_id);
                manifest.scaffolded.push(ScaffoldedEntry {
                    name,
                    oracle_id: oracle_id.to_string(),
                    file: file.file_name.clone(),
                });
                files.push(file);
            }
            Err(reason) => manifest.rejected.push(RejectedEntry {
                requested_name: requested_name.clone(),
                reason,
            }),
        }
    }

    manifest
        .scaffolded
        .sort_by(|left, right| left.file.cmp(&right.file));
    files.sort_by(|left, right| left.file_name.cmp(&right.file_name));
    let single_failed = selection.is_single()
        && files.is_empty()
        && (!inspect_existing || manifest.already_implemented.is_empty());
    let mut manifest_json = serde_json::to_string_pretty(&manifest)
        .map_err(|error| format!("cannot serialize scaffold manifest: {error}"))?;
    manifest_json.push('\n');
    if single_failed {
        return Err(manifest_json);
    }
    Ok(ScaffoldOutput {
        manifest_json,
        files,
    })
}

fn normalized_absolute(path: &Path) -> Result<PathBuf, String> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|error| format!("cannot read current directory: {error}"))?
            .join(path)
    };
    let mut result = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                result.pop();
            }
            other => result.push(other.as_os_str()),
        }
    }
    Ok(result)
}

pub fn write_directory(
    output: &ScaffoldOutput,
    out_dir: &Path,
    embedded_data_dir: &Path,
) -> Result<(), String> {
    let out_dir = normalized_absolute(out_dir)?;
    let data_dir = normalized_absolute(embedded_data_dir)?;
    let is_embedded_path = if cfg!(windows) {
        let output = out_dir.to_string_lossy().replace('/', "\\").to_lowercase();
        let data = data_dir.to_string_lossy().replace('/', "\\").to_lowercase();
        output == data || output.starts_with(&format!("{data}\\"))
    } else {
        out_dir.starts_with(&data_dir)
    };
    if is_embedded_path {
        return Err(format!(
            "refusing scaffold output inside embedded card data {}",
            data_dir.display()
        ));
    }
    if out_dir.exists() && !out_dir.is_dir() {
        return Err(format!(
            "output path {} is not a directory",
            out_dir.display()
        ));
    }
    let manifest_path = out_dir.join("manifest.json");
    let mut targets = vec![manifest_path.clone()];
    targets.extend(
        output
            .files
            .iter()
            .map(|file| out_dir.join(&file.file_name)),
    );
    if let Some(existing) = targets.iter().find(|path| path.exists()) {
        return Err(format!(
            "refusing to overwrite existing scaffold output {}",
            existing.display()
        ));
    }
    fs::create_dir_all(&out_dir)
        .map_err(|error| format!("cannot create {}: {error}", out_dir.display()))?;
    write_new(&manifest_path, output.manifest_json.as_bytes())?;
    for file in &output.files {
        let path = out_dir.join(&file.file_name);
        write_new(&path, file.contents.as_bytes())?;
    }
    Ok(())
}

fn write_new(path: &Path, contents: &[u8]) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("cannot create new output {}: {error}", path.display()))?;
    file.write_all(contents)
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

pub fn stdout_bundle(output: &ScaffoldOutput, single: bool) -> Result<String, String> {
    if single && output.files.len() == 1 {
        return Ok(output.files[0].contents.clone());
    }
    #[derive(Serialize)]
    struct Bundle<'a> {
        manifest: Value,
        scaffolds: &'a [ScaffoldFile],
    }
    let manifest = serde_json::from_str(&output.manifest_json)
        .map_err(|error| format!("cannot bundle scaffold manifest: {error}"))?;
    let mut rendered = serde_json::to_string_pretty(&Bundle {
        manifest,
        scaffolds: &output.files,
    })
    .map_err(|error| format!("cannot serialize scaffold bundle: {error}"))?;
    rendered.push('\n');
    Ok(rendered)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn face(name: &str, type_line: &str, oracle_text: &str) -> Value {
        json!({
            "name": name, "mana_cost": "{1}{U}", "type_line": type_line,
            "oracle_text": oracle_text, "colors": ["U"], "power": "2", "toughness": "3"
        })
    }

    fn card(layout: &str, oracle_id: &str, name: &str, faces: Vec<Value>) -> Value {
        let mut card = json!({
            "layout": layout, "oracle_id": oracle_id, "id": format!("printing-{oracle_id}"),
            "name": name,
            "scryfall_uri": format!("https://scryfall.com/card/tst/1/{oracle_id}"),
            "rulings_uri": format!("https://api.scryfall.com/cards/{oracle_id}/rulings")
        });
        if layout == "normal" {
            for (key, value) in faces[0].as_object().unwrap() {
                card[key] = value.clone();
            }
            card["name"] = json!(name);
        } else {
            card["card_faces"] = Value::Array(faces);
        }
        card
    }

    fn existing(id: &str, name: &str, oracle_id: Option<&str>) -> ExistingCards {
        let card = ExistingCard {
            name: name.into(),
            oracle_id: oracle_id.map(|id| OracleId::new(id).unwrap()),
        };
        ExistingCards {
            cards: HashMap::from([(id.into(), card)]),
            names: HashSet::from([normalize_name(name)]),
        }
    }

    #[test]
    fn normal_scaffold_keeps_source_identity_and_leaves_mechanics_unresolved() {
        let source = card(
            "normal",
            "oracle-alpha",
            "Alpha Adept",
            vec![face(
                "Alpha Adept",
                "Creature — Human Wizard",
                "Whenever Alpha Adept enters, draw a card.",
            )],
        );
        let output = build(
            vec![source],
            Selection::Single("Alpha Adept"),
            &ExistingCards::default(),
            "verified fixture",
            false,
        )
        .unwrap();
        let scaffold = &output.files[0].contents;
        assert!(scaffold.contains("id: \"alpha_adept\""));
        assert!(scaffold.contains("face_id: \"alpha_adept\""));
        assert!(scaffold.contains("types: [\"Creature\", \"Human\", \"Wizard\"]"));
        assert!(scaffold.contains("Oracle line 1"));
        assert!(scaffold.contains("ability_01") && scaffold.contains("choice_01"));
        assert!(scaffold.contains("__mechanics_unresolved: true"));
        assert!(!scaffold.contains("spell_effect:") && !scaffold.contains("triggered_abilities:"));
        assert!(!scaffold
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .any(|line| line.contains("draw a card")));
    }

    /// Every printed field comes out of the scaffold already equal to its source, so an author has
    /// no reason to type one.
    #[test]
    fn scaffolded_printed_fields_pass_the_identity_check_untouched() {
        let base = |name: &str, layout: &str, type_line: &str| {
            json!({"name": name, "layout": layout, "oracle_id": name, "id": name,
                "scryfall_uri": "https://example.invalid", "rulings_uri": "https://example.invalid",
                "mana_cost": "{2}{G}", "type_line": type_line, "colors": ["G"], "oracle_text": ""})
        };
        let mut creature = base("Trial Beast", "normal", "Legendary Creature — Beast");
        creature["power"] = json!("-1");
        creature["toughness"] = json!("4");
        creature["color_indicator"] = json!(["R", "G"]);
        let mut walker = base("Trial Walker", "normal", "Legendary Planeswalker — Trial");
        walker["loyalty"] = json!("4");
        let mut battle = base("Trial Siege", "normal", "Battle — Siege");
        battle["defense"] = json!("5");
        let saga = base("Trial Saga", "saga", "Enchantment — Saga");
        let mut split = base("Trial // Error", "split", "");
        // Split-like records list colors once for the whole card, not on each face.
        split["colors"] = json!(["R", "U"]);
        split["card_faces"] = json!([
            {"name": "Trial", "mana_cost": "{U}", "type_line": "Instant"},
            {"name": "Error", "mana_cost": "{1}{R}", "type_line": "Sorcery"}
        ]);
        for source in [creature, walker, battle, saga, split] {
            let draft = render(&source, "fixture", false).unwrap().contents;
            let resolved = draft
                .lines()
                .filter(|line| !line.contains("_unresolved: true"))
                .collect::<Vec<_>>()
                .join("\n");
            let registry = crate::registry::from_authoring_draft(&resolved)
                .unwrap_or_else(|error| panic!("{error}\n{draft}"));
            let definition = registry.get(&slugify(str_field(&source, "name"))).unwrap();
            assert_eq!(crate::authoring::identity::compare(definition, &source), []);
        }
        let mut variable = base("Trial Star", "normal", "Creature — Beast");
        variable["power"] = json!("*");
        variable["toughness"] = json!("1+*");
        let draft = render(&variable, "fixture", false).unwrap().contents;
        assert!(draft.contains("// Source power: \"*\""), "{draft}");
        assert!(!draft.contains("\n  power:") && !draft.contains("\n  toughness:"));
    }

    #[test]
    fn every_multiface_layout_scaffolds_with_stable_face_identity() {
        let layouts = [
            ("split", "Split", "Instant", "Sorcery"),
            (
                "transform",
                "Transform",
                "Creature — Elf",
                "Creature — Beast",
            ),
            ("modal_dfc", "ModalDfc", "Creature — Elf", "Land"),
            (
                "adventure",
                "Adventure",
                "Creature — Elf",
                "Instant — Adventure",
            ),
            ("adventure", "Omen", "Creature — Elf", "Sorcery — Omen"),
            (
                "prepare",
                "Preparation",
                "Creature — Bear Wizard",
                "Sorcery",
            ),
            ("split", "Room", "Enchantment — Room", "Enchantment — Room"),
            (
                "flip",
                "Flip",
                "Creature — Human Monk",
                "Legendary Creature — Human Monk",
            ),
        ];
        for (index, (source_layout, expected, front_type, back_type)) in
            layouts.into_iter().enumerate()
        {
            let source = card(
                source_layout,
                &format!("oracle-{index}"),
                &format!("Front {index} // Back {index}"),
                vec![
                    face(&format!("Front {index}"), front_type, "Reach"),
                    face(&format!("Back {index}"), back_type, "Flying"),
                ],
            );
            let output = build(
                vec![source],
                Selection::Single(&format!("Front {index}")),
                &ExistingCards::default(),
                "fixture",
                false,
            )
            .unwrap();
            let scaffold = &output.files[0].contents;
            assert!(scaffold.contains(&format!("layout: {expected}")));
            assert!(scaffold.contains(&format!("face_id: \"front_{index}\"")));
            assert!(scaffold.contains(&format!("face_id: \"back_{index}\"")));
        }
    }

    #[test]
    fn reprints_collapse_and_batch_output_is_byte_stable() {
        let first = card(
            "normal",
            "oracle-alpha",
            "Alpha Adept",
            vec![face("Alpha Adept", "Creature — Wizard", "Ward {2}")],
        );
        let mut reprint = first.clone();
        reprint["id"] = json!("different-printing");
        reprint["scryfall_uri"] = json!("https://scryfall.com/card/zzz/9/alpha-adept");
        let a = build(
            vec![reprint.clone(), first.clone()],
            Selection::Batch("Alpha Adept\n"),
            &ExistingCards::default(),
            "fixture",
            false,
        )
        .unwrap();
        let b = build(
            vec![first, reprint],
            Selection::Batch("Alpha Adept\r\nAlpha Adept\n"),
            &ExistingCards::default(),
            "fixture",
            false,
        )
        .unwrap();
        assert_eq!(a, b);
        assert_eq!(a.files.len(), 1);
    }

    #[test]
    fn batch_files_and_manifest_are_sorted_independently_of_input_order() {
        let alpha = card(
            "normal",
            "oracle-alpha",
            "Alpha",
            vec![face("Alpha", "Creature — Wizard", "Ward {2}")],
        );
        let zebra = card(
            "normal",
            "oracle-zebra",
            "Zebra",
            vec![face("Zebra", "Creature — Horse", "Vigilance")],
        );
        let output = build(
            vec![zebra, alpha],
            Selection::Batch("Zebra\nAlpha\n"),
            &ExistingCards::default(),
            "fixture",
            false,
        )
        .unwrap();
        assert_eq!(output.files[0].file_name, "alpha.ron.scaffold");
        assert_eq!(output.files[1].file_name, "zebra.ron.scaffold");
        assert!(
            output.manifest_json.find("\"Alpha\"").unwrap()
                < output.manifest_json.find("\"Zebra\"").unwrap()
        );
    }

    #[test]
    fn quoted_name_keeps_its_id_but_gets_a_portable_file_name() {
        let name = "Kongming, \"Sleeping Dragon\"";
        let source = card(
            "normal",
            "oracle-kongming",
            name,
            vec![face(
                name,
                "Legendary Creature — Human Advisor",
                "Vigilance",
            )],
        );
        let output = build(
            vec![source],
            Selection::Single(name),
            &ExistingCards::default(),
            "fixture",
            false,
        )
        .unwrap();
        assert_eq!(
            output.files[0].file_name,
            "kongming,_sleeping_dragon.ron.scaffold"
        );
        assert!(output.files[0]
            .contents
            .contains("id: \"kongming,_\\\"sleeping_dragon\\\"\""));
    }

    #[test]
    fn existing_single_card_is_refused_unless_inspect_only() {
        let source = card(
            "normal",
            "oracle-alpha",
            "Alpha",
            vec![face("Alpha", "Creature — Wizard", "Ward {2}")],
        );
        let existing = existing("alpha", "Alpha", None);
        assert!(build(
            vec![source.clone()],
            Selection::Single("Alpha"),
            &existing,
            "fixture",
            false,
        )
        .is_err());
        let inspection = build(
            vec![source],
            Selection::Single("Alpha"),
            &existing,
            "fixture",
            true,
        )
        .unwrap();
        assert!(inspection.files.is_empty());
        assert!(inspection.manifest_json.contains("\"inspect_only\": true"));
    }

    #[test]
    fn art_series_record_does_not_make_its_card_ambiguous() {
        let alpha = card(
            "normal",
            "oracle-alpha",
            "Alpha",
            vec![face("Alpha", "Creature — Wizard", "Ward {2}")],
        );
        let art = card(
            "art_series",
            "oracle-art",
            "Alpha // Alpha",
            vec![face("Alpha", "Card", ""), face("Alpha", "Card", "")],
        );
        let output = build(
            vec![art, alpha],
            Selection::Single("Alpha"),
            &ExistingCards::default(),
            "fixture",
            false,
        )
        .unwrap();
        assert_eq!(output.files.len(), 1);
        assert!(output.files[0].contents.contains("oracle-alpha"));
    }

    #[test]
    fn a_name_reused_as_a_face_scaffolds_the_card_that_owns_it() {
        let spell = |id: &str, name: &str| {
            card(
                "normal",
                id,
                name,
                vec![face(name, "Instant", "Draw a card.")],
            )
        };
        let pair = |layout: &str, id: &str, first: &str, second: &str| {
            card(
                layout,
                id,
                &format!("{first} // {second}"),
                vec![
                    face(first, "Creature — Human", "Reach"),
                    face(second, "Instant", "Draw a card."),
                ],
            )
        };
        let output = build(
            vec![
                spell("oracle-brainstorm", "Brainstorm"),
                pair("prepare", "oracle-trio", "Harmonized Trio", "Brainstorm"),
                spell("oracle-bind", "Bind"),
                pair("split", "oracle-playtest", "Bind", "Liberate"),
            ],
            Selection::Batch("Brainstorm\nHarmonized Trio\nBind\nLiberate\n"),
            &ExistingCards::default(),
            "fixture",
            false,
        )
        .unwrap();
        let manifest: Value = serde_json::from_str(&output.manifest_json).unwrap();
        assert_eq!(output.files.len(), 3, "{manifest}");
        for id in ["oracle-brainstorm", "oracle-trio", "oracle-bind"] {
            assert!(output.files.iter().any(|file| file.contents.contains(id)));
        }
        // The registry would reject a definition whose face alias is another card's name.
        assert_eq!(manifest["rejected"][0]["requested_name"], "Liberate");
    }

    #[test]
    fn manifest_separates_unknown_ambiguous_existing_and_unsupported() {
        let alpha = card(
            "normal",
            "oracle-alpha",
            "Alpha",
            vec![face("Alpha", "Creature — Wizard", "Ward {2}")],
        );
        let shared_a = card(
            "modal_dfc",
            "oracle-a",
            "First // Shared",
            vec![
                face("First", "Creature — Elf", "Reach"),
                face("Shared", "Land", ""),
            ],
        );
        let shared_b = card(
            "modal_dfc",
            "oracle-b",
            "Second // Shared",
            vec![
                face("Second", "Creature — Elf", "Reach"),
                face("Shared", "Land", ""),
            ],
        );
        let leveler = card(
            "leveler",
            "oracle-leveler",
            "Unsupported Leveler",
            vec![face(
                "Unsupported Leveler",
                "Creature — Human",
                "Level up {1}",
            )],
        );
        let existing = existing("alpha", "Alpha", None);
        let output = build(
            vec![leveler, shared_b, alpha, shared_a],
            Selection::Batch("Missing\nShared\nAlpha\nUnsupported Leveler\n"),
            &existing,
            "fixture",
            false,
        )
        .unwrap();
        let manifest: Value = serde_json::from_str(&output.manifest_json).unwrap();
        assert_eq!(manifest["rejected"].as_array().unwrap().len(), 2);
        assert!(manifest["rejected"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["requested_name"] == "Unsupported Leveler"
                && entry["reason"] == "unsupported source layout \"leveler\""));
        assert_eq!(manifest["ambiguous"].as_array().unwrap().len(), 1);
        assert_eq!(manifest["already_implemented"].as_array().unwrap().len(), 1);
        assert!(output.files.is_empty());
    }

    #[test]
    fn source_id_collisions_are_rejected() {
        let one = card(
            "normal",
            "oracle-one",
            "Pharika's Chosen",
            vec![face("Pharika's Chosen", "Creature — Snake", "Deathtouch")],
        );
        let mut two = card(
            "normal",
            "oracle-two",
            "Pharikas Chosen",
            vec![face("Pharikas Chosen", "Creature — Snake", "Ward {3}")],
        );
        let output = build(
            vec![one.clone(), two.clone()],
            Selection::Batch("Pharika's Chosen\nPharikas Chosen\n"),
            &ExistingCards::default(),
            "fixture",
            false,
        )
        .unwrap();
        assert!(output.files.is_empty());
        assert!(output
            .manifest_json
            .contains("collides with another Oracle identity"));
        // Selecting one by Oracle ID settles the collision, and the draft records the choice.
        let id = "9f0c1f5e-5c8a-4a38-8d5e-3a8d0f6a7b11";
        two["oracle_id"] = json!(id);
        let selected = build(
            vec![one, two],
            Selection::Single(id),
            &ExistingCards::default(),
            "fixture",
            false,
        )
        .unwrap();
        assert!(selected.files[0]
            .contents
            .contains(&format!("oracle_id: {id:?},")));
    }

    const LEGAL: &str = "62411ced-843e-4b63-bdf6-dafb2ac27047";
    const PLAYTEST: &str = "298a6369-1c1f-4d75-aa97-69c56323c122";

    fn split(oracle_id: &str, first: &str, second: &str, second_type: &str) -> Value {
        let mut faces = vec![face(first, "Instant", ""), face(second, second_type, "")];
        for value in &mut faces {
            let fields = value.as_object_mut().unwrap();
            fields.remove("power");
            fields.remove("toughness");
        }
        card("split", oracle_id, &format!("{first} // {second}"), faces)
    }

    fn manifest(result: Result<ScaffoldOutput, String>) -> Value {
        let json = result.map_or_else(|rejected| rejected, |output| output.manifest_json);
        serde_json::from_str(&json).unwrap()
    }

    /// Fast // Furious: the legal card and a playtest card share every name, so only an Oracle ID
    /// tells them apart, and the draft has to pin the one it was filled from.
    #[test]
    fn an_oracle_id_selects_and_pins_one_of_two_same_name_records() {
        let records = || {
            vec![
                split(PLAYTEST, "Fast", "Furious", "Instant"),
                split(LEGAL, "Fast", "Furious", "Sorcery"),
            ]
        };
        let none = ExistingCards::default();
        let by_name = build(
            records(),
            Selection::Single("Fast // Furious"),
            &none,
            "fixture",
            false,
        );
        assert_eq!(
            manifest(by_name)["ambiguous"][0]["oracle_ids"],
            json!([PLAYTEST, LEGAL])
        );
        for (index, oracle_id) in [PLAYTEST, LEGAL].into_iter().enumerate() {
            let selected = Selection::Single(oracle_id);
            let output = build(records(), selected, &none, "fixture", false).unwrap();
            let resolved = output.files[0]
                .contents
                .lines()
                .filter(|line| !line.contains("_unresolved: true"))
                .collect::<Vec<_>>()
                .join("\n");
            let registry = crate::registry::from_authoring_draft(&resolved).unwrap();
            let definition = registry.get("fast_furious").unwrap();
            assert_eq!(definition.oracle_id.as_ref().unwrap().as_str(), oracle_id);
            assert_eq!(
                crate::authoring::identity::compare(definition, &records()[index]),
                []
            );
        }
        // One card ID can hold only one of them.
        let both = format!("{PLAYTEST}\n{LEGAL}\n");
        let both = manifest(build(
            records(),
            Selection::Batch(&both),
            &none,
            "fixture",
            false,
        ));
        assert_eq!(both["scaffolded"].as_array().unwrap().len(), 1, "{both}");
        assert_eq!(both["rejected"].as_array().unwrap().len(), 1, "{both}");
        // Nor may the other one be reported as implemented once one is.
        let shipped = existing("fast_furious", "Fast // Furious", Some(LEGAL));
        let report = |selected| {
            let selected = Selection::Single(selected);
            manifest(build(records(), selected, &shipped, "fixture", false))
        };
        assert_eq!(report(LEGAL)["already_implemented"][0]["oracle_id"], LEGAL);
        let other = report(PLAYTEST);
        assert_eq!(other["already_implemented"], json!([]));
        let reason = other["rejected"][0]["reason"].as_str().unwrap();
        assert!(reason.contains(LEGAL), "{reason}");
    }

    #[test]
    fn an_oracle_id_needs_no_pin_without_a_collision_and_must_name_a_game_card() {
        let alone = || split(LEGAL, "Fast", "Furious", "Sorcery");
        let none = ExistingCards::default();
        let selected = Selection::Single(LEGAL);
        let output = build(vec![alone()], selected, &none, "fixture", false).unwrap();
        assert!(!output.files[0].contents.contains("\n  oracle_id:"));
        let mut token = alone();
        token["layout"] = json!("token");
        let unknown = manifest(build(vec![token], selected, &none, "fixture", false));
        assert_eq!(unknown["rejected"][0]["reason"], "unknown Oracle ID");
    }

    /// An Oracle ID settles which card takes a shared name or card ID. It does not let a face take
    /// the name of a different card.
    #[test]
    fn an_oracle_id_does_not_excuse_a_face_named_after_another_card() {
        let owner = card(
            "normal",
            LEGAL,
            "Bind",
            vec![face("Bind", "Instant", "Draw a card.")],
        );
        let records = vec![owner, split(PLAYTEST, "Bind", "Liberate", "Instant")];
        let result = manifest(build(
            records,
            Selection::Single(PLAYTEST),
            &ExistingCards::default(),
            "fixture",
            false,
        ));
        assert!(
            result["rejected"][0]["reason"]
                .as_str()
                .unwrap()
                .contains("\"Bind\" collides"),
            "{result}"
        );
    }

    #[test]
    fn output_writer_rejects_embedded_data_and_every_overwrite() {
        let output = ScaffoldOutput {
            manifest_json: "{}\n".into(),
            files: vec![ScaffoldFile {
                file_name: "alpha.ron.scaffold".into(),
                contents: "fixture".into(),
            }],
        };
        let root =
            std::env::temp_dir().join(format!("cockatrice-scaffold-test-{}", std::process::id()));
        let data = root.join("tricerules-cards").join("data");
        let safe = root.join("scaffolds");
        assert!(write_directory(&output, &data.join("drafts"), &data)
            .unwrap_err()
            .contains("embedded card data"));
        write_directory(&output, &safe, &data).unwrap();
        assert!(write_directory(&output, &safe, &data)
            .unwrap_err()
            .contains("refusing to overwrite"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn build_script_only_discovers_ron_below_data() {
        let build_script = include_str!("../../build.rs");
        assert!(build_script.contains("manifest_dir.join(\"data\")"));
        assert!(build_script.contains("e == \"ron\""));
        assert!("alpha.ron.scaffold".ends_with(".scaffold"));
    }
}
