//! A template uses all five kinds of reusable material in the mixed song.
use seedscore::{
    evaluate_song, load_pack_from_json, load_pack_from_yaml, load_song_from_json,
    load_song_from_json_with_packs, load_song_from_yaml_with_packs,
};
use serde_json::json;
const PACK_JSON: &str = include_str!("../examples/packs/fixture.json");
const PACK_YAML: &str = include_str!("../examples/packs/fixture.yaml");
const SONG_JSON: &str = include_str!("../examples/packs/song.json");
const SONG_YAML: &str = include_str!("../examples/packs/song.yaml");
const PLAIN: &str = include_str!("../examples/song.json");
const GOLDEN: &str = include_str!("golden/mixed_timeline.json");
const FIXTURE: &str = "fixture";
const MIXED: &str = "mixed";
const TONES: &str = "tones";
#[test]
fn both_formats_resolve_the_same_golden_song() {
    let pack = load_pack_from_json(PACK_JSON).unwrap();
    assert_eq!(pack, load_pack_from_yaml(PACK_YAML).unwrap());
    let packs = [pack];
    let song = load_song_from_json_with_packs(SONG_JSON, &packs).unwrap();
    assert_eq!(
        song,
        load_song_from_yaml_with_packs(SONG_YAML, &packs).unwrap()
    );
    assert_eq!(song, load_song_from_json(PLAIN).unwrap());
    assert_eq!(
        serde_json::to_string_pretty(&evaluate_song(&song)).unwrap(),
        GOLDEN.trim_end()
    );
}

#[test]
fn versions_are_exact_and_order_independent() {
    let pack = load_pack_from_yaml(PACK_YAML).unwrap();
    let mut newer = pack.clone();
    newer.version += 1;
    newer.templates.clear();
    let expected = load_song_from_json(PLAIN).unwrap();
    let mut packs = [newer, pack];
    for _ in 0..2 {
        assert_eq!(
            load_song_from_json_with_packs(SONG_JSON, &packs).unwrap(),
            expected
        );
        packs.reverse();
    }
    let error = load_song_from_json_with_packs(SONG_JSON, &packs[..1]).unwrap_err();
    assert!(error.to_string().contains(FIXTURE));
}

#[test]
fn missing_packs_and_members_are_named() {
    let missing = load_song_from_json_with_packs(SONG_JSON, &[]).unwrap_err();
    assert!(missing.to_string().contains(FIXTURE));
    let mut pack = load_pack_from_json(PACK_JSON).unwrap();
    pack.scales.clear();
    let error = load_song_from_yaml_with_packs(SONG_YAML, &[pack]).unwrap_err();
    assert!(error.to_string().contains(TONES));
}

#[test]
fn duplicate_pack_identity_and_cycles_are_rejected() {
    let mut pack = load_pack_from_json(PACK_JSON).unwrap();
    assert!(load_song_from_json_with_packs(SONG_JSON, &[pack.clone(), pack.clone()]).is_err());
    pack.templates
        .insert(MIXED.into(), serde_json::from_str(SONG_JSON).unwrap());
    assert!(load_song_from_json_with_packs(SONG_JSON, &[pack]).is_err());
}

#[test]
fn resolved_values_are_checked_by_the_song_loader() {
    let mut pack = load_pack_from_json(PACK_JSON).unwrap();
    pack.scales.insert(TONES.into(), json!([128]));
    let error = load_song_from_json_with_packs(SONG_JSON, &[pack]).unwrap_err();
    assert_eq!(error.path, "tracks[0].track.pattern.notes[0].pitch");
}

#[test]
fn malformed_pack_headers_are_rejected() {
    assert!(load_pack_from_json(r#"{"name":"test","version":0}"#).is_err());
    assert!(load_pack_from_yaml("name: '   '\nversion: 1").is_err());
    assert!(load_pack_from_yaml("name: invalid\nversion: 1\nunknown: {}").is_err());
}
