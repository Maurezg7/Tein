//! Synchronized `.lrc` and embedded audio lyrics loader.

use std::path::Path;

#[derive(Clone, Debug)]
pub struct LyricLine {
    /// Time in seconds; negative for unsynced plain lyrics.
    pub time_secs: f32,
    pub text: String,
}

/// Loads sidecar `<track>.lrc` first, falling back to embedded audio lyrics tags.
pub fn load_for_track(audio_path: &str) -> Vec<LyricLine> {
    let p = Path::new(audio_path);
    let lrc_path = p.with_extension("lrc");
    if let Ok(raw) = std::fs::read_to_string(&lrc_path) {
        let parsed = parse_lrc(&raw);
        if !parsed.is_empty() {
            return parsed;
        }
    }
    if let Some(embedded) = read_embedded_lyrics(p) {
        let parsed = parse_lrc(&embedded);
        if !parsed.is_empty() {
            return parsed;
        }
    }
    vec![]
}

fn read_embedded_lyrics(path: &Path) -> Option<String> {
    use lofty::prelude::{ItemKey, TaggedFileExt};
    let tagged = lofty::probe::Probe::open(path).ok()?.read().ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
    tag.get_string(ItemKey::Lyrics)
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
}

pub fn parse_lrc(raw: &str) -> Vec<LyricLine> {
    let raw = raw.trim_start_matches('\u{feff}');
    let mut synced = Vec::new();
    let mut plain = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut rest = line;
        let mut times = Vec::new();
        while rest.starts_with('[') {
            if let Some(end) = rest.find(']') {
                let tag = &rest[1..end];
                if let Some(sec) = parse_timestamp(tag) {
                    times.push(sec);
                    rest = &rest[end + 1..];
                    continue;
                }
            }
            break;
        }
        let text = rest.trim();
        if !times.is_empty() {
            if !text.is_empty() {
                for t in times {
                    synced.push(LyricLine {
                        time_secs: t,
                        text: text.to_string(),
                    });
                }
            }
        } else if !line.starts_with('[') {
            plain.push(LyricLine {
                time_secs: -1.0,
                text: line.to_string(),
            });
        }
    }
    if !synced.is_empty() {
        synced.sort_by(|a, b| a.time_secs.total_cmp(&b.time_secs));
        synced
    } else {
        plain
    }
}

fn parse_timestamp(tag: &str) -> Option<f32> {
    let (min_s, sec_s) = tag.split_once(':')?;
    let min: f32 = min_s.trim().parse().ok()?;
    let sec_norm = sec_s.trim().replace(',', ".");
    let sec: f32 = sec_norm.parse().ok()?;
    if min.is_finite() && sec.is_finite() && min >= 0.0 && (0.0..60.0).contains(&sec) {
        Some(min * 60.0 + sec)
    } else {
        None
    }
}

/// Returns the index of the currently active synced lyric line, or -1 if none/unsynced.
pub fn active_index(lines: &[LyricLine], pos_secs: f32) -> i32 {
    if lines.is_empty() || lines[0].time_secs < 0.0 {
        return -1;
    }
    let mut active = -1i32;
    for (i, l) in lines.iter().enumerate() {
        if l.time_secs <= pos_secs + 0.25 {
            active = i as i32;
        } else {
            break;
        }
    }
    active
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synced_lrc_and_tracks_active_line() {
        let raw = "[ti:Test]\n[00:05.50]Primera línea\n[00:12.00][00:30.00]Estribillo\n[00:20.25]Segunda\n";
        let lines = parse_lrc(raw);
        assert_eq!(lines.len(), 4);
        assert_eq!(lines[0].text, "Primera línea");
        assert_eq!(lines[1].text, "Estribillo");
        assert_eq!(lines[2].text, "Segunda");
        assert_eq!(lines[3].text, "Estribillo");
        assert_eq!(active_index(&lines, 2.0), -1);
        assert_eq!(active_index(&lines, 6.0), 0);
        assert_eq!(active_index(&lines, 12.1), 1);
        assert_eq!(active_index(&lines, 31.0), 3);
    }

    #[test]
    fn parses_bom_and_comma_timestamps() {
        let raw = "\u{feff}[00:01,50]Inicio con BOM\n[00:10,25]Coma decimal\n";
        let lines = parse_lrc(raw);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "Inicio con BOM");
        assert!((lines[0].time_secs - 1.5).abs() < 1e-4);
        assert!((lines[1].time_secs - 10.25).abs() < 1e-4);
    }
}
