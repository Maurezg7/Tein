//! Winamp `.wsz` skin archive reader: colours from `pledit.txt`, `viscolor.txt` and
//! `main.bmp`, plus the bitmaps that draw the classic main window.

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
    pub sprites: Sprites,
}

/// Bitmaps of the classic main window, decoded to RGBA. A missing one stays `None`.
#[derive(Clone, Debug, Default)]
pub struct Sprites {
    pub main: Option<image::RgbaImage>,
    pub cbuttons: Option<image::RgbaImage>,
    pub numbers: Option<image::RgbaImage>,
    /// `numbers` came from `nums_ex.bmp`, which has its own minus sign.
    pub nums_ex: bool,
    pub text: Option<image::RgbaImage>,
    pub posbar: Option<image::RgbaImage>,
    pub volume: Option<image::RgbaImage>,
    pub balance: Option<image::RgbaImage>,
    pub shufrep: Option<image::RgbaImage>,
    pub monoster: Option<image::RgbaImage>,
    pub playpaus: Option<image::RgbaImage>,
    pub titlebar: Option<image::RgbaImage>,
}

impl Sprites {
    /// The main window can be drawn from these bitmaps; the optional ones only hide their part.
    pub fn complete(&self) -> bool {
        self.main.is_some()
            && self.cbuttons.is_some()
            && self.numbers.is_some()
            && self.text.is_some()
            && self.posbar.is_some()
    }
}

/// Files read from an archive: the colour tables and the bitmaps of the main window.
const SKIN_FILES: [&str; 14] = [
    "pledit.txt",
    "viscolor.txt",
    "main.bmp",
    "cbuttons.bmp",
    "numbers.bmp",
    "nums_ex.bmp",
    "text.bmp",
    "posbar.bmp",
    "volume.bmp",
    "balance.bmp",
    "shufrep.bmp",
    "monoster.bmp",
    "playpaus.bmp",
    "titlebar.bmp",
];

/// Skin bitmaps are a few hundred pixels wide; anything larger is not a skin.
const MAX_BITMAP_SIDE: u32 = 2048;

fn decode_bitmap(bytes: &[u8]) -> Option<image::RgbaImage> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_BITMAP_SIDE);
    limits.max_image_height = Some(MAX_BITMAP_SIDE);
    reader.limits(limits);
    Some(reader.decode().ok()?.into_rgba8())
}

/// The skin's main window (`main.bmp`), for the gallery.
pub fn preview(path: &Path) -> Option<image::RgbaImage> {
    if std::fs::metadata(path).ok()?.len() > MAX_WSZ_FILE_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let entries = read_zip_entries(&bytes, &["main.bmp"]).ok()?;
    let main = decode_bitmap(find_entry(&entries, "main.bmp")?)?;
    let (w, h) = main.dimensions();
    Some(image::imageops::crop_imm(&main, 0, 0, w.min(275), h.min(116)).to_image())
}

/// Cell of a character in `text.bmp` (row, column of 5×6 glyphs), as Winamp lays it out.
fn glyph(c: char) -> (u32, u32) {
    let c = match c.to_lowercase().next().unwrap_or(' ') {
        'á' | 'à' | 'â' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        '—' | '–' => '-',
        '<' | '{' => '[',
        '>' | '}' => ']',
        other => other,
    };
    match c {
        'a'..='z' => (0, c as u32 - 'a' as u32),
        '"' => (0, 26),
        '@' => (0, 27),
        '0'..='9' => (1, c as u32 - '0' as u32),
        '…' => (1, 10),
        '.' => (1, 11),
        ':' => (1, 12),
        '(' => (1, 13),
        ')' => (1, 14),
        '-' => (1, 15),
        '\'' => (1, 16),
        '!' => (1, 17),
        '_' => (1, 18),
        '+' => (1, 19),
        '\\' => (1, 20),
        '/' => (1, 21),
        '[' => (1, 22),
        ']' => (1, 23),
        '^' => (1, 24),
        '&' => (1, 25),
        '%' => (1, 26),
        ',' => (1, 27),
        '=' => (1, 28),
        '$' => (1, 29),
        '#' => (1, 30),
        'å' => (2, 0),
        'ö' => (2, 1),
        'ä' => (2, 2),
        '?' => (2, 3),
        '*' => (2, 4),
        _ => (0, 30),
    }
}

