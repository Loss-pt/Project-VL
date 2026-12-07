//! Lecture de la page « Liste des véhicules » de Transport Manager (page enregistrée depuis le navigateur, fichier .htm).
//! Le site ne fournit pas d'API : on lit le tableau HTML (n°, marque, modèle, énergie, km, prochain CT, statut).

use crate::csv_import::{norm, ImportResult};
use regex::Regex;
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

fn strip_comments(html: &str) -> String {
    let mut h = html.to_string();
    while let Some(i) = h.find("<!--") {
        match h[i..].find("-->") { Some(j) => h.replace_range(i..i + j + 3, ""), None => { h.truncate(i); break } }
    }
    h
}

/// Partie de la page entre deux repères (le début est exclu), vide si le premier est absent.
fn between<'a>(h: &'a str, from: &str, to: &str) -> &'a str {
    let Some(i) = h.find(from) else { return "" };
    let rest = &h[i + from.len()..];
    &rest[..rest.find(to).unwrap_or(rest.len())]
}

/// Valeur de la liste dont le libellé correspond (sans accents ni casse ni ponctuation).
fn pick(vals: &[&'static str], label: &str) -> Option<&'static str> {
    let n = norm(label);
    vals.iter().copied().find(|v| norm(v) == n)
}

fn single_values(key: &str) -> &'static [&'static str] {
    match crate::options::field(key).map(|f| &f.kind) { Some(crate::options::Kind::Single(v)) => v, _ => &[] }
}
fn multi_values(key: &str) -> &'static [&'static str] {
    match crate::options::field(key).map(|f| &f.kind) { Some(crate::options::Kind::Multi(v)) => v, _ => &[] }
}

