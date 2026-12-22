//! Verified Oracle bulk provenance and presentation fingerprints shared by authoring tools.

use super::{normalize_name, str_field};
use crate::CardRegistry;
use flate2::read::GzDecoder;
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};

#[derive(Debug, Deserialize)]
pub struct BulkMetadata {
    #[serde(rename = "type")]
    pub kind: String,
    pub id: String,
    pub updated_at: String,
    pub jsonl_download_uri: String,
    pub sha256: String,
}

pub fn hash_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path)
        .map_err(|error| format!("cannot open {} for hashing: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| format!("cannot hash {}: {error}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

pub fn provenance_from_metadata(
    metadata: &BulkMetadata,
    actual_sha256: &str,
) -> Result<String, String> {
    if metadata.kind != "oracle_cards" {
        return Err(format!(
            "metadata describes {:?}, expected oracle_cards",
            metadata.kind
        ));
    }
    if !metadata.sha256.eq_ignore_ascii_case(actual_sha256) {
        return Err(format!(
            "bulk SHA-256 mismatch: metadata has {}, input is {actual_sha256}",
            metadata.sha256
        ));
    }
    if metadata.id.trim().is_empty()
        || metadata.updated_at.trim().is_empty()
        || metadata.jsonl_download_uri.trim().is_empty()
    {
        return Err("bulk metadata is missing id, updated_at, or jsonl_download_uri".into());
    }
    Ok(format!(
        "Scryfall {} {} updated {} sha256:{}",
        metadata.kind, metadata.id, metadata.updated_at, actual_sha256
    ))
}

pub fn load_provenance(input: &Path, metadata_path: &Path) -> Result<String, String> {
    let actual_sha256 = hash_file(input)?;
    let metadata_file = fs::File::open(metadata_path).map_err(|error| {
        format!(
            "cannot open bulk metadata {}: {error}; fetch the input with fetch-scryfall-bulk",
            metadata_path.display()
        )
    })?;
    let metadata: BulkMetadata = serde_json::from_reader(BufReader::new(metadata_file))
        .map_err(|error| format!("cannot parse {}: {error}", metadata_path.display()))?;
    provenance_from_metadata(&metadata, &actual_sha256)
}

pub fn default_metadata_path(input: &Path) -> PathBuf {
    PathBuf::from(format!("{}.meta.json", input.display()))
}

pub fn for_each_jsonl<R: BufRead>(
    mut reader: R,
    mut visit: impl FnMut(Value) -> bool,
) -> Result<usize, String> {
    let mut line = String::new();
    let mut line_number = 0usize;
    loop {
        line.clear();
        let bytes = reader
            .read_line(&mut line)
            .map_err(|error| format!("failed to read JSONL line {}: {error}", line_number + 1))?;
        if bytes == 0 {
            break;
        }
        line_number += 1;
        if line.trim().is_empty() {
            continue;
        }
        let value = serde_json::from_str(&line)
            .map_err(|error| format!("invalid JSONL record on line {line_number}: {error}"))?;
        if !visit(value) {
            break;
        }
    }
    Ok(line_number)
}

pub fn for_each_gzipped_jsonl(
    path: &Path,
    visit: impl FnMut(Value) -> bool,
) -> Result<usize, String> {
    let file =
        fs::File::open(path).map_err(|error| format!("cannot open {}: {error}", path.display()))?;
    let decoder = GzDecoder::new(file);
    for_each_jsonl(BufReader::new(decoder), visit)
}

pub fn read_gzipped_jsonl(reader: impl Read) -> Result<Vec<Value>, String> {
    let decoder = GzDecoder::new(reader);
    let mut values = Vec::new();
    for_each_jsonl(BufReader::new(decoder), |value| {
        values.push(value);
        true
    })?;
    Ok(values)
}

/// Bucket directory for a card id: its first ASCII letter, else `_`.
pub fn bucket(id: &str) -> char {
    id.chars()
        .find(|c| c.is_ascii_alphabetic())
        .map(|c| c.to_ascii_lowercase())
        .unwrap_or('_')
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePresentationFace {
    pub name: String,
    pub oracle_text_sha256: String,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourcePresentationCard {
    pub name: String,
    pub faces: Vec<SourcePresentationFace>,
    /// The record's CR 903.4 `color_identity`, in WUBRG order; `None` when absent or unreadable.
    pub color_identity: Option<Vec<crate::Color>>,
}

pub fn normalized_oracle_text_sha256(text: &str) -> String {
    let normalized = crate::external_oracle_lines(text).join("\n");
    format!("{:x}", Sha256::digest(normalized.as_bytes()))
}

pub fn source_presentation_card(card: &Value) -> Option<SourcePresentationCard> {
    // Tokens, emblems, art cards and front cards have their own display identity. A same-name
    // display record must not make a real card's fingerprint ambiguous (Ajani's Pridemate,
    // Spellgorger Weird, Drowned).
    if crate::is_non_game_layout(str_field(card, "layout")) {
        return None;
    }
    let name = str_field(card, "name").trim();
    if name.is_empty() {
        return None;
    }
    let faces = card
        .get("card_faces")
        .and_then(Value::as_array)
        .filter(|faces| !faces.is_empty())
        .map(|faces| {
            // A face without rules text (a vanilla Adventurer creature) has nothing to pin, but
            // must not hide the text of its other faces.
            faces
                .iter()
                .filter_map(|face| {
                    let face_name = str_field(face, "name").trim();
                    let oracle_text = str_field(face, "oracle_text");
                    (!face_name.is_empty() && !oracle_text.is_empty()).then(|| {
                        SourcePresentationFace {
                            name: face_name.to_string(),
                            oracle_text_sha256: normalized_oracle_text_sha256(oracle_text),
                            lines: crate::external_oracle_lines(oracle_text),
                        }
                    })
                })
                .collect::<Vec<_>>()
        })
        .filter(|faces| !faces.is_empty())
        .or_else(|| {
            let oracle_text = str_field(card, "oracle_text");
            (!oracle_text.is_empty()).then(|| {
                vec![SourcePresentationFace {
                    name: name.to_string(),
                    oracle_text_sha256: normalized_oracle_text_sha256(oracle_text),
                    lines: crate::external_oracle_lines(oracle_text),
                }]
            })
        })?;
    Some(SourcePresentationCard {
        name: name.to_string(),
        faces,
        color_identity: source_color_identity(card),
    })
}

fn source_color_identity(card: &Value) -> Option<Vec<crate::Color>> {
    let symbols = card.get("color_identity")?.as_array()?;
    let mut colors = symbols
        .iter()
        .map(|symbol| match symbol.as_str()? {
            "W" => Some(crate::Color::White),
            "U" => Some(crate::Color::Blue),
            "B" => Some(crate::Color::Black),
            "R" => Some(crate::Color::Red),
            "G" => Some(crate::Color::Green),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    colors.sort_by_key(|color| *color as u8);
    Some(colors)
}

/// CR 903.4: every shipped card's computed Commander color identity must equal its pinned
/// source record's. Identity is read from typed rules data, so a mismatch means a printed
/// position the identity walk does not reach, a missing color indicator, or reminder text
/// authored as if it were printed. Ambiguous or unsourced cards are covered by other checks.
pub fn check_color_identities(
    registry: &CardRegistry,
    sources: &PresentationSources,
) -> Result<(), String> {
    let letters = |colors: &[crate::Color]| -> String {
        colors
            .iter()
            .map(|color| match color {
                crate::Color::White => 'W',
                crate::Color::Blue => 'U',
                crate::Color::Black => 'B',
                crate::Color::Red => 'R',
                crate::Color::Green => 'G',
            })
            .collect()
    };
    let mut mismatches = registry
        .definitions()
        .filter(|definition| !registry.is_token(&definition.id))
        .filter_map(|definition| {
            let expected = sources.cards.get(&definition.id)?.color_identity.as_ref()?;
            let computed = definition.color_identity();
            (&computed != expected).then(|| {
                format!(
                    "{}: computed {{{}}}, source {{{}}}",
                    definition.id,
                    letters(&computed),
                    letters(expected)
                )
            })
        })
        .collect::<Vec<_>>();
    if mismatches.is_empty() {
        return Ok(());
    }
    mismatches.sort();
    Err(format!(
        "Commander color identity differs from the pinned source:\n{}",
        mismatches.join("\n")
    ))
}

/// Pinned presentation sources keyed by registry card id.
#[derive(Debug, Default)]
pub struct PresentationSources {
    pub cards: HashMap<String, SourcePresentationCard>,
    /// Card ids whose same-name game records disagree. These fail closed (no fingerprint) and
    /// the audit names every contributing layout and Oracle id, so the author can either pin
    /// the definition's `oracle_id` or diagnose a new display-only layout directly.
    pub ambiguous: BTreeMap<String, AmbiguousSource>,
    seen: HashMap<String, AmbiguousSource>,
    pinned_found: BTreeSet<String>,
}

/// Every game record that contributed to one card id's name-keyed source lookup.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AmbiguousSource {
    pub layouts: BTreeSet<String>,
    pub oracle_ids: BTreeSet<String>,
}

impl PresentationSources {
    /// Record one external record found under `card_id`'s name. With an Oracle-id `pin`, a
    /// same-name record of another identity is a different card and is ignored outright.
    pub fn add(&mut self, card_id: &str, pin: Option<&crate::OracleId>, card: &Value) {
        let oracle_id = str_field(card, "oracle_id");
        if pin.is_some_and(|pin| pin.as_str() != oracle_id) {
            return;
        }
        let Some(source) = source_presentation_card(card) else {
            return;
        };
        if pin.is_some() {
            self.pinned_found.insert(card_id.to_string());
        }
        let layout = match str_field(card, "layout") {
            "" => "unknown",
            layout => layout,
        };
        let seen = self.seen.entry(card_id.to_string()).or_default();
        seen.layouts.insert(layout.to_string());
        if !oracle_id.is_empty() {
            seen.oracle_ids.insert(oracle_id.to_string());
        }
        if let Some(ambiguous) = self.ambiguous.get_mut(card_id) {
            *ambiguous = seen.clone();
            return;
        }
        match self.cards.get(card_id) {
            Some(existing) if existing != &source => {
                self.cards.remove(card_id);
                self.ambiguous.insert(card_id.to_string(), seen.clone());
            }
            None => {
                self.cards.insert(card_id.to_string(), source);
            }
            _ => {}
        }
    }

    /// Fail when a definition pins an Oracle id that no same-name game record carries: the pin
    /// is stale or mistyped, and silently fingerprinting nothing would hide that.
    fn check_pins(&self, registry: &CardRegistry) -> Result<(), String> {
        let missing = registry
            .definitions()
            .filter_map(|definition| {
                let pin = definition.oracle_id.as_ref()?;
                (!self.pinned_found.contains(&definition.id)).then(|| {
                    format!(
                        "{}: pinned oracle_id {pin} is not a game record named {:?}",
                        definition.id, definition.name
                    )
                })
            })
            .collect::<Vec<_>>();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "pinned Oracle identities are absent from the pinned input:\n{}",
                missing.join("\n")
            ))
        }
    }
}

pub fn collect_presentation_sources(
    input: &Path,
    registry: &CardRegistry,
) -> Result<PresentationSources, String> {
    let mut sources = PresentationSources::default();
    for_each_gzipped_jsonl(input, |card| {
        if let Some(card_id) = registry.id_for_name(str_field(&card, "name")) {
            let pin = registry
                .get(card_id)
                .and_then(|definition| definition.oracle_id.as_ref());
            sources.add(card_id, pin, &card);
        }
        true
    })?;
    sources.check_pins(registry)?;
    Ok(sources)
}

/// The pinned source face fingerprinted for one authored face, by the registry's pairing rule.
fn matching_source_face<'a>(
    definition: &crate::CardDefinition,
    face: &crate::CardFace,
    source: &'a SourcePresentationCard,
) -> Option<&'a SourcePresentationFace> {
    if definition.faces.len() == 1 && source.faces.len() == 1 {
        source.faces.first()
    } else {
        source
            .faces
            .iter()
            .find(|candidate| normalize_name(&candidate.name) == normalize_name(&face.name))
    }
}

