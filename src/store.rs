use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const FAVORITES: &str = "Favoritas";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Playlist {
    pub name: String,
    pub paths: Vec<String>,
}

fn default_one() -> f32 {
    1.0
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: u8,
    #[serde(default = "default_one")]
    pub speed: f32,
    #[serde(default)]
    pub balance: f32,
    #[serde(default)]
    pub crossfade: u8,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            volume: 1.0,
            shuffle: false,
            repeat: 0,
            speed: 1.0,
            balance: 0.0,
            crossfade: 0,
        }
    }
}

/// Choices made in the settings page.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Prefs {
    #[serde(default)]
    pub theme: i32,
    #[serde(default)]
    pub download_dir: Option<String>,
    /// Stored as Vec for forward/backward compatibility between 5-band and 10-band EQ.
    #[serde(default)]
    pub eq: Vec<f32>,
    #[serde(default)]
    pub preamp: f32,
    #[serde(default)]
    pub sort_mode: i32,
    #[serde(default)]
    pub wsz_skin: Option<String>,
    #[serde(default)]
    pub vis_mode: i32,
    #[serde(default)]
    pub time_remaining: bool,
    #[serde(default)]
    pub windowshade: bool,
}

impl Prefs {
    pub fn eq_bands(&self) -> [f32; crate::eq::BANDS] {
        let mut out = [0.0; crate::eq::BANDS];
        if self.eq.len() == crate::eq::BANDS {
            out.copy_from_slice(&self.eq);
        } else if self.eq.len() == 5 {
            // Migrate old 5-band (60, 230, 910, 3600, 12000 Hz) to 10-band.
            out[0] = self.eq[0];
            out[1] = (self.eq[0] + self.eq[1]) * 0.5;
            out[2] = self.eq[1];
            out[3] = (self.eq[1] + self.eq[2]) * 0.5;
            out[4] = self.eq[2];
            out[5] = self.eq[3];
            out[6] = (self.eq[3] + self.eq[4]) * 0.5;
            out[7] = self.eq[4];
            out[8] = self.eq[4];
            out[9] = self.eq[4];
        }
        out
    }
}

pub fn load_prefs() -> Prefs {
    load("prefs.json").unwrap_or_default()
}

pub fn save_prefs(p: &Prefs) {
    save("prefs.json", p);
}

fn file(name: &str) -> PathBuf {
    crate::paths::get().data_dir.join(name)
}

fn load<T: for<'de> Deserialize<'de>>(name: &str) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(file(name)).ok()?).ok()
}

fn save<T: Serialize>(name: &str, value: &T) {
    if let Ok(s) = serde_json::to_string_pretty(value) {
        let tmp = file(&format!("{name}.tmp"));
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(tmp, file(name));
        }
    }
}

pub fn load_playlists() -> Vec<Playlist> {
    let mut lists: Vec<Playlist> = load("playlists.json").unwrap_or_default();
    if !lists.iter().any(|p| p.name == FAVORITES) {
        lists.insert(
            0,
            Playlist {
                name: FAVORITES.into(),
                paths: vec![],
            },
        );
    }
    lists
}

pub fn save_playlists(lists: &[Playlist]) {
    save("playlists.json", &lists);
}

pub fn load_settings() -> Settings {
    load("settings.json").unwrap_or_default()
}

pub fn save_settings(s: &Settings) {
    save("settings.json", s);
}
