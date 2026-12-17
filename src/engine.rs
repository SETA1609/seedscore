//! Evaluation: turns a track into a flat list of timed events.
//!
//! Everything here is a pure function: no I/O, no randomness, no clocks.
//! The same input always yields the same output.

use serde::{Deserialize, Serialize};

use crate::model::Track;

/// A sounding note placed on the timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimedEvent {
    pub start_tick: u64,
    pub duration_ticks: u32,
    pub pitch: u8,
    pub velocity: u8,
}

/// Evaluate a track into timed events.
///
/// Notes play sequentially starting at tick 0. Rests advance time but emit
/// no event. Events are returned in start order.
pub fn evaluate(track: &Track) -> Vec<TimedEvent> {
    let mut cursor: u64 = 0;
    let mut events = Vec::with_capacity(track.pattern.notes.len());
    for note in &track.pattern.notes {
        if let Some(pitch) = note.pitch {
            events.push(TimedEvent {
                start_tick: cursor,
                duration_ticks: note.duration_ticks,
                pitch,
                velocity: note.velocity,
            });
        }
        cursor += u64::from(note.duration_ticks);
    }
    events
}

/// Export events as a `serde_json::Value`.
pub fn events_to_json_value(events: &[TimedEvent]) -> serde_json::Value {
    serde_json::to_value(events).expect("TimedEvent always serializes")
}

/// Export events as pretty-printed JSON. Field order is fixed by the struct
/// definition, so the output is stable byte-for-byte.
pub fn events_to_json_string(events: &[TimedEvent]) -> String {
    serde_json::to_string_pretty(events).expect("TimedEvent always serializes")
}