/// Every `OracleFragment` selector authored anywhere on one face.
pub fn face_fragment_selectors(
    face: &crate::CardFace,
) -> Result<BTreeSet<(u16, crate::OracleFragmentPart)>, String> {
    let mut found = BTreeSet::new();
    crate::visit_face_presentations(face, |node| {
        if let crate::NodePresentation::Ability(crate::AbilityPresentation::OracleFragment {
            line,
            part,
        }) = node.subject.presentation()
        {
            found.insert((*line, *part));
        }
    });
    Ok(found)
}

/// Resolve every authored fragment selector against its pinned face. Any selector without a
/// fingerprinted face, or that is unresolvable or ambiguous there, fails the whole table.
pub fn render_fragment_registry(
    provenance: &str,
    registry: &CardRegistry,
    source_cards: &HashMap<String, SourcePresentationCard>,
) -> Result<String, String> {
    let mut definitions = registry.definitions().collect::<Vec<_>>();
    definitions.sort_by(|left, right| left.id.cmp(&right.id));
    let mut output = format!("# {provenance}\n# card_id\tface_id\tline\tpart\tstart\tend\n");
    let mut problems = Vec::new();
    for definition in definitions {
        for face in &definition.faces {
            let selectors = face_fragment_selectors(face)?;
            if selectors.is_empty() {
                continue;
            }
            let source_face = source_cards
                .get(&definition.id)
                .and_then(|source| matching_source_face(definition, face, source));
            for (line, part) in selectors {
                let owner = format!("{} / {} line {line} {part}", definition.id, face.face_id);
                let Some(source_face) = source_face else {
                    problems.push(format!(
                        "{owner}: no fingerprinted face in the pinned input"
                    ));
                    continue;
                };
                let Some(text) = source_face.lines.get(usize::from(line).wrapping_sub(1)) else {
                    problems.push(format!(
                        "{owner}: line out of range ({} available)",
                        source_face.lines.len()
                    ));
                    continue;
                };
                match crate::resolve_oracle_fragment(text, part) {
                    Ok((start, end)) => output.push_str(&format!(
                        "{}\t{}\t{line}\t{part}\t{start}\t{end}\n",
                        definition.id, face.face_id
                    )),
                    Err(error) => problems.push(format!("{owner}: {error}")),
                }
            }
        }
    }
    if problems.is_empty() {
        Ok(output)
    } else {
        Err(format!(
            "Oracle fragment selectors failed:\n  {}",
            problems.join("\n  ")
        ))
    }
}

