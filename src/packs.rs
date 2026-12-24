//! Resolve named material from exact versions of caller-supplied data packs.
use crate::{LoadError, Song};
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

const ROOT_DOCUMENT_PATH: &str = "";
const PACK_REFERENCE_FIELD_NAME: &str = "$pack";
const PACK_VERSION_FIELD_NAME: &str = "version";
const PACK_SECTION_FIELD_NAME: &str = "section";
const PACK_NAME_FIELD_NAME: &str = "name";
const SCALE_INDEX_FIELD_NAME: &str = "index";
const DRUM_KEY_FIELD_NAME: &str = "key";
const SCALES_SECTION_NAME: &str = "scales";
const INSTRUMENTS_SECTION_NAME: &str = "instruments";
const DRUM_KITS_SECTION_NAME: &str = "drum_kits";
const PRESETS_SECTION_NAME: &str = "presets";
const TEMPLATES_SECTION_NAME: &str = "templates";
const MAX_RESOLUTION_DEPTH: usize = 64;
const MAX_EXPANDED_NODES: usize = 100_000;

/// A named collection. Members are checked in context when used by a song.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataPack {
    /// Nonempty identifier used with the version for exact lookup.
    pub name: String,
    /// Positive revision number.
    pub version: u32,
    /// Named MIDI pitch lists.
    #[serde(default)]
    pub scales: BTreeMap<String, Value>,
    /// Named tracks.
    #[serde(default)]
    pub instruments: BTreeMap<String, Value>,
    /// Named maps of drum labels to pitches.
    #[serde(default)]
    pub drum_kits: BTreeMap<String, Value>,
    /// Named track mixes.
    #[serde(default)]
    pub presets: BTreeMap<String, Value>,
    /// Named song documents.
    #[serde(default)]
    pub templates: BTreeMap<String, Value>,
}

/// Sections a pack reference can address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum PackSection {
    /// Pitch lists selected by a zero-based index.
    Scales,
    /// Track documents.
    Instruments,
    /// Drum pitch maps selected by a string key.
    DrumKits,
    /// Track mix documents.
    Presets,
    /// Full song documents.
    Templates,
}

impl PackSection {
    /// Parse a section name from a pack reference.
    fn from_name(section_name: &str) -> Option<Self> {
        match section_name {
            SCALES_SECTION_NAME => Some(Self::Scales),
            INSTRUMENTS_SECTION_NAME => Some(Self::Instruments),
            DRUM_KITS_SECTION_NAME => Some(Self::DrumKits),
            PRESETS_SECTION_NAME => Some(Self::Presets),
            TEMPLATES_SECTION_NAME => Some(Self::Templates),
            _ => None,
        }
    }

    /// Name used to look up the section in a pack and in error messages.
    fn name(self) -> &'static str {
        match self {
            Self::Scales => SCALES_SECTION_NAME,
            Self::Instruments => INSTRUMENTS_SECTION_NAME,
            Self::DrumKits => DRUM_KITS_SECTION_NAME,
            Self::Presets => PRESETS_SECTION_NAME,
            Self::Templates => TEMPLATES_SECTION_NAME,
        }
    }

    /// Borrow the matching member map from a pack.
    fn member_map(self, pack: &DataPack) -> &BTreeMap<String, Value> {
        match self {
            Self::Scales => &pack.scales,
            Self::Instruments => &pack.instruments,
            Self::DrumKits => &pack.drum_kits,
            Self::Presets => &pack.presets,
            Self::Templates => &pack.templates,
        }
    }

    /// The one selector field allowed for this section, if any.
    fn selector_field_name(self) -> Option<&'static str> {
        match self {
            Self::Scales => Some(SCALE_INDEX_FIELD_NAME),
            Self::DrumKits => Some(DRUM_KEY_FIELD_NAME),
            Self::Instruments | Self::Presets | Self::Templates => None,
        }
    }
}

/// Selector applied to a resolved pack member.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum PackSelector {
    /// Return the whole member value.
    None,
    /// Select one zero-based entry from a scale list.
    ScaleIndex(usize),
    /// Select one named pitch from a drum kit map.
    DrumKey(String),
}

/// Parsed strict pack reference.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct PackReference {
    /// Pack name to match exactly.
    pack_name: String,
    /// Pack version to match exactly.
    pack_version: u32,
    /// Section containing the member.
    section: PackSection,
    /// Member name within the section.
    member_name: String,
    /// Selector required or permitted by the section.
    selector: PackSelector,
}

