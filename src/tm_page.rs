//! Lecture de la page « Liste des véhicules » de Transport Manager (page enregistrée depuis le navigateur, fichier .htm).
//! Le site ne fournit pas d'API : on lit le tableau HTML (n°, marque, modèle, énergie, km, prochain CT, statut).

use crate::csv_import::{norm, ImportResult};
use crate::models::*;

fn strip_tags(s: &str) -> String {
    let (mut out, mut in_tag) = (String::new(), false);
    for c in s.chars() { match c { '<' => in_tag = true, '>' => in_tag = false, c if !in_tag => out.push(c), _ => {} } }
    decode(out.trim())
}

fn decode(s: &str) -> String {
    s.replace("&nbsp;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#039;", "'").replace("&#39;", "'")
        .split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Valeur d'un attribut dans un fragment HTML : `alt="Diesel"` -> `Diesel`.
fn attr(s: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let i = s.find(&key)? + key.len();
    let j = s[i..].find('"')?;
    Some(decode(&s[i..i + j]))
}

pub fn looks_like_tm_page(html: &str) -> bool { html.contains("name=\"vehicule[]\"") }

pub fn import_html(html: &str, category: VehicleCategory) -> ImportResult {
    let mut vehicles = Vec::new(); let mut errors = Vec::new();
    if !looks_like_tm_page(html) {
        errors.push("Cette page ne contient pas la liste des véhicules de Transport Manager (ouvrez « Véhicules » du dépôt, enregistrez la page en .htm).".into());
        return ImportResult { vehicles, errors };
    }
    for (n, row) in html.split("<tr").enumerate().filter(|(_, r)| r.contains("name=\"vehicule[]\"")) {
        let cells: Vec<&str> = row.split("<td").skip(1).map(|c| c.split_once('>').map_or(c, |(_, t)| t)).collect();
        let raw: Vec<&str> = row.split("<td").skip(1).collect();
        if cells.len() < 10 { errors.push(format!("Ligne {n} : tableau inattendu, ignorée.")); continue; }
        let number = strip_tags(cells[0]);
        let (brand, model) = (strip_tags(cells[1]), strip_tags(cells[2]));
        let mut v = Vehicle { fleet_number: Some(number.clone()).filter(|s| !s.is_empty()), brand: Some(brand).filter(|s| !s.is_empty()), model: Some(model).filter(|s| !s.is_empty()), category, ..Vehicle::default() };
        if v.fleet_number.is_none() { errors.push(format!("Ligne {n} : n° de parc vide, ignorée.")); continue; }
        if let Some(e) = attr(raw[4], "alt") {
            let key = match norm(&e).as_str() { "gnv" | "gaz" => "gnv".to_string(), o => o.to_string() };
            match EnergyType::ALL.iter().copied().find(|x| norm(x.label()) == key) { Some(x) => v.energy = x, None => errors.push(format!("{number} : énergie inconnue « {e} »."))}
        }
        if let Some(km) = attr(raw[5], "data-tm-valeur").and_then(|s| s.parse::<i64>().ok()) { v.mileage = km; }
        let ct = strip_tags(cells[8]);
        if let Some(d) = ["%d/%m/%Y"].iter().find_map(|f| chrono::NaiveDate::parse_from_str(&ct, f).ok()) { v.ct_due = Some(d); }
        else if !ct.is_empty() { errors.push(format!("{number} : date de CT illisible « {ct} ».")); }
        let st = strip_tags(cells[9]);
        if !st.is_empty() {
            match VehicleStatus::ALL.iter().copied().find(|x| norm(x.label()) == norm(&st)) { Some(x) => v.status = x, None => errors.push(format!("{number} : statut inconnu « {st} », laissé « En service ».")) }
        }
        // catégorie déduite du catalogue des bus (sinon celle de l'espace)
        if let (Some(b), Some(m)) = (&v.brand, &v.model) {
            if let Some((_, c)) = crate::catalog::bus_models(b).into_iter().find(|(name, _)| norm(name) == norm(m)) { v.category = c; }
        }
        vehicles.push(v);
    }
    ImportResult { vehicles, errors }
}