pub fn render_presentation_registry(
    provenance: &str,
    registry: &CardRegistry,
    source_cards: &HashMap<String, SourcePresentationCard>,
) -> String {
    let mut definitions = registry.definitions().collect::<Vec<_>>();
    definitions.sort_by(|left, right| left.id.cmp(&right.id));
    let mut output = format!(
        "# {provenance}\n# card_id\tcard_name\tface_id\tface_name\tnormalized_oracle_text_sha256\n"
    );
    for definition in definitions {
        let Some(source) = source_cards.get(&definition.id) else {
            continue;
        };
        for face in &definition.faces {
            let Some(source_face) = matching_source_face(definition, face, source) else {
                continue;
            };
            output.push_str(&format!(
                "{}\t{}\t{}\t{}\t{}\n",
                definition.id,
                source.name.replace(['\t', '\n', '\r'], " "),
                face.face_id,
                source_face.name.replace(['\t', '\n', '\r'], " "),
                source_face.oracle_text_sha256,
            ));
        }
    }
    output
}

pub fn collect_ron_files(root: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    if !root.exists() {
        return Ok(());
    }
    for entry in
        fs::read_dir(root).map_err(|error| format!("cannot read {}: {error}", root.display()))?
    {
        let path = entry
            .map_err(|error| format!("cannot read {} entry: {error}", root.display()))?
            .path();
        if path.is_dir() {
            collect_ron_files(&path, files)?;
        } else if path.extension().and_then(|value| value.to_str()) == Some("ron") {
            files.push(path);
        }
    }
    Ok(())
}