/// Mutable state shared by all recursive resolution calls.
struct ResolutionState {
    /// References currently being expanded for cycle detection.
    active_references: BTreeSet<PackReference>,
    /// Number of values visited while expanding the document.
    expanded_nodes: usize,
}

/// Resolver holding validated packs for one song load.
struct PackResolver<'packs> {
    /// Caller-supplied packs, checked for unique identities.
    packs: &'packs [DataPack],
}

impl<'packs> PackResolver<'packs> {
    /// Validate every supplied pack and reject duplicate name/version pairs.
    fn new(packs: &'packs [DataPack]) -> Result<Self, LoadError> {
        let mut identities = BTreeSet::new();
        for pack in packs {
            validate_pack_header(pack)?;
            if !identities.insert((pack.name.as_str(), pack.version)) {
                return Err(load_error(
                    ROOT_DOCUMENT_PATH,
                    format!("duplicate pack '{}' version {}", pack.name, pack.version),
                ));
            }
        }
        Ok(Self { packs })
    }

    /// Find the exact pack version named by a reference.
    fn find_pack(
        &self,
        reference: &PackReference,
        path: &str,
    ) -> Result<&'packs DataPack, LoadError> {
        if let Some(pack) = self
            .packs
            .iter()
            .find(|pack| pack.name == reference.pack_name && pack.version == reference.pack_version)
        {
            return Ok(pack);
        }
        let name_exists = self
            .packs
            .iter()
            .any(|pack| pack.name == reference.pack_name);
        let message = if name_exists {
            format!(
                "missing version {} of pack '{}'",
                reference.pack_version, reference.pack_name
            )
        } else {
            format!(
                "missing pack '{}' version {}",
                reference.pack_name, reference.pack_version
            )
        };
        Err(load_error(path, message))
    }

    /// Resolve one JSON value, expanding every object that contains a
    /// `$pack` reference while preserving the traversal budgets.
    fn resolve_value(
        &self,
        value: &Value,
        path: &str,
        depth: usize,
        state: &mut ResolutionState,
    ) -> Result<Value, LoadError> {
        if depth > MAX_RESOLUTION_DEPTH {
            return Err(load_error(
                path,
                format!("pack resolution exceeded maximum depth {MAX_RESOLUTION_DEPTH}"),
            ));
        }
        state.expanded_nodes += 1;
        if state.expanded_nodes > MAX_EXPANDED_NODES {
            return Err(load_error(
                path,
                format!("pack expansion exceeded {MAX_EXPANDED_NODES} expanded nodes"),
            ));
        }
        if let Some(object_map) = value.as_object() {
            if object_map.contains_key(PACK_REFERENCE_FIELD_NAME) {
                return self.resolve_reference(object_map, path, depth, state);
            }
            return self.resolve_object(object_map, path, depth, state);
        }
        if let Some(entries) = value.as_array() {
            return self.resolve_array(entries, path, depth, state);
        }
        Ok(value.clone())
    }

    /// Resolve the children of an ordinary object into a new object value.
    fn resolve_object(
        &self,
        object_map: &Map<String, Value>,
        path: &str,
        depth: usize,
        state: &mut ResolutionState,
    ) -> Result<Value, LoadError> {
        let mut resolved_map = Map::with_capacity(object_map.len());
        for (field_name, field_value) in object_map {
            let field_path = format_field_path(path, field_name);
            let resolved_child = self.resolve_value(field_value, &field_path, depth + 1, state)?;
            resolved_map.insert(field_name.clone(), resolved_child);
        }
        Ok(Value::Object(resolved_map))
    }

    /// Resolve array entries into a new array value.
    fn resolve_array(
        &self,
        entries: &[Value],
        path: &str,
        depth: usize,
        state: &mut ResolutionState,
    ) -> Result<Value, LoadError> {
        let mut resolved_entries = Vec::with_capacity(entries.len());
        for (entry_index, entry_value) in entries.iter().enumerate() {
            let entry_path = format_index_path(path, entry_index);
            let resolved_entry = self.resolve_value(entry_value, &entry_path, depth + 1, state)?;
            resolved_entries.push(resolved_entry);
        }
        Ok(Value::Array(resolved_entries))
    }

    /// Expand one strict pack reference while guarding against cycles.
    fn resolve_reference(
        &self,
        object_map: &Map<String, Value>,
        path: &str,
        depth: usize,
        state: &mut ResolutionState,
    ) -> Result<Value, LoadError> {
        let reference = parse_pack_reference(object_map, path)?;
        if !state.active_references.insert(reference.clone()) {
            return Err(load_error(
                path,
                format!(
                    "pack reference cycle at pack '{}' version {} section '{}' member '{}'",
                    reference.pack_name,
                    reference.pack_version,
                    reference.section.name(),
                    reference.member_name
                ),
            ));
        }
        let result = self.expand_reference(&reference, path, depth, state);
        state.active_references.remove(&reference);
        result
    }

    /// Look up a reference member, select its raw entry, and expand only that
    /// selected subtree.
    fn expand_reference(
        &self,
        reference: &PackReference,
        path: &str,
        depth: usize,
        state: &mut ResolutionState,
    ) -> Result<Value, LoadError> {
        let pack = self.find_pack(reference, path)?;
        let member_value = reference
            .section
            .member_map(pack)
            .get(&reference.member_name)
            .ok_or_else(|| {
                load_error(
                    path,
                    format!(
                        "missing member '{}' in pack '{}' version {} section '{}'",
                        reference.member_name,
                        reference.pack_name,
                        reference.pack_version,
                        reference.section.name()
                    ),
                )
            })?;
        let selected_value = select_raw_reference_member(reference, member_value, path)?;
        self.resolve_value(selected_value, path, depth + 1, state)
    }
}

