//! Standard MIDI File format 1 export.
use crate::{Song, SongValidationError};

/// A validation or file format limit prevented MIDI export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MidiExportError {
    /// An input note or mix setting is invalid.
    InvalidSong(SongValidationError),
    /// A file can hold at most 65,535 track chunks.
    TooManyTracks,
    /// Independent controller settings need one channel per audible track.
    TooManyChannels,
    /// A delta exceeds the four-byte variable-length limit.
    DeltaTooLarge,
    /// A track chunk length cannot fit in four bytes.
    TrackTooLarge,
}

impl std::fmt::Display for MidiExportError {
    fn fmt(&self, _formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        unimplemented!()
    }
}

impl std::error::Error for MidiExportError {}

/// Validate the song and return format 1 bytes at the engine PPQ.
///
/// Each source track has a chunk. Silenced tracks contain only an immediate
/// end marker. An empty song has one such chunk. Audible tracks take channels
/// 0 through 15 in order. Send effective CC7 and CC10 at tick zero, then
/// explicit note-on and note-off pairs in pattern order, including zero
/// durations. Preserve rests up to and including the final end marker.
pub fn export_midi(_song: &Song) -> Result<Vec<u8>, MidiExportError> {
    unimplemented!()
}
