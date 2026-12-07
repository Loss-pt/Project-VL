//! Écran d'un espace : onglets éditables, échéances et tableau de bord.

use super::theme::{self, Palette};
use super::{system, widgets::*};
use crate::alerts::{self, Alert, AlertLevel};
use crate::{attachments, catalog, excel, pdf, preview};
use crate::costs;
use crate::csv_import::{self, ImportResult};
use crate::db::{self, SpaceStore};
use crate::models::*;
use crate::settings::AppSettings;
use eframe::egui::{self, Align, Color32, Id, Layout, RichText, Ui};
use egui_extras::{Column, TableBuilder};
use rusqlite::Connection;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab { Vehicles, Documents, Plans, Interventions, Fuel, Breakdowns, Alerts, Dashboard }

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Vehicles => "Véhicules", Tab::Documents => "Documents", Tab::Plans => "Plan d'entretien",
            Tab::Interventions => "Interventions", Tab::Fuel => "Carburant", Tab::Breakdowns => "Pannes", Tab::Alerts => "Échéances", Tab::Dashboard => "Tableau de bord",
        }
    }
    fn for_space(s: Space) -> Vec<Tab> {
        match s {
            Space::Game => vec![Tab::Vehicles, Tab::Dashboard],
            // Véhicules personnels : pas d'onglet Échéances (notifications uniquement) ni Interventions (regroupées dans le plan d'entretien)
            Space::Personal => vec![Tab::Vehicles, Tab::Documents, Tab::Plans, Tab::Dashboard],
            Space::Fleet => vec![Tab::Vehicles, Tab::Documents, Tab::Plans, Tab::Interventions, Tab::Fuel, Tab::Breakdowns, Tab::Alerts, Tab::Dashboard],
        }
    }
}

pub enum SpaceEvent { None, Back }

enum Export { Excel, Report, Vehicle(i64) }

/// Une proposition de fusion : `keep` (le plus ancien) absorbe `other`.
struct MergeRow { keep: i64, other: i64, selected: bool, use_other_number: bool }

pub struct SpaceView {
    pub space: Space,
    conn: Connection,
    data_folder: std::path::PathBuf,
    data: SpaceData,
    tab: Tab,
    status: String,
    status_is_error: bool,
    last_save: Instant,
    import: Option<ImportResult>,
    tm_browser: Option<std::process::Child>,
    merge: Option<Vec<MergeRow>>,
    filter: std::cell::RefCell<super::filters::VehicleFilter>,
    search: String,
    tab_at: Instant,
    options_for: Option<(usize, usize)>,
    preview: Option<DocPreview>,
    wizard: Option<super::wizard::VehicleWizard>,
}

/// Aperçu d'une pièce jointe (PDF ou image) affiché sous le tableau des documents.
struct DocPreview {
    rel: String,
    path: std::path::PathBuf,
    name: String,
    kind: preview::Kind,
    data: std::sync::Arc<Vec<u8>>,
    pages: usize,
    page: usize,
    zoom: f32,
    cache: std::collections::HashMap<usize, std::sync::Arc<[u8]>>,
    error: Option<String>,
}

const PERSONAL_CATS: &[VehicleCategory] = &[VehicleCategory::Car, VehicleCategory::Motorcycle, VehicleCategory::Van, VehicleCategory::Other];
const FLEET_CATS: &[VehicleCategory] = &[VehicleCategory::UrbanBus, VehicleCategory::ArticulatedBus, VehicleCategory::Midibus, VehicleCategory::Coach, VehicleCategory::ServiceVehicle];

fn default_category(s: Space) -> VehicleCategory { if s == Space::Personal { VehicleCategory::Car } else { VehicleCategory::UrbanBus } }

impl SpaceView {
    pub fn open(store: &SpaceStore, space: Space) -> Result<Self, String> {
        let conn = store.open(space)?;
        let mut data = db::load_all(&conn)?;
        // Véhicules personnels : les interventions existantes sont regroupées dans le plan d'entretien
        let migrated = if space == Space::Personal { data.merge_interventions_into_plans() } else { 0 };
        let mut view = Self { space, conn, data_folder: store.folder.clone(), data, tab: Tab::Vehicles, status: String::new(), status_is_error: false, last_save: Instant::now(), import: None, tm_browser: None, merge: None, filter: Default::default(), search: String::new(), tab_at: Instant::now(), options_for: None, preview: None, wizard: None };
        if migrated > 0 { if view.save() { view.status = format!("{migrated} intervention(s) regroupée(s) dans le plan d'entretien."); } }
        Ok(view)
    }

    pub fn data(&self) -> &SpaceData { &self.data }