/// Select the raw member value before recursively resolving its subtree.
fn select_raw_reference_member<'member>(
    reference: &PackReference,
    member_value: &'member Value,
    path: &str,
) -> Result<&'member Value, LoadError> {
    match &reference.selector {
        PackSelector::None => Ok(member_value),
        PackSelector::ScaleIndex(index) => {
            let entries = member_value
                .as_array()
                .ok_or_else(|| scale_shape_error(reference, path))?;
            entries
                .get(*index)
                .ok_or_else(|| scale_index_error(reference, *index, entries.len(), path))
        }
        PackSelector::DrumKey(key) => {
            let drum_map = member_value
                .as_object()
                .ok_or_else(|| drum_kit_shape_error(reference, path))?;
            drum_map
                .get(key)
                .ok_or_else(|| missing_drum_key_error(reference, key, path))
        }
    }
}

/// Describe a missing named drum key in a drum kit member.
fn missing_drum_key_error(reference: &PackReference, key: &str, path: &str) -> LoadError {
    load_error(
        path,
        format!(
            "missing drum key '{key}' in drum kit '{}' of pack '{}' version {}",
            reference.member_name, reference.pack_name, reference.pack_version
        ),
    )
}

/// Describe a scale member that is not an array.
fn scale_shape_error(reference: &PackReference, path: &str) -> LoadError {
    load_error(
        path,
        format!(
            "scale '{}' in pack '{}' version {} is not an array",
            reference.member_name, reference.pack_name, reference.pack_version
        ),
    )
}

/// Describe a scale index outside the available entries.
fn scale_index_error(
    reference: &PackReference,
    index: usize,
    entry_count: usize,
    path: &str,
) -> LoadError {
    load_error(
        path,
        format!(
            "scale index {index} is outside 0..{entry_count} for member '{}' in pack '{}' version {}",
            reference.member_name, reference.pack_name, reference.pack_version
        ),
    )
}

/// Describe a drum kit member that is not an object.
fn drum_kit_shape_error(reference: &PackReference, path: &str) -> LoadError {
    load_error(
        path,
        format!(
            "drum kit '{}' in pack '{}' version {} is not an object",
            reference.member_name, reference.pack_name, reference.pack_version
        ),
    )
}

