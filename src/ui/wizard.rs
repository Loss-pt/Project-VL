//! Assistant « Ajouter un véhicule » (espace Véhicules personnels) : nom, marque (grille avec logos), modèle, informations.

use super::theme::{self, Palette};
use crate::models::*;
use crate::personal_catalog as cat;
use eframe::egui::{self, Align2, Color32, FontId, Id, Order, RichText, Sense, Stroke, Ui, Vec2};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

pub enum Outcome { Open, Cancel, Done(Box<Vehicle>) }

const STEPS: [&str; 4] = ["Nom", "Marque", "Modèle", "Informations"];
const KINDS: [(&str, Option<VehicleCategory>); 4] = [("Toutes", None), ("Voitures", Some(VehicleCategory::Car)), ("Motos", Some(VehicleCategory::Motorcycle)), ("Utilitaires", Some(VehicleCategory::Van))];
const CATS: &[VehicleCategory] = &[VehicleCategory::Car, VehicleCategory::Motorcycle, VehicleCategory::Van, VehicleCategory::Other];

pub struct VehicleWizard {
    step: usize,
    name: String,
    brand: Option<String>,
    custom_brand: String,
    model: Option<String>,
    custom_model: String,
    category: VehicleCategory,
    plate: String,
    vin: String,
    year: String,
    km: String,
    energy: EnergyType,
    status: VehicleStatus,
    notes: String,
    search: String,
    kind: Option<VehicleCategory>,
    error: Option<String>,
    logos: HashMap<String, Option<egui::load::Bytes>>,
    folder: PathBuf,
    started: std::time::Instant,
}

fn slug(s: &str) -> String { s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect() }

fn monogram_color(name: &str) -> Color32 {
    let h = name.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32)) % 360;
    // teinte -> RGB (saturation et luminosité fixes, lisibles en clair comme en sombre)
    let (s, l) = (0.45_f32, 0.38_f32);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s; let hp = h as f32 / 60.0; let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 { 0 => (c, x, 0.0), 1 => (x, c, 0.0), 2 => (0.0, c, x), 3 => (0.0, x, c), 4 => (x, 0.0, c), _ => (c, 0.0, x) };
    let m = l - c / 2.0;
    Color32::from_rgb(((r + m) * 255.0) as u8, ((g + m) * 255.0) as u8, ((b + m) * 255.0) as u8)
}

fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split(|c: char| c == ' ' || c == '-').filter(|w| !w.is_empty()).collect();
    if words.len() >= 2 { words.iter().take(2).filter_map(|w| w.chars().next()).collect::<String>().to_uppercase() } else { name.chars().take(2).collect::<String>().to_uppercase() }
}

impl VehicleWizard {
    pub fn new(data_folder: PathBuf) -> Self {
        Self { step: 0, name: String::new(), brand: None, custom_brand: String::new(), model: None, custom_model: String::new(), category: VehicleCategory::Car,
            plate: String::new(), vin: String::new(), year: String::new(), km: String::new(), energy: EnergyType::Diesel, status: VehicleStatus::InService, notes: String::new(),
            search: String::new(), kind: None, error: None, logos: HashMap::new(), folder: data_folder, started: std::time::Instant::now() }
    }

    /// Logo de marque : fichier `logos-marques/<marque>.png` du dossier de données s'il existe (prioritaire),
    /// sinon logo embarqué, sinon monogramme coloré.
    fn logo(&mut self, brand: &str) -> Option<egui::load::Bytes> {
        let key = slug(brand);
        if let Some(v) = self.logos.get(&key) { return v.clone(); }
        let path = self.folder.join("logos-marques").join(format!("{key}.png"));
        let bytes = match std::fs::read(path) {
            Ok(b) => Some(egui::load::Bytes::Shared(Arc::from(b.into_boxed_slice()))),
            Err(_) => crate::logos_data::logo_bytes(&key).map(egui::load::Bytes::Static),
        };
        self.logos.insert(key, bytes.clone());
        bytes
    }

