//! Public exports stay stable across loads and repeated calls.
use seedscore::{
    evaluate_song, load_song_from_json, timeline_to_json_string, timeline_to_text_score, Timeline,
    TimelineEvent,
};

fn example_timeline() -> Timeline {
    evaluate_song(&load_song_from_json(include_str!("../examples/song.json")).unwrap())
}

#[test]
fn versioned_stream_matches_the_golden_document() {
    const EXPECTED_STREAM: &str = include_str!("golden/timeline_v1.json");
    let timeline = example_timeline();
    let stream = timeline_to_json_string(&timeline);
    assert_eq!(stream, EXPECTED_STREAM.strip_suffix('\n').unwrap());
    assert_eq!(timeline_to_json_string(&timeline), stream);
}

#[test]
fn score_keeps_simultaneous_notes_and_the_gap_for_a_rest() {
    const EXPECTED_SCORE: &str = include_str!("golden/score.txt");
    let timeline = example_timeline();
    assert_eq!(timeline_to_text_score(&timeline), EXPECTED_SCORE);
}

#[test]
fn empty_timeline_keeps_the_json_envelope_and_has_no_score_lines() {
    const EMPTY_STREAM: &str = "{\n  \"version\": 1,\n  \"ticks_per_quarter_note\": 960,\n  \"tracks\": [],\n  \"events\": []\n}";
    let timeline = Timeline::default();
    assert_eq!(timeline_to_json_string(&timeline), EMPTY_STREAM);
    assert!(timeline_to_text_score(&timeline).is_empty());
}

#[test]
fn largest_values_keep_the_same_column_boundaries() {
    const LINE_BYTES: usize = 61;
    let mut timeline = example_timeline();
    timeline.events.push(TimelineEvent {
        start_tick: u64::MAX,
        track_index: usize::MAX,
        duration_ticks: u32::MAX,
        pitch: 127,
        velocity: 127,
    });
    let score = timeline_to_text_score(&timeline);
    assert_eq!(score.len(), timeline.events.len() * LINE_BYTES);
    assert!(score.ends_with(&format!(
        "18446744073709551615 {:>20} 4294967295 127 127\n",
        usize::MAX
    )));
}
