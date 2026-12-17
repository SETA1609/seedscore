//! Data model: notes, patterns and tracks.
//!
//! Time is measured in integer ticks, never floating point, so that every
//! evaluation is exact and reproducible. One quarter note is
//! [`TICKS_PER_QUARTER_NOTE`] ticks.

use serde::{Deserialize, Serialize};

/// Number of ticks in one quarter note (often called PPQ, pulses per quarter).
pub const TICKS_PER_QUARTER_NOTE: u32 = 960;

/// Highest valid MIDI value for both pitch and velocity.
pub const MIDI_MAX_VALUE: u8 = 127;

/// Velocity stored on rests. Rests never sound, so the value is unused.
pub const REST_VELOCITY: u8 = 0;

/// A single step in a pattern: either a pitched note or a rest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    /// MIDI note number (0..=127). `None` means a rest.
    pub pitch: Option<u8>,
    /// Length of the note (or rest) in ticks.
    pub duration_ticks: u32,
    /// MIDI velocity (0..=127). Ignored for rests.
    pub velocity: u8,
}

impl Note {
    /// Create a pitched note.
    pub fn new(pitch: u8, duration_ticks: u32, velocity: u8) -> Self {
        Self {
            pitch: Some(pitch),
            duration_ticks,
            velocity,
        }
    }

    /// Create a rest: it advances time but produces no sound.
    pub fn rest(duration_ticks: u32) -> Self {
        Self {
            pitch: None,
            duration_ticks,
            velocity: REST_VELOCITY,
        }
    }

    /// True when this note is a rest (has no pitch).
    pub fn is_rest(&self) -> bool {
        self.pitch.is_none()
    }
}

/// An ordered sequence of notes played one after another.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pattern {
    /// Notes and rests in playback order.
    pub notes: Vec<Note>,
}

/// A named track holding one pattern.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    /// Human-readable track name.
    pub name: String,
    /// The pattern this track plays.
    pub pattern: Pattern,
}

/// Which MIDI field of a note failed validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiField {
    /// The note's pitch.
    Pitch,
    /// The note's velocity.
    Velocity,
}

impl MidiField {
    /// Lowercase field name used in error messages.
    pub fn field_name(self) -> &'static str {
        match self {
            Self::Pitch => "pitch",
            Self::Velocity => "velocity",
        }
    }
}

/// A note whose pitch or velocity lies outside the MIDI range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// Position of the offending note in the pattern.
    pub note_index: usize,
    /// Which field is out of range.
    pub field: MidiField,
    /// The out-of-range value.
    pub invalid_value: u8,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "note {}: {} {} is outside 0..={}",
            self.note_index,
            self.field.field_name(),
            self.invalid_value,
            MIDI_MAX_VALUE
        )
    }
}

impl std::error::Error for ValidationError {}

impl Track {
    /// Check that every pitch and velocity is a valid MIDI value (0..=127).
    /// Returns the first problem found.
    pub fn validate(&self) -> Result<(), ValidationError> {
        for (note_index, note) in self.pattern.notes.iter().enumerate() {
            let checked_fields = [
                (MidiField::Pitch, note.pitch),
                (MidiField::Velocity, Some(note.velocity)),
            ];
            for (field, maybe_value) in checked_fields {
                if let Some(value) = maybe_value.filter(|value| *value > MIDI_MAX_VALUE) {
                    return Err(ValidationError {
                        note_index,
                        field,
                        invalid_value: value,
                    });
                }
            }
        }
        Ok(())
    }
}
