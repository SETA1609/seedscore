//! Load validated songs from caller-supplied text.
use crate::mix::{InvalidMixValue, SongValidationError};
use crate::model::MidiField;
use crate::song::{MAX_PAN, MAX_VOLUME, MIN_PAN};
use crate::Song;

const TRACKS_FIELD_NAME: &str = "tracks";
const TRACK_MIX_FIELD_NAME: &str = "mix";
const MIX_BUS_FIELD_NAME: &str = "mix_bus";
const VOLUME_FIELD_NAME: &str = "volume";
const PAN_FIELD_NAME: &str = "pan";
const TRACK_PATTERN_FIELD_NAME: &str = "pattern";
const PATTERN_NOTES_FIELD_NAME: &str = "notes";
const ROOT_DOCUMENT_PATH: &str = "";
const SONG_SCHEMA_JSON: &str = include_str!("../schemas/song.schema.json");
const SCHEMA_REF_KEYWORD: &str = "$ref";
const LOCAL_SCHEMA_REFERENCE_PREFIX: &str = "#";
const SCHEMA_TYPE_KEYWORD: &str = "type";
const SCHEMA_PROPERTIES_KEYWORD: &str = "properties";
const SCHEMA_REQUIRED_KEYWORD: &str = "required";
const SCHEMA_ADDITIONAL_PROPERTIES_KEYWORD: &str = "additionalProperties";
const SCHEMA_ITEMS_KEYWORD: &str = "items";
const SCHEMA_OBJECT_TYPE: &str = "object";
const SCHEMA_ARRAY_TYPE: &str = "array";
const SCHEMA_STRING_TYPE: &str = "string";

/// First failure in a song document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    /// Dot-separated field names with zero-based array indices.
    pub path: String,
    /// One-based source line when the parser supplies a location.
    pub line: Option<usize>,
    /// One-based source column when available.
    pub column: Option<usize>,
    /// Description of the failure.
    pub message: String,
}
impl LoadError {
    /// True when the display should add the stored coordinates because the
    /// description does not already include them, as parser messages do.
    fn needs_source_position_suffix(&self) -> bool {
        let message_includes_position = match (self.line, self.column) {
            (Some(line), Some(column)) => self
                .message
                .contains(&format!("at line {line} column {column}")),
            (Some(line), None) => self.message.contains(&format!("at line {line}")),
            (None, Some(column)) => self.message.contains(&format!("at column {column}")),
            (None, None) => true,
        };
        !message_includes_position
    }
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if !self.path.is_empty() {
            write!(formatter, "{}: ", self.path)?;
        }
        write!(formatter, "{}", self.message)?;
        if self.needs_source_position_suffix() {
            match (self.line, self.column) {
                (Some(line), Some(column)) => {
                    write!(formatter, " at line {line}, column {column}")?;
                }
                (Some(line), None) => write!(formatter, " at line {line}")?,
                (None, Some(column)) => write!(formatter, " at column {column}")?,
                (None, None) => {}
            }
        }
        Ok(())
    }
}
impl std::error::Error for LoadError {}
/// Decode one JSON document and validate every track and the mix bus.
pub fn load_song_from_json(source: &str) -> Result<Song, LoadError> {
    let document = parse_json_document(source)?;
    check_song_shape(&document)?;
    let mut json_deserializer = serde_json::Deserializer::from_str(source);
    let song: Song =
        serde_path_to_error::deserialize(&mut json_deserializer).map_err(|error| LoadError {
            path: error.path().to_string(),
            line: Some(error.inner().line()),
            column: Some(error.inner().column()),
            message: error.inner().to_string(),
        })?;
    json_deserializer
        .end()
        .map_err(|error| trailing_document_error(&error))?;
    validate_loaded_song(song)
}

/// Parse one JSON document into a value for the shared shape check.
fn parse_json_document(source: &str) -> Result<serde_json::Value, LoadError> {
    serde_json::from_str(source).map_err(|error| LoadError {
        path: ROOT_DOCUMENT_PATH.to_string(),
        line: Some(error.line()),
        column: Some(error.column()),
        message: error.to_string(),
    })
}

/// Check the embedded song schema's object and array shapes, required keys
/// and unknown fields against a decoded document, reporting indexed paths.
fn check_song_shape(document: &serde_json::Value) -> Result<(), LoadError> {
    let schema: serde_json::Value =
        serde_json::from_str(SONG_SCHEMA_JSON).expect("embedded song schema should be valid JSON");
    check_value_shape(document, &schema, &schema, ROOT_DOCUMENT_PATH)
}

