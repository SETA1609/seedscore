//! Songs: several tracks with mix settings, evaluated into one timeline.
//!
//! All mix values are integers so that mixing is exact and reproducible.

use serde::{Deserialize, Serialize};

use crate::model::{Track, ValidationError};

/// Highest valid volume, for tracks and for the mix bus. Full level.
pub const MAX_VOLUME: u8 = 127;

/// Lowest valid pan: fully left.
pub const MIN_PAN: i8 = -64;

/// Highest valid pan: fully right.
pub const MAX_PAN: i8 = 63;

/// Pan value of a sound in the middle of the stereo field.
pub const CENTER_PAN: i8 = 0;

/// Mix settings of one track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackMix {
    /// Track volume (0..=127).
    pub volume: u8,
    /// Stereo position (-64..=63), negative is left.
    pub pan: i8,
    /// A muted track never sounds.
    pub mute: bool,
    /// When any track is soloed, only soloed tracks sound.
    pub solo: bool,
}

impl Default for TrackMix {
    fn default() -> Self {
        Self {
            volume: MAX_VOLUME,
            pan: CENTER_PAN,
            mute: false,
            solo: false,
        }
    }
}

/// Mix settings applied to the whole song, on top of every track's mix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MixBus {
    /// Song volume (0..=127).
    pub volume: u8,
    /// Stereo offset added to every track's pan (-64..=63).
    pub pan: i8,
}

impl Default for MixBus {
    fn default() -> Self {
        Self {
            volume: MAX_VOLUME,
            pan: CENTER_PAN,
        }
    }
}

/// A track and its mix settings within a song.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SongTrack {
    /// The musical content.
    pub track: Track,
    /// How the track sits in the mix.
    pub mix: TrackMix,
}

/// An ordered list of tracks mixed together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Song {
    /// Human-readable song name.
    pub name: String,
    /// Tracks in order. A track's position is its track index.
    pub tracks: Vec<SongTrack>,
    /// Mix settings for the whole song.
    pub mix_bus: MixBus,
}

/// A sounding note of a song, tagged with its track and effective mix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineEvent {
    /// Tick at which the note starts, counted from the start of the song.
    pub start_tick: u64,
    /// Position of the note's track in [`Song::tracks`].
    pub track_index: usize,
    /// How long the note sounds, in ticks.
    pub duration_ticks: u32,
    /// MIDI note number.
    pub pitch: u8,
    /// MIDI velocity.
    pub velocity: u8,
    /// Effective volume after the track mix and the mix bus.
    pub volume: u8,
    /// Effective pan after the track mix and the mix bus.
    pub pan: i8,
}

/// The mixed result of evaluating a song.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timeline {
    /// Events ordered by start tick, then track index, then pitch.
    pub events: Vec<TimelineEvent>,
}

/// A mix setting that lies outside its valid range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidMixValue {
    /// Volume above [`MAX_VOLUME`].
    Volume(u8),
    /// Pan outside [`MIN_PAN`]..=[`MAX_PAN`].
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

/// Whether a track sounds in the song, and if not, why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackAudibility {
    /// The track sounds.
    Audible,
    /// The track is muted. Mute wins over solo.
    SilencedByMute,
    /// Another track is soloed and this one is not.
    SilencedBySolo,
}

/// Decide a track's audibility. `any_track_is_soloed` covers the whole song,
/// including this track and including soloed tracks that are muted.
pub fn resolve_track_audibility(
    track_mix: &TrackMix,
    any_track_is_soloed: bool,
) -> TrackAudibility {
    unimplemented!("AE_S03_I03: resolve {track_mix:?}, any solo: {any_track_is_soloed}")
}

/// Audibility of every track in a song, in track order.
pub fn song_track_audibilities(song: &Song) -> Vec<TrackAudibility> {
    unimplemented!("AE_S03_I03: resolve every track of {}", song.name)
}

/// Evaluate a song into one timeline.
///
/// Events of all audible tracks are merged and ordered by start tick, then
/// track index, then pitch.
pub fn evaluate_song(song: &Song) -> Timeline {
    unimplemented!("AE_S03_I01: evaluate song {}", song.name)
}
