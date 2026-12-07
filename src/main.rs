#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use parcora::ui::ParcoraApp;

fn main() -> eframe::Result<()> {
    // Mode « rappels » : lancé par Windows (tâche planifiée / ouverture de session), sans fenêtre.
    if std::env::args().any(|a| a == "--rappels") {
        let _ = parcora::reminders::run_headless(&parcora::db::SpaceStore::default_folder());
        return Ok(());
    }
    // Mode « navigateur Transport Manager » : fenêtre de navigateur lancée par l'application (voir tm_browser).
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == parcora::tm_browser::FLAG) {
        if let Some(dir) = args.get(i + 1) { parcora::tm_browser::run(std::path::Path::new(dir)); }
        return Ok(());
    }
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/parcora.png")).ok();
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([1250.0, 780.0]).with_min_inner_size([900.0, 560.0]).with_title(format!("Parcora - v{}", parcora::VERSION));
    if let Some(i) = icon { viewport = viewport.with_icon(i); }
    eframe::run_native("Parcora", eframe::NativeOptions { viewport, ..Default::default() }, Box::new(|cc| Ok(Box::new(ParcoraApp::new(cc)))))
}
