//! Winamp `.wsz` skin archive reader (ZIP with `pledit.txt`, `viscolor.txt`, `main.bmp`).

use flate2::read::DeflateDecoder;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct WszSkin {
    pub name: String,
    pub path: PathBuf,
    pub bg: [u8; 3],
    pub bg2: [u8; 3],
    pub surface: [u8; 3],
    pub surface2: [u8; 3],
    pub surface3: [u8; 3],
    pub accent: [u8; 3],
    pub text: [u8; 3],
    pub muted: [u8; 3],
    pub on_accent: [u8; 3],
    pub lcd_bg: [u8; 3],
    pub lcd_text: [u8; 3],
    pub vis_peak: [u8; 3],
    pub vis_top: [u8; 3],
    pub vis_mid: [u8; 3],
    pub vis_low: [u8; 3],
    pub osc: [u8; 3],
}

pub fn skins_dir() -> PathBuf {
    crate::paths::get().data_dir.join("skins")
}

pub fn list_skins() -> Vec<PathBuf> {
    let Ok(rd) = std::fs::read_dir(skins_dir()) else {
        return vec![];
    };
    let mut out: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("wsz") || e.eq_ignore_ascii_case("zip"))
        })
        .collect();
    out.sort();
    out
}

const MAX_WSZ_FILE_BYTES: u64 = 32 * 1024 * 1024;
const MAX_WSZ_ENTRY_BYTES: usize = 8 * 1024 * 1024;

pub fn import_skin(src: &Path) -> Result<WszSkin, String> {
    let meta = std::fs::metadata(src).map_err(|e| format!("No se pudo leer el archivo: {e}"))?;
    if meta.len() > MAX_WSZ_FILE_BYTES {
        return Err("El archivo .wsz supera el límite de 32 MB".into());
    }
    let bytes = std::fs::read(src).map_err(|e| format!("No se pudo leer el archivo: {e}"))?;
    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Winamp Skin")
        .to_string();
    let mut skin = parse_wsz(&bytes, &stem)?;
    let dir = skins_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear carpeta de skins: {e}"))?;
    let safe: String = stem
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let safe_stem = safe.trim();
    let dest = dir.join(format!(
        "{}.wsz",
        if safe_stem.is_empty() {
            "skin"
        } else {
            safe_stem
        }
    ));
    std::fs::write(&dest, &bytes).map_err(|e| format!("No se pudo guardar la skin: {e}"))?;
    skin.path = dest;
    Ok(skin)
}

