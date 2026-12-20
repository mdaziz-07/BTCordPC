//! Read-only access to the reference app's downloads directory.
use percent_encoding::percent_decode_str;
use serde::Serialize;
use std::{
    fs::{self, File},
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use tauri::{
    http::{Request, Response},
    AppHandle, Manager,
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    path: String,
    file_name: String,
    stem: String,
    ext: String,
    size_bytes: u64,
    mtime_ms: u64,
    lyrics_ext: Option<String>,
    animated_art_ext: Option<String>,
}

fn mime(name: &str) -> Option<&'static str> {
    Some(
        match name.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
            "mp3" => "audio/mpeg",
            "m4a" | "mp4" => "audio/mp4",
            "flac" => "audio/flac",
            "wav" => "audio/wav",
            "aac" => "audio/aac",
            "ogg" | "opus" => "audio/ogg",
            "webm" => "audio/webm",
            _ => return None,
        },
    )
}

fn root(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().audio_dir().ok()?.join("BitChord").join("songs"))
}

fn checked(dir: &Path, name: &str) -> Option<PathBuf> {
    mime(name)?;
    if name.contains(['/', '\\', ':', '\0']) || name.starts_with('.') {
        return None;
    }
    let path = dir.join(name);
    if !path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let real = path.canonicalize().ok()?;
    (real.parent()? == dir.canonicalize().ok()?).then_some(real)
}

fn list(dir: &Path) -> std::io::Result<Vec<Song>> {
    let mut songs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let Some(path) = checked(dir, &name) else {
            continue;
        };
        let Ok(meta) = path.metadata() else { continue };
        let Some((stem, ext)) = name.rsplit_once('.') else {
            continue;
        };
        songs.push(Song {
            path: entry.path().to_string_lossy().into_owned(),
            stem: stem.to_string(),
            ext: ext.to_ascii_lowercase(),
            file_name: name,
            size_bytes: meta.len(),
            mtime_ms: meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_millis() as u64),
            lyrics_ext: None,
            animated_art_ext: None,
        });
    }
    songs.sort_by_key(|s| std::cmp::Reverse(s.mtime_ms));
    Ok(songs)
}

#[tauri::command]
pub async fn songs_v1(app: AppHandle) -> Result<Vec<Song>, String> {
    let dir = root(&app).ok_or("Music folder unavailable")?;
    tauri::async_runtime::spawn_blocking(move || match list(&dir) {
        Ok(songs) => Ok(songs),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(_) => Err("Cannot read Music/BitChord/songs".to_string()),
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn song_exists_v1(app: AppHandle, path: String) -> bool {
    let Some(dir) = root(&app) else { return false };
    let path = Path::new(&path);
    path.parent() == Some(&dir)
        && path
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|name| checked(&dir, name))
            .is_some()
}

fn bounds(range: &str, len: u64) -> Option<(u64, u64)> {
    let last = len.checked_sub(1)?;
    let (a, b) = range.strip_prefix("bytes=")?.split_once('-')?;
    let start = if a.is_empty() {
        len.saturating_sub(b.parse().ok()?)
    } else {
        a.parse().ok()?
    };
    let end = if b.is_empty() || a.is_empty() {
        last
    } else {
        last.min(b.parse().ok()?)
    };
    (start <= end).then_some((start, end.min(start.saturating_add(2 * 1024 * 1024 - 1))))
}

pub fn serve(dir: Option<PathBuf>, req: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let empty = |code| Response::builder().status(code).body(vec![]).unwrap();
    let Some(dir) = dir else { return empty(404) };
    if !matches!(req.method().as_str(), "GET" | "HEAD") {
        return empty(405);
    }
    let Ok(name) =
        percent_decode_str(req.uri().path().strip_prefix('/').unwrap_or("")).decode_utf8()
    else {
        return empty(400);
    };
    let Some(path) = checked(&dir, &name) else {
        return empty(404);
    };
    let Ok(mut file) = File::open(path) else {
        return empty(404);
    };
    let Ok(meta) = file.metadata() else {
        return empty(500);
    };
    let len = meta.len();
    let mut response = Response::builder()
        .header("Access-Control-Allow-Origin", "https://tauri.localhost")
        .header("Content-Type", mime(&name).unwrap())
        .header("Accept-Ranges", "bytes")
        .header("X-Content-Type-Options", "nosniff");
    let (start, size) = if let Some(header) = req.headers().get("range") {
        let Some((start, end)) = bounds(header.to_str().unwrap_or(""), len) else {
            return response
                .status(416)
                .header("Content-Range", format!("bytes */{len}"))
                .body(vec![])
                .unwrap();
        };
        response = response
            .status(206)
            .header("Content-Range", format!("bytes {start}-{end}/{len}"));
        (start, end - start + 1)
    } else {
        (0, len)
    };
    let mut bytes = Vec::new();
    if req.method() != "HEAD" {
        if size > 64 * 1024 * 1024 {
            return empty(413);
        }
        if file.seek(SeekFrom::Start(start)).is_err()
            || file.take(size).read_to_end(&mut bytes).is_err()
        {
            return empty(500);
        }
    }
    response.header("Content-Length", size).body(bytes).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovery_and_seek() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Artist - Title.WAV"), b"0123456789").unwrap();
        fs::write(dir.path().join("secret.txt"), b"private").unwrap();
        let items = list(dir.path()).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].ext, "wav");
        let req = Request::builder()
            .uri("/Artist%20-%20Title.WAV")
            .header("Range", "bytes=2-5")
            .body(vec![])
            .unwrap();
        let response = serve(Some(dir.path().into()), req);
        assert_eq!(response.status(), 206);
        assert_eq!(response.headers()["content-range"], "bytes 2-5/10");
        assert_eq!(response.body(), b"2345");
    }
    #[test]
    fn invalid_ranges_and_paths() {
        assert_eq!(bounds("bytes=-3", 10), Some((7, 9)));
        assert_eq!(bounds("bytes=10-", 10), None);
        assert_eq!(bounds("bytes=5-4", 10), None);
        assert_eq!(bounds("bytes=0-1,4-5", 10), None);
        let dir = tempfile::tempdir().unwrap();
        for name in ["../a.wav", r"..\a.wav", "data.txt:a.wav", "a.exe"] {
            assert!(checked(dir.path(), name).is_none());
        }
    }
}
