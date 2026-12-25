use lofty::TaggedFile;
use lofty::{Accessor, read_from_path};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct MusicItem {
    pub path: PathBuf,
    pub image: Vec<u8>,
    pub title: String,
    pub artist: String,
    pub album: String,
}

const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "m4a", "mp4", "ogg", "oga", "wav", "aac", "opus", "wma",
];

pub fn read_music_playlist(dir: impl AsRef<Path>) -> Vec<MusicItem> {
    let root = dir.as_ref();
    let mut items = Vec::new();

    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                items.extend(read_music_playlist(path));
            } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                let ext = ext.to_ascii_lowercase();
                if AUDIO_EXTENSIONS.contains(&ext.as_str()) {
                    if let Some(item) = parse_audio_file(&path) {
                        items.push(item);
                    }
                }
            }
        }
    }

    items
}

fn parse_audio_file(path: &Path) -> Option<MusicItem> {
    let tagged_file: TaggedFile = read_from_path(path, true).ok()?;

    let tag = tagged_file.tags().first()?;

    let title = tag.title().map(|s| s.to_string()).unwrap_or_else(|| {
        path.file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default()
    });
    let artist = tag.artist().map(|s| s.to_string()).unwrap_or_default();
    let album = tag.album().map(|s| s.to_string()).unwrap_or_default();

    let image = tag
        .pictures()
        .iter()
        .find(|picture| !picture.data().is_empty())
        .map(|picture| picture.data().to_vec())
        .unwrap_or_default();

    Some(MusicItem {
        path: path.to_path_buf(),
        image,
        title,
        artist,
        album,
    })
}
