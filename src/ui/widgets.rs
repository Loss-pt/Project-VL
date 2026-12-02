//! Cellules et sélecteurs réutilisables pour les tableaux éditables.

use chrono::NaiveDate;
use eframe::egui::{self, Id, Key, RichText, TextEdit, Ui};
use std::str::FromStr;

use super::theme;

fn clean(s: String) -> Option<String> { let t = s.trim().to_string(); (!t.is_empty()).then_some(t) }

pub fn text_cell(ui: &mut Ui, v: &mut String) { ui.add(TextEdit::singleline(v).desired_width(f32::INFINITY)); }

pub fn opt_text_cell(ui: &mut Ui, v: &mut Option<String>) {
    let mut s = v.clone().unwrap_or_default();
    if ui.add(TextEdit::singleline(&mut s).desired_width(f32::INFINITY)).changed() { *v = clean(s); }
}

/// Champ de saisie qui garde le texte en cours de frappe (même invalide) tant qu'il a le focus.
fn parsed_edit<T: Clone>(ui: &mut Ui, id: Id, current: String, hint: &str, parse: impl Fn(&str) -> Result<Option<T>, ()>, set: impl FnOnce(Option<T>)) {
    let focused = ui.memory(|m| m.has_focus(id));
    let mut text = if focused { ui.data_mut(|d| d.get_temp::<String>(id)).unwrap_or(current) } else { current };
    let invalid = parse(&text).is_err();
    let mut edit = TextEdit::singleline(&mut text).id(id).desired_width(f32::INFINITY).hint_text(hint);
    if invalid { edit = edit.text_color(theme::ACCENT); }
    let r = ui.add(edit);
    if r.changed() { if let Ok(v) = parse(&text) { set(v); } }
    if r.has_focus() { ui.data_mut(|d| d.insert_temp(id, text)); }
}

fn parse_num<T: FromStr>(s: &str) -> Result<Option<T>, ()> {
    let t = s.trim().replace(',', ".").replace([' ', '\u{a0}'], "");
    if t.is_empty() { return Ok(None); }
    t.parse::<T>().map(Some).map_err(|_| ())
}

pub fn opt_int_cell(ui: &mut Ui, id: Id, v: &mut Option<i64>) {
    parsed_edit(ui, id, v.map(|x| x.to_string()).unwrap_or_default(), "", parse_num::<i64>, |n| *v = n);
}
pub fn int_cell(ui: &mut Ui, id: Id, v: &mut i64) {
    parsed_edit(ui, id, v.to_string(), "", parse_num::<i64>, |n| *v = n.unwrap_or(0));
}
pub fn opt_f64_cell(ui: &mut Ui, id: Id, v: &mut Option<f64>) {
    parsed_edit(ui, id, v.map(fmt_f64).unwrap_or_default(), "", parse_num::<f64>, |n| *v = n);
}
pub fn f64_cell(ui: &mut Ui, id: Id, v: &mut f64) {
    parsed_edit(ui, id, fmt_f64(*v), "", parse_num::<f64>, |n| *v = n.unwrap_or(0.0));
}
fn fmt_f64(x: f64) -> String { let s = format!("{x:.2}"); s.trim_end_matches('0').trim_end_matches('.').replace('.', ",") }

pub fn parse_date(s: &str) -> Result<Option<NaiveDate>, ()> {
    let t = s.trim();
    if t.is_empty() { return Ok(None); }
    for f in ["%d/%m/%Y", "%d-%m-%Y", "%Y-%m-%d", "%d.%m.%Y", "%d/%m/%y"] { if let Ok(d) = NaiveDate::parse_from_str(t, f) { return Ok(Some(d)); } }
    Err(())
}
pub fn fmt_date(d: NaiveDate) -> String { d.format("%d/%m/%Y").to_string() }

pub fn opt_date_cell(ui: &mut Ui, id: Id, v: &mut Option<NaiveDate>) {
    parsed_edit(ui, id, v.map(fmt_date).unwrap_or_default(), "jj/mm/aaaa", parse_date, |d| *v = d);
}
pub fn date_cell(ui: &mut Ui, id: Id, v: &mut NaiveDate) {
    parsed_edit(ui, id, fmt_date(*v), "jj/mm/aaaa", parse_date, |d| if let Some(d) = d { *v = d });
}

pub fn enum_combo<T: Copy + PartialEq>(ui: &mut Ui, id: Id, v: &mut T, all: &[T], label: impl Fn(T) -> &'static str) {
    egui::ComboBox::from_id_salt(id).width((ui.available_width() - 6.0).max(60.0)).selected_text(label(*v)).show_ui(ui, |ui| {
        for &o in all { if ui.selectable_label(*v == o, label(o)).clicked() { *v = o; } }
    });
}

