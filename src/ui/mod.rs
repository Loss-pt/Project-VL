//! Application Parcora (egui) : accueil, espaces, paramètres, sauvegardes, mises à jour.

pub mod space_view;
pub mod system;
pub mod theme;
pub mod widgets;

use crate::alerts::{self, Alert, AlertLevel};
use crate::backup;
use crate::db::SpaceStore;
use crate::models::*;
use crate::settings::AppSettings;
use crate::update::{self, ReleaseInfo, Version};
use eframe::egui::{self, Color32, RichText};
use space_view::{SpaceEvent, SpaceView};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

enum Msg {
    UpdateChecked { manual: bool, result: Result<Option<ReleaseInfo>, String> },
    Progress(f64),
    Downloaded(PathBuf),
    DownloadFailed(String),
}

struct HomeCard { space: Space, vehicles: usize, alerts: usize }

enum Screen { Home, Space(Box<SpaceView>) }

enum Modal {
    ConfirmRestore(PathBuf),
    UpdateAvailable(ReleaseInfo),
}

pub struct ParcoraApp {
    store: SpaceStore,
    settings: AppSettings,
    screen: Screen,
    home_cards: Vec<HomeCard>,
    home_alerts: Vec<(Space, Alert)>,
    notice: Option<(String, Instant)>,
    modal: Option<Modal>,
    settings_open: bool,
    form: SettingsForm,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    update_status: String,
    update_found: Option<ReleaseInfo>,
    download_progress: Option<f64>,
    busy_update: bool,
}

#[derive(Default, Clone)]
struct SettingsForm { warn_days: i64, warn_km: i64, backup_folder: String, auto_backup: bool, start_with_windows: bool, check_updates: bool, auto_install: bool, reminders: bool, reminder_hour: u32 }

