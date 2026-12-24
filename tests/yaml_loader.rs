//! Exercise block YAML and the shared song contract.
use seedscore::{evaluate_song, load_song_from_json, load_song_from_yaml};
const SONG: &str = include_str!("../examples/song.yaml");
const JSON_TWIN: &str = include_str!("../examples/song.json");
const GOLDEN: &str = include_str!("golden/mixed_timeline.json");

#[test]
fn yaml_matches_json_and_golden() {
    let song = load_song_from_yaml(SONG).unwrap();
    assert_eq!(song, load_song_from_json(JSON_TWIN).unwrap());
    assert_eq!(
        serde_json::to_string_pretty(&evaluate_song(&song)).unwrap(),
        GOLDEN.trim_end()
    );
}

#[test]
fn yaml_locates_invalid_values() {
    let invalid = SONG.replacen("velocity: 100", "velocity: loud", 1);
    let error = load_song_from_yaml(&invalid).unwrap_err();
    assert_eq!(error.path, "tracks[0].track.pattern.notes[0].velocity");
    assert!(error.line.unwrap() > 0 && error.column.unwrap() > 0);
}

#[test]
fn yaml_validates_even_muted_tracks() {
    let invalid = SONG.replace("velocity: 127", "velocity: 128");
    assert_eq!(
        load_song_from_yaml(&invalid).unwrap_err().path,
        "tracks[3].track.pattern.notes[0].velocity"
    );
}
#[test]
fn yaml_rejects_multiple_documents() {
    assert!(load_song_from_yaml(&format!("{SONG}\n---\n{SONG}")).is_err());
}
