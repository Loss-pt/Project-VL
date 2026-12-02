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
    let mut d = rfd::FileDialog::new().add_filter(description, extensions);
    if let Some(s) = start { d = d.set_directory(s); }
    d.pick_file()
}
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
    pub fn get() -> Option<String> { RegKey::predef(HKEY_CURRENT_USER).open_subkey(RUN).ok()?.get_value::<String, _>("Parcora").ok() }
    pub fn set(v: Option<&str>) -> std::io::Result<()> {
        let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
        match v { Some(p) => { let s: String = p.to_string(); k.set_value("Parcora", &s) } None => match k.delete_value("Parcora") { Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()), r => r } }
    }
}
#[cfg(not(windows))]
mod reg {
    pub fn get() -> Option<String> { None }
    pub fn set(_v: Option<&str>) -> std::io::Result<()> { Ok(()) }
}

pub fn is_autostart_enabled() -> bool { reg::get().is_some() }

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    if enabled {
        if !is_installed_exe() { return Err("Le démarrage automatique n'est disponible qu'avec l'exécutable Parcora.exe.".into()); }
        reg::set(Some(&format!("\"{}\"", exe_path().unwrap().display()))).map_err(|e| e.to_string())
    } else { reg::set(None).map_err(|e| e.to_string()) }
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