pub fn load_skin(path: &Path) -> Result<WszSkin, String> {
    let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if meta.len() > MAX_WSZ_FILE_BYTES {
        return Err("El archivo .wsz supera el límite de 32 MB".into());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let name = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Skin")
        .to_string();
    let mut skin = parse_wsz(&bytes, &name)?;
    skin.path = path.to_path_buf();
    Ok(skin)
}

pub fn parse_wsz(bytes: &[u8], name: &str) -> Result<WszSkin, String> {
    let entries = read_zip_entries(bytes)?;
    if entries.is_empty() {
        return Err("El archivo .wsz está vacío o no es un ZIP válido".into());
    }

    // Defaults modeled on classic Winamp 2.x.
    let mut bg = [28, 28, 42];
    let mut bg2 = [18, 18, 28];
    let mut surface = [42, 42, 63];
    let mut surface2 = [58, 58, 88];
    let mut surface3 = [76, 76, 114];
    let mut accent = [232, 185, 35];
    let mut text = [0, 240, 0];
    let mut muted = [127, 179, 127];
    let mut lcd_bg = [0, 0, 0];
    let mut lcd_text = [0, 240, 0];
    let mut vis_peak = [235, 235, 235];
    let mut vis_top = [230, 55, 30];
    let mut vis_mid = [235, 210, 40];
    let mut vis_low = [30, 220, 60];
    let mut osc = [0, 240, 120];

    // 1) Sample chassis colors from main.bmp if present.
    if let Some(main_bmp) = find_entry(&entries, "main.bmp") {
        if let Ok(img) = image::load_from_memory(main_bmp) {
            let rgb = img.to_rgb8();
            let (w, h) = rgb.dimensions();
            if w >= 64 && h >= 48 {
                let avg = sample_region(&rgb, 4, 16, w.min(275) - 8, h.min(116) - 20);
                let top = sample_region(&rgb, 4, 2, w.min(275) - 8, 12);
                bg = darken(avg, 0.78);
                bg2 = darken(avg, 0.55);
                surface = avg;
                surface2 = lighten(top, 0.14);
                surface3 = lighten(top, 0.28);
            }
        }
    }

    // 2) Override playlist/text/accent from pledit.txt if present.
    if let Some(pledit) = find_entry(&entries, "pledit.txt") {
        let s = String::from_utf8_lossy(pledit);
        for line in s.lines() {
            let line = line.trim();
            if let Some((k, v)) = line.split_once('=') {
                let k = k.trim().to_ascii_lowercase();
                if let Some(c) = parse_hex_color(v.trim()) {
                    match k.as_str() {
                        "normalbg" => {
                            bg = c;
                            bg2 = darken(c, 0.72);
                        }
                        "normal" => {
                            text = c;
                            muted = blend(c, bg, 0.35);
                        }
                        "current" => accent = c,
                        "selectedbg" => surface2 = c,
                        _ => {}
                    }
                }
            }
        }
    }

    // 3) Visualizer colors from viscolor.txt (Winamp standard 24-line RGB table).
    if let Some(vis) = find_entry(&entries, "viscolor.txt") {
        let s = String::from_utf8_lossy(vis);
        let colors: Vec<[u8; 3]> = s.lines().filter_map(parse_rgb_line).collect();
        if let Some(&c) = colors.first() {
            lcd_bg = c;
        }
        if let Some(&c) = colors.get(2) {
            vis_top = c;
        }
        if let Some(&c) = colors.get(10) {
            vis_mid = c;
        }
        if let Some(&c) = colors.get(17) {
            vis_low = c;
            lcd_text = c;
        }
        if let Some(&c) = colors.get(18) {
            osc = c;
        }
        if let Some(&c) = colors.get(23) {
            vis_peak = c;
        }
    }

    // Ensure readable text contrast on dark/light backgrounds.
    let on_accent = if luma(accent) > 140 {
        [16, 16, 20]
    } else {
        [248, 248, 252]
    };

    Ok(WszSkin {
        name: name.to_string(),
        path: PathBuf::new(),
        bg,
        bg2,
        surface,
        surface2,
        surface3,
        accent,
        text,
        muted,
        on_accent,
        lcd_bg,
        lcd_text,
        vis_peak,
        vis_top,
        vis_mid,
        vis_low,
        osc,
    })
}

fn find_entry<'a>(entries: &'a HashMap<String, Vec<u8>>, filename: &str) -> Option<&'a [u8]> {
    let target = filename.to_ascii_lowercase();
    entries.iter().find_map(|(k, v)| {
        let base = k.rsplit(['/', '\\']).next().unwrap_or(k);
        if base.eq_ignore_ascii_case(&target) {
            Some(v.as_slice())
        } else {
            None
        }
    })
}

fn sample_region(rgb: &image::RgbImage, x0: u32, y0: u32, w: u32, h: u32) -> [u8; 3] {
    let (iw, ih) = rgb.dimensions();
    let (mut r, mut g, mut b, mut n) = (0u64, 0u64, 0u64, 0u64);
    for y in (y0..ih.min(y0 + h)).step_by(3) {
        for x in (x0..iw.min(x0 + w)).step_by(3) {
            let p = rgb.get_pixel(x, y);
            r += p[0] as u64;
            g += p[1] as u64;
            b += p[2] as u64;
            n += 1;
        }
    }
    match r.checked_div(n) {
        Some(rv) => [rv as u8, (g / n) as u8, (b / n) as u8],
        None => [42, 42, 63],
    }
}

fn luma(c: [u8; 3]) -> u32 {
    (c[0] as u32 * 299 + c[1] as u32 * 587 + c[2] as u32 * 114) / 1000
}

fn darken(c: [u8; 3], factor: f32) -> [u8; 3] {
    [
        (c[0] as f32 * factor).clamp(0.0, 255.0) as u8,
        (c[1] as f32 * factor).clamp(0.0, 255.0) as u8,
        (c[2] as f32 * factor).clamp(0.0, 255.0) as u8,
    ]
}

