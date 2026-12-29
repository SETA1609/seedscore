//! Timed game exports, optional markers and strict input decoding.
use seedscore::{
    evaluate_song, game_timeline_to_json_string, load_song_from_json, load_song_from_yaml, Note,
    Song,
};
use serde_json::{json, Value};
use std::num::NonZeroU32;

const CUE_SONG: &str = include_str!("../examples/cues.json");
const TEMPO_BPM: u32 = 120;
const CUES: &str = "cues";
const EVENTS: &str = "events";

fn game_document(song: &Song, tempo: Option<NonZeroU32>) -> Value {
    serde_json::from_str(&game_timeline_to_json_string(song, tempo).unwrap()).unwrap()
}

#[test]
fn game_export_matches_golden_without_reordering_the_song() {
    const EXPECTED_GAME: &str = include_str!("golden/game_timeline.json");
    let song = load_song_from_json(CUE_SONG).unwrap();
    let tempo = NonZeroU32::new(TEMPO_BPM);
    let output = game_timeline_to_json_string(&song, tempo).unwrap();
    assert_eq!(output, EXPECTED_GAME.strip_suffix('\n').unwrap());
    assert_eq!(output, game_timeline_to_json_string(&song, tempo).unwrap());
    assert_eq!(
        serde_json::to_value(song).unwrap(),
        serde_json::from_str::<Value>(CUE_SONG).unwrap()
    );
}

#[test]
fn optional_tempo_keeps_only_tick_coordinates_and_the_mixed_events() {
    let song = load_song_from_yaml(include_str!("../examples/song.yaml")).unwrap();
    let timeline = evaluate_song(&song);
    assert!(song.cues.is_empty());
    assert_eq!(
        game_document(&song, None),
        json!({
            "version":1,"ticks_per_quarter_note":960,"tracks":timeline.tracks,
            "events":timeline.events,"cues":[]
        })
    );
}

#[test]
fn duration_uses_rounded_endpoints_and_matches_the_next_cue() {
    let mut song = load_song_from_json(CUE_SONG).unwrap();
    song.tracks[0].track.pattern.notes = vec![Note::rest(1), Note::new(60, 1, 100)];
    song.cues.truncate(1);
    song.cues[0].tick = 2;
    let document = game_document(&song, NonZeroU32::new(TEMPO_BPM));
    assert_eq!(document[EVENTS][0]["start_ms"], 0);
    assert_eq!(document[EVENTS][0]["duration_ms"], 1);
    assert_eq!(document[CUES][0]["time_ms"], 1);
}

#[test]
fn malformed_cues_have_indexed_paths_and_valid_cues_survive_both_loaders() {
    const TICK: &str = r#""tick": 1440"#;
    const TICK_PATH: &str = "cues[0].tick";
    for load in [load_song_from_json, load_song_from_yaml] {
        for (replacement, path) in [
            (r#""tick": -1"#, TICK_PATH),
            (r#""tick": 1.5"#, TICK_PATH),
            (r#""tick": 1, "extra": 0"#, "cues[0].extra"),
        ] {
            let document = CUE_SONG.replacen(TICK, replacement, 1);
            assert_eq!(load(&document).unwrap_err().path, path);
        }
        let wrong_name = CUE_SONG.replacen(r#""Gate opens""#, "123", 1);
        assert_eq!(load(&wrong_name).unwrap_err().path, "cues[0].name");
        let missing = CUE_SONG.replacen(&format!(", {TICK}"), "", 1);
        assert_eq!(load(&missing).unwrap_err().path, TICK_PATH);
        let song = load(CUE_SONG).unwrap();
        let exported = game_document(&song, None);
        assert_eq!(
            exported[CUES],
            json!([song.cues[1], song.cues[0], song.cues[2]])
        );
    }
}

#[test]
fn invalid_song_is_rejected_before_timing() {
    let mut song = load_song_from_json(CUE_SONG).unwrap();
    song.mix_bus.volume = 128;
    assert_eq!(
        game_timeline_to_json_string(&song, None),
        Err(song.validate().unwrap_err())
    );
}