/// Parse and strictly validate one object containing `$pack`.
fn parse_pack_reference(
    object_map: &Map<String, Value>,
    path: &str,
) -> Result<PackReference, LoadError> {
    let pack_name = required_string_field(object_map, PACK_REFERENCE_FIELD_NAME, path)?;
    let pack_version = required_version_field(object_map, path)?;
    let section_name = required_string_field(object_map, PACK_SECTION_FIELD_NAME, path)?;
    let section = PackSection::from_name(&section_name)
        .ok_or_else(|| load_error(path, format!("unknown pack section '{section_name}'")))?;
    let member_name = required_string_field(object_map, PACK_NAME_FIELD_NAME, path)?;
    let allowed_selector_field = section.selector_field_name();
    for field_name in object_map.keys() {
        let is_base_field = matches!(
            field_name.as_str(),
            PACK_REFERENCE_FIELD_NAME
                | PACK_VERSION_FIELD_NAME
                | PACK_SECTION_FIELD_NAME
                | PACK_NAME_FIELD_NAME
        );
        let is_allowed_selector = Some(field_name.as_str()) == allowed_selector_field;
        if !is_base_field && !is_allowed_selector {
            return Err(load_error(
                path,
                format!(
                    "unexpected field '{field_name}' in pack reference to section '{}'",
                    section.name()
                ),
            ));
        }
    }
    let selector = match section {
        PackSection::Scales => PackSelector::ScaleIndex(required_index_field(object_map, path)?),
        PackSection::DrumKits => PackSelector::DrumKey(required_string_field(
            object_map,
            DRUM_KEY_FIELD_NAME,
            path,
        )?),
        PackSection::Instruments | PackSection::Presets | PackSection::Templates => {
            PackSelector::None
        }
    };
    Ok(PackReference {
        pack_name,
        pack_version,
        section,
        member_name,
        selector,
    })
}

/// Read a required string field from a pack reference object.
fn required_string_field(
    object_map: &Map<String, Value>,
    field_name: &str,
    path: &str,
) -> Result<String, LoadError> {
    match object_map.get(field_name) {
        Some(Value::String(text)) => Ok(text.clone()),
        Some(_) => Err(load_error(
            path,
            format!("field '{field_name}' in pack reference must be a string"),
        )),
        None => Err(load_error(
            path,
            format!("missing field '{field_name}' in pack reference"),
        )),
    }
}

/// Read a required positive-compatible u32 version field from a reference.
fn required_version_field(object_map: &Map<String, Value>, path: &str) -> Result<u32, LoadError> {
    let version_value = object_map.get(PACK_VERSION_FIELD_NAME).ok_or_else(|| {
        load_error(
            path,
            format!("missing field '{PACK_VERSION_FIELD_NAME}' in pack reference"),
        )
    })?;
    let version_number = version_value.as_u64().ok_or_else(|| {
        load_error(
            path,
            format!(
                "field '{PACK_VERSION_FIELD_NAME}' in pack reference must be an unsigned integer"
            ),
        )
    })?;
    u32::try_from(version_number).map_err(|_| {
        load_error(
            path,
            format!("field '{PACK_VERSION_FIELD_NAME}' in pack reference must fit in u32"),
        )
    })
}

/// Read a required zero-based index field from a scale reference.
fn required_index_field(object_map: &Map<String, Value>, path: &str) -> Result<usize, LoadError> {
    let index_value = object_map.get(SCALE_INDEX_FIELD_NAME).ok_or_else(|| {
        load_error(
            path,
            format!("missing field '{SCALE_INDEX_FIELD_NAME}' in pack reference"),
        )
    })?;
    let index_number = index_value.as_u64().ok_or_else(|| {
        load_error(
            path,
            format!(
                "field '{SCALE_INDEX_FIELD_NAME}' in pack reference must be a non-negative integer"
            ),
        )
    })?;
    usize::try_from(index_number).map_err(|_| {
        load_error(
            path,
            format!("field '{SCALE_INDEX_FIELD_NAME}' in pack reference is too large"),
        )
    })
}

/// Build a dot-separated path to a named field.
fn format_field_path(parent_path: &str, field_name: &str) -> String {
    if parent_path.is_empty() {
        field_name.to_string()
    } else {
        format!("{parent_path}.{field_name}")
    }
}

/// Build a bracketed path suffix for an array entry.
fn format_index_path(parent_path: &str, entry_index: usize) -> String {
    format!("{parent_path}[{entry_index}]")
}

/// Build an error without source coordinates.
fn load_error(path: &str, message: String) -> LoadError {
    LoadError {
        path: path.to_string(),
        line: None,
        column: None,
        message,
    }
}

/// Require a parsed pack document to be an object with a string name field.
fn validate_pack_document_header(document: &Value) -> Result<(), LoadError> {
    let object_map = document.as_object().ok_or_else(|| {
        load_error(
            ROOT_DOCUMENT_PATH,
            "pack document must be an object".to_string(),
        )
    })?;
    match object_map.get(PACK_NAME_FIELD_NAME) {
        Some(Value::String(_)) => Ok(()),
        Some(_) => Err(load_error(
            PACK_NAME_FIELD_NAME,
            format!("field '{PACK_NAME_FIELD_NAME}' in pack document must be a string"),
        )),
        None => Err(load_error(
            PACK_NAME_FIELD_NAME,
            format!("missing field '{PACK_NAME_FIELD_NAME}' in pack document"),
        )),
    }
}

