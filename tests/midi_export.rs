//! Byte-level contract for a type 1 Standard MIDI File.
use seedscore::{export_midi, load_song_from_json, MidiExportError, Note, Song};

fn example_song() -> Song {
    load_song_from_json(include_str!("../examples/song.json")).unwrap()
}

#[test]
fn example_matches_the_file_including_silenced_tracks() {
    const EXPECTED_FILE: &[u8] = include_bytes!("golden/song.mid");
    let song = example_song();
    let bytes = export_midi(&song).unwrap();
    assert_eq!(bytes, EXPECTED_FILE);
    assert_eq!(export_midi(&song).unwrap(), bytes);
}

#[test]
fn no_tracks_still_produces_a_complete_file() {
    const EMPTY_FILE: &[u8] = b"MThd\0\0\0\x06\0\x01\0\x01\x03\xc0MTrk\0\0\0\x04\0\xff\x2f\0";
    let mut song = example_song();
    song.tracks.clear();
    assert_eq!(export_midi(&song).unwrap(), EMPTY_FILE);
}

#[test]
fn rests_accumulate_and_preserve_the_end_tick() {
    const EXPECTED_MESSAGES: &[u8] = &[
        0x81, 0, 0x90, 62, 70, 0, 0x80, 62, 0, 0x81, 0x80, 0, 0xff, 0x2f, 0,
    ];
    let mut song = example_song();
    song.tracks.truncate(1);
    song.tracks[0].track.pattern.notes = vec![
        Note::rest(127),
        Note::rest(1),
        Note::new(62, 0, 70),
        Note::rest(16_384),
    ];
    assert!(export_midi(&song).unwrap().ends_with(EXPECTED_MESSAGES));
}

#[test]
fn invalid_notes_report_the_song_error_even_when_muted() {
    let mut song = example_song();
    song.tracks.last_mut().unwrap().track.pattern.notes[0].pitch = Some(128);
    assert_eq!(
        export_midi(&song),
        Err(MidiExportError::InvalidSong(song.validate().unwrap_err()))
    );
}

#[test]
fn independent_tracks_cannot_share_a_channel() {
    const CHANNEL_COUNT: usize = 16;
    let mut song = example_song();
    song.tracks = vec![song.tracks[0].clone(); CHANNEL_COUNT];
    assert!(export_midi(&song).is_ok());
    song.tracks.push(song.tracks[0].clone());
    assert_eq!(export_midi(&song), Err(MidiExportError::TooManyChannels));
}

#[test]
fn rejects_delta_beyond_four_bytes_without_truncation() {
    const MAX_DELTA: u32 = 0x0fff_ffff;
    let mut song = example_song();
    song.tracks[0].track.pattern.notes = vec![Note::new(60, MAX_DELTA, 90)];
    assert!(export_midi(&song).is_ok());
    song.tracks[0].track.pattern.notes = vec![Note::rest(MAX_DELTA), Note::rest(1)];
    assert_eq!(export_midi(&song), Err(MidiExportError::DeltaTooLarge));
}