    /// Enregistre tout. En cas d'erreur, le message est affiché dans la barre d'état.
    pub fn save(&mut self) -> bool {
        match db::save_all(&mut self.conn, &mut self.data) {
            Ok(()) => { self.status_is_error = false; self.status = "Enregistré.".into(); self.last_save = Instant::now(); true }
            Err(e) => { self.status_is_error = true; self.status = format!("Non enregistré : {e}"); self.last_save = Instant::now(); false }
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, ui: &mut Ui, settings: &AppSettings) -> SpaceEvent {
        let pal = theme::palette(settings.is_dark());
        let mut event = SpaceEvent::None;
        let mut export: Option<Export> = None;

        self.poll_tm_browser(ctx);
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) { self.save(); }
        if self.last_save.elapsed() > Duration::from_secs(30) { self.save(); }
        ctx.request_repaint_after(Duration::from_secs(5));

        ui.horizontal(|ui| {
            if ui.button("« Accueil").clicked() && self.save() { event = SpaceEvent::Back; }
            ui.label(RichText::new(self.space.label()).size(22.0).strong());
            if ui.add(egui::Button::new(RichText::new("Enregistrer").color(Color32::WHITE)).fill(theme::PRIMARY)).on_hover_text("Ctrl+S").clicked() { self.save(); }
            if ui.button("Importer (CSV / Excel / page Transport Manager)…").clicked() { self.pick_import(); }
            if ui.button("Fusionner les doublons…").on_hover_text("Cherche les véhicules en double (même n° de parc, ou « 723 » et « 723 Solaris… ») et propose de les rassembler").clicked() { self.open_merge(true); }
            if self.space == Space::Game {
                let running = self.tm_browser.is_some();
                if ui.add_enabled(!running, egui::Button::new("Récupérer depuis Transport Manager…")).on_hover_text("Ouvre le site dans une fenêtre : connectez-vous, ouvrez la liste des véhicules et cliquez sur le bouton bleu. Parcora lit chaque fiche (places, portes, kilométrage, CT…).").clicked() { self.start_tm_browser(); }
            }
            ui.menu_button("Exporter", |ui| {
                if ui.button("Excel : tout l'espace").clicked() { export = Some(Export::Excel); ui.close_menu(); }
                if ui.button("PDF : rapport de l'espace").clicked() { export = Some(Export::Report); ui.close_menu(); }
                ui.menu_button("PDF : fiche d'un véhicule", |ui| {
                    egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                        for v in self.data.vehicles.iter().filter(|v| v.id != 0) { if ui.button(v.display()).clicked() { export = Some(Export::Vehicle(v.id)); ui.close_menu(); } }
                    });
                });
            });
            if !self.status.is_empty() {
                let c = if self.status_is_error { pal.danger } else { pal.muted };
                ui.label(RichText::new(&self.status).color(c));
            }
        });
        ui.add_space(4.0);
        if let Some(e) = export { self.export(e, settings); }

        let tabs = Tab::for_space(self.space);
        let previous = self.tab;
        ui.horizontal_wrapped(|ui| {
            for t in &tabs {
                let selected = self.tab == *t;
                let text = if selected { RichText::new(t.label()).strong().color(Color32::WHITE) } else { RichText::new(t.label()) };
                if ui.add(egui::Button::new(text).fill(if selected { theme::PRIMARY } else { pal.surface_alt })).clicked() { self.tab = *t; }
            }
        });
        if self.tab != previous { self.save(); self.search.clear(); self.tab_at = Instant::now(); }
        ui.separator();

        let k = super::ease(self.tab_at.elapsed().as_secs_f32() / 0.4);
        if k < 1.0 { ctx.request_repaint(); }
        ui.data_mut(|d| d.insert_temp(Id::new("anim-k"), k));
        ui.scope(|ui| {
            ui.set_opacity(0.25 + 0.75 * k);
            match self.tab {
                    Tab::Vehicles => self.vehicles_tab(ui),
                Tab::Documents => self.documents_tab(ui),
                Tab::Plans => self.plans_tab(ui),
                Tab::Interventions => self.interventions_tab(ui),
                Tab::Fuel => self.fuel_tab(ui),
                Tab::Breakdowns => self.breakdowns_tab(ui),
                Tab::Alerts => self.alerts_tab(ui, settings, &pal),
                Tab::Dashboard => self.dashboard_tab(ui, settings, &pal),
            }
        });

        self.import_window(ctx);
        self.merge_window(ctx);
        self.options_window(ctx);
        self.preview_window(ctx);
        if let Some(w) = self.wizard.as_mut() {
            match w.show(ctx, &pal) {
                super::wizard::Outcome::Open => {}
                super::wizard::Outcome::Cancel => self.wizard = None,
                super::wizard::Outcome::Done(v) => {
                    let label = v.display();
                    self.data.vehicles.insert(0, *v);
                    self.wizard = None;
                    self.tab = Tab::Vehicles; self.search.clear();
                    if self.save() { self.status = format!("Véhicule ajouté : {label}"); }
                }
            }
        }
        event
    }

    // ---------- navigateur Transport Manager ----------
    fn tm_work_dir(&self) -> std::path::PathBuf { self.data_folder.join("tm-import") }

    fn start_tm_browser(&mut self) {
        match crate::tm_browser::launch(&self.tm_work_dir()) {
            Ok(child) => { self.tm_browser = Some(child); self.status_is_error = false; self.status = "Navigateur Transport Manager ouvert : connectez-vous, ouvrez la liste des véhicules, puis cliquez sur le bouton bleu.".into(); }
            Err(e) => { self.status_is_error = true; self.status = e; }
        }
    }

    fn poll_tm_browser(&mut self, ctx: &egui::Context) {
        let Some(child) = self.tm_browser.as_mut() else { return };
        match child.try_wait() {
            Ok(None) => ctx.request_repaint_after(Duration::from_millis(500)),
            Ok(Some(_)) | Err(_) => {
                self.tm_browser = None;
                let dir = self.tm_work_dir();
                if let Ok(e) = std::fs::read_to_string(dir.join("erreur.txt")) { self.status_is_error = true; self.status = e; return; }
                if !dir.join("liste.htm").exists() { self.status_is_error = false; self.status = "Navigateur fermé sans récupération.".into(); return; }
                self.import = Some(crate::tm_page::import_dir(&dir, default_category(self.space)));
            }
        }
    }

    // ---------- fusion des doublons ----------
    fn open_merge(&mut self, announce: bool) {
        if !self.save() { return; }
        let pairs = self.data.find_duplicates();
        if pairs.is_empty() {
            if announce { self.status_is_error = false; self.status = "Aucun doublon trouvé.".into(); }
            return;
        }
        self.merge = Some(pairs.into_iter().map(|(keep, other)| MergeRow { keep, other, selected: true, use_other_number: false }).collect());
    }

    fn merge_window(&mut self, ctx: &egui::Context) {
        let Some(mut rows) = self.merge.take() else { return };
        let describe = |data: &SpaceData, id: i64| data.vehicle(id).map(|v| {
            let n = v.fleet_number.as_deref().unwrap_or("").trim().to_string();
            let bm = [v.brand.as_deref(), v.model.as_deref()].iter().flatten().map(|s| s.trim()).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
            let km = if v.mileage > 0 { format!(", {} km", v.mileage) } else { String::new() };
            format!("{}{}{}", if n.is_empty() { "(sans n° de parc)".to_string() } else { n }, if bm.is_empty() { String::new() } else { format!(" - {bm}") }, km)
        }).unwrap_or_default();
        let labels: Vec<(String, String)> = rows.iter().map(|r| (describe(&self.data, r.keep), describe(&self.data, r.other))).collect();
        let mut decision: Option<bool> = None;
        egui::Window::new("Doublons trouvés").collapsible(false).resizable(true).default_width(640.0).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(format!("{} doublon(s) probable(s). Cochez ceux à rassembler : le véhicule le plus ancien est conservé, complété par l'autre, et ses entretiens, pleins et documents sont réunis.", rows.len()));
            ui.add_space(6.0);
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for (r, (a, b)) in rows.iter_mut().zip(&labels) {
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.checkbox(&mut r.selected, "Fusionner ces deux véhicules");
                        ui.label(RichText::new("N° de parc à garder :").small());
                        ui.radio_value(&mut r.use_other_number, false, a.as_str());
                        ui.radio_value(&mut r.use_other_number, true, b.as_str());
                    });
                    ui.add_space(4.0);
                }
            });
            ui.add_space(8.0);
            let n = rows.iter().filter(|r| r.selected).count();
            ui.horizontal(|ui| {
                if ui.add_enabled(n > 0, egui::Button::new(RichText::new(format!("Fusionner ({n})")).color(Color32::WHITE)).fill(theme::PRIMARY)).clicked() { decision = Some(true); }
                if ui.button("Ne pas fusionner").clicked() { decision = Some(false); }
            });
        });
        match decision {
            None => self.merge = Some(rows),
            Some(false) => {}
            Some(true) => {
                let mut done = 0;
                for r in rows.iter().filter(|r| r.selected) { if self.data.merge_vehicles(r.keep, r.other, r.use_other_number) { done += 1; } }
                if self.save() { self.status = format!("{done} doublon(s) fusionné(s)."); }
            }
        }
    }

    // ---------- import CSV / Excel ----------
    fn pick_import(&mut self) {
        let Some(path) = system::pick_file("CSV, Excel ou page Transport Manager (.htm)", &["csv", "txt", "xlsx", "xls", "ods", "htm", "html"], None) else {
            self.status = "Aucun fichier choisi (le sélecteur de fichiers n'est disponible que sous Windows).".into(); self.status_is_error = false; return;
        };
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let result = if matches!(ext.as_str(), "htm" | "html") {
            std::fs::read(&path).map_err(|e| format!("Lecture impossible : {e}")).map(|bytes| {
                let text = String::from_utf8(bytes).unwrap_or_else(|e| e.into_bytes().iter().map(|&b| b as char).collect());
                crate::tm_page::import_html(&text, default_category(self.space))
            })
        } else if matches!(ext.as_str(), "xlsx" | "xls" | "ods") {
            excel::read_rows(&path).map(|rows| csv_import::import_rows(rows, default_category(self.space)))
        } else {
            std::fs::read(&path).map_err(|e| format!("Lecture impossible : {e}")).map(|bytes| {
                // CSV d'Excel : souvent en Windows-1252 plutôt qu'en UTF-8
                let text = String::from_utf8(bytes).unwrap_or_else(|e| e.into_bytes().iter().map(|&b| b as char).collect());
                csv_import::import_vehicles(&text, default_category(self.space))
            })
        };
        match result { Ok(r) => self.import = Some(r), Err(e) => { self.status = e; self.status_is_error = true; } }
    }

    // ---------- exports ----------
    fn export(&mut self, kind: Export, settings: &AppSettings) {
        if !self.save() { return; }
        let slug = match self.space { Space::Game => "jeu", Space::Personal => "personnel", Space::Fleet => "transport" };
        let stamp = today().format("%Y%m%d");
        let version = crate::VERSION;
        let (name, desc, ext) = match &kind {
            Export::Excel => (format!("Parcora-{slug}-{stamp}.xlsx"), "Classeur Excel", "xlsx"),
            Export::Report => (format!("Parcora-rapport-{slug}-{stamp}.pdf"), "Document PDF", "pdf"),
            Export::Vehicle(id) => {
                let n = self.data.vehicle(*id).map(|v| v.display()).unwrap_or_default();
                let clean: String = n.chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
                (format!("Parcora-fiche-{clean}-{stamp}.pdf"), "Document PDF", "pdf")
            }
        };
        let Some(path) = system::save_file(&name, desc, ext) else { return };
        let result = match kind {
            Export::Excel => excel::write_xlsx(&path, &excel::all_sheets(self.space, &self.data, today(), settings.warn_days, settings.warn_km)),
            Export::Report => pdf::space_report(&path, self.space, &self.data, today(), settings.warn_days, settings.warn_km, version),
            Export::Vehicle(id) => pdf::vehicle_sheet(&path, self.space, &self.data, id, today(), version),
        };
        match result {
            Ok(()) => { self.status_is_error = false; self.status = format!("Exporté : {}", path.display()); system::open_path(&path); }
            Err(e) => { self.status_is_error = true; self.status = format!("Export impossible : {e}"); }
        }
    }

    // ---------- options d'un véhicule (Transport Manager) ----------
    fn options_window(&mut self, ctx: &egui::Context) {
        let Some((idx, n)) = self.options_for else { return };
        // si une ligne a été ajoutée ou supprimée entre-temps, l'index ne désigne plus le même véhicule : on ferme
        if n != self.data.vehicles.len() || idx >= n { self.options_for = None; return; }
        let mut open = true;
        let title = format!("Options - {}", self.data.vehicles[idx].display());
        let opts = &mut self.data.vehicles[idx].options;
        egui::Window::new(title).id(Id::new("options-window")).open(&mut open).collapsible(false).default_width(560.0).default_height(560.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                crate::ui::options_form::options_form(ui, opts);
            });
        });
        if !open { self.options_for = None; self.save(); }
    }

    fn import_window(&mut self, ctx: &egui::Context) {
        let Some(r) = &self.import else { return };
        let (n, errors, update) = (r.vehicles.len(), r.errors.clone(), r.update);
        let mut decision: Option<bool> = None;
        egui::Window::new("Importer des véhicules").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(format!("{n} véhicule(s) prêt(s) à être importés ({}).", if update { "les n° de parc déjà présents seront mis à jour : kilométrage, CT, places, portes" } else { "les n° de parc déjà présents seront ignorés" }));
            if !errors.is_empty() {
                ui.add_space(6.0);
                ui.label(format!("{} avertissement(s) :", errors.len()));
                egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| { for e in errors.iter().take(15) { ui.label(e); } });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(n > 0, egui::Button::new(RichText::new("Importer").color(Color32::WHITE)).fill(theme::PRIMARY)).clicked() { decision = Some(true); }
                if ui.button("Annuler").clicked() { decision = Some(false); }
            });
        });
        if let Some(go) = decision {
            let r = self.import.take().unwrap();
            if go {
                let key = |v: &Vehicle| v.fleet_number.as_deref().map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty());
                let incoming: std::collections::HashSet<String> = r.vehicles.iter().filter_map(|v| key(v)).collect();
                let (mut k, mut skipped, mut updated) = (0, 0, 0);
                for v in r.vehicles {
                    let existing_keys: Vec<String> = self.data.vehicles.iter().map(|e| key(e).unwrap_or_default()).collect();
                    let existing = key(&v).and_then(|n| if r.update { crate::tm_page::find_existing(&existing_keys, &n, &incoming) } else { existing_keys.iter().position(|k| *k == n) });
                    match existing {
                        None => { self.data.vehicles.push(v); k += 1; }
                        Some(i) if r.update => {
                            let e = &mut self.data.vehicles[i];
                            if v.mileage > 0 { e.mileage = v.mileage; }
                            if v.ct_due.is_some() { e.ct_due = v.ct_due; }
                            if v.seats_sitting.is_some() { e.seats_sitting = v.seats_sitting; }
                            if v.doors.is_some() { e.doors = v.doors; }
                            // la fiche du site fait foi : ses options remplacent celles du logiciel
                            if !v.options.is_empty() { e.options = v.options.clone(); }
                            if e.brand.is_none() { e.brand = v.brand; }
                            if e.model.is_none() { e.model = v.model; }
                            updated += 1;
                        }
                        Some(_) => skipped += 1,
                    }
                }
                let mut parts = vec![format!("{k} véhicule(s) ajouté(s)")];
                if updated > 0 { parts.push(format!("{updated} mis à jour")); }
                if skipped > 0 { parts.push(format!("{skipped} ignoré(s) car le n° de parc existe déjà")); }
                if self.save() { self.status = parts.join(", ") + "."; self.open_merge(false); }
            }
        }
    }

    // ---------- onglets éditables ----------
    fn vehicle_choices(&self) -> Vec<(i64, String)> { self.data.vehicles.iter().map(|v| (v.id, v.display())).collect() }
    fn vehicles_tab(&mut self, ui: &mut Ui) {
        let space = self.space;
        let veh_filter = |v: &Vehicle, q: &str| contains(&v.display(), q) || contains_opt(&v.fleet_number, q) || contains_opt(&v.plate, q) || contains_opt(&v.notes, q) || contains_opt(&v.brand, q) || contains_opt(&v.model, q)
            || contains(&crate::options::summary(&v.options), q);
        let stats = if self.filter.borrow().open { super::filters::Stats::compute(&self.data.vehicles) } else { Default::default() };
        let snapshot = self.filter.borrow().clone();
        let filter = &self.filter;
        let mut toolbar = |ui: &mut Ui| filter.borrow_mut().button(ui);
        let mut panel = |ui: &mut Ui| filter.borrow_mut().panel(ui, &stats);
        let keep = |v: &Vehicle| snapshot.matches(v);
        let new_vehicle = move || Vehicle { category: default_category(space), ..Vehicle::default() };
        let mut open_options: Option<Id> = None;
        match space {
            Space::Game => editable_table_f(ui, "veh-game",
                &[("N° de parc", 90.0), ("Marque", 160.0), ("Modèle", 190.0), ("Places", 70.0), ("Portes", 70.0), ("Carburant", 110.0), ("Date limite CT", 120.0), ("Options", 130.0), ("Observation", 320.0)],
                &mut self.data.vehicles, "Ajouter un véhicule", new_vehicle, &mut self.search, veh_filter,
                |ui, id, c, v| match c {
                    0 => opt_text_cell(ui, &mut v.fleet_number),
                    1 => { let cat = v.category; suggest_cell(ui, id, &mut v.brand, || catalog::brands(cat), &|_| None) }
                    2 => { let (cat, b) = (v.category, v.brand.clone()); suggest_cell(ui, id, &mut v.model, || catalog::models(cat, b.as_deref()), &|_| None) }
                    3 => opt_int_cell(ui, id, &mut v.seats_sitting),
                    4 => opt_int_cell(ui, id, &mut v.doors),
                    5 => enum_combo(ui, id, &mut v.energy, EnergyType::ALL, |x| x.label()),
                    6 => opt_date_cell(ui, id, &mut v.ct_due),
                    7 => {
                        let n = crate::options::count(&v.options);
                        if ui.button(if n == 0 { "Options…".to_string() } else { format!("Options ({n})…") }).on_hover_text("Options d'usine, d'atelier, SAEIV, girouettes, billettique, personnalisation").clicked() { open_options = Some(id); }
                    }
                    _ => opt_text_cell(ui, &mut v.notes),
                }, &mut toolbar, &mut panel, &keep),
            Space::Personal => editable_table_f(ui, "veh-perso",
                &[("Nom", 140.0), ("Marque", 110.0), ("Modèle", 120.0), ("Catégorie", 110.0), ("Immatriculation", 120.0), ("VIN", 140.0), ("Année", 70.0), ("Km", 90.0), ("Énergie", 110.0), ("Statut", 120.0), ("Notes", 220.0)],
                &mut self.data.vehicles, "Ajouter un véhicule", new_vehicle, &mut self.search, veh_filter,
                |ui, id, c, v| match c {
                    0 => text_cell(ui, &mut v.name),
                    1 => opt_text_cell(ui, &mut v.brand),
                    2 => opt_text_cell(ui, &mut v.model),
                    3 => enum_combo(ui, id, &mut v.category, PERSONAL_CATS, |x| x.label()),
                    4 => opt_text_cell(ui, &mut v.plate),
                    5 => opt_text_cell(ui, &mut v.vin),
                    6 => opt_int_cell(ui, id, &mut v.year),
                    7 => int_cell(ui, id, &mut v.mileage),
                    8 => enum_combo(ui, id, &mut v.energy, EnergyType::ALL, |x| x.label()),
                    9 => enum_combo(ui, id, &mut v.status, VehicleStatus::ALL, |x| x.label()),
                    _ => opt_text_cell(ui, &mut v.notes),
                }, &mut toolbar, &mut panel, &keep),
            Space::Fleet => editable_table_f(ui, "veh-fleet",
                &[("N° parc", 80.0), ("Catégorie", 150.0), ("Marque", 160.0), ("Modèle", 190.0), ("Immatriculation", 120.0), ("VIN", 140.0), ("Année", 70.0), ("Km", 90.0), ("Énergie", 110.0), ("Assises", 70.0), ("Debout", 70.0), ("Norme Euro", 90.0), ("Statut", 120.0)],
                &mut self.data.vehicles, "Ajouter un véhicule", new_vehicle, &mut self.search, veh_filter,
                |ui, id, c, v| match c {
                    0 => opt_text_cell(ui, &mut v.fleet_number),
                    1 => enum_combo(ui, id, &mut v.category, FLEET_CATS, |x| x.label()),
                    2 => { let cat = v.category; suggest_cell(ui, id, &mut v.brand, || catalog::brands(cat), &|_| None) }
                    3 => { let (cat, b) = (v.category, v.brand.clone()); suggest_cell(ui, id, &mut v.model, || catalog::models(cat, b.as_deref()), &|_| None) }
                    4 => opt_text_cell(ui, &mut v.plate),
                    5 => opt_text_cell(ui, &mut v.vin),
                    6 => opt_int_cell(ui, id, &mut v.year),
                    7 => int_cell(ui, id, &mut v.mileage),
                    8 => enum_combo(ui, id, &mut v.energy, EnergyType::ALL, |x| x.label()),
                    9 => opt_int_cell(ui, id, &mut v.seats_sitting),
                    10 => opt_int_cell(ui, id, &mut v.seats_standing),
                    11 => opt_text_cell(ui, &mut v.euro_norm),
                    _ => enum_combo(ui, id, &mut v.status, VehicleStatus::ALL, |x| x.label()),
                }, &mut toolbar, &mut panel, &keep),
        }
        if ui.data_mut(|d| d.remove_temp::<bool>(Id::new("wizard-request"))).unwrap_or(false) { let existing = self.data.vehicles.iter().filter_map(|v| v.fleet_number.clone()).collect();
            self.wizard = Some(super::wizard::VehicleWizard::new(self.data_folder.clone(), if space == Space::Game { super::wizard::Mode::Game } else { super::wizard::Mode::Personal }, existing)); }
        if let Some(oid) = open_options {
            let n = self.data.vehicles.len();
            self.options_for = (0..n).find(|&i| Id::new(("veh-game", i, 7usize)) == oid).map(|i| (i, n));
        }
    }

    fn documents_tab(&mut self, ui: &mut Ui) {
        let vs = self.vehicle_choices();
        let vs2 = vs.clone();
        let first_vehicle = vs.iter().find(|(i, _)| *i != 0).map(|(i, _)| *i).unwrap_or(0);
        let (folder, space) = (self.data_folder.clone(), self.space);
        let mut msg: Option<(String, bool)> = None;
        let mut view: Option<String> = None;
        let mut download: Option<String> = None;
        editable_table(ui, "docs", &[("Véhicule", 230.0), ("Type", 170.0), ("Libellé", 180.0), ("Échéance", 110.0), ("Pièce jointe (PDF, image…)", 520.0)],
            &mut self.data.documents, "Ajouter un document", { let first = first_vehicle; move || VehicleDocument { vehicle_id: first, ..VehicleDocument::default() } },
            &mut self.search, |x, q| veh_match(&vs2, x.vehicle_id, q) || contains_opt(&x.label, q) || contains(x.doc_type.label(), q),
            |ui, id, c, d| match c {
                0 => vehicle_combo(ui, id, &mut d.vehicle_id, &vs),
                1 => enum_combo(ui, id, &mut d.doc_type, DocumentType::ALL, |x| x.label()),
                2 => opt_text_cell(ui, &mut d.label),
                3 => opt_date_cell(ui, id, &mut d.due_date),
                _ => {
                    if ui.small_button("Joindre…").on_hover_text("Copie le fichier (PDF, image…) dans le dossier de données de Parcora").clicked() {
                        if let Some(src) = system::pick_file("", &[], None) {
                            match attachments::attach(&folder, space, &src, chrono::Local::now().naive_local()) {
                                Ok(rel) => { d.file_path = Some(rel.clone()); msg = Some(("Pièce jointe copiée dans le dossier de données.".into(), false)); view = Some(rel); }
                                Err(e) => msg = Some((format!("Pièce jointe impossible : {e}"), true)),
                            }
                        }
                    }
                    if let Some(p) = d.file_path.clone() {
                        let missing = !attachments::resolve(&folder, &p).exists();
                        let name = attachments::display_name(&p);
                        ui.label(if missing { format!("{name} (introuvable)") } else { name }).on_hover_text(p.as_str());
                        if !missing {
                            if ui.small_button("Consulter").on_hover_text("Ouvre le document dans une fenêtre séparée").clicked() { view = Some(p.clone()); }
                            if ui.small_button("Télécharger").on_hover_text("Enregistre une copie à l'endroit de votre choix").clicked() { download = Some(p.clone()); }
                        }
                        if ui.small_button("×").on_hover_text("Retirer la pièce jointe (le fichier copié est conservé)").clicked() { d.file_path = None; }
                    }
                }
            });
        if let Some((m, e)) = msg { self.status = m; self.status_is_error = e; }
        if let Some(rel) = view { self.open_preview(&rel); }
        if let Some(rel) = download { self.download_attachment(&rel); }
    }

    fn open_preview(&mut self, rel: &str) {
        let path = attachments::resolve(&self.data_folder, rel);
        let kind = preview::kind_of(rel);
        let name = attachments::display_name(rel);
        let mut p = DocPreview { rel: rel.to_string(), path: path.clone(), name, kind, data: Default::default(), pages: 1, page: 0, zoom: 0.75, cache: Default::default(), error: None };
        match std::fs::read(&path) {
            Ok(bytes) => {
                p.data = std::sync::Arc::new(bytes);
                if kind == preview::Kind::Pdf { match preview::page_count(&p.data) { Ok(n) => p.pages = n.max(1), Err(e) => p.error = Some(e) } }
            }
            Err(e) => p.error = Some(format!("Lecture impossible : {e}")),
        }
        self.preview = Some(p);
    }

    fn download_attachment(&mut self, rel: &str) {
        let src = attachments::resolve(&self.data_folder, rel);
        let name = attachments::display_name(rel);
        let ext = std::path::Path::new(&name).extension().map(|e| e.to_string_lossy().into_owned()).unwrap_or_else(|| "*".into());
        let Some(dest) = system::save_file(&name, "Document", &ext) else { return };
        match std::fs::copy(&src, &dest) {
            Ok(_) => { self.status_is_error = false; self.status = format!("Document enregistré : {}", dest.display()); }
            Err(e) => { self.status_is_error = true; self.status = format!("Téléchargement impossible : {e}"); }
        }
    }

    /// Aperçu du document dans sa propre fenêtre (pages du PDF, zoom, téléchargement).
    fn preview_window(&mut self, ctx: &egui::Context) {
        let Some(p) = self.preview.as_mut() else { return };
        let mut close = false; let mut download = false; let mut open_ext = false;
        let title = format!("Parcora - {}", p.name);
        let builder = egui::ViewportBuilder::default().with_title(title.clone()).with_inner_size([900.0, 780.0]).with_min_inner_size([420.0, 320.0]);
        let mut content = |ui: &mut Ui, p: &mut DocPreview| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&p.name).strong());
                if p.kind == preview::Kind::Pdf && p.pages > 1 {
                    if ui.add_enabled(p.page > 0, egui::Button::new("◀")).clicked() { p.page -= 1; }
                    ui.label(format!("Page {} / {}", p.page + 1, p.pages));
                    if ui.add_enabled(p.page + 1 < p.pages, egui::Button::new("▶")).clicked() { p.page += 1; }
                }
                if p.kind != preview::Kind::Other {
                    if ui.small_button("−").on_hover_text("Réduire").clicked() { p.zoom = (p.zoom - 0.25).max(0.5); }
                    ui.label(format!("{:.0} %", p.zoom * 100.0));
                    if ui.small_button("+").on_hover_text("Agrandir").clicked() { p.zoom = (p.zoom + 0.25).min(3.0); }
                }
                if ui.button("Télécharger").clicked() { download = true; }
                if ui.button("Ouvrir avec Windows").clicked() { open_ext = true; }
            });
            ui.separator();
            if let Some(e) = &p.error { ui.colored_label(Color32::from_rgb(0xC0, 0x39, 0x2B), e); return; }
            let width = ui.available_width();
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                let key = format!("bytes://doc-{:x}-{}", { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); p.rel.hash(&mut h); h.finish() }, p.page);
                match p.kind {
                    preview::Kind::Pdf => {
                        if !p.cache.contains_key(&p.page) {
                            match preview::render_page(&p.data, p.page, 2.0) { Ok(png) => { p.cache.insert(p.page, png.into()); } Err(e) => { p.error = Some(e); return; } }
                        }
                        let bytes = p.cache[&p.page].clone();
                        show_scaled(ui, key, bytes, (width - 24.0) * p.zoom);
                    }
                    preview::Kind::Image => { show_scaled(ui, key, p.data.as_slice().into(), (width - 24.0) * p.zoom); }
                    preview::Kind::Other => { ui.label("Aperçu indisponible pour ce type de fichier : utilisez « Ouvrir avec Windows » ou « Télécharger »."); }
                }
            });
        };
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("parcora-document"), builder, |ctx, class| {
            if class == egui::ViewportClass::Embedded {
                // plateforme sans multi-fenêtres : repli en fenêtre flottante
                let mut open = true;
                egui::Window::new(title.clone()).open(&mut open).default_size([760.0, 600.0]).show(ctx, |ui| content(ui, p));
                if !open { close = true; }
            } else {
                egui::CentralPanel::default().show(ctx, |ui| content(ui, p));
                if ctx.input(|i| i.viewport().close_requested()) { close = true; }
            }
        });
        if open_ext { system::open_path(&p.path); }
        let rel = p.rel.clone();
        if close { self.preview = None; }
        if download { self.download_attachment(&rel); }
    }

    fn plans_tab(&mut self, ui: &mut Ui) {
        let vs = self.vehicle_choices();
        let vs2 = vs.clone();
        let first_vehicle = vs.iter().find(|(i, _)| *i != 0).map(|(i, _)| *i).unwrap_or(0);
        let new_plan = move || MaintenancePlan { vehicle_id: first_vehicle, ..MaintenancePlan::default() };
        if self.space == Space::Personal {
            // un seul tableau : entretien à prévoir et entretiens réalisés (date, km, coût, atelier)
            editable_table(ui, "plans-perso", &[("Véhicule", 230.0), ("Entretien", 220.0), ("Tous les (km)", 110.0), ("Tous les (jours)", 120.0), ("Dernière fois (date)", 140.0), ("Dernière fois (km)", 130.0), ("Coût (€)", 90.0), ("Atelier", 160.0)],
                &mut self.data.plans, "Ajouter un entretien", new_plan, &mut self.search, |x, q| veh_match(&vs2, x.vehicle_id, q) || contains(&x.task, q) || contains_opt(&x.workshop, q),
                |ui, id, c, p| match c {
                    0 => vehicle_combo(ui, id, &mut p.vehicle_id, &vs),
                    1 => text_cell(ui, &mut p.task),
                    2 => opt_int_cell(ui, id, &mut p.every_km),
                    3 => opt_int_cell(ui, id, &mut p.every_days),
                    4 => opt_date_cell(ui, id, &mut p.last_done_date),
                    5 => opt_int_cell(ui, id, &mut p.last_done_km),
                    6 => opt_f64_cell(ui, id, &mut p.cost),
                    _ => opt_text_cell(ui, &mut p.workshop),
                });
            return;
        }
        editable_table(ui, "plans", &[("Véhicule", 230.0), ("Tâche", 200.0), ("Tous les (km)", 110.0), ("Tous les (jours)", 120.0), ("Dernière fois (date)", 140.0), ("Dernière fois (km)", 130.0)],
            &mut self.data.plans, "Ajouter une tâche d'entretien", new_plan,
            &mut self.search, |x, q| veh_match(&vs2, x.vehicle_id, q),
            |ui, id, c, p| match c {
                0 => vehicle_combo(ui, id, &mut p.vehicle_id, &vs),
                1 => text_cell(ui, &mut p.task),
                2 => opt_int_cell(ui, id, &mut p.every_km),
                3 => opt_int_cell(ui, id, &mut p.every_days),
                4 => opt_date_cell(ui, id, &mut p.last_done_date),
                _ => opt_int_cell(ui, id, &mut p.last_done_km),
            });
    }

    fn interventions_tab(&mut self, ui: &mut Ui) {
        let vs = self.vehicle_choices();
        let vs2 = vs.clone();
        let first_vehicle = vs.iter().find(|(i, _)| *i != 0).map(|(i, _)| *i).unwrap_or(0);
        editable_table(ui, "inter", &[("Véhicule", 230.0), ("Date", 110.0), ("Type", 110.0), ("Description", 240.0), ("Atelier", 140.0), ("Coût (€)", 90.0), ("Km", 90.0), ("Immobilisation (j)", 130.0)],
            &mut self.data.interventions, "Ajouter une intervention", { let first = first_vehicle; move || Intervention { vehicle_id: first, ..Intervention::default() } },
            &mut self.search, |x, q| veh_match(&vs2, x.vehicle_id, q),
            |ui, id, c, i| match c {
                0 => vehicle_combo(ui, id, &mut i.vehicle_id, &vs),
                1 => date_cell(ui, id, &mut i.date),
                2 => enum_combo(ui, id, &mut i.kind, InterventionType::ALL, |x| x.label()),
                3 => text_cell(ui, &mut i.description),
                4 => opt_text_cell(ui, &mut i.workshop),
                5 => f64_cell(ui, id, &mut i.cost),
                6 => opt_int_cell(ui, id, &mut i.mileage),
                _ => int_cell(ui, id, &mut i.downtime_days),
            });
    }

    fn fuel_tab(&mut self, ui: &mut Ui) {
        let vs = self.vehicle_choices();
        let vs2 = vs.clone();
        let first_vehicle = vs.iter().find(|(i, _)| *i != 0).map(|(i, _)| *i).unwrap_or(0);
        editable_table(ui, "fuel", &[("Véhicule", 230.0), ("Date", 110.0), ("Quantité (L / kWh / kg)", 160.0), ("Montant (€)", 100.0), ("Km", 90.0), ("Plein complet", 110.0)],
            &mut self.data.fuel, "Ajouter un plein", { let first = first_vehicle; move || FuelEntry { vehicle_id: first, ..FuelEntry::default() } },
            &mut self.search, |x, q| veh_match(&vs2, x.vehicle_id, q),
            |ui, id, c, f| match c {
                0 => vehicle_combo(ui, id, &mut f.vehicle_id, &vs),
                1 => date_cell(ui, id, &mut f.date),
                2 => f64_cell(ui, id, &mut f.quantity),
                3 => f64_cell(ui, id, &mut f.amount),
                4 => int_cell(ui, id, &mut f.mileage),
                _ => { ui.checkbox(&mut f.full_tank, ""); }
            });
    }

    fn breakdowns_tab(&mut self, ui: &mut Ui) {
        let vs = self.vehicle_choices();
        let vs2 = vs.clone();
        let first_vehicle = vs.iter().find(|(i, _)| *i != 0).map(|(i, _)| *i).unwrap_or(0);
        editable_table(ui, "breakdowns", &[("Véhicule", 230.0), ("Date", 110.0), ("Description", 320.0), ("Statut", 120.0), ("Résolue le", 110.0)],
            &mut self.data.breakdowns, "Déclarer une panne", { let first = first_vehicle; move || Breakdown { vehicle_id: first, ..Breakdown::default() } },
            &mut self.search, |x, q| veh_match(&vs2, x.vehicle_id, q),
            |ui, id, c, b| match c {
                0 => vehicle_combo(ui, id, &mut b.vehicle_id, &vs),
                1 => date_cell(ui, id, &mut b.date),
                2 => text_cell(ui, &mut b.description),
                3 => enum_combo(ui, id, &mut b.status, BreakdownStatus::ALL, |x| x.label()),
                _ => opt_date_cell(ui, id, &mut b.resolved_date),
            });
    }

    // ---------- échéances ----------
    fn alerts_tab(&mut self, ui: &mut Ui, settings: &AppSettings, pal: &Palette) {
        let list = alerts::compute(&self.data, today(), settings.warn_days, settings.warn_km);
        if list.is_empty() { ui.label("Aucune échéance proche ou dépassée."); return; }
        let widths = [260.0, 320.0, 110.0, 100.0, 160.0];
        TableBuilder::new(ui).striped(false).cell_layout(Layout::left_to_right(Align::Center))
            .column(Column::exact(widths[0])).column(Column::exact(widths[1])).column(Column::exact(widths[2])).column(Column::exact(widths[3])).column(Column::remainder())
            .header(26.0, |mut h| { for t in ["Véhicule", "Échéance", "Date", "Km", "Statut"] { h.col(|ui| { ui.strong(t); }); } })
            .body(|body| body.rows(26.0, list.len(), |mut row| {
                let a: &Alert = &list[row.index()];
                let bg = if a.level == AlertLevel::Overdue { pal.danger_soft } else { pal.warn_soft };
                let texts = [a.vehicle_name.clone(), a.what.clone(), a.due_date.map(fmt_date).unwrap_or_default(), a.due_km.map(|k| k.to_string()).unwrap_or_default(), a.state_text()];
                for t in texts { row.col(|ui| { ui.painter().rect_filled(ui.max_rect().expand2(egui::vec2(4.0, 1.0)), 0.0, bg); ui.label(t); }); }
            }));
    }

    // ---------- tableau de bord ----------
    fn dashboard_tab(&mut self, ui: &mut Ui, settings: &AppSettings, pal: &Palette) {
        let vs = &self.data.vehicles;
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                tile(ui, pal, "Véhicules", vs.len().to_string(), false);
                if self.space != Space::Game { tile(ui, pal, "En service", vs.iter().filter(|v| v.status == VehicleStatus::InService).count().to_string(), false); }
                if self.space == Space::Game {
                    tile(ui, pal, "Places totales", vs.iter().map(|v| v.seats_sitting.unwrap_or(0)).sum::<i64>().to_string(), false);
                } else {
                    let n_alerts = alerts::compute(&self.data, today(), settings.warn_days, settings.warn_km).len();
                    let total: f64 = vs.iter().map(|v| { let c = costs::for_vehicle(&self.data, v.id, None, None); c.fuel + c.maintenance }).sum();
                    tile(ui, pal, "Immobilisés", vs.iter().filter(|v| v.status == VehicleStatus::Immobilised).count().to_string(), false);
                    tile(ui, pal, "Alertes", n_alerts.to_string(), n_alerts > 0);
                    tile(ui, pal, "Coûts cumulés", money(total), false);
                }
            });
            if self.space == Space::Game {
                heading(ui, "Répartition par carburant");
                bars(ui, count_by(vs.iter().map(|v| v.energy.label())), |x| format!("{x:.0}"));
                heading(ui, "Répartition par marque");
                bars(ui, count_by(vs.iter().map(|v| v.brand.as_deref().filter(|b| !b.trim().is_empty()).unwrap_or("Non renseignée"))), |x| format!("{x:.0}"));
                heading(ui, "Répartition par modèle");
                bars(ui, count_by(vs.iter().map(|v| v.model.as_deref().filter(|b| !b.trim().is_empty()).unwrap_or("Non renseigné"))), |x| format!("{x:.0}"));
                return;
            }
            heading(ui, "Répartition par catégorie");
            bars(ui, count_by(vs.iter().map(|v| v.category.label())), |x| format!("{x:.0}"));
            heading(ui, "Répartition par statut");
            bars(ui, count_by(vs.iter().map(|v| v.status.label())), |x| format!("{x:.0}"));

            heading(ui, "Coûts mensuels (6 derniers mois)");
            let t = today();
            let first = chrono::NaiveDate::from_ymd_opt(chrono::Datelike::year(&t), chrono::Datelike::month(&t), 1).unwrap();
            let months: Vec<chrono::NaiveDate> = (0..6).rev().map(|i| first.checked_sub_months(chrono::Months::new(i)).unwrap()).collect();
            let data: Vec<(String, f64)> = months.iter().map(|m| {
                use chrono::Datelike;
                let same = |d: chrono::NaiveDate| d.year() == m.year() && d.month() == m.month();
                let sum = self.data.fuel.iter().filter(|f| same(f.date)).map(|f| f.amount).sum::<f64>() + self.data.interventions.iter().filter(|i| same(i.date)).map(|i| i.cost).sum::<f64>()
                    + self.data.plans.iter().filter(|p| p.last_done_date.map_or(false, same)).map(|p| p.cost.unwrap_or(0.0)).sum::<f64>();
                (m.format("%m/%Y").to_string(), sum)
            }).collect();
            bars(ui, data, |x| format!("{x:.0} €"));

            heading(ui, "Coûts par véhicule");
            egui::Grid::new("costs-grid").striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
                for h in ["Véhicule", "Carburant (€)", "Entretien (€)", "Distance (km)", "Conso /100 km", "Coût / km (€)"] { ui.strong(h); }
                ui.end_row();
                for v in vs {
                    let c = costs::for_vehicle(&self.data, v.id, None, None);
                    ui.label(v.display()); ui.label(format!("{:.2}", c.fuel)); ui.label(format!("{:.2}", c.maintenance)); ui.label(c.distance_km.to_string());
                    ui.label(c.consumption_per_100.map(|x| format!("{x:.1}")).unwrap_or("-".into())); ui.label(c.cost_per_km.map(|x| format!("{x:.2}")).unwrap_or("-".into()));
                    ui.end_row();
                }
            });
        });
    }
}

