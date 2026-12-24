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
const TRAILING_DOCUMENT_PATH: &str = "";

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

/// Validate a decoded song and keep it unchanged when every check passes.
fn validate_loaded_song(song: Song) -> Result<Song, LoadError> {
    song.validate().map_err(validation_error_to_load_error)?;
    Ok(song)
}

/// Describe a trailing JSON document failure with its source position.
fn trailing_document_error(error: &serde_json::Error) -> LoadError {
    LoadError {
        path: TRAILING_DOCUMENT_PATH.to_string(),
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

/// Convert a YAML deserialization failure into a path and source position.
fn yaml_error_to_load_error(error: serde_path_to_error::Error<serde_yaml_ng::Error>) -> LoadError {
    let (line, column) = match error.inner().location() {
        Some(location) => (Some(location.line()), Some(location.column())),
        None => (None, None),
    };
    LoadError {
        path: error.path().to_string(),
        line,
        column,
        message: error.inner().to_string(),
    }
}

/// Decode exactly one YAML song, with the same validation as JSON.
pub fn load_song_from_yaml(source: &str) -> Result<Song, LoadError> {
    let yaml_deserializer = serde_yaml_ng::Deserializer::from_str(source);
    let song: Song =
        serde_path_to_error::deserialize(yaml_deserializer).map_err(yaml_error_to_load_error)?;
    validate_loaded_song(song)
}
