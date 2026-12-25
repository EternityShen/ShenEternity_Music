use lofty::TaggedFile;
use lofty::{Accessor, AudioFile, read_from_path};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct LyricLine {
    pub time: Duration,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct MusicItem {
    pub path: PathBuf,
    pub image: Vec<u8>,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: Option<Duration>,
    pub lyrics_path: Option<PathBuf>,
    pub lyrics: Vec<LyricLine>,
}

const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "m4a", "mp4", "ogg", "oga", "wav", "aac", "opus", "wma",
];

const LYRICS_EXTENSIONS: &[&str] = &["lrc", "lrcx", "txt", "srt", "vtt"];

fn find_lyrics_path(audio_path: &Path) -> Option<PathBuf> {
    let stem = audio_path.file_stem()?.to_string_lossy();
    let parent = audio_path.parent()?;
    for ext in LYRICS_EXTENSIONS {
        let candidate = parent.join(format!("{stem}.{ext}"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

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

    let duration = tagged_file.properties().duration();

    let lyrics_path = find_lyrics_path(path);
    let lyrics = lyrics_path
        .as_ref()
        .and_then(|p| fs::read_to_string(p).ok())
        .map_or_else(Vec::new, parse_lrc);

    Some(MusicItem {
        path: path.to_path_buf(),
        image,
        title,
        artist,
        album,
        duration: Some(duration),
        lyrics_path,
        lyrics,
    })
}

fn parse_lrc(content: String) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    for raw in content.lines() {
        // 匹配 [mm:ss.xx] 或 [mm:ss.xxx]
        if let Some(start) = raw.find('[') {
            if let Some(end) = raw[start..].find(']') {
                let time_str = &raw[start + 1..start + end];
                let text = raw[start + end + 1..].trim();
                if let Some(secs) = parse_lrc_time(time_str) {
                    lines.push(LyricLine {
                        time: Duration::from_secs_f64(secs),
                        text: text.to_string(),
                    });
                }
            }
        }
    }
    lines.sort_by(|a, b| a.time.cmp(&b.time));
    lines
}

fn parse_lrc_time(s: &str) -> Option<f64> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 2 {
        return None;
    }
    let minutes: f64 = parts[0].trim().parse().ok()?;
    let seconds: f64 = parts[1].trim().parse().ok()?;
    Some(minutes * 60.0 + seconds)
}
