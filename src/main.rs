#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use parcora::ui::ParcoraApp;

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/parcora.png")).ok();
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([1250.0, 780.0]).with_min_inner_size([900.0, 560.0]).with_title(format!("Parcora - v{}", parcora::VERSION));
    if let Some(i) = icon { viewport = viewport.with_icon(i); }
    eframe::run_native("Parcora", eframe::NativeOptions { viewport, ..Default::default() }, Box::new(|cc| Ok(Box::new(ParcoraApp::new(cc)))))
}
