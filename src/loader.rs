//! Load validated songs from caller-supplied text.
use crate::Song;

/// First failure in a song document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    /// Dot-separated field names with zero-based array indices.
    pub path: String,
    /// One-based source line when the parser supplies a location.
    pub line: Option<usize>,
    /// One-based source column when available.
    pub column: Option<usize>,
    /// Description of the failure.
    pub message: String,
}
impl std::fmt::Display for LoadError {
    fn fmt(&self, _formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}
impl std::error::Error for LoadError {}
/// Decode one JSON document and validate every track and the mix bus.
pub fn load_song_from_json(_source: &str) -> Result<Song, LoadError> {
    todo!()
}
