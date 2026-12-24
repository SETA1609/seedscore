//! Validate the document boundary against the existing timeline.
use seedscore::{evaluate_song, load_song_from_json};
const SONG: &str = include_str!("../examples/song.json");
const GOLDEN: &str = include_str!("golden/mixed_timeline.json");
const FIRST_PITCH: &str = r#""pitch": 60"#;
const PITCH_PATH: &str = "tracks[0].track.pattern.notes[0].pitch";
#[test]
fn json_reproduces_the_golden_timeline() {
    let song = load_song_from_json(SONG).unwrap();
    assert_eq!(
        serde_json::to_string_pretty(&evaluate_song(&song)).unwrap(),
        GOLDEN.trim_end()
    );
    assert_eq!(
        serde_json::to_value(&song).unwrap(),
        serde_json::from_str::<serde_json::Value>(SONG).unwrap()
    );
}
#[test]
fn type_errors_locate_the_field_and_source_position() {
    let invalid = SONG.replacen(FIRST_PITCH, r#""pitch": "wrong""#, 1);
    let error = load_song_from_json(&invalid).unwrap_err();
    assert_eq!(error.path, PITCH_PATH);
    let line = invalid
        .lines()
        .position(|text| text.contains("wrong"))
        .unwrap()
        + 1;
    assert_eq!(error.line, Some(line));
    assert!(error.column.unwrap() > 0);
    assert!(error.to_string().contains(PITCH_PATH));
    assert!(error.to_string().contains(&line.to_string()));
}
#[test]
fn validation_rejects_bad_notes_before_evaluation() {
    let invalid = SONG.replacen(FIRST_PITCH, r#""pitch": 128"#, 1);
    let error = load_song_from_json(&invalid).unwrap_err();
    assert_eq!(error.path, PITCH_PATH);
    assert!(error.message.contains("128"));
}
#[test]
fn trailing_documents_are_rejected() {
    assert!(load_song_from_json(&format!("{SONG} {SONG}")).is_err());
}
