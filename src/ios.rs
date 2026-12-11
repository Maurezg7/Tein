use super::{ACTION_FILE, ACTION_FOLDER, ACTION_IMAGE};
use std::collections::VecDeque;
use std::ffi::{CStr, CString, c_char, c_int};
use std::sync::Mutex;

unsafe extern "C" {
    fn tein_ios_init();
    fn tein_ios_pick(kind: c_int) -> bool;
    fn tein_ios_media(
        title: *const c_char,
        artist: *const c_char,
        playing: bool,
        pos: i64,
        dur: i64,
    );
}

static ACTIONS: Mutex<VecDeque<i64>> = Mutex::new(VecDeque::new());
static PICKED: Mutex<Option<(c_int, String)>> = Mutex::new(None);

#[unsafe(no_mangle)]
extern "C" fn tein_command(action: i64) {
    let mut actions = ACTIONS.lock().unwrap_or_else(|e| e.into_inner());
    if actions.len() < 64 {
        actions.push_back(action);
    }
}

#[unsafe(no_mangle)]
extern "C" fn tein_selected(kind: c_int, path: *const c_char) {
    // UIKit's file-system representation is borrowed for this callback only.
    let path = if path.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(path) }
            .to_str()
            .unwrap_or_default()
            .to_owned()
    };
    *PICKED.lock().unwrap_or_else(|e| e.into_inner()) = Some((kind, path));
    let mut q = ACTIONS.lock().unwrap_or_else(|e| e.into_inner());
    q.retain(|a| {
        ![
            i64::from(ACTION_FOLDER),
            i64::from(ACTION_IMAGE),
            i64::from(ACTION_FILE),
        ]
        .contains(a)
    });
    let action = match kind {
        1 => ACTION_IMAGE,
        2 => ACTION_FILE,
        _ => ACTION_FOLDER,
    };
    q.push_front(i64::from(action));
}

pub fn init_ios() {
    unsafe { tein_ios_init() }
}
pub fn pick_folder() -> bool {
    unsafe { tein_ios_pick(0) }
}
pub fn pick_image() -> bool {
    unsafe { tein_ios_pick(1) }
}
pub fn pick_file() -> bool {
    unsafe { tein_ios_pick(2) }
}
pub fn take_file() -> String {
    let mut picked = PICKED.lock().unwrap_or_else(|e| e.into_inner());
    picked
        .take_if(|(kind, _)| *kind == 2)
        .map(|(_, p)| p)
        .unwrap_or_default()
}
pub fn poll_action() -> Option<i64> {
    ACTIONS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .pop_front()
}
pub fn take_picked(image: bool) -> String {
    let want: c_int = if image { 1 } else { 0 };
    let mut picked = PICKED.lock().unwrap_or_else(|e| e.into_inner());
    picked
        .take_if(|(kind, _)| *kind == want)
        .map(|(_, p)| p)
        .unwrap_or_default()
}
pub fn now_playing(title: &str, artist: &str, playing: bool, pos: i64, dur: i64) {
    let title = CString::new(title.replace('\0', "")).unwrap_or_default();
    let artist = CString::new(artist.replace('\0', "")).unwrap_or_default();
    unsafe { tein_ios_media(title.as_ptr(), artist.as_ptr(), playing, pos, dur) }
}