/// Cases à cocher d'une zone (atelier, SAEIV) : libellés cochés, dans l'ordre de la liste du logiciel.
fn checked_labels(zone: &str, key: &str) -> Vec<String> {
    let re = Regex::new(r#"(?s)<label>\s*<input[^>]*type="checkbox"([^>]*)>(.*?)</label>"#).unwrap();
    let vals = multi_values(key);
    let found: Vec<&str> = re.captures_iter(zone).filter(|c| c[1].contains("checked")).filter_map(|c| pick(vals, &strip_tags(&c[2]))).collect();
    vals.iter().filter(|v| found.contains(v)).map(|v| v.to_string()).collect()
}

/// Complète un véhicule avec sa fiche (vehicle.php?id=…) : places, portes et toutes les options (usine, atelier, SAEIV,
/// girouettes, billettique, personnalisation). Renvoie un avertissement si la fiche n'a pas pu être lue.
pub fn apply_fiche(v: &mut Vehicle, html: &str) -> Option<String> {
    let h = strip_comments(html);
    let mut found = false;
    use crate::options::set;
    // places : « Nb places : 88 »
    if let Some(n) = Regex::new(r"(?is)Nb places\s*:?\s*(?:<[^>]*>\s*)*(\d+)").unwrap().captures(&h).and_then(|c| c[1].parse::<i64>().ok()) { v.seats_sitting = Some(n); found = true; }
    let mut o = crate::options::Options::default();
    // options d'usine : une ligne « Libellé : valeur » (ou une icône seule = oui)
    let usine = between(&h, "Option d'usine</h3>", "Option d'atelier</h3>");
    let li = Regex::new(r"(?s)<li>(.*?)</li>").unwrap();
    for c in li.captures_iter(usine) {
        let Some((label, rest)) = c[1].split_once(':') else { continue };
        let label = strip_tags(label);
        let Some(f) = crate::options::SECTIONS[0].fields.iter().find(|f| norm(f.label) == norm(&label)) else { continue };
        let vals = single_values(f.key);
        let text = strip_tags(rest);
        let value = if text.is_empty() { rest.contains("<img").then(|| pick(vals, "Oui")).flatten() } else { pick(vals, &text) };
        if let Some(val) = value { set(&mut o, f.key, Some(val.to_string())); found = true; }
    }
    if let Some(n) = o.get("portes_type").and_then(|t| t.split_whitespace().next()).and_then(|n| n.parse::<i64>().ok()) { v.doors = Some(n); }
    // atelier et SAEIV
    let atelier = checked_labels(between(&h, "Option d'atelier</h3>", "Option SAEIV</h3>"), "atelier");
    let saeiv = checked_labels(between(&h, "Option SAEIV</h3>", "id=\"changer-depot\""), "saeiv");
    if h.contains("Option d'atelier</h3>") { crate::options::set_multi(&mut o, "atelier", atelier); found = true; }
    if h.contains("Option SAEIV</h3>") { crate::options::set_multi(&mut o, "saeiv", saeiv); }
    // billettique : les systèmes installés sont listés dans la carte « Billettiques »
    let bil = between(&h, "Billettiques</h3>", "Personnalisation</h3>");
    let vals = multi_values("billettique");
    let mut bils: Vec<String> = Regex::new(r"(?s)<br>\s*([^<]+?)\s*</p>").unwrap().captures_iter(bil).map(|c| decode(&c[1])).map(|l| pick(vals, &l).map(str::to_string).unwrap_or(l)).collect();
    bils.dedup();
    if h.contains("Billettiques</h3>") { crate::options::set_multi(&mut o, "billettique", bils); }
    // girouettes : liste déroulante de chaque face, l'option sélectionnée est l'actuelle
    let sel = Regex::new(r#"(?s)<select[^>]*id="(girav|girlat|girar)"[^>]*>(.*?)</select>"#).unwrap();
    let opt = Regex::new(r#"(?s)<option[^>]*selected[^>]*>(.*?)</option>"#).unwrap();
    for c in sel.captures_iter(&h) {
        let (face, key) = match &c[1] { "girav" => ("avant", "giro_avant"), "girlat" => ("lateral", "giro_lateral"), _ => ("arriere", "giro_arriere") };
        let _ = face;
        let Some(t) = opt.captures(&c[2]).map(|m| strip_tags(&m[1]).replace("(Actuelle)", "").trim().to_string()) else { continue };
        if norm(&t).starts_with("pasdegirouette") { set(&mut o, key, Some("Pas de girouette".into())); }
        else if let Some(val) = pick(single_values(&format!("{key}_type")), &t) { set(&mut o, &format!("{key}_type"), Some(val.to_string())); }
    }
    // personnalisation : boutons radio cochés de la fenêtre « Changement des sièges et revêtements »
    let radio = Regex::new(r#"<input[^>]*name="(radio\d)"[^>]*value="(\d+)"[^>]*checked[^>]*>"#).unwrap();
    for c in radio.captures_iter(&h) {
        let end = c.get(0).unwrap().end();
        let after = &h[end..(end + 700).min(h.len())];
        let after = &after[..after.find("<input").unwrap_or(after.len())];
        let n: usize = c[2].parse().unwrap_or(0);
        match &c[1] {
            "radio3" => if let Some(x) = pick(single_values("siege"), &format!("Type {n}")) { set(&mut o, "siege", Some(x.to_string())); },
            "radio4" => if let Some(x) = n.checked_sub(1).and_then(|i| single_values("barres").get(i)) { set(&mut o, "barres", Some(x.to_string())); },
            _ => {
                let folder = Regex::new(r"revets(iege|ol)/([a-z0-9]+)/").unwrap().captures(after);
                let color = after.split("</a>").next().and_then(|t| t.rsplit('>').next()).map(decode).unwrap_or_default();
                if let Some(f) = folder {
                    let (kind, key, ckey) = if &f[1] == "iege" { ("tissu", "tissu", "tissu_couleur") } else { ("sol", "sol", "sol_couleur") };
                    if let Some(x) = pick(single_values(kind), &f[2]) {
                        set(&mut o, key, Some(x.to_string()));
                        if let Some(cv) = pick(crate::options::linked_values(key, x), &color) { set(&mut o, ckey, Some(cv.to_string())); }
                    }
                }
            }
        }
    }
    if !o.is_empty() { v.options = o; found = true; }
    if found { None } else { Some(format!("{} : la fiche n'a pas pu être lue.", v.fleet_number.clone().unwrap_or_default())) }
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

/// Cherche le véhicule du logiciel correspondant à un n° de parc du site (clés en minuscules, sans espaces autour).
/// Le site peut afficher un libellé long (« 723 Solaris Tjrs en panne ») alors que le logiciel contient « 723 » :
/// à défaut de correspondance exacte, on accepte un libellé qui commence par l'autre suivi d'un espace, s'il est unique
/// et si ce véhicule n'a pas déjà sa propre correspondance exacte dans la même récupération.
pub fn find_existing(existing: &[String], new_key: &str, incoming: &std::collections::HashSet<String>) -> Option<usize> {
    if let Some(i) = existing.iter().position(|k| k == new_key) { return Some(i); }
    let starts = |long: &str, short: &str| long.len() > short.len() && long.starts_with(short) && long[short.len()..].starts_with(' ');
    let cands: Vec<usize> = existing.iter().enumerate()
        .filter(|(_, k)| !k.is_empty() && !incoming.contains(*k) && (starts(new_key, k) || starts(k, new_key)))
        .map(|(i, _)| i).collect();
    if cands.len() == 1 { Some(cands[0]) } else { None }
}