pub fn check_presentation_registry(path: &Path, expected: &str) -> Result<(), String> {
    match fs::read_to_string(path) {
        Ok(actual) if actual == expected => Ok(()),
        Ok(_) => Err(format!("content drift: {}", path.display())),
        Err(error) => Err(format!("missing {}: {error}", path.display())),
    }
}

pub fn write_if_changed(path: &Path, contents: &str) -> io::Result<bool> {
    match fs::read(path) {
        Ok(existing) if existing == contents.as_bytes() => Ok(false),
        Ok(_) => {
            fs::write(path, contents)?;
            Ok(true)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::write(path, contents)?;
            Ok(true)
        }
        Err(error) => Err(error),
    }
}

pub fn refresh_presentation_registry(path: &Path, expected: &str) -> Result<bool, String> {
    write_if_changed(path, expected).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use serde_json::json;
    use std::io::Write;

    /// The corpus guard reports a computed identity that differs from the source record and
    /// accepts one that matches; the draft below has no printed red, so a red source fails.
    #[test]
    fn color_identity_check_names_each_card_whose_identity_differs() {
        let registry = crate::registry::from_authoring_draft(
            r#"(id: "identity_fixture", name: "Identity Fixture", face_id: "identity_fixture",
                mana_cost: "{1}{G}", types: ["Creature", "Elf"], power: 1, toughness: 1)"#,
        )
        .expect("fixture parses");
        let source = |identity: &str| {
            let mut sources = PresentationSources::default();
            sources.add(
                "identity_fixture",
                None,
                &json!({"name": "Identity Fixture", "layout": "normal",
                    "oracle_text": "Fixture.", "color_identity": [identity]}),
            );
            sources
        };
        check_color_identities(&registry, &source("G")).expect("matching identity");
        let error = check_color_identities(&registry, &source("R")).expect_err("mismatch");
        assert!(
            error.contains("identity_fixture: computed {G}, source {R}"),
            "{error}"
        );
    }

    #[test]
    fn provenance_uses_verified_bulk_metadata_instead_of_wall_clock() {
        let metadata = BulkMetadata {
            kind: "oracle_cards".into(),
            id: "bulk-id".into(),
            updated_at: "2026-08-25T16:01:52.435-05:00".into(),
            jsonl_download_uri: "https://data.scryfall.io/oracle-cards/example.jsonl.gz".into(),
            sha256: "abc123".into(),
        };
        assert_eq!(
            provenance_from_metadata(&metadata, "abc123").unwrap(),
            "Scryfall oracle_cards bulk-id updated 2026-08-25T16:01:52.435-05:00 sha256:abc123"
        );
        assert!(provenance_from_metadata(&metadata, "different").is_err());
    }

    #[test]
    fn provenance_rejects_invalid_type_and_missing_or_blank_sidecar_fields() {
        let base = json!({
            "type":"oracle_cards", "id":"bulk-id", "updated_at":"date",
            "jsonl_download_uri":"https://example.invalid/bulk.gz", "sha256":"abc123"
        });
        let valid: BulkMetadata = serde_json::from_value(base.clone()).unwrap();
        assert!(provenance_from_metadata(&valid, "abc123").is_ok());
        for field in ["type", "id", "updated_at", "jsonl_download_uri", "sha256"] {
            let mut invalid = base.clone();
            invalid.as_object_mut().unwrap().remove(field);
            assert!(
                serde_json::from_value::<BulkMetadata>(invalid).is_err(),
                "{field}"
            );
        }
        for field in ["id", "updated_at", "jsonl_download_uri"] {
            let mut blank = base.clone();
            blank[field] = json!("  ");
            let metadata: BulkMetadata = serde_json::from_value(blank).unwrap();
            assert!(
                provenance_from_metadata(&metadata, "abc123").is_err(),
                "{field}"
            );
        }
        let mut wrong_type = base.clone();
        wrong_type["type"] = json!("oracle_tags");
        let metadata: BulkMetadata = serde_json::from_value(wrong_type).unwrap();
        assert!(provenance_from_metadata(&metadata, "abc123").is_err());
        let mut wrong_types = base;
        wrong_types["updated_at"] = json!(42);
        assert!(serde_json::from_value::<BulkMetadata>(wrong_types).is_err());
    }

    #[test]
    fn gzip_jsonl_reads_records_and_rejects_malformed_lines() {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        writeln!(encoder, "{}", json!({"name":"First"})).unwrap();
        writeln!(encoder).unwrap();
        writeln!(encoder, "{}", json!({"name":"Second"})).unwrap();
        let values = read_gzipped_jsonl(encoder.finish().unwrap().as_slice()).unwrap();
        assert_eq!(values.len(), 2);
        assert_eq!(str_field(&values[0], "name"), "First");
        assert_eq!(str_field(&values[1], "name"), "Second");
        assert!(for_each_jsonl("{broken}\n".as_bytes(), |_| true).is_err());
    }

    #[test]
    fn check_reports_missing_or_changed_registry_without_repairing_it() {
        let root = std::env::temp_dir().join(format!("source-registry-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let path = root.join("fingerprints.tsv");
        assert!(check_presentation_registry(&path, "canonical\n").is_err());
        fs::write(&path, "stale\n").unwrap();
        assert!(check_presentation_registry(&path, "canonical\n").is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), "stale\n");
        let _ = fs::remove_dir_all(root);
    }

    fn fragment_fixture(part: &str) -> (CardRegistry, HashMap<String, SourcePresentationCard>) {
        let chunk = format!(
            r#"(id: "fragment_probe", name: "Fragment Probe", face_id: "fragment_probe",
                mana_cost: "{{1}}", types: ["Creature"], power: 1, toughness: 1,
                activated_abilities: [(ability_id: "activated_01",
                    presentation: OracleFragment(line: 1, part: {part}),
                    costs: [Tap], effect: [Draw(count: 1)])])"#
        );
        let registry = CardRegistry::from_chunks_and_tokens(&[chunk.as_str()], &[])
            .expect("fragment fixture registry");
        let card = json!({"name":"Fragment Probe", "layout":"normal",
            "oracle_text":"Enchanted creature has \"{T}: Draw a card.\""});
        let source = source_presentation_card(&card).unwrap();
        (
            registry,
            HashMap::from([("fragment_probe".to_string(), source)]),
        )
    }

    #[test]
    fn fragment_registry_records_offsets_and_fails_unresolvable_ambiguous_or_missing_faces() {
        let (registry, sources) = fragment_fixture("Quote(1)");
        let rendered = render_fragment_registry("provenance", &registry, &sources).unwrap();
        assert_eq!(
            rendered,
            "# provenance\n# card_id\tface_id\tline\tpart\tstart\tend\n\
             fragment_probe\tfragment_probe\t1\tquote:1\t24\t41\n"
        );
        assert!(
            !rendered.contains("Draw a card"),
            "the table stores offsets only"
        );

        let (registry, sources) = fragment_fixture("Quote(2)");
        let error = render_fragment_registry("provenance", &registry, &sources).unwrap_err();
        assert!(error.contains("unresolvable"), "{error}");

        let (registry, mut sources) = fragment_fixture("Quote(1)");
        sources.get_mut("fragment_probe").unwrap().faces[0].lines =
            vec!["Enchanted creature has \"{T}: Draw a card.".into()];
        let error = render_fragment_registry("provenance", &registry, &sources).unwrap_err();
        assert!(error.contains("ambiguous"), "{error}");

        let (registry, _) = fragment_fixture("Quote(1)");
        let error = render_fragment_registry("provenance", &registry, &HashMap::new()).unwrap_err();
        assert!(error.contains("no fingerprinted face"), "{error}");
    }

    #[test]
    fn stale_fragment_table_is_content_drift() {
        let (registry, sources) = fragment_fixture("Quote(1)");
        let expected = render_fragment_registry("provenance", &registry, &sources).unwrap();
        let root = std::env::temp_dir().join(format!("fragment-registry-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let path = root.join("oracle_fragments.tsv");
        fs::write(&path, expected.replace("\t41\n", "\t40\n")).unwrap();
        let error = check_presentation_registry(&path, &expected).unwrap_err();
        assert!(error.contains("content drift"), "{error}");
        fs::write(&path, &expected).unwrap();
        assert!(check_presentation_registry(&path, &expected).is_ok());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_textless_face_does_not_hide_the_text_of_the_other_face() {
        let card = json!({"name":"Plain Knight // Fancy Spell", "layout":"adventure", "card_faces":[
            {"name":"Plain Knight", "oracle_text":""},
            {"name":"Fancy Spell", "oracle_text":"Draw a card."}
        ]});
        let faces = source_presentation_card(&card).unwrap().faces;
        assert_eq!(faces.len(), 1);
        assert_eq!(faces[0].name, "Fancy Spell");
    }

    #[test]
    fn token_sources_do_not_shadow_card_fingerprints_and_conflicts_fail_closed() {
        let token = json!({"name":"Shared Name", "layout":"token", "oracle_text":"Token"});
        assert!(source_presentation_card(&token).is_none());
        let mut sources = PresentationSources::default();
        let card = json!({"name":"Shared Name", "layout":"normal", "oracle_text":"Card"});
        sources.add("shared_name", None, &card);
        sources.add("shared_name", None, &token);
        sources.add("shared_name", None, &card);
        assert!(sources.cards.contains_key("shared_name"));
        assert!(sources.ambiguous.is_empty());
        let other = json!({"name":"Shared Name", "layout":"saga", "oracle_text":"Other"});
        sources.add("shared_name", None, &other);
        assert!(!sources.cards.contains_key("shared_name"));
        assert_eq!(
            sources.ambiguous["shared_name"].layouts,
            BTreeSet::from(["normal".to_string(), "saga".to_string()])
        );
        // A later identical record cannot resurrect a failed-closed source.
        sources.add("shared_name", None, &card);
        assert!(!sources.cards.contains_key("shared_name"));
    }

    #[test]
    fn front_card_records_do_not_make_drowned_ambiguous() {
        // Pinned Oracle 3da87e58-6a4b-48c3-873c-bc654277d4df and the Foundations Jumpstart
        // front card 4808e39c-213b-4034-bbc4-f8450b82817d share the name with different text.
        let drowned = json!({
            "oracle_id":"3da87e58-6a4b-48c3-873c-bc654277d4df", "name":"Drowned",
            "layout":"normal", "oracle_text":"{B}: Regenerate this creature."
        });
        let front = json!({
            "oracle_id":"4808e39c-213b-4034-bbc4-f8450b82817d", "name":"Drowned",
            "layout":"front_card", "oracle_text":"(Theme color: {U}.)"
        });
        assert!(source_presentation_card(&front).is_none());
        let expected = source_presentation_card(&drowned).unwrap();
        for order in [[&drowned, &front], [&front, &drowned]] {
            let mut sources = PresentationSources::default();
            for record in order {
                sources.add("drowned", None, record);
            }
            assert!(sources.ambiguous.is_empty());
            assert_eq!(sources.cards["drowned"], expected);
            assert_eq!(
                sources.cards["drowned"].faces[0].oracle_text_sha256,
                normalized_oracle_text_sha256("{B}: Regenerate this creature.")
            );
        }
    }

    fn red_herring_records() -> (Value, Value) {
        // Pinned Oracle f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29 (Murders at Karlov Manor) and the
        // Mystery Booster 2 playtest card 0e99efaf-6402-44c5-ae8b-1f5bb1b68333 share the name.
        let real = json!({
            "oracle_id":"f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29", "name":"Red Herring",
            "layout":"normal",
            "oracle_text":"Haste\nThis creature attacks each combat if able.\n\
                {2}, Sacrifice this creature: Draw a card."
        });
        let playtest = json!({
            "oracle_id":"0e99efaf-6402-44c5-ae8b-1f5bb1b68333", "name":"Red Herring",
            "layout":"normal", "oracle_text":"{1}{U}: Exchange Red Herring from your hand."
        });
        (real, playtest)
    }

    #[test]
    fn same_name_game_records_fail_closed_unless_the_definition_pins_its_oracle_id() {
        let (real, playtest) = red_herring_records();
        let mut unpinned = PresentationSources::default();
        unpinned.add("red_herring", None, &real);
        unpinned.add("red_herring", None, &playtest);
        assert!(!unpinned.cards.contains_key("red_herring"));
        assert_eq!(
            unpinned.ambiguous["red_herring"].oracle_ids,
            BTreeSet::from([
                "0e99efaf-6402-44c5-ae8b-1f5bb1b68333".to_string(),
                "f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29".to_string()
            ]),
            "the diagnostic names every identity an author can pin"
        );

        let pin = crate::OracleId::new("f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29").unwrap();
        let expected = source_presentation_card(&real).unwrap();
        for order in [[&real, &playtest], [&playtest, &real]] {
            let mut sources = PresentationSources::default();
            for record in order {
                sources.add("red_herring", Some(&pin), record);
            }
            assert!(sources.ambiguous.is_empty());
            assert_eq!(sources.cards["red_herring"], expected);
            assert!(sources.pinned_found.contains("red_herring"));
        }
    }

    #[test]
    fn a_pin_without_a_same_name_game_record_is_an_error() {
        let registry = CardRegistry::from_chunks_and_tokens(
            &[
                r#"(id: "red_herring", name: "Red Herring", face_id: "red_herring",
                oracle_id: "f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29",
                mana_cost: "{1}{R}", types: ["Creature"], power: 2, toughness: 2)"#,
            ],
            &[],
        )
        .expect("pinned fixture registry");
        let (real, playtest) = red_herring_records();
        let mut sources = PresentationSources::default();
        let pin = registry.get("red_herring").unwrap().oracle_id.as_ref();
        sources.add("red_herring", pin, &playtest);
        let error = sources.check_pins(&registry).unwrap_err();
        assert!(
            error.contains("red_herring: pinned oracle_id f0ee45b5-697b-48f8-b1a6-cb3ae75e4a29"),
            "{error}"
        );
        // A display-only record carrying the pinned id does not satisfy the pin either.
        let mut token = real.clone();
        token["layout"] = json!("token");
        sources.add("red_herring", pin, &token);
        assert!(sources.check_pins(&registry).is_err());
        sources.add("red_herring", pin, &real);
        sources
            .check_pins(&registry)
            .expect("the pinned game record was seen");
    }
}
