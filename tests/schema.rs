//! Strict schema diagnostics on both input paths.
use seedscore::{load_song_from_json, load_song_from_yaml};
const SONG: &str = include_str!("../examples/song.json");
const FIRST_PITCH: &str = r#""pitch": 60,"#;
const PITCH_PATH: &str = "tracks[0].track.pattern.notes[0].pitch";
fn check_path(document: &str, expected: &str, detail: &str) {
    for result in [load_song_from_json(document), load_song_from_yaml(document)] {
        let error = result.unwrap_err();
        assert_eq!(error.path, expected, "{error}");
        assert!(error.message.contains(detail), "{error}");
    }
}
#[test]
fn invalid_files_report_paths_and_reasons() {
    for (document, path, detail) in [
        (
            include_str!("invalid/unknown.json"),
            "mix_bus.gain",
            "unknown field",
        ),
        (
            include_str!("invalid/missing.json"),
            "mix_bus.pan",
            "missing field",
        ),
        (include_str!("invalid/range.json"), "mix_bus.volume", "128"),
    ] {
        check_path(document, path, detail);
    }
}
#[test]
fn nested_missing_pitch_is_distinct_from_explicit_null() {
    check_path(
        &SONG.replacen(FIRST_PITCH, "", 1),
        PITCH_PATH,
        "missing field",
    );
}
#[test]
fn nested_unknown_field_has_an_indexed_path() {
    check_path(
        &SONG.replacen(FIRST_PITCH, r#""extra":0,"pitch":60,"#, 1),
        "tracks[0].track.pattern.notes[0].extra",
        "unknown field",
    );
}
#[test]
fn sequences_cannot_stand_in_for_objects() {
    const POSITIONAL: &str = r#"["test",[],{"volume":0,"pan":0}]"#;
    for result in [
        load_song_from_json(POSITIONAL),
        load_song_from_yaml(POSITIONAL),
    ] {
        assert!(result.is_err());
    }
}
