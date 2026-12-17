//! Data model: notes, patterns and tracks.
//!
//! Time is measured in integer ticks, never floating point, so that every
//! evaluation is exact and reproducible. One quarter note is [`PPQ`] ticks.

use serde::{Deserialize, Serialize};

/// Pulses (ticks) per quarter note.
pub const PPQ: u32 = 960;

/// Highest valid MIDI pitch and velocity value.
pub const MIDI_MAX: u8 = 127;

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
    /// A pitched note.
    pub fn new(pitch: u8, duration_ticks: u32, velocity: u8) -> Self {
        Self {
            pitch: Some(pitch),
            duration_ticks,
            velocity,
        }
    }

    /// A rest: advances time, produces no sound.
    pub fn rest(duration_ticks: u32) -> Self {
        Self {
            pitch: None,
            duration_ticks,
            velocity: 0,
        }
    }
}

/// An ordered sequence of notes played one after another.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pattern {
    pub notes: Vec<Note>,
}

/// A named track holding one pattern.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub name: String,
    pub pattern: Pattern,
}

/// Reasons a track can be invalid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValidationError {
    PitchOutOfRange { index: usize, pitch: u8 },
    VelocityOutOfRange { index: usize, velocity: u8 },
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PitchOutOfRange { index, pitch } => {
                write!(f, "note {index}: pitch {pitch} is outside 0..={MIDI_MAX}")
            }
            Self::VelocityOutOfRange { index, velocity } => {
                write!(
                    f,
                    "note {index}: velocity {velocity} is outside 0..={MIDI_MAX}"
                )
            }
        }
    }
}

impl std::error::Error for ValidationError {}

impl Track {
    /// Check that every pitch and velocity is a valid MIDI value (0..=127).
    pub fn validate(&self) -> Result<(), ValidationError> {
        for (index, note) in self.pattern.notes.iter().enumerate() {
            if let Some(pitch) = note.pitch {
                if pitch > MIDI_MAX {
                    return Err(ValidationError::PitchOutOfRange { index, pitch });
                }
            }
            if note.velocity > MIDI_MAX {
                return Err(ValidationError::VelocityOutOfRange {
                    index,
                    velocity: note.velocity,
                });
            }
        }
        Ok(())
    }
}
