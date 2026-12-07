//! Excel : lecture (import de véhicules) et écriture (exports par espace).

use crate::alerts;
use crate::costs;
use crate::models::*;
use calamine::{open_workbook_auto, Data, Reader};
use chrono::NaiveDate;
use rust_xlsxwriter::{Color, Format, FormatAlign, Workbook};
use std::path::Path;

// ---------- lecture ----------
fn cell_text(c: &Data) -> String {
    match c {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Float(f) => if f.fract() == 0.0 && f.abs() < 1e15 { format!("{}", *f as i64) } else { f.to_string() },
        Data::Int(i) => i.to_string(),
        Data::DateTime(dt) => dt.as_datetime().map(|d| d.format("%d/%m/%Y").to_string()).unwrap_or_default(),
        other => other.to_string(),
    }
}

/// Première feuille d'un classeur .xlsx / .xls / .ods sous forme de lignes de texte.
pub fn read_rows(path: &Path) -> Result<Vec<Vec<String>>, String> {
    let mut wb = open_workbook_auto(path).map_err(|e| format!("Fichier Excel illisible : {e}"))?;
    let range = wb.worksheet_range_at(0).ok_or("Le classeur ne contient aucune feuille.")?.map_err(|e| e.to_string())?;
    Ok(range.rows().map(|r| r.iter().map(cell_text).collect::<Vec<_>>()).filter(|r| r.iter().any(|c| !c.trim().is_empty())).collect())
}

// ---------- tableaux d'export (réutilisés par le PDF) ----------
#[derive(Debug, Clone, PartialEq)]
pub enum Cell { Empty, Text(String), Int(i64), Num(f64), Date(NaiveDate) }

impl Cell {
    pub fn text(&self) -> String {
        match self {
            Cell::Empty => String::new(), Cell::Text(s) => s.clone(), Cell::Int(i) => i.to_string(),
            Cell::Num(n) => format!("{n:.2}"), Cell::Date(d) => d.format("%d/%m/%Y").to_string(),
        }
    }
    pub fn is_number(&self) -> bool { matches!(self, Cell::Int(_) | Cell::Num(_)) }
}

#[derive(Debug, Clone)]
pub struct Sheet { pub name: String, pub headers: Vec<String>, pub rows: Vec<Vec<Cell>> }

fn t(s: &str) -> Cell { if s.trim().is_empty() { Cell::Empty } else { Cell::Text(s.trim().to_string()) } }
fn ot(s: &Option<String>) -> Cell { s.as_deref().map(t).unwrap_or(Cell::Empty) }
fn oi(v: Option<i64>) -> Cell { v.map(Cell::Int).unwrap_or(Cell::Empty) }
fn od(v: Option<NaiveDate>) -> Cell { v.map(Cell::Date).unwrap_or(Cell::Empty) }
fn hs(h: &[&str]) -> Vec<String> { h.iter().map(|s| s.to_string()).collect() }

fn vname(d: &SpaceData, id: i64) -> Cell { Cell::Text(d.vehicle(id).map(|v| v.display()).unwrap_or_else(|| "?".into())) }

pub fn vehicles_sheet(space: Space, d: &SpaceData) -> Sheet {
    let (headers, rows): (Vec<String>, Vec<Vec<Cell>>) = match space {
        Space::Game => (hs(&["N° de parc", "Marque", "Modèle", "Places", "Portes", "Carburant", "Date limite CT", "Options", "Observation"]),
            d.vehicles.iter().map(|v| vec![ot(&v.fleet_number), ot(&v.brand), ot(&v.model), oi(v.seats_sitting), oi(v.doors), t(v.energy.label()), od(v.ct_due), t(&crate::options::summary(&v.options)), ot(&v.notes)]).collect()),
        Space::Personal => (hs(&["Nom", "Marque", "Modèle", "Catégorie", "Immatriculation", "VIN", "Année", "Km", "Énergie", "Statut", "Notes"]),
            d.vehicles.iter().map(|v| vec![t(&v.name), ot(&v.brand), ot(&v.model), t(v.category.label()), ot(&v.plate), ot(&v.vin), oi(v.year), Cell::Int(v.mileage), t(v.energy.label()), t(v.status.label()), ot(&v.notes)]).collect()),
        Space::Fleet => (hs(&["N° parc", "Catégorie", "Marque", "Modèle", "Immatriculation", "VIN", "Année", "Km", "Énergie", "Assises", "Debout", "Norme Euro", "Statut"]),
            d.vehicles.iter().map(|v| vec![ot(&v.fleet_number), t(v.category.label()), ot(&v.brand), ot(&v.model), ot(&v.plate), ot(&v.vin), oi(v.year), Cell::Int(v.mileage), t(v.energy.label()), oi(v.seats_sitting), oi(v.seats_standing), ot(&v.euro_norm), t(v.status.label())]).collect()),
    };
    Sheet { name: "Véhicules".into(), headers, rows }
}

