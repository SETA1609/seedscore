//! Songs: several tracks with mix settings.
//!
//! All mix values are integers so that mixing is exact and reproducible.

use serde::{Deserialize, Serialize};

use crate::model::Track;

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

/// A named synchronization point measured from the beginning of a song.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cue {
    /// Label passed to the game, including any repeated names.
    pub name: String,
    /// Absolute position in engine ticks.
    pub tick: u64,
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
    /// Optional song markers in source order. Empty lists are omitted on write.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cues: Vec<Cue>,
}
