//! Headless screenshots of the interface, for reviewing themes and layouts without a device.
//!
//! `TEIN_SHOTS=/tmp/shots cargo test --lib shots -- --ignored --nocapture`
//!
//! - `TEIN_SHOT_VIEWS`: comma list of `lib`, `albums`, `player`, `settings`, `gallery`,
//!   `playernocover`, `search`, `tablet`, `desk`, `deskgallery`, `deskplayer`
//!   (default: `lib,player,desk`).
//! - `TEIN_SHOT_THEMES`: comma list of theme indexes, or `all` (default: a sample).
//! - `TEIN_SHOT_SHEET=1`: also tile every capture of a view into one contact sheet.
//! - `TEIN_SHOT_WSZ`: folder of .wsz skins for the `wsz`, `wszland`, `deskwsz` and
//!   `wszgallery` views, which run once per skin.
//! - `TEIN_SHOT_VIEWS=art`: only the backdrop artworks, each at phone, desktop and gallery
//!   size, tiled into `sheet-art-N.png`. With `TEIN_SHOT_ART_SIZE=1080x1920`, each artwork
//!   alone at that size instead, as `art-NN.png`.
//! - `TEIN_SHOT_SCALE`: device pixel ratio of the app views (default 1).

use crate::{AppWindow, DownloadItem, GroupItem, OnlineItem, Palette, State, TrackItem};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::Rgb8Pixel;
use slint::platform::{Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, Image, Model, ModelRc, PhysicalSize, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::rc::Rc;

// No edition, like ui/app.slint in build.rs: the probe must draw exactly what the app draws.
#[allow(deprecated)]
mod probe {
    slint::slint! {
        import { Scene } from "../ui/art.slint";
        import { Palette } from "../ui/theme.slint";
        import "../ui/fonts/VT323-Regular.ttf";
        import "../ui/fonts/TeinOrbit-ExtraBold.ttf";
        export { Palette }
        export component ArtProbe inherits Window {
            in property <int> theme;
            Scene {
                width: 100%;
                height: 100%;
                t: Palette.themes[root.theme];
            }
        }
    }
}

struct Headless(Rc<MinimalSoftwareWindow>);

impl Platform for Headless {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

/// A gradient "album cover" with a couple of shapes, different for every seed.
fn cover(seed: u32, side: u32) -> Image {
    Image::from_rgba8(cover_pixels(seed, side))
}

fn cover_pixels(seed: u32, side: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    let hues = [
        (255, 94, 98, 61, 33, 120),
        (20, 136, 204, 43, 50, 178),
        (247, 151, 30, 255, 210, 0),
        (0, 180, 140, 0, 60, 90),
        (190, 60, 255, 60, 20, 120),
        (240, 240, 240, 150, 150, 160),
        (230, 30, 60, 20, 10, 30),
        (110, 200, 80, 20, 70, 40),
    ];
    let (r1, g1, b1, r2, g2, b2) = hues[seed as usize % hues.len()];
    let mut buf = SharedPixelBuffer::<Rgba8Pixel>::new(side, side);
    let s = side as f32;
    for (i, p) in buf.make_mut_slice().iter_mut().enumerate() {
        let x = (i as u32 % side) as f32 / s;
        let y = (i as u32 / side) as f32 / s;
        let t = (x * 0.4 + y * 0.6).clamp(0.0, 1.0);
        let mix = |a: u8, b: u8| (a as f32 * (1.0 - t) + b as f32 * t) as u8;
        let (dx, dy) = (x - 0.62, y - 0.4);
        let ring = ((dx * dx + dy * dy).sqrt() - 0.22).abs() < 0.035 + 0.01 * (seed % 3) as f32;
        let band = seed.is_multiple_of(2) && (y - 0.78).abs() < 0.03;
        let light = if ring || band { 70 } else { 0 };
        *p = Rgba8Pixel {
            r: mix(r1, r2).saturating_add(light),
            g: mix(g1, g2).saturating_add(light),
            b: mix(b1, b2).saturating_add(light),
            a: 255,
        };
    }
    buf
}

/// The player backdrop as the app makes it (a 40 px blurred cover, see `art::backdrop`),
/// scaled up smoothly here the way the GPU renderers draw it: the headless software
/// renderer would scale the tiny image in visible blocks.
fn backdrop(seed: u32) -> Image {
    let small = image::RgbaImage::from_raw(40, 40, cover_pixels(seed, 40).as_bytes().to_vec()).unwrap();
    let soft = image::imageops::blur(&small, 2.5);
    let big = image::imageops::resize(&soft, 480, 480, image::imageops::FilterType::Triangle);
    Image::from_rgba8(SharedPixelBuffer::clone_from_slice(big.as_raw(), 480, 480))
}

fn fill(ui: &AppWindow) {
    let st = ui.global::<State>();
    let songs = [
        ("Ciudad de la Furia", "Soda Stereo", "Doble Vida", "4:45"),
        ("Persiana Americana", "Soda Stereo", "Signos", "4:51"),
        ("Bohemian Rhapsody", "Queen", "A Night at the Opera", "5:55"),
        ("Lluvia de Verano", "Los Pájaros", "Neón", "3:18"),
        ("Faro", "Mar Abierto", "Azul Profundo", "2:52"),
        ("Noches de Salta", "Luna Roja", "Cerros Altos", "3:34"),
        ("Electronic Butterflies", "Seb Park", "Audius", "1:57"),
        ("夜に駆ける", "YOASOBI", "THE BOOK", "4:21"),
        ("Giá Như Anh Là Em", "Olise", "SoundCloud", "3:36"),
        ("Olas", "Mar Abierto", "Azul Profundo", "3:46"),
    ];
    let covers: Vec<Image> = (0..8).map(|i| cover(i, 112)).collect();
    let tracks: Vec<TrackItem> = songs
        .iter()
        .enumerate()
        .map(|(i, (t, a, al, d))| TrackItem {
            title: (*t).into(),
            subtitle: format!("{a} · {al}").into(),
            trailing: (*d).into(),
            playing: i == 1,
            art: covers[i % covers.len()].clone(),
            has_art: i != 6,
            selected: false,
        })
        .collect();
    st.set_tracks(model(tracks.clone()));
    st.set_queue(model(tracks));
    st.set_groups(model(
        ["Doble Vida", "Signos", "Neón", "Azul Profundo", "Cerros Altos", "THE BOOK"]
            .iter()
            .enumerate()
            .map(|(i, n)| GroupItem {
                name: (*n).into(),
                info: format!("{} canciones", 3 + i * 2).into(),
                art: covers[(i + 2) % covers.len()].clone(),
                has_art: i != 4,
            })
            .collect(),
    ));
    st.set_library_status("10 canciones · 39 min".into());
    st.set_has_current(true);
    st.set_now_title("Persiana Americana".into());
    st.set_now_artist("Soda Stereo".into());
    st.set_now_album("Signos".into());
    let big = cover(1, 480);
    st.set_now_cover(big);
    st.set_has_cover(true);
    st.set_now_backdrop(backdrop(1));
    st.set_now_tint(slint::Color::from_rgb_u8(20, 70, 110));
    st.set_playing(true);
    st.set_position(97.0);
    st.set_duration(291.0);
    st.set_position_text("1:37".into());
    st.set_remaining_text("-3:14".into());
    st.set_duration_text("4:51".into());
    st.set_marquee_text("Soda Stereo — Persiana Americana (4:51)   ***   ".into());
    st.set_bitrate_text("256".into());
    st.set_khz_text("44".into());
    let spec: Vec<f32> = (0..20)
        .map(|i| (0.85 - i as f32 * 0.03 + 0.18 * ((i * 7 % 5) as f32 / 5.0)).clamp(0.05, 1.0))
        .collect();
    let peaks: Vec<f32> = spec.iter().map(|v| (v + 0.08).min(1.0)).collect();
    st.set_spectrum(model(spec));
    st.set_peaks(model(peaks));
    st.set_osc(model((0..32).map(|i| ((i as f32) * 0.6).sin() * 0.7).collect()));
    st.set_lyrics(model(
        ["Te veo en la calle", "y no sé qué hacer", "persiana americana", "la luz se filtra"]
            .iter()
            .map(|s| slint::SharedString::from(*s))
            .collect(),
    ));
    st.set_lyric_active(2);
    st.set_downloads(model(vec![
        DownloadItem { title: "Persiana Americana".into(), status: "Descargando… 64%".into(), progress: 0.64, state: 1 },
        DownloadItem { title: "Ciudad de la Furia".into(), status: "Listo".into(), progress: 1.0, state: 2 },
        DownloadItem { title: "Video privado".into(), status: "No disponible".into(), progress: 0.0, state: 3 },
    ]));
    st.set_online(model(
        (0..5)
            .map(|i| OnlineItem {
                title: ["Persiana Americana", "Ciudad de la Furia (en vivo)", "Prófugos", "Cuando pase el temblor", "De música ligera"][i].into(),
                subtitle: "Soda Stereo · YouTube".into(),
                state: [0, 2, 3, 0, 4][i],
                art: covers[i].clone(),
                has_art: true,
                soundcloud: false,
            })
            .collect(),
    ));
    st.set_online_query("soda stereo".into());
    st.set_online_status("5 resultados".into());
    st.set_eq_presets(model(
        crate::eq::PRESETS.iter().map(|p| slint::SharedString::from(p.0)).collect(),
    ));
    st.set_eq(model(vec![3.0, 4.0, 2.0, 0.0, -1.0, -2.0, 0.0, 2.0, 3.0, 4.0]));
    st.set_download_dir("Música/Tein".into());
    // Imported skins: the ones in TEIN_SHOT_WSZ, else two names without bitmaps.
    let skins = wsz_files();
    if skins.is_empty() {
        st.set_wsz_skins(model(vec!["base-2.91".into(), "Bento".into()]));
    } else {
        st.set_wsz_skins(model(
            skins
                .iter()
                .map(|p| p.file_stem().unwrap().to_string_lossy().as_ref().into())
                .collect(),
        ));
        st.set_wsz_previews(model(
            skins
                .iter()
                .map(|p| {
                    crate::wsz::preview(p)
                        .map(|i| {
                            Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(i.as_raw(), i.width(), i.height()))
                        })
                        .unwrap_or_default()
                })
                .collect(),
        ));
    }
    let weak = ui.as_weak();
    st.on_gallery_layout(move |cols| {
        if let Some(ui) = weak.upgrade() {
            crate::app::gallery_for_shots(&ui, cols);
        }
    });
    let weak = ui.as_weak();
    st.on_gallery_filter(move |family| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<State>().set_gallery_family(family);
        }
    });
}