pub fn documents_sheet(d: &SpaceData) -> Sheet {
    Sheet { name: "Documents".into(), headers: hs(&["Véhicule", "Type", "Libellé", "Échéance", "Fichier joint"]),
        rows: d.documents.iter().map(|x| vec![vname(d, x.vehicle_id), t(x.doc_type.label()), ot(&x.label), od(x.due_date), x.file_path.as_deref().map(|p| Cell::Text(crate::attachments::display_name(p))).unwrap_or(Cell::Empty)]).collect() }
}

pub fn plans_sheet(d: &SpaceData) -> Sheet {
    // colonnes « Coût » et « Atelier » uniquement si des entretiens réalisés en comportent (espace Véhicules personnels)
    let extra = d.plans.iter().any(|p| p.cost.is_some() || p.workshop.is_some());
    let mut headers = hs(&["Véhicule", "Tâche", "Tous les (km)", "Tous les (jours)", "Dernière fois (date)", "Dernière fois (km)"]);
    if extra { headers.push("Coût (€)".into()); headers.push("Atelier".into()); }
    let rows = d.plans.iter().map(|x| {
        let mut r = vec![vname(d, x.vehicle_id), t(&x.task), oi(x.every_km), oi(x.every_days), od(x.last_done_date), oi(x.last_done_km)];
        if extra { r.push(x.cost.map(Cell::Num).unwrap_or(Cell::Empty)); r.push(ot(&x.workshop)); }
        r
    }).collect();
    Sheet { name: "Plan d'entretien".into(), headers, rows }
}

pub fn interventions_sheet(d: &SpaceData) -> Sheet {
    let mut v: Vec<&Intervention> = d.interventions.iter().collect(); v.sort_by(|a, b| b.date.cmp(&a.date));
    Sheet { name: "Interventions".into(), headers: hs(&["Véhicule", "Date", "Type", "Description", "Atelier", "Coût (€)", "Km", "Immobilisation (j)"]),
        rows: v.iter().map(|x| vec![vname(d, x.vehicle_id), Cell::Date(x.date), t(x.kind.label()), t(&x.description), ot(&x.workshop), Cell::Num(x.cost), oi(x.mileage), Cell::Int(x.downtime_days)]).collect() }
}

pub fn fuel_sheet(d: &SpaceData) -> Sheet {
    let mut v: Vec<&FuelEntry> = d.fuel.iter().collect(); v.sort_by(|a, b| b.date.cmp(&a.date));
    Sheet { name: "Carburant".into(), headers: hs(&["Véhicule", "Date", "Quantité", "Montant (€)", "Km", "Plein complet"]),
        rows: v.iter().map(|x| vec![vname(d, x.vehicle_id), Cell::Date(x.date), Cell::Num(x.quantity), Cell::Num(x.amount), Cell::Int(x.mileage), t(if x.full_tank { "Oui" } else { "Non" })]).collect() }
}

pub fn breakdowns_sheet(d: &SpaceData) -> Sheet {
    let mut v: Vec<&Breakdown> = d.breakdowns.iter().collect(); v.sort_by(|a, b| b.date.cmp(&a.date));
    Sheet { name: "Pannes".into(), headers: hs(&["Véhicule", "Date", "Description", "Statut", "Résolue le"]),
        rows: v.iter().map(|x| vec![vname(d, x.vehicle_id), Cell::Date(x.date), t(&x.description), t(x.status.label()), od(x.resolved_date)]).collect() }
}