/// Check a pack header and keep the pack unchanged when valid.
fn validate_pack_header(pack: &DataPack) -> Result<(), LoadError> {
    if pack.name.trim().is_empty() {
        return Err(load_error(
            PACK_NAME_FIELD_NAME,
            "pack name must not be blank".to_string(),
        ));
    }
    if pack.version == 0 {
        return Err(load_error(
            PACK_VERSION_FIELD_NAME,
            "pack version must be positive".to_string(),
        ));
    }
    Ok(())
}

/// Describe a JSON pack parsing failure with its source position.
fn json_parse_error(error: serde_json::Error) -> LoadError {
    LoadError {
        path: ROOT_DOCUMENT_PATH.to_string(),
        line: Some(error.line()),
        column: Some(error.column()),
        message: error.to_string(),
    }
}

/// Describe a YAML parsing failure with its source position.
fn yaml_parse_error(error: serde_yaml_ng::Error) -> LoadError {
    let (line, column) = match error.location() {
        Some(location) => (Some(location.line()), Some(location.column())),
        None => (None, None),
    };
    LoadError {
        path: ROOT_DOCUMENT_PATH.to_string(),
        line,
        column,
        message: error.to_string(),
    }
}

/// Parse a JSON pack, require an object header with a string name, and
/// check the header values.
pub fn load_pack_from_json(source: &str) -> Result<DataPack, LoadError> {
    let document: Value = serde_json::from_str(source).map_err(json_parse_error)?;
    validate_pack_document_header(&document)?;
    let pack: DataPack = serde_json::from_str(source).map_err(json_parse_error)?;
    validate_pack_header(&pack)?;
    Ok(pack)
}

/// Parse a YAML pack, require an object header with a string name, and
/// check the header values.
pub fn load_pack_from_yaml(source: &str) -> Result<DataPack, LoadError> {
    let document: Value = serde_yaml_ng::from_str(source).map_err(yaml_parse_error)?;
    validate_pack_document_header(&document)?;
    let pack: DataPack = serde_yaml_ng::from_str(source).map_err(yaml_parse_error)?;
    validate_pack_header(&pack)?;
    Ok(pack)
}

/// Clear source coordinates and their trailing description when they belong
/// to generated resolved JSON rather than the caller's original document.
fn clear_generated_source_positions(mut error: LoadError) -> LoadError {
    if let (Some(line), Some(column)) = (error.line, error.column) {
        let generated_suffix = format!(" at line {line} column {column}");
        if let Some(description) = error.message.strip_suffix(&generated_suffix) {
            error.message = description.to_string();
        }
    }
    error.line = None;
    error.column = None;
    error
}

/// Resolve all references in a parsed document and validate the song.
fn resolve_song_document<'a>(
    document: &'a Value,
    packs: &'a [DataPack],
) -> Result<Song, LoadError> {
    let resolver = PackResolver::new(packs)?;
    let mut state = ResolutionState {
        active_references: BTreeSet::new(),
        expanded_nodes: 0,
    };
    let resolved_value = resolver.resolve_value(document, ROOT_DOCUMENT_PATH, 0, &mut state)?;
    let resolved_json = serde_json::to_string(&resolved_value).map_err(|error| {
        load_error(
            ROOT_DOCUMENT_PATH,
            format!("failed to serialize resolved song: {error}"),
        )
    })?;
    crate::load_song_from_json(&resolved_json).map_err(clear_generated_source_positions)
}

/// Resolve pack references in one JSON song and validate the resulting song.
pub fn load_song_from_json_with_packs(source: &str, packs: &[DataPack]) -> Result<Song, LoadError> {
    let document: Value = serde_json::from_str(source).map_err(json_parse_error)?;
    resolve_song_document(&document, packs)
}

/// Resolve pack references in one YAML song and validate the resulting song.
pub fn load_song_from_yaml_with_packs(source: &str, packs: &[DataPack]) -> Result<Song, LoadError> {
    let document: Value = serde_yaml_ng::from_str(source).map_err(yaml_parse_error)?;
    resolve_song_document(&document, packs)
}