impl ParcoraApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let folder = SpaceStore::default_folder();
        let store = SpaceStore::new(&folder).expect("dossier de données");
        let settings = AppSettings::load(&folder);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        theme::load_system_font(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx, settings.is_dark());

        if settings.auto_backup { let _ = backup::auto_backup(&store, &settings.backup_dir(&folder), chrono::Local::now().naive_local(), 10); }
        system::refresh_autostart_path();
        system::refresh_reminders(settings.reminders_enabled, settings.reminder_hour);

        let (tx, rx) = channel();
        let mut app = Self { store, settings, screen: Screen::Home, home_cards: vec![], home_alerts: vec![], notice: None, modal: None, settings_open: false,
            form: SettingsForm::default(), tx, rx, update_status: String::new(), update_found: None, download_progress: None, busy_update: false };
        app.refresh_home();
        if app.settings.check_updates_at_startup && system::is_installed_exe() { app.spawn_check(cc.egui_ctx.clone(), false); }
        app
    }

    fn data_folder(&self) -> PathBuf { self.store.folder.clone() }
    fn notify(&mut self, text: impl Into<String>) { self.notice = Some((text.into(), Instant::now())); }

    fn save_settings(&mut self) { if let Err(e) = self.settings.save(&self.data_folder()) { self.notify(format!("Paramètres non enregistrés : {e}")); } }

    fn refresh_home(&mut self) {
        self.home_cards.clear(); self.home_alerts.clear();
        for space in [Space::Fleet, Space::Personal, Space::Game] {
            let data = self.store.load(space).unwrap_or_default();
            let list = alerts::compute(&data, today(), self.settings.warn_days, self.settings.warn_km);
            self.home_cards.push(HomeCard { space, vehicles: data.vehicles.len(), alerts: list.len() });
            for a in list.into_iter().take(5) { self.home_alerts.push((space, a)); }
        }
    }


    fn save_current(&mut self) -> bool { if let Screen::Space(v) = &mut self.screen { v.save() } else { true } }

    // ---------- mises à jour ----------
    fn spawn_check(&mut self, ctx: egui::Context, manual: bool) {
        self.update_status = "Recherche en cours…".into();
        let tx = self.tx.clone();
        std::thread::spawn(move || { let _ = tx.send(Msg::UpdateChecked { manual, result: update::check_for_update() }); ctx.request_repaint(); });
    }

    fn spawn_download(&mut self, ctx: egui::Context, rel: ReleaseInfo) {
        let target = match system::update_target() { Ok(t) => t, Err(e) => { self.update_status = e; return; } };
        self.busy_update = true; self.download_progress = Some(0.0); self.update_status = "Téléchargement…".into();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let (tx2, ctx2) = (tx.clone(), ctx.clone());
            let r = update::download(&rel.download_url, rel.sha256.as_deref(), &target, move |p| { let _ = tx2.send(Msg::Progress(p)); ctx2.request_repaint(); });
            let _ = tx.send(match r { Ok(()) => Msg::Downloaded(target), Err(e) => Msg::DownloadFailed(e) });
            ctx.request_repaint();
        });
    }

    fn poll_messages(&mut self, ctx: &egui::Context) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Msg::UpdateChecked { manual, result } => match result {
                    Ok(Some(rel)) => {
                        self.update_status = format!("Nouvelle version disponible : {} (vous avez {}).", rel.version, Version::current());
                        self.update_found = Some(rel.clone());
                        if !manual { if self.settings.auto_install_updates { self.spawn_download(ctx.clone(), rel); } else { self.modal = Some(Modal::UpdateAvailable(rel)); } }
                    }
                    Ok(None) => { self.update_status = "Vous avez la dernière version.".into(); self.update_found = None; }
                    Err(e) => { if manual { self.update_status = format!("Impossible de vérifier les mises à jour (connexion internet ?) : {e}"); } else { self.update_status.clear(); } }
                },
                Msg::Progress(p) => self.download_progress = Some(p),
                Msg::Downloaded(path) => {
                    self.save_current();
                    match system::launch_replace_script(&path) {
                        Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                        Err(e) => { self.update_status = format!("Échec de la mise à jour : {e}"); self.busy_update = false; self.download_progress = None; }
                    }
                }
                Msg::DownloadFailed(e) => { self.update_status = format!("Échec de la mise à jour : {e}"); self.busy_update = false; self.download_progress = None; }
            }
        }
    }

    // ---------- interface ----------
    fn header(&mut self, ctx: &egui::Context) {
        let mut do_theme = false; let mut do_backup = false; let mut do_restore = false; let mut do_settings = false;
        egui::TopBottomPanel::top("header").frame(egui::Frame::none().fill(theme::PRIMARY).inner_margin(egui::Margin::symmetric(16.0, 10.0))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Image::from_bytes("bytes://parcora.png", include_bytes!("../../assets/parcora.png").as_slice()).fit_to_exact_size(egui::vec2(36.0, 36.0)));
                ui.label(RichText::new("Parcora").size(24.0).strong().color(Color32::WHITE));
                ui.label(RichText::new("Gestion de parc de véhicules").color(Color32::from_rgb(0xC9, 0xDD, 0xD7)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Paramètres").clicked() { do_settings = true; }
                    if ui.button("Restaurer").clicked() { do_restore = true; }
                    if ui.button("Sauvegarder").clicked() { do_backup = true; }
                    if ui.button(if self.settings.is_dark() { "Thème clair" } else { "Thème sombre" }).clicked() { do_theme = true; }
                });
            });
        });
        if do_theme {
            self.settings.theme = if self.settings.is_dark() { "Light".into() } else { "Dark".into() };
            theme::apply(ctx, self.settings.is_dark()); self.save_settings();
        }
        if do_backup {
            self.save_current();
            match backup::backup(&self.store, &self.settings.backup_dir(&self.data_folder()), chrono::Local::now().naive_local()) {
                Ok(p) => self.notify(format!("Sauvegarde créée : {}", p.display())),
                Err(e) => self.notify(format!("Échec de la sauvegarde : {e}")),
            }
        }
        if do_restore {
            let dir = self.settings.backup_dir(&self.data_folder());
            match system::pick_file("Sauvegarde Parcora", &["zip"], Some(&dir)) { Some(p) => self.modal = Some(Modal::ConfirmRestore(p)), None => self.notify("Aucun fichier choisi (le sélecteur de fichiers n'est disponible que sous Windows).") }
        }
        if do_settings {
            let s = &self.settings;
            self.form = SettingsForm { warn_days: s.warn_days, warn_km: s.warn_km, backup_folder: s.backup_dir(&self.data_folder()).to_string_lossy().into_owned(), auto_backup: s.auto_backup,
                start_with_windows: system::is_autostart_enabled(), check_updates: s.check_updates_at_startup, auto_install: s.auto_install_updates, reminders: s.reminders_enabled, reminder_hour: s.reminder_hour };
            if !system::is_installed_exe() && self.update_status.is_empty() { self.update_status = "Mode développement : la mise à jour et le démarrage automatiques ne fonctionnent qu'avec Parcora.exe.".into(); }
            self.settings_open = true;
        }
    }

    fn home(&mut self, ui: &mut egui::Ui) -> Option<Space> {
        let pal = theme::palette(self.settings.is_dark());
        let mut open = None;
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            ui.add_space(12.0);
            ui.label(RichText::new("Bienvenue").size(28.0).strong());
            ui.label(RichText::new("Choisissez un espace de gestion.").color(pal.muted));
            ui.add_space(12.0);
            ui.columns(3, |cols| {
                for (i, card) in self.home_cards.iter().enumerate() {
                    cols[i].with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.set_min_height(170.0);
                        ui.label(RichText::new(card.space.label()).size(20.0).strong().color(theme::SECONDARY));
                        ui.add_space(4.0);
                        ui.label(match card.space {
                            Space::Fleet => "Bus, autocars et véhicules de service : documents, entretien, pannes, carburant et coûts.",
                            Space::Personal => "Véhicules de particuliers : propriétaires, entretien, rappels et documents.",
                            Space::Game => "Flotte du jeu en ligne Transport Manager, suivie manuellement.",
                        });
                        ui.add_space(8.0);
                        ui.label(RichText::new(format!("{} véhicule(s)", card.vehicles)).strong());
                        if card.alerts == 0 { ui.label(RichText::new("Aucune alerte").color(pal.muted)); } else { ui.label(RichText::new(format!("{} alerte(s)", card.alerts)).color(pal.danger)); }
                        ui.add_space(8.0);
                        if ui.add(egui::Button::new(RichText::new("Ouvrir").color(Color32::WHITE)).fill(theme::PRIMARY)).clicked() { open = Some(card.space); }
                    }));
                }
            });
            ui.add_space(20.0);
            ui.label(RichText::new("Échéances à surveiller").size(18.0).strong());
            ui.add_space(6.0);
            if self.home_alerts.is_empty() { ui.label(RichText::new("Aucune échéance proche ou dépassée.").color(pal.muted)); }
            for (space, a) in &self.home_alerts {
                let bg = if a.level == AlertLevel::Overdue { pal.danger_soft } else { pal.warn_soft };
                let when = match (a.days_left, a.due_km) {
                    (Some(d), _) if d < 0 => format!("dépassé de {} j", -d), (Some(0), _) => "aujourd'hui".into(), (Some(d), _) => format!("dans {d} j"),
                    (None, Some(k)) => format!("à {k} km"), _ => String::new() };
                egui::Frame::none().fill(bg).rounding(6.0).inner_margin(egui::Margin::symmetric(12.0, 7.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(format!("[{}]  {} - {}  ({})", space.label(), a.vehicle_name, a.what, when));
                });
                ui.add_space(4.0);
            }
        });
        open
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open { return; }
        let mut open = self.settings_open; let mut save = false; let mut check = false; let mut install = false; let mut browse = false;
        egui::Window::new("Paramètres").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.set_width(540.0);
            let h = |ui: &mut egui::Ui, t: &str| { ui.add_space(8.0); ui.label(RichText::new(t).size(16.0).strong().color(theme::SECONDARY)); };
            h(ui, "Alertes");
            ui.horizontal(|ui| { ui.label("Alerte avant échéance (jours)"); ui.add(egui::DragValue::new(&mut self.form.warn_days).range(0..=365)); });
            ui.horizontal(|ui| { ui.label("Alerte avant entretien (km)"); ui.add(egui::DragValue::new(&mut self.form.warn_km).range(0..=100_000).speed(50)); });
            h(ui, "Sauvegardes");
            ui.horizontal(|ui| { ui.label("Dossier"); ui.add(egui::TextEdit::singleline(&mut self.form.backup_folder).desired_width(320.0)); if ui.button("Parcourir…").clicked() { browse = true; } });
            ui.checkbox(&mut self.form.auto_backup, "Sauvegarde automatique (une par jour, 10 conservées)");
            ui.label(RichText::new(format!("Données : {}", self.store.folder.display())).weak());
            h(ui, "Démarrage");
            ui.checkbox(&mut self.form.start_with_windows, "Lancer Parcora au démarrage de Windows");
            h(ui, "Rappels Windows");
            ui.checkbox(&mut self.form.reminders, "Notification Windows pour les échéances, même quand Parcora est fermé");
            ui.horizontal(|ui| { ui.label("Heure du rappel quotidien"); ui.add(egui::DragValue::new(&mut self.form.reminder_hour).range(0..=23).suffix(" h")); });
            h(ui, "Mises à jour");
            ui.label(RichText::new(format!("Version installée : {}", Version::current())).strong());
            ui.checkbox(&mut self.form.check_updates, "Rechercher les mises à jour au démarrage de Parcora");
            ui.checkbox(&mut self.form.auto_install, "Installer automatiquement les mises à jour (sans demander)");
            ui.horizontal(|ui| {
                if ui.add_enabled(!self.busy_update, egui::Button::new("Rechercher les mises à jour")).clicked() { check = true; }
                if self.update_found.is_some() && system::is_installed_exe() && ui.add_enabled(!self.busy_update, egui::Button::new(RichText::new("Installer la mise à jour").color(Color32::WHITE)).fill(theme::PRIMARY)).clicked() { install = true; }
            });
            if let Some(p) = self.download_progress { ui.add(egui::ProgressBar::new(p as f32).desired_width(500.0)); }
            if !self.update_status.is_empty() { ui.label(&self.update_status); }
            ui.add_space(10.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(egui::Button::new(RichText::new("Enregistrer").color(Color32::WHITE)).fill(theme::PRIMARY)).clicked() { save = true; }
            });
        });
        if browse { if let Some(p) = system::pick_folder() { self.form.backup_folder = p.to_string_lossy().into_owned(); } }
        if check { self.spawn_check(ctx.clone(), true); }
        if install { if let Some(r) = self.update_found.clone() { self.modal = Some(Modal::UpdateAvailable(r)); } }
        if save {
            let f = self.form.clone();
            // un échec (ex. exécutable non installé) n'empêche pas d'enregistrer les autres réglages
            let mut start = f.start_with_windows;
            if start != system::is_autostart_enabled() {
                if let Err(e) = system::set_autostart(start) { self.notify(e); start = system::is_autostart_enabled(); }
            }
            let mut rem = (f.reminders, f.reminder_hour);
            if rem != (self.settings.reminders_enabled, self.settings.reminder_hour) {
                if let Err(e) = system::set_reminders(f.reminders, f.reminder_hour) { self.notify(e); rem = (self.settings.reminders_enabled, self.settings.reminder_hour); }
            }
            let s = &mut self.settings;
            s.reminders_enabled = rem.0; s.reminder_hour = rem.1;
            s.warn_days = f.warn_days; s.warn_km = f.warn_km; s.auto_backup = f.auto_backup; s.backup_folder = Some(f.backup_folder.trim().to_string());
            s.start_with_windows = start; s.check_updates_at_startup = f.check_updates; s.auto_install_updates = f.auto_install;
            self.save_settings(); open = false; self.refresh_home();
        }
        self.settings_open = open;
    }

    fn modal_window(&mut self, ctx: &egui::Context) {
        let Some(m) = &self.modal else { return };
        enum Act { None, Close, Restore(PathBuf), Install(ReleaseInfo) }
        let mut act = Act::None;
        match m {
            Modal::ConfirmRestore(p) => {
                egui::Window::new("Restaurer une sauvegarde").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    ui.label("Les données actuelles seront remplacées par celles de la sauvegarde.");
                    ui.label(RichText::new(p.display().to_string()).weak());
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new("Restaurer").color(Color32::WHITE)).fill(theme::PRIMARY)).clicked() { act = Act::Restore(p.clone()); }
                        if ui.button("Annuler").clicked() { act = Act::Close; }
                    });
                });
            }
            Modal::UpdateAvailable(r) => {
                egui::Window::new("Mise à jour disponible").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
                    ui.label(format!("La version {} de Parcora est disponible (vous avez la {}).", r.version, Version::current()));
                    ui.label("Parcora va télécharger la mise à jour, se fermer puis redémarrer. Vos données sont conservées.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(RichText::new("Installer maintenant").color(Color32::WHITE)).fill(theme::PRIMARY)).clicked() { act = Act::Install(r.clone()); }
                        if ui.button("Plus tard").clicked() { act = Act::Close; }
                    });
                });
            }
        }
        match act {
            Act::None => {}
            Act::Close => self.modal = None,
            Act::Install(r) => { self.modal = None; self.settings_open = true; self.spawn_download(ctx.clone(), r); }
            Act::Restore(p) => {
                self.modal = None;
                self.screen = Screen::Home; // ferme les connexions SQLite avant de remplacer les fichiers
                // filet de sécurité : sauvegarde des données actuelles avant de les remplacer
                let safety = backup::backup(&self.store, &self.settings.backup_dir(&self.data_folder()), chrono::Local::now().naive_local());
                match (safety, backup::restore(&self.store, &p)) {
                    (_, Err(e)) => self.notify(format!("Échec de la restauration : {e}")),
                    (Ok(s), Ok(())) => self.notify(format!("Restauration terminée. Vos anciennes données ont été sauvegardées dans {}", s.display())),
                    (Err(_), Ok(())) => self.notify("Restauration terminée."),
                }
                self.refresh_home();
            }
        }
    }
}