fn count_by<'a>(items: impl Iterator<Item = &'a str>) -> Vec<(String, f64)> {
    let mut m: Vec<(String, f64)> = Vec::new();
    for k in items { match m.iter_mut().find(|(n, _)| n == k) { Some((_, c)) => *c += 1.0, None => m.push((k.to_string(), 1.0)) } }
    m
}

fn money(x: f64) -> String {
    let x = if x.abs() < 0.5 { 0.0 } else { x };
    let s = format!("{:.0}", x.abs()); let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() { if i > 0 && i % 3 == 0 { out.push('\u{a0}'); } out.push(c); }
    format!("{}{} €", if x < 0.0 { "-" } else { "" }, out.chars().rev().collect::<String>())
}

fn heading(ui: &mut Ui, t: &str) { ui.add_space(14.0); ui.label(RichText::new(t).size(16.0).strong()); ui.add_space(4.0); }

fn tile(ui: &mut Ui, pal: &Palette, label: &str, value: String, warn: bool) {
    egui::Frame::none().fill(pal.surface).stroke(egui::Stroke::new(1.0_f32, pal.border)).rounding(8.0).inner_margin(egui::Margin::symmetric(18.0, 12.0)).show(ui, |ui| {
        ui.set_min_width(120.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(label).color(pal.muted));
            ui.label(RichText::new(value).size(26.0).strong().color(if warn { pal.danger } else { theme::SECONDARY }));
        });
    });
}

