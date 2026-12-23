//! Mix values: validation, and combining a track's mix with the mix bus.

use crate::model::ValidationError;
use crate::song::{MixBus, Song, TrackMix, MAX_PAN, MAX_VOLUME, MIN_PAN};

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

/// Write the problem description of an invalid mix value, without a place prefix.
fn write_invalid_mix_value(
    formatter: &mut std::fmt::Formatter<'_>,
    invalid_value: &InvalidMixValue,
) -> std::fmt::Result {
    match invalid_value {
        InvalidMixValue::Volume(volume) => {
            write!(formatter, "volume {volume} is outside 0..={MAX_VOLUME}")
        }
        InvalidMixValue::Pan(pan) => {
            write!(formatter, "pan {pan} is outside {MIN_PAN}..={MAX_PAN}")
        }
    }
}

impl std::fmt::Display for SongValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidNote {
                track_index,
                note_error,
            } => write!(formatter, "track {track_index}: {note_error}"),
            Self::InvalidTrackMix {
                track_index,
                invalid_value,
            } => {
                write!(formatter, "track {track_index}: ")?;
                write_invalid_mix_value(formatter, invalid_value)
            }
            Self::InvalidMixBus { invalid_value } => {
                write!(formatter, "mix bus: ")?;
                write_invalid_mix_value(formatter, invalid_value)
            }
        }
    }
}

impl std::error::Error for SongValidationError {}

impl Song {
    /// Check every note, every track mix and the mix bus, in that order:
    /// tracks by index (notes before mix), then the bus. Returns the first
    /// problem found.
    pub fn validate(&self) -> Result<(), SongValidationError> {
        for (track_index, song_track) in self.tracks.iter().enumerate() {
            song_track
                .track
                .validate()
                .map_err(|note_error| SongValidationError::InvalidNote {
                    track_index,
                    note_error,
                })?;
            check_track_mix(&song_track.mix).map_err(|invalid_value| {
                SongValidationError::InvalidTrackMix {
                    track_index,
                    invalid_value,
                }
            })?;
        }
        check_mix_bus(&self.mix_bus)
            .map_err(|invalid_value| SongValidationError::InvalidMixBus { invalid_value })
    }
}

/// Check the volume and pan of one track mix.
fn check_track_mix(track_mix: &TrackMix) -> Result<(), InvalidMixValue> {
    check_volume(track_mix.volume)?;
    check_pan(track_mix.pan)
}

/// Check the volume and pan of the mix bus.
fn check_mix_bus(mix_bus: &MixBus) -> Result<(), InvalidMixValue> {
    check_volume(mix_bus.volume)?;
    check_pan(mix_bus.pan)
}

/// Accept a volume from 0 to [`MAX_VOLUME`].
fn check_volume(volume: u8) -> Result<(), InvalidMixValue> {
    if volume > MAX_VOLUME {
        Err(InvalidMixValue::Volume(volume))
    } else {
        Ok(())
    }
}

/// Accept a pan from [`MIN_PAN`] to [`MAX_PAN`].
fn check_pan(pan: i8) -> Result<(), InvalidMixValue> {
    if (MIN_PAN..=MAX_PAN).contains(&pan) {
        Ok(())
    } else {
        Err(InvalidMixValue::Pan(pan))
    }
}

/// Volume and pan of a track after the mix bus is applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveMix {
    /// `track volume * bus volume / 127`, rounded down and limited to
    /// [`MAX_VOLUME`](crate::song::MAX_VOLUME).
    pub volume: u8,
    /// `track pan + bus pan`, limited to -64..=63.
    pub pan: i8,
}

/// Combine a track's mix with the mix bus using integer arithmetic only.
///
/// The effective volume is limited to [`MAX_VOLUME`](crate::song::MAX_VOLUME),
/// so out-of-range input never wraps around to a quiet value.
pub fn effective_mix(track_mix: &TrackMix, mix_bus: &MixBus) -> EffectiveMix {
    // The product of two volumes can exceed u8, so it is computed in u16.
    let product_of_volumes = u16::from(track_mix.volume) * u16::from(mix_bus.volume);
    // The quotient is limited before the cast to u8, so it cannot wrap.
    let limited_quotient = (product_of_volumes / u16::from(MAX_VOLUME)).min(u16::from(MAX_VOLUME));
    let effective_volume = limited_quotient as u8;
    // The sum of two pans can exceed i8, so it is computed in i16 before clamping.
    let summed_pan = i16::from(track_mix.pan) + i16::from(mix_bus.pan);
    let effective_pan = summed_pan.clamp(i16::from(MIN_PAN), i16::from(MAX_PAN)) as i8;
    EffectiveMix {
        volume: effective_volume,
        pan: effective_pan,
    }
}
