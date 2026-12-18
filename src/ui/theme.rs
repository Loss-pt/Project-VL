//! Charte graphique Parcora (vert forêt / ambre) en thèmes clair et sombre.

use eframe::egui::{self, Color32, Visuals};

pub const PRIMARY: Color32 = Color32::from_rgb(0x12, 0x68, 0x58);
pub const SECONDARY: Color32 = Color32::from_rgb(0x5F, 0x9A, 0x89);
pub const ACCENT: Color32 = Color32::from_rgb(0xE3, 0xA2, 0x1A);

pub struct Palette { pub bg: Color32, pub surface: Color32, pub surface_alt: Color32, pub text: Color32, pub muted: Color32, pub border: Color32, pub danger: Color32, pub danger_soft: Color32, pub warn_soft: Color32 }

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette { bg: Color32::from_rgb(0x0E, 0x13, 0x1A), surface: Color32::from_rgb(0x18, 0x20, 0x2B), surface_alt: Color32::from_rgb(0x20, 0x2A, 0x37), text: Color32::from_rgb(0xE8, 0xED, 0xF3),
                 muted: Color32::from_rgb(0x9A, 0xA6, 0xB5), border: Color32::from_rgb(0x2B, 0x36, 0x45), danger: Color32::from_rgb(0xFF, 0x8E, 0x82), danger_soft: Color32::from_rgb(0x4A, 0x23, 0x20), warn_soft: Color32::from_rgb(0x4A, 0x37, 0x15) }
    } else {
        Palette { bg: Color32::from_rgb(0xF6, 0xF7, 0xF9), surface: Color32::WHITE, surface_alt: Color32::from_rgb(0xEC, 0xF0, 0xF4), text: Color32::from_rgb(0x1F, 0x2A, 0x37),
                 muted: Color32::from_rgb(0x55, 0x60, 0x70), border: Color32::from_rgb(0xDF, 0xE5, 0xEC), danger: Color32::from_rgb(0xB4, 0x2B, 0x1F), danger_soft: Color32::from_rgb(0xFD, 0xE0, 0xDC), warn_soft: Color32::from_rgb(0xFF, 0xE9, 0xC7) }
    }
}

/// Fond doux de l'élément actif (onglet, filtre) et sa couleur de texte.
pub fn accent_soft(dark: bool) -> Color32 { if dark { Color32::from_rgb(0x16, 0x35, 0x2E) } else { Color32::from_rgb(0xE3, 0xF1, 0xED) } }
pub fn accent_text(dark: bool) -> Color32 { if dark { Color32::from_rgb(0x5F, 0xD3, 0xB8) } else { Color32::from_rgb(0x0F, 0x5C, 0x4E) } }

pub fn apply(ctx: &egui::Context, dark: bool) {
    let p = palette(dark);
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.bg; v.window_fill = p.surface; v.extreme_bg_color = p.surface; v.faint_bg_color = p.surface_alt;
    v.override_text_color = Some(p.text);
    v.window_stroke = egui::Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.bg_fill = p.surface;
    v.widgets.inactive.weak_bg_fill = p.surface_alt; v.widgets.inactive.bg_fill = p.surface_alt;
    v.widgets.hovered.weak_bg_fill = accent_soft(dark); v.widgets.hovered.bg_fill = accent_soft(dark);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, accent_text(dark));
    let r = egui::Rounding::same(9.0);
    v.widgets.noninteractive.rounding = r; v.widgets.inactive.rounding = r; v.widgets.hovered.rounding = r; v.widgets.active.rounding = r; v.widgets.open.rounding = r;
    v.window_rounding = egui::Rounding::same(14.0); v.menu_rounding = egui::Rounding::same(10.0);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    v.widgets.active.weak_bg_fill = accent_soft(dark); v.widgets.active.bg_fill = accent_soft(dark);
    v.selection.bg_fill = PRIMARY; v.selection.stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = if dark { SECONDARY } else { PRIMARY };
    ctx.set_visuals(v);
    ctx.style_mut(|s| { s.spacing.item_spacing = egui::vec2(8.0, 6.0); s.spacing.button_padding = egui::vec2(14.0, 6.0); s.spacing.interact_size.y = 28.0; });
}

#[cfg(windows)]
pub fn load_system_font(ctx: &egui::Context) {
    use egui::{FontData, FontDefinitions, FontFamily};
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert("segoe".into(), FontData::from_owned(bytes));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "segoe".into());
        ctx.set_fonts(fonts);
    }
}
#[cfg(not(windows))]
pub fn load_system_font(_ctx: &egui::Context) {}
