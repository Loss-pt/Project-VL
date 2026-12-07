//! Rapports PDF : rapport d'un espace et fiche d'un véhicule.

use crate::alerts;
use crate::costs;
use crate::excel::{self, Cell, Sheet};
use crate::models::*;
use chrono::NaiveDate;
use printpdf::*;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

const GREEN: (f32, f32, f32) = (0x1E as f32 / 255.0, 0x4D as f32 / 255.0, 0x45 as f32 / 255.0);
const LIGHT: (f32, f32, f32) = (0xE4 as f32 / 255.0, 0xEB as f32 / 255.0, 0xE8 as f32 / 255.0);

fn rgb(c: (f32, f32, f32)) -> Color { Color::Rgb(Rgb::new(c.0, c.1, c.2, None)) }

/// Les polices PDF intégrées n'ont pas « € » ni les espaces insécables : on remplace.
fn pdf_text(s: &str) -> String { s.replace('€', "EUR").replace(['\u{a0}', '\u{202f}'], " ") }

/// Largeur approximative (mm) d'un texte en Helvetica.
fn est_mm(s: &str, size: f32) -> f32 { s.chars().count() as f32 * size * 0.5 * 0.3528 }

fn fit(s: &str, width_mm: f32, size: f32) -> String {
    let max = ((width_mm - 1.5) / (size * 0.5 * 0.3528)).floor().max(1.0) as usize;
    if s.chars().count() <= max { s.to_string() } else { let mut t: String = s.chars().take(max.saturating_sub(2)).collect(); t.push_str(".."); t }
}

pub struct Pdf {
    doc: PdfDocumentReference,
    font: IndirectFontRef,
    bold: IndirectFontRef,
    layer: PdfLayerReference,
    w: f32, h: f32, margin: f32, y: f32, page_no: u32,
    footer: String,
}

impl Pdf {
    pub fn new(title: &str, landscape: bool, footer: &str) -> Result<Self, String> {
        let (w, h) = if landscape { (297.0, 210.0) } else { (210.0, 297.0) };
        let (doc, p, l) = PdfDocument::new(title, Mm(w), Mm(h), "Page");
        let font = doc.add_builtin_font(BuiltinFont::Helvetica).map_err(|e| e.to_string())?;
        let bold = doc.add_builtin_font(BuiltinFont::HelveticaBold).map_err(|e| e.to_string())?;
        let layer = doc.get_page(p).get_layer(l);
        let mut s = Pdf { doc, font, bold, layer, w, h, margin: 14.0, y: h - 14.0, page_no: 1, footer: footer.to_string() };
        s.draw_footer();
        Ok(s)
    }

    fn draw_footer(&mut self) {
        self.layer.set_fill_color(Color::Rgb(Rgb::new(0.4, 0.4, 0.4, None)));
        let text = pdf_text(&format!("{}  -  page {}", self.footer, self.page_no));
        self.layer.use_text(text, 8.0, Mm(self.margin), Mm(7.0), &self.font);
        self.layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
    }

    fn new_page(&mut self) {
        let (p, l) = self.doc.add_page(Mm(self.w), Mm(self.h), "Page");
        self.layer = self.doc.get_page(p).get_layer(l);
        self.page_no += 1; self.y = self.h - self.margin; self.draw_footer();
    }

    fn ensure(&mut self, needed: f32) { if self.y - needed < self.margin + 6.0 { self.new_page(); } }

    fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: (f32, f32, f32)) {
        self.layer.set_fill_color(rgb(color));
        let pts = vec![(Point::new(Mm(x), Mm(y)), false), (Point::new(Mm(x + w), Mm(y)), false), (Point::new(Mm(x + w), Mm(y + h)), false), (Point::new(Mm(x), Mm(y + h)), false)];
        self.layer.add_polygon(Polygon { rings: vec![pts], mode: path::PaintMode::Fill, winding_order: path::WindingOrder::NonZero });
        self.layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
    }

    pub fn title(&mut self, text: &str, subtitle: &str) {
        self.ensure(20.0);
        self.rect(0.0, self.h - 22.0, self.w, 22.0, GREEN);
        self.layer.set_fill_color(Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None)));
        self.layer.use_text(pdf_text(text), 18.0, Mm(self.margin), Mm(self.h - 12.0), &self.bold);
        self.layer.use_text(pdf_text(subtitle), 9.0, Mm(self.margin), Mm(self.h - 18.0), &self.font);
        self.layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
        self.y = self.h - 32.0;
    }

    pub fn heading(&mut self, text: &str) {
        self.ensure(16.0); self.y -= 4.0;
        self.layer.set_fill_color(rgb(GREEN));
        self.layer.use_text(pdf_text(text), 13.0, Mm(self.margin), Mm(self.y), &self.bold);
        self.layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
        self.y -= 7.0;
    }

    pub fn line(&mut self, text: &str) {
        self.ensure(6.0);
        self.layer.use_text(pdf_text(&fit(text, self.w - 2.0 * self.margin, 10.0)), 10.0, Mm(self.margin), Mm(self.y), &self.font);
        self.y -= 5.5;
    }

    pub fn key_value(&mut self, pairs: &[(&str, String)]) {
        for (k, v) in pairs {
            if v.trim().is_empty() { continue; }
            self.ensure(6.0);
            self.layer.use_text(pdf_text(k), 10.0, Mm(self.margin), Mm(self.y), &self.bold);
            self.layer.use_text(pdf_text(&fit(v, self.w - self.margin * 2.0 - 48.0, 10.0)), 10.0, Mm(self.margin + 48.0), Mm(self.y), &self.font);
            self.y -= 5.5;
        }
        self.y -= 2.0;
    }

    /// Tableau : largeurs proportionnelles au contenu, en-tête répété à chaque page.
    pub fn table(&mut self, headers: &[String], rows: &[Vec<Cell>]) {
        let size = 8.0;
        let total = self.w - 2.0 * self.margin;
        let mut weights: Vec<f32> = headers.iter().enumerate().map(|(c, h)| {
            let m = rows.iter().map(|r| r.get(c).map(|x| x.text().chars().count()).unwrap_or(0)).max().unwrap_or(0).max(h.chars().count());
            (m as f32).clamp(5.0, 34.0)
        }).collect();
        let sum: f32 = weights.iter().sum();
        for w in weights.iter_mut() { *w = *w / sum * total; }

        let header = |s: &mut Pdf| {
            s.ensure(14.0);
            s.rect(s.margin, s.y - 1.8, total, 6.2, LIGHT);
            let mut x = s.margin;
            for (i, h) in headers.iter().enumerate() { s.layer.use_text(pdf_text(&fit(h, weights[i], size)), size, Mm(x + 1.0), Mm(s.y), &s.bold); x += weights[i]; }
            s.y -= 6.0;
        };
        header(self);
        if rows.is_empty() { self.layer.use_text("(aucune donnée)", size, Mm(self.margin + 1.0), Mm(self.y), &self.font); self.y -= 6.0; return; }
        for r in rows {
            if self.y - 5.0 < self.margin + 6.0 { self.new_page(); header(self); }
            let mut x = self.margin;
            for (i, _) in headers.iter().enumerate() {
                let cell = r.get(i).cloned().unwrap_or(Cell::Empty);
                let txt = fit(&cell.text(), weights[i], size);
                let off = if cell.is_number() { (weights[i] - est_mm(&txt, size) - 2.0).max(1.0) } else { 1.0 };
                self.layer.use_text(pdf_text(&txt), size, Mm(x + off), Mm(self.y), &self.font);
                x += weights[i];
            }
            self.y -= 4.6;
        }
        self.y -= 3.0;
    }

    pub fn sheet(&mut self, heading: &str, s: &Sheet) { self.heading(&format!("{heading} ({})", s.rows.len())); self.table(&s.headers, &s.rows); }

    pub fn save(self, path: &Path) -> Result<(), String> {
        let f = File::create(path).map_err(|e| e.to_string())?;
        self.doc.save(&mut BufWriter::new(f)).map_err(|e| e.to_string())
    }
}

fn fr_date(d: NaiveDate) -> String { d.format("%d/%m/%Y").to_string() }

/// Rapport d'un espace : synthèse, véhicules, échéances, coûts (et interventions récentes).
pub fn space_report(path: &Path, space: Space, d: &SpaceData, today: NaiveDate, warn_days: i64, warn_km: i64, version: &str) -> Result<(), String> {
    let mut pdf = Pdf::new(&format!("Parcora - {}", space.label()), true, &format!("Parcora {version} - {}", space.label()))?;
    pdf.title(&format!("Rapport - {}", space.label()), &format!("Établi le {}", fr_date(today)));
    let n_alerts = alerts::compute(d, today, warn_days, warn_km).len();
    let in_service = d.vehicles.iter().filter(|v| v.status == VehicleStatus::InService).count();
    let mut summary = vec![("Véhicules", format!("{} (dont {} en service)", d.vehicles.len(), in_service))];
    if space == Space::Game {
        summary.push(("Places totales", d.vehicles.iter().map(|v| v.seats_sitting.unwrap_or(0)).sum::<i64>().to_string()));
    } else {
        let total: f64 = d.vehicles.iter().map(|v| { let c = costs::for_vehicle(d, v.id, None, None); c.fuel + c.maintenance }).sum();
        summary.push(("Échéances à surveiller", n_alerts.to_string()));
        summary.push(("Coûts cumulés", format!("{total:.0} EUR")));
    }
    pdf.heading("Synthèse");
    pdf.key_value(&summary);
    pdf.sheet("Véhicules", &excel::vehicles_sheet(space, d));
    if space != Space::Game {
        if space == Space::Fleet { pdf.sheet("Échéances", &excel::alerts_sheet(d, today, warn_days, warn_km)); }
        pdf.sheet("Coûts par véhicule", &excel::costs_sheet(d));
        if space == Space::Fleet {
            let mut inter = excel::interventions_sheet(d); inter.rows.truncate(30);
            pdf.sheet("Dernières interventions", &inter);
        } else {
            pdf.sheet("Plan d'entretien", &excel::plans_sheet(d));
        }
    }
    pdf.save(path)
}