/// .wsz skins in the folder named by TEIN_SHOT_WSZ.
fn wsz_files() -> Vec<std::path::PathBuf> {
    let Ok(dir) = std::env::var("TEIN_SHOT_WSZ") else {
        return vec![];
    };
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "wsz")).collect())
        .unwrap_or_default();
    files.sort();
    files
}

/// Renders the window at `w`x`h` logical pixels once animations have settled.
fn grab(window: &MinimalSoftwareWindow, scale: f32, w: u32, h: u32, settle: u32) -> image::RgbImage {
    let (pw, ph) = ((w as f32 * scale) as u32, (h as f32 * scale) as u32);
    window.set_size(PhysicalSize::new(pw, ph));
    // Let fade-ins and sliding panels finish.
    for _ in 0..settle {
        slint::platform::update_timers_and_animations();
        std::thread::sleep(std::time::Duration::from_millis(70));
    }
    slint::platform::update_timers_and_animations();
    let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(pw, ph);
    window.request_redraw();
    window.draw_if_needed(|r| {
        r.render(buf.make_mut_slice(), pw as usize);
    });
    image::RgbImage::from_raw(pw, ph, buf.as_bytes().to_vec()).expect("frame")
}

struct Shooter {
    window: Rc<MinimalSoftwareWindow>,
    ui: AppWindow,
    scale: f32,
}

