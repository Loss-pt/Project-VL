//! Application Parcora (egui) : accueil, espaces, paramètres, sauvegardes, mises à jour.

pub mod space_view;
pub mod system;
pub mod theme;
pub mod filters;
pub mod fx;
pub mod options_form;
pub mod widgets;
pub mod wizard;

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
/// Véhicule listé sur l'accueil (recherche globale et « derniers ajoutés »).
struct HomeVehicle { space: Space, name: String, sub: String }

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
    home_index: Vec<HomeVehicle>,
    home_recent: Vec<HomeVehicle>,
    home_search: String,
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
    boot_start: Instant,
    boot_stage: u8,
    shown_at: Instant,
}

#[derive(Default, Clone)]
struct SettingsForm { dark: bool, warn_days: i64, warn_km: i64, backup_folder: String, auto_backup: bool, start_with_windows: bool, check_updates: bool, auto_install: bool, reminders: bool, reminder_hour: u32 }

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 { let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8; Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b())) }

/// Courbe d'accélération douce (0..1).
pub fn ease(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

impl ParcoraApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // si le dossier de données n'est pas accessible, on travaille dans un dossier temporaire plutôt que de planter au démarrage
        let (folder, store) = match SpaceStore::new(&SpaceStore::default_folder()) {
            Ok(s) => (SpaceStore::default_folder(), s),
            Err(_) => {
                let tmp = std::env::temp_dir().join("Parcora");
                (tmp.clone(), SpaceStore::new(&tmp).expect("dossier temporaire"))
            }
        };
        let settings = AppSettings::load(&folder);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        theme::load_system_font(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx, settings.is_dark());

        let (tx, rx) = channel();
        Self { store, settings, screen: Screen::Home, home_cards: vec![], home_alerts: vec![], home_index: vec![], home_recent: vec![], home_search: String::new(), notice: None, modal: None, settings_open: false,
            form: SettingsForm::default(), tx, rx, update_status: String::new(), update_found: None, download_progress: None, busy_update: false, boot_start: Instant::now(), boot_stage: 0, shown_at: Instant::now() }
    }

    /// Démarrage en étapes (une par image) pour que l'écran de chargement s'anime pendant le travail.
    fn boot_step(&mut self, ctx: &egui::Context) {
        match self.boot_stage {
            1 => {
                let folder = self.data_folder();
                if self.settings.auto_backup { let _ = backup::auto_backup(&self.store, &self.settings.backup_dir(&folder), chrono::Local::now().naive_local(), 10); }
            }
            2 => { system::refresh_autostart_path(); system::refresh_reminders(self.settings.reminders_enabled, self.settings.reminder_hour); }
            3 => self.refresh_home(),
            4 => { if self.settings.check_updates_at_startup && system::is_installed_exe() { self.spawn_check(ctx.clone(), false); } }
            _ => {}
        }
        self.boot_stage += 1;
    }

    fn boot_label(&self) -> &'static str {
        match self.boot_stage { 0 | 1 => "Chargement…", 2 => "Sauvegarde de sécurité…", 3 => "Préparation des rappels…", 4 => "Analyse des échéances…", _ => "Prêt" }
    }

    fn splash(&self, ctx: &egui::Context) {
        let pal = theme::palette(self.settings.is_dark());
        let appear = ease(self.boot_start.elapsed().as_secs_f32() / 0.5);
        let progress = ctx.animate_value_with_time(egui::Id::new("boot-progress"), (self.boot_stage as f32 / 6.0).min(1.0), 0.35);
        egui::CentralPanel::default().frame(egui::Frame::none().fill(pal.bg)).show(ctx, |ui| {
            ui.set_opacity(appear);
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() / 2.0 - 130.0).max(20.0) + (1.0 - appear) * 14.0);
                ui.add(egui::Image::from_bytes("bytes://parcora-logo.png", include_bytes!("../../assets/parcora.png").as_slice()).fit_to_exact_size(egui::vec2(96.0, 96.0)));
                ui.add_space(10.0);
                ui.label(RichText::new("Parcora").size(34.0).strong().color(theme::SECONDARY));
                ui.label(RichText::new("Gestion de parc de véhicules").color(pal.muted));
                ui.add_space(22.0);
                ui.add(egui::Spinner::new().size(34.0).color(theme::PRIMARY));
                ui.add_space(10.0);
                ui.label(RichText::new(self.boot_label()).color(pal.text));
                ui.add_space(8.0);
                ui.add(egui::ProgressBar::new(progress).desired_width(260.0).desired_height(6.0).fill(theme::PRIMARY));
                ui.add_space(18.0);
                ui.label(RichText::new(format!("Version {}", crate::VERSION)).small().color(pal.muted));
            });
        });
    }

    fn data_folder(&self) -> PathBuf { self.store.folder.clone() }
    fn notify(&mut self, text: impl Into<String>) { self.notice = Some((text.into(), Instant::now())); }

    fn save_settings(&mut self) { if let Err(e) = self.settings.save(&self.data_folder()) { self.notify(format!("Paramètres non enregistrés : {e}")); } }

    fn refresh_home(&mut self) {
        self.home_cards.clear(); self.home_alerts.clear(); self.home_index.clear(); self.home_recent.clear();
        for space in [Space::Fleet, Space::Personal, Space::Game] {
            let data = self.store.load(space).unwrap_or_default();
            let list = alerts::compute(&data, today(), self.settings.warn_days, self.settings.warn_km);
            self.home_cards.push(HomeCard { space, vehicles: data.vehicles.len(), alerts: list.len() });
            for a in list.into_iter().take(5) { self.home_alerts.push((space, a)); }
            let hv = |v: &Vehicle| HomeVehicle { space, name: v.display(), sub: [v.brand.clone(), v.model.clone()].into_iter().flatten().collect::<Vec<_>>().join(" ") };
            for v in &data.vehicles { self.home_index.push(hv(v)); }
            let mut recent: Vec<&Vehicle> = data.vehicles.iter().collect();
            recent.sort_by_key(|v| std::cmp::Reverse(v.id));
            for v in recent.into_iter().take(2) { self.home_recent.push(hv(v)); }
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
        let dark = self.settings.is_dark();
        let pal = theme::palette(dark);
        let mut do_backup = false; let mut do_restore = false; let mut do_settings = false;
        egui::TopBottomPanel::top("header").frame(egui::Frame::none().fill(pal.surface).stroke(egui::Stroke::new(1.0_f32, pal.border)).inner_margin(egui::Margin::symmetric(24.0, 10.0))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Image::from_bytes("bytes://parcora.png", include_bytes!("../../assets/parcora.png").as_slice()).fit_to_exact_size(egui::vec2(30.0, 30.0)));
                ui.label(RichText::new("Parcora").size(22.0).strong().color(theme::accent_text(dark)));
                ui.label(RichText::new("Gestion de parc de véhicules").color(pal.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if fx::ghost(ui, "Paramètres", dark).clicked() { do_settings = true; }
                    if fx::ghost(ui, "Restaurer", dark).clicked() { do_restore = true; }
                    if fx::ghost(ui, "Sauvegarder", dark).clicked() { do_backup = true; }
                });
            });
        });
        self.header_actions(ctx, do_backup, do_restore, do_settings);
    }

    fn header_actions(&mut self, ctx: &egui::Context, do_backup: bool, do_restore: bool, do_settings: bool) {
        let _ = ctx;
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
                start_with_windows: system::is_autostart_enabled(), check_updates: s.check_updates_at_startup, auto_install: s.auto_install_updates, reminders: s.reminders_enabled, reminder_hour: s.reminder_hour, dark: s.is_dark() };
            if !system::is_installed_exe() && self.update_status.is_empty() { self.update_status = "Mode développement : la mise à jour et le démarrage automatiques ne fonctionnent qu'avec Parcora.exe.".into(); }
            self.settings_open = true;
        }
    }

    /// Accueil : retourne l'espace à ouvrir (avec une recherche à préremplir éventuelle).
    fn home(&mut self, ui: &mut egui::Ui) -> Option<(Space, String)> {
        let dark = self.settings.is_dark();
        let pal = theme::palette(dark);
        let t = self.shown_at.elapsed().as_secs_f32();
        let mut open: Option<(Space, String)> = None;
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().auto_shrink([false; 2]).show(ui, |ui| {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Bienvenue").size(30.0).strong());
                    ui.label(RichText::new("Choisissez un espace ou cherchez un véhicule.").color(pal.muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.home_search).hint_text("Rechercher dans tous les espaces…").desired_width(360.0).margin(egui::vec2(14.0, 9.0)));
                });
            });
            ui.add_space(14.0);
            let q = self.home_search.trim().to_lowercase();
            if !q.is_empty() {
                let hits: Vec<&HomeVehicle> = self.home_index.iter().filter(|h| h.name.to_lowercase().contains(&q) || h.sub.to_lowercase().contains(&q)).collect();
                ui.label(RichText::new(format!("{} véhicule(s) trouvé(s)", hits.len())).color(pal.muted));
                ui.add_space(6.0);
                for (i, h) in hits.iter().take(40).enumerate() {
                    let k = fx::stagger(t.max(0.3), 0, 0.0, 0.3) * ease(((self.home_search.len() as f32) * 0.0 + 1.0).min(1.0)) ;
                    let _ = (i, k);
                    let r = egui::Frame::none().fill(pal.surface).stroke(egui::Stroke::new(1.0_f32, pal.border)).rounding(12.0).inner_margin(egui::Margin::symmetric(14.0, 9.0)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&h.name).strong());
                            ui.label(RichText::new(&h.sub).color(pal.muted));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.label(RichText::new(h.space.label()).color(theme::accent_text(dark))); });
                        });
                    }).response;
                    let r = ui.interact(r.rect, ui.id().with(("hit", i)), egui::Sense::click());
                    if r.hovered() { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand); ui.painter().rect_stroke(r.rect, 12.0, egui::Stroke::new(1.5_f32, theme::accent_text(dark))); }
                    if r.clicked() { open = Some((h.space, self.home_search.trim().to_string())); }
                    ui.add_space(4.0);
                }
                return;
            }
            // --- grandes cartes colorées ---
            let gap = 20.0;
            let w = ((ui.available_width() - 2.0 * gap) / 3.0).floor();
            let (rect0, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 250.0), egui::Sense::hover());
            let order = [Space::Game, Space::Personal, Space::Fleet];
            for (i, space) in order.iter().enumerate() {
                let Some(card) = self.home_cards.iter().find(|c| c.space == *space) else { continue };
                let k = fx::stagger(t, i, 0.09, 0.5);
                let base = egui::Rect::from_min_size(rect0.min + egui::vec2(i as f32 * (w + gap), 0.0), egui::vec2(w, 250.0));
                let id = ui.id().with(("home-card", i));
                let resp = ui.interact(base, id, egui::Sense::click());
                let hot = ctx.animate_bool_with_time(id.with("hot"), resp.hovered(), 0.18);
                let rect = base.translate(egui::vec2(0.0, (1.0 - k) * 26.0 - hot * 4.0));
                let (c0, c1, desc) = match space {
                    Space::Game => (rgb(0x1D3F72, dark, 0x16294A), rgb(0x3A6EC0, dark, 0x2B538F), "Flotte du jeu en ligne, suivie manuellement."),
                    Space::Personal => (rgb(0x0F5C4E, dark, 0x0C3F36), rgb(0x2E9C86, dark, 0x1F7A68), "Documents, entretien et rappels."),
                    Space::Fleet => (rgb(0x8A4B00, dark, 0x6B3A00), rgb(0xD98A1F, dark, 0xB06E14), "Bus, autocars et véhicules de service."),
                };
                let p = ui.painter();
                if hot > 0.0 || k > 0.0 { p.add(egui::epaint::Shadow { offset: egui::vec2(0.0, 6.0 + 6.0 * hot), blur: 14.0 + 12.0 * hot, spread: 0.0, color: Color32::from_black_alpha((26.0 + 30.0 * hot) as u8) }.as_shape(rect, 22.0)); }
                fx::gradient_rounded(p, rect, 22.0, c0, c1, k);
                p.circle_filled(rect.right_top() + egui::vec2(-72.0 + hot * 4.0, 72.0), 54.0 + hot * 6.0, Color32::from_white_alpha((30.0 * k) as u8));
                let white = Color32::WHITE.gamma_multiply(k);
                let tile = egui::Rect::from_min_size(rect.min + egui::vec2(24.0, 24.0), egui::vec2(52.0, 52.0));
                p.rect_filled(tile, 14.0, Color32::from_rgba_unmultiplied(255, 255, 255, (240.0 * k) as u8));
                let inner = tile.shrink(10.0);
                match space {
                    Space::Game => { p.text(tile.center(), egui::Align2::CENTER_CENTER, "TM", egui::FontId::proportional(18.0), Color32::from_rgb(0x1D, 0x3F, 0x72).gamma_multiply(k)); }
                    Space::Personal => fx::paint_car(p, inner, Color32::from_rgb(0x0F, 0x5C, 0x4E).gamma_multiply(k)),
                    Space::Fleet => fx::paint_bus(p, inner, Color32::from_rgb(0x8A, 0x4B, 0x00).gamma_multiply(k)),
                }
                p.text(rect.min + egui::vec2(24.0, 100.0), egui::Align2::LEFT_CENTER, space.label(), egui::FontId::proportional(24.0), white);
                p.text(rect.min + egui::vec2(24.0, 128.0), egui::Align2::LEFT_CENTER, desc, egui::FontId::proportional(13.5), Color32::WHITE.gamma_multiply(0.85 * k));
                let n = fx::count_up(&ctx, id.with("n"), card.vehicles);
                let big = p.layout_no_wrap(n.to_string(), egui::FontId::proportional(44.0), white);
                let bpos = egui::pos2(rect.left() + 24.0, rect.bottom() - 24.0 - big.size().y);
                let bw = big.size().x;
                p.galley_with_override_text_color(bpos, big, white);
                p.text(egui::pos2(rect.left() + 24.0 + bw + 8.0, rect.bottom() - 32.0), egui::Align2::LEFT_BOTTOM, "véhicules", egui::FontId::proportional(14.0), Color32::WHITE.gamma_multiply(0.85 * k));
                let label = if card.alerts == 0 { "Aucune alerte".to_string() } else if card.alerts == 1 { "1 alerte".into() } else { format!("{} alertes", card.alerts) };
                let g = p.layout_no_wrap(label, egui::FontId::proportional(13.5), Color32::from_rgb(0x1F, 0x2A, 0x37).gamma_multiply(k));
                let pill = egui::Rect::from_min_size(egui::pos2(rect.right() - 24.0 - g.size().x - 28.0, rect.bottom() - 24.0 - 34.0), egui::vec2(g.size().x + 28.0, 34.0));
                p.rect_filled(pill, 17.0, Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * k) as u8));
                p.galley_with_override_text_color(pill.center() - g.size() / 2.0, g, Color32::from_rgb(0x1F, 0x2A, 0x37).gamma_multiply(k));
                if resp.hovered() { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand); }
                if resp.clicked() { open = Some((*space, String::new())); }
            }
            ui.add_space(20.0);
            // --- échéances + derniers ajouts ---
            let w2 = ((ui.available_width() - gap) / 2.0).floor();
            let kk = fx::stagger(t, 3, 0.09, 0.5);
            ui.scope(|ui| {
                ui.set_opacity(kk);
                if kk < 1.0 { ui.add_space((1.0 - kk) * 16.0); }
                ui.horizontal_top(|ui| {
                    let card = |ui: &mut egui::Ui, title: &str, body: &mut dyn FnMut(&mut egui::Ui)| {
                        egui::Frame::none().fill(pal.surface).stroke(egui::Stroke::new(1.0_f32, pal.border)).rounding(18.0).inner_margin(egui::Margin::same(20.0)).show(ui, |ui| {
                            ui.set_width(w2 - 42.0); ui.set_min_height(210.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(title).size(17.0).strong());
                                ui.add_space(8.0);
                                body(ui);
                            });
                        });
                    };
                    card(ui, "Échéances à surveiller", &mut |ui| {
                        if self.home_alerts.is_empty() { ui.label(RichText::new("Aucune échéance proche ou dépassée.").color(pal.muted)); }
                        for (space, a) in self.home_alerts.iter().take(6) {
                            let over = a.level == AlertLevel::Overdue;
                            let when = match (a.days_left, a.due_km) {
                                (Some(d), _) if d < 0 => format!("dépassé de {} j", -d), (Some(0), _) => "aujourd'hui".into(), (Some(d), _) => format!("dans {d} j"),
                                (None, Some(k)) => format!("à {k} km"), _ => String::new() };
                            ui.horizontal(|ui| {
                                let (r, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                                ui.painter().circle_filled(r.center() + egui::vec2(0.0, 2.0), 5.0, if over { Color32::from_rgb(0xC0, 0x39, 0x2B) } else { Color32::from_rgb(0xE0, 0x8A, 0x00) });
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(format!("{} · {}", a.vehicle_name, a.what)).strong());
                                    ui.label(RichText::new(format!("{when} · {}", space.label())).small().color(pal.muted));
                                });
                            });
                            ui.add_space(4.0);
                        }
                    });
                    ui.add_space(gap - 2.0);
                    card(ui, "Derniers véhicules ajoutés", &mut |ui| {
                        if self.home_recent.is_empty() { ui.label(RichText::new("Aucun véhicule pour l'instant.").color(pal.muted)); }
                        for (i, h) in self.home_recent.iter().take(5).enumerate() {
                            let r = ui.horizontal(|ui| {
                                let (tile, _) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
                                let (bg, fg) = match h.space { Space::Game => (rgb(0xDCE8F7, dark, 0x1E3355), rgb(0x1D3F72, dark, 0xA9C7F5)), Space::Personal => (rgb(0xDDF3E4, dark, 0x17382A), rgb(0x14532D, dark, 0x8FE0AE)), Space::Fleet => (rgb(0xFFE9C7, dark, 0x4A3715), rgb(0x7A3E00, dark, 0xF8C77A)) };
                                ui.painter().rect_filled(tile, 10.0, bg);
                                let ini: String = h.name.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>().to_uppercase();
                                ui.painter().text(tile.center(), egui::Align2::CENTER_CENTER, ini, egui::FontId::proportional(13.0), fg);
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(if h.sub.is_empty() || h.name.contains(&h.sub) { h.name.clone() } else { format!("{} · {}", h.name, h.sub) }).strong());
                                    ui.label(RichText::new(h.space.label()).small().color(pal.muted));
                                });
                            }).response;
                            let r = ui.interact(r.rect, ui.id().with(("recent", i)), egui::Sense::click());
                            if r.hovered() { ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand); }
                            if r.clicked() { open = Some((h.space, h.name.clone())); }
                            ui.add_space(6.0);
                        }
                    });
                });
            });
            let _ = w;
        });
        open
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        if !self.settings_open { return; }
        let mut open = self.settings_open; let mut do_backup = false; let mut do_restore = false; let mut save = false; let mut check = false; let mut install = false; let mut browse = false;
        egui::Window::new("Paramètres").open(&mut open).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            ui.set_width(540.0);
            let h = |ui: &mut egui::Ui, t: &str| { ui.add_space(8.0); ui.label(RichText::new(t).size(16.0).strong().color(theme::SECONDARY)); };
            h(ui, "Apparence");
            ui.horizontal(|ui| {
                ui.label("Thème");
                if ui.selectable_label(!self.form.dark, "  Clair  ").clicked() { self.form.dark = false; }
                if ui.selectable_label(self.form.dark, "  Sombre  ").clicked() { self.form.dark = true; }
            });
            h(ui, "Alertes");
            ui.horizontal(|ui| { ui.label("Alerte avant échéance (jours)"); ui.add(egui::DragValue::new(&mut self.form.warn_days).range(0..=365)); });
            ui.horizontal(|ui| { ui.label("Alerte avant entretien (km)"); ui.add(egui::DragValue::new(&mut self.form.warn_km).range(0..=100_000).speed(50)); });
            h(ui, "Sauvegardes");
            ui.horizontal(|ui| { ui.label("Dossier"); ui.add(egui::TextEdit::singleline(&mut self.form.backup_folder).desired_width(320.0)); if ui.button("Parcourir…").clicked() { browse = true; } });
            ui.checkbox(&mut self.form.auto_backup, "Sauvegarde automatique (une par jour, 10 conservées)");
            ui.horizontal(|ui| {
                if ui.button("Sauvegarder maintenant").clicked() { do_backup = true; }
                if ui.button("Restaurer une sauvegarde…").clicked() { do_restore = true; }
            });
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
        if do_backup || do_restore { self.header_actions(ctx, do_backup, do_restore, false); }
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
            let new_dark = f.dark; s.theme = if new_dark { "Dark".into() } else { "Light".into() };
            s.start_with_windows = start; s.check_updates_at_startup = f.check_updates; s.auto_install_updates = f.auto_install;
            theme::apply(ctx, self.settings.is_dark());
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
        // écran de chargement : au moins 1,6 s, le temps de faire les étapes de démarrage
        if self.boot_stage < 6 || self.boot_start.elapsed() < Duration::from_millis(1600) {
            if self.boot_stage < 6 && self.boot_start.elapsed() > Duration::from_millis(120 * (self.boot_stage as u64 + 1)) { self.boot_step(ctx); }
            self.splash(ctx);
            ctx.request_repaint();
            if self.boot_stage >= 6 && self.boot_start.elapsed() >= Duration::from_millis(1600) { self.shown_at = Instant::now(); }
            return;
        }
        let mut bar_event = SpaceEvent::None;
        match &mut self.screen {
            Screen::Home => self.header(ctx),
            Screen::Space(view) => bar_event = view.top_bar(ctx, &self.settings),
        }
        if let SpaceEvent::Settings = bar_event { self.header_actions(ctx, false, false, true); }

        if let Some((_, t)) = &self.notice { if t.elapsed() > Duration::from_secs(8) { self.notice = None; } else { ctx.request_repaint_after(Duration::from_secs(1)); } }
        if let Some((text, _)) = self.notice.clone() {
            egui::TopBottomPanel::bottom("notice").show(ctx, |ui| { ui.horizontal(|ui| { ui.label(&text); if ui.small_button("×").clicked() { self.notice = None; } }); });
        }

        let mut next: Option<Screen> = None;
        let fade = ease(self.shown_at.elapsed().as_secs_f32() / 0.35);
        if fade < 1.0 { ctx.request_repaint(); }
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.set_opacity(fade);
            if fade < 1.0 { ui.add_space((1.0 - fade) * 14.0); }
            match &mut self.screen {
                Screen::Home => { if let Some((space, query)) = self.home(ui) {
                    match SpaceView::open(&self.store, space) { Ok(mut v) => { v.set_search(query); next = Some(Screen::Space(Box::new(v))) }, Err(e) => self.notice = Some((format!("Impossible d'ouvrir l'espace : {e}"), Instant::now())) }
                } }
                Screen::Space(view) => { view.show(ctx, ui, &self.settings); if let SpaceEvent::Back = bar_event { next = Some(Screen::Home); } }
            }
        });
        if let Some(n) = next { let home = matches!(n, Screen::Home); self.screen = n; self.shown_at = Instant::now(); if home { self.refresh_home(); } }

        self.settings_window(ctx);
        self.modal_window(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) { self.save_current(); }
}

/// Couleur claire `light` (0xRRGGBB) ou sa variante sombre `dark_rgb`.
fn rgb(light: u32, dark: bool, dark_rgb: u32) -> Color32 { let v = if dark { dark_rgb } else { light }; Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8) }
