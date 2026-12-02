//! Sauvegardes (zip des trois bases) et restauration.

use crate::db::SpaceStore;
use crate::models::Space;
use chrono::NaiveDateTime;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const PREFIX: &str = "parcora-sauvegarde-";
const DB_NAMES: [&str; 3] = ["jeu.db", "personnel.db", "transport.db"];

fn err<E: std::fmt::Display>(e: E) -> String { e.to_string() }

/// Copie cohérente d'une base ouverte (API de sauvegarde SQLite), pour éviter les verrous.
fn snapshot(src: &Path) -> Result<Vec<u8>, String> {
    let tmp = std::env::temp_dir().join(format!("parcora-snap-{}-{}.db", std::process::id(), src.file_name().and_then(|s| s.to_str()).unwrap_or("x")));
    let _ = std::fs::remove_file(&tmp);
    {
        let conn = rusqlite::Connection::open(src).map_err(err)?;
        conn.execute("VACUUM INTO ?1", [tmp.to_string_lossy().as_ref()]).map_err(err)?;
    }
    let data = std::fs::read(&tmp).map_err(err)?;
    let _ = std::fs::remove_file(&tmp);
    Ok(data)
}

pub fn backup(store: &SpaceStore, target_folder: &Path, now: NaiveDateTime) -> Result<PathBuf, String> {
    std::fs::create_dir_all(target_folder).map_err(err)?;
    let path = target_folder.join(format!("{PREFIX}{}.zip", now.format("%Y%m%d-%H%M%S")));
    let file = std::fs::File::create(&path).map_err(err)?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for s in [Space::Game, Space::Personal, Space::Fleet] {
        let db = store.db_path(s);
        if !db.exists() { continue; }
        zip.start_file(s.file_name(), opts).map_err(err)?;
        zip.write_all(&snapshot(&db)?).map_err(err)?;
    }
    add_dir(&mut zip, &store.folder.join(crate::attachments::DIR), crate::attachments::DIR, opts)?;
    zip.finish().map_err(err)?;
    Ok(path)
}

fn add_dir(zip: &mut zip::ZipWriter<std::fs::File>, dir: &Path, prefix: &str, opts: zip::write::SimpleFileOptions) -> Result<(), String> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Ok(()) };
    for e in rd.filter_map(|e| e.ok()) {
        let name = format!("{prefix}/{}", e.file_name().to_string_lossy());
        let p = e.path();
        if p.is_dir() { add_dir(zip, &p, &name, opts)?; }
        else if p.is_file() {
            zip.start_file(&name, opts).map_err(err)?;
            zip.write_all(&std::fs::read(&p).map_err(err)?).map_err(err)?;
        }
    }
    Ok(())
}

/// Sauvegarde automatique : au plus une par jour, en conservant les `keep` dernières.
pub fn auto_backup(store: &SpaceStore, folder: &Path, now: NaiveDateTime, keep: usize) -> Result<Option<PathBuf>, String> {
    std::fs::create_dir_all(folder).map_err(err)?;
    let day = format!("{PREFIX}{}-", now.format("%Y%m%d"));
    let names = list_backups(folder);
    if names.iter().any(|n| n.starts_with(&day)) { return Ok(None); }
    let p = backup(store, folder, now)?;
    let mut all = list_backups(folder);
    all.sort(); all.reverse();
    for old in all.into_iter().skip(keep) { let _ = std::fs::remove_file(folder.join(old)); }
    Ok(Some(p))
}

fn list_backups(folder: &Path) -> Vec<String> {
    std::fs::read_dir(folder).map(|rd| rd.filter_map(|e| e.ok()).filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with(PREFIX) && n.ends_with(".zip")).collect()).unwrap_or_default()
}

pub fn restore(store: &SpaceStore, zip_path: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(err)?;
    let mut zip = zip::ZipArchive::new(file).map_err(err)?;
    for i in 0..zip.len() {
        let mut e = zip.by_index(i).map_err(err)?;
        if e.is_dir() { continue; }
        let entry = e.name().replace('\\', "/");
        let mut buf = Vec::new();
        e.read_to_end(&mut buf).map_err(err)?;
        if let Some(rel) = entry.strip_prefix(&format!("{}/", crate::attachments::DIR)) {
            // pièces jointes : on refuse tout chemin qui sortirait du dossier
            let safe = !rel.is_empty() && Path::new(rel).components().all(|c| matches!(c, std::path::Component::Normal(_)));
            if !safe { continue; }
            let target = store.folder.join(crate::attachments::DIR).join(rel);
            if let Some(parent) = target.parent() { std::fs::create_dir_all(parent).map_err(err)?; }
            std::fs::write(target, buf).map_err(err)?;
            continue;
        }
        let name = Path::new(&entry).file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
        if !DB_NAMES.contains(&name.as_str()) || entry.contains('/') { continue; }
        // les fichiers annexes WAL/SHM éventuels d'une ancienne base ne doivent pas survivre
        for ext in ["-wal", "-shm", "-journal"] { let _ = std::fs::remove_file(store.folder.join(format!("{name}{ext}"))); }
        std::fs::write(store.folder.join(&name), buf).map_err(err)?;
    }
    Ok(())
}
