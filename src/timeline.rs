//! Timeline: the mixed result of evaluating a song.

use serde::{Deserialize, Serialize};

use crate::song::Song;

/// The effective mix of one audible track: one row per track, so that the
/// events do not repeat it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineTrack {
    /// Position of the track in [`Song::tracks`].
    pub track_index: usize,
    /// Effective volume after the track mix and the mix bus.
    pub volume: u8,
    /// Effective pan after the track mix and the mix bus.
    pub pan: i8,
}

/// A sounding note of a song, tagged with its track.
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
}

/// The mixed result of evaluating a song.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Timeline {
    /// One row per audible track, ordered by track index.
    pub tracks: Vec<TimelineTrack>,
    /// Events ordered by start tick, then track index, then pitch.
    pub events: Vec<TimelineEvent>,
}

/// Evaluate a song into one timeline.
///
/// Events of all audible tracks are merged and ordered by start tick, then
/// track index, then pitch. Every audible track gets one [`TimelineTrack`];
/// tracks that are muted or silenced by a solo get neither a row nor events.
pub fn evaluate_song(song: &Song) -> Timeline {
    unimplemented!("AE_S03_I06: evaluate song {}", song.name)
}
