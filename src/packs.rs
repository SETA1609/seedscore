//! Resolve named material from exact versions of caller-supplied data packs.
use crate::{LoadError, Song};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// A named collection. Members are checked in context when used by a song.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataPack {
    /// Nonempty identifier used with the version for exact lookup.
    pub name: String,
    /// Positive revision number.
    pub version: u32,
    /// Named MIDI pitch lists.
    #[serde(default)]
    pub scales: BTreeMap<String, Value>,
    /// Named tracks.
    #[serde(default)]
    pub instruments: BTreeMap<String, Value>,
    /// Named maps of drum labels to pitches.
    #[serde(default)]
    pub drum_kits: BTreeMap<String, Value>,
    /// Named track mixes.
    #[serde(default)]
    pub presets: BTreeMap<String, Value>,
    /// Named song documents.
    #[serde(default)]
    pub templates: BTreeMap<String, Value>,
}

/// Parse a JSON pack and check the header.
pub fn load_pack_from_json(_source: &str) -> Result<DataPack, LoadError> {
    todo!()
}
/// Parse a YAML pack and check the header.
pub fn load_pack_from_yaml(_source: &str) -> Result<DataPack, LoadError> {
    todo!()
}
/// Resolve pack references in one JSON song and validate the resulting song.
pub fn load_song_from_json_with_packs(
    _source: &str,
    _packs: &[DataPack],
) -> Result<Song, LoadError> {
    todo!()
}
/// Resolve pack references in one YAML song and validate the resulting song.
pub fn load_song_from_yaml_with_packs(
    _source: &str,
    _packs: &[DataPack],
) -> Result<Song, LoadError> {
    todo!()
}
