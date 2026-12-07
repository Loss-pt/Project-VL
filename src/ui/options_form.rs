//! Formulaire des options d'un véhicule Transport Manager (partagé par la fenêtre « Options » et l'assistant d'ajout).

use super::widgets::{option_image, suggest_cell};
use crate::options::{self, Kind, Options};
use eframe::egui::{self, Id, RichText, Ui};

pub fn options_form(ui: &mut Ui, opts: &mut Options) {
            for section in options::SECTIONS {
                egui::CollapsingHeader::new(RichText::new(section.title).strong().size(16.0)).default_open(true).show(ui, |ui| {
                    egui::Grid::new(("opt-grid", section.title)).num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
                        for f in section.fields {
                            ui.label(f.label);
                            let fid = Id::new(("opt", f.key));
                            match &f.kind {
                                Kind::Single(values) => {
                                    let mut cur = opts.get(f.key).cloned();
                                    let before = cur.clone();
                                    suggest_cell(ui, fid, &mut cur, || values.iter().map(|s| s.to_string()).collect(), &|v| options::image(f.key, v));
                                    if cur != before {
                                        options::set(opts, f.key, cur);
                                        // un autre tissu / revêtement : la couleur choisie n'a plus de sens
                                        if let Some(child) = options::SECTIONS.iter().flat_map(|s| s.fields.iter()).find(|c| matches!(c.kind, Kind::Linked { parent } if parent == f.key)) { options::set(opts, child.key, None); }
                                    }
                                }
                                Kind::Linked { parent } => {
                                    match opts.get(*parent).cloned() {
                                        None => { ui.add_enabled(false, egui::Label::new(format!("Choisissez d'abord : {}", options::field(parent).map(|p| p.label).unwrap_or(parent)))); }
                                        Some(p) => {
                                            let mut cur = opts.get(f.key).cloned();
                                            let before = cur.clone();
                                            let key = f.key;
                                            suggest_cell(ui, fid, &mut cur, || options::linked_values(parent, &p).iter().map(|s| s.to_string()).collect(), &|v| options::image(key, &format!("{p}/{v}")));
                                            if cur != before { options::set(opts, f.key, cur); }
                                        }
                                    }
                                }
                                Kind::Multi(values) => {
                                    let mut chosen = options::multi(opts, f.key);
                                    let before = chosen.clone();
                                    ui.vertical(|ui| {
                                        for v in values.iter() {
                                            ui.horizontal(|ui| {
                                                let image_clicked = options::image(f.key, v).map_or(false, |bytes| option_image(ui, bytes).clicked());
                                                let mut on = chosen.iter().any(|c| c == v);
                                                let changed = ui.checkbox(&mut on, *v).changed() || image_clicked;
                                                if image_clicked { on = !on; }
                                                if changed {
                                                    if on { chosen.push(v.to_string()); } else { chosen.retain(|c| c != v); }
                                                }
                                            });
                                        }
                                    });
                                    if chosen != before {
                                        // ordre du jeu conservé
                                        chosen.sort_by_key(|c| values.iter().position(|v| v == c).unwrap_or(usize::MAX));
                                        options::set_multi(opts, f.key, chosen);
                                    }
                                }
                                Kind::Text(hint) => {
                                    let mut t = opts.get(f.key).cloned().unwrap_or_default();
                                    if ui.add(egui::TextEdit::singleline(&mut t).hint_text(*hint).desired_width(300.0)).changed() { options::set(opts, f.key, Some(t)); }
                                }
                            }
                            ui.end_row();
                        }
                    });
                });
            }
}
