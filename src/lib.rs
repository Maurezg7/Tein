slint::include_modules!();

mod app;
mod art;
mod download;
mod eq;
mod library;
mod lyrics;
mod m3u;
mod meta;
mod net;
mod online;
mod paths;
mod platform;
mod player;
mod store;
mod wsz;

#[cfg(all(test, not(any(target_os = "android", target_os = "ios"))))]
mod input_layout_tests;

pub fn run_desktop() -> Result<(), slint::PlatformError> {
    #[cfg(target_os = "ios")]
    {
        paths::init_ios().map_err(|e| slint::PlatformError::Other(e.to_string()))?;
        platform::init_ios();
    }
    app::run()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("tein"),
    );
    std::panic::set_hook(Box::new(|info| log::error!("panic: {info}")));
    paths::init_android(&app);
    platform::init_bridge();
    slint::android::init(app).expect("Slint Android init");
    if let Err(e) = app::run() {
        log::error!("UI error: {e}");
    }
}
