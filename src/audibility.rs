//! Audibility: which tracks sound, given every mute and solo setting.

use crate::song::{Song, TrackMix};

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