/// Draws `text` with the skin font of `text.bmp` into a strip `width` pixels wide,
/// padded with spaces like the Winamp display.
pub fn render_text(font: &image::RgbaImage, text: &str, width: u32) -> image::RgbaImage {
    let mut out = image::RgbaImage::new(width.max(1), 6);
    let mut chars = text.chars();
    for slot in 0..width.div_ceil(5) {
        let (row, col) = glyph(chars.next().unwrap_or(' '));
        for y in 0..6 {
            for x in 0..5 {
                let (sx, sy, dx) = (col * 5 + x, row * 6 + y, slot * 5 + x);
                if dx < width && sx < font.width() && sy < font.height() {
                    out.put_pixel(dx, y, *font.get_pixel(sx, sy));
                }
            }
        }
    }
    out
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
    let entries = read_zip_entries(bytes, &SKIN_FILES)?;
    if entries.is_empty() {
        return Err("El archivo .wsz está vacío o no es un ZIP válido".into());
    }
    let bitmap = |file: &str| find_entry(&entries, file).and_then(decode_bitmap);
    let mut sprites = Sprites {
        main: bitmap("main.bmp"),
        cbuttons: bitmap("cbuttons.bmp"),
        text: bitmap("text.bmp"),
        posbar: bitmap("posbar.bmp"),
        volume: bitmap("volume.bmp"),
        shufrep: bitmap("shufrep.bmp"),
        monoster: bitmap("monoster.bmp"),
        playpaus: bitmap("playpaus.bmp"),
        titlebar: bitmap("titlebar.bmp"),
        ..Sprites::default()
    };
    // Winamp 2.9 prefers nums_ex.bmp, and draws the balance with volume.bmp when a skin
    // has no balance.bmp.
    match bitmap("nums_ex.bmp") {
        Some(ex) => {
            sprites.numbers = Some(ex);
            sprites.nums_ex = true;
        }
        None => sprites.numbers = bitmap("numbers.bmp"),
    }
    sprites.balance = bitmap("balance.bmp").or_else(|| sprites.volume.clone());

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
    if let Some(main) = &sprites.main {
        let rgb = image::DynamicImage::ImageRgba8(main.clone()).into_rgb8();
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

    // 2) Override playlist/text/accent from pledit.txt if present.
    let mut playlist_text = None;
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
                            playlist_text = Some(c);
                        }
                        "current" => accent = c,
                        // SelectedBG only marks playlist rows: button faces keep the
                        // colours of the bitmaps.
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

    // The LCD writes in the playlist colour, which skins choose to read on a dark
    // background; the bottom of the spectrum (the fallback) is often black.
    if let Some(c) = playlist_text {
        lcd_text = c;
    }
    if luma(lcd_text).abs_diff(luma(lcd_bg)) < 90 {
        lcd_text = if luma(lcd_bg) > 128 {
            [16, 16, 16]
        } else {
            [vis_low, vis_mid, vis_top, text, [0, 240, 0]]
                .into_iter()
                .find(|&c| luma(c) >= luma(lcd_bg) + 90)
                .unwrap_or([0, 240, 0])
        };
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
        sprites,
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

/// Minimal ZIP central-directory reader supporting Store (0) and Deflate (8). Only the
/// entries named in `wanted` (in any folder, any letter case) are decoded.
fn read_zip_entries(data: &[u8], wanted: &[&str]) -> Result<HashMap<String, Vec<u8>>, String> {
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
        let base = name.rsplit(['/', '\\']).next().unwrap_or(&name);
        if !wanted.iter().any(|w| base.eq_ignore_ascii_case(w)) {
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

    fn bmp(w: u32, h: u32, color: [u8; 3]) -> Vec<u8> {
        let img = image::RgbImage::from_pixel(w, h, image::Rgb(color));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Bmp).unwrap();
        out.into_inner()
    }

    #[test]
    fn decodes_main_window_bitmaps_with_winamp_fallbacks() {
        let main = bmp(275, 116, [40, 40, 60]);
        let small = bmp(160, 40, [200, 10, 10]);
        let volume = bmp(68, 433, [10, 200, 10]);
        let zip = build_store_zip(&[
            ("Skin/MAIN.BMP", &main),
            ("Skin/cbuttons.bmp", &small),
            ("Skin/nums_ex.bmp", &small),
            ("Skin/numbers.bmp", &bmp(99, 13, [1, 2, 3])),
            ("Skin/Text.bmp", &small),
            ("Skin/posbar.bmp", &small),
            ("Skin/volume.bmp", &volume),
        ]);
        let skin = parse_wsz(&zip, "Prueba").unwrap();
        let sprites = &skin.sprites;
        assert!(sprites.complete());
        assert!(sprites.nums_ex);
        assert_eq!(sprites.numbers.as_ref().unwrap().width(), 160);
        // No balance.bmp: Winamp draws the balance with volume.bmp.
        assert_eq!(sprites.balance.as_ref().unwrap().dimensions(), (68, 433));
        assert!(sprites.titlebar.is_none());
        assert_eq!(skin.surface, [40, 40, 60]);
    }

    #[test]
    fn lcd_text_stays_readable_on_the_lcd() {
        // XMMS-Turquoise style: the bottom spectrum colour is as black as the LCD.
        let mut vis = String::new();
        for i in 0..24 {
            vis.push_str(if i == 2 { "10,164,151\n" } else { "0,0,0\n" });
        }
        let zip = build_store_zip(&[("viscolor.txt", vis.as_bytes())]);
        let skin = parse_wsz(&zip, "Oscura").unwrap();
        assert!(luma(skin.lcd_text) >= luma(skin.lcd_bg) + 90);
        // With a playlist colour the LCD uses it, like the playlist text.
        let zip = build_store_zip(&[
            ("viscolor.txt", vis.as_bytes()),
            ("pledit.txt", b"[Text]\nNormal=#20FFF4\n"),
        ]);
        assert_eq!(parse_wsz(&zip, "Turquesa").unwrap().lcd_text, [0x20, 0xff, 0xf4]);
    }

    #[test]
    fn skins_without_bitmaps_keep_the_vector_deck() {
        let zip = build_store_zip(&[("pledit.txt", b"[Text]\nNormal=#00FF00\n")]);
        let skin = parse_wsz(&zip, "Solo colores").unwrap();
        assert!(!skin.sprites.complete());
    }

    #[test]
    fn oversized_bitmaps_are_rejected() {
        assert!(decode_bitmap(&bmp(4000, 2, [0, 0, 0])).is_none());
        assert!(decode_bitmap(&bmp(8, 8, [0, 0, 0])).is_some());
    }

    #[test]
    fn text_uses_the_winamp_font_layout() {
        assert_eq!(glyph('A'), (0, 0));
        assert_eq!(glyph('z'), (0, 25));
        assert_eq!(glyph('7'), (1, 7));
        assert_eq!(glyph(':'), (1, 12));
        assert_eq!(glyph('ñ'), glyph('n'));
        assert_eq!(glyph('É'), glyph('e'));
        assert_eq!(glyph('—'), glyph('-'));
        assert_eq!(glyph('Ö'), (2, 1));
        assert_eq!(glyph('漢'), (0, 30));
        // Glyph "B" (row 0, column 1) lands in the first slot of the strip.
        let mut font = image::RgbaImage::new(155, 18);
        font.put_pixel(5, 0, image::Rgba([9, 9, 9, 255]));
        let strip = render_text(&font, "b", 12);
        assert_eq!(strip.dimensions(), (12, 6));
        assert_eq!(strip.get_pixel(0, 0).0, [9, 9, 9, 255]);
    }

    #[test]
    fn hex_color_ignores_multibyte_utf8_without_panicking() {
        assert_eq!(parse_hex_color("#ñññ"), None);
        assert_eq!(parse_hex_color("#aéé000"), None);
        assert_eq!(parse_hex_color("#12ABef"), Some([0x12, 0xab, 0xef]));
    }
}
