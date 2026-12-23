//! Timeline: the mixed result of evaluating a song.

use serde::{Deserialize, Serialize};

use crate::audibility::{song_track_audibilities, TrackAudibility};
use crate::engine::evaluate;
use crate::mix::effective_mix;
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
/// track index, then pitch. Tracks that are not [`TrackAudibility::Audible`]
/// emit no events.
pub fn evaluate_song(song: &Song) -> Timeline {
    let track_audibilities = song_track_audibilities(song);
    let mut merged_events: Vec<TimelineEvent> = song
        .tracks
        .iter()
        .zip(track_audibilities)
        .enumerate()
        .filter(|(_, (_, audibility))| *audibility == TrackAudibility::Audible)
        .flat_map(|(track_index, (song_track, _))| {
            let track_effective_mix = effective_mix(&song_track.mix, &song.mix_bus);
            evaluate(&song_track.track)
                .into_iter()
                .map(move |timed_event| TimelineEvent {
                    start_tick: timed_event.start_tick,
                    track_index,
                    duration_ticks: timed_event.duration_ticks,
                    pitch: timed_event.pitch,
                    velocity: timed_event.velocity,
                    volume: track_effective_mix.volume,
                    pan: track_effective_mix.pan,
                })
        })
        .collect();
    // `sort_by_key` is stable, so events equal in all three keys keep their order.
    merged_events.sort_by_key(|event| (event.start_tick, event.track_index, event.pitch));
    Timeline {
        events: merged_events,
    }
}
