#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod compat;
mod config;
mod hw;
mod launcher;
mod logging;
mod paths;
mod server;
mod theme;
mod win32;

fn main() -> eframe::Result<()> {
    // Panic hook writes a crash report next to the logs.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let path = paths::logs_dir().join(format!(
            "crash-{}.txt",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0)
        ));
        let _ = std::fs::write(&path, format!("FerroBridge crash report\n{info}\n"));
        default_hook(info);
    }));

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([1000.0, 640.0])
            .with_title("FerroBridge - Ferrite compatibility & performance platform")
            .with_app_id("FerroBridge"),
        ..Default::default()
    };
    eframe::run_native(
        "FerroBridge",
        options,
        Box::new(|cc| Ok(Box::new(app::FerroBridgeApp::new(cc)))),
    )
}