fn lighten(c: [u8; 3], amt: f32) -> [u8; 3] {
    [
        (c[0] as f32 + (255.0 - c[0] as f32) * amt).clamp(0.0, 255.0) as u8,
        (c[1] as f32 + (255.0 - c[1] as f32) * amt).clamp(0.0, 255.0) as u8,
        (c[2] as f32 + (255.0 - c[2] as f32) * amt).clamp(0.0, 255.0) as u8,
    ]
}

fn blend(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    [
        (a[0] as f32 * (1.0 - t) + b[0] as f32 * t) as u8,
        (a[1] as f32 * (1.0 - t) + b[1] as f32 * t) as u8,
        (a[2] as f32 * (1.0 - t) + b[2] as f32 * t) as u8,
    ]
}

fn parse_hex_color(s: &str) -> Option<[u8; 3]> {
    let hex = s.trim().trim_start_matches('#');
    let bytes = hex.as_bytes();
    if bytes.len() < 6 || !bytes[..6].iter().all(u8::is_ascii_hexdigit) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b])
}

fn parse_rgb_line(line: &str) -> Option<[u8; 3]> {
    let clean = line.split("//").next()?.trim();
    let mut parts = clean.split([',', ' ', '\t']).filter(|p| !p.is_empty());
    let r: u8 = parts.next()?.parse().ok()?;
    let g: u8 = parts.next()?.parse().ok()?;
    let b: u8 = parts.next()?.parse().ok()?;
    Some([r, g, b])
}

