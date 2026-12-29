//! Versioned mixed timeline and fixed-column score exports.
use std::fmt::Write;

use serde::Serialize;

use crate::{Timeline, TimelineEvent, TimelineTrack, TICKS_PER_QUARTER_NOTE};

/// Version number of the mixed timeline JSON envelope.
const TIMELINE_EXPORT_VERSION: u32 = 1;

/// Panic message for JSON export. A timeline holds only integers, so
/// serialization cannot fail; reaching this would be a serde bug.
const TIMELINE_SERIALIZATION_INVARIANT: &str =
    "Timeline contains only integers and always serializes to JSON";

/// Panic message for text score export. Writing to a `String` cannot fail;
/// reaching this would be a formatting bug.
const STRING_WRITE_INVARIANT: &str = "writing to a String cannot fail";

/// Column width for a decimal start tick.
const START_TICK_COLUMN_WIDTH: usize = 20;

/// Column width for a decimal track index.
const TRACK_INDEX_COLUMN_WIDTH: usize = 20;

/// Column width for a decimal duration in ticks.
const DURATION_TICKS_COLUMN_WIDTH: usize = 10;

/// Column width for a decimal pitch.
const PITCH_COLUMN_WIDTH: usize = 3;

/// Column width for a decimal velocity.
const VELOCITY_COLUMN_WIDTH: usize = 3;

/// Versioned envelope that borrows the timeline collections for serialization.
#[derive(Serialize)]
struct VersionedTimeline<'timeline> {
    /// Format version of this JSON document.
    version: u32,
    /// Ticks in one quarter note, shared by all events.
    ticks_per_quarter_note: u32,
    /// Effective mix of each audible track.
    tracks: &'timeline [TimelineTrack],
    /// Events in timeline order.
    events: &'timeline [TimelineEvent],
}

/// Pretty-print version 1 JSON with version, ticks_per_quarter_note,
/// tracks and events in that order. Keep the timeline order and omit
/// the final newline, as in the single-track JSON exporter.
pub fn timeline_to_json_string(timeline: &Timeline) -> String {
    let versioned_timeline = VersionedTimeline {
        version: TIMELINE_EXPORT_VERSION,
        ticks_per_quarter_note: TICKS_PER_QUARTER_NOTE,
        tracks: &timeline.tracks,
        events: &timeline.events,
    };
    serde_json::to_string_pretty(&versioned_timeline).expect(TIMELINE_SERIALIZATION_INVARIANT)
}

/// Write one line per event, in input order, without a header. Right-align
/// decimal start tick, track index, duration ticks, pitch and velocity in
/// widths 20, 20, 10, 3 and 3. Separate fields with one space and end each
/// line with LF. An empty timeline produces an empty string.
pub fn timeline_to_text_score(timeline: &Timeline) -> String {
    let mut score = String::new();
    for event in &timeline.events {
        writeln!(
            score,
            "{:>start_tick_width$} {:>track_index_width$} {:>duration_ticks_width$} {:>pitch_width$} {:>velocity_width$}",
            event.start_tick,
            event.track_index,
            event.duration_ticks,
            event.pitch,
            event.velocity,
            start_tick_width = START_TICK_COLUMN_WIDTH,
            track_index_width = TRACK_INDEX_COLUMN_WIDTH,
            duration_ticks_width = DURATION_TICKS_COLUMN_WIDTH,
            pitch_width = PITCH_COLUMN_WIDTH,
            velocity_width = VELOCITY_COLUMN_WIDTH,
        )
        .expect(STRING_WRITE_INVARIANT);
    }
    score
}
