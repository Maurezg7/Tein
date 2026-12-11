//! `.m3u` / `.m3u8` playlist import and export.

use crate::library::Track;
use crate::store::Playlist;
use std::path::Path;

pub fn export_m3u(playlist: &Playlist, library: &[Track], dest: &Path) -> std::io::Result<()> {
    let mut out = String::from("#EXTM3U\n");
    for path in &playlist.paths {
        if let Some(t) = library.iter().find(|t| &t.path == path) {
            out.push_str(&format!(
                "#EXTINF:{},{} - {}\n",
                t.duration_secs, t.artist, t.title
            ));
        }
        out.push_str(path);
        out.push('\n');
    }
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(dest, out)
}

pub fn import_m3u(src: &Path, library: &[Track]) -> std::io::Result<(String, Vec<String>)> {
    let raw = std::fs::read_to_string(src)?;
    let name = src
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Lista importada")
        .to_string();
    let base = src.parent().unwrap_or_else(|| Path::new("."));
    let mut paths = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let candidate = Path::new(line);
        let resolved = if candidate.is_absolute() {
            candidate.to_path_buf()
        } else {
            base.join(candidate)
        };
        let resolved_str = resolved.to_string_lossy().into_owned();
        if library.iter().any(|t| t.path == resolved_str) {
            if !paths.contains(&resolved_str) {
                paths.push(resolved_str);
            }
            continue;
        }
        // Fallback: match by file name inside the user's library.
        if let Some(fname) = candidate.file_name().and_then(|f| f.to_str()) {
            if let Some(found) = library.iter().find(|t| {
                Path::new(&t.path)
                    .file_name()
                    .and_then(|f| f.to_str())
                    .is_some_and(|f| f.eq_ignore_ascii_case(fname))
            }) {
                if !paths.contains(&found.path) {
                    paths.push(found.path.clone());
                }
            }
        }
    }
    Ok((name, paths))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_and_imports_m3u_roundtrip() {
        let dir = std::env::temp_dir().join("tein-m3u-test");
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("FavoritasTest.m3u");
        let lib = vec![
            Track {
                path: "/music/a.mp3".into(),
                title: "Canción A".into(),
                artist: "Artista 1".into(),
                album: "Álbum".into(),
                duration_secs: 180,
                mtime: 100,
            },
            Track {
                path: "/music/b.flac".into(),
                title: "Canción B".into(),
                artist: "Artista 2".into(),
                album: "Álbum".into(),
                duration_secs: 240,
                mtime: 200,
            },
        ];
        let pl = Playlist {
            name: "FavoritasTest".into(),
            paths: vec!["/music/a.mp3".into(), "/music/b.flac".into()],
        };
        export_m3u(&pl, &lib, &file).unwrap();
        let (name, paths) = import_m3u(&file, &lib).unwrap();
        assert_eq!(name, "FavoritasTest");
        assert_eq!(paths, pl.paths);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
