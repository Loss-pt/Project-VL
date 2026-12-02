//! Recherche et téléchargement des mises à jour publiées dans les releases GitHub.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::Path;

pub const REPO: &str = "Loss-pt/Project-VL";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64, pub u64, pub u64);

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "{}.{}.{}", self.0, self.1, self.2) }
}

impl Version {
    /// « v0.2.0 », « 0.2 », « 1.0.0-beta » -> Version
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim().trim_start_matches(['v', 'V']);
        let s = s.split(['-', '+']).next()?;
        let mut it = s.split('.').map(|p| p.parse::<u64>());
        let a = it.next()?.ok()?; let b = it.next().unwrap_or(Ok(0)).ok()?; let c = it.next().unwrap_or(Ok(0)).ok()?;
        Some(Version(a, b, c))
    }
    pub fn current() -> Version { Version::parse(env!("PARCORA_VERSION")).unwrap_or(Version(0, 0, 0)) }
}

pub fn is_newer(latest: &Version, current: &Version) -> bool { latest > current }

#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseInfo { pub version: Version, pub tag: String, pub asset_name: String, pub download_url: String, pub sha256: Option<String>, pub notes: String }

#[derive(Deserialize)]
struct GhAsset { name: String, browser_download_url: Option<String>, digest: Option<String> }
#[derive(Deserialize)]
struct GhRelease { tag_name: String, #[serde(default)] draft: bool, #[serde(default)] body: Option<String>, #[serde(default)] assets: Vec<GhAsset> }

/// Lit la réponse de l'API « releases/latest » et retient l'exécutable Windows.
pub fn parse_latest(json: &str) -> Option<ReleaseInfo> {
    let r: GhRelease = serde_json::from_str(json).ok()?;
    if r.draft { return None; }
    let version = Version::parse(&r.tag_name)?;
    let a = r.assets.into_iter().find(|a| a.name.to_lowercase().ends_with("win-x64.exe") && a.browser_download_url.is_some())?;
    let sha256 = a.digest.as_deref().and_then(|d| d.strip_prefix("sha256:")).map(str::to_string);
    Some(ReleaseInfo { version, tag: r.tag_name, asset_name: a.name, download_url: a.browser_download_url.unwrap(), sha256, notes: r.body.unwrap_or_default() })
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().user_agent("Parcora-Updater").timeout(std::time::Duration::from_secs(300)).build()
}

pub fn get_latest() -> Result<Option<ReleaseInfo>, String> {
    let body = agent().get(&format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .set("Accept", "application/vnd.github+json").call().map_err(|e| e.to_string())?
        .into_string().map_err(|e| e.to_string())?;
    Ok(parse_latest(&body))
}

/// Version plus récente que l'actuelle, s'il y en a une.
pub fn check_for_update() -> Result<Option<ReleaseInfo>, String> {
    Ok(get_latest()?.filter(|r| is_newer(&r.version, &Version::current())))
}

/// Télécharge dans `target`, vérifie la somme de contrôle si elle est publiée. `progress` reçoit une fraction 0..1.
pub fn download(url: &str, sha256: Option<&str>, target: &Path, mut progress: impl FnMut(f64)) -> Result<(), String> {
    let resp = agent().get(url).call().map_err(|e| e.to_string())?;
    let total: Option<u64> = resp.header("Content-Length").and_then(|s| s.parse().ok());
    let mut reader = resp.into_reader();
    let result = (|| -> Result<(), String> {
        let mut out = std::fs::File::create(target).map_err(|e| e.to_string())?;
        let (mut buf, mut done, mut hasher) = (vec![0u8; 81920], 0u64, Sha256::new());
        loop {
            let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 { break; }
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?; hasher.update(&buf[..n]); done += n as u64;
            if let Some(t) = total { progress(done as f64 / t as f64); }
        }
        if let Some(expected) = sha256 {
            let got: String = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
            if !got.eq_ignore_ascii_case(expected) { return Err("Le fichier téléchargé est corrompu (somme de contrôle différente).".into()); }
        }
        Ok(())
    })();
    if result.is_err() { let _ = std::fs::remove_file(target); }
    result
}