pub fn alerts_sheet(d: &SpaceData, today: NaiveDate, warn_days: i64, warn_km: i64) -> Sheet {
    Sheet { name: "Échéances".into(), headers: hs(&["Véhicule", "Échéance", "Date", "Km", "Statut"]),
        rows: alerts::compute(d, today, warn_days, warn_km).iter().map(|a| vec![t(&a.vehicle_name), t(&a.what), od(a.due_date), oi(a.due_km), t(&a.state_text())]).collect() }
}

pub fn costs_sheet(d: &SpaceData) -> Sheet {
    Sheet { name: "Coûts".into(), headers: hs(&["Véhicule", "Carburant (€)", "Entretien (€)", "Total (€)", "Distance (km)", "Conso /100 km", "Coût / km (€)"]),
        rows: d.vehicles.iter().map(|v| { let c = costs::for_vehicle(d, v.id, None, None);
            vec![Cell::Text(v.display()), Cell::Num(c.fuel), Cell::Num(c.maintenance), Cell::Num(c.fuel + c.maintenance), Cell::Int(c.distance_km),
                 c.consumption_per_100.map(Cell::Num).unwrap_or(Cell::Empty), c.cost_per_km.map(Cell::Num).unwrap_or(Cell::Empty)] }).collect() }
}

/// Toutes les feuilles d'un espace (Excel).
pub fn all_sheets(space: Space, d: &SpaceData, today: NaiveDate, warn_days: i64, warn_km: i64) -> Vec<Sheet> {
    let mut v = vec![vehicles_sheet(space, d)];
    if space != Space::Game {
        v.push(documents_sheet(d)); v.push(plans_sheet(d));
        // Véhicules personnels : pas d'interventions (regroupées dans le plan d'entretien) ni d'échéances (notifications uniquement)
        if space == Space::Fleet { v.push(interventions_sheet(d)); v.push(fuel_sheet(d)); v.push(breakdowns_sheet(d)); v.push(alerts_sheet(d, today, warn_days, warn_km)); }
        v.push(costs_sheet(d));
    }
    v
}

// ---------- écriture ----------
pub fn write_xlsx(path: &Path, sheets: &[Sheet]) -> Result<(), String> {
    let e = |x: rust_xlsxwriter::XlsxError| x.to_string();
    let mut wb = Workbook::new();
    let head = Format::new().set_bold().set_font_color(Color::White).set_background_color(Color::RGB(0x1E4D45)).set_align(FormatAlign::Left);
    let date_f = Format::new().set_num_format("dd/mm/yyyy");
    let money_f = Format::new().set_num_format("#,##0.00");
    for s in sheets {
        let ws = wb.add_worksheet();
        ws.set_name(&s.name.replace(['/', '\\', '?', '*', '[', ']', ':'], "-")).map_err(e)?;
        for (c, h) in s.headers.iter().enumerate() {
            ws.write_with_format(0, c as u16, h.as_str(), &head).map_err(e)?;
            let max = s.rows.iter().map(|r| r.get(c).map(|x| x.text().chars().count()).unwrap_or(0)).max().unwrap_or(0).max(h.chars().count());
            ws.set_column_width(c as u16, (max as f64 + 3.0).clamp(8.0, 50.0)).map_err(e)?;
        }
        for (r, row) in s.rows.iter().enumerate() {
            let r = (r + 1) as u32;
            for (c, cell) in row.iter().enumerate() {
                let c = c as u16;
                match cell {
                    Cell::Empty => {}
                    Cell::Text(x) => { ws.write(r, c, x.as_str()).map_err(e)?; }
                    Cell::Int(x) => { ws.write(r, c, *x as f64).map_err(e)?; }
                    Cell::Num(x) => { ws.write_with_format(r, c, *x, &money_f).map_err(e)?; }
                    Cell::Date(d) => {
                        use chrono::Datelike;
                        let dt = rust_xlsxwriter::ExcelDateTime::from_ymd(d.year() as u16, d.month() as u8, d.day() as u8).map_err(e)?;
                        ws.write_with_format(r, c, &dt, &date_f).map_err(e)?;
                    }
                }
            }
        }
        ws.set_freeze_panes(1, 0).map_err(e)?;
        if !s.rows.is_empty() { ws.autofilter(0, 0, s.rows.len() as u32, (s.headers.len() - 1) as u16).map_err(e)?; }
    }
    wb.save(path).map_err(e)
}
