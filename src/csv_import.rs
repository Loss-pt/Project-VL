//! Import de véhicules depuis un CSV (séparateur « ; » ou « , »). Colonnes reconnues par leur titre.

use crate::models::*;

pub struct ImportResult { pub vehicles: Vec<Vehicle>, pub errors: Vec<String>, pub update: bool }

/// Minuscules, sans accents ni ponctuation : « Modèle » -> « modele ».
pub fn norm(s: &str) -> String {
    s.trim().to_lowercase().chars().filter_map(|c| {
        let c = match c { 'à'|'â'|'ä' => 'a', 'é'|'è'|'ê'|'ë' => 'e', 'î'|'ï' => 'i', 'ô'|'ö' => 'o', 'ù'|'û'|'ü' => 'u', 'ç' => 'c', 'œ' => 'o', o => o };
        c.is_alphanumeric().then_some(c)
    }).collect()
}

pub fn parse_csv(text: &str, delim: char) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut cur, mut q) = (Vec::new(), Vec::new(), String::new(), false);
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if q {
            if c == '"' { if i + 1 < chars.len() && chars[i + 1] == '"' { cur.push('"'); i += 1; } else { q = false; } } else { cur.push(c); }
        } else if c == '"' { q = true; }
        else if c == delim { row.push(std::mem::take(&mut cur)); }
        else if c == '\n' || c == '\r' {
            if c == '\r' && i + 1 < chars.len() && chars[i + 1] == '\n' { i += 1; }
            row.push(std::mem::take(&mut cur));
            if row.iter().any(|x| !x.is_empty()) { rows.push(std::mem::take(&mut row)); } else { row.clear(); }
        } else { cur.push(c); }
        i += 1;
    }
    row.push(cur);
    if row.iter().any(|x| !x.is_empty()) { rows.push(row); }
    rows
}

fn parse_enum<T: Copy>(v: &str, all: &[T], label: impl Fn(T) -> &'static str, name: impl Fn(T) -> String) -> Option<T> {
    let n = match norm(v).as_str() { "gaz" | "gnc" | "biogaz" => "gnv".to_string(), "hybrid" => "hybride".to_string(), "electrique" | "electric" => "electrique".to_string(), o => o.to_string() };
    all.iter().copied().find(|e| norm(label(*e)) == n || norm(&name(*e)) == n)
}

pub fn import_vehicles(text: &str, default_category: VehicleCategory) -> ImportResult {
    let text = text.trim_start_matches('\u{feff}');
    let first = text.split('\n').next().unwrap_or("");
    let delim = if first.matches(';').count() >= first.matches(',').count() { ';' } else { ',' };
    let rows = parse_csv(text, delim);
    import_rows(rows, default_category)
}

/// Même import, à partir de lignes déjà découpées (CSV ou feuille Excel) ; la première ligne contient les titres.
pub fn import_rows(rows: Vec<Vec<String>>, default_category: VehicleCategory) -> ImportResult {
    let mut errors = Vec::new(); let mut list = Vec::new();
    if rows.len() < 2 { errors.push("Le fichier ne contient aucune ligne de données.".into()); return ImportResult { vehicles: list, errors, update: false }; }
    let map: std::collections::HashMap<String, usize> = rows[0].iter().enumerate().map(|(i, h)| (norm(h), i)).collect();
    let get = |r: &Vec<String>, keys: &[&str]| -> Option<String> {
        keys.iter().find_map(|k| map.get(*k).and_then(|&i| r.get(i)).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
    };
    for (n, r) in rows.iter().enumerate().skip(1) {
        let line = n + 1;
        let name = get(r, &["nom", "name", "vehicule"]); let plate = get(r, &["immatriculation", "plaque", "immat"]);
        let brand = get(r, &["marque"]); let model = get(r, &["modele"]);
        let only_blank = get(r, &["numero", "nparc", "numeroparc", "numerodeparc", "parc", "place", "places", "porte", "portes", "observation", "observations", "colonne1", "notes", "remarques", "dlct"]).is_none();
        if name.is_none() && plate.is_none() && brand.is_none() && model.is_none() && only_blank { continue; } // ligne vide (seul le carburant est renseigné)
        if name.is_none() && plate.is_none() && brand.is_none() && model.is_none() {
            errors.push(format!("Ligne {line} : ni marque, modèle, nom ni immatriculation, ignorée.")); continue;
        }
        let mut v = Vehicle { name: name.unwrap_or_default(), plate, category: default_category, brand, model, vin: get(r, &["vin"]),
            fleet_number: get(r, &["numero", "nparc", "numeroparc", "numerodeparc", "parc"]), notes: get(r, &["observation", "observations", "colonne1", "notes", "remarques"]), ..Vehicle::default() };
        if let Some(x) = get(r, &["dlct", "datelimitect", "datelimitecontroletechnique", "echeancect", "ct", "controletechnique"]) {
            let parsed = ["%d/%m/%Y", "%Y-%m-%d", "%d-%m-%Y", "%d.%m.%Y", "%d/%m/%y"].iter().find_map(|f| chrono::NaiveDate::parse_from_str(x.trim(), f).ok());
            match parsed { Some(d) => v.ct_due = Some(d), None => errors.push(format!("Ligne {line} : date de contrôle technique invalide « {x} ».")) }
        }
        for (keys, label) in [(&["place", "places", "sieges"][..], "places"), (&["porte", "portes"][..], "portes")] {
            if let Some(x) = get(r, keys) {
                match x.replace(',', ".").parse::<f64>() { Ok(n) if n >= 0.0 => { if label == "places" { v.seats_sitting = Some(n as i64) } else { v.doors = Some(n as i64) } } _ => errors.push(format!("Ligne {line} : {label} invalide « {x} ».")) }
            }
        }
        if let Some(y) = get(r, &["annee"]) { match y.parse() { Ok(n) => v.year = Some(n), Err(_) => errors.push(format!("Ligne {line} : année invalide « {y} ».")) } }
        if let Some(k) = get(r, &["km", "kilometrage"]) { match k.replace([' ', '\u{a0}'], "").parse() { Ok(n) => v.mileage = n, Err(_) => errors.push(format!("Ligne {line} : kilométrage invalide « {k} ».")) } }
        if let Some(c) = get(r, &["categorie", "type"]) {
            match parse_enum(&c, VehicleCategory::ALL, |e| e.label(), |e| format!("{e:?}")) { Some(x) => v.category = x, None => errors.push(format!("Ligne {line} : catégorie inconnue « {c} ».")) }
        }
        if let Some(e) = get(r, &["energie", "carburant", "caburant", "motorisation"]) {
            match parse_enum(&e, EnergyType::ALL, |x| x.label(), |x| format!("{x:?}")) { Some(x) => v.energy = x, None => errors.push(format!("Ligne {line} : énergie inconnue « {e} ».")) }
        }
        list.push(v);
    }
    ImportResult { vehicles: list, errors, update: false }
}
