//! Versioned mixed timeline and fixed-column score exports.
use crate::Timeline;

/// Pretty-print version 1 JSON with version, ticks_per_quarter_note,
/// tracks and events in that order. Keep the timeline order and omit
/// the final newline, as in the single-track JSON exporter.
pub fn timeline_to_json_string(_timeline: &Timeline) -> String {
    unimplemented!()
}

/// Write one line per event, in input order, without a header. Right-align
/// decimal start tick, track index, duration ticks, pitch and velocity in
/// widths 20, 20, 10, 3 and 3. Separate fields with one space and end each
/// line with LF. An empty timeline produces an empty string.
pub fn timeline_to_text_score(_timeline: &Timeline) -> String {
    unimplemented!()
}
