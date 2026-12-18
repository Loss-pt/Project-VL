//! Éléments graphiques et animations : dégradés, icônes dessinées, pastilles de navigation, compteurs.

use super::{ease, lerp_color, theme};
use eframe::egui::{self, epaint::Vertex, Color32, FontId, Mesh, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

/// Contour d'un rectangle arrondi (sens horaire).
fn rounded_points(rect: Rect, r: f32) -> Vec<Pos2> {
    let r = r.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let mut pts = Vec::new();
    let corners = [(rect.right() - r, rect.top() + r, -90.0_f32), (rect.right() - r, rect.bottom() - r, 0.0), (rect.left() + r, rect.bottom() - r, 90.0), (rect.left() + r, rect.top() + r, 180.0)];
    for (cx, cy, start) in corners {
        for i in 0..=10 {
            let a = (start + 90.0 * i as f32 / 10.0).to_radians();
            pts.push(Pos2::new(cx + r * a.cos(), cy + r * a.sin()));
        }
    }
    pts
}

/// Rectangle arrondi rempli d'un dégradé en diagonale (haut gauche → bas droite).
pub fn gradient_rounded(painter: &Painter, rect: Rect, radius: f32, c0: Color32, c1: Color32, opacity: f32) {
    let pts = rounded_points(rect, radius);
    let mut mesh = Mesh::default();
    let color_at = |p: Pos2| {
        let t = (((p.x - rect.left()) / rect.width() + (p.y - rect.top()) / rect.height()) / 2.0).clamp(0.0, 1.0);
        lerp_color(c0, c1, t).gamma_multiply(opacity)
    };
    mesh.vertices.push(Vertex { pos: rect.center(), uv: egui::epaint::WHITE_UV, color: color_at(rect.center()) });
    for p in &pts { mesh.vertices.push(Vertex { pos: *p, uv: egui::epaint::WHITE_UV, color: color_at(*p) }); }
    let n = pts.len() as u32;
    for i in 0..n { mesh.indices.extend_from_slice(&[0, 1 + i, 1 + (i + 1) % n]); }
    painter.add(Shape::mesh(mesh));
    // fin liseré pour adoucir le bord du maillage
    painter.add(Shape::closed_line(pts, Stroke::new(1.0_f32, lerp_color(c0, c1, 0.5).gamma_multiply(opacity))));
}

/// Voiture stylisée dans `r`.
pub fn paint_car(p: &Painter, r: Rect, color: Color32) {
    let u = r.width() / 24.0; let o = r.min;
    let pt = |x: f32, y: f32| Pos2::new(o.x + x * u, o.y + y * u);
    let st = Stroke::new(1.9 * u, color);
    p.add(Shape::closed_line(vec![pt(3.0, 13.5), pt(5.2, 8.0), pt(8.0, 6.0), pt(16.0, 6.0), pt(18.8, 8.0), pt(21.0, 13.5)], st));
    p.rect_stroke(Rect::from_min_max(pt(2.5, 13.0), pt(21.5, 18.0)), 2.5 * u, st);
    p.circle_filled(pt(7.0, 15.5), 1.3 * u, color); p.circle_filled(pt(17.0, 15.5), 1.3 * u, color);
    p.line_segment([pt(7.0, 18.0), pt(7.0, 20.0)], st); p.line_segment([pt(17.0, 18.0), pt(17.0, 20.0)], st);
}

/// Autobus stylisé dans `r`.
pub fn paint_bus(p: &Painter, r: Rect, color: Color32) {
    let u = r.width() / 24.0; let o = r.min;
    let pt = |x: f32, y: f32| Pos2::new(o.x + x * u, o.y + y * u);
    let st = Stroke::new(1.9 * u, color);
    p.rect_stroke(Rect::from_min_max(pt(3.5, 3.5), pt(20.5, 18.0)), 2.5 * u, st);
    p.line_segment([pt(3.5, 11.0), pt(20.5, 11.0)], st); p.line_segment([pt(3.5, 7.5), pt(20.5, 7.5)], st);
    p.circle_filled(pt(8.0, 14.6), 1.2 * u, color); p.circle_filled(pt(16.0, 14.6), 1.2 * u, color);
    p.line_segment([pt(6.5, 18.0), pt(6.5, 20.5)], st); p.line_segment([pt(17.5, 18.0), pt(17.5, 20.5)], st);
}

/// Progression 0..1 d'une apparition décalée : `t` secondes écoulées, `index` rang de l'élément.
pub fn stagger(t: f32, index: usize, step: f32, dur: f32) -> f32 { ease((t - index as f32 * step) / dur) }

/// Nombre qui monte progressivement vers `target`.
pub fn count_up(ctx: &egui::Context, id: egui::Id, target: usize) -> usize {
    ctx.animate_value_with_time(id, target as f32, 0.7).round() as usize
}

/// Pastille de navigation (onglet) avec fond animé et pastille rouge optionnelle.
pub fn pill(ui: &mut Ui, text: &str, selected: bool, badge: Option<usize>, dark: bool) -> Response {
    let pal = theme::palette(dark);
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(14.0), pal.text);
    let bw = if badge.is_some() { 26.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + 26.0 + bw, 32.0), Sense::click());
    let sel = ui.ctx().animate_bool_with_time(resp.id.with("sel"), selected, 0.2);
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("hov"), resp.hovered(), 0.12);
    let fill = lerp_color(lerp_color(pal.surface, pal.surface_alt, hov), theme::accent_soft(dark), sel);
    ui.painter().rect_filled(rect, 16.0, fill);
    let col = lerp_color(pal.muted, theme::accent_text(dark), sel);
    let col = lerp_color(col, pal.text, hov * (1.0 - sel));
    let pos = Pos2::new(rect.left() + 13.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley_with_override_text_color(pos, galley.clone(), col);
    if let Some(n) = badge {
        let b = Rect::from_center_size(Pos2::new(rect.right() - 20.0, rect.center().y), Vec2::new(18.0, 18.0));
        ui.painter().rect_filled(b, 9.0, pal.danger_soft);
        ui.painter().text(b.center(), egui::Align2::CENTER_CENTER, n.min(99).to_string(), FontId::proportional(11.0), pal.danger);
    }
    if resp.hovered() { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand); }
    resp
}