/// Minimal ZIP central-directory reader supporting Store (0) and Deflate (8).
fn read_zip_entries(data: &[u8]) -> Result<HashMap<String, Vec<u8>>, String> {
    const EOCD_SIG: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];
    const CD_SIG: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
    const LFH_SIG: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];

    if data.len() < 22 {
        return Err("Archivo demasiado pequeño para ser .wsz".into());
    }
    let search_start = data.len().saturating_sub(65557);
    let eocd_pos = (search_start..=data.len() - 22)
        .rev()
        .find(|&i| data[i..i + 4] == EOCD_SIG)
        .ok_or_else(|| "No se encontró el directorio ZIP en el .wsz".to_string())?;

    let cd_count = u16::from_le_bytes([data[eocd_pos + 10], data[eocd_pos + 11]]) as usize;
    let cd_offset = u32::from_le_bytes([
        data[eocd_pos + 16],
        data[eocd_pos + 17],
        data[eocd_pos + 18],
        data[eocd_pos + 19],
    ]) as usize;

    let mut out = HashMap::new();
    let mut pos = cd_offset;
    for _ in 0..cd_count {
        if pos.checked_add(46).is_none_or(|end| end > data.len()) || data[pos..pos + 4] != CD_SIG {
            break;
        }
        let method = u16::from_le_bytes([data[pos + 10], data[pos + 11]]);
        let comp_size = u32::from_le_bytes([
            data[pos + 20],
            data[pos + 21],
            data[pos + 22],
            data[pos + 23],
        ]) as usize;
        let name_len = u16::from_le_bytes([data[pos + 28], data[pos + 29]]) as usize;
        let extra_len = u16::from_le_bytes([data[pos + 30], data[pos + 31]]) as usize;
        let comment_len = u16::from_le_bytes([data[pos + 32], data[pos + 33]]) as usize;
        let lfh_offset = u32::from_le_bytes([
            data[pos + 42],
            data[pos + 43],
            data[pos + 44],
            data[pos + 45],
        ]) as usize;

        let Some(name_end) = pos.checked_add(46).and_then(|v| v.checked_add(name_len)) else {
            break;
        };
        if name_end > data.len() {
            break;
        }
        let name = String::from_utf8_lossy(&data[pos + 46..name_end]).into_owned();
        let Some(next_pos) = name_end
            .checked_add(extra_len)
            .and_then(|v| v.checked_add(comment_len))
        else {
            break;
        };
        pos = next_pos;

        // Only decode the files we need, capped at 8 MB each.
        let lower = name.to_ascii_lowercase();
        if !(lower.ends_with("pledit.txt")
            || lower.ends_with("viscolor.txt")
            || lower.ends_with("main.bmp"))
        {
            continue;
        }
        if lfh_offset
            .checked_add(30)
            .is_none_or(|end| end > data.len())
            || data[lfh_offset..lfh_offset + 4] != LFH_SIG
        {
            continue;
        }
        let lfh_name = u16::from_le_bytes([data[lfh_offset + 26], data[lfh_offset + 27]]) as usize;
        let lfh_extra = u16::from_le_bytes([data[lfh_offset + 28], data[lfh_offset + 29]]) as usize;
        let Some(payload_start) = lfh_offset
            .checked_add(30)
            .and_then(|v| v.checked_add(lfh_name))
            .and_then(|v| v.checked_add(lfh_extra))
        else {
            continue;
        };
        let Some(payload_end) = payload_start.checked_add(comp_size) else {
            continue;
        };
        let Some(payload) = data.get(payload_start..payload_end) else {
            continue;
        };
        let content = match method {
            0 => {
                if payload.len() > MAX_WSZ_ENTRY_BYTES {
                    continue;
                }
                payload.to_vec()
            }
            8 => {
                let mut dec = DeflateDecoder::new(payload).take(MAX_WSZ_ENTRY_BYTES as u64);
                let mut buf = Vec::new();
                if dec.read_to_end(&mut buf).is_ok() {
                    buf
                } else {
                    continue;
                }
            }
            _ => continue,
        };
        out.insert(name, content);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_store_zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut cd = Vec::new();
        for (name, content) in files {
            let off = out.len() as u32;
            let nb = name.as_bytes();
            let sz = content.len() as u32;
            out.extend_from_slice(&[0x50, 0x4b, 0x03, 0x04]);
            out.extend_from_slice(&20u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&sz.to_le_bytes());
            out.extend_from_slice(&sz.to_le_bytes());
            out.extend_from_slice(&(nb.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(nb);
            out.extend_from_slice(content);

            cd.extend_from_slice(&[0x50, 0x4b, 0x01, 0x02]);
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&20u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&sz.to_le_bytes());
            cd.extend_from_slice(&sz.to_le_bytes());
            cd.extend_from_slice(&(nb.len() as u16).to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u16.to_le_bytes());
            cd.extend_from_slice(&0u32.to_le_bytes());
            cd.extend_from_slice(&off.to_le_bytes());
            cd.extend_from_slice(nb);
        }
        let cd_off = out.len() as u32;
        let cd_sz = cd.len() as u32;
        out.extend_from_slice(&cd);
        out.extend_from_slice(&[0x50, 0x4b, 0x05, 0x06]);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(files.len() as u16).to_le_bytes());
        out.extend_from_slice(&(files.len() as u16).to_le_bytes());
        out.extend_from_slice(&cd_sz.to_le_bytes());
        out.extend_from_slice(&cd_off.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    #[test]
    fn parses_wsz_pledit_and_viscolor() {
        let pledit =
            b"[Text]\nNormal=#00FF88\nCurrent=#FFCC00\nNormalBG=#101820\nSelectedBG=#203040\n";
        let mut vis = String::new();
        for i in 0..24 {
            vis.push_str(&format!("{},{},{}\n", i * 10, 200 - i * 5, 50));
        }
        let zip = build_store_zip(&[
            ("skin/pledit.txt", pledit),
            ("skin/viscolor.txt", vis.as_bytes()),
        ]);
        let skin = parse_wsz(&zip, "Retro").unwrap();
        assert_eq!(skin.bg, [0x10, 0x18, 0x20]);
        assert_eq!(skin.text, [0x00, 0xff, 0x88]);
        assert_eq!(skin.accent, [0xff, 0xcc, 0x00]);
        assert_eq!(skin.lcd_bg, [0, 200, 50]);
        assert_eq!(skin.vis_peak, [230, 85, 50]);
    }

    #[test]
    fn hex_color_ignores_multibyte_utf8_without_panicking() {
        assert_eq!(parse_hex_color("#ñññ"), None);
        assert_eq!(parse_hex_color("#aéé000"), None);
        assert_eq!(parse_hex_color("#12ABef"), Some([0x12, 0xab, 0xef]));
    }
}
