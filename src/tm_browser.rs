//! Navigateur intégré pour récupérer les véhicules sur le site Transport Manager.
//!
//! Le logiciel relance son propre exécutable avec `--tm-browser <dossier>` : une fenêtre de navigateur (WebView2 de Windows)
//! s'ouvre sur le site. L'utilisateur se connecte lui-même (mot de passe, captcha, empreinte : tout se passe dans la page),
//! ouvre la liste des véhicules et clique sur le bouton « Parcora » ajouté en bas à droite. Le script de la page télécharge alors
//! chaque fiche (avec la session de l'utilisateur) et les envoie au programme, qui les écrit dans le dossier :
//! `liste.htm`, `fiche-<id>.htm`, puis `fin`. La fenêtre se referme ; l'application principale lit ce dossier.

#![cfg_attr(not(windows), allow(dead_code))]
use std::path::{Path, PathBuf};

pub const FLAG: &str = "--tm-browser";
pub const START_URL: &str = "https://transport-manager.net/jeu/";

/// Script injecté dans chaque page du site : ajoute le bouton et lance la récupération.
const SCRIPT: &str = r#"
(function () {
  if (window.top !== window) return;
  function post(o) { window.ipc.postMessage(JSON.stringify(o)); }
  function sleep(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  function build() {
    if (document.getElementById('parcora-box')) return;
    var box = document.createElement('div');
    box.id = 'parcora-box';
    box.style.cssText = 'position:fixed;right:16px;bottom:16px;z-index:2147483647;background:#1f2937;color:#fff;padding:12px 14px;border-radius:10px;font:14px sans-serif;box-shadow:0 4px 16px rgba(0,0,0,.4);max-width:320px';
    var msg = document.createElement('div');
    msg.textContent = 'Parcora : connectez-vous, ouvrez la liste de vos véhicules, puis cliquez.';
    msg.style.marginBottom = '8px';
    var btn = document.createElement('button');
    btn.textContent = 'Récupérer mes véhicules';
    btn.style.cssText = 'background:#2563eb;color:#fff;border:0;border-radius:6px;padding:8px 12px;cursor:pointer;font:bold 14px sans-serif';
    box.appendChild(msg); box.appendChild(btn);
    document.body.appendChild(box);
    var running = false;
    btn.onclick = async function () {
      if (running) return;
      var seen = {}, urls = [];
      document.querySelectorAll('a[href*="vehicle.php?id="]').forEach(function (a) {
        var u = new URL(a.getAttribute('href'), location.href).href;
        if (!seen[u]) { seen[u] = 1; urls.push(u); }
      });
      if (!document.querySelector('input[name="vehicule[]"]') || !urls.length) {
        msg.textContent = 'Ouvrez d’abord la page « Véhicules » de votre dépôt (la liste), puis cliquez de nouveau.';
        return;
      }
      running = true; btn.disabled = true; btn.style.opacity = '.5';
      post({ t: 'liste', html: '<!DOCTYPE html>' + document.documentElement.outerHTML });
      var failed = 0;
      for (var i = 0; i < urls.length; i++) {
        msg.textContent = 'Fiche ' + (i + 1) + ' / ' + urls.length + '… ne fermez pas la fenêtre.';
        try {
          var r = await fetch(urls[i], { credentials: 'include' });
          var h = await r.text();
          post({ t: 'fiche', id: new URL(urls[i]).searchParams.get('id'), html: h });
        } catch (e) { failed++; }
        await sleep(400);
      }
      msg.textContent = 'Terminé' + (failed ? ' (' + failed + ' fiche(s) en échec)' : '') + '. Retour à Parcora…';
      post({ t: 'fin' });
    };
  }
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', build); else build();
})();
"#;

fn write_msg(dir: &Path, body: &str) -> bool {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(body) else { return false };
    let html = v.get("html").and_then(|h| h.as_str()).unwrap_or("");
    match v.get("t").and_then(|t| t.as_str()) {
        Some("liste") => { let _ = std::fs::write(dir.join("liste.htm"), html); false }
        Some("fiche") => {
            let id: String = v.get("id").and_then(|i| i.as_str()).unwrap_or("").chars().filter(|c| c.is_ascii_digit()).collect();
            if !id.is_empty() { let _ = std::fs::write(dir.join(format!("fiche-{id}.htm")), html); }
            false
        }
        Some("fin") => { let _ = std::fs::write(dir.join("fin"), "ok"); true }
        _ => false,
    }
}

/// Lance la fenêtre du navigateur dans un processus séparé.
pub fn launch(work_dir: &Path) -> Result<std::process::Child, String> {
    let _ = std::fs::remove_dir_all(work_dir);
    std::fs::create_dir_all(work_dir).map_err(|e| format!("Dossier de travail impossible : {e}"))?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    std::process::Command::new(exe).arg(FLAG).arg(work_dir).spawn().map_err(|e| format!("Impossible d'ouvrir le navigateur : {e}"))
}

/// Dossier où le navigateur garde sa session (pour ne pas se reconnecter à chaque fois).
fn profile_dir(work_dir: &Path) -> PathBuf { work_dir.parent().unwrap_or(work_dir).join("navigateur-tm") }

#[cfg(windows)]
pub fn run(work_dir: &Path) -> ! {
    use tao::event::{Event, WindowEvent};
    use tao::event_loop::{ControlFlow, EventLoopBuilder};
    use tao::window::WindowBuilder;
    use wry::{WebContext, WebViewBuilder};

    let fail = |msg: String| -> ! { let _ = std::fs::write(work_dir.join("erreur.txt"), msg); std::process::exit(1) };
    let event_loop = EventLoopBuilder::<()>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = match WindowBuilder::new().with_title("Parcora - Transport Manager").with_inner_size(tao::dpi::LogicalSize::new(1200.0, 820.0)).build(&event_loop) {
        Ok(w) => w, Err(e) => fail(format!("Fenêtre impossible : {e}")),
    };
    let mut ctx = WebContext::new(Some(profile_dir(work_dir)));
    let dir = work_dir.to_path_buf();
    let webview = WebViewBuilder::with_web_context(&mut ctx)
        .with_url(START_URL)
        .with_initialization_script(SCRIPT)
        .with_ipc_handler(move |req| { if write_msg(&dir, req.body()) { let _ = proxy.send_event(()); } })
        .build(&window);
    let webview = match webview { Ok(w) => w, Err(e) => fail(format!("Le navigateur intégré (WebView2) ne démarre pas : {e}")) };
    event_loop.run(move |event, _, flow| {
        let _keep = &webview;
        *flow = ControlFlow::Wait;
        match event { Event::WindowEvent { event: WindowEvent::CloseRequested, .. } | Event::UserEvent(()) => *flow = ControlFlow::Exit, _ => {} }
    })
}

#[cfg(not(windows))]
pub fn run(work_dir: &Path) -> ! {
    let _ = std::fs::write(work_dir.join("erreur.txt"), "Le navigateur intégré n'est disponible que sous Windows.");
    std::process::exit(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn messages_are_written_and_end_closes() {
        let d = tempfile::tempdir().unwrap();
        assert!(!write_msg(d.path(), r#"{"t":"liste","html":"<html>L</html>"}"#));
        assert!(!write_msg(d.path(), r#"{"t":"fiche","id":"19/../70","html":"F"}"#));
        assert!(write_msg(d.path(), r#"{"t":"fin"}"#));
        assert_eq!(std::fs::read_to_string(d.path().join("liste.htm")).unwrap(), "<html>L</html>");
        assert_eq!(std::fs::read_to_string(d.path().join("fiche-1970.htm")).unwrap(), "F");
        assert!(d.path().join("fin").exists());
    }
    #[test]
    fn script_is_valid_js_text() { assert!(SCRIPT.contains("window.ipc.postMessage")); }
}
