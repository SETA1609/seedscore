//! Mix values: validation, and combining a track's mix with the mix bus.

use crate::model::ValidationError;
use crate::song::{MixBus, Song, TrackMix};

/// A mix setting that lies outside its valid range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidMixValue {
    /// Volume above [`MAX_VOLUME`](crate::song::MAX_VOLUME).
    Volume(u8),
    /// Pan outside [`MIN_PAN`](crate::song::MIN_PAN)..=[`MAX_PAN`](crate::song::MAX_PAN).
    Pan(i8),
}

/// The first problem found while validating a song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SongValidationError {
    /// A note of a track is outside the MIDI range.
    InvalidNote {
        /// Position of the track in the song.
        track_index: usize,
        /// The problem within that track.
        note_error: ValidationError,
    },
    /// A track's mix setting is out of range.
    InvalidTrackMix {
        /// Position of the track in the song.
        track_index: usize,
        /// The offending setting.
        invalid_value: InvalidMixValue,
    },
    /// A mix bus setting is out of range.
    InvalidMixBus {
        /// The offending setting.
        invalid_value: InvalidMixValue,
    },
}

impl std::fmt::Display for SongValidationError {
    fn fmt(&self, _formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        unimplemented!("AE_S03_I02: describe {self:?}")
    }
}

impl std::error::Error for SongValidationError {}

impl Song {
    /// Check every note, every track mix and the mix bus, in that order:
    /// tracks by index (notes before mix), then the bus. Returns the first
    /// problem found.
    pub fn validate(&self) -> Result<(), SongValidationError> {
        unimplemented!("AE_S03_I02: validate song {}", self.name)
    }
}

/// Volume and pan of a track after the mix bus is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveMix {
    /// `track volume * bus volume / 127`, rounded down.
    pub volume: u8,
    /// `track pan + bus pan`, limited to -64..=63.
    pub pan: i8,
}

/// Combine a track's mix with the mix bus using integer arithmetic only.
pub fn effective_mix(track_mix: &TrackMix, mix_bus: &MixBus) -> EffectiveMix {
    unimplemented!("AE_S03_I02: combine {track_mix:?} with {mix_bus:?}")
}