/// Fiche d'un véhicule : identité, documents, entretien, interventions, carburant, pannes, coûts.
pub fn vehicle_sheet(path: &Path, space: Space, d: &SpaceData, vehicle_id: i64, today: NaiveDate, version: &str) -> Result<(), String> {
    let v = d.vehicle(vehicle_id).ok_or("Véhicule introuvable.")?;
    let mut pdf = Pdf::new(&format!("Parcora - {}", v.display()), false, &format!("Parcora {version} - fiche véhicule"))?;
    pdf.title(&v.display(), &format!("{} - établie le {}", space.label(), fr_date(today)));
    let s = |o: &Option<String>| o.clone().unwrap_or_default();
    let n = |o: Option<i64>| o.map(|x| x.to_string()).unwrap_or_default();
    pdf.heading("Identification");
    if space == Space::Game {
        pdf.key_value(&[("N° de parc", s(&v.fleet_number)), ("Marque", s(&v.brand)), ("Modèle", s(&v.model)), ("Places", n(v.seats_sitting)), ("Portes", n(v.doors)),
            ("Carburant", v.energy.label().into()), ("Date limite CT", v.ct_due.map(fr_date).unwrap_or_default()), ("Observation", s(&v.notes))]);
        let opts = crate::options::lines(&v.options);
        if !opts.is_empty() {
            pdf.heading("Options");
            let rows: Vec<(&str, String)> = opts.iter().map(|(k, x)| (k.as_str(), x.clone())).collect();
            pdf.key_value(&rows);
        }
        return pdf.save(path);
    }
    pdf.key_value(&[("N° de parc", s(&v.fleet_number)), ("Catégorie", v.category.label().into()), ("Marque", s(&v.brand)), ("Modèle", s(&v.model)),
        ("Immatriculation", s(&v.plate)), ("VIN", s(&v.vin)), ("Année", n(v.year)), ("Kilométrage", format!("{} km", v.mileage)), ("Énergie", v.energy.label().into()),
        ("Places assises", n(v.seats_sitting)), ("Places debout", n(v.seats_standing)), ("Norme Euro", s(&v.euro_norm)), ("Statut", v.status.label().into()),
        ("Prix d'achat", v.purchase_price.map(|p| format!("{p:.0} EUR")).unwrap_or_default()), ("Date d'achat", v.purchase_date.map(fr_date).unwrap_or_default()),
        ("Usure / confort", match (v.wear, v.comfort) { (None, None) => String::new(), (w, c) => format!("{} % / {} %", w.map(|x| x.to_string()).unwrap_or("-".into()), c.map(|x| x.to_string()).unwrap_or("-".into())) }),
        ("Notes", s(&v.notes))]);

    let only = |sheet: Sheet| -> Sheet { Sheet { rows: sheet.rows.into_iter().filter(|r| r.first() == Some(&Cell::Text(v.display()))).collect(), ..sheet } };
    let strip = |mut sheet: Sheet| -> Sheet { sheet.headers.remove(0); for r in sheet.rows.iter_mut() { r.remove(0); } sheet };
    let c = costs::for_vehicle(d, v.id, None, None);
    pdf.heading("Coûts");
    pdf.key_value(&[("Carburant", format!("{:.2} EUR", c.fuel)), ("Entretien", format!("{:.2} EUR", c.maintenance)), ("Distance suivie", format!("{} km", c.distance_km)),
        ("Consommation", c.consumption_per_100.map(|x| format!("{x:.1} /100 km")).unwrap_or_default()), ("Coût au km", c.cost_per_km.map(|x| format!("{x:.2} EUR")).unwrap_or_default())]);
    pdf.sheet("Documents", &strip(only(excel::documents_sheet(d))));
    pdf.sheet("Plan d'entretien", &strip(only(excel::plans_sheet(d))));
    if space == Space::Fleet {
        pdf.sheet("Interventions", &strip(only(excel::interventions_sheet(d))));
        let mut fuel = strip(only(excel::fuel_sheet(d))); fuel.rows.truncate(20);
        pdf.sheet("Carburant (20 derniers pleins)", &fuel);
        pdf.sheet("Pannes", &strip(only(excel::breakdowns_sheet(d))));
    }
    pdf.save(path)
}
