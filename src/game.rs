//! Game timeline with named markers and optional real-time coordinates.
use crate::{Song, SongValidationError};
use std::num::NonZeroU32;

/// Validate the song and pretty-print a version 1 game timeline, without
/// a final newline. Include the evaluated tracks and events and a separate
/// list of cues ordered by tick, keeping input order for ties.
///
/// With a constant tempo, include tempo_bpm, cue time_ms and event start_ms
/// and duration_ms. Round absolute times down, then subtract start from end
/// for durations. Use u128 arithmetic so even the last u64 tick is exact.
/// Without tempo omit every tempo and millisecond field.
pub fn game_timeline_to_json_string(
    _song: &Song,
    _tempo_bpm: Option<NonZeroU32>,
) -> Result<String, SongValidationError> {
    unimplemented!()
}
