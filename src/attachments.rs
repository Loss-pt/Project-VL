//! Pièces jointes : les fichiers sont copiés dans le dossier de données de Parcora (inclus dans les sauvegardes).

use crate::models::Space;
use chrono::NaiveDateTime;
use std::path::{Path, PathBuf};

pub const DIR: &str = "pieces-jointes";

fn space_dir(s: Space) -> &'static str { match s { Space::Game => "jeu", Space::Personal => "personnel", Space::Fleet => "transport" } }

fn sanitize(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_alphanumeric() || matches!(c, '.' | '-' | '_') { c } else { '_' }).collect();
    let s = s.trim_matches('.').to_string();
    if s.is_empty() { "fichier".into() } else { s }
}

/// Copie `source` dans `<données>/pieces-jointes/<espace>/` et retourne le chemin relatif à enregistrer (séparateurs « / »).
pub fn attach(data_folder: &Path, space: Space, source: &Path, now: NaiveDateTime) -> Result<String, String> {
    if !source.is_file() { return Err("Le fichier choisi est introuvable.".into()); }
    let name = sanitize(&source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
    let dir = data_folder.join(DIR).join(space_dir(space));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stem = format!("{}-{}", now.format("%Y%m%d%H%M%S"), name);
    let mut file = stem.clone(); let mut n = 1;
    while dir.join(&file).exists() { n += 1; file = format!("{n}-{stem}"); }
    std::fs::copy(source, dir.join(&file)).map_err(|e| e.to_string())?;
    Ok(format!("{DIR}/{}/{file}", space_dir(space)))
}

/// Chemin réel d'une pièce jointe : relatif au dossier de données, ou absolu (anciennes saisies manuelles).
pub fn resolve(data_folder: &Path, stored: &str) -> PathBuf {
    let p = Path::new(stored.trim());
    if p.is_absolute() { p.to_path_buf() } else { data_folder.join(stored.trim().replace('/', std::path::MAIN_SEPARATOR_STR)) }
}

pub fn is_managed(stored: &str) -> bool { stored.trim().replace('\\', "/").starts_with(&format!("{DIR}/")) }

/// Nom à afficher : sans l'horodatage ajouté à la copie.
pub fn display_name(stored: &str) -> String {
    let file = stored.replace('\\', "/").rsplit('/').next().unwrap_or("").to_string();
    if is_managed(stored) {
        if let Some((prefix, rest)) = file.split_once('-') {
            if prefix.len() == 14 && prefix.chars().all(|c| c.is_ascii_digit()) { return rest.to_string(); }
        }
    }
    file
}