impl Shooter {
    fn shot(&self, w: u32, h: u32) -> image::RgbImage {
        grab(&self.window, self.scale, w, h, 6)
    }
}

fn shrink(f: &image::RgbImage, k: f32) -> image::RgbImage {
    let (w, h) = f.dimensions();
    image::imageops::resize(f, (w as f32 * k) as u32, (h as f32 * k) as u32, image::imageops::FilterType::Triangle)
}

/// Every artwork at phone, desktop and gallery size, 12 themes per sheet.
fn art_sheets(dir: &std::path::Path, window: &MinimalSoftwareWindow, themes: Option<Vec<i32>>) {
    let probe = probe::ArtProbe::new().unwrap();
    probe.show().unwrap();
    let count = probe.global::<probe::Palette>().get_themes().row_count() as i32;
    let themes = themes.unwrap_or_else(|| (0..count).collect());
    let size = std::env::var("TEIN_SHOT_ART_SIZE").ok().and_then(|v| {
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    });
    if let Some((w, h)) = size {
        for &t in &themes {
            probe.set_theme(t);
            grab(window, 1.0, w, h, 0).save(dir.join(format!("art-{t:02}.png"))).unwrap();
        }
        return;
    }
    let mut tiles = vec![];
    for &t in &themes {
        probe.set_theme(t);
        let phone = shrink(&grab(window, 1.0, 400, 820, 0), 0.5);
        let desk = shrink(&grab(window, 1.0, 1200, 760, 0), 0.5);
        let thumb = grab(window, 1.0, 176, 104, 0);
        let mut tile = image::RgbImage::from_pixel(200 + 8 + 600, 410, image::Rgb([24, 24, 28]));
        image::imageops::overlay(&mut tile, &phone, 0, 0);
        image::imageops::overlay(&mut tile, &desk, 208, 0);
        image::imageops::overlay(&mut tile, &thumb, 208, 410 - 104);
        tiles.push(tile);
    }
    for (n, chunk) in tiles.chunks(12).enumerate() {
        sheet(chunk, 3).save(dir.join(format!("sheet-art-{n}.png"))).unwrap();
    }
}

