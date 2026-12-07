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
    let (list, errors) = parse_list(html, category);
    ImportResult { vehicles: list.into_iter().map(|(_, v)| v).collect(), errors, update: true }
}

/// Liste des véhicules avec l'identifiant interne du site (utilisé pour ouvrir chaque fiche).
pub fn parse_list(html: &str, category: VehicleCategory) -> (Vec<(String, Vehicle)>, Vec<String>) {
    let mut vehicles: Vec<(String, Vehicle)> = Vec::new(); let mut errors = Vec::new();
    if !looks_like_tm_page(html) {
        errors.push("Cette page ne contient pas la liste des véhicules de Transport Manager (ouvrez « Véhicules » du dépôt, enregistrez la page en .htm).".into());
        return (vehicles, errors);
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
        vehicles.push((attr(raw[0], "value").unwrap_or_default(), v));
    }
    (vehicles, errors)
}

// ---------- fiche d'un véhicule (vehicle.php?id=…) ----------

/// Texte brut d'une page : balises retirées, une ligne par bloc.
fn page_text(html: &str) -> String {
    let mut h = html.to_string();
    for tag in ["script", "style"] {
        while let Some(i) = h.find(&format!("<{tag}")) {
            match h[i..].find(&format!("</{tag}>")) { Some(j) => h.replace_range(i..i + j + tag.len() + 3, " "), None => { h.truncate(i); break } }
        }
    }
    let h = h.replace("<br>", "\n").replace("</tr>", "\n").replace("</p>", "\n").replace("</div>", "\n").replace("</li>", "\n").replace("</td>", " | ").replace("</th>", " | ");
    let mut out = String::new(); let mut in_tag = false;
    for c in h.chars() { match c { '<' => in_tag = true, '>' => { in_tag = false; out.push(' ') } c if !in_tag => out.push(c), _ => {} } }
    out.split('\n').map(decode).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

fn digits_after(s: &str) -> Option<i64> {
    let t: String = s.chars().take(30).skip_while(|c| !c.is_ascii_digit() && matches!(c, ':' | ' ' | '|' | '\t' | '-' | '=')).take_while(|c| c.is_ascii_digit()).collect();
    t.parse().ok()
}
fn digits_before(s: &str) -> Option<i64> {
    let t: Vec<char> = s.trim_end_matches([' ', ':', '\u{a0}']).chars().rev().take_while(|c| c.is_ascii_digit()).collect();
    t.into_iter().rev().collect::<String>().parse().ok()
}

/// Cherche le nombre associé à un libellé : « Places assises : 41 », « 41 places assises », « Portes | 3 ».
fn number_for(text: &str, labels: &[&str]) -> Option<i64> {
    let low = text.to_lowercase();
    for l in labels {
        for (i, _) in low.match_indices(l) {
            let (before, after) = (&low[..i], &low[i + l.len()..]);
            if let Some(n) = digits_after(after) { return Some(n); }
            if let Some(n) = digits_before(before) { return Some(n); }
        }
    }
    None
}

/// Complète un véhicule avec ce que la fiche indique (places, portes, type de portes). Renvoie un avertissement si rien n'est reconnu.
pub fn apply_fiche(v: &mut Vehicle, html: &str) -> Option<String> {
    let text = page_text(html);
    let mut found = false;
    if let Some(n) = number_for(&text, &["places assises", "place assise", "sièges", "places"]).filter(|n| (1..=200).contains(n)) { v.seats_sitting = Some(n); found = true; }
    if let Some(n) = number_for(&text, &["portes", "porte"]).filter(|n| (1..=6).contains(n)) { v.doors = Some(n); found = true; }
    let low = text.to_lowercase();
    if let Some(f) = crate::options::field("portes_type") {
        if let crate::options::Kind::Single(vals) = f.kind {
            if let Some(val) = vals.iter().find(|x| low.contains(&x.to_lowercase())) { crate::options::set(&mut v.options, "portes_type", Some(val.to_string())); found = true; }
        }
    }
    if found { None } else { Some(format!("{} : places et portes introuvables sur la fiche.", v.fleet_number.clone().unwrap_or_default())) }
}

/// Lit un dossier enregistré par le navigateur intégré : `liste.htm` + `fiche-<id>.htm`.
pub fn import_dir(dir: &std::path::Path, category: VehicleCategory) -> ImportResult {
    let read = |p: std::path::PathBuf| std::fs::read(p).ok().map(|b| String::from_utf8_lossy(&b).to_string());
    let Some(list) = read(dir.join("liste.htm")) else {
        return ImportResult { vehicles: vec![], errors: vec!["Aucune liste de véhicules n'a été récupérée.".into()], update: true };
    };
    let (rows, mut errors) = parse_list(&list, category);
    let mut vehicles = Vec::new();
    for (id, mut v) in rows {
        let safe: String = id.chars().filter(|c| c.is_ascii_digit()).collect();
        match read(dir.join(format!("fiche-{safe}.htm"))) {
            Some(h) => { if let Some(w) = apply_fiche(&mut v, &h) { errors.push(w); } }
            None => errors.push(format!("{} : fiche non récupérée.", v.fleet_number.clone().unwrap_or_default())),
        }
        vehicles.push(v);
    }
    if !dir.join("fin").exists() { errors.insert(0, "La récupération a été interrompue : certaines fiches manquent.".into()); }
    ImportResult { vehicles, errors, update: true }
}
