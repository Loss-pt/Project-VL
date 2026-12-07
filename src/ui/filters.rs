//! Filtres du tableau des véhicules : marque, carburant, catégorie, statut, contrôle technique, places et toutes les options
//! (usine, atelier, SAEIV, girouettes, billettique, personnalisation), comme sur un site marchand.

use crate::models::*;
use crate::options::{self, Kind};
use eframe::egui::{self, Color32, RichText, Ui};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum CtFilter { #[default] Any, Expired, Soon, Missing }

#[derive(Debug, Clone, Default)]
pub struct VehicleFilter {
    pub open: bool,
    brands: BTreeSet<String>,
    energies: Vec<EnergyType>,
    categories: Vec<VehicleCategory>,
    statuses: Vec<VehicleStatus>,
    ct: CtFilter,
    seats_min: String,
    seats_max: String,
    /// Par option : valeurs retenues (choix unique : l'une d'elles ; cases à cocher : toutes).
    options: BTreeMap<String, BTreeSet<String>>,
}

/// Effectifs affichés à côté de chaque choix (calculés sur tous les véhicules).
#[derive(Default)]
pub struct Stats {
    brands: BTreeMap<String, usize>,
    energies: Vec<(EnergyType, usize)>,
    categories: Vec<(VehicleCategory, usize)>,
    statuses: Vec<(VehicleStatus, usize)>,
    options: BTreeMap<(String, String), usize>,
}

/// Valeur spéciale d'un filtre à cases à cocher : « aucun » élément (ex. aucune billettique).
const NONE: &str = "\u{1}aucun";
fn shown(v: &str) -> &str { if v == NONE { "Aucun" } else { v } }

fn norm(s: &str) -> String { s.trim().to_lowercase() }
fn toggle<T: PartialEq + Copy>(v: &mut Vec<T>, x: T) { if let Some(i) = v.iter().position(|y| *y == x) { v.remove(i); } else { v.push(x); } }
fn toggle_set(s: &mut BTreeSet<String>, x: &str) { if !s.remove(x) { s.insert(x.to_string()); } }

impl Stats {
    pub fn compute(vehicles: &[Vehicle]) -> Stats {
        let mut s = Stats::default();
        for v in vehicles {
            if let Some(b) = v.brand.as_deref().map(str::trim).filter(|b| !b.is_empty()) { *s.brands.entry(b.to_string()).or_default() += 1; }
            match s.energies.iter_mut().find(|(e, _)| *e == v.energy) { Some(x) => x.1 += 1, None => s.energies.push((v.energy, 1)) }
            match s.categories.iter_mut().find(|(e, _)| *e == v.category) { Some(x) => x.1 += 1, None => s.categories.push((v.category, 1)) }
            match s.statuses.iter_mut().find(|(e, _)| *e == v.status) { Some(x) => x.1 += 1, None => s.statuses.push((v.status, 1)) }
            for f in options::SECTIONS.iter().flat_map(|sec| sec.fields.iter()) {
                match &f.kind {
                    Kind::Single(_) => if let Some(val) = v.options.get(f.key) { *s.options.entry((f.key.to_string(), val.clone())).or_default() += 1; },
                    Kind::Multi(_) => {
                        let have = options::multi(&v.options, f.key);
                        if have.is_empty() { *s.options.entry((f.key.to_string(), NONE.to_string())).or_default() += 1; }
                        for val in have { *s.options.entry((f.key.to_string(), val)).or_default() += 1; }
                    }
                    _ => {}
                }
            }
        }
        s
    }
    fn has_options(&self) -> bool { !self.options.is_empty() }
}

impl VehicleFilter {
    pub fn active_count(&self) -> usize {
        self.brands.len() + self.energies.len() + self.categories.len() + self.statuses.len() + (self.ct != CtFilter::Any) as usize
            + !self.seats_min.trim().is_empty() as usize + !self.seats_max.trim().is_empty() as usize + self.options.values().map(|s| s.len()).sum::<usize>()
    }
    pub fn is_active(&self) -> bool { self.active_count() > 0 }
    pub fn clear(&mut self) { let open = self.open; *self = Self::default(); self.open = open; }

    pub fn matches(&self, v: &Vehicle) -> bool {
        if !self.brands.is_empty() && !v.brand.as_deref().map_or(false, |b| self.brands.iter().any(|x| norm(x) == norm(b))) { return false; }
        if !self.energies.is_empty() && !self.energies.contains(&v.energy) { return false; }
        if !self.categories.is_empty() && !self.categories.contains(&v.category) { return false; }
        if !self.statuses.is_empty() && !self.statuses.contains(&v.status) { return false; }
        let today = today();
        match self.ct {
            CtFilter::Any => {}
            CtFilter::Expired => if !v.ct_due.map_or(false, |d| d < today) { return false; },
            CtFilter::Soon => if !v.ct_due.map_or(false, |d| d >= today && (d - today).num_days() <= 30) { return false; },
            CtFilter::Missing => if v.ct_due.is_some() { return false; },
        }
        if let Ok(n) = self.seats_min.trim().parse::<i64>() { if !v.seats_sitting.map_or(false, |s| s >= n) { return false; } }
        if let Ok(n) = self.seats_max.trim().parse::<i64>() { if !v.seats_sitting.map_or(false, |s| s <= n) { return false; } }
        for (key, wanted) in &self.options {
            if wanted.is_empty() { continue; }
            match options::field(key).map(|f| &f.kind) {
                Some(Kind::Multi(_)) => {
                    let have = options::multi(&v.options, key);
                    if wanted.contains(NONE) { if !have.is_empty() { return false; } }
                    else if !wanted.iter().all(|w| have.contains(w)) { return false; }
                }
                _ => if !v.options.get(key).map_or(false, |x| wanted.contains(x)) { return false; },
            }
        }
        true
    }

    /// Résumé des filtres actifs, chacun retirable d'un clic.
    fn active_labels(&self) -> Vec<(String, Tag)> {
        let mut out = Vec::new();
        for b in &self.brands { out.push((format!("Marque : {b}"), Tag::Brand(b.clone()))); }
        for e in &self.energies { out.push((format!("Carburant : {}", e.label()), Tag::Energy(*e))); }
        for c in &self.categories { out.push((format!("Catégorie : {}", c.label()), Tag::Category(*c))); }
        for s in &self.statuses { out.push((format!("Statut : {}", s.label()), Tag::Status(*s))); }
        match self.ct { CtFilter::Any => {} CtFilter::Expired => out.push(("CT échu".into(), Tag::Ct)), CtFilter::Soon => out.push(("CT dans les 30 jours".into(), Tag::Ct)), CtFilter::Missing => out.push(("CT non renseigné".into(), Tag::Ct)) }
        if !self.seats_min.trim().is_empty() { out.push((format!("Places ≥ {}", self.seats_min.trim()), Tag::SeatsMin)); }
        if !self.seats_max.trim().is_empty() { out.push((format!("Places ≤ {}", self.seats_max.trim()), Tag::SeatsMax)); }
        for (k, vals) in &self.options {
            let label = options::field(k).map(|f| f.label).unwrap_or(k);
            for v in vals { out.push((format!("{} : {}", field_title(k, label), shown(v)), Tag::Option(k.clone(), v.clone()))); }
        }
        out
    }

    fn remove(&mut self, t: &Tag) {
        match t {
            Tag::Brand(b) => { self.brands.remove(b); }
            Tag::Energy(e) => self.energies.retain(|x| x != e),
            Tag::Category(c) => self.categories.retain(|x| x != c),
            Tag::Status(s) => self.statuses.retain(|x| x != s),
            Tag::Ct => self.ct = CtFilter::Any,
            Tag::SeatsMin => self.seats_min.clear(),
            Tag::SeatsMax => self.seats_max.clear(),
            Tag::Option(k, v) => { if let Some(s) = self.options.get_mut(k) { s.remove(v); if s.is_empty() { self.options.remove(k); } } }
        }
    }

    /// Bouton « Filtres » de la barre d'outils.
    pub fn button(&mut self, ui: &mut Ui) {
        let n = self.active_count();
        let text = if n > 0 { format!("Filtres ({n})") } else { "Filtres".to_string() };
        let label = if self.open { format!("{text} : masquer") } else { text };
        let b = egui::Button::new(if n > 0 { RichText::new(label).color(Color32::WHITE) } else { RichText::new(label) });
        if ui.add(if n > 0 { b.fill(super::theme::PRIMARY) } else { b }).on_hover_text("Filtrer par marque, carburant, CT, places et par option").clicked() { self.open = !self.open; }
    }

    /// Panneau de filtres (sous la barre de recherche) et filtres actifs.
    pub fn panel(&mut self, ui: &mut Ui, stats: &Stats) {
        let before = (self.active_count(), format!("{:?}{:?}{:?}{:?}{:?}{}{}", self.brands, self.energies, self.categories, self.statuses, self.options, self.seats_min, self.seats_max), self.ct);
        let labels = self.active_labels();
        if !labels.is_empty() {
            let (mut remove, mut clear_all): (Option<Tag>, bool) = (None, false);
            ui.horizontal_wrapped(|ui| {
                for (text, tag) in &labels { if ui.small_button(format!("{text}  ×")).on_hover_text("Retirer ce filtre").clicked() { remove = Some(tag.clone()); } }
                if ui.small_button("Tout effacer").clicked() { clear_all = true; }
            });
            if clear_all { self.clear(); } else if let Some(t) = remove { self.remove(&t); }
        }
        if self.open {
            egui::Frame::group(ui.style()).show(ui, |ui| {
              ui.set_width(ui.available_width());
              egui::ScrollArea::vertical().id_salt("flt-scroll").max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.label(RichText::new("Véhicule").strong());
                row(ui, "Marque", |ui| for (b, n) in &stats.brands { if chip(ui, &format!("{b} ({n})"), self.brands.contains(b)) { toggle_set(&mut self.brands, b); } });
                row(ui, "Carburant", |ui| for (e, n) in &stats.energies { if chip(ui, &format!("{} ({n})", e.label()), self.energies.contains(e)) { toggle(&mut self.energies, *e); } });
                row(ui, "Catégorie", |ui| for (c, n) in &stats.categories { if chip(ui, &format!("{} ({n})", c.label()), self.categories.contains(c)) { toggle(&mut self.categories, *c); } });
                row(ui, "Statut", |ui| for (s, n) in &stats.statuses { if chip(ui, &format!("{} ({n})", s.label()), self.statuses.contains(s)) { toggle(&mut self.statuses, *s); } });
                row(ui, "Contrôle technique", |ui| {
                    for (v, t) in [(CtFilter::Any, "Tous"), (CtFilter::Expired, "Échu"), (CtFilter::Soon, "Dans les 30 jours"), (CtFilter::Missing, "Non renseigné")] { if chip(ui, t, self.ct == v) { self.ct = v; } }
                });
                row(ui, "Places", |ui| {
                    ui.label("de"); ui.add(egui::TextEdit::singleline(&mut self.seats_min).desired_width(44.0).id_salt("flt-seats-min"));
                    ui.label("à"); ui.add(egui::TextEdit::singleline(&mut self.seats_max).desired_width(44.0).id_salt("flt-seats-max"));
                });
                if stats.has_options() {
                    ui.add_space(6.0);
                    ui.label(RichText::new("Options").strong());
                    for sec in options::SECTIONS {
                        let fields: Vec<&options::Field> = sec.fields.iter().filter(|f| matches!(f.kind, Kind::Single(_) | Kind::Multi(_))).collect();
                        let used = fields.iter().any(|f| self.options.get(f.key).map_or(false, |s| !s.is_empty()));
                        egui::CollapsingHeader::new(sec.title).id_salt(("flt-sec", sec.title)).default_open(used || sec.title == "Option d'usine").open(if used { Some(true) } else { None }).show(ui, |ui| {
                            for f in fields {
                                let mut vals: Vec<(&String, usize)> = stats.options.iter().filter(|((k, _), _)| k == f.key).map(|((_, v), n)| (v, *n)).collect();
                                // ordre de la liste du logiciel quand le choix y figure
                                let known: &[&str] = match &f.kind { Kind::Single(l) | Kind::Multi(l) => l, _ => &[] };
                                vals.sort_by_key(|(v, _)| if v.as_str() == NONE { 0 } else { known.iter().position(|k| k == v).map_or(usize::MAX, |p| p + 1) });
                                if vals.is_empty() { continue; }
                                row(ui, f.label, |ui| for (v, n) in vals {
                                    let sel = self.options.get(f.key).map_or(false, |s| s.contains(v));
                                    if chip(ui, &format!("{} ({n})", shown(v)), sel) {
                                        let set = self.options.entry(f.key.to_string()).or_default();
                                        // « Aucun » exclut les autres choix de la même option, et inversement
                                        if v.as_str() == NONE { if !set.remove(NONE) { set.clear(); set.insert(NONE.to_string()); } }
                                        else { set.remove(NONE); toggle_set(set, v); }
                                        if set.is_empty() { self.options.remove(f.key); }
                                    }
                                });
                            }
                        });
                    }
                }
              });
            });
        }
        let after = (self.active_count(), format!("{:?}{:?}{:?}{:?}{:?}{}{}", self.brands, self.energies, self.categories, self.statuses, self.options, self.seats_min, self.seats_max), self.ct);
        if before != after { ui.ctx().request_repaint(); }
    }
}