    fn draw_logo(&mut self, ui: &mut Ui, brand: &str, size: f32) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        match self.logo(brand) {
            Some(bytes) => { egui::Image::from_bytes(format!("bytes://marque-{}", slug(brand)), bytes).fit_to_exact_size(Vec2::splat(size)).paint_at(ui, rect); }
            None => {
                ui.painter().circle_filled(rect.center(), size / 2.0, monogram_color(brand));
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, initials(brand), FontId::proportional(size * 0.38), Color32::WHITE);
            }
        }
    }

    fn brand_name(&self) -> String { self.brand.clone().unwrap_or_default() }
    fn model_name(&self) -> String { self.model.clone().unwrap_or_default() }

    fn can_reach(&self, step: usize) -> bool {
        match step { 0 => true, 1 => !self.name.trim().is_empty(), 2 => !self.name.trim().is_empty() && self.brand.is_some(), _ => !self.name.trim().is_empty() && self.brand.is_some() && self.model.is_some() }
    }

    pub fn show(&mut self, ctx: &egui::Context, pal: &Palette) -> Outcome {
        let screen = ctx.screen_rect();
        // fond assombri qui bloque le reste de l'application
        egui::Area::new(Id::new("wizard-backdrop")).order(Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
            let r = ui.allocate_rect(screen, Sense::click_and_drag());
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(150));
            let _ = r;
        });
        let size = egui::vec2((screen.width() * 0.88).clamp(640.0, 1100.0), (screen.height() * 0.9).clamp(460.0, 760.0));
        let appear = super::ease(self.started.elapsed().as_secs_f32() / 0.25);
        if appear < 1.0 { ctx.request_repaint(); }
        let mut outcome = Outcome::Open;
        egui::Window::new("Ajouter un véhicule").order(Order::Foreground).collapsible(false).resizable(false).title_bar(false)
            .fixed_size(size).anchor(Align2::CENTER_CENTER, [0.0, (1.0 - appear) * 16.0])
            .frame(egui::Frame::window(&ctx.style()).inner_margin(egui::Margin::same(18.0)).rounding(12.0))
            .show(ctx, |ui| {
                ui.set_opacity(appear);
                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border);
                ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::new(1.0_f32, theme::SECONDARY);
                ui.set_min_size(size - egui::vec2(36.0, 36.0));
                self.header(ui, pal);
                ui.add_space(6.0);
                ui.separator();
                let footer_h = 46.0;
                let body_h = (ui.available_height() - footer_h).max(120.0);
                egui::ScrollArea::vertical().max_height(body_h).min_scrolled_height(body_h).auto_shrink([false, false]).show(ui, |ui| {
                    match self.step { 0 => self.step_name(ui, pal), 1 => self.step_brand(ui, pal), 2 => self.step_model(ui, pal), _ => self.step_info(ui, pal) }
                });
                ui.separator();
                outcome = self.footer(ui);
            });
        outcome
    }

    fn header(&mut self, ui: &mut Ui, pal: &Palette) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Ajouter un véhicule").size(22.0).strong());
            ui.add_space(20.0);
            for (i, label) in STEPS.iter().enumerate() {
                let current = i == self.step; let done = i < self.step;
                let enabled = self.can_reach(i);
                let fill = if current { theme::PRIMARY } else if done { theme::SECONDARY } else { pal.surface_alt };
                let color = if current || done { Color32::WHITE } else { pal.muted };
                let text = RichText::new(format!("{}  {}", (i + 1).to_string(), label)).color(color).strong();
                if ui.add_enabled(enabled, egui::Button::new(text).fill(fill).rounding(16.0).min_size(egui::vec2(0.0, 28.0))).clicked() { self.step = i; self.error = None; }
                if i + 1 < STEPS.len() { ui.label(RichText::new("›").color(pal.muted)); }
            }
        });
        // récapitulatif des choix déjà faits
        if !self.name.trim().is_empty() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("« {} »", self.name.trim())).strong());
                if let Some(b) = self.brand.clone() {
                    ui.label("·"); self.draw_logo(ui, &b, 22.0); ui.label(&b);
                    if let Some(m) = self.model.clone() { ui.label("·"); ui.label(&m); ui.label("·"); ui.label(RichText::new(self.category.label()).color(theme::SECONDARY)); }
                }
            });
        }
    }

    fn step_name(&mut self, ui: &mut Ui, pal: &Palette) {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Comment voulez-vous appeler ce véhicule ?").size(24.0).strong());
            ui.add_space(6.0);
            ui.label(RichText::new("Un nom qui vous parle : « Clio de Marie », « Moto du week-end »…").color(pal.muted));
            ui.add_space(24.0);
            let r = ui.add(egui::TextEdit::singleline(&mut self.name).id(Id::new("wiz-name")).hint_text(RichText::new("Nom du véhicule").color(pal.muted)).font(FontId::proportional(22.0)).desired_width(460.0).margin(egui::Margin::symmetric(12.0, 10.0)));
            if !r.has_focus() && self.name.is_empty() { r.request_focus(); }
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !self.name.trim().is_empty() { self.step = 1; }
        });
    }

    fn card(ui: &mut Ui, pal: &Palette, size: Vec2, selected: bool) -> (egui::Rect, egui::Response) {
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let hot = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12);
        let fill = if selected { super::lerp_color(pal.surface, theme::PRIMARY, 0.18) } else { super::lerp_color(pal.surface, pal.surface_alt, hot) };
        let stroke = if selected { Stroke::new(2.0_f32, theme::PRIMARY) } else { Stroke::new(1.0_f32 + hot, super::lerp_color(pal.border, theme::SECONDARY, hot)) };
        ui.painter().rect(rect, 10.0, fill, stroke);
        (rect, resp.on_hover_cursor(egui::CursorIcon::PointingHand))
    }

    fn filter_bar(&mut self, ui: &mut Ui, pal: &Palette, kinds: bool) {
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.search).id(Id::new("wiz-search")).hint_text(RichText::new("Rechercher…").color(pal.muted)).desired_width(240.0));
            if !self.search.is_empty() && ui.small_button("×").clicked() { self.search.clear(); }
            if kinds {
                ui.add_space(12.0);
                for (label, k) in KINDS {
                    let on = self.kind == k;
                    if ui.add(egui::Button::new(RichText::new(label).color(if on { Color32::WHITE } else { pal.text })).fill(if on { theme::PRIMARY } else { pal.surface_alt }).rounding(14.0)).clicked() { self.kind = k; }
                }
            }
        });
    }

    fn step_brand(&mut self, ui: &mut Ui, pal: &Palette) {
        ui.add_space(8.0);
        ui.label(RichText::new("Quelle est la marque ?").size(22.0).strong());
        ui.add_space(6.0);
        self.filter_bar(ui, pal, true);
        ui.add_space(8.0);
        let needle = self.search.trim().to_lowercase();
        let brands: Vec<&str> = cat::brand_names().into_iter()
            .filter(|b| needle.is_empty() || b.to_lowercase().contains(&needle))
            .filter(|b| self.kind.map_or(true, |k| cat::categories_of(b).contains(&k))).collect();
        let mut picked: Option<String> = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
            for b in &brands {
                let selected = self.brand.as_deref() == Some(*b);
                let (rect, resp) = Self::card(ui, pal, egui::vec2(128.0, 112.0), selected);
                let logo_rect = egui::Rect::from_center_size(rect.center() - egui::vec2(0.0, 12.0), Vec2::splat(64.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(logo_rect));
                self.draw_logo(&mut child, b, 64.0);
                ui.painter().text(egui::pos2(rect.center().x, rect.bottom() - 16.0), Align2::CENTER_CENTER, *b, FontId::proportional(14.0), pal.text);
                if resp.clicked() { picked = Some(b.to_string()); }
            }
        });
        if brands.is_empty() { ui.label(RichText::new("Aucune marque ne correspond : utilisez le champ ci-dessous.").italics()); }
        ui.add_space(14.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Votre marque n'est pas dans la liste ?");
            ui.add(egui::TextEdit::singleline(&mut self.custom_brand).id(Id::new("wiz-cbrand")).hint_text(RichText::new("Saisir la marque").color(pal.muted)).desired_width(220.0));
            if ui.add_enabled(!self.custom_brand.trim().is_empty(), egui::Button::new("Utiliser cette marque")).clicked() { picked = Some(self.custom_brand.trim().to_string()); }
        });
        if let Some(b) = picked {
            if self.brand.as_deref() != Some(b.as_str()) { self.model = None; self.custom_model.clear(); }
            self.brand = Some(b); self.search.clear(); self.step = 2; self.error = None;
        }
    }

    fn step_model(&mut self, ui: &mut Ui, pal: &Palette) {
        let brand = self.brand_name();
        let models = cat::models_of(&brand);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            self.draw_logo(ui, &brand, 40.0);
            ui.label(RichText::new(format!("Quel modèle de {brand} ?")).size(22.0).strong());
        });
        ui.add_space(6.0);
        if !models.is_empty() { self.filter_bar(ui, pal, false); ui.add_space(8.0); }
        let needle = self.search.trim().to_lowercase();
        let mut picked: Option<(String, VehicleCategory)> = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
            for (m, c) in models.iter().filter(|(m, _)| needle.is_empty() || m.to_lowercase().contains(&needle)) {
                let selected = self.model.as_deref() == Some(*m);
                let (rect, resp) = Self::card(ui, pal, egui::vec2(170.0, 66.0), selected);
                ui.painter().text(rect.center() - egui::vec2(0.0, 9.0), Align2::CENTER_CENTER, *m, FontId::proportional(16.0), pal.text);
                ui.painter().text(rect.center() + egui::vec2(0.0, 14.0), Align2::CENTER_CENTER, c.label(), FontId::proportional(12.0), pal.muted);
                if resp.clicked() { picked = Some((m.to_string(), *c)); }
            }
        });
        if models.is_empty() { ui.label(RichText::new("Cette marque n'a pas de liste de modèles : saisissez le modèle ci-dessous.").italics()); }
        ui.add_space(14.0);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label("Votre modèle n'est pas dans la liste ?");
            ui.add(egui::TextEdit::singleline(&mut self.custom_model).id(Id::new("wiz-cmodel")).hint_text(RichText::new("Saisir le modèle").color(pal.muted)).desired_width(220.0));
            egui::ComboBox::from_id_salt("wiz-custom-cat").selected_text(self.category.label()).show_ui(ui, |ui| { for c in CATS { ui.selectable_value(&mut self.category, *c, c.label()); } });
            if ui.add_enabled(!self.custom_model.trim().is_empty(), egui::Button::new("Utiliser ce modèle")).clicked() { picked = Some((self.custom_model.trim().to_string(), self.category)); }
        });
        if let Some((m, c)) = picked {
            self.model = Some(m); self.category = c; self.search.clear(); self.step = 3; self.error = None;
            if c == VehicleCategory::Motorcycle { self.energy = EnergyType::Petrol; }
        }
    }

    fn step_info(&mut self, ui: &mut Ui, pal: &Palette) {
        ui.add_space(8.0);
        ui.label(RichText::new("Dernières informations").size(22.0).strong());
        ui.label(RichText::new("Tout est facultatif sauf le nom : vous pourrez compléter plus tard dans le tableau.").color(pal.muted));
        ui.add_space(12.0);
        egui::Grid::new("wiz-info").num_columns(2).spacing([20.0, 12.0]).show(ui, |ui| {
            ui.label("Catégorie");
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("wiz-cat").selected_text(self.category.label()).show_ui(ui, |ui| { for c in CATS { ui.selectable_value(&mut self.category, *c, c.label()); } });
                ui.label(RichText::new(if cat::category_of(&self.brand_name(), &self.model_name()).map_or(false, |c| c == self.category) { "déduite automatiquement du modèle" } else { "" }).color(pal.muted).small());
            });
            ui.end_row();
            ui.label("Immatriculation"); ui.add(egui::TextEdit::singleline(&mut self.plate).hint_text(RichText::new("AB-123-CD").color(pal.muted)).desired_width(260.0)); ui.end_row();
            ui.label("Numéro de série (VIN)"); ui.add(egui::TextEdit::singleline(&mut self.vin).hint_text(RichText::new("17 caractères").color(pal.muted)).desired_width(260.0)); ui.end_row();
            ui.label("Année"); ui.add(egui::TextEdit::singleline(&mut self.year).hint_text(RichText::new("2019").color(pal.muted)).desired_width(120.0)); ui.end_row();
            ui.label("Kilométrage actuel"); ui.add(egui::TextEdit::singleline(&mut self.km).hint_text(RichText::new("0").color(pal.muted)).desired_width(160.0)); ui.end_row();
            ui.label("Énergie");
            egui::ComboBox::from_id_salt("wiz-energy").selected_text(self.energy.label()).show_ui(ui, |ui| { for e in EnergyType::ALL { ui.selectable_value(&mut self.energy, *e, e.label()); } });
            ui.end_row();
            ui.label("Statut");
            egui::ComboBox::from_id_salt("wiz-status").selected_text(self.status.label()).show_ui(ui, |ui| { for s in VehicleStatus::ALL { ui.selectable_value(&mut self.status, *s, s.label()); } });
            ui.end_row();
            ui.label("Notes"); ui.add(egui::TextEdit::multiline(&mut self.notes).desired_rows(3).desired_width(420.0)); ui.end_row();
        });
    }

    fn footer(&mut self, ui: &mut Ui) -> Outcome {
        let mut outcome = Outcome::Open;
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Annuler").clicked() { outcome = Outcome::Cancel; }
            if let Some(e) = &self.error { ui.colored_label(Color32::from_rgb(0xC0, 0x39, 0x2B), e); }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let primary = |t: &str| egui::Button::new(RichText::new(t).color(Color32::WHITE).strong()).fill(theme::PRIMARY).min_size(egui::vec2(150.0, 30.0));
                match self.step {
                    0 => { if ui.add_enabled(!self.name.trim().is_empty(), primary("Suivant ▶")).clicked() { self.step = 1; } }
                    1 | 2 => { if ui.add_enabled(self.can_reach(self.step + 1), primary("Suivant ▶")).clicked() { self.step += 1; } }
                    _ => { if ui.add(primary("Ajouter le véhicule")).clicked() { match self.build() { Ok(v) => outcome = Outcome::Done(Box::new(v)), Err(e) => self.error = Some(e) } } }
                }
                if self.step > 0 && ui.button("◀ Retour").clicked() { self.step -= 1; self.error = None; }
            });
        });
        outcome
    }

    fn build(&self) -> Result<Vehicle, String> {
        let year = if self.year.trim().is_empty() { None } else { match self.year.trim().parse::<i64>() { Ok(y) if (1885..=2100).contains(&y) => Some(y), _ => return Err("L'année doit être un nombre entre 1885 et 2100.".into()) } };
        let mileage = if self.km.trim().is_empty() { 0 } else { match self.km.trim().replace([' ', '\u{a0}'], "").parse::<i64>() { Ok(k) if k >= 0 => k, _ => return Err("Le kilométrage doit être un nombre positif.".into()) } };
        let opt = |s: &str| { let t = s.trim(); (!t.is_empty()).then(|| t.to_string()) };
        Ok(Vehicle { name: self.name.trim().to_string(), brand: self.brand.clone(), model: self.model.clone(), category: self.category, plate: opt(&self.plate), vin: opt(&self.vin),
            year, mileage, energy: self.energy, status: self.status, notes: opt(&self.notes), ..Vehicle::default() })
    }
}
