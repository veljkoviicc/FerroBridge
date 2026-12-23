//! FerroBridge desktop application - egui pages and state.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::compat::{self, Evidence, Verdict, VerdictLevel};
use crate::config::{self, CvarChange, CvarValueType, Settings};
use crate::hw::report::HardwareReport;
use crate::launcher::{ClientLauncher, ClientPhase};
use crate::paths::{self, RustInstall};
use crate::server::{ServerManager, ServerPhase};
use crate::{logging, theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Hardware,
    CpuCompat,
    Gpu,
    Dependencies,
    RustStaging,
    ServerMgr,
    Launcher,
    Profiles,
    Benchmark,
    Diagnostics,
    Settings,
}

impl Page {
    pub fn label(&self) -> &'static str {
        match self {
            Page::Dashboard => "Dashboard",
            Page::Hardware => "Hardware Detection",
            Page::CpuCompat => "CPU Compatibility",
            Page::Gpu => "GPU Analysis",
            Page::Dependencies => "Dependencies",
            Page::RustStaging => "RustStaging Installation",
            Page::ServerMgr => "Local Server Manager",
            Page::Launcher => "Game Launcher",
            Page::Profiles => "Performance Profiles",
            Page::Benchmark => "Benchmark",
            Page::Diagnostics => "Diagnostics",
            Page::Settings => "Settings",
        }
    }
    pub fn groups() -> [(&'static str, &'static [Page]); 5] {
        [
            ("OVERVIEW", &[Page::Dashboard]),
            ("ANALYSIS", &[Page::Hardware, Page::CpuCompat, Page::Gpu, Page::Dependencies, Page::RustStaging]),
            ("RUN", &[Page::ServerMgr, Page::Launcher]),
            ("TUNING", &[Page::Profiles, Page::Benchmark]),
            ("TOOLS", &[Page::Diagnostics, Page::Settings]),
        ]
    }
}

pub struct FerroBridgeApp {
    pub settings: Settings,
    pub page: Page,
    pub report: Option<HardwareReport>,
    pub verdict: Option<Verdict>,
    pub installs: Vec<RustInstall>,
    pub selected_install: Option<usize>,
    pub sde_path: Option<PathBuf>,
    pub server: ServerManager,
    pub launcher: ClientLauncher,
    pub cvar_current: HashMap<String, String>,
    pub cvar_override: Vec<(bool, String)>,
    pub profile_msg: String,
    pub backups: Vec<PathBuf>,
    pub hardware_json: String,
    pub last_action: String,
    shown_page: Page,
    page_started: Instant,
}