fn sheet(frames: &[image::RgbImage], cols: u32) -> image::RgbImage {
    let (fw, fh) = frames[0].dimensions();
    let gap = 8;
    let rows = (frames.len() as u32).div_ceil(cols);
    let mut out = image::RgbImage::from_pixel(
        cols * (fw + gap) + gap,
        rows * (fh + gap) + gap,
        image::Rgb([24, 24, 28]),
    );
    for (i, f) in frames.iter().enumerate() {
        let (c, r) = (i as u32 % cols, i as u32 / cols);
        image::imageops::overlay(&mut out, f, (gap + c * (fw + gap)) as i64, (gap + r * (fh + gap)) as i64);
    }
    out
}

#[test]
#[ignore = "writes screenshots; run on demand"]
fn shots() {
    let Ok(dir) = std::env::var("TEIN_SHOTS") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Headless(window.clone()))).unwrap();
    let pick = |count: i32| -> Option<Vec<i32>> {
        match std::env::var("TEIN_SHOT_THEMES").as_deref() {
            Ok("all") => Some((0..count).collect()),
            Ok(list) => Some(list.split(',').filter_map(|s| s.trim().parse().ok()).collect()),
            Err(_) => None,
        }
    };
    // One component per process: the headless platform has a single window.
    if std::env::var("TEIN_SHOT_VIEWS").as_deref() == Ok("art") {
        let list = std::env::var("TEIN_SHOT_THEMES").ok().filter(|v| v != "all");
        art_sheets(&dir, &window, list.map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect()));
        return;
    }
    let ui = AppWindow::new().unwrap();
    ui.show().unwrap();
    let scale: f32 = std::env::var("TEIN_SHOT_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    window.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
    fill(&ui);
    let count = ui.global::<Palette>().get_themes().row_count() as i32;
    let themes = pick(count).unwrap_or_else(|| vec![0, 6, 12, 30, 37, 41]);
    let views = std::env::var("TEIN_SHOT_VIEWS").unwrap_or_else(|_| "lib,player,desk".into());
    let want_sheet = std::env::var("TEIN_SHOT_SHEET").is_ok();
    let shooter = Shooter { window, ui, scale };
    let ui = &shooter.ui;
    let st = ui.global::<State>();
    for view in views.split(',') {
        let mut frames = vec![];
        // Views named *wsz* run once per skin of TEIN_SHOT_WSZ, the others once per theme.
        let runs: Vec<(String, i32, Option<crate::wsz::WszSkin>)> = if view.contains("wsz") {
            wsz_files()
                .iter()
                .map(|p| {
                    let skin = crate::wsz::load_skin(p).unwrap();
                    (skin.name.clone(), 0, Some(skin))
                })
                .collect()
        } else {
            themes.iter().map(|&t| (format!("{t:02}"), t, None)).collect()
        };
        for (label, t, skin) in runs {
            ui.global::<Palette>().set_theme(t);
            crate::app::apply_wsz_for_shots(ui, skin.as_ref());
            ui.set_player_open(false);
            st.set_has_cover(true);
            st.set_lib_view(0);
            st.set_gallery_family(-1);
            let (w, h) = match view {
                "lib" => {
                    ui.set_current_tab(0);
                    (400, 820)
                }
                "albums" => {
                    ui.set_current_tab(0);
                    st.set_lib_view(2);
                    (400, 820)
                }
                "search" => {
                    ui.set_current_tab(1);
                    (400, 820)
                }
                "settings" => {
                    ui.set_current_tab(4);
                    (400, 820)
                }
                "gallery" => {
                    ui.set_current_tab(5);
                    (400, 820)
                }
                "player" => {
                    ui.set_player_open(true);
                    (400, 820)
                }
                "playernocover" => {
                    st.set_has_cover(false);
                    ui.set_player_open(true);
                    (400, 820)
                }
                "desk" => {
                    ui.set_current_tab(0);
                    (1200, 760)
                }
                "tablet" => {
                    ui.set_current_tab(5);
                    (720, 1000)
                }
                "deskgallery" => {
                    ui.set_current_tab(5);
                    (1200, 760)
                }
                "deskplayer" => {
                    ui.set_player_open(true);
                    (1200, 760)
                }
                "wsz" => {
                    ui.set_player_open(true);
                    (400, 820)
                }
                "wszland" => {
                    ui.set_player_open(true);
                    (820, 400)
                }
                "deskwsz" => {
                    ui.set_current_tab(0);
                    (1200, 760)
                }
                "wszgallery" => {
                    ui.set_current_tab(5);
                    st.set_gallery_family(ui.global::<Palette>().get_families().row_count() as i32 - 1);
                    crate::app::gallery_for_shots(ui, 2);
                    (400, 820)
                }
                other => panic!("unknown view {other}"),
            };
            let frame = shooter.shot(w, h);
            frame.save(dir.join(format!("{view}-{label}.png"))).unwrap();
            frames.push(frame);
        }
        if want_sheet && !frames.is_empty() {
            let small: Vec<_> = frames
                .iter()
                .map(|f| {
                    let (fw, fh) = f.dimensions();
                    let k = if fw > 600 { 0.4 } else { 0.5 };
                    image::imageops::resize(f, (fw as f32 * k) as u32, (fh as f32 * k) as u32, image::imageops::FilterType::Triangle)
                })
                .collect();
            let cols = if small[0].width() > 300 { 4 } else { 8 };
            sheet(&small, cols).save(dir.join(format!("sheet-{view}.png"))).unwrap();
        }
    }
}