#[derive(Debug, Clone)]
enum Tag { Brand(String), Energy(EnergyType), Category(VehicleCategory), Status(VehicleStatus), Ct, SeatsMin, SeatsMax, Option(String, String) }

fn field_title(key: &str, label: &str) -> String {
    match key { "atelier" => "Atelier".into(), "saeiv" => "SAEIV".into(), "billettique" => "Billettique".into(), _ => label.to_string() }
}

fn chip(ui: &mut Ui, text: &str, selected: bool) -> bool { ui.add(egui::Button::new(text).selected(selected)).clicked() }

fn row(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
    ui.horizontal_wrapped(|ui| { ui.add_sized([130.0, 20.0], egui::Label::new(RichText::new(title).color(ui.visuals().weak_text_color()))); content(ui); });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn veh(n: &str, brand: &str, e: EnergyType, seats: i64, opts: &[(&str, &str)]) -> Vehicle {
        let mut v = Vehicle { fleet_number: Some(n.into()), brand: Some(brand.into()), energy: e, seats_sitting: Some(seats), ..Vehicle::default() };
        for (k, val) in opts { options::set(&mut v.options, k, Some(val.to_string())); }
        v
    }
    #[test]
    fn filters_combine_and_options_work() {
        let list = vec![
            veh("1", "Iveco", EnergyType::Cng, 40, &[("clim", "Climatisation"), ("atelier", "Wifi|Radio FM")]),
            veh("2", "Iveco", EnergyType::Diesel, 30, &[("clim", "Non"), ("atelier", "Wifi")]),
            veh("3", "Mercedes", EnergyType::Electric, 88, &[("clim", "Climatisation")]),
        ];
        let count = |f: &VehicleFilter| list.iter().filter(|v| f.matches(v)).count();
        let mut f = VehicleFilter::default();
        assert!(!f.is_active()); assert_eq!(count(&f), 3);
        f.brands.insert("iveco".into()); assert_eq!(count(&f), 2);                         // marque, sans tenir compte de la casse
        f.options.entry("clim".into()).or_default().insert("Climatisation".into()); assert_eq!(count(&f), 1);
        f.options.clear(); f.options.entry("atelier".into()).or_default().extend(["Wifi".to_string(), "Radio FM".to_string()]); assert_eq!(count(&f), 1); // cases à cocher : toutes
        f.options.get_mut("atelier").unwrap().remove("Radio FM"); assert_eq!(count(&f), 2);
        f.clear(); f.options.entry("atelier".into()).or_default().insert(NONE.to_string());
        assert_eq!(count(&f), 1);                                                              // seul le véhicule 3 n'a aucune option d'atelier
        f.clear(); f.options.entry("saeiv".into()).or_default().insert(NONE.to_string()); assert_eq!(count(&f), 3);   // aucun SAEIV
        f.clear(); f.options.entry("billettique".into()).or_default().insert(NONE.to_string()); assert_eq!(count(&f), 3);
        f.clear(); f.seats_min = "35".into(); assert_eq!(count(&f), 2);
        f.seats_max = "50".into(); assert_eq!(count(&f), 1);
        f.clear(); f.energies.push(EnergyType::Electric); assert_eq!(count(&f), 1);
        assert_eq!(f.active_count(), 1);
        f.clear(); f.ct = CtFilter::Missing; assert_eq!(count(&f), 3);
        let s = Stats::compute(&list);
        assert_eq!(s.brands.get("Iveco"), Some(&2));
        assert_eq!(s.options.get(&("atelier".to_string(), "Wifi".to_string())), Some(&2));
    }
}
