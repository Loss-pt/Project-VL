//! Intégration Windows : sélecteurs de fichiers, démarrage automatique, remplacement de l'exécutable.

use std::path::{Path, PathBuf};

pub fn exe_path() -> Option<PathBuf> { std::env::current_exe().ok() }

/// Vrai seulement pour l'exécutable installé (Parcora.exe), pas pour « cargo run ».
pub fn is_installed_exe() -> bool {
    exe_path().and_then(|p| p.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case("Parcora.exe"))).unwrap_or(false)
}

// ---------- sélecteurs de fichiers ----------
#[cfg(windows)]
pub fn pick_file(description: &str, extensions: &[&str], start: Option<&Path>) -> Option<PathBuf> {
    let mut d = rfd::FileDialog::new();
    if !extensions.is_empty() { d = d.add_filter(description, extensions); }
    if let Some(s) = start { d = d.set_directory(s); }
    d.pick_file()
}
#[cfg(windows)]
pub fn save_file(default_name: &str, description: &str, ext: &str) -> Option<PathBuf> {
    rfd::FileDialog::new().set_file_name(default_name).add_filter(description, &[ext]).save_file()
}
#[cfg(not(windows))]
pub fn save_file(default_name: &str, _description: &str, _ext: &str) -> Option<PathBuf> {
    // hors Windows (développement) : pas de boîte de dialogue, on écrit dans le dossier « exports » des données
    let dir = crate::db::SpaceStore::default_folder().join("exports");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(default_name))
}

#[cfg(windows)]
pub fn open_path(path: &Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("cmd.exe").args(["/c", "start", ""]).arg(path).creation_flags(0x0800_0000).spawn();
}
#[cfg(not(windows))]
pub fn open_path(path: &Path) { let _ = std::process::Command::new("xdg-open").arg(path).spawn(); }

#[cfg(windows)]
pub fn pick_folder() -> Option<PathBuf> { rfd::FileDialog::new().pick_folder() }
#[cfg(not(windows))]
pub fn pick_file(_d: &str, _e: &[&str], _s: Option<&Path>) -> Option<PathBuf> { None }
#[cfg(not(windows))]
pub fn pick_folder() -> Option<PathBuf> { None }

// ---------- démarrage avec Windows ----------
#[cfg(windows)]
mod reg {
    use winreg::{enums::*, RegKey};
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    pub fn get(name: &str) -> Option<String> { RegKey::predef(HKEY_CURRENT_USER).open_subkey(RUN).ok()?.get_value::<String, _>(name).ok() }
    pub fn set(name: &str, v: Option<&str>) -> std::io::Result<()> {
        let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
        match v { Some(p) => { let s: String = p.to_string(); k.set_value(name, &s) } None => match k.delete_value(name) { Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()), r => r } }
    }
}
#[cfg(not(windows))]
mod reg {
    pub fn get(_name: &str) -> Option<String> { None }
    pub fn set(_name: &str, _v: Option<&str>) -> std::io::Result<()> { Ok(()) }
}

pub fn is_autostart_enabled() -> bool { reg::get("Parcora").is_some() }

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    if enabled {
        if !is_installed_exe() { return Err("Le démarrage automatique n'est disponible qu'avec l'exécutable Parcora.exe.".into()); }
        reg::set("Parcora", Some(&format!("\"{}\"", exe_path().unwrap().display()))).map_err(|e| e.to_string())
    } else { reg::set("Parcora", None).map_err(|e| e.to_string()) }
}

/// Si le programme a été déplacé, remet le bon chemin dans le démarrage automatique.
pub fn refresh_autostart_path() { if is_installed_exe() && is_autostart_enabled() { let _ = set_autostart(true); } }

