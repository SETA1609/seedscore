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
///
/// One `match` over (mute, solo, any track soloed) returns the state. Mute
/// wins over solo; a soloed track that is not muted always sounds; a track
/// that is not soloed is silenced when another track is. The truth table is
/// in `docs/data-model.md`, section "Mute and solo".
pub fn resolve_track_audibility(
    track_mix: &TrackMix,
    any_track_is_soloed: bool,
) -> TrackAudibility {
    match (track_mix.mute, track_mix.solo, any_track_is_soloed) {
        (true, _, _) => TrackAudibility::SilencedByMute,
        (false, true, _) => TrackAudibility::Audible,
        (false, false, true) => TrackAudibility::SilencedBySolo,
        (false, false, false) => TrackAudibility::Audible,
    }
}

/// Audibility of every track in a song, in track order.
///
/// The solo check looks at every track, including muted ones, so a muted
/// soloed track still silences the tracks that are not soloed. Positions in
/// the returned list match [`Song::tracks`], so track indices do not shift.
pub fn song_track_audibilities(song: &Song) -> Vec<TrackAudibility> {
    let any_track_is_soloed = song.tracks.iter().any(|song_track| song_track.mix.solo);
    song.tracks
        .iter()
        .map(|song_track| resolve_track_audibility(&song_track.mix, any_track_is_soloed))
        .collect()
}