pub fn vehicle_combo(ui: &mut Ui, id: Id, v: &mut i64, vehicles: &[(i64, String)]) {
    let text = vehicles.iter().find(|(i, _)| i == v).map(|(_, n)| n.clone()).unwrap_or_else(|| "— choisir —".into());
    egui::ComboBox::from_id_salt(id).width((ui.available_width() - 6.0).max(80.0)).selected_text(text).show_ui(ui, |ui| {
        for (i, n) in vehicles {
            if *i == 0 { ui.add_enabled(false, egui::Label::new(format!("{n} (à enregistrer d'abord)"))); }
            else if ui.selectable_label(v == i, n).clicked() { *v = *i; }
        }
    });
}

pub fn owner_combo(ui: &mut Ui, id: Id, v: &mut Option<i64>, owners: &[(i64, String)]) {
    let text = v.and_then(|o| owners.iter().find(|(i, _)| *i == o)).map(|(_, n)| n.clone()).unwrap_or_else(|| "—".into());
    egui::ComboBox::from_id_salt(id).width((ui.available_width() - 6.0).max(80.0)).selected_text(text).show_ui(ui, |ui| {
        if ui.selectable_label(v.is_none(), "—").clicked() { *v = None; }
        for (i, n) in owners { if *i != 0 && ui.selectable_label(*v == Some(*i), n).clicked() { *v = Some(*i); } }
    });
}

/// Petite image d'option (conserve les proportions).
/// Renvoie la réponse de l'image : elle est cliquable (comme le texte à côté).
pub fn option_image(ui: &mut Ui, bytes: &'static [u8]) -> egui::Response {
    ui.add(egui::Image::from_bytes(format!("bytes://opt-{:p}", bytes.as_ptr()), bytes).max_size(egui::vec2(170.0, 30.0)).sense(egui::Sense::click()))
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Liste déroulante avec recherche (sur n'importe quelle partie du nom) et saisie libre.
pub fn suggest_cell(ui: &mut Ui, id: Id, val: &mut Option<String>, options: impl FnOnce() -> Vec<String>, icon: &dyn Fn(&str) -> Option<&'static [u8]>) {
    let current = val.clone().unwrap_or_default();
    let shown = if current.is_empty() { "—".to_string() } else { current.clone() };
    let (qid, initid) = (id.with("q"), id.with("init"));
    let r = ui.horizontal(|ui| {
    if let Some(bytes) = icon(&current) { option_image(ui, bytes); }
    egui::ComboBox::from_id_salt(id).width((ui.available_width() - 6.0).max(80.0)).selected_text(shown).show_ui(ui, |ui| {
        let mut q: String = ui.data_mut(|d| d.get_temp(qid)).unwrap_or_default();
        let te = ui.add(TextEdit::singleline(&mut q).hint_text("Rechercher ou saisir…").desired_width(240.0));
        if !ui.data_mut(|d| d.get_temp::<bool>(initid)).unwrap_or(false) { te.request_focus(); ui.data_mut(|d| d.insert_temp(initid, true)); }
        let needle = q.trim().to_lowercase();
        let all = options();
        let matches: Vec<&String> = all.iter().filter(|o| needle.is_empty() || o.to_lowercase().contains(&needle)).collect();
        let any_icon = all.iter().any(|o| icon(o).is_some());
        let enter = te.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let mut chosen: Option<String> = None;
        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
            for o in matches.iter().take(80) {
                ui.horizontal(|ui| {
                    let image_clicked = match icon(o) { Some(bytes) => option_image(ui, bytes).clicked(), None => { if any_icon { ui.add_space(34.0); } false } };
                    if ui.selectable_label(*o == &current, o.as_str()).clicked() || image_clicked { chosen = Some((*o).clone()); }
                });
            }
            if matches.is_empty() && needle.is_empty() { ui.label(RichText::new("Aucune proposition : saisissez librement.").italics()); }
        });
        let exact = all.iter().any(|o| o.eq_ignore_ascii_case(q.trim()));
        if !q.trim().is_empty() && !exact && ui.button(format!("Utiliser « {} »", q.trim())).clicked() { chosen = Some(q.trim().to_string()); }
        if enter && chosen.is_none() && !q.trim().is_empty() { chosen = Some(if matches.len() == 1 { matches[0].clone() } else { q.trim().to_string() }); }
        if !current.is_empty() && ui.small_button("Effacer").clicked() { *val = None; ui.close_menu(); }
        if let Some(c) = chosen { *val = Some(c); ui.close_menu(); }
        ui.data_mut(|d| d.insert_temp(qid, q));
    })
    }).inner;
    if r.inner.is_none() { ui.data_mut(|d| { d.remove::<String>(qid); d.remove::<bool>(initid); }); }
}