/// Follow a local schema reference when present before checking one value.
fn resolve_schema<'schema>(
    schema_root: &'schema serde_json::Value,
    schema: &'schema serde_json::Value,
) -> &'schema serde_json::Value {
    schema
        .get(SCHEMA_REF_KEYWORD)
        .and_then(serde_json::Value::as_str)
        .and_then(|reference| reference.strip_prefix(LOCAL_SCHEMA_REFERENCE_PREFIX))
        .and_then(|pointer| schema_root.pointer(pointer))
        .unwrap_or(schema)
}

/// Check one value against the shape constraints of a schema node.
fn check_value_shape(
    value: &serde_json::Value,
    schema_root: &serde_json::Value,
    schema: &serde_json::Value,
    path: &str,
) -> Result<(), LoadError> {
    let resolved_schema = resolve_schema(schema_root, schema);
    match resolved_schema
        .get(SCHEMA_TYPE_KEYWORD)
        .and_then(serde_json::Value::as_str)
    {
        Some(SCHEMA_OBJECT_TYPE) => check_object_shape(value, schema_root, resolved_schema, path),
        Some(SCHEMA_ARRAY_TYPE) => check_array_shape(value, schema_root, resolved_schema, path),
        Some(SCHEMA_STRING_TYPE) => check_string_shape(value, path),
        _ => Ok(()),
    }
}

/// Reject non-strings before YAML or JSON deserialization can coerce them.
fn check_string_shape(value: &serde_json::Value, path: &str) -> Result<(), LoadError> {
    if value.is_string() {
        Ok(())
    } else {
        Err(shape_error(path, "expected a string"))
    }
}

/// Reject non-objects, then check required keys, unknown fields and children.
fn check_object_shape(
    value: &serde_json::Value,
    schema_root: &serde_json::Value,
    schema: &serde_json::Value,
    path: &str,
) -> Result<(), LoadError> {
    let Some(object_map) = value.as_object() else {
        return Err(shape_error(path, "expected an object"));
    };
    let required_fields = schema
        .get(SCHEMA_REQUIRED_KEYWORD)
        .and_then(serde_json::Value::as_array);
    if let Some(required_fields) = required_fields {
        for required_field in required_fields {
            let Some(field_name) = required_field.as_str() else {
                continue;
            };
            if !object_map.contains_key(field_name) {
                return Err(shape_error(
                    &format_field_path(path, field_name),
                    &format!("missing field `{field_name}`"),
                ));
            }
        }
    }
    let properties = schema
        .get(SCHEMA_PROPERTIES_KEYWORD)
        .and_then(serde_json::Value::as_object);
    let additional_properties_allowed = schema
        .get(SCHEMA_ADDITIONAL_PROPERTIES_KEYWORD)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(true);
    if !additional_properties_allowed {
        for field_name in object_map.keys() {
            let is_known_property = properties
                .is_some_and(|known_properties| known_properties.contains_key(field_name));
            if !is_known_property {
                return Err(shape_error(
                    &format_field_path(path, field_name),
                    &format!("unknown field `{field_name}`"),
                ));
            }
        }
    }
    if let Some(properties) = properties {
        for (field_name, field_schema) in properties {
            if let Some(field_value) = object_map.get(field_name) {
                check_value_shape(
                    field_value,
                    schema_root,
                    field_schema,
                    &format_field_path(path, field_name),
                )?;
            }
        }
    }
    Ok(())
}

