//! Timeline: the mixed result of evaluating a song.

use serde::{Deserialize, Serialize};

use crate::audibility::{song_track_audibilities, TrackAudibility};
use crate::engine::evaluate;
use crate::mix::effective_mix;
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
///
/// Track indices are the original positions in [`Song::tracks`]: silenced
/// tracks do not shift the indices of the tracks after them. Events are
/// sorted with a stable sort, so events equal in all three keys keep their
/// pattern order.
///
/// The song is not validated. The effective volume and pan are limited to
/// their ranges, but pitch and velocity are copied unchanged, so an
/// unvalidated song can yield values above 127. Call [`Song::validate`]
/// first when MIDI-range values are required.
pub fn evaluate_song(song: &Song) -> Timeline {
    let track_audibilities = song_track_audibilities(song);
    let mut timeline_tracks = Vec::new();
    let mut timeline_events = Vec::new();
    for (track_index, (song_track, track_audibility)) in
        song.tracks.iter().zip(track_audibilities).enumerate()
    {
        if track_audibility != TrackAudibility::Audible {
            continue;
        }
        let effective_track_mix = effective_mix(&song_track.mix, &song.mix_bus);
        timeline_tracks.push(TimelineTrack {
            track_index,
            volume: effective_track_mix.volume,
            pan: effective_track_mix.pan,
        });
        timeline_events.extend(evaluate(&song_track.track).into_iter().map(|timed_event| {
            TimelineEvent {
                start_tick: timed_event.start_tick,
                track_index,
                duration_ticks: timed_event.duration_ticks,
                pitch: timed_event.pitch,
                velocity: timed_event.velocity,
            }
        }));
    }
    timeline_events.sort_by_key(|event| (event.start_tick, event.track_index, event.pitch));
    Timeline {
        tracks: timeline_tracks,
        events: timeline_events,
    }
}