impl eframe::App for ParcoraApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_messages(ctx);
        self.header(ctx);

        if let Some((_, t)) = &self.notice { if t.elapsed() > Duration::from_secs(8) { self.notice = None; } else { ctx.request_repaint_after(Duration::from_secs(1)); } }
        if let Some((text, _)) = self.notice.clone() {
            egui::TopBottomPanel::bottom("notice").show(ctx, |ui| { ui.horizontal(|ui| { ui.label(&text); if ui.small_button("×").clicked() { self.notice = None; } }); });
        }

        let mut next: Option<Screen> = None;
        egui::CentralPanel::default().show(ctx, |ui| {
            match &mut self.screen {
                Screen::Home => { if let Some(space) = self.home(ui) {
                    match SpaceView::open(&self.store, space) { Ok(v) => next = Some(Screen::Space(Box::new(v))), Err(e) => self.notice = Some((format!("Impossible d'ouvrir l'espace : {e}"), Instant::now())) }
                } }
                Screen::Space(view) => { if let SpaceEvent::Back = view.show(ctx, ui, &self.settings) { next = Some(Screen::Home); } }
            }
        });
        if let Some(n) = next { let home = matches!(n, Screen::Home); self.screen = n; if home { self.refresh_home(); } }

        self.settings_window(ctx);
        self.modal_window(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) { self.save_current(); }
}