/// Reject non-arrays and check each entry against the item schema.
fn check_array_shape(
    value: &serde_json::Value,
    schema_root: &serde_json::Value,
    schema: &serde_json::Value,
    path: &str,
) -> Result<(), LoadError> {
    let Some(entries) = value.as_array() else {
        return Err(shape_error(path, "expected an array"));
    };
    let Some(item_schema) = schema.get(SCHEMA_ITEMS_KEYWORD) else {
        return Ok(());
    };
    for (entry_index, entry_value) in entries.iter().enumerate() {
        check_value_shape(
            entry_value,
            schema_root,
            item_schema,
            &format_index_path(path, entry_index),
        )?;
    }
    Ok(())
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

/// Build an error without source coordinates for a shape failure.
fn shape_error(path: &str, message: &str) -> LoadError {
    LoadError {
        path: path.to_string(),
        line: None,
        column: None,
        message: message.to_string(),
    }
}

/// Parse one YAML document into a value for the shared shape check.
fn parse_yaml_document(source: &str) -> Result<serde_json::Value, LoadError> {
    serde_yaml_ng::from_str(source).map_err(yaml_document_error)
}

/// Describe a YAML document parsing failure with its source position.
fn yaml_document_error(error: serde_yaml_ng::Error) -> LoadError {
    let (line, column) = yaml_error_location(&error);
    LoadError {
        path: ROOT_DOCUMENT_PATH.to_string(),
        line,
        column,
        message: error.to_string(),
    }
}

/// Validate a decoded song and keep it unchanged when every check passes.
fn validate_loaded_song(song: Song) -> Result<Song, LoadError> {
    song.validate().map_err(validation_error_to_load_error)?;
    Ok(song)
}

/// Describe a trailing JSON document failure with its source position.
fn trailing_document_error(error: &serde_json::Error) -> LoadError {
    LoadError {
        path: ROOT_DOCUMENT_PATH.to_string(),
        line: Some(error.line()),
        column: Some(error.column()),
        message: error.to_string(),
    }
}

/// Convert a song validation failure into an indexed field path.
fn validation_error_to_load_error(error: SongValidationError) -> LoadError {
    let (path, message) = match error {
        SongValidationError::InvalidNote {
            track_index,
            note_error,
        } => {
            let field_index_path =
                format_note_field_path(track_index, note_error.note_index, note_error.field);
            (field_index_path, note_error.to_string())
        }
        SongValidationError::InvalidTrackMix {
            track_index,
            invalid_value,
        } => {
            let field_index_path = format_track_mix_field_path(track_index, &invalid_value);
            (field_index_path, describe_invalid_mix_value(&invalid_value))
        }
        SongValidationError::InvalidMixBus { invalid_value } => {
            let field_index_path = format_mix_bus_field_path(&invalid_value);
            (field_index_path, describe_invalid_mix_value(&invalid_value))
        }
    };
    LoadError {
        path,
        line: None,
        column: None,
        message,
    }
}

/// Build the path to the failing note field.
fn format_note_field_path(track_index: usize, note_index: usize, field: MidiField) -> String {
    format!(
        "{TRACKS_FIELD_NAME}[{track_index}].track.{TRACK_PATTERN_FIELD_NAME}.{PATTERN_NOTES_FIELD_NAME}[{note_index}].{}",
        field.field_name()
    )
}

/// Name of the mix field that a validation failure identifies.
fn mix_field_name(invalid_value: &InvalidMixValue) -> &'static str {
    match invalid_value {
        InvalidMixValue::Volume(_) => VOLUME_FIELD_NAME,
        InvalidMixValue::Pan(_) => PAN_FIELD_NAME,
    }
}

/// Build the path to the failing field of a track mix.
fn format_track_mix_field_path(track_index: usize, invalid_value: &InvalidMixValue) -> String {
    let field_name = mix_field_name(invalid_value);
    format!("{TRACKS_FIELD_NAME}[{track_index}].{TRACK_MIX_FIELD_NAME}.{field_name}")
}

/// Build the path to the failing field of the mix bus.
fn format_mix_bus_field_path(invalid_value: &InvalidMixValue) -> String {
    let field_name = mix_field_name(invalid_value);
    format!("{MIX_BUS_FIELD_NAME}.{field_name}")
}

/// Describe an out-of-range mix setting with its value and valid range.
fn describe_invalid_mix_value(invalid_value: &InvalidMixValue) -> String {
    match invalid_value {
        InvalidMixValue::Volume(volume) => {
            format!("volume {volume} is outside 0..={MAX_VOLUME}")
        }
        InvalidMixValue::Pan(pan) => {
            format!("pan {pan} is outside {MIN_PAN}..={MAX_PAN}")
        }
    }
}

/// Extract one-based line and column coordinates from a YAML error.
fn yaml_error_location(error: &serde_yaml_ng::Error) -> (Option<usize>, Option<usize>) {
    match error.location() {
        Some(location) => (Some(location.line()), Some(location.column())),
        None => (None, None),
    }
}

/// Convert a YAML deserialization failure into a path and source position.
fn yaml_error_to_load_error(error: serde_path_to_error::Error<serde_yaml_ng::Error>) -> LoadError {
    let (line, column) = yaml_error_location(error.inner());
    LoadError {
        path: error.path().to_string(),
        line,
        column,
        message: error.inner().to_string(),
    }
}

/// Decode exactly one YAML song, with the same validation as JSON.
pub fn load_song_from_yaml(source: &str) -> Result<Song, LoadError> {
    let document = parse_yaml_document(source)?;
    check_song_shape(&document)?;
    let yaml_deserializer = serde_yaml_ng::Deserializer::from_str(source);
    let song: Song =
        serde_path_to_error::deserialize(yaml_deserializer).map_err(yaml_error_to_load_error)?;
    validate_loaded_song(song)
}
