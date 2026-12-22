//! Timeline: the mixed result of evaluating a song.

use serde::{Deserialize, Serialize};

use crate::song::Song;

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

/// Evaluate a song into one timeline.
///
/// Events of all audible tracks are merged and ordered by start tick, then
/// track index, then pitch.
pub fn evaluate_song(song: &Song) -> Timeline {
    unimplemented!("AE_S03_I01: evaluate song {}", song.name)
}