/// Lien discret de la barre du haut.
pub fn ghost(ui: &mut Ui, text: &str, dark: bool) -> Response {
    let pal = theme::palette(dark);
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(14.0), pal.muted);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + Vec2::new(8.0, 10.0), Sense::click());
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("hov"), resp.hovered(), 0.12);
    ui.painter().galley_with_override_text_color(rect.min + Vec2::new(4.0, 5.0), galley, lerp_color(pal.muted, theme::accent_text(dark), hov));
    if resp.hovered() { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand); }
    resp
}

/// Bouton plein (vert) arrondi, qui s'éclaircit au survol.
pub fn primary_button(ui: &mut Ui, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(14.0), Color32::WHITE);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + 32.0, 32.0), Sense::click());
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("hov"), resp.hovered(), 0.12);
    let down = if resp.is_pointer_button_down_on() { 0.12 } else { 0.0 };
    let fill = lerp_color(theme::PRIMARY, Color32::from_rgb(0x1F, 0x8F, 0x78), (hov * 0.8 - down).clamp(0.0, 1.0));
    ui.painter().rect_filled(rect, 16.0, fill);
    ui.painter().galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
    if resp.hovered() { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand); }
    resp
}

/// Bascule à deux segments (ex. Cartes / Tableau). Retourne vrai si la valeur change ; `second` vaut vrai pour le 2e segment.
pub fn segmented(ui: &mut Ui, left: &str, right: &str, second: &mut bool, dark: bool) -> bool {
    let pal = theme::palette(dark);
    let font = FontId::proportional(14.0);
    let gl = ui.painter().layout_no_wrap(left.to_string(), font.clone(), pal.text);
    let gr = ui.painter().layout_no_wrap(right.to_string(), font, pal.text);
    let (wl, wr) = (gl.size().x + 28.0, gr.size().x + 28.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(wl + wr, 32.0), Sense::hover());
    let id = ui.id().with(("seg", left));
    let (rl, rr) = (Rect::from_min_size(rect.min, Vec2::new(wl, 32.0)), Rect::from_min_size(rect.min + Vec2::new(wl, 0.0), Vec2::new(wr, 32.0)));
    let (cl, cr) = (ui.interact(rl, id.with("l"), Sense::click()), ui.interact(rr, id.with("r"), Sense::click()));
    let mut changed = false;
    if cl.clicked() && *second { *second = false; changed = true; }
    if cr.clicked() && !*second { *second = true; changed = true; }
    let k = ui.ctx().animate_bool_with_time(id, *second, 0.22);
    ui.painter().rect_filled(rect, 16.0, pal.surface);
    ui.painter().rect_stroke(rect, 16.0, Stroke::new(1.0_f32, theme::PRIMARY));
    let knob = Rect::from_min_max(Pos2::new(rect.left() + (wl - 0.0) * k, rect.top()), Pos2::new(rect.left() + wl + wr * k, rect.bottom()));
    ui.painter().rect_filled(knob.shrink(0.5), 16.0, theme::PRIMARY);
    let tl = lerp_color(Color32::WHITE, theme::accent_text(dark), k); let tr = lerp_color(theme::accent_text(dark), Color32::WHITE, k);
    ui.painter().galley_with_override_text_color(rl.center() - gl.size() / 2.0, gl, tl); ui.painter().galley_with_override_text_color(rr.center() - gr.size() / 2.0, gr, tr);
    if cl.hovered() || cr.hovered() { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand); }
    changed
}