impl FerroBridgeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        logging::info("app", "FerroBridge desktop starting");
        let settings = Settings::load();
        let mut app = Self {
            settings,
            page: Page::Dashboard,
            report: None,
            verdict: None,
            installs: Vec::new(),
            selected_install: None,
            sde_path: None,
            server: ServerManager::new(),
            launcher: ClientLauncher::new(),
            cvar_current: HashMap::new(),
            cvar_override: config::cvar_defs().iter().map(|_| (false, String::new())).collect(),
            profile_msg: String::new(),
            backups: Vec::new(),
            hardware_json: String::new(),
            last_action: String::new(),
            shown_page: Page::Dashboard,
            page_started: Instant::now(),
        };
        app.discover();
        app.detect_hardware();
        app.reload_cvars();
        app.backups = config::list_backups();
        app
    }

    pub fn detect_hardware(&mut self) {
        let t = std::time::Instant::now();
        let rep = crate::hw::report::detect();
        self.hardware_json = serde_json::to_string_pretty(&rep).unwrap_or_default();
        logging::info(
            "hw",
            &format!(
                "detected {} / {} / {} MB RAM / vulkan={} device(s) in {} ms",
                rep.cpu.brand,
                rep.gpu.devices.first().map(|d| d.name.as_str()).unwrap_or("no GPU"),
                rep.memory.total_mb,
                rep.gpu.devices.len(),
                t.elapsed().as_millis()
            ),
        );
        self.verdict = Some(compat::evaluate(
            &rep.cpu,
            &rep.gpu,
            self.sde_path.is_some(),
            self.sde_path.as_ref().map(|p| p.display().to_string()).as_deref(),
        ));
        self.report = Some(rep);
    }

    pub fn discover(&mut self) {
        self.sde_path = paths::discover_sde(if self.settings.sde_exe.is_empty() { None } else { Some(&self.settings.sde_exe) });
        self.installs = paths::discover_rust_installations(if self.settings.game_dir.is_empty() { None } else { Some(&self.settings.game_dir) });
        if self.selected_install.is_none() && !self.installs.is_empty() {
            self.selected_install = Some(0);
            if self.settings.game_dir.is_empty() {
                if let Some(d) = &self.installs[0].game_dir {
                    self.settings.game_dir = d.to_string_lossy().to_string();
                }
            }
        }
        // pick the install matching settings.game_dir if present
        if let Some(gd) = self.selected_game_dir() {
            if let Some(idx) = self.installs.iter().position(|i| i.game_dir.as_deref() == Some(gd.as_path())) {
                self.selected_install = Some(idx);
            }
        }
        if self.sde_path.is_some() {
            self.last_action = "Intel SDE detected · RustStaging ready".into();
        }
        if let Some(rep) = &self.report {
            self.verdict = Some(compat::evaluate(
                &rep.cpu,
                &rep.gpu,
                self.sde_path.is_some(),
                self.sde_path.as_ref().map(|p| p.display().to_string()).as_deref(),
            ));
        }
    }

    pub fn selected_game_dir(&self) -> Option<PathBuf> {
        if !self.settings.game_dir.trim().is_empty() {
            return Some(PathBuf::from(self.settings.game_dir.trim()));
        }
        self.installs
            .get(self.selected_install.unwrap_or(0))
            .and_then(|i| i.game_dir.clone())
    }

    pub fn reload_cvars(&mut self) {
        self.cvar_current.clear();
        if let Some(gd) = self.selected_game_dir() {
            if let Ok(text) = std::fs::read_to_string(config::client_cfg_path(&gd)) {
                for d in config::cvar_defs() {
                    if let Some(v) = config::read_cvar(&text, d.key) {
                        self.cvar_current.insert(d.key.to_string(), v);
                    }
                }
            }
        }
    }

    fn start_server(&mut self) {
        let Some(gd) = self.selected_game_dir() else {
            self.last_action = "No RustStaging directory selected".into();
            return;
        };
        match self.server.start(&gd, &self.settings) {
            Ok(()) => self.last_action = format!("Server starting on UDP {}", self.settings.server_port),
            Err(e) => {
                self.last_action = format!("Server error: {e}");
                logging::error("server", &e);
            }
        }
    }

    fn launch_client(&mut self) {
        let Some(gd) = self.selected_game_dir() else {
            self.last_action = "No RustStaging directory selected".into();
            return;
        };
        let Some(sde) = self.sde_path.clone() else {
            self.last_action = "Intel SDE not found - set the path on the Dependencies page".into();
            return;
        };
        match self.launcher.start(&gd, &sde, self.settings.server_port) {
            Ok(()) => self.last_action = "Client launched under Intel SDE".into(),
            Err(e) => {
                self.last_action = format!("Launch error: {e}");
                logging::error("launcher", &e);
            }
        }
    }

    fn start_complete_session(&mut self) {
        let Some(gd) = self.selected_game_dir() else {
            self.last_action = "No RustStaging directory selected".into();
            return;
        };
        let Some(sde) = self.sde_path.clone() else {
            self.last_action = "Intel SDE not found - set the path on the Dependencies page".into();
            return;
        };
        // EAC guard happens inside launcher.start too; check early for a clear message.
        if let Some(p) = crate::win32::eac_running() {
            self.last_action = format!("Easy Anti-Cheat is running ({p}) - close it first. FerroBridge never starts EAC.");
            return;
        }
        if self.server.status().phase == ServerPhase::Running && self.server.status().port == self.settings.server_port {
            self.launch_client();
            return;
        }
        let mut s = self.settings.clone();
        s.keep_server = self.settings.keep_server;
        let mgr = self.server.clone();
        let launcher = self.launcher.clone();
        let need_start = !mgr.is_active();
        self.last_action = "Starting complete research session...".into();
        std::thread::spawn(move || {
            if need_start {
                match mgr.start(&gd, &s) {
                    Ok(()) => {}
                    Err(e) => {
                        logging::error("session", &format!("server start failed: {e}"));
                        return;
                    }
                }
            }
            // wait until server running (max wait_sec + 15)
            let t0 = std::time::Instant::now();
            loop {
                let st = mgr.status();
                match st.phase {
                    ServerPhase::Running => break,
                    ServerPhase::Failed(e) => {
                        logging::error("session", &format!("server failed: {e}"));
                        return;
                    }
                    _ => {}
                }
                if t0.elapsed().as_secs() > s.server_wait_sec + 15 {
                    logging::error("session", "server readiness wait timed out");
                    return;
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            match launcher.start(&gd, &sde, s.server_port) {
                Ok(()) => logging::info("session", "client launched after server ready"),
                Err(e) => logging::error("session", &format!("client launch failed: {e}")),
            }
        });
    }

    fn stop_session(&mut self) {
        let _ = self.launcher.stop();
        let _ = self.server.stop();
        self.last_action = "Session stopped".into();
    }

    fn session_status_line(&self) -> String {
        let sp = self.server.status().phase;
        let cp = self.launcher.status().phase;
        let client_active = self.launcher.is_active();
        match (&sp, &cp) {
            (ServerPhase::Failed(e), _) => format!("Session failed: server: {e}"),
            (_, ClientPhase::Failed(e)) => format!("Session failed: client: {e}"),
            (ServerPhase::Running, _) if !client_active => {
                "Server ready - launching research client under Intel SDE...".into()
            }
            (ServerPhase::Running, ClientPhase::Booting) => {
                "Research session active - server RUNNING, client BOOTING under Intel SDE".into()
            }
            (ServerPhase::Running, ClientPhase::Menu) => {
                "Research session active - server RUNNING, client AT MENU".into()
            }
            (ServerPhase::Running, ClientPhase::Exited(_)) => {
                "Research client exited - local server still RUNNING".into()
            }
            (ServerPhase::Starting, _) | (ServerPhase::Stopped, _) if !client_active => {
                "Starting local server...".into()
            }
            (_, ClientPhase::Stopped) if !client_active => "Research session ended".into(),
            _ => "Research session active".into(),
        }
    }
}

impl eframe::App for FerroBridgeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().request_repaint_after(Duration::from_millis(400));
        if self.page != self.shown_page {
            self.shown_page = self.page;
            self.page_started = Instant::now();
        }
        let page_t = (self.page_started.elapsed().as_secs_f32() / 0.26).clamp(0.0, 1.0);
        if page_t < 1.0 {
            ui.ctx().request_repaint();
        }
        let page_e = theme::ease_out(page_t);
        let ctx = ui.ctx().clone();

        egui::Panel::top("top")
            .frame(egui::Frame::new().fill(theme::BG_TOP).inner_margin(egui::Margin::symmetric(16, 9)))
            .show(ui, |ui| {
                let r = ui.max_rect().expand2(egui::vec2(24.0, 16.0));
                theme::vertical_gradient(ui.painter(), r, theme::BG_TOP, theme::BG);
                theme::glow(ui.painter(), egui::pos2(r.left() + 110.0, r.top() + 4.0), 190.0, theme::ACCENT, 0.10);
                let line = egui::Rect::from_min_size(egui::pos2(r.left(), r.bottom() - 1.0), egui::vec2(r.width() * 0.45, 1.0));
                theme::horizontal_gradient(ui.painter(), line, theme::with_alpha(theme::ACCENT, 150), theme::with_alpha(theme::ACCENT, 0));
                ui.horizontal(|ui| {
                    theme::logo(ui, 32.0);
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.add_space(1.0);
                        ui.label(egui::RichText::new("FERROBRIDGE").strong().size(16.5).color(theme::TEXT));
                        ui.label(
                            egui::RichText::new("Ferrite compatibility & performance platform  ·  made by Vortex Systems")
                                .size(10.5)
                                .color(theme::MUTED),
                        );
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(v) = &self.verdict {
                            let (txt, col) = verdict_badge(v.level);
                            theme::badge(ui, txt, col);
                        }
                        match crate::win32::eac_running() {
                            Some(_) => theme::badge(ui, "EAC RUNNING", theme::pulse_color(&ctx, theme::ERR)),
                            None => theme::badge(ui, "EAC OFF", theme::MUTED),
                        };
                        ui.label(egui::RichText::new(format!("v{}  /  {}", env!("CARGO_PKG_VERSION"), self.page.label())).size(11.5).color(theme::MUTED));
                    });
                });
            });

        egui::Panel::left("nav")
            .resizable(false)
            .exact_size(220.0)
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(egui::Margin::symmetric(10, 8)))
            .show(ui, |ui| {
                let r = ui.max_rect().expand2(egui::vec2(14.0, 14.0));
                theme::vertical_gradient(ui.painter(), r, theme::BG, theme::PANEL_BOTTOM);
                let mut switched = false;
                for (gi, (title, pages)) in Page::groups().iter().enumerate() {
                    if gi > 0 {
                        ui.add_space(9.0);
                    }
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(*title).size(9.5).strong().color(theme::with_alpha(theme::MUTED, 200)));
                    });
                    ui.add_space(2.0);
                    for p in pages.iter() {
                        if nav_button(ui, *p, &mut self.page) {
                            switched = true;
                        }
                    }
                }
                if switched && self.page == Page::Profiles {
                    self.reload_cvars();
                    self.backups = config::list_backups();
                }

                let sp = self.server.status().phase.clone();
                let (stxt, scol) = server_badge(sp.clone());
                let scol = if matches!(sp, ServerPhase::Starting | ServerPhase::Running) {
                    theme::pulse_color(&ctx, scol)
                } else {
                    scol
                };
                let cp = self.launcher.status().phase.clone();
                let (ctxt, ccol) = client_badge(cp.clone());
                let ccol = if matches!(cp, ClientPhase::Booting | ClientPhase::Menu) {
                    theme::pulse_color(&ctx, ccol)
                } else {
                    ccol
                };

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(format!("FerroBridge v{}  ·  © 2026", env!("CARGO_PKG_VERSION")))
                            .size(10.0)
                            .color(theme::MUTED),
                    );
                    ui.horizontal(|ui| {
                        let (d, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                        theme::glow(ui.painter(), d.center(), 15.0, theme::ACCENT, 0.45);
                        ui.painter().circle_filled(d.center(), 3.5, theme::ACCENT);
                        ui.label(egui::RichText::new("Made by Vortex Systems").strong().size(11.5).color(theme::TEXT));
                    });
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new("EAC is never started. Localhost only.").size(10.5).color(theme::MUTED));
                    });
                    theme::badge(ui, "OFFLINE RESEARCH MODE", theme::INFO);
                    ui.add_space(8.0);
                    status_dot_row(ui, "Client", ctxt, ccol);
                    status_dot_row(ui, "Server", stxt, scol);
                    ui.add_space(4.0);
                    ui.separator();
                });
            });

        egui::Panel::bottom("status")
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(egui::Margin::symmetric(16, 6)))
            .show(ui, |ui| {
                let r = ui.max_rect().expand2(egui::vec2(20.0, 12.0));
                theme::vertical_gradient(ui.painter(), r, theme::BG, theme::BG_TOP);
                ui.horizontal(|ui| {
                    let action = if self.last_action.starts_with("Starting complete research session") {
                        self.session_status_line()
                    } else {
                        self.last_action.clone()
                    };
                    ui.label(egui::RichText::new(action).size(11.5).color(theme::MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new("Made by Vortex Systems").size(10.5).color(theme::MUTED));
                        ui.label(egui::RichText::new("·").size(10.5).color(theme::MUTED));
                        ui.label(
                            egui::RichText::new(format!("data: {}", paths::app_data_dir().display()))
                                .size(10.5)
                                .color(theme::MUTED),
                        );
                        match &self.sde_path {
                            Some(p) => theme::badge(ui, "SDE FOUND", theme::OK).on_hover_text(p.display().to_string()),
                            None => theme::badge(ui, "SDE MISSING", theme::WARN),
                        };
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin::symmetric(20, 12)))
            .show(ui, |ui| {
                let r = ui.max_rect().expand(48.0);
                theme::vertical_gradient(ui.painter(), r, theme::PANEL, theme::PANEL_BOTTOM);
                theme::glow(ui.painter(), egui::pos2(r.right() - 140.0, r.top() + 30.0), 360.0, theme::ACCENT, 0.055);
                theme::glow(ui.painter(), egui::pos2(r.left() + 90.0, r.bottom() - 30.0), 420.0, theme::INFO, 0.04);
                ui.multiply_opacity(0.18 + 0.82 * page_e);
                ui.add_space((1.0 - page_e) * 14.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match self.page {
                        Page::Dashboard => self.page_dashboard(ui),
                        Page::Hardware => self.page_hardware(ui),
                        Page::CpuCompat => self.page_cpu_compat(ui),
                        Page::Gpu => self.page_gpu(ui),
                        Page::Dependencies => self.page_dependencies(ui),
                        Page::RustStaging => self.page_ruststaging(ui),
                        Page::ServerMgr => self.page_server(ui),
                        Page::Launcher => self.page_launcher(ui),
                        Page::Profiles => self.page_profiles(ui),
                        Page::Benchmark => self.page_benchmark(ui),
                        Page::Diagnostics => self.page_diagnostics(ui),
                        Page::Settings => self.page_settings(ui),
                    }
                    ui.add_space(18.0);
                });
            });
    }
}

