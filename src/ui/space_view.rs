//! Écran d'un espace : onglets éditables, échéances et tableau de bord.

use super::theme::{self, Palette};
use super::{system, widgets::*};
use crate::alerts::{self, Alert, AlertLevel};
use crate::{attachments, catalog, excel, pdf};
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
enum Tab { Owners, Vehicles, Documents, Plans, Interventions, Fuel, Breakdowns, Alerts, Dashboard }

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Owners => "Propriétaires", Tab::Vehicles => "Véhicules", Tab::Documents => "Documents", Tab::Plans => "Plan d'entretien",
            Tab::Interventions => "Interventions", Tab::Fuel => "Carburant", Tab::Breakdowns => "Pannes", Tab::Alerts => "Échéances", Tab::Dashboard => "Tableau de bord",
        }
    }
    fn for_space(s: Space) -> Vec<Tab> {
        match s {
            Space::Game => vec![Tab::Vehicles, Tab::Dashboard],
            Space::Personal => vec![Tab::Owners, Tab::Vehicles, Tab::Documents, Tab::Plans, Tab::Interventions, Tab::Alerts, Tab::Dashboard],
            Space::Fleet => vec![Tab::Vehicles, Tab::Documents, Tab::Plans, Tab::Interventions, Tab::Fuel, Tab::Breakdowns, Tab::Alerts, Tab::Dashboard],
        }
    }
}

pub enum SpaceEvent { None, Back }

enum Export { Excel, Report, Vehicle(i64) }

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
}

const GAME_CATS: &[VehicleCategory] = &[VehicleCategory::UrbanBus, VehicleCategory::ArticulatedBus, VehicleCategory::Midibus, VehicleCategory::Coach, VehicleCategory::ServiceVehicle, VehicleCategory::Other];
const PERSONAL_CATS: &[VehicleCategory] = &[VehicleCategory::Car, VehicleCategory::Motorcycle, VehicleCategory::Van, VehicleCategory::Other];
const FLEET_CATS: &[VehicleCategory] = &[VehicleCategory::UrbanBus, VehicleCategory::ArticulatedBus, VehicleCategory::Midibus, VehicleCategory::Coach, VehicleCategory::ServiceVehicle];

fn default_category(s: Space) -> VehicleCategory { if s == Space::Personal { VehicleCategory::Car } else { VehicleCategory::UrbanBus } }

impl SpaceView {
    pub fn open(store: &SpaceStore, space: Space) -> Result<Self, String> {
        let conn = store.open(space)?;
        let data = db::load_all(&conn)?;
        Ok(Self { space, conn, data_folder: store.folder.clone(), data, tab: Tab::Vehicles, status: String::new(), status_is_error: false, last_save: Instant::now(), import: None })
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

        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) { self.save(); }
        if self.last_save.elapsed() > Duration::from_secs(30) { self.save(); }
        ctx.request_repaint_after(Duration::from_secs(5));

