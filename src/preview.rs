//! Aperçu des pièces jointes : rendu des pages d'un PDF en images (bibliothèque Rust pure, sans dépendance externe).

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Pdf, Image, Other }

pub fn kind_of(path: &str) -> Kind {
    match Path::new(path).extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("pdf") => Kind::Pdf,
        Some("png" | "jpg" | "jpeg") => Kind::Image,
        _ => Kind::Other,
    }
}

pub fn page_count(data: &[u8]) -> Result<usize, String> {
    let pdf = Pdf::new(data.to_vec()).map_err(|e| format!("PDF illisible : {e:?}"))?;
    Ok(pdf.pages().len())
}

/// Rend la page `index` (à partir de 0) en PNG ; `scale` = 2.0 donne une image nette à l'écran.
pub fn render_page(data: &[u8], index: usize, scale: f32) -> Result<Vec<u8>, String> {
    let pdf = Pdf::new(data.to_vec()).map_err(|e| format!("PDF illisible : {e:?}"))?;
    let pages = pdf.pages();
    let page = pages.get(index).ok_or("Page introuvable.")?;
    let cache = RenderCache::new();
    let pix = render(page, &cache, &InterpreterSettings::default(), &RenderSettings::default(),
        &PixmapSettings { x_scale: scale, y_scale: scale, bg_color: WHITE });
    pix.into_png().map_err(|e| format!("Rendu impossible : {e:?}"))
}