fn status_dot_row(ui: &mut egui::Ui, name: &str, text: &str, color: egui::Color32) {
    ui.horizontal(|ui| {
        let (d, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
        ui.painter().circle_filled(d.center(), 3.0, color);
        ui.add_sized([46.0, 18.0], egui::Label::new(egui::RichText::new(name).size(12.0).color(theme::MUTED)));
        theme::badge(ui, text, color);
    });
}

fn nav_button(ui: &mut egui::Ui, page: Page, current: &mut Page) -> bool {
    let selected = *current == page;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 31.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let id = ui.make_persistent_id(("nav", page.label()));
    let hover_t = ui.ctx().animate_bool_with_time(id.with("hover"), resp.hovered(), 0.15);
    let sel_t = ui.ctx().animate_bool_with_time(id.with("sel"), selected, 0.22);
    let fill_t = hover_t.max(sel_t);
    if fill_t > 0.01 {
        let col = theme::lerp(theme::CARD_HOVER, theme::ACCENT_SOFT, sel_t);
        ui.painter().rect_filled(rect, egui::CornerRadius::same(7), theme::with_alpha(col, (fill_t * 235.0) as u8));
    }
    if sel_t > 0.01 {
        let h = (rect.height() - 12.0) * sel_t;
        let bar = egui::Rect::from_min_size(rect.left_center() + egui::vec2(0.0, -h / 2.0), egui::vec2(3.0, h));
        ui.painter().rect_filled(bar, egui::CornerRadius::same(2), theme::lerp(theme::ACCENT, theme::ACCENT_HI, 0.35));
    }
    let col = theme::lerp(theme::MUTED, theme::TEXT, hover_t.max(sel_t));
    let x = 15.0 + 2.0 * sel_t;
    ui.painter().text(
        rect.left_center() + egui::vec2(x, 0.0),
        egui::Align2::LEFT_CENTER,
        page.label(),
        egui::FontId::proportional(13.0),
        col,
    );
    if resp.clicked() {
        *current = page;
        true
    } else {
        false
    }
}

fn dep_row(ui: &mut egui::Ui, name: &str, ok: bool, detail: &str) {
    ui.horizontal(|ui| {
        if ok {
            theme::badge(ui, "OK", theme::OK);
        } else {
            theme::badge(ui, "MISSING", theme::ERR);
        }
        ui.label(egui::RichText::new(name).strong());
        ui.label(egui::RichText::new(detail).size(11.5).color(theme::MUTED));
    });
}

fn verdict_badge(level: VerdictLevel) -> (&'static str, egui::Color32) {
    match level {
        VerdictLevel::Compatible => ("COMPATIBLE", theme::OK),
        VerdictLevel::CompatibleWithEmulation => ("COMPATIBLE WITH EMULATION", theme::OK),
        VerdictLevel::Experimental => ("EXPERIMENTAL", theme::WARN),
        VerdictLevel::Unsupported => ("UNSUPPORTED", theme::ERR),
        VerdictLevel::MissingDependency => ("MISSING DEPENDENCY", theme::WARN),
    }
}

fn server_badge(phase: ServerPhase) -> (&'static str, egui::Color32) {
    match phase {
        ServerPhase::Stopped => ("STOPPED", theme::MUTED),
        ServerPhase::Starting => ("STARTING", theme::WARN),
        ServerPhase::Running => ("RUNNING", theme::OK),
        ServerPhase::Failed(_) => ("FAILED", theme::ERR),
    }
}

fn client_badge(phase: ClientPhase) -> (&'static str, egui::Color32) {
    match phase {
        ClientPhase::Stopped => ("STOPPED", theme::MUTED),
        ClientPhase::Booting => ("BOOTING", theme::WARN),
        ClientPhase::Menu => ("AT MENU", theme::OK),
        ClientPhase::Exited(_) => ("EXITED", theme::MUTED),
        ClientPhase::Failed(_) => ("FAILED", theme::ERR),
    }
}

fn status_line(ui: &mut egui::Ui, name: &str, badge: &str, color: egui::Color32, detail: &str) {
    let live = matches!(badge, "RUNNING" | "STARTING" | "BOOTING" | "AT MENU");
    let color = if live { theme::pulse_color(ui.ctx(), color) } else { color };
    ui.horizontal(|ui| {
        let (d, _) = ui.allocate_exact_size(egui::vec2(10.0, 20.0), egui::Sense::hover());
        ui.painter().circle_filled(d.center(), 3.0, color);
        ui.add_sized([100.0, 20.0], egui::Label::new(egui::RichText::new(name).color(theme::TEXT)));
        ui.add_sized([72.0, 20.0], |ui: &mut egui::Ui| theme::badge(ui, badge, color));
        if !detail.is_empty() {
            let d = if detail.chars().count() > 52 {
                format!("{}…", detail.chars().take(51).collect::<String>())
            } else {
                detail.to_string()
            };
            ui.label(egui::RichText::new(d).size(11.0).color(theme::MUTED)).on_hover_text(detail);
        }
    });
}

fn evidence_color(e: Evidence) -> egui::Color32 {
    match e {
        Evidence::TestedWorking => theme::OK,
        Evidence::TestedNotWorking => theme::ERR,
        Evidence::Expected => theme::INFO,
        Evidence::Unverified => theme::WARN,
        Evidence::Unsupported => theme::ERR,
    }
}

impl FerroBridgeApp {
    fn page_dashboard(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Dashboard").strong().size(22.0).color(theme::TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new("Offline research session control center").size(11.5).color(theme::MUTED));
            });
        });
        ui.add_space(2.0);
        {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(76.0, 3.0), egui::Sense::hover());
            theme::horizontal_gradient(ui.painter(), rect, theme::ACCENT, theme::with_alpha(theme::ACCENT, 0));
        }
        ui.add_space(9.0);

        ui.columns(2, |cols| {
            theme::card(&mut cols[0], "Compatibility verdict", |ui| {
                if let Some(v) = &self.verdict {
                    let (txt, col) = verdict_badge(v.level);
                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, txt, col);
                        ui.label(egui::RichText::new(&v.title).strong().size(13.5));
                    });
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(&v.cpu_line).size(12.0).color(theme::TEXT));
                    ui.label(egui::RichText::new(&v.gpu_line).size(12.0).color(theme::TEXT));
                    for w in &v.warnings {
                        if !w.starts_with("SDE:") {
                            ui.label(egui::RichText::new(format!("! {w}")).color(theme::WARN).size(12.0));
                        }
                    }
                    ui.add_space(2.0);
                    if ui.small_button("Re-check compatibility").clicked() {
                        self.discover();
                        if let Some(rep) = &self.report {
                            self.verdict = Some(compat::evaluate(
                                &rep.cpu,
                                &rep.gpu,
                                self.sde_path.is_some(),
                                self.sde_path.as_ref().map(|p| p.display().to_string()).as_deref(),
                            ));
                            self.last_action = "Compatibility evaluated".into();
                        }
                    }
                } else {
                    ui.label("No compatibility check yet.");
                    if ui.button("RUN COMPATIBILITY CHECK").clicked() {
                        self.discover();
                        self.detect_hardware();
                    }
                }
            });

            theme::card(&mut cols[1], "Session status", |ui| {
                let ss = self.server.status();
                let (st, sc) = server_badge(ss.phase.clone());
                let s_detail = match &ss.phase {
                    crate::server::ServerPhase::Running => format!("pid {} · port {}", ss.pid.unwrap_or(0), ss.port),
                    crate::server::ServerPhase::Failed(e) => e.clone(),
                    _ => ss.stage.clone(),
                };
                status_line(ui, "Local server", st, sc, &s_detail);

                let cs = self.launcher.status();
                let (ct, cc) = client_badge(cs.phase.clone());
                status_line(ui, "Research client", ct, cc, &cs.stage);

                status_line(
                    ui,
                    "Easy Anti-Cheat",
                    if crate::win32::eac_running().is_some() { "RUNNING" } else { "off" },
                    if crate::win32::eac_running().is_some() { theme::ERR } else { theme::MUTED },
                    "never started by FerroBridge",
                );

                match &self.sde_path {
                    Some(p) => status_line(ui, "Intel SDE", "ready", theme::OK, &p.display().to_string()),
                    None => status_line(ui, "Intel SDE", "missing", theme::WARN, "set the path on Dependencies"),
                }
            });
        });

        theme::card(ui, "Research session", |ui| {
            ui.label(
                egui::RichText::new(
                    "Starts the local Ferrite dedicated server (127.0.0.1) and then launches the research client under Intel SDE. \
                     No EAC process is ever started and nothing connects to the internet.",
                )
                .size(12.5)
                .color(theme::MUTED),
            );
            ui.add_space(6.0);
            let server_active = self.server.is_active();
            let client_active = self.launcher.is_active();
            let any_active = server_active || client_active;
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(!any_active, |ui| {
                    if ui.add(theme::primary_button("START COMPLETE RESEARCH SESSION")).clicked() {
                        self.start_complete_session();
                    }
                });
                ui.add_enabled_ui(any_active, |ui| {
                    if ui.add(egui::Button::new("STOP SESSION").min_size(egui::vec2(0.0, 34.0))).clicked() {
                        self.stop_session();
                    }
                });
                ui.add_space(8.0);
                ui.add_enabled_ui(!server_active, |ui| {
                    if ui.button("Start local server").clicked() {
                        self.start_server();
                    }
                });
                ui.add_enabled_ui(!client_active, |ui| {
                    if ui.button("Launch Ferrite").clicked() {
                        self.launch_client();
                    }
                });
            });
        });

        ui.columns(2, |cols| {
            theme::card(&mut cols[0], "Processor", |ui| {
                if let Some(r) = &self.report {
                    theme::kv(ui, "Model", &r.cpu.brand);
                    theme::kv(ui, "Family", &r.cpu.family_name);
                    theme::kv(ui, "Cores / Threads", &format!("{} / {}", r.cpu.physical_cores, r.cpu.logical_processors));
                    theme::kv(ui, "ISA level", &r.cpu.isa_level);
                    theme::kv(ui, "Vendor", &r.cpu.vendor);
                } else {
                    ui.label("not detected");
                }
            });
            theme::card(&mut cols[1], "Graphics", |ui| {
                if let Some(r) = &self.report {
                    if let Some(d) = r.gpu.devices.iter().max_by_key(|d| d.vram_mb) {
                        theme::kv(ui, "Device", &d.name);
                        theme::kv(ui, "Vulkan", &d.api_version);
                        theme::kv(ui, "Driver", &d.driver_version);
                        theme::kv(ui, "VRAM", &format!("{} MB", d.vram_mb));
                        theme::kv(ui, "Type", &d.device_type);
                    } else {
                        theme::kv(ui, "Vulkan", if r.gpu.vulkan_loaded { "no devices" } else { "loader missing" });
                    }
                } else {
                    ui.label("not detected");
                }
            });
        });

        ui.columns(2, |cols| {
            theme::card(&mut cols[0], "System", |ui| {
                if let Some(r) = &self.report {
                    theme::kv(ui, "Machine", &r.machine);
                    theme::kv(ui, "OS", &r.os);
                    theme::kv(ui, "RAM", &format!("{} MB total, {} MB available", r.memory.total_mb, r.memory.avail_mb));
                    theme::kv(ui, "EAC process", &match &r.eac_running { Some(p) => format!("RUNNING ({p})"), None => "not running".into() });
                }
            });
            theme::card(&mut cols[1], "RustStaging", |ui| {
                match self.selected_game_dir() {
                    Some(gd) => {
                        let inst = paths::validate_install(&gd);
                        theme::kv(ui, "Path", &gd.to_string_lossy());
                        ui.horizontal(|ui| {
                            ui.add_sized([185.0, 18.0], egui::Label::new(egui::RichText::new("Client").color(theme::MUTED)));
                            if inst.client_present { theme::badge(ui, "RustClient.exe OK", theme::OK); } else { theme::badge(ui, "RustClient.exe MISSING", theme::ERR); }
                        });
                        ui.horizontal(|ui| {
                            ui.add_sized([185.0, 18.0], egui::Label::new(egui::RichText::new("Server").color(theme::MUTED)));
                            if inst.server_present { theme::badge(ui, "RustDedicated.exe OK", theme::OK); } else { theme::badge(ui, "RustDedicated.exe MISSING", theme::ERR); }
                        });
                    }
                    None => {
                        theme::badge(ui, "NOT FOUND", theme::ERR);
                        ui.label("Set the folder on the RustStaging Installation page.");
                    }
                }
            });
        });

        theme::card(ui, "Quick actions", |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Detect hardware").clicked() {
                    self.discover();
                    self.detect_hardware();
                    self.last_action = "Hardware detected".into();
                }
                if ui.button("Check compatibility").clicked() {
                    self.discover();
                    if let Some(rep) = &self.report {
                        self.verdict = Some(compat::evaluate(
                            &rep.cpu,
                            &rep.gpu,
                            self.sde_path.is_some(),
                            self.sde_path.as_ref().map(|p| p.display().to_string()).as_deref(),
                        ));
                        self.last_action = "Compatibility evaluated".into();
                    }
                }
                if ui.button("Install requirements").clicked() {
                    self.page = Page::Dependencies;
                }
                if ui.button("Profiles").clicked() {
                    self.page = Page::Profiles;
                }
                if ui.button("Benchmark").clicked() {
                    self.page = Page::Benchmark;
                }
                if ui.button("Diagnostics").clicked() {
                    self.page = Page::Diagnostics;
                }
                if ui.button("Restore defaults").clicked() {
                    if let Some(gd) = self.selected_game_dir() {
                        self.backups = config::list_backups();
                        if let Some(latest) = self.backups.first().cloned() {
                            match config::restore_backup(&gd, &latest) {
                                Ok(()) => {
                                    self.profile_msg = format!("Restored {}", latest.display());
                                    self.last_action = format!("Restored {}", latest.display());
                                    self.reload_cvars();
                                }
                                Err(e) => self.profile_msg = e,
                            }
                        } else {
                            self.profile_msg = "No backups found".into();
                        }
                    }
                }
            });
        });
    }

    fn page_hardware(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Hardware Detection");
        ui.horizontal(|ui| {
            if ui.add(theme::accent_button("RE-DETECT")).clicked() {
                self.detect_hardware();
                self.discover();
            }
            if ui.button("Export hardware report (JSON)").clicked() {
                let rep_dir = paths::app_data_dir().join("reports");
                let _ = std::fs::create_dir_all(&rep_dir);
                let host = self.report.as_ref().map(|r| r.machine.clone()).unwrap_or_else(|| "host".into());
                let p = rep_dir.join(format!("hardware-{host}.json"));
                let _ = std::fs::write(&p, &self.hardware_json);
                self.last_action = format!("Hardware report written to {}", p.display());
            }
        });
        ui.add_space(4.0);
        if let Some(r) = &self.report {
            theme::card(ui, "CPU", |ui| {
                theme::kv(ui, "Vendor", &r.cpu.vendor);
                theme::kv(ui, "Brand", &r.cpu.brand);
                theme::kv(ui, "Family / Model / Stepping", &format!("{} / 0x{:X} / {}", r.cpu.family, r.cpu.model, r.cpu.stepping));
                theme::kv(ui, "Detected family", &r.cpu.family_name);
                theme::kv(ui, "Physical cores", &r.cpu.physical_cores.to_string());
                theme::kv(ui, "Logical processors", &r.cpu.logical_processors.to_string());
                theme::kv(ui, "Processor groups", &r.cpu.processor_groups.to_string());
                theme::kv(ui, "NUMA nodes", &format!("{} (per group: {:?})", r.cpu.numa_nodes, r.cpu.numa_nodes_per_group));
                theme::kv(ui, "Max clock (nominal)", &format!("{} MHz", r.cpu.max_mhz));
                theme::kv(ui, "ISA level", &r.cpu.isa_level);
                theme::kv(ui, "OS XSAVE", &format!("AVX state {} / AVX-512 state {}", r.cpu.os_avx_state, r.cpu.os_avx512_state));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (name, ok) in crate::hw::cpu::summarize_features(&r.cpu.features) {
                        theme::badge(ui, &format!("{name} {}", if ok { "yes" } else { "no" }), if ok { theme::OK } else { theme::MUTED });
                    }
                });
                if !r.cpu.caches.is_empty() {
                    ui.add_space(4.0);
                    for c in &r.cpu.caches {
                        ui.label(format!("L{} {} cache: {} KB ({} B line, associativity {})", c.level, c.kind, c.size_kb, c.line_size, c.associativity));
                    }
                }
            });
            theme::card(ui, "Memory", |ui| {
                theme::kv(ui, "Total RAM", &format!("{} MB", r.memory.total_mb));
                theme::kv(ui, "Available RAM", &format!("{} MB", r.memory.avail_mb));
                theme::kv(ui, "Load", &format!("{} %", r.memory.load_percent));
                theme::kv(ui, "Commit", &format!("{} MB / {} MB available", r.memory.total_commit_mb, r.memory.avail_commit_mb));
                ui.label(egui::RichText::new("Memory bandwidth measurement: available in the Benchmark module (Phase 9/11).").size(11.5).color(theme::MUTED));
            });
            theme::card(ui, "OS / Machine", |ui| {
                theme::kv(ui, "Machine", &r.machine);
                theme::kv(ui, "OS", &r.os);
                theme::kv(ui, "Architecture", &r.cpu.arch);
            });
        }
    }

    fn page_cpu_compat(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "CPU Compatibility");
        ui.add_space(4.0);
        if let Some(v) = &self.verdict {
            let (txt, col) = verdict_badge(v.level);
            ui.horizontal(|ui| {
                theme::badge(ui, txt, col);
                ui.label(egui::RichText::new(&v.title).strong());
            });
            ui.label(egui::RichText::new(&v.cpu_line).color(theme::MUTED));
        }
        ui.add_space(6.0);
        theme::card(ui, "Evidence legend", |ui| {
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, "TESTED - WORKS", theme::OK);
                theme::badge(ui, "EXPECTED (UNTESTED)", theme::INFO);
                theme::badge(ui, "UNVERIFIED", theme::WARN);
                theme::badge(ui, "UNSUPPORTED", theme::ERR);
            });
            ui.label("Client RustClient.exe is .NET 11 NativeAOT compiled for x86-64-v3 (AVX2+FMA3+BMI1+BMI2+F16C). The shipped server is ordinary .NET 11 CoreCLR and runs natively on x86-64-v2. Nothing is patched; there is no whitelist.");
        });
        theme::card(ui, "Supported CPU architectures", |ui| {
            egui::Grid::new("cpu_db").striped(true).num_columns(5).show(ui, |ui| {
                ui.label(egui::RichText::new("Architecture").strong().color(theme::MUTED));
                ui.label(egui::RichText::new("Examples").strong().color(theme::MUTED));
                ui.label(egui::RichText::new("ISA level").strong().color(theme::MUTED));
                ui.label(egui::RichText::new("Client path").strong().color(theme::MUTED));
                ui.label(egui::RichText::new("Evidence").strong().color(theme::MUTED));
                ui.end_row();
                for row in compat::cpu_database() {
                    ui.label(egui::RichText::new(&row.architecture).strong());
                    ui.label(egui::RichText::new(&row.examples).size(12.0));
                    ui.label(egui::RichText::new(&row.isa_level).size(12.0));
                    ui.label(egui::RichText::new(row.client_path.label()).size(12.0));
                    theme::badge(ui, row.evidence.label(), evidence_color(row.evidence));
                    ui.end_row();
                }
            });
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Source: docs/HARDWARE_SUPPORT.md. SDE is an external Intel tool (not bundled). AMD hosts and 1st-gen Core i5/i7 are unverified.").size(11.5).color(theme::MUTED));
        });
    }

    fn page_gpu(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "GPU Analysis");
        ui.add_space(4.0);
        if let Some(r) = &self.report {
            theme::card(ui, "Detected Vulkan devices", |ui| {
                if !r.gpu.vulkan_loaded {
                    theme::badge(ui, "VULKAN LOADER NOT FOUND", theme::ERR);
                    if let Some(e) = &r.gpu.error {
                        ui.label(e);
                    }
                    return;
                }
                theme::kv(ui, "Vulkan loader version", if r.gpu.vulkan_loader_version.is_empty() { "unknown" } else { &r.gpu.vulkan_loader_version });
                if r.gpu.devices.is_empty() {
                    ui.label("No Vulkan physical devices reported.");
                }
                for d in &r.gpu.devices {
                    ui.separator();
                    theme::kv(ui, "Name", &d.name);
                    theme::kv(ui, "Vendor / ID", &format!("{} (0x{:04X}:0x{:04X})", d.vendor, d.vendor_id, d.device_id));
                    theme::kv(ui, "Type", &d.device_type);
                    theme::kv(ui, "Vulkan API", &d.api_version);
                    theme::kv(ui, "Driver", &format!("{} (raw 0x{:08X})", d.driver_version, d.driver_version_raw));
                    theme::kv(ui, "VRAM (device-local)", &format!("{} MB", d.vram_mb));
                    theme::kv(ui, "Timeline semaphores (Vulkan 1.2)", if d.timeline_semaphores { "supported" } else { "not reported" });
                    theme::kv(ui, "VK_EXT_device_fault", if d.device_fault_ext { "supported" } else { "not reported" });
                    theme::kv(ui, "samplerAnisotropy", if d.sampler_anisotropy { "supported" } else { "not reported" });
                }
            });
            theme::card(ui, "VRAM budget check", |ui| {
                let vram = r.gpu.devices.iter().map(|d| d.vram_mb).max().unwrap_or(0);
                theme::kv(ui, "Measured in-world use (1080 Ti, 2560x1440)", "~9.7 GB");
                theme::kv(ui, "Practical floor", "8 GB (6 GB untested)");
                theme::kv(ui, "This GPU", &format!("{} MB", vram));
                if vram >= 11000 {
                    theme::badge(ui, "FITS (comparable to reference)", theme::OK);
                } else if vram >= 8000 {
                    theme::badge(ui, "ABOVE 8 GB FLOOR (unverified on this card)", theme::WARN);
                } else if vram > 0 {
                    theme::badge(ui, "BELOW 8 GB FLOOR - expect VRAM pressure", theme::ERR);
                }
            });
        } else {
            ui.label("Run hardware detection on the Dashboard.");
        }
        theme::card(ui, "GPU support matrix", |ui| {
            egui::Grid::new("gpu_db").striped(true).num_columns(3).show(ui, |ui| {
                ui.label(egui::RichText::new("Class").strong().color(theme::MUTED));
                ui.label(egui::RichText::new("Notes").strong().color(theme::MUTED));
                ui.label(egui::RichText::new("Evidence").strong().color(theme::MUTED));
                ui.end_row();
                for row in compat::gpu_database() {
                    ui.label(egui::RichText::new(&row.name).strong().size(12.5));
                    ui.label(egui::RichText::new(&row.notes).size(12.0));
                    theme::badge(ui, row.evidence.label(), evidence_color(row.evidence));
                    ui.end_row();
                }
            });
            ui.add_space(4.0);
            ui.label(egui::RichText::new("The GPU is never emulated - SDE only translates CPU instructions. A working Vulkan driver and enough VRAM/raw GPU power are required.").size(11.5).color(theme::MUTED));
        });
    }

    fn page_dependencies(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Dependencies");
        ui.add_space(4.0);
        if ui.button("Re-check dependencies").clicked() {
            self.discover();
            self.detect_hardware();
        }
        ui.add_space(4.0);
        theme::card(ui, "Checklist", |ui| {
            let os_ok = cfg!(target_os = "windows") && cfg!(target_pointer_width = "64");
            dep_row(ui, "Windows x64", os_ok, &self.report.as_ref().map(|r| r.os.clone()).unwrap_or_default());
            let vulkan_ok = self.report.as_ref().map(|r| r.gpu.vulkan_loaded && !r.gpu.devices.is_empty()).unwrap_or(false);
            dep_row(ui, "Vulkan runtime + device", vulkan_ok, if vulkan_ok { "vulkan-1.dll loaded, physical device present" } else { "missing Vulkan loader or device" });
            let sde_ok = self.sde_path.is_some();
            dep_row(ui, "Intel SDE (external, detected only)", sde_ok, &self.sde_path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "not found".into()));
            let gd = self.selected_game_dir();
            let inst_ok = gd.as_ref().map(|g| paths::validate_install(g).client_present).unwrap_or(false);
            dep_row(ui, "RustStaging client (Steam install)", inst_ok, &gd.as_ref().map(|g| g.to_string_lossy().to_string()).unwrap_or_else(|| "not located".into()));
            let srv_ok = gd.as_ref().map(|g| paths::validate_install(g).server_present).unwrap_or(false);
            dep_row(ui, "Ferrite dedicated server (shipped in RustStaging)", srv_ok, "server\\RustDedicated.exe");
            let eac_ok = crate::win32::eac_running().is_none();
            dep_row(ui, "Easy Anti-Cheat not running", eac_ok, if eac_ok { "not running (required for Research Mode)" } else { "RUNNING - close it" });
        });
        theme::card(ui, "Intel SDE path", |ui| {
            ui.horizontal(|ui| {
                ui.label("sde.exe:");
                ui.add(egui::TextEdit::singleline(&mut self.settings.sde_exe).desired_width(480.0).hint_text(r"C:\sde\sde.exe"));
                if ui.button("Use this path").clicked() {
                    self.discover();
                    if let Some(rep) = &self.report {
                        self.verdict = Some(compat::evaluate(&rep.cpu, &rep.gpu, self.sde_path.is_some(), self.sde_path.as_ref().map(|p| p.display().to_string()).as_deref()));
                    }
                    self.settings.save();
                }
            });
            ui.label("FerroBridge does not download, bundle or redistribute Intel SDE. Obtain SDE 10.17.0 from Intel under its own terms and point FerroBridge at sde.exe.");
            ui.hyperlink_to(
                "Intel Software Development Emulator (official page)",
                "https://www.intel.com/content/www/us/en/developer/articles/tool/software-development-emulator.html",
            );
            ui.label(egui::RichText::new("Rust itself is installed through Steam (RustStaging branch); FerroBridge never downloads game files.").size(11.5).color(theme::MUTED));
        });
        theme::card(ui, "Automatic installation", |ui| {
            ui.label("The signed-download setup wizard (official sources only, signature/checksum verification, progress, logs, retry) is Phase 5 of the implementation plan. No driver or system modification is ever performed silently.");
        });
    }

    fn page_ruststaging(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "RustStaging Installation");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label("Folder:");
            ui.add(egui::TextEdit::singleline(&mut self.settings.game_dir).desired_width(560.0).hint_text(r"I:\SteamLibrary\steamapps\common\RustStaging"));
            if ui.button("Use folder").clicked() {
                self.discover();
                self.settings.save();
                self.reload_cvars();
            }
            if ui.button("Discover (Steam libraries)").clicked() {
                self.settings.game_dir.clear();
                self.selected_install = None;
                self.discover();
            }
        });
        ui.add_space(4.0);
        if let Some(gd) = self.selected_game_dir() {
            let inst = paths::validate_install(&gd);
            theme::card(ui, "Selected installation", |ui| {
                theme::kv(ui, "Folder exists", &gd.is_dir().to_string());
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("RustClient.exe").color(theme::MUTED));
                    if inst.client_present { theme::badge(ui, "PRESENT", theme::OK); } else { theme::badge(ui, "MISSING", theme::ERR); }
                });
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("server\\RustDedicated.exe").color(theme::MUTED));
                    if inst.server_present { theme::badge(ui, "PRESENT", theme::OK); } else { theme::badge(ui, "MISSING", theme::ERR); }
                });
                if let Some(log) = paths::newest_client_log(&gd) {
                    theme::kv(ui, "Newest client log", &log.file_name().unwrap_or_default().to_string_lossy());
                } else {
                    theme::kv(ui, "Newest client log", "none yet");
                }
                theme::kv(ui, "Build match", "client and server ship from the same RustStaging install; restart the server after a game update.");
            });
        } else {
            theme::badge(ui, "NO INSTALLATION SELECTED", theme::ERR);
        }
        theme::card(ui, "Discovered installations", |ui| {
            if self.installs.is_empty() {
                ui.label("No RustStaging folder found in Steam library folders or common paths. Set the folder above.");
            }
            let rows: Vec<(String, bool, bool)> = self
                .installs
                .iter()
                .map(|i| (i.game_dir.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(), i.client_present, i.server_present))
                .collect();
            for (i, (gd, cp, sp)) in rows.into_iter().enumerate() {
                let sel = self.selected_install == Some(i);
                if ui.selectable_label(sel, format!("{gd}  (client {}, server {})", if cp { "OK" } else { "missing" }, if sp { "OK" } else { "missing" })).clicked() {
                    self.selected_install = Some(i);
                    self.settings.game_dir = gd;
                    self.settings.save();
                    self.reload_cvars();
                }
            }
        });
    }

    fn page_server(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Local Server Manager");
        ui.add_space(4.0);
        let st = self.server.status();
        ui.horizontal(|ui| {
            let (txt, col) = server_badge(st.phase.clone());
            theme::badge(ui, txt, col);
            if let Some(pid) = st.pid {
                ui.label(format!("PID {pid}"));
            }
            if let Some(t0) = st.started_at {
                ui.label(format!("up {} s", t0.elapsed().as_secs()));
            }
            if !st.stage.is_empty() {
                ui.label(egui::RichText::new(&st.stage).color(theme::MUTED));
            }
        });
        if let ServerPhase::Failed(e) = &st.phase {
            ui.colored_label(theme::ERR, e);
        }
        ui.add_space(4.0);
        theme::card(ui, "Research world configuration", |ui| {
            egui::Grid::new("srv_cfg").num_columns(4).show(ui, |ui| {
                ui.label("Port"); ui.add(egui::DragValue::new(&mut self.settings.server_port).range(1024..=65535)); ui.end_row();
                ui.label("Identity"); ui.add(egui::TextEdit::singleline(&mut self.settings.server_identity).desired_width(160.0)); ui.end_row();
                ui.label("Hostname"); ui.add(egui::TextEdit::singleline(&mut self.settings.server_hostname).desired_width(160.0)); ui.end_row();
                ui.label("Seed"); ui.add(egui::DragValue::new(&mut self.settings.server_seed)); ui.end_row();
                ui.label("World size"); ui.add(egui::DragValue::new(&mut self.settings.server_world_size).range(1000..=6000)); ui.end_row();
                ui.label("Max players"); ui.add(egui::DragValue::new(&mut self.settings.server_max_players).range(1..=64)); ui.end_row();
                ui.label("Startup timeout (s)"); ui.add(egui::DragValue::new(&mut self.settings.server_wait_sec).range(30..=900)); ui.end_row();
                ui.label("Level"); ui.add(egui::TextEdit::singleline(&mut self.settings.server_level).desired_width(160.0)); ui.end_row();
            });
            ui.checkbox(&mut self.settings.keep_server, "Keep server running when the client exits");
            ui.label(egui::RichText::new("Fixed launch flags: --no-online-backends -batchmode -nosteam -insecure + FERRITE_RUSTBOOT_OFFLINE=1. World data is stored in %LOCALAPPDATA%\\FerroBridge\\server\\userdata. No firewall rules are created.").size(11.5).color(theme::MUTED));
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.server.is_active(), theme::accent_button("START LOCAL SERVER")).clicked() {
                self.settings.save();
                self.start_server();
            }
            if ui.add_enabled(self.server.is_active(), egui::Button::new("STOP SERVER")).clicked() {
                let _ = self.server.stop();
                self.last_action = "Server stopped".into();
            }
        });
        ui.add_space(4.0);
        theme::card(ui, "Server log (tail)", |ui| {
            let lines = self.server.log_tail(40);
            if lines.is_empty() {
                ui.label(egui::RichText::new(format!("log: {}", st.log_path)).color(theme::MUTED).size(11.5));
            }
            egui::ScrollArea::vertical().max_height(240.0).id_salt("srvlog").show(ui, |ui| {
                for l in lines {
                    ui.label(egui::RichText::new(l).monospace().size(11.0));
                }
            });
        });
    }

    fn page_launcher(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Game Launcher (Research Mode)");
        ui.add_space(4.0);
        let st = self.launcher.status();
        ui.horizontal(|ui| {
            let (txt, col) = client_badge(st.phase.clone());
            theme::badge(ui, txt, col);
            if let Some(pid) = st.pid {
                ui.label(format!("PID {pid}"));
            }
            if let Some(t0) = st.started_at {
                ui.label(format!("{} s", t0.elapsed().as_secs()));
            }
        });
        if !st.stage.is_empty() {
            ui.label(egui::RichText::new(&st.stage).color(theme::MUTED));
        }
        if matches!(st.phase, ClientPhase::Menu) {
            ui.label(egui::RichText::new(format!("JOIN: PLAY -> SEARCH -> type 127.0.0.1:{} -> Enter", self.settings.server_port)).color(theme::ACCENT));
            ui.label("Press Space to wake up. The \"Missing vendor list\" overlay is harmless.");
        }
        ui.add_space(4.0);
        theme::card(ui, "Launch profile", |ui| {
            theme::kv(ui, "Command", "sde.exe -hsw -sync_avx512_state 0 -chip_check_disable 1 -- RustClient.exe");
            theme::kv(ui, "Working dir", "RustStaging");
            theme::kv(ui, "Environment", "VK_LOADER_LAYERS_DISABLE=VK_LAYER_MEDAL_CAPTURE_V2");
            theme::kv(ui, "SDE", &self.sde_path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "not found".into()));
            theme::kv(ui, "Target", &format!("127.0.0.1:{} (localhost only)", self.settings.server_port));
            let eac = crate::win32::eac_running();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("EAC guard").color(theme::MUTED));
                if let Some(p) = eac { theme::badge(ui, &format!("EAC RUNNING: {p}"), theme::ERR); } else { theme::badge(ui, "EAC not running", theme::OK); }
            });
        });
        ui.horizontal(|ui| {
            if ui.add_enabled(!self.launcher.is_active(), theme::accent_button("LAUNCH RESEARCH CLIENT")).clicked() {
                self.settings.save();
                self.launch_client();
            }
            if ui.add_enabled(self.launcher.is_active(), egui::Button::new("STOP CLIENT")).clicked() {
                let _ = self.launcher.stop();
                self.last_action = "Client stopped".into();
            }
            if ui.button("START COMPLETE SESSION").clicked() {
                self.settings.save();
                self.start_complete_session();
            }
        });
        ui.add_space(4.0);
        theme::card(ui, "Safety", |ui| {
            ui.label("Research Mode only: EAC is never started, no game file is modified, no DLLs are injected, and the research client must only ever join 127.0.0.1. Never use this mode on public or EAC-protected servers.");
            if !st.log_path.is_empty() {
                ui.label(egui::RichText::new(format!("client log: {}", st.log_path)).size(11.5).color(theme::MUTED));
            }
        });
    }

    fn page_profiles(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Performance Profiles");
        ui.add_space(4.0);
        ui.label("In-engine cvars only (cfg/client.cfg). No visual quality preset is reduced. Every apply writes a timestamped backup first.");
        ui.add_space(4.0);
        theme::card(ui, "Candidate levers (A/B measurement pending on the reference machine)", |ui| {
            let defs = config::cvar_defs();
            for (i, d) in defs.iter().enumerate() {
                if i > 0 {
                    ui.add_space(2.0);
                    ui.separator();
                    ui.add_space(2.0);
                }
                let cur = self.cvar_current.get(d.key).cloned().unwrap_or_else(|| "not set".into());
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.cvar_override[i].0, "");
                    ui.label(egui::RichText::new(d.title).strong().size(13.5));
                    ui.label(egui::RichText::new(format!("[{}]", d.key)).monospace().color(theme::MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let col = if self.cvar_override[i].0 { theme::ACCENT } else { theme::INFO };
                        theme::badge(ui, &format!("current: {cur}"), col).on_hover_text(d.default_view);
                    });
                });
                ui.horizontal(|ui| {
                    ui.add_space(24.0);
                    ui.label(egui::RichText::new("Target value").size(12.0).color(theme::MUTED));
                    match d.ty {
                        CvarValueType::Bool => {
                            if self.cvar_override[i].1.is_empty() {
                                self.cvar_override[i].1 = "True".into();
                            }
                            egui::ComboBox::from_id_salt(format!("cv{i}"))
                                .selected_text(self.cvar_override[i].1.clone())
                                .width(80.0)
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.cvar_override[i].1, "True".into(), "True");
                                    ui.selectable_value(&mut self.cvar_override[i].1, "False".into(), "False");
                                });
                        }
                        CvarValueType::Int => {
                            if self.cvar_override[i].1.is_empty() {
                                self.cvar_override[i].1 = "0".into();
                            }
                            ui.add(egui::TextEdit::singleline(&mut self.cvar_override[i].1).desired_width(70.0));
                        }
                    }
                    ui.label(egui::RichText::new(d.note).size(11.5).color(theme::MUTED));
                });
            }
            ui.horizontal(|ui| {
                if ui.add(theme::accent_button("APPLY SELECTED")).clicked() {
                    if let Some(gd) = self.selected_game_dir() {
                        let defs = config::cvar_defs();
                        let mut changes = Vec::new();
                        for (i, d) in defs.iter().enumerate() {
                            if self.cvar_override[i].0 {
                                changes.push(CvarChange {
                                    key: d.key.to_string(),
                                    from: self.cvar_current.get(d.key).cloned(),
                                    to: self.cvar_override[i].1.clone(),
                                    note: d.title.to_string(),
                                });
                            }
                        }
                        if changes.is_empty() {
                            self.profile_msg = "Nothing selected".into();
                        } else {
                            match config::apply_cvars(&gd, &changes) {
                                Ok((backup, diff)) => {
                                    self.profile_msg = format!("Applied (backup: {}):\n{}", backup.display(), diff);
                                    self.reload_cvars();
                                    self.backups = config::list_backups();
                                    self.last_action = "Profile applied".into();
                                }
                                Err(e) => self.profile_msg = format!("Apply failed: {e}"),
                            }
                        }
                    } else {
                        self.profile_msg = "No RustStaging selected".into();
                    }
                }
                if ui.button("RELOAD FROM client.cfg").clicked() {
                    self.reload_cvars();
                }
            });
            if !self.profile_msg.is_empty() {
                ui.add_space(4.0);
                ui.label(egui::RichText::new(&self.profile_msg).monospace().size(11.5).color(theme::OK));
            }
        });
        theme::card(ui, "Backups (Restore Defaults)", |ui| {
            if self.backups.is_empty() {
                ui.label("No backups yet.");
            }
            let backups = self.backups.clone();
            for b in backups.iter().take(10) {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(b.file_name().unwrap_or_default().to_string_lossy()).monospace());
                    if ui.button("Restore").clicked() {
                        if let Some(gd) = self.selected_game_dir() {
                            match config::restore_backup(&gd, b) {
                                Ok(()) => {
                                    self.profile_msg = format!("Restored {}", b.display());
                                    self.reload_cvars();
                                    self.last_action = "Config restored".into();
                                }
                                Err(e) => self.profile_msg = e,
                            }
                        }
                    }
                });
            }
        });
    }

    fn page_benchmark(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Benchmark");
        ui.add_space(4.0);
        theme::card(ui, "Reference baseline (measured on 2x Xeon E5-2697 v2 + GTX 1080 Ti)", |ui| {
            theme::kv(ui, "In-world FPS (focused)", "27-41 FPS at 2560x1440, no upscaling");
            theme::kv(ui, "GPU utilization", "78-100 % (GPU-bound)");
            theme::kv(ui, "VRAM", "~9.7 GB of 11 GB");
            theme::kv(ui, "Client working set", "12-14.6 GB");
            theme::kv(ui, "Boot to menu (SDE)", "271-531 s depending on build/stall");
            theme::kv(ui, "Dark/sky scene", "61-65 FPS (GPU 82-89 %)");
        });
        theme::card(ui, "Automated benchmark runner (Phase 9/11)", |ui| {
            ui.label("Planned: >=3 comparable runs, metadata capture (hardware, build, driver, cfg hash, scene), rawa samples, avg FPS / 1% lows / frame pacing, before/after comparison report and charts. Optional PresentedMon ETW integration when available (not bundled).");
            ui.label(egui::RichText::new("No fabricated numbers: reports only contain values that were captured.").size(11.5).color(theme::MUTED));
        });
    }

    fn page_diagnostics(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Diagnostics");
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui.button("Refresh").clicked() {
                self.last_action = "Diagnostics refreshed".into();
            }
            if ui.button("Copy hardware JSON").clicked() {
                ui.ctx().copy_text(self.hardware_json.clone());
                self.last_action = "Hardware JSON copied to clipboard".into();
            }
            ui.label(egui::RichText::new(format!("logs: {}", paths::logs_dir().display())).color(theme::MUTED).size(11.5));
        });
        theme::card(ui, "Processes", |ui| {
            let procs = crate::win32::running_processes();
            let has = |n: &str| procs.iter().any(|p| p == n);
            ui.horizontal_wrapped(|ui| {
                theme::badge(ui, &format!("RustClient {}", if has("rustclient") { "running" } else { "not running" }), if has("rustclient") { theme::INFO } else { theme::MUTED });
                theme::badge(ui, &format!("RustDedicated {}", if has("rustdedicated") { "running" } else { "not running" }), if has("rustdedicated") { theme::INFO } else { theme::MUTED });
                theme::badge(ui, &format!("sde {}", if has("sde") { "running" } else { "not running" }), if has("sde") { theme::INFO } else { theme::MUTED });
                match crate::win32::eac_running() {
                    Some(p) => theme::badge(ui, &format!("EAC RUNNING: {p}"), theme::ERR),
                    None => theme::badge(ui, "EAC not running", theme::OK),
                };
            });
        });
        theme::card(ui, "Application log", |ui| {
            egui::ScrollArea::vertical().max_height(420.0).id_salt("diaglog").show(ui, |ui| {
                for l in logging::snapshot() {
                    ui.label(egui::RichText::new(l).monospace().size(11.0));
                }
            });
        });
    }

    fn page_settings(&mut self, ui: &mut egui::Ui) {
        theme::header(ui, "Settings");
        ui.add_space(4.0);
        theme::card(ui, "Paths", |ui| {
            ui.horizontal(|ui| {
                ui.label("RustStaging folder");
                ui.add(egui::TextEdit::singleline(&mut self.settings.game_dir).desired_width(520.0));
            });
            ui.horizontal(|ui| {
                ui.label("sde.exe override");
                ui.add(egui::TextEdit::singleline(&mut self.settings.sde_exe).desired_width(520.0).hint_text("empty = auto-detect"));
            });
        });
        theme::card(ui, "Behaviour", |ui| {
            ui.checkbox(&mut self.settings.keep_server, "Keep server running when the client exits");
        });
        ui.horizontal(|ui| {
            if ui.add(theme::accent_button("SAVE SETTINGS")).clicked() {
                self.settings.save();
                self.discover();
                self.last_action = "Settings saved".into();
            }
            if ui.button("Reset to defaults").clicked() {
                let keep_dir = self.settings.game_dir.clone();
                self.settings = Settings::default();
                self.settings.game_dir = keep_dir;
                self.settings.save();
                self.last_action = "Settings reset (game folder kept)".into();
            }
        });
        ui.add_space(6.0);
        theme::card(ui, "Data locations", |ui| {
            theme::kv(ui, "App data", &paths::app_data_dir().to_string_lossy());
            theme::kv(ui, "Logs", &paths::logs_dir().to_string_lossy());
            theme::kv(ui, "Backups", &paths::backups_dir().to_string_lossy());
            theme::kv(ui, "Server", &paths::server_dir().to_string_lossy());
        });
        theme::card(ui, "About FerroBridge", |ui| {
            ui.horizontal(|ui| {
                theme::logo(ui, 44.0);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(format!("FerroBridge v{}", env!("CARGO_PKG_VERSION"))).strong().size(15.0).color(theme::TEXT));
                    ui.label(egui::RichText::new("Made by Vortex Systems").size(12.5).color(theme::ACCENT_HI));
                    ui.label(
                        egui::RichText::new("Ferrite compatibility & performance platform for offline localhost research.")
                            .size(11.5)
                            .color(theme::MUTED),
                    );
                });
            });
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(6.0);
            theme::kv(ui, "Developer", "Vortex Systems");
            theme::kv(ui, "Version", env!("CARGO_PKG_VERSION"));
            theme::kv(ui, "Tech stack", "Rust · egui/eframe · Win32");
            theme::kv(ui, "Mode", "Offline research, localhost only");
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "EAC is never started or bypassed. Original Rust and EAC files are never modified. \
                     Intel SDE is not bundled and is only used from an official source.",
                )
                .size(11.0)
                .color(theme::MUTED),
            );
        });
    }
}