fn bars(ui: &mut Ui, data: Vec<(String, f64)>, fmt: impl Fn(f64) -> String) {
    if data.is_empty() { ui.label("Aucune donnée."); return; }
    let max = data.iter().map(|d| d.1).fold(0.0001, f64::max);
    let k = ui.data(|d| d.get_temp::<f32>(Id::new("anim-k"))).unwrap_or(1.0);
    for (label, v) in data {
        let v = if v == 0.0 { 0.0 } else { v }; // évite « -0 »
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(170.0, 20.0), Layout::left_to_right(Align::Center), |ui| ui.label(label));
            ui.add(egui::ProgressBar::new((v / max) as f32 * k).desired_width(420.0).fill(theme::SECONDARY).text(fmt(v)));
        });
    }
}

/// Affiche une image à la largeur voulue en gardant ses proportions (sans la réduire pour tenir dans la zone visible : on fait défiler).
fn show_scaled(ui: &mut Ui, key: String, bytes: std::sync::Arc<[u8]>, width: f32) {
    let dims = image::ImageReader::new(std::io::Cursor::new(&bytes[..])).with_guessed_format().ok().and_then(|r| r.into_dimensions().ok());
    let size = match dims { Some((w, h)) if w > 0 => egui::vec2(width, width * h as f32 / w as f32), _ => egui::vec2(width, width) };
    ui.add(egui::Image::from_bytes(key, egui::load::Bytes::Shared(bytes)).fit_to_exact_size(size));
}

