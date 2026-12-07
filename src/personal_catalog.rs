//! Marques et modèles pour l'espace Véhicules personnels (voitures, motos et scooters, utilitaires).
//! Les données sont dans `assets/catalogue.txt` (une marque par bloc `@Marque`, puis lignes `C:` / `M:` / `V:`).
//! La catégorie d'un véhicule se déduit du modèle choisi.

use crate::models::VehicleCategory;
use std::sync::OnceLock;

pub type Models = Vec<(&'static str, VehicleCategory)>;
struct Brand { name: &'static str, models: Models }

static RAW: &str = include_str!("../assets/catalogue.txt");

fn brands() -> &'static Vec<Brand> {
    static CELL: OnceLock<Vec<Brand>> = OnceLock::new();
    CELL.get_or_init(|| {
        let mut v: Vec<Brand> = Vec::new();
        for line in RAW.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            if let Some(n) = line.strip_prefix('@') { v.push(Brand { name: n.trim(), models: Vec::new() }); continue; }
            let (cat, rest) = match line.split_at_checked(2) {
                Some(("C:", r)) => (VehicleCategory::Car, r),
                Some(("M:", r)) => (VehicleCategory::Motorcycle, r),
                Some(("V:", r)) => (VehicleCategory::Van, r),
                _ => continue,
            };
            if let Some(b) = v.last_mut() {
                for m in rest.split(',').map(str::trim).filter(|m| !m.is_empty()) {
                    if !b.models.iter().any(|(x, _)| x.eq_ignore_ascii_case(m)) { b.models.push((m, cat)); }
                }
            }
        }
        v.sort_by_key(|b| b.name.to_lowercase());
        v
    })
}

pub fn brand_names() -> Vec<&'static str> { brands().iter().map(|b| b.name).collect() }

pub fn models_of(brand: &str) -> Models {
    brands().iter().find(|b| b.name.eq_ignore_ascii_case(brand.trim())).map(|b| b.models.clone()).unwrap_or_default()
}

/// Catégories proposées par une marque (pour le filtre Voitures / Motos / Utilitaires).
pub fn categories_of(brand: &str) -> Vec<VehicleCategory> {
    let mut v: Vec<VehicleCategory> = Vec::new();
    for (_, c) in models_of(brand) { if !v.contains(&c) { v.push(c); } }
    v
}

/// Catégorie déduite du couple marque / modèle (`None` si inconnu).
pub fn category_of(brand: &str, model: &str) -> Option<VehicleCategory> {
    models_of(brand).iter().find(|(m, _)| m.eq_ignore_ascii_case(model.trim())).map(|(_, c)| *c)
}