// ---------- mise à jour de l'exécutable ----------
pub fn update_target() -> Result<PathBuf, String> {
    if !is_installed_exe() { return Err("La mise à jour automatique n'est possible qu'avec l'exécutable Parcora.exe (pas en mode développement).".into()); }
    let exe = exe_path().ok_or("Chemin de l'exécutable introuvable.")?;
    let dir = exe.parent().ok_or("Dossier introuvable.")?;
    let probe = dir.join(".parcora-write-test");
    if std::fs::write(&probe, b"").is_err() {
        return Err(format!("Impossible d'écrire dans le dossier de Parcora ({}). Déplacez Parcora.exe dans un dossier où vous avez les droits (Documents, Bureau…), ou téléchargez la nouvelle version à la main.", dir.display()));
    }
    let _ = std::fs::remove_file(probe);
    Ok(dir.join("Parcora.update.exe"))
}

/// Lance un petit script qui remplace l'exécutable après la fermeture de Parcora, puis le relance.
pub fn launch_replace_script(new_exe: &Path) -> Result<(), String> {
    let exe = exe_path().ok_or("Chemin de l'exécutable introuvable.")?;
    let script = std::env::temp_dir().join("parcora-update.cmd");
    let body = format!(
        "@echo off\r\nset tries=0\r\n:retry\r\nping -n 2 127.0.0.1 >nul\r\nmove /y \"{new}\" \"{exe}\" >nul 2>&1\r\nif errorlevel 1 (\r\n  set /a tries+=1\r\n  if %tries% lss 30 goto retry\r\n  exit /b 1\r\n)\r\nstart \"\" \"{exe}\"\r\n(goto) 2>nul & del \"%~f0\"\r\n",
        new = new_exe.display(), exe = exe.display());
    std::fs::write(&script, body).map_err(|e| e.to_string())?;
    spawn_hidden(&script)
}

#[cfg(windows)]
fn spawn_hidden(script: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("cmd.exe").arg("/c").arg(script).creation_flags(0x0800_0000).spawn().map(|_| ()).map_err(|e| e.to_string())
}
#[cfg(not(windows))]
fn spawn_hidden(_script: &Path) -> Result<(), String> { Err("Disponible uniquement sous Windows.".into()) }

// ---------- rappels Windows (notification même application fermée) ----------
#[cfg(windows)]
const TASK_NAME: &str = "Parcora Rappels";

#[cfg(windows)]
fn schtasks(args: &[&str]) -> Result<bool, String> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("schtasks.exe").args(args).creation_flags(0x0800_0000).output().map(|o| o.status.success()).map_err(|e| e.to_string())
}

/// Active ou désactive les rappels : une tâche planifiée quotidienne + un lancement à l'ouverture de session (sans droits administrateur).
#[cfg(windows)]
pub fn set_reminders(enabled: bool, hour: u32) -> Result<(), String> {
    if enabled {
        if !is_installed_exe() { return Err("Les rappels Windows ne sont disponibles qu'avec l'exécutable Parcora.exe.".into()); }
        let exe = exe_path().unwrap();
        let cmd = format!("\"{}\" --rappels", exe.display());
        let at = format!("{:02}:00", hour.min(23));
        if !schtasks(&["/Create", "/F", "/SC", "DAILY", "/ST", &at, "/TN", TASK_NAME, "/TR", &cmd])? {
            return Err("Impossible de créer la tâche planifiée Windows des rappels.".into());
        }
        reg::set("ParcoraRappels", Some(&cmd)).map_err(|e| e.to_string())
    } else {
        let _ = schtasks(&["/Delete", "/F", "/TN", TASK_NAME]);
        reg::set("ParcoraRappels", None).map_err(|e| e.to_string())
    }
}
#[cfg(not(windows))]
pub fn set_reminders(_enabled: bool, _hour: u32) -> Result<(), String> { Ok(()) }

/// Remet à jour la tâche si Parcora.exe a été déplacé.
pub fn refresh_reminders(enabled: bool, hour: u32) { if enabled && is_installed_exe() { let _ = set_reminders(true, hour); } }
