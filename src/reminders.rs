//! Rappels d'échéances : notification Windows, même quand Parcora est fermé (lancé par `Parcora.exe --rappels`).

use crate::alerts::{self, Alert, AlertLevel};
use crate::db::SpaceStore;
use crate::models::*;
use crate::settings::AppSettings;
use chrono::NaiveDate;
use std::path::Path;

pub fn collect(store: &SpaceStore, settings: &AppSettings, today: NaiveDate) -> Vec<(Space, Alert)> {
    let mut out = Vec::new();
    for space in [Space::Fleet, Space::Personal, Space::Game] {
        if !store.db_path(space).exists() { continue; }
        let data = store.load(space).unwrap_or_default();
        for a in alerts::compute(&data, today, settings.warn_days, settings.warn_km) { out.push((space, a)); }
    }
    out.sort_by(|a, b| b.1.level.cmp(&a.1.level).then(a.1.days_left.unwrap_or(i64::MAX).cmp(&b.1.days_left.unwrap_or(i64::MAX))));
    out
}

/// Titre et texte de la notification ; `None` s'il n'y a rien à signaler.
pub fn summary(list: &[(Space, Alert)]) -> Option<(String, String)> {
    if list.is_empty() { return None; }
    let overdue = list.iter().filter(|(_, a)| a.level == AlertLevel::Overdue).count();
    let title = if overdue > 0 { format!("Parcora : {} échéance(s) à surveiller, dont {} dépassée(s)", list.len(), overdue) } else { format!("Parcora : {} échéance(s) à surveiller", list.len()) };
    let mut lines: Vec<String> = list.iter().take(3).map(|(_, a)| format!("{} - {} ({})", a.vehicle_name, a.what, a.state_text().to_lowercase())).collect();
    if list.len() > 3 { lines.push(format!("… et {} autre(s)", list.len() - 3)); }
    Some((title, lines.join("\n")))
}

fn marker(folder: &Path) -> std::path::PathBuf { folder.join("rappel-envoye.txt") }

pub fn already_sent_today(folder: &Path, today: NaiveDate) -> bool {
    std::fs::read_to_string(marker(folder)).map(|s| s.trim() == today.format("%Y-%m-%d").to_string()).unwrap_or(false)
}
pub fn mark_sent(folder: &Path, today: NaiveDate) { let _ = std::fs::write(marker(folder), today.format("%Y-%m-%d").to_string()); }

fn xml_escape(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

/// Script PowerShell (encodé en UTF-16 base64 pour éviter tout problème de guillemets) qui affiche une notification Windows.
pub fn toast_script(title: &str, body: &str) -> String {
    format!(r#"$null=[Windows.UI.Notifications.ToastNotificationManager,Windows.UI.Notifications,ContentType=WindowsRuntime]
$xml=New-Object Windows.Data.Xml.Dom.XmlDocument
$xml.LoadXml('<toast><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual></toast>')
$toast=[Windows.UI.Notifications.ToastNotification]::new($xml)
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('{{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}}\WindowsPowerShell\v1.0\powershell.exe').Show($toast)"#,
        xml_escape(title).replace('\'', "''"), xml_escape(body).replace('\'', "''").replace('\n', "&#10;"))
}

pub fn encode_powershell(script: &str) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let bytes: Vec<u8> = script.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let mut out = String::new();
    for ch in bytes.chunks(3) {
        let n = (ch[0] as u32) << 16 | (*ch.get(1).unwrap_or(&0) as u32) << 8 | *ch.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char); out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if ch.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if ch.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

#[cfg(windows)]
pub fn show_toast(title: &str, body: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-EncodedCommand", &encode_powershell(&toast_script(title, body))])
        .creation_flags(0x0800_0000).spawn().map(|_| ()).map_err(|e| e.to_string())
}
#[cfg(not(windows))]
pub fn show_toast(_title: &str, _body: &str) -> Result<(), String> { Err("Notifications disponibles uniquement sous Windows.".into()) }

/// Mode « rappels » : à lancer sans interface. Une seule notification par jour.
pub fn run_headless(folder: &Path) -> Result<bool, String> {
    let store = SpaceStore::new(folder).map_err(|e| e.to_string())?;
    let settings = AppSettings::load(folder);
    if !settings.reminders_enabled { return Ok(false); }
    let today = today();
    if already_sent_today(folder, today) { return Ok(false); }
    let list = collect(&store, &settings, today);
    let Some((title, body)) = summary(&list) else { return Ok(false) };
    show_toast(&title, &body)?;
    mark_sent(folder, today);
    Ok(true)
}
