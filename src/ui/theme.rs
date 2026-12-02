//! Charte graphique Parcora (vert forêt / ambre) en thèmes clair et sombre.

use eframe::egui::{self, Color32, Visuals};

pub const PRIMARY: Color32 = Color32::from_rgb(0x1E, 0x4D, 0x45);
pub const SECONDARY: Color32 = Color32::from_rgb(0x5F, 0x9A, 0x89);
pub const ACCENT: Color32 = Color32::from_rgb(0xE3, 0xA2, 0x1A);

pub struct Palette { pub bg: Color32, pub surface: Color32, pub surface_alt: Color32, pub text: Color32, pub muted: Color32, pub border: Color32, pub danger: Color32, pub danger_soft: Color32, pub warn_soft: Color32 }

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette { bg: Color32::from_rgb(0x14, 0x1A, 0x18), surface: Color32::from_rgb(0x1E, 0x27, 0x24), surface_alt: Color32::from_rgb(0x2A, 0x36, 0x32), text: Color32::from_rgb(0xE6, 0xEE, 0xEA),
                 muted: Color32::from_rgb(0x9D, 0xB0, 0xA8), border: Color32::from_rgb(0x3A, 0x4A, 0x44), danger: Color32::from_rgb(0xE0, 0x64, 0x5A), danger_soft: Color32::from_rgb(0x4A, 0x26, 0x22), warn_soft: Color32::from_rgb(0x4A, 0x3A, 0x12) }
    } else {
        Palette { bg: Color32::from_rgb(0xF2, 0xF5, 0xF3), surface: Color32::WHITE, surface_alt: Color32::from_rgb(0xE4, 0xEB, 0xE8), text: Color32::from_rgb(0x1B, 0x24, 0x20),
                 muted: Color32::from_rgb(0x5E, 0x6B, 0x66), border: Color32::from_rgb(0xCA, 0xD5, 0xD0), danger: Color32::from_rgb(0xC0, 0x46, 0x3A), danger_soft: Color32::from_rgb(0xF6, 0xDA, 0xD6), warn_soft: Color32::from_rgb(0xFB, 0xEB, 0xC8) }
    }
}

pub fn apply(ctx: &egui::Context, dark: bool) {
    let p = palette(dark);
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.bg; v.window_fill = p.surface; v.extreme_bg_color = p.surface; v.faint_bg_color = p.surface_alt;
    v.override_text_color = Some(p.text);
    v.window_stroke = egui::Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, p.border);
    v.widgets.noninteractive.bg_fill = p.surface;
    v.widgets.inactive.weak_bg_fill = p.surface_alt; v.widgets.inactive.bg_fill = p.surface_alt;
    v.widgets.hovered.weak_bg_fill = SECONDARY.gamma_multiply(0.45); v.widgets.hovered.bg_fill = SECONDARY.gamma_multiply(0.45);
    v.widgets.active.weak_bg_fill = SECONDARY; v.widgets.active.bg_fill = SECONDARY;
    v.selection.bg_fill = SECONDARY; v.selection.stroke = egui::Stroke::new(1.0_f32, Color32::WHITE);
    v.hyperlink_color = if dark { SECONDARY } else { PRIMARY };
    ctx.set_visuals(v);
    ctx.style_mut(|s| { s.spacing.item_spacing = egui::vec2(8.0, 6.0); s.spacing.button_padding = egui::vec2(12.0, 5.0); s.spacing.interact_size.y = 24.0; });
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
