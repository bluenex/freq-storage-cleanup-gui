#[cfg(target_os = "macos")]
mod app;
#[cfg(target_os = "macos")]
mod worker;

#[cfg(target_os = "macos")]
use freq_storage_cleanup::{clean, listing, rules, scan, snapshots};

#[cfg(target_os = "macos")]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Storage Cleanup")
            .with_inner_size([820.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "freq-storage-cleanup",
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("The GUI is macOS-only. Run ./cli instead.");
    std::process::exit(1);
}