fn contains(hay: &str, q: &str) -> bool { hay.to_lowercase().contains(q) }
fn contains_opt(hay: &Option<String>, q: &str) -> bool { hay.as_deref().map_or(false, |h| contains(h, q)) }
fn veh_match(vs: &[(i64, String)], id: i64, q: &str) -> bool { vs.iter().any(|(i, n)| *i == id && contains(n, q)) }

/// Tableau éditable : recherche, bouton d'ajout, suppression confirmée, colonnes redimensionnables.
#[allow(clippy::too_many_arguments)]
fn editable_table<T>(ui: &mut Ui, id: &str, cols: &[(&str, f32)], rows: &mut Vec<T>, add_label: &str, new_row: impl Fn() -> T,
    search: &mut String, matches: impl Fn(&T, &str) -> bool, cell: impl FnMut(&mut Ui, Id, usize, &mut T)) {
    editable_table_f(ui, id, cols, rows, add_label, new_row, search, matches, cell, &mut |_| {}, &mut |_| {}, &|_| true)
}

/// Même tableau avec des filtres : `toolbar` ajoute des boutons à côté de la recherche, `panel` s'affiche sous la barre, `keep` retient les lignes.
fn editable_table_f<T>(ui: &mut Ui, id: &str, cols: &[(&str, f32)], rows: &mut Vec<T>, add_label: &str, new_row: impl Fn() -> T,
    search: &mut String, matches: impl Fn(&T, &str) -> bool, mut cell: impl FnMut(&mut Ui, Id, usize, &mut T),
    toolbar: &mut dyn FnMut(&mut Ui), panel: &mut dyn FnMut(&mut Ui), keep: &dyn Fn(&T) -> bool) {
    let pending_id = Id::new((id, "pending-delete"));
    ui.horizontal(|ui| {
        if ui.button(format!("+ {add_label}")).clicked() {
            // Véhicules personnels : l'ajout passe par l'assistant plein écran
            if id == "veh-perso" || id == "veh-game" { ui.data_mut(|d| d.insert_temp(Id::new("wizard-request"), true)); } else { rows.insert(0, new_row()); search.clear(); }
        }
        ui.add(egui::TextEdit::singleline(search).hint_text("Rechercher…").desired_width(220.0));
        if !search.is_empty() && ui.small_button("×").on_hover_text("Effacer la recherche").clicked() { search.clear(); }
        toolbar(ui);
    });
    panel(ui);
    let q = search.trim().to_lowercase();
    let visible: Vec<usize> = (0..rows.len()).filter(|&i| (q.is_empty() || matches(&rows[i], &q)) && keep(&rows[i])).collect();
    ui.label(if visible.len() == rows.len() { format!("{} ligne(s)", rows.len()) } else { format!("{} ligne(s) sur {}", visible.len(), rows.len()) });
    ui.add_space(2.0);
    let mut delete: Option<usize> = None;
    egui::ScrollArea::horizontal().auto_shrink([false; 2]).show(ui, |ui| {
        let mut tb = TableBuilder::new(ui).striped(true).resizable(true).cell_layout(Layout::left_to_right(Align::Center)).column(Column::exact(30.0));
        for (_, w) in cols { tb = tb.column(Column::initial(*w).at_least(40.0).clip(true)); }
        tb.header(26.0, |mut h| { h.col(|_| {}); for (t, _) in cols { h.col(|ui| { ui.strong(*t); }); } })
            .body(|body| {
                body.rows(30.0, visible.len(), |mut row| {
                    let i = visible[row.index()];
                    row.col(|ui| { if ui.small_button("×").on_hover_text("Supprimer la ligne").clicked() { delete = Some(i); } });
                    for c in 0..cols.len() { row.col(|ui| { cell(ui, Id::new((id, i, c)), c, &mut rows[i]); }); }
                });
            });
    });
    if visible.is_empty() && !rows.is_empty() { ui.label("Aucun résultat pour cette recherche ou ces filtres."); }
    if let Some(i) = delete { ui.data_mut(|d| d.insert_temp(pending_id, i)); }
    if let Some(i) = ui.data_mut(|d| d.get_temp::<usize>(pending_id)) {
        let mut decision: Option<bool> = None;
        egui::Window::new("Supprimer la ligne ?").id(pending_id).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ui.ctx(), |ui| {
            ui.label("Cette suppression sera définitive à l'enregistrement. Pour un véhicule, ses documents, interventions, pleins et pannes sont supprimés aussi.");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(RichText::new("Supprimer").color(Color32::WHITE)).fill(Color32::from_rgb(0xC0, 0x39, 0x2B))).clicked() { decision = Some(true); }
                if ui.button("Annuler").clicked() { decision = Some(false); }
            });
        });
        if let Some(go) = decision {
            ui.data_mut(|d| d.remove::<usize>(pending_id));
            if go && i < rows.len() { rows.remove(i); }
        }
    }
}