        ui.horizontal(|ui| {
            if ui.button("« Accueil").clicked() { self.save(); event = SpaceEvent::Back; }
            ui.label(RichText::new(self.space.label()).size(22.0).strong());
            if ui.add(egui::Button::new(RichText::new("Enregistrer").color(Color32::WHITE)).fill(theme::PRIMARY)).on_hover_text("Ctrl+S").clicked() { self.save(); }
            if ui.button("Importer (CSV / Excel)…").clicked() { self.pick_import(); }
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
        if self.tab != previous { self.save(); }
        ui.separator();

        match self.tab {
            Tab::Owners => self.owners_tab(ui),
            Tab::Vehicles => self.vehicles_tab(ui),
            Tab::Documents => self.documents_tab(ui),
            Tab::Plans => self.plans_tab(ui),
            Tab::Interventions => self.interventions_tab(ui),
            Tab::Fuel => self.fuel_tab(ui),
            Tab::Breakdowns => self.breakdowns_tab(ui),
            Tab::Alerts => self.alerts_tab(ui, settings, &pal),
            Tab::Dashboard => self.dashboard_tab(ui, settings, &pal),
        }

        self.import_window(ctx);
        event
    }

    // ---------- import CSV / Excel ----------
    fn pick_import(&mut self) {
        let Some(path) = system::pick_file("Fichiers CSV ou Excel", &["csv", "txt", "xlsx", "xls", "ods"], None) else {
            self.status = "Aucun fichier choisi (le sélecteur de fichiers n'est disponible que sous Windows).".into(); self.status_is_error = false; return;
        };
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let result = if matches!(ext.as_str(), "xlsx" | "xls" | "ods") {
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

    fn import_window(&mut self, ctx: &egui::Context) {
        let Some(r) = &self.import else { return };
        let (n, errors) = (r.vehicles.len(), r.errors.clone());
        let mut decision: Option<bool> = None;
        egui::Window::new("Import CSV").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.label(format!("{n} véhicule(s) prêt(s) à être importés."));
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
                let k = r.vehicles.len();
                for v in r.vehicles { self.data.vehicles.push(v); }
                if self.save() { self.status = format!("{k} véhicule(s) importé(s)."); }
            }
        }
    }

    // ---------- onglets éditables ----------
    fn vehicle_choices(&self) -> Vec<(i64, String)> { self.data.vehicles.iter().map(|v| (v.id, v.display())).collect() }
    fn owner_choices(&self) -> Vec<(i64, String)> { self.data.owners.iter().map(|o| (o.id, if o.name.trim().is_empty() { format!("Propriétaire {}", o.id) } else { o.name.clone() })).collect() }

    fn owners_tab(&mut self, ui: &mut Ui) {
        editable_table(ui, "owners", &[("Nom", 240.0), ("Contact", 300.0)], &mut self.data.owners, "Ajouter un propriétaire", Owner::default,
            |ui, _id, c, o| match c { 0 => text_cell(ui, &mut o.name), _ => opt_text_cell(ui, &mut o.contact) });
    }

    fn vehicles_tab(&mut self, ui: &mut Ui) {
        let space = self.space;
        let owners = self.owner_choices();
        let new_vehicle = move || Vehicle { category: default_category(space), ..Vehicle::default() };
        match space {
            Space::Game => editable_table(ui, "veh-game",
                &[("Catégorie", 150.0), ("Marque", 160.0), ("Modèle", 190.0), ("Prix d'achat", 100.0), ("Date d'achat", 110.0), ("Usure %", 70.0), ("Confort %", 80.0), ("Places", 70.0), ("Statut", 120.0), ("Notes", 220.0)],
                &mut self.data.vehicles, "Ajouter un véhicule", new_vehicle,
                |ui, id, c, v| match c {
                    0 => enum_combo(ui, id, &mut v.category, GAME_CATS, |x| x.label()),
                    1 => { let cat = v.category; suggest_cell(ui, id, &mut v.brand, || catalog::brands(cat)) }
                    2 => { let (cat, b) = (v.category, v.brand.clone()); suggest_cell(ui, id, &mut v.model, || catalog::models(cat, b.as_deref())) }
                    3 => opt_f64_cell(ui, id, &mut v.purchase_price),
                    4 => opt_date_cell(ui, id, &mut v.purchase_date),
                    5 => opt_int_cell(ui, id, &mut v.wear),
                    6 => opt_int_cell(ui, id, &mut v.comfort),
                    7 => opt_int_cell(ui, id, &mut v.seats_sitting),
                    8 => enum_combo(ui, id, &mut v.status, VehicleStatus::ALL, |x| x.label()),
                    _ => opt_text_cell(ui, &mut v.notes),
                }),
            Space::Personal => editable_table(ui, "veh-perso",
                &[("Propriétaire", 150.0), ("Nom", 140.0), ("Marque", 110.0), ("Modèle", 120.0), ("Catégorie", 110.0), ("Immatriculation", 120.0), ("VIN", 140.0), ("Année", 70.0), ("Km", 90.0), ("Énergie", 110.0), ("Statut", 120.0), ("Notes", 220.0)],
                &mut self.data.vehicles, "Ajouter un véhicule", new_vehicle,
                |ui, id, c, v| match c {
                    0 => owner_combo(ui, id, &mut v.owner_id, &owners),
                    1 => text_cell(ui, &mut v.name),
                    2 => opt_text_cell(ui, &mut v.brand),
                    3 => opt_text_cell(ui, &mut v.model),
                    4 => enum_combo(ui, id, &mut v.category, PERSONAL_CATS, |x| x.label()),
                    5 => opt_text_cell(ui, &mut v.plate),
                    6 => opt_text_cell(ui, &mut v.vin),
                    7 => opt_int_cell(ui, id, &mut v.year),
                    8 => int_cell(ui, id, &mut v.mileage),
                    9 => enum_combo(ui, id, &mut v.energy, EnergyType::ALL, |x| x.label()),
                    10 => enum_combo(ui, id, &mut v.status, VehicleStatus::ALL, |x| x.label()),
                    _ => opt_text_cell(ui, &mut v.notes),
                }),
            Space::Fleet => editable_table(ui, "veh-fleet",
                &[("N° parc", 80.0), ("Catégorie", 150.0), ("Marque", 160.0), ("Modèle", 190.0), ("Immatriculation", 120.0), ("VIN", 140.0), ("Année", 70.0), ("Km", 90.0), ("Énergie", 110.0), ("Assises", 70.0), ("Debout", 70.0), ("Norme Euro", 90.0), ("Statut", 120.0)],
                &mut self.data.vehicles, "Ajouter un véhicule", new_vehicle,
                |ui, id, c, v| match c {
                    0 => opt_text_cell(ui, &mut v.fleet_number),
                    1 => enum_combo(ui, id, &mut v.category, FLEET_CATS, |x| x.label()),
                    2 => { let cat = v.category; suggest_cell(ui, id, &mut v.brand, || catalog::brands(cat)) }
                    3 => { let (cat, b) = (v.category, v.brand.clone()); suggest_cell(ui, id, &mut v.model, || catalog::models(cat, b.as_deref())) }
                    4 => opt_text_cell(ui, &mut v.plate),
                    5 => opt_text_cell(ui, &mut v.vin),
                    6 => opt_int_cell(ui, id, &mut v.year),
                    7 => int_cell(ui, id, &mut v.mileage),
                    8 => enum_combo(ui, id, &mut v.energy, EnergyType::ALL, |x| x.label()),
                    9 => opt_int_cell(ui, id, &mut v.seats_sitting),
                    10 => opt_int_cell(ui, id, &mut v.seats_standing),
                    11 => opt_text_cell(ui, &mut v.euro_norm),
                    _ => enum_combo(ui, id, &mut v.status, VehicleStatus::ALL, |x| x.label()),
                }),
        }
    }

    fn documents_tab(&mut self, ui: &mut Ui) {
        let vs = self.vehicle_choices();
        let (folder, space) = (self.data_folder.clone(), self.space);
        let mut msg: Option<(String, bool)> = None;
        editable_table(ui, "docs", &[("Véhicule", 230.0), ("Type", 170.0), ("Libellé", 180.0), ("Échéance", 110.0), ("Pièce jointe", 330.0)],
            &mut self.data.documents, "Ajouter un document", VehicleDocument::default,
            |ui, id, c, d| match c {
                0 => vehicle_combo(ui, id, &mut d.vehicle_id, &vs),
                1 => enum_combo(ui, id, &mut d.doc_type, DocumentType::ALL, |x| x.label()),
                2 => opt_text_cell(ui, &mut d.label),
                3 => opt_date_cell(ui, id, &mut d.due_date),
                _ => {
                    if ui.small_button("Joindre…").on_hover_text("Copie le fichier dans le dossier de données de Parcora").clicked() {
                        if let Some(src) = system::pick_file("", &[], None) {
                            match attachments::attach(&folder, space, &src, chrono::Local::now().naive_local()) {
                                Ok(rel) => { d.file_path = Some(rel); msg = Some(("Pièce jointe copiée dans le dossier de données.".into(), false)); }
                                Err(e) => msg = Some((format!("Pièce jointe impossible : {e}"), true)),
                            }
                        }
                    }
                    if let Some(p) = d.file_path.clone() {
                        let missing = !attachments::resolve(&folder, &p).exists();
                        let name = attachments::display_name(&p);
                        let r = ui.link(if missing { format!("{name} (introuvable)") } else { name }).on_hover_text(p.as_str());
                        if r.clicked() && !missing { system::open_path(&attachments::resolve(&folder, &p)); }
                        if ui.small_button("×").on_hover_text("Retirer la pièce jointe (le fichier copié est conservé)").clicked() { d.file_path = None; }
                    }
                }
            });
        if let Some((m, e)) = msg { self.status = m; self.status_is_error = e; }
    }

    fn plans_tab(&mut self, ui: &mut Ui) {
        let vs = self.vehicle_choices();
        editable_table(ui, "plans", &[("Véhicule", 230.0), ("Tâche", 200.0), ("Tous les (km)", 110.0), ("Tous les (jours)", 120.0), ("Dernière fois (date)", 140.0), ("Dernière fois (km)", 130.0)],
            &mut self.data.plans, "Ajouter une tâche d'entretien", MaintenancePlan::default,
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
        editable_table(ui, "inter", &[("Véhicule", 230.0), ("Date", 110.0), ("Type", 110.0), ("Description", 240.0), ("Atelier", 140.0), ("Coût (€)", 90.0), ("Km", 90.0), ("Immobilisation (j)", 130.0)],
            &mut self.data.interventions, "Ajouter une intervention", Intervention::default,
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
        editable_table(ui, "fuel", &[("Véhicule", 230.0), ("Date", 110.0), ("Quantité (L / kWh / kg)", 160.0), ("Montant (€)", 100.0), ("Km", 90.0), ("Plein complet", 110.0)],
            &mut self.data.fuel, "Ajouter un plein", FuelEntry::default,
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
        editable_table(ui, "breakdowns", &[("Véhicule", 230.0), ("Date", 110.0), ("Description", 320.0), ("Statut", 120.0), ("Résolue le", 110.0)],
            &mut self.data.breakdowns, "Déclarer une panne", Breakdown::default,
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
                tile(ui, pal, "En service", vs.iter().filter(|v| v.status == VehicleStatus::InService).count().to_string(), false);
                if self.space == Space::Game {
                    tile(ui, pal, "Valeur du parc", money(vs.iter().map(|v| v.purchase_price.unwrap_or(0.0)).sum()), false);
                } else {
                    let n_alerts = alerts::compute(&self.data, today(), settings.warn_days, settings.warn_km).len();
                    let total: f64 = vs.iter().map(|v| { let c = costs::for_vehicle(&self.data, v.id, None, None); c.fuel + c.maintenance }).sum();
                    tile(ui, pal, "Immobilisés", vs.iter().filter(|v| v.status == VehicleStatus::Immobilised).count().to_string(), false);
                    tile(ui, pal, "Alertes", n_alerts.to_string(), n_alerts > 0);
                    tile(ui, pal, "Coûts cumulés", money(total), false);
                }
            });
            heading(ui, "Répartition par catégorie");
            bars(ui, count_by(vs.iter().map(|v| v.category.label())), |x| format!("{x:.0}"));
            heading(ui, "Répartition par statut");
            bars(ui, count_by(vs.iter().map(|v| v.status.label())), |x| format!("{x:.0}"));

            if self.space == Space::Game {
                heading(ui, "Usure moyenne par catégorie (%)");
                let mut m: Vec<(String, (f64, u32))> = Vec::new();
                for v in vs.iter().filter(|v| v.wear.is_some()) {
                    let k = v.category.label().to_string();
                    match m.iter_mut().find(|(n, _)| *n == k) { Some((_, e)) => { e.0 += v.wear.unwrap() as f64; e.1 += 1; } None => m.push((k, (v.wear.unwrap() as f64, 1))) }
                }
                bars(ui, m.into_iter().map(|(k, (s, n))| (k, s / n as f64)).collect(), |x| format!("{x:.0} %"));
                return;
            }

            heading(ui, "Coûts mensuels (6 derniers mois)");
            let t = today();
            let first = chrono::NaiveDate::from_ymd_opt(chrono::Datelike::year(&t), chrono::Datelike::month(&t), 1).unwrap();
            let months: Vec<chrono::NaiveDate> = (0..6).rev().map(|i| first.checked_sub_months(chrono::Months::new(i)).unwrap()).collect();
            let data: Vec<(String, f64)> = months.iter().map(|m| {
                use chrono::Datelike;
                let same = |d: chrono::NaiveDate| d.year() == m.year() && d.month() == m.month();
                let sum = self.data.fuel.iter().filter(|f| same(f.date)).map(|f| f.amount).sum::<f64>() + self.data.interventions.iter().filter(|i| same(i.date)).map(|i| i.cost).sum::<f64>();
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
    for (label, v) in data {
        let v = if v == 0.0 { 0.0 } else { v }; // évite « -0 »
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(170.0, 20.0), Layout::left_to_right(Align::Center), |ui| ui.label(label));
            ui.add(egui::ProgressBar::new((v / max) as f32).desired_width(420.0).fill(theme::SECONDARY).text(fmt(v)));
        });
    }
}

/// Tableau éditable : bouton d'ajout, suppression par ligne, colonnes redimensionnables.
fn editable_table<T>(ui: &mut Ui, id: &str, cols: &[(&str, f32)], rows: &mut Vec<T>, add_label: &str, new_row: impl Fn() -> T, mut cell: impl FnMut(&mut Ui, Id, usize, &mut T)) {
    ui.horizontal(|ui| {
        if ui.button(format!("+ {add_label}")).clicked() { rows.insert(0, new_row()); }
        ui.label(format!("{} ligne(s)", rows.len()));
    });
    ui.add_space(2.0);
    let mut delete: Option<usize> = None;
    egui::ScrollArea::horizontal().auto_shrink([false; 2]).show(ui, |ui| {
        let mut tb = TableBuilder::new(ui).striped(true).resizable(true).cell_layout(Layout::left_to_right(Align::Center)).column(Column::exact(30.0));
        for (_, w) in cols { tb = tb.column(Column::initial(*w).at_least(40.0).clip(true)); }
        tb.header(26.0, |mut h| { h.col(|_| {}); for (t, _) in cols { h.col(|ui| { ui.strong(*t); }); } })
            .body(|body| {
                let n = rows.len();
                body.rows(30.0, n, |mut row| {
                    let i = row.index();
                    row.col(|ui| { if ui.small_button("×").on_hover_text("Supprimer la ligne").clicked() { delete = Some(i); } });
                    for c in 0..cols.len() { row.col(|ui| { cell(ui, Id::new((id, i, c)), c, &mut rows[i]); }); }
                });
            });
    });
    if let Some(i) = delete { rows.remove(i); }
}
